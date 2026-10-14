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
use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::process::Command;

use crate::evidence::{
    self, DetectionRecord, DetectionSubject, MutationArtifactDescriptor, MutationArtifactReference,
    MutationEvidence, MutationProcessReferences, MutationReportRunReferences,
    MutationSourceReferences, RetainedArtifact, RetainedDetectorRun, RetainedMutationArtifacts,
    RetainedProcessOutput,
};

static NEXT_RETAINED_ARTIFACT_TEMP: AtomicU64 = AtomicU64::new(0);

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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    for rel in crate::reproduce::engine_build_inputs() {
        sync_file(root, tree, &rel)?;
    }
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
fn run_selftest(tree: &Path, name: &str) -> Result<(bool, CapturedProcessOutput), String> {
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
    if text.contains("could not compile") {
        return Err("the mutated adapter's tests did not build; a build failure is not a detection".to_string());
    }
    let captured = CapturedProcessOutput::from(out);
    let passed = named_test_result(&captured.stdout, &captured.stderr, captured.exit_code, name)?;
    Ok((passed, captured))
}

struct BuiltAdapter {
    binary: PathBuf,
    output: CapturedProcessOutput,
}

fn adapter_build_args(manifest: &Path) -> Vec<OsString> {
    let mut args = ["build", "--locked", "--profile", "verif", "--manifest-path"]
        .map(OsString::from)
        .to_vec();
    args.push(manifest.as_os_str().to_owned());
    args.extend(["--bin", "a2-verification"].map(OsString::from));
    args
}

/// Builds the adapter in the tree, retaining the exact build output alongside the binary.
fn build_adapter(tree: &Path) -> Result<BuiltAdapter, String> {
    let built = Command::new("cargo")
        .args(adapter_build_args(&tree.join("verification/adapter/Cargo.toml")))
        .env("CARGO_TARGET_DIR", tree.join("target"))
        .current_dir(tree)
        .output()
        .map_err(|e| format!("cannot run cargo: {e}"))?;
    std::io::stdout().write_all(&built.stdout).map_err(|error| format!("write build output: {error}"))?;
    std::io::stderr().write_all(&built.stderr).map_err(|error| format!("write build diagnostics: {error}"))?;
    if !built.status.success() {
        return Err(format!("the adapter did not build in the engine tree: {}", String::from_utf8_lossy(&built.stderr)));
    }
    Ok(BuiltAdapter {
        binary: tree.join("target/verif/a2-verification"),
        output: CapturedProcessOutput::from(built),
    })
}

/// Keeps one immutable clean detector executable per exact content digest so later
/// register checks can rehash and inspect the baseline after the mutation build replaces it.
fn retain_clean_baseline(clean: &Path, evidence_root: &Path) -> Result<PathBuf, String> {
    use std::os::unix::fs::PermissionsExt;
    let source_metadata = std::fs::symlink_metadata(clean).map_err(|e| format!("{}: {e}", clean.display()))?;
    if !source_metadata.file_type().is_file() {
        return Err(format!("clean adapter is not a regular file: {}", clean.display()));
    }
    let source_mode = source_metadata.permissions().mode() & 0o777;
    if source_mode & 0o111 == 0 {
        return Err(format!("clean adapter has no execute permission: {}", clean.display()));
    }
    let bytes = evidence::read_regular_beneath(evidence_root, clean)?;
    let digest = evidence::digest_bytes(&bytes);
    let relative = Path::new("mutations/baselines").join(format!("{digest}.a2-verification"));
    let retained = retained_artifact(evidence_root, &relative, &bytes, source_mode)?;
    verify_retained_baseline(&retained.path, &digest, source_mode & 0o111)?;
    Ok(retained.path)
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

#[derive(Clone, Debug)]
struct CapturedProcessOutput {
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    exit_code: Option<i32>,
}

impl From<std::process::Output> for CapturedProcessOutput {
    fn from(output: std::process::Output) -> Self {
        Self { stdout: output.stdout, stderr: output.stderr, exit_code: output.status.code() }
    }
}

struct TemporaryArtifact(PathBuf);

impl Drop for TemporaryArtifact {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn canonical_evidence_root(evidence_root: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(evidence_root).map_err(|error| format!("{}: {error}", evidence_root.display()))?;
    let root = evidence_root.canonicalize().map_err(|error| format!("{}: {error}", evidence_root.display()))?;
    let metadata = std::fs::symlink_metadata(&root).map_err(|error| format!("{}: {error}", root.display()))?;
    if metadata.file_type().is_symlink() || !metadata.file_type().is_dir() {
        return Err(format!("evidence root is not a real directory: {}", root.display()));
    }
    Ok(root)
}

fn ensure_retained_directory(root: &Path, relative: &Path) -> Result<PathBuf, String> {
    if relative.is_absolute() {
        return Err("retained directory path must be relative".into());
    }
    let mut current = root.to_path_buf();
    for component in relative.components() {
        let std::path::Component::Normal(name) = component else {
            return Err(format!("invalid retained directory path: {}", relative.display()));
        };
        current.push(name);
        match std::fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.file_type().is_dir() => {
                return Err(format!("retained parent is not a real directory: {}", current.display()));
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                match std::fs::create_dir(&current) {
                    Ok(()) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                    Err(error) => return Err(format!("create {}: {error}", current.display())),
                }
                let metadata = std::fs::symlink_metadata(&current).map_err(|error| format!("{}: {error}", current.display()))?;
                if metadata.file_type().is_symlink() || !metadata.file_type().is_dir() {
                    return Err(format!("retained parent is not a real directory: {}", current.display()));
                }
            }
            Err(error) => return Err(format!("{}: {error}", current.display())),
        }
    }
    Ok(current)
}

#[cfg(unix)]
fn file_mode(metadata: &std::fs::Metadata) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    metadata.permissions().mode() & 0o777
}

#[cfg(not(unix))]
fn file_mode(_metadata: &std::fs::Metadata) -> u32 {
    0
}

fn retained_artifact(root: &Path, relative: &Path, bytes: &[u8], mode: u32) -> Result<RetainedArtifact, String> {
    use std::fs::OpenOptions;

    let parent_relative = relative.parent().ok_or("retained artifact has no parent")?;
    let parent = ensure_retained_directory(root, parent_relative)?;
    let file_name = relative.file_name().ok_or("retained artifact has no file name")?;
    let path = parent.join(file_name);
    let digest = evidence::digest_bytes(bytes);
    let verify_existing = || -> Result<RetainedArtifact, String> {
        let metadata = std::fs::symlink_metadata(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        if metadata.file_type().is_symlink() || !metadata.file_type().is_file() {
            return Err(format!("retained artifact is not a regular file: {}", path.display()));
        }
        let found = evidence::read_regular_beneath(root, &path)?;
        if found != bytes || file_mode(&metadata) != mode {
            return Err(format!("retained artifact collision differs: {}", path.display()));
        }
        Ok(RetainedArtifact {
            evidence_root: root.to_path_buf(),
            path: path.clone(),
            blake3: digest.clone(),
            byte_len: bytes.len() as u64,
            mode,
        })
    };
    match std::fs::symlink_metadata(&path) {
        Ok(_) => return verify_existing(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("{}: {error}", path.display())),
    }

    let mut temporary = None;
    for _ in 0..32 {
        let suffix = NEXT_RETAINED_ARTIFACT_TEMP.fetch_add(1, Ordering::Relaxed);
        let temp_path = parent.join(format!(".mutation-artifact-{}-{suffix}.tmp", std::process::id()));
        match OpenOptions::new().write(true).create_new(true).open(&temp_path) {
            Ok(mut file) => {
                let guard = TemporaryArtifact(temp_path.clone());
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    file.set_permissions(std::fs::Permissions::from_mode(mode))
                        .map_err(|error| format!("{}: {error}", temp_path.display()))?;
                }
                file.write_all(bytes).and_then(|()| file.sync_all())
                    .map_err(|error| format!("{}: {error}", temp_path.display()))?;
                temporary = Some(guard);
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(format!("create {}: {error}", temp_path.display())),
        }
    }
    let temporary = temporary.ok_or("could not allocate a unique retained artifact temporary")?;
    match std::fs::hard_link(&temporary.0, &path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => return verify_existing(),
        Err(error) => return Err(format!("retain {}: {error}", path.display())),
    }
    std::fs::File::open(&parent)
        .and_then(|directory| directory.sync_all())
        .map_err(|error| format!("sync retained artifact directory {}: {error}", parent.display()))?;
    let retained = verify_existing()?;
    drop(temporary);
    Ok(retained)
}

fn retained_process_output(
    root: &Path,
    id: &str,
    phase: &str,
    output: &CapturedProcessOutput,
) -> Result<RetainedProcessOutput, String> {
    let stdout = retained_artifact(root, Path::new("scratch").join(format!("{id}.{phase}.stdout")).as_path(), &output.stdout, 0o644)?;
    let stderr = retained_artifact(root, Path::new("scratch").join(format!("{id}.{phase}.stderr")).as_path(), &output.stderr, 0o644)?;
    Ok(RetainedProcessOutput { stdout, stderr, exit_code: output.exit_code })
}

fn retained_detector_run(
    root: &Path,
    id: &str,
    phase: &str,
    run: &DetectionRun,
) -> Result<RetainedDetectorRun, String> {
    let output = retained_process_output(root, id, &format!("{phase}.run"), &run.output)?;
    match &run.report {
        Some(bytes) => {
            let report = retained_artifact(root, Path::new("scratch").join(format!("{id}.{phase}.json")).as_path(), bytes, 0o644)?;
            Ok(RetainedDetectorRun::Report { report, output })
        }
        None => Ok(RetainedDetectorRun::ReleaseCorpus { output }),
    }
}

fn retain_mutant_adapter(evidence_root: &Path, binary: &Path) -> Result<RetainedArtifact, String> {
    let bytes = evidence::read_regular_beneath(evidence_root, binary)?;
    let metadata = std::fs::symlink_metadata(binary).map_err(|error| format!("{}: {error}", binary.display()))?;
    let mode = file_mode(&metadata);
    if mode & 0o111 == 0 {
        return Err(format!("mutated adapter is not executable: {}", binary.display()));
    }
    let digest = evidence::digest_bytes(&bytes);
    let relative = Path::new("mutations/binaries").join(format!("{digest}.a2-verification"));
    retained_artifact(evidence_root, &relative, &bytes, mode)
}

fn retained_existing_artifact(evidence_root: &Path, path: &Path, expected_digest: &str) -> Result<RetainedArtifact, String> {
    let bytes = evidence::read_regular_beneath(evidence_root, path)?;
    let metadata = std::fs::symlink_metadata(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let artifact = RetainedArtifact {
        evidence_root: evidence_root.to_path_buf(),
        path: path.to_path_buf(),
        blake3: evidence::digest_bytes(&bytes),
        byte_len: bytes.len() as u64,
        mode: file_mode(&metadata),
    };
    if artifact.blake3 != expected_digest {
        return Err(format!("retained executable differs from its digest: {}", path.display()));
    }
    if artifact.mode & 0o111 == 0 {
        return Err(format!("retained executable is not executable: {}", path.display()));
    }
    artifact.verify()?;
    Ok(artifact)
}

fn normalized_artifact_reference(root: &Path, artifact: &RetainedArtifact) -> Result<MutationArtifactReference, String> {
    if artifact.evidence_root != root {
        return Err(format!("retained artifact uses a different evidence root: {}", artifact.path.display()));
    }
    artifact.verify()?;
    let relative = artifact.path.strip_prefix(root).map_err(|_| {
        format!("retained artifact escapes its authority root: {}", artifact.path.display())
    })?;
    let text = relative.to_str().ok_or_else(|| format!("retained artifact path is not UTF-8: {}", relative.display()))?;
    if relative.is_absolute()
        || relative.components().any(|component| {
            matches!(component, std::path::Component::ParentDir | std::path::Component::RootDir | std::path::Component::Prefix(_))
        })
    {
        return Err(format!("invalid normalized artifact path: {text}"));
    }
    Ok(MutationArtifactReference {
        path: text.replace('\\', "/"),
        byte_len: artifact.byte_len,
        blake3: artifact.blake3.clone(),
        mode: artifact.mode,
    })
}

fn normalized_source_reference(root: &Path, path: &Path, expected_digest: &str) -> Result<MutationArtifactReference, String> {
    let bytes = evidence::read_regular_beneath(root, path)?;
    let digest = evidence::digest_bytes(&bytes);
    if digest != expected_digest {
        return Err(format!("mutation source differs from its result digest: {}", path.display()));
    }
    let relative = path.strip_prefix(root).map_err(|_| format!("mutation source escapes its trusted root: {}", path.display()))?;
    let text = relative.to_str().ok_or_else(|| format!("mutation source path is not UTF-8: {}", relative.display()))?;
    let metadata = std::fs::symlink_metadata(path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(MutationArtifactReference {
        path: text.replace('\\', "/"),
        byte_len: bytes.len() as u64,
        blake3: digest,
        mode: file_mode(&metadata),
    })
}

fn normalized_process_output(root: &Path, output: &RetainedProcessOutput) -> Result<MutationProcessReferences, String> {
    Ok(MutationProcessReferences {
        stdout: normalized_artifact_reference(root, &output.stdout)?,
        stderr: normalized_artifact_reference(root, &output.stderr)?,
        exit_code: output.exit_code,
    })
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct CompareReport {
    cases: Vec<CompareReportCase>,
    oracle_exit: i32,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct CompareReportCase {
    id: String,
    request: String,
    oracle: String,
    production: String,
    detector: serde_json::Value,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ChoicePrivacyReport {
    schema: String,
    cases: Vec<ChoicePrivacyReportCase>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ChoicePrivacyReportCase {
    id: String,
    contracts: Vec<String>,
    expectation: String,
    observed: String,
    surfaces: Vec<String>,
    status: String,
    detector: serde_json::Value,
    note: serde_json::Value,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct InfoReport {
    schema: String,
    cases: Vec<InfoReportCase>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct InfoReportCase {
    id: String,
    scenario: String,
    contracts: Vec<String>,
    kind: String,
    expectation: String,
    observed: String,
    surfaces: Vec<String>,
    status: String,
    detector: serde_json::Value,
    note: String,
}

struct ActualDetectorReport {
    failing: Vec<String>,
    detectors: Vec<String>,
}

fn registered_cases_path(root: &Path, expect: &Expect) -> Result<PathBuf, String> {
    match expect.command {
        CheckCommand::Compare => Ok(expect.cases_file.as_ref().map_or_else(|| default_cases(root), |path| root.join(path))),
        CheckCommand::Conform => Ok(root.join(expect.corpus.as_deref().ok_or("conform has no registered corpus")?)),
        CheckCommand::Info | CheckCommand::ChoicePrivacy | CheckCommand::ReleaseCorpus => Ok(root.to_path_buf()),
    }
}

fn mutation_cases_path(root: &Path, expect: &Expect, requested: Option<&Path>) -> Result<PathBuf, String> {
    match expect.command {
        CheckCommand::Compare | CheckCommand::Conform => {
            let registered = registered_cases_path(root, expect)?;
            if let Some(requested) = requested {
                let requested = root.join(requested);
                // Resolve aliases only for identity comparison; the detector reads the
                // expectation's path below, through the symlink-rejecting input reader.
                let registered_identity = registered.canonicalize().map_err(|error| {
                    format!("cannot resolve registered mutation cases {}: {error}", registered.display())
                })?;
                let requested_identity = requested.canonicalize().map_err(|error| {
                    format!("mutation --cases override is not the registered input: {}: {error}", requested.display())
                })?;
                if requested_identity != registered_identity {
                    return Err(format!(
                        "mutation --cases override is not registered by this expectation; use {}",
                        registered.display()
                    ));
                }
            }
            Ok(registered)
        }
        _ if requested.is_some() => Err(format!(
            "mutation --cases is not applicable to the registered {:?} detector",
            expect.command
        )),
        _ => Ok(default_cases(root)),
    }
}

pub(crate) fn default_cases(root: &Path) -> PathBuf {
    root.join("verification/corpus/hand-authored/arith-slice.jsonl")
}

fn expected_report_case_ids(root: &Path, expect: &Expect) -> Result<Vec<String>, String> {
    let mut ids = match expect.command {
        CheckCommand::Compare => {
            let path = registered_cases_path(root, expect)?;
            let bytes = evidence::read_regular_beneath(root, &path)?;
            let text = String::from_utf8(bytes).map_err(|error| format!("{} is not UTF-8: {error}", path.display()))?;
            crate::serve::records(&text)
                .into_iter()
                .enumerate()
                .map(|(index, line)| {
                    crate::wire::parse_request(line)
                        .map(|request| request.id)
                        .map_err(|error| format!("{} case {} is invalid: {error}", path.display(), index + 1))
                })
                .collect::<Result<Vec<_>, _>>()?
        }
        CheckCommand::Conform => {
            registered_conform_cases(root, expect)?.into_iter().map(|case| case.id).collect()
        }
        CheckCommand::Info => crate::ops::info::case_census()?,
        CheckCommand::ChoicePrivacy => crate::ops::choice_privacy::case_census(root)?,
        CheckCommand::ReleaseCorpus => return Err("release-corpus has no JSON detector report".into()),
    };
    if ids.is_empty() || ids.iter().any(String::is_empty) {
        return Err("registered detector input has an empty case census or identity".into());
    }
    ids.sort();
    if ids.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err("registered detector input repeats a case identity".into());
    }
    Ok(ids)
}

fn registered_conform_cases(root: &Path, expect: &Expect) -> Result<Vec<crate::trace::Case>, String> {
    let path = registered_cases_path(root, expect)?;
    let bytes = evidence::read_regular_beneath(root, &path)?;
    let text = String::from_utf8(bytes).map_err(|error| format!("{} is not UTF-8: {error}", path.display()))?;
    crate::serve::records(&text)
        .into_iter()
        .enumerate()
        .map(|(index, line)| {
            crate::trace::parse_case(line)
                .map_err(|error| format!("{} case {} is invalid: {error}", path.display(), index + 1))
        })
        .collect()
}

fn validate_conform_input_binding(
    report: &crate::trace::CaseReport,
    registered: &crate::trace::Case,
) -> Result<(), String> {
    if report.steps_requested != registered.steps.len() {
        return Err(format!("conform report step count differs from registered case {}", registered.id));
    }
    let crate::trace::InitializationEvidence::Observed { record } = &report.initialization else {
        return Err(format!("conform report has no observed initialization for {}", registered.id));
    };
    let init = parse_conform_record(record, "initialization", &registered.id)?;
    if init.kind != crate::wire2::Kind::Init
        || init.id != format!("{}.init", registered.id)
        || init.profile != registered.profile
        || init.domain != registered.domain
        || init.input != registered.params
    {
        return Err(format!("conform initialization record differs from registered case {}", registered.id));
    }
    for (step_index, raw_record) in report.prefix.iter().skip(1).enumerate() {
        let step = registered.steps.get(step_index).ok_or_else(|| {
            format!("conform report has an unregistered transition for case {}", registered.id)
        })?;
        let transition = parse_conform_record(raw_record, "transition", &registered.id)?;
        if transition.kind != crate::wire2::Kind::Transition
            || transition.id != format!("{}.s{}", registered.id, step_index + 1)
            || transition.profile != registered.profile
            || transition.domain != registered.domain
            || transition.input != step.input
        {
            return Err(format!(
                "conform transition {} differs from registered case {}",
                step_index + 1,
                registered.id
            ));
        }
        if transition.random.len() > step.random.len()
            || transition
                .random
                .iter()
                .zip(&step.random)
                .any(|(draw, supplied)| draw.value != *supplied)
        {
            return Err(format!(
                "conform transition {} random draws differ from registered case {}",
                step_index + 1,
                registered.id
            ));
        }
    }
    Ok(())
}

fn parse_conform_record(
    raw_record: &str,
    kind: &'static str,
    case_id: &str,
) -> Result<crate::wire2::Record, String> {
    match crate::wire2::parse_reply(raw_record)
        .map_err(|error| format!("conform {kind} record is invalid for {case_id}: {error}"))?
    {
        crate::wire2::Reply::Record(record) => Ok(*record),
        crate::wire2::Reply::Error { .. } => Err(format!("conform {kind} record is not a record for {case_id}")),
    }
}

fn require_exact_case_census(actual: &[String], expected: &[String]) -> Result<(), String> {
    if actual.is_empty() || actual.iter().any(String::is_empty) {
        return Err("detector report has an empty case census or identity".into());
    }
    let mut actual = actual.to_vec();
    actual.sort();
    if actual.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err("detector report repeats a case identity".into());
    }
    if actual != expected {
        return Err("detector report case census differs from its registered input".into());
    }
    Ok(())
}

fn report_detector(value: serde_json::Value, case_id: &str) -> Result<Option<String>, String> {
    match value {
        serde_json::Value::Null => Ok(None),
        serde_json::Value::String(detector) if !detector.is_empty() => Ok(Some(detector)),
        _ => Err(format!("detector report has an invalid detector for case {case_id}")),
    }
}

fn matched_integrity_failure(case: &crate::trace::CaseReport) -> Result<Option<String>, String> {
    if !case.divergences.is_empty() {
        return Ok(None);
    }
    let initialization = match &case.initialization {
        crate::trace::InitializationEvidence::Observed { record } => {
            let reply = crate::wire2::parse_reply(record)
                .map_err(|error| format!("case {} has invalid initialization evidence: {error}", case.id))?;
            let crate::wire2::Reply::Record(record) = reply else {
                return Err(format!("case {} initialization evidence is not a record", case.id));
            };
            match &record.result {
                crate::wire::ResultClass::IntegrityFailure(class) => Some(class.clone()),
                _ => None,
            }
        }
        crate::trace::InitializationEvidence::NotObserved => None,
    };
    if initialization.is_some() {
        return Ok(initialization);
    }
    for raw_record in case.prefix.iter().skip(1) {
        let reply = crate::wire2::parse_reply(raw_record)
            .map_err(|error| format!("case {} has invalid transition evidence: {error}", case.id))?;
        let crate::wire2::Reply::Record(record) = reply else {
            return Err(format!("case {} transition evidence is not a record", case.id));
        };
        if let crate::wire::ResultClass::IntegrityFailure(class) = &record.result {
            return Ok(Some(class.clone()));
        }
    }
    Ok(None)
}

/// Parses one command's actual report format, verifies its complete pinned input census,
/// and checks that its reported result agrees with the child process status.
fn actual_detector_report(root: &Path, expect: &Expect, bytes: &[u8], exit_code: Option<i32>) -> Result<ActualDetectorReport, String> {
    let expected_ids = expected_report_case_ids(root, expect)?;
    let mut report = ActualDetectorReport { failing: Vec::new(), detectors: Vec::new() };
    let mut integrity_diagnostics = 0;
    let expected_exit = match expect.command {
        CheckCommand::Compare => {
            let parsed: CompareReport = serde_json::from_slice(bytes).map_err(|error| format!("invalid compare report: {error}"))?;
            let ids: Vec<_> = parsed.cases.iter().map(|case| case.id.clone()).collect();
            require_exact_case_census(&ids, &expected_ids)?;
            for case in parsed.cases {
                if case.request.is_empty() || case.oracle.is_empty() || case.production.is_empty() {
                    return Err(format!("compare report has an incomplete row for {}", case.id));
                }
                let detector = report_detector(case.detector, &case.id)?;
                if let Some(detector) = detector {
                    if !["result-mismatch", "profile-mismatch", "id-mismatch", "oracle-protocol-error", "oracle-missing-reply"].contains(&detector.as_str()) {
                        return Err(format!("compare report has unknown detector {detector} for {}", case.id));
                    }
                    report.failing.push(case.id);
                    report.detectors.push(detector);
                }
                let _ = (&case.oracle, &case.production);
            }
            if report.failing.is_empty() && parsed.oracle_exit == 0 { 0 } else { 1 }
        }
        CheckCommand::Conform => {
            let parsed: crate::trace::SuiteReport = serde_json::from_slice(bytes).map_err(|error| format!("invalid conform report: {error}"))?;
            if parsed.schema != crate::trace::CONFORM_REPORT_SCHEMA {
                return Err(format!("unknown conform report schema {}", parsed.schema));
            }
            let ids: Vec<_> = parsed.cases.iter().map(|case| case.id.clone()).collect();
            require_exact_case_census(&ids, &expected_ids)?;
            let registered_cases = registered_conform_cases(root, expect)?;
            for case in &parsed.cases {
                let registered = registered_cases.iter().find(|registered| registered.id == case.id)
                    .ok_or_else(|| format!("conform report has an unregistered case {}", case.id))?;
                if case.mode.id() != expect.mode
                    || case.diagnostic
                    || case.steps_agreed > case.steps_requested
                    || case.prefix.iter().any(String::is_empty)
                    || case.note.as_ref().is_some_and(String::is_empty)
                    || case.divergences.iter().any(|divergence| {
                        divergence.step > case.steps_requested
                            || divergence.call.is_empty()
                            || divergence.field.is_empty()
                            || divergence.model.is_empty()
                            || divergence.production.is_empty()
                    })
                {
                    return Err(format!("conform report has an incomplete case {}", case.id));
                }
                crate::trace::validate_initialization_prefix(case)?;
                validate_conform_input_binding(case, registered)?;
                match case.status {
                    crate::status::Status::Pass
                        if case.divergences.is_empty()
                            && case.steps_agreed == case.steps_requested => {}
                    crate::status::Status::Fail => {
                        if matched_integrity_failure(case)?.is_some() {
                            integrity_diagnostics += 1;
                            continue;
                        }
                        let detector = case.divergences.first().map_or_else(
                            || "case-failure".to_string(),
                            |divergence| format!("divergence:{}", divergence.field),
                        );
                        if case.divergences.iter().any(|divergence| divergence.field.is_empty()) {
                            return Err(format!("conform report has an empty divergence field for {}", case.id));
                        }
                        report.failing.push(case.id.clone());
                        report.detectors.push(detector);
                    }
                    _ => return Err(format!("conform report contains a not-run or inconsistent case {}", case.id)),
                }
            }
            let aggregate = crate::status::aggregate(parsed.cases.iter().map(|case| case.status));
            if aggregate != parsed.status || !matches!(parsed.status, crate::status::Status::Pass | crate::status::Status::Fail) {
                return Err("conform report aggregate status is inconsistent or incomplete".into());
            }
            let has_failure = !report.failing.is_empty() || integrity_diagnostics > 0;
            if (parsed.status == crate::status::Status::Pass && has_failure)
                || (parsed.status == crate::status::Status::Fail && !has_failure)
            {
                return Err("conform report status disagrees with its case results".into());
            }
            u8::from(parsed.status != crate::status::Status::Pass) as i32
        }
        CheckCommand::ChoicePrivacy => {
            let parsed: ChoicePrivacyReport = serde_json::from_slice(bytes).map_err(|error| format!("invalid choice-privacy report: {error}"))?;
            if parsed.schema != "a2-verification-choice-privacy/1" {
                return Err(format!("unknown choice-privacy report schema {}", parsed.schema));
            }
            let ids: Vec<_> = parsed.cases.iter().map(|case| case.id.clone()).collect();
            require_exact_case_census(&ids, &expected_ids)?;
            for case in parsed.cases {
                if case.contracts.is_empty()
                    || case.contracts.iter().any(String::is_empty)
                    || case.expectation.is_empty()
                    || case.observed.is_empty()
                    || case.surfaces.iter().any(String::is_empty)
                {
                    return Err(format!("choice-privacy case {} has incomplete fields", case.id));
                }
                let detector = report_detector(case.detector, &case.id)?;
                match (case.status.as_str(), detector) {
                    ("pass", None) => {}
                    ("fail" | "integrity-failure", Some(detector)) => {
                        report.failing.push(case.id);
                        report.detectors.push(detector);
                    }
                    _ => return Err(format!("choice-privacy case {} has an incomplete or inconsistent status", case.id)),
                }
                let _ = (&case.contracts, &case.expectation, &case.observed, &case.surfaces, &case.note);
            }
            i32::from(!report.failing.is_empty())
        }
        CheckCommand::Info => {
            let parsed: InfoReport = serde_json::from_slice(bytes).map_err(|error| format!("invalid info report: {error}"))?;
            if parsed.schema != "a2-verification-info/1" {
                return Err(format!("unknown info report schema {}", parsed.schema));
            }
            let ids: Vec<_> = parsed.cases.iter().map(|case| case.id.clone()).collect();
            require_exact_case_census(&ids, &expected_ids)?;
            for case in parsed.cases {
                if case.scenario.is_empty()
                    || case.contracts.is_empty()
                    || case.contracts.iter().any(String::is_empty)
                    || case.kind.is_empty()
                    || case.expectation.is_empty()
                    || case.observed.is_empty()
                    || case.surfaces.iter().any(String::is_empty)
                {
                    return Err(format!("info case {} has incomplete fields", case.id));
                }
                let detector = report_detector(case.detector, &case.id)?;
                match (case.status.as_str(), detector) {
                    ("pass" | "observed-divergence", None) => {}
                    ("fail" | "integrity-failure", Some(detector)) => {
                        report.failing.push(case.id);
                        report.detectors.push(detector);
                    }
                    _ => return Err(format!("info case {} has an incomplete or inconsistent status", case.id)),
                }
                let _ = (&case.scenario, &case.contracts, &case.kind, &case.expectation, &case.observed, &case.surfaces, &case.note);
            }
            i32::from(!report.failing.is_empty())
        }
        CheckCommand::ReleaseCorpus => return Err("release-corpus has no JSON detector report".into()),
    };
    if exit_code != Some(expected_exit) {
        return Err("detector report result disagrees with its process status".into());
    }
    Ok(report)
}

fn retained_run_result(root: &Path, expect: &Expect, run: &RetainedDetectorRun) -> Result<(Vec<String>, Vec<String>, Option<i32>), String> {
    match (expect.command, run) {
        (CheckCommand::ReleaseCorpus, RetainedDetectorRun::ReleaseCorpus { output }) => {
            let stdout = output.stdout.verify()?;
            let text = String::from_utf8_lossy(&stdout);
            if !text.contains("release-corpus:") {
                return Err("retained release-corpus output has no verdict".into());
            }
            let failing: Vec<String> = text
                .lines()
                .filter_map(|line| line.strip_prefix("WRONG"))
                .filter_map(|line| line.split_whitespace().next())
                .map(str::to_string)
                .collect();
            let expected_exit_code = Some(if failing.is_empty() { 0 } else { 1 });
            if output.exit_code != expected_exit_code {
                return Err("retained release-corpus output disagrees with its process status".into());
            }
            let detectors = failing.iter().map(|_| "recipe-class-mismatch".to_string()).collect();
            Ok((failing, detectors, output.exit_code))
        }
        (CheckCommand::ReleaseCorpus, RetainedDetectorRun::Report { .. }) => {
            Err("release-corpus mutation cannot carry a fabricated JSON report".into())
        }
        (_, RetainedDetectorRun::ReleaseCorpus { .. }) => {
            Err("report-producing mutation omitted its raw JSON report".into())
        }
        (_, RetainedDetectorRun::Report { report, output }) => {
            let actual = actual_detector_report(root, expect, &report.verify()?, output.exit_code)?;
            Ok((actual.failing, actual.detectors, output.exit_code))
        }
    }
}

fn normalized_detector_run(root: &Path, run: &RetainedDetectorRun) -> Result<MutationReportRunReferences, String> {
    match run {
        RetainedDetectorRun::Report { report, output } => Ok(MutationReportRunReferences {
            report: normalized_artifact_reference(root, report)?,
            output: normalized_process_output(root, output)?,
        }),
        RetainedDetectorRun::ReleaseCorpus { .. } => Err("release-corpus run has no report file".into()),
    }
}

fn self_test_log_passed(output: &RetainedProcessOutput, test: &str) -> Result<bool, String> {
    let stdout = output.stdout.verify()?;
    let stderr = output.stderr.verify()?;
    named_test_result(&stdout, &stderr, output.exit_code, test)
}

fn named_test_result(stdout: &[u8], stderr: &[u8], exit_code: Option<i32>, test: &str) -> Result<bool, String> {
    let mut text = String::from_utf8_lossy(stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(stderr));
    let running: Vec<usize> = text
        .lines()
        .filter_map(|line| line.strip_prefix("running "))
        .filter_map(|line| line.split_once(' '))
        .filter_map(|(count, unit)| (unit == "test" || unit == "tests").then(|| count.parse().ok()).flatten())
        .collect();
    if running.as_slice() != [1] {
        return Err("self-test output must contain exactly one running test".into());
    }
    let result_lines: Vec<_> = text
        .lines()
        .filter(|line| line.starts_with("test ") && !line.starts_with("test result: "))
        .collect();
    if result_lines.len() != 1 {
        return Err("self-test output must contain exactly one named test result".into());
    }
    let (result_name, result) = result_lines[0]
        .strip_prefix("test ")
        .and_then(|line| line.split_once(" ... "))
        .ok_or("self-test output has a malformed named test result")?;
    if result_name != test {
        return Err(format!("self-test output names {result_name}, expected {test}"));
    }
    let test_passed = match result {
        "ok" => true,
        "FAILED" => false,
        other => return Err(format!("self-test output has an unknown result for {test}: {other}")),
    };
    let summary: Vec<_> = text.lines().filter_map(|line| line.strip_prefix("test result: ")).collect();
    if summary.len() != 1 {
        return Err("self-test output must contain exactly one final test summary".into());
    }
    let (summary_result, counts) = summary[0].split_once(". ").ok_or("self-test summary has no result separator")?;
    let counts: Vec<_> = counts.split(';').map(str::trim).collect();
    if counts.len() != 6 {
        return Err("self-test summary has an incomplete result census".into());
    }
    let count = |at: usize, label: &str| -> Result<usize, String> {
        let mut fields = counts[at].split_whitespace();
        let parsed = fields.next().and_then(|value| value.parse::<usize>().ok());
        let label_matches = fields.collect::<Vec<_>>().join(" ") == label;
        match (parsed, label_matches) {
            (Some(value), true) => Ok(value),
            _ => Err(format!("self-test summary has an invalid {label} count")),
        }
    };
    let passed = count(0, "passed")?;
    let failed = count(1, "failed")?;
    let ignored = count(2, "ignored")?;
    let measured = count(3, "measured")?;
    let _filtered = count(4, "filtered out")?;
    if !counts[5].strip_prefix("finished in ").is_some_and(|duration| !duration.is_empty()) {
        return Err("self-test summary has no finish duration".into());
    }
    let total = passed
        .checked_add(failed)
        .and_then(|count| count.checked_add(ignored))
        .and_then(|count| count.checked_add(measured))
        .ok_or("self-test summary count overflow")?;
    if total != 1
        || (summary_result == "ok" && (passed != 1 || failed != 0 || !test_passed))
        || (summary_result == "FAILED" && (passed != 0 || failed != 1 || test_passed))
        || !matches!(summary_result, "ok" | "FAILED")
    {
        return Err("self-test line and final summary disagree".into());
    }
    match (test_passed, exit_code) {
        (true, Some(0)) | (false, Some(101)) => Ok(test_passed),
        _ => Err("self-test result disagrees with its process exit status".into()),
    }
}

impl MutationEvidence {
    /// Verifies and normalizes the real files produced by this run for the mutation archive.
    pub(crate) fn artifact_descriptor(&self) -> Result<MutationArtifactDescriptor, String> {
        let descriptor = match &self.artifacts {
            RetainedMutationArtifacts::Semantic {
                source_root,
                patch,
                expect,
                clean_build,
                mutant_build,
                clean_run,
                mutant_run,
                clean_adapter,
                mutated_adapter,
            } => {
                if self.class != Class::Semantic.id() {
                    return Err("semantic artifacts are attached to a non-semantic result".into());
                }
                crate::dossier::safe_name(&self.id)?;
                let mutation_source = source_root.join("verification/corpus/mutations").join(&self.id);
                if patch != &mutation_source.join("mutation.patch") || expect != &mutation_source.join("expect") {
                    return Err("semantic artifact source paths do not match the mutation identity".into());
                }
                let source = MutationSourceReferences {
                    patch: normalized_source_reference(source_root, patch, &self.patch_blake3)?,
                    expect: normalized_source_reference(source_root, expect, &self.expect_blake3)?,
                };
                let expect_text = String::from_utf8(evidence::read_regular_beneath(source_root, expect)?)
                    .map_err(|error| format!("mutation expectation is not UTF-8: {error}"))?;
                let parsed = parse_expect(&expect_text)?;
                if parsed.class != Class::Semantic || parsed.selftest.is_some() || parsed.detector != self.detector {
                    return Err("semantic artifact sources differ from the mutation result".into());
                }
                let mut expected_cases = parsed.cases.clone();
                expected_cases.sort();
                if expected_cases != self.expected_failing_cases {
                    return Err("mutation expectation cases differ from the result".into());
                }
                let (clean_failing, _, clean_exit) = retained_run_result(source_root, &parsed, clean_run)?;
                let actual_clean_mismatches = clean_failing.len().max(usize::from(clean_exit != Some(0)));
                if actual_clean_mismatches != self.unmutated_mismatches {
                    return Err("retained clean run differs from the recorded mismatch count".into());
                }
                if clean_build.exit_code != Some(0) || mutant_build.exit_code != Some(0) {
                    return Err("retained adapter build did not succeed".into());
                }
                let (mutant_failing, mutant_detectors, mutant_exit) = retained_run_result(source_root, &parsed, mutant_run)?;
                let mut mutant_failing = mutant_failing;
                mutant_failing.sort();
                if mutant_failing != self.failing_cases {
                    return Err("retained mutant report differs from the recorded failing cases".into());
                }
                let detected = actual_clean_mismatches == 0
                    && mutant_exit == Some(1)
                    && !mutant_failing.is_empty()
                    && mutant_detectors.iter().all(|detector| *detector == parsed.detector)
                    && mutant_failing == self.expected_failing_cases;
                if detected != self.detected {
                    return Err("retained mutant report differs from the recorded detection result".into());
                }
                let clean_build = normalized_process_output(&self.artifacts.evidence_root(), clean_build)?;
                let mutant_build = normalized_process_output(&self.artifacts.evidence_root(), mutant_build)?;
                let evidence_root = self.artifacts.evidence_root();
                let clean_adapter = normalized_artifact_reference(&evidence_root, clean_adapter)?;
                let mutated_adapter = normalized_artifact_reference(&evidence_root, mutated_adapter)?;
                if mutated_adapter.blake3 != self.mutated_adapter_blake3 || mutated_adapter.mode & 0o111 == 0 {
                    return Err("retained mutant adapter differs from the semantic mutation result".into());
                }
                if clean_adapter.mode & 0o111 == 0 {
                    return Err("retained clean adapter is not executable".into());
                }
                match (parsed.command, clean_run, mutant_run) {
                    (CheckCommand::ReleaseCorpus, RetainedDetectorRun::ReleaseCorpus { output: clean }, RetainedDetectorRun::ReleaseCorpus { output: mutant }) => {
                        MutationArtifactDescriptor::ReleaseCorpus {
                            source,
                            clean_build,
                            mutant_build,
                            clean_run: normalized_process_output(&evidence_root, clean)?,
                            mutant_run: normalized_process_output(&evidence_root, mutant)?,
                            clean_adapter,
                            mutated_adapter,
                        }
                    }
                    (CheckCommand::ReleaseCorpus, _, _) => return Err("release-corpus mutation artifacts omit required raw run outputs".into()),
                    (_, RetainedDetectorRun::Report { .. }, RetainedDetectorRun::Report { .. }) => MutationArtifactDescriptor::Report {
                        source,
                        clean_build,
                        mutant_build,
                        clean_run: normalized_detector_run(&evidence_root, clean_run)?,
                        mutant_run: normalized_detector_run(&evidence_root, mutant_run)?,
                        clean_adapter,
                        mutated_adapter,
                    },
                    _ => return Err("report-producing mutation artifacts omit a required report".into()),
                }
            }
            RetainedMutationArtifacts::HarnessSelfTest { source_root, patch, expect, clean_test, mutant_test } => {
                if self.class != Class::Harness.id() || !self.mutated_adapter_blake3.is_empty() {
                    return Err("harness self-test must not claim a mutated engine executable".into());
                }
                crate::dossier::safe_name(&self.id)?;
                let mutation_source = source_root.join("verification/corpus/mutations").join(&self.id);
                if patch != &mutation_source.join("mutation.patch") || expect != &mutation_source.join("expect") {
                    return Err("self-test source paths do not match the mutation identity".into());
                }
                let source = MutationSourceReferences {
                    patch: normalized_source_reference(source_root, patch, &self.patch_blake3)?,
                    expect: normalized_source_reference(source_root, expect, &self.expect_blake3)?,
                };
                let expect_text = String::from_utf8(evidence::read_regular_beneath(source_root, expect)?)
                    .map_err(|error| format!("mutation expectation is not UTF-8: {error}"))?;
                let parsed = parse_expect(&expect_text)?;
                if parsed.class != Class::Harness || parsed.detector != self.detector || parsed.selftest.is_none() {
                    return Err("self-test artifacts do not match the named harness mutation".into());
                }
                let test = parsed.selftest.as_ref().expect("checked above");
                let expected_cases = vec![test.clone()];
                if self.detector != format!("selftest:{test}") || self.expected_failing_cases != expected_cases {
                    return Err("harness self-test identity differs from the recorded expectation".into());
                }
                let clean_output = normalized_process_output(&self.artifacts.evidence_root(), clean_test)?;
                if clean_output.exit_code != Some(0) || !self_test_log_passed(clean_test, test)? {
                    return Err("retained clean self-test was not successful".into());
                }
                let mutant_output = normalized_process_output(&self.artifacts.evidence_root(), mutant_test)?;
                let mutant_passed = self_test_log_passed(mutant_test, test)?;
                let mutant_failing = if mutant_passed { Vec::new() } else { expected_cases.clone() };
                if (mutant_output.exit_code == Some(0)) != mutant_passed
                    || mutant_failing != self.failing_cases
                    || (!mutant_passed) != self.detected
                {
                    return Err("retained mutant self-test differs from the recorded result".into());
                }
                MutationArtifactDescriptor::SelfTest {
                    source,
                    clean_test: clean_output,
                    mutant_test: mutant_output,
                }
            }
        };
        Ok(descriptor)
    }
}

impl RetainedMutationArtifacts {
    fn evidence_root(&self) -> PathBuf {
        match self {
            Self::Semantic { clean_build, .. } => clean_build.stdout.evidence_root.clone(),
            Self::HarnessSelfTest { clean_test, .. } => clean_test.stdout.evidence_root.clone(),
        }
    }
}

/// Runs one mutation from `mutation_dir` (holding `mutation.patch` and `expect`), with the
/// engine tree and the detection record under `evidence`. Case inputs are pinned by the
/// expectation, or to the default comparison corpus; a caller cannot replace that subject.
pub fn check(
    root: &Path,
    mutation_dir: &Path,
    oracle: &Path,
    requested_cases: Option<&Path>,
    evidence: &Path,
) -> Result<MutationEvidence, String> {
    let id = mutation_dir.file_name().and_then(|n| n.to_str()).ok_or("bad mutation dir")?.to_string();
    crate::dossier::safe_name(&id)?;
    let source_root = root.canonicalize().map_err(|error| format!("{}: {error}", root.display()))?;
    let mutation_source = source_root.join("verification/corpus/mutations").join(&id);
    let patch = mutation_source.join("mutation.patch");
    let expect_path = mutation_source.join("expect");
    let expect_bytes = evidence::read_regular_beneath(&source_root, &expect_path)?;
    let expect_text = String::from_utf8(expect_bytes).map_err(|error| format!("mutation expectation is not UTF-8: {error}"))?;
    let expect = parse_expect(&expect_text)?;
    let cases_path = mutation_cases_path(&source_root, &expect, requested_cases)?;
    if expect.selftest.is_none() && expect.command != CheckCommand::ReleaseCorpus {
        expected_report_case_ids(&source_root, &expect)?;
    }
    let evidence = canonical_evidence_root(evidence)?;
    let selected_release = evidence.join("release/shipped");
    let workload = workload_for_expect(&expect_text, Some(&selected_release))?;
    validate_workload(root, workload)?;
    let patch_bytes = evidence::read_regular_beneath(&source_root, &patch)?;
    let patch_text = String::from_utf8(patch_bytes).map_err(|error| format!("mutation patch is not UTF-8: {error}"))?;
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

    let tree = evidence.join(tree_name(&source_root));
    let _lock = TreeLock::take(&tree)?;
    let mut present = crates.clone();
    present.extend(identity_crates(root)?);
    present.sort();
    present.dedup();
    sync_engine_tree(root, &tree, &crates, &present)?;

    let clean_build = if expect.class == Class::Harness {
        None
    } else {
        Some(build_adapter(&tree)?)
    };
    let clean_adapter = match &clean_build {
        Some(clean) => {
            let digest = evidence::digest_file(&clean.binary)?;
            let path = retain_clean_baseline(&clean.binary, &evidence)?;
            Some(retained_existing_artifact(&evidence, &path, &digest)?)
        }
        None => None,
    };
    let baseline_adapter = clean_adapter.as_ref().map(|artifact| artifact.path.clone());
    let launcher = evidence::executing_executable_path()
        .map_err(|e| format!("cannot locate adapter executable: {e}"))?;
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
    let clean_run = if let Some(clean) = &clean_build {
        let report = tree.join("report.clean.json");
        let _ = std::fs::remove_file(&report);
        Some(run_report(
            &clean.binary,
            &expect,
            &source_root,
            oracle,
            &cases_path,
            &report,
            workload,
            expected_release_blake3.as_deref(),
        )?)
    } else {
        None
    };
    let unmutated_mismatches = clean_run.as_ref().map_or(0, |run| run.failing.len().max(usize::from(run.exit_code != Some(0))));

    // Whatever happens from here, the patched files are restored from the repository.
    let outcome = run_patched(
        &tree,
        &patch,
        &expect,
        &source_root,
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
    let outcome = outcome?;
    verify_release_workload_unchanged(&source_root, workload, expected_release_blake3.as_deref())?;

    let (failing, shaped, binary_digest, artifacts) = match outcome {
        PatchedRun::Semantic { failing, shaped, binary, build_output, detector_run } => {
            let clean = clean_run.as_ref().ok_or("semantic mutation omitted its clean detector run")?;
            let clean_build_output = clean_build.as_ref().ok_or("semantic mutation omitted its clean build")?;
            let clean_build = retained_process_output(&evidence, &id, "clean.build", &clean_build_output.output)?;
            let mutant_build = retained_process_output(&evidence, &id, "mutant.build", &build_output)?;
            let clean_run = retained_detector_run(&evidence, &id, "clean", clean)?;
            let mutant_run = retained_detector_run(&evidence, &id, "mutant", &detector_run)?;
            let mutated_adapter = retain_mutant_adapter(&evidence, &binary)?;
            let digest = mutated_adapter.blake3.clone();
            let artifacts = RetainedMutationArtifacts::Semantic {
                source_root: source_root.clone(),
                patch: patch.clone(),
                expect: expect_path.clone(),
                clean_build,
                mutant_build,
                clean_run,
                mutant_run,
                clean_adapter: clean_adapter.clone().ok_or("semantic mutation omitted its clean executable")?,
                mutated_adapter,
            };
            (failing, shaped, digest, artifacts)
        }
        PatchedRun::HarnessSelfTest { failing, shaped, clean_test, mutant_test } => {
            let clean_test = retained_process_output(&evidence, &id, "clean.test", &clean_test)?;
            let mutant_test = retained_process_output(&evidence, &id, "mutant.test", &mutant_test)?;
            let artifacts = RetainedMutationArtifacts::HarnessSelfTest {
                source_root: source_root.clone(),
                patch: patch.clone(),
                expect: expect_path.clone(),
                clean_test,
                mutant_test,
            };
            (failing, shaped, String::new(), artifacts)
        }
    };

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
        artifacts,
    };
    record.artifact_descriptor()?;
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
    verify_release_workload_unchanged(&source_root, workload, expected_release_blake3.as_deref())?;
    std::fs::write(dir.join(format!("{}.json", det.id)), text).map_err(|e| e.to_string())?;
    Ok(record)
}

/// Applies the patch in the tree and judges the result. Returns the failing case ids,
/// whether the failure has the expected shape, and the adapter's digest.
struct DetectionRun {
    failing: Vec<String>,
    detectors: Vec<String>,
    exit_code: Option<i32>,
    output: CapturedProcessOutput,
    report: Option<Vec<u8>>,
}

enum PatchedRun {
    Semantic {
        failing: Vec<String>,
        shaped: bool,
        binary: PathBuf,
        build_output: CapturedProcessOutput,
        detector_run: DetectionRun,
    },
    HarnessSelfTest {
        failing: Vec<String>,
        shaped: bool,
        clean_test: CapturedProcessOutput,
        mutant_test: CapturedProcessOutput,
    },
}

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
) -> Result<PatchedRun, String> {
    let clean_test = if let Some(test) = &expect.selftest {
        let (passed, output) = run_selftest(tree, test)?;
        if !passed {
            return Err(format!("self-test {test} fails on the unpatched sources"));
        }
        Some(output)
    } else {
        None
    };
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
        let (passed, mutant_test) = run_selftest(tree, test)?;
        return Ok(PatchedRun::HarnessSelfTest {
            failing: if passed { Vec::new() } else { vec![test.clone()] },
            shaped: !passed,
            clean_test: clean_test.ok_or("harness mutation omitted its clean self-test run")?,
            mutant_test,
        });
    }
    let built = build_adapter(tree)
        .map_err(|_| "the mutated adapter did not build; a build failure is not a detection".to_string())?;
    let report_path = tree.join("report.mutant.json");
    let _ = std::fs::remove_file(&report_path);
    let detector_run = run_report(
        &built.binary,
        expect,
        root,
        oracle,
        cases_path,
        &report_path,
        workload,
        expected_release_blake3,
    )?;
    let shaped = unmutated_mismatches == 0
        && detector_run.exit_code == Some(1)
        && !detector_run.failing.is_empty()
        && detector_run.detectors.iter().all(|d| *d == expect.detector);
    Ok(PatchedRun::Semantic {
        failing: detector_run.failing.clone(),
        shaped,
        binary: built.binary,
        build_output: built.output,
        detector_run,
    })
}

/// The recipes a `release-corpus` run reports as answered otherwise than written.
fn wrong_recipes(
    binary: &Path,
    root: &Path,
    oracle: &Path,
    workload: DetectionWorkload<'_>,
    expected_release_blake3: Option<&str>,
) -> Result<(Vec<String>, CapturedProcessOutput), String> {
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
    let failing: Vec<String> = text
        .lines()
        .filter_map(|l| l.strip_prefix("WRONG"))
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_string)
        .collect();
    let expected_exit_code = Some(if failing.is_empty() { 0 } else { 1 });
    if out.status.code() != expected_exit_code {
        return Err("release-corpus verdict disagrees with its process status".into());
    }
    Ok((failing, CapturedProcessOutput::from(out)))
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
) -> Result<DetectionRun, String> {
    if expect.command == CheckCommand::ReleaseCorpus {
        // The recipes are derived from the release under test, which the mutated binary
        // cannot rebuild: it is run from the real root.
        let (failing, output) = wrong_recipes(binary, root, oracle, workload, expected_release_blake3)?;
        let detectors = failing.iter().map(|_| "recipe-class-mismatch".to_string()).collect();
        let exit = if failing.is_empty() { Some(0) } else { Some(1) };
        return Ok(DetectionRun { failing, detectors, exit_code: exit, output, report: None });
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
    let report_root = report_path.parent().and_then(Path::parent).ok_or("report path is not inside a mutation tree")?;
    let report_bytes = evidence::read_regular_beneath(report_root, report_path)
        .map_err(|error| format!("the run left no regular report: {error}"))?;
    let exit_code = ran.status.code();
    let actual = actual_detector_report(root, expect, &report_bytes, exit_code)?;
    Ok(DetectionRun {
        failing: actual.failing,
        detectors: actual.detectors,
        exit_code,
        output: CapturedProcessOutput::from(ran),
        report: Some(report_bytes),
    })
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

    #[test]
    fn adapter_build_selects_only_the_semantic_detector_binary() {
        let manifest = Path::new("engine-tree/verification/adapter/Cargo.toml");
        let args = adapter_build_args(manifest);
        let args: Vec<_> = args.iter().map(|arg| arg.to_string_lossy().into_owned()).collect();
        assert_eq!(
            args,
            [
                "build",
                "--locked",
                "--profile",
                "verif",
                "--manifest-path",
                "engine-tree/verification/adapter/Cargo.toml",
                "--bin",
                "a2-verification",
            ]
        );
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

    fn retained_output(root: &Path, id: &str, phase: &str, stdout: &[u8], code: i32) -> RetainedProcessOutput {
        retained_process_output(
            root,
            id,
            phase,
            &CapturedProcessOutput {
                stdout: stdout.to_vec(),
                stderr: Vec::new(),
                exit_code: Some(code),
            },
        )
        .unwrap()
    }

    fn retained_report_run(root: &Path, id: &str, report: &[u8], exit_code: i32) -> RetainedDetectorRun {
        let report = retained_artifact(root, &Path::new("mutations/reports").join(format!("{id}.json")), report, 0o644).unwrap();
        let output = retained_output(root, id, "run", b"choice-privacy: report retained\n", exit_code);
        RetainedDetectorRun::Report { report, output }
    }

    struct SyntheticCounterModel;

    impl crate::trace::Model for SyntheticCounterModel {
        fn ask(&mut self, line: &str) -> Result<String, crate::trace::ModelError> {
            let request = crate::wire2::parse_request(line, |domain| crate::ops::find_domain(domain).is_some())
                .map_err(|error| crate::trace::ModelError::Io(format!("invalid model request: {error}")))?;
            let driver = crate::ops::find_domain(&request.domain)
                .ok_or_else(|| crate::trace::ModelError::Io("unknown synthetic counter".into()))?;
            let record = driver.answer(&request)
                .map_err(|error| crate::trace::ModelError::Io(format!("model answer failed: {error}")))?;
            Ok(crate::wire2::encode_record(&record))
        }
    }

    struct EmptyEventsModel;

    impl crate::trace::Model for EmptyEventsModel {
        fn ask(&mut self, line: &str) -> Result<String, crate::trace::ModelError> {
            let request = crate::wire2::parse_request(line, |domain| crate::ops::find_domain(domain).is_some())
                .map_err(|error| crate::trace::ModelError::Io(format!("invalid model request: {error}")))?;
            let driver = crate::ops::find_domain(&request.domain)
                .ok_or_else(|| crate::trace::ModelError::Io("unknown synthetic counter".into()))?;
            let mut record = driver.answer(&request)
                .map_err(|error| crate::trace::ModelError::Io(format!("model answer failed: {error}")))?;
            record.events.clear();
            Ok(crate::wire2::encode_record(&record))
        }
    }

    fn synthetic_counter_case(id: &str, steps: &str) -> String {
        format!(
            "{{\"id\":\"{id}\",\"profile\":\"reference-v1\",\"domain\":\"synthetic-counter\",\
             \"params\":{{\"limit\":\"5\",\"schema\":\"synthetic-counter.params/1\",\"start\":\"0\"}},\
             \"steps\":[{steps}]}}"
        )
    }

    fn register_conform_case(root: &Path, case: &str) -> Expect {
        let corpus = Path::new("verification/corpus/synthetic-counter/r6-case.jsonl");
        write(&root.join(corpus), &format!("{case}\n"));
        parse_expect(&format!(
            "class semantic\npaths crates/base\ndetector result-mismatch\ncases r6-case\ncommand conform\ncorpus {}\n",
            corpus.display()
        )).unwrap()
    }

    fn synthetic_counter_suite(case: &str) -> Vec<u8> {
        let case = crate::trace::parse_case(case).unwrap();
        let result = crate::trace::run_case(
            &crate::ops::synthetic_counter::CLEAN,
            &mut SyntheticCounterModel,
            &case,
            crate::trace::Mode::Trace,
        );
        let suite = crate::trace::SuiteReport {
            schema: crate::trace::CONFORM_REPORT_SCHEMA.to_string(),
            status: result.status,
            cases: vec![result],
        };
        serde_json::to_vec(&suite).unwrap()
    }

    #[test]
    fn conform_pass_with_zero_steps_requires_its_initialization_prefix() {
        let tree = source_subject_tree();
        let root = &tree.0;
        let case = synthetic_counter_case("r6-case", "");
        let expect = register_conform_case(root, &case);
        let report = synthetic_counter_suite(&case);
        let value: serde_json::Value = serde_json::from_slice(&report).unwrap();
        assert_eq!(value["cases"][0]["status"], "pass");
        assert_eq!(value["cases"][0]["steps_requested"], 0);
        assert_eq!(value["cases"][0]["prefix"].as_array().unwrap().len(), 1);
        actual_detector_report(root, &expect, &report, Some(0)).unwrap();

        let mut missing_prefix = value;
        missing_prefix["cases"][0]["prefix"] = serde_json::json!([]);
        let missing_prefix = serde_json::to_vec(&missing_prefix).unwrap();
        assert!(
            actual_detector_report(root, &expect, &missing_prefix, Some(0)).is_err(),
            "a valid initialization record cannot be dropped from a passing zero-step trace"
        );
    }

    #[test]
    fn conform_empty_event_divergence_is_a_complete_detector_record() {
        let tree = source_subject_tree();
        let root = &tree.0;
        let case = synthetic_counter_case(
            "r6-case",
            "{\"input\":{\"add\":{\"n\":\"1\"}},\"random\":[]}",
        );
        let expect = register_conform_case(root, &case);
        let parsed_case = crate::trace::parse_case(&case).unwrap();
        let case_report = crate::trace::run_case(
            &crate::ops::synthetic_counter::CLEAN,
            &mut EmptyEventsModel,
            &parsed_case,
            crate::trace::Mode::Trace,
        );
        assert_eq!(case_report.status, crate::status::Status::Fail);
        assert_eq!(case_report.divergences[0].field, "events");
        let report = crate::trace::SuiteReport {
            schema: crate::trace::CONFORM_REPORT_SCHEMA.to_string(),
            status: case_report.status,
            cases: vec![case_report],
        };
        let actual = actual_detector_report(root, &expect, &serde_json::to_vec(&report).unwrap(), Some(1)).unwrap();
        assert_eq!(actual.failing, ["r6-case"]);
        assert_eq!(actual.detectors, ["divergence:events"]);
    }

    #[test]
    fn conform_wire_requires_schema_initialization_and_nullable_note() {
        let tree = source_subject_tree();
        let root = &tree.0;
        let case = synthetic_counter_case("r6-case", "");
        let expect = register_conform_case(root, &case);
        let report = synthetic_counter_suite(&case);
        actual_detector_report(root, &expect, &report, Some(0)).unwrap();

        let value: serde_json::Value = serde_json::from_slice(&report).unwrap();
        let mut missing_schema = value.clone();
        missing_schema.as_object_mut().unwrap().remove("schema");
        assert!(actual_detector_report(root, &expect, &serde_json::to_vec(&missing_schema).unwrap(), Some(0)).is_err());

        let mut missing_initialization = value.clone();
        missing_initialization["cases"][0].as_object_mut().unwrap().remove("initialization");
        assert!(actual_detector_report(root, &expect, &serde_json::to_vec(&missing_initialization).unwrap(), Some(0)).is_err());

        let mut missing_nullable_note = value.clone();
        missing_nullable_note["cases"][0].as_object_mut().unwrap().remove("note");
        assert!(actual_detector_report(root, &expect, &serde_json::to_vec(&missing_nullable_note).unwrap(), Some(0)).is_err());

        let mut not_observed_pass = value.clone();
        not_observed_pass["cases"][0]["initialization"] = serde_json::json!({"status":"not-observed"});
        assert!(actual_detector_report(root, &expect, &serde_json::to_vec(&not_observed_pass).unwrap(), Some(0)).is_err());

        let mut not_observed_failure = value.clone();
        not_observed_failure["status"] = serde_json::json!("fail");
        not_observed_failure["cases"][0]["status"] = serde_json::json!("fail");
        not_observed_failure["cases"][0]["initialization"] = serde_json::json!({"status":"not-observed"});
        not_observed_failure["cases"][0]["prefix"] = serde_json::json!([]);
        assert!(actual_detector_report(root, &expect, &serde_json::to_vec(&not_observed_failure).unwrap(), Some(1)).is_err());

        let mut unknown_initialization = value;
        unknown_initialization["cases"][0]["initialization"] = serde_json::json!({"status":"legacy-unknown"});
        assert!(actual_detector_report(root, &expect, &serde_json::to_vec(&unknown_initialization).unwrap(), Some(0)).is_err());
    }

    #[test]
    fn conform_zero_step_no_state_pass_retains_its_initialization_result() {
        let tree = source_subject_tree();
        let root = &tree.0;
        let case = synthetic_counter_case("r6-case", "").replace("\"limit\":\"5\"", "\"limit\":\"0\"");
        let expect = register_conform_case(root, &case);
        let report = synthetic_counter_suite(&case);
        actual_detector_report(root, &expect, &report, Some(0)).unwrap();

        let mut value: serde_json::Value = serde_json::from_slice(&report).unwrap();
        value["cases"][0]["steps_requested"] = serde_json::json!(1);
        assert!(
            actual_detector_report(root, &expect, &serde_json::to_vec(&value).unwrap(), Some(0)).is_err(),
            "a no-state initialization cannot pass nonempty work"
        );
    }

    #[test]
    fn matched_integrity_initialization_failure_is_not_a_semantic_detection() {
        let tree = source_subject_tree();
        let root = &tree.0;
        let case = synthetic_counter_case("r6-case", "");
        let expect = register_conform_case(root, &case);
        let mut report: serde_json::Value =
            serde_json::from_slice(&synthetic_counter_suite(&case)).unwrap();
        let record_line = report["cases"][0]["initialization"]["record"]
            .as_str()
            .unwrap();
        let crate::wire2::Reply::Record(mut record) = crate::wire2::parse_reply(record_line).unwrap() else {
            panic!("suite writer returned non-record initialization evidence")
        };
        record.result = crate::wire::ResultClass::IntegrityFailure(crate::ops::UNCLASSIFIED.to_string());
        record.post = crate::wire::Json::Null;
        report["cases"][0]["initialization"]["record"] = serde_json::Value::String(crate::wire2::comparable(&record));
        report["status"] = serde_json::json!("fail");
        report["cases"][0]["status"] = serde_json::json!("fail");
        report["cases"][0]["prefix"] = serde_json::json!([]);
        report["cases"][0]["note"] = serde_json::json!("matched initialization integrity failure: unclassified");

        let actual = actual_detector_report(root, &expect, &serde_json::to_vec(&report).unwrap(), Some(1)).unwrap();
        assert!(actual.failing.is_empty());
        assert!(actual.detectors.is_empty());
    }

    #[test]
    fn matched_integrity_transition_failure_is_not_a_semantic_detection() {
        let tree = source_subject_tree();
        let root = &tree.0;
        let case = synthetic_counter_case(
            "r6-case",
            "{\"input\":{\"add\":{\"n\":\"1\"}},\"random\":[]},\
             {\"input\":{\"add\":{\"n\":\"1\"}},\"random\":[]}",
        );
        let expect = register_conform_case(root, &case);
        let mut report: serde_json::Value =
            serde_json::from_slice(&synthetic_counter_suite(&case)).unwrap();
        let record_line = report["cases"][0]["prefix"][2].as_str().unwrap();
        let crate::wire2::Reply::Record(mut record) = crate::wire2::parse_reply(record_line).unwrap() else {
            panic!("suite writer returned non-record transition evidence")
        };
        record.result = crate::wire::ResultClass::IntegrityFailure(crate::ops::UNCLASSIFIED.to_string());
        record.post = crate::wire::Json::Null;
        report["cases"][0]["prefix"][2] = serde_json::Value::String(crate::wire2::comparable(&record));
        report["status"] = serde_json::json!("fail");
        report["cases"][0]["status"] = serde_json::json!("fail");
        report["cases"][0]["note"] = serde_json::json!("matched step 2 integrity failure: unclassified");

        let actual = actual_detector_report(root, &expect, &serde_json::to_vec(&report).unwrap(), Some(1)).unwrap();
        assert!(actual.failing.is_empty());
        assert!(actual.detectors.is_empty());
    }

    #[test]
    fn conform_report_step_count_must_match_the_registered_case() {
        let tree = source_subject_tree();
        let root = &tree.0;
        let zero_steps = synthetic_counter_case("r6-case", "");
        let registered_one_step = synthetic_counter_case(
            "r6-case",
            "{\"input\":{\"add\":{\"n\":\"1\"}},\"random\":[]}",
        );
        let expect = register_conform_case(root, &registered_one_step);
        let report = synthetic_counter_suite(&zero_steps);
        assert!(
            actual_detector_report(root, &expect, &report, Some(0)).is_err(),
            "matching IDs cannot substitute a zero-step run for the registered one-step case"
        );
    }

    #[test]
    fn conform_initialization_record_must_match_registered_parameters_and_domain() {
        let tree = source_subject_tree();
        let root = &tree.0;
        let case = synthetic_counter_case("r6-case", "");
        let expect = register_conform_case(root, &case);
        let report = synthetic_counter_suite(&case);
        let mut value: serde_json::Value = serde_json::from_slice(&report).unwrap();
        let record = value["cases"][0]["initialization"]["record"].as_str().unwrap();
        let forged = record
            .replace("\"domain\":\"synthetic-counter\"", "\"domain\":\"other-domain\"")
            .replace("\"start\":\"0\"", "\"start\":\"1\"");
        assert_ne!(record, forged);
        value["cases"][0]["initialization"]["record"] = serde_json::json!(forged);
        value["cases"][0]["prefix"][0] = serde_json::json!(forged);
        assert!(
            actual_detector_report(root, &expect, &serde_json::to_vec(&value).unwrap(), Some(0)).is_err(),
            "a self-consistent initialization record cannot replace the registered domain or params"
        );
    }

    #[test]
    fn retained_choice_report_requires_the_actual_complete_case_census_and_schema() {
        use std::process::ExitCode;

        let tree = source_subject_tree();
        let source_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        let expect = parse_expect(include_str!("../../corpus/mutations/hidden-health-legal-choice-leakage/expect")).unwrap();
        let report_path = tree.0.join("choice-privacy-report.json");
        assert_eq!(crate::ops::choice_privacy::run_choice_privacy(&source_root, Some(&report_path)), ExitCode::SUCCESS);
        let actual = std::fs::read(&report_path).unwrap();
        let parsed = retained_run_result(&source_root, &expect, &retained_report_run(&tree.0, "clean-choice", &actual, 0)).unwrap();
        assert!(parsed.0.is_empty(), "the unmodified report writer supplies the positive control");

        let mut empty: serde_json::Value = serde_json::from_slice(&actual).unwrap();
        empty["cases"] = serde_json::json!([]);
        let empty = serde_json::to_vec(&empty).unwrap();
        assert!(
            retained_run_result(&source_root, &expect, &retained_report_run(&tree.0, "empty-choice", &empty, 0)).is_err(),
            "an empty clean report must not count as a passing comparison"
        );

        let mut unexecuted: serde_json::Value = serde_json::from_slice(&actual).unwrap();
        unexecuted["cases"][0]["status"] = serde_json::json!("not-run");
        let unexecuted = serde_json::to_vec(&unexecuted).unwrap();
        assert!(
            retained_run_result(&source_root, &expect, &retained_report_run(&tree.0, "unexecuted-choice", &unexecuted, 0)).is_err(),
            "a report containing an unexecuted case must not count as complete"
        );

        let mut incomplete: serde_json::Value = serde_json::from_slice(&actual).unwrap();
        incomplete["cases"][0]["expectation"] = serde_json::json!("");
        let incomplete = serde_json::to_vec(&incomplete).unwrap();
        assert!(
            retained_run_result(&source_root, &expect, &retained_report_run(&tree.0, "incomplete-choice", &incomplete, 0)).is_err(),
            "a report with an empty required field must not count as complete"
        );

        let mut unknown_schema: serde_json::Value = serde_json::from_slice(&actual).unwrap();
        unknown_schema["schema"] = serde_json::json!("a2-verification-choice-privacy/999");
        let unknown_schema = serde_json::to_vec(&unknown_schema).unwrap();
        assert!(
            retained_run_result(&source_root, &expect, &retained_report_run(&tree.0, "unknown-schema", &unknown_schema, 0)).is_err(),
            "an unknown detector report version must fail closed"
        );
    }

    #[test]
    fn mutation_case_overrides_must_match_registered_inputs() {
        let tree = source_subject_tree();
        let root = &tree.0;
        write(&default_cases(root), "default cases\n");
        let custom = root.join("verification/corpus/registered.jsonl");
        write(&custom, "registered cases\n");

        let compare = parse_expect(
            "class semantic\npaths crates/base\ndetector result-mismatch\ncommand compare\ncases a\ncases-file verification/corpus/registered.jsonl\n",
        )
        .unwrap();
        assert_eq!(
            mutation_cases_path(root, &compare, Some(Path::new("verification/corpus/registered.jsonl"))).unwrap(),
            custom
        );

        let conform_path = root.join("verification/corpus/world/registered.jsonl");
        write(&conform_path, "registered conform cases\n");
        let conform = parse_expect(
            "class semantic\npaths crates/base\ndetector divergence:post\ncommand conform\ncorpus verification/corpus/world/registered.jsonl\nmode trace\ncases a\n",
        )
        .unwrap();
        assert_eq!(
            mutation_cases_path(root, &conform, Some(Path::new("verification/corpus/world/registered.jsonl"))).unwrap(),
            conform_path
        );

        let default_compare = parse_expect(
            "class semantic\npaths crates/base\ndetector result-mismatch\ncommand compare\ncases a\n",
        )
        .unwrap();
        let error = mutation_cases_path(root, &default_compare, Some(Path::new("verification/corpus/registered.jsonl")))
            .unwrap_err();
        assert!(error.contains("not registered by this expectation"));
    }

    #[test]
    fn unregistered_mutation_cases_fail_before_creating_evidence() {
        let tree = source_subject_tree();
        let root = &tree.0;
        let mutation_dir = root.join("verification/corpus/mutations/sample");
        write(&mutation_dir.join("mutation.patch"), "patch source\n");
        write(&default_cases(root), "default cases\n");
        write(
            &mutation_dir.join("expect"),
            "class semantic\npaths crates/base\ndetector result-mismatch\ncommand compare\ncases a\n",
        );
        let override_path = root.join("verification/corpus/unregistered.jsonl");
        write(&override_path, "unregistered cases\n");
        let evidence = root.join("evidence");
        let error = match check(root, &mutation_dir, Path::new("unused-oracle"), Some(&override_path), &evidence) {
            Err(error) => error,
            Ok(_) => panic!("unregistered cases unexpectedly ran"),
        };
        assert!(error.contains("mutation --cases override is not registered by this expectation"));
        assert!(!evidence.exists(), "case binding must be checked before evidence or engine-tree writes");
    }

    #[cfg(unix)]
    #[test]
    fn self_test_result_rejects_interruption_without_a_cargo_summary() {
        let tree = source_subject_tree();
        let name = "mutation::tests::named_self_test";
        let interrupted = Command::new("sh")
            .args(["-c", &format!("printf 'running 1 test\\ntest {name} ... FAILED\\n'; kill -TERM $$")])
            .output()
            .unwrap();
        assert_eq!(interrupted.status.code(), None);
        let interrupted = retained_process_output(&tree.0, "selftest-interrupted", "test", &CapturedProcessOutput::from(interrupted)).unwrap();
        assert!(
            self_test_log_passed(&interrupted, name).is_err(),
            "a named FAILED line before signal termination is not a completed failing test"
        );

        let failed = Command::new("sh")
            .args([
                "-c",
                &format!(
                    "printf 'running 1 test\\ntest {name} ... FAILED\\n\\nfailures:\\n    {name}\\n\\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.00s\\n'; exit 101"
                ),
            ])
            .output()
            .unwrap();
        assert_eq!(failed.status.code(), Some(101));
        let failed = retained_process_output(&tree.0, "selftest-failed", "test", &CapturedProcessOutput::from(failed)).unwrap();
        assert_eq!(self_test_log_passed(&failed, name).unwrap(), false);

        let failure_log = format!(
            "running 1 test\ntest {name} ... FAILED\n\nfailures:\n    {name}\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.00s\n"
        );
        let duplicate_summary = format!("{failure_log}test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.00s\n");
        assert!(named_test_result(duplicate_summary.as_bytes(), &[], Some(101), name).is_err());
        let contradictory_summary = failure_log.replace(
            "test result: FAILED. 0 passed; 1 failed",
            "test result: ok. 1 passed; 0 failed",
        );
        assert!(named_test_result(contradictory_summary.as_bytes(), &[], Some(101), name).is_err());
        let unrelated_result = failure_log.replace(
            "test result:",
            "test mutation::tests::other ... ok\ntest result:",
        );
        assert!(named_test_result(unrelated_result.as_bytes(), &[], Some(101), name).is_err());

        let passed = Command::new("sh")
            .args([
                "-c",
                &format!(
                    "printf 'running 1 test\\ntest {name} ... ok\\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.00s\\n'; exit 0"
                ),
            ])
            .output()
            .unwrap();
        let passed = retained_process_output(&tree.0, "selftest-passed", "test", &CapturedProcessOutput::from(passed)).unwrap();
        assert!(self_test_log_passed(&passed, name).unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn clean_baseline_retention_never_writes_through_a_mutations_symlink() {
        use std::os::unix::fs::PermissionsExt;

        let tree = source_subject_tree();
        let evidence = tree.0.join("evidence");
        let clean = evidence.join("clean-adapter");
        write(&clean, "clean executable bytes\n");
        std::fs::set_permissions(&clean, std::fs::Permissions::from_mode(0o755)).unwrap();
        let outside_mutations = tree.0.join("outside/mutations");
        std::fs::create_dir_all(&outside_mutations).unwrap();
        std::fs::create_dir_all(&evidence).unwrap();
        std::os::unix::fs::symlink(&outside_mutations, evidence.join("mutations")).unwrap();
        let digest = evidence::digest_file(&clean).unwrap();
        let outside_baseline = outside_mutations.join("baselines").join(format!("{digest}.a2-verification"));

        assert!(retain_clean_baseline(&clean, &evidence).is_err());
        assert!(!outside_baseline.exists(), "a symlinked retention parent must be rejected before writing");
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
            .0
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

    #[cfg(unix)]
    #[test]
    fn retained_artifacts_reject_collisions_and_symlink_ancestry() {
        let tree = source_subject_tree();
        let evidence = canonical_evidence_root(&tree.0.join("evidence")).unwrap();
        let artifact = retained_artifact(&evidence, Path::new("scratch/collision"), b"original", 0o644).unwrap();
        let same = retained_artifact(&evidence, Path::new("scratch/collision"), b"original", 0o644).unwrap();
        assert_eq!(artifact.blake3, same.blake3);
        assert!(retained_artifact(&evidence, Path::new("scratch/collision"), b"replacement", 0o644).is_err());
        assert!(retained_artifact(&evidence, Path::new("scratch/collision"), b"original", 0o600).is_err());

        let outside = tree.0.join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("artifact"), b"original").unwrap();
        std::fs::remove_dir_all(evidence.join("scratch")).unwrap();
        std::os::unix::fs::symlink(&outside, evidence.join("scratch")).unwrap();
        assert!(artifact.verify().unwrap_err().contains("symlink"));
    }

    #[cfg(unix)]
    #[test]
    fn report_certificate_describes_only_bound_relative_artifacts() {
        use crate::evidence::RetainedMutationArtifacts;

        let tree = source_subject_tree();
        let source_root = tree.0.canonicalize().unwrap();
        let evidence_root = canonical_evidence_root(&tree.0.join("evidence")).unwrap();
        let mutation_dir = source_root.join("verification/corpus/mutations/sample");
        let patch = mutation_dir.join("mutation.patch");
        let expect = mutation_dir.join("expect");
        write(&patch, "patch source\n");
        let request = r#"{"v":1,"id":"a","profile":"reference-v1","op":{"mul-div":{"a":"7","b":"3","c":"2"}}}"#;
        write(&default_cases(&source_root), &format!("{request}\n"));
        write(
            &expect,
            "class semantic\npaths crates/base\ndetector result-mismatch\ncommand compare\ncases a\n",
        );
        let patch_blake3 = evidence::digest_file(&patch).unwrap();
        let expect_blake3 = evidence::digest_file(&expect).unwrap();

        let parsed_request = crate::wire::parse_request(request).unwrap();
        let response = crate::wire::Response {
            id: parsed_request.id.clone(),
            profile: parsed_request.profile,
            implementation: "test-oracle".into(),
            outcome: crate::serve::execute(&parsed_request),
        };
        let oracle = source_root.join(".work/oracle.sh");
        write_executable(
            &oracle,
            &format!("#!/bin/sh\ncat >/dev/null\nprintf '%s\\n' '{}'\n", crate::wire::encode_response(&response)),
        );
        let clean_report = serde_json::to_vec(&crate::compare::run(&oracle, &[request]).unwrap()).unwrap();
        let mut mutant_report: serde_json::Value = serde_json::from_slice(&clean_report).unwrap();
        mutant_report["cases"][0]["detector"] = serde_json::json!("result-mismatch");
        let mutant_report = serde_json::to_vec(&mutant_report).unwrap();

        let clean_build = retained_output(&evidence_root, "sample", "clean.build", b"clean build\n", 0);
        let mutant_build = retained_output(&evidence_root, "sample", "mutant.build", b"mutant build\n", 0);
        let clean_run = retained_detector_run(
            &evidence_root,
            "sample",
            "clean",
            &DetectionRun {
                failing: Vec::new(),
                detectors: Vec::new(),
                exit_code: Some(0),
                output: CapturedProcessOutput { stdout: b"clean run\n".to_vec(), stderr: Vec::new(), exit_code: Some(0) },
                report: Some(clean_report),
            },
        )
        .unwrap();
        let mutant_run = retained_detector_run(
            &evidence_root,
            "sample",
            "mutant",
            &DetectionRun {
                failing: vec!["a".into()],
                detectors: vec!["result-mismatch".into()],
                exit_code: Some(1),
                output: CapturedProcessOutput { stdout: b"mutant run\n".to_vec(), stderr: Vec::new(), exit_code: Some(1) },
                report: Some(mutant_report),
            },
        )
        .unwrap();
        let clean_bytes = b"clean executable\n";
        let mutant_bytes = b"mutated executable\n";
        let clean_adapter = retained_artifact(
            &evidence_root,
            Path::new("mutations/baselines/clean.a2-verification"),
            clean_bytes,
            0o755,
        )
        .unwrap();
        let mutated_adapter = retained_artifact(
            &evidence_root,
            Path::new("mutations/binaries/mutated.a2-verification"),
            mutant_bytes,
            0o755,
        )
        .unwrap();
        let mut record = MutationEvidence {
            id: "sample".into(),
            class: "semantic".into(),
            patch_blake3,
            expect_blake3,
            mutated_adapter_blake3: mutated_adapter.blake3.clone(),
            detector: "result-mismatch".into(),
            expected_failing_cases: vec!["a".into()],
            failing_cases: vec!["a".into()],
            unmutated_mismatches: 0,
            detected: true,
            artifacts: RetainedMutationArtifacts::Semantic {
                source_root: source_root.clone(),
                patch,
                expect,
                clean_build,
                mutant_build,
                clean_run,
                mutant_run,
                clean_adapter,
                mutated_adapter,
            },
        };

        let descriptor = record.artifact_descriptor().unwrap();
        let json = serde_json::to_string(&descriptor).unwrap();
        assert!(json.contains("\"kind\":\"report\""));
        assert!(json.contains("verification/corpus/mutations/sample/mutation.patch"));
        assert!(json.contains("scratch/sample.mutant.json"));
        assert!(!json.contains(source_root.as_os_str().to_str().unwrap()));
        assert!(!json.contains(evidence_root.as_os_str().to_str().unwrap()));
        record.id = "different-mutation".into();
        assert!(record
            .artifact_descriptor()
            .unwrap_err()
            .contains("source paths do not match the mutation identity"));
    }

    #[cfg(unix)]
    #[test]
    fn release_and_self_test_certificates_omit_inapplicable_artifact_roles() {
        use crate::evidence::RetainedMutationArtifacts;

        let tree = source_subject_tree();
        let source_root = tree.0.canonicalize().unwrap();
        let evidence_root = canonical_evidence_root(&tree.0.join("evidence")).unwrap();

        let release_id = "release-sample";
        let release_dir = source_root.join("verification/corpus/mutations").join(release_id);
        let release_patch = release_dir.join("mutation.patch");
        let release_expect = release_dir.join("expect");
        write(&release_patch, "release patch\n");
        write(
            &release_expect,
            "class semantic\npaths crates/base\ndetector recipe-class-mismatch\ncommand release-corpus\ncases wrong-one\n",
        );
        let clean_build = retained_output(&evidence_root, release_id, "clean.build", b"clean build\n", 0);
        let mutant_build = retained_output(&evidence_root, release_id, "mutant.build", b"mutant build\n", 0);
        let clean_run = retained_detector_run(
            &evidence_root,
            release_id,
            "clean",
            &DetectionRun {
                failing: Vec::new(),
                detectors: Vec::new(),
                exit_code: Some(0),
                output: CapturedProcessOutput {
                    stdout: b"release-corpus: 1 recipes, 0 answered otherwise than written\n".to_vec(),
                    stderr: Vec::new(),
                    exit_code: Some(0),
                },
                report: None,
            },
        )
        .unwrap();
        let mutant_run = retained_detector_run(
            &evidence_root,
            release_id,
            "mutant",
            &DetectionRun {
                failing: vec!["wrong-one".into()],
                detectors: vec!["recipe-class-mismatch".into()],
                exit_code: Some(1),
                output: CapturedProcessOutput {
                    stdout: b"release-corpus: 1 recipes, 1 answered otherwise than written\nWRONG    wrong-one production changed\n".to_vec(),
                    stderr: Vec::new(),
                    exit_code: Some(1),
                },
                report: None,
            },
        )
        .unwrap();
        let clean_adapter = retained_artifact(
            &evidence_root,
            Path::new("mutations/baselines/release-clean.a2-verification"),
            b"release clean executable",
            0o755,
        )
        .unwrap();
        let mutated_adapter = retained_artifact(
            &evidence_root,
            Path::new("mutations/binaries/release-mutant.a2-verification"),
            b"release mutant executable",
            0o755,
        )
        .unwrap();
        let release = MutationEvidence {
            id: release_id.into(),
            class: "semantic".into(),
            patch_blake3: evidence::digest_file(&release_patch).unwrap(),
            expect_blake3: evidence::digest_file(&release_expect).unwrap(),
            mutated_adapter_blake3: mutated_adapter.blake3.clone(),
            detector: "recipe-class-mismatch".into(),
            expected_failing_cases: vec!["wrong-one".into()],
            failing_cases: vec!["wrong-one".into()],
            unmutated_mismatches: 0,
            detected: true,
            artifacts: RetainedMutationArtifacts::Semantic {
                source_root: source_root.clone(),
                patch: release_patch,
                expect: release_expect,
                clean_build,
                mutant_build,
                clean_run,
                mutant_run,
                clean_adapter,
                mutated_adapter,
            },
        };
        let release_json = serde_json::to_string(&release.artifact_descriptor().unwrap()).unwrap();
        assert!(release_json.contains("\"kind\":\"release-corpus\""));
        assert!(release_json.contains("release-sample.mutant.run.stdout"));
        assert!(!release_json.contains("\"report\""));

        let test_id = "self-test-sample";
        let test_name = "mutation::tests::synthetic_self_test";
        let test_dir = source_root.join("verification/corpus/mutations").join(test_id);
        let patch = test_dir.join("mutation.patch");
        let expect = test_dir.join("expect");
        write(&patch, "self-test patch\n");
        write(
            &expect,
            &format!("class harness\npaths verification/adapter/src\nselftest {test_name}\n"),
        );
        let clean_test = retained_output(
            &evidence_root,
            test_id,
            "clean.test",
            format!("running 1 test\ntest {test_name} ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n").as_bytes(),
            0,
        );
        let mutant_test = retained_output(
            &evidence_root,
            test_id,
            "mutant.test",
            format!("running 1 test\ntest {test_name} ... FAILED\n\nfailures:\n    {test_name}\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n").as_bytes(),
            101,
        );
        let self_test = MutationEvidence {
            id: test_id.into(),
            class: "harness".into(),
            patch_blake3: evidence::digest_file(&patch).unwrap(),
            expect_blake3: evidence::digest_file(&expect).unwrap(),
            mutated_adapter_blake3: String::new(),
            detector: format!("selftest:{test_name}"),
            expected_failing_cases: vec![test_name.into()],
            failing_cases: vec![test_name.into()],
            unmutated_mismatches: 0,
            detected: true,
            artifacts: RetainedMutationArtifacts::HarnessSelfTest {
                source_root,
                patch,
                expect,
                clean_test,
                mutant_test,
            },
        };
        let self_test_json = serde_json::to_string(&self_test.artifact_descriptor().unwrap()).unwrap();
        assert!(self_test_json.contains("\"kind\":\"self-test\""));
        assert!(self_test_json.contains("self-test-sample.mutant.test.stdout"));
        assert!(!self_test_json.contains("\"mutated_adapter\""));
        assert!(!self_test_json.contains("\"report\""));
    }

    #[test]
    fn conform_transition_input_must_match_the_registered_case() {
        let tree = source_subject_tree();
        let root = &tree.0;
        let registered_case = synthetic_counter_case(
            "r6-case",
            "{\"input\":{\"add\":{\"n\":\"1\"}},\"random\":[]}",
        );
        let altered_case = synthetic_counter_case(
            "r6-case",
            "{\"input\":{\"add\":{\"n\":\"2\"}},\"random\":[]}",
        );
        let expect = register_conform_case(root, &registered_case);
        let report = synthetic_counter_suite(&altered_case);
        assert!(
            actual_detector_report(root, &expect, &report, Some(0)).is_err(),
            "same identity and step count cannot substitute a different registered input"
        );
    }

    #[test]
    fn conform_transition_draws_must_match_the_registered_random_supply() {
        let tree = source_subject_tree();
        let root = &tree.0;
        let registered_case = synthetic_counter_case(
            "r6-case",
            "{\"input\":{\"roll\":{\"bound\":\"3\"}},\"random\":[\"4\"]}",
        );
        let altered_case = synthetic_counter_case(
            "r6-case",
            "{\"input\":{\"roll\":{\"bound\":\"3\"}},\"random\":[\"5\"]}",
        );
        let expect = register_conform_case(root, &registered_case);
        let report = synthetic_counter_suite(&altered_case);
        assert!(
            actual_detector_report(root, &expect, &report, Some(0)).is_err(),
            "a report cannot substitute a different value for a registered random supply"
        );
    }

    #[test]
    fn conform_partial_failure_binds_only_its_retained_prefix() {
        let tree = source_subject_tree();
        let root = &tree.0;
        let case = synthetic_counter_case(
            "r6-case",
            "{\"input\":{\"add\":{\"n\":\"1\"}},\"random\":[]},\
             {\"input\":{\"add\":{\"n\":\"1\"}},\"random\":[]}",
        );
        let expect = register_conform_case(root, &case);
        let mut report: serde_json::Value =
            serde_json::from_slice(&synthetic_counter_suite(&case)).unwrap();
        report["status"] = serde_json::json!("fail");
        report["cases"][0]["status"] = serde_json::json!("fail");
        report["cases"][0]["steps_agreed"] = serde_json::json!(1);
        report["cases"][0]["prefix"]
            .as_array_mut()
            .unwrap()
            .truncate(2);
        report["cases"][0]["divergences"] = serde_json::json!([{
            "step": 2,
            "call": "transition",
            "field": "input",
            "model": "registered input",
            "production": "different input"
        }]);

        let actual = actual_detector_report(root, &expect, &serde_json::to_vec(&report).unwrap(), Some(1)).unwrap();
        assert_eq!(actual.failing, ["r6-case"]);
        assert_eq!(actual.detectors, ["divergence:input"]);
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
        let evidence = tree.0.join("evidence");
        let clean = evidence.join("clean-adapter");
        write(&clean, "clean executable bytes\n");
        std::fs::set_permissions(&clean, std::fs::Permissions::from_mode(0o751)).unwrap();

        let retained = retain_clean_baseline(&clean, &evidence).unwrap();
        let mode = std::fs::symlink_metadata(&retained).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o751);

        std::fs::set_permissions(&retained, std::fs::Permissions::from_mode(0o640)).unwrap();
        let digest = evidence::digest_bytes(b"clean executable bytes\n");
        assert!(verify_retained_baseline(&retained, &digest, 0o111)
            .unwrap_err()
            .contains("execute permissions differ"));
        assert!(retain_clean_baseline(&clean, &evidence)
            .unwrap_err()
            .contains("retained artifact collision differs"));

        std::fs::set_permissions(&retained, std::fs::Permissions::from_mode(0o751)).unwrap();
        std::fs::write(&retained, "tampered executable bytes\n").unwrap();
        assert!(verify_retained_baseline(&retained, &digest, 0o111)
            .unwrap_err()
            .contains("differs from its digest name"));
        assert!(retain_clean_baseline(&clean, &evidence)
            .unwrap_err()
            .contains("retained artifact collision differs"));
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
        let write_bytes = |path: &Path, contents: &[u8]| {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, contents).unwrap();
        };
        let lean_inputs = crate::reproduce::engine_build_inputs();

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
        write(&root.join("verification/lean/Aincrad/Unrelated.lean"), "def unrelated := 1\n");
        for rel in &lean_inputs {
            let bytes = std::fs::read(checkout.join(rel)).unwrap();
            write_bytes(&root.join(rel), &bytes);
        }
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
        let copied_lean_inputs = lean_inputs.len() == 7
            && lean_inputs.iter().all(|rel| {
                std::fs::read(tree.join(rel)).ok() == std::fs::read(checkout.join(rel)).ok()
            });
        let omitted_lean_cache = !tree.join("verification/lean/.lake").exists();
        let omitted_unrelated_lean_source = !tree.join("verification/lean/Aincrad/Unrelated.lean").exists();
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
        assert!(copied_lean_inputs, "all seven embedded Lean build inputs must be copied byte-for-byte");
        assert!(omitted_lean_cache, "the Lean package cache should not be synced into the engine tree");
        assert!(omitted_unrelated_lean_source, "unembedded Lean sources should not be synced into the engine tree");
        assert!(adapter_cache_survives, "the persistent adapter build cache was removed");
        assert!(root_build_output_not_copied, "the source adapter target should not be copied");
        assert!(preserved_link, "repository symlinks must remain symlinks in the engine tree");
    }

    #[test]
    fn syncing_engine_tree_copies_only_the_embedded_lean_build_inputs() {
        let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        let base = checkout
            .join(".work/tmp/harness")
            .join(format!("engine-lean-sync-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (root, tree) = (base.join("root"), base.join("tree"));
        let write = |path: &Path, contents: &str| {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, contents).unwrap();
        };
        let write_bytes = |path: &Path, contents: &[u8]| {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, contents).unwrap();
        };
        let embedded_inputs = [
            "verification/lean/Aincrad/Audit/Main.lean",
            "verification/lean/Aincrad/Audit/Fingerprint.lean",
            "verification/lean/Aincrad/Audit/Registry.lean",
            "verification/lean/Aincrad/Audit/Sha256.lean",
            "verification/lean/lakefile.toml",
            "verification/lean/lake-manifest.json",
            "verification/lean/lean-toolchain",
        ];

        write(&root.join("Cargo.toml"), "[workspace]\nmembers = [ ]\n");
        write(&root.join("rust-toolchain.toml"), "[toolchain]\nchannel = 'stable'\n");
        write(&root.join(".cargo/config.toml"), "[build]\n");
        write(&root.join("Cargo.lock"), "version = 4\n");
        write(&root.join("docs/NUMERIC-ENVELOPE.md"), "numeric envelope\n");
        write(&root.join("tools/identity"), "identity\n");
        write(&root.join("content/pack.kdl"), "pack\n");
        write(&root.join("verification/adapter/Cargo.toml"), "[package]\n");
        write(&root.join("verification/adapter/Cargo.lock"), "version = 4\n");
        write(&root.join("verification/adapter/src/main.rs"), "fn main() {}\n");
        write(&root.join("verification/lean/.lake/build/cache"), "compiled cache\n");
        write(&root.join("verification/lean/Aincrad/Unrelated.lean"), "def unrelated := 1\n");
        for rel in embedded_inputs {
            let bytes = std::fs::read(checkout.join(rel)).unwrap();
            write_bytes(&root.join(rel), &bytes);
        }

        sync_engine_tree(&root, &tree, &[], &[]).unwrap();

        let expected_paths: Vec<_> = embedded_inputs.iter().map(|path| (*path).to_string()).collect();
        let synced_paths = crate::reproduce::engine_build_inputs();
        let copied_bytes_match = embedded_inputs.iter().all(|rel| {
            std::fs::read(tree.join(rel)).ok() == std::fs::read(checkout.join(rel)).ok()
        });
        let lean_cache_omitted = !tree.join("verification/lean/.lake").exists();
        let unrelated_source_omitted = !tree.join("verification/lean/Aincrad/Unrelated.lean").exists();
        let _ = std::fs::remove_dir_all(&base);
        assert_eq!(synced_paths, expected_paths, "mutation sync must use the exact embedded compile inputs");
        assert!(copied_bytes_match, "synced Lean build inputs must match the current clean source bytes");
        assert!(lean_cache_omitted, "compiled Lean caches must not enter the mutation engine tree");
        assert!(unrelated_source_omitted, "unembedded Lean sources must not enter the mutation engine tree");
    }
}
