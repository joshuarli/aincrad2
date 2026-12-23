//! What a saved world's state holds in memory, by kind. Read-only.
//!
//! usage: state-memory RUN DAY [DAYS]
//!
//! With DAYS it first runs that many days on: a running world wakes and grows what a loaded one holds packed and tight.
use a2_worldlab::storage;

#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> a2_worldlab::Result<()> {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let (run, day, days) = match &arguments[..] {
        [run, day] => (run, day, 0),
        [run, day, days] => (run, day, days.parse()?),
        _ => return Err("usage: state-memory RUN DAY [DAYS]".into()),
    };
    let mut world = storage::restore_day_for_timing(std::path::Path::new(run), day.parse()?)?;
    let until = world.time.plus_minutes(days * a2_base::time::MINUTES_PER_DAY);
    world.run_until(until);
    // As a run would hold it the morning after.
    world.rest_what_is_past();
    let people = u64::try_from(world.players.len())?;
    let line = |name: &str, bytes: u64| println!("{name:<24} {bytes:>12} {:>9} a person", bytes / people);
    let mut players = 0;
    for (name, bytes) in a2_sim::memory::players_breakdown(&world) { players += bytes; line(name, bytes); }
    line("players in all", players);
    for (name, bytes) in a2_sim::memory::world_breakdown(&world) { line(name, bytes); }
    line("world in all", a2_sim::memory::state_allocation_bound(&world));
    // The chronicle is counted apart: what of it is sealed grows with the length of a run, and what is open by a window of days.
    line("chronicle, sealed", u64::try_from(world.chronicle.sealed_bytes())?);
    line("chronicle, open events", u64::try_from(world.chronicle.resident())?);
    Ok(())
}
