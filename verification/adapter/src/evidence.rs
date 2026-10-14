//! The retained evidence record of one run: which profile, which binaries, which cases,
//! what each side answered. Schema `a2-verification-evidence/2`. Written under
//! `.work/evidence/`; it is a report of what ran, never an input to a decision.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::compare::CaseReport;

pub const SCHEMA: &str = "a2-verification-evidence/2";
pub const MUTATION_DETECTION_SCHEMA: &str = "a2-verification-mutation-detection/3";
pub const MUTATION_CERTIFICATES_SCHEMA: &str = "a2-mutation-certificates/2";

#[derive(Serialize)]
pub struct Binary {
    pub role: String,
    pub blake3: String,
}

#[derive(Serialize)]
pub struct MutationEvidence {
    pub id: String,
    /// `semantic` or `harness`.
    pub class: String,
    pub patch_blake3: String,
    pub expect_blake3: String,
    pub mutated_adapter_blake3: String,
    pub detector: String,
    pub expected_failing_cases: Vec<String>,
    pub failing_cases: Vec<String>,
    pub unmutated_mismatches: usize,
    pub detected: bool,
    #[serde(skip)]
    pub(crate) artifacts: RetainedMutationArtifacts,
}

/// A retained file and the identity that the mutation runner observed when it returned.
#[derive(Clone, Debug)]
pub(crate) struct RetainedArtifact {
    pub(crate) evidence_root: PathBuf,
    pub(crate) path: PathBuf,
    pub(crate) blake3: String,
    pub(crate) byte_len: u64,
    pub(crate) mode: u32,
}

impl RetainedArtifact {
    pub(crate) fn verify(&self) -> Result<Vec<u8>, String> {
        let bytes = read_regular_beneath(&self.evidence_root, &self.path)?;
        let metadata = std::fs::symlink_metadata(&self.path)
            .map_err(|error| format!("{}: {error}", self.path.display()))?;
        #[cfg(unix)]
        let mode = {
            use std::os::unix::fs::PermissionsExt;
            metadata.permissions().mode() & 0o777
        };
        #[cfg(not(unix))]
        let mode = self.mode;
        if mode != self.mode {
            return Err(format!("retained artifact permissions changed: {}", self.path.display()));
        }
        if bytes.len() as u64 != self.byte_len || digest_bytes(&bytes) != self.blake3 {
            return Err(format!("retained artifact bytes changed: {}", self.path.display()));
        }
        Ok(bytes)
    }
}

#[derive(Clone, Debug)]
pub(crate) struct RetainedProcessOutput {
    pub(crate) stdout: RetainedArtifact,
    pub(crate) stderr: RetainedArtifact,
    pub(crate) exit_code: Option<i32>,
}

#[derive(Clone, Debug)]
pub(crate) enum RetainedDetectorRun {
    Report { report: RetainedArtifact, output: RetainedProcessOutput },
    ReleaseCorpus { output: RetainedProcessOutput },
}

/// Exact source and run artifacts available to a dossier before it removes its staged tree.
#[derive(Clone, Debug)]
pub(crate) enum RetainedMutationArtifacts {
    Semantic {
        source_root: PathBuf,
        patch: PathBuf,
        expect: PathBuf,
        clean_build: RetainedProcessOutput,
        mutant_build: RetainedProcessOutput,
        clean_run: RetainedDetectorRun,
        mutant_run: RetainedDetectorRun,
        clean_adapter: RetainedArtifact,
        mutated_adapter: RetainedArtifact,
    },
    HarnessSelfTest {
        source_root: PathBuf,
        patch: PathBuf,
        expect: PathBuf,
        clean_test: RetainedProcessOutput,
        mutant_test: RetainedProcessOutput,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MutationArtifactReference {
    pub(crate) path: String,
    pub(crate) byte_len: u64,
    pub(crate) blake3: String,
    pub(crate) mode: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MutationSourceReferences {
    pub(crate) patch: MutationArtifactReference,
    pub(crate) expect: MutationArtifactReference,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MutationProcessReferences {
    pub(crate) stdout: MutationArtifactReference,
    pub(crate) stderr: MutationArtifactReference,
    /// A signal termination is null; an absent field is malformed evidence.
    #[serde(deserialize_with = "deserialize_required_exit_code")]
    pub(crate) exit_code: Option<i32>,
}

fn deserialize_required_exit_code<'de, D>(deserializer: D) -> Result<Option<i32>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Option::<i32>::deserialize(deserializer)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MutationReportRunReferences {
    pub(crate) report: MutationArtifactReference,
    pub(crate) output: MutationProcessReferences,
}

/// Normalized, closed-role artifact inventory for one fresh mutation execution.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) enum MutationArtifactDescriptor {
    Report {
        source: MutationSourceReferences,
        clean_build: MutationProcessReferences,
        mutant_build: MutationProcessReferences,
        clean_run: MutationReportRunReferences,
        mutant_run: MutationReportRunReferences,
        clean_adapter: MutationArtifactReference,
        mutated_adapter: MutationArtifactReference,
    },
    ReleaseCorpus {
        source: MutationSourceReferences,
        clean_build: MutationProcessReferences,
        mutant_build: MutationProcessReferences,
        clean_run: MutationProcessReferences,
        mutant_run: MutationProcessReferences,
        clean_adapter: MutationArtifactReference,
        mutated_adapter: MutationArtifactReference,
    },
    SelfTest {
        source: MutationSourceReferences,
        clean_test: MutationProcessReferences,
        mutant_test: MutationProcessReferences,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MutationCertificate {
    pub(crate) detection: DetectionRecord,
    pub(crate) artifacts: MutationArtifactDescriptor,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MutationCertificateEnvelope {
    pub(crate) schema: String,
    pub(crate) records: Vec<MutationCertificate>,
}

pub(crate) fn read_regular_beneath(root: &Path, path: &Path) -> Result<Vec<u8>, String> {
    if !root.is_absolute() || !path.is_absolute() {
        return Err("retained artifact paths must be absolute".into());
    }
    let relative = path.strip_prefix(root).map_err(|_| {
        format!("retained artifact escapes its trusted root: {}", path.display())
    })?;
    let root_metadata = std::fs::symlink_metadata(root).map_err(|error| format!("{}: {error}", root.display()))?;
    if root_metadata.file_type().is_symlink() || !root_metadata.file_type().is_dir() {
        return Err(format!("trusted artifact root is not a real directory: {}", root.display()));
    }
    let components: Vec<_> = relative.components().collect();
    if components.is_empty()
        || components.iter().any(|component| {
            matches!(component, std::path::Component::ParentDir | std::path::Component::RootDir | std::path::Component::Prefix(_))
        })
    {
        return Err(format!("invalid retained artifact path: {}", path.display()));
    }
    let mut current = root.to_path_buf();
    for (index, component) in components.iter().enumerate() {
        current.push(component.as_os_str());
        let metadata = std::fs::symlink_metadata(&current).map_err(|error| format!("{}: {error}", current.display()))?;
        if metadata.file_type().is_symlink() {
            return Err(format!("retained artifact path contains a symlink: {}", current.display()));
        }
        let final_component = index + 1 == components.len();
        if final_component {
            if !metadata.file_type().is_file() {
                return Err(format!("retained artifact is not a regular file: {}", current.display()));
            }
        } else if !metadata.file_type().is_dir() {
            return Err(format!("retained artifact parent is not a directory: {}", current.display()));
        }
    }
    std::fs::read(path).map_err(|error| format!("{}: {error}", path.display()))
}

#[derive(Serialize)]
pub struct FixtureEvidence {
    pub valid_sets: Vec<String>,
    pub invalid_records: Vec<String>,
}

#[derive(Serialize)]
pub struct Evidence {
    pub schema: &'static str,
    pub profile: String,
    pub wire_version: u32,
    pub binaries: Vec<Binary>,
    pub corpus_blake3: String,
    pub cases: Vec<CaseReport>,
    pub fixtures: FixtureEvidence,
    pub mutation: MutationEvidence,
}

pub fn digest_file(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    Ok(digest_bytes(&bytes))
}

/// Returns a path to the executable image currently held by this process for identity hashing.
#[cfg(target_os = "linux")]
pub(crate) fn executing_executable_path() -> Result<PathBuf, String> {
    // The kernel-provided procfs link continues to identify this image after its pathname is
    // replaced or unlinked. Reading or canonicalizing the link would lose that inode identity.
    Ok(crate::child_group::executing_driver().to_path_buf())
}

/// Keeps the existing path lookup on platforms without Linux's executable-image procfs link.
#[cfg(not(target_os = "linux"))]
pub(crate) fn executing_executable_path() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|error| error.to_string())
}

pub fn digest_bytes(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

pub fn write(path: &Path, evidence: &Evidence) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    // serde_json's map type is ordered by key, and structs by field order: the file is
    // byte-stable for equal inputs.
    let mut text = serde_json::to_string_pretty(evidence).map_err(|e| e.to_string())?;
    text.push('\n');
    std::fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// Source and tool identities for the exact mutation detector that ran. Each variant
/// carries only identities that apply to that detector kind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum DetectionSubject {
    OracleCompared {
        engine_blake3: String,
        engine_inputs_blake3: String,
        adapter_blake3: String,
        adapter_source_blake3: String,
        launcher_blake3: String,
        oracle_blake3: String,
        profile_id: String,
        profile_blake3: String,
        corpus_blake3: String,
    },
    NativeChoicePrivacy {
        engine_blake3: String,
        engine_inputs_blake3: String,
        adapter_blake3: String,
        adapter_source_blake3: String,
        launcher_blake3: String,
        profile_id: String,
        profile_blake3: String,
        corpus_blake3: String,
    },
    ReleaseCorpus {
        engine_blake3: String,
        engine_inputs_blake3: String,
        adapter_blake3: String,
        adapter_source_blake3: String,
        launcher_blake3: String,
        oracle_blake3: String,
        profile_id: String,
        profile_blake3: String,
        corpus_blake3: String,
        release_blake3: String,
    },
    HarnessSelfTest {
        engine_inputs_blake3: String,
        adapter_source_blake3: String,
        launcher_blake3: String,
        test: String,
    },
}

/// The retained outcome of running one mutation, written by the mutation harness and
/// read by `mutations check`. Every subject component is recomputed from current inputs;
/// a record for another source, executable, corpus, profile, or patch does not count.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DetectionRecord {
    pub schema: String,
    pub id: String,
    /// `semantic` mutates production; `harness` mutates the adapter or comparison.
    pub class: String,
    pub detector: String,
    pub detected: bool,
    pub subject: DetectionSubject,
    pub patch_blake3: String,
    pub expect_blake3: String,
    pub expected_failing_cases: Vec<String>,
    pub failing_cases: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn executing_executable_hash_survives_same_path_replacement() {
        use std::io::{Read, Write};
        use std::process::{Child, Command, Stdio};

        const CHILD_MODE: &str = "A2_TEST_EXECUTING_IMAGE_CHILD";
        const TEST_NAME: &str = "evidence::tests::executing_executable_hash_survives_same_path_replacement";
        if std::env::var_os(CHILD_MODE).is_some() {
            let mut expected = String::new();
            std::io::stdin().read_to_string(&mut expected).unwrap();
            let executable = executing_executable_path().unwrap();
            let metadata = std::fs::metadata(&executable).unwrap();
            assert!(metadata.is_file());
            use std::os::unix::fs::PermissionsExt;
            assert_ne!(metadata.permissions().mode() & 0o111, 0);
            assert_eq!(digest_file(&executable).unwrap(), expected);
            return;
        }

        struct Scratch(PathBuf);
        impl Drop for Scratch {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        struct RunningChild(Option<Child>);
        impl Drop for RunningChild {
            fn drop(&mut self) {
                if let Some(child) = &mut self.0 {
                    if !matches!(child.try_wait(), Ok(Some(_))) {
                        let _ = child.kill();
                        let _ = child.wait();
                    }
                }
            }
        }

        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        let scratch_path = repo.join(".work/tmp/harness/executing-image").join(std::process::id().to_string());
        std::fs::create_dir_all(scratch_path.parent().unwrap()).unwrap();
        std::fs::create_dir(&scratch_path).unwrap();
        let _scratch = Scratch(scratch_path.clone());
        let executable = std::env::current_exe().unwrap();
        let copied_executable = scratch_path.join("adapter-test");
        std::fs::copy(executable, &copied_executable).unwrap();
        let expected_digest = digest_file(&copied_executable).unwrap();
        let replacement = b"replacement executable bytes";
        let replacement_digest = digest_bytes(replacement);
        assert_ne!(expected_digest, replacement_digest);

        let mut child = RunningChild(Some(
            Command::new(&copied_executable)
                .args(["--exact", TEST_NAME])
                .env(CHILD_MODE, "1")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap(),
        ));
        std::fs::remove_file(&copied_executable).unwrap();
        std::fs::write(&copied_executable, replacement).unwrap();
        assert_eq!(digest_file(&copied_executable).unwrap(), replacement_digest);
        child
            .0
            .as_mut()
            .unwrap()
            .stdin
            .take()
            .unwrap()
            .write_all(expected_digest.as_bytes())
            .unwrap();
        let output = child.0.take().unwrap().wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "child hash check failed: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn artifact_reference(path: &str) -> serde_json::Value {
        serde_json::json!({"path":path,"byte_len":17,"blake3":"a".repeat(64),"mode":420})
    }

    fn process_references(prefix: &str) -> serde_json::Value {
        serde_json::json!({
            "stdout":artifact_reference(&format!("{prefix}.stdout")),
            "stderr":artifact_reference(&format!("{prefix}.stderr")),
            "exit_code":0
        })
    }

    fn certificate_envelope() -> serde_json::Value {
        let output = |prefix: &str| process_references(prefix);
        serde_json::json!({
            "schema":MUTATION_CERTIFICATES_SCHEMA,
            "records":[{
                "detection":{
                    "schema":MUTATION_DETECTION_SCHEMA,
                    "id":"sample",
                    "class":"semantic",
                    "detector":"result-mismatch",
                    "detected":true,
                    "subject":{
                        "kind":"oracle-compared",
                        "engine_blake3":"1".repeat(64),
                        "engine_inputs_blake3":"2".repeat(64),
                        "adapter_blake3":"3".repeat(64),
                        "adapter_source_blake3":"4".repeat(64),
                        "launcher_blake3":"5".repeat(64),
                        "oracle_blake3":"6".repeat(64),
                        "profile_id":"reference-v1",
                        "profile_blake3":"7".repeat(64),
                        "corpus_blake3":"8".repeat(64)
                    },
                    "patch_blake3":"9".repeat(64),
                    "expect_blake3":"b".repeat(64),
                    "expected_failing_cases":["case-a"],
                    "failing_cases":["case-a"]
                },
                "artifacts":{
                    "kind":"report",
                    "source":{
                        "patch":artifact_reference("source/patch"),
                        "expect":artifact_reference("source/expect")
                    },
                    "clean_build":output("clean.build"),
                    "mutant_build":output("mutant.build"),
                    "clean_run":{
                        "report":artifact_reference("clean.report"),
                        "output":output("clean.run")
                    },
                    "mutant_run":{
                        "report":artifact_reference("mutant.report"),
                        "output":output("mutant.run")
                    },
                    "clean_adapter":artifact_reference("clean.adapter"),
                    "mutated_adapter":artifact_reference("mutated.adapter")
                }
            }]
        })
    }

    fn decode_certificate(value: &serde_json::Value) -> Result<MutationCertificateEnvelope, String> {
        let bytes = serde_json::to_vec(value).map_err(|error| error.to_string())?;
        a2_release::decode_json(&bytes, "mutation certificates").map_err(|error| error.to_string())
    }

    #[test]
    fn mutation_certificate_wire_types_reject_unknown_duplicate_and_missing_fields() {
        let valid = certificate_envelope();
        let parsed = decode_certificate(&valid).unwrap();
        assert_eq!(parsed.schema, MUTATION_CERTIFICATES_SCHEMA);
        assert_eq!(parsed.records.len(), 1);

        let mut signal_termination = valid.clone();
        signal_termination["records"][0]["artifacts"]["clean_build"]["exit_code"] = serde_json::Value::Null;
        let signal_termination = decode_certificate(&signal_termination).unwrap();
        let MutationArtifactDescriptor::Report { clean_build, .. } = &signal_termination.records[0].artifacts else {
            panic!("fixture should use the report artifact role");
        };
        assert_eq!(clean_build.exit_code, None);

        let mut unknown_envelope = valid.clone();
        unknown_envelope["extra"] = serde_json::json!(true);
        assert!(decode_certificate(&unknown_envelope).is_err());

        let mut unknown_certificate = valid.clone();
        unknown_certificate["records"][0]["extra"] = serde_json::json!(true);
        assert!(decode_certificate(&unknown_certificate).is_err());

        let mut unknown_reference = valid.clone();
        unknown_reference["records"][0]["artifacts"]["source"]["patch"]["extra"] = serde_json::json!(true);
        assert!(decode_certificate(&unknown_reference).is_err());

        let mut unknown_role = valid.clone();
        unknown_role["records"][0]["artifacts"]["kind"] = serde_json::json!("other");
        assert!(decode_certificate(&unknown_role).is_err());

        let mut missing_reference = valid.clone();
        missing_reference["records"][0]["artifacts"]["source"]
            .as_object_mut()
            .unwrap()
            .remove("patch");
        assert!(decode_certificate(&missing_reference).is_err());

        let mut missing_process_output = valid.clone();
        missing_process_output["records"][0]["artifacts"]["mutant_run"]["output"]
            .as_object_mut()
            .unwrap()
            .remove("stderr");
        assert!(decode_certificate(&missing_process_output).is_err());

        let mut missing_exit_status = valid.clone();
        missing_exit_status["records"][0]["artifacts"]["clean_build"]
            .as_object_mut()
            .unwrap()
            .remove("exit_code");
        assert!(decode_certificate(&missing_exit_status).is_err());

        let encoded = serde_json::to_string(&valid).unwrap();
        let duplicate_reference = encoded.replacen(
            "\"path\":\"source/patch\"",
            "\"path\":\"source/patch\",\"path\":\"source/other\"",
            1,
        );
        assert_ne!(encoded, duplicate_reference);
        assert!(a2_release::decode_json::<MutationCertificateEnvelope>(
            duplicate_reference.as_bytes(),
            "mutation certificates"
        )
        .is_err());
    }

    #[test]
    fn old_detection_records_without_a_strict_subject_are_rejected() {
        let old = r#"{
            "id":"example",
            "class":"semantic",
            "detector":"result-mismatch",
            "detected":true,
            "patch_blake3":"00",
            "expect_blake3":"11",
            "expected_failing_cases":["case"],
            "failing_cases":["case"]
        }"#;

        assert!(serde_json::from_str::<DetectionRecord>(old).is_err());
        let unknown_kind = r#"{
            "schema":"a2-verification-mutation-detection/3",
            "id":"example",
            "class":"semantic",
            "detector":"result-mismatch",
            "detected":true,
            "subject":{"kind":"other"},
            "patch_blake3":"00",
            "expect_blake3":"11",
            "expected_failing_cases":["case"],
            "failing_cases":["case"]
        }"#;
        assert!(serde_json::from_str::<DetectionRecord>(unknown_kind).is_err());
    }
}
