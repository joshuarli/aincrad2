//! How deadly the wild is, floor by floor: people found outside a safe place at each saved day of a run, by how far their
//! level stands above the floor's number, and how many of them were dead by the next saved day.
//! Read-only.
//!
//! usage: wild_hazard RUN_DIR FIRST_DAY LAST_DAY

use std::collections::BTreeMap;
use std::path::Path;
use a2_worldlab::{storage, Result};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let [_, root, first, last] = args.as_slice() else { return Err("usage: wild_hazard RUN_DIR FIRST_DAY LAST_DAY".into()); };
    let (first, last): (u32, u32) = (first.parse()?, last.parse()?);
    // Each person seen in the wild: floor, level above it, alone or not.
    let mut seen: BTreeMap<(u8, i16, bool), (u32, u32)> = BTreeMap::new();
    let mut before: Vec<Option<(u8, i16, bool)>> = Vec::new();
    for day in first..=last {
        let world = storage::restore_day_for_timing(Path::new(root), day)?;
        for (player, held) in world.players.iter().zip(&before) {
            if let Some(at) = held { let row = seen.entry(*at).or_default(); row.0 += 1; row.1 += u32::from(!player.is_alive()); }
        }
        before = world.players.iter().map(|player| {
            let place = &world.content.locations[player.body.location.index()];
            let floor = world.content.runtime.floor_of(place.id);
            (player.is_alive() && !place.safe).then(|| (floor, i16::from(player.body.level) - i16::from(floor), player.party.is_none() && player.raid.is_none()))
        }).collect();
    }
    println!("floor  above  alone  seen  dead a day later");
    for ((floor, above, alone), (people, dead)) in seen { println!("{floor:5} {above:6} {:>6} {people:5} {dead:5}  {}%", if alone { "alone" } else { "party" }, dead * 100 / people); }
    Ok(())
}
