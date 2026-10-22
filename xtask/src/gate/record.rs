use super::catalog::Tier;
use super::host::HostEvidence;
use super::plan::{Plan, PlanStatus};
use super::process::{ProcessRecord, TestCounts};
use super::source::SourceSnapshot;
use serde::Serialize;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CaseVerdict {
    Pass,
    Fail,
    Incomplete,
    Blocked,
    Cancelled,
    Deferred,
    ManualCompleted,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RunVerdict {
    Pass,
    Fail,
    Incomplete,
    Blocked,
    Cancelled,
    NoChanges,
    CoverageGap,
    ManualOnly,
    Deferred,
}

#[derive(Debug, Serialize)]
pub struct CaseRecord {
    pub id: String,
    pub gate_id: String,
    pub verdict: CaseVerdict,
    pub fixture: String,
    pub oracle: String,
    pub scenario: Option<String>,
    pub seed_selection: Vec<u64>,
    pub actor_selection: Vec<String>,
    pub expected_cases: usize,
    pub counts: TestCounts,
    pub profile: Option<String>,
    pub features: Vec<String>,
    pub selector: Option<String>,
    pub preparation_millis: u64,
    pub discovery_millis: u64,
    pub execution_millis: u64,
    pub teardown_millis: u64,
    pub executable_path: Option<String>,
    pub executable_hash: Option<String>,
    pub cargo_build_graph_hash: Option<String>,
    pub metadata_package_count: Option<usize>,
    pub memory: MemoryEvidence,
    pub performance: PerformanceEvidence,
    pub processes: Vec<ProcessRecord>,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct MemoryEvidence {
    pub owned_state_allocation_bound_bytes: Option<u64>,
    pub allocation_traffic_bytes: Option<u64>,
    pub process_tree_sampled_rss_max_bytes: Option<u64>,
    pub process_tree_peak_bytes: Option<u64>,
    pub saved_artifact_bytes: Option<u64>,
    pub unmeasured_scopes: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct PerformanceEvidence {
    pub measurement_kind: String,
    pub unit: String,
    pub scope: String,
    pub timing_classification: String,
    pub baseline_identity: Option<String>,
    pub paired_samples: Vec<(u64, u64)>,
    pub threshold: Option<String>,
    pub raw_sample_path: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SelectedGateRecord {
    pub id: String,
    pub reasons: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct ArtifactIdentity {
    pub content_source_fingerprint: String,
    pub content_pack_fingerprint: Option<String>,
    pub battle_content_fingerprint: Option<String>,
    pub story_content_fingerprint: Option<String>,
    pub overlay_fingerprint: Option<String>,
    pub calibration_fingerprint: Option<String>,
    pub release_fingerprint: Option<String>,
    pub unmeasured: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct RunSummary {
    pub schema_version: u32,
    pub run_id: String,
    pub created_unix_millis: u128,
    pub toolchain: String,
    pub tier: Tier,
    pub verdict: RunVerdict,
    pub source: SourceSnapshot,
    pub artifact_identity: ArtifactIdentity,
    pub source_stable: bool,
    pub selected_gates: Vec<SelectedGateRecord>,
    pub omitted_manual: Vec<String>,
    pub deferred_gates: Vec<String>,
    pub unrun_change_sentinels: Vec<String>,
    pub cases: Vec<CaseRecord>,
    pub overall_preparation_millis: u64,
    pub overall_execution_millis: u64,
    pub overall_teardown_millis: u64,
    pub run_host: HostEvidence,
    pub artifact_directory: String,
    pub reproducible_command: String,
    pub limitation: Option<String>,
}

impl RunSummary {
    pub fn from_plan(
        run_id: String,
        plan: &Plan,
        source: SourceSnapshot,
        cases: Vec<CaseRecord>,
        host: HostEvidence,
        artifact_directory: String,
        reproducible_command: String,
        overall_preparation_millis: u64,
        overall_execution_millis: u64,
        overall_teardown_millis: u64,
    ) -> Self {
        let verdict = match plan.status {
            PlanStatus::CoverageGap => RunVerdict::CoverageGap,
            PlanStatus::NoChanges => RunVerdict::NoChanges,
            PlanStatus::Deferred => RunVerdict::Deferred,
            PlanStatus::Ready if cases.iter().any(|case| case.verdict == CaseVerdict::Fail) => RunVerdict::Fail,
            PlanStatus::Ready if cases.iter().any(|case| case.verdict == CaseVerdict::Cancelled) => RunVerdict::Cancelled,
            PlanStatus::Ready if cases.iter().any(|case| case.verdict == CaseVerdict::ManualCompleted) => RunVerdict::ManualOnly,
            PlanStatus::Ready if cases.iter().any(|case| case.verdict == CaseVerdict::Deferred) => RunVerdict::Deferred,
            PlanStatus::Ready if cases.iter().any(|case| case.verdict == CaseVerdict::Blocked) => RunVerdict::Blocked,
            PlanStatus::Ready if cases.iter().any(|case| case.verdict == CaseVerdict::Incomplete) => RunVerdict::Incomplete,
            PlanStatus::Ready if cases.is_empty() => RunVerdict::Incomplete,
            PlanStatus::Ready => RunVerdict::Pass,
        };
        let selected_gates = plan.selected.iter().map(|selected| SelectedGateRecord { id: selected.gate_id.clone(), reasons: selected.reasons.clone() }).collect();
        Self {
            schema_version: 1,
            run_id,
            created_unix_millis: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis(),
            toolchain: rustc_version(),
            tier: plan.tier,
            verdict,
            artifact_identity: ArtifactIdentity {
                content_source_fingerprint: source.content_fingerprint.clone(),
                content_pack_fingerprint: None,
                battle_content_fingerprint: None,
                story_content_fingerprint: None,
                overlay_fingerprint: None,
                calibration_fingerprint: None,
                release_fingerprint: None,
                unmeasured: vec!["compiled content, battle and story packs".into(), "overlay".into(), "calibration".into(), "release".into()],
            },
            source,
            source_stable: true,
            selected_gates,
            omitted_manual: plan.omitted_manual.clone(),
            deferred_gates: plan.deferred_gates.clone(),
            unrun_change_sentinels: plan.unrun_change_sentinels.clone(),
            cases,
            overall_preparation_millis,
            overall_execution_millis,
            overall_teardown_millis,
            run_host: host,
            artifact_directory,
            reproducible_command,
            limitation: None,
        }
    }
}

fn rustc_version() -> String {
    use std::process::{Command, Stdio};
    match Command::new("rustc").arg("--version").arg("--verbose").stdin(Stdio::null()).stderr(Stdio::piped()).stdout(Stdio::piped()).output() {
        Ok(output) if output.status.success() => String::from_utf8_lossy(&output.stdout).trim().to_owned(),
        Ok(output) => format!("unavailable: rustc --version --verbose exited {}", output.status),
        Err(error) => format!("unavailable: {error}"),
    }
}

pub fn memory_evidence(processes: &[ProcessRecord]) -> MemoryEvidence {
    let sampled = processes.iter().flat_map(|process| &process.host.frames)
        .filter_map(|frame| frame.workload_tree_sampled_rss_bytes).max();
    MemoryEvidence {
        owned_state_allocation_bound_bytes: None,
        allocation_traffic_bytes: None,
        process_tree_sampled_rss_max_bytes: sampled,
        process_tree_peak_bytes: None,
        saved_artifact_bytes: None,
        unmeasured_scopes: vec![
            "deterministic owned-state allocation bound".into(),
            "allocation traffic".into(),
            "whole-workload process-tree or cgroup peak".into(),
            "saved-run and chronicle bytes".into(),
        ],
    }
}

pub fn run_host_evidence() -> HostEvidence {
    let mut observer = super::host::HostObserver::new();
    observer.sample(super::host::SamplePosition::Before, Some(std::process::id()));
    observer.sample(super::host::SamplePosition::After, Some(std::process::id()));
    observer.finish()
}
