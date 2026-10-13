//! The retained evidence record of one run: which profile, which binaries, which cases,
//! what each side answered. Schema `a2-verification-evidence/2`. Written under
//! `.work/evidence/`; it is a report of what ran, never an input to a decision.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::compare::CaseReport;

pub const SCHEMA: &str = "a2-verification-evidence/2";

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

/// The retained outcome of running one mutation, written by the mutation harness and
/// read by `mutations check`. `patch_blake3` ties it to the patch it ran: a record for
/// another patch does not count.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DetectionRecord {
    pub id: String,
    /// `semantic` mutates production; `harness` mutates the adapter or comparison.
    pub class: String,
    pub detector: String,
    pub detected: bool,
    pub patch_blake3: String,
    pub expect_blake3: String,
    pub expected_failing_cases: Vec<String>,
    pub failing_cases: Vec<String>,
}
