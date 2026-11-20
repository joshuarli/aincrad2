use super::catalog::{BenchContent, Gate, ManualTarget, Manifest, PythonSuite, ResourceClass, RustCase, Runner, Tier, XtaskCommand};
use super::host::{HostObserver, SamplePosition};
use super::plan::{ModuleTest, Plan, PlanStatus, TargetScope};
use super::process::{self, CancellationFlag, CommandSpec, ProcessRecord, ProcessState, TestCounts};
use super::record::{self, CaseRecord, CaseVerdict, PerformanceEvidence, RunSummary, RunVerdict, WorkEvidence};
use super::resource::ResourceLease;
use super::source::{self, SourceSnapshot};
use super::store::RunDirectory;
use serde_json::Value;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const WORLDLAB_BENCH_FEATURES: [&str; 3] = ["authoring", "allocation-audit", "memory-audit"];
const WORLDLAB_BENCH_CASE_ID: &str = "worldlab/fixed-work-signals";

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
    for module in &plan.module_tests {
        let case = execute_module_case(root, module, &run_dir, &temp_dir, cancellation)?;
        preparation_millis = preparation_millis.saturating_add(case.preparation_millis);
        execution_millis = execution_millis.saturating_add(case.execution_millis);
        cases.push(case);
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
        fixture: "manual target".into(),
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
        work: None,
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
                    work: None,
                    performance: verification_performance(),
                    processes: vec![process],
                    reason: None,
                });
            }
            Ok(records)
        }
        Runner::PythonTests { suite, timeout_seconds } => Ok(vec![execute_python_tests(root, gate, *suite, *timeout_seconds, run_dir, temp_dir, cancellation)?]),
        Runner::WorldlabBench { content, players, day_cap, prepare_timeout_seconds, execute_timeout_seconds } => {
            Ok(vec![execute_worldlab_bench(
                root,
                gate,
                content,
                players.get(),
                day_cap.get(),
                prepare_timeout_seconds.get(),
                execute_timeout_seconds.get(),
                run_dir,
                temp_dir,
                cancellation,
            )?])
        }
        Runner::DocumentDiff => Ok(vec![execute_document_check(root, gate, source, run_dir, temp_dir, cancellation)?]),
        Runner::CargoMetadata => Ok(vec![execute_metadata(root, gate, run_dir, temp_dir, cancellation)?]),
        Runner::Manual { .. } => Err(format!("automatic executor refuses manual-only gate {}", gate.id)),
    }
}

fn execute_worldlab_bench(
    root: &Path,
    gate: &Gate,
    content: &BenchContent,
    players: u16,
    day_cap: u32,
    prepare_timeout_seconds: u64,
    execute_timeout_seconds: u64,
    run_dir: &RunDirectory,
    temp_dir: &Path,
    cancellation: &CancellationFlag,
) -> Result<CaseRecord, String> {
    let content_path = match content {
        BenchContent::Shipped => "content",
    };
    let raw_sample_path = format!("{}/worldlab-bench.json", run_dir.relative);
    let raw_sample_absolute = run_dir.path.join("worldlab-bench.json");
    let features = WORLDLAB_BENCH_FEATURES.join(",");
    let mut record = CaseRecord {
        id: WORLDLAB_BENCH_CASE_ID.into(),
        gate_id: gate.id.clone(),
        verdict: CaseVerdict::Incomplete,
        fixture: format!("shipped content, seed 42, {players} native players, {day_cap}-day cap"),
        oracle: "the fixed run preserves a valid world hash and emits owned-state, allocation, snapshot, and chronicle metrics".into(),
        scenario: Some("fixed deterministic work-signal sample".into()),
        seed_selection: vec![42],
        actor_selection: Vec::new(),
        expected_cases: 1,
        counts: TestCounts::default(),
        profile: Some("iteration".into()),
        features: WORLDLAB_BENCH_FEATURES.iter().map(|feature| (*feature).into()).collect(),
        selector: Some("worldlab bench".into()),
        preparation_millis: 0,
        discovery_millis: 0,
        execution_millis: 0,
        teardown_millis: 0,
        executable_path: None,
        executable_hash: None,
        cargo_build_graph_hash: None,
        metadata_package_count: None,
        memory: record::memory_evidence(&[]),
        work: None,
        performance: PerformanceEvidence {
            measurement_kind: "deterministic-work".into(),
            unit: "existing worldlab metric fields".into(),
            scope: format!("seed 42, {players} native players, {day_cap}-day cap, iteration profile, allocation and memory audit enabled; elapsed timing is diagnostic"),
            timing_classification: "instrumented timing is not a performance claim".into(),
            baseline_identity: None,
            paired_samples: Vec::new(),
            threshold: None,
            raw_sample_path: Some(raw_sample_path.clone()),
        },
        processes: Vec::new(),
        reason: None,
    };

    let preparation_started = Instant::now();
    let tree_args = vec![
        OsString::from("tree"),
        OsString::from("--locked"),
        OsString::from("--package"),
        OsString::from("a2-worldlab"),
        OsString::from("--no-default-features"),
        OsString::from("--features"),
        OsString::from(&features),
        OsString::from("--edges"),
        OsString::from("normal,build"),
    ];
    let (tree_log, tree_relative) = run_dir.log_path(WORLDLAB_BENCH_CASE_ID, "build-graph")?;
    let tree = process::run(CommandSpec {
        root,
        program: OsStr::new("cargo"),
        args: &tree_args,
        env: &[],
        timeout: Duration::from_secs(prepare_timeout_seconds),
        log_path: &tree_log,
        log_relative: &tree_relative,
        temp_dir,
        cancellation,
        host_observation: true,
    })?;
    if !process_succeeded(&tree) {
        record_blocked_preparation(&mut record, tree, "Cargo could not resolve the worldlab measurement build graph");
        record.preparation_millis = elapsed_millis(preparation_started);
        return Ok(record);
    }
    record.cargo_build_graph_hash = Some(process::executable_hash(&tree_log)?);
    record.processes.push(tree);

    let build_args = vec![
        OsString::from("build"),
        OsString::from("--locked"),
        OsString::from("--profile"),
        OsString::from("iteration"),
        OsString::from("--jobs"),
        OsString::from("2"),
        OsString::from("--package"),
        OsString::from("a2-worldlab"),
        OsString::from("--no-default-features"),
        OsString::from("--features"),
        OsString::from(&features),
        OsString::from("--bin"),
        OsString::from("worldlab"),
        OsString::from("--message-format=json-render-diagnostics"),
    ];
    let (build_log, build_relative) = run_dir.log_path(WORLDLAB_BENCH_CASE_ID, "prepare")?;
    let build = process::run(CommandSpec {
        root,
        program: OsStr::new("cargo"),
        args: &build_args,
        env: &[],
        timeout: Duration::from_secs(prepare_timeout_seconds),
        log_path: &build_log,
        log_relative: &build_relative,
        temp_dir,
        cancellation,
        host_observation: true,
    })?;
    if !process_succeeded(&build) {
        record_blocked_preparation(&mut record, build, "the worldlab measurement binary did not build");
        record.preparation_millis = elapsed_millis(preparation_started);
        return Ok(record);
    }
    let build_text = read_log(&build_log)?;
    let executable = match parse_cargo_executable(root, &build_text) {
        Ok(path) => path,
        Err(error) => {
            record.verdict = CaseVerdict::Blocked;
            record.reason = Some(error);
            record.processes.push(build);
            record.preparation_millis = elapsed_millis(preparation_started);
            record.memory = record::memory_evidence(&record.processes);
            return Ok(record);
        }
    };
    record.executable_path = Some(relative_path(root, &executable)?);
    record.executable_hash = Some(process::executable_hash(&executable)?);
    record.processes.push(build);
    record.preparation_millis = elapsed_millis(preparation_started);

    let run_args = vec![
        OsString::from("bench"),
        OsString::from("--players"),
        OsString::from(players.to_string()),
        OsString::from("--content"),
        OsString::from(content_path),
        OsString::from("--day-cap"),
        OsString::from(day_cap.to_string()),
        OsString::from("-o"),
        OsString::from(&raw_sample_path),
    ];
    let (run_log, run_relative) = run_dir.log_path(WORLDLAB_BENCH_CASE_ID, "execute")?;
    let run_started = Instant::now();
    let run = process::run(CommandSpec {
        root,
        program: executable.as_os_str(),
        args: &run_args,
        env: &[("A2_WORKERS", "1")],
        timeout: Duration::from_secs(execute_timeout_seconds),
        log_path: &run_log,
        log_relative: &run_relative,
        temp_dir,
        cancellation,
        host_observation: true,
    })?;
    record.execution_millis = elapsed_millis(run_started);
    let run_state = run.state.clone();
    record.counts.started = usize::from(run.workload_pid.is_some());
    record.counts.completed = usize::from(matches!(&run_state, ProcessState::Succeeded { .. } | ProcessState::Failed { .. }));
    record.counts.failed = usize::from(matches!(&run_state, ProcessState::Failed { .. }));
    record.processes.push(run);
    if !matches!(&run_state, ProcessState::Succeeded { .. }) {
        record.verdict = process_failure_verdict(record.processes.last().expect("worldlab process was retained"));
        record.reason = Some("worldlab did not complete the fixed work-signal scenario".into());
        record.memory = record::memory_evidence(&record.processes);
        return Ok(record);
    }

    let raw = match read_bounded_artifact(&raw_sample_absolute, 16 * 1024 * 1024) {
        Ok(bytes) => bytes,
        Err(error) => {
            record.verdict = CaseVerdict::Incomplete;
            record.counts.unmatched = 1;
            record.reason = Some(error);
            record.memory = record::memory_evidence(&record.processes);
            return Ok(record);
        }
    };
    let work = match parse_worldlab_bench(&raw, players, day_cap) {
        Ok(work) => work,
        Err(error) => {
            record.verdict = CaseVerdict::Incomplete;
            record.counts.unmatched = 1;
            record.reason = Some(error);
            record.memory = record::memory_evidence(&record.processes);
            return Ok(record);
        }
    };
    if record.executable_hash.as_deref() != Some(work.code_identity.as_str()) {
        record.verdict = CaseVerdict::Incomplete;
        record.counts.unmatched = 1;
        record.reason = Some("worldlab output executable identity differs from the built binary".into());
        record.memory = record::memory_evidence(&record.processes);
        return Ok(record);
    }
    record.counts.passed = 1;
    record.verdict = CaseVerdict::Pass;
    let state_bytes = required_work_metric(&work.metrics, "peak_allocation_bound_bytes")?;
    let state_bytes_per_player = state_bytes.div_ceil(u64::from(work.players));
    let mut work = work;
    work.metrics.insert("state_bytes_per_player".into(), i64::try_from(state_bytes_per_player).map_err(|_| "per-player state bound exceeds the work metric range")?);
    record.memory = record::memory_evidence_with_work(
        std::slice::from_ref(record.processes.last().expect("worldlab workload process was retained")),
        Some(state_bytes),
        Some(required_work_metric(&work.metrics, "allocation.total.bytes")?),
        Some(required_work_metric(&work.metrics, "chronicle_storage_bytes")?),
    );
    record.work = Some(work);
    Ok(record)
}

fn record_blocked_preparation(record: &mut CaseRecord, process: ProcessRecord, reason: &str) {
    record.verdict = match &process.state {
        ProcessState::Cancelled => CaseVerdict::Cancelled,
        ProcessState::TimedOut | ProcessState::OutputLimit | ProcessState::LogFailure { .. } => CaseVerdict::Incomplete,
        ProcessState::Succeeded { .. } => CaseVerdict::Incomplete,
        ProcessState::Failed { .. } | ProcessState::SpawnFailed { .. } => CaseVerdict::Blocked,
    };
    record.reason = Some(reason.into());
    record.processes.push(process);
    record.memory = record::memory_evidence(&record.processes);
}

#[derive(Debug, Deserialize)]
struct WorldlabBenchRow {
    code: String,
    content_pack_fingerprint: String,
    battle_content_fingerprint: String,
    target: String,
    seed: u64,
    players: u16,
    day_cap: u32,
    elapsed_micros: u64,
    final_hash: String,
    allocation_audit: bool,
    memory_audit: bool,
    metrics: WorldlabBenchMetrics,
}

#[derive(Debug, Deserialize)]
struct WorldlabBenchMetrics {
    values: BTreeMap<String, i64>,
    unavailable: Vec<String>,
}

fn parse_worldlab_bench(bytes: &[u8], players: u16, day_cap: u32) -> Result<WorkEvidence, String> {
    let rows: Vec<WorldlabBenchRow> = serde_json::from_slice(bytes).map_err(|error| format!("worldlab bench output is invalid JSON: {error}"))?;
    if rows.len() != 1 {
        return Err(format!("worldlab bench produced {} rows for one requested population", rows.len()));
    }
    let row = rows.into_iter().next().expect("one benchmark row was checked");
    if row.target != "native" || row.seed != 42 || row.players != players || row.day_cap != day_cap {
        return Err("worldlab bench output does not match the requested target, seed, population, and day cap".into());
    }
    if !valid_digest(&row.code) || !valid_digest(&row.content_pack_fingerprint) || !valid_digest(&row.battle_content_fingerprint) || !valid_digest(&row.final_hash) {
        return Err("worldlab bench output has an invalid executable, pack, or final-world digest".into());
    }
    if !row.allocation_audit || !row.memory_audit {
        return Err("worldlab bench did not enable both allocation and memory audits".into());
    }
    let row_elapsed = i64::try_from(row.elapsed_micros).map_err(|_| "worldlab elapsed time exceeds the work metric range")?;
    if row.metrics.values.get("elapsed_micros") != Some(&row_elapsed) {
        return Err("worldlab elapsed metric disagrees with the bench row".into());
    }
    if row.metrics.unavailable.iter().any(|name| row.metrics.values.contains_key(name)) {
        return Err("worldlab bench reports a metric as both available and unavailable".into());
    }
    if row.metrics.values.get("players") != Some(&i64::from(players))
        || row.metrics.values.get("day") != Some(&i64::from(day_cap))
    {
        return Err("worldlab bench did not complete the requested population and day boundary".into());
    }
    if required_work_metric(&row.metrics.values, "decision_count")? == 0 {
        return Err("worldlab bench completed no decisions".into());
    }
    for key in [
        "decision_count",
        "peak_allocation_bound_bytes",
        "allocation.total.bytes",
        "allocation.total.requests",
        "snapshot_bytes",
        "chronicle_storage_bytes",
        "chronicle_storage_bytes_per_player_day",
    ] {
        required_work_metric(&row.metrics.values, key)?;
    }
    let mut metrics = row.metrics.values;
    metrics.insert("bench.elapsed_micros".into(), row_elapsed);
    Ok(WorkEvidence {
        code_identity: row.code,
        content_pack_fingerprint: row.content_pack_fingerprint,
        battle_content_fingerprint: row.battle_content_fingerprint,
        final_hash: row.final_hash,
        target: row.target,
        seed: row.seed,
        players: row.players,
        day_cap: row.day_cap,
        measurement_scope: "shipped content; one seed; one native population; allocation-audit and memory-audit enabled; elapsed timing diagnostic only".into(),
        metrics,
        unavailable_metrics: row.metrics.unavailable,
    })
}

fn required_work_metric(metrics: &BTreeMap<String, i64>, name: &str) -> Result<u64, String> {
    let value = metrics.get(name).ok_or_else(|| format!("worldlab bench omitted required work metric {name}"))?;
    u64::try_from(*value).map_err(|_| format!("worldlab bench reported a negative work metric {name}"))
}

fn valid_digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
}

fn parse_cargo_executable(root: &Path, output: &str) -> Result<PathBuf, String> {
    let mut executables = Vec::new();
    for line in output.lines() {
        let Ok(message) = serde_json::from_str::<Value>(line) else { continue };
        if message.get("reason").and_then(Value::as_str) != Some("compiler-artifact")
            || message.get("target").and_then(|target| target.get("name")).and_then(Value::as_str) != Some("worldlab")
            || !message.get("target").and_then(|target| target.get("kind")).and_then(Value::as_array)
                .is_some_and(|kinds| kinds.iter().any(|kind| kind.as_str() == Some("bin")))
        {
            continue;
        }
        let executable = message.get("executable").and_then(Value::as_str)
            .ok_or("Cargo reported the worldlab binary without its executable path")?;
        let executable = Path::new(executable);
        executables.push(if executable.is_absolute() { executable.to_path_buf() } else { root.join(executable) });
    }
    if executables.len() != 1 {
        return Err(format!("Cargo reported {} worldlab binary artifacts; expected exactly one", executables.len()));
    }
    let path = executables.into_iter().next().expect("one cargo artifact was checked");
    let metadata = fs::symlink_metadata(&path).map_err(|error| format!("required worldlab executable {} is missing: {error}", path.display()))?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(format!("required worldlab executable is not a regular file: {}", path.display()));
    }
    Ok(path)
}

fn read_bounded_artifact(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let metadata = fs::symlink_metadata(path).map_err(|error| format!("{}: {error}", path.display()))?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(format!("worldlab bench output is not a regular file: {}", path.display()));
    }
    if metadata.len() > limit {
        return Err(format!("worldlab bench output exceeds the {limit}-byte retention limit"));
    }
    fs::read(path).map_err(|error| format!("{}: {error}", path.display()))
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

const MODULE_PREPARE_TIMEOUT_SECONDS: u64 = 300;
const MODULE_EXECUTE_TIMEOUT_SECONDS: u64 = 180;
pub const MODULE_GATE_ID: &str = "module-tests";
pub const MODULE_CASE_PREFIX: &str = "module/";

fn package_name(manifest_text: &str) -> Option<String> {
    let mut in_package = false;
    for line in manifest_text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_package = line == "[package]";
        } else if in_package {
            if let Some(value) = line.strip_prefix("name").map(str::trim_start).and_then(|rest| rest.strip_prefix('=')) {
                return value.trim().strip_prefix('"')?.strip_suffix('"').map(str::to_owned);
            }
        }
    }
    None
}

fn module_target_args(root: &Path, module: &ModuleTest) -> Result<Vec<&'static str>, String> {
    let source = root.join(&module.crate_dir).join("src");
    let has_lib = source.join("lib.rs").is_file();
    let has_bins = source.join("main.rs").is_file() || source.join("bin").is_dir();
    let mut targets = Vec::new();
    if has_lib && module.scope != TargetScope::Bins {
        targets.push("--lib");
    }
    if has_bins && module.scope != TargetScope::Lib {
        targets.push("--bins");
    }
    if targets.is_empty() {
        return Err(format!("{} has no {:?} test target for module filter {}", module.crate_dir, module.scope, module.filter));
    }
    Ok(targets)
}

fn execute_module_case(root: &Path, module: &ModuleTest, run_dir: &RunDirectory, temp_dir: &Path, cancellation: &CancellationFlag) -> Result<CaseRecord, String> {
    let mut record = blank_case(
        format!("{MODULE_CASE_PREFIX}{}/{}", module.crate_dir, module.filter),
        MODULE_GATE_ID.into(),
        format!("unit tests in {} matching {}", module.crate_dir, module.filter),
        format!("every test matching {} passes; matching none is reported, never a pass", module.filter),
        module.filter.clone(),
    );
    let manifest_path = root.join(&module.crate_dir).join("Cargo.toml");
    let package = fs::read_to_string(&manifest_path)
        .map_err(|error| format!("{}: {error}", manifest_path.display()))
        .and_then(|text| package_name(&text).ok_or_else(|| format!("{} has no [package] name", manifest_path.display())));
    let (package, targets) = match package.and_then(|package| module_target_args(root, module).map(|targets| (package, targets))) {
        Ok(resolved) => resolved,
        Err(error) => {
            record.verdict = CaseVerdict::Blocked;
            record.reason = Some(error);
            return Ok(record);
        }
    };
    record.id = format!("{MODULE_CASE_PREFIX}{package}/{}", module.filter);
    let log_slug = format!(
        "{MODULE_CASE_PREFIX}{}/{}",
        module.crate_dir.replace(['/', '_'], "-"),
        module.filter.trim_end_matches(':').replace("::", "-").replace('_', "-"),
    );

    let mut cargo_args = vec![
        OsString::from("test"), OsString::from("--locked"), OsString::from("--profile"), OsString::from("iteration-test"),
        OsString::from("--jobs"), OsString::from("2"), OsString::from("--all-features"), OsString::from("--package"),
        OsString::from(&package),
    ];
    cargo_args.extend(targets.iter().map(OsString::from));
    let mut build_args = cargo_args.clone();
    build_args.push(OsString::from("--no-run"));
    let preparation_started = Instant::now();
    let (build_log, build_relative) = run_dir.log_path(&log_slug, "prepare")?;
    let build = process::run(CommandSpec {
        root,
        program: OsStr::new("cargo"),
        args: &build_args,
        env: &[],
        timeout: Duration::from_secs(MODULE_PREPARE_TIMEOUT_SECONDS),
        log_path: &build_log,
        log_relative: &build_relative,
        temp_dir,
        cancellation,
        host_observation: true,
    })?;
    record.processes.push(build);
    record.preparation_millis = elapsed_millis(preparation_started);
    if !process_succeeded(record.processes.last().unwrap()) {
        record.verdict = process_failure_verdict(record.processes.last().unwrap());
        record.reason = Some(format!("module tests for {package} did not build"));
        record.memory = record::memory_evidence(&record.processes);
        return Ok(record);
    }

    cargo_args.extend(["--", &module.filter, "--test-threads=1"].map(OsString::from));
    let execution_started = Instant::now();
    let (test_log, test_relative) = run_dir.log_path(&log_slug, "execute")?;
    let test_run = process::run(CommandSpec {
        root,
        program: OsStr::new("cargo"),
        args: &cargo_args,
        env: &[],
        timeout: Duration::from_secs(MODULE_EXECUTE_TIMEOUT_SECONDS),
        log_path: &test_log,
        log_relative: &test_relative,
        temp_dir,
        cancellation,
        host_observation: true,
    })?;
    record.execution_millis = elapsed_millis(execution_started);
    let run_verdict = process_failure_verdict(&test_run);
    record.processes.push(test_run);
    let counts = process::parse_filtered_run(&read_log(&test_log)?);
    record.counts = counts;
    record.expected_cases = counts.started;
    record.memory = record::memory_evidence(&record.processes);
    record.verdict = module_test_verdict(run_verdict, counts);
    record.reason = match record.verdict {
        CaseVerdict::Pass => None,
        CaseVerdict::NoTests => Some(format!("no module tests: filter {} ran no passing test in {package} (started {}, ignored {})", module.filter, counts.started, counts.ignored)),
        _ => Some(format!(
            "filter {} in {package}: started {}, passed {}, failed {}, ignored {}, unmatched {}",
            module.filter, counts.started, counts.passed, counts.failed, counts.ignored, counts.unmatched,
        )),
    };
    Ok(record)
}

fn module_test_verdict(run_verdict: CaseVerdict, counts: TestCounts) -> CaseVerdict {
    match run_verdict {
        CaseVerdict::Pass if counts.failed > 0 || counts.unmatched > 0 || counts.ignored > 0 => CaseVerdict::Incomplete,
        CaseVerdict::Pass if counts.passed == 0 => CaseVerdict::NoTests,
        other => other,
    }
}

fn execute_python_tests(root: &Path, gate: &Gate, suite: PythonSuite, timeout_seconds: u64, run_dir: &RunDirectory, temp_dir: &Path, cancellation: &CancellationFlag) -> Result<CaseRecord, String> {
    let module = suite.module();
    let mut record = CaseRecord {
        id: format!("{}/unittest", gate.id),
        gate_id: gate.id.clone(),
        verdict: CaseVerdict::Incomplete,
        fixture: format!("experiments/{module}.py"),
        oracle: "all selected Python boundary tests complete and pass without skips".into(),
        scenario: None,
        seed_selection: Vec::new(),
        actor_selection: Vec::new(),
        expected_cases: 1,
        counts: TestCounts::default(),
        profile: None,
        features: Vec::new(),
        selector: Some(format!("python3 -B -m unittest -v {module}")),
        preparation_millis: 0,
        discovery_millis: 0,
        execution_millis: 0,
        teardown_millis: 0,
        executable_path: None,
        executable_hash: None,
        cargo_build_graph_hash: None,
        metadata_package_count: None,
        memory: record::memory_evidence(&[]),
        work: None,
        performance: verification_performance(),
        processes: Vec::new(),
        reason: None,
    };
    let (log_path, log_relative) = run_dir.log_path(&gate.id, "python-unittest")?;
    let args = ["-B", "-m", "unittest", "-v", module].map(OsString::from);
    let process = process::run(CommandSpec {
        root,
        program: OsStr::new("python3"),
        args: &args,
        env: &[("PYTHONPATH", "experiments")],
        timeout: Duration::from_secs(timeout_seconds),
        log_path: &log_path,
        log_relative: &log_relative,
        temp_dir,
        cancellation,
        host_observation: false,
    })?;
    let command_success = process_succeeded(&process);
    record.execution_millis = process.elapsed_millis;
    record.memory = record::memory_evidence(std::slice::from_ref(&process));
    record.processes.push(process);
    let output = match fs::read_to_string(&log_path) {
        Ok(output) => output,
        Err(error) => {
            record.reason = Some(format!("could not read Python test output: {error}"));
            return Ok(record);
        }
    };
    record.counts = process::parse_python_test_run(&output);
    let counts = record.counts;
    let complete = counts.started > 0 && counts.started == counts.completed && counts.unmatched == 0;
    let passed = complete && counts.failed == 0 && counts.ignored == 0 && counts.passed == counts.started;
    record.verdict = if command_success && passed {
        CaseVerdict::Pass
    } else if !command_success {
        process_failure_verdict(record.processes.last().expect("Python test process was retained"))
    } else if counts.failed > 0 {
        CaseVerdict::Fail
    } else {
        CaseVerdict::Incomplete
    };
    if record.verdict != CaseVerdict::Pass {
        record.reason = Some(if counts.failed > 0 {
            "Python boundary tests failed".into()
        } else if counts.ignored > 0 {
            "Python boundary tests were skipped".into()
        } else if counts.started == 0 {
            "Python unittest reported no tests".into()
        } else {
            "Python unittest output did not account for every test".into()
        });
    }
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
        work: None,
        performance: verification_performance(),
        processes: Vec::new(),
        reason: None,
    };
    let (log_path, log_relative) = run_dir.log_path(&gate.id, "diff-check")?;
    let args = vec![OsString::from("diff"), OsString::from("--check"), OsString::from("--"), OsString::from("docs"), OsString::from("AGENTS.md"), OsString::from("README.md")];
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
        work: None,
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
        module_tests: Vec::new(),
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
        scenario: case.scenario.clone(),
        seed_selection: case.seed_selection.clone(),
        actor_selection: case.actor_selection.clone(),
        ..blank_case(case.id.clone(), gate.id.clone(), case.fixture.clone(), case.oracle.clone(), case.selector.clone())
    }
}

fn blank_case(id: String, gate_id: String, fixture: String, oracle: String, selector: String) -> CaseRecord {
    CaseRecord {
        id,
        gate_id,
        verdict: CaseVerdict::Incomplete,
        fixture,
        oracle,
        scenario: None,
        seed_selection: Vec::new(),
        actor_selection: Vec::new(),
        expected_cases: 1,
        counts: TestCounts::default(),
        profile: Some("iteration-test".into()),
        features: vec!["all".into()],
        selector: Some(selector),
        preparation_millis: 0,
        discovery_millis: 0,
        execution_millis: 0,
        teardown_millis: 0,
        executable_path: None,
        executable_hash: None,
        cargo_build_graph_hash: None,
        metadata_package_count: None,
        memory: record::memory_evidence(&[]),
        work: None,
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
        work: None,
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

#[cfg(test)]
mod worldlab_bench_tests {
    use super::{parse_cargo_executable, parse_worldlab_bench, record};
    use serde_json::{Value, json};

    fn bench_row() -> Value {
        json!([{
            "code": "a".repeat(64),
            "content_pack_fingerprint": "c".repeat(64),
            "battle_content_fingerprint": "d".repeat(64),
            "target": "native",
            "seed": 42,
            "players": 1,
            "day_cap": 1,
            "elapsed_micros": 400,
            "final_hash": "b".repeat(64),
            "allocation_audit": true,
            "memory_audit": true,
            "metrics": {
                "values": {
                    "players": 1,
                    "day": 1,
                    "decision_count": 3,
                    "elapsed_micros": 400,
                    "peak_allocation_bound_bytes": 1024,
                    "allocation.total.bytes": 2048,
                    "allocation.total.requests": 10,
                    "snapshot_bytes": 55,
                    "chronicle_storage_bytes": 66,
                    "chronicle_storage_bytes_per_player_day": 66
                },
                "unavailable": []
            }
        }])
    }

    #[test]
    fn worldlab_bench_preserves_fixed_identity_and_deterministic_work_metrics() {
        let output = serde_json::to_vec(&bench_row()).unwrap();

        let work = parse_worldlab_bench(&output, 1, 1).unwrap();

        assert_eq!(work.code_identity, "a".repeat(64));
        assert_eq!(work.content_pack_fingerprint, "c".repeat(64));
        assert_eq!(work.battle_content_fingerprint, "d".repeat(64));
        assert_eq!(work.final_hash, "b".repeat(64));
        assert_eq!((work.target.as_str(), work.seed, work.players, work.day_cap), ("native", 42, 1, 1));
        assert_eq!(work.metrics["peak_allocation_bound_bytes"], 1024);
        assert_eq!(work.metrics["allocation.total.bytes"], 2048);
        assert_eq!(work.metrics["snapshot_bytes"], 55);
        assert_eq!(work.metrics["chronicle_storage_bytes"], 66);
        assert_eq!(work.metrics["bench.elapsed_micros"], 400);
        assert!(work.measurement_scope.contains("timing diagnostic only"));
        let memory = record::memory_evidence_with_work(&[], Some(1024), Some(2048), Some(66));
        assert_eq!(memory.owned_state_allocation_bound_bytes, Some(1024));
        assert_eq!(memory.allocation_traffic_bytes, Some(2048));
        assert_eq!(memory.process_tree_sampled_rss_max_bytes, None);
        assert!(memory.unmeasured_scopes.iter().any(|scope| scope == "process-tree sampled RSS"));
        assert!(memory.unmeasured_scopes.iter().all(|scope| scope != "encoded chronicle bytes"));
    }

    #[test]
    fn worldlab_bench_rejects_wrong_identity_missing_metrics_and_disabled_audits() {
        let valid = bench_row();
        assert!(parse_worldlab_bench(&serde_json::to_vec(&valid).unwrap(), 2, 1).is_err());

        let mut missing_metric = bench_row();
        missing_metric[0]["metrics"]["values"].as_object_mut().unwrap().remove("snapshot_bytes");
        let error = parse_worldlab_bench(&serde_json::to_vec(&missing_metric).unwrap(), 1, 1).unwrap_err();
        assert!(error.contains("snapshot_bytes"));

        let mut disabled_audit = bench_row();
        disabled_audit[0]["allocation_audit"] = Value::Bool(false);
        let error = parse_worldlab_bench(&serde_json::to_vec(&disabled_audit).unwrap(), 1, 1).unwrap_err();
        assert!(error.contains("both allocation and memory audits"));
    }

    #[test]
    fn worldlab_bench_rejects_invalid_compiled_pack_identity() {
        let mut invalid_pack = bench_row();
        invalid_pack[0]["content_pack_fingerprint"] = Value::String("missing".into());
        let error = parse_worldlab_bench(&serde_json::to_vec(&invalid_pack).unwrap(), 1, 1).unwrap_err();
        assert!(error.contains("invalid executable, pack, or final-world digest"));
    }

    #[test]
    fn worldlab_bench_rejects_incomplete_work_and_conflicting_availability() {
        for (metric, invalid, expected) in [
            ("players", 2, "requested population and day boundary"),
            ("day", 0, "requested population and day boundary"),
            ("decision_count", 0, "completed no decisions"),
        ] {
            let mut row = bench_row();
            row[0]["metrics"]["values"][metric] = json!(invalid);
            let error = parse_worldlab_bench(&serde_json::to_vec(&row).unwrap(), 1, 1).unwrap_err();
            assert!(error.contains(expected), "{metric}: {error}");
        }
        let mut row = bench_row();
        row[0]["metrics"]["unavailable"] = json!(["snapshot_bytes"]);
        let error = parse_worldlab_bench(&serde_json::to_vec(&row).unwrap(), 1, 1).unwrap_err();
        assert!(error.contains("both available and unavailable"));
    }

    #[test]
    fn module_tests_cannot_pass_with_ignored_or_unfinished_cases() {
        use super::{CaseVerdict, module_test_verdict, process};
        for output in [
            "running 2 tests\ntest a ... ok\ntest b ... ignored\n",
            "running 2 tests\ntest a ... ok\n",
        ] {
            assert_eq!(module_test_verdict(CaseVerdict::Pass, process::parse_filtered_run(output)), CaseVerdict::Incomplete);
        }
        let passed = process::parse_filtered_run("running 1 test\ntest a ... ok\n");
        assert_eq!(module_test_verdict(CaseVerdict::Pass, passed), CaseVerdict::Pass);
        assert_eq!(module_test_verdict(CaseVerdict::Cancelled, passed), CaseVerdict::Cancelled);
        assert_eq!(module_test_verdict(CaseVerdict::Pass, process::parse_filtered_run("running 0 tests\n")), CaseVerdict::NoTests);
    }

    #[test]
    fn cargo_build_output_identifies_one_worldlab_binary() {
        let root = super::source::workspace_root().unwrap();
        let executable = std::env::current_exe().unwrap();
        let output = format!(
            "{}\n",
            json!({
                "reason": "compiler-artifact",
                "target": {"name": "worldlab", "kind": ["bin"]},
                "executable": executable
            })
        );

        assert_eq!(parse_cargo_executable(&root, &output).unwrap(), executable);
        assert!(parse_cargo_executable(&root, "").is_err());
    }
}
