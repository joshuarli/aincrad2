//! Strict loaders for the sharded verification registers. Unknown fields, duplicate
//! identifiers and values outside an enumeration are errors, never defaults.

// The structs mirror the register schemas completely so unknown fields are refused;
// not every field is read by a check.
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::Value;

use crate::status::Status;

fn read<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    a2_release::decode_json(&bytes, "verification register")
        .map_err(|e| format!("{}: {e}", path.display()))
}

fn unique<'a>(what: &str, ids: impl Iterator<Item = &'a str>) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for id in ids {
        if !seen.insert(id) {
            return Err(format!("duplicate {what} {id}"));
        }
    }
    Ok(())
}

/// Files `<dir>/*.json` in name order.
pub fn json_files(dir: &Path) -> Result<Vec<std::path::PathBuf>, String> {
    let mut v: Vec<_> = match std::fs::read_dir(dir) {
        Ok(rd) => rd
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "json") && p.is_file())
            .collect(),
        Err(_) => Vec::new(),
    };
    v.sort();
    Ok(v)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum EvidenceClass {
    ModelProof,
    InstanceProof,
    CheckerRun,
    Conformance,
    BoundedExhaustive,
    RecoveryDrill,
    MutationDetection,
}

impl EvidenceClass {
    pub const fn id(self) -> &'static str {
        match self {
            Self::ModelProof => "model-proof",
            Self::InstanceProof => "instance-proof",
            Self::CheckerRun => "checker-run",
            Self::Conformance => "conformance",
            Self::BoundedExhaustive => "bounded-exhaustive",
            Self::RecoveryDrill => "recovery-drill",
            Self::MutationDetection => "mutation-detection",
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contract {
    pub id: String,
    pub priority: Value,
    pub area: String,
    pub statement: String,
    pub formal: Vec<String>,
    pub depends: Vec<String>,
    pub profile: String,
    pub symbols: Vec<String>,
    pub assumptions: Vec<Value>,
    pub witnesses: Vec<Value>,
    pub negatives: Vec<Value>,
    pub evidence: Vec<EvidenceClass>,
    /// One status per evidence class; classes are separate keys, never one flag.
    pub status: BTreeMap<EvidenceClass, Status>,
    pub cases: Vec<Value>,
    pub gaps: Vec<Value>,
    pub owner: String,
    pub reviewer: Option<String>,
    pub history: Vec<Value>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContractFile {
    pub domain: String,
    pub entries: Vec<Contract>,
}

pub fn load_contracts(path: &Path) -> Result<ContractFile, String> {
    let f: ContractFile = read(path)?;
    unique("contract id", f.entries.iter().map(|c| c.id.as_str()))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    for c in &f.entries {
        unique("evidence class", c.evidence.iter().map(|class| class.id()))
            .map_err(|e| format!("{} contract {}: {e}", path.display(), c.id))?;
        if c.id.trim().is_empty() || c.area.trim().is_empty() || c.statement.trim().is_empty() || c.owner.trim().is_empty() || c.profile.trim().is_empty() {
            return Err(format!("{} contract {}: required identity fields must be non-empty", path.display(), c.id));
        }
        if c.evidence.is_empty() {
            return Err(format!("{} contract {}: no evidence classes are required", path.display(), c.id));
        }
    }
    Ok(f)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TransitionKind {
    PublicAct,
    PublicApi,
    Primitive,
    ScheduledEvent,
    Internal,
    Restore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DriverKind {
    PublicApi,
    OwnerTest,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Coverage {
    Unmapped,
    Mapped,
    Blocked,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transition {
    pub id: String,
    pub symbol: String,
    pub path: String,
    pub kind: TransitionKind,
    pub effect: String,
    pub touches: Vec<String>,
    pub preconditions: Vec<String>,
    pub failures: Vec<String>,
    pub driver: DriverKind,
    pub coverage: Coverage,
    pub notes: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransitionFile {
    pub domain: String,
    pub entries: Vec<Transition>,
}

pub fn load_transitions(path: &Path) -> Result<TransitionFile, String> {
    let f: TransitionFile = read(path)?;
    unique("transition id", f.entries.iter().map(|t| t.id.as_str()))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if f.domain.trim().is_empty() || f.entries.is_empty() {
        return Err(format!("{}: domain and transition entries must be non-empty", path.display()));
    }
    for t in &f.entries {
        if t.id.trim().is_empty() || t.symbol.trim().is_empty() || t.path.trim().is_empty() || t.effect.trim().is_empty() {
            return Err(format!("{} transition {}: required identity fields must be non-empty", path.display(), t.id));
        }
    }
    Ok(f)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExtractionStatus {
    Modeled,
    ParsedUnmodeled,
    Unsupported,
    Omitted,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Extraction {
    pub production: String,
    pub path: String,
    pub spec: Option<String>,
    pub status: ExtractionStatus,
    pub reason: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtractionFile {
    pub domain: String,
    pub entries: Vec<Extraction>,
}

pub fn load_extraction(path: &Path) -> Result<ExtractionFile, String> {
    let f: ExtractionFile = read(path)?;
    if f.domain.trim().is_empty() || f.entries.is_empty() {
        return Err(format!("{}: domain and extraction entries must be non-empty", path.display()));
    }
    // The same type name can exist in two crates: a field is identified by its name and
    // the file that defines it.
    let keys: Vec<String> = f
        .entries
        .iter()
        .map(|e| format!("{}@{}", e.production, e.path.split(':').next().unwrap_or("")))
        .collect();
    unique("production field", keys.iter().map(String::as_str))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    for e in &f.entries {
        if e.production.trim().is_empty() || e.path.trim().is_empty() {
            return Err(format!("{}: production field and path must be non-empty", path.display()));
        }
        if e.status == ExtractionStatus::Modeled && e.spec.is_none() {
            return Err(format!("{}: modeled field {} has no spec field", path.display(), e.production));
        }
        if e.status != ExtractionStatus::Modeled && e.reason.trim().is_empty() {
            return Err(format!("{}: non-modeled field {} has no reason", path.display(), e.production));
        }
    }
    Ok(f)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FieldClass {
    PublicRules,
    OwnState,
    AuthorizedPerception,
    RememberedObservation,
    SourcedBelief,
    ExplicitlyShared,
    ConsequenceDisclosure,
    PrivilegedDiagnostic,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurfaceField {
    pub name: String,
    pub class: FieldClass,
    pub provenance: String,
    pub precision: String,
    pub ordering: String,
    pub notes: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Surface {
    pub surface: String,
    #[serde(rename = "type")]
    pub type_name: String,
    pub path: String,
    pub audience: String,
    pub fields: Vec<SurfaceField>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurfaceFile {
    pub surfaces: Vec<Surface>,
}

pub fn load_surfaces(path: &Path) -> Result<SurfaceFile, String> {
    let f: SurfaceFile = read(path)?;
    if f.surfaces.is_empty() {
        return Err(format!("{}: no surfaces are classified", path.display()));
    }
    // A surface is identified by its type name and the place it is defined.
    let keys: Vec<String> = f.surfaces.iter().map(|s| format!("{}@{}", s.surface, s.path)).collect();
    unique("surface", keys.iter().map(String::as_str))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    for s in &f.surfaces {
        if s.surface.trim().is_empty() || s.type_name.trim().is_empty() || s.path.trim().is_empty() || s.audience.trim().is_empty() {
            return Err(format!("{}: surface identity and audience fields must be non-empty", path.display()));
        }
        if s.fields.is_empty() {
            return Err(format!("{}: surface {} has no classified fields", path.display(), s.surface));
        }
        unique("surface field", s.fields.iter().map(|x| x.name.as_str()))
            .map_err(|e| format!("{} surface {}: {e}", path.display(), s.surface))?;
        for field in &s.fields {
            if field.name.trim().is_empty() || field.provenance.trim().is_empty() || field.precision.trim().is_empty()
                || field.ordering.trim().is_empty()
            {
                return Err(format!("{} surface {}: field identity, provenance, precision and ordering must be non-empty", path.display(), s.surface));
            }
        }
    }
    Ok(f)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileClauseStatus {
    Approved,
    Observed,
}

#[derive(Debug)]
pub struct ProfileClause {
    pub id: String,
    pub status: ProfileClauseStatus,
}

#[derive(Debug)]
pub struct ProfileRegister {
    pub id: String,
    pub clauses: Vec<ProfileClause>,
}

/// Profile fragments have domain-specific fields but share a closed header and clause
/// identity. Validate their complete top-level and clause shapes before counting status.
pub fn load_profile(path: &Path) -> Result<ProfileRegister, String> {
    let v: Value = read(path)?;
    let stem = path.file_stem().and_then(|s| s.to_str()).ok_or_else(|| format!("{}: invalid profile filename", path.display()))?;
    let (filename_profile, domain) = stem.split_once('.').ok_or_else(|| format!("{}: expected <profile>.<domain>.json", path.display()))?;
    let profile = v.get("profile").and_then(Value::as_str).ok_or_else(|| format!("{}: no string `profile` member", path.display()))?;
    if profile != filename_profile || crate::profiles::Profile::of_id(profile).is_none() {
        return Err(format!("{}: unknown or mismatched profile {profile:?}", path.display()));
    }
    let (top_fields, clause_fields, required_clause_fields, rows) = match domain {
        "battle" => (
            &["clauses", "domain", "future-profile", "meaning", "parameters", "profile"][..],
            &["authority", "code", "contracts", "debt", "id", "matrix_rows", "statement", "status", "topic"][..],
            &["authority", "code", "contracts", "id", "matrix_rows", "statement", "status", "topic"][..],
            v.get("clauses"),
        ),
        "release" => (
            &["domain", "entries", "profile"][..],
            &["area", "basis", "id", "path", "statement", "status", "value"][..],
            &["area", "basis", "id", "path", "statement", "status", "value"][..],
            v.get("entries"),
        ),
        "world" => (
            &["clauses", "facts", "findings", "fragment", "gaps", "profile", "scope", "status_meaning", "unmapped", "vocabulary"][..],
            &["area", "contracts", "decided_at", "id", "notes", "source", "statement", "status"][..],
            &["area", "contracts", "decided_at", "id", "notes", "source", "statement", "status"][..],
            v.get("clauses"),
        ),
        _ => return Err(format!("{}: unknown profile domain {domain:?}", path.display())),
    };
    let object = v.as_object().ok_or_else(|| format!("{}: profile must be an object", path.display()))?;
    if object.keys().any(|key| !top_fields.contains(&key.as_str())) {
        return Err(format!("{}: profile has an unknown top-level field", path.display()));
    }
    for key in top_fields {
        if !object.contains_key(*key) {
            return Err(format!("{}: profile is missing {key}", path.display()));
        }
    }
    if v.get("domain").and_then(Value::as_str).is_some_and(|d| d != domain) {
        return Err(format!("{}: filename domain {domain} disagrees with `domain`", path.display()));
    }
    let rows = rows.and_then(Value::as_array).ok_or_else(|| format!("{}: profile clauses are missing or not an array", path.display()))?;
    if rows.is_empty() {
        return Err(format!("{}: profile has no clauses", path.display()));
    }
    let mut seen = BTreeSet::new();
    let mut clauses = Vec::with_capacity(rows.len());
    for (index, row) in rows.iter().enumerate() {
        let entry = row.as_object().ok_or_else(|| format!("{}: clause {index} is not an object", path.display()))?;
        if entry.keys().any(|key| !clause_fields.contains(&key.as_str())) {
            return Err(format!("{}: clause {index} has an unknown field", path.display()));
        }
        for key in required_clause_fields {
            if !entry.contains_key(*key) {
                return Err(format!("{}: clause {index} is missing {key}", path.display()));
            }
        }
        let id = entry.get("id").and_then(Value::as_str).filter(|id| !id.trim().is_empty())
            .ok_or_else(|| format!("{}: clause {index} has no non-empty id", path.display()))?;
        if !seen.insert(id.to_string()) {
            return Err(format!("{}: duplicate profile clause {id}", path.display()));
        }
        if entry.get("statement").and_then(Value::as_str).is_none_or(|s| s.trim().is_empty()) {
            return Err(format!("{}: clause {id} has no non-empty statement", path.display()));
        }
        let status = match entry.get("status").and_then(Value::as_str) {
            Some("approved") => ProfileClauseStatus::Approved,
            Some("observed") => ProfileClauseStatus::Observed,
            Some(other) => return Err(format!("{}: clause {id} has unknown status {other:?}", path.display())),
            None => return Err(format!("{}: clause {id} has no status", path.display())),
        };
        clauses.push(ProfileClause { id: id.to_string(), status });
    }
    Ok(ProfileRegister { id: profile.to_string(), clauses })
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Obligations {
    pub prefix: String,
    pub domain: String,
    pub count: u32,
}

/// The lists of rows each check requires, from `corpus/required.json`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Required {
    pub matrix: Vec<String>,
    pub mutations: Vec<String>,
    pub obligations: Vec<Obligations>,
}

pub fn load_required(root: &Path) -> Result<Required, String> {
    let path = root.join("verification/corpus/required.json");
    let required: Required = read(&path)?;
    unique("required matrix id", required.matrix.iter().map(String::as_str)).map_err(|e| format!("{}: {e}", path.display()))?;
    unique("required mutation id", required.mutations.iter().map(String::as_str)).map_err(|e| format!("{}: {e}", path.display()))?;
    unique("required obligation prefix", required.obligations.iter().map(|o| o.prefix.as_str())).map_err(|e| format!("{}: {e}", path.display()))?;
    if required.matrix.is_empty() || required.mutations.is_empty() || required.matrix.iter().any(|id| id.trim().is_empty())
        || required.mutations.iter().any(|id| id.trim().is_empty())
        || required.obligations.iter().any(|o| o.count == 0 || o.prefix.trim().is_empty() || o.domain.trim().is_empty())
    {
        return Err(format!("{}: required rows and obligation identities/counts must be non-empty", path.display()));
    }
    Ok(required)
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatrixRow {
    pub id: String,
    pub contracts: Vec<String>,
    /// Case identities of the scenario instances.
    pub cases: Vec<String>,
    /// The minimally different valid control.
    pub control: String,
    pub status: Status,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatrixFile {
    pub rows: Vec<MatrixRow>,
}

pub fn load_matrix(path: &Path) -> Result<MatrixFile, String> {
    let f: MatrixFile = read(path)?;
    unique("matrix row", f.rows.iter().map(|r| r.id.as_str()))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if f.rows.iter().any(|r| r.id.trim().is_empty()) {
        return Err(format!("{}: matrix row IDs must be non-empty", path.display()));
    }
    Ok(f)
}

/// Theorem statement fingerprints in `contracts/registry`, keyed by theorem name.
pub fn registered_theorem_fingerprints(path: &Path) -> Result<BTreeMap<String, String>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut out = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<_> = line.split_whitespace().collect();
        if cols.len() != 3 {
            return Err(format!("{}:{}: expected 3 columns", path.display(), i + 1));
        }
        a2_release::Digest::parse(cols[2])
            .map_err(|error| format!("{}:{}: invalid statement fingerprint: {error}", path.display(), i + 1))?;
        if out.insert(cols[1].to_string(), cols[2].to_string()).is_some() {
            return Err(format!("{}:{}: duplicate registered theorem {}", path.display(), i + 1, cols[1]));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn accepts<T: DeserializeOwned>(values: &[&str]) {
        for value in values {
            assert!(serde_json::from_str::<T>(&format!("\"{value}\"")).is_ok(), "{value}");
        }
        assert!(serde_json::from_str::<T>("\"unknown-enum-variant\"").is_err());
    }

    #[test]
    fn every_register_enum_variant_is_recognized_and_unknown_variants_are_rejected() {
        accepts::<EvidenceClass>(&[
            "model-proof", "instance-proof", "checker-run", "conformance", "bounded-exhaustive", "recovery-drill", "mutation-detection",
        ]);
        accepts::<Status>(&["pass", "fail", "not-run", "inconclusive", "unsupported", "not-applicable"]);
        accepts::<TransitionKind>(&["public-act", "public-api", "primitive", "scheduled-event", "internal", "restore"]);
        accepts::<DriverKind>(&["public-api", "owner-test", "none"]);
        accepts::<Coverage>(&["unmapped", "mapped", "blocked"]);
        accepts::<ExtractionStatus>(&["modeled", "parsed-unmodeled", "unsupported", "omitted"]);
        accepts::<FieldClass>(&[
            "public-rules", "own-state", "authorized-perception", "remembered-observation", "sourced-belief", "explicitly-shared",
            "consequence-disclosure", "privileged-diagnostic",
        ]);
    }

    #[test]
    fn checked_in_profile_fragments_match_their_closed_register_shapes() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
        for file in ["reference-v1.battle.json", "reference-v1.release.json", "reference-v1.world.json"] {
            let profile = load_profile(&root.join("verification/contracts/profiles").join(file)).unwrap();
            assert_eq!(profile.id, "reference-v1");
            assert!(!profile.clauses.is_empty());
        }
    }

    #[test]
    fn theorem_registry_fingerprints_are_valid_and_unique() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
        let path = root.join(format!(".work/tmp/harness/registry-fingerprints-{}.txt", std::process::id()));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, format!("Aincrad.Semantics.Arith Aincrad.Semantics.floorDiv_spec {}\n", "a".repeat(64))).unwrap();
        let fingerprints = registered_theorem_fingerprints(&path).unwrap();
        assert_eq!(fingerprints.get("Aincrad.Semantics.floorDiv_spec").unwrap(), &"a".repeat(64));

        std::fs::write(&path, "Aincrad.Semantics.Arith Aincrad.Semantics.floorDiv_spec ab\n").unwrap();
        assert!(registered_theorem_fingerprints(&path).unwrap_err().contains("invalid statement fingerprint"));

        let fingerprint = "a".repeat(64);
        std::fs::write(
            &path,
            format!(
                "Aincrad.Semantics.Arith Aincrad.Semantics.floorDiv_spec {fingerprint}\nAincrad.Semantics.Arith Aincrad.Semantics.floorDiv_spec {fingerprint}\n"
            ),
        )
        .unwrap();
        assert!(registered_theorem_fingerprints(&path).unwrap_err().contains("duplicate registered theorem"));
        std::fs::remove_file(path).unwrap();
    }
}
