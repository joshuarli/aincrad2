//! Actual wire execution for ordinary boundary pairs. Retained observations describe
//! adapter-linked execution; they do not nominate a server or authenticate a report.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::trace::Case;
use crate::wire::{Json, ResultClass, V2_LIMITS};
use crate::wire2::{self, Body, Record, Reply, Request};
use serde::Deserialize;
use serde_json::{Value, json};

const MAX_REQUEST_BYTES: usize = 64 * 1024;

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
enum CaptureMode { TrustedInput, BoundaryRequest }

impl FileSnapshot {
    fn capture(path: &Path) -> Result<(Self, Vec<u8>), String> {
        Self::capture_with_mode(path, CaptureMode::TrustedInput)
    }

    fn capture_request(path: &Path) -> Result<(Self, Vec<u8>), String> {
        Self::capture_with_mode(path, CaptureMode::BoundaryRequest)
    }

    fn capture_with_mode(path: &Path, capture_mode: CaptureMode) -> Result<(Self, Vec<u8>), String> {
        let (bytes, metadata) = match capture_mode {
            CaptureMode::TrustedInput => super::runner::read_regular_file(path)?,
            CaptureMode::BoundaryRequest => read_boundary_request(path)?,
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
    super::runner::reject_symlink_file(path)?;
    let named = std::fs::symlink_metadata(path).map_err(|error| format!("{}: {error}",path.display()))?;
    if named.len() > MAX_REQUEST_BYTES as u64 { return Err("boundary request exceeds 64 KiB".into()); }
    let mut file = std::fs::File::open(path).map_err(|error| format!("{}: {error}",path.display()))?;
    let opened = file.metadata().map_err(|error| format!("{}: {error}",path.display()))?;
    if !super::runner::same_file(&opened,&named) || !opened.is_file() {
        return Err(format!("{} changed while it was opened",path.display()));
    }
    if opened.len() > MAX_REQUEST_BYTES as u64 { return Err("boundary request exceeds 64 KiB".into()); }
    let mut bytes = Vec::with_capacity(opened.len() as usize);
    Read::by_ref(&mut file).take((MAX_REQUEST_BYTES + 1) as u64).read_to_end(&mut bytes)
        .map_err(|error| format!("{}: {error}",path.display()))?;
    if bytes.len() > MAX_REQUEST_BYTES { return Err("boundary request exceeds 64 KiB".into()); }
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

pub(crate) fn run(root: &Path, request_path: &Path) -> Result<super::runner::PairReportBinding, String> {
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
    let mut identity_peer = Peer::open(&adapter_file.path, &["identity"], timeout)?;
    let identity: AdapterIdentity = parse_strict(identity_peer.read()?.as_bytes())?;
    identity_peer.finish()?;
    if identity.schema != "a2-verification-identity/1" || identity.executable_blake3 != adapter_file.digest
        || identity.engine != a2_release::EngineDescriptor::current() {
        return Err("selected adapter identity does not bind its executable and the current linked engine".into());
    }
    release.manifest().core.engine_requirement.check(&identity.engine).map_err(|error| format!("release engine requirement: {error}"))?;
    adapter_file.verify()?;
    let mut adapter = Peer::open(&adapter_file.path, &["call-stream"], timeout)?;
    let mut oracle = Peer::open(&oracle_file.path, &[], timeout)?;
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
    super::runner::write_boundary_report(&root, &completed)
}

/// One owner terminates the child before joining its bounded pipe workers. Blocking
/// writes happen in the worker so a peer that stops reading cannot defeat the deadline.
struct Peer {
    child: Child,
    requests: Option<SyncSender<String>>,
    replies: Receiver<Result<String, String>>,
    writer: Option<JoinHandle<Result<(), String>>>,
    reader: Option<JoinHandle<Result<(), String>>>,
    timeout: Duration,
    process_group: u32,
}

impl Peer {
    fn open(path: &Path, arguments: &[&str], timeout: Duration) -> Result<Self, String> {
        use std::os::unix::process::CommandExt;
        let mut command = Command::new(path);
        command.args(arguments).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit()).process_group(0);
        let mut child = command.spawn()
            .map_err(|error| format!("cannot start {}: {error}", path.display()))?;
        let mut stdin = child.stdin.take().expect("piped stdin");
        let stdout = child.stdout.take().expect("piped stdout");
        let (requests, inputs) = mpsc::sync_channel::<String>(1);
        let (outputs, replies) = mpsc::sync_channel(1);
        let writer = std::thread::spawn(move || {
            while let Ok(line) = inputs.recv() {
                writeln!(stdin, "{line}").and_then(|()| stdin.flush())
                    .map_err(|error| format!("cannot write peer input: {error}"))?;
            }
            Ok(())
        });
        let reader = std::thread::spawn(move || {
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
        });
        let process_group = child.id();
        Ok(Self { child, requests: Some(requests), replies, writer: Some(writer), reader: Some(reader), timeout, process_group })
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
        self.requests.take();
        let deadline = Instant::now() + self.timeout;
        loop {
            if let Some(status) = self.child.try_wait().map_err(|error| format!("peer wait: {error}"))? {
                if !status.success() { return Err(format!("peer exited with {status}")); }
                // A wrapper may exit while its descendant still owns a pipe. Stop
                // the owned process group before joining either pipe worker.
                self.stop_group()?;
                self.join_workers()?;
                return match self.replies.try_recv() {
                    Err(mpsc::TryRecvError::Disconnected) => Ok(()),
                    _ => Err("peer produced an unsolicited extra reply".into()),
                };
            }
            if Instant::now() >= deadline { return Err("peer did not exit before the deadline".into()); }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn join_workers(&mut self) -> Result<(), String> {
        let deadline = Instant::now() + self.timeout;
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
            }
        }
        if failures.is_empty() { Ok(()) } else { Err(failures.join("; ")) }
    }

    fn stop_group(&mut self) -> Result<(), String> {
        fn signal_group(signal: &str, group: &str, timeout: Duration) -> Result<bool, String> {
            let mut command = Command::new("/bin/kill").args([signal, group])
                .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()
                .map_err(|error| format!("cannot signal peer process group: {error}"))?;
            let deadline = Instant::now() + timeout;
            loop {
                match command.try_wait() {
                    Ok(Some(status)) => return Ok(status.success()),
                    Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(1)),
                    result => {
                        let _ = command.kill();
                        let _ = command.wait();
                        return Err(format!("process group signal did not complete: {result:?}"));
                    }
                }
            }
        }
        let group = format!("-{}", self.process_group);
        if signal_group("-KILL", &group, self.timeout)? || !signal_group("-0", &group, self.timeout)? {
            Ok(())
        } else {
            Err("peer process group survived termination".into())
        }
    }
}

impl Drop for Peer {
    fn drop(&mut self) {
        self.requests.take();
        // Earlier execution errors remain primary; cleanup terminates and reaps the
        // owned process before waiting for its pipe workers.
        let _ = self.stop_group();
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = self.join_workers();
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
        let request = request();
        let line = wire2::encode_record(&record(&request, ResultClass::Refused("invalid".into())));
        let script = format!("IFS= read -r request; printf '%s\\n' '{line}'; exit 0");
        let mut peer = Peer::open(Path::new("/bin/sh"), &["-c", &script], Duration::from_secs(1)).unwrap();
        assert!(matches!(peer.ask(&request).unwrap().result, ResultClass::Refused(_)));
        peer.finish().unwrap();
        let script = format!("IFS= read -r request; printf '%s\\n' '{line}'; exit 7");
        let mut failed = Peer::open(Path::new("/bin/sh"), &["-c", &script], Duration::from_secs(1)).unwrap();
        failed.ask(&request).unwrap();
        assert!(failed.finish().is_err());
    }

    #[test]
    fn matrix_boundary_harness_ipc_timeout_cannot_complete() {
        let script = "IFS= read -r request; IFS= read -r never_delivered";
        let mut peer = Peer::open(Path::new("/bin/sh"), &["-c", script], Duration::from_millis(25)).unwrap();
        assert!(peer.ask(&request()).is_err());
        peer.stop_group().unwrap();
        assert!(!peer.child.wait().unwrap().success());
        peer.requests.take();
        peer.join_workers().unwrap();
    }

    fn surplus_stdout_cannot_complete(request: Request, result: ResultClass, suffix: &str) {
        let expected = wire2::encode_record(&record(&request, result));
        let script = format!("printf '%s\\n' '{expected}'; printf '%s' '{suffix}'");
        let mut peer = Peer::open(Path::new("/bin/sh"), &["-c", &script], Duration::from_secs(1)).unwrap();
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
        let header = json!({"schema":"a2-matrix-pair/4","release_id":"a".repeat(64),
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
