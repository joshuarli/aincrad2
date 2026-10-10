#![allow(clippy::print_stdout)]
#[path = "../../tools/engine_identity.rs"]
mod engine_identity;
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().and_then(std::path::Path::parent).expect("release workspace root");
    engine_identity::emit(root);
}
