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
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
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
        if e.status == ExtractionStatus::Modeled && e.spec.is_none() {
            return Err(format!("{}: modeled field {} has no spec field", path.display(), e.production));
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
    // A surface is identified by its type name and the place it is defined.
    let keys: Vec<String> = f.surfaces.iter().map(|s| format!("{}@{}", s.surface, s.path)).collect();
    unique("surface", keys.iter().map(String::as_str))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    for s in &f.surfaces {
        unique("surface field", s.fields.iter().map(|x| x.name.as_str()))
            .map_err(|e| format!("{} surface {}: {e}", path.display(), s.surface))?;
    }
    Ok(f)
}

/// A semantic profile file. The shapes differ by domain, so only what every consumer
/// reads is checked: a JSON object naming its `profile`.
pub fn load_profile(path: &Path) -> Result<String, String> {
    let v: Value = read(path)?;
    match v.get("profile") {
        Some(Value::String(p)) if !p.is_empty() => Ok(p.clone()),
        _ => Err(format!("{}: no `profile` member", path.display())),
    }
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
    read(&root.join("verification/corpus/required.json"))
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
    Ok(f)
}

/// Theorem names of `contracts/registry`: the second column of each non-comment line.
pub fn registered_theorems(path: &Path) -> Result<BTreeSet<String>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut out = BTreeSet::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<_> = line.split_whitespace().collect();
        if cols.len() != 3 {
            return Err(format!("{}:{}: expected 3 columns", path.display(), i + 1));
        }
        out.insert(cols[1].to_string());
    }
    Ok(out)
}
