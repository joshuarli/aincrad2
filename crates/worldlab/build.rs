//! Tell worldlab which Cargo profile built it.
//!
//! Speed evidence only counts from a `release` build, and `release` and `iteration`
//! both disable debug assertions, so the distinction has to come from the output
//! directory. Nothing here reads sources: the script reruns only when it changes.
#![allow(clippy::print_stdout)]

use std::path::PathBuf;

mod build_profile;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build_profile.rs");
    println!("cargo:rustc-env=A2_BUILD_TARGET={}",std::env::var("TARGET").expect("build target"));
    let rustc=std::env::var_os("RUSTC").expect("Rust compiler path");
    let version=std::process::Command::new(rustc).arg("--version").output().expect("Rust compiler version");
    assert!(version.status.success(),"Rust compiler version failed");
    println!("cargo:rustc-env=A2_BUILD_TOOLCHAIN={}",String::from_utf8(version.stdout).expect("Rust version UTF-8").trim());
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("build output path"));
    let profile = build_profile::name(&out).expect("build profile directory");
    println!("cargo:rustc-env=A2_BUILD_PROFILE={profile}");
    fast_copies();
}

/// Links `native/copy.c` where it replaces something slower: the other targets' C libraries
/// choose their copies by length already. It uses the x86-64-v3 level the target is built for.
fn fast_copies() {
    println!("cargo:rerun-if-changed=native/copy.c");
    let is = |name: &str, value: &str| std::env::var(name).is_ok_and(|found| found == value);
    if !(is("CARGO_CFG_TARGET_ARCH", "x86_64") && is("CARGO_CFG_TARGET_ENV", "musl")) { return; }
    cc::Build::new().file("native/copy.c").opt_level(3).flag("-march=x86-64-v3")
        .flag("-fno-builtin").flag("-fno-tree-loop-distribute-patterns")
        .link_lib_modifier("+whole-archive").compile("a2_copy");
}
