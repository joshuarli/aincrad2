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

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::evidence::{self, DetectionRecord, DetectionSubject, MutationEvidence};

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

pub(crate) fn requires_release_workload(text: &str) -> Result<bool, String> {
    Ok(parse_expect(text)?.command == CheckCommand::ReleaseCorpus)
}

/// Selects the typed workload for one registered mutation; non-release expectations resolve
/// to `None` even when a retained release is available to the batch.
pub(crate) fn workload_for_expect<'a>(text: &str, shipped_release: Option<&'a Path>) -> Result<DetectionWorkload<'a>, String> {
    if requires_release_workload(text)? {
        Ok(DetectionWorkload::ReleaseCorpus {
            shipped_release: shipped_release.ok_or("release-corpus mutation requires an explicitly selected shipped release")?,
        })
    } else {
        Ok(DetectionWorkload::None)
    }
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
    /// Native legal-choice privacy cases and their authorized controls.
    ChoicePrivacy,
    /// `conform` over a state-bearing case file; a case is detected by
    /// `divergence:<field>` of its first divergence.
    Conform,
}

/// The exact existing release consumed by a release-corpus detector. That command
/// otherwise selects an ambient path and can build a replacement if it is absent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DetectionWorkload<'a> {
    None,
    ReleaseCorpus { shipped_release: &'a Path },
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

/// The current expected meaning and exact inputs for one retained detection record.
#[derive(Clone, Debug)]
pub(crate) struct ExpectedDetection {
    pub id: String,
    pub class: String,
    pub detector: String,
    pub subject: DetectionSubject,
    pub patch_blake3: String,
    pub expect_blake3: String,
    pub expected_failing_cases: Vec<String>,
}

/// Fresh source identities for the engine inputs and verification adapter in `root`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourceSubject {
    pub engine_inputs_blake3: String,
    pub adapter_source_blake3: String,
}

struct ResolvedReleaseWorkload {
    shipped_release: PathBuf,
    evidence_root: PathBuf,
    release_blake3: String,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct AdapterIdentity {
    schema: String,
    executable_blake3: String,
    engine: a2_release::EngineDescriptor,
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
                    Some("choice-privacy") => CheckCommand::ChoicePrivacy,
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
    if command == CheckCommand::ChoicePrivacy && corpus.is_some() {
        return Err("`choice-privacy` uses its registered legal-choice corpus".to_string());
    }
    if !matches!(mode.as_str(), "trace" | "transition") {
        return Err(format!("mode {mode} is not `trace` or `transition`"));
    }
    if let Some(paths) = &paths {
        if paths.is_empty() {
            return Err("an expectation names at least one patch path".to_string());
        }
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
    if let Some(cases) = &cases {
        if cases.is_empty() {
            return Err("an expectation names at least one case".to_string());
        }
        let unique: BTreeSet<_> = cases.iter().collect();
        if unique.len() != cases.len() {
            return Err("an expectation does not repeat case ids".to_string());
        }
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

/// Hashes the source roster the mutation builder consumes, separating engine semantics
/// inputs from the verification runner that interprets its result.
pub(crate) fn source_subject(root: &Path) -> Result<SourceSubject, String> {
    let mut engine = BTreeMap::new();
    for rel in [
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        ".cargo/config.toml",
        "docs/NUMERIC-ENVELOPE.md",
        "tools/engine_identity.rs",
    ] {
        collect_source_entry(root, &root.join(rel), &mut engine)?;
    }
    collect_source_entry(root, &root.join("content"), &mut engine)?;
    let mut crates = linked_crates(root)?;
    crates.extend(identity_crates(root)?);
    crates.sort();
    crates.dedup();
    for crate_path in crates {
        collect_source_entry(root, &root.join(crate_path), &mut engine)?;
    }

    let mut adapter = BTreeMap::new();
    for rel in ["verification/adapter/Cargo.toml", "verification/adapter/Cargo.lock"] {
        collect_source_entry(root, &root.join(rel), &mut adapter)?;
    }
    collect_source_entry(root, &root.join("verification/adapter/src"), &mut adapter)?;
    for rel in ["verification/adapter/build.rs", "verification/adapter/tests"] {
        let path = root.join(rel);
        match std::fs::symlink_metadata(&path) {
            Ok(_) => collect_source_entry(root, &path, &mut adapter)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("{}: {error}", path.display())),
        }
    }
    Ok(SourceSubject {
        engine_inputs_blake3: source_digest(&engine, b"a2-verification-engine-inputs-v1\0")?,
        adapter_source_blake3: source_digest(&adapter, b"a2-verification-adapter-source-v1\0")?,
    })
}

/// Resolves the complete expected subject once for mutation execution, register checking,
/// and dossier retention so each path uses identical corpus and profile semantics.
pub(crate) fn expected_detection(
    root: &Path,
    id: &str,
    oracle: &Path,
    cases: &Path,
    baseline_adapter: Option<&Path>,
    launcher: &Path,
    workload: DetectionWorkload<'_>,
) -> Result<ExpectedDetection, String> {
    crate::dossier::safe_name(id)?;
    let dir = root.join("verification/corpus/mutations").join(id);
    let patch = dir.join("mutation.patch");
    let expect_path = dir.join("expect");
    let expect_text = std::fs::read_to_string(&expect_path).map_err(|e| format!("{}: {e}", expect_path.display()))?;
    let expect = parse_expect(&expect_text)?;
    match (expect.command, workload) {
        (CheckCommand::ReleaseCorpus, DetectionWorkload::None) => {
            return Err("release-corpus mutation requires an explicitly selected shipped release".into());
        }
        (CheckCommand::ReleaseCorpus, DetectionWorkload::ReleaseCorpus { .. }) => {}
        (_, DetectionWorkload::ReleaseCorpus { .. }) => {
            return Err("a shipped release workload is valid only for release-corpus mutations".into());
        }
        (_, DetectionWorkload::None) => {}
    }
    let patch_blake3 = evidence::digest_file(&patch)?;
    let expect_blake3 = evidence::digest_file(&expect_path)?;
    let source = source_subject(root)?;
    let launcher_blake3 = evidence::digest_file(launcher)?;
    let subject = match expect.class {
        Class::Harness => {
            if baseline_adapter.is_some() {
                return Err("harness self-tests do not have a detector executable".into());
            }
            DetectionSubject::HarnessSelfTest {
                engine_inputs_blake3: source.engine_inputs_blake3,
                adapter_source_blake3: source.adapter_source_blake3,
                launcher_blake3,
                test: expect.selftest.clone().ok_or("harness mutation has no self-test")?,
            }
        }
        Class::Semantic => {
            let baseline_adapter = baseline_adapter.ok_or("semantic mutation has no clean detector binary")?;
            let (adapter_blake3, engine_blake3) = inspect_adapter_identity(baseline_adapter)?;
            let profile_id = crate::profiles::Profile::ReferenceV1.id().to_string();
            let profile_blake3 = crate::dossier::digest(&root.join("verification/contracts/profiles"))?;
            let corpus_blake3 = corpus_digest(root, &expect, cases)?;
            match expect.command {
                CheckCommand::ChoicePrivacy => DetectionSubject::NativeChoicePrivacy {
                    engine_blake3,
                    engine_inputs_blake3: source.engine_inputs_blake3,
                    adapter_blake3,
                    adapter_source_blake3: source.adapter_source_blake3,
                    launcher_blake3,
                    profile_id,
                    profile_blake3,
                    corpus_blake3,
                },
                CheckCommand::ReleaseCorpus => {
                    let release = resolve_release_workload(root, workload)?;
                    DetectionSubject::ReleaseCorpus {
                        engine_blake3,
                        engine_inputs_blake3: source.engine_inputs_blake3,
                        adapter_blake3,
                        adapter_source_blake3: source.adapter_source_blake3,
                        launcher_blake3,
                        oracle_blake3: evidence::digest_file(oracle)?,
                        profile_id,
                        profile_blake3,
                        corpus_blake3,
                        release_blake3: release.release_blake3,
                    }
                }
                _ => DetectionSubject::OracleCompared {
                    engine_blake3,
                    engine_inputs_blake3: source.engine_inputs_blake3,
                    adapter_blake3,
                    adapter_source_blake3: source.adapter_source_blake3,
                    launcher_blake3,
                    oracle_blake3: evidence::digest_file(oracle)?,
                    profile_id,
                    profile_blake3,
                    corpus_blake3,
                },
            }
        }
    };
    let mut expected_failing_cases = expect.cases;
    expected_failing_cases.sort();
    Ok(ExpectedDetection {
        id: id.to_string(),
        class: expect.class.id().to_string(),
        detector: expect.detector,
        subject,
        patch_blake3,
        expect_blake3,
        expected_failing_cases,
    })
}

fn resolve_release_workload(root: &Path, workload: DetectionWorkload<'_>) -> Result<ResolvedReleaseWorkload, String> {
    let DetectionWorkload::ReleaseCorpus { shipped_release } = workload else {
        return Err("release-corpus mutation requires an explicitly selected shipped release".into());
    };
    let selected = if shipped_release.is_absolute() {
        shipped_release.to_path_buf()
    } else {
        root.join(shipped_release)
    };
    let metadata = std::fs::symlink_metadata(&selected).map_err(|error| format!("{}: {error}", selected.display()))?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err(format!("shipped release must be an ordinary directory: {}", selected.display()));
    }
    let shipped_release = selected.canonicalize().map_err(|error| format!("{}: {error}", selected.display()))?;
    if shipped_release.file_name() != Some(OsStr::new("shipped"))
        || shipped_release.parent().and_then(Path::file_name) != Some(OsStr::new("release"))
    {
        return Err(format!(
            "release-corpus workload must be named release/shipped: {}",
            shipped_release.display()
        ));
    }
    let evidence_root = shipped_release
        .parent()
        .and_then(Path::parent)
        .ok_or("release-corpus workload has no evidence root")?
        .canonicalize()
        .map_err(|error| format!("cannot resolve release evidence root: {error}"))?;
    let before = crate::dossier::digest(&shipped_release)?;
    a2_release::inspect(&shipped_release).map_err(|error| format!("invalid shipped release: {error}"))?;
    let after = crate::dossier::digest(&shipped_release)?;
    if before != after {
        return Err("shipped release changed while it was being inspected".into());
    }
    Ok(ResolvedReleaseWorkload { shipped_release, evidence_root, release_blake3: after })
}

/// Rejects a missing or invalid selected release even when no detection record exists yet.
pub(crate) fn validate_workload(root: &Path, workload: DetectionWorkload<'_>) -> Result<(), String> {
    if let DetectionWorkload::ReleaseCorpus { .. } = workload {
        resolve_release_workload(root, workload)?;
    }
    Ok(())
}

pub(crate) fn subject_differences(observed: &DetectionSubject, expected: &DetectionSubject) -> Vec<String> {
    fn differs(problems: &mut Vec<String>, name: &str, observed: &str, expected: &str) {
        if observed != expected {
            problems.push(format!("{name} differs from current inputs"));
        }
    }
    let mut problems = Vec::new();
    match (observed, expected) {
        (
            DetectionSubject::OracleCompared {
                engine_blake3: observed_engine,
                engine_inputs_blake3: observed_inputs,
                adapter_blake3: observed_adapter,
                adapter_source_blake3: observed_adapter_source,
                launcher_blake3: observed_launcher,
                oracle_blake3: observed_oracle,
                profile_id: observed_profile,
                profile_blake3: observed_profile_digest,
                corpus_blake3: observed_corpus,
            },
            DetectionSubject::OracleCompared {
                engine_blake3: expected_engine,
                engine_inputs_blake3: expected_inputs,
                adapter_blake3: expected_adapter,
                adapter_source_blake3: expected_adapter_source,
                launcher_blake3: expected_launcher,
                oracle_blake3: expected_oracle,
                profile_id: expected_profile,
                profile_blake3: expected_profile_digest,
                corpus_blake3: expected_corpus,
            },
        ) => {
            differs(&mut problems, "engine_blake3", observed_engine, expected_engine);
            differs(&mut problems, "engine_inputs_blake3", observed_inputs, expected_inputs);
            differs(&mut problems, "adapter_blake3", observed_adapter, expected_adapter);
            differs(&mut problems, "adapter_source_blake3", observed_adapter_source, expected_adapter_source);
            differs(&mut problems, "launcher_blake3", observed_launcher, expected_launcher);
            differs(&mut problems, "oracle_blake3", observed_oracle, expected_oracle);
            differs(&mut problems, "profile_id", observed_profile, expected_profile);
            differs(&mut problems, "profile_blake3", observed_profile_digest, expected_profile_digest);
            differs(&mut problems, "corpus_blake3", observed_corpus, expected_corpus);
        }
        (
            DetectionSubject::NativeChoicePrivacy {
                engine_blake3: observed_engine,
                engine_inputs_blake3: observed_inputs,
                adapter_blake3: observed_adapter,
                adapter_source_blake3: observed_adapter_source,
                launcher_blake3: observed_launcher,
                profile_id: observed_profile,
                profile_blake3: observed_profile_digest,
                corpus_blake3: observed_corpus,
            },
            DetectionSubject::NativeChoicePrivacy {
                engine_blake3: expected_engine,
                engine_inputs_blake3: expected_inputs,
                adapter_blake3: expected_adapter,
                adapter_source_blake3: expected_adapter_source,
                launcher_blake3: expected_launcher,
                profile_id: expected_profile,
                profile_blake3: expected_profile_digest,
                corpus_blake3: expected_corpus,
            },
        ) => {
            differs(&mut problems, "engine_blake3", observed_engine, expected_engine);
            differs(&mut problems, "engine_inputs_blake3", observed_inputs, expected_inputs);
            differs(&mut problems, "adapter_blake3", observed_adapter, expected_adapter);
            differs(&mut problems, "adapter_source_blake3", observed_adapter_source, expected_adapter_source);
            differs(&mut problems, "launcher_blake3", observed_launcher, expected_launcher);
            differs(&mut problems, "profile_id", observed_profile, expected_profile);
            differs(&mut problems, "profile_blake3", observed_profile_digest, expected_profile_digest);
            differs(&mut problems, "corpus_blake3", observed_corpus, expected_corpus);
        }
        (
            DetectionSubject::ReleaseCorpus {
                engine_blake3: observed_engine,
                engine_inputs_blake3: observed_inputs,
                adapter_blake3: observed_adapter,
                adapter_source_blake3: observed_adapter_source,
                launcher_blake3: observed_launcher,
                oracle_blake3: observed_oracle,
                profile_id: observed_profile,
                profile_blake3: observed_profile_digest,
                corpus_blake3: observed_corpus,
                release_blake3: observed_release,
            },
            DetectionSubject::ReleaseCorpus {
                engine_blake3: expected_engine,
                engine_inputs_blake3: expected_inputs,
                adapter_blake3: expected_adapter,
                adapter_source_blake3: expected_adapter_source,
                launcher_blake3: expected_launcher,
                oracle_blake3: expected_oracle,
                profile_id: expected_profile,
                profile_blake3: expected_profile_digest,
                corpus_blake3: expected_corpus,
                release_blake3: expected_release,
            },
        ) => {
            differs(&mut problems, "engine_blake3", observed_engine, expected_engine);
            differs(&mut problems, "engine_inputs_blake3", observed_inputs, expected_inputs);
            differs(&mut problems, "adapter_blake3", observed_adapter, expected_adapter);
            differs(&mut problems, "adapter_source_blake3", observed_adapter_source, expected_adapter_source);
            differs(&mut problems, "launcher_blake3", observed_launcher, expected_launcher);
            differs(&mut problems, "oracle_blake3", observed_oracle, expected_oracle);
            differs(&mut problems, "profile_id", observed_profile, expected_profile);
            differs(&mut problems, "profile_blake3", observed_profile_digest, expected_profile_digest);
            differs(&mut problems, "corpus_blake3", observed_corpus, expected_corpus);
            differs(&mut problems, "release_blake3", observed_release, expected_release);
        }
        (
            DetectionSubject::HarnessSelfTest {
                engine_inputs_blake3: observed_inputs,
                adapter_source_blake3: observed_adapter_source,
                launcher_blake3: observed_launcher,
                test: observed_test,
            },
            DetectionSubject::HarnessSelfTest {
                engine_inputs_blake3: expected_inputs,
                adapter_source_blake3: expected_adapter_source,
                launcher_blake3: expected_launcher,
                test: expected_test,
            },
        ) => {
            differs(&mut problems, "engine_inputs_blake3", observed_inputs, expected_inputs);
            differs(&mut problems, "adapter_source_blake3", observed_adapter_source, expected_adapter_source);
            differs(&mut problems, "launcher_blake3", observed_launcher, expected_launcher);
            differs(&mut problems, "test", observed_test, expected_test);
        }
        _ => problems.push("record subject kind differs from the current detector".into()),
    }
    problems
}

fn inspect_adapter_identity(adapter: &Path) -> Result<(String, String), String> {
    let digest = evidence::digest_file(adapter)?;
    let output = Command::new(adapter)
        .arg("identity")
        .output()
        .map_err(|e| format!("cannot inspect clean adapter {}: {e}", adapter.display()))?;
    if !output.status.success() {
        return Err(format!("clean adapter identity command failed: {}", String::from_utf8_lossy(&output.stderr)));
    }
    let report: AdapterIdentity = serde_json::from_slice(&output.stdout).map_err(|e| format!("invalid clean adapter identity: {e}"))?;
    if report.schema != "a2-verification-identity/1" {
        return Err(format!("unknown clean adapter identity schema {}", report.schema));
    }
    if report.executable_blake3 != digest {
        return Err("clean adapter identity digest differs from its executable bytes".into());
    }
    Ok((digest, report.engine.semantics_source_id.hex()))
}

fn corpus_digest(root: &Path, expect: &Expect, cases: &Path) -> Result<String, String> {
    let named_paths: Vec<(&str, PathBuf)> = match expect.command {
        CheckCommand::Compare => vec![("cases", match &expect.cases_file {
            Some(rel) => root.join(rel),
            None => cases.to_path_buf(),
        })],
        CheckCommand::Conform => vec![("cases", root.join(expect.corpus.as_deref().ok_or("conform has no corpus")?))],
        CheckCommand::Info => vec![
            ("small-state", root.join("verification/corpus/paired/small-state.json")),
            ("scenarios", root.join("verification/corpus/paired/scenarios.json")),
            ("surfaces", root.join("verification/surfaces.json")),
        ],
        CheckCommand::ReleaseCorpus => vec![("release-corpus", root.join("verification/corpus/releases"))],
        CheckCommand::ChoicePrivacy => vec![("legal-choice", root.join("verification/corpus/legal-choice/cases.jsonl"))],
    };
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"a2-verification-mutation-corpus-v1\0");
    for (name, path) in named_paths {
        let digest = crate::dossier::digest(&path)?;
        hasher.update(&(name.len() as u64).to_le_bytes());
        hasher.update(name.as_bytes());
        hasher.update(digest.as_bytes());
    }
    Ok(hasher.finalize().to_hex().to_string())
}

#[derive(Debug)]
struct SourceEntry {
    kind: u8,
    bytes: Vec<u8>,
}

fn collect_source_entry(root: &Path, path: &Path, entries: &mut BTreeMap<String, SourceEntry>) -> Result<(), String> {
    let metadata = std::fs::symlink_metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let relative = path.strip_prefix(root).map_err(|e| format!("{}: {e}", path.display()))?;
    let logical = relative.to_str().ok_or("non-UTF-8 source path")?.replace('\\', "/");
    let insert = |entries: &mut BTreeMap<String, SourceEntry>, kind, bytes| {
        if entries.insert(logical.clone(), SourceEntry { kind, bytes }).is_some() {
            Err(format!("duplicate source path {logical}"))
        } else {
            Ok(())
        }
    };
    let file_type = metadata.file_type();
    if file_type.is_file() {
        return insert(entries, 1, std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?);
    }
    if file_type.is_dir() {
        insert(entries, 2, Vec::new())?;
        let mut children = std::fs::read_dir(path)
            .map_err(|e| format!("{}: {e}", path.display()))?
            .map(|entry| entry.map(|entry| entry.path()).map_err(|e| e.to_string()))
            .collect::<Result<Vec<_>, _>>()?;
        children.sort();
        for child in children {
            let name = child.file_name().and_then(|value| value.to_str()).ok_or("non-UTF-8 source name")?;
            if matches!(name, ".git" | "target" | ".work") {
                continue;
            }
            collect_source_entry(root, &child, entries)?;
        }
        return Ok(());
    }
    if file_type.is_symlink() {
        const LINK: &str = "crates/worldlab/src/report/templates/battle";
        const TARGET: &str = "../../../../battle-text/src/templates";
        if logical != LINK {
            return Err(format!("unexpected source symlink: {logical}"));
        }
        let target = std::fs::read_link(path).map_err(|e| format!("{}: {e}", path.display()))?;
        if target != Path::new(TARGET) {
            return Err(format!("presentation source symlink changed target: {logical}"));
        }
        let resolved = path.parent().ok_or("source symlink has no parent")?.join(&target).canonicalize()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        let allowed = root.join("crates/battle-text/src/templates").canonicalize()
            .map_err(|e| format!("approved presentation source directory: {e}"))?;
        if resolved != allowed || !resolved.is_dir() {
            return Err(format!("presentation source symlink leaves its approved target: {logical}"));
        }
        return insert(entries, 3, TARGET.as_bytes().to_vec());
    }
    Err(format!("source input is not a regular file, directory, or approved symlink: {}", path.display()))
}

fn source_digest(entries: &BTreeMap<String, SourceEntry>, domain: &[u8]) -> Result<String, String> {
    let mut hasher = blake3::Hasher::new();
    hasher.update(domain);
    for (path, entry) in entries {
        hasher.update(&u64::try_from(path.len()).map_err(|e| e.to_string())?.to_le_bytes());
        hasher.update(path.as_bytes());
        hasher.update(&[entry.kind]);
        hasher.update(&u64::try_from(entry.bytes.len()).map_err(|e| e.to_string())?.to_le_bytes());
        hasher.update(&entry.bytes);
    }
    Ok(hasher.finalize().to_hex().to_string())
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

fn remove_tree_entry(path: &Path) -> Result<(), String> {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_dir() => {
            std::fs::remove_dir_all(path).map_err(|e| format!("remove {}: {e}", path.display()))
        }
        Ok(_) => std::fs::remove_file(path).map_err(|e| format!("remove {}: {e}", path.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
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
    sync_tree(&root.join("verification/adapter/src"), &tree.join("verification/adapter/src"))?;
    let adapter_root = tree.join("verification/adapter");
    let source_build_script = root.join("verification/adapter/build.rs");
    match std::fs::symlink_metadata(&source_build_script) {
        Ok(metadata) if metadata.file_type().is_file() => sync_file(root, tree, "verification/adapter/build.rs")?,
        Ok(_) => return Err(format!("adapter build script is not a regular file: {}", source_build_script.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            remove_tree_entry(&adapter_root.join("build.rs"))?;
        }
        Err(error) => return Err(format!("{}: {error}", source_build_script.display())),
    }
    let source_tests = root.join("verification/adapter/tests");
    match std::fs::symlink_metadata(&source_tests) {
        Ok(metadata) if metadata.file_type().is_dir() => {
            sync_tree(&source_tests, &adapter_root.join("tests"))?;
        }
        Ok(_) => return Err(format!("adapter tests are not a directory: {}", source_tests.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            remove_tree_entry(&adapter_root.join("tests"))?;
        }
        Err(error) => return Err(format!("{}: {error}", source_tests.display())),
    }
    Ok(())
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

/// Keeps one immutable clean detector executable per exact content digest so later
/// register checks can rehash and inspect the baseline after the mutation build replaces it.
fn retain_clean_baseline(clean: &Path, evidence_root: &Path) -> Result<PathBuf, String> {
    use std::os::unix::fs::PermissionsExt;
    use std::io::Write;
    let source_metadata = std::fs::symlink_metadata(clean).map_err(|e| format!("{}: {e}", clean.display()))?;
    if !source_metadata.file_type().is_file() {
        return Err(format!("clean adapter is not a regular file: {}", clean.display()));
    }
    let source_mode = source_metadata.permissions().mode() & 0o777;
    let source_execute_bits = source_mode & 0o111;
    if source_execute_bits == 0 {
        return Err(format!("clean adapter has no execute permission: {}", clean.display()));
    }
    let bytes = std::fs::read(clean).map_err(|e| format!("{}: {e}", clean.display()))?;
    let digest = evidence::digest_bytes(&bytes);
    let directory = evidence_root.join("mutations/baselines");
    std::fs::create_dir_all(&directory).map_err(|e| format!("{}: {e}", directory.display()))?;
    let destination = directory.join(format!("{digest}.a2-verification"));
    match std::fs::symlink_metadata(&destination) {
        Ok(_) => {
            verify_retained_baseline(&destination, &digest, source_execute_bits)?;
            return Ok(destination);
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("{}: {error}", destination.display())),
    }
    let mut file = match std::fs::OpenOptions::new().write(true).create_new(true).open(&destination) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            verify_retained_baseline(&destination, &digest, source_execute_bits)?;
            return Ok(destination);
        }
        Err(error) => return Err(format!("create {}: {error}", destination.display())),
    };
    if let Err(error) = file
        .write_all(&bytes)
        .and_then(|()| file.set_permissions(std::fs::Permissions::from_mode(source_mode)))
        .and_then(|()| file.sync_all())
    {
        let _ = std::fs::remove_file(&destination);
        return Err(format!("write {}: {error}", destination.display()));
    }
    Ok(destination)
}

pub(crate) fn verify_retained_baseline(path: &Path, digest: &str, execute_bits: u32) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let metadata = std::fs::symlink_metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !metadata.file_type().is_file() {
        return Err(format!("retained clean adapter is not a regular file: {}", path.display()));
    }
    if metadata.permissions().mode() & 0o111 != execute_bits {
        return Err(format!("retained clean adapter execute permissions differ from its source: {}", path.display()));
    }
    if evidence::digest_file(path)? != digest {
        return Err(format!("retained clean adapter differs from its digest name: {}", path.display()));
    }
    Ok(())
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
    crate::dossier::safe_name(&id)?;
    let patch = mutation_dir.join("mutation.patch");
    let expect_path = mutation_dir.join("expect");
    let expect_text = std::fs::read_to_string(&expect_path).map_err(|e| format!("{}: {e}", expect_path.display()))?;
    let expect = parse_expect(&expect_text)?;
    let selected_release = evidence.join("release/shipped");
    let workload = workload_for_expect(&expect_text, Some(&selected_release))?;
    validate_workload(root, workload)?;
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

    let clean_adapter = if expect.class == Class::Harness {
        None
    } else {
        Some(build_adapter(&tree)?)
    };
    let baseline_adapter = match &clean_adapter {
        Some(clean) => Some(retain_clean_baseline(clean, evidence)?),
        None => None,
    };
    let launcher = std::env::current_exe().map_err(|e| format!("cannot locate adapter executable: {e}"))?;
    let expected_detection = expected_detection(
        root,
        &id,
        oracle,
        &cases_path,
        baseline_adapter.as_deref(),
        &launcher,
        workload,
    )?;
    let expected_release_blake3 = match &expected_detection.subject {
        DetectionSubject::ReleaseCorpus { release_blake3, .. } => Some(release_blake3.clone()),
        _ => None,
    };

    // The unpatched adapter, built from the same sources, must agree before the mutated one
    // is allowed to disagree. It is the tree's own build, not the running binary, so the
    // check holds for whichever checkout `root` names.
    let unmutated_mismatches = if let Some(clean) = &clean_adapter {
        let report = evidence.join("scratch").join(format!("{id}.clean.json"));
        std::fs::create_dir_all(report.parent().expect("has a parent")).map_err(|e| e.to_string())?;
        let (failing, _, exit) = run_report(
            clean,
            &expect,
            root,
            oracle,
            &cases_path,
            &report,
            workload,
            expected_release_blake3.as_deref(),
        )?;
        failing.len().max(usize::from(exit != Some(0)))
    } else {
        0
    };

    // Whatever happens from here, the patched files are restored from the repository.
    let outcome = run_patched(
        &tree,
        &patch,
        &expect,
        root,
        oracle,
        &cases_path,
        unmutated_mismatches,
        workload,
        expected_release_blake3.as_deref(),
    );
    for f in &files {
        if f.starts_with("crates/") || f.starts_with("verification/adapter/") {
            let _ = sync_file(root, &tree, f);
        }
    }
    let (failing, shaped, binary_digest) = outcome?;
    verify_release_workload_unchanged(root, workload, expected_release_blake3.as_deref())?;

    let mut expected = expect.cases.clone();
    expected.sort();
    let mut sorted_failing = failing;
    sorted_failing.sort();
    let detected = shaped && sorted_failing == expected;
    let record = MutationEvidence {
        id: id.clone(),
        class: expect.class.id().to_string(),
        patch_blake3: expected_detection.patch_blake3.clone(),
        expect_blake3: expected_detection.expect_blake3.clone(),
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
        schema: evidence::MUTATION_DETECTION_SCHEMA.to_string(),
        id: expected_detection.id,
        class: expected_detection.class,
        detector: expected_detection.detector,
        detected,
        subject: expected_detection.subject,
        patch_blake3: expected_detection.patch_blake3,
        expect_blake3: expected_detection.expect_blake3,
        expected_failing_cases: expected_detection.expected_failing_cases,
        failing_cases: sorted_failing,
    };
    let mut text = serde_json::to_string_pretty(&det).map_err(|e| e.to_string())?;
    text.push('\n');
    verify_release_workload_unchanged(root, workload, expected_release_blake3.as_deref())?;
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
    workload: DetectionWorkload<'_>,
    expected_release_blake3: Option<&str>,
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
    let (failing, detectors, exit) = run_report(
        &binary,
        expect,
        root,
        oracle,
        cases_path,
        &report_path,
        workload,
        expected_release_blake3,
    )?;
    let shaped = unmutated_mismatches == 0
        && exit == Some(1)
        && !failing.is_empty()
        && detectors.iter().all(|d| *d == expect.detector);
    Ok((failing, shaped, evidence::digest_file(&binary)?))
}

/// The recipes a `release-corpus` run reports as answered otherwise than written.
fn wrong_recipes(
    binary: &Path,
    root: &Path,
    oracle: &Path,
    workload: DetectionWorkload<'_>,
    expected_release_blake3: Option<&str>,
) -> Result<Vec<String>, String> {
    let selected = resolve_release_workload(root, workload)?;
    if Some(selected.release_blake3.as_str()) != expected_release_blake3 {
        return Err("selected shipped release differs from the detection subject".into());
    }
    let command_release = selected
        .evidence_root
        .join("release/shipped")
        .canonicalize()
        .map_err(|error| format!("cannot resolve release-corpus input: {error}"))?;
    if command_release != selected.shipped_release {
        return Err("release-corpus command path differs from the selected shipped release".into());
    }
    let out = Command::new(binary)
        .arg("release-corpus")
        .arg("--oracle")
        .arg(oracle)
        .arg("--root")
        .arg(root)
        .current_dir(root)
        .env("A2_EVIDENCE_ROOT", &selected.evidence_root)
        .env_remove("A2_CARDINAL")
        .output()
        .map_err(|e| format!("cannot run {}: {e}", binary.display()))?;
    verify_release_workload_unchanged(root, workload, expected_release_blake3)?;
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
/// each and the exit code. `info`, `choice-privacy`, and `release-corpus` read the real
/// checkout: the mutation is in the engine, not in the content or the corpus.
fn run_report(
    binary: &Path,
    expect: &Expect,
    root: &Path,
    oracle: &Path,
    cases_path: &Path,
    report_path: &Path,
    workload: DetectionWorkload<'_>,
    expected_release_blake3: Option<&str>,
) -> Result<(Vec<String>, Vec<String>, Option<i32>), String> {
    if expect.command == CheckCommand::ReleaseCorpus {
        // The recipes are derived from the release under test, which the mutated binary
        // cannot rebuild: it is run from the real root.
        let failing = wrong_recipes(binary, root, oracle, workload, expected_release_blake3)?;
        let detectors = failing.iter().map(|_| "recipe-class-mismatch".to_string()).collect();
        let exit = if failing.is_empty() { Some(0) } else { Some(1) };
        return Ok((failing, detectors, exit));
    }
    let mut run = Command::new(binary);
    match expect.command {
        CheckCommand::Info => {
            run.arg("info").arg("--root").arg(root);
        }
        CheckCommand::ChoicePrivacy => {
            run.arg("choice-privacy").arg("--root").arg(root);
        }
        CheckCommand::Conform => {
            let corpus = root.join(expect.corpus.as_deref().expect("validated"));
            run.args(["conform", "--mode", &expect.mode, "--workers", "8", "--cases"]).arg(corpus);
        }
        _ => {
            run.arg("compare").arg("--cases").arg(cases_path);
        }
    }
    if expect.command != CheckCommand::ChoicePrivacy {
        run.arg("--oracle").arg(oracle);
    }
    run.arg("--report").arg(report_path);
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

fn verify_release_workload_unchanged(
    root: &Path,
    workload: DetectionWorkload<'_>,
    expected_release_blake3: Option<&str>,
) -> Result<(), String> {
    match (workload, expected_release_blake3) {
        (DetectionWorkload::None, None) => Ok(()),
        (DetectionWorkload::ReleaseCorpus { .. }, Some(expected)) => {
            let selected = resolve_release_workload(root, workload)?;
            if selected.release_blake3 == expected {
                Ok(())
            } else {
                Err("shipped release changed during the mutation detector run".into())
            }
        }
        _ => Err("release-corpus detector has no pinned shipped release identity".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TestTree(PathBuf);

    static NEXT_SOURCE_SUBJECT_TREE: AtomicU64 = AtomicU64::new(0);

    impl Drop for TestTree {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn write(path: &Path, contents: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, contents).unwrap();
    }

    fn source_subject_tree() -> TestTree {
        let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        let base = checkout.join(".work/tmp/harness");
        std::fs::create_dir_all(&base).unwrap();
        let path = loop {
            let nonce = NEXT_SOURCE_SUBJECT_TREE.fetch_add(1, Ordering::Relaxed);
            let candidate = base.join(format!("source-subject-{}-{nonce}", std::process::id()));
            match std::fs::create_dir(&candidate) {
                Ok(()) => break candidate,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create {}: {error}", candidate.display()),
            }
        };
        write(
            &path.join("Cargo.toml"),
            "[workspace]\nmembers = [\"crates/base\"]\n[workspace.dependencies]\na2-base = { path = \"crates/base\" }\n",
        );
        write(&path.join("Cargo.lock"), "version = 4\n");
        write(&path.join("rust-toolchain.toml"), "[toolchain]\nchannel = 'stable'\n");
        write(&path.join(".cargo/config.toml"), "[build]\n");
        write(&path.join("docs/NUMERIC-ENVELOPE.md"), "numeric envelope\n");
        write(
            &path.join("tools/engine_identity.rs"),
            "const IDENTITY_CRATES: &[&str] = &[\"base\", \"battle-text\", \"worldlab\"];\n",
        );
        write(&path.join("content/pack.kdl"), "pack\n");
        write(&path.join("crates/base/Cargo.toml"), "[package]\nname = \"a2-base\"\n");
        write(&path.join("crates/base/src/lib.rs"), "pub fn source() -> u8 { 1 }\n");
        write(&path.join("crates/battle-text/Cargo.toml"), "[package]\nname = \"a2-battle-text\"\n");
        write(&path.join("crates/battle-text/src/templates/template.txt"), "presentation\n");
        write(&path.join("crates/worldlab/Cargo.toml"), "[package]\nname = \"a2-worldlab\"\n");
        let template_link = path.join("crates/worldlab/src/report/templates/battle");
        std::fs::create_dir_all(template_link.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink("../../../../battle-text/src/templates", template_link).unwrap();
        write(
            &path.join("verification/adapter/Cargo.toml"),
            "[dependencies]\na2-base = { path = \"../../crates/base\" }\n",
        );
        write(&path.join("verification/adapter/Cargo.lock"), "version = 4\n");
        write(&path.join("verification/adapter/src/main.rs"), "fn main() {}\n");
        write(&path.join("verification/corpus/legal-choice/cases.jsonl"), "{\"id\":\"first\"}\n");
        TestTree(path)
    }

    fn write_valid_release(shipped: &Path, players: u16) {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content").canonicalize().unwrap();
        let release = a2_cardinal::release::compile_release(
            a2_cardinal::release::BuildOptions {
                world: source.clone(),
                battle: source.clone(),
                narration: source,
                overlays: Vec::new(),
                players: Some(players),
                floors: Some(1),
                calibration: None,
            },
            &a2_release::EngineDescriptor::current(),
        )
        .expect("checked-in source produces a valid release");
        std::fs::create_dir_all(shipped.parent().unwrap()).unwrap();
        release.write_to(shipped).unwrap();
    }

    #[cfg(unix)]
    fn write_executable(path: &Path, contents: &str) {
        use std::os::unix::fs::PermissionsExt;
        write(path, contents);
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[test]
    fn release_workload_is_explicit_inspected_and_pinned_across_detector_runs() {
        let tree = source_subject_tree();
        let root = &tree.0;
        let shipped = root.join(".work/evidence-a/release/shipped");
        write_valid_release(&shipped, 6);
        let relative_shipped = Path::new(".work/evidence-a/release/shipped");
        let workload = DetectionWorkload::ReleaseCorpus { shipped_release: relative_shipped };
        let original = resolve_release_workload(root, workload).expect("valid release workload");
        verify_release_workload_unchanged(root, workload, Some(&original.release_blake3)).unwrap();

        let other = root.join(".work/evidence-b/release/shipped");
        write_valid_release(&other, 7);
        let different = resolve_release_workload(root, DetectionWorkload::ReleaseCorpus { shipped_release: &other })
            .expect("second valid release workload");
        assert_ne!(original.release_blake3, different.release_blake3);
        let make_subject = |release_blake3: String| DetectionSubject::ReleaseCorpus {
            engine_blake3: "1".repeat(64),
            engine_inputs_blake3: "2".repeat(64),
            adapter_blake3: "3".repeat(64),
            adapter_source_blake3: "4".repeat(64),
            launcher_blake3: "5".repeat(64),
            oracle_blake3: "6".repeat(64),
            profile_id: "reference-v1".into(),
            profile_blake3: "7".repeat(64),
            corpus_blake3: "8".repeat(64),
            release_blake3,
        };
        let stale = make_subject(original.release_blake3.clone());
        let current = make_subject(different.release_blake3.clone());
        let differences = subject_differences(&stale, &current);
        assert_eq!(differences, ["release_blake3 differs from current inputs"]);

        let script = root.join(".work/check-release-workload.sh");
        let expected_root = original.evidence_root.display().to_string();
        let expected_cwd = root.display().to_string();
        write_executable(
            &script,
            &format!(
                "#!/bin/sh\ntest \"$PWD\" = {expected_cwd:?} || exit 41\ntest \"$A2_EVIDENCE_ROOT\" = {expected_root:?} || exit 42\ntest -z \"${{A2_CARDINAL+x}}\" || exit 43\ntest -f \"$A2_EVIDENCE_ROOT/release/shipped/release.json\" || exit 44\nprintf 'release-corpus: 0 recipes, 0 answered otherwise than written\\n'\n",
            ),
        );
        assert!(wrong_recipes(&script, root, Path::new("unused-oracle"), workload, Some(&original.release_blake3))
            .unwrap()
            .is_empty());

        let prior_a = std::fs::read_dir(&shipped)
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                (entry.file_name(), std::fs::read(entry.path()).unwrap())
            })
            .collect::<Vec<_>>();
        std::fs::remove_dir_all(&shipped).unwrap();
        crate::dossier::copy_input(&other, &shipped).unwrap();
        assert!(verify_release_workload_unchanged(root, workload, Some(&original.release_blake3)).is_err());
        std::fs::remove_dir_all(&shipped).unwrap();
        std::fs::create_dir_all(&shipped).unwrap();
        for (name, bytes) in prior_a {
            std::fs::write(shipped.join(name), bytes).unwrap();
        }
        verify_release_workload_unchanged(root, workload, Some(&original.release_blake3)).unwrap();

        let corrupting_script = root.join(".work/corrupt-release-workload.sh");
        write_executable(
            &corrupting_script,
            "#!/bin/sh\nprintf corrupted > \"$A2_EVIDENCE_ROOT/release/shipped/content.pack\"\nprintf 'release-corpus: 0 recipes, 0 answered otherwise than written\\n'\n",
        );
        assert!(wrong_recipes(
            &corrupting_script,
            root,
            Path::new("unused-oracle"),
            workload,
            Some(&original.release_blake3),
        )
        .is_err());
        assert!(resolve_release_workload(root, workload).is_err(), "a corrupted materialized release is rejected");
    }

    #[test]
    fn release_corpus_detection_requires_an_explicit_workload() {
        let tree = source_subject_tree();
        let root = &tree.0;
        let dir = root.join("verification/corpus/mutations/release");
        write(&dir.join("mutation.patch"), "patch bytes\n");
        write(
            &dir.join("expect"),
            "class semantic\npaths crates/base\ndetector recipe-class-mismatch\ncommand release-corpus\ncases roster-extra-file\n",
        );

        let error = expected_detection(
            root,
            "release",
            Path::new("missing-oracle"),
            Path::new("unused-cases"),
            None,
            Path::new("missing-launcher"),
            DetectionWorkload::None,
        )
        .unwrap_err();
        assert!(error.contains("explicitly selected shipped release"));
    }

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
    fn workload_selection_is_typed_per_expectation() {
        let release_expect = "class semantic\npaths crates/base\ndetector recipe-class-mismatch\ncommand release-corpus\ncases roster-extra-file\n";
        let shipped = Path::new(".work/evidence/release/shipped");
        assert!(matches!(workload_for_expect(release_expect, None), Err(error) if error.contains("explicitly selected shipped release")));
        assert_eq!(
            workload_for_expect(release_expect, Some(shipped)).unwrap(),
            DetectionWorkload::ReleaseCorpus { shipped_release: shipped },
        );

        let ordinary_expect = "class semantic\npaths crates/base\ndetector result-mismatch\ncases one\n";
        assert_eq!(workload_for_expect(ordinary_expect, Some(shipped)).unwrap(), DetectionWorkload::None);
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
    fn stale_binary_identity_does_not_hide_changed_sources_or_corpus() {
        let tree = source_subject_tree();
        let root = &tree.0;
        let original_source = source_subject(root).unwrap();
        let expect = Expect {
            class: Class::Semantic,
            paths: Some(vec!["crates/base".into()]),
            detector: "choice-privacy:leak".into(),
            cases: vec!["hidden-health-legal-choice-leakage".into()],
            selftest: None,
            command: CheckCommand::ChoicePrivacy,
            corpus: None,
            mode: "trace".into(),
            cases_file: None,
        };
        let first_corpus = corpus_digest(root, &expect, Path::new("unused" )).unwrap();
        let stale = DetectionSubject::NativeChoicePrivacy {
            engine_blake3: "1".repeat(64),
            engine_inputs_blake3: original_source.engine_inputs_blake3,
            adapter_blake3: "2".repeat(64),
            adapter_source_blake3: original_source.adapter_source_blake3,
            launcher_blake3: "3".repeat(64),
            profile_id: "reference-v1".into(),
            profile_blake3: "4".repeat(64),
            corpus_blake3: first_corpus,
        };

        write(&root.join("crates/base/src/lib.rs"), "pub fn source() -> u8 { 2 }\n");
        write(&root.join("verification/adapter/src/main.rs"), "fn main() { let _ = 2; }\n");
        write(&root.join("verification/corpus/legal-choice/cases.jsonl"), "{\"id\":\"second\"}\n");

        let current_source = source_subject(root).unwrap();
        let current = DetectionSubject::NativeChoicePrivacy {
            engine_blake3: "1".repeat(64),
            engine_inputs_blake3: current_source.engine_inputs_blake3,
            adapter_blake3: "2".repeat(64),
            adapter_source_blake3: current_source.adapter_source_blake3,
            launcher_blake3: "3".repeat(64),
            profile_id: "reference-v1".into(),
            profile_blake3: "4".repeat(64),
            corpus_blake3: corpus_digest(root, &expect, Path::new("unused" )).unwrap(),
        };
        let differences = subject_differences(&stale, &current);
        assert!(differences.iter().any(|difference| difference.contains("engine_inputs_blake3")));
        assert!(differences.iter().any(|difference| difference.contains("adapter_source_blake3")));
        assert!(differences.iter().any(|difference| difference.contains("corpus_blake3")));
        assert!(differences.iter().all(|difference| !difference.contains("adapter_blake3")));
        assert!(differences.iter().all(|difference| !difference.contains("engine_blake3")));
    }

    #[test]
    fn source_snapshot_accepts_only_the_exact_presentation_symlink() {
        let tree = source_subject_tree();
        let root = &tree.0;
        source_subject(root).unwrap();

        let link = root.join("crates/worldlab/src/report/templates/battle");
        std::fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink("../../../../battle-text/src/other", &link).unwrap();
        assert!(source_subject(root)
            .unwrap_err()
            .contains("presentation source symlink changed target"));

        std::fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink("../../../../battle-text/src/templates", &link).unwrap();
        let unexpected = root.join("crates/base/src/presentation");
        std::os::unix::fs::symlink("lib.rs", &unexpected).unwrap();
        assert!(source_subject(root)
            .unwrap_err()
            .contains("unexpected source symlink"));
    }

    #[cfg(unix)]
    #[test]
    fn retained_clean_binary_keeps_execute_bits_and_rejects_tampered_dedup_entries() {
        use std::os::unix::fs::PermissionsExt;

        let tree = source_subject_tree();
        let clean = tree.0.join("clean-adapter");
        write(&clean, "clean executable bytes\n");
        std::fs::set_permissions(&clean, std::fs::Permissions::from_mode(0o751)).unwrap();
        let evidence = tree.0.join("evidence");

        let retained = retain_clean_baseline(&clean, &evidence).unwrap();
        let mode = std::fs::symlink_metadata(&retained).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o751);

        std::fs::set_permissions(&retained, std::fs::Permissions::from_mode(0o640)).unwrap();
        assert!(retain_clean_baseline(&clean, &evidence)
            .unwrap_err()
            .contains("execute permissions differ"));

        std::fs::set_permissions(&retained, std::fs::Permissions::from_mode(0o751)).unwrap();
        std::fs::write(&retained, "tampered executable bytes\n").unwrap();
        assert!(retain_clean_baseline(&clean, &evidence)
            .unwrap_err()
            .contains("differs from its digest name"));
    }

    #[test]
    fn the_linked_crates_come_from_the_adapter_manifest() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let crates = linked_crates(&root).unwrap();
        assert!(crates.contains(&"crates/base".to_string()));
        // `a2-release` depends on `a2-battle`, `a2-story` and others through the workspace.
        assert!(crates.contains(&"crates/story".to_string()), "{crates:?}");
        let subject = source_subject(&root).expect("current source roster, including the approved presentation link");
        assert_eq!(subject.engine_inputs_blake3.len(), 64);
        assert_eq!(subject.adapter_source_blake3.len(), 64);
    }

    #[test]
    fn syncing_rewrites_only_changed_files_and_removes_stale_ones() {
        let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        let base = checkout
            .join(".work/tmp/harness")
            .join(format!("sync-{}", std::process::id()));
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
        let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        let base = checkout
            .join(".work/tmp/harness")
            .join(format!("engine-sync-{}", std::process::id()));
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
        write(&root.join("verification/adapter/build.rs"), "fn main() {}\n");
        write(&root.join("verification/adapter/src/main.rs"), "fn main() {}\n");
        write(&root.join("verification/adapter/tests/subject.rs"), "#[test] fn subject() {}\n");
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
        let copied_adapter_build_script = tree.join("verification/adapter/build.rs").is_file();
        let copied_adapter_source = tree.join("verification/adapter/src/main.rs").is_file();
        let copied_adapter_test = tree.join("verification/adapter/tests/subject.rs").is_file();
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
        assert!(copied_adapter_build_script, "adapter build script was not synced for mutation builds");
        assert!(copied_adapter_source, "adapter source was not synced for self-tests");
        assert!(copied_adapter_test, "adapter tests were not synced for harness self-tests");
        assert!(omitted_lean_package, "the Lean package should not be synced into the engine tree");
        assert!(adapter_cache_survives, "the persistent adapter build cache was removed");
        assert!(root_build_output_not_copied, "the source adapter target should not be copied");
        assert!(preserved_link, "repository symlinks must remain symlinks in the engine tree");
    }
}
