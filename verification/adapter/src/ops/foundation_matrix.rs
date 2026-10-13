//! Adapter-linked observations for the public foundation boundary pairs.
//!
//! The caller supplies both executables and the input file explicitly. This runner does
//! not nominate a release or turn its observations into R8 evidence.

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;
use std::process::Command;

use crate::wire::{self, Json, Reply as V1Reply, ResultClass};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AdapterIdentity {
    pub executable_blake3: String,
    pub engine: serde_json::Value,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CaseRole {
    UnsafeCase,
    ValidControl,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Detector {
    IdMismatch,
    ProfileMismatch,
    ResultMismatch,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FoundationCaseResult {
    pub row: String,
    pub pair: String,
    pub id: String,
    pub role: CaseRole,
    pub production: ResultClass,
    pub oracle: ResultClass,
    pub detector: Option<Detector>,
    pub production_reply: String,
    pub oracle_reply: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct UnsupportedRow {
    pub row: &'static str,
    pub reason: &'static str,
    pub observed_case_ids: &'static [&'static str],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FoundationMatrixRun {
    pub adapter_identity: AdapterIdentity,
    pub cases: Vec<FoundationCaseResult>,
    pub unsupported: &'static [UnsupportedRow],
}

/// These stateful internals and typed collection invariants cannot be driven by the
/// public foundation wire operations in this runner.
pub(crate) const UNSUPPORTED_ROWS: &[UnsupportedRow] = &[
    UnsupportedRow {
        row: "A04",
        reason: "scheduler sequence and wake-generation counters are private; no public wire operation can seed them near overflow",
        observed_case_ids: &[],
    },
    UnsupportedRow {
        row: "A05",
        reason: "the public generic FixedVec capacity primitive is observed, but typed actor, wound, item, and event collection invariants are not exposed by a public operation",
        observed_case_ids: &["a05-capacity-case", "a05-capacity-control"],
    },
];

#[derive(Debug)]
pub(crate) enum FoundationMatrixError {
    Io { path: String, source: std::io::Error },
    Child { executable: String, status: String, stderr: String },
    InvalidIdentity(String),
    InvalidInput { line: usize, reason: String },
    InvalidPair(String),
    ResponseCount { side: &'static str, expected: usize, actual: usize },
    InvalidResponse { side: &'static str, line: usize, reason: String },
}

impl fmt::Display for FoundationMatrixError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "{}: {source}", path),
            Self::Child { executable, status, stderr } => {
                write!(f, "{} exited with {status}: {stderr}", executable)
            }
            Self::InvalidIdentity(reason) => write!(f, "adapter identity is invalid: {reason}"),
            Self::InvalidInput { line, reason } => write!(f, "input line {line}: {reason}"),
            Self::InvalidPair(reason) => write!(f, "invalid foundation case/control pair: {reason}"),
            Self::ResponseCount { side, expected, actual } => {
                write!(f, "{side} returned {actual} responses for {expected} inputs")
            }
            Self::InvalidResponse { side, line, reason } => {
                write!(f, "{side} response {line}: {reason}")
            }
        }
    }
}

impl std::error::Error for FoundationMatrixError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
struct InputCase {
    row: String,
    pair: String,
    id: String,
    role: CaseRole,
    version: u32,
    profile: String,
    shape: Json,
    line: String,
}

/// Runs the supplied request file against the explicitly selected adapter and oracle.
/// Pair members must have distinct IDs and differ at exactly one non-identity JSON leaf.
pub(crate) fn run(
    adapter: &Path,
    oracle: &Path,
    inputs: &Path,
) -> Result<FoundationMatrixRun, FoundationMatrixError> {
    let identity_output = Command::new(adapter)
        .arg("identity")
        .output()
        .map_err(|source| FoundationMatrixError::Io { path: adapter.display().to_string(), source })?;
    if !identity_output.status.success() {
        return Err(child_error(adapter, identity_output));
    }
    let identity: serde_json::Value = serde_json::from_slice(&identity_output.stdout)
        .map_err(|error| FoundationMatrixError::InvalidIdentity(error.to_string()))?;
    let adapter_identity = parse_identity(identity)?;

    let text = std::fs::read_to_string(inputs).map_err(|source| FoundationMatrixError::Io {
        path: inputs.display().to_string(),
        source,
    })?;
    let cases = parse_inputs(&text)?;
    validate_pairs(&cases)?;

    let production_output = Command::new(adapter)
        .args(["call", "--file"])
        .arg(inputs)
        .output()
        .map_err(|source| FoundationMatrixError::Io { path: adapter.display().to_string(), source })?;
    if !production_output.status.success() {
        return Err(child_error(adapter, production_output));
    }
    let production_lines = output_lines(&production_output.stdout, "adapter")?;

    let oracle_lines: Vec<String> = cases.iter().map(|case| case.line.clone()).collect();
    let (oracle_output, oracle_status) = crate::oracle::exchange(oracle, &oracle_lines).map_err(|message| {
        FoundationMatrixError::Child {
            executable: oracle.display().to_string(),
            status: "could not complete".into(),
            stderr: message,
        }
    })?;
    if oracle_status != 0 {
        return Err(FoundationMatrixError::Child {
            executable: oracle.display().to_string(),
            status: oracle_status.to_string(),
            stderr: "oracle exited unsuccessfully".into(),
        });
    }
    if production_lines.len() != cases.len() {
        return Err(FoundationMatrixError::ResponseCount {
            side: "adapter",
            expected: cases.len(),
            actual: production_lines.len(),
        });
    }
    if oracle_output.len() != cases.len() {
        return Err(FoundationMatrixError::ResponseCount {
            side: "oracle",
            expected: cases.len(),
            actual: oracle_output.len(),
        });
    }

    let mut results = Vec::with_capacity(cases.len());
    for (index, case) in cases.iter().enumerate() {
        let production = parse_outcome(case, &production_lines[index], "adapter", index + 1)?;
        let oracle = parse_outcome(case, &oracle_output[index], "oracle", index + 1)?;
        let detector = compare_outcomes(case, &production, &oracle);
        results.push(FoundationCaseResult {
            row: case.row.clone(),
            pair: case.pair.clone(),
            id: case.id.clone(),
            role: case.role,
            production: production.outcome,
            oracle: oracle.outcome,
            detector,
            production_reply: production.raw,
            oracle_reply: oracle.raw,
        });
    }
    Ok(FoundationMatrixRun { adapter_identity, cases: results, unsupported: UNSUPPORTED_ROWS })
}

struct ParsedOutcome {
    id: String,
    profile: String,
    outcome: ResultClass,
    full_record: Option<String>,
    raw: String,
}

fn parse_identity(value: serde_json::Value) -> Result<AdapterIdentity, FoundationMatrixError> {
    let schema = value.get("schema").and_then(serde_json::Value::as_str);
    let digest = value.get("executable_blake3").and_then(serde_json::Value::as_str);
    let engine = value.get("engine").cloned();
    if schema != Some("a2-verification-identity/1")
        || !digest.is_some_and(is_digest)
        || engine.as_ref().and_then(|e| e.get("semantics_source_id")).and_then(serde_json::Value::as_str).is_none()
    {
        return Err(FoundationMatrixError::InvalidIdentity(
            "schema, executable digest, or engine semantics identity is missing".into(),
        ));
    }
    Ok(AdapterIdentity { executable_blake3: digest.unwrap().to_owned(), engine: engine.unwrap() })
}

fn is_digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn parse_inputs(text: &str) -> Result<Vec<InputCase>, FoundationMatrixError> {
    let mut cases = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line_no = index + 1;
        if line.is_empty() {
            return Err(FoundationMatrixError::InvalidInput { line: line_no, reason: "blank records are not permitted".into() });
        }
        let announced_v2 = wire::announces_v2(line);
        let shape = wire::parse_record_with(
            line,
            if announced_v2 { wire::V2_LIMITS } else { wire::V1_LIMITS },
        ).map_err(|error| FoundationMatrixError::InvalidInput {
            line: line_no,
            reason: format!("invalid JSON record: {error}"),
        })?;
        let (version, id, profile, canonical) = if announced_v2 {
            let request = crate::wire2::parse_request(line, |domain| crate::ops::find_domain(domain).is_some())
                .map_err(|error| FoundationMatrixError::InvalidInput {
                    line: line_no,
                    reason: format!("invalid v2 request: {error}"),
                })?;
            (2, request.id.clone(), request.profile.id().to_owned(), crate::wire2::encode_request(&request))
        } else {
            let request = wire::parse_request(line).map_err(|error| FoundationMatrixError::InvalidInput {
                line: line_no,
                reason: format!("invalid v1 request: {error}"),
            })?;
            (1, request.id.clone(), request.profile.id().to_owned(), wire::encode_request(&request))
        };
        if canonical != line {
            return Err(FoundationMatrixError::InvalidInput { line: line_no, reason: "request is not canonical".into() });
        }
        let (row, pair, role) = parse_case_id(&id).ok_or_else(|| FoundationMatrixError::InvalidInput {
            line: line_no,
            reason: format!("case identity {id:?} must end in -case or -control"),
        })?;
        cases.push(InputCase { row, pair, id, role, version, profile, shape, line: line.to_owned() });
    }
    if cases.is_empty() {
        return Err(FoundationMatrixError::InvalidInput { line: 1, reason: "input file has no records".into() });
    }
    Ok(cases)
}

fn parse_case_id(id: &str) -> Option<(String, String, CaseRole)> {
    let (prefix, suffix) = id.rsplit_once('-')?;
    let role = match suffix {
        "case" => CaseRole::UnsafeCase,
        "control" => CaseRole::ValidControl,
        _ => return None,
    };
    let (row_token, _) = prefix.split_once('-')?;
    if row_token.len() != 3 || !row_token.starts_with('a') || !row_token[1..].bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let row = row_token.to_ascii_uppercase();
    let pair = prefix[row_token.len() + 1..].to_owned();
    if pair.is_empty() {
        return None;
    }
    Some((row, pair, role))
}

fn validate_pairs(cases: &[InputCase]) -> Result<(), FoundationMatrixError> {
    let mut groups: BTreeMap<(&str, &str), [Option<&InputCase>; 2]> = BTreeMap::new();
    let mut ids = std::collections::BTreeSet::new();
    for case in cases {
        if !ids.insert(case.id.as_str()) {
            return Err(FoundationMatrixError::InvalidPair(format!("duplicate case identity {}", case.id)));
        }
        let group = groups.entry((&case.row, &case.pair)).or_insert([None, None]);
        let slot = match case.role { CaseRole::UnsafeCase => 0, CaseRole::ValidControl => 1 };
        if group[slot].replace(case).is_some() {
            return Err(FoundationMatrixError::InvalidPair(format!("{} repeats a pair role", case.id)));
        }
    }
    for ((row, pair), members) in groups {
        let [Some(case), Some(control)] = members else {
            return Err(FoundationMatrixError::InvalidPair(format!("{row}-{pair} needs one case and one control")));
        };
        if case.version != control.version {
            return Err(FoundationMatrixError::InvalidPair(format!("{row}-{pair} mixes wire versions")));
        }
        let mut differences = Vec::new();
        diff_leaves(&case.shape, &control.shape, "$", &mut differences);
        differences.retain(|path| path.as_str() != "$.id");
        if differences.len() != 1 {
            return Err(FoundationMatrixError::InvalidPair(format!(
                "{row}-{pair} must differ at one non-identity JSON leaf, found {}",
                differences.len()
            )));
        }
    }
    Ok(())
}

fn diff_leaves(left: &Json, right: &Json, path: &str, differences: &mut Vec<String>) {
    match (left, right) {
        (Json::Obj(left), Json::Obj(right)) if left.len() == right.len() => {
            for ((left_key, left_value), (right_key, right_value)) in left.iter().zip(right) {
                if left_key != right_key {
                    differences.push(path.to_owned());
                    return;
                }
                diff_leaves(left_value, right_value, &format!("{path}.{left_key}"), differences);
            }
        }
        (Json::Arr(left), Json::Arr(right)) if left.len() == right.len() => {
            for (index, (left_value, right_value)) in left.iter().zip(right).enumerate() {
                diff_leaves(left_value, right_value, &format!("{path}[{index}]"), differences);
            }
        }
        _ if left != right => differences.push(path.to_owned()),
        _ => {}
    }
}

fn output_lines(bytes: &[u8], side: &'static str) -> Result<Vec<String>, FoundationMatrixError> {
    let text = std::str::from_utf8(bytes).map_err(|error| FoundationMatrixError::InvalidResponse {
        side,
        line: 1,
        reason: format!("output is not UTF-8: {error}"),
    })?;
    Ok(text.lines().map(str::to_owned).collect())
}

fn parse_outcome(
    request: &InputCase,
    line: &str,
    side: &'static str,
    response_line: usize,
) -> Result<ParsedOutcome, FoundationMatrixError> {
    if request.version == 1 {
        match wire::parse_reply(line).map_err(|error| FoundationMatrixError::InvalidResponse {
            side,
            line: response_line,
            reason: error.to_string(),
        })? {
            V1Reply::Result(response) => Ok(ParsedOutcome {
                id: response.id,
                profile: response.profile.id().to_owned(),
                outcome: response.outcome,
                full_record: None,
                raw: line.to_owned(),
            }),
            V1Reply::Error { code, .. } => Err(FoundationMatrixError::InvalidResponse {
                side,
                line: response_line,
                reason: format!("valid request returned protocol error {code}"),
            }),
        }
    } else {
        match crate::wire2::parse_reply(line).map_err(|error| FoundationMatrixError::InvalidResponse {
            side,
            line: response_line,
            reason: error.to_string(),
        })? {
            crate::wire2::Reply::Record(record) => Ok(ParsedOutcome {
                id: record.id.clone(),
                profile: record.profile.id().to_owned(),
                outcome: record.result.clone(),
                full_record: Some(crate::wire2::comparable(&record)),
                raw: line.to_owned(),
            }),
            crate::wire2::Reply::Error { code, .. } => Err(FoundationMatrixError::InvalidResponse {
                side,
                line: response_line,
                reason: format!("valid request returned protocol error {code}"),
            }),
        }
    }
}

fn compare_outcomes(case: &InputCase, production: &ParsedOutcome, oracle: &ParsedOutcome) -> Option<Detector> {
    if production.id != case.id || oracle.id != case.id {
        Some(Detector::IdMismatch)
    } else if production.profile != case.profile || oracle.profile != case.profile {
        Some(Detector::ProfileMismatch)
    } else if case.version == 2 && production.full_record != oracle.full_record {
        Some(Detector::ResultMismatch)
    } else if production.outcome != oracle.outcome {
        Some(Detector::ResultMismatch)
    } else {
        None
    }
}

fn child_error(executable: &Path, output: std::process::Output) -> FoundationMatrixError {
    FoundationMatrixError::Child {
        executable: executable.display().to_string(),
        status: output.status.to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_ids_name_row_pair_and_role() {
        assert_eq!(parse_case_id("a03-seed-control"), Some(("A03".into(), "seed".into(), CaseRole::ValidControl)));
        assert_eq!(parse_case_id("a04-scheduler-case"), Some(("A04".into(), "scheduler".into(), CaseRole::UnsafeCase)));
        assert_eq!(parse_case_id("not-a-matrix-id"), None);
    }

    #[test]
    fn leaf_diff_ignores_identity_but_preserves_nested_paths() {
        let left = Json::Obj(vec![
            ("id".into(), Json::Str("case".into())),
            ("op".into(), Json::Obj(vec![("x".into(), Json::Num("1".into()))])),
        ]);
        let right = Json::Obj(vec![
            ("id".into(), Json::Str("control".into())),
            ("op".into(), Json::Obj(vec![("x".into(), Json::Num("2".into()))])),
        ]);
        let mut differences = Vec::new();
        diff_leaves(&left, &right, "$", &mut differences);
        differences.retain(|path| path != "$.id");
        assert_eq!(differences, vec!["$.op.x".to_owned()]);
    }
}
