//! Semantic mutation harness: applies an unapplied patch to a temporary copy of the
//! engine source under `.work/`, rebuilds the adapter against that copy and requires
//! the comparison to fail with the named detector on the named cases. The tree itself
//! is never modified. A build failure is not a detection.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::compare;
use crate::evidence::{self, MutationEvidence};

struct Expect {
    detector: String,
    cases: Vec<String>,
}

fn parse_expect(text: &str) -> Result<Expect, String> {
    let mut detector = None;
    let mut cases = None;
    for line in text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        let mut it = line.split_whitespace();
        match it.next() {
            Some("detector") => detector = it.next().map(str::to_string),
            Some("cases") => cases = Some(it.map(str::to_string).collect::<Vec<_>>()),
            other => return Err(format!("unknown expect key {other:?}")),
        }
    }
    Ok(Expect {
        detector: detector.ok_or("expect file has no `detector`")?,
        cases: cases.ok_or("expect file has no `cases`")?,
    })
}

fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| format!("mkdir {}: {e}", to.display()))?;
    for entry in std::fs::read_dir(from).map_err(|e| format!("read {}: {e}", from.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name();
        if name == "target" || name == ".git" {
            continue;
        }
        let dest = to.join(&name);
        if entry.file_type().map_err(|e| e.to_string())?.is_dir() {
            copy_tree(&entry.path(), &dest)?;
        } else {
            std::fs::copy(entry.path(), &dest)
                .map_err(|e| format!("copy {}: {e}", entry.path().display()))?;
        }
    }
    Ok(())
}

fn copy_file(root: &Path, copy: &Path, rel: &str) -> Result<(), String> {
    let dest = copy.join(rel);
    std::fs::create_dir_all(dest.parent().expect("relative path has a parent"))
        .map_err(|e| e.to_string())?;
    std::fs::copy(root.join(rel), &dest).map_err(|e| format!("copy {rel}: {e}"))?;
    Ok(())
}

/// Runs one mutation from `mutation_dir` (holding `mutation.patch` and `expect`).
pub fn check(
    root: &Path,
    mutation_dir: &Path,
    oracle: &Path,
    cases_path: &Path,
    cases_text: &str,
) -> Result<MutationEvidence, String> {
    let id = mutation_dir.file_name().and_then(|n| n.to_str()).ok_or("bad mutation dir")?.to_string();
    let patch = mutation_dir.join("mutation.patch");
    let expect = parse_expect(
        &std::fs::read_to_string(mutation_dir.join("expect")).map_err(|e| format!("expect: {e}"))?,
    )?;

    // The unmutated build must agree before the mutated one is allowed to disagree.
    let lines = crate::serve::records(cases_text);
    let clean = compare::run(oracle, &lines)?;
    let unmutated_mismatches = clean.mismatches().count();

    let copy: PathBuf = root.join(".work").join("mutation").join(&id);
    if copy.exists() {
        std::fs::remove_dir_all(&copy).map_err(|e| format!("clear {}: {e}", copy.display()))?;
    }
    std::fs::create_dir_all(&copy).map_err(|e| e.to_string())?;
    for rel in ["rust-toolchain.toml", ".cargo/config.toml"] {
        copy_file(root, &copy, rel)?;
    }
    // A workspace root that holds only the crate under mutation: the crate inherits its
    // package and dependency settings from the root manifest, so the root is copied with
    // its member list reduced.
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).map_err(|e| e.to_string())?;
    let members = "members = [\"crates/*\", \"xtask\"]";
    if !manifest.contains(members) {
        return Err("root Cargo.toml no longer has the expected member list".to_string());
    }
    std::fs::write(copy.join("Cargo.toml"), manifest.replace(members, "members = [\"crates/base\"]"))
        .map_err(|e| e.to_string())?;
    copy_tree(&root.join("crates/base"), &copy.join("crates/base"))?;
    for rel in ["verification/adapter/Cargo.toml", "verification/adapter/Cargo.lock"] {
        copy_file(root, &copy, rel)?;
    }
    copy_tree(&root.join("verification/adapter/src"), &copy.join("verification/adapter/src"))?;

    let applied = Command::new("patch")
        .args(["-p1", "--no-backup-if-mismatch", "--quiet", "-i"])
        .arg(&patch)
        .current_dir(&copy)
        .status()
        .map_err(|e| format!("cannot run patch: {e}"))?;
    if !applied.success() {
        return Err(format!("{} does not apply to the engine source", patch.display()));
    }

    let built = Command::new("cargo")
        .args(["build", "--locked", "--profile", "verif", "--manifest-path"])
        .arg(copy.join("verification/adapter/Cargo.toml"))
        .env("CARGO_TARGET_DIR", copy.join("target"))
        .current_dir(&copy)
        .status()
        .map_err(|e| format!("cannot run cargo: {e}"))?;
    if !built.success() {
        return Err("the mutated adapter did not build; a build failure is not a detection".to_string());
    }
    let binary = copy.join("target/verif/a2-verification");
    let report_path = copy.join("report.json");
    let ran = Command::new(&binary)
        .arg("compare")
        .arg("--oracle")
        .arg(oracle)
        .arg("--cases")
        .arg(cases_path)
        .arg("--report")
        .arg(&report_path)
        .output()
        .map_err(|e| format!("cannot run mutated adapter: {e}"))?;
    let report: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(&report_path).map_err(|e| format!("mutated run left no report: {e}"))?,
    )
    .map_err(|e| e.to_string())?;
    let mut failing = Vec::new();
    let mut detectors = Vec::new();
    for case in report["cases"].as_array().ok_or("report has no cases")? {
        if let Some(d) = case["detector"].as_str() {
            failing.push(case["id"].as_str().unwrap_or("?").to_string());
            detectors.push(d.to_string());
        }
    }
    let mut expected = expect.cases.clone();
    expected.sort();
    let mut sorted_failing = failing.clone();
    sorted_failing.sort();
    let detected = unmutated_mismatches == 0
        && ran.status.code() == Some(1)
        && !failing.is_empty()
        && detectors.iter().all(|d| *d == expect.detector)
        && sorted_failing == expected;
    Ok(MutationEvidence {
        id,
        patch_blake3: evidence::digest_file(&patch)?,
        mutated_adapter_blake3: evidence::digest_file(&binary)?,
        detector: expect.detector,
        expected_failing_cases: expected,
        failing_cases: sorted_failing,
        unmutated_mismatches,
        detected,
    })
}
