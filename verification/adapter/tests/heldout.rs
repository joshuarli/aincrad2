use serde::Deserialize;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_SCRATCH: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug, Deserialize)]
struct LiteralCase {
    id: String,
    contract: String,
    request: String,
    expected: String,
    exit: i32,
    control: String,
}

#[derive(Debug, Deserialize)]
struct StateCase {
    id: String,
    request: String,
    expected: String,
    exit: i32,
    control: String,
}

const CASES: &str = include_str!("../../corpus/heldout/wire-v1.jsonl");
const STATE_CASES: &str = include_str!("../../corpus/heldout/state-v2.jsonl");
const TRACE_CASES: &str = include_str!("../../corpus/heldout/trace-adversarial.jsonl");
const TIME_CASES: &str = include_str!("../../corpus/heldout/time-v1.jsonl");
const BATTLE_CASES: &str = include_str!("../../corpus/heldout/battle-parent.trace.jsonl");

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn scratch_dir() -> Scratch {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = manifest.parent().expect("verification directory").parent().expect("repository root");
    let root = root.canonicalize().expect("canonical repository root");
    let workspace = root
        .ancestors()
        .find(|path| path.join(".git").is_dir())
        .expect("repository metadata directory");
    let workspace = workspace.canonicalize().expect("canonical workspace root");
    let tmp = workspace.join(".work/tmp");
    let tmp_real = tmp.canonicalize().expect("repository scratch directory exists");
    assert!(tmp_real.starts_with(&workspace), "scratch directory remains inside the repository");
    assert!(std::fs::symlink_metadata(&tmp).expect("scratch metadata").file_type().is_dir());
    let invocation = NEXT_SCRATCH.fetch_add(1, Ordering::Relaxed);
    let dir = tmp.join(format!("heldout-traces-{}-{invocation}", std::process::id()));
    std::fs::create_dir(&dir).expect("create unique held-out scratch directory");
    Scratch(dir)
}

fn oracle_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../lean/.lake/build/bin/oracle")
}

fn run(path: &std::path::Path, args: &[&str], input: &str) -> (i32, String) {
    let mut child = Command::new(path)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("start {}: {error}", path.display()));
    child
        .stdin
        .take()
        .expect("piped stdin")
        .write_all(input.as_bytes())
        .expect("write request");
    let output = child.wait_with_output().expect("wait for response");
    let code = output.status.code().expect("child exited by code");
    let stdout = String::from_utf8(output.stdout).expect("UTF-8 response");
    assert!(
        output.stderr.is_empty(),
        "{} wrote stderr: {}",
        path.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    (code, stdout)
}

#[test]
fn heldout_v1_literals_match_the_contract_and_both_readers() {
    let cases: Vec<LiteralCase> = CASES
        .lines()
        .map(|line| serde_json::from_str(line).expect("literal case is valid JSON"))
        .collect();
    let by_id: BTreeMap<_, _> = cases.iter().map(|case| (case.id.as_str(), case)).collect();
    assert_eq!(by_id.len(), cases.len(), "case identities are unique");
    for case in &cases {
        assert!(by_id.contains_key(case.control.as_str()), "{} control exists", case.id);
    }

    let adapter = PathBuf::from(env!("CARGO_BIN_EXE_a2-verification"));
    let oracle = oracle_path();
    assert!(oracle.is_file(), "build the Lean oracle before this test: {}", oracle.display());

    for case in &cases {
        let expected_adapter = case.expected.replace("IMPL", "rust-adapter") + "\n";
        let expected_oracle = case.expected.replace("IMPL", "lean-oracle") + "\n";
        let (adapter_code, adapter_out) = run(&adapter, &["call"], &case.request);
        let (oracle_code, oracle_out) = run(&oracle, &[], &case.request);
        assert_eq!(
            (adapter_code, adapter_out.as_str()),
            (case.exit, expected_adapter.as_str()),
            "adapter case {} ({})",
            case.id,
            case.contract
        );
        assert_eq!(
            (oracle_code, oracle_out.as_str()),
            (case.exit, expected_oracle.as_str()),
            "oracle case {} ({})",
            case.id,
            case.contract
        );
    }
}

#[test]
fn heldout_v2_state_literals_match_the_contract_and_both_readers() {
    let cases: Vec<StateCase> = STATE_CASES
        .lines()
        .map(|line| serde_json::from_str(line).expect("literal case is valid JSON"))
        .collect();
    let by_id: BTreeMap<_, _> = cases.iter().map(|case| (case.id.as_str(), case)).collect();
    assert_eq!(by_id.len(), cases.len(), "case identities are unique");
    for case in &cases {
        assert!(by_id.contains_key(case.control.as_str()), "{} control exists", case.id);
    }

    let adapter = PathBuf::from(env!("CARGO_BIN_EXE_a2-verification"));
    let oracle = oracle_path();
    assert!(oracle.is_file(), "build the Lean oracle before this test: {}", oracle.display());

    for case in &cases {
        let expected_adapter = case.expected.replace("IMPL", "rust-adapter") + "\n";
        let expected_oracle = case.expected.replace("IMPL", "lean-oracle") + "\n";
        let (adapter_code, adapter_out) = run(&adapter, &["call"], &case.request);
        let (oracle_code, oracle_out) = run(&oracle, &[], &case.request);
        assert_eq!(
            (adapter_code, adapter_out.as_str()),
            (case.exit, expected_adapter.as_str()),
            "adapter case {}",
            case.id
        );
        assert_eq!(
            (oracle_code, oracle_out.as_str()),
            (case.exit, expected_oracle.as_str()),
            "oracle case {}",
            case.id
        );
    }
}

#[test]
fn heldout_time_boundary_literals_match_the_contract_and_both_readers() {
    let cases: Vec<LiteralCase> = TIME_CASES
        .lines()
        .map(|line| serde_json::from_str(line).expect("literal case is valid JSON"))
        .collect();
    let by_id: BTreeMap<_, _> = cases.iter().map(|case| (case.id.as_str(), case)).collect();
    assert_eq!(by_id.len(), cases.len(), "case identities are unique");
    for case in &cases {
        assert!(by_id.contains_key(case.control.as_str()), "{} control exists", case.id);
    }

    let adapter = PathBuf::from(env!("CARGO_BIN_EXE_a2-verification"));
    let oracle = oracle_path();
    assert!(oracle.is_file(), "build the Lean oracle before this test: {}", oracle.display());

    for case in &cases {
        let expected_adapter = case.expected.replace("IMPL", "rust-adapter") + "\n";
        let expected_oracle = case.expected.replace("IMPL", "lean-oracle") + "\n";
        let (adapter_code, adapter_out) = run(&adapter, &["call"], &case.request);
        let (oracle_code, oracle_out) = run(&oracle, &[], &case.request);
        assert_eq!(
            (adapter_code, adapter_out.as_str()),
            (case.exit, expected_adapter.as_str()),
            "adapter case {} ({})",
            case.id,
            case.contract
        );
        assert_eq!(
            (oracle_code, oracle_out.as_str()),
            (case.exit, expected_oracle.as_str()),
            "oracle case {} ({})",
            case.id,
            case.contract
        );
    }
}

#[test]
fn heldout_battle_parent_outside_u8_is_rejected_without_aliasing() {
    let scratch = scratch_dir();
    let cases = scratch.0.join("cases.jsonl");
    let report = scratch.0.join("report.json");
    std::fs::write(&cases, BATTLE_CASES).expect("write authored battle cases");

    let adapter = PathBuf::from(env!("CARGO_BIN_EXE_a2-verification"));
    let oracle = oracle_path();
    assert!(oracle.is_file(), "build the Lean oracle before this test: {}", oracle.display());
    let output = Command::new(adapter)
        .args(["conform", "--mode", "trace", "--workers", "1"])
        .arg("--oracle")
        .arg(&oracle)
        .arg("--cases")
        .arg(&cases)
        .arg("--report")
        .arg(&report)
        .output()
        .expect("run typed battle-parent cases");
    assert_eq!(output.status.code(), Some(1), "an out-of-domain parent is a counterexample");
    assert!(
        output.stderr.is_empty(),
        "conform wrote stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let value: serde_json::Value = serde_json::from_slice(
        &std::fs::read(&report).expect("read battle-parent report"),
    )
    .expect("battle-parent report JSON");
    let cases = value["cases"].as_array().expect("reported cases");
    let report_for = |id: &str| cases.iter().find(|case| case["id"] == id).expect("case report");
    assert_eq!(report_for("heldout-battle-parent-control")["status"], "pass");

    let bad_parent = report_for("heldout-battle-parent-wraparound");
    assert_eq!(bad_parent["status"], "fail");
    assert_eq!(bad_parent["divergences"][0]["step"], 0);
    assert_eq!(bad_parent["divergences"][0]["field"], "result");
    assert_eq!(bad_parent["divergences"][0]["model"], r#"{"refused":{"class":"dangling-parent"}}"#);
    assert_eq!(
        bad_parent["divergences"][0]["production"],
        r#"{"refused":{"class":"unrepresentable-parent-id"}}"#
    );
}

#[cfg(unix)]
#[test]
fn heldout_traces_stop_at_the_first_late_and_checkpoint_divergence() {
    use std::os::unix::fs::PermissionsExt;

    let scratch = scratch_dir();
    let wrapper = scratch.0.join("oracle-wrapper");
    let cases = scratch.0.join("cases.jsonl");
    let report = scratch.0.join("report.json");
    let request_log = scratch.0.join("requests.jsonl");
    std::fs::write(&cases, TRACE_CASES).expect("write authored trace cases");
    std::fs::write(
        &wrapper,
        r##"#!/bin/sh
set -eu
while IFS= read -r line; do
    printf '%s\n' "$line" >> "$A2_HELDOUT_REQUEST_LOG"
    reply=$(printf '%s\n' "$line" | "$A2_HELDOUT_REAL_ORACLE")
    case "$line" in
        *'"id":"heldout-late-divergence-no-resync.s5"'*)
            reply=$(printf '%s\n' "$reply" | sed 's/"post":{"count":"5"/"post":{"count":"6"/')
            ;;
        *'"id":"heldout-checkpoint-post-no-resync.s1"'*)
            reply=$(printf '%s\n' "$reply" | sed 's/"post":{"count":"0","limit":"5"/"post":{"count":"0","limit":"6"/')
            ;;
    esac
    printf '%s\n' "$reply"
done
"##,
    )
    .expect("write oracle wrapper");
    std::fs::set_permissions(&wrapper, std::fs::Permissions::from_mode(0o700))
        .expect("make oracle wrapper executable");

    let adapter = PathBuf::from(env!("CARGO_BIN_EXE_a2-verification"));
    let oracle = oracle_path();
    assert!(oracle.is_file(), "build the Lean oracle before this test: {}", oracle.display());
    let output = Command::new(adapter)
        .args(["conform", "--mode", "trace", "--workers", "1"])
        .arg("--oracle")
        .arg(&wrapper)
        .arg("--cases")
        .arg(&cases)
        .arg("--report")
        .arg(&report)
        .env("A2_HELDOUT_REAL_ORACLE", &oracle)
        .env("A2_HELDOUT_REQUEST_LOG", &request_log)
        .output()
        .expect("run adversarial trace suite");
    assert_eq!(output.status.code(), Some(1), "trace divergences fail the suite");
    assert!(
        output.stderr.is_empty(),
        "conform wrote stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let value: serde_json::Value = serde_json::from_slice(
        &std::fs::read(&report).expect("read trace report"),
    )
    .expect("trace report JSON");
    assert_eq!(value["status"], "fail");
    let cases = value["cases"].as_array().expect("reported cases");
    let report_for = |id: &str| cases.iter().find(|case| case["id"] == id).expect("case report");

    let late = report_for("heldout-late-divergence-no-resync");
    assert_eq!(late["steps_requested"], 6);
    assert_eq!(late["steps_agreed"], 4);
    assert_eq!(late["divergences"][0]["step"], 5);
    assert_eq!(late["divergences"][0]["field"], "post");

    let checkpoint = report_for("heldout-checkpoint-post-no-resync");
    assert_eq!(checkpoint["steps_requested"], 2);
    assert_eq!(checkpoint["steps_agreed"], 0);
    assert_eq!(checkpoint["divergences"][0]["step"], 1);
    assert_eq!(checkpoint["divergences"][0]["field"], "post");

    let requests = std::fs::read_to_string(&request_log).expect("read model request log");
    assert_eq!(requests.lines().count(), 14);
    assert!(!requests.contains("heldout-late-divergence-no-resync.s6"));
    assert!(!requests.contains("heldout-late-divergence-no-resync.v5"));
    assert!(!requests.contains("heldout-checkpoint-post-no-resync.s2"));
    assert!(!requests.contains("heldout-checkpoint-post-no-resync.v1"));
}
