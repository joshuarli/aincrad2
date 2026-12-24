//! Who goes about with whom, by level, on saved days of a run: how many are in a band of two or more, and how many of those out in the wild stand there alone. Read-only.
//!
//! usage: company RUN_DIR DAY...

use std::collections::BTreeMap;
use std::path::Path;
use a2_worldlab::{storage, Result};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() < 3 { return Err("usage: company RUN_DIR DAY...".into()); }
    println!("| Day | Levels | Living | In a party of two or more | Out in the wild | Of them with nobody of their party there | What those alone are at |\n|---|---|---|---|---|---|---|");
    for day in &args[2..] {
        let world = storage::restore_day_for_timing(Path::new(&args[1]), day.parse()?)?;
        let mut bands: BTreeMap<u8, ([usize; 4], BTreeMap<String, usize>)> = BTreeMap::new();
        for player in world.players.iter().filter(|player| player.is_alive()) {
            let (counts, plans) = bands.entry(player.body.level.saturating_sub(1) / 5).or_default();
            let company = player.party.map(|party| &world.parties[party.index()]).filter(|party| party.active).map_or_else(Vec::new, |party| party.members.iter().filter(|other| **other != player.id && world.players[other.index()].is_alive()).copied().collect());
            counts[0] += 1;
            counts[1] += usize::from(!company.is_empty());
            if world.content.locations[player.body.location.index()].safe { continue; }
            counts[2] += 1;
            if company.iter().any(|other| world.players[other.index()].body.location == player.body.location) { continue; }
            counts[3] += 1;
            let plan = player.mind.intention.as_ref().map_or_else(|| "no plan".to_owned(), |held| world.content.methods[held.method.index()].name.clone());
            *plans.entry(plan).or_default() += 1;
        }
        for (band, (counts, plans)) in bands {
            let mut plans: Vec<_> = plans.into_iter().collect();
            plans.sort_by_key(|(name, count)| (std::cmp::Reverse(*count), name.clone()));
            println!("| {day} | {} to {} | {} | {} | {} | {} | {} |", band * 5 + 1, band * 5 + 5, counts[0], counts[1], counts[2], counts[3], plans.iter().take(6).map(|(name, count)| format!("{name} {count}")).collect::<Vec<_>>().join(", "));
        }
    }
    Ok(())
}
