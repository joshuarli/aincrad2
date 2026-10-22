#![allow(clippy::print_stdout)]

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
compile_error!("tiered gate execution supports macOS and Linux");

mod catalog;
mod execute;
mod host;
mod plan;
mod process;
mod record;
mod resource;
mod source;
mod store;

use catalog::{Manifest, Tier};
use plan::{Plan, PlanStatus, Request};
use serde::Serialize;
use std::path::Path;

pub fn run(args: &[String]) -> Result<(), String> {
    let Some(command) = args.first().map(String::as_str) else {
        return Err(usage());
    };
    let root = source::workspace_root()?;
    match command {
        "plan" => plan_command(&root, &args[1..]),
        "run" => run_command(&root, &args[1..]),
        "status" => status_command(&root, &args[1..]),
        "manual" => manual_command(&root, &args[1..]),
        _ => Err(usage()),
    }
}

#[derive(Default)]
struct Options {
    changed: bool,
    paths: Vec<String>,
    components: Vec<String>,
    cases: Vec<String>,
    tier: Option<Tier>,
    base: Option<String>,
    json: bool,
    explain: bool,
    owner_invoked: bool,
}

fn parse_options(args: &[String], allow_manual: bool) -> Result<Options, String> {
    let mut options = Options::default();
    let mut index = 0;
    while index < args.len() {
        let option = args[index].as_str();
        match option {
            "--changed" => options.changed = true,
            "--path" | "--component" | "--case" | "--tier" | "--base" => {
                let value = args.get(index + 1).ok_or_else(|| format!("{option} requires a value"))?;
                if value.starts_with("--") {
                    return Err(format!("{option} requires a value before the next option"));
                }
                match option {
                    "--path" => options.paths.push(value.clone()),
                    "--component" => options.components.push(value.clone()),
                    "--case" => options.cases.push(value.clone()),
                    "--tier" => options.tier = Some(parse_tier(value)?),
                    "--base" => options.base = Some(value.clone()),
                    _ => unreachable!(),
                }
                index += 1;
            }
            "--json" => options.json = true,
            "--explain" => options.explain = true,
            "--owner-invoked" if allow_manual => options.owner_invoked = true,
            _ => return Err(format!("unknown option {option:?}\n{}", usage())),
        }
        index += 1;
    }
    if options.changed && (!options.paths.is_empty() || !options.components.is_empty() || !options.cases.is_empty()) {
        return Err("--changed cannot be combined with --path, --component, or --case".into());
    }
    if options.paths.iter().any(|path| source::validate_repo_path(path).is_err()) {
        return Err("--path values must be repository-relative paths without `.` or `..`".into());
    }
    Ok(options)
}

fn parse_tier(value: &str) -> Result<Tier, String> {
    match value {
        "edit" => Ok(Tier::Edit),
        "change" => Ok(Tier::Change),
        "scenario" => Ok(Tier::Scenario),
        "manual" => Err("manual is not an automatic tier; use `gate manual --case ID --owner-invoked`".into()),
        _ => Err(format!("unknown automatic tier {value:?}; expected edit, change, or scenario")),
    }
}

fn make_request(root: &Path, options: &Options) -> Result<(Request, source::SourceSnapshot), String> {
    let explicit_paths = if options.changed { Vec::new() } else { options.paths.clone() };
    let snapshot = source::snapshot(root, &explicit_paths, options.base.as_deref())?;
    let paths = if options.changed { snapshot.changed_paths.clone() } else { options.paths.clone() };
    Ok((Request {
        paths,
        cases: options.cases.clone(),
        components: options.components.clone(),
        tier: options.tier.unwrap_or(Tier::Edit),
    }, snapshot))
}

#[derive(Serialize)]
struct PlanOutput<'a> {
    source: &'a source::SourceSnapshot,
    plan: &'a Plan,
}

fn plan_command(root: &Path, args: &[String]) -> Result<(), String> {
    let options = parse_options(args, false)?;
    let manifest = Manifest::load(root)?;
    let (request, source) = make_request(root, &options)?;
    let plan = plan::select(&manifest, &request)?;
    if options.json {
        let output = serde_json::to_string_pretty(&PlanOutput { source: &source, plan: &plan }).map_err(|error| error.to_string())?;
        println!("{output}");
    } else {
        print_plan(&source, &plan, options.explain);
    }
    Ok(())
}

fn run_command(root: &Path, args: &[String]) -> Result<(), String> {
    let options = parse_options(args, false)?;
    let manifest = Manifest::load(root)?;
    let (request, source_before) = make_request(root, &options)?;
    let plan = plan::select(&manifest, &request)?;
    let run_dir = store::RunDirectory::create(root)?;
    let cancellation = process::CancellationFlag::register()?;
    let command = if plan.status == PlanStatus::Ready {
        selected_command(&plan)
    } else {
        reproducible_command("run", &options, &source_before.compared_to)
    };
    let execution = execute::run_automatic(root, &manifest, source_before, &plan, run_dir, &cancellation, command)?;
    if options.json {
        println!("{}", serde_json::to_string_pretty(&execution.summary).map_err(|error| error.to_string())?);
    } else {
        print_summary(&execution.summary, &execution.json_path);
    }
    if execution.exit_success { Ok(()) } else { Err(format!("gate run ended with {:?}; evidence: {}", execution.summary.verdict, execution.json_path)) }
}

fn status_command(root: &Path, args: &[String]) -> Result<(), String> {
    if args.is_empty() || args == ["--json"] {
        let runs = store::latest_runs(root)?;
        if args == ["--json"] {
            println!("{}", serde_json::to_string_pretty(&runs).map_err(|error| error.to_string())?);
        } else if runs.is_empty() {
            println!("no retained tiered gate runs");
        } else {
            for (directory, summary) in runs.iter().rev().take(10) {
                let tier = summary.get("tier").and_then(serde_json::Value::as_str).unwrap_or("unknown");
                let verdict = summary.get("verdict").and_then(serde_json::Value::as_str).unwrap_or("unknown");
                println!("{directory}  {tier}  {verdict}");
            }
        }
        Ok(())
    } else {
        Err("usage: cargo xtask gate status [--json]".into())
    }
}

fn manual_command(root: &Path, args: &[String]) -> Result<(), String> {
    let options = parse_options(args, true)?;
    if !options.owner_invoked || options.cases.len() != 1 || options.changed || !options.paths.is_empty() || !options.components.is_empty() || options.tier.is_some() || options.base.is_some() {
        return Err("manual execution requires exactly `--case manual/ID --owner-invoked`; no command overrides are accepted".into());
    }
    let manifest = Manifest::load(root)?;
    let gate = manifest.gates.iter().find(|gate| gate.id == options.cases[0]).ok_or_else(|| format!("unknown manual gate {}", options.cases[0]))?;
    if let catalog::Runner::Manual { .. } = &gate.runner {
        let source = source::snapshot(root, &[], None)?;
        let run_dir = store::RunDirectory::create(root)?;
        let cancellation = process::CancellationFlag::register()?;
        let command = format!("cargo xtask gate manual --case {} --owner-invoked", gate.id);
        let execution = execute::run_manual(root, gate, source, run_dir, &cancellation, command)?;
        if options.json {
            println!("{}", serde_json::to_string_pretty(&execution.summary).map_err(|error| error.to_string())?);
        } else {
            print_summary(&execution.summary, &execution.json_path);
        }
        if execution.exit_success { Ok(()) } else { Err(format!("manual command ended with {:?}; evidence: {}", execution.summary.verdict, execution.json_path)) }
    } else {
        Err(format!("{} is not a manual-only gate", gate.id))
    }
}

fn reproducible_command(subcommand: &str, options: &Options, resolved_base: &str) -> String {
    let mut parts = vec!["cargo xtask gate".to_owned(), subcommand.to_owned()];
    if options.changed { parts.push("--changed".into()); }
    for path in &options.paths { parts.extend(["--path".into(), shell_quote(path)]); }
    for component in &options.components { parts.extend(["--component".into(), shell_quote(component)]); }
    for case in &options.cases { parts.extend(["--case".into(), shell_quote(case)]); }
    if let Some(tier) = options.tier { parts.extend(["--tier".into(), shell_quote(&format!("{tier:?}").to_lowercase())]); }
    if options.base.is_some() { parts.extend(["--base".into(), shell_quote(resolved_base)]); }
    parts.join(" ")
}

fn selected_command(plan: &Plan) -> String {
    let mut parts = vec!["cargo xtask gate run".to_owned()];
    if plan.tier != Tier::Edit {
        parts.extend(["--tier".into(), shell_quote(&format!("{:?}", plan.tier).to_lowercase())]);
    }
    for selected in &plan.selected {
        parts.extend(["--case".into(), shell_quote(&selected.gate_id)]);
    }
    parts.join(" ")
}

fn shell_quote(value: &str) -> String {
    if !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'/' | b'.' | b':')) {
        value.to_owned()
    } else {
        format!("'{}'", value.replace('\'', "'\\''"))
    }
}

fn print_plan(source: &source::SourceSnapshot, plan: &Plan, explain: bool) {
    println!("tier: {:?}   status: {:?}", plan.tier, plan.status);
    println!("source: {}  content: {}", source.fingerprint, source.content_fingerprint);
    for selected in &plan.selected {
        if explain {
            println!("  {}  because {}", selected.gate_id, selected.reasons.join("; "));
        } else {
            println!("  {}", selected.gate_id);
        }
    }
    for path in &plan.uncovered_paths {
        println!("coverage gap: {path}");
    }
    if !plan.unrun_change_sentinels.is_empty() {
        println!("cross-layer sentinels not run at {:?}: {}", plan.tier, plan.unrun_change_sentinels.join(", "));
    }
    if !plan.deferred_gates.is_empty() {
        println!("deferred above {:?}: {}", plan.tier, plan.deferred_gates.join(", "));
    }
    if !plan.omitted_manual.is_empty() {
        println!("manual-only (never automatic): {}", plan.omitted_manual.join(", "));
    }
    if plan.status == PlanStatus::Ready {
        let mut command = vec!["cargo xtask gate run".to_owned()];
        if plan.tier != Tier::Edit {
            command.push(format!("--tier {}", format!("{:?}", plan.tier).to_lowercase()));
        }
        command.extend(plan.selected.iter().map(|selected| format!("--case {}", selected.gate_id)));
        println!("run: {}", command.join(" "));
    }
}

fn print_summary(summary: &record::RunSummary, json_path: &str) {
    println!("tier: {:?}   verdict: {:?}", summary.tier, summary.verdict);
    println!("source: {}  stable: {}", summary.source.fingerprint, summary.source_stable);
    for case in &summary.cases {
        println!("  {:?}  {}", case.verdict, case.id);
        if let Some(reason) = &case.reason { println!("    {reason}"); }
    }
    if !summary.unrun_change_sentinels.is_empty() {
        println!("cross-layer sentinels not run at {:?}: {}", summary.tier, summary.unrun_change_sentinels.join(", "));
    }
    if !summary.deferred_gates.is_empty() {
        println!("deferred above {:?}: {}", summary.tier, summary.deferred_gates.join(", "));
    }
    if let Some(limitation) = &summary.limitation { println!("limitation: {limitation}"); }
    println!("evidence: {json_path}");
}

fn usage() -> String {
    "usage: cargo xtask gate <plan|run> (--changed | --path PATH | --component NAME | --case ID) [--tier edit|change|scenario] [--base REV] [--json] [--explain]\n       cargo xtask gate status [--json]\n       cargo xtask gate manual --case manual/ID --owner-invoked [--json]".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> std::path::PathBuf {
        source::workspace_root().unwrap()
    }

    #[test]
    fn repository_catalogue_is_valid_and_has_only_manual_progression_work() {
        let manifest = Manifest::load(&root()).unwrap();
        assert!(manifest.gates.iter().any(|gate| gate.id == "manual/progression" && gate.tier == Tier::Manual));
        assert!(manifest.gates.iter().filter(|gate| gate.tier != Tier::Manual).all(|gate| !matches!(&gate.runner, catalog::Runner::Manual { .. })));
    }

    #[test]
    fn planner_is_deterministic_and_expands_only_declared_change_sentinels() {
        let manifest = Manifest::load(&root()).unwrap();
        let request = Request { paths: vec!["crates/sim/src/world.rs".into()], cases: Vec::new(), components: Vec::new(), tier: Tier::Change };
        let first = plan::select(&manifest, &request).unwrap();
        let second = plan::select(&manifest, &request).unwrap();
        assert_eq!(first, second);
        let ids = first.selected.into_iter().map(|selection| selection.gate_id).collect::<Vec<_>>();
        assert!(ids.contains(&"sim/scheduler-apply".into()));
        assert!(ids.contains(&"agent/view-decision".into()));
        assert!(ids.contains(&"runtime/replay".into()));
        assert!(ids.contains(&"worldlab/storage".into()));
        assert!(ids.iter().all(|id| !id.starts_with("manual/")));
        let edit = plan::select(&manifest, &Request { paths: vec!["crates/sim/src/world.rs".into()], cases: Vec::new(), components: Vec::new(), tier: Tier::Edit }).unwrap();
        assert_eq!(edit.unrun_change_sentinels, vec!["agent/view-decision", "runtime/replay", "worldlab/storage"]);
    }

    #[test]
    fn unknown_paths_are_coverage_gaps_and_new_paths_in_owned_directories_match() {
        let manifest = Manifest::load(&root()).unwrap();
        let gap = plan::select(&manifest, &Request { paths: vec!["new-area/file.rs".into()], cases: Vec::new(), components: Vec::new(), tier: Tier::Edit }).unwrap();
        assert_eq!(gap.status, PlanStatus::CoverageGap);
        assert!(gap.selected.is_empty());
        let renamed = plan::select(&manifest, &Request { paths: vec!["crates/agent/src/renamed_module.rs".into()], cases: Vec::new(), components: Vec::new(), tier: Tier::Edit }).unwrap();
        assert!(renamed.selected.iter().any(|selection| selection.gate_id == "agent/view-decision"));
    }

    #[test]
    fn automatic_planning_rejects_manual_gate_ids_even_when_named_directly() {
        let manifest = Manifest::load(&root()).unwrap();
        let result = plan::select(&manifest, &Request { paths: Vec::new(), cases: vec!["manual/ci".into()], components: Vec::new(), tier: Tier::Scenario });
        assert!(result.unwrap_err().contains("manual-only"));
    }

    #[test]
    fn change_dependencies_cannot_reach_manual_targets() {
        let root = root();
        let mut manifest = Manifest::load(&root).unwrap();
        let manual = manifest.gates.iter().find(|gate| gate.id == "manual/ci").unwrap();
        let manual_id = manual.id.clone();
        manifest.gates.iter_mut().find(|gate| gate.id == "sim/scheduler-apply").unwrap().change_requires.push(manual_id);
        assert!(manifest.validate().unwrap_err().contains("manual gate"));
    }

    #[test]
    fn requested_tier_reports_higher_cost_work_as_deferred_without_escalation() {
        let root = root();
        let mut manifest = Manifest::load(&root).unwrap();
        manifest.gates.iter_mut().find(|gate| gate.id == "tooling/build-graph").unwrap().tier = Tier::Scenario;
        manifest.validate().unwrap();
        let plan = plan::select(&manifest, &Request { paths: vec!["Cargo.lock".into()], cases: Vec::new(), components: Vec::new(), tier: Tier::Edit }).unwrap();
        assert_eq!(plan.status, PlanStatus::Deferred);
        assert!(plan.selected.is_empty());
        assert_eq!(plan.deferred_gates, vec!["tooling/build-graph"]);
    }

    #[test]
    fn path_parser_rejects_traversal_and_manual_consent_cannot_be_implied() {
        assert!(source::validate_repo_path("../Makefile").is_err());
        assert!(parse_options(&["--case".into(), "manual/ci".into()], true).unwrap().owner_invoked == false);
        assert!(parse_options(&["--case".into(), "manual/ci".into(), "--owner-invoked".into()], true).unwrap().owner_invoked);
    }
}
