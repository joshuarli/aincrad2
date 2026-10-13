//! The retained evidence record of one run: which profile, which binaries, which cases,
//! what each side answered. Schema `a2-verification-evidence/2`. Written under
//! `.work/evidence/`; it is a report of what ran, never an input to a decision.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::compare::CaseReport;

pub const SCHEMA: &str = "a2-verification-evidence/2";
pub const MUTATION_DETECTION_SCHEMA: &str = "a2-verification-mutation-detection/3";

#[derive(Serialize)]
pub struct Binary {
    pub role: String,
    pub blake3: String,
}

#[derive(Serialize)]
pub struct MutationEvidence {
    pub id: String,
    /// `semantic` or `harness`.
    pub class: String,
    pub patch_blake3: String,
    pub expect_blake3: String,
    pub mutated_adapter_blake3: String,
    pub detector: String,
    pub expected_failing_cases: Vec<String>,
    pub failing_cases: Vec<String>,
    pub unmutated_mismatches: usize,
    pub detected: bool,
    #[serde(skip)]
    pub(crate) artifacts: RetainedMutationArtifacts,
}

/// A retained file and the identity that the mutation runner observed when it returned.
#[derive(Clone, Debug)]
pub(crate) struct RetainedArtifact {
    pub(crate) evidence_root: PathBuf,
    pub(crate) path: PathBuf,
    pub(crate) blake3: String,
    pub(crate) byte_len: u64,
    pub(crate) mode: u32,
}

impl RetainedArtifact {
    pub(crate) fn verify(&self) -> Result<Vec<u8>, String> {
        let bytes = read_regular_beneath(&self.evidence_root, &self.path)?;
        let metadata = std::fs::symlink_metadata(&self.path)
            .map_err(|error| format!("{}: {error}", self.path.display()))?;
        #[cfg(unix)]
        let mode = {
            use std::os::unix::fs::PermissionsExt;
            metadata.permissions().mode() & 0o777
        };
        #[cfg(not(unix))]
        let mode = self.mode;
        if mode != self.mode {
            return Err(format!("retained artifact permissions changed: {}", self.path.display()));
        }
        if bytes.len() as u64 != self.byte_len || digest_bytes(&bytes) != self.blake3 {
            return Err(format!("retained artifact bytes changed: {}", self.path.display()));
        }
        Ok(bytes)
    }
}

#[derive(Clone, Debug)]
pub(crate) struct RetainedProcessOutput {
    pub(crate) stdout: RetainedArtifact,
    pub(crate) stderr: RetainedArtifact,
    pub(crate) exit_code: Option<i32>,
}

#[derive(Clone, Debug)]
pub(crate) enum RetainedDetectorRun {
    Report { report: RetainedArtifact, output: RetainedProcessOutput },
    ReleaseCorpus { output: RetainedProcessOutput },
}

/// Exact source and run artifacts available to a dossier before it removes its staged tree.
#[derive(Clone, Debug)]
pub(crate) enum RetainedMutationArtifacts {
    Semantic {
        source_root: PathBuf,
        patch: PathBuf,
        expect: PathBuf,
        clean_build: RetainedProcessOutput,
        mutant_build: RetainedProcessOutput,
        clean_run: RetainedDetectorRun,
        mutant_run: RetainedDetectorRun,
        clean_adapter: RetainedArtifact,
        mutated_adapter: RetainedArtifact,
    },
    HarnessSelfTest {
        source_root: PathBuf,
        patch: PathBuf,
        expect: PathBuf,
        clean_test: RetainedProcessOutput,
        mutant_test: RetainedProcessOutput,
    },
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct MutationArtifactReference {
    pub(crate) path: String,
    pub(crate) byte_len: u64,
    pub(crate) blake3: String,
    pub(crate) mode: u32,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct MutationSourceReferences {
    pub(crate) patch: MutationArtifactReference,
    pub(crate) expect: MutationArtifactReference,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct MutationProcessReferences {
    pub(crate) stdout: MutationArtifactReference,
    pub(crate) stderr: MutationArtifactReference,
    pub(crate) exit_code: Option<i32>,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct MutationReportRunReferences {
    pub(crate) report: MutationArtifactReference,
    pub(crate) output: MutationProcessReferences,
}

/// Normalized, closed-role artifact inventory for one fresh mutation execution.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) enum MutationArtifactDescriptor {
    Report {
        source: MutationSourceReferences,
        clean_build: MutationProcessReferences,
        mutant_build: MutationProcessReferences,
        clean_run: MutationReportRunReferences,
        mutant_run: MutationReportRunReferences,
        clean_adapter: MutationArtifactReference,
        mutated_adapter: MutationArtifactReference,
    },
    ReleaseCorpus {
        source: MutationSourceReferences,
        clean_build: MutationProcessReferences,
        mutant_build: MutationProcessReferences,
        clean_run: MutationProcessReferences,
        mutant_run: MutationProcessReferences,
        clean_adapter: MutationArtifactReference,
        mutated_adapter: MutationArtifactReference,
    },
    SelfTest {
        source: MutationSourceReferences,
        clean_test: MutationProcessReferences,
        mutant_test: MutationProcessReferences,
    },
}

#[derive(Serialize)]
pub(crate) struct MutationCertificate {
    pub(crate) detection: DetectionRecord,
    pub(crate) artifacts: MutationArtifactDescriptor,
}

pub(crate) fn read_regular_beneath(root: &Path, path: &Path) -> Result<Vec<u8>, String> {
    if !root.is_absolute() || !path.is_absolute() {
        return Err("retained artifact paths must be absolute".into());
    }
    let relative = path.strip_prefix(root).map_err(|_| {
        format!("retained artifact escapes its trusted root: {}", path.display())
    })?;
    let root_metadata = std::fs::symlink_metadata(root).map_err(|error| format!("{}: {error}", root.display()))?;
    if root_metadata.file_type().is_symlink() || !root_metadata.file_type().is_dir() {
        return Err(format!("trusted artifact root is not a real directory: {}", root.display()));
    }
    let components: Vec<_> = relative.components().collect();
    if components.is_empty()
        || components.iter().any(|component| {
            matches!(component, std::path::Component::ParentDir | std::path::Component::RootDir | std::path::Component::Prefix(_))
        })
    {
        return Err(format!("invalid retained artifact path: {}", path.display()));
    }
    let mut current = root.to_path_buf();
    for (index, component) in components.iter().enumerate() {
        current.push(component.as_os_str());
        let metadata = std::fs::symlink_metadata(&current).map_err(|error| format!("{}: {error}", current.display()))?;
        if metadata.file_type().is_symlink() {
            return Err(format!("retained artifact path contains a symlink: {}", current.display()));
        }
        let final_component = index + 1 == components.len();
        if final_component {
            if !metadata.file_type().is_file() {
                return Err(format!("retained artifact is not a regular file: {}", current.display()));
            }
        } else if !metadata.file_type().is_dir() {
            return Err(format!("retained artifact parent is not a directory: {}", current.display()));
        }
    }
    std::fs::read(path).map_err(|error| format!("{}: {error}", path.display()))
}

#[derive(Serialize)]
pub struct FixtureEvidence {
    pub valid_sets: Vec<String>,
    pub invalid_records: Vec<String>,
}

#[derive(Serialize)]
pub struct Evidence {
    pub schema: &'static str,
    pub profile: String,
    pub wire_version: u32,
    pub binaries: Vec<Binary>,
    pub corpus_blake3: String,
    pub cases: Vec<CaseReport>,
    pub fixtures: FixtureEvidence,
    pub mutation: MutationEvidence,
}

pub fn digest_file(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    Ok(digest_bytes(&bytes))
}

pub fn digest_bytes(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

pub fn write(path: &Path, evidence: &Evidence) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    // serde_json's map type is ordered by key, and structs by field order: the file is
    // byte-stable for equal inputs.
    let mut text = serde_json::to_string_pretty(evidence).map_err(|e| e.to_string())?;
    text.push('\n');
    std::fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// Source and tool identities for the exact mutation detector that ran. Each variant
/// carries only identities that apply to that detector kind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum DetectionSubject {
    OracleCompared {
        engine_blake3: String,
        engine_inputs_blake3: String,
        adapter_blake3: String,
        adapter_source_blake3: String,
        launcher_blake3: String,
        oracle_blake3: String,
        profile_id: String,
        profile_blake3: String,
        corpus_blake3: String,
    },
    NativeChoicePrivacy {
        engine_blake3: String,
        engine_inputs_blake3: String,
        adapter_blake3: String,
        adapter_source_blake3: String,
        launcher_blake3: String,
        profile_id: String,
        profile_blake3: String,
        corpus_blake3: String,
    },
    ReleaseCorpus {
        engine_blake3: String,
        engine_inputs_blake3: String,
        adapter_blake3: String,
        adapter_source_blake3: String,
        launcher_blake3: String,
        oracle_blake3: String,
        profile_id: String,
        profile_blake3: String,
        corpus_blake3: String,
        release_blake3: String,
    },
    HarnessSelfTest {
        engine_inputs_blake3: String,
        adapter_source_blake3: String,
        launcher_blake3: String,
        test: String,
    },
}

/// The retained outcome of running one mutation, written by the mutation harness and
/// read by `mutations check`. Every subject component is recomputed from current inputs;
/// a record for another source, executable, corpus, profile, or patch does not count.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DetectionRecord {
    pub schema: String,
    pub id: String,
    /// `semantic` mutates production; `harness` mutates the adapter or comparison.
    pub class: String,
    pub detector: String,
    pub detected: bool,
    pub subject: DetectionSubject,
    pub patch_blake3: String,
    pub expect_blake3: String,
    pub expected_failing_cases: Vec<String>,
    pub failing_cases: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_detection_records_without_a_strict_subject_are_rejected() {
        let old = r#"{
            "id":"example",
            "class":"semantic",
            "detector":"result-mismatch",
            "detected":true,
            "patch_blake3":"00",
            "expect_blake3":"11",
            "expected_failing_cases":["case"],
            "failing_cases":["case"]
        }"#;

        assert!(serde_json::from_str::<DetectionRecord>(old).is_err());
        let unknown_kind = r#"{
            "schema":"a2-verification-mutation-detection/3",
            "id":"example",
            "class":"semantic",
            "detector":"result-mismatch",
            "detected":true,
            "subject":{"kind":"other"},
            "patch_blake3":"00",
            "expect_blake3":"11",
            "expected_failing_cases":["case"],
            "failing_cases":["case"]
        }"#;
        assert!(serde_json::from_str::<DetectionRecord>(unknown_kind).is_err());
    }
}
