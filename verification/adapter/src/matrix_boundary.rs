//! Actual wire execution for ordinary boundary pairs. Retained observations describe
//! adapter-linked execution; they do not nominate a server or authenticate a report.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::trace::Case;
use crate::child_group::{ReapingGuard,ReservedChildGroup};
use crate::wire::{Json, ResultClass, V2_LIMITS};
use crate::wire2::{self, Body, Record, Reply, Request};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

const MAX_REQUEST_BYTES: usize = 64 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
enum InitExpectation { Applied, Refused { class: String } }

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct InitExpectations { native: InitExpectation, oracle: InitExpectation }

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReleaseInitRequest {
    schema: String,
    pair_definition: PathBuf,
    adapter_executable: PathBuf,
    oracle_executable: PathBuf,
    evidence_root: PathBuf,
    timeout_ms: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReleaseInitDefinition {
    schema: String,
    row: String,
    request_source: String,
    case: String,
    control: String,
    contrast_field: String,
    scope: String,
    case_expected: InitExpectations,
    control_expected: InitExpectations,
}

fn validate_init_answer(request: &Request, line: &str, expectation: &InitExpectation,
    implementation: &str) -> Result<Record, String> {
    init_reference(request)?;
    let record = parse_answer(request,line)?;
    if record.implementation != implementation || !record.events.is_empty() || !record.random.is_empty() {
        return Err("release Init reply has a different implementation or emitted effects".into());
    }
    match (&record.result,expectation,&record.post) {
        (ResultClass::Refused(actual),InitExpectation::Refused { class },Json::Null) if actual == class => {},
        (ResultClass::Applied(result),InitExpectation::Applied,Json::Obj(post))
            if *result == Json::Obj(vec![]) && post.iter().any(|(key,value)| key == "schema"
                && *value == Json::Str("release/1".into())) => {},
        _ => return Err("release Init did not produce its authored named refusal or Applied release projection".into()),
    }
    Ok(record)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
compile_error!("boundary process supervision requires Linux or macOS process groups");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BoundaryRequest {
    schema: String,
    pair_definition: PathBuf,
    adapter_executable: PathBuf,
    oracle_executable: PathBuf,
    release_directory: PathBuf,
    timeout_ms: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PairDefinition {
    schema: String,
    row: String,
    trace_source: String,
    case: String,
    control: String,
    contrast_field: String,
    scope: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AdapterIdentity {
    schema: String,
    executable_blake3: String,
    engine: a2_release::EngineDescriptor,
}

struct FileSnapshot {
    path: PathBuf,
    digest: String,
    metadata: std::fs::Metadata,
    capture_mode: CaptureMode,
}

#[derive(Clone, Copy)]
enum CaptureMode { TrustedInput, BoundaryRequest, BoundedInput { max_bytes: u64 } }

impl FileSnapshot {
    fn capture(path: &Path) -> Result<(Self, Vec<u8>), String> {
        Self::capture_with_mode(path, CaptureMode::TrustedInput)
    }

    fn capture_request(path: &Path) -> Result<(Self, Vec<u8>), String> {
        Self::capture_with_mode(path, CaptureMode::BoundaryRequest)
    }

    fn capture_bounded(path: &Path, max_bytes: u64) -> Result<(Self, Vec<u8>), String> {
        Self::capture_with_mode(path,CaptureMode::BoundedInput { max_bytes })
    }

    fn capture_with_mode(path: &Path, capture_mode: CaptureMode) -> Result<(Self, Vec<u8>), String> {
        let (bytes, metadata) = match capture_mode {
            CaptureMode::TrustedInput => super::runner::read_regular_file(path)?,
            CaptureMode::BoundaryRequest => read_boundary_request(path)?,
            CaptureMode::BoundedInput { max_bytes } => read_bounded_regular(path,max_bytes,
                &format!("unsupported capture input exceeds {max_bytes} bytes"))?,
        };
        Ok((Self { path: path.to_owned(), digest: blake3::hash(&bytes).to_hex().to_string(), metadata, capture_mode }, bytes))
    }

    fn verify(&self) -> Result<(), String> {
        let (now, bytes) = Self::capture_with_mode(&self.path, self.capture_mode)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if self.metadata.dev() != now.metadata.dev() || self.metadata.ino() != now.metadata.ino()
                || self.metadata.mtime() != now.metadata.mtime() || self.metadata.mtime_nsec() != now.metadata.mtime_nsec()
                || self.metadata.ctime() != now.metadata.ctime() || self.metadata.ctime_nsec() != now.metadata.ctime_nsec() {
                return Err(format!("file identity changed during execution: {}", self.path.display()));
            }
        }
        let _ = bytes;
        if self.digest != now.digest { return Err(format!("file bytes changed during execution: {}", self.path.display())); }
        Ok(())
    }
}

/// Check the named file before opening its contents, then bound the descriptor read
/// independently so growth after the metadata check cannot allocate the whole file.
fn read_boundary_request(path: &Path) -> Result<(Vec<u8>, std::fs::Metadata), String> {
    read_bounded_regular(path,MAX_REQUEST_BYTES as u64,"boundary request exceeds 64 KiB")
}

fn read_bounded_regular(path: &Path, max_bytes: u64, limit_error: &str) -> Result<(Vec<u8>, std::fs::Metadata), String> {
    super::runner::reject_symlink_file(path)?;
    let named = std::fs::symlink_metadata(path).map_err(|error| format!("{}: {error}",path.display()))?;
    if named.len() > max_bytes { return Err(limit_error.into()); }
    let mut file = std::fs::File::open(path).map_err(|error| format!("{}: {error}",path.display()))?;
    let opened = file.metadata().map_err(|error| format!("{}: {error}",path.display()))?;
    if !super::runner::same_file(&opened,&named) || !opened.is_file() {
        return Err(format!("{} changed while it was opened",path.display()));
    }
    if opened.len() > max_bytes { return Err(limit_error.into()); }
    let capacity = usize::try_from(opened.len()).map_err(|_| "capture length exceeds addressable memory")?;
    let mut bytes = Vec::with_capacity(capacity);
    Read::by_ref(&mut file).take(max_bytes.checked_add(1).ok_or("invalid capture byte limit")?).read_to_end(&mut bytes)
        .map_err(|error| format!("{}: {error}",path.display()))?;
    if bytes.len() as u64 > max_bytes { return Err(limit_error.into()); }
    let after = file.metadata().map_err(|error| format!("{}: {error}",path.display()))?;
    let named_after = std::fs::symlink_metadata(path).map_err(|error| format!("{}: {error}",path.display()))?;
    if named_after.file_type().is_symlink() || !super::runner::same_file(&after,&named_after)
        || bytes.len() as u64 != opened.len() || after.len() != opened.len() {
        return Err(format!("{} changed while its identity was read",path.display()));
    }
    Ok((bytes,opened))
}

fn parse_strict<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T, String> {
    let value: super::StrictValue = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    serde_json::from_value(super::runner::json_value(&value)).map_err(|error| error.to_string())
}

fn check_absolute_directory(path: &Path) -> Result<std::fs::Metadata,String> {
    if !path.is_absolute() { return Err("retained evidence directory must be absolute".into()); }
    let mut current = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::RootDir => current.push(component.as_os_str()),
            std::path::Component::Normal(name) => current.push(name),
            _ => return Err("retained directory must not contain dot path components".into()),
        }
        let metadata = std::fs::symlink_metadata(&current).map_err(|error| format!("{}: {error}",current.display()))?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Err(format!("unsupported retained directory component {}",current.display()));
        }
    }
    std::fs::symlink_metadata(path).map_err(|error| error.to_string())
}

fn hash_file_identity(digest: &mut blake3::Hasher, metadata: &std::fs::Metadata) {
    use std::os::unix::fs::MetadataExt;
    for value in [metadata.dev(),metadata.ino(),metadata.len(),metadata.mtime() as u64,
        metadata.mtime_nsec() as u64,metadata.ctime() as u64,metadata.ctime_nsec() as u64] {
        digest.update(&value.to_le_bytes());
    }
}

/// Capture malformed directories without parsing or repairing their manifest. The
/// bounded census preserves missing and undeclared ordinary files for the real loader.
/// Parents and retained inputs must remain private and trusted throughout execution.
struct FixtureCensus {
    path: PathBuf,
    digest: String,
    files: Vec<FileSnapshot>,
}

impl FixtureCensus {
    fn capture(path: &Path) -> Result<Self,String> {
        let root = check_absolute_directory(path)?;
        let mut entries = std::collections::BTreeMap::new();
        let mut total_bytes = 0_u64;
        for entry in std::fs::read_dir(path).map_err(|error| format!("{}: {error}",path.display()))? {
            let entry = entry.map_err(|error| error.to_string())?;
            if entries.len() == 64 { return Err("unsupported fixture capture: more than 64 immediate entries".into()); }
            let name = entry.file_name().into_string().map_err(|_| "unsupported fixture capture: non-UTF-8 entry")?;
            let metadata = std::fs::symlink_metadata(entry.path()).map_err(|error| error.to_string())?;
            if !metadata.is_file() || metadata.file_type().is_symlink() {
                return Err(format!("unsupported fixture capture: {name} is not an ordinary file"));
            }
            let max_bytes = if name == "release.json" { a2_release::MAX_MANIFEST_BYTES }
                else if a2_release::PayloadRole::ALL.iter().any(|role| role.filename() == name
                    && matches!(role,a2_release::PayloadRole::BuildInputs | a2_release::PayloadRole::EffectiveCalibration)) {
                    a2_release::MAX_JSON_PAYLOAD_BYTES
                } else { a2_release::MAX_PACK_BYTES };
            if metadata.len() > max_bytes { return Err(format!("unsupported fixture capture: {name} exceeds {max_bytes} bytes")); }
            total_bytes = total_bytes.checked_add(metadata.len()).ok_or("fixture byte count overflow")?;
            if total_bytes > a2_release::MAX_TOTAL_PAYLOAD_BYTES {
                return Err("unsupported fixture capture: aggregate bytes exceed the release payload bound".into());
            }
            entries.insert(name,(entry.path(),metadata,max_bytes));
        }
        let mut digest = blake3::Hasher::new();
        digest.update(b"retained-release-init-census/1\0");
        hash_file_identity(&mut digest,&root);
        let mut files = Vec::with_capacity(entries.len());
        for (name,(entry_path,listed,max_bytes)) in entries {
            let (snapshot,bytes) = FileSnapshot::capture_bounded(&entry_path,max_bytes)?;
            if !super::runner::same_file(&listed,&snapshot.metadata) || listed.len() != snapshot.metadata.len() {
                return Err(format!("fixture entry changed while captured: {name}"));
            }
            digest.update(&(name.len() as u64).to_le_bytes());
            digest.update(name.as_bytes());
            digest.update(b"ordinary-file\0");
            hash_file_identity(&mut digest,&snapshot.metadata);
            digest.update(&(bytes.len() as u64).to_le_bytes());
            digest.update(snapshot.digest.as_bytes());
            files.push(snapshot);
        }
        let after = check_absolute_directory(path)?;
        let mut after_identity = blake3::Hasher::new();
        let mut before_identity = blake3::Hasher::new();
        hash_file_identity(&mut before_identity,&root);
        hash_file_identity(&mut after_identity,&after);
        if before_identity.finalize() != after_identity.finalize() {
            return Err("retained fixture root changed while captured".into());
        }
        Ok(Self { path:path.to_owned(),digest:digest.finalize().to_hex().to_string(),files })
    }

    fn verify(&self) -> Result<(),String> {
        for file in &self.files { file.verify()?; }
        if Self::capture(&self.path)?.digest != self.digest {
            return Err(format!("retained fixture census changed: {}",self.path.display()));
        }
        Ok(())
    }
}

fn init_reference(request: &Request) -> Result<&str,String> {
    let Body::Init { params:Json::Obj(params) } = &request.body else { return Err("release pair requires Init parameters".into()); };
    if request.domain != "release" || params.len() != 2 { return Err("release Init requires exactly release and schema parameters".into()); }
    let (Some((release_key,Json::Str(reference))),Some((schema_key,Json::Str(schema)))) = (params.first(),params.get(1)) else {
        return Err("release Init parameters must be strings".into());
    };
    if release_key != "release" || schema_key != "schema" || schema != "release.params/1"
        || reference.is_empty() || reference.len() > 200 || reference.starts_with('/')
        || !reference.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte,b'.' | b'_' | b'-' | b'/'))
        || reference.split('/').any(|part| part.is_empty() || matches!(part,"." | "..")) {
        return Err("release Init requires the registered schema and a safe relative fixture reference".into());
    }
    Ok(reference)
}

fn init_input(request: &Request) -> Value {
    let mut input: Value = serde_json::from_str(&wire2::encode_request(request)).expect("encoded request is JSON");
    input.as_object_mut().expect("encoded request is an object").remove("id");
    input
}

fn load_init_requests(bytes: &[u8], definition: &ReleaseInitDefinition) -> Result<(Request,Request),String> {
    if definition.schema != "a2-r8-paired-release-init-inputs/1" || definition.row != "A39"
        || definition.contrast_field != "/params/release" || definition.scope.trim().is_empty()
        || definition.case == definition.control || !super::valid_identifier(&definition.case)
        || !super::valid_identifier(&definition.control) {
        return Err("unsupported release-init pair: requires registered A39 inputs and fixture-reference contrast".into());
    }
    match (&definition.case_expected.native,&definition.case_expected.oracle,
        &definition.control_expected.native,&definition.control_expected.oracle) {
        (InitExpectation::Refused { class:native },InitExpectation::Refused { class:oracle },
            InitExpectation::Applied,InitExpectation::Applied) if !native.trim().is_empty() && native == oracle => {},
        _ => return Err("release-init expectations require one agreed named refusal and an Applied control; differing classes are unsupported parity".into()),
    }
    let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    if !text.ends_with('\n') || text.contains('\r') { return Err("init source requires complete LF records".into()); }
    let lines: Vec<_> = text.strip_suffix('\n').expect("checked newline").split('\n').collect();
    if lines.len() != 2 { return Err("init source must contain exactly the two selected requests".into()); }
    let parse = |line: &str| -> Result<Request,String> {
        let request = wire2::parse_request(line,|domain| domain == "release").map_err(|error| format!("init request: {error:?}"))?;
        if wire2::encode_request(&request) != line { return Err("init source request is not canonical wire2 encoding".into()); }
        init_reference(&request)?;
        Ok(request)
    };
    let case = parse(lines[0])?;
    let control = parse(lines[1])?;
    if case.id != definition.case || control.id != definition.control || case.profile != control.profile {
        return Err("init source IDs or profiles differ from the registered pair".into());
    }
    let case_input = serde_json::from_value::<super::StrictValue>(init_input(&case)).map_err(|error| error.to_string())?;
    let control_input = serde_json::from_value::<super::StrictValue>(init_input(&control)).map_err(|error| error.to_string())?;
    if !super::inputs_differ_only_at(&case_input,&control_input,"/params/release") {
        return Err("init requests must differ only in the selected fixture reference after excluding IDs".into());
    }
    Ok((case,control))
}

/// Capture the current source tree separately from the executable's embedded engine
/// identity. This checks stability during execution, not compilation provenance.
fn execution_source_digest(root: &Path) -> Result<String, String> {
    Ok(execution_sources(root)?.0)
}

fn authored_content_sources(root: &Path) -> Result<(String, Vec<FileSnapshot>), String> {
    fn collect(root: &Path, directory: &Path, files: &mut std::collections::BTreeMap<PathBuf, (FileSnapshot, Vec<u8>)>) -> Result<(), String> {
        for entry in std::fs::read_dir(directory).map_err(|error| error.to_string())? {
            let path = entry.map_err(|error| error.to_string())?.path();
            let kind = std::fs::symlink_metadata(&path).map_err(|error| error.to_string())?.file_type();
            if kind.is_dir() { collect(root, &path, files)?; }
            else if kind.is_file() { files.insert(path.strip_prefix(root).map_err(|error| error.to_string())?.to_owned(), FileSnapshot::capture(&path)?); }
            else { return Err(format!("authored content must contain only ordinary files and directories: {}", path.display())); }
        }
        Ok(())
    }
    let content_root = root.join("content");
    let mut files = std::collections::BTreeMap::new();
    collect(&content_root, &content_root, &mut files)?;
    let mut digest = blake3::Hasher::new();
    digest.update(b"a2-matrix-authored-content-v1\0");
    let mut snapshots = Vec::with_capacity(files.len());
    for (path, (snapshot, bytes)) in files {
        let name = path.to_str().ok_or("authored content path is not UTF-8")?;
        digest.update(&(name.len() as u64).to_le_bytes()); digest.update(name.as_bytes());
        digest.update(&(bytes.len() as u64).to_le_bytes()); digest.update(&bytes);
        snapshots.push(snapshot);
    }
    Ok((digest.finalize().to_hex().to_string(), snapshots))
}

fn execution_sources(root: &Path) -> Result<(String, Vec<FileSnapshot>), String> {
    fn collect(root: &Path, directory: &Path, files: &mut std::collections::BTreeMap<PathBuf, (FileSnapshot, Vec<u8>)>) -> Result<(), String> {
        for entry in std::fs::read_dir(directory).map_err(|error| error.to_string())? {
            let path = entry.map_err(|error| error.to_string())?.path();
            let metadata = std::fs::symlink_metadata(&path).map_err(|error| error.to_string())?;
            if metadata.file_type().is_symlink() { return Err(format!("execution source cannot be a symlink: {}", path.display())); }
            if metadata.is_dir() { collect(root, &path, files)?; }
            else if path.extension().is_some_and(|extension| extension == "rs" || extension == "toml") {
                files.insert(path.strip_prefix(root).map_err(|error| error.to_string())?.to_owned(), FileSnapshot::capture(&path)?);
            }
        }
        Ok(())
    }
    let mut files = std::collections::BTreeMap::new();
    for name in ["base", "content", "protocol", "model", "agent", "sim", "battle", "runtime",
        "release", "server", "cardinal", "battle-text", "story", "allocation-audit"] {
        collect(root, &root.join("crates").join(name).join("src"), &mut files)?;
        for file in ["Cargo.toml", "build.rs"] {
            let path = root.join("crates").join(name).join(file);
            if path.exists() { files.insert(path.strip_prefix(root).map_err(|error| error.to_string())?.to_owned(),
                FileSnapshot::capture(&path)?); }
        }
    }
    collect(root, &root.join("verification/adapter/src"), &mut files)?;
    for file in ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".cargo/config.toml",
        "docs/NUMERIC-ENVELOPE.md", "tools/engine_identity.rs", "verification/adapter/Cargo.toml", "verification/adapter/Cargo.lock"] {
        files.insert(PathBuf::from(file), FileSnapshot::capture(&root.join(file))?);
    }
    let mut digest = blake3::Hasher::new();
    digest.update(b"a2-matrix-execution-sources-v1\0");
    let mut snapshots = Vec::with_capacity(files.len());
    for (path, (snapshot, bytes)) in files {
        let name = path.to_str().ok_or("execution source path is not UTF-8")?;
        digest.update(&(name.len() as u64).to_le_bytes()); digest.update(name.as_bytes());
        digest.update(&(bytes.len() as u64).to_le_bytes()); digest.update(&bytes);
        snapshots.push(snapshot);
    }
    Ok((digest.finalize().to_hex().to_string(), snapshots))
}

/// Construction is private: only completion of both actual peer traces creates this
/// capability. The external JSON representation remains evidence, not authentication.
pub(crate) struct CompletedBoundary {
    definition: PairDefinition,
    header: super::PairReportHeader,
    case: Case,
    control: Case,
    case_observation: ObservedTrace,
    control_observation: ObservedTrace,
}

impl CompletedBoundary {
    pub(super) fn identities(&self) -> (&str, &str, &str) {
        (&self.definition.row, &self.case.id, &self.control.id)
    }

    pub(super) fn report_value(&self) -> Value {
        let member = |case: &Case, observation: &ObservedTrace, role| {
            let adapter = observation_value(observation, Side::Adapter);
            json!({"case":case.id,"role":role,"input":case_input(case),
                "baseline_expected":observation_value(observation, Side::Oracle),
                "baseline_observed":adapter,"mutated_observed":adapter,"fired_detector":null})
        };
        json!([{
            "schema":super::PAIR_REPORT_SCHEMA,"release_id":self.header.release_id,
            "release_manifest_digest":self.header.release_manifest_digest,
            "contrast_field":self.definition.contrast_field,"evidence_type":"boundary",
            "subject":self.header.subject,"producer":self.header.producer,
            "qualification":self.header.qualification,"sources":self.header.sources,
            "release_usage":self.header.release_usage,
        },member(&self.case,&self.case_observation,"unsafe-case"),
          member(&self.control,&self.control_observation,"valid-control")])
    }
}

enum Side { Adapter, Oracle }

fn observation_value(trace: &ObservedTrace, side: Side) -> Value {
    let record = |pair: &(Record, Record)| wire2::encode_record(match side { Side::Adapter => &pair.0, Side::Oracle => &pair.1 });
    json!({"mode":"trace","status":"completed","steps_requested":trace.transitions.len(),
        "steps_completed":trace.transitions.len(),"initialization":record(&trace.initialization),
        "transitions":trace.transitions.iter().map(record).collect::<Vec<_>>(),
        "validations":trace.validations.iter().map(record).collect::<Vec<_>>()})
}

fn case_input(case: &Case) -> Value {
    let mut input: Value = serde_json::from_str(&crate::trace::encode_case(case)).expect("case serializer produces JSON");
    input.as_object_mut().expect("case object").remove("id");
    input
}

fn load_pair_cases(bytes: &[u8], definition: &PairDefinition) -> Result<(Case, Case), String> {
    if definition.schema != "a2-r8-paired-operation-inputs/2" || !super::runner::valid_row_id(&definition.row)
        || !super::valid_identifier(&definition.case) || !super::valid_identifier(&definition.control)
        || definition.case == definition.control || !definition.contrast_field.starts_with('/')
        || super::contrast_path_tokens(&definition.contrast_field).is_none() || definition.scope.trim().is_empty()
        || !super::safe_corpus_path(&definition.trace_source, "") {
        return Err("pair definition is not an executable registered /2 boundary pair".into());
    }
    let text = std::str::from_utf8(bytes).map_err(|error| format!("trace source is not UTF-8: {error}"))?;
    let mut found = std::collections::BTreeMap::new();
    for (index, line) in crate::serve::records(text).into_iter().enumerate() {
        let case = crate::trace::parse_case(line).map_err(|error| format!("trace source line {}: {error}", index + 1))?;
        if found.insert(case.id.clone(), case).is_some() { return Err("trace source repeats a case identity".into()); }
    }
    let case = found.remove(&definition.case).ok_or("trace source is missing the boundary case")?;
    let control = found.remove(&definition.control).ok_or("trace source is missing the canonical control")?;
    if case.profile != control.profile || case.domain != control.domain || case.steps.is_empty()
        || case.steps.len() != control.steps.len() {
        return Err("pair must have the same profile, domain and nonempty nominal step count".into());
    }
    let case_value: super::StrictValue = serde_json::from_value(case_input(&case)).map_err(|error| error.to_string())?;
    let control_value: super::StrictValue = serde_json::from_value(case_input(&control)).map_err(|error| error.to_string())?;
    if !super::inputs_differ_only_at(&case_value, &control_value, &definition.contrast_field) {
        return Err("canonical case/control do not differ at exactly the declared input leaf".into());
    }
    if crate::ops::find_domain(&case.domain).is_none() || case.domain == "synthetic-counter" {
        return Err(format!("unsupported production boundary domain {}", case.domain));
    }
    Ok((case, control))
}

pub(crate) fn run(root: &Path, request_path: &Path, guard:&ReapingGuard<'_>) -> Result<super::runner::PairReportBinding, String> {
    guard.ensure_active()?;
    let root = root.canonicalize().map_err(|error| error.to_string())?;
    let compiled_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize()
        .map_err(|error| format!("cannot resolve the executing adapter's authored source root: {error}"))?;
    if root != compiled_root {
        return Err("unsupported execution root: this producer must use its actual compile-time authored source root".into());
    }
    let (request_file, request_bytes) = FileSnapshot::capture_request(request_path)?;
    let request: BoundaryRequest = parse_strict(&request_bytes)?;
    if request.schema != "a2-matrix-boundary-request/1" || request.timeout_ms == 0 || request.timeout_ms > 60_000
        || !request.release_directory.is_absolute() {
        return Err("boundary request requires schema /1, an absolute release directory and a timeout in 1..=60000 milliseconds".into());
    }
    let (pair_file, pair_bytes) = FileSnapshot::capture(&request.pair_definition)?;
    let relative_pair = pair_file.path.strip_prefix(&root).ok().and_then(Path::to_str)
        .ok_or("pair definition must be a UTF-8 path in the selected repository")?;
    if !super::safe_corpus_path(relative_pair, "paired") { return Err("pair definition must be registered in corpus/paired".into()); }
    let definition: PairDefinition = parse_strict(&pair_bytes)?;
    let expected_prefix = format!("{}-", definition.row.to_ascii_lowercase());
    if !pair_file.path.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.starts_with(&expected_prefix) && name.ends_with(".json")) {
        return Err("pair definition file must have its registered row prefix".into());
    }
    let (registry_file, registry_bytes) = FileSnapshot::capture(&root.join("verification/corpus/matrix.json"))?;
    let (required_file, required_bytes) = FileSnapshot::capture(&root.join("verification/corpus/required.json"))?;
    let matrix: super::MatrixFile = parse_strict(&registry_bytes)?;
    let required: super::RequiredFile = parse_strict(&required_bytes)?;
    if !matrix.rows.iter().any(|row| row.id == definition.row) || !required.matrix.contains(&definition.row) {
        return Err("pair definition names an unregistered R8 row".into());
    }
    if !super::safe_corpus_path(&definition.trace_source, "") { return Err("trace source is outside registered corpus".into()); }
    let (source_file, source_bytes) = FileSnapshot::capture(&root.join(&definition.trace_source))?;
    let (case, control) = load_pair_cases(&source_bytes, &definition)?;
    let (execution_source, execution_sources) = execution_sources(&root)?;
    let (authored_content, content_sources) = authored_content_sources(&root)?;
    let release = a2_release::inspect(&request.release_directory).map_err(|error| format!("release: {error}"))?;
    let pinned = super::PinnedRelease::from_inspected(&release);
    let (adapter_file, _) = FileSnapshot::capture(&request.adapter_executable)?;
    let (oracle_file, _) = FileSnapshot::capture(&request.oracle_executable)?;
    super::runner::executable_digest(&adapter_file.path)?;
    super::runner::executable_digest(&oracle_file.path)?;
    let (driver_file, _) = FileSnapshot::capture(&std::env::current_exe().map_err(|error| error.to_string())?)?;
    if adapter_file.digest != driver_file.digest {
        return Err("unsupported selected adapter: this producer requires the same actual executable bytes as its executing driver".into());
    }
    let timeout = Duration::from_millis(request.timeout_ms);
    let mut identity_peer = Peer::open(guard,&adapter_file.path, &["identity"], timeout)?;
    let identity: AdapterIdentity = parse_strict(identity_peer.read()?.as_bytes())?;
    identity_peer.finish()?;
    if identity.schema != "a2-verification-identity/1" || identity.executable_blake3 != adapter_file.digest
        || identity.engine != a2_release::EngineDescriptor::current() {
        return Err("selected adapter identity does not bind its executable and the current linked engine".into());
    }
    release.manifest().core.engine_requirement.check(&identity.engine).map_err(|error| format!("release engine requirement: {error}"))?;
    adapter_file.verify()?;
    let mut adapter = Peer::open(guard,&adapter_file.path, &["call-stream"], timeout)?;
    let mut oracle = Peer::open(guard,&oracle_file.path, &[], timeout)?;
    let case_observation = execute_case(&mut adapter, &mut oracle, &case)?;
    let control_observation = execute_case(&mut adapter, &mut oracle, &control)?;
    adapter.finish()?;
    oracle.finish()?;
    for snapshot in [&request_file, &pair_file, &registry_file, &required_file, &source_file, &adapter_file, &oracle_file, &driver_file] { snapshot.verify()?; }
    for snapshot in &execution_sources { snapshot.verify()?; }
    for snapshot in &content_sources { snapshot.verify()?; }
    if execution_source_digest(&root)? != execution_source { return Err("execution sources changed during the boundary run".into()); }
    if authored_content_sources(&root)?.0 != authored_content { return Err("authored content changed during the boundary run".into()); }
    let after = a2_release::inspect(&request.release_directory).map_err(|error| error.to_string())?;
    if super::PinnedRelease::from_inspected(&after) != pinned { return Err("release changed during execution".into()); }
    let completed = CompletedBoundary {
        header: super::PairReportHeader {
            release_id: pinned.release_id.hex(), release_manifest_digest: pinned.manifest_digest.hex(),
            contrast_field: definition.contrast_field.clone(),
            subject: super::PairExecutionSubject::AdapterLinked {
                adapter_executable_digest: adapter_file.digest, oracle_executable_digest: oracle_file.digest,
                driver_digest: driver_file.digest, engine: identity.engine,
            }, producer: super::PairProducer::CapturedWireBoundary,
            qualification: super::PairQualification::DevelopmentalUnqualified,
            release_usage: super::PairReleaseUsage::InspectedCompatibilityOnly,
            sources: super::PairSources::WireTrace { pair_definition_path: relative_pair.into(),
                pair_definition_digest: pair_file.digest, trace_source_path: definition.trace_source.clone(),
                trace_source_digest: source_file.digest, execution_source_digest: execution_source,
                authored_content_root: root.join("content").to_str().ok_or("authored content root is not UTF-8")?.into(),
                authored_content_digest: authored_content }, evidence: super::PairEvidenceKind::Boundary,
        }, definition, case, control, case_observation, control_observation,
    };
    guard.ensure_active()?;
    super::runner::write_boundary_report(&root, &completed)
}

/// The guard's unreaped anchor reserves identity until its signal helper finishes.
/// Terminal local cleanup caches its result without group authority; unresolved
/// members and pipe workers transfer to the invocation before diagnostics return.
enum PeerCleanup<'invocation> {
    OwnsGroup { group:ReservedChildGroup<'invocation> },
    GroupSignalConsumed { outcome: Result<(),String> },
    Cleaned { outcome: Result<(),String> },
}

/// One owner terminates the child before joining its bounded pipe workers. Blocking
/// writes happen in the worker so a peer that stops reading cannot defeat the deadline.
struct Peer<'invocation> {
    child: Option<Child>,
    requests: Option<SyncSender<String>>,
    replies: Receiver<Result<String, String>>,
    writer: Option<JoinHandle<Result<(), String>>>,
    reader: Option<JoinHandle<Result<(), String>>>,
    timeout: Duration,
    cleanup_timeout: Duration,
    cleanup: PeerCleanup<'invocation>,
    guard:ReapingGuard<'invocation>,
}

impl<'invocation> Peer<'invocation> {
    fn open(guard:&ReapingGuard<'invocation>,path: &Path, arguments: &[&str], timeout: Duration) -> Result<Self, String> {
        Self::open_configured(guard,path,arguments,timeout,None)
    }

    fn open_release(guard:&ReapingGuard<'invocation>,path: &Path, arguments: &[&str], timeout: Duration, evidence_root: &Path) -> Result<Self,String> {
        Self::open_configured(guard,path,arguments,timeout,Some(evidence_root))
    }

    fn open_configured(guard:&ReapingGuard<'invocation>,path: &Path, arguments: &[&str], timeout: Duration, evidence_root: Option<&Path>) -> Result<Self, String> {
        #[cfg(not(test))]
        let mut group=guard.spawn_anchor().map_err(|error|error.diagnostic().to_owned())?;
        #[cfg(test)]
        let mut group={
            let mut anchor=Command::new("/bin/sh");
            anchor.args(["-c","IFS= read -r blocked"]);
            guard.spawn_test_anchor(anchor).map_err(|error|error.diagnostic().to_owned())?
        };
        let mut command = Command::new(path);
        command.args(arguments).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit());
        if let Some(root) = evidence_root {
            command.env("A2_EVIDENCE_ROOT",root).env_remove("A2_CARDINAL");
        }
        let mut child = match group.spawn_member(&mut command) {
            Ok(child)=>child,
            Err(error)=>{
                let primary=error.diagnostic().to_owned();
                return Err(match group.terminate() { Ok(())=>primary,Err(cleanup)=>format!("{primary}; cleanup: {}",cleanup.diagnostic()) });
            },
        };
        let mut stdin = child.stdin.take().expect("piped stdin");
        let stdout = child.stdout.take().expect("piped stdout");
        let (requests, inputs) = mpsc::sync_channel::<String>(1);
        let (outputs, replies) = mpsc::sync_channel(1);
        let mut peer=Self { child:Some(child),requests:Some(requests),replies,writer:None,reader:None,
            timeout,cleanup_timeout:if evidence_root.is_some() { Duration::from_secs(2) } else { timeout },
            cleanup:PeerCleanup::OwnsGroup { group },guard:guard.clone() };
        let writer = std::thread::Builder::new().name("boundary-input".into()).spawn(move || {
            while let Ok(line) = inputs.recv() {
                writeln!(stdin, "{line}").and_then(|()| stdin.flush())
                    .map_err(|error| format!("cannot write peer input: {error}"))?;
            }
            Ok(())
        }).map_err(|error|append_cleanup(format!("cannot launch peer input worker: {error}"),&mut [&mut peer]))?;
        peer.writer=Some(writer);
        let reader = std::thread::Builder::new().name("boundary-output".into()).spawn(move || {
            let mut stdout = BufReader::new(stdout);
            loop {
                let mut bytes = Vec::new();
                let result = stdout.by_ref().take((V2_LIMITS.max_bytes + 2) as u64)
                    .read_until(b'\n', &mut bytes);
                let line = match result {
                    Ok(0) => return Ok(()),
                    Ok(_) if bytes.len() > V2_LIMITS.max_bytes + 1 || bytes.last() != Some(&b'\n') =>
                        Err("peer returned an oversized or unterminated record".into()),
                    Ok(_) => {
                        bytes.pop();
                        String::from_utf8(bytes).map_err(|error| format!("peer returned non-UTF-8: {error}"))
                    }
                    Err(error) => Err(format!("cannot read peer: {error}")),
                };
                let failure = line.as_ref().err().cloned();
                let delivered = outputs.try_send(line);
                // The owning join retains read failures even when a full reply
                // queue prevents delivery of that failure to the waiting caller.
                if let Some(failure) = failure { return Err(failure); }
                match delivered {
                    Ok(()) => {},
                    Err(mpsc::TrySendError::Full(_)) => return Err("peer produced an unsolicited extra reply; output queue is full".into()),
                    Err(mpsc::TrySendError::Disconnected(_)) => return Err("peer output receiver disappeared".into()),
                }
            }
        }).map_err(|error|append_cleanup(format!("cannot launch peer output worker: {error}"),&mut [&mut peer]))?;
        peer.reader=Some(reader);
        Ok(peer)
    }

    fn read(&self) -> Result<String, String> {
        self.replies.recv_timeout(self.timeout)
            .map_err(|error| format!("peer did not complete a reply: {error}"))?
    }

    fn ask(&mut self, request: &Request) -> Result<Record, String> {
        let line = wire2::encode_request(request);
        if line.len() > V2_LIMITS.max_bytes { return Err("request exceeds wire limit".into()); }
        self.requests.as_ref().ok_or("peer is closed")?.try_send(line)
            .map_err(|error| format!("cannot deliver request: {error}"))?;
        parse_answer(request, &self.read()?)
    }

    fn finish(&mut self) -> Result<(), String> {
        if matches!(self.cleanup,PeerCleanup::Cleaned { .. }) { return Err("peer was already cleaned".into()); }
        self.requests.take();
        let deadline = Instant::now() + self.timeout;
        loop {
            let status = match self.child.as_mut().ok_or("peer member cleanup is retained by the invocation")?.try_wait() {
                Ok(status) => status,
                Err(error) => {
                    // A wait failure never regains owned-PID signaling permission
                    // during later cleanup, even if another observation differs.
                    self.guard.retain_unwaitable_member(self.child.take().expect("waiting peer owns member"),"boundary peer member");
                    return Err(append_cleanup(format!("peer wait: {error}"),&mut [&mut *self]));
                },
            };
            if let Some(status) = status {
                // A wrapper may exit while its descendant still owns a pipe. Stop
                // the owned group and observe workers even on a nonzero exit.
                let cleanup = self.abort();
                if !status.success() {
                    let primary = format!("peer exited with {status}");
                    return Err(match cleanup { Ok(()) => primary,Err(error) => format!("{primary}; cleanup: {error}") });
                }
                cleanup?;
                return match self.replies.try_recv() {
                    Err(mpsc::TryRecvError::Disconnected) => Ok(()),
                    _ => Err("peer produced an unsolicited extra reply".into()),
                };
            }
            if Instant::now() >= deadline {
                return Err(append_cleanup("peer did not exit before the deadline".into(),&mut [&mut *self]));
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn join_workers(&mut self) -> Result<(), String> {
        let deadline = Instant::now() + self.cleanup_timeout;
        let mut failures = Vec::new();
        for worker in [self.writer.take(), self.reader.take()].into_iter().flatten() {
            while !worker.is_finished() {
                if Instant::now() >= deadline {
                    failures.push("peer pipe worker did not stop; a detached descendant is outside process-group supervision".into());
                    break;
                }
                std::thread::sleep(Duration::from_millis(1));
            }
            if worker.is_finished() {
                match worker.join() {
                    Ok(Ok(())) => {},
                    Ok(Err(failure)) => failures.push(failure),
                    Err(_) => failures.push("peer pipe worker panicked".into()),
                }
            } else {
                self.guard.retain_result_worker(worker,"boundary pipe worker");
            }
        }
        if failures.is_empty() { Ok(()) } else { Err(failures.join("; ")) }
    }

    fn stop_group(&mut self) -> Result<(), String> {
        let outcome=match &mut self.cleanup {
            PeerCleanup::OwnsGroup { group }=>group.terminate().map_err(|error|error.diagnostic().to_owned()),
            PeerCleanup::GroupSignalConsumed { outcome } | PeerCleanup::Cleaned { outcome }=>return outcome.clone(),
        };
        self.cleanup = PeerCleanup::GroupSignalConsumed { outcome:outcome.clone() };
        outcome
    }

    fn abort(&mut self) -> Result<(),String> {
        if let PeerCleanup::Cleaned { outcome } = &self.cleanup { return outcome.clone(); }
        self.requests.take();
        let mut failures = Vec::new();
        if let Err(error) = self.stop_group() { failures.push(error); }
        let reaped=if let Some(mut child)=self.child.take() {
        let mut lost_wait_ownership=false;
        let reaped = match child.try_wait() {
            Ok(Some(_)) => Ok(()),
            Ok(None) => {
                if let Err(error) = child.kill() { failures.push(format!("peer termination: {error}")); }
                let deadline = Instant::now() + self.cleanup_timeout;
                loop {
                    match child.try_wait() {
                        Ok(Some(_)) => break Ok(()),
                        Ok(None) if Instant::now() < deadline => std::thread::yield_now(),
                        Ok(None) => break Err("peer was not reaped before the cleanup deadline".into()),
                        Err(error) => { lost_wait_ownership=true; break Err(format!("peer reap: {error}")); },
                    }
                }
            }
            Err(error) => { lost_wait_ownership=true; Err(format!("peer wait during cleanup: {error}")) },
        };
        if reaped.is_ok() { self.child=Some(child); }
        else if lost_wait_ownership { self.guard.retain_unwaitable_member(child,"boundary peer member"); }
        else { self.guard.retain_member(child,"boundary peer member"); }
        reaped
        } else { Err("member wait ownership is retained by the invocation".into()) };
        if let Err(error) = &reaped { failures.push(error.clone()); }
        if let Err(error) = self.join_workers() { failures.push(error); }
        let outcome = if failures.is_empty() { Ok(()) } else { Err(failures.join("; ")) };
        if let Err(error)=&outcome { self.guard.record_cleanup_failure(error); }
        self.cleanup = PeerCleanup::Cleaned { outcome:outcome.clone() };
        outcome
    }
}

impl Drop for Peer<'_> {
    fn drop(&mut self) {
        // Earlier execution errors remain primary; cleanup terminates and reaps the
        // owned process before waiting for its pipe workers. Explicit release-init
        // failure paths report cleanup errors; Drop is the final bounded fallback.
        let _ = self.abort();
    }
}

fn parse_answer(request: &Request, line: &str) -> Result<Record, String> {
    let record = match wire2::parse_reply(line).map_err(|error| format!("invalid peer reply: {error}"))? {
        Reply::Error { code, line } => return Err(format!("peer rejected request: {code} at line {line}")),
        Reply::Record(record) => *record,
    };
    if record.id != request.id || record.kind != request.kind()
        || record.profile != request.profile || record.domain != request.domain {
        return Err("peer answered a different request".into());
    }
    let (pre, input, supply) = match &request.body {
        Body::Init { params } => (&Json::Null, params, &[][..]),
        Body::Validate { state } => (state, &Json::Null, &[][..]),
        Body::Transition { pre, input, random } => (pre, input, random.as_slice()),
    };
    if record.pre != *pre || record.input != *input || record.random.len() > supply.len()
        || record.random.iter().zip(supply).any(|(draw, supplied)| draw.value != *supplied) {
        return Err("peer record does not bind the actual precondition, input and random supply".into());
    }
    if matches!(request.body, Body::Validate { .. })
        && (record.post != Json::Null || !record.events.is_empty() || !record.random.is_empty()) {
        return Err("validation reply changed state or emitted effects".into());
    }
    match &record.result {
        ResultClass::Unsupported(feature) => return Err(format!("unsupported boundary: {feature}")),
        ResultClass::IntegrityFailure(class) => return Err(format!("integrity failure: {class}")),
        ResultClass::Refused(_) => {
            if let Body::Transition { pre, .. } = &request.body {
                if record.pre != *pre || record.post != *pre || !record.events.is_empty() {
                    return Err("defined refusal changed canonical state or emitted events".into());
                }
            }
        }
        ResultClass::Applied(_) | ResultClass::Yielded | ResultClass::Ended => {}
    }
    Ok(record)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CapturedTrace {
    mode: String,
    status: String,
    steps_requested: usize,
    steps_completed: usize,
    initialization: String,
    transitions: Vec<String>,
    validations: Vec<String>,
}

fn captured_case(id: &str, input: &super::StrictValue) -> Result<Case, String> {
    let value = super::runner::json_value(input);
    let object = value.as_object().ok_or("captured case input must be an object")?;
    if object.len() != 4 || !["profile", "domain", "params", "steps"].iter().all(|key| object.contains_key(*key)) {
        return Err("captured case input has missing or extra nominal fields".into());
    }
    let steps = value["steps"].as_array().ok_or("case steps must be an array")?;
    let mut step_lines = Vec::new();
    for step in steps {
        let fields = step.as_object().ok_or("case step must be an object")?;
        if fields.len() != 2 || !fields.contains_key("input") || !fields.contains_key("random") {
            return Err("case step has missing or extra fields".into());
        }
        step_lines.push(format!("{{\"input\":{},\"random\":{}}}", fields["input"], fields["random"]));
    }
    let line = format!("{{\"id\":{},\"profile\":{},\"domain\":{},\"params\":{},\"steps\":[{}]}}",
        json!(id), value["profile"], value["domain"], value["params"], step_lines.join(","));
    crate::trace::parse_case(&line).map_err(|error| format!("captured case: {error}"))
}

fn validate_captured_trace(case: &Case, value: &super::StrictValue) -> Result<Vec<String>, String> {
    let trace: CapturedTrace = serde_json::from_value(super::runner::json_value(value)).map_err(|error| error.to_string())?;
    if trace.mode != "trace" || trace.status != "completed" || case.steps.is_empty()
        || trace.steps_requested != case.steps.len() || trace.steps_completed != case.steps.len()
        || trace.transitions.len() != case.steps.len() || trace.validations.len() != case.steps.len() + 1 {
        return Err("captured trace did not complete every nominal input".into());
    }
    let request = |suffix: String, body| Request { id: format!("{}.{suffix}", case.id),
        profile: case.profile, domain: case.domain.clone(), body };
    let init = parse_answer(&request("init".into(), Body::Init { params: case.params.clone() }), &trace.initialization)?;
    if !matches!(init.result, ResultClass::Applied(_)) || init.post == Json::Null {
        return Err("captured trace did not initialize usable state".into());
    }
    let mut compared = vec![wire2::comparable(&init)];
    let mut state = init.post;
    for index in 0..=case.steps.len() {
        let validation = parse_answer(&request(format!("v{index}"), Body::Validate { state: state.clone() }),
            &trace.validations[index])?;
        if !matches!(validation.result, ResultClass::Applied(_)) {
            return Err("captured trace has an invalid state".into());
        }
        compared.push(wire2::comparable(&validation));
        if index == case.steps.len() { break; }
        let step = &case.steps[index];
        let transition = parse_answer(&request(format!("s{}", index + 1), Body::Transition {
            pre: state, input: step.input.clone(), random: step.random.clone(),
        }), &trace.transitions[index])?;
        if transition.post == Json::Null { return Err("captured trace lost its canonical state".into()); }
        compared.push(wire2::comparable(&transition));
        state = transition.post;
    }
    Ok(compared)
}

pub(super) fn validate_captured_pair(report: &super::PairReport) -> Result<(), String> {
    if report.header.producer != super::PairProducer::CapturedWireBoundary { return Ok(()); }
    for (id, member) in &report.cases {
        let case = captured_case(id, &member.input)?;
        if crate::ops::find_domain(&case.domain).is_none() || case.domain == "synthetic-counter" {
            return Err("captured boundary does not name a production domain".into());
        }
        let expected = validate_captured_trace(&case, &member.baseline_expected)?;
        let observed = validate_captured_trace(&case, &member.baseline_observed)?;
        if expected != observed || member.mutated_observed != member.baseline_observed || member.fired_detector.is_some() {
            return Err("captured wire pair does not retain independently matching complete observations".into());
        }
    }
    let cases: Vec<_> = report.cases.iter().map(|(id, member)| captured_case(id, &member.input)).collect::<Result<_, _>>()?;
    if cases[0].profile != cases[1].profile || cases[0].domain != cases[1].domain
        || cases[0].steps.len() != cases[1].steps.len()
        || !super::inputs_differ_only_at(&report.cases[&cases[0].id].input, &report.cases[&cases[1].id].input,
            &report.header.contrast_field) {
        return Err("captured wire pair has an invalid nominal contrast".into());
    }
    Ok(())
}

pub(super) fn validate_sources(root: &Path, report: &super::PairReport) -> Result<(), String> {
    let super::PairSources::WireTrace { pair_definition_path, pair_definition_digest,
        trace_source_path, trace_source_digest, execution_source_digest: recorded_source,
        authored_content_root, authored_content_digest } = &report.header.sources else { return Ok(()); };
    let root = root.canonicalize().map_err(|error| error.to_string())?;
    let (pair, bytes) = FileSnapshot::capture(&root.join(pair_definition_path))?;
    let definition: PairDefinition = parse_strict(&bytes)?;
    let (source, bytes) = FileSnapshot::capture(&root.join(trace_source_path))?;
    if pair.digest != *pair_definition_digest || source.digest != *trace_source_digest
        || definition.trace_source != *trace_source_path || definition.contrast_field != report.header.contrast_field
        || execution_source_digest(&root)? != *recorded_source {
        return Err("captured pair source bindings differ from current registered bytes".into());
    }
    if root.join("content") != Path::new(authored_content_root)
        || authored_content_sources(&root)?.0 != *authored_content_digest {
        return Err("captured authored content authority differs from the actual source tree".into());
    }
    let (case, control) = load_pair_cases(&bytes, &definition)?;
    if report.cases.get(&case.id).map(|member| super::runner::json_value(&member.input)) != Some(case_input(&case))
        || report.cases.get(&control.id).map(|member| super::runner::json_value(&member.input)) != Some(case_input(&control)) {
        return Err("captured pair inputs differ from registered nominal case/control".into());
    }
    if report.cases[&case.id].role != super::PairRole::UnsafeCase
        || report.cases[&control.id].role != super::PairRole::ValidControl {
        return Err("captured pair roles differ from the registered definition".into());
    }
    Ok(())
}

struct ObservedTrace {
    initialization: (Record, Record),
    transitions: Vec<(Record, Record)>,
    validations: Vec<(Record, Record)>,
}

fn agreed_call(adapter: &mut Peer, oracle: &mut Peer, case: &Case, suffix: &str,
    adapter_body: Body, oracle_body: Body) -> Result<(Record, Record), String> {
    let request = |body| Request { id: format!("{}.{suffix}", case.id), profile: case.profile,
        domain: case.domain.clone(), body };
    let production = adapter.ask(&request(adapter_body))?;
    let model = oracle.ask(&request(oracle_body))?;
    if wire2::comparable(&production) != wire2::comparable(&model) {
        return Err(format!("case {} diverged at {suffix}", case.id));
    }
    Ok((production, model))
}

fn validate_state(adapter: &mut Peer, oracle: &mut Peer, case: &Case, suffix: &str,
    production: &Json, model: &Json) -> Result<(Record, Record), String> {
    let observations = agreed_call(adapter, oracle, case, suffix,
        Body::Validate { state: production.clone() }, Body::Validate { state: model.clone() })?;
    if !matches!(observations.0.result, ResultClass::Applied(_)) {
        return Err(format!("case {} has invalid state at {suffix}", case.id));
    }
    Ok(observations)
}

fn execute_case(adapter: &mut Peer, oracle: &mut Peer, case: &Case) -> Result<ObservedTrace, String> {
    let initialization = agreed_call(adapter, oracle, case, "init",
        Body::Init { params: case.params.clone() }, Body::Init { params: case.params.clone() })?;
    if !matches!(initialization.0.result, ResultClass::Applied(_))
        || initialization.0.post == Json::Null {
        return Err(format!("case {} did not initialize a usable state", case.id));
    }
    let mut production_state = initialization.0.post.clone();
    let mut model_state = initialization.1.post.clone();
    let mut observations = ObservedTrace { initialization, transitions: vec![], validations: vec![] };
    observations.validations.push(validate_state(adapter, oracle, case, "v0", &production_state, &model_state)?);
    for (index, step) in case.steps.iter().enumerate() {
        let records = agreed_call(adapter, oracle, case, &format!("s{}", index + 1),
            Body::Transition { pre: production_state, input: step.input.clone(), random: step.random.clone() },
            Body::Transition { pre: model_state, input: step.input.clone(), random: step.random.clone() })?;
        production_state = records.0.post.clone();
        model_state = records.1.post.clone();
        if production_state == Json::Null {
            return Err(format!("case {} ended before its complete state trace was retained", case.id));
        }
        observations.transitions.push(records);
        observations.validations.push(validate_state(adapter, oracle, case, &format!("v{}", index + 1),
            &production_state, &model_state)?);
    }
    Ok(observations)
}

struct InitObservation { request: String, native: String, oracle: String }

struct InitDeadline(Instant);

impl InitDeadline {
    fn remaining(&self) -> Result<Duration,String> {
        self.0.checked_duration_since(Instant::now()).filter(|remaining| !remaining.is_zero())
            .ok_or_else(|| "release-init pair deadline exceeded".into())
    }
}

fn observe_init(adapter: &mut Peer, oracle: &mut Peer, request: &Request,
    expectations: &InitExpectations, deadline: &InitDeadline) -> Result<InitObservation,String> {
    let line = wire2::encode_request(request);
    if line.len() > V2_LIMITS.max_bytes { return Err("release Init exceeds wire limit".into()); }
    let ask = |peer: &mut Peer, expectation: &InitExpectation, implementation: &str| -> Result<(String,Record),String> {
        peer.timeout = deadline.remaining()?;
        peer.requests.as_ref().ok_or("peer is closed")?.try_send(line.clone())
            .map_err(|error| format!("cannot deliver release Init: {error}"))?;
        let reply = peer.read()?;
        deadline.remaining()?;
        let record = validate_init_answer(request,&reply,expectation,implementation)?;
        Ok((reply,record))
    };
    let (native,native_record) = ask(adapter,&expectations.native,"rust-adapter")?;
    let (oracle,oracle_record) = ask(oracle,&expectations.oracle,"lean-oracle")?;
    if wire2::comparable(&native_record) != wire2::comparable(&oracle_record) {
        return Err("release Init native/oracle records differ".into());
    }
    Ok(InitObservation { request:line,native,oracle })
}

fn append_cleanup(primary: String, peers: &mut [&mut Peer]) -> String {
    let mut failures = vec![primary];
    for peer in peers {
        if let Err(error) = peer.abort() { failures.push(format!("cleanup: {error}")); }
    }
    failures.join("; ")
}

fn init_projection_pin(record: &Record) -> Result<(String,String),String> {
    let value: Value = serde_json::from_str(&crate::wire::encode_json(&record.post)).map_err(|error| error.to_string())?;
    let release_id = value.pointer("/manifest/release_id").and_then(Value::as_str).ok_or("Applied init omitted release ID")?;
    let manifest_digest = value.pointer("/manifest/digest").and_then(Value::as_str).ok_or("Applied init omitted manifest digest")?;
    if !super::valid_digest(release_id) || !super::valid_digest(manifest_digest) { return Err("Applied init has invalid release identities".into()); }
    Ok((release_id.into(),manifest_digest.into()))
}

/// Only successful actual Init calls, successful peer completion and retained-input
/// rechecks create this capability. A refused initialization never becomes a trace.
pub(crate) struct CompletedReleaseInitPair {
    definition: ReleaseInitDefinition,
    header: super::PairReportHeader,
    case: Request,
    control: Request,
    case_observation: InitObservation,
    control_observation: InitObservation,
    snapshots: Vec<FileSnapshot>,
    fixtures: (FixtureCensus,FixtureCensus),
    source_root: PathBuf,
}

impl CompletedReleaseInitPair {
    pub(super) fn identities(&self) -> (&str,&str,&str) { (&self.definition.row,&self.case.id,&self.control.id) }

    pub(super) fn verify_inputs(&self) -> Result<(),String> {
        for snapshot in &self.snapshots { snapshot.verify()?; }
        self.fixtures.0.verify()?;
        self.fixtures.1.verify()?;
        let super::PairSources::ReleaseInit { execution_source_digest:recorded_source,.. } = &self.header.sources else {
            return Err("completed release-init token has the wrong source capability".into());
        };
        if execution_source_digest(&self.source_root)? != *recorded_source {
            return Err("current source tree changed during release Init".into());
        }
        Ok(())
    }

    pub(super) fn report_value(&self) -> Value {
        let side = |observation: &InitObservation, reply: &str, expected: &InitExpectation| json!({
            "mode":"init","status":"completed","peer_completion":"successful-exit",
            "request":observation.request,"reply":reply,"expected":expected });
        let member = |request: &Request, observation: &InitObservation, expectations: &InitExpectations, role| {
            let native = side(observation,&observation.native,&expectations.native);
            json!({"case":request.id,"role":role,"input":init_input(request),
                "baseline_expected":side(observation,&observation.oracle,&expectations.oracle),
                "baseline_observed":native,"mutated_observed":native,"fired_detector":null})
        };
        json!([{"schema":super::PAIR_REPORT_SCHEMA,"release_id":self.header.release_id,
            "release_manifest_digest":self.header.release_manifest_digest,"contrast_field":"/params/release",
            "subject":self.header.subject,"producer":self.header.producer,"qualification":self.header.qualification,
            "release_usage":self.header.release_usage,"sources":self.header.sources,"evidence_type":"boundary"},
            member(&self.case,&self.case_observation,&self.definition.case_expected,"unsafe-case"),
            member(&self.control,&self.control_observation,&self.definition.control_expected,"valid-control")])
    }
}

pub(crate) fn run_release_init(root: &Path, request_path: &Path, guard:&ReapingGuard<'_>) -> Result<super::runner::PairReportBinding,String> {
    guard.ensure_active()?;
    let root = root.canonicalize().map_err(|error| error.to_string())?;
    let compiled_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().map_err(|error| error.to_string())?;
    if root != compiled_root { return Err("unsupported execution root: release-init requires the actual compile-time source root".into()); }
    let (request_file,request_bytes) = FileSnapshot::capture_request(request_path)?;
    let request: ReleaseInitRequest = parse_strict(&request_bytes)?;
    if request.schema != "a2-matrix-release-init-request/1" || !(1..=60_000).contains(&request.timeout_ms) {
        return Err("release-init requires request schema /1 and timeout in 1..=60000 milliseconds".into());
    }
    check_absolute_directory(&request.evidence_root)?;
    let (pair_file,pair_bytes) = FileSnapshot::capture_bounded(&request.pair_definition,MAX_REQUEST_BYTES as u64)?;
    let relative_pair = pair_file.path.strip_prefix(&root).ok().and_then(Path::to_str)
        .ok_or("release-init pair must be in the selected repository")?.to_owned();
    if !super::safe_corpus_path(&relative_pair,"paired") { return Err("release-init pair must be registered in corpus/paired".into()); }
    let definition: ReleaseInitDefinition = parse_strict(&pair_bytes)?;
    if !pair_file.path.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.starts_with("a39-release-init-") && name.ends_with(".json")) {
        return Err("release-init pair filename must name its registered A39 capability".into());
    }
    if !super::safe_corpus_path(&definition.request_source,"matrix/release-init") { return Err("release-init request source is outside its registered corpus".into()); }
    let (registry_file,registry_bytes) = FileSnapshot::capture(&root.join("verification/corpus/matrix.json"))?;
    let (required_file,required_bytes) = FileSnapshot::capture(&root.join("verification/corpus/required.json"))?;
    let matrix: super::MatrixFile = parse_strict(&registry_bytes)?;
    let required: super::RequiredFile = parse_strict(&required_bytes)?;
    if !matrix.rows.iter().any(|row| row.id == definition.row) || !required.matrix.contains(&definition.row) {
        return Err("release-init pair names an unregistered row".into());
    }
    let (source_file,source_bytes) = FileSnapshot::capture_bounded(&root.join(&definition.request_source),2 * (V2_LIMITS.max_bytes as u64 + 1))?;
    let (case,control) = load_init_requests(&source_bytes,&definition)?;
    let fixtures = (FixtureCensus::capture(&request.evidence_root.join(init_reference(&case)?))?,
        FixtureCensus::capture(&request.evidence_root.join(init_reference(&control)?))?);
    let (source_digest,mut source_snapshots) = execution_sources(&root)?;
    let (adapter_file,_) = FileSnapshot::capture(&request.adapter_executable)?;
    let (oracle_file,_) = FileSnapshot::capture(&request.oracle_executable)?;
    let (driver_file,_) = FileSnapshot::capture(&std::env::current_exe().map_err(|error| error.to_string())?)?;
    super::runner::executable_digest(&adapter_file.path)?;
    super::runner::executable_digest(&oracle_file.path)?;
    if adapter_file.digest != driver_file.digest { return Err("release-init requires the selected adapter to be the executing driver's actual bytes".into()); }
    let deadline = InitDeadline(Instant::now() + Duration::from_millis(request.timeout_ms));
    let mut identity_peer = Peer::open_release(guard,&adapter_file.path,&["identity"],deadline.remaining()?,&request.evidence_root)?;
    let identity_result = (|| {
        identity_peer.timeout = deadline.remaining()?;
        let identity: AdapterIdentity = parse_strict(identity_peer.read()?.as_bytes())?;
        identity_peer.timeout = deadline.remaining()?;
        identity_peer.finish()?;
        deadline.remaining()?;
        if identity.schema != "a2-verification-identity/1" || identity.executable_blake3 != adapter_file.digest
            || identity.engine != a2_release::EngineDescriptor::current() {
            return Err("release-init adapter identity differs from its actual bytes or embedded engine".into());
        }
        Ok(identity)
    })();
    let identity = identity_result.map_err(|error| append_cleanup(error,&mut [&mut identity_peer]))?;
    adapter_file.verify()?;
    let mut adapter = Peer::open_release(guard,&adapter_file.path,&["call-stream"],deadline.remaining()?,&request.evidence_root)?;
    let oracle_timeout = deadline.remaining().map_err(|error| append_cleanup(error,&mut [&mut adapter]))?;
    let mut oracle = match Peer::open_release(guard,&oracle_file.path,&[],oracle_timeout,&request.evidence_root) {
        Ok(peer) => peer,
        Err(error) => return Err(append_cleanup(error,&mut [&mut adapter])),
    };
    let observations = (|| {
        let case_observation = observe_init(&mut adapter,&mut oracle,&case,&definition.case_expected,&deadline)?;
        let control_observation = observe_init(&mut adapter,&mut oracle,&control,&definition.control_expected,&deadline)?;
        adapter.timeout = deadline.remaining()?;
        adapter.finish()?;
        oracle.timeout = deadline.remaining()?;
        oracle.finish()?;
        deadline.remaining()?;
        Ok((case_observation,control_observation))
    })();
    let (case_observation,control_observation) = observations.map_err(|error| append_cleanup(error,&mut [&mut adapter,&mut oracle]))?;
    fixtures.0.verify()?;
    fixtures.1.verify()?;
    let inspected_control = a2_release::inspect(&fixtures.1.path).map_err(|error| format!("accepted control input: {error}"))?;
    let pinned = super::PinnedRelease::from_inspected(&inspected_control);
    let control_record = validate_init_answer(&control,&control_observation.native,&InitExpectation::Applied,"rust-adapter")?;
    if init_projection_pin(&control_record)? != (pinned.release_id.hex(),pinned.manifest_digest.hex()) {
        return Err("Applied control projection does not identify its actual inspected fixture".into());
    }
    let header = super::PairReportHeader {
        release_id:pinned.release_id.hex(),release_manifest_digest:pinned.manifest_digest.hex(),contrast_field:"/params/release".into(),
        subject:super::PairExecutionSubject::AdapterLinked { adapter_executable_digest:adapter_file.digest.clone(),
            oracle_executable_digest:oracle_file.digest.clone(),driver_digest:driver_file.digest.clone(),engine:identity.engine },
        producer:super::PairProducer::CapturedReleaseInit,qualification:super::PairQualification::DevelopmentalUnqualified,
        release_usage:super::PairReleaseUsage::InspectedInitFixtures,
        sources:super::PairSources::ReleaseInit {
            request_path:request_file.path.to_str().ok_or("request path is not UTF-8")?.into(),request_digest:request_file.digest.clone(),
            pair_definition_path:relative_pair,pair_definition_digest:pair_file.digest.clone(),
            request_source_path:definition.request_source.clone(),request_source_digest:source_file.digest.clone(),
            evidence_root:request.evidence_root.to_str().ok_or("evidence root is not UTF-8")?.into(),
            case_fixture:super::InitFixtureBinding { reference:init_reference(&case)?.into(),census_digest:fixtures.0.digest.clone() },
            control_fixture:super::InitFixtureBinding { reference:init_reference(&control)?.into(),census_digest:fixtures.1.digest.clone() },
            execution_source_digest:source_digest },evidence:super::PairEvidenceKind::Boundary,
    };
    source_snapshots.extend([request_file,pair_file,registry_file,required_file,source_file,adapter_file,oracle_file,driver_file]);
    let completed = CompletedReleaseInitPair { definition,header,case,control,case_observation,control_observation,
        snapshots:source_snapshots,fixtures,source_root:root.clone() };
    completed.verify_inputs()?;
    guard.ensure_active()?;
    super::runner::write_release_init_report(&root,&completed)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CapturedInit {
    mode: String,
    status: String,
    peer_completion: String,
    request: String,
    reply: String,
    expected: InitExpectation,
}

fn captured_init(id: &str, input: &super::StrictValue, observation: &super::StrictValue,
    implementation: &str) -> Result<(Request,Record,InitExpectation),String> {
    let captured: CapturedInit = serde_json::from_value(super::runner::json_value(observation)).map_err(|error| error.to_string())?;
    if captured.mode != "init" || captured.status != "completed" || captured.peer_completion != "successful-exit" {
        return Err("captured initialization did not complete its real peer lifecycle".into());
    }
    let request = wire2::parse_request(&captured.request,|domain| domain == "release").map_err(|error| format!("captured init: {error:?}"))?;
    if wire2::encode_request(&request) != captured.request || request.id != id
        || init_input(&request) != super::runner::json_value(input) {
        return Err("captured Init does not bind its exact request ID and input".into());
    }
    let record = validate_init_answer(&request,&captured.reply,&captured.expected,implementation)?;
    Ok((request,record,captured.expected))
}

pub(super) fn validate_captured_init_pair(report: &super::PairReport) -> Result<(),String> {
    if report.cases.len() != 2 { return Err("release-init evidence must contain exactly two completed initializations".into()); }
    let mut case_request = None;
    let mut control_request = None;
    for (id,member) in &report.cases {
        let (request,native,native_expected) = captured_init(id,&member.input,&member.baseline_observed,"rust-adapter")?;
        let (oracle_request,oracle,oracle_expected) = captured_init(id,&member.input,&member.baseline_expected,"lean-oracle")?;
        if member.mutated_observed != member.baseline_observed || member.fired_detector.is_some()
            || wire2::encode_request(&request) != wire2::encode_request(&oracle_request)
            || native_expected != oracle_expected || wire2::comparable(&native) != wire2::comparable(&oracle) {
            return Err("captured init pair has different expectations, requests, outcomes or an unexecuted variant".into());
        }
        match (&member.role,&native_expected) {
            (super::PairRole::UnsafeCase,InitExpectation::Refused { class }) if !class.trim().is_empty() && case_request.is_none() => case_request = Some(request),
            (super::PairRole::ValidControl,InitExpectation::Applied) if control_request.is_none() => {
                if init_projection_pin(&native)? != (report.header.release_id.clone(),report.header.release_manifest_digest.clone()) {
                    return Err("init report header does not identify only the accepted control projection".into());
                }
                control_request = Some(request);
            }
            _ => return Err("release-init pair requires a named refusal case and one Applied control".into()),
        }
    }
    let case = case_request.ok_or("release-init report omitted refusal case")?;
    let control = control_request.ok_or("release-init report omitted Applied control")?;
    if case.profile != control.profile { return Err("release-init member profiles differ".into()); }
    let super::PairSources::ReleaseInit { case_fixture,control_fixture,.. } = &report.header.sources else {
        return Err("release-init report has a different source capability".into());
    };
    if case_fixture.reference != init_reference(&case)? || control_fixture.reference != init_reference(&control)? {
        return Err("release-init fixtures do not bind the actual member inputs".into());
    }
    let case_input = serde_json::from_value(init_input(&case)).map_err(|error| error.to_string())?;
    let control_input = serde_json::from_value(init_input(&control)).map_err(|error| error.to_string())?;
    if !super::inputs_differ_only_at(&case_input,&control_input,"/params/release") {
        return Err("release-init pair does not have exactly the fixture-reference contrast".into());
    }
    Ok(())
}

pub(super) fn validate_init_sources(root: &Path, report: &super::PairReport) -> Result<(),String> {
    let super::PairSources::ReleaseInit { request_path,request_digest,pair_definition_path,pair_definition_digest,
        request_source_path,request_source_digest,evidence_root,case_fixture,control_fixture,execution_source_digest:recorded_source } = &report.header.sources else { return Ok(()); };
    validate_captured_init_pair(report)?;
    let (request_snapshot,request_bytes) = FileSnapshot::capture_request(Path::new(request_path))?;
    let request: ReleaseInitRequest = parse_strict(&request_bytes)?;
    let (pair_snapshot,pair_bytes) = FileSnapshot::capture_bounded(&root.join(pair_definition_path),MAX_REQUEST_BYTES as u64)?;
    let definition: ReleaseInitDefinition = parse_strict(&pair_bytes)?;
    let (source_snapshot,source_bytes) = FileSnapshot::capture_bounded(&root.join(request_source_path),2 * (V2_LIMITS.max_bytes as u64 + 1))?;
    if request_snapshot.digest != *request_digest || pair_snapshot.digest != *pair_definition_digest
        || source_snapshot.digest != *request_source_digest || definition.request_source != *request_source_path
        || request.schema != "a2-matrix-release-init-request/1" || !(1..=60_000).contains(&request.timeout_ms)
        || request.pair_definition != root.join(pair_definition_path) || request.evidence_root != Path::new(evidence_root)
        || execution_source_digest(root)? != *recorded_source {
        return Err("release-init request, registered source or current tree differs from captured inputs".into());
    }
    let super::PairExecutionSubject::AdapterLinked { adapter_executable_digest,oracle_executable_digest,.. } = &report.header.subject else {
        return Err("release-init source has an incompatible execution subject".into());
    };
    if super::runner::executable_digest(&request.adapter_executable)? != *adapter_executable_digest
        || super::runner::executable_digest(&request.oracle_executable)? != *oracle_executable_digest {
        return Err("release-init selected executable bytes changed".into());
    }
    let (case,control) = load_init_requests(&source_bytes,&definition)?;
    for (request,expected,role,binding) in [(&case,&definition.case_expected,super::PairRole::UnsafeCase,case_fixture),
        (&control,&definition.control_expected,super::PairRole::ValidControl,control_fixture)] {
        let member = report.cases.get(&request.id).ok_or("registered init ID is absent from captured report")?;
        let (_,_,native_expected) = captured_init(&request.id,&member.input,&member.baseline_observed,"rust-adapter")?;
        let (_,_,oracle_expected) = captured_init(&request.id,&member.input,&member.baseline_expected,"lean-oracle")?;
        if member.role != role || super::runner::json_value(&member.input) != init_input(request)
            || native_expected != expected.native || oracle_expected != expected.oracle
            || binding.reference != init_reference(request)?
            || FixtureCensus::capture(&Path::new(evidence_root).join(&binding.reference))?.digest != binding.census_digest {
            return Err("release-init captured member or retained fixture census differs from its registered source".into());
        }
    }
    let control_release = a2_release::inspect(&Path::new(evidence_root).join(&control_fixture.reference)).map_err(|error| error.to_string())?;
    if control_release.id().hex() != report.header.release_id || control_release.manifest_digest().hex() != report.header.release_manifest_digest {
        return Err("release-init header no longer identifies the accepted retained control".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::Profile;

    fn request() -> Request {
        Request { id: "boundary.s1".into(), profile: Profile::ReferenceV1, domain: "synthetic-counter".into(),
            body: Body::Transition {
                pre: Json::Obj(vec![("schema".into(), Json::Str("counter/1".into()))]),
                input: Json::Obj(vec![("increment".into(), Json::Obj(vec![]))]), random: vec![],
            } }
    }

    fn record(request: &Request, result: ResultClass) -> Record {
        let (pre,input) = match &request.body {
            Body::Transition { pre, input, .. } => (pre.clone(),input.clone()),
            Body::Validate { state } => (state.clone(),Json::Null),
            _ => unreachable!(),
        };
        let post = if matches!(request.body,Body::Validate { .. }) || matches!(result, ResultClass::Unsupported(_) | ResultClass::IntegrityFailure(_)) { Json::Null } else { pre.clone() };
        Record { kind: request.kind(), id: request.id.clone(), profile: request.profile,
            implementation: "harness".into(), domain: request.domain.clone(), pre,
            input, result, events: vec![], random: vec![], post }
    }

    #[test]
    fn matrix_boundary_matched_failures_cannot_be_completed_observations() {
        let request = request();
        for result in [ResultClass::Unsupported("missing".into()), ResultClass::IntegrityFailure("overflow".into())] {
            let line = wire2::encode_record(&record(&request, result));
            assert!(wire2::parse_reply(&line).is_ok());
            assert!(parse_answer(&request, &line).is_err());
        }
    }

    #[test]
    fn matrix_boundary_refusal_requires_unchanged_state() {
        let request = request();
        let mut answer = record(&request, ResultClass::Refused("invalid".into()));
        assert!(parse_answer(&request, &wire2::encode_record(&answer)).is_ok());
        answer.post = Json::Null;
        assert!(parse_answer(&request, &wire2::encode_record(&answer)).is_err());
    }

    #[test]
    fn matrix_boundary_reply_identity_is_exact() {
        let request = request();
        let mut answer = record(&request, ResultClass::Applied(Json::Obj(vec![])));
        answer.id = "other.s1".into();
        assert!(parse_answer(&request, &wire2::encode_record(&answer)).is_err());
    }

    #[test]
    fn matrix_boundary_request_rejects_claimed_producer_and_missing_identity() {
        let value = json!({"schema":"a2-matrix-boundary-request/1","pair_definition":"/pair",
            "adapter_executable":"/adapter","oracle_executable":"/oracle","release_directory":"/release","timeout_ms":100});
        assert!(parse_strict::<BoundaryRequest>(&serde_json::to_vec(&value).unwrap()).is_ok());
        let mut forged = value.clone();
        forged["producer"] = json!("captured-wire-boundary");
        assert!(parse_strict::<BoundaryRequest>(&serde_json::to_vec(&forged).unwrap()).is_err());
        let mut missing = value;
        missing.as_object_mut().unwrap().remove("oracle_executable");
        assert!(parse_strict::<BoundaryRequest>(&serde_json::to_vec(&missing).unwrap()).is_err());
        assert!(parse_strict::<BoundaryRequest>(br#"{"schema":"x","schema":"x"}"#).is_err());
    }

    #[test]
    fn matrix_boundary_canonical_pair_has_one_nominal_leaf_contrast() {
        let source = include_str!("../../corpus/time/literal.jsonl");
        let definition = PairDefinition { schema:"a2-r8-paired-operation-inputs/2".into(), row:"A13".into(),
            trace_source:"verification/corpus/time/literal.jsonl".into(), case:"t-bounded-one".into(),
            control:"t-bounded-zero".into(), contrast_field:"/steps/0/input/advance-bounded/budget".into(),
            scope:"harness canonical pair loading only".into() };
        let pair = load_pair_cases(source.as_bytes(), &definition).unwrap();
        assert_eq!(pair.0.steps.len(), 1);
        let mut missing = definition;
        missing.control = "missing".into();
        assert!(load_pair_cases(source.as_bytes(), &missing).is_err());
        missing.control = "t-run-until-alone".into();
        assert!(load_pair_cases(source.as_bytes(), &missing).is_err());
        missing.schema = "a2-r8-paired-operation-inputs/1".into();
        assert!(load_pair_cases(source.as_bytes(), &missing).is_err());
    }

    #[test]
    fn matrix_boundary_harness_ipc_requires_answer_and_successful_exit() {
        let invocation=crate::child_group::InvocationOwner::new(Duration::from_secs(1));
        let guard=ReapingGuard::test_guard(&invocation);
        let request = request();
        let line = wire2::encode_record(&record(&request, ResultClass::Refused("invalid".into())));
        let script = format!("IFS= read -r request; printf '%s\\n' '{line}'; exit 0");
        let mut peer = Peer::open(&guard,Path::new("/bin/sh"), &["-c", &script], Duration::from_secs(1)).unwrap();
        assert!(matches!(peer.ask(&request).unwrap().result, ResultClass::Refused(_)));
        peer.finish().unwrap();
        let script = format!("IFS= read -r request; printf '%s\\n' '{line}'; exit 7");
        let mut failed = Peer::open(&guard,Path::new("/bin/sh"), &["-c", &script], Duration::from_secs(1)).unwrap();
        failed.ask(&request).unwrap();
        assert!(failed.finish().is_err());
    }

    #[test]
    fn matrix_boundary_harness_ipc_timeout_cannot_complete() {
        let invocation=crate::child_group::InvocationOwner::new(Duration::from_secs(1));
        let guard=ReapingGuard::test_guard(&invocation);
        let script = "IFS= read -r request; IFS= read -r never_delivered";
        let mut peer = Peer::open(&guard,Path::new("/bin/sh"), &["-c", script], Duration::from_millis(25)).unwrap();
        assert!(peer.ask(&request()).is_err());
        peer.stop_group().unwrap();
        assert!(!peer.child.as_mut().unwrap().wait().unwrap().success());
        peer.requests.take();
        peer.join_workers().unwrap();
    }

    fn assert_surrogate_survives_completed_peer(completed: Peer<'_>) {
        let invocation=crate::child_group::InvocationOwner::new(Duration::from_secs(1));
        let guard=ReapingGuard::test_guard(&invocation);
        let mut surrogate = Peer::open(&guard,Path::new("/bin/sh"),
            &["-c","IFS= read -r probe; printf '%s\\n' still-owned; IFS= read -r eof"],Duration::from_secs(1)).unwrap();
        // A completed peer no longer owns a reservation or any raw group number.
        // The separately owned live surrogate still witnesses repeated Drop cleanup.
        assert!(matches!(completed.cleanup,PeerCleanup::Cleaned { .. }));
        drop(completed);
        surrogate.requests.as_ref().unwrap().send("probe".into()).unwrap();
        let reply = surrogate.read();
        assert_eq!(reply.unwrap(),"still-owned","completed peer must not signal a later owned group");
        surrogate.abort().unwrap();
    }

    #[test]
    fn matrix_peer_lifecycle_finished_identity_cannot_signal_a_reused_test_group_on_drop() {
        let invocation=crate::child_group::InvocationOwner::new(Duration::from_secs(1));
        let guard=ReapingGuard::test_guard(&invocation);
        let mut identity = Peer::open(&guard,Path::new("/bin/sh"),&["-c","printf '%s\\n' identity"],Duration::from_secs(1)).unwrap();
        assert_eq!(identity.read().unwrap(),"identity");
        identity.finish().unwrap();
        assert_surrogate_survives_completed_peer(identity);
    }

    #[test]
    fn matrix_peer_lifecycle_explicit_abort_cannot_signal_a_reused_test_group_on_drop() {
        let invocation=crate::child_group::InvocationOwner::new(Duration::from_secs(1));
        let guard=ReapingGuard::test_guard(&invocation);
        let mut stopped = Peer::open(&guard,Path::new("/bin/sh"),&["-c","IFS= read -r blocked"],Duration::from_secs(1)).unwrap();
        stopped.abort().unwrap();
        stopped.abort().unwrap();
        assert_surrogate_survives_completed_peer(stopped);
    }

    #[test]
    fn matrix_peer_lifecycle_worker_failure_keeps_its_error_without_a_second_group_signal() {
        let invocation=crate::child_group::InvocationOwner::new(Duration::from_secs(1));
        let guard=ReapingGuard::test_guard(&invocation);
        let mut failed = Peer::open(&guard,Path::new("/bin/sh"),&["-c","printf partial"],Duration::from_secs(1)).unwrap();
        assert!(failed.read().is_err());
        let failure = failed.abort().unwrap_err();
        assert_eq!(failed.abort().unwrap_err(),failure,"repeated cleanup must retain the observed worker error");
        assert_surrogate_survives_completed_peer(failed);
    }

    #[test]
    fn matrix_peer_lifecycle_nonzero_finish_cleans_up_without_retaining_group_authority() {
        let invocation=crate::child_group::InvocationOwner::new(Duration::from_secs(1));
        let guard=ReapingGuard::test_guard(&invocation);
        let mut failed = Peer::open(&guard,Path::new("/bin/sh"),&["-c","printf '%s\\n' reply; exit 7"],Duration::from_secs(1)).unwrap();
        assert_eq!(failed.read().unwrap(),"reply");
        assert!(failed.finish().unwrap_err().contains("peer exited with"));
        assert_eq!(failed.child.as_mut().unwrap().try_wait().unwrap().unwrap().code(),Some(7));
        failed.abort().unwrap();
        assert_surrogate_survives_completed_peer(failed);
    }

    #[test]
    fn matrix_peer_lifecycle_finish_timeout_terminates_and_reaps_without_a_second_group_signal() {
        let invocation=crate::child_group::InvocationOwner::new(Duration::from_secs(1));
        let guard=ReapingGuard::test_guard(&invocation);
        let mut stalled = Peer::open(&guard,Path::new("/bin/sh"),&["-c","while :; do :; done"],Duration::from_millis(25)).unwrap();
        // Execution timeout and cleanup budget are different contracts. Leave a
        // bounded cleanup interval to observe the killed child under host load.
        stalled.cleanup_timeout=Duration::from_secs(1);
        assert!(stalled.finish().unwrap_err().contains("before the deadline"));
        assert!(!stalled.child.as_mut().unwrap().try_wait().unwrap().unwrap().success());
        stalled.abort().unwrap();
        assert_surrogate_survives_completed_peer(stalled);
    }

    #[test]
    fn matrix_peer_lifecycle_exited_wrapper_still_stops_its_pipe_descendant() {
        let mut invocation=crate::child_group::InvocationOwner::new(Duration::from_secs(1));
        let guard=ReapingGuard::test_guard(&invocation);
        let mut peer=Peer::open(&guard,Path::new("/bin/sh"),
            &["-c","printf '%s\\n' identity; /bin/sh -c 'while :; do :; done' & exit 0"],Duration::from_secs(1)).unwrap();
        assert_eq!(peer.read().unwrap(),"identity");
        peer.finish().unwrap();
        assert!(peer.reader.is_none() && peer.writer.is_none());
        drop(peer);
        drop(guard);
        invocation.shutdown().unwrap();
    }

    #[test]
    fn matrix_peer_lifecycle_pending_worker_stays_owned_after_error_presentation() {
        let mut invocation=crate::child_group::InvocationOwner::new(Duration::from_millis(20));
        let guard=ReapingGuard::test_guard(&invocation);
        let mut peer=Peer::open(&guard,Path::new("/bin/sh"),&["-c","exit 0"],Duration::from_secs(1)).unwrap();
        peer.finish().unwrap();
        let (release,wait)=mpsc::channel();
        peer.reader=Some(std::thread::spawn(move || {
            wait.recv().unwrap();
            Err("owned pending worker terminal error".into())
        }));
        peer.cleanup_timeout=Duration::from_millis(10);
        let presented=peer.join_workers().unwrap_err();
        assert!(presented.contains("pipe worker did not stop"));
        drop(peer);
        assert!(guard.ensure_active().is_err());
        drop(guard);
        assert!(invocation.shutdown().is_err());
        release.send(()).unwrap();
        let error=invocation.shutdown().unwrap_err();
        assert!(error.contains("owned pending worker terminal error"));
    }

    #[test]
    fn matrix_peer_lifecycle_drop_retains_a_joined_reader_failure() {
        let mut invocation=crate::child_group::InvocationOwner::new(Duration::from_secs(1));
        let guard=ReapingGuard::test_guard(&invocation);
        let peer=Peer::open(&guard,Path::new("/bin/sh"),&["-c","printf partial"],Duration::from_secs(1)).unwrap();
        let primary=peer.read().unwrap_err();
        assert!(primary.contains("unterminated"));
        drop(peer);
        assert!(guard.ensure_active().is_err());
        drop(guard);
        let cleanup=invocation.shutdown().unwrap_err();
        assert!(cleanup.contains("unterminated"),"Drop must retain the joined worker's cleanup failure");
    }

    fn surplus_stdout_cannot_complete(request: Request, result: ResultClass, suffix: &str) {
        let invocation=crate::child_group::InvocationOwner::new(Duration::from_secs(1));
        let guard=ReapingGuard::test_guard(&invocation);
        let expected = wire2::encode_record(&record(&request, result));
        let script = format!("printf '%s\\n' '{expected}'; printf '%s' '{suffix}'");
        let mut peer = Peer::open(&guard,Path::new("/bin/sh"), &["-c", &script], Duration::from_secs(1)).unwrap();
        // Waiting before consuming the expected reply deterministically fills the
        // bounded queue before the reader sees the surplus output. The owner still
        // joins the worker and observes its terminal result in finish.
        let deadline = Instant::now() + Duration::from_secs(1);
        while !peer.reader.as_ref().unwrap().is_finished() {
            assert!(Instant::now() < deadline,"reader must observe surplus output");
            std::thread::yield_now();
        }
        assert!(parse_answer(&request,&peer.read().unwrap()).is_ok());
        assert!(peer.finish().is_err(),"surplus stdout must never become clean completion");
    }

    #[test]
    fn matrix_boundary_harness_extra_stdout_record_cannot_finish_successfully() {
        surplus_stdout_cannot_complete(request(),ResultClass::Refused("invalid".into()),"extra-record\n");
    }

    #[test]
    fn matrix_boundary_harness_truncated_stdout_record_cannot_finish_successfully() {
        surplus_stdout_cannot_complete(request(),ResultClass::Refused("invalid".into()),"partial-record");
    }

    #[test]
    fn matrix_boundary_harness_final_validation_with_extra_record_cannot_finish_successfully() {
        let mut request = request();
        let Body::Transition { pre, .. } = request.body else { unreachable!() };
        request.body = Body::Validate { state:pre };
        surplus_stdout_cannot_complete(request,ResultClass::Applied(Json::Obj(vec![])),"extra-record\n");
    }

    #[test]
    fn matrix_boundary_request_capture_and_recheck_enforce_the_same_bound() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        let scratch = root.join(".work/tmp");
        std::fs::create_dir_all(&scratch).unwrap();
        let path = scratch.join(format!("boundary-request-cap-{}",std::process::id()));
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&path).unwrap();
        file.write_all(&vec![b' ';MAX_REQUEST_BYTES]).unwrap();
        let (snapshot,bytes) = FileSnapshot::capture_request(&path).unwrap();
        assert_eq!(bytes.len(),MAX_REQUEST_BYTES);
        snapshot.verify().unwrap();
        file.write_all(b" ").unwrap();
        let failure = snapshot.verify().unwrap_err();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(failure,"boundary request exceeds 64 KiB");
    }

    fn init_request() -> Request {
        Request { id:"harness-release-case".into(),profile:crate::profiles::Profile::ReferenceV1,
            domain:"release".into(),body:Body::Init { params:Json::Obj(vec![
                ("release".into(),Json::Str("release/harness-case".into())),
                ("schema".into(),Json::Str("release.params/1".into()))]) } }
    }

    fn init_record(request: &Request, result: ResultClass, post: Json) -> Record {
        let Body::Init { params } = &request.body else { unreachable!() };
        Record { kind:wire2::Kind::Init,id:request.id.clone(),profile:request.profile,
            implementation:"rust-adapter".into(),domain:"release".into(),pre:Json::Null,
            input:params.clone(),result,events:vec![],random:vec![],post }
    }

    #[test]
    fn matrix_release_init_retains_named_refusal_and_applied_control() {
        let request = init_request();
        let refused = init_record(&request,ResultClass::Refused("invalid-json-manifest".into()),Json::Null);
        assert!(validate_init_answer(&request,&wire2::encode_record(&refused),
            &InitExpectation::Refused { class:"invalid-json-manifest".into() },"rust-adapter").is_ok());
        let applied = init_record(&request,ResultClass::Applied(Json::Obj(vec![])),
            Json::Obj(vec![("schema".into(),Json::Str("release/1".into()))]));
        assert!(validate_init_answer(&request,&wire2::encode_record(&applied),
            &InitExpectation::Applied,"rust-adapter").is_ok());
    }

    #[test]
    fn matrix_release_init_rejects_matched_diagnostics_and_wrong_outcomes() {
        let request = init_request();
        for result in [ResultClass::Yielded,ResultClass::Ended,ResultClass::Unsupported("feature".into()),
            ResultClass::IntegrityFailure("panic".into()),ResultClass::Refused("other".into())] {
            let answer = init_record(&request,result,Json::Null);
            assert!(validate_init_answer(&request,&wire2::encode_record(&answer),
                &InitExpectation::Applied,"rust-adapter").is_err());
        }
        let refused = init_record(&request,ResultClass::Refused("invalid-json-manifest".into()),Json::Obj(vec![]));
        assert!(validate_init_answer(&request,&wire2::encode_record(&refused),
            &InitExpectation::Refused { class:"invalid-json-manifest".into() },"rust-adapter").is_err());
        let accepted = init_record(&request,ResultClass::Applied(Json::Obj(vec![])),Json::Null);
        assert!(validate_init_answer(&request,&wire2::encode_record(&accepted),&InitExpectation::Applied,"rust-adapter").is_err());
        let unexpected_acceptance = init_record(&request,ResultClass::Applied(Json::Obj(vec![])),
            Json::Obj(vec![("schema".into(),Json::Str("release/1".into()))]));
        assert!(validate_init_answer(&request,&wire2::encode_record(&unexpected_acceptance),
            &InitExpectation::Refused { class:"invalid-json-manifest".into() },"rust-adapter").is_err());
    }

    #[test]
    fn matrix_release_init_reply_binds_exact_id_domain_input_and_null_pre_without_effects() {
        let request = init_request();
        let expected = InitExpectation::Refused { class:"invalid-json-manifest".into() };
        let answer = init_record(&request,ResultClass::Refused("invalid-json-manifest".into()),Json::Null);
        let mut malformed = Vec::new();
        let mut wrong = answer.clone(); wrong.id = "other".into(); malformed.push(wrong);
        let mut wrong = answer.clone(); wrong.domain = "time".into(); malformed.push(wrong);
        let mut wrong = answer.clone(); wrong.implementation = "other-peer".into(); malformed.push(wrong);
        let mut wrong = answer.clone(); wrong.input = Json::Null; malformed.push(wrong);
        let mut wrong = answer.clone(); wrong.pre = Json::Obj(vec![]); malformed.push(wrong);
        let mut wrong = answer; wrong.events.push(Json::Obj(vec![])); malformed.push(wrong);
        for answer in malformed {
            assert!(validate_init_answer(&request,&wire2::encode_record(&answer),&expected,"rust-adapter").is_err());
        }
        assert!(validate_init_answer(&request,"{",&expected,"rust-adapter").is_err());
    }

    #[test]
    fn matrix_release_init_observation_cannot_make_trace_fields_or_incomplete_peer_successful() {
        let request = init_request();
        let input = serde_json::from_value(init_input(&request)).unwrap();
        let answer = init_record(&request,ResultClass::Refused("invalid-json-manifest".into()),Json::Null);
        let valid = json!({"mode":"init","status":"completed","peer_completion":"successful-exit",
            "request":wire2::encode_request(&request),"reply":wire2::encode_record(&answer),
            "expected":{"kind":"refused","class":"invalid-json-manifest"}});
        let strict = |value: Value| serde_json::from_value::<super::super::StrictValue>(value).unwrap();
        assert!(captured_init(&request.id,&input,&strict(valid.clone()),"rust-adapter").is_ok());
        for (key,value) in [("mode",json!("trace")),("status",json!("incomplete")),
            ("peer_completion",json!("timeout")),("steps_completed",json!(0))] {
            let mut malformed = valid.clone(); malformed[key] = value;
            assert!(captured_init(&request.id,&input,&strict(malformed),"rust-adapter").is_err());
        }
    }

    #[test]
    fn matrix_release_init_header_has_a_closed_unqualified_capability_and_rejects_old_formats() {
        let header = json!({"schema":super::super::PAIR_REPORT_SCHEMA,"release_id":"a".repeat(64),
            "release_manifest_digest":"b".repeat(64),"contrast_field":"/params/release","evidence_type":"boundary",
            "subject":{"kind":"adapter-linked","adapter_executable_digest":"c".repeat(64),
                "oracle_executable_digest":"d".repeat(64),"driver_digest":"c".repeat(64),"engine":a2_release::EngineDescriptor::current()},
            "producer":"captured-release-init","qualification":"developmental-unqualified","release_usage":"inspected-init-fixtures",
            "sources":{"kind":"release-init","request_path":"/request","request_digest":"e".repeat(64),
                "pair_definition_path":"verification/corpus/paired/a39-release-init-harness.json","pair_definition_digest":"f".repeat(64),
                "request_source_path":"verification/corpus/matrix/release-init/harness.jsonl","request_source_digest":"1".repeat(64),
                "evidence_root":"/retained","case_fixture":{"reference":"release/harness-case","census_digest":"2".repeat(64)},
                "control_fixture":{"reference":"release/harness-control","census_digest":"3".repeat(64)},"execution_source_digest":"4".repeat(64)}});
        let parse = |value: Value| {
            let super::super::StrictValue::Object(fields) = serde_json::from_value(value).unwrap() else { unreachable!() };
            super::super::parse_pair_header(fields)
        };
        assert!(parse(header.clone()).is_ok());
        for (key,value) in [("schema",json!("a2-matrix-pair/4")),("schema",json!("a2-matrix-pair/3")),
            ("producer",json!("supplied-observations")),("producer",json!("captured-wire-boundary")),
            ("release_usage",json!("executed-server-artifact")),("qualification",json!("qualified")),
            ("contrast_field",json!("/params/other"))] {
            let mut invalid = header.clone(); invalid[key] = value;
            assert!(parse(invalid).is_err());
        }
    }

    struct InitScratch(PathBuf);

    impl InitScratch {
        fn new() -> Self {
            static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
            std::fs::create_dir_all(root.join(".work/tmp")).unwrap();
            let path = root.join(".work/tmp").join(format!("matrix-release-init-{}-{}",std::process::id(),
                NEXT.fetch_add(1,std::sync::atomic::Ordering::Relaxed)));
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for InitScratch {
        fn drop(&mut self) { std::fs::remove_dir_all(&self.0).unwrap(); }
    }

    fn init_definition() -> ReleaseInitDefinition {
        ReleaseInitDefinition { schema:"a2-r8-paired-release-init-inputs/1".into(),row:"A39".into(),
            request_source:"verification/corpus/matrix/release-init/harness.jsonl".into(),
            case:"harness-release-case".into(),control:"harness-release-control".into(),
            contrast_field:"/params/release".into(),scope:"harness fixture-reference contrast".into(),
            case_expected:InitExpectations { native:InitExpectation::Refused { class:"invalid-json-manifest".into() },
                oracle:InitExpectation::Refused { class:"invalid-json-manifest".into() } },
            control_expected:InitExpectations { native:InitExpectation::Applied,oracle:InitExpectation::Applied } }
    }

    fn init_control() -> Request {
        let mut control = init_request();
        control.id = "harness-release-control".into();
        let Body::Init { params:Json::Obj(params) } = &mut control.body else { unreachable!() };
        params[0].1 = Json::Str("release/harness-control".into());
        control
    }

    #[test]
    fn matrix_release_init_source_is_exactly_two_registered_reference_contrasts() {
        let mut definition = init_definition();
        let bytes = format!("{}\n{}\n",wire2::encode_request(&init_request()),wire2::encode_request(&init_control()));
        assert!(load_init_requests(bytes.as_bytes(),&definition).is_ok());
        for bad in [format!("{bytes}\n"),format!("{bytes}{}\n",wire2::encode_request(&init_control())),bytes.replace('\n',"\r\n"),bytes.trim_end().to_owned()] {
            assert!(load_init_requests(bad.as_bytes(),&definition).is_err());
        }
        definition.case_expected.oracle = InitExpectation::Refused { class:"other-class".into() };
        assert!(load_init_requests(bytes.as_bytes(),&definition).is_err());
        definition = init_definition();
        definition.control_expected.native = InitExpectation::Refused { class:"invalid-json-manifest".into() };
        assert!(load_init_requests(bytes.as_bytes(),&definition).is_err());
        definition = init_definition();
        definition.row = "A40".into();
        assert!(load_init_requests(bytes.as_bytes(),&definition).is_err());
    }

    #[test]
    fn matrix_release_init_census_preserves_malformed_missing_and_extra_files_and_rejects_drift() {
        let scratch = InitScratch::new();
        let manifest = scratch.0.join("release.json");
        std::fs::write(&manifest,b"{").unwrap();
        let malformed = FixtureCensus::capture(&scratch.0).unwrap();
        assert_eq!(malformed.files.len(),1);
        assert!(a2_release::inspect(&scratch.0).is_err(),"capture must leave malformed bytes for the real loader");
        malformed.verify().unwrap();
        std::fs::write(scratch.0.join("undeclared.bin"),b"extra").unwrap();
        assert!(malformed.verify().is_err());
        let extra = FixtureCensus::capture(&scratch.0).unwrap();
        assert_eq!(extra.files.len(),2);
        std::fs::remove_file(&manifest).unwrap();
        assert!(extra.verify().is_err());
        let missing = FixtureCensus::capture(&scratch.0).unwrap();
        assert_eq!(missing.files.len(),1);
        std::fs::write(scratch.0.join("replacement"),b"extra").unwrap();
        std::fs::rename(scratch.0.join("replacement"),scratch.0.join("undeclared.bin")).unwrap();
        assert!(missing.verify().is_err(),"same bytes in a replaced inode must invalidate capture");
        let replaced = FixtureCensus::capture(&scratch.0).unwrap();
        std::fs::write(scratch.0.join("undeclared.bin"),b"changed").unwrap();
        assert!(replaced.verify().is_err());
    }

    #[test]
    fn matrix_release_init_census_rejects_nested_links_and_oversize_before_reading() {
        let scratch = InitScratch::new();
        let path = scratch.0.join("release.json");
        let file = std::fs::File::create(&path).unwrap();
        file.set_len(a2_release::MAX_MANIFEST_BYTES + 1).unwrap();
        assert!(FixtureCensus::capture(&scratch.0).is_err());
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        assert!(FixtureCensus::capture(&scratch.0).is_err());
        std::fs::remove_dir(&path).unwrap();
        std::os::unix::fs::symlink("missing",&path).unwrap();
        assert!(FixtureCensus::capture(&scratch.0).is_err());
    }

    #[test]
    fn matrix_release_init_harness_real_ipc_uses_explicit_root_and_only_two_init_calls() {
        let scratch = InitScratch::new();
        std::fs::write(scratch.0.join("release.json"),b"{").unwrap();
        let census = FixtureCensus::capture(&scratch.0).unwrap();
        let case = init_request();
        let control = init_control();
        let definition = init_definition();
        let script = |implementation: &str| {
            let mut refusal = init_record(&case,ResultClass::Refused("invalid-json-manifest".into()),Json::Null);
            refusal.implementation = implementation.into();
            let mut accepted = init_record(&control,ResultClass::Applied(Json::Obj(vec![])),Json::Obj(vec![("schema".into(),Json::Str("release/1".into()))]));
            accepted.implementation = implementation.into();
            format!("test \"$A2_EVIDENCE_ROOT\" = {root:?} || exit 41; test -z \"${{A2_CARDINAL+x}}\" || exit 42; IFS= read -r first; test \"$first\" = '{first}' || exit 43; printf '%s\\n' '{refusal}'; IFS= read -r second; test \"$second\" = '{second}' || exit 44; printf '%s\\n' '{accepted}'; if IFS= read -r extra; then exit 45; fi",
                root=scratch.0.to_str().unwrap(),first=wire2::encode_request(&case),second=wire2::encode_request(&control),
                refusal=wire2::encode_record(&refusal),accepted=wire2::encode_record(&accepted))
        };
        // These controlled peers prove IPC and lifecycle plumbing only. They cannot
        // create a completed producer capability or qualify release semantics.
        let invocation=crate::child_group::InvocationOwner::new(Duration::from_secs(1));
        let guard=ReapingGuard::test_guard(&invocation);
        let mut adapter = Peer::open_release(&guard,Path::new("/bin/sh"),&["-c",&script("rust-adapter")],Duration::from_secs(1),&scratch.0).unwrap();
        let mut oracle = Peer::open_release(&guard,Path::new("/bin/sh"),&["-c",&script("lean-oracle")],Duration::from_secs(1),&scratch.0).unwrap();
        let deadline = InitDeadline(Instant::now() + Duration::from_secs(2));
        let refused = observe_init(&mut adapter,&mut oracle,&case,&definition.case_expected,&deadline).unwrap();
        let accepted = observe_init(&mut adapter,&mut oracle,&control,&definition.control_expected,&deadline).unwrap();
        assert!(refused.native.contains("refused"));
        assert!(accepted.oracle.contains("applied"));
        adapter.finish().unwrap();
        oracle.finish().unwrap();
        census.verify().unwrap();
    }

    fn harness_trace() -> (Case, ObservedTrace) {
        let mut request = request();
        request.domain = "time".into();
        let Body::Transition { pre, input, .. } = &request.body else { unreachable!() };
        let case = Case { id:"boundary".into(), profile:request.profile, domain:request.domain.clone(),
            params:Json::Obj(vec![("schema".into(),Json::Str("harness.params/1".into()))]),
            steps:vec![crate::trace::Step { input:input.clone(), random:vec![] }] };
        let init = Record { kind:wire2::Kind::Init,id:"boundary.init".into(),profile:case.profile,
            implementation:"harness".into(),domain:case.domain.clone(),pre:Json::Null,input:case.params.clone(),
            result:ResultClass::Applied(Json::Obj(vec![])),events:vec![],random:vec![],post:pre.clone() };
        let validation = |index| Record { kind:wire2::Kind::Validate,id:format!("boundary.v{index}"),profile:case.profile,
            implementation:"harness".into(),domain:case.domain.clone(),pre:pre.clone(),input:Json::Null,
            result:ResultClass::Applied(Json::Obj(vec![])),events:vec![],random:vec![],post:Json::Null };
        let v0 = validation(0);
        let v1 = validation(1);
        let step = record(&request, ResultClass::Refused("invalid".into()));
        (case, ObservedTrace { initialization:(init.clone(),init),transitions:vec![(step.clone(),step)],
            validations:vec![(v0.clone(),v0),(v1.clone(),v1)] })
    }

    #[test]
    fn matrix_boundary_harness_captured_trace_binds_nominal_completion() {
        let (case, trace) = harness_trace();
        let value = observation_value(&trace, Side::Adapter);
        let strict = |value| serde_json::from_value::<super::super::StrictValue>(value).unwrap();
        assert!(validate_captured_trace(&case,&strict(value.clone())).is_ok());
        let mut omitted = value.clone();
        omitted["transitions"] = json!([]);
        omitted["steps_completed"] = json!(0);
        assert!(validate_captured_trace(&case,&strict(omitted)).is_err());
        let mut diagnostic = value.clone();
        diagnostic["mode"] = json!("diagnostic-resync");
        assert!(validate_captured_trace(&case,&strict(diagnostic)).is_err());
        let mut changed = case.clone();
        changed.steps[0].random.push(1);
        // Unused random supply is allowed; a changed nominal input is not.
        assert!(validate_captured_trace(&changed,&strict(value.clone())).is_ok());
        changed.steps[0].input = Json::Obj(vec![("other".into(),Json::Obj(vec![]))]);
        assert!(validate_captured_trace(&changed,&strict(value)).is_err());
    }

    #[test]
    fn matrix_boundary_typed_header_rejects_role_and_producer_forgery() {
        let header = json!({"schema":super::super::PAIR_REPORT_SCHEMA,"release_id":"a".repeat(64),
            "release_manifest_digest":"b".repeat(64),"contrast_field":"/params/value","evidence_type":"boundary",
            "subject":{"kind":"actual-server","baseline_executable_digest":"0".repeat(64),
                "variant_executable_digest":"0".repeat(64),"driver_digest":"1".repeat(64)},
            "producer":"captured-wire-boundary","qualification":"developmental-unqualified",
            "release_usage":"inspected-compatibility-only",
            "sources":{"kind":"wire-trace","pair_definition_path":"verification/corpus/paired/pair.json",
                "pair_definition_digest":"2".repeat(64),"trace_source_path":"verification/corpus/time/literal.jsonl",
                "trace_source_digest":"3".repeat(64),"execution_source_digest":"4".repeat(64),
                "authored_content_root":"/repo/content","authored_content_digest":"5".repeat(64)}});
        let parse = |value| {
            let super::super::StrictValue::Object(fields) = serde_json::from_value(value).unwrap() else { unreachable!() };
            super::super::parse_pair_header(fields)
        };
        assert!(parse(header.clone()).is_err());
        let mut adapter = header.clone();
        adapter["subject"] = json!({"kind":"adapter-linked","adapter_executable_digest":"1".repeat(64),
            "oracle_executable_digest":"2".repeat(64),"driver_digest":"1".repeat(64),
            "engine":a2_release::EngineDescriptor::current()});
        assert!(parse(adapter.clone()).is_ok());
        adapter["subject"]["adapter_executable_digest"] = json!("0".repeat(64));
        assert!(parse(adapter.clone()).is_err());
        adapter["subject"]["adapter_executable_digest"] = json!("1".repeat(64));
        adapter["release_usage"] = json!("executed-server-artifact");
        assert!(parse(adapter).is_err());
        let mut supplied = header;
        supplied["producer"] = json!("supplied-observations");
        assert!(parse(supplied.clone()).is_err());
        supplied["sources"] = json!({"kind":"supplied-observations"});
        supplied["release_usage"] = json!("supplied-identity-pin");
        assert!(parse(supplied.clone()).is_err());
        supplied["subject"]["kind"] = json!("unexecuted-files");
        assert!(parse(supplied.clone()).is_ok());
        supplied["schema"] = json!("a2-matrix-pair/3");
        assert!(parse(supplied).unwrap_err().contains("historical"));
    }

    #[test]
    fn matrix_boundary_source_and_executable_replacement_is_rejected() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.work/tmp");
        std::fs::create_dir_all(&root).unwrap();
        let root = root.canonicalize().unwrap();
        let directory = root.join(format!("boundary-drift-{}",std::process::id()));
        std::fs::create_dir(&directory).unwrap();
        let path = directory.join("selected");
        std::fs::write(&path,b"original").unwrap();
        let (captured,_) = FileSnapshot::capture(&path).unwrap();
        captured.verify().unwrap();
        let replacement = directory.join("replacement");
        std::fs::write(&replacement,b"original").unwrap();
        std::fs::rename(&replacement,&path).unwrap();
        assert!(captured.verify().is_err());
        let (captured,_) = FileSnapshot::capture(&path).unwrap();
        std::fs::write(&path,b"changed!").unwrap();
        assert!(captured.verify().is_err());
        std::fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn matrix_boundary_authored_kdl_changes_invalidate_the_content_authority() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.work/tmp");
        std::fs::create_dir_all(&root).unwrap();
        let root = root.canonicalize().unwrap().join(format!("boundary-content-{}",std::process::id()));
        std::fs::create_dir_all(root.join("content")).unwrap();
        let pack = root.join("content/pack.kdl");
        std::fs::write(&pack,b"pack \"original\"\n").unwrap();
        let (original, snapshots) = authored_content_sources(&root).unwrap();
        std::fs::write(&pack,b"pack \"changed\"\n").unwrap();
        assert_ne!(authored_content_sources(&root).unwrap().0,original);
        assert!(snapshots[0].verify().is_err());
        std::fs::write(&pack,b"pack \"original\"\n").unwrap();
        assert_eq!(authored_content_sources(&root).unwrap().0,original);
        assert!(snapshots[0].verify().is_err());
        std::fs::write(root.join("content/new.kdl"),b"new-input\n").unwrap();
        assert_ne!(authored_content_sources(&root).unwrap().0,original);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
