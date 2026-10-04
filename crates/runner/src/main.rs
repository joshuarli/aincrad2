//! `a2-runner <seed> [pack]` → prints the final world hash.
//!
//! Deliberately tiny and dependency-free so it builds for `wasm32-wasip1` and
//! runs under wasmtime: CI compares its output against the native build
//! (`cargo xtask determinism`).

use a2_content::Content;
use a2_sim::World;

fn main() {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    let content = match args.next() {
        Some(path) => {
            let bytes = std::fs::read(&path).unwrap_or_else(|e| fail(&format!("{path}: {e}")));
            Content::from_bytes(&bytes).unwrap_or_else(|e| fail(&e.to_string()))
        }
        None => Content::empty("bootstrap"),
    };
    let world = World::new(&content, seed);
    #[allow(clippy::print_stdout)]
    {
        println!("{}", a2_sim::world::hex(&world.hash()));
    }
}

fn fail(msg: &str) -> ! {
    eprintln!("a2-runner: {msg}");
    std::process::exit(1)
}
