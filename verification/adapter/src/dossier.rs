//! Byte-bound local dossiers. Every execution starts in a new directory from retained
//! inputs; historical reports are never promoted to results by their filename.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};
use serde::{Deserialize, Serialize};
use crate::{evidence, policy, reproduce};

pub const SCHEMA: &str = "a2-verification-dossier/1";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub path: PathBuf,
    pub blake3: String,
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

pub fn copy_input(from: &Path, to: &Path) -> Result<(), String> {
    let meta = std::fs::symlink_metadata(from).map_err(|e| format!("{}: {e}", from.display()))?;
    if meta.is_file() {
        if to.exists() { return Err(format!("destination exists: {}", to.display())); }
        std::fs::copy(from, to).map_err(|e| format!("copy {}: {e}", from.display()))?;
    } else if meta.is_dir() {
        std::fs::create_dir(to).map_err(|e| format!("create {}: {e}", to.display()))?;
        for path in entries(from)? { copy_input(&path, &to.join(path.file_name().ok_or("missing name")?))?; }
    } else { return Err(format!("symlink or special input refused: {}", from.display())); }
    Ok(())
}

fn census(root: &Path, directory: &Path, out: &mut BTreeMap<String, FileIdentity>) -> Result<(), String> {
    for path in entries(directory)? {
        let meta = std::fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        if meta.is_dir() { census(root, &path, out)?; }
        else if meta.is_file() {
            let name = path.strip_prefix(root).map_err(|e| e.to_string())?.to_str().ok_or("non-UTF-8 evidence name")?;
            if ["verification.json", "files.json"].contains(&name) { continue; }
            out.insert(name.into(), FileIdentity { length_decimal: meta.len().to_string(), blake3: evidence::digest_file(&path)? });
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
    let mut h = blake3::Hasher::new(); h.update(b"a2-verification-nomination-v1\0"); h.update(&bytes);
    Ok(h.finalize().to_hex().to_string())
}

pub fn validate_request(request: &Request) -> Result<(), String> {
    if request.schema != SCHEMA { return Err("unknown dossier request version".into()); }
    for key in policy::BINDINGS {
        if request.bindings.get(*key).is_none_or(String::is_empty) { return Err(format!("missing binding: {key}")); }
    }
    if request.bindings.get("release") != Some(&request.release.blake3) { return Err("release binding differs from pinned input".into()); }
    for name in ["executable", "adapter", "checker"] {
        let input = request.inputs.get(name).ok_or_else(|| format!("missing input: {name}"))?;
        if request.bindings.get(name) != Some(&input.blake3) { return Err(format!("{name} binding differs from pinned input")); }
    }
    for name in ["spec-source", "semantic-closure", "contracts", "profile", "lean-toolchain", "lean-dependencies", "axiom-policy", "extraction", "independent-reader", "corpus", "generators", "workload", "rust-toolchain"] {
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
        if command.timeout_ms == 0 { return Err(format!("zero command timeout: {}", command.id)); }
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
    if !checker.args.iter().any(|a| a == "--fresh") || !checker.args.iter().any(|a| a == "Aincrad") { return Err("proof-recheck requires fresh kernel replay of the complete Aincrad closure".into()); }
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
    for file in crate::registers::json_files(&inputs.join("contracts"))? {
        for contract in crate::registers::load_contracts(&file)?.entries {
            if contract.profile == "reference-v1" {
                for evidence in contract.evidence { required.insert((contract.id.clone(), class(evidence).to_string())); }
            }
        }
    }
    if required.is_empty() { return Err("retained contract set has no reference-v1 obligations".into()); }
    let nominated: BTreeSet<_> = request.requirements.iter().map(|r| (r.contract.clone(), r.class.clone())).collect();
    for (contract, class) in required.difference(&nominated) {
        return Err(format!("nomination omits profile obligation: {contract} {class}"));
    }
    Ok(())
}

pub fn create(request: &Request, destination: &Path) -> Result<Manifest, String> {
    validate_request(request)?;
    let release = a2_release::inspect(&request.release.path).map_err(|e| format!("subject release: {e}"))?;
    if digest(&request.release.path)? != request.release.blake3 { return Err("release input digest mismatch".into()); }
    for (name, input) in &request.inputs {
        if digest(&input.path)? != input.blake3 { return Err(format!("input digest mismatch: {name}")); }
    }
    let engine_binding = release.manifest().core.engine_requirement.semantics_source_id.hex();
    if request.bindings.get("engine") != Some(&engine_binding) { return Err("release engine requirement differs from nomination".into()); }
    for (key, observed) in [("release-id", release.id().hex()), ("release-manifest", release.manifest_digest().hex()), ("calibration", evidence::digest_bytes(release.payload_bytes(a2_release::PayloadRole::EffectiveCalibration)))] {
        if request.bindings.get(key) != Some(&observed) { return Err(format!("release subject mismatch: {key}")); }
    }
    let release_root = request.release.path.canonicalize().map_err(|e| e.to_string())?;
    let parent = destination.parent().ok_or("dossier destination has no parent")?.canonicalize().map_err(|e| e.to_string())?;
    if parent.starts_with(&release_root) { return Err("dossier must be outside the release".into()); }
    std::fs::create_dir(destination).map_err(|e| format!("new dossier {}: {e}", destination.display()))?;
    let input_dir = destination.join("inputs"); std::fs::create_dir(&input_dir).map_err(|e| e.to_string())?;
    // The loader's held buffers are authoritative even if the source files change.
    release.write_to(&input_dir.join("release")).map_err(|e| e.to_string())?;
    if digest(&input_dir.join("release"))? != request.release.blake3 { return Err("release changed during nomination".into()); }
    for (name, input) in &request.inputs {
        copy_input(&input.path, &input_dir.join(name))?;
        if digest(&input_dir.join(name))? != input.blake3 { return Err(format!("input changed during archival: {name}")); }
    }
    validate_obligations(request, &input_dir)?;
    let results = reproduce::run_commands(request, destination)?;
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
    census(destination, destination, &mut files)?;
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
    let mut actual = BTreeMap::new(); census(directory, directory, &mut actual)?;
    if actual != manifest.files || stored != manifest.files { return Err("dossier file lengths, digests or census mismatch".into()); }
    for (path, pin) in &manifest.files {
        relative(path)?;
        if digest(&directory.join(path))? != pin.blake3 { return Err(format!("retained bytes mismatch: {path}")); }
    }
    let inputs = directory.join("inputs");
    if digest(&inputs.join("release"))? != expected.release.blake3 { return Err("retained release mismatch".into()); }
    for (name, input) in &expected.inputs {
        if digest(&inputs.join(name))? != input.blake3 { return Err(format!("retained input mismatch: {name}")); }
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
        if result.status == crate::status::Status::Pass && command.report != "exit" {
            let (s, complete) = reproduce::report_status(&output.join(&command.report), command.expected_cases)?;
            if s != crate::status::Status::Pass || !complete { return Err(format!("passing summary has incomplete/nonpassing report: {}", result.command)); }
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
pub fn run_parity(request: &ParityRequest, destination: &Path) -> Result<serde_json::Value, String> {
    use crate::status::Status;
    if request.seeds.len() < 3 || request.seeds.iter().collect::<BTreeSet<_>>().len() != request.seeds.len() {
        return Err("build parity requires at least three distinct fixed seeds".into());
    }
    let minutes = request.days.checked_mul(1440).filter(|m| *m > 0).ok_or("invalid parity day horizon")?;
    if request.timeout_ms == 0 { return Err("zero parity timeout".into()); }
    let release = a2_release::load(&request.release.path, &a2_release::EngineDescriptor::current()).map_err(|e| e.to_string())?;
    for (name, input) in [("release", &request.release), ("executable", &request.executable)] {
        if digest(&input.path)? != input.blake3 { return Err(format!("parity input mismatch: {name}")); }
    }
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
    }).collect();
    let run = Request { schema: SCHEMA.into(), release: request.release.clone(), inputs: BTreeMap::from([("executable".into(), request.executable.clone())]), bindings: BTreeMap::new(), requirements: vec![], commands, assumptions: vec![], known_failures: vec![] };
    let actual = reproduce::run_commands(&run, destination)?;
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
        let request = Request { schema: SCHEMA.into(), release: Input { path: "/old".into(), blake3: "pinned".into() },
            inputs: BTreeMap::new(), bindings: BTreeMap::new(), requirements: vec![policy::Requirement { contract: "CMP-06".into(), class: "conformance".into(), command: "check".into() }],
            commands: vec![], assumptions: vec!["trusted parent".into()], known_failures: vec![] };
        let pin = request_digest(&request).unwrap();
        let mut moved = request.clone(); moved.release.path = "/new".into();
        assert_eq!(request_digest(&moved).unwrap(), pin);
        moved.requirements.clear(); assert_ne!(request_digest(&moved).unwrap(), pin);
        let mut wrong = request.clone(); wrong.release.blake3 = "other".into();
        assert_ne!(request_digest(&wrong).unwrap(), pin);
    }
}
