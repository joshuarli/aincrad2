//! Byte-bound local dossiers. Every execution starts in a new directory from retained
//! inputs; historical reports are never promoted to results by their filename.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};
use serde::{Deserialize, Serialize};
use crate::{evidence, policy, reproduce};

pub const SCHEMA: &str = "a2-verification-dossier/5";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReportKind { SubjectExercise, AuditedProof, Conformance, ExhaustiveRecipe, SeededRecipe, BuildParity, Requirements, Information, ServerDrills, MutationDetection }

impl ReportKind {
    fn supports(self, class: &str) -> bool {
        match self {
            Self::SubjectExercise | Self::Requirements => class == "checker-run",
            Self::AuditedProof => matches!(class, "model-proof" | "instance-proof"),
            Self::Conformance | Self::SeededRecipe | Self::BuildParity | Self::Information => class == "conformance",
            Self::ExhaustiveRecipe => matches!(class, "bounded-exhaustive" | "conformance"),
            Self::ServerDrills => class == "recovery-drill",
            Self::MutationDetection => false,
        }
    }
}

pub const DRILL_CASES: &[&str] = &["A41-before-commit", "A41-killed-before-commit", "A42", "A41-after-commit", "A41-lost-commit-ack", "A41-after-publish-before-ack", "A44", "A43-corrupt", "A43-missing-release", "A43-gap", "A43-wrong-build", "A43-altered-executable", "A06-applied-wait-retry"];

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DrillRecordsFormat { JsonLines, JsonArray }

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DrillSealRequest {
    pub release: Input,
    pub server: Input,
    pub driver: Input,
    pub records_format: DrillRecordsFormat,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DrillHeader { actual_server_digest: String, driver_digest: String, evidence: String, release: String }

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DrillCase {
    case: String, status: crate::status::Status, host: String,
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

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DrillReport {
    schema: String,
    /// Imported historical records can be inspected but cannot claim a fresh run.
    fresh_execution: bool,
    status: crate::status::Status,
    server_blake3: String,
    driver_blake3: String,
    release_blake3: String,
    release_id: String,
    manifest_blake3: String,
    raw_blake3: String,
    cases: Vec<DrillCase>,
    diagnostic_cases: Vec<DrillDiagnostic>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DrillDiagnostic { id: String, status: crate::status::Status, scope: String }

fn drill_diagnostics() -> Vec<DrillDiagnostic> {
    [
        ("alternate-implementation-semantics", "the copied trailing-byte executable changes digest, not engine semantics or port implementation"),
        ("A44-subjective-reader-as-native", "the privileged subjective reader is a separately nominated library diagnostic, not native server output"),
        ("A06-subjective-reader-as-native", "subjective reading and checkpoint extraction are separate library diagnostics, not native server output"),
    ].into_iter().map(|(id, scope)| DrillDiagnostic { id: id.into(), status: crate::status::Status::NotRun, scope: scope.into() }).collect()
}

fn drill_records(bytes: &[u8], format: DrillRecordsFormat) -> Result<(DrillHeader, Vec<DrillCase>), String> {
    let records: Vec<serde_json::Value> = match format {
        DrillRecordsFormat::JsonArray => a2_release::decode_json(bytes, "server drill records").map_err(|e| e.to_string())?,
        DrillRecordsFormat::JsonLines => {
            let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
            text.lines().enumerate().map(|(i, line)| {
                let value: serde_json::Value = a2_release::decode_json(line.as_bytes(), "server drill record").map_err(|e| format!("drill record {}: {e}", i + 1))?;
                if !value.is_object() { return Err(format!("drill record {} is not an object", i + 1)); }
                Ok(value)
            }).collect::<Result<_, String>>()?
        },
    };
    if records.len() != DRILL_CASES.len() + 1 { return Err("server drills require one header and thirteen named records".into()); }
    let header = serde_json::from_value(records[0].clone()).map_err(|e| format!("drill header: {e}"))?;
    let cases: Vec<DrillCase> = records.into_iter().skip(1).map(serde_json::from_value).collect::<Result<_, _>>().map_err(|e| format!("drill case: {e}"))?;
    validate_drill_cases(&cases)?;
    Ok((header, cases))
}

fn validate_drill_cases(cases: &[DrillCase]) -> Result<(), String> {
    let ids: BTreeSet<_> = cases.iter().map(|c| c.case.as_str()).collect();
    if ids.len() != cases.len() || ids != DRILL_CASES.iter().copied().collect() { return Err("server drill names omitted, duplicated or unqualified".into()); }
    for case in cases {
        let expected_host = match case.case.as_str() {
            "A44" => "actual-server + separately nominated library reader",
            "A06-applied-wait-retry" => "actual-server mutations + separately nominated subjective reader and checkpoint extraction",
            "A43-altered-executable" => "actual copied server executable",
            _ => "actual-server",
        };
        if case.host != expected_host { return Err(format!("drill execution scope mismatch: {}", case.case)); }
        if case.case == "A43-altered-executable" && case.altered_digest.as_deref().is_none_or(|s| a2_release::Digest::parse(s).is_err()) { return Err("altered executable drill missing exact alternate digest".into()); }
        if case.case == "A43-altered-executable" && case.scope.as_deref() != Some("same code, harmless trailing byte; different executable digest, not different semantics") { return Err("alternate executable identity scope missing".into()); }
        if case.case == "A43-wrong-build" && case.scope.as_deref() != Some(crate::drill_scope::WRONG_BUILD_SCOPE) { return Err("wrong-build diagnostic scope missing".into()); }
        if case.case == "A06-applied-wait-retry" && (case.normalized_applications != Some(1) || case.scope.as_deref() != Some("Wait application; currency transfer not claimed") || case.suffix_controls.as_deref().is_none_or(str::is_empty) || case.application_order.as_deref().is_none_or(|n| n.parse::<u64>().is_err())) { return Err("retry drill application count/order/scope/control missing".into()); }
        if ["A41-killed-before-commit", "A41-lost-commit-ack"].contains(&case.case.as_str()) && case.fault.as_deref().is_none_or(str::is_empty) { return Err("native crash drill missing its fault boundary".into()); }
        if case.case == "A41-after-commit" && case.boundary.as_deref() != Some("after successful acknowledgement; lost acknowledgement is separate") { return Err("acknowledged commit was relabelled as a lost acknowledgement".into()); }
        if case.case == "A44" && (case.cursor.as_deref() != Some("principal-scoped; generation checked when reading observation") || case.historical_receipts_after_revoke.as_deref() != Some("permitted")) { return Err("hybrid recipient drill missing its reader/receipt scope".into()); }
        if case.case == "A41-after-publish-before-ack" {
            if case.fault.is_none() { return Err("publication drill missing actual fault".into()); }
            let event = case.event.as_deref().ok_or("publication drill missing actual event identity")?;
            normalize_drill_event(event)?;
        }
    }
    Ok(())
}

fn normalize_drill_event(event: &str) -> Result<String, String> {
    let mut parts = event.rsplitn(3, ':');
    let ordinal = parts.next().ok_or("publication event ordinal missing")?;
    let position = parts.next().ok_or("publication event position missing")?;
    let realm = parts.next().filter(|s| !s.is_empty()).ok_or("publication event realm missing")?;
    let _ = realm;
    for value in [position, ordinal] {
        if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) || (value.len() > 1 && value.starts_with('0')) || value.parse::<u64>().is_err() { return Err("publication event has noncanonical position/ordinal".into()); }
    }
    Ok(format!("fresh-realm:{position}:{ordinal}"))
}

/// Fresh disposable realm names and transcript locations vary across reruns. Only
/// that realm label is renamed: committed position, ordinal, scoped outcomes,
/// subject identities and every other reported semantic field remain exact.
pub fn drill_semantic_digest(path: &Path) -> Result<String, String> {
    let mut report: DrillReport = load(path)?;
    for case in &mut report.cases {
        if let Some(event) = &case.event { case.event = Some(normalize_drill_event(event)?); }
    }
    report.raw_blake3 = String::new();
    Ok(evidence::digest_bytes(&a2_release::canonical_json(&report).map_err(|e| e.to_string())?))
}

fn drill_subject(header: &DrillHeader, server: &str, driver: &str, release_path: &str) -> Result<(), String> {
    if header.actual_server_digest != server || header.driver_digest != driver || header.evidence != "recovery-drill" { return Err("server drill header subject mismatch".into()); }
    if header.release != release_path { return Err("server drill header release path differs from executed retained release".into()); }
    Ok(())
}

pub fn seal_drills(request: &DrillSealRequest, records: &Path, fresh_execution: bool) -> Result<DrillReport, String> {
    for (name, input) in [("server", &request.server), ("driver", &request.driver), ("release", &request.release)] {
        if input.retention != RetentionKind::Ordinary { return Err(format!("drill artifact requires ordinary retention: {name}")); }
        if digest(&input.path)? != input.blake3 { return Err(format!("drill subject mismatch: {name}")); }
    }
    let bytes = std::fs::read(records).map_err(|e| e.to_string())?;
    let (header, cases) = drill_records(&bytes, request.records_format)?;
    let nominated_path = request.release.path.canonicalize().map_err(|e| e.to_string())?;
    drill_subject(&header, &request.server.blake3, &request.driver.blake3, nominated_path.to_str().ok_or("non-UTF-8 drill release path")?)?;
    let mut altered_bytes = std::fs::read(&request.server.path).map_err(|e| e.to_string())?; altered_bytes.push(0);
    let alternate = evidence::digest_bytes(&altered_bytes);
    if cases.iter().find(|c| c.case == "A43-altered-executable").and_then(|c| c.altered_digest.as_deref()) != Some(alternate.as_str()) { return Err("alternate executed server digest differs from the retained server plus the declared byte alteration".into()); }
    let release = a2_release::inspect(&request.release.path).map_err(|e| e.to_string())?;
    let diagnostic_cases = drill_diagnostics();
    let status = crate::status::aggregate(cases.iter().map(|c| c.status).chain(if fresh_execution { None } else { Some(crate::status::Status::NotRun) }));
    Ok(DrillReport { schema: "a2-server-drills/1".into(), fresh_execution, status, server_blake3: request.server.blake3.clone(), driver_blake3: request.driver.blake3.clone(), release_blake3: request.release.blake3.clone(), release_id: release.id().hex(), manifest_blake3: release.manifest_digest().hex(), raw_blake3: evidence::digest_bytes(&bytes), cases, diagnostic_cases })
}

pub fn drill_report_status(value: &serde_json::Value, command: &Command) -> Result<(crate::status::Status, bool), String> {
    let report: DrillReport = serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
    if report.schema != "a2-server-drills/1" { return Err("unknown server drill report".into()); }
    let expected: BTreeSet<_> = command.expected_ids.iter().map(String::as_str).collect();
    let actual: BTreeSet<_> = report.cases.iter().map(|c| c.case.as_str()).collect();
    if actual.len() != report.cases.len() || actual != expected { return Err("native server drill cases differ from nominated identities".into()); }
    if report.diagnostic_cases != drill_diagnostics() { return Err("unexercised/diagnostic scope was omitted or promoted".into()); }
    validate_drill_cases(&report.cases)?;
    let status = crate::status::aggregate(report.cases.iter().map(|c| c.status).chain(if report.fresh_execution { None } else { Some(crate::status::Status::NotRun) }));
    if report.status != status { return Err("server drill summary differs from typed records".into()); }
    for hash in [&report.server_blake3, &report.driver_blake3, &report.release_blake3, &report.release_id, &report.manifest_blake3, &report.raw_blake3] { a2_release::Digest::parse(hash)?; }
    Ok((status, report.fresh_execution && command.expected_cases == report.cases.len() && !report.cases.is_empty()))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub path: PathBuf,
    pub blake3: String,
    pub retention: RetentionKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RetentionKind { Ordinary, SourceSnapshot }

pub(crate) fn input_digest(input: &Input, path: &Path) -> Result<String, String> {
    match input.retention { RetentionKind::Ordinary => digest(path), RetentionKind::SourceSnapshot => source_snapshot_digest(path) }
}

pub(crate) fn retain_input(input: &Input, from: &Path, to: &Path) -> Result<(), String> {
    match input.retention { RetentionKind::Ordinary => copy_input(from, to), RetentionKind::SourceSnapshot => copy_source_snapshot(from, to) }
}

pub(crate) fn retained_inputs_digest(request: &Request, directory: &Path) -> Result<String, String> {
    let mut inputs = BTreeMap::new();
    for path in entries(&directory.join("inputs"))? {
        let name = path.file_name().and_then(|n| n.to_str()).ok_or("non-UTF-8 retained input name")?;
        let pin = match request.inputs.get(name) { Some(input) => input_digest(input, &path)?, None => digest(&path)? };
        inputs.insert(name.to_string(), pin);
    }
    Ok(evidence::digest_bytes(&a2_release::canonical_json(&inputs).map_err(|e| e.to_string())?))
}

pub(crate) fn copy_retained_inputs(request: &Request, from: &Path, to: &Path) -> Result<(), String> {
    disjoint_copy_destination(from, to)?;
    let paths = entries(from)?;
    let input_for = |name: &str| if name == "release" { Ok(&request.release) } else { request.inputs.get(name).ok_or_else(|| format!("unnominated retained input: {name}")) };
    let mut missing: BTreeSet<_> = request.inputs.keys().map(String::as_str).chain(std::iter::once("release")).collect();
    for path in &paths {
        let name = path.file_name().and_then(|n| n.to_str()).ok_or("non-UTF-8 retained input name")?;
        let input = input_for(name)?; missing.remove(name);
        if input_digest(input, path)? != input.blake3 { return Err(format!("retained input differs from nomination before copy: {name}")); }
    }
    if !missing.is_empty() { return Err(format!("missing nominated retained inputs: {missing:?}")); }
    std::fs::create_dir(to).map_err(|e| format!("new retained input destination: {e}"))?;
    for path in paths {
        let name = path.file_name().and_then(|n| n.to_str()).ok_or("non-UTF-8 retained input name")?;
        let input = input_for(name)?; let destination = to.join(name);
        retain_input(input, &path, &destination)?;
        if input_digest(input, &destination)? != input.blake3 { return Err(format!("copied retained input differs from nomination: {name}")); }
    }
    Ok(())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Command {
    pub id: String,
    pub program: String,
    pub args: Vec<String>,
    pub env: BTreeMap<String, String>,
    pub timeout_ms: u64,
    pub report: String,
    pub observations: Vec<Observation>,
    pub expected_cases: usize,
    pub report_kind: ReportKind,
    pub expected_ids: Vec<String>,
    pub case_contracts: BTreeMap<String, Vec<String>>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CaseMap {
    schema: String,
    profile: String,
    commands: BTreeMap<String, CaseMapEntry>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CaseMapEntry {
    report_kind: ReportKind,
    cases: BTreeMap<String, Vec<String>>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MutationPlan {
    schema: String,
    commands: BTreeMap<String, MutationCommandPlan>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MutationCommandPlan {
    #[serde(deserialize_with = "required_nullable")]
    oracle: Option<String>,
    #[serde(deserialize_with = "required_nullable")]
    cases: Option<String>,
    records: BTreeMap<String, MutationSelection>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MutationSelection {
    #[serde(deserialize_with = "required_nullable")]
    baseline: Option<String>,
    #[serde(deserialize_with = "required_nullable")]
    workload: Option<String>,
}

fn required_nullable<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(deserializer: D) -> Result<Option<T>, D::Error> {
    Option::<T>::deserialize(deserializer)
}

fn mutation_input<'a>(request: &'a Request, name: &str, kind: RetentionKind) -> Result<&'a Input, String> {
    safe_name(name)?;
    let input = request.inputs.get(name).ok_or_else(|| format!("unretained mutation input: {name}"))?;
    if input.retention != kind || request.bindings.get(name) != Some(&input.blake3) { return Err(format!("mutation input kind/identity binding mismatch: {name}")); }
    Ok(input)
}

fn command_flag<'a>(command: &'a Command, name: &str) -> Result<Option<&'a str>, String> {
    if command.args.iter().any(|arg| arg.starts_with(&format!("{name}="))) { return Err(format!("joined controlled mutation argument is not allowed: {name}")); }
    let mut value = None;
    for (index, _) in command.args.iter().enumerate().filter(|(_, arg)| arg.as_str() == name) {
        if value.is_some() { return Err(format!("duplicate controlled mutation argument: {name}")); }
        value = Some(command.args.get(index + 1).ok_or_else(|| format!("missing mutation argument value: {name}"))?.as_str());
    }
    Ok(value)
}

fn mutation_arguments(command: &Command, entry: &MutationCommandPlan) -> Result<(), String> {
    if command_flag(command, "--root")? != Some("{output}/mutation-root")
        || command_flag(command, "--report")? != Some(format!("{{output}}/{}", command.report).as_str())
        || command.env.get("A2_EVIDENCE").map(String::as_str) != Some("{output}/mutation-root/.work/evidence") {
        return Err("mutation source/report/evidence paths must name the owned stage and retained output".into());
    }
    for (flag, input) in [("--oracle", &entry.oracle), ("--cases", &entry.cases)] {
        let expected = input.as_ref().map(|name| format!("{{input:{name}}}"));
        if command_flag(command, flag)? != expected.as_deref() { return Err(format!("mutation {flag} differs from explicit input selection")); }
    }
    let workloads: BTreeSet<_> = entry.records.values().filter_map(|selection| selection.workload.as_ref()).collect();
    if workloads.len() > 1 { return Err("one mutation command cannot select multiple release workload paths".into()); }
    if command_flag(command, "--release")?.is_some() { return Err("mutation release selection must be staged; --release is not consumed by mutation-check".into()); }
    let mutation = command_flag(command, "--mutation")?.ok_or("mutation selection must be explicit")?;
    if mutation != "all" && command.expected_ids.as_slice() != [mutation] { return Err("mutation command selection differs from exact nominated identities".into()); }
    Ok(())
}

fn mutation_plan_entry(request: &Request, directory: &Path, command: &Command) -> Result<MutationCommandPlan, String> {
    mutation_input(request, "mutation-root", RetentionKind::SourceSnapshot)?;
    mutation_input(request, "mutation-plan", RetentionKind::Ordinary)?;
    let inputs = directory.join("inputs");
    let mut plan: MutationPlan = load(&inputs.join("mutation-plan"))?;
    let requested: BTreeSet<_> = request.commands.iter().filter(|c| c.report_kind == ReportKind::MutationDetection).map(|c| c.id.clone()).collect();
    if plan.schema != "a2-verification-mutation-plan/2" || plan.commands.keys().cloned().collect::<BTreeSet<_>>() != requested { return Err("unknown/incomplete mutation plan".into()); }
    let entry = plan.commands.remove(&command.id).ok_or("mutation command absent from retained plan")?;
    mutation_arguments(command, &entry)?;
    if entry.records.keys().collect::<BTreeSet<_>>() != command.expected_ids.iter().collect::<BTreeSet<_>>() { return Err("mutation selection map differs from exact nominated identities".into()); }
    let known: crate::registers::Required = a2_release::decode_json(include_bytes!("../../corpus/required.json"), "known mutation identities").map_err(|e| e.to_string())?;
    if entry.records.keys().any(|id| !known.mutations.contains(id)) { return Err("unknown mutation identity in retained plan".into()); }
    Ok(entry)
}

/// The retained workload preserves its release-directory context. Its shipped
/// subtree must be the nominated release, not merely a recipe-identical release.
pub(crate) fn mutation_workload_path(request: &Request, directory: &Path, command: &Command) -> Result<Option<PathBuf>, String> {
    let entry = mutation_plan_entry(request, directory, command)?;
    let Some(name) = entry.records.values().find_map(|selection| selection.workload.as_ref()) else { return Ok(None); };
    let input = mutation_input(request, name, RetentionKind::Ordinary)?;
    let retained = directory.join("inputs").join(name);
    if input_digest(input, &retained)? != input.blake3 { return Err(format!("retained mutation workload differs from its pin: {name}")); }
    let shipped = retained.join("release/shipped");
    let observed = digest(&shipped)?;
    if observed != request.release.blake3 { return Err(format!("mutation workload release differs: expected {}, observed {observed}", request.release.blake3)); }
    crate::mutation::validate_workload(&directory.join("inputs/mutation-root"), crate::mutation::DetectionWorkload::ReleaseCorpus { shipped_release: &shipped })?;
    Ok(Some(shipped))
}

/// Expected detections are resolved from separately pinned source, baseline and
/// launcher inputs. A certificate never chooses its own executable or workload.
pub(crate) fn mutation_expected_records(request: &Request, directory: &Path, command: &Command) -> Result<BTreeMap<String, serde_json::Value>, String> {
    let entry = mutation_plan_entry(request, directory, command)?;
    let inputs = directory.join("inputs");
    let workload_path = mutation_workload_path(request, directory, command)?;
    let root = inputs.join("mutation-root");
    let oracle = match &entry.oracle {
        Some(name) if name == "oracle" => { mutation_input(request, name, RetentionKind::Ordinary)?; inputs.join(name) },
        Some(_) => return Err("oracle-comparison input must use the distinct oracle role".into()),
        None => root.join("verification/lean/.lake/build/bin/oracle"),
    };
    let cases = match &entry.cases {
        Some(name) => { mutation_input(request, name, RetentionKind::Ordinary)?; inputs.join(name) },
        None => crate::mutation::default_cases(&root),
    };
    let launcher = inputs.join(&command.program);
    let mut records = BTreeMap::new();
    for (id, selection) in &entry.records {
        let baseline = match &selection.baseline {
            Some(name) => { mutation_input(request, name, RetentionKind::Ordinary)?; Some(inputs.join(name)) },
            None => None,
        };
        let workload = match &selection.workload {
            Some(_) => crate::mutation::DetectionWorkload::ReleaseCorpus { shipped_release: workload_path.as_deref().ok_or("selected mutation workload missing")? },
            None => crate::mutation::DetectionWorkload::None,
        };
        let expected = crate::mutation::expected_detection(&root, id, &oracle, &cases, baseline.as_deref(), &launcher, workload)?;
        if matches!(&expected.subject, crate::evidence::DetectionSubject::OracleCompared { .. } | crate::evidence::DetectionSubject::ReleaseCorpus { .. }) && entry.oracle.is_none() { return Err("oracle-compared mutation lacks a separately retained oracle".into()); }
        records.insert(id.clone(), serde_json::json!({"schema": crate::evidence::MUTATION_DETECTION_SCHEMA, "id": expected.id, "class": expected.class, "detector": expected.detector, "detected": true, "subject": expected.subject, "patch_blake3": expected.patch_blake3, "expect_blake3": expected.expect_blake3, "expected_failing_cases": expected.expected_failing_cases, "failing_cases": expected.expected_failing_cases}));
    }
    Ok(records)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub path: String,
    /// An explicit JSON pointer compares one semantic field; absent compares bytes.
    pub pointer: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema: String,
    pub release: Input,
    pub inputs: BTreeMap<String, Input>,
    pub bindings: BTreeMap<String, String>,
    pub requirements: Vec<policy::Requirement>,
    pub commands: Vec<Command>,
    pub assumptions: Vec<String>,
    pub known_failures: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema: String,
    pub request: Request,
    pub request_blake3: String,
    pub results: Vec<policy::ResultRecord>,
    pub files: BTreeMap<String, FileIdentity>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileIdentity {
    pub length_decimal: String,
    pub blake3: String,
}

pub fn load<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    // Reuse the independent duplicate-key-aware JSON boundary rather than serde's
    // last-key-wins map parser.
    a2_release::decode_json(&bytes, "dossier").map_err(|e| format!("{}: {e}", path.display()))
}

pub fn write<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let bytes = a2_release::canonical_json(value).map_err(|e| e.to_string())?;
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(path)
        .map_err(|e| format!("create {}: {e}", path.display()))?;
    file.write_all(&bytes).map_err(|e| format!("write {}: {e}", path.display()))
}

pub fn safe_name(value: &str) -> Result<(), String> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        return Err(format!("unsafe input/command name: {value:?}"));
    }
    Ok(())
}

pub fn relative(value: &str) -> Result<&Path, String> {
    let path = Path::new(value);
    if value.is_empty() || path.components().any(|c| !matches!(c, Component::Normal(_))) {
        return Err(format!("unsafe relative path: {value:?}"));
    }
    Ok(path)
}

fn entries(path: &Path) -> Result<Vec<PathBuf>, String> {
    let mut entries = std::fs::read_dir(path).map_err(|e| format!("{}: {e}", path.display()))?
        .map(|e| e.map(|e| e.path())).collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
    entries.sort(); Ok(entries)
}

/// A directory identity binds names, file kinds, lengths and bytes in lexical order.
/// Symlinks and special files are refused, including at the nominated root. Parents
/// are trusted and must remain stable during archival and execution.
pub fn digest(path: &Path) -> Result<String, String> {
    let meta = std::fs::symlink_metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if meta.is_file() { return evidence::digest_file(path); }
    if !meta.is_dir() { return Err(format!("not a regular file or directory: {}", path.display())); }
    let mut hasher = blake3::Hasher::new(); hasher.update(b"a2-verification-tree-v1\0");
    for entry in entries(path)? {
        let name = entry.file_name().and_then(|n| n.to_str()).ok_or("non-UTF-8 input name")?;
        let child = digest(&entry)?;
        let m = std::fs::symlink_metadata(&entry).map_err(|e| e.to_string())?;
        hasher.update(&(name.len() as u64).to_le_bytes()); hasher.update(name.as_bytes());
        hasher.update(&[u8::from(m.is_dir())]);
        hasher.update(&(if m.is_file() { m.len() } else { 0 }).to_le_bytes());
        hasher.update(child.as_bytes());
    }
    Ok(hasher.finalize().to_hex().to_string())
}

/// A recursive destination inside its source would become another input while
/// traversal is running. Resolve physical parents before creating anything;
/// existing destinations (including dangling links) are never overwritten.
/// Parent paths must remain stable throughout the subsequent path-based copy.
pub(crate) fn disjoint_copy_destination(from: &Path, to: &Path) -> Result<(), String> {
    let source = from.canonicalize().map_err(|e| format!("copy source {}: {e}", from.display()))?;
    match std::fs::symlink_metadata(to) {
        Ok(_) => return Err(format!("destination exists: {}", to.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {},
        Err(e) => return Err(format!("copy destination {}: {e}", to.display())),
    }
    let parent = to.parent().filter(|path| !path.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let destination = parent.canonicalize().map_err(|e| format!("copy destination parent {}: {e}", parent.display()))?
        .join(to.file_name().ok_or("copy destination needs a final file name")?);
    if destination.starts_with(&source) || source.starts_with(&destination) {
        return Err(format!("copy source and destination must be disjoint: {} -> {}", source.display(), destination.display()));
    }
    Ok(())
}

/// Copies require a new, physically disjoint destination with an existing trusted
/// parent. Refused containment does not create any destination node.
pub fn copy_input(from: &Path, to: &Path) -> Result<(), String> {
    disjoint_copy_destination(from, to)?;
    copy_ordinary_node(from, to)
}

fn copy_ordinary_node(from: &Path, to: &Path) -> Result<(), String> {
    let meta = std::fs::symlink_metadata(from).map_err(|e| format!("{}: {e}", from.display()))?;
    if meta.is_file() {
        if to.exists() { return Err(format!("destination exists: {}", to.display())); }
        std::fs::copy(from, to).map_err(|e| format!("copy {}: {e}", from.display()))?;
    } else if meta.is_dir() {
        std::fs::create_dir(to).map_err(|e| format!("create {}: {e}", to.display()))?;
        for path in entries(from)? { copy_ordinary_node(&path, &to.join(path.file_name().ok_or("missing name")?))?; }
    } else { return Err(format!("symlink or special input refused: {}", from.display())); }
    Ok(())
}

/// Source snapshots preserve one presentation alias as a link, not flattened bytes.
/// Every ancestor and the complete target subtree must be link-free; stable trusted
/// parents remain a prerequisite because these are path-based archival operations.
fn source_alias_bytes(root: &Path, path: &Path) -> Result<Vec<u8>, String> {
    const ALIAS: &str = "crates/worldlab/src/report/templates/battle";
    const TARGET: &str = "../../../../battle-text/src/templates";
    if path.strip_prefix(root).map_err(|e| e.to_string())? != Path::new(ALIAS) { return Err("source snapshot contains an unapproved alias path".into()); }
    let literal = std::fs::read_link(path).map_err(|e| e.to_string())?;
    if literal.as_os_str() != std::ffi::OsStr::new(TARGET) { return Err("source alias literal target differs".into()); }
    for relative in ["crates/worldlab/src/report/templates", "crates/battle-text/src/templates"] {
        let mut ancestor = root.to_path_buf();
        for component in Path::new(relative).components() {
            ancestor.push(component);
            if !std::fs::symlink_metadata(&ancestor).map_err(|e| e.to_string())?.is_dir() { return Err("source alias ancestors must be ordinary directories".into()); }
        }
    }
    let canonical_root = root.canonicalize().map_err(|e| e.to_string())?;
    let allowed = root.join("crates/battle-text/src/templates");
    let resolved = path.parent().ok_or("source alias has no parent")?.join(&literal).canonicalize().map_err(|e| e.to_string())?;
    if !resolved.starts_with(&canonical_root) || resolved != allowed.canonicalize().map_err(|e| e.to_string())? { return Err("source alias leaves its own snapshot target".into()); }
    digest(&allowed)?;
    Ok(TARGET.as_bytes().to_vec())
}

pub(crate) fn source_snapshot_digest(root: &Path) -> Result<String, String> {
    if !std::fs::symlink_metadata(root).map_err(|e| e.to_string())?.is_dir() { return Err("source snapshot root must be an ordinary directory".into()); }
    fn node(root: &Path, path: &Path) -> Result<String, String> {
        let metadata = std::fs::symlink_metadata(path).map_err(|e| e.to_string())?;
        if metadata.is_file() { return evidence::digest_file(path); }
        if metadata.file_type().is_symlink() { return source_alias_digest(&source_alias_bytes(root, path)?); }
        if !metadata.is_dir() { return Err("source snapshot contains a special file".into()); }
        let mut hash = blake3::Hasher::new(); hash.update(b"a2-verification-source-snapshot-v1\0");
        for child in entries(path)? {
            let name = child.file_name().and_then(|n| n.to_str()).ok_or("non-UTF-8 source snapshot name")?;
            let child_pin = node(root, &child)?;
            let m = std::fs::symlink_metadata(&child).map_err(|e| e.to_string())?;
            let kind = if m.is_dir() { 1 } else if m.file_type().is_symlink() { 2 } else { 0 };
            hash.update(&(name.len() as u64).to_le_bytes()); hash.update(name.as_bytes()); hash.update(&[kind]);
            hash.update(&(if m.is_dir() { 0 } else { m.len() }).to_le_bytes()); hash.update(child_pin.as_bytes());
        }
        Ok(hash.finalize().to_hex().to_string())
    }
    node(root, root)
}

pub(crate) fn copy_source_snapshot(from: &Path, to: &Path) -> Result<(), String> {
    disjoint_copy_destination(from, to)?;
    let expected = source_snapshot_digest(from)?;
    fn copy(root: &Path, from: &Path, to: &Path) -> Result<(), String> {
        let metadata = std::fs::symlink_metadata(from).map_err(|e| e.to_string())?;
        if metadata.is_file() { return copy_ordinary_node(from, to); }
        if metadata.is_dir() {
            std::fs::create_dir(to).map_err(|e| format!("new snapshot directory {}: {e}", to.display()))?;
            for path in entries(from)? { copy(root, &path, &to.join(path.file_name().ok_or("source entry name missing")?))?; }
            return Ok(());
        }
        if metadata.file_type().is_symlink() {
            let bytes = source_alias_bytes(root, from)?;
            let literal = std::str::from_utf8(&bytes).map_err(|e| e.to_string())?;
            #[cfg(unix)]
            { return std::os::unix::fs::symlink(literal, to).map_err(|e| format!("retain source alias: {e}")); }
            #[cfg(not(unix))]
            { let _ = (literal, to); return Err("source alias retention requires Linux/macOS".into()); }
        }
        Err("source snapshot contains a special file".into())
    }
    copy(from, from, to)?;
    if source_snapshot_digest(to)? != expected { return Err("source snapshot changed during retention".into()); }
    Ok(())
}

fn source_alias_digest(bytes: &[u8]) -> Result<String, String> {
    let mut hash = blake3::Hasher::new(); hash.update(b"a2-verification-source-alias-v1\0"); hash.update(bytes);
    Ok(hash.finalize().to_hex().to_string())
}

fn evidence_pin(root: &Path, path: &Path, request: &Request) -> Result<String, String> {
    if std::fs::symlink_metadata(path).map_err(|e| e.to_string())?.file_type().is_symlink() {
        for (name, input) in &request.inputs {
            let snapshot = root.join("inputs").join(name);
            if input.retention == RetentionKind::SourceSnapshot && path.starts_with(&snapshot) {
                return source_alias_digest(&source_alias_bytes(&snapshot, path)?);
            }
        }
        return Err(format!("alias outside a typed source snapshot: {}", path.display()));
    }
    digest(path)
}

fn census(root: &Path, directory: &Path, out: &mut BTreeMap<String, FileIdentity>, request: &Request) -> Result<(), String> {
    for path in entries(directory)? {
        let meta = std::fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        if meta.is_dir() { census(root, &path, out, request)?; }
        else if meta.is_file() || meta.file_type().is_symlink() {
            let name = path.strip_prefix(root).map_err(|e| e.to_string())?.to_str().ok_or("non-UTF-8 evidence name")?;
            if ["verification.json", "files.json"].contains(&name) { continue; }
            out.insert(name.into(), FileIdentity { length_decimal: meta.len().to_string(), blake3: evidence_pin(root, &path, request)? });
        } else { return Err(format!("nonregular dossier evidence: {}", path.display())); }
    }
    Ok(())
}

pub fn request_digest(request: &Request) -> Result<String, String> {
    // Source locations are provenance. Reproduction can relocate the same pinned
    // bytes without changing the subject or granting an evidence-reuse exception.
    let mut normalized = request.clone(); normalized.release.path = PathBuf::new();
    for input in normalized.inputs.values_mut() { input.path = PathBuf::new(); }
    let bytes = a2_release::canonical_json(&normalized).map_err(|e| e.to_string())?;
    let mut h = blake3::Hasher::new(); h.update(b"a2-verification-nomination-v5\0"); h.update(&bytes);
    Ok(h.finalize().to_hex().to_string())
}

pub fn validate_request(request: &Request) -> Result<(), String> {
    if request.schema != SCHEMA { return Err("unknown dossier request version".into()); }
    if request.release.retention != RetentionKind::Ordinary { return Err("release requires ordinary immutable-artifact retention".into()); }
    for key in policy::BINDINGS {
        if request.bindings.get(*key).is_none_or(String::is_empty) { return Err(format!("missing binding: {key}")); }
    }
    if request.bindings.get("release") != Some(&request.release.blake3) { return Err("release binding differs from pinned input".into()); }
    for name in ["executable", "adapter", "checker", "lean-runtime", "proof-registry"] {
        let input = request.inputs.get(name).ok_or_else(|| format!("missing input: {name}"))?;
        if request.bindings.get(name) != Some(&input.blake3) { return Err(format!("{name} binding differs from pinned input")); }
    }
    for name in ["spec-source", "semantic-closure", "contracts", "profile", "lean-toolchain", "lean-dependencies", "axiom-policy", "extraction", "independent-reader", "corpus", "generators", "workload", "rust-toolchain", "case-map"] {
        let input = request.inputs.get(name).ok_or_else(|| format!("missing retained binding input: {name}"))?;
        if request.bindings.get(name) != Some(&input.blake3) { return Err(format!("{name} differs from retained input identity")); }
    }
    if request.bindings["executable"] == request.bindings["adapter"] { return Err("nominated executable cannot be the adapter-linked build".into()); }
    if request.requirements.is_empty() { return Err("nomination has no required evidence".into()); }
    let mut ids = BTreeSet::new();
    for (name, input) in &request.inputs {
        safe_name(name)?; a2_release::Digest::parse(&input.blake3)?;
        if name == "release" { return Err("release is a reserved retained input name".into()); }
    }
    for command in &request.commands {
        safe_name(&command.id)?; relative(&command.report)?;
        if !ids.insert(command.id.as_str()) { return Err(format!("duplicate command: {}", command.id)); }
        if !request.inputs.contains_key(&command.program) { return Err(format!("unretained program: {}", command.program)); }
        if request.inputs[&command.program].retention != RetentionKind::Ordinary { return Err("executable inputs require ordinary file retention".into()); }
        if command.timeout_ms == 0 { return Err(format!("zero command timeout: {}", command.id)); }
        if command.expected_ids.iter().any(String::is_empty) || command.expected_ids.iter().collect::<BTreeSet<_>>().len() != command.expected_ids.len() { return Err("empty or duplicate nominated report identities".into()); }
        let case_ids: BTreeSet<_> = if command.report == "exit" { BTreeSet::from(["execution"]) } else { command.expected_ids.iter().map(String::as_str).collect() };
        if command.case_contracts.keys().map(String::as_str).collect::<BTreeSet<_>>() != case_ids { return Err("case-to-contract map must bind every exact report identity".into()); }
        for contracts in command.case_contracts.values() {
            if contracts.is_empty() || contracts.iter().collect::<BTreeSet<_>>().len() != contracts.len() { return Err("empty or duplicate case contract mapping".into()); }
        }
        match command.report_kind {
            ReportKind::SubjectExercise if command.id == "actual-engine" && command.report == "exit" => {},
            ReportKind::AuditedProof if command.id == "proof-recheck" && command.report == "exit" => {},
            ReportKind::SubjectExercise | ReportKind::AuditedProof => return Err("direct process capability bound to wrong command".into()),
            ReportKind::MutationDetection => return Err("mutation report handler not qualified".into()),
            _ if command.report == "exit" => return Err("typed implementation evidence requires a report".into()),
            _ if command.expected_ids.is_empty() => return Err("typed report requires exact nominated identities".into()),
            _ => {},
        }
        let entry = command.args.first().map(String::as_str);
        match command.report_kind {
            ReportKind::Conformance if command.program == "adapter" && entry == Some("conform") => {},
            ReportKind::ExhaustiveRecipe | ReportKind::SeededRecipe if command.program == "adapter" && entry == Some("recipe") => {},
            ReportKind::Information if command.program == "adapter" && entry == Some("info") => {},
            ReportKind::BuildParity if command.program == "adapter" && entry == Some("build-parity") => {},
            ReportKind::Requirements if command.program == "adapter" && entry.is_some_and(|e| ["contracts", "coverage", "matrix", "mutations"].contains(&e)) && command.args.get(1).map(String::as_str) == Some("check") => {},
            ReportKind::ServerDrills if command.program == "server-driver" && command.env.get("A2_SERVER_TEST_BINARY").map(String::as_str) == Some("{input:server}") && command.env.get("A2_SERVER_TEST_RELEASE").map(String::as_str) == Some("{release}") => {
                for name in ["server", "server-driver"] {
                    let input = request.inputs.get(name).ok_or("actual server drill input missing")?;
                    if request.bindings.get(name) != Some(&input.blake3) { return Err(format!("server drill binding missing: {name}")); }
                }
            },
            ReportKind::SubjectExercise | ReportKind::AuditedProof => {},
            _ => return Err("report capability does not match the nominated production harness entry point".into()),
        }
        for observation in &command.observations {
            relative(&observation.path)?;
            if observation.pointer.as_ref().is_some_and(|p| !p.starts_with('/')) { return Err("JSON pointer must start with /".into()); }
        }
        if command.report == "exit" && !["actual-engine", "proof-recheck"].contains(&command.id.as_str()) {
            return Err(format!("corpus evidence requires a complete harness report: {}", command.id));
        }
        if command.report != "exit" && command.expected_cases == 0 { return Err("report command requires a nonempty pinned case count".into()); }
        for arg in &command.args {
            if Path::new(arg).is_absolute() || Path::new(arg).components().any(|c| c == Component::ParentDir) {
                return Err(format!("command must address retained inputs through placeholders: {arg}"));
            }
        }
    }
    let mut obligations = BTreeSet::new();
    for req in &request.requirements {
        if req.contract.is_empty() || !["model-proof", "instance-proof", "checker-run", "conformance", "bounded-exhaustive", "recovery-drill", "mutation-detection"].contains(&req.class.as_str()) {
            return Err("unknown or empty evidence requirement".into());
        }
        if !obligations.insert((&req.contract, &req.class, &req.command)) { return Err("duplicate requirement".into()); }
        if !ids.contains(req.command.as_str()) { return Err(format!("required command absent: {}", req.command)); }
        let command = request.commands.iter().find(|c| c.id == req.command).ok_or("command absent")?;
        if !command.report_kind.supports(&req.class) { return Err(format!("{} cannot establish {}", req.command, req.class)); }
        if req.case_ids.is_empty() || req.case_ids.iter().collect::<BTreeSet<_>>().len() != req.case_ids.len()
            || req.case_ids.iter().any(|id| command.case_contracts.get(id).is_none_or(|contracts| !contracts.contains(&req.contract))) {
            return Err(format!("requirement lacks exact case-to-contract binding: {} {}", req.contract, req.class));
        }
        if command.report_kind == ReportKind::BuildParity && req.contract != "CMP-06" { return Err("build parity establishes only the nominated-build coupling claim".into()); }
        if command.report_kind == ReportKind::SubjectExercise && !["REL-09", "REL-10"].contains(&req.contract.as_str()) { return Err("direct executable exercise establishes only execution/source-free loading checks".into()); }
    }
    // These are coupling checks, not interchangeable with a model theorem.
    for (id, program) in [("actual-engine", "executable"), ("nominated-build-parity", "adapter"), ("proof-recheck", "checker")] {
        if !request.commands.iter().any(|c| c.id == id && c.program == program)
            || !request.requirements.iter().any(|r| r.command == id) {
            return Err(format!("missing mandatory {id} through retained {program}"));
        }
    }
    let engine = request.commands.iter().find(|c| c.id == "actual-engine").ok_or("missing actual-engine")?;
    if engine.args.first().map(String::as_str) != Some("run") || !engine.args.windows(2).any(|a| a == ["--release", "{release}"]) {
        return Err("actual-engine must run nominated worldlab with the retained release".into());
    }
    if !engine.observations.iter().any(|o| o.pointer.as_deref() == Some("/final_hash")) {
        return Err("actual-engine must retain its produced final causal hash".into());
    }
    let checker = request.commands.iter().find(|c| c.id == "proof-recheck").ok_or("missing proof-recheck")?;
    if checker.report_kind != ReportKind::AuditedProof || checker.args != ["--fresh", "Aincrad"] || !checker.env.is_empty()
        || !checker.observations.is_empty() || checker.expected_cases != 0 || !checker.expected_ids.is_empty() {
        return Err("proof-recheck requires the fixed fresh build, axiom/statement audit and kernel replay capability".into());
    }
    for name in ["spec-source", "axiom-policy", "proof-registry", "lean-runtime"] {
        if request.inputs[name].retention != RetentionKind::Ordinary { return Err(format!("proof input requires ordinary cache-free retention: {name}")); }
    }
    let parity = request.commands.iter().find(|c| c.id == "nominated-build-parity").ok_or("missing nominated-build-parity")?;
    if parity.args.first().map(String::as_str) != Some("build-parity")
        || !parity.args.windows(2).any(|a| a == ["--engine", "{input:executable}"])
        || !parity.args.windows(2).any(|a| a == ["--release", "{release}"]) {
        return Err("nominated-build-parity must exercise the retained executable and release".into());
    }
    Ok(())
}

fn validate_obligations(request: &Request, inputs: &Path) -> Result<(), String> {
    use crate::registers::EvidenceClass as E;
    let class = |e| match e { E::ModelProof => "model-proof", E::InstanceProof => "instance-proof", E::CheckerRun => "checker-run", E::Conformance => "conformance", E::BoundedExhaustive => "bounded-exhaustive", E::RecoveryDrill => "recovery-drill", E::MutationDetection => "mutation-detection" };
    let mut required = BTreeSet::new();
    let authoritative: crate::registers::Required = a2_release::decode_json(include_bytes!("../../corpus/required.json"), "required obligations").map_err(|e| e.to_string())?;
    let expected_ids: BTreeSet<_> = authoritative.obligations.iter().flat_map(|o| (1..=o.count).map(move |n| format!("{}-{n:02}", o.prefix))).collect();
    let mut actual_ids = BTreeSet::new();
    for file in crate::registers::json_files(&inputs.join("contracts"))? {
        for contract in crate::registers::load_contracts(&file)?.entries {
            if contract.profile == "reference-v1" {
                if !actual_ids.insert(contract.id.clone()) { return Err(format!("duplicate profile contract: {}", contract.id)); }
                if contract.evidence.is_empty() { return Err(format!("contract has no evidence obligations: {}", contract.id)); }
                if request.requirements.iter().any(|requirement| requirement.contract == contract.id && matches!(requirement.class.as_str(), "model-proof" | "instance-proof")) {
                    let registry = crate::registers::registered_theorem_fingerprints(&inputs.join("proof-registry"))?;
                    if contract.formal.is_empty() || contract.formal.iter().any(|theorem| !registry.contains_key(theorem)) {
                        return Err(format!("proof registry omits claimed formal statements: {}", contract.id));
                    }
                }
                for evidence in contract.evidence { required.insert((contract.id.clone(), class(evidence).to_string())); }
            }
        }
    }
    if actual_ids != expected_ids { return Err(format!("profile contract census mismatch: missing {:?}, unexpected {:?}", expected_ids.difference(&actual_ids).collect::<Vec<_>>(), actual_ids.difference(&expected_ids).collect::<Vec<_>>())); }
    validate_case_map(request, inputs, &expected_ids)?;
    if required.is_empty() { return Err("retained contract set has no reference-v1 obligations".into()); }
    let nominated: BTreeSet<_> = request.requirements.iter().map(|r| (r.contract.clone(), r.class.clone())).collect();
    for (contract, class) in required.difference(&nominated) {
        return Err(format!("nomination omits profile obligation: {contract} {class}"));
    }
    Ok(())
}

fn validate_case_map(request: &Request, inputs: &Path, expected_ids: &BTreeSet<String>) -> Result<(), String> {
    let map: CaseMap = load(&inputs.join("case-map"))?;
    if map.schema != "a2-verification-case-map/1" || map.profile != "reference-v1" || map.commands.len() != request.commands.len() { return Err("unknown/incomplete profile case map".into()); }
    for command in &request.commands {
        let entry = map.commands.get(&command.id).ok_or("command absent from independent profile case map")?;
        if entry.report_kind != command.report_kind || entry.cases != command.case_contracts { return Err(format!("profile case map mismatch: {}", command.id)); }
        if entry.cases.values().flatten().any(|id| !expected_ids.contains(id)) { return Err("unknown contract in profile case map".into()); }
    }
    Ok(())
}

pub fn create(request: &Request, destination: &Path, reaping: &crate::child_group::ReapingGuard<'_>) -> Result<Manifest, String> {
    reaping.ensure_active()?;
    validate_request(request)?;
    let release = a2_release::inspect(&request.release.path).map_err(|e| format!("subject release: {e}"))?;
    if digest(&request.release.path)? != request.release.blake3 { return Err("release input digest mismatch".into()); }
    for (name, input) in &request.inputs {
        if input_digest(input, &input.path)? != input.blake3 { return Err(format!("input digest mismatch: {name}")); }
    }
    let engine_binding = release.manifest().core.engine_requirement.semantics_source_id.hex();
    if request.bindings.get("engine") != Some(&engine_binding) { return Err("release engine requirement differs from nomination".into()); }
    for (key, observed) in [("release-id", release.id().hex()), ("release-manifest", release.manifest_digest().hex()), ("calibration", evidence::digest_bytes(release.payload_bytes(a2_release::PayloadRole::EffectiveCalibration)))] {
        if request.bindings.get(key) != Some(&observed) { return Err(format!("release subject mismatch: {key}")); }
    }
    for source in std::iter::once(&request.release.path).chain(request.inputs.values().map(|input| &input.path)) {
        disjoint_copy_destination(source, destination)?;
    }
    std::fs::create_dir(destination).map_err(|e| format!("new dossier {}: {e}", destination.display()))?;
    let input_dir = destination.join("inputs"); std::fs::create_dir(&input_dir).map_err(|e| e.to_string())?;
    // The loader's held buffers are authoritative even if the source files change.
    release.write_to(&input_dir.join("release")).map_err(|e| e.to_string())?;
    if digest(&input_dir.join("release"))? != request.release.blake3 { return Err("release changed during nomination".into()); }
    for (name, input) in &request.inputs {
        retain_input(input, &input.path, &input_dir.join(name))?;
        if input_digest(input, &input_dir.join(name))? != input.blake3 { return Err(format!("input changed during archival: {name}")); }
    }
    validate_obligations(request, &input_dir)?;
    let results = reproduce::run_commands(request, destination, reaping)?;
    let contracts = crate::registers::json_files(&input_dir.join("contracts"))?.iter()
        .map(|p| load::<serde_json::Value>(p)).collect::<Result<Vec<_>, _>>()?;
    write(&destination.join("contracts.json"), &contracts)?;
    for (name, classes) in [("proof-report.json", vec!["model-proof", "instance-proof"]),
        ("conformance-report.json", vec!["conformance", "bounded-exhaustive"]),
        ("content-report.json", vec!["checker-run"]), ("recovery-report.json", vec!["recovery-drill"]),
        ("mutation-report.json", vec!["mutation-detection"])] {
        let requirements: Vec<_> = request.requirements.iter().filter(|r| classes.contains(&r.class.as_str())).collect();
        let commands: BTreeSet<_> = requirements.iter().map(|r| &r.command).collect();
        let selected: Vec<_> = results.iter().filter(|r| commands.contains(&r.command)).collect();
        write(&destination.join(name), &serde_json::json!({"requirements": requirements, "results": selected}))?;
    }
    write(&destination.join("trust.json"), &serde_json::json!({"authenticated": false, "assumptions": request.assumptions, "known_failures": request.known_failures}))?;
    write(&destination.join("reproduce.json"), request)?;
    for (dir, value) in [("cases", serde_json::json!({"retained_corpus": "inputs/corpus", "blake3": request.bindings["corpus"]})),
        ("logs", serde_json::json!({"retained_command_logs": "runs", "commands": request.commands.iter().map(|c| &c.id).collect::<Vec<_>>()}))] {
        std::fs::create_dir(destination.join(dir)).map_err(|e| e.to_string())?;
        write(&destination.join(dir).join("index.json"), &value)?;
    }
    let mut files = BTreeMap::new();
    census(destination, destination, &mut files, request)?;
    write(&destination.join("files.json"), &files)?;
    let manifest = Manifest { schema: SCHEMA.into(), request: request.clone(), request_blake3: request_digest(request)?, results, files };
    write(&destination.join("verification.json"), &manifest)?;
    Ok(manifest)
}

pub fn verify(manifest: &Manifest, directory: &Path, expected: &Request) -> Result<policy::Decision, String> {
    validate_request(expected)?;
    if manifest.schema != SCHEMA || request_digest(&manifest.request)? != manifest.request_blake3 {
        return Err("manifest version or request identity mismatch".into());
    }
    if request_digest(expected)? != manifest.request_blake3 { return Err("nomination differs from dossier request".into()); }
    let stored: BTreeMap<String, FileIdentity> = load(&directory.join("files.json"))?;
    let mut actual = BTreeMap::new(); census(directory, directory, &mut actual, expected)?;
    if actual != manifest.files || stored != manifest.files { return Err("dossier file lengths, digests or census mismatch".into()); }
    for (path, pin) in &manifest.files {
        relative(path)?;
        if evidence_pin(directory, &directory.join(path), expected)? != pin.blake3 { return Err(format!("retained bytes mismatch: {path}")); }
    }
    let inputs = directory.join("inputs");
    if digest(&inputs.join("release"))? != expected.release.blake3 { return Err("retained release mismatch".into()); }
    for (name, input) in &expected.inputs {
        if input_digest(input, &inputs.join(name))? != input.blake3 { return Err(format!("retained input mismatch: {name}")); }
    }
    validate_obligations(expected, &inputs)?;
    for result in &manifest.results {
        safe_name(&result.command)?;
        let output = directory.join("runs").join(&result.command);
        let stored: policy::ResultRecord = load(&output.join("execution.json"))?;
        if &stored != result { return Err(format!("manifest result differs from retained execution: {}", result.command)); }
        if evidence::digest_file(&output.join("stdout"))? != result.stdout || evidence::digest_file(&output.join("stderr"))? != result.stderr {
            return Err(format!("result log identity mismatch: {}", result.command));
        }
        let command = expected.commands.iter().find(|c| c.id == result.command).ok_or("unrequested result command")?;
        if command.report_kind == ReportKind::AuditedProof && result.status == crate::status::Status::Pass {
            reproduce::verify_proof_gate(expected, directory, &output, result)?;
        }
        if result.evidence != reproduce::case_evidence(command, &expected.requirements, result) { return Err(format!("case evidence differs from independently nominated boundaries: {}", result.command)); }
        if result.status == crate::status::Status::Pass && command.report != "exit" {
            let (s, complete) = reproduce::qualified_report_status(&output.join(&command.report), command, expected, directory)?;
            if s != crate::status::Status::Pass || !complete { return Err(format!("passing summary has incomplete/nonpassing report: {}", result.command)); }
            let pin = if command.report_kind == ReportKind::ServerDrills { drill_semantic_digest(&output.join(&command.report))? } else { digest(&output.join(&command.report))? };
            if result.observations.get(&format!("report:{}", command.report)) != Some(&pin) { return Err(format!("result report observation mismatch: {}", result.command)); }
        }
        if command.report_kind == ReportKind::ServerDrills {
            let report: DrillReport = load(&output.join(&command.report))?;
            if report.server_blake3 != expected.inputs.get("server").ok_or("server input missing")?.blake3
                || report.driver_blake3 != expected.inputs.get("server-driver").ok_or("server driver missing")?.blake3
                || report.release_blake3 != expected.release.blake3 || Some(&report.release_id) != expected.bindings.get("release-id")
                || Some(&report.manifest_blake3) != expected.bindings.get("release-manifest") || report.raw_blake3 != result.stdout {
                return Err("server drill report subject/raw-byte binding mismatch".into());
            }
        }
    }
    let mut observed = manifest.request.bindings.clone();
    let engine_command = expected.commands.iter().find(|c| c.id == "actual-engine").ok_or("actual-engine command missing")?;
    let meta = engine_command.observations.iter().find(|o| o.pointer.as_deref() == Some("/final_hash")).ok_or("missing actual-engine hash observation")?;
    let metadata_path = directory.join("runs/actual-engine").join(&meta.path);
    // The executable's saved run records its own build descriptor. Inspect that
    // descriptor instead of accepting the adapter's descriptor as its substitute.
    if let Ok(metadata) = load::<serde_json::Value>(&metadata_path) {
        for (key, pointer) in [("executable", "/release/execution/executable_digest"), ("engine", "/release/execution/engine/semantics_source_id"), ("target", "/release/execution/target"), ("build-profile", "/release/execution/profile"), ("rust-build-toolchain", "/release/execution/toolchain"), ("release-id", "/release/release_id"), ("release-manifest", "/release/manifest_digest")] {
            observed.insert(key.into(), metadata.pointer(pointer).and_then(|v| v.as_str()).unwrap_or("").into());
        }
        let features = metadata.pointer("/release/execution/features").ok_or("actual executable missing features")?;
        observed.insert("features".into(), String::from_utf8(a2_release::canonical_json(features).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?);
    } else {
        observed.insert("executable".into(), String::new());
    }
    let parity = expected.commands.iter().find(|c| c.id == "nominated-build-parity").ok_or("parity command missing")?;
    let parity_path = directory.join("runs/nominated-build-parity").join(&parity.report);
    if let Ok(report) = load::<serde_json::Value>(&parity_path) {
        for (key, pointer) in [("adapter", "/adapter"), ("executable", "/executable"), ("release", "/release"), ("engine", "/engine/semantics_source_id")] {
            if report.pointer(pointer).and_then(|v| v.as_str()) != expected.bindings.get(key).map(String::as_str) {
                observed.insert(key.into(), String::new());
            }
        }
    } else { observed.insert("adapter".into(), String::new()); }
    Ok(policy::evaluate(&expected.bindings, &observed, &expected.requirements, &manifest.results))
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParityRequest {
    pub release: Input,
    pub executable: Input,
    pub seeds: Vec<u64>,
    pub days: u32,
    pub timeout_ms: u64,
}

/// Compare the actual nominated worldlab with this adapter-linked engine on equal
/// retained release bytes and seed/day inputs. The result is bounded conformance,
/// not universal build equivalence. Every full causal snapshot hash participates.
pub fn run_parity(request: &ParityRequest, destination: &Path, reaping: &crate::child_group::ReapingGuard<'_>) -> Result<serde_json::Value, String> {
    reaping.ensure_active()?;
    use crate::status::Status;
    if request.seeds.len() < 3 || request.seeds.iter().collect::<BTreeSet<_>>().len() != request.seeds.len() {
        return Err("build parity requires at least three distinct fixed seeds".into());
    }
    let minutes = request.days.checked_mul(1440).filter(|m| *m > 0).ok_or("invalid parity day horizon")?;
    if request.timeout_ms == 0 { return Err("zero parity timeout".into()); }
    let release = a2_release::load(&request.release.path, &a2_release::EngineDescriptor::current()).map_err(|e| e.to_string())?;
    for (name, input) in [("release", &request.release), ("executable", &request.executable)] {
        if input.retention != RetentionKind::Ordinary { return Err(format!("parity artifact requires ordinary retention: {name}")); }
        if digest(&input.path)? != input.blake3 { return Err(format!("parity input mismatch: {name}")); }
    }
    for source in [&request.release.path, &request.executable.path] { disjoint_copy_destination(source, destination)?; }
    std::fs::create_dir(destination).map_err(|e| e.to_string())?;
    let input_dir = destination.join("inputs"); std::fs::create_dir(&input_dir).map_err(|e| e.to_string())?;
    release.write_to(&input_dir.join("release")).map_err(|e| e.to_string())?;
    copy_input(&request.executable.path, &input_dir.join("executable"))?;
    if digest(&input_dir.join("executable"))? != request.executable.blake3 || digest(&input_dir.join("release"))? != request.release.blake3 {
        return Err("parity inputs changed during retention".into());
    }
    let commands = request.seeds.iter().map(|seed| Command {
        id: format!("seed-{seed}"), program: "executable".into(),
        args: vec!["run".into(), "--release".into(), "{release}".into(), "--seed".into(), seed.to_string(), "--day-cap".into(), request.days.to_string(), "-o".into(), "{output}/world".into()],
        env: BTreeMap::new(), timeout_ms: request.timeout_ms, report: "exit".into(),
        observations: vec![Observation { path: "world/meta.json".into(), pointer: Some("/final_hash".into()) }],
        expected_cases: 0,
        report_kind: ReportKind::SubjectExercise, case_contracts: Default::default(), expected_ids: vec![],
    }).collect();
    let run = Request { schema: SCHEMA.into(), release: request.release.clone(), inputs: BTreeMap::from([("executable".into(), request.executable.clone())]), bindings: BTreeMap::new(), requirements: vec![], commands, assumptions: vec![], known_failures: vec![] };
    let actual = reproduce::run_commands(&run, destination, reaping)?;
    let mut cases = Vec::new();
    for (seed, record) in request.seeds.iter().zip(actual) {
        let mut world = a2_sim::World::new_shared(release.packs().content().clone(), release.packs().battle().clone(), *seed).told_in(release.packs().telling().clone());
        for day in 1..=request.days {
            world.run_until(a2_base::time::SimTime(day * 1440));
            world.validate_invariants().map_err(|e| format!("adapter parity invariant: {e}"))?;
            if world.ended.is_some() { break; }
        }
        world.finish_stalled();
        let adapter_hash = a2_sim::world::hex(&world.hash());
        let meta_path = destination.join("runs").join(format!("seed-{seed}")).join("world/meta.json");
        let actual_hash = load::<serde_json::Value>(&meta_path).ok().and_then(|m| m["final_hash"].as_str().map(str::to_owned));
        let status = if record.status != Status::Pass { record.status } else if actual_hash.as_deref() == Some(&adapter_hash) { Status::Pass } else { Status::Fail };
        cases.push(serde_json::json!({"id": format!("seed-{seed}"), "status": status, "steps_requested": minutes, "steps_agreed": if status == Status::Pass { minutes } else { 0 }, "actual_hash": actual_hash, "adapter_hash": adapter_hash, "exit": record.exit, "reason": record.reason}));
    }
    let statuses = cases.iter().map(|c| serde_json::from_value(c["status"].clone()).expect("serialized status"));
    Ok(serde_json::json!({"schema": "a2-nominated-build-parity/1", "status": crate::status::aggregate(statuses), "release": request.release.blake3, "executable": request.executable.blake3, "adapter": evidence::digest_file(&std::env::current_exe().map_err(|e| e.to_string())?)?, "engine": a2_release::EngineDescriptor::current(), "days": request.days, "cases": cases}))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    fn create(request: &Request, destination: &Path) -> Result<Manifest, String> { crate::with_reaping(|guard| super::create(request, destination, guard)) }
    fn run_parity(request: &ParityRequest, destination: &Path) -> Result<serde_json::Value, String> { crate::with_reaping(|guard| super::run_parity(request, destination, guard)) }
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    pub(crate) struct Scratch(pub PathBuf);
    impl Scratch {
        pub(crate) fn new() -> Self {
            let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.work/tmp");
            std::fs::create_dir_all(&parent).unwrap();
            let path = parent.join(format!("dossier-test-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            std::fs::create_dir(&path).unwrap(); Self(path)
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) { std::fs::remove_dir_all(&self.0).expect("remove only this test's owned scratch directory"); }
    }
    fn valid_nomination() -> Request {
        let mut bindings: BTreeMap<_, _> = policy::BINDINGS.iter().map(|k| (k.to_string(), "0".repeat(64))).collect();
        bindings.insert("lean-runtime".into(), "0".repeat(64)); bindings.insert("proof-registry".into(), "0".repeat(64));
        bindings.insert("executable".into(), "1".repeat(64)); bindings.insert("adapter".into(), "2".repeat(64));
        let inputs = bindings.iter().filter(|(k,_)| ["lean-runtime", "proof-registry", "executable", "adapter", "checker", "spec-source", "semantic-closure", "contracts", "profile", "lean-toolchain", "lean-dependencies", "axiom-policy", "extraction", "independent-reader", "corpus", "generators", "workload", "rust-toolchain", "case-map"].contains(&k.as_str()))
            .map(|(k,v)| (k.clone(), Input { retention: RetentionKind::Ordinary, path: k.into(), blake3: v.clone() })).collect();
        let command = |id: &str, program: &str, args: Vec<String>, report: &str, expected_cases| Command { id: id.into(), program: program.into(), args, env: BTreeMap::new(), timeout_ms: 100, report: report.into(), expected_cases, report_kind: match id { "actual-engine" => ReportKind::SubjectExercise, "proof-recheck" => ReportKind::AuditedProof, _ => ReportKind::BuildParity }, case_contracts: if id == "nominated-build-parity" { ["seed-1", "seed-2", "seed-3"].into_iter().map(|seed| (seed.into(), vec!["CMP-06".into()])).collect() } else { BTreeMap::from([("execution".into(), vec![if id == "actual-engine" { "REL-09".into() } else { "FND-01".into() }])]) }, expected_ids: if id == "nominated-build-parity" { vec!["seed-1".into(),"seed-2".into(),"seed-3".into()] } else { vec![] }, observations: if id == "actual-engine" { vec![Observation { path: "world/meta.json".into(), pointer: Some("/final_hash".into()) }] } else { vec![] } };
        Request { schema: SCHEMA.into(), release: Input { retention: RetentionKind::Ordinary, path: "release".into(), blake3: "0".repeat(64) }, inputs, bindings,
            requirements: vec![policy::Requirement { contract: "REL-09".into(), class: "checker-run".into(), command: "actual-engine".into(), case_ids: vec!["execution".into()] }, policy::Requirement { contract: "CMP-06".into(), class: "conformance".into(), command: "nominated-build-parity".into(), case_ids: vec!["seed-1".into(), "seed-2".into(), "seed-3".into()] }, policy::Requirement { contract: "FND-01".into(), class: "model-proof".into(), command: "proof-recheck".into(), case_ids: vec!["execution".into()] }],
            commands: vec![command("actual-engine", "executable", vec!["run".into(), "--release".into(), "{release}".into()], "exit", 0), command("proof-recheck", "checker", vec!["--fresh".into(), "Aincrad".into()], "exit", 0), command("nominated-build-parity", "adapter", vec!["build-parity".into(), "--engine".into(), "{input:executable}".into(), "--release".into(), "{release}".into()], "report.json", 3)], assumptions: vec![], known_failures: vec![] }
    }
    #[test]
    fn proof_admission_rejects_kernel_only_nomination() {
        let mut request = valid_nomination(); request.inputs.remove("lean-runtime"); request.inputs.remove("proof-registry");
        assert!(validate_request(&request).is_err(), "kernel-only success cannot establish the axiom and statement gates");
    }
    #[test]
    fn proof_admission_rejects_custom_process_and_policy_inputs() {
        let request = valid_nomination(); validate_request(&request).unwrap();
        for change in ["args", "env", "observations", "program", "retention", "schema", "binding"] {
            let mut changed = request.clone(); let proof = &mut changed.commands[1];
            match change {
                "args" => proof.args.insert(0, "--print".into()),
                "env" => { proof.env.insert("LEAN_PATH".into(), "{input:corpus}".into()); },
                "observations" => proof.observations.push(Observation { path: "success.json".into(), pointer: None }),
                "program" => proof.program = "adapter".into(),
                "retention" => changed.inputs.get_mut("spec-source").unwrap().retention = RetentionKind::SourceSnapshot,
                "schema" => changed.schema = "a2-verification-dossier/4".into(),
                _ => { changed.bindings.insert("proof-registry".into(), "a".repeat(64)); },
            }
            assert!(validate_request(&changed).is_err(), "accepted customized proof {change}");
        }
    }
    #[test]
    fn proof_admission_registry_must_cover_claimed_formal_statements() {
        let scratch = Scratch::new(); let inputs = scratch.0.join("inputs"); std::fs::create_dir_all(inputs.join("contracts")).unwrap();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::fs::copy(root.join("verification/contracts/found.json"), inputs.join("contracts/found.json")).unwrap();
        std::fs::write(inputs.join("proof-registry"), format!("Aincrad unrelated {}\n", "0".repeat(64))).unwrap();
        let request = valid_nomination();
        assert!(validate_obligations(&request, &inputs).unwrap_err().contains("proof registry omits claimed formal statements"));
        std::fs::copy(root.join("verification/contracts/registry"), inputs.join("proof-registry")).unwrap();
        assert!(validate_obligations(&request, &inputs).unwrap_err().contains("profile contract census mismatch"), "the complete reviewed registry passes proof membership before the deliberately incomplete profile census");
    }
    pub(crate) fn mutation_fixture() -> (Scratch, Request) {
        let scratch = Scratch::new(); let inputs = scratch.0.join("inputs");
        let root = inputs.join("mutation-root"); std::fs::create_dir_all(&root).unwrap();
        for (path, bytes) in [
            ("Cargo.toml", "[workspace]\nmembers = [\"crates/base\"]\n[workspace.dependencies]\na2-base = { path = \"crates/base\" }\n"),
            ("Cargo.lock", "version = 4\n"), ("rust-toolchain.toml", "[toolchain]\nchannel = \"stable\"\n"),
            (".cargo/config.toml", "[build]\n"), ("docs/NUMERIC-ENVELOPE.md", "fixture envelope\n"),
            ("tools/engine_identity.rs", "const CAUSAL_CRATES: &[&str] = &[\"base\"];\n"),
            ("content/pack.kdl", "fixture pack\n"), ("crates/base/Cargo.toml", "[package]\nname = \"a2-base\"\nversion = \"0.0.0\"\n"),
            ("crates/base/src/lib.rs", "pub fn fixture() {}\n"),
            ("verification/adapter/Cargo.toml", "[package]\nname = \"adapter\"\nversion = \"0.0.0\"\n[dependencies]\na2-base = { path = \"../../crates/base\" }\n"),
            ("verification/adapter/Cargo.lock", "version = 4\n"), ("verification/adapter/src/main.rs", "fn main() {}\n"),
            ("verification/corpus/mutations/harness-mutation/expect", "class harness\npaths verification/adapter/src\nselftest comparison-boundary\n"),
            ("verification/corpus/mutations/harness-mutation/mutation.patch", "fixture patch\n"),
        ] {
            let path = root.join(path); std::fs::create_dir_all(path.parent().unwrap()).unwrap(); std::fs::write(path, bytes).unwrap();
        }
        let mut request = valid_nomination();
        let mut command = request.commands[2].clone(); command.id = "mutation-run".into(); command.report_kind = ReportKind::MutationDetection;
        command.args = vec!["mutation-check".into(), "--mutation".into(), "harness-mutation".into(), "--root".into(), "{output}/mutation-root".into(), "--report".into(), "{output}/certificate.json".into()];
        command.env.insert("A2_EVIDENCE".into(), "{output}/mutation-root/.work/evidence".into());
        command.report = "certificate.json".into(); command.expected_cases = 1; command.expected_ids = vec!["harness-mutation".into()];
        command.case_contracts = BTreeMap::from([("harness-mutation".into(), vec!["CMP-06".into()])]); request.commands.push(command);
        let plan = MutationPlan { schema: "a2-verification-mutation-plan/2".into(), commands: BTreeMap::from([("mutation-run".into(), MutationCommandPlan { oracle: None, cases: None, records: BTreeMap::from([("harness-mutation".into(), MutationSelection { baseline: None, workload: None })]) })]) };
        write(&inputs.join("mutation-plan"), &plan).unwrap(); std::fs::write(inputs.join("adapter"), "fixture launcher bytes").unwrap();
        for (name, kind) in [("mutation-root", RetentionKind::SourceSnapshot), ("mutation-plan", RetentionKind::Ordinary), ("adapter", RetentionKind::Ordinary)] {
            let path = inputs.join(name); let mut input = Input { path: path.clone(), blake3: String::new(), retention: kind };
            input.blake3 = input_digest(&input, &path).unwrap(); request.bindings.insert(name.into(), input.blake3.clone()); request.inputs.insert(name.into(), input);
        }
        (scratch, request)
    }
    #[test]
    fn dossier_mutation_workload_uses_retained_context_and_exact_release_pin() {
        let (scratch, mut request, shipped) = mutation_workload_fixture();
        let command = request.commands.last().unwrap();
        assert_eq!(mutation_workload_path(&request, &scratch.0, command).unwrap(), Some(shipped.clone()));
        assert!(mutation_expected_records(&request, &scratch.0, command).unwrap_err().contains("valid only for release-corpus"));
        std::fs::write(shipped.join("extra-file"), "not the nominated release").unwrap();
        let wrapper = scratch.0.join("inputs/release-workload");
        request.inputs.get_mut("release-workload").unwrap().blake3 = digest(&wrapper).unwrap();
        request.bindings.insert("release-workload".into(), request.inputs["release-workload"].blake3.clone());
        let error = mutation_workload_path(&request, &scratch.0, request.commands.last().unwrap()).unwrap_err();
        assert!(error.contains("mutation workload release differs: expected"));
    }

    pub(crate) fn mutation_workload_fixture() -> (Scratch, Request, PathBuf) {
        let (scratch, mut request) = mutation_fixture();
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content").canonicalize().unwrap();
        let release = a2_cardinal::release::compile_release(a2_cardinal::release::BuildOptions { world: source.clone(), battle: source.clone(), narration: source, overlays: vec![], players: Some(6), floors: Some(1), calibration: None }, &a2_release::EngineDescriptor::current()).unwrap();
        let wrapper = scratch.0.join("inputs/release-workload"); let shipped = wrapper.join("release/shipped");
        std::fs::create_dir_all(shipped.parent().unwrap()).unwrap(); release.write_to(&shipped).unwrap();
        request.release.blake3 = digest(&shipped).unwrap();
        let input = Input { path: wrapper.clone(), blake3: digest(&wrapper).unwrap(), retention: RetentionKind::Ordinary };
        request.bindings.insert("release-workload".into(), input.blake3.clone()); request.inputs.insert("release-workload".into(), input);
        let plan_path = scratch.0.join("inputs/mutation-plan");
        let mut plan: MutationPlan = load(&plan_path).unwrap(); plan.commands.get_mut("mutation-run").unwrap().records.get_mut("harness-mutation").unwrap().workload = Some("release-workload".into());
        std::fs::remove_file(&plan_path).unwrap(); write(&plan_path, &plan).unwrap();
        request.inputs.get_mut("mutation-plan").unwrap().blake3 = digest(&plan_path).unwrap();
        request.bindings.insert("mutation-plan".into(), request.inputs["mutation-plan"].blake3.clone());
        (scratch, request, shipped)
    }
    #[test]
    fn dossier_mutation_plan_recomputes_physical_source_and_refuses_missing_baselines() {
        let (scratch, request) = mutation_fixture(); let command = request.commands.last().unwrap();
        let before = mutation_expected_records(&request, &scratch.0, command).unwrap();
        assert_eq!(before["harness-mutation"]["subject"]["kind"], "harness-self-test");
        assert!(before["harness-mutation"]["subject"].get("adapter_blake3").is_none());
        std::fs::write(scratch.0.join("inputs/mutation-root/crates/base/src/lib.rs"), "changed source\n").unwrap();
        let after = mutation_expected_records(&request, &scratch.0, command).unwrap();
        assert_ne!(before["harness-mutation"]["subject"]["engine_inputs_blake3"], after["harness-mutation"]["subject"]["engine_inputs_blake3"]);
        let report = serde_json::json!({"schema":"a2-mutation-certificates/1","records":[before["harness-mutation"].clone()]});
        let error = reproduce::mutation_detection_status(report["records"].as_array().unwrap(), command, &after).unwrap_err(); assert!(error.contains("engine_inputs_blake3"));
        std::fs::write(scratch.0.join("inputs/mutation-root/verification/corpus/mutations/harness-mutation/expect"), "class semantic\npaths crates/base\ndetector disagreement\ncases negative-floor\n").unwrap();
        assert!(mutation_expected_records(&request, &scratch.0, command).unwrap_err().contains("clean detector binary"));
    }
    #[test]
    fn dossier_mutation_plan_rejects_implicit_selections_and_argument_overrides() {
        let (scratch, request) = mutation_fixture(); let command = request.commands.last().unwrap();
        let plan: MutationPlan = load(&scratch.0.join("inputs/mutation-plan")).unwrap(); let entry = &plan.commands[&command.id];
        mutation_arguments(command, entry).unwrap();
        let mut duplicated = command.clone(); duplicated.args.extend(["--root".into(), "{input:mutation-root}".into()]);
        assert!(mutation_arguments(&duplicated, entry).unwrap_err().contains("duplicate"));
        let mut joined = command.clone(); joined.args.push("--root={input:mutation-root}".into());
        assert!(mutation_arguments(&joined, entry).is_err());
        let mut workload_entry: MutationCommandPlan = serde_json::from_value(serde_json::to_value(entry).unwrap()).unwrap(); workload_entry.records.get_mut("harness-mutation").unwrap().workload = Some("release-workload".into());
        mutation_arguments(command, &workload_entry).expect("release selection is staged, not passed through an ignored flag");
        let mut ignored_flag = command.clone(); ignored_flag.args.extend(["--release".into(), "{input:release-workload}".into()]);
        assert!(mutation_arguments(&ignored_flag, &workload_entry).is_err());
        for field in ["oracle", "cases"] {
            let mut missing = serde_json::to_value(&plan).unwrap(); missing["commands"][&command.id].as_object_mut().unwrap().remove(field);
            assert!(serde_json::from_value::<MutationPlan>(missing).is_err());
        }
        for field in ["baseline", "workload"] {
            let mut missing = serde_json::to_value(&plan).unwrap(); missing["commands"][&command.id]["records"]["harness-mutation"].as_object_mut().unwrap().remove(field);
            assert!(serde_json::from_value::<MutationPlan>(missing).is_err());
        }
        let mut old = plan; old.schema = "a2-verification-mutation-plan/1".into();
        let path = scratch.0.join("inputs/mutation-plan"); std::fs::remove_file(&path).unwrap(); write(&path, &old).unwrap();
        assert!(mutation_expected_records(&request, &scratch.0, command).unwrap_err().contains("unknown/incomplete mutation plan"));
    }
    #[test]
    fn dossier_cmp06_has_one_canonical_required_domain_placement() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let required = crate::registers::load_required(&root).unwrap();
        let route = required.obligations.iter().find(|o| o.prefix == "CMP").unwrap();
        let file = crate::registers::load_contracts(&root.join("verification/contracts").join(format!("{}.json", route.domain))).unwrap();
        assert_eq!(file.domain, route.domain);
        let expected: BTreeSet<_> = (1..=route.count).map(|id| format!("CMP-{id:02}")).collect();
        assert_eq!(file.entries.iter().map(|entry| entry.id.clone()).collect::<BTreeSet<_>>(), expected);
        let count = crate::registers::json_files(&root.join("verification/contracts")).unwrap().iter().map(|path| crate::registers::load_contracts(path).unwrap().entries.into_iter().filter(|entry| entry.id == "CMP-06").count()).sum::<usize>();
        assert_eq!(count, 1);
        let checks = crate::checks::contracts(&root).unwrap();
        assert_eq!(checks.iter().find(|check| check.name == "obligations/CMP").unwrap().status, crate::status::Status::Pass);
    }
    #[test]
    fn dossier_retained_input_copy_preflights_parent_before_mkdir() {
        let (scratch, request) = archive_copy_fixture(); let archive = scratch.0.join("original");
        assert!(create(&request, &archive).is_err());
        let before = retained_inputs_digest(&request, &archive).unwrap(); let destination = archive.join("inputs/zz-copy");
        assert!(copy_retained_inputs(&request, &archive.join("inputs"), &destination).is_err());
        assert!(!destination.exists()); assert_eq!(retained_inputs_digest(&request, &archive).unwrap(), before);
        let sibling = scratch.0.join("sibling-inputs"); copy_retained_inputs(&request, &archive.join("inputs"), &sibling).unwrap();
        assert_eq!(source_snapshot_digest(&sibling.join("aa-source")).unwrap(), request.inputs["aa-source"].blake3);
        assert_eq!(retained_inputs_digest(&request, &archive).unwrap(), before);
    }
    #[test]
    fn dossier_copied_inputs_reject_verified_source_byte_drift() {
        for changed in ["lean-runtime", "release", "aa-source"] {
            let (scratch, mut request) = archive_copy_fixture();
            let runtime = &mut request.inputs.get_mut("lean-runtime").unwrap(); std::fs::remove_file(&runtime.path).unwrap();
            std::fs::create_dir_all(runtime.path.join("bin")).unwrap();
            std::fs::write(runtime.path.join("bin/checker"), "unchanged checker").unwrap(); std::fs::write(runtime.path.join("bin/lake"), "reviewed compiler").unwrap();
            runtime.blake3 = digest(&runtime.path).unwrap(); request.bindings.insert("lean-runtime".into(), runtime.blake3.clone());
            let from = scratch.0.join("retained"); std::fs::create_dir(&from).unwrap();
            retain_input(&request.release, &request.release.path, &from.join("release")).unwrap();
            for (name, input) in &request.inputs { retain_input(input, &input.path, &from.join(name)).unwrap(); }
            let control = scratch.0.join("unchanged"); copy_retained_inputs(&request, &from, &control).unwrap();
            assert_eq!(digest(&control.join("release")).unwrap(), request.release.blake3);
            for (name, input) in &request.inputs { assert_eq!(input_digest(input, &control.join(name)).unwrap(), input.blake3); }
            assert!(std::fs::symlink_metadata(control.join("aa-source/crates/worldlab/src/report/templates/battle")).unwrap().file_type().is_symlink());
            let path = match changed {
                "lean-runtime" => from.join("lean-runtime/bin/lake"),
                "release" => from.join("release/release.json"),
                _ => from.join("aa-source/crates/battle-text/src/templates/body.txt"),
            };
            std::fs::write(path, "bytes changed after original verification").unwrap();
            let destination = scratch.0.join("copied");
            assert!(copy_retained_inputs(&request, &from, &destination).is_err(), "copied changed {changed} bytes became a new immutable baseline");
            assert!(!destination.exists(), "known source pin drift must fail before copying or starting any child");
        }
    }
    #[test]
    fn dossier_parity_preflights_release_before_first_write_or_execution() {
        let (scratch, nomination) = archive_copy_fixture();
        let mut request = ParityRequest { release: nomination.release.clone(), executable: nomination.release.clone(), seeds: vec![1, 2, 3], days: 1, timeout_ms: 100 };
        let destination = request.release.path.join("nested-parity");
        // A directory-valued executable input forces the old caller to stop at
        // contained copying, so this negative control never executes an engine.
        assert!(run_parity(&request, &destination).is_err()); assert!(!destination.exists());
        assert_eq!(digest(&request.release.path).unwrap(), request.release.blake3);
        request.executable.blake3 = "0".repeat(64); let sibling = scratch.0.join("sibling-parity");
        assert!(run_parity(&request, &sibling).unwrap_err().contains("parity input mismatch: executable"));
        assert!(!sibling.exists()); assert_eq!(digest(&request.release.path).unwrap(), request.release.blake3);
    }
    #[test]
    fn dossier_create_refuses_contained_archive_before_first_write() {
        use std::os::unix::fs::symlink;
        let (scratch, request) = archive_copy_fixture(); let source = &request.inputs["aa-source"].path;
        let before = source_snapshot_digest(source).unwrap(); let alias = scratch.0.join("source-alias"); symlink(source, &alias).unwrap();
        let relative = source.strip_prefix(std::env::current_dir().unwrap()).unwrap().join("relative-archive");
        for destination in [source.join("zz-archive"), alias.join("alias-archive"), source.join("../source/dot-archive"), relative, request.inputs["contracts"].path.join("nested-archive"), request.release.path.join("nested-archive")] {
            assert!(create(&request, &destination).is_err());
            assert!(!destination.exists(), "create must preflight every input before creating the archive");
            assert_eq!(source_snapshot_digest(source).unwrap(), before);
            assert_eq!(digest(&request.release.path).unwrap(), request.release.blake3);
        }
        let sibling = scratch.0.join("sibling-archive");
        assert!(create(&request, &sibling).err().unwrap().contains("profile contract census mismatch"));
        assert_eq!(source_snapshot_digest(source).unwrap(), before);
        assert_eq!(digest(&sibling.join("inputs/release")).unwrap(), request.release.blake3);
    }

    pub(crate) fn archive_copy_fixture() -> (Scratch, Request) {
        let (scratch, _, shipped) = mutation_workload_fixture(); let mut request = valid_nomination();
        let pins = scratch.0.join("pins"); std::fs::create_dir(&pins).unwrap();
        for (name, input) in &mut request.inputs {
            input.path = pins.join(name);
            if name == "contracts" { std::fs::create_dir(&input.path).unwrap(); } else { std::fs::write(&input.path, name).unwrap(); }
            input.blake3 = digest(&input.path).unwrap(); request.bindings.insert(name.clone(), input.blake3.clone());
        }
        let source = scratch.0.join("source"); let templates = source.join("crates/battle-text/src/templates"); let alias = source.join("crates/worldlab/src/report/templates/battle");
        std::fs::create_dir_all(&templates).unwrap(); std::fs::create_dir_all(alias.parent().unwrap()).unwrap();
        std::fs::write(templates.join("body.txt"), "original template bytes").unwrap(); std::os::unix::fs::symlink("../../../../battle-text/src/templates", &alias).unwrap();
        let source_pin = source_snapshot_digest(&source).unwrap();
        request.inputs.insert("aa-source".into(), Input { path: source, blake3: source_pin.clone(), retention: RetentionKind::SourceSnapshot }); request.bindings.insert("aa-source".into(), source_pin);
        request.release.path = shipped; request.release.blake3 = digest(&request.release.path).unwrap(); let release = a2_release::inspect(&request.release.path).unwrap();
        for (key, value) in [("release", request.release.blake3.clone()), ("release-id", release.id().hex()), ("release-manifest", release.manifest_digest().hex()), ("engine", release.manifest().core.engine_requirement.semantics_source_id.hex()), ("calibration", evidence::digest_bytes(release.payload_bytes(a2_release::PayloadRole::EffectiveCalibration)))] { request.bindings.insert(key.into(), value); }
        validate_request(&request).unwrap(); (scratch, request)
    }
    #[test]
    fn dossier_ordinary_copy_refuses_nested_destination_before_writing() {
        use std::os::unix::fs::symlink;
        let scratch = Scratch::new(); let source = scratch.0.join("source"); std::fs::create_dir(&source).unwrap();
        std::fs::write(source.join("payload"), "original immutable bytes").unwrap();
        let before = digest(&source).unwrap(); let alias = scratch.0.join("source-alias"); symlink(&source, &alias).unwrap();
        let relative = source.strip_prefix(std::env::current_dir().unwrap()).unwrap().join("relative-copy");
        for nested in [source.join("d".repeat(128)), alias.join("alias-copy"), source.join("../source/dot-copy"), relative] {
            assert!(copy_input(&source, &nested).is_err());
            assert!(!nested.exists(), "negative copy must not write inside its source");
            assert_eq!(digest(&source).unwrap(), before);
        }
        assert!(copy_input(&source, &source).is_err()); assert_eq!(digest(&source).unwrap(), before);
        let existing = scratch.0.join("existing"); std::fs::write(&existing, "do not overwrite").unwrap();
        assert!(copy_input(&source.join("payload"), &existing).is_err()); assert_eq!(std::fs::read_to_string(existing).unwrap(), "do not overwrite");
        let sibling = scratch.0.join("sibling"); copy_input(&source, &sibling).unwrap(); assert_eq!(digest(&sibling).unwrap(), before);
    }
    #[test]
    fn dossier_source_snapshot_copy_refuses_nested_destination_before_writing() {
        use std::os::unix::fs::symlink;
        let scratch = Scratch::new(); let source = scratch.0.join("source");
        let templates = source.join("crates/battle-text/src/templates"); let alias = source.join("crates/worldlab/src/report/templates/battle");
        std::fs::create_dir_all(&templates).unwrap(); std::fs::create_dir_all(alias.parent().unwrap()).unwrap();
        std::fs::write(templates.join("body.txt"), "original template bytes").unwrap(); symlink("../../../../battle-text/src/templates", &alias).unwrap();
        let before = source_snapshot_digest(&source).unwrap(); let source_alias = scratch.0.join("source-alias"); symlink(&source, &source_alias).unwrap();
        let relative = source.strip_prefix(std::env::current_dir().unwrap()).unwrap().join("relative-copy");
        for nested in [source.join("zz-copy"), source_alias.join("alias-copy"), source.join("../source/dot-copy"), relative] {
            assert!(copy_source_snapshot(&source, &nested).is_err());
            assert!(!nested.exists(), "negative snapshot copy must not write inside its source");
            assert_eq!(source_snapshot_digest(&source).unwrap(), before);
        }
        assert!(copy_source_snapshot(&source, &source).is_err()); assert_eq!(source_snapshot_digest(&source).unwrap(), before);
        let sibling = scratch.0.join("sibling"); copy_source_snapshot(&source, &sibling).unwrap(); assert_eq!(source_snapshot_digest(&sibling).unwrap(), before);
    }
    #[test]
    fn dossier_source_snapshot_preserves_only_approved_in_root_alias() {
        use std::os::unix::fs::symlink;
        let scratch = Scratch::new(); let root = scratch.0.join("source");
        let templates = root.join("crates/battle-text/src/templates"); let alias = root.join("crates/worldlab/src/report/templates/battle");
        std::fs::create_dir_all(&templates).unwrap(); std::fs::create_dir_all(alias.parent().unwrap()).unwrap();
        std::fs::write(templates.join("body.txt"), "retained template").unwrap();
        symlink("../../../../battle-text/src/templates", &alias).unwrap();
        assert!(digest(&root).is_err(), "ordinary inputs must remain link rejecting");
        let pin = source_snapshot_digest(&root).unwrap(); let copy = scratch.0.join("copy");
        copy_source_snapshot(&root, &copy).unwrap();
        assert_eq!(source_snapshot_digest(&copy).unwrap(), pin);
        assert_eq!(std::fs::read_link(copy.join("crates/worldlab/src/report/templates/battle")).unwrap().as_os_str(), std::ffi::OsStr::new("../../../../battle-text/src/templates"));
        let copied_target = copy.join("crates/battle-text/src/templates"); let outside = scratch.0.join("outside-templates");
        std::fs::rename(&copied_target, &outside).unwrap(); symlink(&outside, &copied_target).unwrap();
        assert!(source_snapshot_digest(&copy).is_err(), "destination cannot resolve through an outside target ancestor");
        std::fs::remove_file(&alias).unwrap(); symlink("../../../../battle-text//src/templates", &alias).unwrap();
        assert!(source_snapshot_digest(&root).is_err(), "literal target cannot be normalized");
        std::fs::remove_file(&alias).unwrap(); symlink("/outside/templates", &alias).unwrap();
        assert!(source_snapshot_digest(&root).is_err());
        std::fs::remove_file(&alias).unwrap(); symlink("../../../../battle-text/src/templates", &alias).unwrap();
        symlink("body.txt", templates.join("nested-link")).unwrap();
        assert!(source_snapshot_digest(&root).is_err(), "target subtree must contain no links");
        std::fs::remove_file(templates.join("nested-link")).unwrap();
        symlink("body.txt", root.join("another-link")).unwrap();
        assert!(source_snapshot_digest(&root).is_err(), "no other logical link path is allowed");
    }
    #[test]
    fn dossier_source_snapshot_kind_binds_census_and_reproduction() {
        use std::os::unix::fs::symlink;
        let scratch = Scratch::new(); let source = scratch.0.join("source");
        let target = source.join("crates/battle-text/src/templates"); let alias = source.join("crates/worldlab/src/report/templates/battle");
        std::fs::create_dir_all(&target).unwrap(); std::fs::create_dir_all(alias.parent().unwrap()).unwrap();
        std::fs::write(target.join("body.txt"), "exact bytes").unwrap(); symlink("../../../../battle-text/src/templates", &alias).unwrap();
        let input = Input { path: source.clone(), blake3: source_snapshot_digest(&source).unwrap(), retention: RetentionKind::SourceSnapshot };
        let mut legacy = serde_json::to_value(&input).unwrap(); legacy.as_object_mut().unwrap().remove("retention");
        assert!(serde_json::from_value::<Input>(legacy).is_err());
        let mut request = valid_nomination(); request.inputs.insert("source".into(), input.clone());
        let first = scratch.0.join("first"); std::fs::create_dir(&first).unwrap(); std::fs::create_dir(first.join("inputs")).unwrap();
        retain_input(&input, &source, &first.join("inputs/source")).unwrap();
        // These ordinary byte fixtures exercise retention only, not release
        // validity, a nominated executable or any profile qualification.
        for (name, input) in request.inputs.iter_mut().filter(|(name, _)| name.as_str() != "source") {
            let path = first.join("inputs").join(name);
            std::fs::write(&path, format!("ordinary retention fixture: {name}")).unwrap();
            input.path = path; input.blake3 = digest(&input.path).unwrap();
            request.bindings.insert(name.clone(), input.blake3.clone());
        }
        let release = first.join("inputs/release"); std::fs::write(&release, "ordinary retention release fixture").unwrap();
        request.release.path = release; request.release.blake3 = digest(&request.release.path).unwrap();
        request.bindings.insert("release".into(), request.release.blake3.clone());
        let mut files = BTreeMap::new(); census(&first, &first, &mut files, &request).unwrap();
        assert!(files.contains_key("inputs/source/crates/worldlab/src/report/templates/battle"));
        let mut ordinary = request.clone(); ordinary.inputs.get_mut("source").unwrap().retention = RetentionKind::Ordinary;
        assert!(census(&first, &first, &mut BTreeMap::new(), &ordinary).is_err());
        let second = scratch.0.join("second"); std::fs::create_dir(&second).unwrap();
        copy_retained_inputs(&request, &first.join("inputs"), &second.join("inputs")).unwrap();
        let before = retained_inputs_digest(&request, &first).unwrap(); assert_eq!(retained_inputs_digest(&request, &second).unwrap(), before);
        std::fs::write(second.join("inputs/source/crates/battle-text/src/templates/body.txt"), "changed").unwrap();
        assert_ne!(retained_inputs_digest(&request, &second).unwrap(), before);
        let third = scratch.0.join("third"); std::fs::create_dir(&third).unwrap();
        let copied = third.join("inputs");
        let error = copy_retained_inputs(&request, &second.join("inputs"), &copied).unwrap_err();
        assert!(error.contains("retained input differs from nomination before copy: source"));
        assert!(!copied.exists(), "copied source drift must be rejected before destination writes");
    }
    #[test]
    fn dossier_independent_profile_map_rejects_unknown_changed_or_missing_cases() {
        let root = Scratch::new(); let request = valid_nomination();
        let known = ["REL-09", "FND-01", "CMP-06"].into_iter().map(String::from).collect();
        let mut map = CaseMap { schema: "a2-verification-case-map/1".into(), profile: "reference-v1".into(), commands: request.commands.iter().map(|command| (command.id.clone(), CaseMapEntry { report_kind: command.report_kind, cases: command.case_contracts.clone() })).collect() };
        let path = root.0.join("case-map"); write(&path, &map).unwrap();
        validate_case_map(&request, &root.0, &known).unwrap();
        std::fs::remove_file(&path).unwrap();
        map.commands.get_mut("proof-recheck").unwrap().cases.insert("execution".into(), vec!["UNKNOWN-01".into()]);
        write(&path, &map).unwrap();
        assert!(validate_case_map(&request, &root.0, &known).is_err());
        let mut changed = request.clone(); changed.commands[1].case_contracts = map.commands["proof-recheck"].cases.clone();
        assert!(validate_case_map(&changed, &root.0, &known).unwrap_err().contains("unknown contract"));
        std::fs::remove_file(&path).unwrap(); map.commands.remove("actual-engine"); write(&path, &map).unwrap();
        assert!(validate_case_map(&request, &root.0, &known).is_err());
    }
    #[test]
    fn dossier_nomination_cannot_relabel_case_contracts_or_omit_mappings() {
        let mut request = valid_nomination();
        let mut command = request.commands[2].clone();
        command.id = "info-proof".into(); command.args = vec!["info".into()]; command.report_kind = ReportKind::Information;
        command.expected_cases = 1; command.expected_ids = vec!["view-equivalence".into()];
        command.case_contracts = BTreeMap::from([("view-equivalence".into(), vec!["INF-02".into()])]);
        request.commands.push(command);
        request.requirements.push(policy::Requirement { contract: "INF-02".into(), class: "conformance".into(), command: "info-proof".into(), case_ids: vec!["view-equivalence".into()] });
        validate_request(&request).unwrap();
        let mut wrong = request.clone(); wrong.requirements.last_mut().unwrap().contract = "WLD-03".into();
        assert!(validate_request(&wrong).unwrap_err().contains("case-to-contract"));
        let mut wrong = request.clone(); wrong.commands.last_mut().unwrap().case_contracts.clear();
        assert!(validate_request(&wrong).is_err());
        let mut wrong = request.clone(); wrong.schema = "a2-verification-dossier/2".into();
        assert!(validate_request(&wrong).is_err());
        let mut legacy = serde_json::to_value(&request).unwrap(); legacy["requirements"][0].as_object_mut().unwrap().remove("case_ids");
        assert!(serde_json::from_value::<Request>(legacy).is_err());
    }
    #[test]
    fn dossier_raw_exit_cannot_certify_implementation_evidence() {
        let request = valid_nomination(); validate_request(&request).unwrap();
        for command in ["actual-engine", "proof-recheck"] {
            for class in ["conformance", "bounded-exhaustive", "mutation-detection", "recovery-drill"] {
                let mut wrong = request.clone(); wrong.requirements.push(policy::Requirement { contract: "CMP-06".into(), class: class.into(), command: command.into(), case_ids: vec!["execution".into()] });
                assert!(validate_request(&wrong).is_err(), "{command} certified {class}");
            }
        }
    }
    #[test]
    fn dossier_obligations_reject_a_nonempty_but_omitted_domain_set() {
        let root = Scratch::new(); std::fs::create_dir(root.0.join("contracts")).unwrap();
        std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("../contracts/composition.json"), root.0.join("contracts/composition.json")).unwrap();
        let mut request = valid_nomination(); request.requirements = vec![policy::Requirement { contract: "CMP-06".into(), class: "conformance".into(), command: "nominated-build-parity".into(), case_ids: vec!["execution".into()] }, policy::Requirement { contract: "CMP-06".into(), class: "mutation-detection".into(), command: "nominated-build-parity".into(), case_ids: vec!["execution".into()] }];
        assert!(validate_obligations(&request, &root.0).is_err(), "all other required domains disappeared");
    }
    fn drill_fixture() -> Vec<serde_json::Value> {
        let mut records = vec![serde_json::json!({"actual_server_digest":"0".repeat(64),"driver_digest":"1".repeat(64),"evidence":"recovery-drill","release":"/retained/release"})];
        for id in DRILL_CASES {
            let host = match *id { "A44" => "actual-server + separately nominated library reader", "A06-applied-wait-retry" => "actual-server mutations + separately nominated subjective reader and checkpoint extraction", "A43-altered-executable" => "actual copied server executable", _ => "actual-server" };
            let mut case = serde_json::json!({"case":id,"status":"pass","host":host});
            match *id {
                "A43-wrong-build" => case["scope"] = crate::drill_scope::WRONG_BUILD_SCOPE.into(),
                "A43-altered-executable" => { case["altered_digest"] = "2".repeat(64).into(); case["scope"] = "same code, harmless trailing byte; different executable digest, not different semantics".into(); },
                "A06-applied-wait-retry" => { case["normalized_applications"] = 1.into(); case["application_order"] = "2".into(); case["scope"] = "Wait application; currency transfer not claimed".into(); case["suffix_controls"] = "independent controls".into(); },
                "A41-killed-before-commit" | "A41-lost-commit-ack" => case["fault"] = "named native fault".into(),
                "A41-after-commit" => case["boundary"] = "after successful acknowledgement; lost acknowledgement is separate".into(),
                "A44" => { case["cursor"] = "principal-scoped; generation checked when reading observation".into(); case["historical_receipts_after_revoke"] = "permitted".into(); },
                "A41-after-publish-before-ack" => { case["fault"] = "blocked ack".into(); case["event"] = "realm:1:0".into(); },
                _ => {},
            }
            records.push(case);
        }
        records
    }
    #[test]
    fn dossier_server_wrong_build_accepts_current_scope_and_refuses_stale_scope() {
        let mut records = drill_fixture();
        let wrong = records.iter_mut().find(|record| record["case"] == "A43-wrong-build").unwrap();
        wrong["scope"] = "durable identity mismatch; altered actual executable checked separately below".into();
        let bytes = serde_json::to_vec(&records).unwrap();
        assert!(drill_records(&bytes, DrillRecordsFormat::JsonArray).is_ok(), "the actual driver's durable-identity diagnostic accompanies its separate altered-executable check");
        let lines = records.iter().map(|record| serde_json::to_string(record).unwrap()).collect::<Vec<_>>().join("\n");
        assert!(drill_records(lines.as_bytes(), DrillRecordsFormat::JsonLines).is_ok());
        let mut missing_alternate = records.clone(); missing_alternate.retain(|record| record["case"] != "A43-altered-executable");
        assert!(drill_records(&serde_json::to_vec(&missing_alternate).unwrap(), DrillRecordsFormat::JsonArray).is_err());
        let mut relabelled = records.clone();
        relabelled.iter_mut().find(|record| record["case"] == "A43-altered-executable").unwrap()["scope"] = "different engine semantics".into();
        let error = drill_records(&serde_json::to_vec(&relabelled).unwrap(), DrillRecordsFormat::JsonArray).err().unwrap();
        assert_eq!(error, "alternate executable identity scope missing");
        let wrong = records.iter_mut().find(|record| record["case"] == "A43-wrong-build").unwrap();
        wrong["scope"] = "durable identity mismatch; alternate executable invocation still owed".into();
        let error = drill_records(&serde_json::to_vec(&records).unwrap(), DrillRecordsFormat::JsonArray).err().unwrap();
        assert_eq!(error, "wrong-build diagnostic scope missing");
        assert!(drill_diagnostics().iter().any(|diagnostic| diagnostic.id == "alternate-implementation-semantics" && diagnostic.status == crate::status::Status::NotRun));
    }
    #[test]
    fn dossier_server_records_reject_docker_lines_duplicates_and_wrong_subject() {
        let records = drill_fixture(); let bytes = serde_json::to_vec(&records).unwrap();
        let (header, cases) = drill_records(&bytes, DrillRecordsFormat::JsonArray).unwrap(); assert_eq!(cases.len(), 13);
        drill_subject(&header, &"0".repeat(64), &"1".repeat(64), "/retained/release").unwrap();
        assert!(drill_subject(&header, &"3".repeat(64), &"1".repeat(64), "/retained/release").is_err());
        assert!(drill_subject(&header, &"0".repeat(64), &"3".repeat(64), "/retained/release").is_err());
        assert!(drill_subject(&header, &"0".repeat(64), &"1".repeat(64), "/other/release").is_err());
        let lines = records.iter().map(|v| serde_json::to_string(v).unwrap()).collect::<Vec<_>>().join("\n");
        assert!(drill_records(lines.as_bytes(), DrillRecordsFormat::JsonLines).is_ok());
        for line in ["Docker container started", "\"Docker container started\"", "[]", "null"] {
            assert!(drill_records(format!("{line}\n{lines}").as_bytes(), DrillRecordsFormat::JsonLines).is_err());
        }
        let mut duplicate = records.clone(); duplicate[2] = duplicate[1].clone();
        assert!(drill_records(&serde_json::to_vec(&duplicate).unwrap(), DrillRecordsFormat::JsonArray).is_err());
        let mut unknown = records.clone(); unknown[1]["unsigned_extra_claim"] = true.into();
        assert!(drill_records(&serde_json::to_vec(&unknown).unwrap(), DrillRecordsFormat::JsonArray).is_err());
    }
    #[test]
    fn dossier_server_reports_keep_imports_and_diagnostics_out_of_passing_claims() {
        let (_, all) = drill_records(&serde_json::to_vec(&drill_fixture()).unwrap(), DrillRecordsFormat::JsonArray).unwrap();
        let mut report = DrillReport { schema: "a2-server-drills/1".into(), fresh_execution: false, status: crate::status::Status::NotRun, server_blake3: "0".repeat(64), driver_blake3:"1".repeat(64), release_blake3:"2".repeat(64), release_id:"3".repeat(64), manifest_blake3:"4".repeat(64), raw_blake3:"5".repeat(64), cases: all, diagnostic_cases: drill_diagnostics() };
        let mut command = valid_nomination().commands.remove(2); command.report_kind = ReportKind::ServerDrills;
        command.expected_cases = 13; command.expected_ids = DRILL_CASES.iter().map(|id| id.to_string()).collect();
        assert_eq!(drill_report_status(&serde_json::to_value(&report).unwrap(), &command).unwrap(), (crate::status::Status::NotRun, false));
        report.fresh_execution = true; report.status = crate::status::Status::Pass;
        assert_eq!(drill_report_status(&serde_json::to_value(&report).unwrap(), &command).unwrap(), (crate::status::Status::Pass, true));
        report.diagnostic_cases[0].status = crate::status::Status::Pass;
        assert!(drill_report_status(&serde_json::to_value(&report).unwrap(), &command).is_err());
    }
    #[test]
    fn dossier_drill_reproduction_renames_only_fresh_realm_labels() {
        let root = Scratch::new(); let path = root.0.join("report.json");
        let (_, cases) = drill_records(&serde_json::to_vec(&drill_fixture()).unwrap(), DrillRecordsFormat::JsonArray).unwrap();
        let mut report = DrillReport { schema: "a2-server-drills/1".into(), fresh_execution: true, status: crate::status::Status::Pass, server_blake3: "0".repeat(64), driver_blake3:"1".repeat(64), release_blake3:"2".repeat(64), release_id:"3".repeat(64), manifest_blake3:"4".repeat(64), raw_blake3:"5".repeat(64), cases, diagnostic_cases: drill_diagnostics() };
        write(&path, &report).unwrap(); let before = drill_semantic_digest(&path).unwrap();
        report.raw_blake3 = "6".repeat(64); report.cases.iter_mut().find(|c| c.event.is_some()).unwrap().event = Some("other-fresh-realm:1:0".into());
        std::fs::write(&path, a2_release::canonical_json(&report).unwrap()).unwrap();
        assert_eq!(drill_semantic_digest(&path).unwrap(), before);
        report.cases.iter_mut().find(|c| c.event.is_some()).unwrap().event = Some("other-fresh-realm:2:0".into());
        std::fs::write(&path, a2_release::canonical_json(&report).unwrap()).unwrap();
        assert_ne!(drill_semantic_digest(&path).unwrap(), before);
    }
    #[test]
    fn dossier_reader_rejects_unknown_duplicate_and_unsafe_paths() {
        let root = Scratch::new();
        let p = root.0.join("input.json");
        std::fs::write(&p, br#"{"path":"x","blake3":"a","unexpected":true}"#).unwrap();
        assert!(load::<Input>(&p).is_err());
        std::fs::write(&p, br#"{"path":"x","blake3":"a","blake\u0033":"b"}"#).unwrap();
        assert!(load::<Input>(&p).is_err());
        for name in ["../escape", "/absolute", "a/../b", ""] { assert!(relative(name).is_err()); }
        assert!(relative("run/meta.json").is_ok());
        #[cfg(unix)] {
            std::os::unix::fs::symlink(&p, root.0.join("link")).unwrap();
            assert!(digest(&root.0).is_err());
            assert!(copy_input(&root.0.join("link"), &root.0.join("copied")).is_err());
        }
    }
    #[test]
    fn dossier_retained_bytes_change_identity_and_copy_preserves_it() {
        let root = Scratch::new(); let source = root.0.join("source");
        std::fs::create_dir(&source).unwrap(); std::fs::write(source.join("case"), b"original").unwrap();
        let original = digest(&source).unwrap();
        let retained = root.0.join("retained"); copy_input(&source, &retained).unwrap();
        assert_eq!(digest(&retained).unwrap(), original);
        std::fs::write(source.join("case"), b"changed").unwrap();
        assert_ne!(digest(&source).unwrap(), original);
        assert_eq!(digest(&retained).unwrap(), original);
        std::fs::rename(retained.join("case"), retained.join("renamed")).unwrap();
        assert_ne!(digest(&retained).unwrap(), original);
    }
    #[test]
    fn dossier_nomination_binds_claim_and_allows_source_relocation() {
        let request = Request { schema: SCHEMA.into(), release: Input { retention: RetentionKind::Ordinary, path: "/old".into(), blake3: "pinned".into() },
            inputs: BTreeMap::new(), bindings: BTreeMap::new(), requirements: vec![policy::Requirement { contract: "CMP-06".into(), class: "conformance".into(), command: "check".into(), case_ids: vec!["execution".into()] }],
            commands: vec![], assumptions: vec!["trusted parent".into()], known_failures: vec![] };
        let pin = request_digest(&request).unwrap();
        let mut moved = request.clone(); moved.release.path = "/new".into();
        assert_eq!(request_digest(&moved).unwrap(), pin);
        moved.requirements.clear(); assert_ne!(request_digest(&moved).unwrap(), pin);
        let mut wrong = request.clone(); wrong.release.blake3 = "other".into();
        assert_ne!(request_digest(&wrong).unwrap(), pin);
    }
}
