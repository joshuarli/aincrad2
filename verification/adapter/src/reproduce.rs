//! Independent replay from retained immutable inputs. Reports diagnose exact command,
//! exit and byte differences; a copied old success is never a reproduction.

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use crate::child_group::{ReapingGuard, ReservedChildGroup};
use crate::{dossier::{self, Manifest, Request, ReportKind}, evidence, policy, status::Status};

const PROOF_INPUTS: &[&str] = &["spec-source", "semantic-closure", "proof-registry", "axiom-policy", "lean-runtime", "lean-toolchain", "lean-dependencies", "checker", "contracts"];
const AUDIT_SOURCES: &[(&str, &[u8])] = &[
    ("Main.lean", include_bytes!("../../lean/Aincrad/Audit/Main.lean")),
    ("Fingerprint.lean", include_bytes!("../../lean/Aincrad/Audit/Fingerprint.lean")),
    ("Registry.lean", include_bytes!("../../lean/Aincrad/Audit/Registry.lean")),
    ("Sha256.lean", include_bytes!("../../lean/Aincrad/Audit/Sha256.lean")),
];
const LEAN_PROJECT_FILES: &[(&str, &[u8])] = &[
    ("lakefile.toml", include_bytes!("../../lean/lakefile.toml")),
    ("lake-manifest.json", include_bytes!("../../lean/lake-manifest.json")),
    ("lean-toolchain", include_bytes!("../../lean/lean-toolchain")),
];

/// Source files embedded by this module that a clean adapter build must have in its tree.
pub(crate) fn engine_build_inputs() -> Vec<String> {
    AUDIT_SOURCES
        .iter()
        .map(|(name, _)| format!("verification/lean/Aincrad/Audit/{name}"))
        .chain(LEAN_PROJECT_FILES.iter().map(|(name, _)| format!("verification/lean/{name}")))
        .collect()
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ProofStage { id: String, status: Status, exit: Option<i32>, stdout: String, stderr: String }

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ProofGate { schema: String, subject: String, sources: String, compiled_closure: String, audit: String, stages: Vec<ProofStage> }

fn proof_subject(request: &Request) -> Result<String, String> {
    let pins = PROOF_INPUTS.iter().map(|name| request.inputs.get(*name).map(|input| (*name, &input.blake3)).ok_or_else(|| format!("missing proof input: {name}"))).collect::<Result<std::collections::BTreeMap<_, _>, _>>()?;
    Ok(evidence::digest_bytes(&a2_release::canonical_json(&pins).map_err(|e| e.to_string())?))
}

// Only the fresh build directory may contain compiled objects. All other source
// nodes must remain byte-identical throughout the audit and kernel replay.
fn proof_sources(path: &Path) -> Result<String, String> {
    let mut pins = std::collections::BTreeMap::new();
    for entry in std::fs::read_dir(path).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().into_string().map_err(|_| "non-UTF-8 proof source name")?;
        if name != ".lake" { pins.insert(name, dossier::digest(&entry.path())?); }
    }
    Ok(evidence::digest_bytes(&a2_release::canonical_json(&pins).map_err(|e| e.to_string())?))
}

fn reject_proof_objects(path: &Path) -> Result<(), String> {
    let metadata = std::fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !metadata.is_file() && !metadata.is_dir() { return Err("proof sources require ordinary files and directories".into()); }
    if path.file_name().is_some_and(|name| name == ".lake" || name == "lakefile.lean") || path.extension().is_some_and(|extension| extension == "olean" || extension == "ilean") {
        return Err("proof sources cannot retain cached objects or override the fixed Lake project".into());
    }
    if metadata.is_dir() {
        for entry in std::fs::read_dir(path).map_err(|e| e.to_string())? { reject_proof_objects(&entry.map_err(|e| e.to_string())?.path())?; }
    }
    Ok(())
}

fn validate_proof_inputs(inputs: &Path) -> Result<(), String> {
    let source = inputs.join("spec-source"); reject_proof_objects(&source)?;
    for (name, bytes) in AUDIT_SOURCES {
        if std::fs::read(source.join("Aincrad/Audit").join(name)).map_err(|e| e.to_string())? != *bytes { return Err(format!("proof audit source differs from the fixed policy: {name}")); }
    }
    for (name, bytes) in LEAN_PROJECT_FILES {
        if std::fs::read(source.join(name)).map_err(|e| e.to_string())? != *bytes { return Err(format!("proof project configuration differs: {name}")); }
    }
    for (name, binding) in [("lean-toolchain", "lean-toolchain"), ("lake-manifest.json", "lean-dependencies")] {
        if dossier::digest(&source.join(name))? != dossier::digest(&inputs.join(binding))? { return Err(format!("proof source differs from retained {binding}")); }
    }
    let policy: serde_json::Value = dossier::load(&inputs.join("axiom-policy"))?;
    if policy != serde_json::json!({"schema":"a2-proof-axiom-policy/1","allowed_axioms":["propext","Classical.choice","Quot.sound"]}) { return Err("proof axiom policy must be the fixed allowlist".into()); }
    if crate::registers::registered_theorem_fingerprints(&inputs.join("proof-registry"))?.is_empty() { return Err("proof registry is empty".into()); }
    Ok(())
}

fn proof_project(inputs: &Path, output: &Path) -> Result<std::path::PathBuf, String> {
    validate_proof_inputs(inputs)?;
    let source = inputs.join("spec-source");
    let project = output.join("project"); dossier::copy_input(&source, &project)?;
    if dossier::digest(&project)? != dossier::digest(&source)? { return Err("proof source changed during staging".into()); }
    Ok(project)
}

fn proof_stage(id: &str, mut command: Command, output: &Path, deadline: Instant, reaping: &ReapingGuard<'_>) -> Result<ProofStage, String> {
    reaping.ensure_active()?;
    let stdout = output.join(format!("{id}.stdout")); let stderr = output.join(format!("{id}.stderr"));
    command.stdin(Stdio::null()).stdout(std::fs::File::create(&stdout).map_err(|e| e.to_string())?).stderr(std::fs::File::create(&stderr).map_err(|e| e.to_string())?);
    if Instant::now() >= deadline { return Ok(ProofStage { id: id.into(), status: Status::Inconclusive, exit: None, stdout: evidence::digest_file(&stdout)?, stderr: evidence::digest_file(&stderr)? }); }
    let mut owner = ExecutionOwner::spawn(&mut command, reaping).map_err(|e| format!("proof {id} spawn: {e}"))?;
    let (status, exit) = loop {
        match owner.try_wait() {
            Ok(Some(exit)) => { owner.cleanup().map_err(|e| format!("proof {id} exit {exit}; cleanup: {e}"))?; break (if exit.success() { Status::Pass } else { Status::Fail }, exit.code()); },
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
            Ok(None) => { owner.cleanup().map_err(|e| format!("proof {id} timeout cleanup: {e}"))?; break (Status::Inconclusive, None); },
            Err(error) => {
                let cleanup = owner.cleanup();
                return Err(format!("proof {id} wait: {error}; cleanup: {cleanup:?}"));
            },
        }
    };
    reaping.ensure_active()?;
    Ok(ProofStage { id: id.into(), status, exit, stdout: evidence::digest_file(&stdout)?, stderr: evidence::digest_file(&stderr)? })
}

fn proof_pipeline(request: &Request, inputs: &Path, output: &Path, runtime: &Path, timeout_ms: u64, reaping: &ReapingGuard<'_>) -> Result<ProofGate, String> {
    reaping.ensure_active()?;
    let project = proof_project(inputs, output)?;
    if dossier::digest(&inputs.join("checker"))? != dossier::digest(&runtime.join("bin/leanchecker"))? { return Err("proof checker differs from the retained Lean runtime".into()); }
    let deadline = Instant::now().checked_add(Duration::from_millis(timeout_ms)).ok_or("proof timeout exceeds the monotonic clock range")?;
    let mut gate = ProofGate { schema: "a2-proof-gate/1".into(), subject: proof_subject(request)?, sources: proof_sources(&project)?, compiled_closure: String::new(), audit: String::new(), stages: vec![] };
    for id in ["build", "audit", "kernel"] {
        reaping.ensure_active()?;
        let mut command = Command::new(runtime.join("bin/lake")); command.env_clear().current_dir(&project);
        let mut paths = vec![runtime.join("bin")]; paths.extend([std::path::PathBuf::from("/usr/bin"), std::path::PathBuf::from("/bin")]);
        command.env("PATH", std::env::join_paths(paths).map_err(|e| e.to_string())?).env("LEAN_SYSROOT", runtime).env("TMPDIR", output);
        match id {
            "build" => { command.args(["build", "Aincrad", "audit"]); },
            "audit" => { command.arg("env").arg(project.join(".lake/build/bin/audit")).arg("--registry").arg(inputs.join("proof-registry")).args(["--closure-of", "Aincrad"]); },
            _ => { command.arg("env").arg(inputs.join("checker")).args(["--fresh", "Aincrad"]); },
        }
        let stage = proof_stage(id, command, output, deadline, reaping)?; let passed = stage.status == Status::Pass && stage.exit == Some(0); gate.stages.push(stage);
        reaping.ensure_active()?;
        if proof_sources(&project)? != gate.sources { return Err(format!("proof source changed during {id}")); }
        if !passed { break; }
        let compiled = dossier::digest(&project.join(".lake/build/lib/lean"))?; let audit = dossier::digest(&project.join(".lake/build/bin/audit"))?;
        if id == "build" { gate.compiled_closure = compiled; gate.audit = audit; }
        else if gate.compiled_closure != compiled || gate.audit != audit { return Err(format!("proof declarations or audit changed during {id}")); }
    }
    Ok(gate)
}

pub(crate) fn verify_proof_gate(request: &Request, directory: &Path, output: &Path, result: &policy::ResultRecord) -> Result<(), String> {
    let gate: ProofGate = dossier::load(&output.join("proof-gate.json"))?;
    if gate.schema != "a2-proof-gate/1" || gate.subject != proof_subject(request)? || result.observations.get("proof-gate") != Some(&gate.subject)
        || gate.stages.len() != 3 || gate.stages.iter().zip(["build", "audit", "kernel"]).any(|(stage, id)| stage.id != id || stage.status != Status::Pass || stage.exit != Some(0)) {
        return Err("proof credit requires completed same-subject build, audit and kernel replay".into());
    }
    let inputs = directory.join("inputs"); let project = output.join("project");
    validate_proof_inputs(&inputs)?;
    for name in PROOF_INPUTS {
        let input = &request.inputs[*name];
        if dossier::input_digest(input, &inputs.join(name))? != input.blake3 { return Err(format!("proof gate input differs from its subject: {name}")); }
    }
    if gate.sources != proof_sources(&inputs.join("spec-source"))? || gate.sources != proof_sources(&project)?
        || gate.compiled_closure != dossier::digest(&project.join(".lake/build/lib/lean"))? || gate.audit != dossier::digest(&project.join(".lake/build/bin/audit"))? {
        return Err("proof gate retained sources or declarations differ".into());
    }
    for stage in gate.stages {
        if stage.stdout != evidence::digest_file(&output.join(format!("{}.stdout", stage.id)))? || stage.stderr != evidence::digest_file(&output.join(format!("{}.stderr", stage.id)))? { return Err("proof stage logs differ".into()); }
    }
    Ok(())
}

/// The member may be reaped before group termination; the separate, unreaped
/// anchor reserves signal authority. Unresolved members belong to the invocation
/// before a diagnostic can erase their typed ownership.
struct ExecutionOwner<'invocation> {
    child: Option<std::process::Child>,
    group: ReservedChildGroup<'invocation>,
    reaping: ReapingGuard<'invocation>,
    outcome: Option<Result<(), String>>,
}

impl<'invocation> ExecutionOwner<'invocation> {
    fn spawn(command: &mut Command, reaping: &ReapingGuard<'invocation>) -> Result<Self, String> {
        reaping.ensure_active()?;
        let mut group = reaping.spawn_anchor().map_err(|error| error.diagnostic().to_string())?;
        match group.spawn_member(command) {
            Ok(child) => Ok(Self { child: Some(child), group, reaping: reaping.clone(), outcome: None }),
            Err(error) => {
                let cleanup = group.terminate();
                Err(format!("{}; reservation cleanup: {:?}", error.diagnostic(), cleanup.map_err(|failure| failure.diagnostic().to_string())))
            },
        }
    }

    fn try_wait(&mut self) -> std::io::Result<Option<std::process::ExitStatus>> {
        let result = self.child.as_mut().expect("live execution owns its member").try_wait();
        if result.is_err() {
            let child = self.child.take().expect("failed wait retains its member");
            self.reaping.retain_unwaitable_member(child, "dossier execution member");
        }
        result
    }

    fn cleanup(&mut self) -> Result<(), String> {
        if let Some(outcome) = &self.outcome {
            if let Err(error) = outcome { self.reaping.record_cleanup_failure(error); }
            return outcome.clone();
        }
        let group = self.group.terminate();
        let mut member_error = if self.child.is_none() { Some("member wait ownership lost".to_string()) } else { None };
        if let Some(mut child) = self.child.take() {
            let deadline = Instant::now() + Duration::from_secs(1);
            loop {
                match child.try_wait() {
                    Ok(Some(_)) => break,
                    Ok(None) if group.is_ok() && Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
                    Ok(None) => {
                        self.reaping.retain_member(child, "dossier execution member");
                        member_error = Some("member remains pending after group termination".into());
                        break;
                    },
                    Err(error) => {
                        self.reaping.retain_unwaitable_member(child, "dossier execution member");
                        member_error = Some(format!("member reap: {error}"));
                        break;
                    },
                }
            }
        }
        let outcome = match (group, member_error) {
            (Ok(()), None) => Ok(()),
            (Err(error), None) => Err(error.diagnostic().to_string()),
            (Ok(()), Some(error)) => Err(error),
            (Err(group), Some(member)) => Err(format!("{}; {member}", group.diagnostic())),
        };
        if let Err(error) = &outcome { self.reaping.record_cleanup_failure(error); }
        self.outcome = Some(outcome.clone());
        outcome
    }
}

impl Drop for ExecutionOwner<'_> {
    fn drop(&mut self) {
        // The group caches its authority consumption and the invocation retains
        // unresolved children and failures even when this diagnostic is discarded.
        let _ = self.cleanup();
    }
}

/// A writable source copy is disposable only after the source is restored and its
/// subject-bound reports and detector binaries have been retained elsewhere.
struct MutationStage {
    path: std::path::PathBuf,
    parent: std::path::PathBuf,
    source: crate::mutation::SourceSubject,
    workload_blake3: Option<String>,
}

impl MutationStage {
    fn prepare(request: &Request, directory: &Path, output: &Path) -> Result<Self, String> {
        let input = request.inputs.get("mutation-root").ok_or("mutation source input missing")?;
        if input.retention != dossier::RetentionKind::SourceSnapshot { return Err("mutation source requires explicit source-snapshot retention".into()); }
        let from = directory.join("inputs/mutation-root");
        if dossier::input_digest(input, &from)? != input.blake3 { return Err("retained mutation source identity differs before staging".into()); }
        let path = output.join("mutation-root");
        dossier::retain_input(input, &from, &path)?;
        let source = crate::mutation::source_subject(&from)?;
        if crate::mutation::source_subject(&path)? != source { return Err("mutation source identity differs immediately after staging".into()); }
        Ok(Self { path, parent: output.canonicalize().map_err(|e| e.to_string())?, source, workload_blake3: None })
    }

    fn retain_workload(&mut self, shipped: &Path, expected: &str) -> Result<(), String> {
        if dossier::digest(shipped)? != expected { return Err("retained release changed before workload staging".into()); }
        let evidence = self.path.join(".work/evidence");
        if evidence.exists() { return Err("mutation stage already contains an evidence root".into()); }
        std::fs::create_dir_all(evidence.join("release")).map_err(|e| e.to_string())?;
        let selected = evidence.join("release/shipped");
        dossier::copy_input(shipped, &selected)?;
        crate::mutation::validate_workload(&self.path, crate::mutation::DetectionWorkload::ReleaseCorpus { shipped_release: &selected })?;
        if dossier::digest(&selected)? != expected { return Err("release identity differs immediately after workload staging".into()); }
        self.workload_blake3 = Some(expected.into());
        Ok(())
    }

    fn restored(&self) -> Result<(), String> {
        let metadata = std::fs::symlink_metadata(&self.path).map_err(|e| format!("staged source metadata: {e}"))?;
        if !metadata.is_dir() || self.path.canonicalize().map_err(|e| e.to_string())? != self.parent.join("mutation-root") {
            return Err("staged mutation source no longer names its exact owned directory".into());
        }
        let observed = crate::mutation::source_subject(&self.path)?;
        if observed.engine_inputs_blake3 != self.source.engine_inputs_blake3 { return Err(format!("staged engine inputs differ: expected {}, observed {}", self.source.engine_inputs_blake3, observed.engine_inputs_blake3)); }
        if observed.adapter_source_blake3 != self.source.adapter_source_blake3 { return Err(format!("staged adapter source differs: expected {}, observed {}", self.source.adapter_source_blake3, observed.adapter_source_blake3)); }
        if let Some(expected) = &self.workload_blake3 {
            let observed = dossier::digest(&self.path.join(".work/evidence/release/shipped"))?;
            if &observed != expected { return Err(format!("staged release workload differs: expected {expected}, observed {observed}")); }
        }
        Ok(())
    }

    fn export_and_remove(&self, report: &Path, command: &dossier::Command, expected: &std::collections::BTreeMap<String, serde_json::Value>, source_root: &Path) -> Result<(), String> {
        self.restored()?;
        let report: serde_json::Value = dossier::load(report)?;
        let evidence_root = self.path.join(".work/evidence");
        let (_, complete) = mutation_certificate_status(&report, command, expected, MutationArtifactRoots { source: &self.path, evidence: &evidence_root })?;
        if !complete { return Err("mutation artifact export has incomplete certificate membership".into()); }
        let envelope: evidence::MutationCertificateEnvelope = serde_json::from_value(report).map_err(|e| e.to_string())?;
        for certificate in &envelope.records { self.check_mutation_definition(&certificate.detection)?; }
        if envelope.records.iter().any(|certificate| certificate.detection.class == "semantic") {
            return Err("fresh mutant artifact export is unqualified; staged semantic build tree preserved".into());
        }
        let destination = self.parent.join("mutation-evidence");
        std::fs::create_dir(&destination).map_err(|e| format!("new mutation evidence export: {e}"))?;
        let records = destination.join("mutations"); std::fs::create_dir(&records).map_err(|e| e.to_string())?;
        for certificate in &envelope.records {
            let record = &certificate.detection;
            let path = evidence_root.join("mutations").join(format!("{}.json", record.id));
            self.ordinary_export_path(&path)?;
            validate_certificate_record(certificate, &evidence_root)?;
            dossier::copy_input(&path, &records.join(format!("{}.json", record.id)))?;
            for reference in mutation_evidence_references(&certificate.artifacts) {
                let source = retained_reference(&evidence_root, reference)?;
                let target = destination.join(&reference.path); create_artifact_parent(&destination, &target)?;
                match std::fs::symlink_metadata(&target) {
                    Ok(_) => { retained_reference(&destination, reference)?; },
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => { dossier::copy_input(&source.path, &target)?; },
                    Err(e) => return Err(e.to_string()),
                }
                retained_reference(&destination, reference)?;
            }
            validate_certificate_artifacts(certificate, source_root, &destination)?;
            validate_certificate_record(certificate, &destination)?;
        }
        self.restored()?;
        for certificate in &envelope.records { self.check_mutation_definition(&certificate.detection)?; validate_certificate_artifacts(certificate, source_root, &destination)?; }
        std::fs::remove_dir_all(&self.path).map_err(|e| format!("remove only owned staged mutation tree {}: {e}", self.path.display()))
    }

    /// Source identities exclude the mutation definitions themselves. Their exact
    /// bytes remain separately pinned so successful source restoration cannot hide
    /// a changed patch or expectation before the writable build tree is discarded.
    fn check_mutation_definition(&self, record: &evidence::DetectionRecord) -> Result<(), String> {
        dossier::safe_name(&record.id)?;
        let definition = self.path.join("verification/corpus/mutations").join(&record.id);
        for (name, expected) in [("mutation.patch", &record.patch_blake3), ("expect", &record.expect_blake3)] {
            let path = definition.join(name); self.ordinary_export_path(&path)?;
            let observed = evidence::digest_file(&path)?;
            if &observed != expected { return Err(format!("staged mutation {} {name} differs: expected {expected}, observed {observed}", record.id)); }
        }
        Ok(())
    }

    fn ordinary_export_path(&self, path: &Path) -> Result<(), String> {
        let relative = path.strip_prefix(&self.path).map_err(|e| e.to_string())?;
        let mut ancestor = self.path.clone();
        let components: Vec<_> = relative.components().collect();
        if components.is_empty() { return Err("mutation export requires an ordinary file, not the owned stage root".into()); }
        for (index, component) in components.iter().enumerate() {
            if !matches!(component, std::path::Component::Normal(_)) { return Err("mutation export path must stay within the owned stage".into()); }
            ancestor.push(component);
            let metadata = std::fs::symlink_metadata(&ancestor).map_err(|e| format!("mutation export metadata {}: {e}", ancestor.display()))?;
            if index + 1 == components.len() {
                if !metadata.is_file() { return Err("mutation export must be an ordinary file".into()); }
            } else if !metadata.is_dir() { return Err("mutation export ancestors must be ordinary directories".into()); }
        }
        Ok(())
    }
}

fn expand(value: &str, request: &Request, directory: &Path, output: &Path) -> Result<String, String> {
    let mut expanded = value.replace("{release}", directory.join("inputs/release").to_str().ok_or("non-UTF-8 release path")?)
        .replace("{output}", output.to_str().ok_or("non-UTF-8 output path")?);
    for name in request.inputs.keys() {
        expanded = expanded.replace(&format!("{{input:{name}}}"), directory.join("inputs").join(name).to_str().ok_or("non-UTF-8 input path")?);
    }
    if expanded.contains("{input:") || expanded.split('{').skip(1).any(|s| {
        s.split_once('}').is_some_and(|(token, _)| !token.is_empty()
            && token.bytes().all(|b| b.is_ascii_alphanumeric() || b == b':' || b == b'-' || b == b'_'))
    }) { return Err(format!("unresolved command placeholder: {value}")); }
    Ok(expanded)
}

fn fields(value: &serde_json::Value, names: &[&str]) -> Result<(), String> {
    let object = value.as_object().ok_or("report record must be an object")?;
    if object.len() != names.len() || names.iter().any(|n| !object.contains_key(*n)) { return Err("unknown or missing typed report field".into()); }
    Ok(())
}

fn identities(actual: impl Iterator<Item = String>, expected: &[String]) -> Result<(), String> {
    let mut set = std::collections::BTreeSet::new();
    for id in actual { if id.is_empty() || !set.insert(id) { return Err("empty or duplicate report identity".into()); } }
    let nominated: std::collections::BTreeSet<_> = expected.iter().cloned().collect();
    if nominated.len() != expected.len() || set != nominated { return Err("report identities differ from nomination".into()); }
    Ok(())
}

pub(crate) fn report_status(path: &Path, command: &dossier::Command) -> Result<(Status, bool), String> {
    let report: serde_json::Value = dossier::load(path)?;
    let expected_cases = command.expected_cases;
    if command.report_kind == ReportKind::Conformance {
        let suite: crate::trace::SuiteReport = serde_json::from_value(report).map_err(|error| format!("conformance report: {error}"))?;
        if suite.schema != crate::trace::CONFORM_REPORT_SCHEMA { return Err("unknown conformance report schema".into()); }
        identities(suite.cases.iter().map(|case| case.id.clone()), &command.expected_ids)?;
        for case in &suite.cases {
            if case.diagnostic || !matches!(case.mode, crate::trace::Mode::Trace | crate::trace::Mode::Transition) { return Err("diagnostic/noncausal conformance cannot qualify".into()); }
            if case.status == Status::Pass && !case.divergences.is_empty() { return Err("passing conformance contains divergence".into()); }
            crate::trace::validate_initialization_prefix(case)?;
            for (index, text) in case.prefix.iter().enumerate().skip(1) {
                let Ok(crate::wire2::Reply::Record(record)) = crate::wire2::parse_reply(text) else { return Err("conformance prefix contains an invalid wire record".into()); };
                if record.id != format!("{}.s{index}", case.id) || record.kind != crate::wire2::Kind::Transition || record.profile != crate::profiles::Profile::ReferenceV1 || !record.implementation.is_empty() { return Err("conformance transition identity/kind/profile differs from the nominated case boundary".into()); }
            }
        }
        if crate::status::aggregate(suite.cases.iter().map(|case| case.status)) != suite.status { return Err("report aggregate differs from case statuses".into()); }
        let complete = !suite.cases.is_empty() && suite.cases.len() == expected_cases
            && suite.cases.iter().all(|case| case.status == Status::Pass && case.steps_agreed == case.steps_requested);
        return Ok((suite.status, complete));
    }
    let schema = report.get("schema").and_then(|v| v.as_str());
    match command.report_kind {
        ReportKind::Information if schema == Some("a2-verification-info/1") => fields(&report, &["schema", "cases"])? ,
        ReportKind::BuildParity if schema == Some("a2-nominated-build-parity/1") => fields(&report, &["schema", "status", "release", "executable", "adapter", "engine", "days", "cases"])? ,
        ReportKind::Requirements if schema == Some("a2-verification-requirements/1") => fields(&report, &["schema", "status", "cases"])? ,
        ReportKind::ExhaustiveRecipe | ReportKind::SeededRecipe if schema.is_none() => fields(&report, &["recipe", "generator", "version", "seed", "depth", "status", "complete", "shards"])? ,
        ReportKind::ServerDrills if schema == Some("a2-server-drills/1") => return dossier::drill_report_status(&report, command),
        _ => return Err("unknown or unqualified report schema/kind".into()),
    }
    if matches!(command.report_kind, ReportKind::ExhaustiveRecipe | ReportKind::SeededRecipe) {
        let generator = if command.report_kind == ReportKind::ExhaustiveRecipe { "exhaustive-sequences" } else { "seeded-sequences" };
        if report["generator"] != generator { return Err("recipe generator cannot establish the nominated evidence capability".into()); }
    }
    if command.report_kind == ReportKind::Information {
        let cases = report["cases"].as_array().ok_or("information report missing cases")?;
        identities(cases.iter().map(|c| c["id"].as_str().unwrap_or("").to_owned()), &command.expected_ids)?;
        let mut statuses = Vec::new();
        for case in cases {
            fields(case, &["id", "scenario", "contracts", "kind", "expectation", "observed", "surfaces", "status", "detector", "note"])?;
            let contracts: Vec<String> = serde_json::from_value(case["contracts"].clone()).map_err(|e| format!("case contracts: {e}"))?;
            let bound = command.case_contracts.get(case["id"].as_str().ok_or("missing information case ID")?).ok_or("information case absent from contract map")?;
            identities(contracts.into_iter(), bound)?;
            // An observed divergence remains a distinct, nonpassing finding until
            // a reviewed policy explicitly supplies its evidence interpretation.
            statuses.push(match case["status"].as_str() {
                Some("pass") if case["detector"].is_null() => Status::Pass,
                Some("observed-divergence") => Status::Inconclusive,
                Some("fail" | "integrity-failure") => Status::Fail,
                _ => Status::Unsupported,
            });
        }
        let status = crate::status::aggregate(statuses);
        return Ok((status, !cases.is_empty() && cases.len() == expected_cases));
    }
    let status: Status = serde_json::from_value(report.get("status").cloned().ok_or("report missing status")?)
        .map_err(|e| e.to_string())?;
    // Reuse the recipe and case reports emitted by the existing harness.
    // Counts and completion are checked rather than treating absence of a failure
    // or an empty case list as evidence.
    let complete = if let Some(shards) = report.get("shards").and_then(|v| v.as_array()) {
        identities(shards.iter().map(|s| s["name"].as_str().unwrap_or("").to_owned()), &command.expected_ids)?;
        for shard in shards { fields(shard, &["name", "declared", "generated", "run", "complete", "status", "failing", "note"])?; }
        let actual_status = crate::status::aggregate(shards.iter().map(|s| serde_json::from_value(s["status"].clone())).collect::<Result<Vec<Status>, _>>().map_err(|e| e.to_string())?);
        if actual_status != status { return Err("recipe aggregate differs from shard statuses".into()); }
        report.get("complete").and_then(|v| v.as_bool()) == Some(true) && !shards.is_empty()
            && shards.iter().try_fold(0u64, |sum, s| sum.checked_add(s["declared"].as_u64()?)) == Some(expected_cases as u64)
            && shards.iter().all(|s| s["complete"] == true && s["run"] == s["declared"] && s["generated"] == s["declared"] && s["run"].as_u64().is_some_and(|n| n > 0) && s["status"] == "pass" && s["failing"].as_array().is_some_and(Vec::is_empty))
    } else if let Some(cases) = report.get("cases").and_then(|v| v.as_array()) {
        identities(cases.iter().map(|c| c["id"].as_str().unwrap_or("").to_owned()), &command.expected_ids)?;
        for case in cases {
            match command.report_kind {
                ReportKind::BuildParity => {
                    fields(case, &["id", "status", "steps_requested", "steps_agreed", "actual_hash", "adapter_hash", "exit", "reason"])?;
                    if case["status"] == "pass" && (case["actual_hash"] != case["adapter_hash"] || case["actual_hash"].as_str().is_none_or(|h| a2_release::Digest::parse(h).is_err()) || case["exit"] != 0) { return Err("passing parity has unequal/missing hash or unsuccessful exit".into()); }
                },
                ReportKind::Requirements => {
                    fields(case, &["id", "status", "steps_requested", "steps_agreed", "details"])?;
                    if case["details"].as_array().is_none_or(|v| v.iter().any(|d| !d.is_string())) { return Err("requirement details must be strings".into()); }
                },
                _ => return Err("case shape not qualified for report kind".into()),
            }
        }
        let actual_status = crate::status::aggregate(cases.iter().map(|c| serde_json::from_value(c["status"].clone())).collect::<Result<Vec<Status>, _>>().map_err(|e| e.to_string())?);
        if actual_status != status { return Err("report aggregate differs from case statuses".into()); }
        cases.len() == expected_cases && !cases.is_empty() && cases.iter().all(|c| c["status"] == "pass"
            && c["steps_agreed"] == c["steps_requested"]
            && c["steps_requested"].as_u64().is_some_and(|n| n > 0))
    } else { return Err("unsupported report completion schema".into()); };
    Ok((status, complete))
}

pub(crate) struct MutationArtifactRoots<'a> { pub(crate) source: &'a Path, pub(crate) evidence: &'a Path }

pub(crate) fn mutation_certificate_status(report: &serde_json::Value, command: &dossier::Command, expected: &std::collections::BTreeMap<String, serde_json::Value>, roots: MutationArtifactRoots<'_>) -> Result<(Status, bool), String> {
    let envelope: evidence::MutationCertificateEnvelope = serde_json::from_value(report.clone()).map_err(|e| format!("typed mutation certificate: {e}"))?;
    if envelope.schema != evidence::MUTATION_CERTIFICATES_SCHEMA { return Err("unknown mutation certificate envelope".into()); }
    let records = envelope.records.iter().map(|certificate| serde_json::to_value(&certificate.detection).map_err(|e| e.to_string())).collect::<Result<Vec<_>, _>>()?;
    let result = mutation_detection_status(&records, command, expected)?;
    for certificate in &envelope.records { validate_certificate_artifacts(certificate, roots.source, roots.evidence)?; validate_certificate_record(certificate, roots.evidence)?; }
    Ok(result)
}

pub(crate) fn mutation_detection_status(records: &[serde_json::Value], command: &dossier::Command, expected: &std::collections::BTreeMap<String, serde_json::Value>) -> Result<(Status, bool), String> {
    if command.report_kind != ReportKind::MutationDetection { return Err("mutation certificate requires its own command capability".into()); }
    identities(records.iter().map(|r| r["id"].as_str().unwrap_or("").to_string()), &command.expected_ids)?;
    identities(expected.keys().cloned(), &command.expected_ids)?;
    identities(command.case_contracts.keys().cloned(), &command.expected_ids)?;
    let known: crate::registers::Required = a2_release::decode_json(include_bytes!("../../corpus/required.json"), "known mutation identities").map_err(|e| e.to_string())?;
    let mut statuses = Vec::new();
    for record in records {
        let typed: evidence::DetectionRecord = serde_json::from_value(record.clone()).map_err(|e| format!("typed mutation record: {e}"))?;
        if typed.schema != evidence::MUTATION_DETECTION_SCHEMA { return Err("unknown mutation detection version".into()); }
        let id = record["id"].as_str().ok_or("missing mutation identity")?;
        if !known.mutations.iter().any(|known| known == id) || !command.case_contracts.contains_key(id) { return Err(format!("unknown/unbound mutation identity: {id}")); }
        let nomination = expected.get(id).ok_or("mutation expectation absent")?;
        let expected_fields: Vec<_> = nomination.as_object().ok_or("mutation expectation must be an object")?.keys().map(String::as_str).collect();
        fields(record, &expected_fields)?;
        if !["semantic", "harness"].contains(&record["class"].as_str().unwrap_or("")) { return Err("unsupported mutation class".into()); }
        if record["class"] != nomination["class"] || record["detector"] != nomination["detector"]
            || record["detector"].as_str().is_none_or(|d| d.is_empty() || d == "build-failure") {
            return Err(format!("mutation class/detector differs from independent expectation: {id}"));
        }
        // The producer's typed expectation owns the subject variant and its field
        // roster. Exact comparison refuses added, omitted or relabelled roles.
        let kind = record["subject"]["kind"].as_str().ok_or("mutation subject kind missing")?;
        if (kind == "harness-self-test") != (record["class"] == "harness") { return Err("unsupported mutation subject/class variant".into()); }
        for field in ["engine_inputs_blake3", "adapter_source_blake3", "launcher_blake3"] {
            a2_release::Digest::parse(record["subject"][field].as_str().ok_or("mutation subject lacks a required physical-source/launcher digest")?)?;
        }
        for (field, value) in record["subject"].as_object().ok_or("mutation subject must be an object")? {
            if field == "profile_id" {
                if value != "reference-v1" { return Err("unknown mutation profile".into()); }
            } else if field.ends_with("_blake3") { a2_release::Digest::parse(value.as_str().ok_or("mutation subject digest must be a string")?)?; }
        }
        let nominated: evidence::DetectionSubject = serde_json::from_value(nomination["subject"].clone()).map_err(|e| e.to_string())?;
        let differences = crate::mutation::subject_differences(&typed.subject, &nominated);
        if !differences.is_empty() { return Err(format!("mutation subject mismatch {id}: {}", differences.join("; "))); }
        for field in ["patch_blake3", "expect_blake3"] {
            a2_release::Digest::parse(record[field].as_str().ok_or("mutation patch/expect digest missing")?)?;
            if record[field] != nomination[field] { return Err(format!("mutation {field} differs from retained input: {id}")); }
        }
        let expected_cases: Vec<String> = serde_json::from_value(nomination["expected_failing_cases"].clone()).map_err(|e| e.to_string())?;
        if expected_cases.is_empty() { return Err("mutation must name a nonempty negative case boundary".into()); }
        let declared: Vec<String> = serde_json::from_value(record["expected_failing_cases"].clone()).map_err(|e| e.to_string())?;
        identities(declared.into_iter(), &expected_cases)?;
        let failing: Vec<String> = serde_json::from_value(record["failing_cases"].clone()).map_err(|e| e.to_string())?;
        identities(failing.iter().cloned(), &failing)?;
        let detected = record["detected"].as_bool().ok_or("mutation detection must be boolean")?;
        if detected { identities(failing.into_iter(), &expected_cases)?; statuses.push(Status::Pass); }
        else { statuses.push(Status::Fail); }
    }
    Ok((crate::status::aggregate(statuses), !records.is_empty() && records.len() == command.expected_cases))
}

fn retained_reference(root: &Path, reference: &evidence::MutationArtifactReference) -> Result<evidence::RetainedArtifact, String> {
    let path = dossier::relative(&reference.path)?;
    let normalized = path.components().map(|component| component.as_os_str().to_str().ok_or("artifact path is not UTF-8")).collect::<Result<Vec<_>, _>>()?.join("/");
    if normalized != reference.path || reference.path.contains('\\') { return Err("mutation artifact path must be a normalized relative name".into()); }
    a2_release::Digest::parse(&reference.blake3)?;
    if reference.mode > 0o777 { return Err("mutation artifact mode contains unsupported bits".into()); }
    let artifact = evidence::RetainedArtifact { evidence_root: root.to_path_buf(), path: root.join(path), blake3: reference.blake3.clone(), byte_len: reference.byte_len, mode: reference.mode };
    artifact.verify()?; Ok(artifact)
}

fn retained_process(root: &Path, output: &evidence::MutationProcessReferences) -> Result<evidence::RetainedProcessOutput, String> {
    if output.exit_code.is_none() { return Err("signal-terminated mutation process cannot establish completed detection".into()); }
    Ok(evidence::RetainedProcessOutput { stdout: retained_reference(root, &output.stdout)?, stderr: retained_reference(root, &output.stderr)?, exit_code: output.exit_code })
}

fn retained_report_run(root: &Path, run: &evidence::MutationReportRunReferences) -> Result<evidence::RetainedDetectorRun, String> {
    Ok(evidence::RetainedDetectorRun::Report { report: retained_reference(root, &run.report)?, output: retained_process(root, &run.output)? })
}

/// The descriptor supplies file roles, never outcome authority. Reconstruct the
/// core's retained evidence and require its real logs/reports to substantiate the
/// certificate, including the claimed zero clean mismatches, through that reader.
fn validate_certificate_artifacts(certificate: &evidence::MutationCertificate, source_root: &Path, evidence_root: &Path) -> Result<(), String> {
    use evidence::{MutationArtifactDescriptor as D, DetectionSubject as S, RetainedMutationArtifacts as A};
    let record = &certificate.detection;
    let source = match &certificate.artifacts { D::Report { source, .. } | D::ReleaseCorpus { source, .. } | D::SelfTest { source, .. } => source };
    for (name, reference, expected) in [("mutation.patch", &source.patch, &record.patch_blake3), ("expect", &source.expect, &record.expect_blake3)] {
        if reference.path != format!("verification/corpus/mutations/{}/{name}", record.id) || &reference.blake3 != expected { return Err(format!("mutation source reference differs from named certificate pin: {} {name}", record.id)); }
        retained_reference(source_root, reference)?;
    }
    let patch = source_root.join(&source.patch.path); let expect = source_root.join(&source.expect.path);
    let mut mutant_digest = String::new();
    let artifacts = match (&record.subject, &certificate.artifacts) {
        (S::HarnessSelfTest { .. }, D::SelfTest { clean_test, mutant_test, .. }) => A::HarnessSelfTest { source_root: source_root.to_path_buf(), patch, expect, clean_test: retained_process(evidence_root, clean_test)?, mutant_test: retained_process(evidence_root, mutant_test)? },
        (S::OracleCompared { adapter_blake3, .. } | S::NativeChoicePrivacy { adapter_blake3, .. }, D::Report { clean_build, mutant_build, clean_run, mutant_run, clean_adapter, mutated_adapter, .. }) => {
            if &clean_adapter.blake3 != adapter_blake3 { return Err("clean artifact differs from nominated baseline detector".into()); }
            mutant_digest = mutated_adapter.blake3.clone();
            A::Semantic { source_root: source_root.to_path_buf(), patch, expect, clean_build: retained_process(evidence_root, clean_build)?, mutant_build: retained_process(evidence_root, mutant_build)?, clean_run: retained_report_run(evidence_root, clean_run)?, mutant_run: retained_report_run(evidence_root, mutant_run)?, clean_adapter: retained_reference(evidence_root, clean_adapter)?, mutated_adapter: retained_reference(evidence_root, mutated_adapter)? }
        },
        (S::ReleaseCorpus { adapter_blake3, .. }, D::ReleaseCorpus { clean_build, mutant_build, clean_run, mutant_run, clean_adapter, mutated_adapter, .. }) => {
            if &clean_adapter.blake3 != adapter_blake3 { return Err("clean artifact differs from nominated baseline detector".into()); }
            mutant_digest = mutated_adapter.blake3.clone();
            A::Semantic { source_root: source_root.to_path_buf(), patch, expect, clean_build: retained_process(evidence_root, clean_build)?, mutant_build: retained_process(evidence_root, mutant_build)?, clean_run: evidence::RetainedDetectorRun::ReleaseCorpus { output: retained_process(evidence_root, clean_run)? }, mutant_run: evidence::RetainedDetectorRun::ReleaseCorpus { output: retained_process(evidence_root, mutant_run)? }, clean_adapter: retained_reference(evidence_root, clean_adapter)?, mutated_adapter: retained_reference(evidence_root, mutated_adapter)? }
        },
        _ => return Err("mutation artifact variant differs from the detector subject".into()),
    };
    if let A::Semantic { clean_adapter, mutated_adapter, .. } = &artifacts {
        if record.detected && clean_adapter.blake3 == mutated_adapter.blake3 { return Err("detected semantic mutation cannot reuse the clean detector bytes".into()); }
    }
    let claimed = evidence::MutationEvidence { id: record.id.clone(), class: record.class.clone(), patch_blake3: record.patch_blake3.clone(), expect_blake3: record.expect_blake3.clone(), mutated_adapter_blake3: mutant_digest, detector: record.detector.clone(), expected_failing_cases: record.expected_failing_cases.clone(), failing_cases: record.failing_cases.clone(), unmutated_mismatches: 0, detected: record.detected, artifacts };
    let checked = claimed.artifact_descriptor()?;
    if serde_json::to_value(&checked).map_err(|e| e.to_string())? != serde_json::to_value(&certificate.artifacts).map_err(|e| e.to_string())? { return Err("mutation artifact roles differ after core revalidation".into()); }
    Ok(())
}

fn validate_certificate_record(certificate: &evidence::MutationCertificate, root: &Path) -> Result<(), String> {
    dossier::safe_name(&certificate.detection.id)?;
    let path = root.join("mutations").join(format!("{}.json", certificate.detection.id));
    evidence::read_regular_beneath(root, &path)?;
    let record: evidence::DetectionRecord = dossier::load(&path)?;
    if serde_json::to_value(record).map_err(|e| e.to_string())? != serde_json::to_value(&certificate.detection).map_err(|e| e.to_string())? { return Err(format!("fresh/retained mutation record differs from certificate: {}", certificate.detection.id)); }
    Ok(())
}

fn mutation_evidence_references(descriptor: &evidence::MutationArtifactDescriptor) -> Vec<&evidence::MutationArtifactReference> {
    use evidence::MutationArtifactDescriptor as D;
    fn output<'a>(references: &mut Vec<&'a evidence::MutationArtifactReference>, process: &'a evidence::MutationProcessReferences) { references.extend([&process.stdout, &process.stderr]); }
    let mut references = Vec::new();
    match descriptor {
        D::Report { clean_build, mutant_build, clean_run, mutant_run, clean_adapter, mutated_adapter, .. } => {
            for process in [clean_build, mutant_build, &clean_run.output, &mutant_run.output] { output(&mut references, process); }
            references.extend([&clean_run.report, &mutant_run.report, clean_adapter, mutated_adapter]);
        },
        D::ReleaseCorpus { clean_build, mutant_build, clean_run, mutant_run, clean_adapter, mutated_adapter, .. } => {
            for process in [clean_build, mutant_build, clean_run, mutant_run] { output(&mut references, process); }
            references.extend([clean_adapter, mutated_adapter]);
        },
        D::SelfTest { clean_test, mutant_test, .. } => { output(&mut references, clean_test); output(&mut references, mutant_test); },
    }
    references
}

fn create_artifact_parent(root: &Path, target: &Path) -> Result<(), String> {
    let relative = target.parent().ok_or("artifact target has no parent")?.strip_prefix(root).map_err(|e| e.to_string())?;
    let mut current = root.to_path_buf();
    for component in relative.components() {
        if !matches!(component, std::path::Component::Normal(_)) { return Err("artifact export ancestor is not a normal relative component".into()); }
        current.push(component);
        match std::fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.is_dir() => {},
            Ok(_) => return Err(format!("artifact export ancestor is not an ordinary directory: {}", current.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => std::fs::create_dir(&current).map_err(|e| e.to_string())?,
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(())
}

pub(crate) fn qualified_report_status(path: &Path, command: &dossier::Command, request: &Request, directory: &Path) -> Result<(Status, bool), String> {
    if command.report_kind == ReportKind::MutationDetection {
        let expected = dossier::mutation_expected_records(request, directory, command)?;
        let source = directory.join("inputs/mutation-root"); let evidence_root = directory.join("runs").join(&command.id).join("mutation-evidence");
        mutation_certificate_status(&dossier::load(path)?, command, &expected, MutationArtifactRoots { source: &source, evidence: &evidence_root })
    } else { report_status(path, command) }
}

pub fn run_commands(request: &Request, directory: &Path, reaping: &ReapingGuard<'_>) -> Result<Vec<policy::ResultRecord>, String> {
    reaping.ensure_active()?;
    let runs = directory.join("runs"); std::fs::create_dir(&runs).map_err(|e| e.to_string())?;
    let directory = directory.canonicalize().map_err(|e| e.to_string())?;
    let immutable_inputs = dossier::retained_inputs_digest(request, &directory)?;
    let mut results = Vec::new();
    for recipe in &request.commands {
        reaping.ensure_active()?;
        let output = directory.join("runs").join(&recipe.id);
        std::fs::create_dir(&output).map_err(|e| e.to_string())?;
        let stdout_path = output.join("stdout"); let stderr_path = output.join("stderr");
        let stdout = std::fs::File::create(&stdout_path).map_err(|e| e.to_string())?;
        let stderr = std::fs::File::create(&stderr_path).map_err(|e| e.to_string())?;
        if recipe.report_kind == ReportKind::AuditedProof {
            let mut result = policy::ResultRecord { evidence: vec![], command: recipe.id.clone(), status: Status::Fail, exit: None, completed: false, stdout: String::new(), stderr: String::new(), observations: Default::default(), reason: String::new() };
            match proof_pipeline(request, &directory.join("inputs"), &output, &directory.join("inputs/lean-runtime"), recipe.timeout_ms, reaping) {
                Err(error) => {
                    reaping.ensure_active().map_err(|cleanup| format!("proof gate: {error}; {cleanup}"))?;
                    result.reason = format!("proof gate: {error}");
                },
                Ok(gate) => {
                    reaping.ensure_active()?;
                    result.completed = gate.stages.len() == 3 && gate.stages.iter().all(|stage| stage.status == Status::Pass && stage.exit == Some(0));
                    let last = gate.stages.last().ok_or("proof gate has no stage")?; result.status = last.status; result.exit = last.exit;
                    result.reason = format!("fresh proof {} stage: {}", last.id, last.status.id());
                    dossier::write(&output.join("proof-gate.json"), &gate)?;
                    if result.completed {
                        result.observations.insert("proof-gate".into(), gate.subject);
                        if let Err(error) = verify_proof_gate(request, &directory, &output, &result) { result.status = Status::Fail; result.completed = false; result.reason = format!("proof gate: {error}"); }
                    }
                },
            }
            reaping.ensure_active()?;
            result.stdout = evidence::digest_file(&stdout_path)?; result.stderr = evidence::digest_file(&stderr_path)?;
            if dossier::retained_inputs_digest(request, &directory)? != immutable_inputs { result.status = Status::Fail; result.completed = false; result.reason = "retained proof inputs changed during execution".into(); }
            result.evidence = case_evidence(recipe, &request.requirements, &result);
            reaping.ensure_active()?;
            dossier::write(&output.join("execution.json"), &result)?; results.push(result); continue;
        }
        let mutation = if recipe.report_kind == ReportKind::MutationDetection {
            reaping.ensure_active()?;
            let expected = dossier::mutation_expected_records(request, &directory, recipe)?;
            let mut stage = MutationStage::prepare(request, &directory, &output)?;
            if let Some(shipped) = dossier::mutation_workload_path(request, &directory, recipe)? { reaping.ensure_active()?; stage.retain_workload(&shipped, &request.release.blake3)?; }
            Some((stage, expected))
        } else { None };
        let mut command = Command::new(directory.join("inputs").join(&recipe.program));
        command.env_clear().current_dir(&output).stdin(Stdio::null()).stdout(stdout).stderr(stderr);
        for arg in &recipe.args { command.arg(expand(arg, request, &directory, &output)?); }
        for (key, value) in &recipe.env { command.env(key, expand(value, request, &directory, &output)?); }
        let mut result = policy::ResultRecord { evidence: vec![], command: recipe.id.clone(), status: Status::NotRun, exit: None, completed: false,
            stdout: String::new(), stderr: String::new(), observations: Default::default(), reason: String::new() };
        match ExecutionOwner::spawn(&mut command, reaping) {
            Err(error) => return Err(format!("execution {} spawn: {error}", recipe.id)),
            Ok(mut owner) => {
                let started = Instant::now();
                loop {
                    match owner.try_wait() {
                        Ok(Some(exit)) => {
                            let cleanup = owner.cleanup();
                            if let Err(error) = &cleanup { return Err(format!("execution {} exit {exit}; cleanup: {error}", recipe.id)); }
                            reaping.ensure_active()?;
                            result.exit = exit.code();
                            if exit.code().is_none() || exit.code().is_some_and(|code| code > 1) { result.status = Status::Fail; result.reason = format!("process exit: {exit}"); }
                            else if recipe.report == "exit" {
                                // A process exit has meaning only for the direct executable
                                // exercise, never corpus completeness or proof credit.
                                result.status = if exit.success() { Status::Pass } else { Status::Fail }; result.completed = exit.success(); result.reason = "direct process completed".into();
                            } else {
                                if recipe.report_kind == ReportKind::ServerDrills {
                                    let seal = || -> Result<(), String> {
                                        let server = request.inputs.get("server").ok_or("server drill input missing")?;
                                        let driver = request.inputs.get("server-driver").ok_or("server drill driver missing")?;
                                        let pinned = dossier::DrillSealRequest { release: dossier::Input { retention: dossier::RetentionKind::Ordinary, path: directory.join("inputs/release"), blake3: request.release.blake3.clone() }, server: dossier::Input { retention: dossier::RetentionKind::Ordinary, path: directory.join("inputs/server"), blake3: server.blake3.clone() }, driver: dossier::Input { retention: dossier::RetentionKind::Ordinary, path: directory.join("inputs/server-driver"), blake3: driver.blake3.clone() }, records_format: dossier::DrillRecordsFormat::JsonLines };
                                        let report = dossier::seal_drills(&pinned, &stdout_path, true)?;
                                        dossier::write(&output.join(&recipe.report), &report)
                                    };
                                    if let Err(e) = seal() {
                                        result.status = Status::Fail; result.reason = format!("server drill seal: {e}");
                                        break;
                                    }
                                }
                                let reported = match &mutation {
                                    Some((stage, expected)) => dossier::load(&output.join(&recipe.report)).and_then(|report| mutation_certificate_status(&report, recipe, expected, MutationArtifactRoots { source: &stage.path, evidence: &stage.path.join(".work/evidence") })),
                                    None => qualified_report_status(&output.join(&recipe.report), recipe, request, &directory),
                                };
                                match reported {
                                    Ok((s, completed)) => { result.status = if s == Status::Pass && !completed { Status::Inconclusive } else if s == Status::Pass && !exit.success() { Status::Fail } else { s }; result.completed = completed; result.reason = "fresh harness report".into(); },
                                    Err(e) => { result.status = Status::Fail; result.reason = format!("report: {e}"); },
                                }
                            }
                            break;
                        },
                        Ok(None) if started.elapsed() < Duration::from_millis(recipe.timeout_ms) => std::thread::sleep(Duration::from_millis(10)),
                        waiting => {
                            let cleanup = owner.cleanup();
                            let reason = match waiting { Err(e) => format!("wait: {e}"), _ => "command timeout".into() };
                            if let Err(error) = &cleanup { return Err(format!("execution {} {reason}; cleanup: {error}", recipe.id)); }
                            reaping.ensure_active()?;
                            result.status = Status::Inconclusive;
                            result.reason = format!("{reason}; cleanup={cleanup:?}");
                            break;
                        },
                    }
                }
            },
        }
        reaping.ensure_active()?;
        result.stdout = evidence::digest_file(&stdout_path)?; result.stderr = evidence::digest_file(&stderr_path)?;
        if recipe.report != "exit" && output.join(&recipe.report).is_file() {
            let pin = if recipe.report_kind == ReportKind::ServerDrills { dossier::drill_semantic_digest(&output.join(&recipe.report))? } else { dossier::digest(&output.join(&recipe.report))? };
            result.observations.insert(format!("report:{}", recipe.report), pin);
        }
        for observation in &recipe.observations {
            reaping.ensure_active()?;
            let path = output.join(&observation.path);
            let value = match &observation.pointer {
                None => dossier::digest(&path),
                Some(pointer) => dossier::load::<serde_json::Value>(&path).and_then(|v| {
                    let selected = v.pointer(pointer).ok_or_else(|| format!("{} missing {pointer}", path.display()))?;
                    a2_release::canonical_json(selected).map(|b| evidence::digest_bytes(&b)).map_err(|e| e.to_string())
                }),
            };
            match value {
                Ok(pin) => { result.observations.insert(format!("{}{}", observation.path, observation.pointer.as_deref().unwrap_or("")), pin); },
                Err(e) => { result.status = Status::Fail; result.reason = format!("observation: {e}"); },
            }
        }
        if dossier::retained_inputs_digest(request, &directory)? != immutable_inputs {
            result.status = Status::Fail; result.reason = "retained inputs changed during execution".into();
        }
        if let Some((stage, expected)) = &mutation {
            reaping.ensure_active()?;
            let retained = stage.export_and_remove(&output.join(&recipe.report), recipe, expected, &directory.join("inputs/mutation-root"));
            if let Err(error) = retained {
                result.status = Status::Fail; result.completed = false;
                result.reason.push_str(&format!("; mutation source/export/cleanup: {error}"));
            }
        }
        result.evidence = case_evidence(recipe, &request.requirements, &result);
        reaping.ensure_active()?;
        dossier::write(&output.join("execution.json"), &result)?;
        results.push(result);
    }
    Ok(results)
}

/// Only completed passing executions mint case evidence. The strict report reader
/// has established every case boundary; the independent profile map supplies the
/// reviewed contract interpretation for formats without intrinsic contract tags.
pub(crate) fn case_evidence(command: &dossier::Command, requirements: &[policy::Requirement], result: &policy::ResultRecord) -> Vec<policy::CaseEvidence> {
    if result.status != Status::Pass || !result.completed || result.exit != Some(0) { return vec![]; }
    let mut evidence = std::collections::BTreeSet::new();
    for requirement in requirements.iter().filter(|r| r.command == command.id) {
        if matches!(requirement.class.as_str(), "model-proof" | "instance-proof") && (command.report_kind != ReportKind::AuditedProof || result.observations.get("proof-gate").is_none_or(|pin| a2_release::Digest::parse(pin).is_err())) { continue; }
        for case in &requirement.case_ids {
            if command.case_contracts.get(case).is_some_and(|contracts| contracts.contains(&requirement.contract)) {
                evidence.insert((case.clone(), requirement.contract.clone(), requirement.class.clone()));
            }
        }
    }
    evidence.into_iter().map(|(case, contract, class)| policy::CaseEvidence { case, contract, class, status: Status::Pass }).collect()
}

#[cfg(test)]
#[test]
fn proof_admission_raw_kernel_success_cannot_mint_proof() {
    let command = dossier::Command { id: "proof-recheck".into(), program: "checker".into(), args: vec!["--fresh".into(), "Aincrad".into()], env: Default::default(), timeout_ms: 100, report: "exit".into(), observations: vec![], expected_cases: 0, report_kind: ReportKind::AuditedProof, expected_ids: vec![], case_contracts: std::collections::BTreeMap::from([("execution".into(), vec!["FND-01".into()])]) };
    let required = vec![policy::Requirement { contract: "FND-01".into(), class: "model-proof".into(), command: command.id.clone(), case_ids: vec!["execution".into()] }];
    let result = policy::ResultRecord { command: command.id.clone(), status: Status::Pass, exit: Some(0), completed: true, stdout: String::new(), stderr: String::new(), observations: Default::default(), reason: "kernel replay completed".into(), evidence: vec![] };
    assert!(case_evidence(&command, &required, &result).is_empty(), "kernel replay alone admits sorry and arbitrary axioms");
}

pub fn reproduce(manifest_path: &Path, expected: &Request, destination: &Path, reaping: &ReapingGuard<'_>) -> Result<policy::Decision, String> {
    reaping.ensure_active()?;
    let source = manifest_path.parent().ok_or("manifest has no directory")?;
    dossier::disjoint_copy_destination(source, destination)?;
    let manifest: Manifest = dossier::load(manifest_path)?;
    let original = dossier::verify(&manifest, source, expected)?;
    if original.status != Status::Pass { return Ok(original); }
    reaping.ensure_active()?;
    std::fs::create_dir(destination).map_err(|e| format!("new reproduction directory: {e}"))?;
    reaping.ensure_active()?;
    dossier::copy_retained_inputs(expected, &source.join("inputs"), &destination.join("inputs"))?;
    let results = run_commands(expected, destination, reaping)?;
    reaping.ensure_active()?;
    let mut decision = policy::evaluate(&expected.bindings, &manifest.request.bindings, &expected.requirements, &results);
    compare_results(&manifest.results, &results, &mut decision);
    reaping.ensure_active()?;
    dossier::write(&destination.join("reproduction.json"), &results)?;
    reaping.ensure_active()?;
    dossier::write(&destination.join("decision.json"), &decision)?;
    Ok(decision)
}

fn compare_results(original: &[policy::ResultRecord], results: &[policy::ResultRecord], decision: &mut policy::Decision) {
    for old in original {
        match results.iter().find(|r| r.command == old.command) {
            None => { decision.status = Status::Fail; decision.reasons.push(format!("reproduction missing command {}", old.command)); },
            Some(new) => {
                for (field, a, b) in [("exit", format!("{:?}", old.exit), format!("{:?}", new.exit)),
                    ("status", old.status.id().into(), new.status.id().into())] {
                    if a != b { decision.status = Status::Fail; decision.reasons.push(format!("reproduction mismatch {}.{field}: expected {a}, observed {b}", old.command)); }
                }
                if old.observations != new.observations {
                    decision.status = Status::Fail;
                    for (key, a) in &old.observations {
                        if new.observations.get(key) != Some(a) { decision.reasons.push(format!("reproduction mismatch {} observation {key}: expected {a}, observed {:?}", old.command, new.observations.get(key))); }
                    }
                }
                if old.completed != new.completed { decision.status = Status::Fail; decision.reasons.push(format!("reproduction mismatch {}.completed", old.command)); }
                if old.evidence != new.evidence { decision.status = Status::Fail; decision.reasons.push(format!("reproduction mismatch {}.case-evidence", old.command)); }
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn with_reaping<T>(run: impl FnOnce(&ReapingGuard<'_>) -> Result<T, String>) -> Result<T, String> {
        let mut invocation = crate::child_group::InvocationOwner::new(Duration::from_secs(1));
        let reaping = ReapingGuard::test_guard(&invocation);
        let result = run(&reaping); drop(reaping);
        let shutdown = invocation.shutdown();
        match (result, shutdown) { (result, Ok(())) => result, (Ok(_), Err(error)) => Err(error), (Err(primary), Err(cleanup)) => Err(format!("{primary}; invocation shutdown: {cleanup}")) }
    }
    fn proof_stage(id: &str, command: Command, output: &Path, deadline: Instant) -> Result<ProofStage, String> { with_reaping(|guard| super::proof_stage(id, command, output, deadline, guard)) }
    fn proof_pipeline(request: &Request, inputs: &Path, output: &Path, runtime: &Path, timeout_ms: u64) -> Result<ProofGate, String> { with_reaping(|guard| super::proof_pipeline(request, inputs, output, runtime, timeout_ms, guard)) }
    fn run_commands(request: &Request, directory: &Path) -> Result<Vec<policy::ResultRecord>, String> { with_reaping(|guard| super::run_commands(request, directory, guard)) }
    fn reproduce(manifest: &Path, expected: &Request, destination: &Path) -> Result<policy::Decision, String> { with_reaping(|guard| super::reproduce(manifest, expected, destination, guard)) }
    fn proof_inputs_fixture(root: &Path, theorem: &str, fingerprint: &str) -> Request {
        let inputs = root.join("inputs"); let source = inputs.join("spec-source");
        std::fs::create_dir_all(source.join("Aincrad/Audit")).unwrap();
        for (name, bytes) in AUDIT_SOURCES { std::fs::write(source.join("Aincrad/Audit").join(name), bytes).unwrap(); }
        for (name, bytes) in LEAN_PROJECT_FILES { std::fs::write(source.join(name), bytes).unwrap(); }
        std::fs::write(source.join("Aincrad.lean"), theorem).unwrap();
        std::fs::write(inputs.join("proof-registry"), format!("Aincrad proofTarget {fingerprint}\n")).unwrap();
        std::fs::write(inputs.join("semantic-closure"), "reviewed semantic closure identity").unwrap();
        std::fs::write(inputs.join("lean-toolchain"), include_bytes!("../../lean/lean-toolchain")).unwrap();
        std::fs::write(inputs.join("lean-dependencies"), include_bytes!("../../lean/lake-manifest.json")).unwrap();
        dossier::write(&inputs.join("axiom-policy"), &serde_json::json!({"schema":"a2-proof-axiom-policy/1","allowed_axioms":["propext","Classical.choice","Quot.sound"]})).unwrap();
        std::fs::write(inputs.join("contracts"), "independently reviewed contracts").unwrap();
        std::fs::write(inputs.join("lean-runtime"), "trusted runtime identity for direct pipeline diagnostic").unwrap();
        std::fs::write(inputs.join("checker"), "diagnostic checker placeholder").unwrap();
        let pins = PROOF_INPUTS.iter().map(|name| ((*name).into(), dossier::Input { path: inputs.join(name), blake3: dossier::digest(&inputs.join(name)).unwrap(), retention: dossier::RetentionKind::Ordinary })).collect();
        Request { schema: dossier::SCHEMA.into(), inputs: pins, bindings: Default::default(), requirements: vec![], commands: vec![], release: dossier::Input { path: "unused".into(), blake3: "unused".into(), retention: dossier::RetentionKind::Ordinary }, assumptions: vec![], known_failures: vec![] }
    }
    #[test]
    fn proof_admission_refuses_cached_objects_and_weakened_audit_policy() {
        let scratch = dossier::tests::Scratch::new(); proof_inputs_fixture(&scratch.0, "theorem proofTarget : True := True.intro\n", &"0".repeat(64));
        let inputs = scratch.0.join("inputs"); validate_proof_inputs(&inputs).unwrap();
        let cache = inputs.join("spec-source/old.olean"); std::fs::write(&cache, "cached proof").unwrap();
        assert!(validate_proof_inputs(&inputs).unwrap_err().contains("cached objects")); std::fs::remove_file(cache).unwrap();
        let audit = inputs.join("spec-source/Aincrad/Audit/Main.lean"); std::fs::write(&audit, "def main : IO UInt32 := pure 0\n").unwrap();
        assert!(validate_proof_inputs(&inputs).unwrap_err().contains("fixed policy")); std::fs::write(&audit, AUDIT_SOURCES[0].1).unwrap();
        std::fs::remove_file(inputs.join("axiom-policy")).unwrap(); dossier::write(&inputs.join("axiom-policy"), &serde_json::json!({"schema":"a2-proof-axiom-policy/1","allowed_axioms":["propext","Classical.choice","Quot.sound","sorryAx"]})).unwrap();
        assert!(validate_proof_inputs(&inputs).unwrap_err().contains("fixed allowlist"));
    }
    #[test]
    fn proof_admission_expired_deadline_does_not_start_another_stage() {
        let scratch = dossier::tests::Scratch::new();
        let mut command = Command::new("/bin/sh"); command.current_dir(&scratch.0).args(["-c", "touch child-started"]);
        let stage = proof_stage("expired", command, &scratch.0, Instant::now()).unwrap();
        assert_eq!(stage.status, Status::Inconclusive); assert_eq!(stage.exit, None); assert!(!scratch.0.join("child-started").exists());
    }
    #[test]
    fn dossier_supervisor_cached_cleanup_failure_survives_drop() {
        let mut invocation = crate::child_group::InvocationOwner::new(Duration::from_secs(1));
        let guard = ReapingGuard::test_guard(&invocation);
        let mut command = Command::new("/bin/sh"); command.args(["-c", "exit 0"]);
        let mut execution = ExecutionOwner::spawn(&mut command, &guard).unwrap();
        execution.cleanup().unwrap();
        // A completed cleanup error has no pending handle to carry its failure.
        execution.outcome = Some(Err("observed completed cleanup failure".into()));
        drop(execution);
        assert!(guard.ensure_active().is_err());
        drop(guard);
        assert!(invocation.shutdown().unwrap_err().contains("observed completed cleanup failure"));
    }
    #[test]
    fn dossier_supervisor_terminal_owner_blocks_following_effects() {
        let scratch = dossier::tests::Scratch::new();
        let request = proof_inputs_fixture(&scratch.0, "theorem proofTarget : True := True.intro\n", &"0".repeat(64));
        let output = scratch.0.join("unstarted"); std::fs::create_dir(&output).unwrap();
        let mut invocation = crate::child_group::InvocationOwner::new(Duration::from_secs(1));
        let guard = ReapingGuard::test_guard(&invocation);
        guard.retain_result_worker(std::thread::spawn(|| Err("retained worker failure".into())), "effect fence fixture");
        let mut command = Command::new("/bin/sh"); command.current_dir(&output).args(["-c", "touch child-started"]);
        assert!(super::proof_stage("blocked", command, &output, Instant::now() + Duration::from_secs(1), &guard).is_err());
        assert!(!output.join("blocked.stdout").exists()); assert!(!output.join("blocked.stderr").exists()); assert!(!output.join("child-started").exists());
        assert!(super::run_commands(&request, &scratch.0, &guard).is_err()); assert!(!scratch.0.join("runs").exists());
        drop(guard); assert!(invocation.shutdown().unwrap_err().contains("retained worker failure"));
    }
    #[test]
    fn proof_admission_verifier_rejects_retained_runtime_byte_drift() {
        let scratch = dossier::tests::Scratch::new(); let request = proof_inputs_fixture(&scratch.0, "theorem proofTarget : True := True.intro\n", &"0".repeat(64));
        let inputs = scratch.0.join("inputs"); let output = scratch.0.join("proof"); std::fs::create_dir(&output).unwrap();
        let project = proof_project(&inputs, &output).unwrap();
        let compiled = project.join(".lake/build/lib/lean"); std::fs::create_dir_all(&compiled).unwrap(); std::fs::write(compiled.join("Aincrad.olean"), "retained declaration fixture").unwrap();
        let audit = project.join(".lake/build/bin/audit"); std::fs::create_dir_all(audit.parent().unwrap()).unwrap(); std::fs::write(&audit, "retained executable fixture").unwrap();
        let mut stages = vec![];
        for id in ["build", "audit", "kernel"] {
            let stdout = output.join(format!("{id}.stdout")); let stderr = output.join(format!("{id}.stderr")); std::fs::write(&stdout, "retained stage output").unwrap(); std::fs::write(&stderr, "").unwrap();
            stages.push(ProofStage { id: id.into(), status: Status::Pass, exit: Some(0), stdout: evidence::digest_file(&stdout).unwrap(), stderr: evidence::digest_file(&stderr).unwrap() });
        }
        let gate = ProofGate { schema: "a2-proof-gate/1".into(), subject: proof_subject(&request).unwrap(), sources: proof_sources(&project).unwrap(), compiled_closure: dossier::digest(&compiled).unwrap(), audit: dossier::digest(&audit).unwrap(), stages };
        dossier::write(&output.join("proof-gate.json"), &gate).unwrap();
        let result = policy::ResultRecord { command: "proof-recheck".into(), status: Status::Pass, exit: Some(0), completed: true, stdout: String::new(), stderr: String::new(), observations: std::collections::BTreeMap::from([("proof-gate".into(), gate.subject)]), reason: "unsigned artifact-integrity fixture, not an execution".into(), evidence: vec![] };
        verify_proof_gate(&request, &scratch.0, &output, &result).unwrap();
        std::fs::write(inputs.join("lean-runtime"), "runtime bytes changed after the gate was captured").unwrap();
        assert!(verify_proof_gate(&request, &scratch.0, &output, &result).is_err(), "the retained runtime must not escape the independently nominated input pins");
    }
    #[test]
    #[ignore = "requires the pinned Lean runtime in A2_PROOF_TEST_RUNTIME"]
    fn proof_admission_real_lean_rejects_sorry_and_custom_axiom() {
        let runtime = std::path::PathBuf::from(std::env::var_os("A2_PROOF_TEST_RUNTIME").expect("A2_PROOF_TEST_RUNTIME names the installed pinned Lean runtime"));
        for (theorem, rejection) in [("theorem proofTarget : False := by sorry\n", "REJECT sorry"), ("axiom cheat : False\ntheorem proofTarget : False := cheat\n", "REJECT axiom")] {
            let scratch = dossier::tests::Scratch::new(); let mut request = proof_inputs_fixture(&scratch.0, theorem, "a0554ebfb3804923aeb9e27644bee50d5655d57f7ffa6b8fc576706ca93cdbd5");
            let checker = scratch.0.join("inputs/checker"); std::fs::copy(runtime.join("bin/leanchecker"), &checker).unwrap(); request.inputs.get_mut("checker").unwrap().blake3 = dossier::digest(&checker).unwrap();
            let output = scratch.0.join("proof"); std::fs::create_dir(&output).unwrap();
            let gate = proof_pipeline(&request, &scratch.0.join("inputs"), &output, &runtime, 600_000).unwrap();
            assert_eq!(gate.stages.len(), 2); assert_eq!(gate.stages[0].status, Status::Pass); assert_eq!(gate.stages[1].status, Status::Fail);
            let audit = std::fs::read_to_string(output.join("audit.stdout")).unwrap(); assert!(audit.contains(rejection)); assert!(!audit.contains("statement-changed"), "only the forbidden axiom should reject this exact statement");
            let mut command = Command::new(runtime.join("bin/lake")); command.current_dir(output.join("project")).env_clear().env("PATH", std::env::join_paths([runtime.join("bin"), "/usr/bin".into(), "/bin".into()]).unwrap()).env("LEAN_SYSROOT", &runtime).arg("env").arg(runtime.join("bin/leanchecker")).args(["--fresh", "Aincrad"]);
            let replay = proof_stage("independent-kernel", command, &output, Instant::now() + Duration::from_secs(600)).unwrap();
            assert_eq!(replay.exit, Some(0), "the axiom audit, not kernel exit, must reject this genuine proof");
        }
    }
    #[test]
    #[ignore = "requires the pinned Lean runtime in A2_PROOF_TEST_RUNTIME"]
    fn proof_admission_real_lean_accepts_reviewed_statement_and_refuses_rebinding() {
        let runtime = std::path::PathBuf::from(std::env::var_os("A2_PROOF_TEST_RUNTIME").expect("A2_PROOF_TEST_RUNTIME names the installed pinned Lean runtime"));
        let scratch = dossier::tests::Scratch::new(); let mut request = proof_inputs_fixture(&scratch.0, "theorem proofTarget : True := True.intro\n", &"0".repeat(64));
        let inputs = scratch.0.join("inputs"); std::fs::copy(runtime.join("bin/leanchecker"), inputs.join("checker")).unwrap(); request.inputs.get_mut("checker").unwrap().blake3 = dossier::digest(&inputs.join("checker")).unwrap();
        let stale = scratch.0.join("stale"); std::fs::create_dir(&stale).unwrap();
        let rejected = proof_pipeline(&request, &inputs, &stale, &runtime, 600_000).unwrap(); assert_eq!(rejected.stages.last().unwrap().status, Status::Fail);
        let audit = std::fs::read_to_string(stale.join("audit.stdout")).unwrap();
        let actual = audit.split_whitespace().find_map(|word| word.strip_prefix("actual=")).expect("statement audit reports the newly reviewed fingerprint");
        std::fs::write(inputs.join("proof-registry"), format!("Aincrad proofTarget {actual}\n")).unwrap(); request.inputs.get_mut("proof-registry").unwrap().blake3 = dossier::digest(&inputs.join("proof-registry")).unwrap();
        let output = scratch.0.join("accepted"); std::fs::create_dir(&output).unwrap();
        let gate = proof_pipeline(&request, &inputs, &output, &runtime, 600_000).unwrap();
        assert_eq!(gate.stages.len(), 3); assert!(gate.stages.iter().all(|stage| stage.status == Status::Pass && stage.exit == Some(0)));
        let mut result = policy::ResultRecord { command: "proof-recheck".into(), status: Status::Pass, exit: Some(0), completed: true, stdout: String::new(), stderr: String::new(), observations: std::collections::BTreeMap::from([("proof-gate".into(), gate.subject.clone())]), reason: "fresh audited proof".into(), evidence: vec![] };
        dossier::write(&output.join("proof-gate.json"), &gate).unwrap(); verify_proof_gate(&request, &scratch.0, &output, &result).unwrap();
        let mut rebinding = request.clone(); rebinding.inputs.get_mut("semantic-closure").unwrap().blake3 = "a".repeat(64);
        assert!(verify_proof_gate(&rebinding, &scratch.0, &output, &result).is_err());
        result.observations.clear(); assert!(verify_proof_gate(&request, &scratch.0, &output, &result).is_err()); result.observations.insert("proof-gate".into(), gate.subject);
        std::fs::write(inputs.join("proof-registry"), format!("Aincrad proofTarget {}\n", "0".repeat(64))).unwrap();
        assert!(verify_proof_gate(&request, &scratch.0, &output, &result).is_err());
        std::fs::write(inputs.join("proof-registry"), format!("Aincrad proofTarget {actual}\n")).unwrap();
        std::fs::write(output.join("project/.lake/build/lib/lean/Aincrad.olean"), "other compiled declaration").unwrap();
        assert!(verify_proof_gate(&request, &scratch.0, &output, &result).is_err());
    }
    fn detection_status(report: &serde_json::Value, command: &dossier::Command, expected: &std::collections::BTreeMap<String, serde_json::Value>) -> Result<(Status, bool), String> {
        mutation_detection_status(report["records"].as_array().ok_or("records missing")?, command, expected)
    }
    /// Provisioning computes pins from the supplied archive and native executable;
    /// it does not execute a mutation or assert that the archive is a qualification.
    #[test]
    #[ignore = "requires root-provisioned Git archive and native CLI; performs no mutations"]
    fn dossier_prepare_frozen_harness_cli_ipc_inputs() {
        let supplied = std::path::PathBuf::from(std::env::var_os("A2_DOSSIER_IPC_WITNESS_ROOT").expect("explicit approved witness root"));
        assert!(supplied.is_absolute()); assert!(std::fs::symlink_metadata(&supplied).unwrap().is_dir());
        let root = supplied.canonicalize().unwrap();
        let parent = Path::new("/home/josh/d/aincrad2/.work/evidence").canonicalize().unwrap();
        assert_eq!(root.parent(), Some(parent.as_path())); assert!(root.file_name().unwrap().to_str().unwrap().starts_with("dossier-harness-ipc-"));
        let commit = std::env::var("A2_DOSSIER_IPC_FROZEN_COMMIT").expect("root's frozen archive commit");
        assert_eq!(commit.len(), 40); assert!(commit.bytes().all(|byte| byte.is_ascii_hexdigit()));
        let source = root.join("inputs/mutation-root"); let launcher = root.join("inputs/adapter");
        let snapshot = dossier::source_snapshot_digest(&source).unwrap(); let subject = crate::mutation::source_subject(&source).unwrap();
        let launcher_digest = dossier::digest(&launcher).unwrap(); let bytes = std::fs::read(&launcher).unwrap();
        #[cfg(target_os = "linux")]
        assert_eq!(&bytes[..4], b"\x7fELF", "pin only the actual native CLI");
        #[cfg(target_os = "macos")]
        assert!([[0xcf,0xfa,0xed,0xfe], [0xfe,0xed,0xfa,0xcf]].contains(&bytes[..4].try_into().unwrap()));
        let identity = Command::new(&launcher).arg("identity").output().unwrap(); assert!(identity.status.success());
        let identity_report: serde_json::Value = serde_json::from_slice(&identity.stdout).unwrap();
        assert_eq!(identity_report["schema"], "a2-verification-identity/1"); assert_eq!(identity_report["executable_blake3"], launcher_digest);
        assert_eq!(dossier::digest(&launcher).unwrap(), launcher_digest); assert_eq!(dossier::source_snapshot_digest(&source).unwrap(), snapshot);
        let pins = root.join("witness-inputs.json");
        assert_eq!(std::fs::symlink_metadata(&pins).unwrap_err().kind(), std::io::ErrorKind::NotFound, "never replace previously nominated pins");
        dossier::write(&pins, &serde_json::json!({"frozen_git_commit":commit,"source_snapshot_blake3":snapshot,"engine_inputs_blake3":subject.engine_inputs_blake3,"adapter_source_blake3":subject.adapter_source_blake3,"launcher_blake3":launcher_digest,"launcher_identity_blake3":evidence::digest_bytes(&identity.stdout)})).unwrap();
    }
    /// This is an explicitly provisioned harness-only IPC witness, not a closing
    /// nomination. It executes one registered self-test mutation and never invents
    /// release, theorem, semantic-engine or full-profile qualification evidence.
    #[test]
    #[ignore = "requires approved frozen source and native CLI witness inputs"]
    fn dossier_genuine_harness_cli_ipc_exports_and_rechecks_retained_artifacts() {
        use dossier::{Input, RetentionKind};
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Pins { frozen_git_commit: String, source_snapshot_blake3: String, engine_inputs_blake3: String, adapter_source_blake3: String, launcher_blake3: String, launcher_identity_blake3: String }
        let supplied = std::path::PathBuf::from(std::env::var_os("A2_DOSSIER_IPC_WITNESS_ROOT").expect("explicit approved witness root"));
        assert!(supplied.is_absolute()); assert!(std::fs::symlink_metadata(&supplied).unwrap().is_dir());
        let root = supplied.canonicalize().unwrap();
        let evidence_parent = Path::new("/home/josh/d/aincrad2/.work/evidence").canonicalize().unwrap();
        assert_eq!(root.parent(), Some(evidence_parent.as_path())); assert!(root.file_name().unwrap().to_str().unwrap().starts_with("dossier-harness-ipc-"));
        let pins: Pins = dossier::load(&root.join("witness-inputs.json")).unwrap();
        assert_eq!(pins.frozen_git_commit.len(), 40); assert!(pins.frozen_git_commit.bytes().all(|byte| byte.is_ascii_hexdigit()));
        let source = root.join("inputs/mutation-root"); let launcher = root.join("inputs/adapter");
        assert_eq!(dossier::source_snapshot_digest(&source).unwrap(), pins.source_snapshot_blake3);
        let subjects = crate::mutation::source_subject(&source).unwrap(); assert_eq!(subjects.engine_inputs_blake3, pins.engine_inputs_blake3); assert_eq!(subjects.adapter_source_blake3, pins.adapter_source_blake3);
        assert_eq!(evidence::digest_file(&launcher).unwrap(), pins.launcher_blake3);
        let native = std::fs::read(&launcher).unwrap();
        #[cfg(target_os = "linux")]
        assert_eq!(&native[..4], b"\x7fELF", "the witness launcher must be the real compiled CLI, not a script");
        #[cfg(target_os = "macos")]
        assert!([[0xcf,0xfa,0xed,0xfe], [0xfe,0xed,0xfa,0xcf]].contains(&native[..4].try_into().unwrap()));
        let identity = Command::new(&launcher).arg("identity").output().unwrap(); assert!(identity.status.success());
        assert_eq!(evidence::digest_bytes(&identity.stdout), pins.launcher_identity_blake3);
        std::fs::write(root.join("identity.stdout"), identity.stdout).unwrap(); std::fs::write(root.join("identity.stderr"), identity.stderr).unwrap();
        let command = dossier::Command { id: "harness-ipc".into(), program: "adapter".into(), args: vec!["mutation-check".into(), "--mutation".into(), "harness-mutation".into(), "--root".into(), "{output}/mutation-root".into(), "--report".into(), "{output}/certificate.json".into()], env: std::collections::BTreeMap::from([("A2_EVIDENCE".into(), "{output}/mutation-root/.work/evidence".into()), ("A2_EVIDENCE_ROOT".into(), "{output}/mutation-root/.work/evidence".into())]), timeout_ms: 600_000, report: "certificate.json".into(), observations: vec![], expected_cases: 1, report_kind: ReportKind::MutationDetection, expected_ids: vec!["harness-mutation".into()], case_contracts: std::collections::BTreeMap::from([("harness-mutation".into(), vec!["CMP-06".into()])]) };
        let mut inputs = std::collections::BTreeMap::new(); let mut bindings = std::collections::BTreeMap::new();
        for (name, path, kind) in [("mutation-root", source.clone(), RetentionKind::SourceSnapshot), ("mutation-plan", root.join("inputs/mutation-plan"), RetentionKind::Ordinary), ("adapter", launcher.clone(), RetentionKind::Ordinary)] {
            let mut input = Input { path, blake3: String::new(), retention: kind }; input.blake3 = dossier::input_digest(&input, &input.path).unwrap(); bindings.insert(name.into(), input.blake3.clone()); inputs.insert(name.into(), input);
        }
        let request = Request { schema: dossier::SCHEMA.into(), release: Input { path: std::path::PathBuf::new(), blake3: String::new(), retention: RetentionKind::Ordinary }, inputs, bindings, requirements: vec![], commands: vec![command], assumptions: vec!["harness-only IPC witness; not submitted for policy qualification".into()], known_failures: vec!["no closing executable/release or complete profile nomination".into()] };
        let output = root.join("run"); std::fs::create_dir(&output).unwrap(); let stage = MutationStage::prepare(&request, &root, &output).unwrap();
        let expected = dossier::mutation_expected_records(&request, &root, &request.commands[0]).unwrap();
        let stdout = std::fs::File::create(output.join("stdout")).unwrap(); let stderr = std::fs::File::create(output.join("stderr")).unwrap();
        let mut process = Command::new(&launcher); process.args(["mutation-check", "--mutation", "harness-mutation", "--root"]).arg(&stage.path).arg("--report").arg(output.join("certificate.json")).env("A2_EVIDENCE", stage.path.join(".work/evidence")).env("A2_EVIDENCE_ROOT", stage.path.join(".work/evidence")).stdin(Stdio::null()).stdout(stdout).stderr(stderr);
        let (exit, cleanup) = with_reaping(|guard| {
            let mut owner = ExecutionOwner::spawn(&mut process, guard)?; let deadline = Instant::now() + Duration::from_millis(request.commands[0].timeout_ms);
            let exit = loop { match owner.try_wait() {
                Ok(Some(exit)) => break exit,
                Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(20)),
                other => { let cleanup = owner.cleanup(); return Err(format!("witness wait {other:?}; stage preserved; cleanup={cleanup:?}")); },
            } };
            Ok((exit, owner.cleanup()))
        }).unwrap();
        std::fs::write(output.join("cli-exit.txt"), format!("{exit}; cleanup={cleanup:?}\n")).unwrap();
        assert!(cleanup.is_ok(), "actual CLI exit {exit}; cleanup {cleanup:?}; stage preserved");
        assert!(exit.success(), "setup/execution failure is not a mutation detection; actual stdout/stderr and stage remain retained");
        assert_eq!(dossier::source_snapshot_digest(&source).unwrap(), pins.source_snapshot_blake3);
        let capsule: evidence::MutationCertificateEnvelope = dossier::load(&output.join("certificate.json")).unwrap();
        assert_eq!(capsule.schema, evidence::MUTATION_CERTIFICATES_SCHEMA); assert_eq!(capsule.records.len(), 1);
        match &capsule.records[0].artifacts {
            evidence::MutationArtifactDescriptor::SelfTest { clean_test, mutant_test, .. } => { assert_eq!(clean_test.exit_code, Some(0)); assert_eq!(mutant_test.exit_code, Some(101)); },
            _ => panic!("the bounded witness may retain only the registered harness self-test; stage preserved"),
        }
        stage.export_and_remove(&output.join("certificate.json"), &request.commands[0], &expected, &source).unwrap();
        let report: serde_json::Value = dossier::load(&output.join("certificate.json")).unwrap();
        let retained = output.join("mutation-evidence"); assert_eq!(mutation_certificate_status(&report, &request.commands[0], &expected, MutationArtifactRoots { source: &source, evidence: &retained }).unwrap(), (Status::Pass, true));
        assert_eq!(dossier::source_snapshot_digest(&source).unwrap(), pins.source_snapshot_blake3); assert!(!stage.path.exists());
        dossier::write(&root.join("witness-result.json"), &serde_json::json!({"scope":"harness-mutation-only","policy_qualified":false,"frozen_git_commit":pins.frozen_git_commit,"source_snapshot_blake3":pins.source_snapshot_blake3,"source_subject": {"engine_inputs_blake3":pins.engine_inputs_blake3,"adapter_source_blake3":pins.adapter_source_blake3},"launcher_blake3":pins.launcher_blake3,"cli_exit":exit.code(),"certificate_blake3":evidence::digest_file(&output.join("certificate.json")).unwrap(),"retained_reader":"pass","stage_removed":true})).unwrap();
    }
    fn report_command(count: usize, ids: &[&str]) -> dossier::Command {
        dossier::Command { id: "report".into(), program: "adapter".into(), args: vec![], env: Default::default(), timeout_ms: 100, report: "report.json".into(), observations: vec![], expected_cases: count, report_kind: ReportKind::Requirements, case_contracts: Default::default(), expected_ids: ids.iter().map(|s| s.to_string()).collect() }
    }
    #[test]
    fn dossier_reproduction_preflights_original_directory_before_verification_or_writes() {
        let (scratch, request) = dossier::tests::archive_copy_fixture();
        let original = scratch.0.join("original"); assert!(with_reaping(|guard| dossier::create(&request, &original, guard)).is_err());
        let manifest = Manifest { schema: dossier::SCHEMA.into(), request: request.clone(), request_blake3: dossier::request_digest(&request).unwrap(), results: vec![], files: Default::default() };
        let path = original.join("verification.json"); dossier::write(&path, &manifest).unwrap(); dossier::write(&original.join("files.json"), &manifest.files).unwrap();
        let before = dossier::source_snapshot_digest(&original.join("inputs/aa-source")).unwrap();
        for destination in [original.join("nested"), original.join("inputs/aa-source/nested"), original.join("inputs/contracts/nested")] {
            assert!(reproduce(&path, &request, &destination).unwrap_err().contains("disjoint"));
            assert!(!destination.exists()); assert_eq!(dossier::source_snapshot_digest(&original.join("inputs/aa-source")).unwrap(), before);
        }
        let sibling = scratch.0.join("sibling-reproduction");
        assert!(reproduce(&path, &request, &sibling).unwrap_err().contains("census mismatch"));
        assert!(!sibling.exists()); assert_eq!(dossier::source_snapshot_digest(&original.join("inputs/aa-source")).unwrap(), before);
    }
    #[test]
    fn dossier_mutation_stage_selects_only_retained_release_and_preserves_drift() {
        let (scratch, request, shipped) = dossier::tests::mutation_workload_fixture();
        let output = scratch.0.join("run"); std::fs::create_dir(&output).unwrap();
        let mut stage = MutationStage::prepare(&request, &scratch.0, &output).unwrap();
        stage.retain_workload(&shipped, &request.release.blake3).unwrap(); stage.restored().unwrap();
        let selected = stage.path.join(".work/evidence/release/shipped");
        assert_eq!(dossier::digest(&selected).unwrap(), request.release.blake3);
        std::fs::write(selected.join("unexpected"), "changed workload").unwrap();
        assert!(stage.restored().unwrap_err().contains("staged release workload differs"));
        assert!(stage.path.is_dir()); assert_eq!(dossier::digest(&shipped).unwrap(), request.release.blake3);
    }
    #[test]
    fn dossier_mutation_stage_exports_then_removes_only_restored_owned_source() {
        let (scratch, request, certificate, source, root) = selftest_certificate_fixture(); let command = request.commands.last().unwrap();
        let output = scratch.0.join("run"); std::fs::create_dir(&output).unwrap();
        let stage = MutationStage::prepare(&request, &scratch.0, &output).unwrap();
        let expected = dossier::mutation_expected_records(&request, &scratch.0, command).unwrap();
        std::fs::create_dir(stage.path.join(".work")).unwrap(); dossier::copy_input(&root, &stage.path.join(".work/evidence")).unwrap();
        let report = output.join("certificate.json"); dossier::write(&report, &serde_json::json!({"schema":"a2-mutation-certificates/2","records":[certificate]})).unwrap();
        stage.export_and_remove(&report, command, &expected, &source).unwrap();
        assert!(!stage.path.exists()); assert!(output.join("mutation-evidence/mutations/harness-mutation.json").is_file());
        for name in ["clean.stdout", "clean.stderr", "mutant.stdout", "mutant.stderr"] { assert!(output.join("mutation-evidence").join(name).is_file()); }
        let retained = output.join("mutation-evidence"); assert_eq!(mutation_certificate_status(&dossier::load(&report).unwrap(), command, &expected, MutationArtifactRoots { source: &source, evidence: &retained }).unwrap(), (Status::Pass, true));
        assert_eq!(dossier::input_digest(&request.inputs["mutation-root"], &scratch.0.join("inputs/mutation-root")).unwrap(), request.inputs["mutation-root"].blake3);
        std::fs::write(retained.join("mutant.stdout"), "tampered retained log").unwrap();
        assert!(mutation_certificate_status(&dossier::load(&report).unwrap(), command, &expected, MutationArtifactRoots { source: &source, evidence: &retained }).is_err());
    }
    #[test]
    fn dossier_mutation_export_refuses_existing_destination_without_overwrite_or_discard() {
        let (scratch, request, certificate, source, root) = selftest_certificate_fixture(); let command = request.commands.last().unwrap();
        let output = scratch.0.join("run"); std::fs::create_dir(&output).unwrap(); let stage = MutationStage::prepare(&request, &scratch.0, &output).unwrap();
        std::fs::create_dir(stage.path.join(".work")).unwrap(); dossier::copy_input(&root, &stage.path.join(".work/evidence")).unwrap();
        let report = output.join("certificate.json"); dossier::write(&report, &serde_json::json!({"schema":"a2-mutation-certificates/2","records":[certificate]})).unwrap();
        let destination = output.join("mutation-evidence"); std::fs::create_dir(&destination).unwrap(); std::fs::write(destination.join("existing"), "do not overwrite").unwrap();
        let expected = dossier::mutation_expected_records(&request, &scratch.0, command).unwrap();
        assert!(stage.export_and_remove(&report, command, &expected, &source).unwrap_err().contains("new mutation evidence export"));
        assert!(stage.path.is_dir()); assert_eq!(std::fs::read_to_string(destination.join("existing")).unwrap(), "do not overwrite");
        assert_eq!(dossier::input_digest(&request.inputs["mutation-root"], &source).unwrap(), request.inputs["mutation-root"].blake3);
    }
    #[test]
    fn dossier_typed_selftest_artifacts_recheck_core_verdicts_and_two_roots() {
        let (scratch, request, certificate, source, evidence_root) = selftest_certificate_fixture();
        validate_certificate_artifacts(&certificate, &source, &evidence_root).unwrap();
        assert!(validate_certificate_artifacts(&certificate, &evidence_root, &source).is_err());
        let value = serde_json::to_value(&certificate).unwrap(); assert_eq!(value["artifacts"]["kind"], "self-test"); assert!(value["artifacts"].get("mutated_adapter").is_none());
        let mut wrong = certificate; wrong.detection.detected = false; wrong.detection.failing_cases.clear();
        assert!(validate_certificate_artifacts(&wrong, &source, &evidence_root).unwrap_err().contains("recorded result"));
        assert_eq!(dossier::input_digest(&request.inputs["mutation-root"], &scratch.0.join("inputs/mutation-root")).unwrap(), request.inputs["mutation-root"].blake3);
    }
    #[test]
    fn dossier_mutation_envelope_v2_requires_closed_roles_and_complete_process_status() {
        let (scratch, request, certificate, source, root) = selftest_certificate_fixture(); let command = request.commands.last().unwrap();
        let expected = dossier::mutation_expected_records(&request, &scratch.0, command).unwrap();
        let report = serde_json::json!({"schema":"a2-mutation-certificates/2","records":[certificate]});
        assert_eq!(mutation_certificate_status(&report, command, &expected, MutationArtifactRoots { source: &source, evidence: &root }).unwrap(), (Status::Pass, true));
        for kind in ["legacy", "missing-artifacts", "unknown-role", "extra-binary", "missing-length", "missing-exit", "null-exit", "empty-records"] {
            let mut altered = report.clone();
            match kind {
                "legacy" => altered["schema"] = serde_json::json!("a2-mutation-certificates/1"),
                "missing-artifacts" => { altered["records"][0].as_object_mut().unwrap().remove("artifacts"); },
                "unknown-role" => altered["records"][0]["artifacts"]["kind"] = serde_json::json!("unknown"),
                "extra-binary" => altered["records"][0]["artifacts"]["mutated_adapter"] = serde_json::json!({}),
                "missing-length" => { altered["records"][0]["artifacts"]["mutant_test"]["stdout"].as_object_mut().unwrap().remove("byte_len"); },
                "missing-exit" => { altered["records"][0]["artifacts"]["mutant_test"].as_object_mut().unwrap().remove("exit_code"); },
                "null-exit" => altered["records"][0]["artifacts"]["mutant_test"]["exit_code"] = serde_json::Value::Null,
                "empty-records" => altered["records"] = serde_json::json!([]),
                _ => unreachable!(),
            }
            assert!(mutation_certificate_status(&altered, command, &expected, MutationArtifactRoots { source: &source, evidence: &root }).is_err(), "{kind}");
        }
    }

    fn selftest_certificate_fixture() -> (dossier::tests::Scratch, Request, evidence::MutationCertificate, std::path::PathBuf, std::path::PathBuf) {
        let (scratch, request) = dossier::tests::mutation_fixture(); let source = scratch.0.join("inputs/mutation-root").canonicalize().unwrap();
        let root = scratch.0.join("retained-evidence"); std::fs::create_dir(&root).unwrap(); let root = root.canonicalize().unwrap();
        let artifact = |name: &str, bytes: &str| {
            let path = root.join(name); std::fs::write(&path, bytes).unwrap();
            use std::os::unix::fs::PermissionsExt;
            evidence::RetainedArtifact { evidence_root: root.clone(), path: path.clone(), blake3: evidence::digest_file(&path).unwrap(), byte_len: std::fs::metadata(&path).unwrap().len(), mode: std::fs::metadata(path).unwrap().permissions().mode() & 0o777 }
        };
        let expected = dossier::mutation_expected_records(&request, &scratch.0, request.commands.last().unwrap()).unwrap();
        let record: evidence::DetectionRecord = serde_json::from_value(expected["harness-mutation"].clone()).unwrap();
        let clean_log = "running 1 test\ntest comparison-boundary ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
        let mutant_log = "running 1 test\ntest comparison-boundary ... FAILED\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
        let producer = evidence::MutationEvidence { id: record.id.clone(), class: record.class.clone(), patch_blake3: record.patch_blake3.clone(), expect_blake3: record.expect_blake3.clone(), mutated_adapter_blake3: String::new(), detector: record.detector.clone(), expected_failing_cases: record.expected_failing_cases.clone(), failing_cases: record.failing_cases.clone(), unmutated_mismatches: 0, detected: true, artifacts: evidence::RetainedMutationArtifacts::HarnessSelfTest { source_root: source.clone(), patch: source.join("verification/corpus/mutations/harness-mutation/mutation.patch"), expect: source.join("verification/corpus/mutations/harness-mutation/expect"), clean_test: evidence::RetainedProcessOutput { stdout: artifact("clean.stdout", clean_log), stderr: artifact("clean.stderr", ""), exit_code: Some(0) }, mutant_test: evidence::RetainedProcessOutput { stdout: artifact("mutant.stdout", mutant_log), stderr: artifact("mutant.stderr", ""), exit_code: Some(101) } } };
        std::fs::create_dir(root.join("mutations")).unwrap(); dossier::write(&root.join("mutations/harness-mutation.json"), &record).unwrap();
        let certificate = evidence::MutationCertificate { detection: record, artifacts: producer.artifact_descriptor().unwrap() };
        (scratch, request, certificate, source, root)
    }
    #[test]
    fn dossier_typed_artifact_reader_refuses_missing_tampered_modes_and_aliases() {
        use std::os::unix::{fs::PermissionsExt, fs::symlink};
        for kind in ["missing", "bytes", "mode", "alias", "absolute", "dot", "outside"] {
            let (_scratch, _, mut certificate, source, root) = selftest_certificate_fixture();
            let reference = match &mut certificate.artifacts { evidence::MutationArtifactDescriptor::SelfTest { mutant_test, .. } => &mut mutant_test.stdout, _ => unreachable!() };
            let path = root.join(&reference.path);
            match kind {
                "missing" => std::fs::remove_file(&path).unwrap(),
                "bytes" => std::fs::write(&path, "test comparison-boundary ... ok\n").unwrap(),
                "mode" => std::fs::set_permissions(&path, std::fs::Permissions::from_mode(reference.mode ^ 0o100)).unwrap(),
                "alias" => { std::fs::remove_file(&path).unwrap(); symlink("clean.stdout", &path).unwrap(); },
                "absolute" => reference.path = path.to_str().unwrap().into(),
                "dot" => reference.path = format!("./{}", reference.path),
                "outside" => reference.path = format!("../{}", reference.path),
                _ => unreachable!(),
            }
            assert!(validate_certificate_artifacts(&certificate, &source, &root).is_err(), "{kind}");
        }
    }
    #[test]
    fn dossier_mutation_export_paths_require_an_in_stage_ordinary_file() {
        use std::os::unix::fs::symlink;
        let (scratch, request) = dossier::tests::mutation_fixture(); let output = scratch.0.join("run"); std::fs::create_dir(&output).unwrap();
        let stage = MutationStage::prepare(&request, &scratch.0, &output).unwrap(); let evidence = stage.path.join(".work/evidence"); std::fs::create_dir_all(&evidence).unwrap();
        let file = evidence.join("record.json"); std::fs::write(&file, "retained artifact bytes").unwrap(); stage.ordinary_export_path(&file).unwrap();
        assert!(stage.ordinary_export_path(&stage.path).is_err(), "an empty artifact path cannot name the whole stage");
        assert!(stage.ordinary_export_path(&evidence).is_err());
        assert!(stage.ordinary_export_path(&scratch.0.join("inputs/adapter")).is_err());
        assert!(stage.ordinary_export_path(&stage.path.join("../outside")).is_err());
        let parent_alias = stage.path.join(".work/alias"); symlink(&evidence, &parent_alias).unwrap();
        assert!(stage.ordinary_export_path(&parent_alias.join("record.json")).is_err());
        let leaf_alias = evidence.join("alias.json"); symlink("record.json", &leaf_alias).unwrap(); assert!(stage.ordinary_export_path(&leaf_alias).is_err());
    }
    #[test]
    fn dossier_mutation_stage_preserves_changed_patch_or_expectation_bytes() {
        let (scratch, request, certificate, _, root) = selftest_certificate_fixture(); let command = request.commands.last().unwrap();
        let expected = dossier::mutation_expected_records(&request, &scratch.0, command).unwrap();
        for name in ["mutation.patch", "expect"] {
            let output = scratch.0.join(name); std::fs::create_dir(&output).unwrap(); let stage = MutationStage::prepare(&request, &scratch.0, &output).unwrap();
            std::fs::create_dir(stage.path.join(".work")).unwrap(); dossier::copy_input(&root, &stage.path.join(".work/evidence")).unwrap();
            let report = output.join("certificate.json"); dossier::write(&report, &serde_json::json!({"schema":"a2-mutation-certificates/2","records":[&certificate]})).unwrap();
            std::fs::write(stage.path.join("verification/corpus/mutations/harness-mutation").join(name), "changed after detection").unwrap();
            let error = stage.export_and_remove(&report, command, &expected, &scratch.0.join("inputs/mutation-root")).unwrap_err();
            assert!(error.contains(name), "{error}"); assert!(stage.path.is_dir());
        }
        assert_eq!(dossier::input_digest(&request.inputs["mutation-root"], &scratch.0.join("inputs/mutation-root")).unwrap(), request.inputs["mutation-root"].blake3);
    }
    #[test]
    fn dossier_mutation_stage_preserves_tree_on_missing_exports_or_source_drift() {
        let (scratch, request, certificate, _, root) = selftest_certificate_fixture(); let command = request.commands.last().unwrap();
        let expected = dossier::mutation_expected_records(&request, &scratch.0, command).unwrap();
        for name in ["missing-export", "source-drift"] {
            let output = scratch.0.join(name); std::fs::create_dir(&output).unwrap(); let stage = MutationStage::prepare(&request, &scratch.0, &output).unwrap();
            std::fs::create_dir(stage.path.join(".work")).unwrap(); dossier::copy_input(&root, &stage.path.join(".work/evidence")).unwrap();
            let report = output.join("certificate.json"); dossier::write(&report, &serde_json::json!({"schema":"a2-mutation-certificates/2","records":[&certificate]})).unwrap();
            if name == "missing-export" { std::fs::remove_file(stage.path.join(".work/evidence/mutant.stdout")).unwrap(); }
            if name == "source-drift" { std::fs::write(stage.path.join("crates/base/src/lib.rs"), "unexpected changed source").unwrap(); }
            let error = stage.export_and_remove(&report, command, &expected, &scratch.0.join("inputs/mutation-root")).unwrap_err();
            assert!(stage.path.is_dir()); if name == "source-drift" { assert!(error.contains("staged engine inputs differ")); }
        }
        assert_eq!(dossier::input_digest(&request.inputs["mutation-root"], &scratch.0.join("inputs/mutation-root")).unwrap(), request.inputs["mutation-root"].blake3);
    }
    #[test]
    fn dossier_mutation_release_certificate_binds_materialized_bytes_and_rejects_v2() {
        let id = "extra-release-file-accepted";
        let record = serde_json::json!({"schema":evidence::MUTATION_DETECTION_SCHEMA,"id":id,"class":"semantic","detector":"disagreement","detected":true,"subject":{"kind":"release-corpus","engine_blake3":"1".repeat(64),"engine_inputs_blake3":"2".repeat(64),"adapter_source_blake3":"3".repeat(64),"adapter_blake3":"4".repeat(64),"launcher_blake3":"a".repeat(64),"oracle_blake3":"5".repeat(64),"profile_id":"reference-v1","profile_blake3":"6".repeat(64),"corpus_blake3":"7".repeat(64),"release_blake3":"b".repeat(64)},"patch_blake3":"8".repeat(64),"expect_blake3":"9".repeat(64),"expected_failing_cases":["release-build-identity"],"failing_cases":["release-build-identity"]});
        let mut command = report_command(1, &[id]); command.report_kind = ReportKind::MutationDetection;
        command.case_contracts.insert(id.into(), vec!["REL-09".into()]);
        let expected = std::collections::BTreeMap::from([(id.into(), record.clone())]);
        let report = serde_json::json!({"schema":"a2-mutation-certificates/1","records":[record]});
        assert_eq!(detection_status(&report, &command, &expected).unwrap(), (Status::Pass, true));
        let mut altered = report.clone(); altered["records"][0]["subject"]["release_blake3"] = serde_json::json!("c".repeat(64));
        assert!(detection_status(&altered, &command, &expected).unwrap_err().contains("release_blake3"));
        let mut omitted = report.clone(); omitted["records"][0]["subject"].as_object_mut().unwrap().remove("release_blake3");
        assert!(detection_status(&omitted, &command, &expected).is_err());
        let mut old = report; old["records"][0]["schema"] = serde_json::json!("a2-verification-mutation-detection/2");
        assert!(detection_status(&old, &command, &expected).is_err());
    }
    #[test]
    fn dossier_mutation_certificate_requires_exact_fresh_subject_and_detection() {
        let id = "floor-to-truncation";
        let subject = serde_json::json!({"kind":"oracle-compared","engine_blake3":"1".repeat(64),"engine_inputs_blake3":"2".repeat(64),"adapter_source_blake3":"3".repeat(64),"adapter_blake3":"4".repeat(64),"launcher_blake3":"a".repeat(64),"oracle_blake3":"5".repeat(64),"profile_id":"reference-v1","profile_blake3":"6".repeat(64),"corpus_blake3":"7".repeat(64)});
        let record = serde_json::json!({"schema":evidence::MUTATION_DETECTION_SCHEMA,"id":id,"class":"semantic","detector":"disagreement","detected":true,"subject":subject,"patch_blake3":"8".repeat(64),"expect_blake3":"9".repeat(64),"expected_failing_cases":["negative-floor"],"failing_cases":["negative-floor"]});
        let expected = std::collections::BTreeMap::from([(id.into(), record.clone())]);
        let mut command = report_command(1, &[id]); command.report_kind = ReportKind::MutationDetection;
        command.case_contracts.insert(id.into(), vec!["FND-01".into()]);
        let valid = serde_json::json!({"schema":"a2-mutation-certificates/1","records":[record]});
        assert_eq!(detection_status(&valid, &command, &expected).unwrap(), (Status::Pass, true));
        for field in ["engine_blake3","engine_inputs_blake3","adapter_source_blake3","adapter_blake3","launcher_blake3","oracle_blake3","profile_blake3","corpus_blake3"] {
            let mut stale = valid.clone(); stale["records"][0]["subject"][field] = serde_json::json!("0".repeat(64));
            assert!(detection_status(&stale, &command, &expected).is_err(), "{field}");
        }
        let mut missed = valid.clone(); missed["records"][0]["detected"] = serde_json::json!(false); missed["records"][0]["failing_cases"] = serde_json::json!([]);
        assert_eq!(detection_status(&missed, &command, &expected).unwrap().0, Status::Fail);
        let mut build_failure = valid.clone(); build_failure["records"][0]["detector"] = serde_json::json!("build-failure");
        assert!(detection_status(&build_failure, &command, &expected).is_err());
        let mut old = valid.clone(); old["records"][0]["schema"] = serde_json::json!("a2-verification-mutation-detection/1");
        assert!(detection_status(&old, &command, &expected).is_err());
        let mut unknown = valid.clone(); unknown["records"][0]["class"] = serde_json::json!("unsupported");
        assert!(detection_status(&unknown, &command, &expected).is_err());
        let mut altered = valid.clone(); altered["records"][0]["failing_cases"] = serde_json::json!(["other"]);
        assert!(detection_status(&altered, &command, &expected).is_err());
        let mut duplicated = valid.clone(); duplicated["records"].as_array_mut().unwrap().push(valid["records"][0].clone());
        assert!(detection_status(&duplicated, &command, &expected).is_err());
        let mut extra = valid.clone(); extra["records"][0]["status"] = serde_json::json!("pass");
        assert!(detection_status(&extra, &command, &expected).is_err());
        let mut extra_subject = valid.clone(); extra_subject["records"][0]["subject"]["invented_binary_blake3"] = serde_json::json!("4".repeat(64));
        assert!(detection_status(&extra_subject, &command, &expected).is_err());
        let mut missing = valid.clone(); missing["records"][0]["subject"].as_object_mut().unwrap().remove("engine_inputs_blake3");
        assert!(detection_status(&missing, &command, &expected).is_err());
        let mut unsupported_profile = valid.clone(); unsupported_profile["records"][0]["subject"]["profile_id"] = serde_json::json!("unreviewed-profile");
        assert!(detection_status(&unsupported_profile, &command, &expected).is_err());
        let mut empty = valid.clone(); empty["records"][0]["expected_failing_cases"] = serde_json::json!([]);
        assert!(detection_status(&empty, &command, &expected).is_err());
        let mut duplicate_cases = missed.clone(); duplicate_cases["records"][0]["failing_cases"] = serde_json::json!(["negative-floor", "negative-floor"]);
        assert!(detection_status(&duplicate_cases, &command, &expected).is_err());
        let mut wrong_kind = command.clone(); wrong_kind.report_kind = ReportKind::Conformance;
        assert!(detection_status(&valid, &wrong_kind, &expected).is_err());
        for field in ["patch_blake3", "expect_blake3"] {
            let mut changed = valid.clone(); changed["records"][0][field] = serde_json::json!("0".repeat(64));
            assert!(detection_status(&changed, &command, &expected).is_err());
        }
        let mut self_test = valid["records"][0].clone();
        self_test["id"] = serde_json::json!("harness-mutation"); self_test["class"] = serde_json::json!("harness");
        self_test["detector"] = serde_json::json!("selftest:comparison-boundary");
        self_test["subject"] = serde_json::json!({"kind":"harness-self-test","engine_inputs_blake3":"2".repeat(64),"adapter_source_blake3":"3".repeat(64),"launcher_blake3":"a".repeat(64),"test":"comparison-boundary"});
        self_test["expected_failing_cases"] = serde_json::json!(["comparison-boundary"]); self_test["failing_cases"] = serde_json::json!(["comparison-boundary"]);
        let mut self_command = report_command(1, &["harness-mutation"]); self_command.report_kind = ReportKind::MutationDetection;
        self_command.case_contracts.insert("harness-mutation".into(), vec!["CMP-06".into()]);
        let self_expected = std::collections::BTreeMap::from([("harness-mutation".into(), self_test.clone())]);
        assert_eq!(detection_status(&serde_json::json!({"records":[self_test]}), &self_command, &self_expected).unwrap(), (Status::Pass, true));
    }
    #[test]
    fn dossier_report_rejects_unknown_schema_and_duplicate_case_identities() {
        let root = crate::dossier::tests::Scratch::new(); let path = root.0.join("report.json");
        for value in [serde_json::json!({"schema":"unqualified/999","status":"pass","cases":[{"id":"a","status":"pass","steps_agreed":1,"steps_requested":1}]}),
            serde_json::json!({"schema":"a2-verification-requirements/1","status":"pass","cases":[{"id":"a","status":"pass","steps_agreed":1,"steps_requested":1},{"id":"a","status":"pass","steps_agreed":1,"steps_requested":1}]})] {
            std::fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
            let count = value["cases"].as_array().unwrap().len();
            assert!(report_status(&path, &report_command(count, &["a"])).is_err(), "unqualified/duplicated cases passed");
        }
    }
    #[test]
    fn dossier_conformance_rejects_legacy_schema_less_report() {
        let root = crate::dossier::tests::Scratch::new(); let path = root.0.join("report.json");
        let record = |kind, id: &str| crate::wire2::encode_record(&crate::wire2::Record { kind, id: id.into(), profile: crate::profiles::Profile::ReferenceV1, implementation: String::new(), domain: "arith".into(), pre: crate::wire::Json::Null, input: crate::wire::Json::Null, result: crate::wire::ResultClass::Applied(crate::wire::Json::Obj(vec![])), events: vec![], random: vec![], post: crate::wire::Json::Null });
        let report = serde_json::json!({"status":"pass","cases":[{"id":"case", "mode":"trace", "diagnostic":false,"status":"pass","steps_requested":1,"steps_agreed":1,"prefix":[record(crate::wire2::Kind::Init,"case.init"),record(crate::wire2::Kind::Transition,"case.s1")],"divergences":[],"note":null}]});
        dossier::write(&path, &report).unwrap(); let mut command = report_command(1, &["case"]); command.report_kind = ReportKind::Conformance;
        assert!(report_status(&path, &command).is_err(), "legacy conformance omitted mandatory initialization evidence");
    }
    #[test]
    fn dossier_conformance_reads_actual_harness_initialization_reports() {
        struct CounterModel;
        impl crate::trace::Model for CounterModel {
            fn ask(&mut self, line: &str) -> Result<String, crate::trace::ModelError> {
                let request = crate::wire2::parse_request(line, |domain| crate::ops::find_domain(domain).is_some()).map_err(|error| crate::trace::ModelError::Io(error.to_string()))?;
                let record = crate::ops::find_domain(&request.domain).unwrap().answer(&request).map_err(|error| crate::trace::ModelError::Io(error.to_string()))?;
                Ok(crate::wire2::encode_record(&record))
            }
        }
        // A stand-in model exercises the real report writer/reader, not an
        // independent semantic oracle or a submitted implementation qualification.
        let driver = &crate::ops::synthetic_counter::CLEAN;
        let params = |start: &str| crate::wire::Json::Obj(vec![("limit".into(), crate::wire::Json::Str("5".into())), ("schema".into(), crate::wire::Json::Str("synthetic-counter.params/1".into())), ("start".into(), crate::wire::Json::Str(start.into()))]);
        let cases = vec![
            crate::trace::Case { id: "applied".into(), profile: crate::profiles::Profile::ReferenceV1, domain: "synthetic-counter".into(), params: params("0"), steps: vec![crate::trace::Step { input: crate::wire::Json::Obj(vec![("add".into(), crate::wire::Json::Obj(vec![("n".into(), crate::wire::Json::Str("1".into()))]))]), random: vec![] }] },
            crate::trace::Case { id: "refused".into(), profile: crate::profiles::Profile::ReferenceV1, domain: "synthetic-counter".into(), params: params("6"), steps: vec![] },
        ];
        let suite = crate::trace::run_suite(cases, crate::trace::Mode::Trace, crate::trace::Budget::UNLIMITED, 1, &[driver], &|| Ok(Box::new(CounterModel))).unwrap();
        assert_eq!(suite.status, Status::Pass); assert_eq!(suite.cases[0].prefix.len(), 2); assert_eq!(suite.cases[1].prefix.len(), 0);
        assert!(suite.cases.iter().all(|case| matches!(case.initialization, crate::trace::InitializationEvidence::Observed { .. })));
        let root = crate::dossier::tests::Scratch::new(); let path = root.0.join("report.json"); dossier::write(&path, &suite).unwrap();
        let mut command = report_command(2, &["applied", "refused"]); command.report_kind = ReportKind::Conformance;
        assert_eq!(report_status(&path, &command).unwrap(), (Status::Pass, true));
    }
    fn conformance_record(kind: crate::wire2::Kind, id: &str, refused: bool) -> String {
        use crate::wire::{Json, ResultClass};
        let text = |value: &str| Json::Str(value.into());
        let state = Json::Obj(vec![("count".into(), text("0")), ("limit".into(), text("5")), ("log".into(), Json::Num("0".into())), ("schema".into(), text("synthetic-counter/1"))]);
        let init = kind == crate::wire2::Kind::Init;
        let input = if init { Json::Obj(vec![("limit".into(), text("5")), ("schema".into(), text("synthetic-counter.params/1")), ("start".into(), text(if refused { "6" } else { "0" }))]) }
            else if refused { Json::Obj(vec![("add".into(), Json::Obj(vec![("n".into(), text("-1"))]))]) }
            else { Json::Obj(vec![("checkpoint".into(), Json::Obj(vec![]))]) };
        crate::wire2::encode_record(&crate::wire2::Record { kind, id: id.into(), profile: crate::profiles::Profile::ReferenceV1, implementation: String::new(), domain: "synthetic-counter".into(), pre: if init { Json::Null } else { state.clone() }, input, result: if refused { ResultClass::Refused(if init { "start-out-of-range" } else { "negative-amount" }.into()) } else { ResultClass::Applied(Json::Obj(vec![])) }, events: vec![], random: vec![], post: if init && refused { Json::Null } else { state } })
    }
    #[test]
    fn dossier_conformance_rejects_duplicate_raw_report_fields() {
        let root = crate::dossier::tests::Scratch::new(); let path = root.0.join("report.json");
        let initialization = conformance_record(crate::wire2::Kind::Init, "case.init", false);
        let suite = crate::trace::SuiteReport { schema: crate::trace::CONFORM_REPORT_SCHEMA.into(), status: Status::Pass, cases: vec![crate::trace::CaseReport { id: "case".into(), mode: crate::trace::Mode::Trace, status: Status::Pass, diagnostic: false, initialization: crate::trace::InitializationEvidence::Observed { record: initialization.clone() }, steps_requested: 0, steps_agreed: 0, prefix: vec![initialization], divergences: vec![], note: None }] };
        let raw = serde_json::to_string(&suite).unwrap();
        let mut command = report_command(1, &["case"]); command.report_kind = ReportKind::Conformance;
        std::fs::write(&path, &raw).unwrap(); assert_eq!(report_status(&path, &command).unwrap(), (Status::Pass, true));
        let mut accepted = Vec::new();
        for (field, fragment) in [("schema", format!("\"schema\":\"{}\"", crate::trace::CONFORM_REPORT_SCHEMA)), ("status", "\"status\":\"pass\"".into()), ("note", "\"note\":null".into())] {
            assert!(raw.contains(&fragment));
            let duplicated = raw.replacen(&fragment, &format!("{fragment},{fragment}"), 1);
            std::fs::write(&path, duplicated).unwrap();
            if report_status(&path, &command).is_ok() { accepted.push(field); }
        }
        assert!(accepted.is_empty(), "duplicate raw fields escaped strict report parsing: {accepted:?}");
    }
    #[test]
    fn dossier_conformance_no_state_failures_cannot_be_relabelled_pass() {
        let root = crate::dossier::tests::Scratch::new(); let path = root.0.join("report.json");
        let mut command = report_command(1, &["case"]); command.report_kind = ReportKind::Conformance;
        let mut accepted = Vec::new();
        for (kind, id) in [(crate::wire2::Kind::Init, "case.init"), (crate::wire2::Kind::Transition, "case.s1")] {
            for failure in ["unsupported", "integrity-failure"] {
                let crate::wire2::Reply::Record(mut record) = crate::wire2::parse_reply(&conformance_record(kind, id, false)).unwrap() else { unreachable!() };
                record.result = if failure == "unsupported" { crate::wire::ResultClass::Unsupported("missing-feature".into()) } else { crate::wire::ResultClass::IntegrityFailure("unclassified".into()) }; record.post = crate::wire::Json::Null;
                let observed = crate::wire2::encode_record(&record); let initialization = conformance_record(crate::wire2::Kind::Init, "case.init", false);
                let (steps, init, prefix) = if kind == crate::wire2::Kind::Init { (0, observed, vec![]) } else { (1, initialization.clone(), vec![initialization, observed]) };
                let report = serde_json::json!({"schema":crate::trace::CONFORM_REPORT_SCHEMA,"status":"pass","cases":[{"id":"case","mode":"trace","diagnostic":false,"status":"pass","steps_requested":steps,"steps_agreed":steps,"initialization":{"status":"observed","record":init},"prefix":prefix,"divergences":[],"note":null}]});
                std::fs::write(&path, serde_json::to_vec(&report).unwrap()).unwrap();
                if report_status(&path, &command).is_ok() { accepted.push(format!("{kind:?}/{failure}")); }
            }
        }
        assert!(accepted.is_empty(), "nonpassing wire results accepted in a passing report: {accepted:?}");
    }
    #[test]
    fn dossier_conformance_v2_binds_initialization_and_preserves_matched_refusal() {
        let root = crate::dossier::tests::Scratch::new(); let path = root.0.join("report.json");
        let record = conformance_record;
        let initialization = record(crate::wire2::Kind::Init, "case.init", false);
        let report = serde_json::json!({"schema":crate::trace::CONFORM_REPORT_SCHEMA,"status":"pass","cases":[{"id":"case", "mode":"trace", "diagnostic":false,"status":"pass","steps_requested":1,"steps_agreed":1,"initialization":{"status":"observed","record":initialization},"prefix":[initialization,record(crate::wire2::Kind::Transition,"case.s1",false)],"divergences":[],"note":null}]});
        let mut command = report_command(1, &["case"]); command.report_kind = ReportKind::Conformance;
        dossier::write(&path, &report).unwrap(); assert_eq!(report_status(&path, &command).unwrap(), (Status::Pass, true));
        let mut refused_step = report.clone(); refused_step["cases"][0]["prefix"][1] = serde_json::json!(record(crate::wire2::Kind::Transition, "case.s1", true));
        std::fs::write(&path, serde_json::to_vec(&refused_step).unwrap()).unwrap(); assert_eq!(report_status(&path, &command).unwrap(), (Status::Pass, true));
        for kind in ["missing-schema", "unknown-schema", "extra-suite-field", "extra-case-field", "missing-init", "null-init", "missing-record", "null-record", "missing-note", "not-observed", "unknown-init", "extra-init-field", "wrong-id", "wrong-kind", "wrong-profile", "noncanonical", "applied-dropped-prefix"] {
            let mut altered = report.clone();
            match kind {
                "missing-schema" => { altered.as_object_mut().unwrap().remove("schema"); },
                "unknown-schema" => altered["schema"] = serde_json::json!("a2-verification-conform/999"),
                "extra-suite-field" => altered["approved"] = serde_json::json!(true),
                "extra-case-field" => altered["cases"][0]["approved"] = serde_json::json!(true),
                "missing-init" => { altered["cases"][0].as_object_mut().unwrap().remove("initialization"); },
                "null-init" => altered["cases"][0]["initialization"] = serde_json::Value::Null,
                "missing-record" => { altered["cases"][0]["initialization"].as_object_mut().unwrap().remove("record"); },
                "null-record" => altered["cases"][0]["initialization"]["record"] = serde_json::Value::Null,
                "missing-note" => { altered["cases"][0].as_object_mut().unwrap().remove("note"); },
                "not-observed" => altered["cases"][0]["initialization"] = serde_json::json!({"status":"not-observed"}),
                "unknown-init" => altered["cases"][0]["initialization"]["status"] = serde_json::json!("assumed"),
                "extra-init-field" => altered["cases"][0]["initialization"]["state_created"] = serde_json::json!(true),
                "wrong-id" => altered["cases"][0]["initialization"]["record"] = serde_json::json!(record(crate::wire2::Kind::Init, "other.init", false)),
                "wrong-kind" => altered["cases"][0]["initialization"]["record"] = serde_json::json!(record(crate::wire2::Kind::Transition, "case.init", false)),
                "wrong-profile" => altered["cases"][0]["initialization"]["record"] = serde_json::json!(initialization.replace("reference-v1", "unknown-v1")),
                "noncanonical" => altered["cases"][0]["initialization"]["record"] = serde_json::json!(format!(" {initialization}")),
                "applied-dropped-prefix" => { altered["cases"][0]["steps_requested"] = serde_json::json!(0); altered["cases"][0]["steps_agreed"] = serde_json::json!(0); altered["cases"][0]["prefix"] = serde_json::json!([]); },
                _ => unreachable!(),
            }
            std::fs::write(&path, serde_json::to_vec(&altered).unwrap()).unwrap(); assert!(report_status(&path, &command).is_err(), "{kind}");
        }
        let mut refusal = report;
        refusal["cases"][0]["initialization"]["record"] = serde_json::json!(record(crate::wire2::Kind::Init, "case.init", true));
        refusal["cases"][0]["steps_requested"] = serde_json::json!(0); refusal["cases"][0]["steps_agreed"] = serde_json::json!(0); refusal["cases"][0]["prefix"] = serde_json::json!([]);
        std::fs::write(&path, serde_json::to_vec(&refusal).unwrap()).unwrap(); assert_eq!(report_status(&path, &command).unwrap(), (Status::Pass, true));
        refusal["cases"][0]["initialization"] = serde_json::json!({"status":"not-observed"});
        std::fs::write(&path, serde_json::to_vec(&refusal).unwrap()).unwrap(); assert!(report_status(&path, &command).is_err(), "zero steps alone cannot certify a matched refusal");
    }
    #[test]
    fn dossier_conformance_prefix_cannot_be_relabelled_as_another_case() {
        let root = crate::dossier::tests::Scratch::new(); let path = root.0.join("report.json");
        let record = |kind, id: &str| conformance_record(kind, id, false);
        assert!(crate::wire2::parse_reply(&record(crate::wire2::Kind::Init, "other.init")).is_ok());
        let report = serde_json::json!({"schema":crate::trace::CONFORM_REPORT_SCHEMA,"status":"pass","cases":[{"id":"case", "mode":"trace", "diagnostic":false,"status":"pass","steps_requested":1,"steps_agreed":1,"initialization":{"status":"observed","record":record(crate::wire2::Kind::Init,"case.init")},"prefix":[record(crate::wire2::Kind::Init,"other.init"),record(crate::wire2::Kind::Transition,"other.s1")],"divergences":[],"note":null}]});
        std::fs::write(&path, serde_json::to_vec(&report).unwrap()).unwrap();
        let mut command = report_command(1, &["case"]); command.report_kind = ReportKind::Conformance;
        assert!(report_status(&path, &command).is_err(), "unrelated case prefix was accepted under a nominated case ID");
        let mut valid = report;
        valid["cases"][0]["prefix"] = serde_json::json!([record(crate::wire2::Kind::Init,"case.init"),record(crate::wire2::Kind::Transition,"case.s1")]);
        std::fs::write(&path, serde_json::to_vec(&valid).unwrap()).unwrap();
        assert_eq!(report_status(&path, &command).unwrap(), (Status::Pass, true));
        valid["cases"][0]["prefix"][1] = serde_json::json!(record(crate::wire2::Kind::Transition,"other.s1"));
        std::fs::write(&path, serde_json::to_vec(&valid).unwrap()).unwrap(); assert!(report_status(&path, &command).is_err(), "a correct init cannot certify another case's transition");
    }
    #[test]
    fn dossier_seeded_recipe_cannot_claim_bounded_exhaustive_evidence() {
        let root = crate::dossier::tests::Scratch::new(); let path = root.0.join("report.json");
        let report = serde_json::json!({"recipe":"sample", "generator":"seeded-sequences", "version":1, "seed":"3", "depth":2, "status":"pass", "complete":true, "shards":[{"name":"s", "declared":3, "generated":3, "run":3, "complete":true, "status":"pass", "failing":[], "note":null}]});
        std::fs::write(&path, serde_json::to_vec(&report).unwrap()).unwrap();
        let mut command = report_command(3, &["s"]); command.report_kind = ReportKind::ExhaustiveRecipe;
        assert!(report_status(&path, &command).is_err(), "seeded sample was accepted as exhaustive");
        command.report_kind = ReportKind::SeededRecipe;
        assert_eq!(report_status(&path, &command).unwrap(), (Status::Pass, true));
    }
    #[test]
    fn dossier_reproduction_placeholders_never_default_to_source_paths() {
        let r = Request { schema: dossier::SCHEMA.into(), release: dossier::Input { retention: dossier::RetentionKind::Ordinary, path: "/old".into(), blake3: "pin".into() },
            inputs: Default::default(), bindings: Default::default(), requirements: vec![], commands: vec![], assumptions: vec![], known_failures: vec![] };
        assert_eq!(expand("{release}", &r, Path::new("/new"), Path::new("/out")).unwrap(), "/new/inputs/release");
        assert!(expand("{input:missing}", &r, Path::new("/new"), Path::new("/out")).is_err());
    }
    #[test]
    fn dossier_completion_rejects_empty_truncated_and_unfinished_reports() {
        let root = crate::dossier::tests::Scratch::new();
        let p = root.0.join("report.json");
        for value in [
            serde_json::json!({"status":"pass","cases":[]}),
            serde_json::json!({"status":"pass","cases":[{"status":"pass","steps_agreed":1,"steps_requested":2}]}),
            serde_json::json!({"status":"pass","complete":false,"shards":[{"status":"pass","complete":false,"run":1,"declared":2}]}),
        ] {
            std::fs::write(&p, serde_json::to_vec(&value).unwrap()).unwrap();
            assert!(report_status(&p, &report_command(1, &["case"])).is_err());
        }
        let pass = serde_json::json!({"schema":"a2-verification-requirements/1","status":"pass","cases":[{"id":"case","status":"pass","steps_agreed":2,"steps_requested":2,"details":[]}]});
        std::fs::write(&p, serde_json::to_vec(&pass).unwrap()).unwrap();
        assert_eq!(report_status(&p, &report_command(1, &["case"])).unwrap(), (Status::Pass, true));
        assert!(!report_status(&p, &report_command(2, &["case"])).unwrap().1);
        assert!(report_status(&p, &report_command(1, &["different-case"])).is_err());
    }
    #[test]
    fn dossier_rerun_diagnoses_exact_semantic_difference() {
        let old = policy::ResultRecord { evidence: vec![], command: "case".into(), status: Status::Pass, exit: Some(0), completed: true,
            stdout: "timing-a".into(), stderr: "path-a".into(), observations: std::collections::BTreeMap::from([("meta/final_hash".into(), "hash-a".into())]), reason: "completed".into() };
        let mut new = old.clone(); new.stdout = "timing-b".into(); new.stderr = "path-b".into();
        let mut decision = policy::Decision { status: Status::Pass, reasons: vec![] };
        compare_results(&[old.clone()], &[new.clone()], &mut decision);
        assert_eq!(decision.status, Status::Pass);
        new.observations.insert("meta/final_hash".into(), "hash-b".into());
        compare_results(&[old], &[new], &mut decision);
        assert_eq!(decision.status, Status::Fail);
        assert!(decision.reasons.iter().any(|r| r.contains("case observation meta/final_hash: expected hash-a") && r.contains("hash-b")));
    }
    #[test]
    fn dossier_information_contract_metadata_cannot_be_laundered() {
        let root = crate::dossier::tests::Scratch::new(); let path = root.0.join("report.json");
        let report = serde_json::json!({"schema":"a2-verification-info/1","cases":[{"id":"view-equivalence","scenario":"paired-world","contracts":["INF-02"],"kind":"equivalent","expectation":"same view","observed":"same view","surfaces":[],"status":"pass","detector":null,"note":null}]});
        std::fs::write(&path, serde_json::to_vec(&report).unwrap()).unwrap();
        let mut command = report_command(1, &["view-equivalence"]); command.report_kind = ReportKind::Information;
        command.case_contracts.insert("view-equivalence".into(), vec!["INF-02".into()]);
        assert_eq!(report_status(&path, &command).unwrap(), (Status::Pass, true));
        // This independently nominated binding is deliberately unrelated to the report.
        command.case_contracts.insert("view-equivalence".into(), vec!["WLD-03".into()]);
        assert!(report_status(&path, &command).is_err(), "information evidence was relabelled as a world contract");
    }
    #[test]
    fn dossier_runner_cleans_descendants_after_success() {
        let root = crate::dossier::tests::Scratch::new();
        let inputs = root.0.join("inputs"); std::fs::create_dir(&inputs).unwrap();
        let shell = Path::new("/bin/sh").canonicalize().unwrap();
        dossier::copy_input(&shell, &inputs.join("sh")).unwrap();
        let mut command = report_command(0, &[]);
        command.id = "wrapper".into(); command.program = "sh".into(); command.report = "exit".into();
        command.report_kind = ReportKind::SubjectExercise;
        command.env.insert("PATH".into(), "/bin:/usr/bin".into());
        command.args = vec!["-c".into(), "sleep 120 & echo $! > child.pid; exit 0".into()];
        let mut control = command.clone(); control.id = "control".into(); control.args = vec!["-c".into(), "exit 0".into()];
        let mut failed = command.clone(); failed.id = "failed".into(); failed.args = vec!["-c".into(), "sleep 120 & echo $! > child.pid; exit 1".into()];
        let request = Request { schema: dossier::SCHEMA.into(), release: dossier::Input { retention: dossier::RetentionKind::Ordinary, path: "unused".into(), blake3: "unused".into() }, inputs: Default::default(), bindings: Default::default(), requirements: vec![], commands: vec![control, command, failed], assumptions: vec![], known_failures: vec![] };
        let results = run_commands(&request, &root.0).unwrap();
        assert_eq!(results[0].status, Status::Pass, "{results:?}");
        assert_eq!(results[1].status, Status::Pass, "{results:?}");
        assert_eq!(results[2].status, Status::Fail, "{results:?}"); assert_eq!(results[2].exit, Some(1));
        for name in ["wrapper", "failed"] {
        let pid = std::fs::read_to_string(root.0.join("runs").join(name).join("child.pid")).unwrap();
        // An orphan zombie is already stopped and belongs to the OS reaper.
        let running = || Command::new("/bin/sh").args(["-c", &format!("kill -0 {} 2>/dev/null && ! test \"$(sed -n 's/.*) \\([A-Z]\\).*/\\1/p' /proc/{}/stat 2>/dev/null)\" = Z", pid.trim(), pid.trim())]).status().unwrap().success();
        let deadline = Instant::now() + Duration::from_millis(500);
        while running() && Instant::now() < deadline { std::thread::sleep(Duration::from_millis(5)); }
        let live = running();
        assert!(!live, "successful wrapper left a live descendant");
        }
    }
    #[test]
    fn dossier_runner_executes_fresh_reports_and_reaps_timeout() {
        let root = crate::dossier::tests::Scratch::new();
        let inputs = root.0.join("inputs"); std::fs::create_dir(&inputs).unwrap();
        let shell = Path::new("/bin/sh").canonicalize().unwrap();
        // BusyBox selects its shell applet by argv[0], so retain that executable name.
        dossier::copy_input(&shell, &inputs.join("sh")).unwrap();
        let mut request = Request { schema: dossier::SCHEMA.into(), release: dossier::Input { retention: dossier::RetentionKind::Ordinary, path: "unused".into(), blake3: "unused".into() },
            inputs: std::collections::BTreeMap::from([("sh".into(), dossier::Input { retention: dossier::RetentionKind::Ordinary, path: shell.clone(), blake3: dossier::digest(&shell).unwrap() })]),
            bindings: Default::default(), requirements: vec![], commands: vec![], assumptions: vec![], known_failures: vec![] };
        request.commands.push(dossier::Command { id: "report".into(), program: "sh".into(),
            args: vec!["-c".into(), "printf '%s' '{\"schema\":\"a2-verification-requirements/1\",\"status\":\"pass\",\"cases\":[{\"id\":\"case\",\"status\":\"pass\",\"steps_agreed\":1,\"steps_requested\":1,\"details\":[]}]}' > result.json".into()],
            env: Default::default(), timeout_ms: 5000, report: "result.json".into(), observations: vec![], expected_cases: 1, report_kind: ReportKind::Requirements, case_contracts: Default::default(), expected_ids: vec!["case".into()] });
        request.commands.push(dossier::Command { id: "timeout".into(), program: "sh".into(), args: vec!["-c".into(), "while :; do :; done".into()],
            env: Default::default(), timeout_ms: 20, report: "missing.json".into(), observations: vec![], expected_cases: 1, report_kind: ReportKind::Requirements, case_contracts: Default::default(), expected_ids: vec!["case".into()] });
        let results = run_commands(&request, &root.0).unwrap();
        assert_eq!(results[0].status, Status::Pass, "{results:?}"); assert!(results[0].completed);
        assert_eq!(results[1].status, Status::Inconclusive); assert!(!results[1].completed);
        assert!(results[1].reason.contains("cleanup=Ok"));
        assert!(root.0.join("runs/report/execution.json").is_file());
    }
}
