#![allow(clippy::print_stdout)]
#[path = "../../tools/engine_identity.rs"]
mod engine_identity;
pub fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let manifest_dir = std::env::var_os("CARGO_MANIFEST_DIR").expect("Cargo manifest directory");
    engine_identity::emit_from_manifest_dir(std::path::Path::new(&manifest_dir));
}
