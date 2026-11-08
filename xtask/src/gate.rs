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
}

fn parse_options(args: &[String]) -> Result<Options, String> {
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
        "manual" => Err("manual is not an automatic tier; use `gate manual --case ID`".into()),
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
    let options = parse_options(args)?;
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
    let options = parse_options(args)?;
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
        let current_source = source::snapshot(root, &[], None)?;
        let mut runs = store::latest_runs(root)?;
        for (_, summary) in &mut runs {
            let applicability = source_applicability(summary, &current_source.fingerprint);
            if let Some(object) = summary.as_object_mut() {
                object.insert("source_applicability".into(), serde_json::Value::String(applicability.as_str().into()));
            }
        }
        if args == ["--json"] {
            println!("{}", serde_json::to_string_pretty(&runs).map_err(|error| error.to_string())?);
        } else if runs.is_empty() {
            println!("no retained tiered gate runs");
        } else {
            for (directory, summary) in runs.iter().rev().take(10) {
                let tier = summary.get("tier").and_then(serde_json::Value::as_str).unwrap_or("unknown");
                let verdict = summary.get("verdict").and_then(serde_json::Value::as_str).unwrap_or("unknown");
                let applicability = summary.get("source_applicability").and_then(serde_json::Value::as_str).unwrap_or("unknown");
                let fingerprint = summary.get("source").and_then(|source| source.get("fingerprint")).and_then(serde_json::Value::as_str).unwrap_or("unknown");
                println!("{directory}  {tier}  {verdict}  {applicability} source {}", fingerprint.chars().take(12).collect::<String>());
            }
        }
        Ok(())
    } else {
        Err("usage: cargo xtask gate status [--json]".into())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SourceApplicability {
    Current,
    Stale,
    Unknown,
}

impl SourceApplicability {
    fn as_str(self) -> &'static str {
        match self {
            Self::Current => "current",
            Self::Stale => "stale",
            Self::Unknown => "unknown",
        }
    }
}

fn source_applicability(summary: &serde_json::Value, current_fingerprint: &str) -> SourceApplicability {
    let stable = summary.get("source_stable").and_then(serde_json::Value::as_bool);
    let fingerprint = summary.get("source").and_then(|source| source.get("fingerprint")).and_then(serde_json::Value::as_str);
    match (stable, fingerprint) {
        (Some(true), Some(fingerprint)) if fingerprint == current_fingerprint => SourceApplicability::Current,
        (Some(true), Some(_)) | (Some(false), Some(_)) => SourceApplicability::Stale,
        _ => SourceApplicability::Unknown,
    }
}

fn manual_command(root: &Path, args: &[String]) -> Result<(), String> {
    let options = parse_options(args)?;
    if options.cases.len() != 1 || options.changed || !options.paths.is_empty() || !options.components.is_empty() || options.tier.is_some() || options.base.is_some() {
        return Err("manual execution takes exactly `--case manual/ID`; no command overrides are accepted".into());
    }
    let manifest = Manifest::load(root)?;
    let gate = manifest.gates.iter().find(|gate| gate.id == options.cases[0]).ok_or_else(|| format!("unknown manual gate {}", options.cases[0]))?;
    if let catalog::Runner::Manual { .. } = &gate.runner {
        let source = source::snapshot(root, &[], None)?;
        let run_dir = store::RunDirectory::create(root)?;
        let cancellation = process::CancellationFlag::register()?;
        let command = format!("cargo xtask gate manual --case {}", gate.id);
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
    for module in &plan.module_tests {
        if explain {
            println!("  module tests {} {} ({:?}) because changed {}", module.crate_dir, module.filter, module.scope, module.paths.join(", "));
        } else {
            println!("  module tests {} {}", module.crate_dir, module.filter);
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
    for line in summary_lines(summary, json_path) {
        println!("{line}");
    }
}

fn summary_lines(summary: &record::RunSummary, json_path: &str) -> Vec<String> {
    let source_id = summary.source.fingerprint.chars().take(12).collect::<String>();
    let total = |field: fn(&process::TestCounts) -> usize| summary.cases.iter().map(|case| field(&case.counts)).sum::<usize>();
    let expected = summary.cases.iter().map(|case| case.expected_cases).sum::<usize>();
    let mut lines = vec![
        format!("GATE {} · {:?} · source {} · stable {}", format!("{:?}", summary.verdict).to_uppercase(), summary.tier, source_id, summary.source_stable),
        format!("Cases {expected} expected · {} started · {} completed · {} pass · {} fail · {} ignored · {} unmatched", total(|counts| counts.started), total(|counts| counts.completed), total(|counts| counts.passed), total(|counts| counts.failed), total(|counts| counts.ignored), total(|counts| counts.unmatched)),
        format!("Time prepare {} ms · checks {} ms · teardown {} ms", summary.overall_preparation_millis, summary.overall_execution_millis, summary.overall_teardown_millis),
        "Timing: verification durations only; no paired performance result".into(),
        memory_summary(summary),
        host_summary(summary),
        scope_summary(summary),
        format!("Evidence: {json_path}"),
    ];
    lines.extend(summary.cases.iter().filter(|case| case.id.starts_with(execute::MODULE_CASE_PREFIX)).map(module_line));
    if let Some(work) = summary_work_line(summary) {
        lines[3] = work;
    }
    if let Some(issue) = summary_issue(summary) {
        lines[6] = format!("{} · {}", issue, scope_summary(summary));
    } else if let Some(limitation) = &summary.limitation {
        lines[6] = format!("limitation: {} · rerun {} · {}", short_text(limitation, 80), short_text(&summary.reproducible_command, 80), scope_summary(summary));
    } else if summary.cases.is_empty() && !matches!(summary.verdict, record::RunVerdict::Pass | record::RunVerdict::NoChanges | record::RunVerdict::ManualOnly) {
        lines[6] = format!("{} · no case result was produced", scope_summary(summary));
    }
    if !matches!(summary.verdict, record::RunVerdict::Pass | record::RunVerdict::NoChanges | record::RunVerdict::ManualOnly) {
        lines[2].push_str(" · verification timing is observational");
        lines.remove(3);
    }
    lines
}

fn module_line(case: &record::CaseRecord) -> String {
    let counts = &case.counts;
    let outcome = match case.verdict {
        record::CaseVerdict::NoTests => "no module tests (not a pass)".to_owned(),
        verdict => format!("{verdict:?}").to_lowercase(),
    };
    format!(
        "Module {} · {} · started {} · {} pass · {} fail · {} ignored",
        case.id.trim_start_matches(execute::MODULE_CASE_PREFIX), outcome, counts.started, counts.passed, counts.failed, counts.ignored,
    )
}

fn memory_summary(summary: &record::RunSummary) -> String {
    let memories = summary.cases.iter().map(|case| &case.memory).collect::<Vec<_>>();
    let max = |field: fn(&record::MemoryEvidence) -> Option<u64>| memories.iter().filter_map(|memory| field(memory)).max();
    let render = |value: Option<u64>| value.map_or_else(|| "unmeasured".into(), |bytes| format!("{bytes} B"));
    format!("Memory: owned {} · allocation traffic {} · process-tree sampled RSS max {} · whole-workload peak {} · saved bytes {}", render(max(|memory| memory.owned_state_allocation_bound_bytes)), render(max(|memory| memory.allocation_traffic_bytes)), render(max(|memory| memory.process_tree_sampled_rss_max_bytes)), render(max(|memory| memory.process_tree_peak_bytes)), render(max(|memory| memory.saved_artifact_bytes)))
}

fn summary_work_line(summary: &record::RunSummary) -> Option<String> {
    let work = summary.cases.iter().find_map(|case| case.work.as_ref())?;
    let metric = |name: &str| work.metrics.get(name).map_or_else(|| "unmeasured".into(), ToString::to_string);
    let hash = work.final_hash.chars().take(12).collect::<String>();
    Some(format!(
        "Work seed {} · {} players · {}-day cap · state {} B total / {} B/player · allocation {} B · snapshot {} B · chronicle {} B/player-day · hash {} · instrumented timing diagnostic only",
        work.seed,
        work.players,
        work.day_cap,
        metric("peak_allocation_bound_bytes"),
        metric("state_bytes_per_player"),
        metric("allocation.total.bytes"),
        metric("snapshot_bytes"),
        metric("chronicle_storage_bytes_per_player_day"),
        hash,
    ))
}

fn host_summary(summary: &record::RunSummary) -> String {
    let mut classifications = [0usize; 4];
    let mut unavailable = None;
    for frame in summary.cases.iter().flat_map(|case| &case.processes).flat_map(|process| &process.host.frames) {
        match &frame.cpu_attribution {
            host::CpuAttribution::Unavailable { reason } => unavailable.get_or_insert(reason.as_str()),
            host::CpuAttribution::Measured { classification, .. } => {
                let index = match classification {
                    host::CpuClassification::NoObservedPressure => 0,
                    host::CpuClassification::WorkloadDominatedPressure => 1,
                    host::CpuClassification::ExternalDominatedPressure => 2,
                    host::CpuClassification::MixedPressure => 3,
                };
                classifications[index] += 1;
                continue;
            }
        };
    }
    let measured = classifications.iter().sum::<usize>();
    if measured > 0 {
        format!("Host CPU intervals {measured}: no pressure {}, workload-led {}, external-led {}, mixed {} (attribution estimate)", classifications[0], classifications[1], classifications[2], classifications[3])
    } else {
        format!("Host CPU attribution unavailable: {}", unavailable.unwrap_or("no monitored workload intervals"))
    }
}

fn scope_summary(summary: &record::RunSummary) -> String {
    let selected = summary.selected_gates.iter().map(|gate| gate.id.as_str()).take(3).collect::<Vec<_>>().join(", ");
    let remainder = summary.selected_gates.len().saturating_sub(3);
    let selected = if remainder == 0 { selected } else { format!("{selected}, +{remainder}") };
    format!("Scope: {} gate(s) [{}] · {} manual omitted · {} deferred · {} lower-tier sentinels unrun · progression not invoked", summary.selected_gates.len(), if selected.is_empty() { "none" } else { &selected }, summary.omitted_manual.len(), summary.deferred_gates.len(), summary.unrun_change_sentinels.len())
}

fn summary_issue(summary: &record::RunSummary) -> Option<String> {
    if !summary.coverage_gaps.is_empty() {
        let path = &summary.coverage_gaps[0];
        return Some(format!("coverage gap: {} · inspect with cargo xtask gate plan --path {}", short_text(path, 80), shell_quote(path)));
    }
    let case = summary.cases.iter().filter(|case| !matches!(case.verdict, record::CaseVerdict::Pass | record::CaseVerdict::ManualCompleted | record::CaseVerdict::NoTests)).min_by_key(|case| match case.verdict {
        record::CaseVerdict::Fail => 0,
        record::CaseVerdict::Incomplete => 1,
        record::CaseVerdict::Blocked => 2,
        record::CaseVerdict::Cancelled => 3,
        record::CaseVerdict::Deferred => 4,
        record::CaseVerdict::Pass | record::CaseVerdict::ManualCompleted | record::CaseVerdict::NoTests => 5,
    });
    case.map(|case| {
        let reproduction = if let Some(module) = case.id.strip_prefix(execute::MODULE_CASE_PREFIX).and_then(|id| id.split_once('/')) {
            format!("cargo test --package {} -- {}", module.0, module.1)
        } else if summary.tier == Tier::Manual {
            format!("cargo xtask gate manual --case {}", case.gate_id)
        } else {
            format!("cargo xtask gate run --case {} --tier {}", case.gate_id, format!("{:?}", summary.tier).to_lowercase())
        };
        format!("issue {} {:?}: {} · reproduce {}", case.id, case.verdict, short_text(case.reason.as_deref().unwrap_or("required work did not pass"), 80), reproduction)
    })
}

fn short_text(value: &str, limit: usize) -> String {
    let mut chars = value.chars();
    let text = chars.by_ref().take(limit).collect::<String>();
    if chars.next().is_some() { format!("{text}…") } else { text }
}

fn usage() -> String {
    "usage: cargo xtask gate <plan|run> (--changed | --path PATH | --component NAME | --case ID) [--tier edit|change|scenario] [--base REV] [--json] [--explain]\n       cargo xtask gate status [--json]\n       cargo xtask gate manual --case manual/ID [--json]".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> std::path::PathBuf {
        source::workspace_root().unwrap()
    }

    fn summary_host() -> host::HostEvidence {
        let unsupported = || host::MetricState::Unsupported { reason: "test host".into() };
        host::HostEvidence {
            info: host::HostInfo {
                os: "test".into(),
                arch: "test".into(),
                effective_cpu_count: None,
                effective_cpu_set: None,
                cpu_topology: unsupported(),
                cpu_frequency: unsupported(),
                thermal_state: unsupported(),
                cgroup_accounting: unsupported(),
                process_tree_accounting: unsupported(),
                host_cpu_utilization: unsupported(),
                host_memory_availability: unsupported(),
                swap_accounting: unsupported(),
                pressure_accounting: unsupported(),
            },
            frames: Vec::new(),
        }
    }

    #[test]
    fn default_summary_is_bounded_and_keeps_missing_evidence_explicit() {
        let plan = Plan {
            status: PlanStatus::Ready,
            tier: Tier::Edit,
            changed_paths: vec!["crates/agent/src/agent.rs".into()],
            uncovered_paths: Vec::new(),
            selected: vec![plan::Selection { gate_id: "agent/view-decision".into(), reasons: vec!["changed path".into()] }],
            omitted_manual: vec!["manual/progression".into()],
            deferred_gates: Vec::new(),
            unrun_change_sentinels: Vec::new(),
            module_tests: Vec::new(),
        };
        let source = source::SourceSnapshot {
            head: "head".into(),
            compared_to: "HEAD".into(),
            fingerprint: "0123456789abcdef".into(),
            content_fingerprint: "content".into(),
            changed_paths: Vec::new(),
        };
        let summary = record::RunSummary::from_plan(
            "gate-test".into(),
            &plan,
            source,
            Vec::new(),
            summary_host(),
            ".work/gates/runs/gate-test".into(),
            "cargo xtask gate run --case agent/view-decision".into(),
            0,
            0,
            0,
        );
        let lines = summary_lines(&summary, ".work/gates/runs/gate-test/run.json");
        assert_eq!(summary.schema_version, 5);
        assert!(lines.len() <= 8);
        assert!(lines[0].contains("INCOMPLETE"));
        assert!(lines.iter().any(|line| line.contains("verification timing is observational")));
        assert!(lines.iter().any(|line| line.contains("whole-workload peak unmeasured")));
        assert!(lines.iter().any(|line| line.contains("progression not invoked")));
    }

    #[test]
    fn work_summary_reports_instrumented_counters_and_keeps_timing_diagnostic() {
        let plan = Plan {
            status: PlanStatus::Ready,
            tier: Tier::Scenario,
            changed_paths: Vec::new(),
            uncovered_paths: Vec::new(),
            selected: vec![plan::Selection { gate_id: "worldlab/work-signals".into(), reasons: vec!["explicit gate".into()] }],
            omitted_manual: vec!["manual/progression".into()],
            deferred_gates: Vec::new(),
            unrun_change_sentinels: Vec::new(),
            module_tests: Vec::new(),
        };
        let source = source::SourceSnapshot {
            head: "head".into(),
            compared_to: "HEAD".into(),
            fingerprint: "0123456789abcdef".into(),
            content_fingerprint: "content".into(),
            changed_paths: Vec::new(),
        };
        let mut metrics = std::collections::BTreeMap::new();
        metrics.insert("peak_allocation_bound_bytes".into(), 1024);
        metrics.insert("state_bytes_per_player".into(), 11);
        metrics.insert("allocation.total.bytes".into(), 2048);
        metrics.insert("snapshot_bytes".into(), 55);
        metrics.insert("chronicle_storage_bytes_per_player_day".into(), 66);
        let case = record::CaseRecord {
            id: "worldlab/fixed-work-signals".into(),
            gate_id: "worldlab/work-signals".into(),
            verdict: record::CaseVerdict::Pass,
            fixture: "100-player fixed world".into(),
            oracle: "hash and metrics are complete".into(),
            scenario: Some("fixed work signals".into()),
            seed_selection: vec![42],
            actor_selection: Vec::new(),
            expected_cases: 1,
            counts: process::TestCounts { started: 1, completed: 1, passed: 1, failed: 0, ignored: 0, unmatched: 0 },
            profile: Some("iteration".into()),
            features: vec!["allocation-audit".into(), "memory-audit".into()],
            selector: Some("worldlab bench".into()),
            preparation_millis: 0,
            discovery_millis: 0,
            execution_millis: 1,
            teardown_millis: 0,
            executable_path: Some("target/iteration/worldlab".into()),
            executable_hash: Some("a".repeat(64)),
            cargo_build_graph_hash: Some("b".repeat(64)),
            metadata_package_count: None,
            memory: record::memory_evidence_with_work(&[], Some(1024), Some(2048), Some(66)),
            work: Some(record::WorkEvidence {
                code_identity: "a".repeat(64),
                content_pack_fingerprint: "d".repeat(64),
                battle_content_fingerprint: "e".repeat(64),
                final_hash: "c".repeat(64),
                target: "native".into(),
                seed: 42,
                players: 100,
                day_cap: 1,
                measurement_scope: "instrumented deterministic work".into(),
                metrics,
                unavailable_metrics: Vec::new(),
            }),
            performance: record::PerformanceEvidence {
                measurement_kind: "deterministic-work".into(),
                unit: "existing worldlab metric fields".into(),
                scope: "instrumented timing is diagnostic".into(),
                timing_classification: "not-a-performance-claim".into(),
                baseline_identity: None,
                paired_samples: Vec::new(),
                threshold: None,
                raw_sample_path: Some(".work/gates/runs/gate-test/worldlab-bench.json".into()),
            },
            processes: Vec::new(),
            reason: None,
        };
        let summary = record::RunSummary::from_plan(
            "gate-test".into(),
            &plan,
            source,
            vec![case],
            summary_host(),
            ".work/gates/runs/gate-test".into(),
            "cargo xtask gate run --case worldlab/work-signals --tier scenario".into(),
            0,
            1,
            0,
        );

        assert_eq!(summary.artifact_identity.content_pack_fingerprint.as_deref(), Some("d".repeat(64).as_str()));
        assert_eq!(summary.artifact_identity.battle_content_fingerprint.as_deref(), Some("e".repeat(64).as_str()));
        assert!(!summary.artifact_identity.unmeasured.iter().any(|field| field == "compiled content pack" || field == "compiled battle pack"));
        let lines = summary_lines(&summary, ".work/gates/runs/gate-test/run.json");

        assert!(lines.len() <= 8);
        let work_line = lines.iter().find(|line| line.starts_with("Work seed 42")).unwrap();
        assert!(work_line.contains("state 1024 B total / 11 B/player"));
        assert!(work_line.contains("allocation 2048 B"));
        assert!(work_line.contains("chronicle 66 B/player-day"));
        assert!(work_line.contains("instrumented timing diagnostic only"));
    }

    #[test]
    fn run_record_retains_uncovered_paths_as_a_reported_gap() {
        let plan = Plan {
            status: PlanStatus::CoverageGap,
            tier: Tier::Edit,
            changed_paths: vec!["new-area/file.rs".into()],
            uncovered_paths: vec!["new-area/file.rs".into()],
            selected: Vec::new(),
            omitted_manual: Vec::new(),
            deferred_gates: Vec::new(),
            unrun_change_sentinels: Vec::new(),
            module_tests: Vec::new(),
        };
        let source = source::SourceSnapshot {
            head: "head".into(),
            compared_to: "HEAD".into(),
            fingerprint: "0123456789abcdef".into(),
            content_fingerprint: "content".into(),
            changed_paths: vec!["new-area/file.rs".into()],
        };
        let summary = record::RunSummary::from_plan(
            "gate-test".into(),
            &plan,
            source,
            Vec::new(),
            summary_host(),
            ".work/gates/runs/gate-test".into(),
            "cargo xtask gate run --path new-area/file.rs".into(),
            0,
            0,
            0,
        );
        assert_eq!(summary.coverage_gaps, vec!["new-area/file.rs"]);
        assert!(summary_lines(&summary, ".work/gates/runs/gate-test/run.json").iter().any(|line| line.contains("coverage gap: new-area/file.rs")));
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
    fn raid_shortfall_source_selects_its_regression_case() {
        let manifest = Manifest::load(&root()).unwrap();
        let plan = plan::select(&manifest, &Request { paths: vec!["crates/analysis/src/stuck.rs".into()], cases: Vec::new(), components: Vec::new(), tier: Tier::Edit }).unwrap();
        let selected = plan.selected.iter().find(|selection| selection.gate_id == "analysis/raid-shortfall").unwrap();
        assert_eq!(selected.reasons, vec!["changed path crates/analysis/src/stuck.rs"]);
        let gate = manifest.gates.iter().find(|gate| gate.id == selected.gate_id).unwrap();
        assert!(matches!(&gate.runner, catalog::Runner::RustTests { cases } if cases.iter().any(|case| case.selector == "stuck::tests::each_recorded_raid_precondition_names_its_first_shortfall")));
    }

    #[test]
    fn host_observer_source_selects_its_telemetry_cases() {
        let manifest = Manifest::load(&root()).unwrap();
        let plan = plan::select(&manifest, &Request { paths: vec!["xtask/src/gate/host.rs".into()], cases: Vec::new(), components: Vec::new(), tier: Tier::Edit }).unwrap();
        let selected = plan.selected.iter().find(|selection| selection.gate_id == "tooling/host-observer").unwrap();
        assert_eq!(selected.reasons, vec!["changed path xtask/src/gate/host.rs"]);
        let gate = manifest.gates.iter().find(|gate| gate.id == selected.gate_id).unwrap();
        assert!(matches!(&gate.runner, catalog::Runner::RustTests { cases } if cases.iter().any(|case| case.selector == "gate::host::tests::process_tree_selection_includes_descendants_and_excludes_siblings") && cases.iter().any(|case| case.selector == "gate::host::tests::workload_sampling_requires_a_live_root_process") && cases.iter().any(|case| case.selector == "gate::host::tests::host_cpu_deltas_ignore_idle_and_reject_missing_intervals") && cases.iter().any(|case| case.selector == "gate::host::tests::process_cpu_ticks_parse_fields_after_a_parenthesized_command_name") && cases.iter().any(|case| case.selector == "gate::host::tests::cpu_attribution_separates_workload_pressure_from_external_pressure") && cases.iter().any(|case| case.selector == "gate::host::tests::cpu_attribution_keeps_missing_and_unpressured_windows_distinct")));
    }

    #[test]
    fn gate_report_source_selects_the_bounded_summary_case() {
        let manifest = Manifest::load(&root()).unwrap();
        let plan = plan::select(&manifest, &Request { paths: vec!["xtask/src/gate.rs".into()], cases: Vec::new(), components: Vec::new(), tier: Tier::Edit }).unwrap();
        let selected = plan.selected.iter().find(|selection| selection.gate_id == "tooling/gate-planner").unwrap();
        assert_eq!(selected.reasons, vec!["changed path xtask/src/gate.rs"]);
        let gate = manifest.gates.iter().find(|gate| gate.id == selected.gate_id).unwrap();
        assert!(matches!(&gate.runner, catalog::Runner::RustTests { cases } if cases.iter().any(|case| case.selector == "gate::tests::default_summary_is_bounded_and_keeps_missing_evidence_explicit") && cases.iter().any(|case| case.selector == "gate::tests::run_record_retains_uncovered_paths_as_a_reported_gap") && cases.iter().any(|case| case.selector == "gate::tests::gate_status_marks_exact_source_applicability") && cases.iter().any(|case| case.selector == "gate::tests::work_summary_reports_instrumented_counters_and_keeps_timing_diagnostic")));
    }

    #[test]
    fn process_supervision_source_selects_cleanup_cases() {
        let manifest = Manifest::load(&root()).unwrap();
        let plan = plan::select(&manifest, &Request { paths: vec!["xtask/src/gate/process.rs".into(), "xtask/gates.json".into()], cases: Vec::new(), components: Vec::new(), tier: Tier::Edit }).unwrap();
        let selected = plan.selected.iter().find(|selection| selection.gate_id == "tooling/process-supervision").unwrap();
        assert_eq!(selected.reasons, vec!["changed path xtask/gates.json", "changed path xtask/src/gate/process.rs"]);
        let gate = manifest.gates.iter().find(|gate| gate.id == selected.gate_id).unwrap();
        assert!(matches!(&gate.runner, catalog::Runner::RustTests { cases } if cases.iter().any(|case| case.selector == "gate::process::tests::normal_parent_exit_stops_remaining_processes_in_its_group") && cases.iter().any(|case| case.selector == "gate::process::tests::timeout_terminates_and_reaps_the_process_group") && cases.iter().any(|case| case.selector == "gate::process::tests::cancellation_terminates_and_reaps_the_process_group") && cases.iter().any(|case| case.selector == "gate::process::tests::libtest_selector_listing_requires_the_exact_name_and_marks_ignored") && cases.iter().any(|case| case.selector == "gate::process::tests::libtest_run_summary_requires_one_started_and_completed_expected_test")));
    }

    #[test]
    fn worldlab_work_signal_scenario_requires_named_gate() {
        let manifest = Manifest::load(&root()).unwrap();
        let broad = plan::select(&manifest, &Request {
            paths: vec!["crates/worldlab/src/main.rs".into()],
            cases: Vec::new(),
            components: Vec::new(),
            tier: Tier::Scenario,
        }).unwrap();
        let explicit = plan::select(&manifest, &Request {
            paths: Vec::new(),
            cases: vec!["worldlab/work-signals".into()],
            components: Vec::new(),
            tier: Tier::Scenario,
        }).unwrap();

        assert_eq!(broad.status, PlanStatus::Ready);
        assert!(broad.selected.iter().all(|selected| selected.gate_id != "worldlab/work-signals"));
        assert_eq!(broad.deferred_gates, ["worldlab/work-signals"]);
        let bench_output = broad.selected.iter().find(|selected| selected.gate_id == "worldlab/bench-output").unwrap();
        assert_eq!(bench_output.reasons, vec!["changed path crates/worldlab/src/main.rs"]);
        assert!(matches!(&manifest.gates.iter().find(|gate| gate.id == "worldlab/bench-output").unwrap().runner, catalog::Runner::RustTests { cases } if cases.iter().any(|case| case.selector == "tests::benchmark_retains_cap_population_and_complete_metrics")));
        assert_eq!(explicit.status, PlanStatus::Ready);
        assert_eq!(explicit.selected[0].gate_id, "worldlab/work-signals");
        assert!(matches!(&manifest.gates.iter().find(|gate| gate.id == "worldlab/work-signals").unwrap().runner, catalog::Runner::WorldlabBench { players, day_cap, .. } if players.get() == 100 && day_cap.get() == 1));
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
    fn path_parser_rejects_traversal_and_manual_runs_take_one_named_case() {
        assert!(source::validate_repo_path("../Makefile").is_err());
        assert!(parse_options(&["--case".into(), "manual/ci".into(), "--owner-invoked".into()]).is_err());
        assert_eq!(parse_options(&["--case".into(), "manual/ci".into()]).unwrap().cases, vec!["manual/ci".to_string()]);
    }

    #[test]
    fn gate_status_marks_exact_source_applicability() {
        let current = serde_json::json!({"source_stable": true, "source": {"fingerprint": "same"}});
        assert_eq!(source_applicability(&current, "same"), SourceApplicability::Current);
        assert_eq!(source_applicability(&current, "changed"), SourceApplicability::Stale);
        let unstable = serde_json::json!({"source_stable": false, "source": {"fingerprint": "same"}});
        assert_eq!(source_applicability(&unstable, "same"), SourceApplicability::Stale);
        assert_eq!(source_applicability(&serde_json::json!({}), "same"), SourceApplicability::Unknown);
    }
}
