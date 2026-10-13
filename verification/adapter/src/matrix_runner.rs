//! Shared writer for complete, typed R8 pair observations.

use std::fs::{self, OpenOptions};
use std::fs::File;
use std::io::{Read, Write};
use std::fs::Metadata;
use std::path::{Component, Path, PathBuf};

use serde_json::{Value, json};

use super::{PairEvidenceKind, PairReportHeader, PairReportCase, PairRole, StrictValue};

/// One input and its independently supplied expected and baseline results.
#[derive(Clone, Debug)]
pub(crate) struct BaselineObservation {
    pub input: Value,
    pub expected_from_oracle: Value,
    pub observed_from_baseline: Value,
}

/// A faulted run adds an actual variant result and the detector that run fired.
#[derive(Clone, Debug)]
pub(crate) struct FaultObservation {
    pub baseline: BaselineObservation,
    pub observed_from_variant: Value,
    pub fired_detector: Option<String>,
}

/// The evidence type determines which additional observations and identities are required.
#[derive(Clone, Debug)]
pub(crate) enum PairEvidence {
    Boundary {
        case: BaselineObservation,
        control: BaselineObservation,
    },
    NativeFault {
        id: String,
        detector: String,
        case: FaultObservation,
        control: FaultObservation,
    },
    ArtifactFault {
        id: String,
        detector: String,
        case: FaultObservation,
        control: FaultObservation,
    },
    SourceMutation {
        id: String,
        detector: String,
        mutated_server_executable: PathBuf,
        case: FaultObservation,
        control: FaultObservation,
    },
}

/// The report binding returned by the writer for a later matrix-evidence record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PairReportBinding {
    pub path: String,
    pub blake3: String,
}

impl PairReportBinding {
    pub(crate) fn evidence_value(&self) -> Value {
        json!({
            "store": "workspace-evidence",
            "path": self.path,
            "blake3": self.blake3,
        })
    }
}

/// Write an immutable /3 pair report bound to one already inspected release.
///
/// This records supplied measurements and hashes named files; it cannot prove that the
/// producer executed those files. Callers must only supply observations from real runs.
pub(crate) fn write_pair_report(
    repository_root: &Path,
    release: &super::PinnedRelease,
    baseline_server_executable: &Path,
    adapter_executable: &Path,
    row_id: &str,
    case_id: &str,
    control_id: &str,
    contrast_field: &str,
    evidence: PairEvidence,
) -> Result<PairReportBinding, String> {
    let root = repository_root
        .canonicalize()
        .map_err(|error| format!("{}: {error}", repository_root.display()))?;
    if !valid_row_id(row_id) {
        return Err(format!("invalid matrix row identity {row_id:?}"));
    }
    if !super::valid_identifier(case_id) || !super::valid_identifier(control_id) || case_id == control_id {
        return Err("pair report needs distinct valid case and control identities".into());
    }
    if super::contrast_path_tokens(contrast_field).is_none() {
        return Err("pair contrast must be a field name or a valid JSON Pointer".into());
    }

    let baseline_server_digest = executable_digest(baseline_server_executable)?;
    let driver_digest = executable_digest(adapter_executable)?;
    let (kind, mutated_server_digest, case, control) = match evidence {
        PairEvidence::Boundary { case, control } => (
            PairEvidenceKind::Boundary,
            baseline_server_digest.clone(),
            baseline_case(case, PairRole::UnsafeCase)?,
            baseline_case(control, PairRole::ValidControl)?,
        ),
        PairEvidence::NativeFault { id, detector, case, control } => {
            validate_fault_identity(&id, &detector)?;
            (
                PairEvidenceKind::NativeFault { id, detector },
                baseline_server_digest.clone(),
                fault_case(case, PairRole::UnsafeCase)?,
                fault_case(control, PairRole::ValidControl)?,
            )
        }
        PairEvidence::ArtifactFault { id, detector, case, control } => {
            validate_fault_identity(&id, &detector)?;
            (
                PairEvidenceKind::ArtifactFault { id, detector },
                baseline_server_digest.clone(),
                fault_case(case, PairRole::UnsafeCase)?,
                fault_case(control, PairRole::ValidControl)?,
            )
        }
        PairEvidence::SourceMutation { id, detector, mutated_server_executable, case, control } => {
            validate_fault_identity(&id, &detector)?;
            let patch_path = mutation_patch_path(&root, &id)?;
            let (patch, _) = read_regular_file(&patch_path)?;
            let (expect_bytes, _) = read_regular_file(&patch_path.with_file_name("expect"))?;
            let expect = String::from_utf8(expect_bytes)
                .map_err(|error| format!("mutation {id} expectation is not UTF-8: {error}"))?;
            let required_path = root.join("verification/corpus/required.json");
            let (required_bytes, _) = read_regular_file(&required_path)?;
            let required: super::RequiredFile = serde_json::from_slice(&required_bytes)
                .map_err(|error| format!("{}: {error}", required_path.display()))?;
            if !required.mutations.contains(&id) {
                return Err(format!("mutation {id} is not registered as required"));
            }
            let registered_detector = crate::mutation::registered_detector(&expect)
                .map_err(|problem| format!("{}: {problem}", patch_path.with_file_name("expect").display()))?;
            if registered_detector != detector {
                return Err(format!("mutation {id} detector differs from its registered expectation"));
            }
            let patch_digest = blake3::hash(&patch).to_hex().to_string();
            let mutated_server_digest = executable_digest(&mutated_server_executable)?;
            if mutated_server_digest == baseline_server_digest {
                return Err("source mutation requires a distinct mutated server executable".into());
            }
            (
                PairEvidenceKind::Mutation {
                    id,
                    detector,
                    patch_digest,
                },
                mutated_server_digest,
                fault_case(case, PairRole::UnsafeCase)?,
                fault_case(control, PairRole::ValidControl)?,
            )
        }
    };
    let header = PairReportHeader {
        release_id: release.release_id.hex(),
        release_manifest_digest: release.manifest_digest.hex(),
        contrast_field: contrast_field.to_owned(),
        baseline_server_digest,
        mutated_server_digest,
        driver_digest,
        evidence: kind,
    };
    let report_value = encode_pair_report(&header, case_id, control_id, &case, &control);
    let mut bytes = serde_json::to_vec_pretty(&report_value).map_err(|error| error.to_string())?;
    bytes.push(b'\n');

    // Parse our own serialization through the same strict reader that consumes retained reports.
    let parsed = super::parse_pair_report(&bytes).map_err(|problem| format!("invalid pair report: {problem}"))?;
    let (case_id, control_id) = (case_id.to_owned(), control_id.to_owned());
    if parsed.header.release_id != release.release_id.hex()
        || parsed.header.release_manifest_digest != release.manifest_digest.hex()
        || parsed.header.contrast_field != contrast_field
        || parsed.header.baseline_server_digest != header.baseline_server_digest
        || parsed.header.mutated_server_digest != header.mutated_server_digest
        || parsed.header.driver_digest != header.driver_digest
        || parsed.header.evidence != header.evidence
        || parsed.cases.len() != 2
        || !parsed.cases.contains_key(&case_id)
        || !parsed.cases.contains_key(&control_id)
        || parsed.cases[&case_id].role != PairRole::UnsafeCase
        || parsed.cases[&control_id].role != PairRole::ValidControl
        || !super::inputs_differ_only_at(
            &parsed.cases[&case_id].input,
            &parsed.cases[&control_id].input,
            contrast_field,
        )
    {
        return Err("pair report does not bind the inspected release and one-field case/control contrast".into());
    }

    let evidence_root = ensure_evidence_directory(&root)?;
    let row_directory = ensure_child_directory(&ensure_child_directory(&evidence_root, "matrix")?, row_id)?;
    let file_name = format!("{case_id}--{control_id}.json");
    let destination = row_directory.join(&file_name);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&destination)
        .map_err(|error| format!("cannot create immutable pair report {}: {error}", destination.display()))?;
    if let Err(error) = file.write_all(&bytes).and_then(|()| file.sync_all()) {
        drop(file);
        fs::remove_file(&destination).map_err(|cleanup| {
            format!("write pair report failed ({error}); cannot remove partial report {}: {cleanup}", destination.display())
        })?;
        return Err(format!("cannot finish pair report {}: {error}", destination.display()));
    }
    Ok(PairReportBinding {
        path: format!("matrix/{row_id}/{file_name}"),
        blake3: blake3::hash(&bytes).to_hex().to_string(),
    })
}

fn valid_row_id(id: &str) -> bool {
    let Some(number) = id.strip_prefix('A').and_then(|digits| digits.parse::<usize>().ok()) else {
        return false;
    };
    (1..=50).contains(&number) && id == format!("A{number:02}")
}

fn validate_fault_identity(id: &str, detector: &str) -> Result<(), String> {
    if !super::valid_identifier(id) || detector.trim().is_empty() {
        Err("evidence identity and detector must be nonempty".into())
    } else {
        Ok(())
    }
}

fn baseline_case(observation: BaselineObservation, role: PairRole) -> Result<PairReportCase, String> {
    let observed = strict_value(observation.observed_from_baseline)?;
    Ok(PairReportCase {
        role,
        input: strict_value(observation.input)?,
        baseline_expected: strict_value(observation.expected_from_oracle)?,
        baseline_observed: observed.clone(),
        // /3 has a variant slot for every pair. For ordinary observations it repeats the
        // measured same-build result; the boundary kind forbids a second execution claim.
        mutated_observed: observed,
        fired_detector: None,
    })
}

fn fault_case(observation: FaultObservation, role: PairRole) -> Result<PairReportCase, String> {
    Ok(PairReportCase {
        role,
        input: strict_value(observation.baseline.input)?,
        baseline_expected: strict_value(observation.baseline.expected_from_oracle)?,
        baseline_observed: strict_value(observation.baseline.observed_from_baseline)?,
        mutated_observed: strict_value(observation.observed_from_variant)?,
        fired_detector: observation.fired_detector,
    })
}

fn strict_value(value: Value) -> Result<StrictValue, String> {
    serde_json::from_value(value).map_err(|error| format!("pair value is not strict JSON: {error}"))
}

fn encode_pair_report(
    header: &PairReportHeader,
    case_id: &str,
    control_id: &str,
    case: &PairReportCase,
    control: &PairReportCase,
) -> Value {
    let mut header_value = json!({
        "schema": super::PAIR_REPORT_SCHEMA,
        "release_id": header.release_id.clone(),
        "release_manifest_digest": header.release_manifest_digest.clone(),
        "contrast_field": header.contrast_field.clone(),
        "baseline_server_digest": header.baseline_server_digest.clone(),
        "mutated_server_digest": header.mutated_server_digest.clone(),
        "driver_digest": header.driver_digest.clone(),
    });
    let fields = header_value.as_object_mut().expect("JSON object literal");
    match &header.evidence {
        PairEvidenceKind::Boundary => {
            fields.insert("evidence_type".into(), Value::String("boundary".into()));
        }
        PairEvidenceKind::NativeFault { id, detector } => {
            fields.insert("evidence_type".into(), Value::String("native-fault".into()));
            fields.insert("fault_id".into(), Value::String(id.clone()));
            fields.insert("detector".into(), Value::String(detector.clone()));
        }
        PairEvidenceKind::ArtifactFault { id, detector } => {
            fields.insert("evidence_type".into(), Value::String("artifact-fault".into()));
            fields.insert("fault_id".into(), Value::String(id.clone()));
            fields.insert("detector".into(), Value::String(detector.clone()));
        }
        PairEvidenceKind::Mutation { id, detector, patch_digest } => {
            fields.insert("evidence_type".into(), Value::String("source-mutation".into()));
            fields.insert("mutation_id".into(), Value::String(id.clone()));
            fields.insert("detector".into(), Value::String(detector.clone()));
            fields.insert("patch_digest".into(), Value::String(patch_digest.clone()));
            fields.insert("mutation_build".into(), Value::String("success".into()));
        }
    }
    json!([
        header_value,
        encode_pair_case(case_id, case, "unsafe-case"),
        encode_pair_case(control_id, control, "valid-control")
    ])
}

fn encode_pair_case(case_id: &str, case: &PairReportCase, role: &str) -> Value {
    json!({
        "case": case_id,
        "role": role,
        "input": json_value(&case.input),
        "baseline_expected": json_value(&case.baseline_expected),
        "baseline_observed": json_value(&case.baseline_observed),
        "mutated_observed": json_value(&case.mutated_observed),
        "fired_detector": case.fired_detector.clone(),
    })
}

fn json_value(value: &StrictValue) -> Value {
    match value {
        StrictValue::Null => Value::Null,
        StrictValue::Bool(value) => Value::Bool(*value),
        StrictValue::Number(value) => Value::Number(value.clone()),
        StrictValue::String(value) => Value::String(value.clone()),
        StrictValue::Array(values) => Value::Array(values.iter().map(json_value).collect()),
        StrictValue::Object(fields) => Value::Object(
            fields.iter().map(|(key, value)| (key.clone(), json_value(value))).collect(),
        ),
    }
}

fn executable_digest(path: &Path) -> Result<String, String> {
    let (bytes, metadata) = read_regular_file(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o111 == 0 {
            return Err(format!("{} is not executable", path.display()));
        }
    }
    Ok(blake3::hash(&bytes).to_hex().to_string())
}

fn read_regular_file(path: &Path) -> Result<(Vec<u8>, Metadata), String> {
    reject_symlink_file(path)?;
    let mut file = File::open(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let opened = file.metadata().map_err(|error| format!("{}: {error}", path.display()))?;
    let named = fs::symlink_metadata(path).map_err(|error| format!("{}: {error}", path.display()))?;
    if named.file_type().is_symlink() || !same_file(&opened, &named) {
        return Err(format!("{} changed while it was opened", path.display()));
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(|error| format!("{}: {error}", path.display()))?;
    let after = file.metadata().map_err(|error| format!("{}: {error}", path.display()))?;
    let named_after = fs::symlink_metadata(path).map_err(|error| format!("{}: {error}", path.display()))?;
    if named_after.file_type().is_symlink()
        || !same_file(&after, &named_after)
        || bytes.len() as u64 != opened.len()
        || after.len() != opened.len()
    {
        return Err(format!("{} changed while its identity was read", path.display()));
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
        opened.len() == named.len() && opened.is_file() && named.is_file()
    }
}

fn reject_symlink_file(path: &Path) -> Result<(), String> {
    if !path.is_absolute() {
        return Err(format!("{} must be an absolute path", path.display()));
    }
    let mut current = PathBuf::new();
    let components = path.components().peekable();
    for component in components {
        match component {
            Component::Prefix(prefix) => current.push(prefix.as_os_str()),
            Component::RootDir => current.push(component.as_os_str()),
            Component::Normal(name) => {
                current.push(name);
                let metadata = fs::symlink_metadata(&current).map_err(|error| format!("{}: {error}", current.display()))?;
                if metadata.file_type().is_symlink() {
                    return Err(format!("path traverses symlink {}", current.display()));
                }
                if current != path && !metadata.is_dir() {
                    return Err(format!("path component {} is not a directory", current.display()));
                }
            }
            Component::CurDir | Component::ParentDir => {
                return Err(format!("{} must not contain dot path components", path.display()));
            }
        }
    }
    let metadata = fs::symlink_metadata(path).map_err(|error| format!("{}: {error}", path.display()))?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err(format!("{} is not a regular file", path.display()));
    }
    Ok(())
}

fn mutation_patch_path(repository_root: &Path, id: &str) -> Result<PathBuf, String> {
    let root = repository_root.canonicalize().map_err(|error| format!("{}: {error}", repository_root.display()))?;
    Ok(root.join("verification/corpus/mutations").join(id).join("mutation.patch"))
}

fn ensure_evidence_directory(root: &Path) -> Result<PathBuf, String> {
    let working = existing_child_directory(root, ".work")?;
    ensure_child_directory(&working, "evidence")
}

fn existing_child_directory(parent: &Path, name: &str) -> Result<PathBuf, String> {
    let directory = parent.join(name);
    let metadata = fs::symlink_metadata(&directory).map_err(|error| format!("{}: {error}", directory.display()))?;
    if metadata.is_dir() && !metadata.file_type().is_symlink() {
        Ok(directory)
    } else {
        Err(format!("evidence path {} is not a real directory", directory.display()))
    }
}

fn ensure_child_directory(parent: &Path, name: &str) -> Result<PathBuf, String> {
    if name.is_empty() || name == "." || name == ".." || name.contains('/') || name.contains('\\') {
        return Err(format!("invalid evidence directory component {name:?}"));
    }
    let directory = parent.join(name);
    match fs::symlink_metadata(&directory) {
        Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => Ok(directory),
        Ok(_) => Err(format!("evidence path {} is not a real directory", directory.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir(&directory).map_err(|error| format!("cannot create {}: {error}", directory.display()))?;
            Ok(directory)
        }
        Err(error) => Err(format!("{}: {error}", directory.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_SCRATCH: AtomicUsize = AtomicUsize::new(0);

    struct Scratch(PathBuf);

    impl Scratch {
        fn new() -> Self {
            let repository = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .canonicalize()
                .expect("repository root");
            let path = repository.join(".work/tmp").join(format!(
                "matrix-runner-{}-{}",
                std::process::id(),
                NEXT_SCRATCH.fetch_add(1, Ordering::Relaxed),
            ));
            fs::create_dir(&path).expect("exclusive matrix runner scratch directory");
            fs::create_dir(path.join(".work")).expect("scratch work directory");
            fs::create_dir(path.join(".work/tmp")).expect("scratch temp directory");
            Self(path)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).expect("remove matrix runner scratch");
        }
    }

    fn pinned_release() -> super::super::PinnedRelease {
        super::super::PinnedRelease {
            release_id: a2_release::Digest::of(b"inspected release"),
            manifest_digest: a2_release::Digest::of(b"inspected release manifest"),
        }
    }

    fn boundary_pair() -> PairEvidence {
        PairEvidence::Boundary {
            case: BaselineObservation {
                input: json!({"op":{"mul-div":{"a":"-7","b":"3","c":"2"}}}),
                expected_from_oracle: json!("-11"),
                observed_from_baseline: json!("-11"),
            },
            control: BaselineObservation {
                input: json!({"op":{"mul-div":{"a":"7","b":"3","c":"2"}}}),
                expected_from_oracle: json!("10"),
                observed_from_baseline: json!("10"),
            },
        }
    }

    fn fault_pair(detector: &str) -> (FaultObservation, FaultObservation) {
        (
            FaultObservation {
                baseline: BaselineObservation {
                    input: json!({"target":"unsafe","action":"strike"}),
                    expected_from_oracle: json!("safe"),
                    observed_from_baseline: json!("safe"),
                },
                observed_from_variant: json!("unsafe"),
                fired_detector: Some(detector.to_owned()),
            },
            FaultObservation {
                baseline: BaselineObservation {
                    input: json!({"target":"valid","action":"strike"}),
                    expected_from_oracle: json!("valid"),
                    observed_from_baseline: json!("valid"),
                },
                observed_from_variant: json!("valid"),
                fired_detector: None,
            },
        )
    }

    #[cfg(unix)]
    fn executable() -> PathBuf {
        std::env::current_exe().expect("test executable")
    }

    #[test]
    fn boundary_writer_uses_captured_release_identity_and_a_nested_single_field_contrast() {
        let scratch = Scratch::new();
        let release = pinned_release();
        let executable = executable();
        let binding = write_pair_report(
            &scratch.0,
            &release,
            &executable,
            &executable,
            "A01",
            "slice-003",
            "slice-001",
            "/op/mul-div/a",
            boundary_pair(),
        )
        .expect("complete boundary pair report");

        let report_path = scratch.0.join(".work/evidence").join(&binding.path);
        let bytes = fs::read(&report_path).expect("written pair report");
        assert_eq!(blake3::hash(&bytes).to_hex().as_str(), binding.blake3);
        let report = super::super::parse_pair_report(&bytes).expect("strict pair report");
        assert_eq!(report.header.release_id, release.release_id.hex());
        assert_eq!(report.header.release_manifest_digest, release.manifest_digest.hex());
        assert_eq!(report.header.baseline_server_digest, report.header.mutated_server_digest);
        assert_eq!(report.header.driver_digest, crate::evidence::digest_file(&executable).unwrap());
        assert_eq!(report.header.evidence, PairEvidenceKind::Boundary);
        assert!(super::super::inputs_differ_only_at(
            &report.cases["slice-003"].input,
            &report.cases["slice-001"].input,
            "/op/mul-div/a",
        ));
        assert_eq!(
            super::super::evaluate_pair(&report, "slice-003", "slice-001", None).0,
            crate::status::Status::Pass,
        );
        assert_eq!(binding.evidence_value()["store"], "workspace-evidence");
    }

    #[test]
    fn fault_kinds_remain_distinct_and_do_not_claim_a_mutated_server_binary() {
        let scratch = Scratch::new();
        let release = pinned_release();
        let executable = executable();
        for (row, evidence) in [
            ("A08", "native-fault"),
            ("A09", "artifact-fault"),
        ] {
            let (case, control) = fault_pair("recovery-state");
            let kind = if evidence == "native-fault" {
                PairEvidence::NativeFault { id: "native-crash".into(), detector: "recovery-state".into(), case, control }
            } else {
                PairEvidence::ArtifactFault { id: "bad-payload".into(), detector: "recovery-state".into(), case, control }
            };
            let binding = write_pair_report(
                &scratch.0,
                &release,
                &executable,
                &executable,
                row,
                "unsafe-case",
                "valid-control",
                "target",
                kind,
            )
            .expect("complete explicit fault pair");
            let bytes = fs::read(scratch.0.join(".work/evidence").join(binding.path)).unwrap();
            let report = super::super::parse_pair_report(&bytes).expect("strict fault pair report");
            match (evidence, &report.header.evidence) {
                ("native-fault", PairEvidenceKind::NativeFault { id, detector }) => {
                    assert_eq!(id, "native-crash");
                    assert_eq!(detector, "recovery-state");
                }
                ("artifact-fault", PairEvidenceKind::ArtifactFault { id, detector }) => {
                    assert_eq!(id, "bad-payload");
                    assert_eq!(detector, "recovery-state");
                }
                _ => panic!("fault evidence type was conflated"),
            }
            assert_eq!(report.header.baseline_server_digest, report.header.mutated_server_digest);
        }
    }

    #[test]
    fn mutation_writer_requires_a_distinct_executable_and_uses_the_registered_patch_bytes() {
        let scratch = Scratch::new();
        let release = pinned_release();
        let repository = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("repository root");
        let mutation_root = scratch.0.join("verification/corpus/mutations/floor-to-truncation");
        fs::create_dir_all(&mutation_root).expect("mutation fixture directory");
        fs::copy(
            repository.join("verification/corpus/required.json"),
            scratch.0.join("verification/corpus/required.json"),
        )
        .expect("copy required mutation identities");
        for name in ["expect", "mutation.patch"] {
            fs::copy(repository.join("verification/corpus/mutations/floor-to-truncation").join(name), mutation_root.join(name))
                .expect("copy registered mutation fixture");
        }
        let baseline = executable();
        let variant = scratch.0.join(".work/tmp/mutated-server");
        fs::copy(&baseline, &variant).expect("copy variant executable");
        OpenOptions::new().append(true).open(&variant).unwrap().write_all(b"distinct built variant").unwrap();
        let registered = super::super::mutation_detector(&scratch.0, "floor-to-truncation")
            .expect("read mutation registration")
            .expect("registered mutation");
        let (case, control) = fault_pair(&registered.detector);
        let binding = write_pair_report(
            &scratch.0,
            &release,
            &baseline,
            &baseline,
            "A01",
            "unsafe-case",
            "valid-control",
            "target",
            PairEvidence::SourceMutation {
                id: "floor-to-truncation".into(),
                detector: registered.detector.clone(),
                mutated_server_executable: variant,
                case,
                control,
            },
        )
        .expect("registered source mutation pair");
        let bytes = fs::read(scratch.0.join(".work/evidence").join(binding.path)).unwrap();
        let report = super::super::parse_pair_report(&bytes).expect("strict mutation pair report");
        assert_eq!(
            report.header.evidence,
            PairEvidenceKind::Mutation {
                id: "floor-to-truncation".into(),
                detector: registered.detector,
                patch_digest: registered.patch_digest,
            },
        );
    }

    #[cfg(unix)]
    #[test]
    fn writer_rejects_symlinked_executable_inputs() {
        use std::os::unix::fs::symlink;

        let scratch = Scratch::new();
        let executable = executable();
        let linked_executable = scratch.0.join(".work/tmp/linked-server");
        symlink(&executable, &linked_executable).expect("create executable symlink");
        let error = write_pair_report(
            &scratch.0,
            &pinned_release(),
            &linked_executable,
            &executable,
            "A01",
            "slice-003",
            "slice-001",
            "/op/mul-div/a",
            boundary_pair(),
        )
        .expect_err("symlinked executable is not a stable identity");
        assert!(error.contains("symlink"));
        assert!(!scratch.0.join(".work/evidence").exists());
    }

    #[test]
    fn writer_rejects_multi_field_and_structural_contrasts_without_creating_a_report() {
        let scratch = Scratch::new();
        let release = pinned_release();
        let executable = executable();
        let evidence = PairEvidence::Boundary {
            case: BaselineObservation {
                input: json!({"target":"unsafe","action":"strike"}),
                expected_from_oracle: json!("safe"),
                observed_from_baseline: json!("safe"),
            },
            control: BaselineObservation {
                input: json!({"target":"valid","action":"guard"}),
                expected_from_oracle: json!("valid"),
                observed_from_baseline: json!("valid"),
            },
        };
        assert!(write_pair_report(
            &scratch.0,
            &release,
            &executable,
            &executable,
            "A01",
            "unsafe-case",
            "valid-control",
            "target",
            evidence,
        )
        .is_err());

        let structural = PairEvidence::Boundary {
            case: BaselineObservation {
                input: json!({"op":"noop"}),
                expected_from_oracle: json!("noop"),
                observed_from_baseline: json!("noop"),
            },
            control: BaselineObservation {
                input: json!({"op":{"a":"1","b":"2"}}),
                expected_from_oracle: json!({"a":"1","b":"2"}),
                observed_from_baseline: json!({"a":"1","b":"2"}),
            },
        };
        assert!(write_pair_report(
            &scratch.0,
            &release,
            &executable,
            &executable,
            "A01",
            "unsafe-case",
            "valid-control",
            "op",
            structural,
        )
        .is_err());
        assert!(!scratch.0.join(".work/evidence").exists());
    }
}

