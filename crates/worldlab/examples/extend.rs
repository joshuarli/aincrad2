//! Carries a saved run on past the day it was stopped at, under the release it was made with, in its own directory.
//!
//! `extend RUN_DIR FROM_DAY TO_DAY`: restores `FROM_DAY`, simulates to `TO_DAY`, and saves a checkpoint every day and the histories every
//! tenth, so that a run stopped halfway can be carried on again from its last restorable day. Day checkpoints but the last two and every thirtieth are
//! removed as it goes. It writes no `meta.json`, weekly series or tuning evidence: what it leaves is read by day, as an interrupted run is.
use a2_base::time::SimTime;
use a2_worldlab::{storage, Result};
use std::{fs, path::Path, time::Instant};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let [_, root, from, to] = args.as_slice() else { return Err("usage: extend RUN_DIR FROM_DAY TO_DAY".into()); };
    let (root, from, to): (_, u32, u32) = (Path::new(root), from.parse()?, to.parse()?);
    if root.join("meta.json").exists() { return Err("a finished run is not carried on in place: copy it without its meta.json".into()); }
    let day_path = |day: u32| root.join(format!("snapshots/d{day:03}.bin"));
    let mut world = storage::restore_day_to_run(root, from)?;
    storage::page_history(root, &mut world)?;
    let mut checkpoints = storage::CheckpointWriter::default();
    println!("from day {from}");
    // The day the histories on disk reach, which is the day an interrupted run is carried on from.
    let mut histories = from;
    for day in from + 1..=to {
        let started = Instant::now();
        world.run_until(SimTime(day.checked_mul(1440).ok_or("a day past the end of time")?));
        let ran = started.elapsed().as_secs_f64();
        checkpoints.submit(&day_path(day), &mut world)?;
        if day % 10 == 0 || day == to { storage::write_histories(root, &world)?; histories = day; }
        if day > from + 2 && (day - 2) % 30 != 0 && day - 2 != histories { fs::remove_file(day_path(day - 2))?; }
        let floors = world.content.floors.iter().filter_map(|floor| floor.boss).filter(|boss| world.bosses[boss.index()].fallen.is_some()).count();
        let living = world.players.iter().filter(|player| player.is_alive()).count();
        println!("day {day}: floors {floors}, living {living}, {ran:.0} s");
        if world.ended.is_some() { break; }
    }
    Ok(())
}
