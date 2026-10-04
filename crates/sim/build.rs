//! Embed the source identity that actually produced the executable.
#![allow(clippy::print_stdout)]

use std::fs;
use std::path::{Path, PathBuf};

fn collect(path: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(path).expect("read workspace sources") {
        let path = entry.expect("read source entry").path();
        if path.is_dir() {
            collect(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "rs")
            || path.file_name().is_some_and(|name| name == "Cargo.toml") {
            files.push(path);
        }
    }
}

fn main() {
    // Cargo places generated files below <profile>/build/<package>/out,
    // including custom profiles whose debug assertions match release builds.
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("build output path"));
    let profile = out.ancestors().nth(3).and_then(Path::file_name)
        .and_then(|name| name.to_str()).expect("build profile directory");
    println!("cargo:rustc-env=A2_BUILD_PROFILE={profile}");
    let manifest = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("manifest path"));
    let root = manifest.parent().and_then(Path::parent).expect("workspace root");
    let mut files = vec![root.join("Cargo.toml"), root.join("Cargo.lock"), root.join("rust-toolchain.toml")];
    for directory in ["crates", "xtask", ".cargo"] {
        let path = root.join(directory);
        println!("cargo:rerun-if-changed={}", path.display());
        collect(&path, &mut files);
    }
    let config = root.join(".cargo/config.toml");
    if config.exists() { files.push(config); }
    files.sort();
    files.dedup();
    let mut hasher = blake3::Hasher::new();
    for path in files {
        println!("cargo:rerun-if-changed={}", path.display());
        let name = path.strip_prefix(root).expect("workspace source").components()
            .map(|component| component.as_os_str().to_str().expect("UTF-8 source path"))
            .collect::<Vec<_>>().join("/");
        let bytes = fs::read(path).expect("read source file");
        hasher.update(&u64::try_from(name.len()).expect("source path length").to_le_bytes());
        hasher.update(name.as_bytes());
        hasher.update(&u64::try_from(bytes.len()).expect("source length").to_le_bytes());
        hasher.update(&bytes);
    }
    println!("cargo:rustc-env=A2_CODE_IDENTITY={}", hasher.finalize().to_hex());
}
