use super::catalog::{Gate, ManualTarget, Manifest, ResourceClass, RustCase, Runner, Tier, XtaskCommand};
use super::host::{HostObserver, SamplePosition};
use super::plan::{Plan, PlanStatus};
use super::process::{self, CancellationFlag, CommandSpec, ProcessRecord, ProcessState, TestCounts};
use super::record::{self, CaseRecord, CaseVerdict, PerformanceEvidence, RunSummary, RunVerdict};
use super::resource::ResourceLease;
use super::source::{self, SourceSnapshot};
use super::store::RunDirectory;
use serde_json::Value;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Debug)]
pub struct Execution {
    pub summary: RunSummary,
    pub json_path: String,
    pub exit_success: bool,
}

pub fn run_automatic(
    root: &Path,
    manifest: &Manifest,
    source_before: SourceSnapshot,
    plan: &Plan,
    run_dir: RunDirectory,
    cancellation: &CancellationFlag,
    reproducible_command: String,
) -> Result<Execution, String> {
    let started = Instant::now();
    let temp_dir = ensure_temp_dir(root)?;
    let mut cases = Vec::new();
    let mut preparation_millis = 0u64;
    let mut execution_millis = 0u64;
    let source_at_start = source::snapshot(root, &source_before.changed_paths, Some(&source_before.compared_to))?;
    if source_before != source_at_start {
        let mut summary = RunSummary::from_plan(
            run_dir.id.clone(), plan, source_before, cases, record::run_host_evidence(),
            run_dir.relative.clone(), reproducible_command, 0, 0, elapsed_millis(started),
        );
        summary.source_stable = false;
        summary.verdict = RunVerdict::Incomplete;
        summary.limitation = Some("source or content inputs changed after planning and before execution; no gates were launched".into());
        let bytes = serde_json::to_vec_pretty(&summary).map_err(|error| error.to_string())?;
        run_dir.write_summary(&bytes)?;
        return Ok(Execution { json_path: format!("{}/run.json", run_dir.relative), summary, exit_success: false });
    }
    if plan.status != PlanStatus::Ready {
        let source_after = source::snapshot(root, &source_before.changed_paths, Some(&source_before.compared_to))?;
        let source_stable = source_before == source_after;
        let mut run_host = HostObserver::new();
        run_host.sample(SamplePosition::Before, Some(std::process::id()));
        run_host.sample(SamplePosition::After, Some(std::process::id()));
        let mut summary = RunSummary::from_plan(
            run_dir.id.clone(),
            plan,
            source_before,
            cases,
            run_host.finish(),
            run_dir.relative.clone(),
            reproducible_command,
            0,
            0,
            elapsed_millis(started),
        );
        summary.source_stable = source_stable;
        if !source_stable {
            summary.verdict = RunVerdict::Incomplete;
            summary.limitation = Some("source or content inputs changed while the plan was being recorded".into());
        }
        let bytes = serde_json::to_vec_pretty(&summary).map_err(|error| error.to_string())?;
        run_dir.write_summary(&bytes)?;
        let json_path = format!("{}/run.json", run_dir.relative);
        let exit_success = summary.verdict == RunVerdict::NoChanges && source_stable;
        return Ok(Execution { summary, json_path, exit_success });
    }
    let mut run_host = HostObserver::new();
    run_host.sample(SamplePosition::Before, Some(std::process::id()));
    for selected in &plan.selected {
        let gate = manifest.gates.iter().find(|gate| gate.id == selected.gate_id)
            .ok_or_else(|| format!("selected gate {} is absent from the catalogue", selected.gate_id))?;
        if gate.tier == Tier::Manual || matches!(&gate.runner, Runner::Manual { .. }) {
            return Err(format!("automatic executor refuses manual-only gate {}", gate.id));
        }
        let lease = if matches!(gate.resource_class, ResourceClass::Large | ResourceClass::Exclusive) {
            match ResourceLease::acquire(root, Duration::from_secs(15)) {
                Ok(lease) => Some(lease),
                Err(error) => {
                    cases.push(resource_case(gate, error));
                    continue;
                }
            }
        } else {
            None
        };
        let _lease = lease;
        let gate_cases = execute_gate(root, gate, &source_before, &run_dir, &temp_dir, cancellation)?;
        for case in &gate_cases {
            preparation_millis = preparation_millis.saturating_add(case.preparation_millis);
            execution_millis = execution_millis.saturating_add(case.discovery_millis).saturating_add(case.execution_millis);
        }
        cases.extend(gate_cases);
    }
    let source_after = source::snapshot(root, &source_before.changed_paths, Some(&source_before.compared_to))?;
    let source_stable = source_before == source_after;
    run_host.sample(SamplePosition::After, Some(std::process::id()));
    let teardown_started = Instant::now();
    let mut summary = RunSummary::from_plan(
        run_dir.id.clone(),
        plan,
        source_before,
        cases,
        run_host.finish(),
        run_dir.relative.clone(),
        reproducible_command,
        preparation_millis,
        execution_millis,
        elapsed_millis(started),
    );
    summary.source_stable = source_stable;
    if !source_stable {
        summary.verdict = RunVerdict::Incomplete;
        summary.limitation = Some("source or content inputs changed while the selected gates were running".into());
    }
    let teardown_millis = elapsed_millis(teardown_started);
    summary.overall_teardown_millis = teardown_millis;
    let bytes = serde_json::to_vec_pretty(&summary).map_err(|error| error.to_string())?;
    run_dir.write_summary(&bytes)?;
    let json_path = format!("{}/run.json", run_dir.relative);
    let exit_success = summary.verdict == RunVerdict::Pass || summary.verdict == RunVerdict::NoChanges;
    Ok(Execution { summary, json_path, exit_success })
}

pub fn run_manual(
    root: &Path,
    gate: &Gate,
    source_before: SourceSnapshot,
    run_dir: RunDirectory,
    cancellation: &CancellationFlag,
    reproducible_command: String,
) -> Result<Execution, String> {
    let Runner::Manual { target, command: declared_command } = &gate.runner else {
        return Err(format!("{} is not a manual-only gate", gate.id));
    };
    let started = Instant::now();
    let lease = if *target == ManualTarget::OwnerProcedure {
        None
    } else {
        match ResourceLease::acquire(root, Duration::from_secs(15)) {
            Ok(lease) => Some(lease),
            Err(error) => {
                let plan = manual_plan(gate);
                let mut summary = RunSummary::from_plan(run_dir.id.clone(), &plan, source_before, vec![resource_case(gate, error)], record::run_host_evidence(), run_dir.relative.clone(), reproducible_command, 0, 0, 0);
                summary.tier = Tier::Manual;
                let bytes = serde_json::to_vec_pretty(&summary).map_err(|error| error.to_string())?;
                run_dir.write_summary(&bytes)?;
                return Ok(Execution { json_path: format!("{}/run.json", run_dir.relative), summary, exit_success: false });
            }
        }
    };
    let mut record = CaseRecord {
        id: gate.id.clone(),
        gate_id: gate.id.clone(),
        verdict: CaseVerdict::ManualCompleted,
        fixture: "owner-invoked manual target".into(),
        oracle: "command completion is recorded without claiming qualification".into(),
        scenario: None,
        seed_selection: Vec::new(),
        actor_selection: Vec::new(),
        expected_cases: 0,
        counts: TestCounts::default(),
        profile: None,
        features: Vec::new(),
        selector: None,
        preparation_millis: 0,
        discovery_millis: 0,
        execution_millis: 0,
        teardown_millis: 0,
        executable_path: None,
        executable_hash: None,
        cargo_build_graph_hash: None,
        metadata_package_count: None,
        memory: record::memory_evidence(&[]),
        performance: verification_performance(),
        processes: Vec::new(),
        reason: Some(format!("manual-only: {declared_command}")),
    };
    if let Some(lease) = &lease {
        record.reason = Some(format!("manual-only: {declared_command}; reserved {} after {} ms", lease.path, lease.waited_millis));
    }
    let process_spec = manual_command(root, *target)?;
    let mut summary = if let Some((program, args, env)) = process_spec {
        let (log_path, log_relative) = run_dir.log_path(&gate.id, "manual")?;
        let temp_dir = ensure_temp_dir(root)?;
        let process = process::run(CommandSpec {
            root,
            program: &program,
            args: &args,
            env: &env,
            timeout: Duration::from_secs(6 * 60 * 60),
            log_path: &log_path,
            log_relative: &log_relative,
            temp_dir: &temp_dir,
            cancellation,
            host_observation: true,
        })?;
        record.execution_millis = process.elapsed_millis;
        record.memory = record::memory_evidence(std::slice::from_ref(&process));
        record.verdict = match process.state {
            ProcessState::Succeeded { .. } => CaseVerdict::ManualCompleted,
            ProcessState::Cancelled => CaseVerdict::Cancelled,
            ProcessState::SpawnFailed { .. } => CaseVerdict::Blocked,
            ProcessState::Failed { .. } | ProcessState::TimedOut | ProcessState::OutputLimit | ProcessState::LogFailure { .. } => CaseVerdict::Incomplete,
        };
        record.reason = Some(match &process.state {
            ProcessState::Succeeded { exit_code } => format!("manual command exited {exit_code}; no qualification inferred"),
            ProcessState::Failed { exit_code } => format!("manual command failed with exit code {exit_code:?}"),
            ProcessState::TimedOut => "manual command timed out and its process group was stopped".into(),
            ProcessState::OutputLimit => "manual command exceeded the retained log limit".into(),
            ProcessState::LogFailure { error } => format!("manual command log could not be retained: {error}"),
            ProcessState::Cancelled => "manual command was cancelled and its process group was stopped".into(),
            ProcessState::SpawnFailed { error } => format!("manual command could not start: {error}"),
        });
        record.processes.push(process);
        let plan = manual_plan(gate);
        let mut summary = RunSummary::from_plan(run_dir.id.clone(), &plan, source_before.clone(), vec![record], record::run_host_evidence(), run_dir.relative.clone(), reproducible_command, 0, elapsed_millis(started), 0);
        summary.tier = Tier::Manual;
        if summary.cases.iter().any(|case| case.verdict == CaseVerdict::Cancelled) {
            summary.verdict = RunVerdict::Cancelled;
        } else if summary.cases.iter().any(|case| case.verdict == CaseVerdict::Blocked) {
            summary.verdict = RunVerdict::Blocked;
        } else if summary.cases.iter().any(|case| case.verdict == CaseVerdict::Incomplete) {
            summary.verdict = RunVerdict::Incomplete;
        } else {
            summary.verdict = RunVerdict::ManualOnly;
        }
        summary
    } else {
        record.verdict = CaseVerdict::Blocked;
        record.reason = Some("this owner procedure has no generic executable command; follow the documented owner workflow".into());
        let plan = manual_plan(gate);
        let mut summary = RunSummary::from_plan(run_dir.id.clone(), &plan, source_before.clone(), vec![record], record::run_host_evidence(), run_dir.relative.clone(), reproducible_command, 0, 0, 0);
        summary.tier = Tier::Manual;
        summary.verdict = RunVerdict::Blocked;
        summary
    };
    summary.overall_teardown_millis = elapsed_millis(started);
    let source_after = source::snapshot(root, &source_before.changed_paths, Some(&source_before.compared_to))?;
    summary.source_stable = source_before == source_after;
    if !summary.source_stable {
        summary.verdict = RunVerdict::Incomplete;
        summary.limitation = Some("source or content inputs changed while the manual command was running".into());
    }
    let bytes = serde_json::to_vec_pretty(&summary).map_err(|error| error.to_string())?;
    run_dir.write_summary(&bytes)?;
    Ok(Execution { json_path: format!("{}/run.json", run_dir.relative), exit_success: summary.verdict == RunVerdict::ManualOnly, summary })
}

fn execute_gate(root: &Path, gate: &Gate, source: &SourceSnapshot, run_dir: &RunDirectory, temp_dir: &Path, cancellation: &CancellationFlag) -> Result<Vec<CaseRecord>, String> {
    match &gate.runner {
        Runner::RustTests { cases } => cases.iter().map(|case| execute_rust_case(root, gate, case, run_dir, temp_dir, cancellation)).collect(),
        Runner::Xtask { commands, timeout_seconds } => {
            let executable = std::env::current_exe().map_err(|error| error.to_string())?;
            let executable_hash = process::executable_hash(&executable)?;
            let mut records = Vec::new();
            for command in commands {
                let name = xtask_name(*command);
                let (log_path, log_relative) = run_dir.log_path(&format!("{}-{name}", gate.id), "run")?;
                let args = vec![OsString::from(name)];
                let process = process::run(CommandSpec {
                    root,
                    program: executable.as_os_str(),
                    args: &args,
                    env: &[],
                    timeout: Duration::from_secs(*timeout_seconds),
                    log_path: &log_path,
                    log_relative: &log_relative,
                    temp_dir,
                    cancellation,
                    host_observation: gate.resource_class != ResourceClass::Small,
                })?;
                let verdict = match &process.state {
                    ProcessState::Succeeded { .. } => CaseVerdict::Pass,
                    ProcessState::Failed { .. } => CaseVerdict::Fail,
                    ProcessState::Cancelled => CaseVerdict::Cancelled,
                    ProcessState::SpawnFailed { .. } => CaseVerdict::Blocked,
                    ProcessState::TimedOut | ProcessState::OutputLimit | ProcessState::LogFailure { .. } => CaseVerdict::Incomplete,
                };
                let elapsed = process.elapsed_millis;
                records.push(CaseRecord {
                    id: format!("{}/{name}", gate.id),
                    gate_id: gate.id.clone(),
                    verdict,
                    fixture: "deterministic source scan".into(),
                    oracle: format!("cargo xtask {name} exits successfully"),
                    scenario: None,
                    seed_selection: Vec::new(),
                    actor_selection: Vec::new(),
                    expected_cases: 1,
                    counts: TestCounts {
                        started: usize::from(process.workload_pid.is_some()),
                        completed: usize::from(matches!(&process.state, ProcessState::Succeeded { .. } | ProcessState::Failed { .. })),
                        passed: usize::from(verdict == CaseVerdict::Pass),
                        failed: usize::from(verdict == CaseVerdict::Fail),
                        ignored: 0,
                        unmatched: 0,
                    },
                    profile: None,
                    features: Vec::new(),
                    selector: Some(name.into()),
                    preparation_millis: 0,
                    discovery_millis: 0,
                    execution_millis: elapsed,
                    teardown_millis: 0,
                    executable_path: Some(relative_path(root, &executable)?),
                    executable_hash: Some(executable_hash.clone()),
                    cargo_build_graph_hash: None,
                    metadata_package_count: None,
                    memory: record::memory_evidence(std::slice::from_ref(&process)),
                    performance: verification_performance(),
                    processes: vec![process],
                    reason: None,
                });
            }
            Ok(records)
        }
        Runner::DocumentDiff => Ok(vec![execute_document_check(root, gate, source, run_dir, temp_dir, cancellation)?]),
        Runner::CargoMetadata => Ok(vec![execute_metadata(root, gate, run_dir, temp_dir, cancellation)?]),
        Runner::Manual { .. } => Err(format!("automatic executor refuses manual-only gate {}", gate.id)),
    }
}

fn execute_rust_case(root: &Path, gate: &Gate, case: &RustCase, run_dir: &RunDirectory, temp_dir: &Path, cancellation: &CancellationFlag) -> Result<CaseRecord, String> {
    let mut record = empty_case(gate, case);
    let preparation_started = Instant::now();
    let tree_args = vec![
        OsString::from("tree"), OsString::from("--locked"), OsString::from("--package"), OsString::from(&case.package),
        OsString::from("--all-features"), OsString::from("--edges"), OsString::from("normal,build,dev"),
    ];
    let (tree_log, tree_relative) = run_dir.log_path(&case.id, "build-graph")?;
    let tree = process::run(CommandSpec {
        root,
        program: OsStr::new("cargo"),
        args: &tree_args,
        env: &[],
        timeout: Duration::from_secs(case.prepare_timeout_seconds),
        log_path: &tree_log,
        log_relative: &tree_relative,
        temp_dir,
        cancellation,
        host_observation: gate.resource_class != ResourceClass::Small,
    })?;
    record.processes.push(tree);
    if !process_succeeded(record.processes.last().unwrap()) {
        record.verdict = process_failure_verdict(record.processes.last().unwrap());
        record.reason = Some("Cargo could not resolve the selected package build graph".into());
        record.preparation_millis = elapsed_millis(preparation_started);
        record.memory = record::memory_evidence(&record.processes);
        return Ok(record);
    }
    record.cargo_build_graph_hash = Some(process::executable_hash(&tree_log)?);

    let mut build_args = vec![
        OsString::from("test"), OsString::from("--locked"), OsString::from("--profile"), OsString::from("iteration-test"),
        OsString::from("--jobs"), OsString::from("2"), OsString::from("--all-features"), OsString::from("--package"),
        OsString::from(&case.package),
    ];
    append_target_args(&mut build_args, &case.target)?;
    build_args.push(OsString::from("--no-run"));
    let (build_log, build_relative) = run_dir.log_path(&case.id, "prepare")?;
    let build = process::run(CommandSpec {
        root,
        program: OsStr::new("cargo"),
        args: &build_args,
        env: &[],
        timeout: Duration::from_secs(case.prepare_timeout_seconds),
        log_path: &build_log,
        log_relative: &build_relative,
        temp_dir,
        cancellation,
        host_observation: gate.resource_class != ResourceClass::Small,
    })?;
    let build_success = process_succeeded(&build);
    let build_state = build.state.clone();
    record.processes.push(build);
    if !build_success {
        record.verdict = process_failure_verdict(record.processes.last().unwrap());
        record.reason = Some("the selected test executable did not build".into());
        record.preparation_millis = elapsed_millis(preparation_started);
        record.memory = record::memory_evidence(&record.processes);
        return Ok(record);
    }
    let build_text = read_log(&build_log)?;
    let executable = match process::parse_executable_path(root, &build_text) {
        Ok(path) => path,
        Err(error) => {
            record.verdict = CaseVerdict::Blocked;
            record.reason = Some(error);
            record.preparation_millis = elapsed_millis(preparation_started);
            record.memory = record::memory_evidence(&record.processes);
            return Ok(record);
        }
    };
    record.executable_path = Some(relative_path(root, &executable)?);
    record.executable_hash = Some(process::executable_hash(&executable)?);
    record.preparation_millis = elapsed_millis(preparation_started);

    let discovery_started = Instant::now();
    let (list_log, list_relative) = run_dir.log_path(&case.id, "list")?;
    let list_args = vec![OsString::from("--list")];
    let listing = process::run(CommandSpec {
        root,
        program: executable.as_os_str(),
        args: &list_args,
        env: &[],
        timeout: Duration::from_secs(case.execute_timeout_seconds),
        log_path: &list_log,
        log_relative: &list_relative,
        temp_dir,
        cancellation,
        host_observation: gate.resource_class != ResourceClass::Small,
    })?;
    let listing_ok = process_succeeded(&listing);
    let listing_state = listing.state.clone();
    record.processes.push(listing);
    record.discovery_millis = elapsed_millis(discovery_started);
    if !listing_ok {
        record.verdict = process_failure_verdict(record.processes.last().unwrap());
        record.reason = Some("libtest could not enumerate the required selector".into());
        record.memory = record::memory_evidence(&record.processes);
        return Ok(record);
    }
    let listing_text = read_log(&list_log)?;
    match process::listed_test(&listing_text, &case.selector) {
        Some(process::ListedTest::Runnable) => {}
        Some(process::ListedTest::Ignored) => {
            record.verdict = CaseVerdict::Incomplete;
            record.reason = Some(format!("required selector {} is ignored", case.selector));
            record.counts.ignored = 1;
            record.memory = record::memory_evidence(&record.processes);
            return Ok(record);
        }
        None => {
            record.verdict = CaseVerdict::Incomplete;
            record.reason = Some(format!("required selector {} is missing from the test executable", case.selector));
            record.memory = record::memory_evidence(&record.processes);
            return Ok(record);
        }
    }

    let execution_started = Instant::now();
    let run_args = vec![OsString::from("--exact"), OsString::from(&case.selector), OsString::from("--test-threads=1")];
    let (test_log, test_relative) = run_dir.log_path(&case.id, "execute")?;
    let test_run = process::run(CommandSpec {
        root,
        program: executable.as_os_str(),
        args: &run_args,
        env: &[],
        timeout: Duration::from_secs(case.execute_timeout_seconds),
        log_path: &test_log,
        log_relative: &test_relative,
        temp_dir,
        cancellation,
        host_observation: gate.resource_class != ResourceClass::Small,
    })?;
    let test_run_state = test_run.state.clone();
    record.execution_millis = elapsed_millis(execution_started);
    record.processes.push(test_run);
    let teardown_started = Instant::now();
    let output = read_log(&test_log)?;
    record.counts = process::parse_test_run(&output, &case.selector);
    let expected = record.counts.started == 1
        && record.counts.passed == 1
        && record.counts.failed == 0
        && record.counts.ignored == 0
        && record.counts.unmatched == 0;
    record.verdict = if expected && matches!(test_run_state, ProcessState::Succeeded { .. }) {
        CaseVerdict::Pass
    } else {
        match test_run_state {
            ProcessState::Failed { .. } if record.counts.failed > 0 => CaseVerdict::Fail,
            ProcessState::Failed { .. } => CaseVerdict::Fail,
            ProcessState::SpawnFailed { .. } => CaseVerdict::Blocked,
            ProcessState::Cancelled => CaseVerdict::Cancelled,
            ProcessState::TimedOut | ProcessState::OutputLimit | ProcessState::LogFailure { .. } => CaseVerdict::Incomplete,
            ProcessState::Succeeded { .. } => CaseVerdict::Incomplete,
        }
    };
    if !expected && record.reason.is_none() {
        record.reason = Some(format!(
            "expected one exact pass; started {}, passed {}, failed {}, ignored {}, unmatched {}",
            record.counts.started, record.counts.passed, record.counts.failed, record.counts.ignored, record.counts.unmatched,
        ));
    }
    record.teardown_millis = elapsed_millis(teardown_started);
    record.memory = record::memory_evidence(&record.processes);
    let _ = (build_state, listing_state);
    Ok(record)
}

fn execute_document_check(root: &Path, gate: &Gate, source: &SourceSnapshot, run_dir: &RunDirectory, temp_dir: &Path, cancellation: &CancellationFlag) -> Result<CaseRecord, String> {
    let mut record = CaseRecord {
        id: format!("{}/whitespace", gate.id),
        gate_id: gate.id.clone(),
        verdict: CaseVerdict::Incomplete,
        fixture: "tracked and untracked changed documentation".into(),
        oracle: "git diff --check passes and changed Markdown is UTF-8 without trailing spaces".into(),
        scenario: None,
        seed_selection: Vec::new(),
        actor_selection: Vec::new(),
        expected_cases: 1,
        counts: TestCounts::default(),
        profile: None,
        features: Vec::new(),
        selector: Some("git diff --check".into()),
        preparation_millis: 0,
        discovery_millis: 0,
        execution_millis: 0,
        teardown_millis: 0,
        executable_path: None,
        executable_hash: None,
        cargo_build_graph_hash: None,
        metadata_package_count: None,
        memory: record::memory_evidence(&[]),
        performance: verification_performance(),
        processes: Vec::new(),
        reason: None,
    };
    let (log_path, log_relative) = run_dir.log_path(&gate.id, "diff-check")?;
    let args = vec![OsString::from("diff"), OsString::from("--check"), OsString::from("--"), OsString::from("docs"), OsString::from("AGENTS.md"), OsString::from("README.md"), OsString::from("aincrad2-tiered-verification-performance-campaign.md")];
    let process = process::run(CommandSpec {
        root,
        program: OsStr::new("git"),
        args: &args,
        env: &[],
        timeout: Duration::from_secs(30),
        log_path: &log_path,
        log_relative: &log_relative,
        temp_dir,
        cancellation,
        host_observation: false,
    })?;
    let command_success = process_succeeded(&process);
    let command_state = process.state.clone();
    record.execution_millis = process.elapsed_millis;
    record.processes.push(process);
    let mut text_errors = Vec::new();
    for path in &source.changed_paths {
        if !is_markdown_path(path) {
            continue;
        }
        match read_markdown(root, path) {
            Ok(Some(contents)) => {
                for (line_number, line) in contents.lines().enumerate() {
                    if line.ends_with(' ') || line.ends_with('\t') {
                        text_errors.push(format!("{path}:{}: trailing whitespace", line_number + 1));
                    }
                }
            }
            Ok(None) => {}
            Err(error) => text_errors.push(error),
        }
    }
    let command_completed = matches!(command_state, ProcessState::Succeeded { .. } | ProcessState::Failed { .. });
    let command_failed = matches!(command_state, ProcessState::Failed { .. });
    record.counts = TestCounts {
        started: usize::from(record.processes[0].workload_pid.is_some()),
        completed: usize::from(command_completed),
        passed: usize::from(command_success && text_errors.is_empty()),
        failed: usize::from(command_failed || !text_errors.is_empty()),
        ignored: 0,
        unmatched: 0,
    };
    record.verdict = if command_success && text_errors.is_empty() {
        CaseVerdict::Pass
    } else if matches!(command_state, ProcessState::Cancelled) {
        CaseVerdict::Cancelled
    } else if matches!(command_state, ProcessState::SpawnFailed { .. }) {
        CaseVerdict::Blocked
    } else if matches!(command_state, ProcessState::TimedOut | ProcessState::OutputLimit | ProcessState::LogFailure { .. }) {
        CaseVerdict::Incomplete
    } else {
        CaseVerdict::Fail
    };
    if !text_errors.is_empty() {
        record.reason = Some(text_errors.join("\n"));
    }
    record.memory = record::memory_evidence(&record.processes);
    Ok(record)
}

fn execute_metadata(root: &Path, gate: &Gate, run_dir: &RunDirectory, temp_dir: &Path, cancellation: &CancellationFlag) -> Result<CaseRecord, String> {
    let mut record = CaseRecord {
        id: format!("{}/cargo-metadata", gate.id),
        gate_id: gate.id.clone(),
        verdict: CaseVerdict::Incomplete,
        fixture: "locked workspace package resolution".into(),
        oracle: "cargo metadata returns a resolved package and node graph".into(),
        scenario: None,
        seed_selection: Vec::new(),
        actor_selection: Vec::new(),
        expected_cases: 1,
        counts: TestCounts::default(),
        profile: None,
        features: vec!["workspace-default".into()],
        selector: Some("cargo metadata --locked --format-version 1".into()),
        preparation_millis: 0,
        discovery_millis: 0,
        execution_millis: 0,
        teardown_millis: 0,
        executable_path: None,
        executable_hash: None,
        cargo_build_graph_hash: None,
        metadata_package_count: None,
        memory: record::memory_evidence(&[]),
        performance: verification_performance(),
        processes: Vec::new(),
        reason: None,
    };
    let args = vec![OsString::from("metadata"), OsString::from("--locked"), OsString::from("--format-version"), OsString::from("1")];
    let (log_path, log_relative) = run_dir.log_path(&gate.id, "metadata")?;
    let process = process::run(CommandSpec {
        root,
        program: OsStr::new("cargo"),
        args: &args,
        env: &[],
        timeout: Duration::from_secs(120),
        log_path: &log_path,
        log_relative: &log_relative,
        temp_dir,
        cancellation,
        host_observation: false,
    })?;
    let state = process.state.clone();
    record.execution_millis = process.elapsed_millis;
    record.counts.started = usize::from(process.workload_pid.is_some());
    record.counts.completed = usize::from(matches!(&state, ProcessState::Succeeded { .. } | ProcessState::Failed { .. }));
    record.processes.push(process);
    if !process_succeeded(record.processes.last().unwrap()) {
        record.verdict = process_failure_verdict(record.processes.last().unwrap());
        record.counts.failed = usize::from(matches!(&state, ProcessState::Failed { .. }));
        record.reason = Some("Cargo metadata could not resolve the workspace".into());
        record.memory = record::memory_evidence(&record.processes);
        return Ok(record);
    }
    let bytes = match fs::read(&log_path) {
        Ok(bytes) => bytes,
        Err(error) => {
            record.verdict = CaseVerdict::Incomplete;
            record.reason = Some(format!("Cargo metadata output could not be read: {error}"));
            record.memory = record::memory_evidence(&record.processes);
            return Ok(record);
        }
    };
    let value: Value = match serde_json::from_slice(&bytes) {
        Ok(value) => value,
        Err(error) => {
            record.verdict = CaseVerdict::Incomplete;
            record.reason = Some(format!("Cargo metadata returned invalid JSON: {error}"));
            record.memory = record::memory_evidence(&record.processes);
            return Ok(record);
        }
    };
    let Some(packages) = value.get("packages").and_then(Value::as_array) else {
        record.verdict = CaseVerdict::Incomplete;
        record.reason = Some("Cargo metadata omitted packages".into());
        record.memory = record::memory_evidence(&record.processes);
        return Ok(record);
    };
    let Some(nodes) = value.get("resolve").and_then(|resolve| resolve.get("nodes")).and_then(Value::as_array) else {
        record.verdict = CaseVerdict::Incomplete;
        record.reason = Some("Cargo metadata omitted the resolved dependency graph".into());
        record.memory = record::memory_evidence(&record.processes);
        return Ok(record);
    };
    if packages.is_empty() || nodes.is_empty() {
        record.verdict = CaseVerdict::Incomplete;
        record.reason = Some("Cargo metadata returned an empty workspace graph".into());
    } else {
        record.verdict = CaseVerdict::Pass;
        record.counts.passed = 1;
        record.metadata_package_count = Some(packages.len());
        record.cargo_build_graph_hash = Some(blake3::hash(&bytes).to_hex().to_string());
    }
    if matches!(state, ProcessState::Cancelled) {
        record.verdict = CaseVerdict::Cancelled;
    }
    record.memory = record::memory_evidence(&record.processes);
    Ok(record)
}

fn manual_plan(gate: &Gate) -> Plan {
    Plan {
        status: PlanStatus::Ready,
        tier: Tier::Manual,
        changed_paths: Vec::new(),
        uncovered_paths: Vec::new(),
        selected: vec![super::plan::Selection { gate_id: gate.id.clone(), reasons: vec!["direct owner invocation".into()] }],
        omitted_manual: Vec::new(),
        deferred_gates: Vec::new(),
        unrun_change_sentinels: Vec::new(),
    }
}

fn manual_command(_root: &Path, target: ManualTarget) -> Result<Option<(OsString, Vec<OsString>, Vec<(&'static str, &'static str)>)>, String> {
    let make = |args: &[&str]| Some((OsString::from("make"), args.iter().map(OsString::from).collect(), Vec::new()));
    Ok(match target {
        ManualTarget::MakeQuick => make(&["quick"]),
        ManualTarget::MakeTest => make(&["test"]),
        ManualTarget::MakeCi => make(&["ci"]),
        ManualTarget::MakeDeterminism => make(&["determinism"]),
        ManualTarget::MakeProbe => make(&["probe"]),
        ManualTarget::MakeExercise => make(&["exercise"]),
        ManualTarget::MakeRefs => make(&["refs"]),
        ManualTarget::FullBattleCheck => make(&["FULL=1", "battle-check"]),
        ManualTarget::OwnerProcedure => None,
    }.map(|(program, args, env)| (program, args, env)))
}

fn empty_case(gate: &Gate, case: &RustCase) -> CaseRecord {
    CaseRecord {
        id: case.id.clone(),
        gate_id: gate.id.clone(),
        verdict: CaseVerdict::Incomplete,
        fixture: case.fixture.clone(),
        oracle: case.oracle.clone(),
        scenario: case.scenario.clone(),
        seed_selection: case.seed_selection.clone(),
        actor_selection: case.actor_selection.clone(),
        expected_cases: 1,
        counts: TestCounts::default(),
        profile: Some("iteration-test".into()),
        features: vec!["all".into()],
        selector: Some(case.selector.clone()),
        preparation_millis: 0,
        discovery_millis: 0,
        execution_millis: 0,
        teardown_millis: 0,
        executable_path: None,
        executable_hash: None,
        cargo_build_graph_hash: None,
        metadata_package_count: None,
        memory: record::memory_evidence(&[]),
        performance: verification_performance(),
        processes: Vec::new(),
        reason: None,
    }
}

fn resource_case(gate: &Gate, reason: String) -> CaseRecord {
    let deferred = reason.starts_with("DEFERRED:");
    CaseRecord {
        id: format!("{}/resource", gate.id),
        gate_id: gate.id.clone(),
        verdict: if deferred { CaseVerdict::Deferred } else { CaseVerdict::Blocked },
        fixture: "exclusive performance resource".into(),
        oracle: "required resource reservation is acquired before execution".into(),
        scenario: None,
        seed_selection: Vec::new(),
        actor_selection: Vec::new(),
        expected_cases: 1,
        counts: TestCounts::default(),
        profile: None,
        features: Vec::new(),
        selector: None,
        preparation_millis: 0,
        discovery_millis: 0,
        execution_millis: 0,
        teardown_millis: 0,
        executable_path: None,
        executable_hash: None,
        cargo_build_graph_hash: None,
        metadata_package_count: None,
        memory: record::memory_evidence(&[]),
        performance: verification_performance(),
        processes: Vec::new(),
        reason: Some(reason.strip_prefix("DEFERRED:").unwrap_or(&reason).trim().to_owned()),
    }
}

fn process_succeeded(process: &ProcessRecord) -> bool {
    matches!(process.state, ProcessState::Succeeded { .. })
}

fn process_failure_verdict(process: &ProcessRecord) -> CaseVerdict {
    match process.state {
        ProcessState::Succeeded { .. } => CaseVerdict::Pass,
        ProcessState::Failed { .. } => CaseVerdict::Fail,
        ProcessState::Cancelled => CaseVerdict::Cancelled,
        ProcessState::SpawnFailed { .. } => CaseVerdict::Blocked,
            ProcessState::TimedOut | ProcessState::OutputLimit | ProcessState::LogFailure { .. } => CaseVerdict::Incomplete,
    }
}

fn verification_performance() -> PerformanceEvidence {
    PerformanceEvidence {
        measurement_kind: "verification-command-duration".into(),
        unit: "milliseconds".into(),
        scope: "one bounded child process; monitored resource classes add host-sampling overhead".into(),
        timing_classification: "not-a-performance-claim".into(),
        baseline_identity: None,
        paired_samples: Vec::new(),
        threshold: None,
        raw_sample_path: None,
    }
}

fn append_target_args(args: &mut Vec<OsString>, target: &str) -> Result<(), String> {
    if target == "lib" {
        args.push(OsString::from("--lib"));
        Ok(())
    } else if let Some(name) = target.strip_prefix("bin:") {
        args.push(OsString::from("--bin"));
        args.push(OsString::from(name));
        Ok(())
    } else {
        Err(format!("unsupported Cargo test target {target:?}"))
    }
}

fn xtask_name(command: XtaskCommand) -> &'static str {
    match command {
        XtaskCommand::LintFloats => "lint-floats",
        XtaskCommand::LintBanned => "lint-banned",
    }
}

fn read_log(path: &Path) -> Result<String, String> {
    let metadata = fs::symlink_metadata(path).map_err(|error| format!("{}: {error}", path.display()))?;
    if metadata.file_type().is_symlink() || !metadata.is_file() || metadata.len() > 16 * 1024 * 1024 {
        return Err(format!("log is not a bounded regular file: {}", path.display()));
    }
    let bytes = fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
    String::from_utf8(bytes).map_err(|_| format!("command log is not UTF-8: {}", path.display()))
}

fn relative_path(root: &Path, path: &Path) -> Result<String, String> {
    let relative = path.strip_prefix(root).map_err(|_| format!("artifact path is outside the workspace: {}", path.display()))?;
    relative.to_str().map(str::to_owned).ok_or_else(|| "non-UTF-8 artifact path cannot be recorded".into())
}

fn is_markdown_path(path: &str) -> bool {
    path.ends_with(".md")
}

fn read_markdown(root: &Path, relative: &str) -> Result<Option<String>, String> {
    source::validate_repo_path(relative)?;
    let path = root.join(relative);
    let metadata = match fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() || metadata.len() > 4 * 1024 * 1024 {
        return Err(format!("changed Markdown is not a bounded regular file: {}", path.display()));
    }
    let bytes = fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    String::from_utf8(bytes).map(Some).map_err(|_| format!("changed Markdown is not UTF-8: {relative}"))
}

fn ensure_temp_dir(root: &Path) -> Result<PathBuf, String> {
    let path = root.join(".work/tmp");
    match fs::symlink_metadata(&path) {
        Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => Ok(path),
        Ok(_) => Err(format!("temporary directory is not a real directory: {}", path.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir_all(&path).map_err(|error| format!("{}: {error}", path.display()))?;
            let metadata = fs::symlink_metadata(&path).map_err(|error| error.to_string())?;
            if metadata.is_dir() && !metadata.file_type().is_symlink() { Ok(path) } else { Err(format!("temporary directory is not a real directory: {}", path.display())) }
        }
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

fn elapsed_millis(started: Instant) -> u64 {
    started.elapsed().as_millis().min(u128::from(u64::MAX)) as u64
}
