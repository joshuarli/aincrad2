use std::fs;
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::Duration;

static NEXT_SCRATCH: AtomicUsize = AtomicUsize::new(0);

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Fixture {
    _scratch: Scratch,
    root: PathBuf,
    bin: PathBuf,
    evidence: PathBuf,
    adapter: PathBuf,
    oracle: PathBuf,
    calls: PathBuf,
    default_calls: PathBuf,
    worker_pids: PathBuf,
    adapter_pids: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let primary = manifest
            .ancestors()
            .find(|path| path.join(".git").is_dir())
            .expect("primary repository root")
            .canonicalize()
            .expect("canonical primary repository root");
        let temp = primary.join(".work/tmp");
        let temp_real = temp.canonicalize().expect("primary scratch directory exists");
        assert!(temp_real.starts_with(&primary), "scratch stays inside primary repository");
        let invocation = NEXT_SCRATCH.fetch_add(1, Ordering::Relaxed);
        let scratch = Scratch(temp.join(format!(
            "exhaustive-runners-{}-{invocation}",
            std::process::id()
        )));
        fs::create_dir(&scratch.0).expect("create unique scratch directory");

        let root = scratch.0.join("repo");
        let bin = root.join("bin");
        let evidence = scratch.0.join("selected-evidence");
        let adapter = scratch.0.join("selected-adapter");
        let oracle = scratch.0.join("selected-oracle");
        let calls = scratch.0.join("selected-adapter-calls.log");
        let default_calls = scratch.0.join("default-adapter-calls.log");
        let worker_pids = scratch.0.join("worker-pids.log");
        let adapter_pids = scratch.0.join("adapter-pids.log");
        for directory in [
            root.join("verification/lean/.lake/build/bin"),
            root.join("verification/adapter/target/verif"),
            root.join("verification/corpus/foundation"),
            root.join("verification/corpus/battle/recipe"),
            root.join(".work"),
            bin.clone(),
        ] {
            fs::create_dir_all(directory).expect("create synthetic repository layout");
        }
        fs::write(root.join("verification/corpus/foundation/Generate.lean"), "").unwrap();
        fs::write(root.join("verification/corpus/battle/recipe/base.json"), "{}\n").unwrap();
        fs::write(root.join("verification/lean/.lake/build/bin/oracle"), "synthetic default oracle\n")
            .unwrap();
        fs::write(&oracle, "synthetic selected oracle\n").unwrap();
        executable(
            &root.join("verification/adapter/target/verif/a2-verification"),
            &default_adapter_script(),
        );
        executable(&adapter, &selected_adapter_script());
        executable(&bin.join("lake"), &lake_script());
        executable(&bin.join("jaq"), &jaq_script());

        Self {
            _scratch: scratch,
            root,
            bin,
            evidence,
            adapter,
            oracle,
            calls,
            default_calls,
            worker_pids,
            adapter_pids,
        }
    }

    fn environment(&self, command: &mut Command) {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let mut search = self.bin.as_os_str().to_os_string();
        search.push(":");
        search.push(path);
        command
            .current_dir(&self.root)
            .env("PATH", search)
            .env("A2_VERIFICATION_BIN", &self.adapter)
            .env("A2_ORACLE", &self.oracle)
            .env("A2_EVIDENCE", &self.evidence)
            .env("A2_ADAPTER_CALLS", &self.calls)
            .env("A2_DEFAULT_CALLS", &self.default_calls)
            .env("A2_WORKER_PIDS", &self.worker_pids)
            .env("A2_ADAPTER_PIDS", &self.adapter_pids);
    }

    fn foundation_script(&self) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../corpus/foundation/run-exhaustive.sh")
            .canonicalize()
            .expect("foundation runner path")
    }

    fn battle_script(&self) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../corpus/battle/recipe/exhaustive.sh")
            .canonicalize()
            .expect("battle runner path")
    }
}

fn executable(path: &Path, content: &str) {
    fs::write(path, content).expect("write synthetic executable");
    let mut permissions = fs::metadata(path).expect("read synthetic executable metadata").permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).expect("make synthetic executable runnable");
}

fn default_adapter_script() -> String {
    r#"#!/bin/sh
printf '%s\n' "$*" >> "$A2_DEFAULT_CALLS"
printf '%s\n' 'default adapter was selected'
exit 41
"#
    .into()
}

fn selected_adapter_script() -> String {
    r#"#!/bin/sh
operation=${1:-}
oracle=
cases=
mode=unknown
while [ "$#" -gt 0 ]; do
  case "$1" in
    --oracle) oracle=$2; shift 2 ;;
    --cases) cases=$2; shift 2 ;;
    --mode) mode=$2; shift 2 ;;
    *) shift ;;
  esac
done
printf '%s\t%s\n' "$oracle" "$cases" >> "$A2_ADAPTER_CALLS"
printf '%s\n' "$$" >> "$A2_ADAPTER_PIDS"
fail=0
case "$cases" in
  *"${A2_FAIL_CASE_SUFFIX:-/never-fail}" ) fail=1 ;;
esac
if [ -n "${A2_STARTED_FIFO:-}" ]; then
  printf started > "$A2_STARTED_FIFO"
  read token < "$A2_BLOCK_FIFO"
fi
if [ "$operation" = conform ]; then
  case "$cases" in
    *exhaustive-parents.jsonl) case_id=parents ;;
    *exhaustive-loss-plain.jsonl) case_id=loss-plain ;;
    *exhaustive-loss-grouped.jsonl) case_id=loss-grouped ;;
    *) case_id=unknown ;;
  esac
  if [ "$fail" -eq 1 ]; then case_status=fail; steps_agreed=0; else case_status=pass; steps_agreed=2; fi
  if [ "$fail" -eq 1 ]; then aggregate=fail; else aggregate=pass; fi
  printf '%-14s %s (%s of 2 steps)\n' "$case_status" "$case_id" "$steps_agreed"
  printf 'conform: %s (1 cases, mode %s)\n' "$aggregate" "$mode"
else
  printf 'synthetic result for %s\n' "$cases"
fi
if [ "$fail" -eq 1 ]; then
    printf '%s\n' 'synthetic compare failure detail'
    exit 23
fi
if [ "$operation" != conform ]; then
printf 'compare passed for %s\n' "$cases"
fi
"#
    .into()
}

fn lake_script() -> String {
    r#"#!/bin/sh
printf '%s\n' "$PPID" >> "$A2_WORKER_PIDS"
printf '%s\n' '{}'
"#
    .into()
}

fn jaq_script() -> String {
    r#"#!/bin/sh
case " $* " in
  *" base.json "*) printf '{}\n'; exit 0 ;;
esac
shard=unknown
while [ "$#" -gt 0 ]; do
  case "$1" in
    --arg) if [ "$2" = shard ]; then shard=$3; fi; shift 3 ;;
    *) shift ;;
  esac
done
printf '{"shard":"%s"}\n' "$shard"
"#
    .into()
}

fn run_battle(fixture: &Fixture) -> Output {
    let mut command = Command::new("sh");
    command.arg(fixture.battle_script());
    fixture.environment(&mut command);
    command.output().expect("run synthetic battle exhaustive runner")
}

#[test]
fn foundation_runner_uses_selected_inputs_and_propagates_worker_failure() {
    let fixture = Fixture::new();
    let mut command = Command::new("sh");
    command.arg(fixture.foundation_script()).arg("2");
    fixture.environment(&mut command);
    command.env("A2_FAIL_CASE_SUFFIX", "E-i8-mul-div-family-i8-shard_-128.jsonl");
    let output = command.output().expect("run synthetic foundation exhaustive runner");

    assert!(!output.status.success(), "failed compare must make the runner fail");
    let calls = fs::read_to_string(&fixture.calls).expect("selected adapter was called");
    assert!(calls.contains(&format!("{}\t", fixture.oracle.display())), "selected oracle is used");
    assert!(calls.contains("E-i8-mul-div-family-i8-shard_-127.jsonl"), "healthy worker completes a control shard");
    assert!(!fixture.default_calls.exists(), "repo default adapter is not used when selected input is set");

    let foundation = fixture.evidence.join("foundation");
    let failed_cases = foundation
        .join("shards/E-i8-mul-div-family-i8-shard_-128.jsonl");
    assert!(failed_cases.is_file(), "failing generated cases are retained");
    assert_eq!(fs::read_to_string(&failed_cases).unwrap(), "{}\n");
    let raw = PathBuf::from(format!("{}.compare.log", failed_cases.display()));
    assert!(raw.is_file(), "failing producer output is retained");
    assert!(fs::read_to_string(raw).unwrap().contains("synthetic compare failure detail"));
    let shard_list = fs::read_to_string(foundation.join("shards.txt")).unwrap();
    assert!(shard_list.starts_with("E-i8-mul-div-family i8-shard -128\n"));
    assert!(shard_list.contains("E-time-fine-clock time-shard 4294967295\n"));
    let summary = fs::read_to_string(foundation.join("exhaustive.log")).unwrap();
    assert!(summary.contains("E-i8-mul-div-family i8-shard -127 :: compare passed"));

    let pids = fs::read_to_string(&fixture.worker_pids).expect("fake generators record worker owners");
    for pid in pids.lines().collect::<std::collections::BTreeSet<_>>() {
        assert!(!process_is_alive(pid), "worker shell {pid} has exited before runner return");
    }
}

#[test]
fn foundation_runner_rejects_invalid_jobs_before_output_writes() {
    for invalid_jobs in ["", "0", "-1", "nonsense", "01", "999999999999999999999999"] {
        let fixture = Fixture::new();
        let foundation = fixture.evidence.join("foundation");
        fs::create_dir_all(foundation.join("shards")).unwrap();
        let prior_log = "prior retained failure\n";
        fs::write(foundation.join("exhaustive.log"), prior_log).unwrap();

        let mut command = Command::new("sh");
        command.arg(fixture.foundation_script()).arg(invalid_jobs);
        fixture.environment(&mut command);
        let output = command.output().expect("run foundation runner with invalid jobs");

        assert_eq!(output.status.code(), Some(2), "invalid jobs {invalid_jobs} must be rejected");
        assert_eq!(
            fs::read_to_string(foundation.join("exhaustive.log")).unwrap(),
            prior_log,
            "invalid jobs {invalid_jobs} must preserve existing evidence"
        );
        assert!(!foundation.join("shards.txt").exists(), "invalid jobs must not write the shard list");
        assert!(!fixture.calls.exists(), "invalid jobs must not invoke the adapter");
    }
}

#[test]
fn battle_runner_uses_selected_inputs_and_isolated_evidence() {
    let fixture = Fixture::new();
    let output = run_battle(&fixture);
    assert!(output.status.success(), "synthetic battle run failed: {}", String::from_utf8_lossy(&output.stderr));
    let calls = fs::read_to_string(&fixture.calls).expect("selected adapter was called");
    assert!(calls.contains(&format!("{}\t", fixture.oracle.display())), "selected oracle is used");
    assert_eq!(calls.lines().count(), 3);
    assert!(!fixture.default_calls.exists(), "repo default adapter is not used when selected input is set");

    let output_dir = fixture.evidence.join("battle");
    assert_eq!(
        fs::read_to_string(output_dir.join("exhaustive-parents.jsonl")).unwrap(),
        "{\"shard\":\"parents\"}\n"
    );
    assert_eq!(
        fs::read_to_string(output_dir.join("exhaustive-loss-plain.jsonl")).unwrap(),
        "{\"shard\":\"loss-plain\"}\n"
    );
    assert_eq!(
        fs::read_to_string(output_dir.join("exhaustive-loss-grouped.jsonl")).unwrap(),
        "{\"shard\":\"loss-grouped\"}\n"
    );
    for shard in ["parents", "loss-plain", "loss-grouped"] {
        let cases = output_dir.join(format!("exhaustive-{shard}.jsonl"));
        let raw = PathBuf::from(format!("{}.conform.log", cases.display()));
        assert!(raw.is_file(), "successful shard {shard} retains producer output");
        assert_eq!(
            fs::read_to_string(raw).unwrap(),
            format!("{:<14} {} (2 of 2 steps)\nconform: pass (1 cases, mode trace)\n", "pass", shard),
            "successful shard {shard} retains the complete producer output"
        );
    }
    assert!(!fixture.root.join(".work/evidence/battle").exists(), "selected evidence root receives outputs");
}

#[test]
fn battle_runner_retains_failed_cases_and_raw_conformance_output() {
    let fixture = Fixture::new();
    let mut command = Command::new("sh");
    command.arg(fixture.battle_script());
    fixture.environment(&mut command);
    command.env("A2_FAIL_CASE_SUFFIX", "exhaustive-loss-plain.jsonl");
    let output = command.output().expect("run failing synthetic battle runner");

    assert_eq!(output.status.code(), Some(23), "failed conform status is preserved");
    let calls = fs::read_to_string(&fixture.calls).expect("selected adapter call log");
    assert!(calls.contains(&format!("{}\t", fixture.oracle.display())), "selected oracle is used");
    let failed_cases = fixture.evidence.join("battle/exhaustive-loss-plain.jsonl");
    assert!(failed_cases.is_file(), "failing generated cases are retained");
    let raw = PathBuf::from(format!("{}.conform.log", failed_cases.display()));
    assert!(raw.is_file(), "failed conform output is retained");
    assert!(fs::read_to_string(raw).unwrap().contains("synthetic compare failure detail"));
    assert!(fixture.evidence.join("battle/exhaustive-parents.jsonl").is_file());
    assert!(!fixture.evidence.join("battle/exhaustive-loss-grouped.jsonl").exists());
}

#[test]
fn foundation_runner_stops_owned_workers_on_signal() {
    let fixture = Fixture::new();
    let ready_fifo = fixture._scratch.0.join("adapter-ready.fifo");
    let block_fifo = fixture._scratch.0.join("adapter-block.fifo");
    let mkfifo = Command::new("mkfifo")
        .arg(&ready_fifo)
        .arg(&block_fifo)
        .status()
        .expect("create test synchronization FIFOs");
    assert!(mkfifo.success(), "mkfifo is available for shell synchronization");

    let mut command = Command::new("sh");
    command.arg(fixture.foundation_script()).arg("2");
    fixture.environment(&mut command);
    command.env("A2_STARTED_FIFO", &ready_fifo).env("A2_BLOCK_FIFO", &block_fifo);
    command.process_group(0);
    let mut runner = command.spawn().expect("start signal-test runner");
    let runner_group = runner.id();
    let ready_fifo_reader = ready_fifo.clone();
    let (ready_tx, ready_rx) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        let mut input = fs::File::open(ready_fifo_reader).expect("open ready FIFO");
        let mut token = String::new();
        input.read_to_string(&mut token).expect("read ready token");
        ready_tx.send(token).expect("signal test thread");
    });
    let ready = ready_rx.recv_timeout(Duration::from_secs(10));
    if ready.is_err() {
        signal_process_group(runner_group);
        open_fifo_writer(&ready_fifo);
        let _ = runner.wait();
        let _ = reader.join();
        panic!("synthetic worker did not reach the blocking adapter");
    }
    assert_eq!(ready.unwrap(), "started");

    signal_process_group(runner_group);
    let status = runner.wait().expect("wait for interrupted runner");
    let _ = reader.join();
    assert!(!status.success(), "signal interruption must not be reported as success");
    let pids = fs::read_to_string(&fixture.worker_pids).expect("fake generator recorded worker owners");
    for pid in pids.lines().collect::<std::collections::BTreeSet<_>>() {
        assert!(!process_is_alive(pid), "interrupted worker shell {pid} has exited");
    }
}

#[test]
fn foundation_runner_parent_only_term_stops_and_reaps_active_adapter() {
    let fixture = Fixture::new();
    let ready_fifo = fixture._scratch.0.join("adapter-ready.fifo");
    let block_fifo = fixture._scratch.0.join("adapter-block.fifo");
    let mkfifo = Command::new("mkfifo")
        .arg(&ready_fifo)
        .arg(&block_fifo)
        .status()
        .expect("create test synchronization FIFOs");
    assert!(mkfifo.success(), "mkfifo is available for shell synchronization");

    let mut command = Command::new("sh");
    command.arg(fixture.foundation_script()).arg("1");
    fixture.environment(&mut command);
    command.env("A2_STARTED_FIFO", &ready_fifo).env("A2_BLOCK_FIFO", &block_fifo);
    command.process_group(0);
    let mut runner = command.spawn().expect("start parent-only signal-test runner");
    let runner_pid = runner.id();
    let (status_tx, status_rx) = mpsc::channel();
    let waiter = std::thread::spawn(move || status_tx.send(runner.wait()).expect("send runner status"));

    let ready_fifo_reader = ready_fifo.clone();
    let (ready_tx, ready_rx) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        let mut input = fs::File::open(ready_fifo_reader).expect("open ready FIFO");
        let mut token = String::new();
        input.read_to_string(&mut token).expect("read ready token");
        ready_tx.send(token).expect("signal test thread");
    });
    let ready = ready_rx.recv_timeout(Duration::from_secs(10));
    if ready.is_err() {
        signal_process_group(runner_pid);
        open_fifo_writer(&ready_fifo);
        let _ = status_rx.recv_timeout(Duration::from_secs(10));
        let _ = waiter.join();
        let _ = reader.join();
        panic!("synthetic worker did not reach the blocking adapter");
    }
    assert_eq!(ready.unwrap(), "started");
    reader.join().expect("join readiness reader");
    let adapter_pid = fs::read_to_string(&fixture.adapter_pids)
        .expect("blocking adapter recorded its PID")
        .lines()
        .next()
        .expect("one adapter started")
        .parse::<u32>()
        .expect("adapter PID is numeric");

    signal_process(runner_pid);
    let runner_status = status_rx.recv_timeout(Duration::from_secs(10));
    let adapter_alive_before_cleanup = process_is_alive(&adapter_pid.to_string());
    // The group kill is only a final safety net; liveness above captures parent-owned cleanup.
    signal_process_group_for_cleanup(runner_pid);
    let _ = status_rx.recv_timeout(Duration::from_secs(10));
    waiter.join().expect("join runner waiter");

    assert!(runner_status.is_ok(), "runner must finish after parent-only TERM");
    assert!(!runner_status.unwrap().expect("wait for interrupted runner").success());
    assert!(
        !adapter_alive_before_cleanup,
        "worker must terminate and reap its active adapter before the test cleanup"
    );
}

fn process_is_alive(pid: &str) -> bool {
    Command::new("kill")
        .arg("-0")
        .arg(pid)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

fn signal_process_group(group: u32) {
    let status = Command::new("kill")
        .arg("-TERM")
        .arg(format!("-{group}"))
        .status()
        .expect("send TERM to runner process group");
    assert!(status.success(), "signal runner process group");
}

fn signal_process(pid: u32) {
    let status = Command::new("kill")
        .arg("-TERM")
        .arg(pid.to_string())
        .status()
        .expect("send TERM to runner process only");
    assert!(status.success(), "signal runner process");
}

fn signal_process_group_for_cleanup(group: u32) {
    let _ = Command::new("kill")
        .arg("-TERM")
        .arg(format!("-{group}"))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn open_fifo_writer(path: &Path) {
    let _ = fs::OpenOptions::new().write(true).open(path);
}
