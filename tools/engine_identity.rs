//! Shared build-time identities from logical source paths and their current bytes.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const CAUSAL_CRATES: &[&str] = &["base", "content", "protocol", "model", "agent", "sim", "battle", "runtime"];
const PRODUCER_CRATES: &[&str] = &["cardinal", "battle-text", "story", "release", "worldlab"];
#[cfg(test)]
#[path = "../crates/release/build.rs"]
mod build_script_entry;

fn collect(root: &Path, directory: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
    println!("cargo:rerun-if-changed={}", directory.display());
    let mut entries: Vec<_> = std::fs::read_dir(directory).expect("engine source directory").map(|entry| entry.expect("engine source entry").path()).collect();
    entries.sort();
    for path in entries {
        let kind = std::fs::symlink_metadata(&path).expect("engine source metadata").file_type();
        if kind.is_symlink() { presentation_link(root, &path, files); continue; }
        if kind.is_dir() { collect(root, &path, files); }
        else if path.extension().is_some_and(|extension| extension == "rs" || extension == "toml") { insert(root, &path, files); }
    }
}
fn presentation_link(root: &Path, path: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
    let logical = path.strip_prefix(root).expect("source link within workspace").to_str().expect("UTF-8 source link").replace('\\', "/");
    assert_eq!(logical, "crates/worldlab/src/report/templates/battle", "engine identity sources cannot be symlinks");
    let destination = std::fs::read_link(path).expect("presentation template link");
    assert_eq!(destination, Path::new("../../../../battle-text/src/templates"), "presentation template link destination changed");
    let target = path.parent().expect("template link parent").join(&destination).canonicalize().expect("presentation template link target");
    assert_eq!(target, root.join("crates/battle-text/src/templates").canonicalize().expect("battle template source directory"), "template link leaves its declared source directory");
    println!("cargo:rerun-if-changed={}", path.display());
    let link_key = format!("@presentation-link/{logical}");
    assert!(files.insert(link_key, destination.to_str().expect("UTF-8 template link target").replace('\\', "/").into_bytes()).is_none(), "duplicate presentation source link");
    // The target is canonical, so logical paths are taken against the canonical root: a workspace reached through a symlinked directory (macOS temporary directories) must name its files the same.
    collect_assets(&root.canonicalize().expect("workspace root"), &target, files);
}
fn collect_assets(root: &Path, directory: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
    println!("cargo:rerun-if-changed={}", directory.display());
    let mut entries: Vec<_> = std::fs::read_dir(directory).expect("template source directory").map(|entry| entry.expect("template source entry").path()).collect();
    entries.sort();
    for path in entries {
        let kind = std::fs::symlink_metadata(&path).expect("template source metadata").file_type();
        assert!(!kind.is_symlink(), "presentation template targets cannot contain symlinks");
        if kind.is_dir() { collect_assets(root, &path, files); }
        else if kind.is_file() {
            println!("cargo:rerun-if-changed={}", path.display());
            let logical = path.strip_prefix(root).expect("template source lies within workspace").to_str().expect("UTF-8 template source path").replace('\\', "/");
            let bytes = std::fs::read(path).expect("template source bytes");
            match files.entry(logical) {
                std::collections::btree_map::Entry::Vacant(entry) => { entry.insert(bytes); },
                std::collections::btree_map::Entry::Occupied(entry) => assert_eq!(entry.get(), &bytes, "template bytes changed while collecting source identity"),
            }
        }
    }
}
fn insert(root: &Path, path: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
    println!("cargo:rerun-if-changed={}", path.display());
    let logical = path.strip_prefix(root).expect("identity path lies within workspace").to_str().expect("UTF-8 identity path").replace('\\', "/");
    assert!(files.insert(logical, std::fs::read(path).expect("engine source bytes")).is_none(), "duplicate engine identity path");
}
fn digest(files: &BTreeMap<String, Vec<u8>>, domain: &[u8]) -> String {
    let mut hash = blake3::Hasher::new(); hash.update(domain);
    for (path, bytes) in files {
        hash.update(&u64::try_from(path.len()).expect("path length").to_le_bytes()); hash.update(path.as_bytes());
        hash.update(&u64::try_from(bytes.len()).expect("source length").to_le_bytes()); hash.update(bytes);
    }
    hash.finalize().to_hex().to_string()
}
fn record_target(files: &mut BTreeMap<String, Vec<u8>>, target: &str) {
    assert!(!target.is_empty(), "Cargo target identity cannot be empty");
    assert!(files.insert("@target/v1".into(), target.as_bytes().to_vec()).is_none(), "duplicate Cargo target identity");
}
pub fn workspace_root_from_manifest_dir(manifest_dir: &Path) -> PathBuf {
    manifest_dir.parent().and_then(Path::parent).expect("release workspace root").to_path_buf()
}
fn git(root: &Path, arguments: &[&str]) -> Option<String> {
    let output = std::process::Command::new("git").args(arguments).current_dir(root).output().ok()?;
    if !output.status.success() { return None; }
    Some(String::from_utf8(output.stdout).expect("Git metadata is UTF-8").trim().into())
}

fn causal_sources(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut causal = BTreeMap::new();
    for name in CAUSAL_CRATES { collect(root, &root.join("crates").join(name), &mut causal); }
    for path in ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "docs/NUMERIC-ENVELOPE.md", "tools/engine_identity.rs"] { insert(root, &root.join(path), &mut causal); }
    let cargo_config = root.join(".cargo/config.toml");
    if cargo_config.is_file() { insert(root, &cargo_config, &mut causal); }
    causal.insert("@causal-features/v1".into(), b"[]".to_vec());
    causal
}

fn add_compiler_inputs(causal: &mut BTreeMap<String, Vec<u8>>, toolchain: &str, flags: &str, target: &str) {
    causal.insert("@rustc/v1".into(), toolchain.as_bytes().to_vec());
    causal.insert("@rustc-flags/v1".into(), flags.as_bytes().to_vec());
    record_target(causal, target);
}

// Feature selection is empty while the only optional simulation features count
// allocations and memory. A future causal feature must enter both this identity
// input and the runtime descriptor before a release can require it.
pub fn emit_from_manifest_dir(manifest_dir: &Path) {
    emit(&workspace_root_from_manifest_dir(manifest_dir));
}

fn emit(workspace_root: &Path) {
    let root: PathBuf = workspace_root.canonicalize().expect("workspace root");
    let mut causal = causal_sources(&root);
    let rustc = std::env::var_os("RUSTC").expect("Cargo rustc path");
    let compiler = std::process::Command::new(rustc).arg("--version").output().expect("rustc identity");
    assert!(compiler.status.success(), "rustc identity failed");
    let toolchain = String::from_utf8(compiler.stdout).expect("rustc version UTF-8").trim().to_owned();
    println!("cargo:rerun-if-env-changed=CARGO_ENCODED_RUSTFLAGS");
    let flags = std::env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default();
    add_compiler_inputs(&mut causal, &toolchain, &flags, &std::env::var("TARGET").expect("Cargo target triple"));
    println!("cargo:rustc-env=A2_SEMANTICS_SOURCE_ID={}", digest(&causal, b"aincrad2-engine-source-v1\0"));
    let mut producer = causal;
    for name in PRODUCER_CRATES { collect(&root, &root.join("crates").join(name), &mut producer); }
    println!("cargo:rustc-env=A2_PRODUCER_SOURCE_ID={}", digest(&producer, b"aincrad2-producer-source-v1\0"));
    println!("cargo:rustc-env=A2_BUILD_TOOLCHAIN={toolchain}");
    let repository = git(&root, &["rev-parse", "--show-toplevel"])
        .and_then(|path| Path::new(&path).canonicalize().ok()).is_some_and(|path| path==root);
    let commit = if repository { git(&root, &["rev-parse", "HEAD"]).expect("Git source commit identity") } else { String::new() };
    let dirty = if repository { !git(&root, &["status", "--porcelain", "--untracked-files=normal"]).expect("Git dirty source identity").is_empty() } else { false };
    println!("cargo:rustc-env=A2_SOURCE_COMMIT={commit}");
    println!("cargo:rustc-env=A2_SOURCE_DIRTY={dirty}");
    if !repository { return; }
    let mut git_inputs = vec!["HEAD".to_owned(), "index".to_owned(), "packed-refs".to_owned()];
    if let Some(reference) = git(&root, &["symbolic-ref", "-q", "HEAD"]) { git_inputs.push(reference); }
    for input in git_inputs {
        if let Some(path) = git(&root, &["rev-parse", "--git-path", &input]) {
            let path = Path::new(&path); let path = if path.is_absolute() { path.to_path_buf() } else { root.join(path) };
            if path.exists() { println!("cargo:rerun-if-changed={}", path.display()); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn runtime_sources_are_part_of_engine_identity() {
        assert!(CAUSAL_CRATES.contains(&"runtime"));
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().and_then(Path::parent).unwrap();
        let mut sources = BTreeMap::new();
        collect(root, &root.join("crates/runtime"), &mut sources);
        assert!(sources.contains_key("crates/runtime/src/lib.rs"));
        let baseline = digest(&sources, b"test-runtime");
        sources.get_mut("crates/runtime/src/lib.rs").unwrap().extend_from_slice(b"\n// identity probe\n");
        assert_ne!(baseline, digest(&sources, b"test-runtime"));
    }
    #[test]
    fn identity_uses_current_bytes_and_logical_order() {
        let mut sources = BTreeMap::new(); sources.insert("crates/sim/src/lib.rs".into(), b"one".to_vec());
        let baseline = digest(&sources, b"test");
        sources.insert("crates/sim/src/lib.rs".into(), b"two".to_vec());
        assert_ne!(baseline, digest(&sources, b"test"));
        sources.insert("crates/base/src/lib.rs".into(), b"base".to_vec());
        let reversed: BTreeMap<_, _> = sources.iter().rev().map(|(key, value)| (key.clone(), value.clone())).collect();
        assert_eq!(digest(&sources, b"test"), digest(&reversed, b"test"));
    }

    #[test]
    fn relocated_archives_match_and_dirty_file_changes_are_distinguished() {
        let scratch = std::env::temp_dir().join(format!("a2-engine-source-{}", std::process::id()));
        std::fs::create_dir(&scratch).unwrap();
        let left = scratch.join("left"); let right = scratch.join("right");
        for root in [&left, &right] {
            let source = root.join("crates/sim/src"); std::fs::create_dir_all(&source).unwrap();
            std::fs::write(source.join("lib.rs"), b"pub const RULE:u32=1;\n").unwrap();
        }
        let identity = |root: &Path, target: &str| {
            let mut values = BTreeMap::new(); collect(root, &root.join("crates"), &mut values); record_target(&mut values, target); digest(&values, b"test-source")
        };
        let target = "x86_64-unknown-linux-gnu";
        let original = identity(&left, target); assert_eq!(original, identity(&right, target));
        assert_ne!(original, identity(&right, "aarch64-unknown-linux-gnu"));
        assert!(!left.join(".git").exists() && !right.join(".git").exists());
        std::fs::write(right.join("crates/sim/src/lib.rs"), b"pub const RULE:u32=2;\n").unwrap();
        let changed = identity(&right, target); assert_ne!(original, changed);
        std::fs::write(right.join("crates/sim/src/extra.rs"), b"pub const ADDED:u32=3;\n").unwrap();
        assert_ne!(changed, identity(&right, target));
        std::fs::remove_file(right.join("crates/sim/src/extra.rs")).unwrap(); assert_eq!(changed, identity(&right, target));
        std::fs::remove_dir_all(&scratch).unwrap();
    }

    #[test]
    fn invocation_manifest_directory_selects_source_identity() {
        if std::env::var_os("A2_ENGINE_IDENTITY_CHILD").is_some() {
            super::build_script_entry::main();
            return;
        }
        let repository = Path::new(env!("CARGO_MANIFEST_DIR")).parent().and_then(Path::parent).unwrap();
        let scratch = repository.join(".work/tmp").join(format!("a2-engine-invocation-root-{}", std::process::id()));
        std::fs::create_dir_all(&scratch).unwrap();
        let left = scratch.join("left");
        let right = scratch.join("right");
        for (root, source) in [(&left, b"pub const RULE:u32=1;\n".as_slice()), (&right, b"pub const RULE:u32=2;\n".as_slice())] {
            for name in CAUSAL_CRATES.iter().chain(PRODUCER_CRATES) {
                let source_directory = root.join("crates").join(name).join("src");
                std::fs::create_dir_all(&source_directory).unwrap();
                let bytes = if *name == "sim" { source } else { b"pub const RULE:u32=1;\n".as_slice() };
                std::fs::write(source_directory.join("lib.rs"), bytes).unwrap();
            }
            for path in ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "docs/NUMERIC-ENVELOPE.md", "tools/engine_identity.rs"] {
                let file = root.join(path);
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                std::fs::write(file, b"identity input\n").unwrap();
            }
            std::fs::create_dir_all(root.join("crates/release")).unwrap();
        }
        let identity = |manifest_dir: &Path| {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "engine_identity_tests::tests::invocation_manifest_directory_selects_source_identity",
                    "--nocapture",
                ])
                .env("A2_ENGINE_IDENTITY_CHILD", "1")
                .env("CARGO_MANIFEST_DIR", manifest_dir)
                .env("RUSTC", "rustc")
                .env("TARGET", "test-target")
                .output()
                .unwrap();
            assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
            let stdout = String::from_utf8(output.stdout).unwrap();
            let identity = stdout
                .lines()
                .find_map(|line| line.strip_prefix("cargo:rustc-env=A2_SEMANTICS_SOURCE_ID="))
                .expect("build script emitted the causal source identity")
                .to_owned();
            let expected_watch = format!("cargo:rerun-if-changed={}", manifest_dir.parent().unwrap().parent().unwrap().join("crates/base").display());
            assert!(stdout.lines().any(|line| line == expected_watch));
            identity
        };
        let left_identity = identity(&left.join("crates/release"));
        let right_identity = identity(&right.join("crates/release"));
        assert_ne!(left_identity, right_identity);
        std::fs::remove_dir_all(scratch).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn declared_template_alias_records_target_bytes_and_rejects_retargeting() {
        let root = std::env::temp_dir().join(format!("a2-engine-link-{}", std::process::id()));
        let templates = root.join("crates/battle-text/src/templates"); std::fs::create_dir_all(&templates).unwrap();
        let alias_parent = root.join("crates/worldlab/src/report/templates"); std::fs::create_dir_all(&alias_parent).unwrap();
        let alias = alias_parent.join("battle"); std::os::unix::fs::symlink("../../../../battle-text/src/templates", &alias).unwrap();
        let template = templates.join("battle.html"); std::fs::write(&template, b"first template").unwrap();
        let identity = || { let mut files = BTreeMap::new(); collect(&root, &root.join("crates/worldlab"), &mut files); digest(&files, b"test-link") };
        let first = identity(); std::fs::write(&template, b"second template").unwrap(); assert_ne!(first, identity());
        std::fs::remove_file(&alias).unwrap(); std::os::unix::fs::symlink("../../../../other/templates", &alias).unwrap();
        assert!(std::panic::catch_unwind(identity).is_err());
        std::fs::remove_file(&alias).unwrap();
        let source = root.join("crates/sim/src"); std::fs::create_dir_all(&source).unwrap();
        std::os::unix::fs::symlink("../../battle-text/src/templates/battle.html", source.join("lib.rs")).unwrap();
        assert!(std::panic::catch_unwind(|| { let mut files=BTreeMap::new(); collect(&root,&root.join("crates/sim"),&mut files); }).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
}
