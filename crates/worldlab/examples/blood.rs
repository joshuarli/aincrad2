//! How much of their blood the living have, and what wounds they carry, by level, on saved days of a run. Read-only.
//!
//! usage: blood RUN_DIR DAY...

use std::collections::BTreeMap;
use std::path::Path;
use a2_worldlab::{storage, Result};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() < 3 { return Err("usage: blood RUN_DIR DAY...".into()); }
    println!("| Day | Levels | Living | Under half their blood | Under a quarter | Middle, permille |\n|---|---|---|---|---|---|");
    for day in &args[2..] {
        let world = storage::restore_day_for_timing(Path::new(&args[1]), day.parse()?)?;
        let whole = world.battle.core.blood.map_or(1, |blood| i32::from(world.battle.gauges[blood.index()].max_base)).max(1);
        let mut bands: BTreeMap<u8, Vec<i32>> = BTreeMap::new();
        for player in world.players.iter().filter(|player| player.is_alive()) { bands.entry(player.body.level.saturating_sub(1) / 5).or_default().push(player.fighting.blood.map_or(1000, |blood| blood * 1000 / whole)); }
        for (band, mut held) in bands {
            held.sort_unstable();
            let under = |limit: i32| held.iter().filter(|share| **share < limit).count() * 100 / held.len();
            println!("| {day} | {} to {} | {} | {}% | {}% | {} |", band * 5 + 1, band * 5 + 5, held.len(), under(500), under(250), held[held.len() / 2]);
        }
        println!("\n| Day | Levels | Wounds carried, middle and most | For good | Of those that mend, untended | Wounds by kind |\n|---|---|---|---|---|---|");
        let mut bands: BTreeMap<u8, (Vec<usize>, usize, usize, usize, BTreeMap<String, usize>)> = BTreeMap::new();
        for player in world.players.iter().filter(|player| player.is_alive()) {
            let band = bands.entry(player.body.level.saturating_sub(1) / 5).or_default();
            band.0.push(player.fighting.injuries.len());
            for wound in &player.fighting.injuries {
                if wound.permanent { band.1 += 1; } else { band.2 += 1; band.3 += usize::from(wound.dressing == 0 && !wound.treated); }
                let kind = wound.wound.map_or_else(|| format!("part {:?}{}", wound.condition, if wound.prosthetic.is_some() { " and replaced" } else { "" }).to_lowercase(), |kind| world.battle.wounds[usize::from(kind)].name.to_string());
                *band.4.entry(format!("{kind}{}", if wound.permanent { " (for good)" } else if wound.mends.is_none() { " (no day set)" } else { "" })).or_default() += 1;
            }
        }
        for (band, (mut held, lasting, mending, untended, kinds)) in bands {
            held.sort_unstable();
            let mut kinds: Vec<_> = kinds.into_iter().collect();
            kinds.sort_by_key(|(name, count)| (std::cmp::Reverse(*count), name.clone()));
            println!("| {day} | {} to {} | {} and {} | {lasting} | {untended} of {mending} | {} |", band * 5 + 1, band * 5 + 5, held[held.len() / 2], held[held.len() - 1], kinds.iter().take(9).map(|(name, count)| format!("{name} {count}")).collect::<Vec<_>>().join(", "));
        }
    }
    Ok(())
}
