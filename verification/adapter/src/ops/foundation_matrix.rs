//! Adapter-linked observations for the public foundation boundary pairs.
//!
//! The caller supplies both executables and the input file explicitly. This runner does
//! not nominate a release or turn its observations into R8 evidence.

use std::collections::BTreeMap;
use std::fmt;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Output, Stdio};

use serde::Deserialize;

use a2_release::{Digest, EngineDescriptor};

use crate::wire::{self, Json, Reply as V1Reply, ResultClass};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AdapterIdentity {
    pub executable_blake3: Digest,
    pub engine: EngineDescriptor,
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
    Io { path: PathBuf, source: io::Error },
    NotRegularFile { path: PathBuf },
    ChangedDuringRun { resource: &'static str, path: PathBuf },
    Child { executable: PathBuf, status: String, stderr: String },
    InvalidIdentity(String),
    IdentityDigestMismatch { reported: Digest, actual: Digest },
    InvalidInput { line: usize, reason: String },
    InvalidPair(String),
    PairShapeChanged { row: String, pair: String, path: String },
    ResponseCount { side: &'static str, expected: usize, actual: usize },
    InvalidResponse { side: &'static str, line: usize, reason: String },
    InputDelivery(io::Error),
    WorkerPanicked(&'static str),
}

impl fmt::Display for FoundationMatrixError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::NotRegularFile { path } => write!(f, "{} is not a regular file", path.display()),
            Self::ChangedDuringRun { resource, path } => {
                write!(f, "{resource} changed during the matrix run: {}", path.display())
            }
            Self::Child { executable, status, stderr } => {
                write!(f, "{} exited with {status}: {stderr}", executable.display())
            }
            Self::InvalidIdentity(reason) => write!(f, "adapter identity is invalid: {reason}"),
            Self::IdentityDigestMismatch { reported, actual } => write!(
                f,
                "adapter reported executable digest {reported}, but the selected file hashes to {actual}"
            ),
            Self::InvalidInput { line, reason } => write!(f, "input line {line}: {reason}"),
            Self::InvalidPair(reason) => write!(f, "invalid foundation case/control pair: {reason}"),
            Self::PairShapeChanged { row, pair, path } => {
                write!(f, "{row}-{pair} changes a JSON container shape at {path}")
            }
            Self::ResponseCount { side, expected, actual } => {
                write!(f, "{side} returned {actual} responses for {expected} inputs")
            }
            Self::InvalidResponse { side, line, reason } => {
                write!(f, "{side} response {line}: {reason}")
            }
            Self::InputDelivery(source) => write!(f, "cannot deliver validated requests to adapter: {source}"),
            Self::WorkerPanicked(side) => write!(f, "{side} I/O worker panicked"),
        }
    }
}

impl std::error::Error for FoundationMatrixError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::InputDelivery(source) => Some(source),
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

/// A canonical regular file path and the digest of its captured bytes. Symlinks are
/// followed once during canonicalization; every later read and execution uses that path.
#[derive(Clone, Debug, PartialEq, Eq)]
struct FileSnapshot {
    path: PathBuf,
    digest: Digest,
}

impl FileSnapshot {
    fn capture(path: &Path) -> Result<(Self, Vec<u8>), FoundationMatrixError> {
        let canonical = path.canonicalize().map_err(|source| FoundationMatrixError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        let metadata = std::fs::metadata(&canonical).map_err(|source| FoundationMatrixError::Io {
            path: canonical.clone(),
            source,
        })?;
        if !metadata.is_file() {
            return Err(FoundationMatrixError::NotRegularFile { path: canonical });
        }
        let bytes = std::fs::read(&canonical).map_err(|source| FoundationMatrixError::Io {
            path: canonical.clone(),
            source,
        })?;
        let digest = Digest::of(&bytes);
        Ok((Self { path: canonical, digest }, bytes))
    }

    fn verify_unchanged(&self, resource: &'static str) -> Result<(), FoundationMatrixError> {
        let bytes = std::fs::read(&self.path).map_err(|source| FoundationMatrixError::Io {
            path: self.path.clone(),
            source,
        })?;
        let actual = Digest::of(&bytes);
        if actual != self.digest {
            return Err(FoundationMatrixError::ChangedDuringRun {
                resource,
                path: self.path.clone(),
            });
        }
        Ok(())
    }
}

/// Owns the adapter process until its status has been collected. A dropped, unreaped
/// child is terminated and reaped as best-effort cleanup.
struct ChildGuard {
    child: Child,
    reaped: bool,
}

impl ChildGuard {
    fn wait(&mut self) -> io::Result<ExitStatus> {
        match self.child.wait() {
            Ok(status) => {
                self.reaped = true;
                Ok(status)
            }
            Err(source) => {
                // Preserve the wait failure as primary; cleanup is attempted immediately.
                let _ = self.child.kill();
                self.reaped = self.child.wait().is_ok();
                Err(source)
            }
        }
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        if !self.reaped {
            // The caller is already unwinding or returning an earlier error.
            let _ = self.child.kill();
            self.reaped = self.child.wait().is_ok();
        }
    }
}

/// Runs the supplied request file against the explicitly selected adapter and oracle.
/// Pair members must have distinct IDs and differ at exactly one non-identity JSON leaf.
pub(crate) fn run(
    adapter: &Path,
    oracle: &Path,
    inputs: &Path,
) -> Result<FoundationMatrixRun, FoundationMatrixError> {
    let (adapter_file, _) = FileSnapshot::capture(adapter)?;
    let (oracle_file, _) = FileSnapshot::capture(oracle)?;
    let (input_file, input_bytes) = FileSnapshot::capture(inputs)?;
    let text = String::from_utf8(input_bytes.clone()).map_err(|error| FoundationMatrixError::InvalidInput {
        line: 1,
        reason: format!("input file is not UTF-8: {error}"),
    })?;
    if text.contains('\r') {
        return Err(FoundationMatrixError::InvalidInput {
            line: 1,
            reason: "input file must use LF record separators".into(),
        });
    }
    let cases = parse_inputs(&text)?;
    validate_pairs(&cases)?;

    let identity_output = Command::new(&adapter_file.path)
        .arg("identity")
        .output()
        .map_err(|source| FoundationMatrixError::Io { path: adapter_file.path.clone(), source })?;
    adapter_file.verify_unchanged("adapter executable")?;
    if !identity_output.status.success() {
        return Err(child_error(&adapter_file.path, identity_output));
    }
    let adapter_identity = parse_identity(&identity_output.stdout, adapter_file.digest)?;

    let production_output = call_adapter(&adapter_file.path, &input_bytes)?;
    adapter_file.verify_unchanged("adapter executable")?;
    input_file.verify_unchanged("input file")?;
    if !production_output.status.success() {
        return Err(child_error(&adapter_file.path, production_output));
    }
    let production_lines = output_lines(&production_output.stdout, "adapter")?;

    let oracle_lines: Vec<String> = cases.iter().map(|case| case.line.clone()).collect();
    let oracle_result = crate::oracle::exchange(&oracle_file.path, &oracle_lines);
    adapter_file.verify_unchanged("adapter executable")?;
    oracle_file.verify_unchanged("oracle executable")?;
    input_file.verify_unchanged("input file")?;
    let (oracle_output, oracle_status) = oracle_result.map_err(|message| {
        FoundationMatrixError::Child {
            executable: oracle_file.path.clone(),
            status: "could not complete".into(),
            stderr: message,
        }
    })?;
    if oracle_status != 0 {
        return Err(FoundationMatrixError::Child {
            executable: oracle_file.path.clone(),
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IdentityReport {
    schema: String,
    executable_blake3: Digest,
    engine: EngineDescriptor,
}

fn parse_identity(bytes: &[u8], actual_digest: Digest) -> Result<AdapterIdentity, FoundationMatrixError> {
    let report: IdentityReport = serde_json::from_slice(bytes)
        .map_err(|error| FoundationMatrixError::InvalidIdentity(error.to_string()))?;
    if report.schema != "a2-verification-identity/1" {
        return Err(FoundationMatrixError::InvalidIdentity("unknown identity schema".into()));
    }
    if report.executable_blake3 != actual_digest {
        return Err(FoundationMatrixError::IdentityDigestMismatch {
            reported: report.executable_blake3,
            actual: actual_digest,
        });
    }
    if !canonical_engine_descriptor(&report.engine) {
        return Err(FoundationMatrixError::InvalidIdentity(
            "engine descriptor is not the current canonical descriptor".into(),
        ));
    }
    Ok(AdapterIdentity { executable_blake3: actual_digest, engine: report.engine })
}

fn canonical_engine_descriptor(engine: &EngineDescriptor) -> bool {
    let expected = EngineDescriptor::current();
    engine.engine_contract_version > 0
        && !engine.semantics_source_id.hex().bytes().all(|byte| byte == b'0')
        && !engine.supported_time_contract.is_empty()
        && engine.required_causal_features.iter().all(|feature| !feature.is_empty())
        && engine.required_causal_features.windows(2).all(|pair| pair[0] < pair[1])
        && engine == &expected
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
        diff_leaves(&case.shape, &control.shape, "$", &mut differences).map_err(|path| {
            FoundationMatrixError::PairShapeChanged {
                row: row.to_owned(),
                pair: pair.to_owned(),
                path,
            }
        })?;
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

fn diff_leaves(left: &Json, right: &Json, path: &str, differences: &mut Vec<String>) -> Result<(), String> {
    match (left, right) {
        (Json::Obj(left), Json::Obj(right)) => {
            if left.len() != right.len() {
                return Err(path.to_owned());
            }
            for ((left_key, left_value), (right_key, right_value)) in left.iter().zip(right) {
                if left_key != right_key {
                    return Err(path.to_owned());
                }
                diff_leaves(left_value, right_value, &format!("{path}.{left_key}"), differences)?;
            }
        }
        (Json::Arr(left), Json::Arr(right)) => {
            if left.len() != right.len() {
                return Err(path.to_owned());
            }
            for (index, (left_value, right_value)) in left.iter().zip(right).enumerate() {
                diff_leaves(left_value, right_value, &format!("{path}[{index}]"), differences)?;
            }
        }
        (Json::Obj(_) | Json::Arr(_), _) | (_, Json::Obj(_) | Json::Arr(_)) => {
            return Err(path.to_owned());
        }
        _ if left != right => differences.push(path.to_owned()),
        _ => {}
    }
    Ok(())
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

fn call_adapter(executable: &Path, input: &[u8]) -> Result<Output, FoundationMatrixError> {
    let child = Command::new(executable)
        .arg("call")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|source| FoundationMatrixError::Io { path: executable.to_path_buf(), source })?;
    let mut child = ChildGuard { child, reaped: false };
    let stdin = child.child.stdin.take().expect("piped adapter stdin");
    let stdout = child.child.stdout.take().expect("piped adapter stdout");
    let stderr = child.child.stderr.take().expect("piped adapter stderr");
    let input = input.to_vec();
    let (status, write_result, stdout, stderr) = std::thread::scope(|scope| {
        let writer = scope.spawn(move || {
            let mut stdin = stdin;
            stdin.write_all(&input)
        });
        let stdout_reader = scope.spawn(move || {
            let mut stdout = stdout;
            let mut bytes = Vec::new();
            stdout.read_to_end(&mut bytes).map(|_| bytes)
        });
        let stderr_reader = scope.spawn(move || {
            let mut stderr = stderr;
            let mut bytes = Vec::new();
            stderr.read_to_end(&mut bytes).map(|_| bytes)
        });
        let status = child.wait();
        let write_result = writer.join();
        let stdout = stdout_reader.join();
        let stderr = stderr_reader.join();
        (status, write_result, stdout, stderr)
    });
    let status = status.map_err(|source| FoundationMatrixError::Io { path: executable.to_path_buf(), source })?;
    let write_result = write_result.map_err(|_| FoundationMatrixError::WorkerPanicked("adapter stdin"))?;
    let stdout = stdout
        .map_err(|_| FoundationMatrixError::WorkerPanicked("adapter stdout"))?
        .map_err(|source| FoundationMatrixError::Io { path: executable.to_path_buf(), source })?;
    let stderr = stderr
        .map_err(|_| FoundationMatrixError::WorkerPanicked("adapter stderr"))?
        .map_err(|source| FoundationMatrixError::Io { path: executable.to_path_buf(), source })?;
    if status.success() {
        write_result.map_err(FoundationMatrixError::InputDelivery)?;
    }
    let output = Output { status, stdout, stderr };
    Ok(output)
}

fn child_error(executable: &Path, output: Output) -> FoundationMatrixError {
    FoundationMatrixError::Child {
        executable: executable.to_path_buf(),
        status: output.status.to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn case(id: &str, role: CaseRole, shape: Json) -> InputCase {
        let (row, pair, parsed_role) = parse_case_id(id).expect("test case identity");
        assert_eq!(role, parsed_role);
        InputCase {
            row,
            pair,
            id: id.to_owned(),
            role,
            version: 1,
            profile: "reference-v1".to_owned(),
            shape,
            line: String::new(),
        }
    }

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
        diff_leaves(&left, &right, "$", &mut differences).unwrap();
        differences.retain(|path| path != "$.id");
        assert_eq!(differences, vec!["$.op.x".to_owned()]);
    }

    #[test]
    fn pair_validation_rejects_array_shape_changes() {
        let unsafe_case = case(
            "a01-shape-case",
            CaseRole::UnsafeCase,
            Json::Obj(vec![("args".into(), Json::Arr(vec![Json::Num("1".into())]))]),
        );
        let control = case(
            "a01-shape-control",
            CaseRole::ValidControl,
            Json::Obj(vec![("args".into(), Json::Arr(vec![Json::Num("1".into()), Json::Num("2".into())]))]),
        );
        assert!(validate_pairs(&[unsafe_case, control]).is_err());
    }

    #[test]
    fn pair_validation_rejects_container_to_scalar_changes() {
        let unsafe_case = case(
            "a01-shape-case",
            CaseRole::UnsafeCase,
            Json::Obj(vec![("args".into(), Json::Obj(vec![("value".into(), Json::Num("1".into()))]))]),
        );
        let control = case(
            "a01-shape-control",
            CaseRole::ValidControl,
            Json::Obj(vec![("args".into(), Json::Num("1".into()))]),
        );
        assert!(validate_pairs(&[unsafe_case, control]).is_err());
    }

    #[test]
    fn pair_validation_allows_one_scalar_operation_contrast() {
        let unsafe_case = case(
            "a01-helper-case",
            CaseRole::UnsafeCase,
            Json::Obj(vec![("op".into(), Json::Str("mul-div".into()))]),
        );
        let control = case(
            "a01-helper-control",
            CaseRole::ValidControl,
            Json::Obj(vec![("op".into(), Json::Str("mul-div-wide".into()))]),
        );
        assert!(validate_pairs(&[unsafe_case, control]).is_ok());
    }

    #[test]
    fn identity_rejects_empty_digest_fields_and_unknown_fields() {
        let actual_digest = Digest::of(b"selected adapter bytes");
        let mut empty_engine = serde_json::to_value(EngineDescriptor::current()).unwrap();
        empty_engine["semantics_source_id"] = serde_json::Value::String(String::new());
        let empty_semantics = serde_json::to_vec(&serde_json::json!({
            "schema": "a2-verification-identity/1",
            "executable_blake3": actual_digest,
            "engine": empty_engine
        })).unwrap();
        assert!(matches!(
            parse_identity(&empty_semantics, actual_digest),
            Err(FoundationMatrixError::InvalidIdentity(_))
        ));

        let mut empty_contract = EngineDescriptor::current();
        empty_contract.supported_time_contract.clear();
        let incomplete = identity_bytes(actual_digest, empty_contract);
        assert!(matches!(
            parse_identity(&incomplete, actual_digest),
            Err(FoundationMatrixError::InvalidIdentity(_))
        ));

        let empty_executable_digest = serde_json::to_vec(&serde_json::json!({
            "schema": "a2-verification-identity/1",
            "executable_blake3": "",
            "engine": EngineDescriptor::current()
        })).unwrap();
        assert!(matches!(
            parse_identity(&empty_executable_digest, actual_digest),
            Err(FoundationMatrixError::InvalidIdentity(_))
        ));

        let mut unknown_field = serde_json::to_value(EngineDescriptor::current()).unwrap();
        unknown_field.as_object_mut().unwrap().insert("extra".into(), serde_json::Value::Bool(true));
        let unknown = serde_json::json!({
            "schema": "a2-verification-identity/1",
            "executable_blake3": actual_digest,
            "engine": unknown_field,
            "extra": true
        });
        let bytes = serde_json::to_vec(&unknown).unwrap();
        assert!(parse_identity(&bytes, actual_digest).is_err());
    }

    #[test]
    fn identity_digest_must_match_selected_executable_bytes() {
        let actual_digest = Digest::of(b"selected adapter bytes");
        let reported_digest = Digest::from([0u8; 32]);
        let bytes = identity_bytes(reported_digest, EngineDescriptor::current());
        assert!(matches!(
            parse_identity(&bytes, actual_digest),
            Err(FoundationMatrixError::IdentityDigestMismatch { .. })
        ));
    }

    #[test]
    fn identity_accepts_only_current_canonical_engine_descriptor() {
        let digest = Digest::of(b"selected adapter bytes");
        let bytes = identity_bytes(digest, EngineDescriptor::current());
        let identity = parse_identity(&bytes, digest).unwrap();
        assert_eq!(identity.executable_blake3, digest);
        assert_eq!(identity.engine, EngineDescriptor::current());
    }

    #[test]
    fn file_snapshot_detects_changed_bytes() {
        let scratch = ScratchFile::new(b"before");
        let (snapshot, _) = FileSnapshot::capture(&scratch.path).unwrap();
        std::fs::write(&scratch.path, b"after").unwrap();
        assert!(matches!(
            snapshot.verify_unchanged("test input"),
            Err(FoundationMatrixError::ChangedDuringRun { resource: "test input", .. })
        ));
    }

    fn identity_bytes(digest: Digest, engine: EngineDescriptor) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({
            "schema": "a2-verification-identity/1",
            "executable_blake3": digest,
            "engine": engine
        })).unwrap()
    }

    struct ScratchFile {
        path: PathBuf,
    }

    impl ScratchFile {
        fn new(bytes: &[u8]) -> Self {
            use std::sync::atomic::{AtomicU64, Ordering};

            static NEXT: AtomicU64 = AtomicU64::new(0);
            let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(".work/tmp");
            std::fs::create_dir_all(&root).unwrap();
            let (path, mut file) = loop {
                let id = NEXT.fetch_add(1, Ordering::Relaxed);
                let path = root.join(format!("foundation-matrix-test-{}-{id}", std::process::id()));
                match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
                    Ok(file) => break (path, file),
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(error) => panic!("cannot create scratch file: {error}"),
                }
            };
            file.write_all(bytes).unwrap();
            Self { path }
        }

    }

    impl Drop for ScratchFile {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.path);
        }
    }

}
