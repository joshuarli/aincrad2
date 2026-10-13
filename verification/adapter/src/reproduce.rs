//! Independent replay from retained immutable inputs. Reports diagnose exact command,
//! exit and byte differences; a copied old success is never a reproduction.

use std::path::Path;
use std::process::{Command, Stdio};
#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::time::{Duration, Instant};
use crate::{dossier::{self, Manifest, Request}, evidence, policy, status::Status};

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

pub(crate) fn report_status(path: &Path, expected_cases: usize) -> Result<(Status, bool), String> {
    let report: serde_json::Value = dossier::load(path)?;
    if report.get("schema").and_then(|v| v.as_str()) == Some("a2-verification-info/1") {
        let cases = report["cases"].as_array().ok_or("information report missing cases")?;
        let mut ids = std::collections::BTreeSet::new();
        let mut statuses = Vec::new();
        for case in cases {
            let id = case["id"].as_str().ok_or("information case missing identity")?;
            if !ids.insert(id) { return Err("duplicate information case".into()); }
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
        report.get("complete").and_then(|v| v.as_bool()) == Some(true) && !shards.is_empty()
            && shards.iter().try_fold(0u64, |sum, s| sum.checked_add(s["declared"].as_u64()?)) == Some(expected_cases as u64)
            && shards.iter().all(|s| s["complete"] == true && s["run"] == s["declared"] && s["run"].as_u64().is_some_and(|n| n > 0) && s["status"] == "pass")
    } else if let Some(cases) = report.get("cases").and_then(|v| v.as_array()) {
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
                                match report_status(&output.join(&recipe.report), recipe.expected_cases) {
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
            result.observations.insert(format!("report:{}", recipe.report), dossier::digest(&output.join(&recipe.report))?);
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
            assert!(!report_status(&p, 1).unwrap().1);
        }
        let pass = serde_json::json!({"status":"pass","cases":[{"status":"pass","steps_agreed":2,"steps_requested":2}]});
        std::fs::write(&p, serde_json::to_vec(&pass).unwrap()).unwrap();
        assert_eq!(report_status(&p, 1).unwrap(), (Status::Pass, true));
        assert!(!report_status(&p, 2).unwrap().1);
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
            args: vec!["-c".into(), "printf '%s' '{\"status\":\"pass\",\"cases\":[{\"status\":\"pass\",\"steps_agreed\":1,\"steps_requested\":1}]}' > result.json".into()],
            env: Default::default(), timeout_ms: 5000, report: "result.json".into(), observations: vec![], expected_cases: 1 });
        request.commands.push(dossier::Command { id: "timeout".into(), program: "sh".into(), args: vec!["-c".into(), "while :; do :; done".into()],
            env: Default::default(), timeout_ms: 20, report: "missing.json".into(), observations: vec![], expected_cases: 1 });
        let results = run_commands(&request, &root.0).unwrap();
        assert_eq!(results[0].status, Status::Pass, "{results:?}"); assert!(results[0].completed);
        assert_eq!(results[1].status, Status::Inconclusive); assert!(!results[1].completed);
        assert!(results[1].reason.contains("reap=Ok"));
        assert!(root.0.join("runs/report/execution.json").is_file());
    }
}
