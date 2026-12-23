//! Who climbs between two saved days: every person alive on DAY_A by the level they had then, with the levels they
//! gained by DAY_B, the deaths, how far behind the front they stood, and what they were at.
//! Read-only.
//!
//! usage: front_supply RUN_DIR DAY_A DAY_B

use std::collections::BTreeMap;
use std::path::Path;
use a2_worldlab::{storage, Result};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[derive(Default)]
struct Band { people: u32, dead: u32, gained: u64, still: u32, floors: BTreeMap<u8, u32>, careers: BTreeMap<String, u32>, methods: BTreeMap<String, u32>, activities: BTreeMap<String, u32> }

fn top(counts: &BTreeMap<String, u32>, of: u32) -> String {
    let mut rows: Vec<_> = counts.iter().collect();
    rows.sort_by_key(|(_, count)| std::cmp::Reverse(**count));
    rows.iter().take(6).map(|(name, count)| format!("{name} {}%", **count * 100 / of.max(1))).collect::<Vec<_>>().join(", ")
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let [_, root, a, b] = args.as_slice() else { return Err("usage: front_supply RUN_DIR DAY_A DAY_B".into()); };
    let later = storage::restore_day_for_timing(Path::new(root), b.parse()?)?;
    let after: Vec<(bool, u8)> = later.players.iter().map(|player| (player.is_alive(), player.body.level)).collect();
    drop(later);
    let world = storage::restore_day_for_timing(Path::new(root), a.parse()?)?;
    let content = &world.content;
    let mut bands: BTreeMap<u8, Band> = BTreeMap::new();
    for player in world.players.iter().filter(|player| player.is_alive()) {
        let band = bands.entry(player.body.level).or_default();
        band.people += 1;
        let (alive, level) = after[player.id.index()];
        if alive { band.gained += u64::from(level - player.body.level); band.still += u32::from(level == player.body.level); } else { band.dead += 1; }
        *band.floors.entry(content.runtime.floor_of(player.body.location)).or_default() += 1;
        *band.careers.entry(player.mind.career.map_or("none".into(), |career| content.careers[career.index()].name.clone())).or_default() += 1;
        *band.methods.entry(player.mind.intention.as_ref().map_or("none".into(), |held| content.methods[held.method.index()].name.clone())).or_default() += 1;
    }
    for (level, band) in &bands {
        let living = band.people - band.dead;
        let floors = band.floors.iter().map(|(floor, count)| format!("{floor}:{count}")).collect::<Vec<_>>().join(" ");
        println!("level {level:2}: {:5} people, {:4} dead, {:.2} levels gained, {}% gained none\n    floors {floors}\n    careers {}\n    plans {}",
            band.people, band.dead, band.gained as f64 / f64::from(living.max(1)), band.still * 100 / living.max(1), top(&band.careers, band.people), top(&band.methods, band.people));
    }
    Ok(())
}
