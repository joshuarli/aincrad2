//! Actual-executable producer for the bounded A42 stale-writer pair.
//!
//! This records the manual fencing contract only: a current owner can commit one
//! advance, while a stale owner cannot move the durable head. Successful `init`
//! commands also prove that the selected server executable accepted this inspected
//! release's engine requirement. They do not expose or attest full runtime build
//! metadata, which remains a separate closing-release qualification.
//!
//! Each CLI child joins a reserved private process group so wrapper descendants that
//! inherit its output pipes can be terminated with it. A descendant that deliberately
//! detaches into another process group is outside this producer's supervision boundary.

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
compile_error!("A42 process supervision requires Linux or macOS process groups");

use std::error::Error;
use std::ffi::OsString;
use std::fmt;
use std::fs::{self, File, Metadata};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::child_group::{ReapingGuard, ReservedChildGroup};
#[cfg(test)]
use crate::child_group::InvocationOwner;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::matrix::runner::{BaselineObservation, PairEvidence, PairReportBinding};
use crate::matrix::PinnedRelease;

const CASE_ID: &str = "A42";
const CONTROL_ID: &str = "A42-current-owner";
const CONTRAST_FIELD: &str = "advance_target";
const FENCED_WRITER_ERROR: &str = "writer fenced or committed position changed";
const SEED: u64 = 17;
const DEFAULT_COMMAND_TIMEOUT: Duration = Duration::from_secs(30);
const DEFAULT_WRITER_TIMEOUT: Duration = Duration::from_secs(30);
const DEFAULT_CLEANUP_TIMEOUT: Duration = Duration::from_secs(2);
const MAX_LINE_BYTES: usize = 16 * 1024;
const MAX_CAPTURE_BYTES: usize = 64 * 1024;
const OUTPUT_CHANNEL_CAPACITY: usize = 32;
static NEXT_REALM_ID: AtomicUsize = AtomicUsize::new(0);
static NEXT_STAGE_ID: AtomicUsize = AtomicUsize::new(0);

/// A database URL whose caller explicitly promises the target database is disposable.
/// The parsed host must be IPv4 loopback; this producer leaves its realm record in
/// that database because the server CLI intentionally has no realm-delete operation.
pub(crate) struct DisposableLoopbackDatabaseUrl(String);

impl DisposableLoopbackDatabaseUrl {
    pub(crate) fn new(value: &str) -> Result<Self, A42Error> {
        let parsed = a2_server::pg::Config::parse(value).map_err(|_| A42Error::InvalidInput {
            field: "database_url",
            reason: "expected a valid PostgreSQL TCP URL".into(),
        })?;
        if parsed.host != "127.0.0.1" {
            return Err(A42Error::InvalidInput {
                field: "database_url",
                reason: "A42 requires a disposable database on 127.0.0.1".into(),
            });
        }
        let authority = value
            .split_once("://")
            .map(|(_, rest)| rest.split(['/', '?']).next().unwrap_or_default())
            .unwrap_or_default();
        if authority
            .rsplit_once('@')
            .is_some_and(|(userinfo, _)| userinfo.contains(':'))
        {
            return Err(A42Error::InvalidInput {
                field: "database_url",
                reason: "passwords are not accepted in process arguments".into(),
            });
        }
        Ok(Self(value.to_owned()))
    }
}

/// All external subjects are explicit. The release object must have come from
/// `a2_release::inspect` and is checked against this exact artifact directory before
/// and after both CLI runs.
pub(crate) struct A42PairInputs<'a> {
    repository_root: PathBuf,
    release_directory: PathBuf,
    inspected_release: &'a a2_release::InspectedRelease,
    server_executable: PathBuf,
    adapter_executable: PathBuf,
    pub(crate) database: DisposableLoopbackDatabaseUrl,
}

impl<'a> A42PairInputs<'a> {
    pub(crate) fn new(
        repository_root: &Path,
        release_directory: &Path,
        inspected_release: &'a a2_release::InspectedRelease,
        server_executable: &Path,
        adapter_executable: &Path,
        database_url: &str,
    ) -> Result<Self, A42Error> {
        let database = DisposableLoopbackDatabaseUrl::new(database_url)?;
        Ok(Self {
            repository_root: repository_root.to_owned(),
            release_directory: release_directory.to_owned(),
            inspected_release,
            server_executable: server_executable.to_owned(),
            adapter_executable: adapter_executable.to_owned(),
            database,
        })
    }
}

/// The producer writes no evidence unless both actual server CLI runs satisfy the
/// manually stated fencing expectation and all selected file identities stay unchanged.
pub(crate) fn produce_a42_pair(
    inputs: A42PairInputs<'_>,
    guard: &ReapingGuard<'_>,
) -> Result<PairReportBinding, A42Error> {
    produce_a42_pair_with_guard(inputs, ProcessLaunch::actual(), ProcessTimeouts::default(), guard)
}

#[derive(Debug)]
pub(crate) enum A42Error {
    InvalidInput { field: &'static str, reason: String },
    Path { path: PathBuf, reason: String },
    Release(String),
    Spawn { action: String, reason: String },
    Timeout { action: String, limit_millis: u128 },
    ChildFailed { action: String, status: String, stdout: String, stderr: String },
    Protocol { action: String, reason: String },
    Contract(String),
    Cleanup { action: String, reason: String },
    PairReport(String),
}

impl fmt::Display for A42Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { field, reason } => write!(formatter, "invalid {field}: {reason}"),
            Self::Path { path, reason } => write!(formatter, "{}: {reason}", path.display()),
            Self::Release(reason) => write!(formatter, "release validation failed: {reason}"),
            Self::Spawn { action, reason } => write!(formatter, "cannot start server CLI for {action}: {reason}"),
            Self::Timeout { action, limit_millis } => write!(formatter, "server CLI timed out during {action} after {limit_millis} ms"),
            Self::ChildFailed { action, status, stdout, stderr } => write!(
                formatter,
                "server CLI {action} exited {status}; stdout={stdout:?}; stderr={stderr:?}"
            ),
            Self::Protocol { action, reason } => write!(formatter, "invalid server CLI response during {action}: {reason}"),
            Self::Contract(reason) => write!(formatter, "A42 fencing contract failed: {reason}"),
            Self::Cleanup { action, reason } => write!(formatter, "could not clean up server CLI for {action}: {reason}"),
            Self::PairReport(reason) => write!(formatter, "cannot write A42 pair report: {reason}"),
        }
    }
}

impl Error for A42Error {}

#[derive(Clone, Copy)]
struct ProcessTimeouts {
    command: Duration,
    writer_response: Duration,
    process_exit: Duration,
    cleanup: Duration,
}

impl Default for ProcessTimeouts {
    fn default() -> Self {
        Self {
            command: DEFAULT_COMMAND_TIMEOUT,
            writer_response: DEFAULT_WRITER_TIMEOUT,
            process_exit: DEFAULT_WRITER_TIMEOUT,
            cleanup: DEFAULT_CLEANUP_TIMEOUT,
        }
    }
}

/// Production launches inherit no ambient environment. Tests may add only their fake
/// child protocol settings; command arguments remain separate `OsString` values.
#[derive(Default)]
struct ProcessLaunch {
    environment: Vec<(OsString, OsString)>,
}

impl ProcessLaunch {
    fn actual() -> Self {
        Self::default()
    }
}

fn produce_a42_pair_with_guard(
    inputs: A42PairInputs<'_>,
    launch: ProcessLaunch,
    timeouts: ProcessTimeouts,
    guard: &ReapingGuard<'_>,
) -> Result<PairReportBinding, A42Error> {
    produce_a42_pair_with_guard_after_report(inputs, launch, timeouts, guard, |_| {})
}

fn produce_a42_pair_with_guard_after_report(
    inputs: A42PairInputs<'_>,
    launch: ProcessLaunch,
    timeouts: ProcessTimeouts,
    guard: &ReapingGuard<'_>,
    after_report: impl FnOnce(&Path),
) -> Result<PairReportBinding, A42Error> {
    ensure_a42_active(guard)?;
    let root = absolute_directory(&inputs.repository_root, "repository_root")?;
    let release_directory = absolute_directory(&inputs.release_directory, "release_directory")?;
    let server_executable = absolute_executable(&inputs.server_executable, "server_executable")?;
    let adapter_executable = absolute_executable(&inputs.adapter_executable, "adapter_executable")?;

    let pinned_release = PinnedRelease::from_inspected(inputs.inspected_release);
    let release_before = inspect_same_release(&release_directory, inputs.inspected_release)?;
    let server_digest_before = executable_digest(&server_executable)?;
    let adapter_digest_before = executable_digest(&adapter_executable)?;

    let database_url = inputs.database.0.as_str();
    run_server_command(
        guard,
        &root,
        &server_executable,
        &launch,
        timeouts,
        "schema migration",
        ["migrate", database_url],
    )?;

    let (case, control) = run_fencing_pair(
        guard,
        &root,
        &release_directory,
        &server_executable,
        database_url,
        &launch,
        timeouts,
    )?;

    ensure_a42_active(guard)?;
    let release_after = inspect_same_release(&release_directory, inputs.inspected_release)?;
    let server_digest_after = executable_digest(&server_executable)?;
    let adapter_digest_after = executable_digest(&adapter_executable)?;
    if release_before != release_after
        || server_digest_before != server_digest_after
        || adapter_digest_before != adapter_digest_after
    {
        return Err(A42Error::Contract(
            "release or selected executable changed during the producer run".into(),
        ));
    }

    let evidence = PairEvidence::Boundary {
        case: BaselineObservation {
            input: pair_input(inputs.inspected_release, &case["realm"], AdvanceTarget::Old),
            expected_from_oracle: manual_expected(&case["realm"], AdvanceTarget::Old),
            observed_from_baseline: case,
        },
        control: BaselineObservation {
            input: pair_input(inputs.inspected_release, &control["realm"], AdvanceTarget::Current),
            expected_from_oracle: manual_expected(&control["realm"], AdvanceTarget::Current),
            observed_from_baseline: control,
        },
    };
    ensure_a42_active(guard)?;
    let stage = PairStage::new(&root)?;
    let binding = crate::matrix::runner::write_a42_pair_report(
        &stage.root,
        &pinned_release,
        &server_executable,
        &adapter_executable,
        evidence,
    )
    .map_err(A42Error::PairReport)?;

    let staged_report = stage.root.join(".work/evidence").join(&binding.path);
    after_report(&staged_report);
    verify_written_pair(
        &stage.root,
        &binding,
        inputs.inspected_release,
        &server_digest_before,
        &adapter_digest_before,
    )?;
    if executable_digest(&server_executable)? != server_digest_before
        || executable_digest(&adapter_executable)? != adapter_digest_before
        || inspect_same_release(&release_directory, inputs.inspected_release)? != release_before
    {
        return Err(A42Error::Contract(
            "release or selected executable changed while the pair report was staged".into(),
        ));
    }
    ensure_a42_active(guard)?;
    publish_pair_report(&root, &stage, &binding)?;
    Ok(binding)
}

#[cfg(test)]
fn produce_a42_pair_with(
    inputs: A42PairInputs<'_>,
    launch: ProcessLaunch,
    timeouts: ProcessTimeouts,
) -> Result<PairReportBinding, A42Error> {
    let mut invocation = InvocationOwner::new(timeouts.cleanup);
    let guard = ReapingGuard::test_guard(&invocation);
    let result = produce_a42_pair_with_guard(inputs, launch, timeouts, &guard);
    drop(guard);
    let shutdown = invocation.shutdown();
    match (result, shutdown) {
        (Ok(binding), Ok(())) => Ok(binding),
        (Err(primary), Ok(())) => Err(primary),
        (Ok(_), Err(cleanup)) => Err(A42Error::Cleanup {
            action: "A42 invocation".into(),
            reason: cleanup,
        }),
        (Err(primary), Err(cleanup)) => Err(A42Error::Cleanup {
            action: "A42 invocation".into(),
            reason: format!("primary failure: {primary}; shutdown: {cleanup}"),
        }),
    }
}

#[cfg(test)]
fn produce_a42_pair_with_after_report(
    inputs: A42PairInputs<'_>,
    launch: ProcessLaunch,
    timeouts: ProcessTimeouts,
    after_report: impl FnOnce(&Path),
) -> Result<PairReportBinding, A42Error> {
    let mut invocation = InvocationOwner::new(timeouts.cleanup);
    let guard = ReapingGuard::test_guard(&invocation);
    let result = produce_a42_pair_with_guard_after_report(inputs, launch, timeouts, &guard, after_report);
    drop(guard);
    let shutdown = invocation.shutdown();
    match (result, shutdown) {
        (Ok(binding), Ok(())) => Ok(binding),
        (Err(primary), Ok(())) => Err(primary),
        (Ok(_), Err(cleanup)) => Err(A42Error::Cleanup {
            action: "A42 invocation".into(),
            reason: cleanup,
        }),
        (Err(primary), Err(cleanup)) => Err(A42Error::Cleanup {
            action: "A42 invocation".into(),
            reason: format!("primary failure: {primary}; shutdown: {cleanup}"),
        }),
    }
}

fn ensure_a42_active(guard: &ReapingGuard<'_>) -> Result<(), A42Error> {
    guard.ensure_active().map_err(|reason| A42Error::Cleanup {
        action: "A42 invocation".into(),
        reason,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ReleaseIdentity {
    release_id: a2_release::Digest,
    manifest_digest: a2_release::Digest,
}

fn inspect_same_release(
    directory: &Path,
    nominated: &a2_release::InspectedRelease,
) -> Result<ReleaseIdentity, A42Error> {
    let inspected = a2_release::inspect(directory).map_err(|error| A42Error::Release(error.to_string()))?;
    let identity = ReleaseIdentity {
        release_id: inspected.id(),
        manifest_digest: inspected.manifest_digest(),
    };
    if identity.release_id != nominated.id() || identity.manifest_digest != nominated.manifest_digest() {
        return Err(A42Error::Release(
            "the CLI artifact directory differs from the nominated inspected release".into(),
        ));
    }
    Ok(identity)
}

/// Keep a candidate report outside the retained evidence tree until the final subject
/// snapshots still match. The unique directory is exclusively created under `.work/tmp`.
struct PairStage {
    root: PathBuf,
}

impl PairStage {
    fn new(repository_root: &Path) -> Result<Self, A42Error> {
        let work = absolute_directory(&repository_root.join(".work"), "working_directory")?;
        let temporary = absolute_directory(&work.join("tmp"), "working_tmp")?;
        let root = temporary.join(format!(
            "a42-pair-stage-{}-{}",
            std::process::id(),
            NEXT_STAGE_ID.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir(&root).map_err(|error| A42Error::Path {
            path: root.clone(),
            reason: format!("cannot create exclusive pair staging directory: {error}"),
        })?;
        let stage = Self { root };
        let private_work = stage.root.join(".work");
        fs::create_dir(&private_work).map_err(|error| A42Error::Path {
            path: private_work,
            reason: error.to_string(),
        })?;
        fs::create_dir(stage.root.join(".work/evidence")).map_err(|error| A42Error::Path {
            path: stage.root.join(".work/evidence"),
            reason: error.to_string(),
        })?;
        Ok(stage)
    }
}

impl Drop for PairStage {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).expect("remove exclusively created A42 pair stage");
    }
}

/// Publish by hard-linking into the retained tree: this is atomic and fails if another
/// producer already owns the immutable report path.
fn publish_pair_report(
    repository_root: &Path,
    stage: &PairStage,
    binding: &PairReportBinding,
) -> Result<(), A42Error> {
    let expected_path = format!("matrix/{CASE_ID}/{CASE_ID}--{CONTROL_ID}.json");
    if binding.path != expected_path {
        return Err(A42Error::PairReport(format!(
            "unexpected staged report path {:?}",
            binding.path
        )));
    }
    let relative = Path::new(&binding.path);
    let source = stage.root.join(".work/evidence").join(relative);
    let (source_bytes, _) = read_regular_file(&source)?;
    if blake3::hash(&source_bytes).to_hex().as_str() != binding.blake3 {
        return Err(A42Error::PairReport(
            "staged report digest differs from its binding".into(),
        ));
    }

    let work = absolute_directory(&repository_root.join(".work"), "working_directory")?;
    let evidence = ensure_directory(&work, "evidence")?;
    let matrix = ensure_directory(&evidence, "matrix")?;
    let row = ensure_directory(&matrix, CASE_ID)?;
    let destination = row.join(format!("{CASE_ID}--{CONTROL_ID}.json"));
    fs::hard_link(&source, &destination).map_err(|error| A42Error::PairReport(format!(
        "cannot publish immutable pair report {}: {error}",
        destination.display()
    )))
}

fn ensure_directory(parent: &Path, name: &str) -> Result<PathBuf, A42Error> {
    if name.is_empty() || name.contains(['/', '\\']) || name == "." || name == ".." {
        return Err(A42Error::InvalidInput {
            field: "evidence_directory",
            reason: "directory name must be one normal component".into(),
        });
    }
    let path = parent.join(name);
    match fs::symlink_metadata(&path) {
        Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => Ok(path),
        Ok(_) => Err(A42Error::Path {
            path,
            reason: "expected a real directory, not a file or symlink".into(),
        }),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            fs::create_dir(&path).map_err(|error| A42Error::Path {
                path: path.clone(),
                reason: error.to_string(),
            })?;
            Ok(path)
        }
        Err(error) => Err(A42Error::Path {
            path,
            reason: error.to_string(),
        }),
    }
}

fn absolute_directory(path: &Path, field: &'static str) -> Result<PathBuf, A42Error> {
    validate_absolute_path(path, field)?;
    let metadata = fs::symlink_metadata(path).map_err(|error| A42Error::Path {
        path: path.to_owned(),
        reason: error.to_string(),
    })?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err(A42Error::InvalidInput {
            field,
            reason: "expected a real directory".into(),
        });
    }
    Ok(path.to_owned())
}

fn absolute_executable(path: &Path, field: &'static str) -> Result<PathBuf, A42Error> {
    validate_absolute_path(path, field)?;
    let metadata = fs::symlink_metadata(path).map_err(|error| A42Error::Path {
        path: path.to_owned(),
        reason: error.to_string(),
    })?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err(A42Error::InvalidInput {
            field,
            reason: "expected a regular executable file".into(),
        });
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o111 == 0 {
            return Err(A42Error::InvalidInput {
                field,
                reason: "file is not executable".into(),
            });
        }
    }
    Ok(path.to_owned())
}

fn validate_absolute_path(path: &Path, field: &'static str) -> Result<(), A42Error> {
    if !path.is_absolute() {
        return Err(A42Error::InvalidInput {
            field,
            reason: "path must be absolute".into(),
        });
    }
    let mut current = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => current.push(prefix.as_os_str()),
            Component::RootDir => current.push(component.as_os_str()),
            Component::Normal(name) => {
                current.push(name);
                let metadata = fs::symlink_metadata(&current).map_err(|error| A42Error::Path {
                    path: current.clone(),
                    reason: error.to_string(),
                })?;
                if metadata.file_type().is_symlink() {
                    return Err(A42Error::Path {
                        path: current,
                        reason: "path traverses a symbolic link".into(),
                    });
                }
                if current != path && !metadata.is_dir() {
                    return Err(A42Error::Path {
                        path: current,
                        reason: "path component is not a directory".into(),
                    });
                }
            }
            Component::CurDir | Component::ParentDir => {
                return Err(A42Error::InvalidInput {
                    field,
                    reason: "path must not contain `.` or `..` components".into(),
                });
            }
        }
    }
    Ok(())
}

fn executable_digest(path: &Path) -> Result<String, A42Error> {
    let (bytes, metadata) = read_regular_file(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o111 == 0 {
            return Err(A42Error::InvalidInput {
                field: "executable",
                reason: format!("{} is not executable", path.display()),
            });
        }
    }
    Ok(blake3::hash(&bytes).to_hex().to_string())
}

fn read_regular_file(path: &Path) -> Result<(Vec<u8>, Metadata), A42Error> {
    validate_absolute_path(path, "file")?;
    let mut file = File::open(path).map_err(|error| A42Error::Path {
        path: path.to_owned(),
        reason: error.to_string(),
    })?;
    let opened = file.metadata().map_err(|error| A42Error::Path {
        path: path.to_owned(),
        reason: error.to_string(),
    })?;
    let named = fs::symlink_metadata(path).map_err(|error| A42Error::Path {
        path: path.to_owned(),
        reason: error.to_string(),
    })?;
    if !opened.is_file() || !same_file(&opened, &named) || named.file_type().is_symlink() {
        return Err(A42Error::Path {
            path: path.to_owned(),
            reason: "file changed or is not a regular file".into(),
        });
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(|error| A42Error::Path {
        path: path.to_owned(),
        reason: error.to_string(),
    })?;
    let after = file.metadata().map_err(|error| A42Error::Path {
        path: path.to_owned(),
        reason: error.to_string(),
    })?;
    let named_after = fs::symlink_metadata(path).map_err(|error| A42Error::Path {
        path: path.to_owned(),
        reason: error.to_string(),
    })?;
    if bytes.len() as u64 != opened.len()
        || after.len() != opened.len()
        || !same_file(&after, &named_after)
        || named_after.file_type().is_symlink()
    {
        return Err(A42Error::Path {
            path: path.to_owned(),
            reason: "file changed while it was read".into(),
        });
    }
    Ok((bytes, opened))
}

fn same_file(opened: &Metadata, named: &Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        opened.dev() == named.dev() && opened.ino() == named.ino()
    }
    #[cfg(not(unix))]
    {
        opened.is_file() && named.is_file() && opened.len() == named.len()
    }
}

#[derive(Deserialize)]
struct HealthObservation {
    realm: String,
    epoch: String,
    position: String,
}

#[derive(Deserialize)]
struct ReadyObservation {
    ready: bool,
    epoch: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WriterOk {
    ok: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WriterError {
    error: String,
}

fn run_fencing_pair<'invocation>(
    guard: &ReapingGuard<'invocation>,
    root: &Path,
    release_directory: &Path,
    server_executable: &Path,
    database_url: &str,
    launch: &ProcessLaunch,
    timeouts: ProcessTimeouts,
) -> Result<(Value, Value), A42Error> {
    ensure_a42_active(guard)?;
    let invocation = NEXT_REALM_ID.fetch_add(1, Ordering::Relaxed);
    let realm = format!("a2-a42-{}-{invocation}", std::process::id());
    run_server_command_owned(
        guard,
        root,
        server_executable,
        launch,
        timeouts,
        "release initialization",
        vec![
            "init".into(),
            database_url.into(),
            realm.clone().into(),
            release_directory.as_os_str().to_owned(),
            SEED.to_string().into(),
        ],
    )?;

    let initialized = read_health(guard, root, server_executable, database_url, &realm, launch, timeouts)?;
    if initialized.realm != realm || initialized.epoch != "1" || initialized.position != "0" {
        return Err(A42Error::Contract(format!(
            "fresh realm health reported realm {} epoch {} position {}, expected realm {} epoch 1 position 0",
            initialized.realm, initialized.epoch, initialized.position, realm
        )));
    }

    let mut old = Some(start_writer(
        guard,
        root,
        server_executable,
        database_url,
        &realm,
        launch,
        timeouts,
    )?);
    let mut current: Option<ServerChild<'invocation>> = None;
    let scenario_result = (|| {
        let old_epoch = old.as_mut().expect("old writer started").ready_epoch()?;
        current = Some(start_writer(
            guard,
            root,
            server_executable,
            database_url,
            &realm,
            launch,
            timeouts,
        )?);
        let current_epoch = current.as_mut().expect("current writer started").ready_epoch()?;
        if old_epoch != "2" || current_epoch != "3" {
            return Err(A42Error::Contract(format!(
                "fresh ownership sequence produced epochs {old_epoch} then {current_epoch}, expected 2 then 3"
            )));
        }

        let before = read_health(guard, root, server_executable, database_url, &realm, launch, timeouts)?;
        if before.realm != realm || before.epoch != current_epoch || before.position != "0" {
            return Err(A42Error::Contract(format!(
                "takeover health reported realm {} epoch {} position {}, expected realm {} epoch {} position 0",
                before.realm, before.epoch, before.position, realm, current_epoch
            )));
        }

        old.as_mut().expect("old writer started").send_line("advance 1")?;
        let stale_line = old
            .as_mut()
            .expect("old writer started")
            .read_stdout_line(timeouts.writer_response, "stale-writer advance response")?;
        let stale: WriterError = serde_json::from_str(&stale_line).map_err(|error| A42Error::Protocol {
            action: "stale-writer advance".into(),
            reason: format!("expected an error response: {error}"),
        })?;
        if stale.error != FENCED_WRITER_ERROR {
            return Err(A42Error::Contract(format!(
                "old writer returned an unexpected rejection: {}",
                stale.error
            )));
        }
        let stale_exit = old
            .as_mut()
            .expect("old writer started")
            .wait_for_exit(timeouts.process_exit, "fenced old writer exit")?;
        if stale_exit.success() {
            return Err(A42Error::Contract(
                "fenced old writer reported success to the process boundary".into(),
            ));
        }

        let after_stale = read_health(guard, root, server_executable, database_url, &realm, launch, timeouts)?;
        if after_stale.realm != realm || after_stale.epoch != current_epoch || after_stale.position != "0" {
            return Err(A42Error::Contract(format!(
                "stale-writer health reported realm {} epoch {} position {}, expected realm {} epoch {} position 0",
                after_stale.realm, after_stale.epoch, after_stale.position, realm, current_epoch
            )));
        }

        let case = json!({
            "realm": realm,
            "engine_compatibility": "accepted-by-server-init",
            "owner_epochs": { "old": old_epoch, "current": current_epoch },
            "advance": "fenced",
            "head_before": { "epoch": current_epoch, "position": "0" },
            "head": { "epoch": after_stale.epoch, "position": after_stale.position },
        });

        let before_current = read_health(guard, root, server_executable, database_url, &realm, launch, timeouts)?;
        if before_current.realm != realm || before_current.epoch != current_epoch || before_current.position != "0" {
            return Err(A42Error::Contract(format!(
                "current-writer control began at realm {} epoch {} position {}, expected realm {} epoch {} position 0",
                before_current.realm, before_current.epoch, before_current.position, realm, current_epoch
            )));
        }
        current.as_mut().expect("current writer started").send_line("advance 1")?;
        let current_line = current
            .as_mut()
            .expect("current writer started")
            .read_stdout_line(timeouts.writer_response, "current-writer advance response")?;
        let current_response: WriterOk = serde_json::from_str(&current_line).map_err(|error| A42Error::Protocol {
            action: "current-writer advance".into(),
            reason: format!("expected an ok response: {error}"),
        })?;
        if !current_response.ok {
            return Err(A42Error::Contract(
                "current writer returned ok=false for a valid advance".into(),
            ));
        }
        let after_current = read_health(guard, root, server_executable, database_url, &realm, launch, timeouts)?;
        if after_current.realm != realm || after_current.epoch != current_epoch || after_current.position != "1" {
            return Err(A42Error::Contract(format!(
                "current-writer health reported realm {} epoch {} position {}, expected realm {} epoch {} position 1",
                after_current.realm, after_current.epoch, after_current.position, realm, current_epoch
            )));
        }
        let control = json!({
            "realm": realm,
            "engine_compatibility": "accepted-by-server-init",
            "owner_epochs": { "old": old_epoch, "current": current_epoch },
            "advance": "committed",
            "head_before": { "epoch": before_current.epoch, "position": before_current.position },
            "head": { "epoch": after_current.epoch, "position": after_current.position },
        });
        Ok((case, control))
    })();

    let mut cleanup_failures = Vec::new();
    if let Some(writer) = current.as_mut() {
        if let Err(error) = writer.terminate("current writer") {
            cleanup_failures.push(error.to_string());
        }
    }
    if let Some(writer) = old.as_mut() {
        if let Err(error) = writer.terminate("old writer") {
            cleanup_failures.push(error.to_string());
        }
    }
    match (scenario_result, cleanup_failures.is_empty()) {
        (Ok(observations), true) => Ok(observations),
        (Err(primary), true) => Err(primary),
        (Ok(_), false) => Err(A42Error::Cleanup {
            action: "A42 ownership pair".into(),
            reason: cleanup_failures.join("; "),
        }),
        (Err(primary), false) => Err(A42Error::Cleanup {
            action: "A42 ownership pair".into(),
            reason: format!("primary failure: {primary}; cleanup: {}", cleanup_failures.join("; ")),
        }),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AdvanceTarget {
    Old,
    Current,
}

impl AdvanceTarget {
    fn name(self) -> &'static str {
        match self {
            Self::Old => "old",
            Self::Current => "current",
        }
    }
}

fn pair_input(
    release: &a2_release::InspectedRelease,
    realm: &Value,
    advance_target: AdvanceTarget,
) -> Value {
    json!({
        "release_id": release.id().hex(),
        "realm": realm,
        "seed": SEED,
        "owners": ["old", "current"],
        "advance_target": advance_target.name(),
    })
}

fn manual_expected(realm: &Value, advance_target: AdvanceTarget) -> Value {
    let (advance, position) = match advance_target {
        AdvanceTarget::Old => ("fenced", "0"),
        AdvanceTarget::Current => ("committed", "1"),
    };
    json!({
        "realm": realm,
        "engine_compatibility": "accepted-by-server-init",
        "owner_epochs": { "old": "2", "current": "3" },
        "advance": advance,
        "head_before": { "epoch": "3", "position": "0" },
        "head": { "epoch": "3", "position": position },
    })
}

fn read_health(
    guard: &ReapingGuard<'_>,
    root: &Path,
    server_executable: &Path,
    database_url: &str,
    realm: &str,
    launch: &ProcessLaunch,
    timeouts: ProcessTimeouts,
) -> Result<HealthObservation, A42Error> {
    let output = run_server_command(
        guard,
        root,
        server_executable,
        launch,
        timeouts,
        "committed-head health query",
        ["health", database_url, realm],
    )?;
    let mut lines = output.lines();
    let line = lines.next().ok_or_else(|| A42Error::Protocol {
        action: "committed-head health query".into(),
        reason: "CLI returned no health JSON".into(),
    })?;
    if lines.next().is_some() {
        return Err(A42Error::Protocol {
            action: "committed-head health query".into(),
            reason: "CLI returned multiple health records".into(),
        });
    }
    serde_json::from_str(line).map_err(|error| A42Error::Protocol {
        action: "committed-head health query".into(),
        reason: error.to_string(),
    })
}

fn start_writer<'invocation>(
    guard: &ReapingGuard<'invocation>,
    root: &Path,
    server_executable: &Path,
    database_url: &str,
    realm: &str,
    launch: &ProcessLaunch,
    timeouts: ProcessTimeouts,
) -> Result<ServerChild<'invocation>, A42Error> {
    let mut process = SupervisedChild::spawn(
        guard,
        root,
        server_executable,
        launch,
        "writer startup",
        ["writer", database_url, realm].into_iter().map(OsString::from),
        true,
        timeouts.cleanup,
    )?;
    let line = match process.read_stdout_line(timeouts.writer_response, "writer readiness") {
        Ok(line) => line,
        Err(primary) => return Err(process.finish_error(primary, "writer readiness")),
    };
    let ready: ReadyObservation = match serde_json::from_str(&line) {
        Ok(ready) => ready,
        Err(error) => {
            return Err(process.finish_error(
                A42Error::Protocol {
                    action: "writer readiness".into(),
                    reason: error.to_string(),
                },
                "writer readiness",
            ));
        }
    };
    if !ready.ready {
        return Err(process.finish_error(
            A42Error::Protocol {
                action: "writer readiness".into(),
                reason: "ready field was false".into(),
            },
            "writer readiness",
        ));
    }
    Ok(ServerChild { process, epoch: ready.epoch })
}

struct ServerChild<'invocation> {
    process: SupervisedChild<'invocation>,
    epoch: String,
}

impl ServerChild<'_> {
    fn ready_epoch(&self) -> Result<String, A42Error> {
        Ok(self.epoch.clone())
    }

    fn send_line(&mut self, line: &str) -> Result<(), A42Error> {
        self.process.send_line(line)
    }

    fn read_stdout_line(&mut self, timeout: Duration, action: &str) -> Result<String, A42Error> {
        self.process.read_stdout_line(timeout, action)
    }

    fn wait_for_exit(&mut self, timeout: Duration, action: &str) -> Result<ExitStatus, A42Error> {
        self.process.wait_for_exit(timeout, action)
    }

    fn terminate(&mut self, action: &str) -> Result<(), A42Error> {
        self.process.terminate(action)
    }
}

fn run_server_command<const N: usize>(
    guard: &ReapingGuard<'_>,
    root: &Path,
    server_executable: &Path,
    launch: &ProcessLaunch,
    timeouts: ProcessTimeouts,
    action: &str,
    arguments: [&str; N],
) -> Result<String, A42Error> {
    run_server_command_owned(
        guard,
        root,
        server_executable,
        launch,
        timeouts,
        action,
        arguments.into_iter().map(OsString::from).collect(),
    )
}

fn run_server_command_owned(
    guard: &ReapingGuard<'_>,
    root: &Path,
    server_executable: &Path,
    launch: &ProcessLaunch,
    timeouts: ProcessTimeouts,
    action: &str,
    arguments: Vec<OsString>,
) -> Result<String, A42Error> {
    let mut process = SupervisedChild::spawn(
        guard,
        root,
        server_executable,
        launch,
        action,
        arguments,
        false,
        timeouts.cleanup,
    )?;
    let status = match process.wait_for_exit(timeouts.command, action) {
        Ok(status) => status,
        Err(primary) => return Err(process.finish_error(primary, action)),
    };
    let stdout = process.stdout.clone();
    if !status.success() {
        return Err(process.finish_error(
            A42Error::ChildFailed {
                action: action.into(),
                status: status.to_string(),
                stdout,
                stderr: process.stderr.clone(),
            },
            action,
        ));
    }
    Ok(stdout)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OutputStream {
    Stdout,
    Stderr,
}

enum OutputEvent {
    Line(OutputStream, Vec<u8>),
    Closed(OutputStream),
    Failed(OutputStream, String),
}

struct SupervisedChild<'invocation> {
    action: String,
    guard: ReapingGuard<'invocation>,
    group: ReservedChildGroup<'invocation>,
    terminal_cleanup_failure: Option<(String, String)>,
    child: Option<Child>,
    cleanup_timeout: Duration,
    input: Option<ChildStdin>,
    output: Option<Receiver<OutputEvent>>,
    readers: Vec<JoinHandle<()>>,
    stdout_closed: bool,
    stderr_closed: bool,
    stdout: String,
    stderr: String,
}

impl<'invocation> SupervisedChild<'invocation> {
    fn spawn(
        guard: &ReapingGuard<'invocation>,
        root: &Path,
        executable: &Path,
        launch: &ProcessLaunch,
        action: &str,
        arguments: impl IntoIterator<Item = OsString>,
        interactive: bool,
        cleanup_timeout: Duration,
    ) -> Result<Self, A42Error> {
        ensure_a42_active(guard)?;
        #[cfg(test)]
        let reserved_group = {
            // The unit-test harness does not dispatch the adapter's hidden anchor mode.
            let mut anchor = Command::new("/bin/sh");
            anchor.args(["-c", "IFS= read -r blocked"]);
            guard.spawn_test_anchor(anchor)
        };
        #[cfg(not(test))]
        let reserved_group = guard.spawn_anchor();
        let mut group = reserved_group.map_err(|failure| A42Error::Spawn {
            action: action.into(),
            reason: failure.diagnostic().into(),
        })?;
        let mut command = Command::new(executable);
        command
            .current_dir(root)
            .env_clear()
            .envs(launch.environment.iter().cloned())
            .args(arguments)
            .stdin(if interactive { Stdio::piped() } else { Stdio::null() })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let child = match group.spawn_member(&mut command) {
            Ok(child) => child,
            Err(failure) => {
                let cleanup = group.terminate().err().map(|error| error.diagnostic().to_owned());
                return Err(A42Error::Spawn {
                    action: action.into(),
                    reason: combine_reason(failure.diagnostic().into(), cleanup),
                });
            }
        };
        let mut process = Self {
            action: action.into(),
            guard: guard.clone(),
            group,
            terminal_cleanup_failure: None,
            child: Some(child),
            cleanup_timeout,
            input: None,
            output: None,
            readers: Vec::new(),
            stdout_closed: false,
            stderr_closed: false,
            stdout: String::new(),
            stderr: String::new(),
        };
        process.input = process.child.as_mut().and_then(|child| child.stdin.take());
        let stdout = match process.child.as_mut().and_then(|child| child.stdout.take()) {
            Some(stdout) => stdout,
            None => {
                let cleanup = process.terminate(action).err().map(|error| error.to_string());
                return Err(A42Error::Spawn {
                    action: action.into(),
                    reason: combine_reason("stdout pipe was not created".into(), cleanup),
                });
            }
        };
        let stderr = match process.child.as_mut().and_then(|child| child.stderr.take()) {
            Some(stderr) => stderr,
            None => {
                let cleanup = process.terminate(action).err().map(|error| error.to_string());
                return Err(A42Error::Spawn {
                    action: action.into(),
                    reason: combine_reason("stderr pipe was not created".into(), cleanup),
                });
            }
        };
        let (sender, receiver) = mpsc::sync_channel(OUTPUT_CHANNEL_CAPACITY);
        let stdout_reader = match spawn_reader(OutputStream::Stdout, stdout, sender.clone()) {
            Ok(reader) => reader,
            Err(error) => {
                let cleanup = process.terminate(action).err().map(|error| error.to_string());
                return Err(A42Error::Spawn {
                    action: action.into(),
                    reason: combine_reason(error.to_string(), cleanup),
                });
            }
        };
        let stderr_reader = match spawn_reader(OutputStream::Stderr, stderr, sender) {
            Ok(reader) => reader,
            Err(error) => {
                process.output = Some(receiver);
                process.readers.push(stdout_reader);
                let cleanup = process.terminate(action).err().map(|error| error.to_string());
                return Err(A42Error::Spawn {
                    action: action.into(),
                    reason: combine_reason(error.to_string(), cleanup),
                });
            }
        };
        process.output = Some(receiver);
        process.readers = vec![stdout_reader, stderr_reader];
        Ok(process)
    }

    fn send_line(&mut self, line: &str) -> Result<(), A42Error> {
        let input = self.input.as_mut().ok_or_else(|| A42Error::Protocol {
            action: self.action.clone(),
            reason: "interactive stdin is closed".into(),
        })?;
        writeln!(input, "{line}")
            .and_then(|()| input.flush())
            .map_err(|error| A42Error::Protocol {
                action: self.action.clone(),
                reason: format!("cannot send command: {error}"),
            })
    }

    fn read_stdout_line(&mut self, timeout: Duration, action: &str) -> Result<String, A42Error> {
        let deadline = Instant::now() + timeout;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(A42Error::Timeout {
                    action: action.into(),
                    limit_millis: timeout.as_millis(),
                });
            }
            let receiver = self.output.as_ref().ok_or_else(|| A42Error::Protocol {
                action: action.into(),
                reason: "child output reader is closed".into(),
            })?;
            match receiver.recv_timeout(remaining) {
                Ok(OutputEvent::Line(OutputStream::Stdout, bytes)) => {
                    let line = String::from_utf8(bytes).map_err(|error| A42Error::Protocol {
                        action: action.into(),
                        reason: format!("stdout is not UTF-8: {error}"),
                    })?;
                    self.capture(OutputStream::Stdout, &line, action)?;
                    return Ok(line);
                }
                Ok(OutputEvent::Line(OutputStream::Stderr, bytes)) => {
                    let line = String::from_utf8(bytes).map_err(|error| A42Error::Protocol {
                        action: action.into(),
                        reason: format!("stderr is not UTF-8: {error}"),
                    })?;
                    self.capture(OutputStream::Stderr, &line, action)?;
                }
                Ok(OutputEvent::Closed(stream)) => self.mark_closed(stream),
                Ok(OutputEvent::Failed(stream, reason)) => {
                    return Err(A42Error::Protocol {
                        action: action.into(),
                        reason: format!("{stream:?} reader failed: {reason}"),
                    });
                }
                Err(RecvTimeoutError::Timeout) => {
                    return Err(A42Error::Timeout {
                        action: action.into(),
                        limit_millis: timeout.as_millis(),
                    });
                }
                Err(RecvTimeoutError::Disconnected) => {
                    if self.child_exited()?.is_some() {
                        return Err(A42Error::Protocol {
                            action: action.into(),
                            reason: "child exited without the required stdout record".into(),
                        });
                    }
                    thread::park_timeout(remaining.min(Duration::from_millis(5)));
                }
            }
        }
    }

    fn wait_for_exit(&mut self, timeout: Duration, action: &str) -> Result<ExitStatus, A42Error> {
        let deadline = Instant::now() + timeout;
        let status = loop {
            match self.child_exited()? {
                Some(status) => break status,
                None => {}
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                let cleanup = self.terminate(action);
                return Err(match cleanup {
                    Ok(()) => A42Error::Timeout {
                        action: action.into(),
                        limit_millis: timeout.as_millis(),
                    },
                    Err(error) => A42Error::Cleanup {
                        action: action.into(),
                        reason: format!("timed out after {} ms; {error}", timeout.as_millis()),
                    },
                });
            }
            self.receive_event(remaining.min(Duration::from_millis(5)), action)?;
        };
        let drain_deadline = (Instant::now() + self.cleanup_timeout).min(deadline);
        self.collect_until_closed(drain_deadline, action)?;
        self.terminate(action)?;
        Ok(status)
    }

    fn finish_error(&mut self, primary: A42Error, action: &str) -> A42Error {
        match self.terminate(action) {
            Ok(()) => primary,
            Err(cleanup) => A42Error::Cleanup {
                action: action.into(),
                reason: format!("primary failure: {primary}; cleanup: {cleanup}"),
            },
        }
    }

    fn child_exited(&mut self) -> Result<Option<ExitStatus>, A42Error> {
        let observation = match self.child.as_mut() {
            Some(child) => child.try_wait(),
            None => return Ok(None),
        };
        self.handle_child_exit_observation(observation)
    }

    fn handle_child_exit_observation(
        &mut self,
        observation: io::Result<Option<ExitStatus>>,
    ) -> Result<Option<ExitStatus>, A42Error> {
        match observation {
            Ok(status) => Ok(status),
            Err(error) => {
                let child = self.child.take().expect("failed wait observation retains its child");
                self.guard.retain_unwaitable_member(child, "A42 server child");
                Err(A42Error::Protocol {
                    action: self.action.clone(),
                    reason: format!("cannot observe child exit: {error}"),
                })
            }
        }
    }

    fn receive_event(&mut self, timeout: Duration, action: &str) -> Result<(), A42Error> {
        let Some(receiver) = self.output.as_ref() else {
            return Ok(());
        };
        match receiver.recv_timeout(timeout) {
            Ok(OutputEvent::Line(stream, bytes)) => {
                let line = String::from_utf8(bytes).map_err(|error| A42Error::Protocol {
                    action: action.into(),
                    reason: format!("{stream:?} is not UTF-8: {error}"),
                })?;
                self.capture(stream, &line, action)
            }
            Ok(OutputEvent::Closed(stream)) => {
                self.mark_closed(stream);
                Ok(())
            }
            Ok(OutputEvent::Failed(stream, reason)) => Err(A42Error::Protocol {
                action: action.into(),
                reason: format!("{stream:?} reader failed: {reason}"),
            }),
            Err(RecvTimeoutError::Timeout) => Ok(()),
            Err(RecvTimeoutError::Disconnected) => {
                thread::park_timeout(timeout.min(Duration::from_millis(5)));
                Ok(())
            }
        }
    }

    fn collect_until_closed(&mut self, deadline: Instant, action: &str) -> Result<(), A42Error> {
        while !self.stdout_closed || !self.stderr_closed {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(A42Error::Timeout {
                    action: format!("{action} output drain"),
                    limit_millis: self.cleanup_timeout.as_millis(),
                });
            }
            self.receive_event(remaining.min(Duration::from_millis(5)), action)?;
        }
        self.join_readers(action)
    }

    fn capture(&mut self, stream: OutputStream, line: &str, action: &str) -> Result<(), A42Error> {
        let target = match stream {
            OutputStream::Stdout => &mut self.stdout,
            OutputStream::Stderr => &mut self.stderr,
        };
        if target.len().saturating_add(line.len()).saturating_add(1) > MAX_CAPTURE_BYTES {
            return Err(A42Error::Protocol {
                action: action.into(),
                reason: format!("{stream:?} exceeded the bounded capture limit"),
            });
        }
        target.push_str(line);
        target.push('\n');
        Ok(())
    }

    fn mark_closed(&mut self, stream: OutputStream) {
        match stream {
            OutputStream::Stdout => self.stdout_closed = true,
            OutputStream::Stderr => self.stderr_closed = true,
        }
    }

    fn terminate(&mut self, action: &str) -> Result<(), A42Error> {
        if let Some((action, reason)) = &self.terminal_cleanup_failure {
            return Err(A42Error::Cleanup { action: action.clone(), reason: reason.clone() });
        }
        self.input.take();
        let mut failures = Vec::new();
        if let Err(error) = self.group.terminate() {
            failures.push(format!("terminate reserved child group: {}", error.diagnostic()));
        }
        if let Some(mut child) = self.child.take() {
            match child.try_wait() {
                Ok(Some(_)) => {}
                Ok(None) => {
                    if let Err(error) = child.kill() {
                        failures.push(format!("kill child: {error}"));
                    }
                    match wait_child_bounded(&mut child, self.cleanup_timeout) {
                        Ok(()) => {}
                        Err(error @ ChildWaitFailure::Deadline) => {
                            failures.push(format!("wait for child: {error}"));
                            self.guard.retain_member(child, "A42 server child");
                        }
                        Err(error @ ChildWaitFailure::Ownership(_)) => {
                            failures.push(format!("wait for child: {error}"));
                            self.guard.retain_unwaitable_member(child, "A42 server child");
                        }
                    }
                }
                Err(error) => {
                    failures.push(format!("check child before shutdown: {error}"));
                    self.guard.retain_unwaitable_member(child, "A42 server child");
                }
            }
        }
        let drain_deadline = Instant::now() + self.cleanup_timeout;
        while !self.stdout_closed || !self.stderr_closed {
            let remaining = drain_deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                failures.push("reader pipes did not close after child termination".into());
                break;
            }
            if let Err(error) = self.receive_event(remaining.min(Duration::from_millis(5)), action) {
                failures.push(error.to_string());
                break;
            }
        }
        self.output.take();
        failures.extend(self.join_readers_collect(action));
        if failures.is_empty() {
            Ok(())
        } else {
            let reason = failures.join("; ");
            self.guard.record_cleanup_failure(&format!("{action}: {reason}"));
            self.terminal_cleanup_failure = Some((action.into(), reason.clone()));
            Err(A42Error::Cleanup { action: action.into(), reason })
        }
    }

    fn join_readers(&mut self, action: &str) -> Result<(), A42Error> {
        let failures = self.join_readers_collect(action);
        if failures.is_empty() {
            Ok(())
        } else {
            let reason = failures.join("; ");
            self.guard.record_cleanup_failure(&format!("{action}: {reason}"));
            Err(A42Error::Cleanup {
                action: action.into(),
                reason,
            })
        }
    }

    fn join_readers_collect(&mut self, action: &str) -> Vec<String> {
        let timeout = self.cleanup_timeout;
        let mut failures = Vec::new();
        for reader in self.readers.drain(..) {
            match join_reader_bounded(reader, timeout) {
                Ok(()) => {}
                Err(ReaderJoinFailure::Pending(reader)) => {
                    failures.push("output reader did not stop before the cleanup deadline".into());
                    self.guard.retain_unit_worker(reader, &format!("A42 {action} output reader"));
                }
                Err(ReaderJoinFailure::Panicked) => failures.push("output reader panicked".into()),
            }
        }
        failures
    }
}

impl Drop for SupervisedChild<'_> {
    fn drop(&mut self) {
        if self.child.is_some() || self.output.is_some() || !self.readers.is_empty() {
            let _ = self.terminate("last-resort child cleanup");
        }
    }
}

enum ChildWaitFailure {
    Deadline,
    Ownership(io::Error),
}

impl fmt::Display for ChildWaitFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Deadline => formatter.write_str("child remained alive after the cleanup deadline"),
            Self::Ownership(error) => write!(formatter, "wait ownership lost: {error}"),
        }
    }
}

fn wait_child_bounded(child: &mut Child, timeout: Duration) -> Result<(), ChildWaitFailure> {
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait().map_err(ChildWaitFailure::Ownership)? {
            Some(_) => return Ok(()),
            None => {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    return Err(ChildWaitFailure::Deadline);
                }
                thread::park_timeout(remaining.min(Duration::from_millis(5)));
            }
        }
    }
}

enum ReaderJoinFailure {
    Pending(JoinHandle<()>),
    Panicked,
}

fn join_reader_bounded(reader: JoinHandle<()>, timeout: Duration) -> Result<(), ReaderJoinFailure> {
    let deadline = Instant::now() + timeout;
    while !reader.is_finished() {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(ReaderJoinFailure::Pending(reader));
        }
        thread::park_timeout(remaining.min(Duration::from_millis(5)));
    }
    reader.join().map_err(|_| ReaderJoinFailure::Panicked)
}

fn combine_reason(primary: String, cleanup: Option<String>) -> String {
    match cleanup {
        Some(cleanup) => format!("{primary}; cleanup also failed: {cleanup}"),
        None => primary,
    }
}

fn spawn_reader<R>(
    stream: OutputStream,
    mut reader: R,
    sender: SyncSender<OutputEvent>,
) -> io::Result<JoinHandle<()>>
where
    R: Read + Send + 'static,
{
    thread::Builder::new()
        .name(match stream {
            OutputStream::Stdout => "a42-server-stdout".into(),
            OutputStream::Stderr => "a42-server-stderr".into(),
        })
        .spawn(move || {
            let mut buffer = [0_u8; 1024];
            let mut line = Vec::with_capacity(128);
            loop {
                match reader.read(&mut buffer) {
                    Ok(0) => {
                        if !line.is_empty() && sender.send(OutputEvent::Line(stream, line)).is_err() {
                            return;
                        }
                        let _ = sender.send(OutputEvent::Closed(stream));
                        return;
                    }
                    Ok(count) => {
                        for byte in buffer[..count].iter().copied() {
                            if byte == b'\n' {
                                if line.last() == Some(&b'\r') {
                                    line.pop();
                                }
                                if sender.send(OutputEvent::Line(stream, std::mem::take(&mut line))).is_err() {
                                    return;
                                }
                            } else {
                                if line.len() >= MAX_LINE_BYTES {
                                    let _ = sender.send(OutputEvent::Failed(
                                        stream,
                                        format!("line exceeded {MAX_LINE_BYTES} bytes"),
                                    ));
                                    let _ = sender.send(OutputEvent::Closed(stream));
                                    return;
                                }
                                line.push(byte);
                            }
                        }
                    }
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(error) => {
                        let _ = sender.send(OutputEvent::Failed(stream, error.to_string()));
                        let _ = sender.send(OutputEvent::Closed(stream));
                        return;
                    }
                }
            }
        })
}

fn verify_written_pair(
    root: &Path,
    binding: &PairReportBinding,
    release: &a2_release::InspectedRelease,
    server_digest: &str,
    adapter_digest: &str,
) -> Result<(), A42Error> {
    let path = root.join(".work/evidence").join(&binding.path);
    let (bytes, _) = read_regular_file(&path)?;
    if blake3::hash(&bytes).to_hex().as_str() != binding.blake3 {
        return Err(A42Error::PairReport("written report digest differs from its binding".into()));
    }
    let release_id = release.id().hex();
    let release_manifest_digest = release.manifest_digest().hex();
    let report: Vec<Value> = serde_json::from_slice(&bytes).map_err(|error| A42Error::PairReport(error.to_string()))?;
    let header = report.first().and_then(Value::as_object).ok_or_else(|| {
        A42Error::PairReport("written report has no header".into())
    })?;
    let subject = header.get("subject").ok_or_else(|| A42Error::PairReport("missing typed execution subject".into()))?;
    if header.get("schema").and_then(Value::as_str) != Some(crate::matrix::PAIR_REPORT_SCHEMA)
        || header.get("producer").and_then(Value::as_str) != Some("captured-a42-server")
        || header.get("qualification").and_then(Value::as_str) != Some("developmental-unqualified")
        || header.get("release_usage").and_then(Value::as_str) != Some("executed-server-artifact")
        || subject["kind"].as_str() != Some("actual-server")
        || header.get("evidence_type").and_then(Value::as_str) != Some("boundary")
        || header.get("release_id").and_then(Value::as_str) != Some(release_id.as_str())
        || header.get("release_manifest_digest").and_then(Value::as_str) != Some(release_manifest_digest.as_str())
        || subject["baseline_executable_digest"].as_str() != Some(server_digest)
        || subject["variant_executable_digest"].as_str() != Some(server_digest)
        || subject["driver_digest"].as_str() != Some(adapter_digest)
        || header.get("contrast_field").and_then(Value::as_str) != Some(CONTRAST_FIELD)
    {
        return Err(A42Error::PairReport(
            "written report header does not match the inspected release and executable snapshots".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::os::unix::fs::PermissionsExt;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::OnceLock;

    static NEXT_SCRATCH: AtomicUsize = AtomicUsize::new(0);
    static FIXTURE_RELEASE: OnceLock<a2_release::LoadedRelease> = OnceLock::new();

    struct Scratch(PathBuf);

    impl Scratch {
        fn new() -> Self {
            let repository = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .canonicalize()
                .expect("repository root");
            let parent = repository.join(".work/tmp");
            fs::create_dir_all(&parent).expect("ignored scratch parent");
            let path = parent.join(format!(
                "matrix-server-a42-{}-{}",
                std::process::id(),
                NEXT_SCRATCH.fetch_add(1, Ordering::Relaxed),
            ));
            fs::create_dir(&path).expect("exclusive A42 scratch directory");
            fs::create_dir(path.join("repo")).expect("test repository");
            fs::create_dir(path.join("repo/.work")).expect("test evidence root");
            fs::create_dir(path.join("repo/.work/tmp")).expect("test temp root");
            fs::create_dir(path.join("state")).expect("fake server state");
            Self(path)
        }

        fn repo(&self) -> PathBuf {
            self.0.join("repo")
        }

        fn state(&self) -> PathBuf {
            self.0.join("state")
        }

        fn release(&self) -> a2_release::InspectedRelease {
            static RELEASE_TREE: OnceLock<PathBuf> = OnceLock::new();
            let loaded = FIXTURE_RELEASE.get_or_init(|| {
                let tree = RELEASE_TREE.get_or_init(|| {
                    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")
                });
                a2_cardinal::release::compile_release(
                    a2_cardinal::release::BuildOptions {
                        world: tree.clone(),
                        battle: tree.clone(),
                        narration: tree.clone(),
                        overlays: Vec::new(),
                        players: Some(3),
                        floors: Some(1),
                        calibration: None,
                    },
                    &a2_release::EngineDescriptor::current(),
                )
                .expect("synthetic release fixture")
            });
            let path = self.repo().join("release");
            loaded.write_to(&path).expect("write synthetic release fixture");
            a2_release::inspect(&path).expect("inspect synthetic release fixture")
        }

        fn fake_server(&self) -> PathBuf {
            let path = self.0.join("fake-a2-server.sh");
            let script = r##"#!/bin/sh
state="$A2_A42_FAKE_STATE"
mode="$A2_A42_FAKE_MODE"
case "$1" in
  migrate) exit 0 ;;
  init)
    if [ "$mode" = init-failure ]; then printf 'refused\n' >&2; exit 7; fi
    if [ "$mode" = init-timeout ]; then exec /bin/sleep 5; fi
    realm="$3"
    [ "$5" = 17 ] || exit 8
    printf '0\n' > "$state/$realm.position"
    printf '0\n' > "$state/$realm.writers"
    exit 0
    ;;
  health)
    realm="$3"
    IFS= read -r position < "$state/$realm.position"
    IFS= read -r writers < "$state/$realm.writers"
    epoch=$((writers + 1))
    printf '{"realm":"%s","epoch":"%s","position":"%s","horizon":{"minute":0,"subminute_millis":0},"mode":"running","pending":0,"unpublished":0}\n' "$realm" "$epoch" "$position"
    exit 0
    ;;
  writer)
    realm="$3"
    IFS= read -r writers < "$state/$realm.writers"
    writers=$((writers + 1))
    printf '%s\n' "$writers" > "$state/$realm.writers"
    epoch=$((writers + 1))
    if [ "$mode" = no-ready ]; then exec /bin/sleep 5; fi
    if [ "$mode" = descendant-pipe ]; then
      /bin/sleep 600 &
      printf '%s\n' "$!" > "$state/descendant.pid"
      printf '{"ready":false,"epoch":"%s"}\n' "$epoch"
      exit 0
    fi
    printf '{"ready":true,"epoch":"%s"}\n' "$epoch"
    IFS= read -r command || exit 0
    [ "$command" = 'advance 1' ] || { printf 'unexpected writer command\n' >&2; exit 10; }
    if [ "$writers" = 1 ]; then
      if [ "$mode" = stale-wrong-error ]; then
        printf '{"error":"writer is not fenced; a different error occurred"}\n'
        exit 1
      elif [ "$mode" = contradictory ]; then
        printf '{"ok":true}\n'
        printf '1\n' > "$state/$realm.position"
        while IFS= read -r command; do :; done
      else
        printf '{"error":"writer fenced or committed position changed"}\n'
        exit 1
      fi
    else
      if [ "$mode" = current-conflicting ]; then
        printf '{"ok":true,"error":"advance rejected"}\n'
        printf '1\n' > "$state/$realm.position"
        while IFS= read -r command; do :; done
      elif [ "$mode" = control-failure ]; then
        printf '{"error":"writer fenced or committed position changed"}\n'
        exit 1
      fi
      printf '{"ok":true}\n'
      printf '1\n' > "$state/$realm.position"
      while IFS= read -r command; do :; done
    fi
    ;;
  *) printf 'unknown command\n' >&2; exit 9 ;;
esac
"##;
            fs::write(&path, script).expect("write fake server executable");
            let mut permissions = fs::metadata(&path).expect("fake server metadata").permissions();
            permissions.set_mode(0o755);
            fs::set_permissions(&path, permissions).expect("make fake server executable");
            path
        }

        fn launch(&self, mode: &str) -> ProcessLaunch {
            ProcessLaunch {
                environment: vec![
                    ("A2_A42_FAKE_STATE".into(), self.state().into_os_string()),
                    ("A2_A42_FAKE_MODE".into(), mode.into()),
                ],
            }
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).expect("remove owned A42 scratch directory");
        }
    }

    fn inputs<'a>(
        scratch: &Scratch,
        release: &'a a2_release::InspectedRelease,
        server: &Path,
    ) -> A42PairInputs<'a> {
        let adapter = std::env::current_exe().expect("adapter test executable");
        A42PairInputs::new(
            &scratch.repo(),
            &scratch.repo().join("release"),
            release,
            server,
            &adapter,
            "postgres://tester@127.0.0.1:55432/a42",
        )
        .expect("explicit disposable loopback database input")
    }

    fn timeouts(timeout: Duration) -> ProcessTimeouts {
        ProcessTimeouts {
            command: timeout,
            writer_response: timeout,
            process_exit: timeout,
            cleanup: timeout,
        }
    }

    fn finished_supervised_child<'invocation>(
        scratch: &Scratch,
        guard: &ReapingGuard<'invocation>,
    ) -> SupervisedChild<'invocation> {
        let mut child = SupervisedChild::spawn(
            guard,
            &scratch.repo(),
            Path::new("/bin/sh"),
            &ProcessLaunch::default(),
            "test child completion",
            [OsString::from("-c"), OsString::from("exit 0")],
            false,
            Duration::from_secs(1),
        )
        .expect("spawn supervised test child");
        child
            .wait_for_exit(Duration::from_secs(1), "test child completion")
            .expect("finish supervised test child");
        assert!(child.child.is_none(), "completion reaps the direct child");
        child
    }

    struct LiveProcessGroupSurrogate {
        child: Child,
        input: Option<ChildStdin>,
        output: BufReader<std::process::ChildStdout>,
    }

    impl LiveProcessGroupSurrogate {
        fn spawn() -> Self {
            let mut command = Command::new("/bin/cat");
            command
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null());
            #[cfg(unix)]
            {
                use std::os::unix::process::CommandExt;
                command.process_group(0);
            }
            let mut child = command.spawn().expect("spawn test-owned group surrogate");
            let input = child.stdin.take().expect("surrogate stdin pipe");
            let output = child.stdout.take().expect("surrogate stdout pipe");
            Self {
                child,
                input: Some(input),
                output: BufReader::new(output),
            }
        }

        fn assert_responds(&mut self, request: &str) {
            let input = self.input.as_mut().expect("surrogate input remains open");
            writeln!(input, "{request}")
                .and_then(|()| input.flush())
                .expect("test-owned surrogate still accepts input");
            let mut response = String::new();
            let bytes = self
                .output
                .read_line(&mut response)
                .expect("read test-owned surrogate response");
            assert_ne!(bytes, 0, "test-owned surrogate remains responsive");
            assert_eq!(response, format!("{request}\n"));
        }
    }

    impl Drop for LiveProcessGroupSurrogate {
        fn drop(&mut self) {
            self.input.take();
            if matches!(self.child.try_wait(), Ok(None)) {
                let _ = self.child.kill();
            }
            let _ = wait_child_bounded(&mut self.child, Duration::from_secs(1));
        }
    }
    fn pair_report_exists(root: &Path) -> bool {
        root.join(".work/evidence/matrix/A42/A42--A42-current-owner.json")
            .exists()
    }

    #[test]
    fn repeated_cleanup_of_consumed_group_keeps_independent_surrogate_alive() {
        let scratch = Scratch::new();
        let mut invocation = InvocationOwner::new(Duration::from_secs(1));
        let guard = ReapingGuard::test_guard(&invocation);
        let mut finished = finished_supervised_child(&scratch, &guard);
        let mut surrogate = LiveProcessGroupSurrogate::spawn();

        finished
            .terminate("repeated child cleanup")
            .expect("repeated cleanup is harmless");
        surrogate.assert_responds("still-owned");
        drop(finished);
        surrogate.assert_responds("still-owned-after-drop");
        drop(surrogate);
        drop(guard);
        invocation.shutdown().expect("all child groups are reaped");
    }

    #[test]
    fn dropping_finished_child_keeps_independent_surrogate_alive() {
        let scratch = Scratch::new();
        let mut invocation = InvocationOwner::new(Duration::from_secs(1));
        let guard = ReapingGuard::test_guard(&invocation);
        let finished = finished_supervised_child(&scratch, &guard);
        let mut surrogate = LiveProcessGroupSurrogate::spawn();

        drop(finished);
        surrogate.assert_responds("still-owned");
        drop(surrogate);
        drop(guard);
        invocation.shutdown().expect("all child groups are reaped");
    }

    #[test]
    fn pending_reader_is_retained_and_blocks_the_next_child_phase() {
        let scratch = Scratch::new();
        let mut invocation = InvocationOwner::new(Duration::from_millis(50));
        let guard = ReapingGuard::test_guard(&invocation);
        let mut finished = finished_supervised_child(&scratch, &guard);
        let (release, wait) = mpsc::channel();
        finished.readers.push(thread::spawn(move || {
            wait.recv().expect("test-owned reader release");
        }));

        let cleanup = finished
            .terminate("pending reader control")
            .expect_err("unresolved reader cleanup must be reported");
        assert!(matches!(cleanup, A42Error::Cleanup { .. }));
        assert!(ensure_a42_active(&guard).is_err());

        let next_phase = scratch.repo().join("next-a42-phase");
        let next = SupervisedChild::spawn(
            &guard,
            &scratch.repo(),
            Path::new("/usr/bin/touch"),
            &ProcessLaunch::default(),
            "next phase control",
            [next_phase.as_os_str().to_owned()],
            false,
            Duration::from_millis(50),
        );
        assert!(next.is_err(), "a pending worker must forbid another child phase");
        assert!(!next_phase.exists(), "the rejected next phase must not launch");
        drop(next);

        release.send(()).expect("release test-owned reader");
        drop(finished);
        drop(guard);
        assert!(invocation.shutdown().is_err(), "pending cleanup remains visible at shutdown");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn lost_wait_ownership_transfers_child_and_fences_next_phase() {
        const ECHILD_ERRNO: i32 = 10;

        let scratch = Scratch::new();
        let mut invocation = InvocationOwner::new(Duration::from_secs(1));
        let guard = ReapingGuard::test_guard(&invocation);
        let mut child = SupervisedChild::spawn(
            &guard,
            &scratch.repo(),
            Path::new("/bin/cat"),
            &ProcessLaunch::default(),
            "wait ownership control",
            [],
            true,
            Duration::from_secs(1),
        )
        .expect("spawn scratch-owned child");

        let error = child
            .handle_child_exit_observation(Err(io::Error::from_raw_os_error(ECHILD_ERRNO)))
            .expect_err("lost wait ownership is reported");
        assert!(matches!(error, A42Error::Protocol { action, .. } if action == "wait ownership control"));
        assert!(child.child.is_none(), "the member must leave local ownership before error presentation");
        assert!(guard.ensure_active().is_err(), "lost wait ownership forbids another phase");

        child.send_line("still-live-after-wait-error").expect("existing child remains usable for drain");
        child.input.take();
        child
            .collect_until_closed(Instant::now() + Duration::from_secs(1), "wait ownership control")
            .expect("scratch child exits after its input is released");
        assert_eq!(child.stdout, "still-live-after-wait-error\n");
        child.terminate("wait ownership cleanup").expect("reserved group cleanup completes");
        drop(child);
        drop(guard);
        assert!(invocation.shutdown().is_err(), "the transferred member remains reported at shutdown");
    }

    #[test]
    fn joined_reader_panics_fence_cleanup_and_keep_its_terminal_error() {
        let scratch = Scratch::new();
        let mut invocation = InvocationOwner::new(Duration::from_secs(1));
        let guard = ReapingGuard::test_guard(&invocation);
        let mut finished = finished_supervised_child(&scratch, &guard);

        finished.readers.push(thread::spawn(|| panic!("test-owned joined reader failure")));
        let joined = finished
            .join_readers("reader join control")
            .expect_err("joined reader panic is a cleanup failure");
        assert!(matches!(joined, A42Error::Cleanup { .. }));
        assert!(guard.ensure_active().is_err(), "a joined worker failure fences the invocation");

        finished.readers.push(thread::spawn(|| panic!("test-owned termination reader failure")));
        let terminated = finished
            .terminate("reader termination control")
            .expect_err("termination must retain fully observed cleanup failure");
        assert!(matches!(terminated, A42Error::Cleanup { .. }));
        let repeated = finished
            .terminate("reader termination retry")
            .expect_err("repeated cleanup must preserve the terminal failure");
        assert!(matches!(
            repeated,
            A42Error::Cleanup { action, reason }
                if action == "reader termination control" && reason.contains("output reader panicked")
        ));

        drop(finished);
        drop(guard);
        assert!(invocation.shutdown().unwrap_err().contains("output reader panicked"));
    }

    #[test]
    fn retained_pair_publication_never_replaces_an_existing_report() {
        let scratch = Scratch::new();
        let stage = PairStage::new(&scratch.repo()).expect("exclusive pair stage");
        let relative = format!("matrix/{CASE_ID}/{CASE_ID}--{CONTROL_ID}.json");
        let staged_report = stage.root.join(".work/evidence").join(&relative);
        fs::create_dir_all(staged_report.parent().expect("staged report parent"))
            .expect("staged report directory");
        let original = b"original immutable report";
        fs::write(&staged_report, original).expect("write staged report");
        let original_binding = PairReportBinding {
            path: relative.clone(),
            blake3: blake3::hash(original).to_hex().to_string(),
        };
        publish_pair_report(&scratch.repo(), &stage, &original_binding)
            .expect("publish initial report");

        let replacement_stage = PairStage::new(&scratch.repo()).expect("replacement pair stage");
        let replacement_path = replacement_stage.root.join(".work/evidence").join(&relative);
        fs::create_dir_all(replacement_path.parent().expect("replacement report parent"))
            .expect("replacement report directory");
        let replacement = b"replacement report";
        fs::write(&replacement_path, replacement).expect("write replacement staged report");
        let replacement_binding = PairReportBinding {
            path: relative,
            blake3: blake3::hash(replacement).to_hex().to_string(),
        };
        assert!(publish_pair_report(&scratch.repo(), &replacement_stage, &replacement_binding).is_err());
        assert_eq!(
            fs::read(scratch.repo().join(".work/evidence").join(original_binding.path))
                .expect("retained report"),
            original,
        );
    }

    struct DescendantCleanup(PathBuf);

    impl Drop for DescendantCleanup {
        fn drop(&mut self) {
            kill_test_descendant(&self.0);
        }
    }

    fn kill_test_descendant(pid_path: &Path) {
        let Ok(pid) = fs::read_to_string(pid_path) else {
            return;
        };
        let _ = Command::new("/bin/kill")
            .arg("-KILL")
            .arg(pid.trim())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }

    #[cfg(target_os = "linux")]
    fn test_descendant_is_alive(pid_path: &Path) -> bool {
        let pid = match fs::read_to_string(pid_path) {
            Ok(pid) => pid.trim().parse::<u32>().expect("descendant writes a numeric pid"),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return false,
            Err(error) => panic!("cannot read descendant pid: {error}"),
        };
        let status = match fs::read_to_string(format!("/proc/{pid}/status")) {
            Ok(status) => status,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return false,
            Err(error) => panic!("cannot read descendant process state: {error}"),
        };
        // An orphan zombie is already terminated and cannot retain a pipe; its
        // external reaper controls removal of the remaining process-table entry.
        let state = status.lines().find_map(|line| line.strip_prefix("State:"))
            .and_then(|state| state.split_whitespace().next()).expect("proc status contains State");
        !matches!(state,"Z" | "X")
    }

    #[test]
    fn actual_cli_dispatch_writes_a_manual_contract_boundary_pair() {
        let scratch = Scratch::new();
        let release = scratch.release();
        let server = scratch.fake_server();
        let inputs = inputs(&scratch, &release, &server);
        let binding = produce_a42_pair_with(
            inputs,
            scratch.launch("success"),
            timeouts(Duration::from_secs(2)),
        )
        .expect("complete actual-CLI-shaped pair");
        assert_eq!(binding.path, "matrix/A42/A42--A42-current-owner.json");
        let report_path = scratch.repo().join(".work/evidence").join(binding.path);
        let records: Vec<Value> = serde_json::from_slice(&fs::read(report_path).unwrap()).unwrap();
        assert_eq!(records[0]["evidence_type"], "boundary");
        assert_eq!(records[1]["input"]["advance_target"], "old");
        assert_eq!(records[2]["input"]["advance_target"], "current");
        assert_eq!(records[1]["baseline_expected"], records[1]["baseline_observed"]);
        assert_eq!(records[2]["baseline_expected"], records[2]["baseline_observed"]);
        assert_eq!(records[1]["baseline_observed"]["head"]["position"], "0");
        assert_eq!(records[2]["baseline_observed"]["head"]["position"], "1");
    }

    #[test]
    fn a_contradictory_stale_writer_result_never_writes_a_pair() {
        let scratch = Scratch::new();
        let release = scratch.release();
        let server = scratch.fake_server();
        let inputs = inputs(&scratch, &release, &server);
        assert!(matches!(
            produce_a42_pair_with(inputs, scratch.launch("contradictory"), timeouts(Duration::from_secs(2))),
            Err(A42Error::Protocol { .. }) | Err(A42Error::Contract(_))
        ));
        assert!(!pair_report_exists(&scratch.repo()));
    }

    #[test]
    fn a_failed_server_init_cannot_be_reported_as_engine_compatibility() {
        let scratch = Scratch::new();
        let release = scratch.release();
        let server = scratch.fake_server();
        let inputs = inputs(&scratch, &release, &server);
        assert!(matches!(
            produce_a42_pair_with(inputs, scratch.launch("init-failure"), timeouts(Duration::from_secs(2))),
            Err(A42Error::ChildFailed { action, .. }) if action == "release initialization"
        ));
        assert!(!pair_report_exists(&scratch.repo()));
    }

    #[test]
    fn a_failed_current_owner_control_cannot_write_a_pair() {
        let scratch = Scratch::new();
        let release = scratch.release();
        let server = scratch.fake_server();
        let inputs = inputs(&scratch, &release, &server);
        assert!(matches!(
            produce_a42_pair_with(inputs, scratch.launch("control-failure"), timeouts(Duration::from_secs(2))),
            Err(A42Error::Protocol { action, .. }) if action == "current-writer advance"
        ));
        assert!(!pair_report_exists(&scratch.repo()));
    }

    #[test]
    fn current_owner_success_with_an_error_field_is_rejected() {
        let scratch = Scratch::new();
        let release = scratch.release();
        let server = scratch.fake_server();
        let inputs = inputs(&scratch, &release, &server);
        assert!(matches!(
            produce_a42_pair_with(inputs, scratch.launch("current-conflicting"), timeouts(Duration::from_secs(2))),
            Err(A42Error::Protocol { action, .. }) if action == "current-writer advance"
        ));
        assert!(!pair_report_exists(&scratch.repo()));
    }

    #[test]
    fn stale_writer_error_must_match_the_exact_fencing_contract() {
        let scratch = Scratch::new();
        let release = scratch.release();
        let server = scratch.fake_server();
        let inputs = inputs(&scratch, &release, &server);
        assert!(matches!(
            produce_a42_pair_with(inputs, scratch.launch("stale-wrong-error"), timeouts(Duration::from_secs(2))),
            Err(A42Error::Contract(_))
        ));
        assert!(!pair_report_exists(&scratch.repo()));
    }

    #[test]
    fn subject_change_after_report_creation_cannot_leave_a_passing_pair() {
        let scratch = Scratch::new();
        let release = scratch.release();
        let server = scratch.fake_server();
        let inputs = inputs(&scratch, &release, &server);
        let changed_server = server.clone();
        assert!(matches!(
            produce_a42_pair_with_after_report(
                inputs,
                scratch.launch("success"),
                timeouts(Duration::from_secs(2)),
                move |report_path| {
                    assert!(report_path.is_file(), "pair report exists before the final subject check");
                    fs::write(changed_server, b"changed selected executable").expect("change selected executable");
                },
            ),
            Err(A42Error::Contract(_))
        ));
        assert!(!pair_report_exists(&scratch.repo()));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_writer_wrapper_cannot_leave_a_descendant_holding_output_open() {
        let scratch = Scratch::new();
        let release = scratch.release();
        let server = scratch.fake_server();
        let inputs = inputs(&scratch, &release, &server);
        let descendant = scratch.state().join("descendant.pid");
        let launch = scratch.launch("descendant-pipe");
        let _cleanup = DescendantCleanup(descendant.clone());
        let returned_before_owner_fallback = std::thread::scope(|scope| {
            let (sender, receiver) = mpsc::channel();
            let worker = scope.spawn(move || {
                let result = produce_a42_pair_with(
                    inputs,
                    launch,
                    timeouts(Duration::from_millis(100)),
                );
                sender.send(result).expect("return producer result to owning test");
            });
            let (returned, result) = match receiver.recv_timeout(Duration::from_secs(3)) {
                Ok(result) => (true, result),
                Err(RecvTimeoutError::Timeout) => {
                    kill_test_descendant(&descendant);
                    let result = receiver.recv().expect("producer completes after owner fallback kill");
                    (false, result)
                }
                Err(RecvTimeoutError::Disconnected) => panic!("producer worker exited without a result"),
            };
            worker.join().expect("join producer worker");
            assert!(result.is_err(), "invalid readiness must fail");
            (returned, result)
        });
        assert!(
            returned_before_owner_fallback.0,
            "producer must not wait for a descendant-held pipe; result after fallback was {:?}",
            returned_before_owner_fallback.1
        );
        assert!(!test_descendant_is_alive(&descendant));
        assert!(!pair_report_exists(&scratch.repo()));
    }

    #[test]
    fn startup_without_a_ready_record_times_out_and_is_reaped_without_evidence() {
        let scratch = Scratch::new();
        let release = scratch.release();
        let server = scratch.fake_server();
        let inputs = inputs(&scratch, &release, &server);
        assert!(matches!(
            produce_a42_pair_with(inputs, scratch.launch("no-ready"), timeouts(Duration::from_millis(80))),
            Err(A42Error::Timeout { action, .. }) if action == "writer readiness"
        ));
        assert!(!pair_report_exists(&scratch.repo()));
    }

    #[test]
    fn a_hung_server_cli_times_out_and_is_reaped_without_evidence() {
        let scratch = Scratch::new();
        let release = scratch.release();
        let server = scratch.fake_server();
        let inputs = inputs(&scratch, &release, &server);
        assert!(matches!(
            produce_a42_pair_with(inputs, scratch.launch("init-timeout"), timeouts(Duration::from_millis(80))),
            Err(A42Error::Timeout { action, .. }) if action == "release initialization"
        ));
        assert!(!pair_report_exists(&scratch.repo()));
    }

    #[test]
    fn wrong_loopback_scope_is_rejected_before_any_cli_dispatch() {
        assert!(DisposableLoopbackDatabaseUrl::new("postgres://u@remote.test/db").is_err());
        assert!(DisposableLoopbackDatabaseUrl::new("postgres://u@localhost/db").is_err());
        assert!(DisposableLoopbackDatabaseUrl::new("postgres://u:secret@127.0.0.1:55432/db").is_err());
        assert!(DisposableLoopbackDatabaseUrl::new("postgres://u@127.0.0.1:55432/db").is_ok());
    }
}
