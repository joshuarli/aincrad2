use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

struct Scratch(PathBuf);

impl Scratch {
    fn create() -> Self {
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH).expect("clock is after epoch").as_nanos();
        let path = std::env::temp_dir().join(format!("protocol-export-roots-{}-{nonce}", std::process::id()));
        fs::create_dir(&path).expect("create isolated invocation roots");
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            fs::remove_dir_all(&self.0).expect("remove isolated invocation roots");
        }
    }
}

#[test]
fn one_exporter_binary_reads_and_writes_each_invocation_root() {
    let source_root = PathBuf::from(std::env::var_os("A2_PROTOCOL_EXPORT_ROOT").expect("invocation root is set"));
    let scratch = Scratch::create();
    let first = scratch.0.join("first");
    let second = scratch.0.join("second");
    let base_version = protocol_version(&source_root.join("crates/protocol/src/lib.rs"));
    let next_version = base_version.checked_add(1).expect("protocol version has room for a witness");
    create_invocation_root(&source_root, &first, base_version);
    create_invocation_root(&source_root, &second, next_version);

    for (root, version) in [(&first, base_version), (&second, next_version)] {
        let output = Command::new(env!("CARGO_BIN_EXE_a2-protocol-export"))
            .arg("--write")
            .env("A2_PROTOCOL_EXPORT_ROOT", root)
            .output()
            .expect("start compiled protocol exporter");
        assert!(output.status.success(), "export failed for {}: {}", root.display(), String::from_utf8_lossy(&output.stderr));
        let generated = fs::read_to_string(root.join("packages/sdk/src/raw/generated.ts")).expect("read invocation output");
        assert!(generated.contains(&format!("PROTOCOL_VERSION: {version},")), "wrong protocol source selected for {}", root.display());
        assert!(root.join("tests/conformance/sdk-enum-variants.json").is_file());
        assert!(root.join("tools/protocol-export/tests/enum-oracle-generated.rs").is_file());
    }
}

fn create_invocation_root(source_root: &Path, destination: &Path, version: u32) {
    let crates = destination.join("crates");
    fs::create_dir_all(&crates).expect("create synthetic crates directory");
    let protocol_source = source_root.join("crates/protocol/src");
    let protocol_destination = crates.join("protocol/src");
    copy_directory(&protocol_source, &protocol_destination);
    let protocol_lib = protocol_destination.join("lib.rs");
    let source = fs::read_to_string(&protocol_lib).expect("read copied protocol root");
    let original = protocol_version_line(&source);
    let replacement = format!("pub const PROTOCOL_VERSION: u32 = {version};");
    let updated = source.replace(original, &replacement);
    fs::write(protocol_lib, updated).expect("set invocation protocol version");

    for name in ["base", "release", "runtime", "server", "gateway"] {
        symlink(source_root.join("crates").join(name), crates.join(name)).expect("link read-only Rust source tree");
    }
}

fn protocol_version(path: &Path) -> u32 {
    let source = fs::read_to_string(path).expect("read protocol version source");
    protocol_version_line(&source)
        .strip_prefix("pub const PROTOCOL_VERSION: u32 = ")
        .and_then(|value| value.strip_suffix(';'))
        .expect("protocol version declaration has an integer value")
        .parse()
        .expect("protocol version fits in u32")
}

fn protocol_version_line(source: &str) -> &str {
    source.lines()
        .find(|line| line.starts_with("pub const PROTOCOL_VERSION: u32 = "))
        .expect("protocol version declaration exists")
}

fn copy_directory(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).expect("create copied source directory");
    for entry in fs::read_dir(source).expect("read source directory") {
        let entry = entry.expect("read source entry");
        let source_path = entry.path();
        let destination_path = destination.join(entry.file_name());
        if source_path.is_dir() {
            copy_directory(&source_path, &destination_path);
        } else {
            fs::copy(source_path, destination_path).expect("copy Rust source file");
        }
    }
}
