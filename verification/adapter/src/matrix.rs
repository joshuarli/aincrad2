//! R8 matrix evidence is deliberately stricter than the legacy row inventory. A matrix
//! result is a claim about a case/control pair, not a status copied from a case runner.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

#[path = "matrix_runner.rs"]
pub(crate) mod runner;

#[path = "matrix_boundary.rs"]
pub(crate) mod boundary;

use crate::status::Status;

const MATRIX_SCHEMA: &str = "a2-matrix-evidence/3";
pub(crate) const PAIR_REPORT_SCHEMA: &str = "a2-matrix-pair/5";
const MATRIX_COUNT: usize = 50;
const REPORT_CASE_KEYS: &[&str] = &[
    "case",
    "status",
    "host",
    "fault",
    "event",
    "boundary",
    "cursor",
    "historical_receipts_after_revoke",
    "scope",
    "altered_digest",
    "application_order",
    "normalized_applications",
    "suffix_controls",
];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RequiredFile {
    matrix: Vec<String>,
    mutations: Vec<String>,
    obligations: Vec<Obligation>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Obligation {
    prefix: String,
    domain: String,
    count: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MatrixFile {
    rows: Vec<MatrixSourceRow>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MatrixSourceRow {
    id: String,
    contracts: Vec<String>,
    cases: Vec<String>,
    control: String,
    status: Status,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MatrixEvidenceFile {
    schema: String,
    closing_release: ClosingRelease,
    rows: Vec<MatrixEvidenceRow>,
}

/// A release can close a row only when its nominated manifest bytes are retained and valid.
#[derive(Debug, Deserialize)]
#[serde(tag = "state", rename_all = "kebab-case", deny_unknown_fields)]
enum ClosingRelease {
    NotNominated { reason: String },
    Nominated { release_id: String, artifact: ReleaseArtifactBinding },
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReleaseArtifactBinding {
    store: EvidenceStore,
    path: String,
    manifest_blake3: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PinnedRelease {
    release_id: a2_release::Digest,
    manifest_digest: a2_release::Digest,
}

impl PinnedRelease {
    /// Capture the identities from a complete inspected artifact for pair reports.
    pub(crate) fn from_inspected(release: &a2_release::InspectedRelease) -> Self {
        Self {
            release_id: release.id(),
            manifest_digest: release.manifest_digest(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MatrixEvidenceRow {
    id: String,
    evidence: MatrixEvidence,
}

/// These variants keep incomplete observations distinct from a claim that a pair ran.
#[derive(Debug, Deserialize)]
#[serde(tag = "state", rename_all = "kebab-case", deny_unknown_fields)]
enum MatrixEvidence {
    NotRun {
        reason: String,
        observations: Vec<ObservedCase>,
    },
    Unsupported {
        reason: String,
    },
    Recorded {
        case: String,
        control: String,
        detector: DetectorRef,
        report: EvidenceBinding,
        subject: ReportSubject,
        status: RecordedStatus,
    },
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ObservedCase {
    case: String,
    status: ReportStatus,
    report: EvidenceBinding,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EvidenceBinding {
    store: EvidenceStore,
    path: String,
    blake3: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReportSubject {
    release_id: String,
    release_manifest_digest: String,
    baseline_server_digest: String,
    mutated_server_digest: String,
    driver_digest: String,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum EvidenceStore {
    WorkspaceEvidence,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
enum DetectorRef {
    Mutation { id: String },
    NativeFault { id: String },
    ArtifactFault { id: String },
    Boundary,
}

#[derive(Debug, PartialEq, Eq)]
enum PairEvidenceKind {
    Mutation { id: String, detector: String, patch_digest: String },
    NativeFault { id: String, detector: String },
    ArtifactFault { id: String, detector: String },
    Boundary,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
enum ReportStatus {
    Pass,
    Fail,
    Inconclusive,
    Unsupported,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
enum RecordedStatus {
    Pass,
    Fail,
}

#[derive(Debug)]
struct ReportHeader {
    actual_server_digest: String,
    driver_digest: String,
    evidence: String,
    release: String,
}

#[derive(Debug)]
struct ReportCase {
    status: ReportStatus,
}

#[derive(Debug)]
struct ParsedReport {
    header: ReportHeader,
    cases: BTreeMap<String, ReportCase>,
}

/// The mutation must alter the unsafe case while leaving its valid control unchanged.
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
enum PairRole {
    UnsafeCase,
    ValidControl,
}

#[derive(Debug, PartialEq, Eq)]
struct PairReportHeader {
    release_id: String,
    release_manifest_digest: String,
    contrast_field: String,
    subject: PairExecutionSubject,
    producer: PairProducer,
    qualification: PairQualification,
    release_usage: PairReleaseUsage,
    sources: PairSources,
    evidence: PairEvidenceKind,
}

/// Execution roles stay separate even when the same engine is linked into both.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
enum PairExecutionSubject {
    ActualServer { baseline_executable_digest: String, variant_executable_digest: String, driver_digest: String },
    UnexecutedFiles { baseline_executable_digest: String, variant_executable_digest: String, driver_digest: String },
    AdapterLinked { adapter_executable_digest: String, oracle_executable_digest: String,
        driver_digest: String, engine: a2_release::EngineDescriptor },
}

impl PairExecutionSubject {
    fn baseline_digest(&self) -> &str {
        match self {
            Self::ActualServer { baseline_executable_digest, .. } | Self::UnexecutedFiles { baseline_executable_digest, .. } => baseline_executable_digest,
            Self::AdapterLinked { adapter_executable_digest, .. } => adapter_executable_digest,
        }
    }
    fn variant_digest(&self) -> &str {
        match self {
            Self::ActualServer { variant_executable_digest, .. } | Self::UnexecutedFiles { variant_executable_digest, .. } => variant_executable_digest,
            Self::AdapterLinked { adapter_executable_digest, .. } => adapter_executable_digest,
        }
    }
    fn driver_digest(&self) -> &str {
        match self {
            Self::ActualServer { driver_digest, .. } | Self::UnexecutedFiles { driver_digest, .. } | Self::AdapterLinked { driver_digest, .. } => driver_digest,
        }
    }
    fn valid(&self) -> bool {
        valid_digest(self.baseline_digest()) && valid_digest(self.variant_digest()) && valid_digest(self.driver_digest())
            && match self {
                Self::ActualServer { .. } | Self::UnexecutedFiles { .. } => true,
                Self::AdapterLinked { oracle_executable_digest, engine, .. } => valid_digest(oracle_executable_digest)
                    && *engine == a2_release::EngineDescriptor::current(),
            }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum PairProducer { CapturedA42Server, CapturedWireBoundary, CapturedReleaseInit, SuppliedObservations }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum PairQualification { DevelopmentalUnqualified }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum PairReleaseUsage { ExecutedServerArtifact, InspectedCompatibilityOnly, InspectedInitFixtures, SuppliedIdentityPin }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct InitFixtureBinding { reference: String, census_digest: String }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
enum PairSources {
    SuppliedObservations,
    ManualServerBoundary { producer_source_digest: String },
    WireTrace { pair_definition_path: String, pair_definition_digest: String,
        trace_source_path: String, trace_source_digest: String, execution_source_digest: String,
        authored_content_root: String, authored_content_digest: String },
    ReleaseInit { request_path: String, request_digest: String,
        pair_definition_path: String, pair_definition_digest: String,
        request_source_path: String, request_source_digest: String,
        evidence_root: String, case_fixture: InitFixtureBinding, control_fixture: InitFixtureBinding,
        execution_source_digest: String },
}

#[derive(Debug, PartialEq, Eq)]
struct PairReportCase {
    role: PairRole,
    input: StrictValue,
    baseline_expected: StrictValue,
    baseline_observed: StrictValue,
    mutated_observed: StrictValue,
    fired_detector: Option<String>,
}

#[derive(Debug)]
struct PairReport {
    header: PairReportHeader,
    cases: BTreeMap<String, PairReportCase>,
}

#[derive(Debug)]
struct RegisteredMutation {
    detector: String,
    patch_digest: String,
}

/// Semantic results compare structurally; rejecting duplicate keys and floats avoids ambiguous or lossy comparisons.
#[derive(Clone, Debug, PartialEq, Eq)]
enum StrictValue {
    Null,
    Bool(bool),
    Number(serde_json::Number),
    String(String),
    Array(Vec<StrictValue>),
    Object(BTreeMap<String, StrictValue>),
}

impl<'de> Deserialize<'de> for StrictValue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct StrictValueVisitor;

        impl<'de> Visitor<'de> for StrictValueVisitor {
            type Value = StrictValue;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a JSON value without duplicate object keys")
            }

            fn visit_unit<E>(self) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(StrictValue::Null)
            }

            fn visit_bool<E>(self, value: bool) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(StrictValue::Bool(value))
            }

            fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(StrictValue::Number(value.into()))
            }

            fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(StrictValue::Number(value.into()))
            }

            fn visit_f64<E>(self, _value: f64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Err(E::custom("floating-point semantic results are not supported"))
            }

            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(StrictValue::String(value.to_string()))
            }

            fn visit_string<E>(self, value: String) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(StrictValue::String(value))
            }

            fn visit_seq<M>(self, mut sequence: M) -> Result<Self::Value, M::Error>
            where
                M: serde::de::SeqAccess<'de>,
            {
                let mut values = Vec::new();
                while let Some(value) = sequence.next_element()? {
                    values.push(value);
                }
                Ok(StrictValue::Array(values))
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'de>,
            {
                let mut fields = BTreeMap::new();
                while let Some((key, value)) = map.next_entry::<String, StrictValue>()? {
                    if fields.insert(key.clone(), value).is_some() {
                        return Err(serde::de::Error::custom(format!("duplicate key {key}")));
                    }
                }
                Ok(StrictValue::Object(fields))
            }
        }

        deserializer.deserialize_any(StrictValueVisitor)
    }
}

impl StrictValue {
    fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    fn is_string_or_unsigned(&self) -> bool {
        self.as_str().is_some() || matches!(self, Self::Number(number) if number.is_u64())
    }
}

#[derive(Debug)]
struct StrictObject(BTreeMap<String, StrictValue>);

impl<'de> Deserialize<'de> for StrictObject {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ObjectVisitor;

        impl<'de> Visitor<'de> for ObjectVisitor {
            type Value = StrictObject;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("an object without duplicate keys")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'de>,
            {
                let mut fields = BTreeMap::new();
                while let Some((key, value)) = map.next_entry::<String, StrictValue>()? {
                    if fields.insert(key.clone(), value).is_some() {
                        return Err(serde::de::Error::custom(format!("duplicate key {key}")));
                    }
                }
                Ok(StrictObject(fields))
            }
        }

        deserializer.deserialize_map(ObjectVisitor)
    }
}

#[derive(Debug)]
pub struct MatrixReport {
    pub rows: Vec<MatrixRowReport>,
}

#[derive(Debug)]
pub struct MatrixRowReport {
    pub id: String,
    pub contracts: Vec<String>,
    pub status: Status,
    pub details: Vec<String>,
}

/// Load and validate the R8 inventory and its bound evidence records.
pub(crate) fn check(root: &Path) -> Result<MatrixReport, String> {
    let verification = root.join("verification");
    let required: RequiredFile = read_json(&verification.join("corpus/required.json"))?;
    let source: MatrixFile = read_json(&verification.join("corpus/matrix.json"))?;
    let evidence: MatrixEvidenceFile = read_json(&verification.join("corpus/matrix-evidence.json"))?;
    validate_inventory(&required, &source, &evidence)?;
    let closing_release = load_closing_release(root, &evidence.closing_release);

    let source_rows: BTreeMap<&str, &MatrixSourceRow> =
        source.rows.iter().map(|row| (row.id.as_str(), row)).collect();
    let mut output = Vec::with_capacity(MATRIX_COUNT);
    for evidence_row in &evidence.rows {
        let row = source_rows[evidence_row.id.as_str()];
        let (status, details) = evaluate_row(root, &required, row, &evidence_row.evidence, &closing_release);
        output.push(MatrixRowReport {
            id: row.id.clone(),
            contracts: row.contracts.clone(),
            status,
            details,
        });
    }
    Ok(MatrixReport { rows: output })
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

fn validate_inventory(
    required: &RequiredFile,
    source: &MatrixFile,
    evidence: &MatrixEvidenceFile,
) -> Result<(), String> {
    if evidence.schema != MATRIX_SCHEMA {
        return Err(format!("matrix evidence schema must be {MATRIX_SCHEMA}"));
    }
    match &evidence.closing_release {
        ClosingRelease::NotNominated { reason } if reason.trim().is_empty() => {
            return Err("closing release has an empty not-nominated reason".into());
        }
        ClosingRelease::NotNominated { .. } => {}
        ClosingRelease::Nominated { release_id, artifact } => {
            if !valid_digest(release_id) || !valid_digest(&artifact.manifest_blake3) {
                return Err("nominated closing release has an invalid release ID or manifest digest".into());
            }
            let relative = Path::new(&artifact.path);
            if relative.as_os_str().is_empty()
                || relative.components().any(|component| !matches!(component, Component::Normal(_)))
            {
                return Err("nominated release path must be relative and contain only normal path components".into());
            }
        }
    }
    let expected: Vec<String> = (1..=MATRIX_COUNT).map(|n| format!("A{n:02}")).collect();
    if required.matrix != expected {
        return Err("required matrix IDs must be exactly A01 through A50 in order".into());
    }
    let mut required_mutations = BTreeSet::new();
    for id in &required.mutations {
        if !valid_identifier(id) || !required_mutations.insert(id.as_str()) {
            return Err(format!("required mutation identity is invalid or duplicate: {id:?}"));
        }
    }
    if source.rows.len() != MATRIX_COUNT {
        return Err(format!("matrix.json must contain exactly {MATRIX_COUNT} rows"));
    }
    if evidence.rows.len() != MATRIX_COUNT {
        return Err(format!("matrix-evidence.json must contain exactly {MATRIX_COUNT} rows"));
    }

    let allowed_contracts = allowed_contract_ids(&required.obligations);
    let mut obligation_prefixes = BTreeSet::new();
    for obligation in &required.obligations {
        if obligation.prefix.is_empty()
            || obligation.domain.is_empty()
            || obligation.count == 0
            || !obligation_prefixes.insert(obligation.prefix.as_str())
        {
            return Err("required obligation prefixes, domains, and counts must be nonempty and unique".into());
        }
    }
    let mut source_ids = BTreeSet::new();
    let mut evidence_ids = BTreeSet::new();
    for (index, row) in source.rows.iter().enumerate() {
        let expected_id = &expected[index];
        if row.id != *expected_id {
            return Err(format!("matrix row {index} must be {expected_id}, found {}", row.id));
        }
        if !source_ids.insert(row.id.as_str()) {
            return Err(format!("duplicate matrix row {}", row.id));
        }
        if row.contracts.is_empty() {
            return Err(format!("{} has no contracts", row.id));
        }
        let mut contracts = BTreeSet::new();
        for contract in &row.contracts {
            if !contracts.insert(contract) {
                return Err(format!("{} repeats contract {contract}", row.id));
            }
            if !allowed_contracts.contains(contract.as_str()) && contract != "proof integrity" {
                return Err(format!("{} names unknown R8 contract {contract}", row.id));
            }
        }
        let mut cases = BTreeSet::new();
        for case in &row.cases {
            if !valid_identifier(case) {
                return Err(format!("{} has invalid case identity {case:?}", row.id));
            }
            if !cases.insert(case) {
                return Err(format!("{} repeats case {case}", row.id));
            }
        }
        if !row.control.is_empty() && !valid_identifier(&row.control) {
            return Err(format!("{} has invalid control identity {:?}", row.id, row.control));
        }
    }
    for (index, row) in evidence.rows.iter().enumerate() {
        if row.id != expected[index] {
            return Err(format!(
                "matrix evidence row {index} must be {}, found {}",
                expected[index], row.id
            ));
        }
        if !evidence_ids.insert(row.id.as_str()) {
            return Err(format!("duplicate evidence row {}", row.id));
        }
        match &row.evidence {
            MatrixEvidence::NotRun { reason, observations } => {
                if reason.trim().is_empty() {
                    return Err(format!("{} has an empty not-run reason", row.id));
                }
                let mut observed = BTreeSet::new();
                for observation in observations {
                    if !valid_identifier(&observation.case) || !observed.insert(&observation.case) {
                        return Err(format!("{} has an invalid or duplicate observed case", row.id));
                    }
                    if !valid_digest(&observation.report.blake3) {
                        return Err(format!("{} has an invalid report digest", row.id));
                    }
                }
            }
            MatrixEvidence::Unsupported { reason } if reason.trim().is_empty() => {
                return Err(format!("{} has an empty unsupported reason", row.id));
            }
            MatrixEvidence::Unsupported { .. } => {}
            MatrixEvidence::Recorded { case, control, report, subject, detector, .. } => {
                if !valid_identifier(case) || !valid_identifier(control) || case == control {
                    return Err(format!("{} has an invalid recorded case/control pair", row.id));
                }
                if !valid_digest(&report.blake3) {
                    return Err(format!("{} has an invalid report digest", row.id));
                }
                if !valid_digest(&subject.release_id)
                    || !valid_digest(&subject.release_manifest_digest)
                    || !valid_digest(&subject.baseline_server_digest)
                    || !valid_digest(&subject.mutated_server_digest)
                    || !valid_digest(&subject.driver_digest)
                    || (matches!(detector, DetectorRef::Mutation { .. })
                        && subject.baseline_server_digest == subject.mutated_server_digest)
                {
                    return Err(format!("{} has an invalid report subject", row.id));
                }
                match detector {
                    DetectorRef::Mutation { id }
                    | DetectorRef::NativeFault { id }
                    | DetectorRef::ArtifactFault { id }
                        if !valid_identifier(&id) =>
                    {
                        return Err(format!("{} has an invalid fault or mutation identity", row.id));
                    }
                    DetectorRef::Mutation { .. }
                    | DetectorRef::NativeFault { .. }
                    | DetectorRef::ArtifactFault { .. }
                    | DetectorRef::Boundary => {}
                }
            }
        }
    }
    if source_ids != evidence_ids {
        return Err("matrix evidence IDs must match matrix.json exactly".into());
    }
    Ok(())
}

fn allowed_contract_ids(obligations: &[Obligation]) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    for obligation in obligations {
        for number in 1..=obligation.count {
            ids.insert(format!("{}-{number:02}", obligation.prefix));
        }
    }
    ids
}

fn valid_identifier(value: &str) -> bool {
    !value.is_empty()
        && value != "."
        && value != ".."
        && value.len() <= 120
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

fn evaluate_row(
    root: &Path,
    required: &RequiredFile,
    source: &MatrixSourceRow,
    evidence: &MatrixEvidence,
    closing_release: &Result<PinnedRelease, String>,
) -> (Status, Vec<String>) {
    match evidence {
        MatrixEvidence::NotRun { reason, observations } => {
            let mut details = vec![reason.clone()];
            if source.status != Status::NotRun {
                return (
                    Status::Fail,
                    vec![format!("matrix.json claims {}, evidence remains not-run", source.status.id())],
                );
            }
            for observation in observations {
                if !source.cases.contains(&observation.case) {
                    return (
                        Status::Fail,
                        vec![format!("observed case {} is not listed for {}", observation.case, source.id)],
                    );
                }
                match load_bound_observation_report(root, &observation.report) {
                    Ok(report) => match report.cases.get(&observation.case) {
                        Some(case) if case.status == observation.status => details.push(format!(
                            "observed {}: {} in sealed {} report (release {})",
                            observation.case,
                            outcome_id(observation.status),
                            report.header.evidence,
                            report.header.release
                        )),
                        Some(case) => {
                            return (
                                Status::Fail,
                                vec![format!(
                                    "{} status says {}, sealed report says {}",
                                    observation.case,
                                    outcome_id(observation.status),
                                    outcome_id(case.status)
                                )],
                            )
                        }
                        None => {
                            return (
                                Status::Unsupported,
                                vec![format!("sealed report does not contain {}", observation.case)],
                            )
                        }
                    },
                    Err(problem) => return (Status::Unsupported, vec![problem]),
                }
            }
            if !source.cases.is_empty() && source.control.is_empty() {
                details.push("a concrete valid control and evidence mechanism are still missing".into());
            } else if source.cases.is_empty() {
                details.push("a concrete case, minimally different valid control, and evidence mechanism are still missing".into());
            } else {
                details.push("no immutable paired report with the row's intended evidence type is bound".into());
            }
            (Status::NotRun, details)
        }
        MatrixEvidence::Unsupported { reason } => {
            if source.status != Status::Unsupported {
                (
                    Status::Fail,
                    vec![format!(
                        "matrix.json status {} disagrees with unsupported evidence",
                        source.status.id()
                    )],
                )
            } else {
                (Status::Unsupported, vec![reason.clone()])
            }
        }
        MatrixEvidence::Recorded { case, control, detector, report, subject, status } => {
            if source.status != status.to_status() {
                return (
                    Status::Fail,
                    vec![format!("matrix.json status {} disagrees with the recorded status", source.status.id())],
                );
            }
            let (status, details) =
                evaluate_recorded(
                    root,
                    required,
                    source,
                    case,
                    control,
                    detector,
                    report,
                    subject,
                    closing_release,
                    *status,
                );
            if source.status == Status::Pass && status != Status::Pass {
                (Status::Fail, details.into_iter().chain(["matrix.json claims pass without admissible bound evidence".into()]).collect())
            } else {
                (status, details)
            }
        }
    }
}

fn evaluate_recorded(
    root: &Path,
    required: &RequiredFile,
    source: &MatrixSourceRow,
    case_id: &str,
    control_id: &str,
    detector: &DetectorRef,
    binding: &EvidenceBinding,
    subject: &ReportSubject,
    closing_release: &Result<PinnedRelease, String>,
    recorded_status: RecordedStatus,
) -> (Status, Vec<String>) {
    if !source.cases.iter().any(|case| case == case_id)
        || source.control != control_id
        || case_id == control_id
    {
        return (Status::Fail, vec!["recorded case/control do not match the R8 row".into()]);
    }
    let pinned_release = match closing_release {
        Ok(release) => release,
        Err(problem) => return (Status::Unsupported, vec![format!("nominated closing release is unavailable: {problem}")]),
    };
    let report = match load_bound_pair_report(root, binding) {
        Ok(report) => report,
        Err(problem) => return (Status::Unsupported, vec![problem]),
    };
    if report.header.qualification == PairQualification::DevelopmentalUnqualified {
        return (Status::Unsupported, vec!["pair execution is developmental and has no nominated-build qualification".into()]);
    }
    if !report_subject_matches(subject, &report.header, pinned_release) {
        return (Status::Fail, vec!["recorded subject does not match the sealed pair report".into()]);
    }
    let expected_detector = match (detector, &report.header.evidence) {
        (DetectorRef::Mutation { id }, PairEvidenceKind::Mutation { id: reported_id, detector, patch_digest }) => {
            if id != reported_id {
                return (Status::Fail, vec!["sealed report names a different mutation subject".into()]);
            }
            if !required.mutations.contains(id) {
                return (Status::Fail, vec![format!("detector mutation {id} is not required")]);
            }
            let registered = match mutation_detector(root, id) {
                Ok(Some(registered)) => registered,
                Ok(None) => return (Status::Unsupported, vec![format!("mutation {id} has no registered detector")]),
                Err(problem) => return (Status::Fail, vec![problem]),
            };
            if detector != &registered.detector || patch_digest != &registered.patch_digest {
                return (Status::Fail, vec!["sealed report detector or mutation patch does not match the registered mutation".into()]);
            }
            Some(registered.detector)
        }
        (DetectorRef::NativeFault { id }, PairEvidenceKind::NativeFault { id: reported_id, detector })
        | (DetectorRef::ArtifactFault { id }, PairEvidenceKind::ArtifactFault { id: reported_id, detector }) => {
            if id != reported_id {
                return (Status::Fail, vec!["sealed report names a different fault subject".into()]);
            }
            Some(detector.clone())
        }
        (DetectorRef::Boundary, PairEvidenceKind::Boundary) => None,
        _ => return (Status::Fail, vec!["recorded evidence kind does not match the sealed pair report".into()]),
    };
    let (status, details) = evaluate_pair(&report, case_id, control_id, expected_detector.as_deref());
    if status == Status::Pass && recorded_status == RecordedStatus::Fail {
        (Status::Fail, vec!["record says fail but the sealed pair satisfied its declared evidence contrast".into()])
    } else {
        (status, details)
    }
}

fn evaluate_pair(
    report: &PairReport,
    case_id: &str,
    control_id: &str,
    expected_detector: Option<&str>,
) -> (Status, Vec<String>) {
    let Some(case) = report.cases.get(case_id) else {
        return (Status::Unsupported, vec![format!("sealed report does not contain case {case_id}")]);
    };
    let Some(control) = report.cases.get(control_id) else {
        return (Status::Unsupported, vec![format!("sealed report does not contain control {control_id}")]);
    };
    if case.role != PairRole::UnsafeCase || control.role != PairRole::ValidControl {
        return (Status::Fail, vec!["sealed report has incorrect case/control roles".into()]);
    }
    if !inputs_differ_only_at(&case.input, &control.input, &report.header.contrast_field) {
        return (Status::Fail, vec!["case and control inputs do not differ only at the declared contrast field".into()]);
    }
    if report.header.evidence == PairEvidenceKind::Boundary {
        if report.header.producer == PairProducer::CapturedReleaseInit {
            return match boundary::validate_captured_init_pair(report) {
                Ok(()) => (Status::Pass,vec!["complete developmental native/oracle initialization outcomes agree".into()]),
                Err(error) => (Status::Fail,vec![error]),
            };
        }
        if report.header.producer == PairProducer::CapturedWireBoundary {
            return match boundary::validate_captured_pair(report) {
                Ok(()) => (Status::Pass, vec!["complete developmental adapter/oracle boundary traces agree".into()]),
                Err(error) => (Status::Fail, vec![error]),
            };
        }
        if expected_detector.is_some() {
            return (Status::Fail, vec!["ordinary boundary evidence unexpectedly names a fault detector".into()]);
        }
        if case.baseline_expected != case.baseline_observed
            || control.baseline_expected != control.baseline_observed
        {
            return (Status::Fail, vec!["ordinary boundary observations do not match their declared results".into()]);
        }
        if case.mutated_observed != case.baseline_observed
            || control.mutated_observed != control.baseline_observed
            || case.fired_detector.is_some()
            || control.fired_detector.is_some()
        {
            return (Status::Fail, vec!["ordinary boundary evidence contains an undeclared second execution or fault".into()]);
        }
        return (Status::Pass, vec![format!("ordinary case/control observations bound to {}", report.header.subject.baseline_digest())]);
    }
    let Some(expected_detector) = expected_detector else {
        return (Status::Fail, vec!["fault evidence has no declared detector".into()]);
    };
    if case.baseline_expected != case.baseline_observed {
        return (Status::Fail, vec!["unsafe case does not match its expected baseline".into()]);
    }
    if control.baseline_expected != control.baseline_observed {
        return (Status::Fail, vec!["valid control does not match its expected baseline".into()]);
    }
    if case.mutated_observed == case.baseline_expected {
        return (Status::Fail, vec!["faulted unsafe case did not diverge from its expected result".into()]);
    }
    if case.fired_detector.as_deref() != Some(expected_detector) {
        return (Status::Fail, vec!["unsafe case did not fire the declared detector".into()]);
    }
    if control.mutated_observed != control.baseline_expected {
        return (Status::Fail, vec!["faulted valid control diverged from its own expected result".into()]);
    }
    if control.fired_detector.is_some() {
        return (Status::Fail, vec!["faulted valid control fired a detector".into()]);
    }
    (
        Status::Pass,
        vec![format!("fault case/control contrast bound to {}", report.header.subject.baseline_digest())],
    )
}

/// A contrast is one top-level field name or a JSON Pointer to one nested input field.
fn contrast_path_tokens(field: &str) -> Option<Vec<String>> {
    if !field.starts_with('/') {
        return valid_identifier(field).then(|| vec![field.to_owned()]);
    }
    let mut tokens = Vec::new();
    for raw in field[1..].split('/') {
        let mut token = String::new();
        let mut chars = raw.chars();
        while let Some(character) = chars.next() {
            if character == '~' {
                match chars.next()? {
                    '0' => token.push('~'),
                    '1' => token.push('/'),
                    _ => return None,
                }
            } else {
                token.push(character);
            }
        }
        if token.is_empty() {
            return None;
        }
        tokens.push(token);
    }
    (!tokens.is_empty()).then_some(tokens)
}

/// Requiring exactly one changed leaf makes the control a narrow test of the nominated boundary.
fn inputs_differ_only_at(case: &StrictValue, control: &StrictValue, contrast_field: &str) -> bool {
    let (StrictValue::Object(_), StrictValue::Object(_)) = (case, control) else {
        return false;
    };
    let Some(contrast_path) = contrast_path_tokens(contrast_field) else {
        return false;
    };
    let mut differences = Vec::new();
    if !collect_input_differences(case, control, &mut Vec::new(), &mut differences) {
        return false;
    }
    differences.len() == 1 && differences[0] == contrast_path
}

fn collect_input_differences(
    case: &StrictValue,
    control: &StrictValue,
    path: &mut Vec<String>,
    differences: &mut Vec<Vec<String>>,
) -> bool {
    if case == control {
        return true;
    }
    match (case, control) {
        (StrictValue::Object(case), StrictValue::Object(control)) if case.keys().eq(control.keys()) => {
            for (key, case_value) in case {
                path.push(key.clone());
                let valid = collect_input_differences(case_value, &control[key], path, differences);
                path.pop();
                if !valid || differences.len() > 1 {
                    return false;
                }
            }
            true
        }
        (StrictValue::Array(case), StrictValue::Array(control)) if case.len() == control.len() => {
            for (index, (case_value, control_value)) in case.iter().zip(control).enumerate() {
                path.push(index.to_string());
                let valid = collect_input_differences(case_value, control_value, path, differences);
                path.pop();
                if !valid || differences.len() > 1 {
                    return false;
                }
            }
            true
        }
        (StrictValue::Object(_), StrictValue::Object(_))
        | (StrictValue::Array(_), StrictValue::Array(_)) => false,
        (
            StrictValue::Null | StrictValue::Bool(_) | StrictValue::Number(_) | StrictValue::String(_),
            StrictValue::Null | StrictValue::Bool(_) | StrictValue::Number(_) | StrictValue::String(_),
        ) => {
            differences.push(path.clone());
            differences.len() <= 1
        }
        _ => false,
    }
}

fn mutation_detector(root: &Path, id: &str) -> Result<Option<RegisteredMutation>, String> {
    let directory = root.join("verification/corpus/mutations").join(id);
    let patch_path = directory.join("mutation.patch");
    if !patch_path.is_file() {
        return Ok(None);
    }
    let expect_path = directory.join("expect");
    let expected = fs::read_to_string(&expect_path)
        .map_err(|e| format!("{}: {e}", expect_path.display()))?;
    let detector = crate::mutation::registered_detector(&expected)
        .map_err(|problem| format!("{}: {problem}", expect_path.display()))?;
    let patch = fs::read(&patch_path).map_err(|e| format!("{}: {e}", patch_path.display()))?;
    Ok(Some(RegisteredMutation {
        detector,
        patch_digest: blake3::hash(&patch).to_hex().to_string(),
    }))
}

fn load_closing_release(root: &Path, nomination: &ClosingRelease) -> Result<PinnedRelease, String> {
    let (release_id, artifact) = match nomination {
        ClosingRelease::NotNominated { reason } => return Err(format!("not nominated: {reason}")),
        ClosingRelease::Nominated { release_id, artifact } => (release_id, artifact),
    };
    if !valid_digest(release_id) || !valid_digest(&artifact.manifest_blake3) {
        return Err("nominated closing release has an invalid release ID or manifest digest".into());
    }
    let relative = Path::new(&artifact.path);
    if relative.as_os_str().is_empty()
        || relative.components().any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err("nominated release path must be relative and contain only normal path components".into());
    }
    let evidence_root = match artifact.store {
        EvidenceStore::WorkspaceEvidence => workspace_evidence_root(root),
    }
    .ok_or_else(|| "workspace evidence directory is absent".to_string())?;
    reject_symlink_directory(&evidence_root, relative)?;
    let inspected = a2_release::inspect(&evidence_root.join(relative))
        .map_err(|problem| format!("nominated closing release artifact is invalid: {problem}"))?;
    if inspected.id().hex() != *release_id {
        return Err("nominated release ID does not match the inspected retained artifact".into());
    }
    let manifest_digest = inspected.manifest_digest();
    if manifest_digest.hex() != artifact.manifest_blake3 {
        return Err("nominated manifest digest does not match the inspected retained artifact".into());
    }
    Ok(PinnedRelease::from_inspected(&inspected))
}

fn load_bound_observation_report(root: &Path, binding: &EvidenceBinding) -> Result<ParsedReport, String> {
    let bytes = read_bound_bytes(root, binding)?;
    parse_report(&bytes).map_err(|problem| format!("{}: {problem}", binding.path))
}

fn load_bound_pair_report(root: &Path, binding: &EvidenceBinding) -> Result<PairReport, String> {
    let bytes = read_bound_bytes(root, binding)?;
    let report = parse_pair_report(&bytes).map_err(|problem| format!("{}: {problem}", binding.path))?;
    boundary::validate_sources(root, &report)?;
    boundary::validate_init_sources(root,&report)?;
    Ok(report)
}

fn read_bound_bytes(root: &Path, binding: &EvidenceBinding) -> Result<Vec<u8>, String> {
    if !valid_digest(&binding.blake3) {
        return Err("evidence binding has an invalid BLAKE3 digest".into());
    }
    let relative = Path::new(&binding.path);
    if relative.as_os_str().is_empty()
        || relative.components().any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err("evidence path must be relative and contain only normal path components".into());
    }
    let evidence_root = match binding.store {
        EvidenceStore::WorkspaceEvidence => workspace_evidence_root(root),
    }
    .ok_or_else(|| "workspace evidence directory is absent".to_string())?;
    let path = evidence_root.join(relative);
    reject_symlink_path(&evidence_root, relative)?;
    let bytes = fs::read(&path).map_err(|e| format!("cannot read bound evidence {}: {e}", path.display()))?;
    if !bound_digest_matches(&bytes, &binding.blake3) {
        return Err(format!("evidence digest mismatch for {}", binding.path));
    }
    Ok(bytes)
}

fn bound_digest_matches(bytes: &[u8], expected: &str) -> bool {
    valid_digest(expected) && blake3::hash(bytes).to_hex().as_str() == expected
}

fn workspace_evidence_root(root: &Path) -> Option<PathBuf> {
    let root = root.canonicalize().ok()?;
    let worktree_candidate = root.join(".work/evidence");
    if !path_has_symlink_between(&root, &worktree_candidate)
        && worktree_candidate.is_dir()
    {
        return Some(worktree_candidate);
    }

    let workspace_candidate = root.parent()?.parent()?.join("evidence");
    let workspace_base = root.parent()?.parent()?;
    if !path_has_symlink_between(workspace_base, &workspace_candidate)
        && workspace_candidate.is_dir()
    {
        return Some(workspace_candidate);
    }
    None
}

fn path_has_symlink_between(base: &Path, target: &Path) -> bool {
    let Ok(relative) = target.strip_prefix(base) else {
        return true;
    };
    let mut path = base.to_path_buf();
    for component in relative.components() {
        let Component::Normal(name) = component else {
            return true;
        };
        path.push(name);
        if fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
            return true;
        }
    }
    false
}

fn reject_symlink_path(base: &Path, relative: &Path) -> Result<(), String> {
    let mut path = base.to_path_buf();
    for component in relative.components() {
        let Component::Normal(name) = component else {
            return Err("report path must contain only normal components".into());
        };
        path.push(name);
        let metadata = fs::symlink_metadata(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if metadata.file_type().is_symlink() {
            return Err(format!("report path traverses symlink {}", path.display()));
        }
    }
    if !path.is_file() {
        return Err(format!("bound report {} is not a regular file", path.display()));
    }
    Ok(())
}

fn reject_symlink_directory(base: &Path, relative: &Path) -> Result<(), String> {
    let mut path = base.to_path_buf();
    for component in relative.components() {
        let Component::Normal(name) = component else {
            return Err("release artifact path must contain only normal components".into());
        };
        path.push(name);
        let metadata = fs::symlink_metadata(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if metadata.file_type().is_symlink() {
            return Err(format!("release artifact path traverses symlink {}", path.display()));
        }
    }
    if !path.is_dir() {
        return Err(format!("nominated release artifact {} is not a directory", path.display()));
    }
    Ok(())
}

fn parse_report(bytes: &[u8]) -> Result<ParsedReport, String> {
    let rows: Vec<StrictObject> = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if rows.len() < 2 {
        return Err("report must have a sealed header and at least one case object".into());
    }
    let mut records = rows.into_iter();
    let header = parse_header(records.next().expect("length checked").0)?;
    let mut cases = BTreeMap::new();
    for (index, record) in records.enumerate() {
        let case = parse_case(record.0).map_err(|e| format!("case record {}: {e}", index + 1))?;
        if cases.insert(case.0, case.1).is_some() {
            return Err("report repeats a case identity".into());
        }
    }
    Ok(ParsedReport { header, cases })
}

fn parse_pair_report(bytes: &[u8]) -> Result<PairReport, String> {
    let rows: Vec<StrictObject> = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if rows.len() != 3 {
        return Err("pair report must contain exactly one header, one unsafe case, and one valid control".into());
    }
    let mut records = rows.into_iter();
    let header = parse_pair_header(records.next().expect("length checked").0)?;
    let mut cases = BTreeMap::new();
    for (index, record) in records.enumerate() {
        let case = parse_pair_case(record.0).map_err(|e| format!("pair record {}: {e}", index + 1))?;
        if cases.insert(case.0, case.1).is_some() {
            return Err("pair report repeats a case identity".into());
        }
    }
    if !cases.values().any(|case| case.role == PairRole::UnsafeCase)
        || !cases.values().any(|case| case.role == PairRole::ValidControl)
    {
        return Err("pair report must contain an unsafe case and a valid control".into());
    }
    let report = PairReport { header, cases };
    boundary::validate_captured_pair(&report)?;
    Ok(report)
}

fn parse_header(mut fields: BTreeMap<String, StrictValue>) -> Result<ReportHeader, String> {
    let expected: BTreeSet<&str> = ["actual_server_digest", "driver_digest", "evidence", "release"].into();
    let actual: BTreeSet<&str> = fields.keys().map(String::as_str).collect();
    if actual != expected {
        return Err("sealed report header must contain exactly actual_server_digest, driver_digest, evidence, release".into());
    }
    let header = ReportHeader {
        actual_server_digest: take_string(&mut fields, "actual_server_digest")?,
        driver_digest: take_string(&mut fields, "driver_digest")?,
        evidence: take_string(&mut fields, "evidence")?,
        release: take_string(&mut fields, "release")?,
    };
    if !valid_digest(&header.actual_server_digest) || !valid_digest(&header.driver_digest) {
        return Err("sealed report header has an invalid executable digest".into());
    }
    if header.evidence != "recovery-drill" || header.release.is_empty() {
        return Err("sealed report header does not identify a recovery drill and release subject".into());
    }
    Ok(header)
}

fn parse_case(mut fields: BTreeMap<String, StrictValue>) -> Result<(String, ReportCase), String> {
    if fields.keys().any(|key| !REPORT_CASE_KEYS.contains(&key.as_str())) {
        return Err("case object has an unknown field".into());
    }
    for value in fields.values() {
        if !value.is_string_or_unsigned() {
            return Err("case record fields must be strings or unsigned integers".into());
        }
    }
    let id = take_string(&mut fields, "case")?;
    if !valid_identifier(&id) {
        return Err("case identity is invalid".into());
    }
    let host = take_string(&mut fields, "host")?;
    if host.is_empty() {
        return Err("case host is empty".into());
    }
    let status = match take_string(&mut fields, "status")?.as_str() {
        "pass" => ReportStatus::Pass,
        "fail" => ReportStatus::Fail,
        "inconclusive" => ReportStatus::Inconclusive,
        "unsupported" => ReportStatus::Unsupported,
        other => return Err(format!("unknown case status {other}")),
    };
    Ok((id, ReportCase { status }))
}

fn parse_pair_header(mut fields: BTreeMap<String, StrictValue>) -> Result<PairReportHeader, String> {
    if !matches!(fields.get("schema"), Some(StrictValue::String(schema)) if schema == PAIR_REPORT_SCHEMA) {
        return Err(format!("pair report schema must be {PAIR_REPORT_SCHEMA}; older reports are historical unqualified evidence"));
    }
    let common: BTreeSet<&str> = [
        "schema",
        "release_id",
        "release_manifest_digest",
        "contrast_field",
        "subject",
        "producer",
        "qualification",
        "release_usage",
        "sources",
        "evidence_type",
    ]
    .into();
    let actual: BTreeSet<&str> = fields.keys().map(String::as_str).collect();
    if !common.is_subset(&actual) {
        return Err("pair header is missing a common subject or evidence-type field".into());
    }
    let schema = take_string(&mut fields, "schema")?;
    if schema != PAIR_REPORT_SCHEMA {
        return Err(format!("pair report schema must be {PAIR_REPORT_SCHEMA}"));
    }
    let evidence_type = take_string(&mut fields, "evidence_type")?;
    let header = PairReportHeader {
        release_id: take_string(&mut fields, "release_id")?,
        release_manifest_digest: take_string(&mut fields, "release_manifest_digest")?,
        contrast_field: take_string(&mut fields, "contrast_field")?,
        subject: take_typed(&mut fields, "subject")?,
        producer: take_typed(&mut fields, "producer")?,
        qualification: take_typed(&mut fields, "qualification")?,
        release_usage: take_typed(&mut fields, "release_usage")?,
        sources: take_typed(&mut fields, "sources")?,
        evidence: match evidence_type.as_str() {
            "source-mutation" => {
                expect_report_fields(&fields, &["mutation_id", "detector", "patch_digest", "mutation_build"])?;
                let mutation_build = take_string(&mut fields, "mutation_build")?;
                if mutation_build != "success" {
                    return Err("mutated executable did not build successfully".into());
                }
                PairEvidenceKind::Mutation {
                    id: take_string(&mut fields, "mutation_id")?,
                    detector: take_string(&mut fields, "detector")?,
                    patch_digest: take_string(&mut fields, "patch_digest")?,
                }
            }
            "native-fault" => {
                return Err("native-fault execution capability is not registered".into());
            }
            "artifact-fault" => {
                return Err("artifact-fault execution capability is not registered".into());
            }
            "boundary" => {
                expect_report_fields(&fields, &[])?;
                PairEvidenceKind::Boundary
            }
            other => return Err(format!("unknown pair evidence type {other}")),
        },
    };
    if !valid_digest(&header.release_id)
        || !valid_digest(&header.release_manifest_digest)
        || contrast_path_tokens(&header.contrast_field).is_none()
        || !header.subject.valid()
    {
        return Err("pair header has an invalid subject".into());
    }
    match &header.evidence {
        PairEvidenceKind::Mutation { id, detector, patch_digest } => {
            if !valid_identifier(id)
                || detector.trim().is_empty()
                || !valid_digest(patch_digest)
                || header.subject.baseline_digest() == header.subject.variant_digest()
            {
                return Err("source-mutation pair header has an invalid or unchanged subject".into());
            }
        }
        PairEvidenceKind::NativeFault { id, detector }
        | PairEvidenceKind::ArtifactFault { id, detector } => {
            if !valid_identifier(id) || detector.trim().is_empty() {
                return Err("fault pair header has an invalid fault or detector identity".into());
            }
        }
        PairEvidenceKind::Boundary => {}
    }
    match (&header.producer, &header.subject, &header.sources, &header.evidence) {
        (PairProducer::CapturedA42Server, PairExecutionSubject::ActualServer { .. },
            PairSources::ManualServerBoundary { producer_source_digest }, PairEvidenceKind::Boundary)
            if valid_digest(producer_source_digest) && header.release_usage == PairReleaseUsage::ExecutedServerArtifact => {},
        (PairProducer::CapturedWireBoundary, PairExecutionSubject::AdapterLinked { .. },
            PairSources::WireTrace { pair_definition_path, pair_definition_digest, trace_source_path, trace_source_digest,
                execution_source_digest, authored_content_root, authored_content_digest },
            PairEvidenceKind::Boundary) if safe_corpus_path(pair_definition_path, "paired")
                && safe_corpus_path(trace_source_path, "") && valid_digest(pair_definition_digest)
                && valid_digest(trace_source_digest) && valid_digest(execution_source_digest)
                && Path::new(authored_content_root).is_absolute() && valid_digest(authored_content_digest)
                && header.release_usage == PairReleaseUsage::InspectedCompatibilityOnly
                && header.subject.baseline_digest() == header.subject.driver_digest() => {},
        (PairProducer::SuppliedObservations, PairExecutionSubject::UnexecutedFiles { .. }, PairSources::SuppliedObservations, _)
            if header.release_usage == PairReleaseUsage::SuppliedIdentityPin => {},
        (PairProducer::CapturedReleaseInit, PairExecutionSubject::AdapterLinked { .. },
            PairSources::ReleaseInit { request_path, request_digest, pair_definition_path, pair_definition_digest,
                request_source_path, request_source_digest, evidence_root, case_fixture, control_fixture, execution_source_digest },
            PairEvidenceKind::Boundary) if Path::new(request_path).is_absolute() && valid_digest(request_digest)
                && safe_corpus_path(pair_definition_path,"paired") && valid_digest(pair_definition_digest)
                && safe_corpus_path(request_source_path,"matrix/release-init") && valid_digest(request_source_digest)
                && Path::new(evidence_root).is_absolute() && valid_digest(execution_source_digest)
                && valid_digest(&case_fixture.census_digest) && valid_digest(&control_fixture.census_digest)
                && case_fixture.reference != control_fixture.reference
                && header.contrast_field == "/params/release"
                && header.release_usage == PairReleaseUsage::InspectedInitFixtures
                && header.subject.baseline_digest() == header.subject.driver_digest() => {},
        _ => return Err("pair producer, execution role, sources and evidence capability disagree".into()),
    }
    Ok(header)
}

fn take_typed<T: serde::de::DeserializeOwned>(fields: &mut BTreeMap<String, StrictValue>, key: &str) -> Result<T, String> {
    serde_json::from_value(runner::json_value(&take_value(fields, key)?)).map_err(|error| format!("pair {key}: {error}"))
}

fn safe_corpus_path(path: &str, area: &str) -> bool {
    let prefix = if area.is_empty() { "verification/corpus/".to_owned() } else { format!("verification/corpus/{area}/") };
    path.starts_with(&prefix) && Path::new(path).components().all(|part| matches!(part, Component::Normal(_)))
}

fn expect_report_fields(fields: &BTreeMap<String, StrictValue>, expected: &[&str]) -> Result<(), String> {
    let expected: BTreeSet<&str> = expected.iter().copied().collect();
    let actual: BTreeSet<&str> = fields.keys().map(String::as_str).collect();
    if actual != expected {
        return Err("pair header fields do not match its declared evidence type".into());
    }
    Ok(())
}

fn parse_pair_case(mut fields: BTreeMap<String, StrictValue>) -> Result<(String, PairReportCase), String> {
    let expected: BTreeSet<&str> = [
        "case",
        "role",
        "input",
        "baseline_expected",
        "baseline_observed",
        "mutated_observed",
        "fired_detector",
    ]
    .into();
    let actual: BTreeSet<&str> = fields.keys().map(String::as_str).collect();
    if actual != expected {
        return Err("pair member must contain identity, role, expected and observed results".into());
    }
    let id = take_string(&mut fields, "case")?;
    if !valid_identifier(&id) {
        return Err("pair member case identity is invalid".into());
    }
    let role = match take_string(&mut fields, "role")?.as_str() {
        "unsafe-case" => PairRole::UnsafeCase,
        "valid-control" => PairRole::ValidControl,
        other => return Err(format!("unknown pair member role {other}")),
    };
    let input = take_value(&mut fields, "input")?;
    let baseline_expected = take_value(&mut fields, "baseline_expected")?;
    let baseline_observed = take_value(&mut fields, "baseline_observed")?;
    let mutated_observed = take_value(&mut fields, "mutated_observed")?;
    let fired_detector = match fields.remove("fired_detector") {
        Some(StrictValue::Null) => None,
        Some(StrictValue::String(value)) if !value.trim().is_empty() => Some(value),
        _ => return Err("fired_detector must be a nonempty detector identity or null".into()),
    };
    Ok((id, PairReportCase {
        role,
        input,
        baseline_expected,
        baseline_observed,
        mutated_observed,
        fired_detector,
    }))
}

fn take_string(fields: &mut BTreeMap<String, StrictValue>, key: &str) -> Result<String, String> {
    match fields.remove(key) {
        Some(StrictValue::String(value)) => Ok(value),
        _ => Err(format!("report field {key} must be a string")),
    }
}

fn take_value(fields: &mut BTreeMap<String, StrictValue>, key: &str) -> Result<StrictValue, String> {
    fields.remove(key).ok_or_else(|| format!("report field {key} is missing"))
}

fn report_subject_matches(
    subject: &ReportSubject,
    report: &PairReportHeader,
    closing_release: &PinnedRelease,
) -> bool {
    matches!(report.subject, PairExecutionSubject::ActualServer { .. })
        && subject.release_id == closing_release.release_id.hex()
        && subject.release_manifest_digest == closing_release.manifest_digest.hex()
        && subject.release_id == report.release_id
        && subject.release_manifest_digest == report.release_manifest_digest
        && subject.baseline_server_digest == report.subject.baseline_digest()
        && subject.mutated_server_digest == report.subject.variant_digest()
        && subject.driver_digest == report.subject.driver_digest()
}

fn valid_digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

fn outcome_id(status: ReportStatus) -> &'static str {
    match status {
        ReportStatus::Pass => "pass",
        ReportStatus::Fail => "fail",
        ReportStatus::Inconclusive => "inconclusive",
        ReportStatus::Unsupported => "unsupported",
    }
}

impl RecordedStatus {
    fn to_status(self) -> Status {
        match self {
            Self::Pass => Status::Pass,
            Self::Fail => Status::Fail,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct ScratchDir(PathBuf);

    impl Drop for ScratchDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const R8_CONTRACTS: &str = r#"
A01 FND-01,FND-02
A02 FND-01,FND-02
A03 FND-03,FND-06
A04 FND-07,TIM-04
A05 FND-08,CMP-01
A06 WLD-03,WLD-05,TIM-14
A07 WLD-02,WLD-04,WLD-07
A08 WLD-06,BTL-11,BTL-12
A09 WLD-07,TIM-06
A10 WLD-08,TIM-08
A11 TIM-04,TIM-11
A12 TIM-02,BTL-12,BTL-18
A13 TIM-10,TIM-11
A14 TIM-09
A15 TIM-08,INF-09,INF-11
A16 WLD-10,TIM-12
A17 BTL-07
A18 BTL-08
A19 BTL-07,BTL-11
A20 BTL-02,BTL-03
A21 BTL-04,BTL-05,BTL-19
A22 BTL-04,BTL-13
A23 BTL-10,BTL-11
A24 BTL-11,BTL-12
A25 BTL-13
A26 BTL-09
A27 BTL-06,BTL-14
A28 FND-07,BTL-10,BTL-15
A29 BTL-16
A30 BTL-16,BTL-17,WLD-11
A31 BTL-17
A32 BTL-17,INF-08
A33 INF-02,INF-03,INF-06
A34 INF-04,INF-12
A35 INF-07,INF-08,INF-11
A36 INF-05,INF-06,BTL-19
A37 INF-09,INF-10,BTL-20
A38 REL-04,REL-05
A39 REL-03,REL-07,REL-09
A40 REL-08,REL-10
A41 TIM-13,TIM-14,TIM-15
A42 TIM-13
A43 TIM-11,TIM-13,REL-09,REL-11
A44 INF-11,TIM-15
A45 REL-12,CMP-06
A46 proof integrity
A47 INF-02,INF-03
A48 INF-04,INF-13
A49 INF-03,INF-13
A50 INF-02,INF-13
"#;

    #[test]
    fn r8_inventory_keeps_all_fifty_exact_contract_sets() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("repository root");
        let source: MatrixFile = read_json(&root.join("verification/corpus/matrix.json"))
            .expect("R8 matrix");
        let expected: BTreeMap<&str, BTreeSet<&str>> = R8_CONTRACTS
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| {
                let (id, contracts) = line.split_once(' ').expect("contract row");
                (id, contracts.split(',').collect())
            })
            .collect();
        assert_eq!(source.rows.len(), MATRIX_COUNT);
        for row in &source.rows {
            let actual: BTreeSet<&str> = row.contracts.iter().map(String::as_str).collect();
            assert_eq!(Some(&actual), expected.get(row.id.as_str()), "{}", row.id);
        }
    }

    #[test]
    fn corpus_keeps_every_r8_row_not_run_until_pair_evidence_exists() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("repository root");
        let report = check(&root).expect("valid matrix inventory");
        assert_eq!(report.rows.len(), MATRIX_COUNT);
        assert!(report.rows.iter().all(|row| row.status == Status::NotRun));
    }

    #[test]
    fn sealed_report_reader_rejects_non_objects_duplicate_keys_and_bad_headers() {
        let good = br#"[{"actual_server_digest":"0000000000000000000000000000000000000000000000000000000000000000","driver_digest":"0000000000000000000000000000000000000000000000000000000000000000","evidence":"recovery-drill","release":"/release"},{"case":"paired-case","host":"actual-server","status":"pass"}]"#;
        assert!(parse_report(good).is_ok());
        assert!(parse_report(br#"[5]"#).is_err());
        assert!(parse_report(br#"[{"case":"a","case":"b"}]"#).is_err());
        assert!(parse_report(br#"[{"actual_server_digest":"bad","driver_digest":"bad","evidence":"recovery-drill","release":"/release"},{"case":"a","host":"actual-server","status":"pass"}]"#).is_err());
        assert!(parse_report(br#"[{"actual_server_digest":"0000000000000000000000000000000000000000000000000000000000000000","driver_digest":"0000000000000000000000000000000000000000000000000000000000000000","evidence":"recovery-drill","release":"/release"},{"case":"a","host":"actual-server","status":"pass""#).is_err());
    }

    fn expected_result(value: &str) -> StrictValue {
        StrictValue::String(value.into())
    }

    fn input(fields: &[(&str, &str)]) -> StrictValue {
        StrictValue::Object(
            fields
                .iter()
                .map(|(key, value)| ((*key).into(), expected_result(value)))
                .collect(),
        )
    }

    fn pair_case(
        role: PairRole,
        input: StrictValue,
        baseline_expected: &str,
        baseline_observed: &str,
        mutated_observed: &str,
        fired_detector: Option<&str>,
    ) -> PairReportCase {
        PairReportCase {
            role,
            input,
            baseline_expected: expected_result(baseline_expected),
            baseline_observed: expected_result(baseline_observed),
            mutated_observed: expected_result(mutated_observed),
            fired_detector: fired_detector.map(str::to_owned),
        }
    }

    fn pair_report() -> PairReport {
        PairReport {
            header: PairReportHeader {
                release_id: "a".repeat(64),
                release_manifest_digest: "b".repeat(64),
                contrast_field: "target".into(),
                subject: PairExecutionSubject::ActualServer {
                    baseline_executable_digest: "0".repeat(64), variant_executable_digest: "1".repeat(64), driver_digest: "2".repeat(64),
                },
                producer: PairProducer::SuppliedObservations,
                qualification: PairQualification::DevelopmentalUnqualified,
                release_usage: PairReleaseUsage::SuppliedIdentityPin,
                sources: PairSources::SuppliedObservations,
                evidence: PairEvidenceKind::Mutation {
                    id: "floor-to-truncation".into(),
                    detector: "divergence:post".into(),
                    patch_digest: "3".repeat(64),
                },
            },
            cases: BTreeMap::from([
                (
                    "unsafe-case".into(),
                    pair_case(PairRole::UnsafeCase, input(&[("action", "strike"), ("target", "invalid")]), "unsafe-baseline", "unsafe-baseline", "mutated-unsafe", Some("divergence:post")),
                ),
                (
                    "valid-control".into(),
                    pair_case(PairRole::ValidControl, input(&[("action", "strike"), ("target", "valid")]), "control-baseline", "control-baseline", "control-baseline", None),
                ),
            ]),
        }
    }

    #[test]
    fn pair_contrast_accepts_one_nested_json_pointer_and_rejects_multiple_changes() {
        let case: StrictValue = serde_json::from_str(
            r#"{"params":{"fight":{"abilities":[{"reach":4,"startup":3}]}}}"#,
        )
        .unwrap();
        let control: StrictValue = serde_json::from_str(
            r#"{"params":{"fight":{"abilities":[{"reach":3,"startup":3}]}}}"#,
        )
        .unwrap();
        assert!(inputs_differ_only_at(&case, &control, "/params/fight/abilities/0/reach"));
        assert!(!inputs_differ_only_at(&case, &control, "/params/fight/abilities/0/startup"));
        assert!(!inputs_differ_only_at(&case, &control, "/params/fight/missing"));
        assert!(contrast_path_tokens("/params/a~1b/c~0d").is_some());
        assert!(contrast_path_tokens("/params/~2field").is_none());

        let multiple: StrictValue = serde_json::from_str(
            r#"{"params":{"fight":{"abilities":[{"reach":4,"startup":2}]}}}"#,
        )
        .unwrap();
        assert!(!inputs_differ_only_at(&case, &multiple, "/params/fight/abilities/0/reach"));
        assert!(!inputs_differ_only_at(&case, &multiple, "/params/fight/abilities/0"));
    }

    #[test]
    fn pair_contrast_rejects_structural_changes_but_accepts_scalar_leaf_changes() {
        let structural_changes = [
            (r#"{"op":"noop"}"#, r#"{"op":{"a":"1","b":"2"}}"#, "op"),
            (r#"{"op":{"a":"1","b":"2"}}"#, r#"{"op":"noop"}"#, "op"),
            (r#"{"op":["item"]}"#, r#"{"op":{"item":"value"}}"#, "/op"),
            (r#"{"op":{"item":"value"}}"#, r#"{"op":["item"]}"#, "/op"),
            (r#"{"outer":{"value":null}}"#, r#"{"outer":{"value":{"a":"1"}}}"#, "/outer/value"),
            (r#"{"outer":{"value":{"a":"1"}}}"#, r#"{"outer":{"value":null}}"#, "/outer/value"),
        ];
        for (case, control, contrast) in structural_changes {
            let case: StrictValue = serde_json::from_str(case).unwrap();
            let control: StrictValue = serde_json::from_str(control).unwrap();
            assert!(
                !inputs_differ_only_at(&case, &control, contrast),
                "structural difference was accepted at {contrast}"
            );
        }

        let numeric: StrictValue = serde_json::from_str(r#"{"outer":{"value":4}}"#).unwrap();
        let textual: StrictValue = serde_json::from_str(r#"{"outer":{"value":"4"}}"#).unwrap();
        assert!(inputs_differ_only_at(&numeric, &textual, "/outer/value"));

        let escaped_case: StrictValue = serde_json::from_str(r#"{"params":{"a/b":{"c~d":1}}}"#).unwrap();
        let escaped_control: StrictValue = serde_json::from_str(r#"{"params":{"a/b":{"c~d":2}}}"#).unwrap();
        assert!(inputs_differ_only_at(&escaped_case, &escaped_control, "/params/a~1b/c~0d"));
    }

    fn test_release_manifest_with_world_digest(world_bytes: &[u8]) -> a2_release::ReleaseManifest {
        use a2_release::{Digest, EngineDescriptor, OriginClass, PayloadEntry, PayloadRole, ReleaseCore, ReleaseOrigin};

        let entries = PayloadRole::ALL
            .into_iter()
            .map(|role| PayloadEntry {
                role,
                path: role.filename().into(),
                length_decimal: if role == PayloadRole::World { world_bytes.len().to_string() } else { "0".into() },
                blake3: if role == PayloadRole::World { Digest::of(world_bytes) } else { Digest::of(b"") },
                format_version: role.format_version(),
            })
            .collect();
        a2_release::ReleaseManifest::new(ReleaseCore {
            engine_requirement: EngineDescriptor::current(),
            origin: ReleaseOrigin { class: OriginClass::Authored, recipe_digest: Digest::of(b"recipe") },
            entries,
        })
        .expect("valid test release manifest")
    }

    #[test]
    fn mutation_pair_requires_each_baseline_and_the_expected_case_control_contrast() {
        let report = pair_report();
        assert_eq!(evaluate_pair(&report, "unsafe-case", "valid-control", Some("divergence:post")).0, Status::Pass);

        let mut ordinary = pair_report();
        ordinary.header.evidence = PairEvidenceKind::Boundary;
        ordinary.header.subject = PairExecutionSubject::ActualServer {
            baseline_executable_digest: "0".repeat(64), variant_executable_digest: "0".repeat(64), driver_digest: "2".repeat(64),
        };
        for case in ordinary.cases.values_mut() {
            case.mutated_observed = case.baseline_observed.clone();
            case.fired_detector = None;
        }
        assert_eq!(evaluate_pair(&ordinary, "unsafe-case", "valid-control", None).0, Status::Pass);

        let mut native_fault = pair_report();
        native_fault.header.evidence = PairEvidenceKind::NativeFault {
            id: "crash-before-commit".into(),
            detector: "recovery-state".into(),
        };
        native_fault.header.subject = ordinary.header.subject.clone();
        assert_eq!(evaluate_pair(&native_fault, "unsafe-case", "valid-control", Some("divergence:post")).0, Status::Pass);

        let mut artifact_fault = native_fault;
        artifact_fault.header.evidence = PairEvidenceKind::ArtifactFault {
            id: "missing-world-payload".into(),
            detector: "recovery-state".into(),
        };
        assert_eq!(evaluate_pair(&artifact_fault, "unsafe-case", "valid-control", Some("divergence:post")).0, Status::Pass);

        let mut both_trigger = pair_report();
        both_trigger.cases.get_mut("valid-control").unwrap().fired_detector = Some("divergence:post".into());
        assert_eq!(evaluate_pair(&both_trigger, "unsafe-case", "valid-control", Some("divergence:post")).0, Status::Fail);

        let mut neither_triggers = pair_report();
        neither_triggers.cases.get_mut("unsafe-case").unwrap().fired_detector = None;
        assert_eq!(evaluate_pair(&neither_triggers, "unsafe-case", "valid-control", Some("divergence:post")).0, Status::Fail);

        let mut wrong_baseline = pair_report();
        wrong_baseline.cases.get_mut("valid-control").unwrap().baseline_observed = expected_result("unmatched-control");
        assert_eq!(evaluate_pair(&wrong_baseline, "unsafe-case", "valid-control", Some("divergence:post")).0, Status::Fail);

        let mut multiple_input_changes = pair_report();
        multiple_input_changes.cases.get_mut("valid-control").unwrap().input =
            input(&[("action", "guard"), ("target", "valid")]);
        assert_eq!(evaluate_pair(&multiple_input_changes, "unsafe-case", "valid-control", Some("divergence:post")).0, Status::Fail);

        let mut missing_control = pair_report();
        missing_control.cases.remove("valid-control");
        assert_eq!(evaluate_pair(&missing_control, "unsafe-case", "valid-control", Some("divergence:post")).0, Status::Unsupported);
    }

    #[test]
    fn pair_report_requires_typed_evidence_and_complete_unique_results() {
        let mutation_header = r#"{"schema":"a2-matrix-pair/3","evidence_type":"source-mutation","release_id":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","release_manifest_digest":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","contrast_field":"target","baseline_server_digest":"0000000000000000000000000000000000000000000000000000000000000000","mutated_server_digest":"1111111111111111111111111111111111111111111111111111111111111111","driver_digest":"2222222222222222222222222222222222222222222222222222222222222222","mutation_id":"floor-to-truncation","detector":"divergence:post","patch_digest":"3333333333333333333333333333333333333333333333333333333333333333","mutation_build":"success"}"#;
        let ordinary_header = r#"{"schema":"a2-matrix-pair/3","evidence_type":"boundary","release_id":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","release_manifest_digest":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","contrast_field":"target","baseline_server_digest":"0000000000000000000000000000000000000000000000000000000000000000","mutated_server_digest":"0000000000000000000000000000000000000000000000000000000000000000","driver_digest":"2222222222222222222222222222222222222222222222222222222222222222"}"#;
        let native_header = r#"{"schema":"a2-matrix-pair/3","evidence_type":"native-fault","release_id":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","release_manifest_digest":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","contrast_field":"target","baseline_server_digest":"0000000000000000000000000000000000000000000000000000000000000000","mutated_server_digest":"0000000000000000000000000000000000000000000000000000000000000000","driver_digest":"2222222222222222222222222222222222222222222222222222222222222222","fault_id":"crash-before-commit","detector":"recovery-state"}"#;
        let artifact_header = native_header.replace("native-fault", "artifact-fault").replace("crash-before-commit", "missing-world-payload");
        let cases = r#"{"case":"unsafe-case","role":"unsafe-case","input":{"action":"strike","target":"invalid"},"baseline_expected":"expected-unsafe","baseline_observed":"expected-unsafe","mutated_observed":"injected-unsafe","fired_detector":"divergence:post"},{"case":"valid-control","role":"valid-control","input":{"action":"strike","target":"valid"},"baseline_expected":"expected-control","baseline_observed":"expected-control","mutated_observed":"expected-control","fired_detector":null}"#;
        let current_header = |legacy: &str| {
            let mut value: serde_json::Value = serde_json::from_str(legacy).unwrap();
            let subject = serde_json::json!({"kind":"unexecuted-files",
                "baseline_executable_digest":value["baseline_server_digest"],
                "variant_executable_digest":value["mutated_server_digest"],"driver_digest":value["driver_digest"]});
            let fields = value.as_object_mut().unwrap();
            for key in ["baseline_server_digest", "mutated_server_digest", "driver_digest"] { fields.remove(key); }
            fields.insert("schema".into(), serde_json::json!(PAIR_REPORT_SCHEMA));
            fields.insert("subject".into(), subject);
            fields.insert("producer".into(), serde_json::json!("supplied-observations"));
            fields.insert("qualification".into(), serde_json::json!("developmental-unqualified"));
            fields.insert("release_usage".into(), serde_json::json!("supplied-identity-pin"));
            fields.insert("sources".into(), serde_json::json!({"kind":"supplied-observations"}));
            value.to_string()
        };
        assert!(parse_pair_report(format!("[{mutation_header},{cases}]").as_bytes()).is_err());
        let mutation_header = current_header(mutation_header);
        let ordinary_header = current_header(ordinary_header);
        let native_header = current_header(native_header);
        let artifact_header = current_header(&artifact_header);
        let mutation_report = format!("[{mutation_header},{cases}]");
        assert!(parse_pair_report(mutation_report.as_bytes()).is_ok());
        for header in [ordinary_header.as_str()] {
            let report = format!("[{header},{cases}]");
            assert!(parse_pair_report(report.as_bytes()).is_ok(), "{header}");
        }
        for header in [&native_header, &artifact_header] {
            assert!(parse_pair_report(format!("[{header},{cases}]").as_bytes()).is_err());
        }
        let compile_error = mutation_report.replace("\"success\"", "\"compile-error\"");
        assert!(parse_pair_report(compile_error.as_bytes()).is_err());
        let duplicate_key = mutation_report.replace("\"baseline_expected\":\"expected-unsafe\"", "\"baseline_expected\":\"x\",\"baseline_expected\":\"expected-unsafe\"");
        assert!(parse_pair_report(duplicate_key.as_bytes()).is_err());
        let duplicate_member = mutation_report.replace("\"case\":\"valid-control\"", "\"case\":\"unsafe-case\"");
        assert!(parse_pair_report(duplicate_member.as_bytes()).is_err());
        let missing_fault_subject = native_header.replace(",\"fault_id\":\"crash-before-commit\"", "");
        assert!(parse_pair_report(format!("[{missing_fault_subject},{cases}]").as_bytes()).is_err());
    }

    #[test]
    fn recorded_subject_must_match_the_immutable_pair_report_subject() {
        let report = pair_report();
        let subject = ReportSubject {
            release_id: report.header.release_id.clone(),
            release_manifest_digest: report.header.release_manifest_digest.clone(),
            baseline_server_digest: report.header.subject.baseline_digest().to_owned(),
            mutated_server_digest: report.header.subject.variant_digest().to_owned(),
            driver_digest: report.header.subject.driver_digest().to_owned(),
        };
        let pinned_release = PinnedRelease {
            release_id: a2_release::Digest::parse(&subject.release_id).unwrap(),
            manifest_digest: a2_release::Digest::parse(&subject.release_manifest_digest).unwrap(),
        };
        assert!(report_subject_matches(&subject, &report.header, &pinned_release));
        let wrong_subject = ReportSubject {
            driver_digest: "4".repeat(64),
            ..subject
        };
        assert!(!report_subject_matches(&wrong_subject, &report.header, &pinned_release));
    }

    #[test]
    fn pair_report_cannot_designate_itself_as_the_closing_release() {
        let report = pair_report();
        let subject = ReportSubject {
            release_id: report.header.release_id.clone(),
            release_manifest_digest: report.header.release_manifest_digest.clone(),
            baseline_server_digest: report.header.subject.baseline_digest().to_owned(),
            mutated_server_digest: report.header.subject.variant_digest().to_owned(),
            driver_digest: report.header.subject.driver_digest().to_owned(),
        };
        let nominated = PinnedRelease {
            release_id: a2_release::Digest::parse(&"c".repeat(64)).unwrap(),
            manifest_digest: a2_release::Digest::parse(&"d".repeat(64)).unwrap(),
        };
        assert!(!report_subject_matches(&subject, &report.header, &nominated));
    }

    #[test]
    fn a_recorded_matrix_pass_with_a_missing_nominated_release_is_rejected() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("repository root");
        let nomination = ClosingRelease::Nominated {
            release_id: "a".repeat(64),
            artifact: ReleaseArtifactBinding {
                store: EvidenceStore::WorkspaceEvidence,
                path: "nonexistent-closing-release".into(),
                manifest_blake3: "b".repeat(64),
            },
        };
        let closing_release = load_closing_release(&root, &nomination);
        assert!(closing_release.is_err());

        let required = RequiredFile {
            matrix: (1..=MATRIX_COUNT).map(|n| format!("A{n:02}")).collect(),
            mutations: vec!["unregistered-test-mutation".into()],
            obligations: Vec::new(),
        };
        let source = MatrixSourceRow {
            id: "A01".into(),
            contracts: vec!["FND-01".into()],
            cases: vec!["unsafe-case".into()],
            control: "valid-control".into(),
            status: Status::Pass,
        };
        let evidence = MatrixEvidence::Recorded {
            case: "unsafe-case".into(),
            control: "valid-control".into(),
            detector: DetectorRef::Mutation { id: "unregistered-test-mutation".into() },
            report: EvidenceBinding {
                store: EvidenceStore::WorkspaceEvidence,
                path: "pair-report.json".into(),
                blake3: "c".repeat(64),
            },
            subject: ReportSubject {
                release_id: "a".repeat(64),
                release_manifest_digest: "b".repeat(64),
                baseline_server_digest: "d".repeat(64),
                mutated_server_digest: "e".repeat(64),
                driver_digest: "f".repeat(64),
            },
            status: RecordedStatus::Pass,
        };
        let (status, _) = evaluate_row(&root, &required, &source, &evidence, &closing_release);
        assert_eq!(status, Status::Fail);
    }

    #[test]
    fn a_report_is_accepted_only_at_its_committed_digest() {
        let bytes = br#"[{"sealed":"report"}]"#;
        let digest = blake3::hash(bytes).to_hex().to_string();
        assert!(bound_digest_matches(bytes, &digest));
        assert!(!bound_digest_matches(bytes, &"0".repeat(64)));
        assert!(!bound_digest_matches(bytes, "not-a-digest"));
    }

    #[test]
    fn missing_registered_detector_and_wrong_case_control_never_pass() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("repository root");
        assert!(mutation_detector(&root, "unregistered-test-mutation").unwrap().is_none());

        let required = RequiredFile {
            matrix: Vec::new(),
            mutations: vec!["unregistered-test-mutation".into()],
            obligations: Vec::new(),
        };
        let source = MatrixSourceRow {
            id: "A01".into(),
            contracts: vec!["FND-01".into()],
            cases: vec!["unsafe-case".into()],
            control: "valid-control".into(),
            status: Status::Pass,
        };
        let subject = ReportSubject {
            release_id: "a".repeat(64),
            release_manifest_digest: "b".repeat(64),
            baseline_server_digest: "0".repeat(64),
            mutated_server_digest: "1".repeat(64),
            driver_digest: "2".repeat(64),
        };
        let binding = EvidenceBinding {
            store: EvidenceStore::WorkspaceEvidence,
            path: "missing-pair.json".into(),
            blake3: "3".repeat(64),
        };
        let closing_release = Err("not nominated".into());
        let (status, _) = evaluate_recorded(
            &root,
            &required,
            &source,
            "unlisted-case",
            "valid-control",
            &DetectorRef::Mutation { id: "unregistered-test-mutation".into() },
            &binding,
            &subject,
            &closing_release,
            RecordedStatus::Pass,
        );
        assert_eq!(status, Status::Fail);

        let (status, _) = evaluate_recorded(
            &root,
            &required,
            &source,
            "unsafe-case",
            "wrong-control",
            &DetectorRef::Mutation { id: "unregistered-test-mutation".into() },
            &binding,
            &subject,
            &closing_release,
            RecordedStatus::Pass,
        );
        assert_eq!(status, Status::Fail);

        let (status, _) = evaluate_recorded(
            &root,
            &required,
            &source,
            "unsafe-case",
            "valid-control",
            &DetectorRef::Mutation { id: "unregistered-test-mutation".into() },
            &binding,
            &subject,
            &closing_release,
            RecordedStatus::Pass,
        );
        assert_eq!(status, Status::Unsupported);
    }

    #[test]
    fn evidence_schema_rejects_unbound_recorded_statuses_and_unknown_fields() {
        let missing_pair = r#"{"schema":"a2-matrix-evidence/3","closing_release":{"state":"not-nominated","reason":"none"},"rows":[{"id":"A01","evidence":{"state":"recorded","case":"case-1","status":"pass"}}]}"#;
        assert!(serde_json::from_str::<MatrixEvidenceFile>(missing_pair).is_err());

        let extra_field = r#"{"schema":"a2-matrix-evidence/3","closing_release":{"state":"not-nominated","reason":"none"},"rows":[{"id":"A01","evidence":{"state":"not-run","reason":"no run","observations":[],"comment":"ignored?"}}]}"#;
        assert!(serde_json::from_str::<MatrixEvidenceFile>(extra_field).is_err());
    }

    #[test]
    fn a_nominated_closing_release_requires_a_complete_inspected_artifact() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("repository root");
        let scratch_path = repo.join(".work/tmp").join(format!(
            "matrix-release-binding-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&scratch_path).expect("matrix scratch directory");
        let scratch = ScratchDir(scratch_path);

        let manifest = test_release_manifest_with_world_digest(b"x");
        let bytes = a2_release::canonical_json(&manifest).expect("canonical release manifest");
        let artifact = scratch.0.join(".work/evidence/subject");
        fs::create_dir_all(&artifact).expect("evidence directory");
        let manifest_path = artifact.join("release.json");
        fs::write(&manifest_path, &bytes).expect("retained release manifest");
        let manifest_digest = blake3::hash(&bytes).to_hex().to_string();
        let nomination = ClosingRelease::Nominated {
            release_id: manifest.release_id.hex(),
            artifact: ReleaseArtifactBinding {
                store: EvidenceStore::WorkspaceEvidence,
                path: "subject".into(),
                manifest_blake3: manifest_digest.clone(),
            },
        };

        let missing_payload = load_closing_release(&scratch.0, &nomination)
            .expect_err("a manifest without its payload roster is not a release");
        assert!(missing_payload.contains("missing payload"), "{missing_payload}");

        for role in a2_release::PayloadRole::ALL {
            let payload = if role == a2_release::PayloadRole::World { b"y".as_slice() } else { b"".as_slice() };
            fs::write(artifact.join(role.filename()), payload).expect("release payload");
        }
        assert!(load_closing_release(&scratch.0, &nomination)
            .expect_err("wrong payload digest is not a release")
            .contains("content.pack digest"));

    }

    #[test]
    fn inventory_rejects_duplicate_and_missing_evidence_rows() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("repository root");
        let required: RequiredFile = read_json(&root.join("verification/corpus/required.json")).unwrap();
        let source: MatrixFile = read_json(&root.join("verification/corpus/matrix.json")).unwrap();
        let mut evidence: MatrixEvidenceFile = read_json(&root.join("verification/corpus/matrix-evidence.json")).unwrap();
        evidence.rows[1].id = "A01".into();
        assert!(validate_inventory(&required, &source, &evidence).is_err());

        let mut evidence: MatrixEvidenceFile = read_json(&root.join("verification/corpus/matrix-evidence.json")).unwrap();
        evidence.rows.pop();
        assert!(validate_inventory(&required, &source, &evidence).is_err());
    }
}
