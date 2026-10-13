use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_SCRATCH: AtomicUsize = AtomicUsize::new(0);

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

fn scratch() -> Scratch {
    let root = repository_root();
    let temp = root.join(".work/tmp");
    fs::create_dir_all(&temp).expect("create repository scratch root");
    let invocation = NEXT_SCRATCH.fetch_add(1, Ordering::Relaxed);
    let dir = temp.join(format!("review-subjects-cli-{}-{invocation}", std::process::id()));
    fs::create_dir(&dir).expect("create unique CLI fixture directory");
    Scratch(dir)
}

fn contract_registers(root: &Path) -> Vec<PathBuf> {
    let mut paths: Vec<_> = fs::read_dir(root.join("verification/contracts"))
        .expect("contract register directory")
        .map(|entry| entry.expect("contract directory entry").path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "json") && path.is_file())
        .collect();
    paths.sort();
    paths
}

fn has_formal_pass(contract: &Value) -> bool {
    ["model-proof", "instance-proof"]
        .iter()
        .any(|class| contract["status"].get(*class).and_then(Value::as_str) == Some("pass"))
}

fn formal_pass_ids(root: &Path) -> Vec<String> {
    let mut ids = Vec::new();
    for path in contract_registers(root) {
        let register: Value = serde_json::from_slice(&fs::read(path).expect("read contract register"))
            .expect("current contract register JSON");
        for contract in register["entries"].as_array().expect("contract entries") {
            if has_formal_pass(contract) {
                ids.push(contract["id"].as_str().expect("contract ID").to_owned());
            }
        }
    }
    ids.sort();
    assert!(ids.windows(2).all(|pair| pair[0] != pair[1]), "formal-pass contract IDs are unique");
    ids
}

fn first_formal_pass(root: &Path) -> (String, Value) {
    for path in contract_registers(root) {
        let register: Value = serde_json::from_slice(&fs::read(&path).expect("read contract register"))
            .expect("current contract register JSON");
        let domain = register["domain"].as_str().expect("contract domain").to_owned();
        if let Some(contract) = register["entries"]
            .as_array()
            .expect("contract entries")
            .iter()
            .find(|contract| has_formal_pass(contract))
        {
            return (domain, contract.clone());
        }
    }
    panic!("current registers contain a formal-proof pass");
}

fn copy_tree(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).expect("create copied directory");
    for entry in fs::read_dir(source).expect("read trusted fixture directory") {
        let entry = entry.expect("trusted fixture entry");
        let source = entry.path();
        let destination = destination.join(entry.file_name());
        let kind = entry.file_type().expect("trusted fixture file type");
        if kind.is_dir() {
            copy_tree(&source, &destination);
        } else if kind.is_file() {
            fs::copy(source, destination).expect("copy trusted fixture file");
        } else {
            panic!("unexpected non-regular trusted fixture: {}", source.display());
        }
    }
}

fn fixture() -> (Scratch, PathBuf, String, Value) {
    let scratch = scratch();
    let source_root = repository_root();
    let fixture_root = scratch.0.join("repo");
    let contract_dir = fixture_root.join("verification/contracts");
    fs::create_dir_all(&contract_dir).expect("create fixture contract directory");
    fs::copy(
        source_root.join("verification/contracts/registry"),
        contract_dir.join("registry"),
    )
    .expect("copy theorem registry");
    copy_tree(
        &source_root.join("verification/contracts/profiles"),
        &contract_dir.join("profiles"),
    );

    let (domain, contract) = first_formal_pass(&source_root);
    write_contracts(&fixture_root, &domain, std::slice::from_ref(&contract));
    (scratch, fixture_root, domain, contract)
}

fn write_contracts(root: &Path, domain: &str, entries: &[Value]) {
    let register = json!({"domain": domain, "entries": entries});
    let path = root.join(format!("verification/contracts/{domain}.json"));
    fs::write(path, serde_json::to_vec(&register).expect("serialize fixture register"))
        .expect("write scratch contract register");
}

fn adapter() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_a2-verification"))
}

fn run_subjects(root: &Path, report: Option<&Path>) -> Output {
    let mut command = Command::new(adapter());
    command.args(["contracts", "subjects", "--root"]).arg(root);
    if let Some(report) = report {
        command.arg("--report").arg(report);
    }
    command.output().expect("run contracts subjects")
}

fn parse_success(output: &Output) -> Value {
    assert!(output.status.success(), "subjects failed: {}", String::from_utf8_lossy(&output.stderr));
    assert!(output.stderr.is_empty(), "subjects wrote stderr: {}", String::from_utf8_lossy(&output.stderr));
    serde_json::from_slice(&output.stdout).expect("subjects stdout is JSON")
}

#[test]
fn subjects_stdout_reports_every_current_formal_pass_in_sorted_order() {
    let root = repository_root();
    let expected_ids = formal_pass_ids(&root);

    let output = run_subjects(&root, None);
    let report = parse_success(&output);
    assert_eq!(report["schema"], "a2-verification-review-subjects/1");
    let subjects = report["subjects"].as_array().expect("subject list");
    let ids: Vec<_> = subjects
        .iter()
        .map(|subject| subject["contract"].as_str().expect("subject contract ID"))
        .collect();
    assert_eq!(ids, expected_ids.iter().map(String::as_str).collect::<Vec<_>>());
    assert!(ids.windows(2).all(|pair| pair[0] < pair[1]), "subjects are sorted by contract ID");
    for subject in subjects {
        assert!(subject["reviewer"].is_string() || subject["reviewer"].is_null());
        assert!(subject["subject"]["statement_blake3"].is_string());
        assert!(subject["subject"]["profile_id"].is_string());
        assert!(subject["subject"]["profile_blake3"].is_string());
        assert!(subject["subject"]["formal"].is_array());
        assert!(subject["subject"]["claim_blake3"].is_string());
    }
}

#[test]
fn subjects_optional_report_is_canonical_and_refuses_existing_files() {
    let root = repository_root();
    let scratch = scratch();
    let report_path = scratch.0.join("subjects.json");

    let stdout_report = parse_success(&run_subjects(&root, None));
    let saved_output = run_subjects(&root, Some(&report_path));
    let stdout_with_report = parse_success(&saved_output);
    let report_bytes = fs::read(&report_path).expect("saved subjects report");
    let saved_report: Value = serde_json::from_slice(&report_bytes).expect("saved report JSON");
    assert_eq!(stdout_report, stdout_with_report);
    assert_eq!(stdout_report, saved_report);
    assert_eq!(report_bytes, a2_release::canonical_json(&saved_report).expect("canonical report bytes"));

    let sentinel = b"keep existing report";
    fs::write(&report_path, sentinel).expect("write sentinel to test-owned scratch file");
    let collision = run_subjects(&root, Some(&report_path));
    assert!(!collision.status.success(), "an existing report path must be refused");
    assert!(collision.stdout.is_empty(), "an existing report path must not emit report JSON");
    assert_eq!(fs::read(&report_path).expect("preserved existing report"), sentinel);
}

#[test]
fn subject_failures_do_not_print_or_write_partial_reports() {
    let (scratch, root, _, _) = fixture();
    fs::write(
        root.join("verification/contracts/zz-malformed.json"),
        r#"{"domain":"zz-malformed","entries":[}"#,
    )
    .expect("write malformed scratch register after the valid one");
    let malformed_report = scratch.0.join("malformed.json");
    let malformed = run_subjects(&root, Some(&malformed_report));
    assert!(!malformed.status.success());
    assert!(malformed.stdout.is_empty(), "malformed input must not emit a partial report");
    assert!(
        String::from_utf8_lossy(&malformed.stderr).contains("zz-malformed.json"),
        "malformed input refusal should identify its register path: {}",
        String::from_utf8_lossy(&malformed.stderr)
    );
    assert!(!malformed_report.exists(), "malformed input must not create a report");

    for (name, bad_formal, guard_context) in [
        (
            "missing-formal",
            json!([]),
            "formal pass needs a non-empty set of registered formal statements",
        ),
        (
            "unknown-theorem",
            json!(["Aincrad.Unregistered.review_subject_export"]),
            "names unregistered theorem Aincrad.Unregistered.review_subject_export",
        ),
    ] {
        let (scratch, root, domain, contract) = fixture();
        let mut bad = contract.clone();
        bad["id"] = json!(format!("{}-{name}", contract["id"].as_str().unwrap()));
        bad["formal"] = bad_formal;
        write_contracts(&root, &domain, &[contract.clone(), bad]);

        let report_path = scratch.0.join(format!("{name}.json"));
        let output = run_subjects(&root, Some(&report_path));
        assert!(!output.status.success(), "{name} must fail");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(guard_context),
            "{name} should reach its intended refusal guard: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stdout.is_empty(), "{name} must not emit a partial report");
        assert!(!report_path.exists(), "{name} must not create a partial report");
    }
}

#[test]
fn contracts_check_remains_the_default_contract_command() {
    let output = Command::new(adapter())
        .args(["contracts", "check", "--root"])
        .arg(repository_root())
        .output()
        .expect("run contracts check");

    assert!(output.status.code().is_some(), "contracts check exits normally");
    let stdout = String::from_utf8(output.stdout).expect("contracts check stdout");
    assert!(stdout.contains("contracts check:"), "contracts check dispatcher still runs: {stdout}");
}
