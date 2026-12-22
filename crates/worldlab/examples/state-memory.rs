//! What a saved world's state holds in memory, by kind. Read-only.
//!
//! usage: state-memory RUN DAY
use a2_worldlab::storage;

#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> a2_worldlab::Result<()> {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let [run, day] = &arguments[..] else { return Err("usage: state-memory RUN DAY".into()); };
    let world = storage::restore_day_for_timing(std::path::Path::new(run), day.parse()?)?;
    let people = u64::try_from(world.players.len())?;
    let line = |name: &str, bytes: u64| println!("{name:<24} {bytes:>12} {:>9} a person", bytes / people);
    let mut players = 0;
    for (name, bytes) in a2_sim::memory::players_breakdown(&world) { players += bytes; line(name, bytes); }
    line("players in all", players);
    line("propagation", world.propagation.allocation_bytes());
    line("commitments", world.standing.commitments.storage_backing_bytes());
    line("world in all", a2_sim::memory::state_allocation_bound(&world));
    Ok(())
}
