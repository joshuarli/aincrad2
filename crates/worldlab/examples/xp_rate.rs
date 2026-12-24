//! What people earn in experience a day between saved days of a run, by where they stand among the living, and how long the next level takes them at that.
//!
//! usage: xp_rate RUN_DIR DAY DAY...

use std::path::Path;
use a2_worldlab::{storage, Result};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let Some((root, days)) = args.get(1).zip(args.get(2..)).filter(|(_, days)| days.len() > 1) else { return Err("usage: xp_rate RUN_DIR DAY DAY...".into()); };
    let mut before: Option<(u32, Vec<u64>)> = None;
    println!("| Days | Earned a day: median | top tenth | top hundredth | Level of the top tenth by earnings | Days a level takes them |\n|---|---|---|---|---|---|");
    for day in days {
        let day: u32 = day.parse()?;
        let world = storage::restore_day_for_timing(Path::new(root), day)?;
        let tuning = &world.content.tuning;
        let now: Vec<u64> = world.players.iter().map(|player| tuning.total_xp(player.body.level, player.body.xp)).collect();
        if let Some((from, before)) = &before {
            let mut earned: Vec<(u64, u8)> = world.players.iter().zip(&now).zip(before).filter(|((player, _), _)| player.is_alive())
                .map(|((player, now), before)| ((now - before) / u64::from(day - from), player.body.level)).collect();
            earned.sort_unstable();
            let at = |permille: usize| earned[(earned.len() - 1) * permille / 1000].0;
            let top = &earned[earned.len() * 9 / 10..];
            let mut levels: Vec<_> = top.iter().map(|(_, level)| *level).collect();
            levels.sort_unstable();
            let level = levels[levels.len() / 2];
            let cost = u64::from(tuning.xp_to_next(level));
            println!("| {from} to {day} | {} | {} | {} | {level} | {:.1} |", at(500), at(900), at(990), cost as f64 / at(950).max(1) as f64);
        }
        before = Some((day, now));
    }
    Ok(())
}
