//! The retained evidence record of one run: which profile, which binaries, which cases,
//! what each side answered. Schema `a2-verification-evidence/2`. Written under
//! `.work/evidence/`; it is a report of what ran, never an input to a decision.

use std::path::Path;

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
