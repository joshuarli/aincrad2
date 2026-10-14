//! Strict request boundary for the actual-executable A42 matrix producer.

use std::path::{Path, PathBuf};
use std::{fs::File, io::Read};

use serde::Deserialize;

use crate::matrix::runner::PairReportBinding;
use crate::matrix_server::{self, A42Error, A42PairInputs};

const REQUEST_SCHEMA: &str = "a2-matrix-a42-inputs/1";
const MAX_REQUEST_BYTES: u64 = 64 * 1024;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct A42Request {
    schema: String,
    release_directory: PathBuf,
    server_executable: PathBuf,
    database_url: String,
}

/// Run A42 from one closed request file and return the binding written by the producer.
/// The adapter subject is always this process; the request cannot nominate a substitute.
pub(crate) fn run(root: &Path, request_file: &Path, guard: &crate::child_group::ReapingGuard<'_>) -> Result<PairReportBinding, A42Error> {
    let request = read_request(request_file)?;
    validate_request(&request)?;

    let inspected_release = a2_release::inspect(&request.release_directory)
        .map_err(|error| A42Error::Release(error.to_string()))?;
    let adapter_executable = std::env::current_exe().map_err(|error| A42Error::InvalidInput {
        field: "adapter_executable",
        reason: format!("cannot resolve the running adapter executable: {error}"),
    })?;
    let inputs = A42PairInputs::new(
        root,
        &request.release_directory,
        &inspected_release,
        &request.server_executable,
        &adapter_executable,
        &request.database_url,
    )?;

    matrix_server::produce_a42_pair(inputs, guard)
}

fn read_request(path: &Path) -> Result<A42Request, A42Error> {
    // The dossier loader uses the same strict decoder but reads arbitrary file sizes.
    // This command's caller-supplied request is small and gets a fixed read ceiling.
    let file = File::open(path).map_err(|error| A42Error::Path {
        path: path.to_owned(),
        reason: error.to_string(),
    })?;
    let mut bytes = Vec::new();
    file.take(MAX_REQUEST_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| A42Error::Path {
            path: path.to_owned(),
            reason: error.to_string(),
        })?;
    if bytes.len() as u64 > MAX_REQUEST_BYTES {
        return Err(A42Error::InvalidInput {
            field: "request_file",
            reason: format!("request exceeds {MAX_REQUEST_BYTES} bytes"),
        });
    }
    a2_release::decode_json(&bytes, "A42 request").map_err(|error| A42Error::Path {
        path: path.to_owned(),
        reason: error.to_string(),
    })
}

fn validate_request(request: &A42Request) -> Result<(), A42Error> {
    if request.schema != REQUEST_SCHEMA {
        return Err(A42Error::InvalidInput {
            field: "schema",
            reason: format!("expected {REQUEST_SCHEMA}"),
        });
    }
    require_absolute(&request.release_directory, "release_directory")?;
    require_absolute(&request.server_executable, "server_executable")
}

fn require_absolute(path: &Path, field: &'static str) -> Result<(), A42Error> {
    if path.is_absolute() {
        Ok(())
    } else {
        Err(A42Error::InvalidInput {
            field,
            reason: "path must be absolute".into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::OnceLock;

    fn run(root: &Path, request: &Path) -> Result<PairReportBinding,A42Error> {
        let mut owner = crate::child_group::InvocationOwner::new(std::time::Duration::from_secs(2));
        let result = { let guard = crate::child_group::ReapingGuard::test_guard(&owner); super::run(root,request,&guard) };
        match (result,owner.shutdown()) {
            (result,Ok(())) => result,
            (Ok(_),Err(reason)) => Err(A42Error::Cleanup { action: "invocation shutdown".into(),reason }),
            (Err(primary),Err(cleanup)) => Err(A42Error::Cleanup { action: "invocation shutdown".into(),reason: format!("{primary}; {cleanup}") }),
        }
    }

    static NEXT_SCRATCH: AtomicUsize = AtomicUsize::new(0);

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
                "matrix-server-cli-{}-{}",
                std::process::id(),
                NEXT_SCRATCH.fetch_add(1, Ordering::Relaxed),
            ));
            fs::create_dir(&path).expect("exclusive CLI test scratch directory");
            Self(path)
        }

        fn path(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }

        fn request_file(&self, contents: &[u8]) -> PathBuf {
            let path = self.path("request.json");
            fs::write(&path, contents).expect("write request fixture");
            path
        }

        fn request_contents(&self, release_directory: &Path, server_executable: &Path) -> Vec<u8> {
            serde_json::to_vec(&serde_json::json!({
                "schema": REQUEST_SCHEMA,
                "release_directory": release_directory,
                "server_executable": server_executable,
                "database_url": "postgres://tester@127.0.0.1:55432/a42",
            }))
            .expect("serialize request fixture")
        }

        fn release(&self) -> a2_release::InspectedRelease {
            static RELEASE: OnceLock<a2_release::LoadedRelease> = OnceLock::new();
            let loaded = RELEASE.get_or_init(|| {
                let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
                a2_cardinal::release::compile_release(
                    a2_cardinal::release::BuildOptions {
                        world: content.clone(),
                        battle: content.clone(),
                        narration: content,
                        overlays: Vec::new(),
                        players: Some(3),
                        floors: Some(1),
                        calibration: None,
                    },
                    &a2_release::EngineDescriptor::current(),
                )
                .expect("synthetic release fixture")
            });
            let path = self.path("release");
            loaded.write_to(&path).expect("write synthetic release fixture");
            a2_release::inspect(&path).expect("inspect synthetic release fixture")
        }

        fn fake_server(&self, marker: &Path) -> PathBuf {
            let path = self.path("fake-server.sh");
            fs::write(
                &path,
                format!("#!/bin/sh\nprintf started > '{}'\n", marker.display()),
            )
            .expect("write fake server");
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mut permissions = fs::metadata(&path).unwrap().permissions();
                permissions.set_mode(0o755);
                fs::set_permissions(&path, permissions).unwrap();
            }
            path
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).expect("remove owned CLI test scratch directory");
        }
    }

    #[test]
    fn strict_request_loader_rejects_unknown_duplicate_and_missing_fields() {
        let scratch = Scratch::new();
        let release = scratch.path("release");
        let server = scratch.path("server");
        let valid = String::from_utf8(scratch.request_contents(&release, &server)).unwrap();

        let unknown = valid.replacen("}", ",\"adapter_executable\":\"/tmp/forbidden\"}", 1);
        let request_file = scratch.request_file(unknown.as_bytes());
        assert!(read_request(&request_file).is_err());

        let duplicate = valid.replacen(
            &format!("\"schema\":\"{REQUEST_SCHEMA}\""),
            &format!("\"schema\":\"{REQUEST_SCHEMA}\",\"schema\":\"{REQUEST_SCHEMA}\""),
            1,
        );
        let request_file = scratch.request_file(duplicate.as_bytes());
        assert!(read_request(&request_file).is_err());

        let mut missing: serde_json::Value = serde_json::from_str(&valid).unwrap();
        missing.as_object_mut().unwrap().remove("server_executable");
        let request_file = scratch.request_file(&serde_json::to_vec(&missing).unwrap());
        assert!(read_request(&request_file).is_err());

        let oversized = vec![b' '; MAX_REQUEST_BYTES as usize + 1];
        let request_file = scratch.request_file(&oversized);
        assert!(matches!(
            read_request(&request_file),
            Err(A42Error::InvalidInput { field: "request_file", .. })
        ));
    }

    #[test]
    fn wrong_schema_and_relative_paths_fail_before_producer_dispatch() {
        let scratch = Scratch::new();
        let root = scratch.0.canonicalize().expect("absolute test root");
        let server = scratch.path("server");
        let wrong_schema = serde_json::json!({
            "schema": "a2-matrix-a42-inputs/0",
            "release_directory": scratch.path("missing-release"),
            "server_executable": server,
            "database_url": "postgres://tester@127.0.0.1:55432/a42",
        });
        let request_file = scratch.request_file(&serde_json::to_vec(&wrong_schema).unwrap());
        assert!(matches!(
            run(&root, &request_file),
            Err(A42Error::InvalidInput { field: "schema", .. })
        ));

        let relative_path = serde_json::json!({
            "schema": REQUEST_SCHEMA,
            "release_directory": "relative/release",
            "server_executable": server,
            "database_url": "postgres://tester@127.0.0.1:55432/a42",
        });
        let request_file = scratch.request_file(&serde_json::to_vec(&relative_path).unwrap());
        assert!(matches!(
            run(&root, &request_file),
            Err(A42Error::InvalidInput { field: "release_directory", .. })
        ));

        let relative_server = serde_json::json!({
            "schema": REQUEST_SCHEMA,
            "release_directory": scratch.path("missing-release"),
            "server_executable": "relative/server",
            "database_url": "postgres://tester@127.0.0.1:55432/a42",
        });
        let request_file = scratch.request_file(&serde_json::to_vec(&relative_server).unwrap());
        assert!(matches!(
            run(&root, &request_file),
            Err(A42Error::InvalidInput { field: "server_executable", .. })
        ));
    }

    #[test]
    fn an_uninspectable_release_stops_before_server_cli_dispatch() {
        let scratch = Scratch::new();
        let root = scratch.0.canonicalize().expect("absolute test root");
        let marker = scratch.path("server-was-started");
        let server = scratch.fake_server(&marker);

        let request = scratch.request_contents(&scratch.path("missing-release"), &server);
        let request_file = scratch.request_file(&request);
        assert!(matches!(run(&root, &request_file), Err(A42Error::Release(_))));
        assert!(!marker.exists());
    }

    #[test]
    fn invalid_database_url_fails_constructor_before_server_cli_dispatch() {
        let scratch = Scratch::new();
        let root = scratch.0.canonicalize().expect("absolute test root");
        scratch.release();
        let marker = scratch.path("server-was-started");
        let server = scratch.fake_server(&marker);
        let request = serde_json::json!({
            "schema": REQUEST_SCHEMA,
            "release_directory": scratch.path("release"),
            "server_executable": server,
            "database_url": "postgres://tester:secret@127.0.0.1:55432/a42",
        });
        let request_file = scratch.request_file(&serde_json::to_vec(&request).unwrap());
        let result = run(&root, &request_file);
        assert!(matches!(
            result,
            Err(A42Error::InvalidInput { field: "database_url", .. })
        ));
        assert!(!marker.exists());
    }
}
