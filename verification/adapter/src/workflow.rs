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
use std::os::unix::fs::MetadataExt;

use serde::Serialize;

use crate::child_group::{ReapingGuard, ReservedChildGroup};
#[cfg(test)]
use crate::child_group::InvocationOwner;
use crate::profiles::Profile;
use crate::registers::EvidenceClass;
use crate::status::{self, Status};

const POSTGRES_IMAGE: &str = "postgres:18";
const DATABASE_NAME: &str = "aincrad";
const DATABASE_USER: &str = "aincrad";
const DRIVER_TIMEOUT: Duration = Duration::from_secs(600);
const DIRECT_CHILD_REAP_TIMEOUT: Duration = Duration::from_secs(2);
const DATABASE_START_TIMEOUT: Duration = Duration::from_secs(60);
const WORKFLOW_SCHEMA: &str = "a2-verification-workflow/1";

static NEXT_SCRATCH_ID: AtomicU64 = AtomicU64::new(0);

/// Required independent checks for a `reference-v1` qualification run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum FullCheck {
    ProofSpine,
    NegativeFixtures,
    ReferenceConformance,
    FoundationExhaustive,
    BattleExhaustive,
    ReleaseCorpus,
    InformationCases,
    InformationSmallState,
    SessionRestore,
    SettlementTests,
    ChoicePrivacy,
    ObservationTraces,
    ContentReadAudit,
    ExtractionAudit,
    ContractEvidence,
    Coverage,
    Matrix,
    MutationEvidence,
}

impl FullCheck {
    pub const ALL: [Self; 18] = [
        Self::ProofSpine,
        Self::NegativeFixtures,
        Self::ReferenceConformance,
        Self::FoundationExhaustive,
        Self::BattleExhaustive,
        Self::ReleaseCorpus,
        Self::InformationCases,
        Self::InformationSmallState,
        Self::SessionRestore,
        Self::SettlementTests,
        Self::ChoicePrivacy,
        Self::ObservationTraces,
        Self::ContentReadAudit,
        Self::ExtractionAudit,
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
            Self::FoundationExhaustive => "foundation-exhaustive",
            Self::BattleExhaustive => "battle-exhaustive",
            Self::ReleaseCorpus => "release-corpus",
            Self::InformationCases => "information-cases",
            Self::InformationSmallState => "information-small-state",
            Self::SessionRestore => "session-restore",
            Self::SettlementTests => "settlement-tests",
            Self::ChoicePrivacy => "choice-privacy",
            Self::ObservationTraces => "observation-traces",
            Self::ContentReadAudit => "content-read-audit",
            Self::ExtractionAudit => "extraction-audit",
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
                | Self::FoundationExhaustive
                | Self::BattleExhaustive
                | Self::ReleaseCorpus
                | Self::InformationCases
                | Self::InformationSmallState
                | Self::SessionRestore
                | Self::SettlementTests
                | Self::ChoicePrivacy
                | Self::ObservationTraces
                | Self::ContentReadAudit
                | Self::ExtractionAudit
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
    pub evidence_class: EvidenceClass,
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
    pub schema: &'static str,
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
                    evidence_class: check.runner_class(),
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
        schema: WORKFLOW_SCHEMA,
        profile: profile.id().to_string(),
        status,
        checks,
    }
}

impl FullCheck {
    const fn runner_class(self) -> EvidenceClass {
        match self {
            Self::ProofSpine => EvidenceClass::ModelProof,
            Self::NegativeFixtures
            | Self::ReleaseCorpus
            | Self::SessionRestore
            | Self::SettlementTests
            | Self::ChoicePrivacy
            | Self::ObservationTraces
            | Self::ContentReadAudit
            | Self::ExtractionAudit
            | Self::ContractEvidence
            | Self::Coverage
            | Self::Matrix => EvidenceClass::CheckerRun,
            Self::ReferenceConformance
            | Self::FoundationExhaustive
            | Self::BattleExhaustive
            | Self::InformationCases
            | Self::InformationSmallState => EvidenceClass::Conformance,
            Self::MutationEvidence => EvidenceClass::MutationDetection,
        }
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

/// Build a temporary release, then run the actual server drills against a disposable
/// PostgreSQL 18 container. All database bytes and the temporary release belong to an
/// exclusive directory under the primary repository's `.work/tmp`.
pub(crate) fn run_local_drills(repo_root: &Path, guard: &ReapingGuard<'_>) -> Result<DrillReport, String> {
    guard.ensure_active()?;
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

    guard.ensure_active()?;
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
        guard.ensure_active()?;
        let database_url = postgres.start()?;
        run_drill_driver(&driver, &server, &release, &database_url, &temp_root, &scratch.path, guard)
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
    guard: &ReapingGuard<'_>,
) -> Result<DrillReport, String> {
    guard.ensure_active()?;
    let stdout_path = scratch.join("drills.stdout");
    let stderr_path = scratch.join("drills.stderr");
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
    let mut group = guard
        .spawn_anchor()
        .map_err(|error| format!("reserve durability drill process group: {}", error.diagnostic()))?;
    let child = match group.spawn_member(&mut command) {
        Ok(child) => child,
        Err(error) => {
            let primary = format!("start durability drills: {}", error.diagnostic());
            return Err(match group.terminate() {
                Ok(()) => primary,
                Err(cleanup) => {
                    let diagnostic = format!("process-group cleanup failed: {}", cleanup.diagnostic());
                    guard.record_cleanup_failure(&diagnostic);
                    format!("{primary}; {diagnostic}")
                }
            });
        }
    };
    let mut child = ChildOwner::new(child, group, guard.clone());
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
    let (status, cases) = match seal_drill_records(&stdout_path, server, driver, release) {
        Ok(sealed) => sealed,
        Err(reason) => {
            return Ok(DrillReport {
                status: Status::Fail,
                cases: Vec::new(),
                reason: Some(reason),
                stdout,
                stderr,
            });
        }
    };
    Ok(DrillReport {
        status,
        cases,
        reason: None,
        stdout,
        stderr,
    })
}

fn seal_drill_records(
    records: &Path,
    server: &Path,
    driver: &Path,
    release: &Path,
) -> Result<(Status, Vec<DrillCase>), String> {
    use crate::dossier::{DrillRecordsFormat, DrillSealRequest, Input, RetentionKind};

    let ordinary_input = |path: &Path| -> Result<Input, String> {
        Ok(Input {
            path: path.to_path_buf(),
            blake3: crate::dossier::digest(path)?,
            retention: RetentionKind::Ordinary,
        })
    };
    let request = DrillSealRequest {
        release: ordinary_input(release)?,
        server: ordinary_input(server)?,
        driver: ordinary_input(driver)?,
        records_format: DrillRecordsFormat::JsonLines,
    };
    let report = crate::dossier::seal_drills(&request, records, true)?;
    let report = serde_json::to_value(report)
        .map_err(|error| format!("serialize sealed durability drill report: {error}"))?;
    let status = serde_json::from_value(
        report
            .get("status")
            .cloned()
            .ok_or("sealed durability drill report omitted status")?,
    )
    .map_err(|error| format!("sealed durability drill status: {error}"))?;
    let sealed_cases = report
        .get("cases")
        .and_then(serde_json::Value::as_array)
        .ok_or("sealed durability drill report omitted cases")?;
    let cases = sealed_cases
        .iter()
        .map(|record| {
            let id = record
                .get("case")
                .and_then(serde_json::Value::as_str)
                .ok_or("sealed durability drill case omitted identity")?;
            let status = serde_json::from_value(
                record
                    .get("status")
                    .cloned()
                    .ok_or("sealed durability drill case omitted status")?,
            )
            .map_err(|error| format!("sealed durability drill case status: {error}"))?;
            Ok(DrillCase {
                id: id.to_owned(),
                status,
                evidence: record.clone(),
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok((status, cases))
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
        let mut command = self.docker_run_command()?;
        self.maybe_started = true;
        let run = command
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
            let ready = self
                .readiness_command()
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

    // Keep the container's numeric user and entrypoint scratch files on the writable host-owned mount.
    fn docker_run_command(&self) -> Result<Command, String> {
        let source = self
            .data
            .to_str()
            .ok_or("PostgreSQL data path must be UTF-8 for Docker bind mounts")?;
        if source.contains(',') {
            return Err("PostgreSQL data path cannot contain a comma for Docker bind mounts".into());
        }
        let metadata = std::fs::metadata(&self.data)
            .map_err(|e| format!("inspect PostgreSQL data directory {}: {e}", self.data.display()))?;
        let host_user = format!("{}:{}", metadata.uid(), metadata.gid());
        let mut command = Command::new("docker");
        command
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
                "--user",
                &host_user,
                "--env",
                "TMPDIR=/var/lib/postgresql",
                "--env",
                "POSTGRES_HOST_AUTH_METHOD=trust",
                "--env",
                "POSTGRES_USER=aincrad",
                "--env",
                "POSTGRES_DB=aincrad",
                POSTGRES_IMAGE,
            ]);
        Ok(command)
    }

    // The entrypoint first starts a socket-only server; readiness must target the final TCP listener.
    fn readiness_command(&self) -> Command {
        let mut command = Command::new("docker");
        command.args([
            "exec",
            &self.container,
            "pg_isready",
            "-h",
            "127.0.0.1",
            "-U",
            DATABASE_USER,
            "-d",
            DATABASE_NAME,
        ]);
        command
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

struct ChildOwner<'invocation> {
    child: Option<Child>,
    group: ReservedChildGroup<'invocation>,
    guard: ReapingGuard<'invocation>,
    direct_child_reaped: bool,
    cleanup_result: Option<Result<(), String>>,
}

impl<'invocation> ChildOwner<'invocation> {
    fn new(child: Child, group: ReservedChildGroup<'invocation>, guard: ReapingGuard<'invocation>) -> Self {
        Self {
            child: Some(child),
            group,
            guard,
            direct_child_reaped: false,
            cleanup_result: None,
        }
    }

    fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>> {
        let Some(child) = self.child.as_mut() else {
            return Err(std::io::Error::other("durability drill child ownership was transferred"));
        };
        match child.try_wait() {
            Ok(Some(status)) => {
                self.direct_child_reaped = true;
                Ok(Some(status))
            }
            Ok(None) => Ok(None),
            Err(error) => {
                self.retain_unwaitable_member();
                Err(error)
            }
        }
    }

    fn wait(&mut self, timeout: Duration) -> (Option<ExitStatus>, bool, Option<String>) {
        let deadline = Instant::now() + timeout;
        let (exit, timed_out, wait_error) = loop {
            match self.try_wait() {
                Ok(Some(status)) => {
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

    fn cleanup(&mut self) -> Result<(), String> {
        if let Some(result) = &self.cleanup_result {
            return result.clone();
        }

        let result = self.cleanup_once();
        if let Err(error) = &result {
            self.guard.record_cleanup_failure(error);
        }
        self.cleanup_result = Some(result.clone());
        result
    }

    fn cleanup_once(&mut self) -> Result<(), String> {
        let mut failures = Vec::new();
        if let Err(error) = self.group.terminate() {
            failures.push(format!("kill drill process group: {}", error.diagnostic()));
        }

        if self.direct_child_reaped {
            self.child.take();
        } else if let Some(mut child) = self.child.take() {
            match wait_for_direct_child(&mut child) {
                Ok(()) => self.direct_child_reaped = true,
                Err(DirectChildWaitFailure::Deadline) => {
                    self.guard.retain_member(child, "durability drill process");
                    failures.push("durability drill process reap timed out; retained for invocation shutdown".into());
                }
                Err(DirectChildWaitFailure::Ownership(error)) => {
                    self.guard.retain_unwaitable_member(child, "durability drill process");
                    failures.push(format!("durability drill process wait failed: {error}; retained for invocation shutdown"));
                }
            }
        }

        if failures.is_empty() { Ok(()) } else { Err(failures.join("; ")) }
    }

    fn retain_unwaitable_member(&mut self) {
        if let Some(child) = self.child.take() {
            self.guard.retain_unwaitable_member(child, "durability drill process");
        }
    }
}

enum DirectChildWaitFailure {
    Deadline,
    Ownership(std::io::Error),
}

fn wait_for_direct_child(child: &mut Child) -> Result<(), DirectChildWaitFailure> {
    let deadline = Instant::now() + DIRECT_CHILD_REAP_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return Ok(()),
            Ok(None) if Instant::now() < deadline => std::thread::yield_now(),
            Ok(None) => return Err(DirectChildWaitFailure::Deadline),
            Err(error) => return Err(DirectChildWaitFailure::Ownership(error)),
        }
    }
}

impl Drop for ChildOwner<'_> {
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
    #[cfg(unix)]
    use std::os::unix::fs::MetadataExt;

    fn workflow_test_scratch() -> ScratchDir {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap();
        let primary = primary_root(&repo).unwrap();
        let temp = work_tmp(&primary).unwrap();
        ScratchDir::create(&temp).unwrap()
    }

    fn postgres_test_fixture() -> (ScratchDir, Postgres18) {
        let scratch = workflow_test_scratch();
        let postgres = Postgres18::create(&scratch.path).unwrap();
        (scratch, postgres)
    }

    fn complete_result(check: FullCheck) -> CheckResult {
        if check.requires_rows() {
            CheckResult::rows(vec![ItemResult {
                id: format!("{}-row", check.id()),
                evidence_class: check.runner_class(),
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
                            evidence_class: EvidenceClass::ModelProof,
                            status: Status::Pass,
                            details: Vec::new(),
                        },
                        ItemResult {
                            id: "FND-01/conformance".into(),
                            evidence_class: EvidenceClass::Conformance,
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
    fn full_report_serializes_versioned_evidence_classes() {
        let report = run_full(Profile::ReferenceV1, |check, _| {
            Ok(CheckResult::rows(vec![ItemResult {
                id: format!("{}-row", check.id()),
                evidence_class: check.runner_class(),
                status: Status::Pass,
                details: Vec::new(),
            }]))
        });
        let value = serde_json::to_value(report).unwrap();

        assert_eq!(value["schema"], "a2-verification-workflow/1");
        assert_eq!(value["checks"][0]["rows"][0]["evidence_class"], "model-proof");
        assert_eq!(value["checks"][2]["rows"][0]["evidence_class"], "conformance");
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

    #[cfg(unix)]
    #[test]
    fn postgres_readiness_requires_tcp_loopback() {
        let (_scratch, postgres) = postgres_test_fixture();
        let args = postgres
            .readiness_command()
            .get_args()
            .map(|arg| arg.to_str().unwrap().to_owned())
            .collect::<Vec<_>>();

        assert!(
            args.windows(2).any(|pair| pair == ["-h", "127.0.0.1"]),
            "readiness must not accept Postgres' temporary Unix-socket-only startup"
        );
    }

    #[cfg(unix)]
    #[test]
    fn postgres_container_uses_host_owned_data_and_mount_backed_tmpdir() {
        let (_scratch, postgres) = postgres_test_fixture();
        let metadata = std::fs::metadata(&postgres.data).unwrap();
        let expected_user = format!("{}:{}", metadata.uid(), metadata.gid());
        let args = postgres
            .docker_run_command()
            .unwrap()
            .get_args()
            .map(|arg| arg.to_str().unwrap().to_owned())
            .collect::<Vec<_>>();
        let user_option = args.iter().position(|arg| arg == "--user").unwrap();
        let expected_mount = format!(
            "type=bind,source={},target=/var/lib/postgresql",
            postgres.data.to_str().unwrap()
        );

        assert_eq!(args.get(user_option + 1), Some(&expected_user));
        assert!(args.iter().any(|arg| arg == &expected_mount));
        assert!(args.iter().any(|arg| arg == "TMPDIR=/var/lib/postgresql"));
    }

    #[cfg(unix)]
    #[test]
    fn malformed_test_harness_records_keep_the_driver_transcript() {
        use std::os::unix::fs::PermissionsExt;

        let harness = workflow_test_scratch();
        let temp_root = harness.path.clone();
        let driver = harness.path.join("malformed-drill-harness.sh");
        std::fs::write(
            &driver,
            "#!/bin/sh\nprintf 'not-json-record\\n'\nprintf 'test-harness-diagnostic\\n' >&2\nexit 0\n",
        )
        .unwrap();
        let mut permissions = std::fs::metadata(&driver).unwrap().permissions();
        permissions.set_mode(0o700);
        std::fs::set_permissions(&driver, permissions).unwrap();
        let server = harness.path.join("server-harness-input");
        let release = harness.path.join("release-harness-input");
        std::fs::write(&server, "test-only server bytes").unwrap();
        std::fs::write(&release, "test-only release bytes").unwrap();
        let log_scratch = harness.path.join("logs");
        std::fs::create_dir(&log_scratch).unwrap();
        let mut invocation = crate::child_group::InvocationOwner::new(Duration::from_secs(1));
        let guard = ReapingGuard::test_guard(&invocation);

        let report = run_drill_driver(
            &driver,
            &server,
            &release,
            "postgres://test-harness",
            &temp_root,
            &log_scratch,
            &guard,
        )
        .expect("a zero-exit malformed test harness returns a diagnostic report");

        assert_eq!(report.status, Status::Fail);
        assert!(report.cases.is_empty(), "unsealed records must not become qualified cases");
        assert!(report.reason.as_deref().unwrap().contains("drill record 1"));
        assert_eq!(report.stdout, "not-json-record\n");
        assert_eq!(report.stderr, "test-harness-diagnostic\n");
        drop(guard);
        invocation.shutdown().unwrap();
    }

    #[cfg(unix)]
    fn drill_with_descendant(group: &mut ReservedChildGroup<'_>, exit_code: Option<i32>) -> (Child, u32) {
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
            .stderr(Stdio::null());
        let mut child = group.spawn_member(&mut command).unwrap();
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
    fn assert_descendant_stopped(pid: u32) {
        let stopped = process_stops(pid);
        assert!(stopped, "workflow left descendant process {pid} running");
    }

    #[cfg(unix)]
    #[test]
    fn child_owner_cleans_group_after_success_failure_and_timeout() {
        let mut invocation = InvocationOwner::new(DIRECT_CHILD_REAP_TIMEOUT);
        let guard = ReapingGuard::test_guard(&invocation);
        for code in [0, 9] {
            let mut anchor = Command::new("sh");
            anchor.arg("-c").arg("IFS= read -r blocked");
            let mut group = guard.spawn_test_anchor(anchor).unwrap();
            let (child, descendant) = drill_with_descendant(&mut group, Some(code));
            let mut owner = ChildOwner::new(child, group, guard.clone());
            let (exit, timed_out, error) = owner.wait(Duration::from_secs(2));
            assert_eq!(exit.and_then(|status| status.code()), Some(code));
            assert!(!timed_out);
            assert_eq!(error, None);
            assert_descendant_stopped(descendant);
        }

        let mut anchor = Command::new("sh");
        anchor.arg("-c").arg("IFS= read -r blocked");
        let mut group = guard.spawn_test_anchor(anchor).unwrap();
        let (child, descendant) = drill_with_descendant(&mut group, None);
        let mut owner = ChildOwner::new(child, group, guard.clone());
        let (exit, timed_out, error) = owner.wait(Duration::ZERO);
        assert!(exit.is_none());
        assert!(timed_out);
        assert_eq!(error, None);
        assert_descendant_stopped(descendant);
        drop(owner);
        drop(guard);
        invocation.shutdown().unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn child_owner_drop_retains_completed_group_cleanup_failure() {
        let mut invocation = InvocationOwner::new(DIRECT_CHILD_REAP_TIMEOUT);
        let guard = ReapingGuard::test_guard(&invocation);
        let mut anchor = Command::new("sh");
        anchor.arg("-c").arg("IFS= read -r blocked");
        let mut group = guard.spawn_test_anchor(anchor).unwrap();
        let mut failed_helper = Command::new("sh");
        failed_helper.arg("-c").arg("exit 7");
        group.set_signal_test(failed_helper);
        let mut member_command = Command::new("sh");
        member_command.arg("-c").arg("exit 0");
        let member = group.spawn_member(&mut member_command).unwrap();
        let mut owner = ChildOwner::new(member, group, guard.clone());

        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            match owner.try_wait().unwrap() {
                Some(status) => {
                    assert_eq!(status.code(), Some(0));
                    break;
                }
                None => {
                    assert!(Instant::now() < deadline, "workflow test child did not exit");
                    std::thread::yield_now();
                }
            }
        }
        drop(owner);

        assert!(guard.ensure_active().is_err());
        drop(guard);
        let shutdown = invocation.shutdown().unwrap_err();
        assert!(shutdown.contains("kill drill process group: group signal helper exited with exit status: 7"));
    }
}
