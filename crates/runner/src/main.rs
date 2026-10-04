//! `a2-runner <seed> <pack> [day-cap]` prints a completed run's world hash.
//!
//! Deliberately tiny and dependency-free so it builds for `wasm32-wasip1` and
//! runs under wasmtime: CI compares its output against the native build
//! (`cargo xtask determinism`).

use a2_content::Content;
use a2_sim::World;
use a2_base::{SimTime, time::MINUTES_PER_DAY};

fn main() {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args.next().unwrap_or_else(|| fail("usage: a2-runner <seed> <pack> [day-cap]"))
        .parse().unwrap_or_else(|_| fail("seed must be an unsigned integer"));
    let path = args.next().unwrap_or_else(|| fail("a compiled content pack is required"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| fail(&format!("{path}: {e}")));
    let content = Content::from_bytes(&bytes).unwrap_or_else(|e| fail(&e.to_string()));
    let days: u32 = args.next().map_or(365, |s| s.parse().unwrap_or_else(|_| fail("day-cap must be an unsigned integer")));
    if days == 0 || args.next().is_some() {
        fail("usage: a2-runner <seed> <pack> [positive-day-cap]");
    }
    let minutes = days.checked_mul(MINUTES_PER_DAY).unwrap_or_else(|| fail("day-cap exceeds simulation time range"));
    let mut world = World::new(&content, seed);
    world.run_until(SimTime(minutes));
    world.finish_stalled();
    #[allow(clippy::print_stdout)]
    {
        println!("{}", a2_sim::world::hex(&world.hash()));
    }
}

fn fail(msg: &str) -> ! {
    eprintln!("a2-runner: {msg}");
    std::process::exit(1)
}
