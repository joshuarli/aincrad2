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
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("build output path"));
    let profile = build_profile::name(&out).expect("build profile directory");
    println!("cargo:rustc-env=A2_BUILD_PROFILE={profile}");
}
