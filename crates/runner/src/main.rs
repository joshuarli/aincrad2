//! `a2-runner <seed> <pack> <battle.pack> [day-cap]` prints a completed run's world hash.
//! `a2-runner battle <seed> <battle.pack> <scenarios.pack> <scenario>` prints the
//! digest of that scenario's fights; `a2-runner battle-list <scenarios.pack>` names
//! the scenarios marked for the determinism run.
//!
//! Deliberately tiny and dependency-free so it builds for `wasm32-wasip1` and
//! runs under wasmtime: CI compares its output against the native build
//! (`cargo xtask determinism`).

use a2_content::Content;
use a2_sim::World;
use a2_base::{SimTime, time::MINUTES_PER_DAY};

fn main() {
    let mut args = std::env::args().skip(1).peekable();
    match args.peek().map(String::as_str) {
        Some("battle") => return battle(args.skip(1)),
        Some("battle-list") => return battle_list(args.skip(1)),
        _ => {}
    }
    let seed: u64 = args.next().unwrap_or_else(|| fail("usage: a2-runner <seed> <pack> <battle.pack> [day-cap]"))
        .parse().unwrap_or_else(|_| fail("seed must be an unsigned integer"));
    let path = args.next().unwrap_or_else(|| fail("a compiled content pack is required"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| fail(&format!("{path}: {e}")));
    let content = Content::from_bytes(&bytes).unwrap_or_else(|e| fail(&e.to_string()));
    let battle = a2_battle::BattlePack::from_bytes(&read(args.next(), "a compiled battle pack")).unwrap_or_else(|e| fail(&e.to_string()));
    if battle.bridge.is_none() { fail("the battle pack declares no bridge: it cannot stand beside a world pack"); }
    let days: u32 = args.next().map_or(365, |s| s.parse().unwrap_or_else(|_| fail("day-cap must be an unsigned integer")));
    if days == 0 || args.next().is_some() {
        fail("usage: a2-runner <seed> <pack> <battle.pack> [positive-day-cap]");
    }
    let minutes = days.checked_mul(MINUTES_PER_DAY).unwrap_or_else(|| fail("day-cap exceeds simulation time range"));
    let mut world = World::new(&content, &battle, seed);
    world.run_until(SimTime(minutes));
    world.finish_stalled();
    #[allow(clippy::print_stdout)]
    {
        println!("{}", a2_sim::world::hex(&world.hash()));
    }
}

fn read(path: Option<String>, what: &str) -> Vec<u8> {
    let path = path.unwrap_or_else(|| fail(&format!("{what} is required")));
    std::fs::read(&path).unwrap_or_else(|e| fail(&format!("{path}: {e}")))
}

/// One digest for every cell of the scenario at this seed: state and log of each fight.
fn battle(mut args: impl Iterator<Item = String>) {
    const USAGE: &str = "usage: a2-runner battle <seed> <battle.pack> <scenarios.pack> <scenario>";
    let seed: u64 = args.next().unwrap_or_else(|| fail(USAGE)).parse().unwrap_or_else(|_| fail("seed must be an unsigned integer"));
    let pack = a2_battle::BattlePack::from_bytes(&read(args.next(), "a compiled battle pack")).unwrap_or_else(|e| fail(&e.to_string()));
    let scenarios = a2_battle::scenario::ScenarioPack::from_bytes(&read(args.next(), "a compiled scenario pack")).unwrap_or_else(|e| fail(&e.to_string()));
    let name = args.next().unwrap_or_else(|| fail(USAGE));
    if scenarios.battle != pack.fingerprint() { fail("the scenario pack was compiled against a different battle pack"); }
    let scenario = scenarios.get(&name).unwrap_or_else(|| fail(&format!("unknown scenario {name}")));
    let mut hasher = blake3::Hasher::new();
    for cell in scenario.cells() {
        let instance = scenario.instantiate(&pack, seed, &cell);
        let outcome = a2_battle::resolve(&pack, &instance.setup, &mut a2_battle::Doctrine::new(&pack), a2_battle::Recorder::Log);
        hasher.update(&outcome.state_digest);
        hasher.update(&outcome.log_digest.expect("a recorded battle has a log digest"));
    }
    #[allow(clippy::print_stdout)]
    {
        println!("{}", a2_battle::hex(hasher.finalize().as_bytes()));
    }
}

fn battle_list(mut args: impl Iterator<Item = String>) {
    let scenarios = a2_battle::scenario::ScenarioPack::from_bytes(&read(args.next(), "a compiled scenario pack")).unwrap_or_else(|e| fail(&e.to_string()));
    for scenario in scenarios.scenarios.iter().filter(|scenario| scenario.determinism) {
        #[allow(clippy::print_stdout)]
        {
            println!("{}", scenario.name);
        }
    }
}

fn fail(msg: &str) -> ! {
    eprintln!("a2-runner: {msg}");
    std::process::exit(1)
}
