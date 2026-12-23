//! How people died between two days of a run: by level, where, to what, in whose company, and what they had set out to do.
//!
//! usage: deaths RUN_DIR SAVED_DAY FROM_DAY [SHOWN]

use std::collections::BTreeMap;
use std::path::Path;
use a2_content::runtime::ChronicleName;
use a2_sim::state::Life;
use a2_worldlab::{storage, Result};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let (Some(root), Some(day), Some(from)) = (args.get(1), args.get(2), args.get(3)) else { return Err("usage: deaths RUN_DIR SAVED_DAY FROM_DAY [SHOWN]".into()); };
    let (day, from): (u32, u32) = (day.parse()?, from.parse()?);
    let shown: usize = args.get(4).map_or(Ok(0), |count| count.parse())?;
    let world = storage::restore_day_for_timing(Path::new(root), day)?;
    let content = &world.content;
    let danger = content.runtime.fact(a2_content::runtime::FactName::ZoneDanger).expect("a world has danger");
    // The last plan each person took up before they died.
    let mut plans: BTreeMap<u32, String> = BTreeMap::new();
    for event in world.chronicle.held(..) {
        if content.runtime.chronicle_name(event.kind) == Some(ChronicleName::IntentionChange) && let (Some(who), Some(method)) = (event.actors.first(), event.second.and_then(|method| content.methods.get(usize::try_from(method).ok()?))) {
            plans.insert(who.0, method.name.clone());
        }
    }
    let mut tallies: BTreeMap<(&str, &str), BTreeMap<String, u32>> = BTreeMap::new();
    let mut told = 0;
    for player in world.players.iter() {
        let Life::Dead { at, event } = player.life else { continue; };
        if at.0 < from * 1440 { continue; }
        let band = match player.body.level { 0..=7 => "to 7", 8..=10 => "8 to 10", 11..=13 => "11 to 13", 14..=17 => "14 to 17", _ => "18 up" };
        let mut note = |what: &'static str, value: String| *tallies.entry((band, what)).or_default().entry(value).or_default() += 1;
        let place = &content.locations[world.chronicle.get(event.index()).map_or(player.body.location, |event| event.location).index()];
        note("place", format!("{} ({})", place.name, content.runtime.floor_of(place.id)));
        note("plan", plans.get(&player.id.0).cloned().unwrap_or_else(|| "none".into()));
        let truth = world.truth(&a2_sim::FactKey { kind: danger, a: u32::from(place.id.0), b: 0 }).unwrap_or(0);
        note("danger of the place less their level", (truth - i32::from(player.body.level)).to_string());
        note("cause", format!("{:?}", a2_analysis::why::death_cause(&world, content, player.id)).split('(').nth(1).unwrap_or("?").to_owned());
        let Some(fight) = world.fights.iter().find(|fight| fight.events.binary_search(&event).is_ok()) else { note("fight", "not kept".into()); continue; };
        note("fight", if fight.boss.is_some() { "a boss".into() } else { format!("{} against {} {}", fight.players.len(), fight.count, content.monsters[fight.monster.index()].name) });
        note("people in the fight", fight.players.len().to_string());
        note("creatures in the fight", fight.count.to_string());
        note("creature less their level", (i32::from(content.monsters[fight.monster.index()].level) - i32::from(player.body.level)).to_string());
        note("approach", format!("{:?}", fight.setup.opening.as_ref().map(|opening| opening.approaches[0])));
        let slot = fight.players.iter().position(|id| *id == player.id).expect("the dead fought");
        let actor = &fight.setup.combatants[slot];
note("wounds going in", actor.injuries.len().to_string());
        note("healing draughts carried", actor.consumables.iter().map(|(_, count)| u32::from(*count)).sum::<u32>().min(5).to_string());
        note("starts at, permille of each gauge", actor.start_shares.iter().map(|(_, share)| (share / 200 * 200).to_string()).collect::<Vec<_>>().join("/"));
        note("falls back below", actor.retreat_below.to_string());
        if told < shown { told += 1; println!("person {} level {} at {} in the fight {:?} on day {}", player.id.0, player.body.level, place.name, fight.id, at.0 / 1440); }
    }
    for ((band, what), counts) in tallies {
        let mut counts: Vec<_> = counts.into_iter().collect();
        counts.sort_by_key(|(value, count)| (std::cmp::Reverse(*count), value.clone()));
        println!("{band:9} {what}: {}", counts.iter().take(9).map(|(value, count)| format!("{value} {count}")).collect::<Vec<_>>().join(", "));
    }
    Ok(())
}
