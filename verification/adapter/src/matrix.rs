//! R8 matrix evidence is deliberately stricter than the legacy row inventory. A matrix
//! result is a claim about a case/control pair, not a status copied from a case runner.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

use crate::status::Status;

const MATRIX_SCHEMA: &str = "a2-matrix-evidence/1";
const PAIR_REPORT_SCHEMA: &str = "a2-matrix-pair/1";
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
    rows: Vec<MatrixEvidenceRow>,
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
        report: ReportBinding,
        subject: ReportSubject,
        release_scope: ReleaseScope,
        status: RecordedStatus,
    },
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ObservedCase {
    case: String,
    status: ReportStatus,
    report: ReportBinding,
    release_scope: ReleaseScope,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReportBinding {
    store: ReportStore,
    path: String,
    blake3: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReportSubject {
    release: String,
    baseline_server_digest: String,
    mutated_server_digest: String,
    driver_digest: String,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum ReportStore {
    WorkspaceEvidence,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
enum ReleaseScope {
    Development,
    Closing,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
enum DetectorRef {
    Mutation { id: String },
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
    release: String,
    contrast_field: String,
    baseline_server_digest: String,
    mutated_server_digest: String,
    driver_digest: String,
    mutation_id: String,
    detector: String,
    patch_digest: String,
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
#[derive(Debug, PartialEq, Eq)]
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

    let source_rows: BTreeMap<&str, &MatrixSourceRow> =
        source.rows.iter().map(|row| (row.id.as_str(), row)).collect();
    let mut output = Vec::with_capacity(MATRIX_COUNT);
    for evidence_row in &evidence.rows {
        let row = source_rows[evidence_row.id.as_str()];
        let (status, details) = evaluate_row(root, &required, row, &evidence_row.evidence);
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
            MatrixEvidence::Recorded { case, control, report, subject, .. } => {
                if !valid_identifier(case) || !valid_identifier(control) || case == control {
                    return Err(format!("{} has an invalid recorded case/control pair", row.id));
                }
                if !valid_digest(&report.blake3) {
                    return Err(format!("{} has an invalid report digest", row.id));
                }
                if !Path::new(&subject.release).is_absolute()
                    || !valid_digest(&subject.baseline_server_digest)
                    || !valid_digest(&subject.mutated_server_digest)
                    || !valid_digest(&subject.driver_digest)
                    || subject.baseline_server_digest == subject.mutated_server_digest
                {
                    return Err(format!("{} has an invalid report subject", row.id));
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
                    Ok(report) if !release_scope_matches(&observation.release_scope, &report.header.release) => {
                        return (
                            Status::Fail,
                            vec![format!("{} release-scope label disagrees with the sealed release path", observation.case)],
                        )
                    }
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
                details.push("a concrete control and registered detector are still missing".into());
            } else if source.cases.is_empty() {
                details.push("a concrete case, minimally different control, and detector are still missing".into());
            } else {
                details.push("no immutable paired report and registered detector are bound".into());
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
        MatrixEvidence::Recorded { case, control, detector, report, subject, release_scope, status } => {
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
                    release_scope,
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
    binding: &ReportBinding,
    subject: &ReportSubject,
    release_scope: &ReleaseScope,
    recorded_status: RecordedStatus,
) -> (Status, Vec<String>) {
    if !source.cases.iter().any(|case| case == case_id)
        || source.control != control_id
        || case_id == control_id
    {
        return (Status::Fail, vec!["recorded case/control do not match the R8 row".into()]);
    }
    let detector_id = match detector {
        DetectorRef::Mutation { id } if required.mutations.contains(id) => id,
        DetectorRef::Mutation { id } => {
            return (Status::Fail, vec![format!("detector mutation {id} is not required")]);
        }
    };
    let registered = match mutation_detector(root, detector_id) {
        Ok(Some(registered)) => registered,
        Ok(None) => return (Status::Unsupported, vec![format!("mutation {detector_id} has no registered detector")]),
        Err(problem) => return (Status::Fail, vec![problem]),
    };
    let report = match load_bound_pair_report(root, binding) {
        Ok(report) => report,
        Err(problem) => return (Status::Unsupported, vec![problem]),
    };
    if !release_scope_matches(release_scope, &subject.release)
    {
        return (Status::Fail, vec!["release-scope label disagrees with the sealed release subject".into()]);
    }
    if !report_subject_matches(subject, &report.header) {
        return (Status::Fail, vec!["recorded subject does not match the sealed pair report".into()]);
    }
    if release_scope == &ReleaseScope::Development {
        return (
            Status::Unsupported,
            vec!["the sealed report uses a development release, not the closing subject".into()],
        );
    }
    if report.header.mutation_id != detector_id.as_str() {
        return (Status::Fail, vec!["sealed report names a different mutation subject".into()]);
    }
    if report.header.detector != registered.detector
        || report.header.patch_digest != registered.patch_digest
    {
        return (Status::Fail, vec!["sealed report detector or mutation patch does not match the registered mutation".into()]);
    }
    let (status, details) = evaluate_pair(&report, case_id, control_id, &registered.detector);
    if status == Status::Pass && recorded_status == RecordedStatus::Fail {
        (Status::Fail, vec!["record says fail but the sealed pair satisfied the mutation contrast".into()])
    } else {
        (status, details)
    }
}

fn evaluate_pair(
    report: &PairReport,
    case_id: &str,
    control_id: &str,
    expected_detector: &str,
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
    if case.baseline_expected != case.baseline_observed {
        return (Status::Fail, vec!["unsafe case does not match its expected unmutated baseline".into()]);
    }
    if control.baseline_expected != control.baseline_observed {
        return (Status::Fail, vec!["valid control does not match its expected unmutated baseline".into()]);
    }
    if case.mutated_observed == case.baseline_expected {
        return (Status::Fail, vec!["mutated unsafe case did not diverge from its expected result".into()]);
    }
    if case.fired_detector.as_deref() != Some(expected_detector) {
        return (Status::Fail, vec!["mutated unsafe case did not fire the registered detector".into()]);
    }
    if control.mutated_observed != control.baseline_expected {
        return (Status::Fail, vec!["mutated valid control diverged from its own expected result".into()]);
    }
    if control.fired_detector.is_some() {
        return (Status::Fail, vec!["mutated valid control fired a detector".into()]);
    }
    (
        Status::Pass,
        vec![format!("case/control contrast bound to {}", report.header.baseline_server_digest)],
    )
}

/// Requiring one changed input field makes the control a narrow test of the nominated boundary.
fn inputs_differ_only_at(case: &StrictValue, control: &StrictValue, contrast_field: &str) -> bool {
    let (StrictValue::Object(case), StrictValue::Object(control)) = (case, control) else {
        return false;
    };
    if !case.contains_key(contrast_field) || case.keys().ne(control.keys()) {
        return false;
    }
    let mut differences = case
        .iter()
        .filter(|(key, value)| control.get(*key) != Some(*value))
        .map(|(key, _)| key.as_str());
    matches!(differences.next(), Some(field) if field == contrast_field) && differences.next().is_none()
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

fn load_bound_observation_report(root: &Path, binding: &ReportBinding) -> Result<ParsedReport, String> {
    let bytes = read_bound_report(root, binding)?;
    parse_report(&bytes).map_err(|problem| format!("{}: {problem}", binding.path))
}

fn load_bound_pair_report(root: &Path, binding: &ReportBinding) -> Result<PairReport, String> {
    let bytes = read_bound_report(root, binding)?;
    parse_pair_report(&bytes).map_err(|problem| format!("{}: {problem}", binding.path))
}

fn read_bound_report(root: &Path, binding: &ReportBinding) -> Result<Vec<u8>, String> {
    if !valid_digest(&binding.blake3) {
        return Err("report binding has an invalid BLAKE3 digest".into());
    }
    let relative = Path::new(&binding.path);
    if relative.as_os_str().is_empty()
        || relative.components().any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err("report path must be relative and contain only normal path components".into());
    }
    let evidence_root = match binding.store {
        ReportStore::WorkspaceEvidence => workspace_evidence_root(root),
    }
    .ok_or_else(|| "workspace evidence directory is absent".to_string())?;
    let path = evidence_root.join(relative);
    reject_symlink_path(&evidence_root, relative)?;
    let bytes = fs::read(&path).map_err(|e| format!("cannot read bound report {}: {e}", path.display()))?;
    if !report_digest_matches(&bytes, &binding.blake3) {
        return Err(format!("report digest mismatch for {}", binding.path));
    }
    Ok(bytes)
}

fn report_digest_matches(bytes: &[u8], expected: &str) -> bool {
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
    Ok(PairReport { header, cases })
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
    let expected: BTreeSet<&str> = [
        "schema",
        "release",
        "contrast_field",
        "baseline_server_digest",
        "mutated_server_digest",
        "driver_digest",
        "mutation_id",
        "detector",
        "patch_digest",
        "mutation_build",
    ]
    .into();
    let actual: BTreeSet<&str> = fields.keys().map(String::as_str).collect();
    if actual != expected {
        return Err("pair header must contain exactly the declared subject and mutation fields".into());
    }
    let schema = take_string(&mut fields, "schema")?;
    let mutation_build = take_string(&mut fields, "mutation_build")?;
    if schema != PAIR_REPORT_SCHEMA {
        return Err(format!("pair report schema must be {PAIR_REPORT_SCHEMA}"));
    }
    if mutation_build != "success" {
        return Err("mutated executable did not build successfully".into());
    }
    let header = PairReportHeader {
        release: take_string(&mut fields, "release")?,
        contrast_field: take_string(&mut fields, "contrast_field")?,
        baseline_server_digest: take_string(&mut fields, "baseline_server_digest")?,
        mutated_server_digest: take_string(&mut fields, "mutated_server_digest")?,
        driver_digest: take_string(&mut fields, "driver_digest")?,
        mutation_id: take_string(&mut fields, "mutation_id")?,
        detector: take_string(&mut fields, "detector")?,
        patch_digest: take_string(&mut fields, "patch_digest")?,
    };
    if header.release.trim().is_empty()
        || !valid_identifier(&header.contrast_field)
        || header.mutation_id.trim().is_empty()
        || header.detector.trim().is_empty()
        || !valid_digest(&header.baseline_server_digest)
        || !valid_digest(&header.mutated_server_digest)
        || !valid_digest(&header.driver_digest)
        || !valid_digest(&header.patch_digest)
        || header.baseline_server_digest == header.mutated_server_digest
    {
        return Err("pair header has an invalid or unchanged subject".into());
    }
    Ok(header)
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

fn report_subject_matches(subject: &ReportSubject, report: &PairReportHeader) -> bool {
    subject.release == report.release
        && subject.baseline_server_digest == report.baseline_server_digest
        && subject.mutated_server_digest == report.mutated_server_digest
        && subject.driver_digest == report.driver_digest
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

fn release_is_development(value: &str) -> bool {
    Path::new(value)
        .components()
        .any(|component| matches!(component, Component::Normal(part) if part == ".work" || part == "tmp"))
}

fn release_scope_matches(scope: &ReleaseScope, release: &str) -> bool {
    if !Path::new(release).is_absolute() {
        return false;
    }
    match scope {
        ReleaseScope::Development => release_is_development(release),
        ReleaseScope::Closing => !release_is_development(release),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
                release: "/opt/releases/closing".into(),
                contrast_field: "target".into(),
                baseline_server_digest: "0".repeat(64),
                mutated_server_digest: "1".repeat(64),
                driver_digest: "2".repeat(64),
                mutation_id: "floor-to-truncation".into(),
                detector: "divergence:post".into(),
                patch_digest: "3".repeat(64),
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
    fn mutation_pair_requires_each_baseline_and_the_expected_case_control_contrast() {
        let report = pair_report();
        assert_eq!(evaluate_pair(&report, "unsafe-case", "valid-control", "divergence:post").0, Status::Pass);

        let mut both_trigger = pair_report();
        both_trigger.cases.get_mut("valid-control").unwrap().fired_detector = Some("divergence:post".into());
        assert_eq!(evaluate_pair(&both_trigger, "unsafe-case", "valid-control", "divergence:post").0, Status::Fail);

        let mut neither_triggers = pair_report();
        neither_triggers.cases.get_mut("unsafe-case").unwrap().fired_detector = None;
        assert_eq!(evaluate_pair(&neither_triggers, "unsafe-case", "valid-control", "divergence:post").0, Status::Fail);

        let mut wrong_baseline = pair_report();
        wrong_baseline.cases.get_mut("valid-control").unwrap().baseline_observed = expected_result("unmatched-control");
        assert_eq!(evaluate_pair(&wrong_baseline, "unsafe-case", "valid-control", "divergence:post").0, Status::Fail);

        let mut multiple_input_changes = pair_report();
        multiple_input_changes.cases.get_mut("valid-control").unwrap().input =
            input(&[("action", "guard"), ("target", "valid")]);
        assert_eq!(evaluate_pair(&multiple_input_changes, "unsafe-case", "valid-control", "divergence:post").0, Status::Fail);

        let mut missing_control = pair_report();
        missing_control.cases.remove("valid-control");
        assert_eq!(evaluate_pair(&missing_control, "unsafe-case", "valid-control", "divergence:post").0, Status::Unsupported);
    }

    #[test]
    fn pair_report_requires_complete_unique_results_and_a_successful_mutant_build() {
        let good = br#"[
          {"schema":"a2-matrix-pair/1","release":"/opt/releases/closing","contrast_field":"target","baseline_server_digest":"0000000000000000000000000000000000000000000000000000000000000000","mutated_server_digest":"1111111111111111111111111111111111111111111111111111111111111111","driver_digest":"2222222222222222222222222222222222222222222222222222222222222222","mutation_id":"floor-to-truncation","detector":"divergence:post","patch_digest":"3333333333333333333333333333333333333333333333333333333333333333","mutation_build":"success"},
          {"case":"unsafe-case","role":"unsafe-case","input":{"action":"strike","target":"invalid"},"baseline_expected":{"post":"ok"},"baseline_observed":{"post":"ok"},"mutated_observed":{"post":"wrong"},"fired_detector":"divergence:post"},
          {"case":"valid-control","role":"valid-control","input":{"action":"strike","target":"valid"},"baseline_expected":{"post":"control"},"baseline_observed":{"post":"control"},"mutated_observed":{"post":"control"},"fired_detector":null}
        ]"#;
        assert!(parse_pair_report(good).is_ok());
        assert!(parse_pair_report(&good[..good.len() - 2]).is_err());
        let nested_duplicate = br#"[{"schema":"a2-matrix-pair/1","release":"/opt/releases/closing","contrast_field":"target","baseline_server_digest":"0000000000000000000000000000000000000000000000000000000000000000","mutated_server_digest":"1111111111111111111111111111111111111111111111111111111111111111","driver_digest":"2222222222222222222222222222222222222222222222222222222222222222","mutation_id":"floor-to-truncation","detector":"divergence:post","patch_digest":"3333333333333333333333333333333333333333333333333333333333333333","mutation_build":"success"},{"case":"unsafe-case","role":"unsafe-case","input":{"target":"invalid"},"baseline_expected":{"post":"ok","post":"other"},"baseline_observed":{"post":"ok"},"mutated_observed":{"post":"wrong"},"fired_detector":"divergence:post"},{"case":"valid-control","role":"valid-control","input":{"target":"valid"},"baseline_expected":"ok","baseline_observed":"ok","mutated_observed":"ok","fired_detector":null}]"#;
        assert!(parse_pair_report(nested_duplicate).is_err());
        let missing_control_result = br#"[{"schema":"a2-matrix-pair/1","release":"/opt/releases/closing","contrast_field":"target","baseline_server_digest":"0000000000000000000000000000000000000000000000000000000000000000","mutated_server_digest":"1111111111111111111111111111111111111111111111111111111111111111","driver_digest":"2222222222222222222222222222222222222222222222222222222222222222","mutation_id":"floor-to-truncation","detector":"divergence:post","patch_digest":"3333333333333333333333333333333333333333333333333333333333333333","mutation_build":"success"},{"case":"unsafe-case","role":"unsafe-case","input":{"target":"invalid"},"baseline_expected":"ok","baseline_observed":"ok","mutated_observed":"wrong","fired_detector":"divergence:post"},{"case":"valid-control","role":"valid-control","input":{"target":"valid"},"baseline_expected":"ok","baseline_observed":"ok","mutated_observed":"ok"}]"#;
        assert!(parse_pair_report(missing_control_result).is_err());
        let compile_error = std::str::from_utf8(good).unwrap().replace("\"success\"", "\"compile-error\"");
        assert!(parse_pair_report(compile_error.as_bytes()).is_err());
        let same_subject = std::str::from_utf8(good).unwrap().replace(&"1".repeat(64), &"0".repeat(64));
        assert!(parse_pair_report(same_subject.as_bytes()).is_err());
        let duplicate_member = std::str::from_utf8(good).unwrap().replace("\"case\":\"valid-control\"", "\"case\":\"unsafe-case\"");
        assert!(parse_pair_report(duplicate_member.as_bytes()).is_err());
    }

    #[test]
    fn recorded_subject_must_match_the_immutable_pair_report_subject() {
        let report = pair_report();
        let subject = ReportSubject {
            release: report.header.release.clone(),
            baseline_server_digest: report.header.baseline_server_digest.clone(),
            mutated_server_digest: report.header.mutated_server_digest.clone(),
            driver_digest: report.header.driver_digest.clone(),
        };
        assert!(report_subject_matches(&subject, &report.header));
        assert!(release_scope_matches(&ReleaseScope::Closing, &subject.release));
        assert!(!release_scope_matches(&ReleaseScope::Closing, "/workspace/.work/tmp/dev-release"));
        let wrong_subject = ReportSubject {
            driver_digest: "4".repeat(64),
            ..subject
        };
        assert!(!report_subject_matches(&wrong_subject, &report.header));
        assert!(!release_scope_matches(&ReleaseScope::Closing, "relative-release"));
    }

    #[test]
    fn a_report_is_accepted_only_at_its_committed_digest() {
        let bytes = br#"[{"sealed":"report"}]"#;
        let digest = blake3::hash(bytes).to_hex().to_string();
        assert!(report_digest_matches(bytes, &digest));
        assert!(!report_digest_matches(bytes, &"0".repeat(64)));
        assert!(!report_digest_matches(bytes, "not-a-digest"));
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
            release: "/opt/releases/closing".into(),
            baseline_server_digest: "0".repeat(64),
            mutated_server_digest: "1".repeat(64),
            driver_digest: "2".repeat(64),
        };
        let binding = ReportBinding {
            store: ReportStore::WorkspaceEvidence,
            path: "missing-pair.json".into(),
            blake3: "3".repeat(64),
        };
        let (status, _) = evaluate_recorded(
            &root,
            &required,
            &source,
            "unlisted-case",
            "valid-control",
            &DetectorRef::Mutation { id: "unregistered-test-mutation".into() },
            &binding,
            &subject,
            &ReleaseScope::Closing,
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
            &ReleaseScope::Closing,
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
            &ReleaseScope::Closing,
            RecordedStatus::Pass,
        );
        assert_eq!(status, Status::Unsupported);
    }

    #[test]
    fn evidence_schema_rejects_unbound_recorded_statuses_and_unknown_fields() {
        let missing_pair = r#"{"schema":"a2-matrix-evidence/1","rows":[{"id":"A01","evidence":{"state":"recorded","case":"case-1","status":"pass"}}]}"#;
        assert!(serde_json::from_str::<MatrixEvidenceFile>(missing_pair).is_err());

        let extra_field = r#"{"schema":"a2-matrix-evidence/1","rows":[{"id":"A01","evidence":{"state":"not-run","reason":"no run","observations":[],"comment":"ignored?"}}]}"#;
        assert!(serde_json::from_str::<MatrixEvidenceFile>(extra_field).is_err());
    }

    #[test]
    fn development_release_paths_cannot_close_a_matrix_row() {
        assert!(release_is_development("/workspace/.work/tmp/resumed-release"));
        assert!(!release_is_development("/opt/releases/closing"));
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
