//! Typed entry points for the campaign's qualification workflows.
//!
//! The caller supplies the existing proof, adapter, register and dossier APIs. This
//! module fixes the required order and records every result, including checks after a
//! failure, so a partial run cannot look complete.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::profiles::Profile;
use crate::status::{self, Status};

const POSTGRES_IMAGE: &str = "postgres:18";
const DATABASE_NAME: &str = "aincrad";
const DATABASE_USER: &str = "aincrad";
const DRIVER_TIMEOUT: Duration = Duration::from_secs(600);
const DATABASE_START_TIMEOUT: Duration = Duration::from_secs(60);

static NEXT_SCRATCH_ID: AtomicU64 = AtomicU64::new(0);

/// Required independent checks for a `reference-v1` qualification run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum FullCheck {
    ProofSpine,
    NegativeFixtures,
    ReferenceConformance,
    ReleaseCorpus,
    InformationCases,
    ContractEvidence,
    Coverage,
    Matrix,
    MutationEvidence,
}

impl FullCheck {
    pub const ALL: [Self; 9] = [
        Self::ProofSpine,
        Self::NegativeFixtures,
        Self::ReferenceConformance,
        Self::ReleaseCorpus,
        Self::InformationCases,
        Self::ContractEvidence,
        Self::Coverage,
        Self::Matrix,
        Self::MutationEvidence,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Self::ProofSpine => "proof-spine",
            Self::NegativeFixtures => "negative-fixtures",
            Self::ReferenceConformance => "reference-conformance",
            Self::ReleaseCorpus => "release-corpus",
            Self::InformationCases => "information-cases",
            Self::ContractEvidence => "contract-evidence",
            Self::Coverage => "coverage",
            Self::Matrix => "matrix",
            Self::MutationEvidence => "mutation-evidence",
        }
    }

    /// These checks must return their individual rows as well as an aggregate status.
    const fn requires_rows(self) -> bool {
        matches!(
            self,
            Self::ReferenceConformance
                | Self::ReleaseCorpus
                | Self::InformationCases
                | Self::ContractEvidence
                | Self::Coverage
                | Self::Matrix
                | Self::MutationEvidence
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ItemResult {
    pub id: String,
    pub status: Status,
    pub details: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckResult {
    pub status: Status,
    pub details: Vec<String>,
    pub rows: Vec<ItemResult>,
}

impl CheckResult {
    pub fn status(status: Status) -> Self {
        Self {
            status,
            details: Vec::new(),
            rows: Vec::new(),
        }
    }

    pub fn rows(rows: Vec<ItemResult>) -> Self {
        let status = status::aggregate(rows.iter().map(|row| row.status));
        Self {
            status,
            details: Vec::new(),
            rows,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CheckReport {
    pub check: FullCheck,
    pub status: Status,
    pub details: Vec<String>,
    pub rows: Vec<ItemResult>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FullReport {
    pub profile: String,
    pub status: Status,
    pub checks: Vec<CheckReport>,
}

/// Run every required check in stable order and retain all class and row statuses.
/// A check error is recorded and later checks still run.
pub fn run_full(
    profile: Profile,
    mut run: impl FnMut(FullCheck, Profile) -> Result<CheckResult, String>,
) -> FullReport {
    let mut checks = Vec::with_capacity(FullCheck::ALL.len());
    for check in FullCheck::ALL {
        let result = match run(check, profile) {
            Ok(result) => result,
            Err(error) => CheckResult {
                status: Status::Fail,
                details: vec![error],
                rows: vec![ItemResult {
                    id: format!("{}/runner", check.id()),
                    status: Status::Fail,
                    details: vec!["workflow step did not produce a complete report".into()],
                }],
            },
        };
        checks.push(normalize_report(check, result));
    }
    let status = status::aggregate(
        checks
            .iter()
            .flat_map(|check| std::iter::once(check.status).chain(check.rows.iter().map(|row| row.status))),
    );
    FullReport {
        profile: profile.id().to_string(),
        status,
        checks,
    }
}

fn normalize_report(check: FullCheck, mut result: CheckResult) -> CheckReport {
    let mut seen = BTreeSet::new();
    if result.rows.iter().any(|row| !seen.insert(row.id.as_str())) {
        result.status = Status::Fail;
        result.details.push("workflow report contains duplicate row identities".into());
    }
    result.status = status::aggregate(
        std::iter::once(result.status).chain(result.rows.iter().map(|row| row.status)),
    );
    if check.requires_rows() && result.rows.is_empty() {
        if result.status == Status::Pass {
            result.status = Status::NotRun;
        }
        result.details.push("required row-level report is absent".into());
    }
    CheckReport {
        check,
        status: result.status,
        details: result.details,
        rows: result.rows,
    }
}

/// The exact inputs needed to nominate one release and executable for a dossier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseRequest {
    release: PathBuf,
    engine: PathBuf,
    profile: Profile,
    evidence: PathBuf,
}

impl ReleaseRequest {
    pub fn new(
        release: PathBuf,
        engine: PathBuf,
        profile: &str,
        evidence: PathBuf,
    ) -> Result<Self, String> {
        Ok(Self {
            release: absolute_path("RELEASE", release)?,
            engine: absolute_path("ENGINE", engine)?,
            profile: profile_from_id(profile)?,
            evidence: absolute_path("EVIDENCE", evidence)?,
        })
    }

    pub fn release(&self) -> &Path {
        &self.release
    }

    pub fn engine(&self) -> &Path {
        &self.engine
    }

    pub const fn profile(&self) -> Profile {
        self.profile
    }

    pub fn evidence(&self) -> &Path {
        &self.evidence
    }
}

/// The retained dossier directory to verify and independently replay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReproduceRequest {
    evidence: PathBuf,
}

impl ReproduceRequest {
    pub fn new(evidence: PathBuf) -> Result<Self, String> {
        Ok(Self {
            evidence: absolute_path("EVIDENCE", evidence)?,
        })
    }

    pub fn evidence(&self) -> &Path {
        &self.evidence
    }
}

pub fn profile_from_id(value: &str) -> Result<Profile, String> {
    Profile::of_id(value).ok_or_else(|| format!("unknown verification profile: {value}"))
}

fn absolute_path(name: &str, path: PathBuf) -> Result<PathBuf, String> {
    if path.is_absolute() {
        Ok(path)
    } else {
        Err(format!("{name} must be an absolute path: {}", path.display()))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DrillCase {
    pub id: String,
    pub status: Status,
    pub evidence: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DrillReport {
    pub status: Status,
    pub cases: Vec<DrillCase>,
    pub reason: Option<String>,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DrillHeader {
    actual_server_digest: String,
    driver_digest: String,
    evidence: String,
    release: String,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct DriverDrillRecord {
    case: String,
    status: Status,
    host: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    boundary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fault: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    event: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    historical_receipts_after_revoke: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    scope: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    altered_digest: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    application_order: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    normalized_applications: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    suffix_controls: Option<String>,
}

const REQUIRED_DRILL_CASES: &[&str] = &[
    "A41-before-commit",
    "A41-killed-before-commit",
    "A42",
    "A41-after-commit",
    "A41-lost-commit-ack",
    "A41-after-publish-before-ack",
    "A44",
    "A43-corrupt",
    "A43-missing-release",
    "A43-gap",
    "A43-wrong-build",
    "A43-altered-executable",
    "A06-applied-wait-retry",
];

/// Build a temporary release, then run the actual server drills against a disposable
/// PostgreSQL 18 container. All database bytes and the temporary release belong to an
/// exclusive directory under the primary repository's `.work/tmp`.
pub fn run_local_drills(repo_root: &Path) -> Result<DrillReport, String> {
    let primary_root = primary_root(repo_root)?;
    let temp_root = work_tmp(&primary_root)?;
    let mut scratch = ScratchDir::create(&temp_root)?;
    let release = scratch.path.join("release");
    let server = repo_root.join("target/iteration/a2-server");
    let cardinal = repo_root.join("target/iteration/a2-cardinal");
    let driver = current_exe_sibling("a2-verification-drills")?;
    require_regular_file(&server, "actual a2-server executable")?;
    require_regular_file(&cardinal, "a2-cardinal executable")?;
    require_regular_file(&driver, "a2-verification-drills executable")?;

    let built = Command::new(&cardinal)
        .args(["release", "build", "content", "--out"])
        .arg(&release)
        .env("TMPDIR", &temp_root)
        .current_dir(repo_root)
        .output()
        .map_err(|e| format!("cannot run a2-cardinal: {e}"))?;
    if !built.status.success() {
        return Err(format!(
            "temporary drill release build failed: {}{}",
            String::from_utf8_lossy(&built.stdout),
            String::from_utf8_lossy(&built.stderr)
        ));
    }
    let release = release
        .canonicalize()
        .map_err(|e| format!("temporary drill release was not created: {e}"))?;
    let server = server
        .canonicalize()
        .map_err(|e| format!("cannot resolve actual a2-server executable: {e}"))?;
    let driver = driver
        .canonicalize()
        .map_err(|e| format!("cannot resolve a2-verification-drills executable: {e}"))?;

    let mut postgres = Postgres18::create(&scratch.path)?;
    let result = (|| {
        let database_url = postgres.start()?;
        run_drill_driver(&driver, &server, &release, &database_url, &temp_root, &scratch.path)
    })();
    let container_cleanup = postgres.cleanup();
    let scratch_cleanup = scratch.cleanup();
    combine_cleanup(result, [container_cleanup, scratch_cleanup])
}

fn combine_cleanup(
    mut result: Result<DrillReport, String>,
    cleanups: [Result<(), String>; 2],
) -> Result<DrillReport, String> {
    let failures: Vec<_> = cleanups.into_iter().filter_map(Result::err).collect();
    if failures.is_empty() {
        return result;
    }
    let cleanup = failures.join("; ");
    match &mut result {
        Ok(report) => {
            report.status = Status::Fail;
            report.reason = Some(match report.reason.take() {
                Some(reason) => format!("{reason}; cleanup failed: {cleanup}"),
                None => format!("cleanup failed: {cleanup}"),
            });
            Ok(result.expect("matched Ok above"))
        }
        Err(primary) => {
            primary.push_str(&format!("; cleanup also failed: {cleanup}"));
            result
        }
    }
}

fn run_drill_driver(
    driver: &Path,
    server: &Path,
    release: &Path,
    database_url: &str,
    temp_root: &Path,
    scratch: &Path,
) -> Result<DrillReport, String> {
    let stdout_path = scratch.join("drills.stdout");
    let stderr_path = scratch.join("drills.stderr");
    let server_digest = crate::evidence::digest_file(server)?;
    let driver_digest = crate::evidence::digest_file(driver)?;
    let stdout = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&stdout_path)
        .map_err(|e| format!("create drill stdout: {e}"))?;
    let stderr = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&stderr_path)
        .map_err(|e| format!("create drill stderr: {e}"))?;
    let mut command = Command::new(driver);
    command
        .env_clear()
        .env("TMPDIR", temp_root)
        .env("A2_SERVER_TEST_DATABASE", database_url)
        .env("A2_SERVER_TEST_BINARY", server)
        .env("A2_SERVER_TEST_RELEASE", release)
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::from(stderr));
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let child = command.spawn().map_err(|e| format!("start durability drills: {e}"))?;
    let mut child = ChildOwner::new(child);
    let (exit, timed_out, wait_error) = child.wait(DRIVER_TIMEOUT);
    let stdout = read_log(&stdout_path)?;
    let stderr = read_log(&stderr_path)?;
    if let Some(error) = wait_error {
        return Ok(DrillReport {
            status: Status::Fail,
            cases: Vec::new(),
            reason: Some(format!("durability drill process wait failed: {error}")),
            stdout,
            stderr,
        });
    }
    if timed_out {
        return Ok(DrillReport {
            status: Status::Inconclusive,
            cases: Vec::new(),
            reason: Some(format!("durability drills exceeded {} seconds", DRIVER_TIMEOUT.as_secs())),
            stdout,
            stderr,
        });
    }
    let Some(exit) = exit else {
        return Ok(DrillReport {
            status: Status::Fail,
            cases: Vec::new(),
            reason: Some("durability drill process ended without an exit status".into()),
            stdout,
            stderr,
        });
    };
    if !exit.success() {
        return Ok(DrillReport {
            status: Status::Fail,
            cases: Vec::new(),
            reason: Some(format!("durability drill process exited with {exit}")),
            stdout,
            stderr,
        });
    }
    let cases = parse_drill_cases(&stdout, &server_digest, &driver_digest, release)?;
    let status = status::aggregate(cases.iter().map(|case| case.status));
    Ok(DrillReport {
        status,
        cases,
        reason: None,
        stdout,
        stderr,
    })
}

fn parse_drill_cases(
    stdout: &str,
    expected_server_digest: &str,
    expected_driver_digest: &str,
    expected_release: &Path,
) -> Result<Vec<DrillCase>, String> {
    let expected_release = expected_release
        .to_str()
        .ok_or("drill release path must be UTF-8")?;
    let mut lines = stdout.lines().filter(|line| !line.trim().is_empty());
    let header_line = lines
        .next()
        .ok_or("durability drill omitted its subject metadata")?;
    let header: DrillHeader = a2_release::decode_json(header_line.as_bytes(), "durability drill header")
        .map_err(|error| format!("durability drill header: {error}"))?;
    if header.actual_server_digest != expected_server_digest
        || header.driver_digest != expected_driver_digest
        || header.evidence != "recovery-drill"
        || header.release != expected_release
    {
        return Err("durability drill subject metadata differs from the executed inputs".into());
    }

    let mut cases = Vec::new();
    let mut seen = BTreeSet::new();
    for line in lines {
        let record: DriverDrillRecord = a2_release::decode_json(line.as_bytes(), "durability drill case")
            .map_err(|error| format!("durability drill case: {error}"))?;
        if !seen.insert(record.case.clone()) {
            return Err(format!("durability drill repeated case {}", record.case));
        }
        validate_drill_record(&record)?;
        cases.push(DrillCase {
            id: record.case.clone(),
            status: record.status,
            evidence: serde_json::to_value(record)
                .map_err(|error| format!("serialize validated durability drill case: {error}"))?,
        });
    }
    let expected: BTreeSet<_> = REQUIRED_DRILL_CASES.iter().copied().collect();
    let actual: BTreeSet<_> = seen.iter().map(String::as_str).collect();
    if actual != expected {
        let missing: Vec<_> = expected.difference(&actual).copied().collect();
        let extra: Vec<_> = actual.difference(&expected).copied().collect();
        return Err(format!(
            "durability drill case set is incomplete or unexpected (missing {missing:?}, extra {extra:?})"
        ));
    }
    Ok(cases)
}

fn validate_drill_record(record: &DriverDrillRecord) -> Result<(), String> {
    let expected_host = match record.case.as_str() {
        "A44" => "actual-server + separately nominated library reader",
        "A06-applied-wait-retry" => "actual-server mutations + separately nominated subjective reader and checkpoint extraction",
        "A43-altered-executable" => "actual copied server executable",
        _ => "actual-server",
    };
    if record.host != expected_host {
        return Err(format!("durability drill execution scope mismatch: {}", record.case));
    }
    if record.case == "A43-altered-executable"
        && (record.altered_digest.as_deref().is_none_or(|digest| !is_digest(digest))
            || record.scope.as_deref()
                != Some("same code, harmless trailing byte; different executable digest, not different semantics"))
    {
        return Err("altered executable drill is missing its exact alternate digest or scope".into());
    }
    if record.case == "A06-applied-wait-retry"
        && (record.normalized_applications != Some(1)
            || record.scope.as_deref() != Some("Wait application; currency transfer not claimed")
            || record.suffix_controls.as_deref().is_none_or(str::is_empty)
            || record.application_order.as_deref().is_none_or(|order| order.parse::<u64>().is_err()))
    {
        return Err("retry drill application count/order/scope/control missing".into());
    }
    if ["A41-killed-before-commit", "A41-lost-commit-ack"].contains(&record.case.as_str())
        && record.fault.as_deref().is_none_or(str::is_empty)
    {
        return Err(format!("{} is missing its fault boundary", record.case));
    }
    if record.case == "A41-after-commit"
        && record.boundary.as_deref()
            != Some("after successful acknowledgement; lost acknowledgement is separate")
    {
        return Err("acknowledged commit was relabelled as a lost acknowledgement".into());
    }
    if record.case == "A44"
        && (record.cursor.as_deref()
            != Some("principal-scoped; generation checked when reading observation")
            || record.historical_receipts_after_revoke.as_deref() != Some("permitted"))
    {
        return Err("hybrid recipient drill is missing its reader/receipt scope".into());
    }
    if record.case == "A41-after-publish-before-ack" {
        if record.fault.as_deref().is_none_or(str::is_empty) {
            return Err("publication drill is missing its fault boundary".into());
        }
        let event = record.event.as_deref().ok_or("publication drill is missing its event identity")?;
        validate_drill_event(event)?;
    }
    Ok(())
}

fn validate_drill_event(event: &str) -> Result<(), String> {
    let mut parts = event.rsplitn(3, ':');
    let ordinal = parts.next().ok_or("publication event ordinal missing")?;
    let position = parts.next().ok_or("publication event position missing")?;
    let realm = parts.next().filter(|realm| !realm.is_empty()).ok_or("publication event realm missing")?;
    let _ = realm;
    for value in [position, ordinal] {
        if value.is_empty()
            || !value.bytes().all(|byte| byte.is_ascii_digit())
            || (value.len() > 1 && value.starts_with('0'))
            || value.parse::<u64>().is_err()
        {
            return Err("publication event has noncanonical position/ordinal".into());
        }
    }
    Ok(())
}

fn is_digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn current_exe_sibling(name: &str) -> Result<PathBuf, String> {
    std::env::current_exe()
        .map_err(|e| format!("cannot locate current verification executable: {e}"))?
        .parent()
        .map(|parent| parent.join(name))
        .ok_or_else(|| "current verification executable has no parent directory".into())
}

fn require_regular_file(path: &Path, label: &str) -> Result<(), String> {
    let metadata = std::fs::metadata(path)
        .map_err(|e| format!("cannot inspect {label} {}: {e}", path.display()))?;
    if !metadata.is_file() {
        return Err(format!("{label} is not a regular file: {}", path.display()));
    }
    Ok(())
}

fn read_log(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("read drill log {}: {e}", path.display()))
}

fn primary_root(repo_root: &Path) -> Result<PathBuf, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .output()
        .map_err(|e| format!("cannot locate the primary repository: {e}"))?;
    if !output.status.success() {
        return Err("git rev-parse --git-common-dir failed".into());
    }
    let common = PathBuf::from(
        String::from_utf8(output.stdout)
            .map_err(|e| format!("git returned a non-UTF-8 repository path: {e}"))?
            .trim(),
    );
    common
        .parent()
        .ok_or_else(|| format!("git common directory has no parent: {}", common.display()))?
        .canonicalize()
        .map_err(|e| format!("cannot resolve primary repository root: {e}"))
}

fn work_tmp(primary_root: &Path) -> Result<PathBuf, String> {
    let exclude = primary_root.join(".git/info/exclude");
    let rules = std::fs::read_to_string(&exclude)
        .map_err(|e| format!("read {} before creating workflow state: {e}", exclude.display()))?;
    if !rules
        .lines()
        .map(str::trim)
        .any(|line| matches!(line, ".work/" | "/.work/"))
    {
        return Err(".work/ is not ignored by .git/info/exclude".into());
    }
    let work = primary_root.join(".work");
    let work_meta = std::fs::symlink_metadata(&work)
        .map_err(|e| format!("inspect {}: {e}", work.display()))?;
    if work_meta.file_type().is_symlink() || !work_meta.is_dir() {
        return Err(format!("workflow state root is not a real directory: {}", work.display()));
    }
    let temp = work.join("tmp");
    let temp_meta = std::fs::symlink_metadata(&temp)
        .map_err(|e| format!("inspect {}: {e}", temp.display()))?;
    if temp_meta.file_type().is_symlink() || !temp_meta.is_dir() {
        return Err(format!("workflow scratch root is not a real directory: {}", temp.display()));
    }
    temp.canonicalize()
        .map_err(|e| format!("resolve workflow scratch root: {e}"))
}

struct ScratchDir {
    path: PathBuf,
    owned: bool,
}

impl ScratchDir {
    fn create(parent: &Path) -> Result<Self, String> {
        for _ in 0..16 {
            let id = NEXT_SCRATCH_ID.fetch_add(1, Ordering::Relaxed);
            let path = parent.join(format!("verification-drills-{}-{id}", std::process::id()));
            match std::fs::create_dir(&path) {
                Ok(()) => return Ok(Self { path, owned: true }),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(format!("create workflow scratch {}: {error}", path.display())),
            }
        }
        Err("could not allocate a unique workflow scratch directory".into())
    }

    fn cleanup(&mut self) -> Result<(), String> {
        if !self.owned {
            return Ok(());
        }
        match std::fs::remove_dir_all(&self.path) {
            Ok(()) => {
                self.owned = false;
                Ok(())
            }
            Err(error) => Err(format!("remove workflow scratch {}: {error}", self.path.display())),
        }
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        if let Err(error) = self.cleanup() {
            eprintln!("workflow cleanup: {error}");
        }
    }
}

struct Postgres18 {
    container: String,
    data: PathBuf,
    maybe_started: bool,
    cleaned: bool,
}

impl Postgres18 {
    fn create(scratch: &Path) -> Result<Self, String> {
        let data = scratch.join("postgres-data");
        std::fs::create_dir(&data)
            .map_err(|e| format!("create PostgreSQL data directory {}: {e}", data.display()))?;
        Ok(Self {
            container: format!("a2-verification-{}-{}", std::process::id(), NEXT_SCRATCH_ID.fetch_add(1, Ordering::Relaxed)),
            data,
            maybe_started: false,
            cleaned: false,
        })
    }

    fn start(&mut self) -> Result<String, String> {
        let source = self
            .data
            .to_str()
            .ok_or("PostgreSQL data path must be UTF-8 for Docker bind mounts")?;
        if source.contains(',') {
            return Err("PostgreSQL data path cannot contain a comma for Docker bind mounts".into());
        }
        self.maybe_started = true;
        let run = Command::new("docker")
            .args([
                "run",
                "--detach",
                "--name",
                &self.container,
                "--publish",
                "127.0.0.1::5432",
                "--mount",
            ])
            .arg(format!("type=bind,source={source},target=/var/lib/postgresql"))
            .args([
                "--env",
                "POSTGRES_HOST_AUTH_METHOD=trust",
                "--env",
                "POSTGRES_USER=aincrad",
                "--env",
                "POSTGRES_DB=aincrad",
                POSTGRES_IMAGE,
            ])
            .output()
            .map_err(|e| format!("cannot start disposable PostgreSQL 18: {e}"))?;
        if !run.status.success() {
            return Err(format!(
                "docker run {POSTGRES_IMAGE} failed: {}",
                String::from_utf8_lossy(&run.stderr)
            ));
        }
        let deadline = Instant::now() + DATABASE_START_TIMEOUT;
        loop {
            if Instant::now() >= deadline {
                let logs = docker_output(&["logs", &self.container]).unwrap_or_default();
                return Err(format!("PostgreSQL 18 did not become ready in time: {logs}"));
            }
            let ready = Command::new("docker")
                .args(["exec", &self.container, "pg_isready", "-U", DATABASE_USER, "-d", DATABASE_NAME])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map_err(|e| format!("cannot check PostgreSQL readiness: {e}"))?;
            if ready.success() {
                break;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        let binding = docker_output(&["port", &self.container, "5432/tcp"])?;
        let address = parse_loopback_binding(&binding)?;
        Ok(format!("postgres://{DATABASE_USER}@{address}/{DATABASE_NAME}"))
    }

    fn cleanup(&mut self) -> Result<(), String> {
        if self.cleaned {
            return Ok(());
        }
        let container_cleanup = if self.maybe_started {
            remove_container(&self.container)
        } else {
            Ok(())
        };
        let data_cleanup = match std::fs::remove_dir_all(&self.data) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(format!("remove PostgreSQL data {}: {error}", self.data.display())),
        };
        self.cleaned = container_cleanup.is_ok() && data_cleanup.is_ok();
        combine_unit_cleanup(container_cleanup, data_cleanup)
    }
}

impl Drop for Postgres18 {
    fn drop(&mut self) {
        if let Err(error) = self.cleanup() {
            eprintln!("workflow cleanup: {error}");
        }
    }
}

fn remove_container(name: &str) -> Result<(), String> {
    let inspect = Command::new("docker")
        .args(["container", "inspect", name])
        .output()
        .map_err(|e| format!("inspect disposable PostgreSQL container: {e}"))?;
    if !inspect.status.success() {
        let detail = String::from_utf8_lossy(&inspect.stderr);
        if detail.contains("No such object") || detail.contains("No such container") {
            return Ok(());
        }
        return Err(format!("cannot inspect PostgreSQL container {name}: {detail}"));
    }
    let removed = Command::new("docker")
        .args(["rm", "--force", name])
        .output()
        .map_err(|e| format!("remove PostgreSQL container {name}: {e}"))?;
    if removed.status.success() {
        Ok(())
    } else {
        Err(format!(
            "remove PostgreSQL container {name}: {}",
            String::from_utf8_lossy(&removed.stderr)
        ))
    }
}

fn combine_unit_cleanup(first: Result<(), String>, second: Result<(), String>) -> Result<(), String> {
    match (first, second) {
        (Ok(()), Ok(())) => Ok(()),
        (Err(error), Ok(())) | (Ok(()), Err(error)) => Err(error),
        (Err(first), Err(second)) => Err(format!("{first}; {second}")),
    }
}

fn docker_output(args: &[&str]) -> Result<String, String> {
    let output = Command::new("docker")
        .args(args)
        .output()
        .map_err(|e| format!("docker {:?}: {e}", args))?;
    if !output.status.success() {
        return Err(format!(
            "docker {:?} failed: {}",
            args,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    String::from_utf8(output.stdout).map_err(|e| format!("docker {:?} returned non-UTF-8 output: {e}", args))
}

fn parse_loopback_binding(output: &str) -> Result<String, String> {
    let address = output.trim();
    let Some((host, port)) = address.rsplit_once(':') else {
        return Err(format!("Docker returned an invalid published port: {address:?}"));
    };
    if host != "127.0.0.1" {
        return Err(format!("PostgreSQL port is not bound to IPv4 loopback: {address}"));
    }
    let port: u16 = port
        .parse()
        .map_err(|_| format!("Docker returned an invalid loopback port: {address}"))?;
    if port == 0 {
        return Err("Docker returned port zero for the PostgreSQL listener".into());
    }
    Ok(format!("127.0.0.1:{port}"))
}

struct ChildOwner {
    child: Child,
    direct_child_reaped: bool,
    #[cfg(unix)]
    process_group_cleaned: bool,
}

impl ChildOwner {
    fn new(child: Child) -> Self {
        Self {
            child,
            direct_child_reaped: false,
            #[cfg(unix)]
            process_group_cleaned: false,
        }
    }

    fn wait(&mut self, timeout: Duration) -> (Option<ExitStatus>, bool, Option<String>) {
        let deadline = Instant::now() + timeout;
        let (exit, timed_out, wait_error) = loop {
            match self.child.try_wait() {
                Ok(Some(status)) => {
                    self.direct_child_reaped = true;
                    break (Some(status), false, None);
                }
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(25));
                }
                Ok(None) => {
                    break (None, true, None);
                }
                Err(error) => {
                    break (None, false, Some(error.to_string()));
                }
            }
        };
        let cleanup_error = self.cleanup().err();
        let wait_error = match (wait_error, cleanup_error) {
            (Some(primary), Some(cleanup)) => Some(format!("{primary}; child cleanup failed: {cleanup}")),
            (Some(primary), None) => Some(primary),
            (None, Some(cleanup)) => Some(format!("child cleanup failed: {cleanup}")),
            (None, None) => None,
        };
        (exit, timed_out, wait_error)
    }

    /// On Unix, stop the owned process group, then reap this direct child. Descendants
    /// reparented by the group kill are reaped by the OS process reaper; this owner can
    /// wait only for the child it spawned. Other targets stop only the direct child.
    fn cleanup(&mut self) -> Result<(), String> {
        let mut failures = Vec::new();
        #[cfg(unix)]
        if !self.process_group_cleaned {
            match Command::new("/bin/kill")
                .args(["-KILL", &format!("-{}", self.child.id())])
                .env("LC_ALL", "C")
                .output()
            {
                Ok(output) if output.status.success() => self.process_group_cleaned = true,
                Ok(output) if String::from_utf8_lossy(&output.stderr).contains("No such process") => {
                    self.process_group_cleaned = true;
                }
                Ok(output) => failures.push(format!(
                    "kill drill process group: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                )),
                Err(error) => failures.push(format!("kill drill process group: {error}")),
            }
        }

        if !self.direct_child_reaped {
            match self.child.try_wait() {
                Ok(Some(_)) => self.direct_child_reaped = true,
                Ok(None) | Err(_) => {
                    let kill_error = self.child.kill().err();
                    match self.child.wait() {
                        Ok(_) => self.direct_child_reaped = true,
                        Err(error) => failures.push(match kill_error {
                            Some(kill) => format!("kill durability drill process: {kill}; reap durability drill process: {error}"),
                            None => format!("reap durability drill process: {error}"),
                        }),
                    }
                }
            }
        }

        #[cfg(unix)]
        let complete = self.process_group_cleaned && self.direct_child_reaped;
        #[cfg(not(unix))]
        let complete = self.direct_child_reaped;
        if complete && failures.is_empty() {
            Ok(())
        } else if failures.is_empty() {
            Err("child cleanup is incomplete".into())
        } else {
            Err(failures.join("; "))
        }
    }
}

impl Drop for ChildOwner {
    fn drop(&mut self) {
        if let Err(error) = self.cleanup() {
            eprintln!("workflow child cleanup: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use std::io::{BufRead, BufReader};

    fn complete_result(check: FullCheck) -> CheckResult {
        if check.requires_rows() {
            CheckResult::rows(vec![ItemResult {
                id: format!("{}-row", check.id()),
                status: Status::Pass,
                details: Vec::new(),
            }])
        } else {
            CheckResult::status(Status::Pass)
        }
    }

    #[test]
    fn full_runs_later_checks_after_a_failure_and_retains_all_results() {
        let mut called = Vec::new();
        let report = run_full(Profile::ReferenceV1, |check, _| {
            called.push(check);
            if check == FullCheck::ProofSpine {
                Err("proof checker failed to start".into())
            } else {
                Ok(complete_result(check))
            }
        });

        assert_eq!(called, FullCheck::ALL);
        assert_eq!(report.checks.len(), FullCheck::ALL.len());
        assert_eq!(report.checks[0].status, Status::Fail);
        assert_eq!(report.status, Status::Fail);
        assert_eq!(report.checks.last().unwrap().check, FullCheck::MutationEvidence);
    }

    #[test]
    fn full_does_not_pass_when_a_required_row_report_is_empty() {
        let report = run_full(Profile::ReferenceV1, |check, _| {
            if check == FullCheck::Matrix {
                Ok(CheckResult::status(Status::Pass))
            } else {
                Ok(complete_result(check))
            }
        });

        let matrix = report
            .checks
            .iter()
            .find(|check| check.check == FullCheck::Matrix)
            .unwrap();
        assert_eq!(matrix.status, Status::NotRun);
        assert_eq!(report.status, Status::NotRun);
    }

    #[test]
    fn full_keeps_nonpassing_item_classes_visible() {
        let report = run_full(Profile::ReferenceV1, |check, _| {
            if check == FullCheck::ContractEvidence {
                Ok(CheckResult {
                    status: Status::Pass,
                    details: Vec::new(),
                    rows: vec![
                        ItemResult {
                            id: "FND-01/model-proof".into(),
                            status: Status::Pass,
                            details: Vec::new(),
                        },
                        ItemResult {
                            id: "FND-01/conformance".into(),
                            status: Status::Unsupported,
                            details: vec!["reference behavior is not modeled".into()],
                        },
                    ],
                })
            } else {
                Ok(complete_result(check))
            }
        });

        let evidence = report
            .checks
            .iter()
            .find(|check| check.check == FullCheck::ContractEvidence)
            .unwrap();
        assert_eq!(evidence.rows.len(), 2);
        assert_eq!(evidence.status, Status::Unsupported);
        assert_eq!(evidence.rows[1].status, Status::Unsupported);
        assert_eq!(report.status, Status::Unsupported);
    }

    #[test]
    fn workflow_arguments_reject_unknown_profiles_and_relative_paths() {
        assert_eq!(profile_from_id("reference-v1").unwrap(), Profile::ReferenceV1);
        assert!(profile_from_id("future").is_err());
        assert!(ReleaseRequest::new(
            PathBuf::from("release"),
            PathBuf::from("/engine"),
            "reference-v1",
            PathBuf::from("/evidence"),
        )
        .is_err());
        assert!(ReproduceRequest::new(PathBuf::from("evidence")).is_err());
    }

    #[test]
    fn postgres_endpoint_must_be_an_ephemeral_ipv4_loopback_binding() {
        assert_eq!(
            parse_loopback_binding("127.0.0.1:49152\n").unwrap(),
            "127.0.0.1:49152"
        );
        assert!(parse_loopback_binding("0.0.0.0:49152").is_err());
        assert!(parse_loopback_binding("127.0.0.1:0").is_err());
        assert!(parse_loopback_binding("localhost:49152").is_err());
    }

    #[test]
    fn drill_case_report_must_contain_each_required_case_once() {
        let digest = "a".repeat(64);
        let metadata = serde_json::json!({
            "actual_server_digest": digest,
            "driver_digest": digest,
            "release": "/release",
            "evidence": "recovery-drill"
        });
        let cases = REQUIRED_DRILL_CASES
            .iter()
            .map(|id| {
                let host = match *id {
                    "A44" => "actual-server + separately nominated library reader",
                    "A06-applied-wait-retry" => "actual-server mutations + separately nominated subjective reader and checkpoint extraction",
                    "A43-altered-executable" => "actual copied server executable",
                    _ => "actual-server",
                };
                let mut record = serde_json::json!({"case": id, "status": "pass", "host": host});
                match *id {
                    "A41-killed-before-commit" | "A41-lost-commit-ack" => {
                        record["fault"] = serde_json::json!("test fault boundary");
                    }
                    "A41-after-commit" => {
                        record["boundary"] = serde_json::json!("after successful acknowledgement; lost acknowledgement is separate");
                    }
                    "A41-after-publish-before-ack" => {
                        record["fault"] = serde_json::json!("ack blocked by test lock");
                        record["event"] = serde_json::json!("realm:1:2");
                    }
                    "A44" => {
                        record["cursor"] = serde_json::json!("principal-scoped; generation checked when reading observation");
                        record["historical_receipts_after_revoke"] = serde_json::json!("permitted");
                    }
                    "A43-wrong-build" => {
                        record["scope"] = serde_json::json!("durable identity mismatch; altered actual executable checked separately below");
                    }
                    "A43-altered-executable" => {
                        record["scope"] = serde_json::json!("same code, harmless trailing byte; different executable digest, not different semantics");
                        record["altered_digest"] = serde_json::json!("b".repeat(64));
                    }
                    "A06-applied-wait-retry" => {
                        record["normalized_applications"] = serde_json::json!(1);
                        record["application_order"] = serde_json::json!("42");
                        record["suffix_controls"] = serde_json::json!("same seed and payload");
                        record["scope"] = serde_json::json!("Wait application; currency transfer not claimed");
                    }
                    _ => {}
                }
                record.to_string()
            })
            .collect::<Vec<_>>()
            .join("\n");
        let complete = format!("{metadata}\n{cases}");
        let parse = |stdout: &str| parse_drill_cases(stdout, &digest, &digest, Path::new("/release"));
        assert_eq!(parse(&complete).unwrap().len(), REQUIRED_DRILL_CASES.len());
        assert!(parse(&cases).is_err());
        assert!(parse(&format!("{metadata}\n{{\"case\":\"A41-before-commit\",\"status\":\"pass\",\"host\":\"actual-server\"}}" )).is_err());
        assert!(parse(&format!("{complete}\n{{\"extra\":true}}")).is_err());

        let duplicate_status = format!(
            "{metadata}\n{{\"case\":\"A41-before-commit\",\"status\":\"fail\",\"status\":\"pass\",\"host\":\"actual-server\"}}"
        );
        assert!(parse(&duplicate_status).unwrap_err().contains("duplicate"));
        let duplicate_header = format!(
            "{{\"actual_server_digest\":\"{digest}\",\"driver_digest\":\"{digest}\",\"release\":\"/wrong\",\"evidence\":\"invalid\",\"evidence\":\"recovery-drill\"}}\n{cases}"
        );
        assert!(parse(&duplicate_header).unwrap_err().contains("duplicate"));
        let unknown_header = format!(
            "{{\"actual_server_digest\":\"{digest}\",\"driver_digest\":\"{digest}\",\"release\":\"/release\",\"evidence\":\"recovery-drill\",\"extra\":true}}\n{cases}"
        );
        assert!(parse(&unknown_header).unwrap_err().contains("unknown field"));
        let unknown_case = format!(
            "{metadata}\n{{\"case\":\"A41-before-commit\",\"status\":\"pass\",\"host\":\"actual-server\",\"extra\":true}}"
        );
        assert!(parse(&unknown_case).unwrap_err().contains("unknown field"));
        let wrong_subject = complete.replace("/release", "/other");
        assert!(parse(&wrong_subject).unwrap_err().contains("subject metadata"));
        let wrong_case_scope = complete.replace("\"host\":\"actual-server\"", "\"host\":\"claimed-server\"");
        assert!(parse(&wrong_case_scope).unwrap_err().contains("execution scope"));
    }

    #[cfg(unix)]
    fn drill_with_descendant(exit_code: Option<i32>) -> (Child, u32) {
        use std::os::unix::process::CommandExt;

        let script = match exit_code {
            Some(code) => format!("cat >/dev/null & echo $!; exit {code}"),
            None => "cat >/dev/null & echo $!; wait".into(),
        };
        let mut command = Command::new("sh");
        command
            .arg("-c")
            .arg(script)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .process_group(0);
        let mut child = command.spawn().unwrap();
        let mut output = BufReader::new(child.stdout.take().unwrap());
        let mut line = String::new();
        output.read_line(&mut line).unwrap();
        let descendant = line.trim().parse().unwrap();
        (child, descendant)
    }

    #[cfg(unix)]
    fn process_is_live(pid: u32) -> bool {
        let output = Command::new("ps")
            .args(["-o", "stat=", "-p", &pid.to_string()])
            .output()
            .unwrap();
        output.status.success()
            && !String::from_utf8_lossy(&output.stdout)
                .trim_start()
                .starts_with('Z')
    }

    #[cfg(unix)]
    fn process_stops(pid: u32) -> bool {
        let deadline = Instant::now() + Duration::from_secs(1);
        loop {
            if !process_is_live(pid) {
                return true;
            }
            if Instant::now() >= deadline {
                return false;
            }
            std::thread::yield_now();
        }
    }

    #[cfg(unix)]
    fn assert_descendant_stopped(pid: u32, group: u32) {
        let stopped = process_stops(pid);
        if !stopped {
            let _ = Command::new("/bin/kill")
                .args(["-KILL", &format!("-{group}")])
                .status();
        }
        assert!(stopped, "workflow left descendant process {pid} running");
    }

    #[cfg(unix)]
    #[test]
    fn child_owner_cleans_group_after_success_failure_and_timeout() {
        for code in [0, 9] {
            let (child, descendant) = drill_with_descendant(Some(code));
            let group = child.id();
            let mut owner = ChildOwner::new(child);
            let (exit, timed_out, error) = owner.wait(Duration::from_secs(2));
            assert_eq!(exit.and_then(|status| status.code()), Some(code));
            assert!(!timed_out);
            assert_eq!(error, None);
            assert_descendant_stopped(descendant, group);
        }

        let (child, descendant) = drill_with_descendant(None);
        let group = child.id();
        let mut owner = ChildOwner::new(child);
        let (exit, timed_out, error) = owner.wait(Duration::ZERO);
        assert!(exit.is_none());
        assert!(timed_out);
        assert_eq!(error, None);
        assert_descendant_stopped(descendant, group);
    }
}
