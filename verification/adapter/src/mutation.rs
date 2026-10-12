//! Mutation harness: applies an unapplied patch to a temporary copy of the sources under
//! the evidence root, builds the adapter against that copy and requires detection by the
//! named detector. The tree itself is never modified. A build failure is not a detection.
//!
//! Two classes. A *semantic* mutation patches production code under `crates/*`; it is
//! detected when the comparison against the oracle fails with the named detector on
//! exactly the expected cases. A *harness* mutation patches the adapter or its comparison
//! itself; it is detected when the named self-test, which passes on the unpatched copy,
//! fails on the patched one.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::compare;
use crate::evidence::{self, DetectionRecord, MutationEvidence};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Semantic,
    Harness,
}

impl Class {
    fn id(self) -> &'static str {
        match self {
            Self::Semantic => "semantic",
            Self::Harness => "harness",
        }
    }
}

struct Expect {
    class: Class,
    /// Repository-relative directories the patch may touch.
    paths: Vec<String>,
    detector: String,
    cases: Vec<String>,
    /// Harness mutations: the self-test that must fail.
    selftest: Option<String>,
    /// The subcommand whose report names the failing cases: `compare` (the default, run over
    /// the arithmetic cases) or `info` (the information-boundary paired worlds).
    command: String,
}

fn parse_expect(text: &str) -> Result<Expect, String> {
    let mut class = Class::Semantic;
    let (mut paths, mut detector, mut cases, mut selftest) = (None, None, None, None);
    let mut command = "compare".to_string();
    for line in text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        let mut it = line.split_whitespace();
        match it.next() {
            Some("class") => {
                class = match it.next() {
                    Some("semantic") => Class::Semantic,
                    Some("harness") => Class::Harness,
                    other => return Err(format!("unknown class {other:?}")),
                }
            }
            Some("paths") => paths = Some(it.map(str::to_string).collect::<Vec<_>>()),
            Some("detector") => detector = it.next().map(str::to_string),
            Some("cases") => cases = Some(it.map(str::to_string).collect::<Vec<_>>()),
            Some("selftest") => selftest = it.next().map(str::to_string),
            Some("command") => match it.next() {
                Some(c @ ("compare" | "info" | "release-corpus")) => command = c.to_string(),
                other => return Err(format!("unknown command {other:?}")),
            },
            other => return Err(format!("unknown expect key {other:?}")),
        }
    }
    let paths = paths.ok_or("expect file has no `paths`")?;
    for p in &paths {
        let ok = match class {
            Class::Semantic => p.starts_with("crates/"),
            Class::Harness => p.starts_with("verification/adapter/"),
        };
        if !ok || p.contains("..") {
            return Err(format!("path {p} is not allowed for a {} mutation", class.id()));
        }
    }
    match class {
        Class::Semantic => Ok(Expect {
            class,
            paths,
            detector: detector.ok_or("expect file has no `detector`")?,
            cases: cases.ok_or("expect file has no `cases`")?,
            selftest: None,
            command,
        }),
        Class::Harness => {
            let test = selftest.ok_or("a harness mutation names its `selftest`")?;
            Ok(Expect {
                class,
                paths,
                detector: format!("selftest:{test}"),
                cases: vec![test.clone()],
                selftest: Some(test),
                command,
            })
        }
    }
}

/// The files a unified diff touches, without the `a/` and `b/` prefixes.
fn patched_files(patch: &str) -> Vec<String> {
    patch
        .lines()
        .filter_map(|l| l.strip_prefix("+++ ").or_else(|| l.strip_prefix("--- ")))
        .map(|p| p.split('\t').next().unwrap_or(p))
        .filter(|p| *p != "/dev/null")
        .map(|p| p.trim_start_matches("a/").trim_start_matches("b/").to_string())
        .collect()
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
        // A symlink is copied as one: the engine identity hashes the presentation template
        // link by its destination, which resolves inside the copy.
        let path = entry.path();
        if entry.file_type().map_err(|e| e.to_string())?.is_symlink() {
            let target = std::fs::read_link(&path).map_err(|e| e.to_string())?;
            std::os::unix::fs::symlink(&target, &dest).map_err(|e| format!("link {}: {e}", dest.display()))?;
        } else if path.is_dir() {
            copy_tree(&path, &dest)?;
        } else if path.is_file() {
            std::fs::copy(&path, &dest).map_err(|e| format!("copy {}: {e}", path.display()))?;
        } else {
            return Err(format!("{} is neither a file nor a directory", path.display()));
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


/// Builds the test binary of the copy and runs one self-test by name. `Ok(true)` when it
/// passed, `Ok(false)` when it ran and failed; a build failure is an error.
fn run_selftest(copy: &Path, name: &str) -> Result<bool, String> {
    let out = Command::new("cargo")
        .args(["test", "--locked", "--profile", "verif", "--manifest-path"])
        .arg(copy.join("verification/adapter/Cargo.toml"))
        .arg(name)
        .env("CARGO_TARGET_DIR", copy.join("target"))
        .current_dir(copy)
        .output()
        .map_err(|e| format!("cannot run cargo: {e}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    if text.contains("could not compile") || (!out.status.success() && !text.contains("running ")) {
        return Err("the mutated adapter's tests did not build; a build failure is not a detection".to_string());
    }
    let ran_it = text.lines().any(|l| l.starts_with("test ") && l.contains(name));
    if !ran_it {
        return Err(format!("self-test {name} did not run: no such test"));
    }
    Ok(out.status.success())
}

/// Runs one mutation from `mutation_dir` (holding `mutation.patch` and `expect`) with
/// scratch space and its detection record under `evidence`.
pub fn check(
    root: &Path,
    mutation_dir: &Path,
    oracle: &Path,
    cases_path: &Path,
    cases_text: &str,
    evidence: &Path,
) -> Result<MutationEvidence, String> {
    let id = mutation_dir.file_name().and_then(|n| n.to_str()).ok_or("bad mutation dir")?.to_string();
    let patch = mutation_dir.join("mutation.patch");
    let expect = parse_expect(
        &std::fs::read_to_string(mutation_dir.join("expect")).map_err(|e| format!("expect: {e}"))?,
    )?;
    let patch_text = std::fs::read_to_string(&patch).map_err(|e| format!("{}: {e}", patch.display()))?;
    for f in patched_files(&patch_text) {
        if !expect.paths.iter().any(|p| f.starts_with(&format!("{p}/")) || f == *p) {
            return Err(format!("{id}: the patch touches {f}, outside its declared paths {:?}", expect.paths));
        }
    }

    // The unmutated build must agree before the mutated one is allowed to disagree.
    let unmutated_mismatches = if expect.class == Class::Semantic && expect.command == "info" {
        let own = std::env::current_exe().map_err(|e| e.to_string())?;
        let report = evidence.join("scratch").join(format!("{id}.clean.json"));
        std::fs::create_dir_all(report.parent().expect("has a parent")).map_err(|e| e.to_string())?;
        run_report(&own, "info", root, oracle, cases_path, &report)?.0.len()
    } else if expect.class == Class::Semantic && expect.command == "release-corpus" {
        let own = std::env::current_exe().map_err(|e| e.to_string())?;
        wrong_recipes(&own, root, oracle)?.len()
    } else if expect.class == Class::Semantic {
        compare::run(oracle, &crate::serve::records(cases_text))?.mismatches().count()
    } else {
        0
    };

    let copy: PathBuf = evidence.join("scratch/mutation").join(format!("{id}.{}", std::process::id()));
    if copy.exists() {
        std::fs::remove_dir_all(&copy).map_err(|e| format!("clear {}: {e}", copy.display()))?;
    }
    std::fs::create_dir_all(&copy).map_err(|e| e.to_string())?;
    // The release crate's build script hashes these at the workspace root.
    for rel in ["rust-toolchain.toml", ".cargo/config.toml", "Cargo.lock", "docs/NUMERIC-ENVELOPE.md", "tools/engine_identity.rs"] {
        copy_file(root, &copy, rel)?;
    }
    // The crates inherit package and dependency settings from the root manifest, so the
    // root is copied with its member list reduced to the copied crates.
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).map_err(|e| e.to_string())?;
    let members = "members = [\"crates/*\", \"xtask\"]";
    if !manifest.contains(members) {
        return Err("root Cargo.toml no longer has the expected member list".to_string());
    }
    std::fs::write(copy.join("Cargo.toml"), manifest.replace(members, "members = [\"crates/*\"]"))
        .map_err(|e| e.to_string())?;
    copy_tree(&root.join("crates"), &copy.join("crates"))?;
    for rel in ["verification/adapter/Cargo.toml", "verification/adapter/Cargo.lock"] {
        copy_file(root, &copy, rel)?;
    }
    copy_tree(&root.join("verification/adapter/src"), &copy.join("verification/adapter/src"))?;

    if let Some(test) = &expect.selftest {
        if !run_selftest(&copy, test)? {
            return Err(format!("self-test {test} fails on the unpatched sources"));
        }
    }

    let applied = Command::new("patch")
        .args(["-p1", "--no-backup-if-mismatch", "--quiet", "-i"])
        .arg(&patch)
        .current_dir(&copy)
        .status()
        .map_err(|e| format!("cannot run patch: {e}"))?;
    if !applied.success() {
        return Err(format!("{} does not apply to the sources", patch.display()));
    }

    let (failing, detected, binary_digest) = if let Some(test) = &expect.selftest {
        let passed = run_selftest(&copy, test)?;
        (if passed { Vec::new() } else { vec![test.clone()] }, !passed, String::new())
    } else {
        semantic_run(&copy, root, &expect, oracle, cases_path, unmutated_mismatches)?
    };
    let mut expected = expect.cases.clone();
    expected.sort();
    let mut sorted_failing = failing;
    sorted_failing.sort();
    let detected = detected && sorted_failing == expected;
    let record = MutationEvidence {
        id: id.clone(),
        class: expect.class.id().to_string(),
        patch_blake3: evidence::digest_file(&patch)?,
        mutated_adapter_blake3: binary_digest,
        detector: expect.detector.clone(),
        expected_failing_cases: expected.clone(),
        failing_cases: sorted_failing.clone(),
        unmutated_mismatches,
        detected,
    };
    let dir = evidence.join("mutations");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let det = DetectionRecord {
        id,
        class: expect.class.id().to_string(),
        detector: expect.detector,
        detected,
        patch_blake3: record.patch_blake3.clone(),
        expected_failing_cases: expected,
        failing_cases: sorted_failing,
    };
    let mut text = serde_json::to_string_pretty(&det).map_err(|e| e.to_string())?;
    text.push('\n');
    std::fs::write(dir.join(format!("{}.json", det.id)), text).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_dir_all(&copy);
    Ok(record)
}

/// Builds the patched adapter and compares it with the oracle. Returns the failing
/// case ids, whether the shape of the failure is the expected one, and the binary digest.
fn semantic_run(
    copy: &Path,
    root: &Path,
    expect: &Expect,
    oracle: &Path,
    cases_path: &Path,
    unmutated_mismatches: usize,
) -> Result<(Vec<String>, bool, String), String> {
    let built = Command::new("cargo")
        .args(["build", "--locked", "--profile", "verif", "--manifest-path"])
        .arg(copy.join("verification/adapter/Cargo.toml"))
        .env("CARGO_TARGET_DIR", copy.join("target"))
        .current_dir(copy)
        .status()
        .map_err(|e| format!("cannot run cargo: {e}"))?;
    if !built.success() {
        return Err("the mutated adapter did not build; a build failure is not a detection".to_string());
    }
    let binary = copy.join("target/verif/a2-verification");
    let report_path = copy.join("report.json");
    let (failing, detectors, exit) = run_report(&binary, &expect.command, root, oracle, cases_path, &report_path)?;
    let shaped = unmutated_mismatches == 0
        && exit == Some(1)
        && !failing.is_empty()
        && detectors.iter().all(|d| *d == expect.detector);
    Ok((failing, shaped, evidence::digest_file(&binary)?))
}

/// The recipes a `release-corpus` run reports as answered otherwise than written.
fn wrong_recipes(binary: &Path, root: &Path, oracle: &Path) -> Result<Vec<String>, String> {
    let out = Command::new(binary)
        .arg("release-corpus")
        .arg("--oracle")
        .arg(oracle)
        .arg("--root")
        .arg(root)
        .current_dir(root)
        .output()
        .map_err(|e| format!("cannot run {}: {e}", binary.display()))?;
    let text = String::from_utf8_lossy(&out.stdout);
    if !text.contains("release-corpus:") {
        return Err(format!("release-corpus produced no verdict: {}", String::from_utf8_lossy(&out.stderr)));
    }
    Ok(text
        .lines()
        .filter_map(|l| l.strip_prefix("WRONG"))
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_string)
        .collect())
}

/// Runs `binary <command>` writing a report and returns the cases it names as failing, their
/// detectors and the exit code. `info` reads the content tree of the real checkout: the
/// mutation is in the engine, not in the content.
fn run_report(
    binary: &Path,
    command: &str,
    root: &Path,
    oracle: &Path,
    cases_path: &Path,
    report_path: &Path,
) -> Result<(Vec<String>, Vec<String>, Option<i32>), String> {
    if command == "release-corpus" {
        // The recipes are derived from the release under test, which the mutated binary
        // cannot rebuild: it is run from the real root.
        let failing = wrong_recipes(binary, root, oracle)?;
        let detectors = failing.iter().map(|_| "recipe-class-mismatch".to_string()).collect();
        let exit = if failing.is_empty() { Some(0) } else { Some(1) };
        return Ok((failing, detectors, exit));
    }
    let mut run = Command::new(binary);
    run.arg(command).arg("--oracle").arg(oracle).arg("--report").arg(report_path);
    if command == "info" {
        run.arg("--root").arg(root);
    } else {
        run.arg("--cases").arg(cases_path);
    }
    let ran = run.output().map_err(|e| format!("cannot run {}: {e}", binary.display()))?;
    let report: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(report_path).map_err(|e| format!("the run left no report: {e}"))?,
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
    Ok((failing, detectors, ran.status.code()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expectations_name_their_class_paths_and_detector() {
        let ok = parse_expect("class semantic\npaths crates/base crates/sim\ndetector result-mismatch\ncases a b\n").unwrap();
        assert_eq!(ok.paths, ["crates/base", "crates/sim"]);
        // A semantic mutation patches crates; a harness mutation patches the adapter.
        assert!(parse_expect("class semantic\npaths verification/adapter/src\ndetector d\ncases a\n").is_err());
        assert!(parse_expect("class harness\npaths crates/base\nselftest t\n").is_err());
        assert!(parse_expect("class harness\npaths verification/adapter/src\n").is_err());
        assert!(parse_expect("class semantic\npaths crates/../x\ndetector d\ncases a\n").is_err());
        assert!(parse_expect("class semantic\ndetector d\ncases a\n").is_err());
    }

    #[test]
    fn the_files_a_patch_touches_are_read_from_its_headers() {
        let p = "--- a/crates/base/src/fixed.rs\t2026\n+++ b/crates/base/src/fixed.rs\t2026\n@@ -1 +1 @@\n-a\n+b\n";
        assert_eq!(patched_files(p), ["crates/base/src/fixed.rs", "crates/base/src/fixed.rs"]);
    }
}
