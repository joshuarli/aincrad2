//! Independent replay from retained immutable inputs. Reports diagnose exact command,
//! exit and byte differences; a copied old success is never a reproduction.

use std::path::Path;
use std::process::{Command, Stdio};
#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::time::{Duration, Instant};
use crate::{dossier::{self, Manifest, Request, ReportKind}, evidence, policy, status::Status};

fn expand(value: &str, request: &Request, directory: &Path, output: &Path) -> Result<String, String> {
    let mut expanded = value.replace("{release}", directory.join("inputs/release").to_str().ok_or("non-UTF-8 release path")?)
        .replace("{output}", output.to_str().ok_or("non-UTF-8 output path")?);
    for name in request.inputs.keys() {
        expanded = expanded.replace(&format!("{{input:{name}}}"), directory.join("inputs").join(name).to_str().ok_or("non-UTF-8 input path")?);
    }
    if expanded.contains("{input:") || expanded.split('{').skip(1).any(|s| {
        s.split_once('}').is_some_and(|(token, _)| !token.is_empty()
            && token.bytes().all(|b| b.is_ascii_alphanumeric() || b == b':' || b == b'-' || b == b'_'))
    }) { return Err(format!("unresolved command placeholder: {value}")); }
    Ok(expanded)
}

fn fields(value: &serde_json::Value, names: &[&str]) -> Result<(), String> {
    let object = value.as_object().ok_or("report record must be an object")?;
    if object.len() != names.len() || names.iter().any(|n| !object.contains_key(*n)) { return Err("unknown or missing typed report field".into()); }
    Ok(())
}

fn identities(actual: impl Iterator<Item = String>, expected: &[String]) -> Result<(), String> {
    let mut set = std::collections::BTreeSet::new();
    for id in actual { if id.is_empty() || !set.insert(id) { return Err("empty or duplicate report identity".into()); } }
    let nominated: std::collections::BTreeSet<_> = expected.iter().cloned().collect();
    if nominated.len() != expected.len() || set != nominated { return Err("report identities differ from nomination".into()); }
    Ok(())
}

pub(crate) fn report_status(path: &Path, command: &dossier::Command) -> Result<(Status, bool), String> {
    let report: serde_json::Value = dossier::load(path)?;
    let expected_cases = command.expected_cases;
    let schema = report.get("schema").and_then(|v| v.as_str());
    match command.report_kind {
        ReportKind::Information if schema == Some("a2-verification-info/1") => fields(&report, &["schema", "cases"])? ,
        ReportKind::BuildParity if schema == Some("a2-nominated-build-parity/1") => fields(&report, &["schema", "status", "release", "executable", "adapter", "engine", "days", "cases"])? ,
        ReportKind::Requirements if schema == Some("a2-verification-requirements/1") => fields(&report, &["schema", "status", "cases"])? ,
        ReportKind::Conformance if schema.is_none() => fields(&report, &["status", "cases"])? ,
        ReportKind::ExhaustiveRecipe | ReportKind::SeededRecipe if schema.is_none() => fields(&report, &["recipe", "generator", "version", "seed", "depth", "status", "complete", "shards"])? ,
        ReportKind::ServerDrills if schema == Some("a2-server-drills/1") => return dossier::drill_report_status(&report, command),
        _ => return Err("unknown or unqualified report schema/kind".into()),
    }
    if matches!(command.report_kind, ReportKind::ExhaustiveRecipe | ReportKind::SeededRecipe) {
        let generator = if command.report_kind == ReportKind::ExhaustiveRecipe { "exhaustive-sequences" } else { "seeded-sequences" };
        if report["generator"] != generator { return Err("recipe generator cannot establish the nominated evidence capability".into()); }
    }
    if command.report_kind == ReportKind::Information {
        let cases = report["cases"].as_array().ok_or("information report missing cases")?;
        identities(cases.iter().map(|c| c["id"].as_str().unwrap_or("").to_owned()), &command.expected_ids)?;
        let mut statuses = Vec::new();
        for case in cases {
            fields(case, &["id", "scenario", "contracts", "kind", "expectation", "observed", "surfaces", "status", "detector", "note"])?;
            // An observed divergence remains a distinct, nonpassing finding until
            // a reviewed policy explicitly supplies its evidence interpretation.
            statuses.push(match case["status"].as_str() {
                Some("pass") if case["detector"].is_null() => Status::Pass,
                Some("observed-divergence") => Status::Inconclusive,
                Some("fail" | "integrity-failure") => Status::Fail,
                _ => Status::Unsupported,
            });
        }
        let status = crate::status::aggregate(statuses);
        return Ok((status, !cases.is_empty() && cases.len() == expected_cases));
    }
    let status: Status = serde_json::from_value(report.get("status").cloned().ok_or("report missing status")?)
        .map_err(|e| e.to_string())?;
    // Reuse the conformance and recipe reports emitted by the existing harness.
    // Counts and completion are checked rather than treating absence of a failure
    // or an empty case list as evidence.
    let complete = if let Some(shards) = report.get("shards").and_then(|v| v.as_array()) {
        identities(shards.iter().map(|s| s["name"].as_str().unwrap_or("").to_owned()), &command.expected_ids)?;
        for shard in shards { fields(shard, &["name", "declared", "generated", "run", "complete", "status", "failing", "note"])?; }
        let actual_status = crate::status::aggregate(shards.iter().map(|s| serde_json::from_value(s["status"].clone())).collect::<Result<Vec<Status>, _>>().map_err(|e| e.to_string())?);
        if actual_status != status { return Err("recipe aggregate differs from shard statuses".into()); }
        report.get("complete").and_then(|v| v.as_bool()) == Some(true) && !shards.is_empty()
            && shards.iter().try_fold(0u64, |sum, s| sum.checked_add(s["declared"].as_u64()?)) == Some(expected_cases as u64)
            && shards.iter().all(|s| s["complete"] == true && s["run"] == s["declared"] && s["generated"] == s["declared"] && s["run"].as_u64().is_some_and(|n| n > 0) && s["status"] == "pass" && s["failing"].as_array().is_some_and(Vec::is_empty))
    } else if let Some(cases) = report.get("cases").and_then(|v| v.as_array()) {
        identities(cases.iter().map(|c| c["id"].as_str().unwrap_or("").to_owned()), &command.expected_ids)?;
        for case in cases {
            match command.report_kind {
                ReportKind::Conformance => {
                    fields(case, &["id", "mode", "status", "diagnostic", "steps_requested", "steps_agreed", "prefix", "divergences", "note"])?;
                    if case["diagnostic"] != false || !["trace", "transition"].contains(&case["mode"].as_str().unwrap_or("")) { return Err("diagnostic/noncausal conformance cannot qualify".into()); }
                    if case["status"] == "pass" && !case["divergences"].as_array().is_some_and(Vec::is_empty) { return Err("passing conformance contains divergence".into()); }
                    let prefix = case["prefix"].as_array().ok_or("conformance prefix must be an array")?;
                    for (index, value) in prefix.iter().enumerate() {
                        let text = value.as_str().ok_or("conformance prefix must contain wire strings")?;
                        let Ok(crate::wire2::Reply::Record(record)) = crate::wire2::parse_reply(text) else { return Err("conformance prefix contains an invalid wire record".into()); };
                        let case_id = case["id"].as_str().ok_or("conformance case identity missing")?;
                        let (id, kind) = if index == 0 { (format!("{case_id}.init"), crate::wire2::Kind::Init) } else { (format!("{case_id}.s{index}"), crate::wire2::Kind::Transition) };
                        if record.id != id || record.kind != kind || record.profile != crate::profiles::Profile::ReferenceV1 || !record.implementation.is_empty() { return Err("conformance prefix identity/kind/profile differs from the nominated case boundary".into()); }
                    }
                    if case["status"] == "pass" && case["steps_agreed"].as_u64().and_then(|n| n.checked_add(1)) != Some(prefix.len() as u64) { return Err("conformance prefix does not witness every agreed boundary".into()); }
                },
                ReportKind::BuildParity => {
                    fields(case, &["id", "status", "steps_requested", "steps_agreed", "actual_hash", "adapter_hash", "exit", "reason"])?;
                    if case["status"] == "pass" && (case["actual_hash"] != case["adapter_hash"] || case["actual_hash"].as_str().is_none_or(|h| a2_release::Digest::parse(h).is_err()) || case["exit"] != 0) { return Err("passing parity has unequal/missing hash or unsuccessful exit".into()); }
                },
                ReportKind::Requirements => {
                    fields(case, &["id", "status", "steps_requested", "steps_agreed", "details"])?;
                    if case["details"].as_array().is_none_or(|v| v.iter().any(|d| !d.is_string())) { return Err("requirement details must be strings".into()); }
                },
                _ => return Err("case shape not qualified for report kind".into()),
            }
        }
        let actual_status = crate::status::aggregate(cases.iter().map(|c| serde_json::from_value(c["status"].clone())).collect::<Result<Vec<Status>, _>>().map_err(|e| e.to_string())?);
        if actual_status != status { return Err("report aggregate differs from case statuses".into()); }
        cases.len() == expected_cases && !cases.is_empty() && cases.iter().all(|c| c["status"] == "pass"
            && c["steps_agreed"] == c["steps_requested"]
            && c["steps_requested"].as_u64().is_some_and(|n| n > 0))
    } else { return Err("unsupported report completion schema".into()); };
    Ok((status, complete))
}

pub fn run_commands(request: &Request, directory: &Path) -> Result<Vec<policy::ResultRecord>, String> {
    let runs = directory.join("runs"); std::fs::create_dir(&runs).map_err(|e| e.to_string())?;
    let directory = directory.canonicalize().map_err(|e| e.to_string())?;
    let immutable_inputs = dossier::digest(&directory.join("inputs"))?;
    let mut results = Vec::new();
    for recipe in &request.commands {
        let output = directory.join("runs").join(&recipe.id);
        std::fs::create_dir(&output).map_err(|e| e.to_string())?;
        let stdout_path = output.join("stdout"); let stderr_path = output.join("stderr");
        let stdout = std::fs::File::create(&stdout_path).map_err(|e| e.to_string())?;
        let stderr = std::fs::File::create(&stderr_path).map_err(|e| e.to_string())?;
        let mut command = Command::new(directory.join("inputs").join(&recipe.program));
        #[cfg(unix)]
        command.process_group(0);
        command.env_clear().current_dir(&output).stdin(Stdio::null()).stdout(stdout).stderr(stderr);
        for arg in &recipe.args { command.arg(expand(arg, request, &directory, &output)?); }
        for (key, value) in &recipe.env { command.env(key, expand(value, request, &directory, &output)?); }
        let mut result = policy::ResultRecord { command: recipe.id.clone(), status: Status::NotRun, exit: None, completed: false,
            stdout: String::new(), stderr: String::new(), observations: Default::default(), reason: String::new() };
        match command.spawn() {
            Err(e) => { result.status = Status::Fail; result.reason = format!("spawn: {e}"); },
            Ok(mut child) => {
                let started = Instant::now();
                loop {
                    match child.try_wait() {
                        Ok(Some(exit)) => {
                            result.exit = exit.code();
                            if exit.code().is_none() || exit.code().is_some_and(|code| code > 1) { result.status = Status::Fail; result.reason = format!("process exit: {exit}"); }
                            else if recipe.report == "exit" {
                                // A process exit has meaning only for the direct executable
                                // exercise and fresh proof checker, never corpus completeness.
                                result.status = if exit.success() { Status::Pass } else { Status::Fail }; result.completed = exit.success(); result.reason = "direct process completed".into();
                            } else {
                                if recipe.report_kind == ReportKind::ServerDrills {
                                    let seal = || -> Result<(), String> {
                                        let server = request.inputs.get("server").ok_or("server drill input missing")?;
                                        let driver = request.inputs.get("server-driver").ok_or("server drill driver missing")?;
                                        let pinned = dossier::DrillSealRequest { release: dossier::Input { path: directory.join("inputs/release"), blake3: request.release.blake3.clone() }, server: dossier::Input { path: directory.join("inputs/server"), blake3: server.blake3.clone() }, driver: dossier::Input { path: directory.join("inputs/server-driver"), blake3: driver.blake3.clone() }, records_format: dossier::DrillRecordsFormat::JsonLines };
                                        let report = dossier::seal_drills(&pinned, &stdout_path, true)?;
                                        dossier::write(&output.join(&recipe.report), &report)
                                    };
                                    if let Err(e) = seal() { result.status = Status::Fail; result.reason = format!("server drill seal: {e}"); break; }
                                }
                                match report_status(&output.join(&recipe.report), recipe) {
                                    Ok((s, completed)) => { result.status = if s == Status::Pass && !completed { Status::Inconclusive } else if s == Status::Pass && !exit.success() { Status::Fail } else { s }; result.completed = completed; result.reason = "fresh harness report".into(); },
                                    Err(e) => { result.status = Status::Fail; result.reason = format!("report: {e}"); },
                                }
                            }
                            break;
                        },
                        Ok(None) if started.elapsed() < Duration::from_millis(recipe.timeout_ms) => std::thread::sleep(Duration::from_millis(10)),
                        waiting => {
                            let reason = match waiting { Err(e) => format!("wait: {e}"), _ => "command timeout".into() };
                            // Each recipe owns its process group, so a timed-out wrapper
                            // cannot leave its checker or compiler descendants running.
                            #[cfg(unix)]
                            let group_kill = Command::new("/bin/kill").args(["-KILL", &format!("-{}", child.id())]).env_clear().output();
                            let kill = child.kill(); let reap = child.wait();
                            result.status = Status::Inconclusive;
                            result.reason = format!("{reason}; kill={kill:?}; reap={reap:?}");
                            #[cfg(unix)]
                            if !matches!(&group_kill, Ok(output) if output.status.success()) {
                                result.reason.push_str(&format!("; process-group cleanup={group_kill:?}"));
                            }
                            break;
                        },
                    }
                }
            },
        }
        result.stdout = evidence::digest_file(&stdout_path)?; result.stderr = evidence::digest_file(&stderr_path)?;
        if recipe.report != "exit" && output.join(&recipe.report).is_file() {
            let pin = if recipe.report_kind == ReportKind::ServerDrills { dossier::drill_semantic_digest(&output.join(&recipe.report))? } else { dossier::digest(&output.join(&recipe.report))? };
            result.observations.insert(format!("report:{}", recipe.report), pin);
        }
        for observation in &recipe.observations {
            let path = output.join(&observation.path);
            let value = match &observation.pointer {
                None => dossier::digest(&path),
                Some(pointer) => dossier::load::<serde_json::Value>(&path).and_then(|v| {
                    let selected = v.pointer(pointer).ok_or_else(|| format!("{} missing {pointer}", path.display()))?;
                    a2_release::canonical_json(selected).map(|b| evidence::digest_bytes(&b)).map_err(|e| e.to_string())
                }),
            };
            match value {
                Ok(pin) => { result.observations.insert(format!("{}{}", observation.path, observation.pointer.as_deref().unwrap_or("")), pin); },
                Err(e) => { result.status = Status::Fail; result.reason = format!("observation: {e}"); },
            }
        }
        if dossier::digest(&directory.join("inputs"))? != immutable_inputs {
            result.status = Status::Fail; result.reason = "retained inputs changed during execution".into();
        }
        dossier::write(&output.join("execution.json"), &result)?;
        results.push(result);
    }
    Ok(results)
}

pub fn reproduce(manifest_path: &Path, expected: &Request, destination: &Path) -> Result<policy::Decision, String> {
    let manifest: Manifest = dossier::load(manifest_path)?;
    let source = manifest_path.parent().ok_or("manifest has no directory")?;
    let original = dossier::verify(&manifest, source, expected)?;
    if original.status != Status::Pass { return Ok(original); }
    std::fs::create_dir(destination).map_err(|e| format!("new reproduction directory: {e}"))?;
    dossier::copy_input(&source.join("inputs"), &destination.join("inputs"))?;
    let results = run_commands(expected, destination)?;
    let mut decision = policy::evaluate(&expected.bindings, &manifest.request.bindings, &expected.requirements, &results);
    compare_results(&manifest.results, &results, &mut decision);
    dossier::write(&destination.join("reproduction.json"), &results)?;
    dossier::write(&destination.join("decision.json"), &decision)?;
    Ok(decision)
}

fn compare_results(original: &[policy::ResultRecord], results: &[policy::ResultRecord], decision: &mut policy::Decision) {
    for old in original {
        match results.iter().find(|r| r.command == old.command) {
            None => { decision.status = Status::Fail; decision.reasons.push(format!("reproduction missing command {}", old.command)); },
            Some(new) => {
                for (field, a, b) in [("exit", format!("{:?}", old.exit), format!("{:?}", new.exit)),
                    ("status", old.status.id().into(), new.status.id().into())] {
                    if a != b { decision.status = Status::Fail; decision.reasons.push(format!("reproduction mismatch {}.{field}: expected {a}, observed {b}", old.command)); }
                }
                if old.observations != new.observations {
                    decision.status = Status::Fail;
                    for (key, a) in &old.observations {
                        if new.observations.get(key) != Some(a) { decision.reasons.push(format!("reproduction mismatch {} observation {key}: expected {a}, observed {:?}", old.command, new.observations.get(key))); }
                    }
                }
                if old.completed != new.completed { decision.status = Status::Fail; decision.reasons.push(format!("reproduction mismatch {}.completed", old.command)); }
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn report_command(count: usize, ids: &[&str]) -> dossier::Command {
        dossier::Command { id: "report".into(), program: "adapter".into(), args: vec![], env: Default::default(), timeout_ms: 100, report: "report.json".into(), observations: vec![], expected_cases: count, report_kind: ReportKind::Requirements, expected_ids: ids.iter().map(|s| s.to_string()).collect() }
    }
    #[test]
    fn dossier_report_rejects_unknown_schema_and_duplicate_case_identities() {
        let root = crate::dossier::tests::Scratch::new(); let path = root.0.join("report.json");
        for value in [serde_json::json!({"schema":"unqualified/999","status":"pass","cases":[{"id":"a","status":"pass","steps_agreed":1,"steps_requested":1}]}),
            serde_json::json!({"schema":"a2-verification-requirements/1","status":"pass","cases":[{"id":"a","status":"pass","steps_agreed":1,"steps_requested":1},{"id":"a","status":"pass","steps_agreed":1,"steps_requested":1}]})] {
            std::fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
            let count = value["cases"].as_array().unwrap().len();
            assert!(report_status(&path, &report_command(count, &["a"])).is_err(), "unqualified/duplicated cases passed");
        }
    }
    #[test]
    fn dossier_conformance_prefix_cannot_be_relabelled_as_another_case() {
        let root = crate::dossier::tests::Scratch::new(); let path = root.0.join("report.json");
        let record = |kind, id: &str| crate::wire2::encode_record(&crate::wire2::Record { kind, id: id.into(), profile: crate::profiles::Profile::ReferenceV1, implementation: String::new(), domain: "arith".into(), pre: crate::wire::Json::Null, input: crate::wire::Json::Null, result: crate::wire::ResultClass::Applied(crate::wire::Json::Obj(vec![])), events: vec![], random: vec![], post: crate::wire::Json::Null });
        assert!(crate::wire2::parse_reply(&record(crate::wire2::Kind::Init, "other.init")).is_ok());
        let report = serde_json::json!({"status":"pass","cases":[{"id":"case", "mode":"trace", "diagnostic":false,"status":"pass","steps_requested":1,"steps_agreed":1,"prefix":[record(crate::wire2::Kind::Init,"other.init"),record(crate::wire2::Kind::Transition,"other.s1")],"divergences":[],"note":null}]});
        std::fs::write(&path, serde_json::to_vec(&report).unwrap()).unwrap();
        let mut command = report_command(1, &["case"]); command.report_kind = ReportKind::Conformance;
        assert!(report_status(&path, &command).is_err(), "unrelated case prefix was accepted under a nominated case ID");
        let mut valid = report;
        valid["cases"][0]["prefix"] = serde_json::json!([record(crate::wire2::Kind::Init,"case.init"),record(crate::wire2::Kind::Transition,"case.s1")]);
        std::fs::write(&path, serde_json::to_vec(&valid).unwrap()).unwrap();
        assert_eq!(report_status(&path, &command).unwrap(), (Status::Pass, true));
    }
    #[test]
    fn dossier_seeded_recipe_cannot_claim_bounded_exhaustive_evidence() {
        let root = crate::dossier::tests::Scratch::new(); let path = root.0.join("report.json");
        let report = serde_json::json!({"recipe":"sample", "generator":"seeded-sequences", "version":1, "seed":"3", "depth":2, "status":"pass", "complete":true, "shards":[{"name":"s", "declared":3, "generated":3, "run":3, "complete":true, "status":"pass", "failing":[], "note":null}]});
        std::fs::write(&path, serde_json::to_vec(&report).unwrap()).unwrap();
        let mut command = report_command(3, &["s"]); command.report_kind = ReportKind::ExhaustiveRecipe;
        assert!(report_status(&path, &command).is_err(), "seeded sample was accepted as exhaustive");
        command.report_kind = ReportKind::SeededRecipe;
        assert_eq!(report_status(&path, &command).unwrap(), (Status::Pass, true));
    }
    #[test]
    fn dossier_reproduction_placeholders_never_default_to_source_paths() {
        let r = Request { schema: dossier::SCHEMA.into(), release: dossier::Input { path: "/old".into(), blake3: "pin".into() },
            inputs: Default::default(), bindings: Default::default(), requirements: vec![], commands: vec![], assumptions: vec![], known_failures: vec![] };
        assert_eq!(expand("{release}", &r, Path::new("/new"), Path::new("/out")).unwrap(), "/new/inputs/release");
        assert!(expand("{input:missing}", &r, Path::new("/new"), Path::new("/out")).is_err());
    }
    #[test]
    fn dossier_completion_rejects_empty_truncated_and_unfinished_reports() {
        let root = crate::dossier::tests::Scratch::new();
        let p = root.0.join("report.json");
        for value in [
            serde_json::json!({"status":"pass","cases":[]}),
            serde_json::json!({"status":"pass","cases":[{"status":"pass","steps_agreed":1,"steps_requested":2}]}),
            serde_json::json!({"status":"pass","complete":false,"shards":[{"status":"pass","complete":false,"run":1,"declared":2}]}),
        ] {
            std::fs::write(&p, serde_json::to_vec(&value).unwrap()).unwrap();
            assert!(report_status(&p, &report_command(1, &["case"])).is_err());
        }
        let pass = serde_json::json!({"schema":"a2-verification-requirements/1","status":"pass","cases":[{"id":"case","status":"pass","steps_agreed":2,"steps_requested":2,"details":[]}]});
        std::fs::write(&p, serde_json::to_vec(&pass).unwrap()).unwrap();
        assert_eq!(report_status(&p, &report_command(1, &["case"])).unwrap(), (Status::Pass, true));
        assert!(!report_status(&p, &report_command(2, &["case"])).unwrap().1);
        assert!(report_status(&p, &report_command(1, &["different-case"])).is_err());
    }
    #[test]
    fn dossier_rerun_diagnoses_exact_semantic_difference() {
        let old = policy::ResultRecord { command: "case".into(), status: Status::Pass, exit: Some(0), completed: true,
            stdout: "timing-a".into(), stderr: "path-a".into(), observations: std::collections::BTreeMap::from([("meta/final_hash".into(), "hash-a".into())]), reason: "completed".into() };
        let mut new = old.clone(); new.stdout = "timing-b".into(); new.stderr = "path-b".into();
        let mut decision = policy::Decision { status: Status::Pass, reasons: vec![] };
        compare_results(&[old.clone()], &[new.clone()], &mut decision);
        assert_eq!(decision.status, Status::Pass);
        new.observations.insert("meta/final_hash".into(), "hash-b".into());
        compare_results(&[old], &[new], &mut decision);
        assert_eq!(decision.status, Status::Fail);
        assert!(decision.reasons.iter().any(|r| r.contains("case observation meta/final_hash: expected hash-a") && r.contains("hash-b")));
    }
    #[test]
    fn dossier_runner_executes_fresh_reports_and_reaps_timeout() {
        let root = crate::dossier::tests::Scratch::new();
        let inputs = root.0.join("inputs"); std::fs::create_dir(&inputs).unwrap();
        let shell = Path::new("/bin/sh").canonicalize().unwrap();
        // BusyBox selects its shell applet by argv[0], so retain that executable name.
        dossier::copy_input(&shell, &inputs.join("sh")).unwrap();
        let mut request = Request { schema: dossier::SCHEMA.into(), release: dossier::Input { path: "unused".into(), blake3: "unused".into() },
            inputs: std::collections::BTreeMap::from([("sh".into(), dossier::Input { path: shell.clone(), blake3: dossier::digest(&shell).unwrap() })]),
            bindings: Default::default(), requirements: vec![], commands: vec![], assumptions: vec![], known_failures: vec![] };
        request.commands.push(dossier::Command { id: "report".into(), program: "sh".into(),
            args: vec!["-c".into(), "printf '%s' '{\"schema\":\"a2-verification-requirements/1\",\"status\":\"pass\",\"cases\":[{\"id\":\"case\",\"status\":\"pass\",\"steps_agreed\":1,\"steps_requested\":1,\"details\":[]}]}' > result.json".into()],
            env: Default::default(), timeout_ms: 5000, report: "result.json".into(), observations: vec![], expected_cases: 1, report_kind: ReportKind::Requirements, expected_ids: vec!["case".into()] });
        request.commands.push(dossier::Command { id: "timeout".into(), program: "sh".into(), args: vec!["-c".into(), "while :; do :; done".into()],
            env: Default::default(), timeout_ms: 20, report: "missing.json".into(), observations: vec![], expected_cases: 1, report_kind: ReportKind::Requirements, expected_ids: vec!["case".into()] });
        let results = run_commands(&request, &root.0).unwrap();
        assert_eq!(results[0].status, Status::Pass, "{results:?}"); assert!(results[0].completed);
        assert_eq!(results[1].status, Status::Inconclusive); assert!(!results[1].completed);
        assert!(results[1].reason.contains("reap=Ok"));
        assert!(root.0.join("runs/report/execution.json").is_file());
    }
}
