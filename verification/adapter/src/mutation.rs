//! Mutation harness: applies a patch to one persistent engine tree under the evidence
//! root, builds the adapter against it and requires detection by the named detector. The
//! repository tree is never written. A build failure is not a detection.
//!
//! Two classes. A *semantic* mutation patches production code under `crates/*`; it is
//! detected when the chosen checker (`command`) fails with the named detector on exactly
//! the expected cases. A *harness* mutation patches the adapter or its comparison itself;
//! it is detected when the named self-test, which passes on the unpatched tree, fails on
//! the patched one.
//!
//! The engine tree is synchronized from the repository before every run, writing a file
//! only when its bytes differ so that cargo rebuilds only what a patch (or an edit in the
//! repository) changed. After a run the patched files are restored from the repository
//! whatever the outcome, so the next mutation starts from the clean tree.

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::evidence::{self, DetectionRecord, MutationEvidence};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Semantic,
    Harness,
}

impl Class {
    pub(crate) fn id(self) -> &'static str {
        match self {
            Self::Semantic => "semantic",
            Self::Harness => "harness",
        }
    }
}

/// The semantic subject of a retained detection record is bound to its expectation file.
pub(crate) fn expected_class(text: &str) -> Result<&'static str, String> {
    Ok(parse_expect(text)?.class.id())
}

/// The exact case set a retained detection record must report for its expectation.
pub(crate) fn expected_cases(text: &str) -> Result<Vec<String>, String> {
    let expect = parse_expect(text)?;
    let mut cases = expect.cases;
    cases.sort();
    Ok(cases)
}

/// Which checker judges the mutated adapter.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CheckCommand {
    /// `compare` over an arithmetic case file; detectors are the comparison's.
    Compare,
    /// `info`: the paired information-boundary worlds.
    Info,
    /// `release-corpus`: the recipes derived from the release under test.
    ReleaseCorpus,
    /// `conform` over a state-bearing case file; a case is detected by
    /// `divergence:<field>` of its first divergence.
    Conform,
}

struct Expect {
    class: Class,
    /// Repository-relative directories the patch may touch; `None` is a legacy expect file
    /// without `paths`, whose paths are read from the patch.
    paths: Option<Vec<String>>,
    detector: String,
    cases: Vec<String>,
    /// Harness mutations: the self-test that must fail.
    selftest: Option<String>,
    command: CheckCommand,
    /// `conform`: the case file (repository relative) and the mode (`trace` or `transition`).
    corpus: Option<String>,
    mode: String,
    /// `compare`: the case file (repository relative); the command line's otherwise.
    cases_file: Option<String>,
}

/// The detector a mutation is judged by, in its canonical spelling: a `conform` detector is
/// `divergence:<field>` (a bare field name is the legacy spelling), a harness mutation's is
/// `selftest:<test>`.
pub fn expected_detector(text: &str) -> Option<String> {
    let (mut detector, mut selftest, mut conform) = (None, None, false);
    for line in text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        let mut it = line.split_whitespace();
        match it.next() {
            Some("detector") => detector = it.next().map(str::to_string),
            Some("selftest") => selftest = it.next().map(str::to_string),
            Some("corpus" | "conform") => conform = true,
            Some("command") => conform |= it.next() == Some("conform"),
            _ => {}
        }
    }
    if let Some(t) = selftest {
        return Some(format!("selftest:{t}"));
    }
    detector.map(|d| {
        if conform && !d.starts_with("divergence:") { format!("divergence:{d}") } else { d }
    })
}

/// Parse a complete mutation registration before another checker relies on its detector.
pub(crate) fn registered_detector(text: &str) -> Result<String, String> {
    parse_expect(text).map(|expect| expect.detector)
}

fn parse_expect(text: &str) -> Result<Expect, String> {
    let mut class = Class::Semantic;
    let (mut paths, mut cases, mut selftest, mut corpus, mut cases_file) = (None, None, None, None, None);
    let mut command = CheckCommand::Compare;
    let mut explicit_command = false;
    let mut mode = "trace".to_string();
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
            Some("detector") => {}
            Some("cases") => cases = Some(it.map(str::to_string).collect::<Vec<_>>()),
            Some("selftest") => selftest = it.next().map(str::to_string),
            Some("command") => {
                explicit_command = true;
                command = match it.next() {
                    Some("compare") => CheckCommand::Compare,
                    Some("info") => CheckCommand::Info,
                    Some("release-corpus") => CheckCommand::ReleaseCorpus,
                    Some("conform") => CheckCommand::Conform,
                    other => return Err(format!("unknown command {other:?}")),
                };
            }
            Some("corpus") => corpus = it.next().map(str::to_string),
            Some("mode") => mode = it.next().ok_or("`mode` needs a value")?.to_string(),
            Some("cases-file") => cases_file = it.next().map(str::to_string),
            // Legacy spellings, accepted until the lanes that wrote them rebase onto the
            // canonical ones: `conform <file> <mode>` is `command conform`, `corpus <file>`
            // and `mode <mode>`; `crates ...` is ignored because the crates the adapter
            // links are derived from its manifest.
            Some("conform") => {
                corpus = Some(it.next().ok_or("`conform` needs a case file")?.to_string());
                mode = it.next().ok_or("`conform` needs a mode")?.to_string();
                command = CheckCommand::Conform;
                explicit_command = true;
            }
            Some("crates") => {}
            other => return Err(format!("unknown expect key {other:?}")),
        }
    }
    if corpus.is_some() && !explicit_command {
        command = CheckCommand::Conform;
    }
    if command == CheckCommand::Conform && corpus.is_none() {
        return Err("a `conform` mutation names its `corpus`".to_string());
    }
    if !matches!(mode.as_str(), "trace" | "transition") {
        return Err(format!("mode {mode} is not `trace` or `transition`"));
    }
    if let Some(paths) = &paths {
        for p in paths {
            let ok = match class {
                Class::Semantic => p.starts_with("crates/"),
                Class::Harness => p.starts_with("verification/adapter/"),
            };
            if !ok || p.contains("..") {
                return Err(format!("path {p} is not allowed for a {} mutation", class.id()));
            }
        }
    } else if class == Class::Harness {
        return Err("expect file has no `paths`".to_string());
    }
    let detector = expected_detector(text);
    match class {
        Class::Semantic => Ok(Expect {
            class,
            paths,
            detector: detector.ok_or("expect file has no `detector`")?,
            cases: cases.ok_or("expect file has no `cases`")?,
            selftest: None,
            command,
            corpus,
            mode,
            cases_file,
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
                corpus,
                mode,
                cases_file,
            })
        }
    }
}

/// The files a unified diff touches, without the `a/` and `b/` prefixes.
fn patched_files(patch: &str) -> Vec<String> {
    let mut v: Vec<String> = patch
        .lines()
        .filter_map(|l| l.strip_prefix("+++ ").or_else(|| l.strip_prefix("--- ")))
        .map(|p| p.split('\t').next().unwrap_or(p))
        .filter(|p| *p != "/dev/null")
        .map(|p| p.trim_start_matches("a/").trim_start_matches("b/").to_string())
        .collect();
    v.sort();
    v.dedup();
    v
}

/// The crates (repository-relative, `crates/<name>`) the adapter links: its path
/// dependencies and, transitively, the workspace crates those depend on.
pub fn linked_crates(root: &Path) -> Result<Vec<String>, String> {
    let read = |p: PathBuf| std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()));
    // name -> path of the workspace dependency table.
    let workspace = read(root.join("Cargo.toml"))?;
    let mut table = std::collections::BTreeMap::new();
    for line in workspace.lines() {
        if let Some((name, rest)) = line.split_once('=') {
            if let Some(path) = quoted_after(rest, "path = \"") {
                table.insert(name.trim().to_string(), path.trim_start_matches("./").to_string());
            }
        }
    }
    let mut seen = BTreeSet::new();
    let mut queue: Vec<String> = Vec::new();
    for line in read(root.join("verification/adapter/Cargo.toml"))?.lines() {
        if let Some(path) = quoted_after(line, "path = \"../../") {
            queue.push(path);
        }
    }
    while let Some(c) = queue.pop() {
        if !c.starts_with("crates/") || !seen.insert(c.clone()) {
            continue;
        }
        for line in read(root.join(&c).join("Cargo.toml"))?.lines() {
            let name = line.split(['.', ' ', '=']).next().unwrap_or("");
            if let Some(p) = table.get(name) {
                queue.push(p.clone());
            }
            if let Some(rel) = quoted_after(line, "path = \"../") {
                queue.push(format!("crates/{rel}"));
            }
        }
    }
    Ok(seen.into_iter().collect())
}

/// The crates the engine identity's build script reads whether or not the adapter links
/// them: the names in the two lists at the head of `tools/engine_identity.rs`.
fn identity_crates(root: &Path) -> Result<Vec<String>, String> {
    let p = root.join("tools/engine_identity.rs");
    let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    let mut out = Vec::new();
    for line in text.lines().filter(|l| l.contains("_CRATES: &[&str]")) {
        let mut rest = line;
        while let Some(i) = rest.find('"') {
            let tail = &rest[i + 1..];
            let Some(j) = tail.find('"') else { break };
            out.push(format!("crates/{}", &tail[..j]));
            rest = &tail[j + 1..];
        }
    }
    if out.is_empty() {
        return Err("tools/engine_identity.rs names no crates".to_string());
    }
    Ok(out)
}

fn quoted_after(s: &str, marker: &str) -> Option<String> {
    let rest = &s[s.find(marker)? + marker.len()..];
    Some(rest[..rest.find('"')?].to_string())
}

/// Writes `bytes` to `dest` only when they differ, so modification times move only with
/// content.
fn write_if_changed(dest: &Path, bytes: &[u8]) -> Result<(), String> {
    if std::fs::read(dest).ok().as_deref() != Some(bytes) {
        if let Some(dir) = dest.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("mkdir {}: {e}", dir.display()))?;
        }
        // A symlink left by an earlier layout must not be written through.
        let _ = std::fs::remove_file(dest);
        std::fs::write(dest, bytes).map_err(|e| format!("write {}: {e}", dest.display()))?;
    }
    Ok(())
}

/// Brings `to` to the content of `from`: changed files are rewritten, symlinks are kept
/// as symlinks, files and directories that no longer exist in `from` are removed.
fn sync_tree(from: &Path, to: &Path) -> Result<(), String> {
    sync_tree_except(from, to, &[])
}

/// Synchronizes one directory, leaving selected destination children untouched.
fn sync_tree_except(from: &Path, to: &Path, preserved: &[&OsStr]) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| format!("mkdir {}: {e}", to.display()))?;
    let mut keep = BTreeSet::new();
    for entry in std::fs::read_dir(from).map_err(|e| format!("read {}: {e}", from.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name();
        if name == "target" || name == ".git" {
            continue;
        }
        if preserved.iter().any(|candidate| *candidate == name.as_os_str()) {
            keep.insert(name);
            continue;
        }
        keep.insert(name.clone());
        let (src, dest) = (entry.path(), to.join(&name));
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        if kind.is_symlink() {
            let target = std::fs::read_link(&src).map_err(|e| e.to_string())?;
            if std::fs::read_link(&dest).ok().as_deref() != Some(target.as_path()) {
                let _ = std::fs::remove_dir_all(&dest);
                let _ = std::fs::remove_file(&dest);
                std::os::unix::fs::symlink(&target, &dest)
                    .map_err(|e| format!("link {}: {e}", dest.display()))?;
            }
        } else if kind.is_dir() {
            if dest.symlink_metadata().is_ok_and(|m| !m.is_dir()) {
                let _ = std::fs::remove_file(&dest);
            }
            sync_tree(&src, &dest)?;
        } else {
            let bytes = std::fs::read(&src).map_err(|e| format!("read {}: {e}", src.display()))?;
            write_if_changed(&dest, &bytes)?;
        }
    }
    for entry in std::fs::read_dir(to).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if !keep.contains(&entry.file_name()) {
            let p = entry.path();
            let _ = if entry.file_type().is_ok_and(|t| t.is_dir()) {
                std::fs::remove_dir_all(&p)
            } else {
                std::fs::remove_file(&p)
            };
        }
    }
    Ok(())
}

fn sync_file(root: &Path, tree: &Path, rel: &str) -> Result<(), String> {
    let bytes = std::fs::read(root.join(rel)).map_err(|e| format!("read {rel}: {e}"))?;
    write_if_changed(&tree.join(rel), &bytes)
}

/// The persistent engine tree for one repository checkout, synchronized from it. Only the
/// crates the adapter links are workspace members; the crates the identity script reads
/// are present beside them.
fn sync_engine_tree(root: &Path, tree: &Path, crates: &[String], present: &[String]) -> Result<(), String> {
    std::fs::create_dir_all(tree).map_err(|e| e.to_string())?;
    // The release crate's build script hashes these into the engine identity.
    for rel in ["rust-toolchain.toml", ".cargo/config.toml", "Cargo.lock", "docs/NUMERIC-ENVELOPE.md"] {
        sync_file(root, tree, rel)?;
    }
    sync_tree(&root.join("tools"), &tree.join("tools"))?;
    sync_tree(&root.join("content"), &tree.join("content"))?;
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).map_err(|e| e.to_string())?;
    let members_line = manifest
        .lines()
        .find(|l| l.trim_start().starts_with("members = ["))
        .ok_or("root Cargo.toml has no member list")?;
    let list = crates.iter().map(|c| format!("\"{c}\"")).collect::<Vec<_>>().join(", ");
    let reduced = manifest.replace(members_line, &format!("members = [{list}]"));
    write_if_changed(&tree.join("Cargo.toml"), reduced.as_bytes())?;
    std::fs::create_dir_all(tree.join("crates")).map_err(|e| e.to_string())?;
    for c in present {
        sync_tree(&root.join(c), &tree.join(c))?;
    }
    // A crate that is no longer linked must not remain a stale member candidate.
    for entry in std::fs::read_dir(tree.join("crates")).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let rel = format!("crates/{}", entry.file_name().to_string_lossy());
        if !present.contains(&rel) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
    // Adapter tests need the verification fixtures, while the Lean package and Cargo target
    // stay out of the mutation build tree.
    sync_tree_except(
        &root.join("verification"),
        &tree.join("verification"),
        &[OsStr::new("lean"), OsStr::new("adapter")],
    )?;
    for rel in ["verification/adapter/Cargo.toml", "verification/adapter/Cargo.lock"] {
        sync_file(root, tree, rel)?;
    }
    sync_tree(&root.join("verification/adapter/src"), &tree.join("verification/adapter/src"))
}

/// Holds the tree for one run; a second run on the same tree is refused, not interleaved.
struct TreeLock(PathBuf);

impl TreeLock {
    fn take(tree: &Path) -> Result<Self, String> {
        let path = tree.with_extension("lock");
        for _ in 0..2 {
            match std::fs::create_dir(&path) {
                Ok(()) => {
                    let _ = std::fs::write(path.join("pid"), std::process::id().to_string());
                    return Ok(Self(path));
                }
                Err(_) => {
                    let pid = std::fs::read_to_string(path.join("pid")).unwrap_or_default();
                    let alive = pid.trim().parse::<u32>().is_ok_and(|p| Path::new(&format!("/proc/{p}")).exists());
                    if alive {
                        return Err(format!("another mutation run (pid {}) holds {}", pid.trim(), tree.display()));
                    }
                    let _ = std::fs::remove_dir_all(&path);
                }
            }
        }
        Err(format!("cannot take the lock {}", path.display()))
    }
}

impl Drop for TreeLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Builds the test binary of the tree and runs one self-test by name. `Ok(true)` when it
/// passed, `Ok(false)` when it ran and failed; a build failure is an error.
fn run_selftest(tree: &Path, name: &str) -> Result<bool, String> {
    let out = Command::new("cargo")
        .args(["test", "--locked", "--profile", "verif", "--manifest-path"])
        .arg(tree.join("verification/adapter/Cargo.toml"))
        // The isolated engine tree does not copy fixtures used by the other binaries.
        .args(["--bin", "a2-verification"])
        .arg(name)
        .env("CARGO_TARGET_DIR", tree.join("target"))
        .current_dir(tree)
        .output()
        .map_err(|e| format!("cannot run cargo: {e}"))?;
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    if text.contains("could not compile") || (!out.status.success() && !text.contains("running ")) {
        return Err("the mutated adapter's tests did not build; a build failure is not a detection".to_string());
    }
    if !text.lines().any(|l| l.starts_with("test ") && l.contains(name)) {
        return Err(format!("self-test {name} did not run: no such test"));
    }
    Ok(out.status.success())
}

/// Builds the adapter in the tree and returns the binary.
fn build_adapter(tree: &Path) -> Result<PathBuf, String> {
    let built = Command::new("cargo")
        .args(["build", "--locked", "--profile", "verif", "--manifest-path"])
        .arg(tree.join("verification/adapter/Cargo.toml"))
        .env("CARGO_TARGET_DIR", tree.join("target"))
        .current_dir(tree)
        .status()
        .map_err(|e| format!("cannot run cargo: {e}"))?;
    if !built.success() {
        return Err("the adapter did not build in the engine tree".to_string());
    }
    Ok(tree.join("target/verif/a2-verification"))
}

/// A short, stable directory name for a checkout.
fn tree_name(root: &Path) -> String {
    let base = root.file_name().and_then(|n| n.to_str()).unwrap_or("repo");
    let h = evidence::digest_bytes(root.to_string_lossy().as_bytes());
    format!("engine-{base}-{}", &h[..8])
}

/// Runs one mutation from `mutation_dir` (holding `mutation.patch` and `expect`), with the
/// engine tree and the detection record under `evidence`. `cases_path` is the `compare`
/// case file unless the expect file names its own.
pub fn check(
    root: &Path,
    mutation_dir: &Path,
    oracle: &Path,
    cases_path: &Path,
    evidence: &Path,
) -> Result<MutationEvidence, String> {
    let id = mutation_dir.file_name().and_then(|n| n.to_str()).ok_or("bad mutation dir")?.to_string();
    let patch = mutation_dir.join("mutation.patch");
    let expect_path = mutation_dir.join("expect");
    let expect_text = std::fs::read_to_string(&expect_path).map_err(|e| format!("{}: {e}", expect_path.display()))?;
    let expect = parse_expect(&expect_text)?;
    let patch_text = std::fs::read_to_string(&patch).map_err(|e| format!("{}: {e}", patch.display()))?;
    let files = patched_files(&patch_text);
    let paths = match expect.paths.clone() {
        Some(p) => p,
        None => {
            // Legacy expect file: the patch names the crates it touches.
            let mut v: Vec<String> = files
                .iter()
                .filter_map(|f| f.strip_prefix("crates/").and_then(|r| r.split('/').next()))
                .map(|c| format!("crates/{c}"))
                .collect();
            v.sort();
            v.dedup();
            v
        }
    };
    for f in &files {
        if !paths.iter().any(|p| f.starts_with(&format!("{p}/")) || f == p) {
            return Err(format!("{id}: the patch touches {f}, outside its declared paths {paths:?}"));
        }
    }
    let crates = linked_crates(root)?;
    for p in paths.iter().filter(|p| p.starts_with("crates/")) {
        if !crates.contains(p) {
            return Err(format!("{id}: {p} is not linked by the adapter, so a patch there cannot be detected"));
        }
    }
    // The case file the compare command runs over.
    let cases_path = match &expect.cases_file {
        Some(rel) => root.join(rel),
        None => cases_path.to_path_buf(),
    };

    let tree = evidence.join(tree_name(root));
    let _lock = TreeLock::take(&tree)?;
    let mut present = crates.clone();
    present.extend(identity_crates(root)?);
    present.sort();
    present.dedup();
    sync_engine_tree(root, &tree, &crates, &present)?;

    // The unpatched adapter, built from the same sources, must agree before the mutated one
    // is allowed to disagree. It is the tree's own build, not the running binary, so the
    // check holds for whichever checkout `root` names.
    let unmutated_mismatches = if expect.class == Class::Harness {
        0
    } else {
        let clean = build_adapter(&tree)?;
        let report = evidence.join("scratch").join(format!("{id}.clean.json"));
        std::fs::create_dir_all(report.parent().expect("has a parent")).map_err(|e| e.to_string())?;
        let (failing, _, exit) = run_report(&clean, &expect, root, oracle, &cases_path, &report)?;
        failing.len().max(usize::from(exit != Some(0)))
    };

    // Whatever happens from here, the patched files are restored from the repository.
    let outcome = run_patched(&tree, &patch, &expect, root, oracle, &cases_path, unmutated_mismatches);
    for f in &files {
        if f.starts_with("crates/") || f.starts_with("verification/adapter/") {
            let _ = sync_file(root, &tree, f);
        }
    }
    let (failing, shaped, binary_digest) = outcome?;

    let mut expected = expect.cases.clone();
    expected.sort();
    let mut sorted_failing = failing;
    sorted_failing.sort();
    let detected = shaped && sorted_failing == expected;
    let record = MutationEvidence {
        id: id.clone(),
        class: expect.class.id().to_string(),
        patch_blake3: evidence::digest_file(&patch)?,
        expect_blake3: evidence::digest_file(&expect_path)?,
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
        expect_blake3: record.expect_blake3.clone(),
        expected_failing_cases: expected,
        failing_cases: sorted_failing,
    };
    let mut text = serde_json::to_string_pretty(&det).map_err(|e| e.to_string())?;
    text.push('\n');
    std::fs::write(dir.join(format!("{}.json", det.id)), text).map_err(|e| e.to_string())?;
    Ok(record)
}

/// Applies the patch in the tree and judges the result. Returns the failing case ids,
/// whether the failure has the expected shape, and the adapter's digest.
fn run_patched(
    tree: &Path,
    patch: &Path,
    expect: &Expect,
    root: &Path,
    oracle: &Path,
    cases_path: &Path,
    unmutated_mismatches: usize,
) -> Result<(Vec<String>, bool, String), String> {
    if let Some(test) = &expect.selftest {
        if !run_selftest(tree, test)? {
            return Err(format!("self-test {test} fails on the unpatched sources"));
        }
    }
    let applied = Command::new("patch")
        .args(["-p1", "--no-backup-if-mismatch", "--quiet", "-i"])
        .arg(patch)
        .current_dir(tree)
        .status()
        .map_err(|e| format!("cannot run patch: {e}"))?;
    if !applied.success() {
        return Err(format!("{} does not apply to the sources", patch.display()));
    }
    if let Some(test) = &expect.selftest {
        let passed = run_selftest(tree, test)?;
        return Ok((if passed { Vec::new() } else { vec![test.clone()] }, !passed, String::new()));
    }
    let binary = build_adapter(tree)
        .map_err(|_| "the mutated adapter did not build; a build failure is not a detection".to_string())?;
    let report_path = tree.join("report.json");
    let _ = std::fs::remove_file(&report_path);
    let (failing, detectors, exit) = run_report(&binary, expect, root, oracle, cases_path, &report_path)?;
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

/// Runs `binary <command>` and returns the cases it names as failing, the detector of
/// each and the exit code. `info` and `release-corpus` read the real checkout: the
/// mutation is in the engine, not in the content or the corpus.
fn run_report(
    binary: &Path,
    expect: &Expect,
    root: &Path,
    oracle: &Path,
    cases_path: &Path,
    report_path: &Path,
) -> Result<(Vec<String>, Vec<String>, Option<i32>), String> {
    if expect.command == CheckCommand::ReleaseCorpus {
        // The recipes are derived from the release under test, which the mutated binary
        // cannot rebuild: it is run from the real root.
        let failing = wrong_recipes(binary, root, oracle)?;
        let detectors = failing.iter().map(|_| "recipe-class-mismatch".to_string()).collect();
        let exit = if failing.is_empty() { Some(0) } else { Some(1) };
        return Ok((failing, detectors, exit));
    }
    let mut run = Command::new(binary);
    match expect.command {
        CheckCommand::Info => {
            run.arg("info").arg("--root").arg(root);
        }
        CheckCommand::Conform => {
            let corpus = root.join(expect.corpus.as_deref().expect("validated"));
            run.args(["conform", "--mode", &expect.mode, "--workers", "8", "--cases"]).arg(corpus);
        }
        _ => {
            run.arg("compare").arg("--cases").arg(cases_path);
        }
    }
    run.arg("--oracle").arg(oracle).arg("--report").arg(report_path);
    let ran = run.output().map_err(|e| format!("cannot run {}: {e}", binary.display()))?;
    let report: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(report_path).map_err(|e| format!("the run left no report: {e}"))?,
    )
    .map_err(|e| e.to_string())?;
    let mut failing = Vec::new();
    let mut detectors = Vec::new();
    for case in report["cases"].as_array().ok_or("report has no cases")? {
        let found = if expect.command == CheckCommand::Conform {
            (case["status"].as_str() == Some("fail")).then(|| {
                format!("divergence:{}", case["divergences"][0]["field"].as_str().unwrap_or("?"))
            })
        } else {
            case["detector"].as_str().map(str::to_string)
        };
        if let Some(d) = found {
            failing.push(case["id"].as_str().unwrap_or("?").to_string());
            detectors.push(d);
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
        assert_eq!(ok.paths.unwrap(), ["crates/base", "crates/sim"]);
        assert_eq!(registered_detector("class semantic\npaths crates/base\ndetector result-mismatch\ncases a\n").unwrap(), "result-mismatch");
        assert!(registered_detector("class semantic\npaths crates/base\ndetector result-mismatch\n").is_err());
        // A semantic mutation patches crates; a harness mutation patches the adapter.
        assert!(parse_expect("class semantic\npaths verification/adapter/src\ndetector d\ncases a\n").is_err());
        assert!(parse_expect("class harness\npaths crates/base\nselftest t\n").is_err());
        assert!(parse_expect("class harness\npaths verification/adapter/src\n").is_err());
        assert!(parse_expect("class semantic\npaths crates/../x\ndetector d\ncases a\n").is_err());
        assert!(parse_expect("class semantic\npaths crates/base\ndetector d\n").is_err());
    }

    #[test]
    fn extra_release_file_mutant_names_every_roster_refusal_case() {
        let expect = parse_expect(include_str!("../../corpus/mutations/extra-release-file-accepted/expect")).unwrap();
        assert_eq!(expect.detector, "recipe-class-mismatch");
        assert!(expect.command == CheckCommand::ReleaseCorpus);
        assert_eq!(expect.cases, ["roster-extra-directory", "roster-extra-file", "roster-extra-hidden-file"]);
    }

    #[test]
    fn conform_spellings_agree_on_one_canonical_form() {
        let canonical = parse_expect(
            "class semantic\npaths crates/sim\ncommand conform\ncorpus verification/corpus/world/m.jsonl\nmode trace\ndetector divergence:post\ncases a\n",
        )
        .unwrap();
        let world = parse_expect("detector divergence:post\ncases a\ncorpus verification/corpus/world/m.jsonl\nmode trace\n").unwrap();
        let battle = parse_expect("detector post\ncases a\ncrates battle\nconform verification/corpus/world/m.jsonl trace\n").unwrap();
        for e in [&canonical, &world, &battle] {
            assert!(e.command == CheckCommand::Conform);
            assert_eq!(e.detector, "divergence:post");
            assert_eq!(e.corpus.as_deref(), Some("verification/corpus/world/m.jsonl"));
            assert_eq!(e.mode, "trace");
        }
        assert!(parse_expect("detector d\ncases a\nconform f.jsonl\n").is_err(), "conform needs a mode");
        assert!(parse_expect("detector d\ncases a\ncorpus f\nmode diagnostic-resync\n").is_err());
        assert_eq!(expected_detector("detector post\nconform f trace\n").as_deref(), Some("divergence:post"));
        assert_eq!(expected_detector("detector paired-view-differs\ncommand info\n").as_deref(), Some("paired-view-differs"));
    }

    #[test]
    fn the_files_a_patch_touches_are_read_from_its_headers() {
        let p = "--- a/crates/base/src/fixed.rs\t2026\n+++ b/crates/base/src/fixed.rs\t2026\n@@ -1 +1 @@\n-a\n+b\n";
        assert_eq!(patched_files(p), ["crates/base/src/fixed.rs"]);
    }

    #[test]
    fn the_linked_crates_come_from_the_adapter_manifest() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let crates = linked_crates(&root).unwrap();
        assert!(crates.contains(&"crates/base".to_string()));
        // `a2-release` depends on `a2-battle`, `a2-story` and others through the workspace.
        assert!(crates.contains(&"crates/story".to_string()), "{crates:?}");
    }

    #[test]
    fn syncing_rewrites_only_changed_files_and_removes_stale_ones() {
        let base = std::env::temp_dir().join(format!("a2v-sync-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (from, to) = (base.join("from"), base.join("to"));
        std::fs::create_dir_all(from.join("d")).unwrap();
        std::fs::write(from.join("a"), "1").unwrap();
        std::fs::write(from.join("d/b"), "2").unwrap();
        sync_tree(&from, &to).unwrap();
        std::fs::write(to.join("stale"), "x").unwrap();
        let before = std::fs::metadata(to.join("a")).unwrap().modified().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(from.join("d/b"), "3").unwrap();
        sync_tree(&from, &to).unwrap();
        assert_eq!(std::fs::metadata(to.join("a")).unwrap().modified().unwrap(), before);
        assert_eq!(std::fs::read_to_string(to.join("d/b")).unwrap(), "3");
        assert!(!to.join("stale").exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn syncing_engine_tree_includes_test_fixtures_and_preserves_links() {
        let base = std::env::temp_dir().join(format!("a2v-engine-sync-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let root = base.join("root");
        let tree = base.join("tree");
        let write = |path: &Path, contents: &str| {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, contents).unwrap();
        };

        write(&root.join("Cargo.toml"), "[workspace]\nmembers = [ ]\n");
        write(&root.join("rust-toolchain.toml"), "[toolchain]\nchannel = 'stable'\n");
        write(&root.join(".cargo/config.toml"), "[build]\n");
        write(&root.join("Cargo.lock"), "version = 4\n");
        write(&root.join("docs/NUMERIC-ENVELOPE.md"), "numeric envelope\n");
        write(&root.join("tools/identity"), "identity\n");
        write(&root.join("content/pack.kdl"), "pack\n");
        write(&root.join("verification/surfaces.json"), "{}\n");
        write(&root.join("verification/protocol/fixtures/valid.jsonl"), "fixture\n");
        write(&root.join("verification/corpus/hand-authored/selftest.jsonl"), "case\n");
        write(&root.join("verification/lean/.lake/build/ignored"), "lean output\n");
        write(&root.join("verification/adapter/Cargo.toml"), "[package]\n");
        write(&root.join("verification/adapter/Cargo.lock"), "version = 4\n");
        write(&root.join("verification/adapter/src/main.rs"), "fn main() {}\n");
        write(&root.join("verification/adapter/target/ignored"), "build output\n");
        let external = base.join("external");
        write(&external.join("fixture.jsonl"), "external fixture\n");
        std::os::unix::fs::symlink("../../external", root.join("verification/external-fixtures")).unwrap();
        write(&tree.join("verification/adapter/target/persistent-marker"), "keep build cache\n");

        sync_engine_tree(&root, &tree, &[], &[]).unwrap();
        sync_engine_tree(&root, &tree, &[], &[]).unwrap();

        let copied_surface = tree.join("verification/surfaces.json").is_file();
        let copied_protocol_fixture = tree.join("verification/protocol/fixtures/valid.jsonl").is_file();
        let copied_corpus_case = tree.join("verification/corpus/hand-authored/selftest.jsonl").is_file();
        let copied_adapter_source = tree.join("verification/adapter/src/main.rs").is_file();
        let omitted_lean_package = !tree.join("verification/lean").exists();
        let adapter_cache_survives = std::fs::read_to_string(
            tree.join("verification/adapter/target/persistent-marker"),
        )
        .is_ok_and(|contents| contents == "keep build cache\n");
        let root_build_output_not_copied = !tree.join("verification/adapter/target/ignored").exists();
        let preserved_link = std::fs::read_link(tree.join("verification/external-fixtures"))
            .is_ok_and(|target| target == Path::new("../../external"));

        let _ = std::fs::remove_dir_all(&base);
        assert!(copied_surface, "surface register was not synced for adapter tests");
        assert!(copied_protocol_fixture, "protocol fixtures were not synced for adapter tests");
        assert!(copied_corpus_case, "corpus fixtures were not synced for adapter tests");
        assert!(copied_adapter_source, "adapter source was not synced for self-tests");
        assert!(omitted_lean_package, "the Lean package should not be synced into the engine tree");
        assert!(adapter_cache_survives, "the persistent adapter build cache was removed");
        assert!(root_build_output_not_copied, "the source adapter target should not be copied");
        assert!(preserved_link, "repository symlinks must remain symlinks in the engine tree");
    }
}
