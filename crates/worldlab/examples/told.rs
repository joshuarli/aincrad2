//! What people set out to explore, by what they have heard of it, on saved days of a run. Read-only.
//!
//! usage: told RUN_DIR LEVEL DAY...
//!
//! Of the living at LEVEL or above who hold a plan to find something out: the ground they would go to, how many of the living have searched it,
//! whether they already hold how dangerous it is, and how many know every open way from it that anyone who searched it knows.

use std::collections::BTreeMap;
use std::path::Path;
use a2_worldlab::{storage, Result};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() < 4 { return Err("usage: told RUN_DIR LEVEL DAY...".into()); }
    let least: u8 = args[2].parse()?;
    println!("| Day | Plan | Ground | People | Searched by somebody living | By how many, on average | Its danger is known to them | A friend of theirs has searched it |\n|---|---|---|---|---|---|---|---|");
    for day in &args[3..] {
        let world = storage::restore_day_for_timing(Path::new(&args[1]), day.parse()?)?;
        let danger = world.content.runtime.fact(a2_content::runtime::FactName::ZoneDanger).ok_or("no such fact")?;
        let mut searched: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for player in world.players.iter().filter(|player| player.is_alive()) {
            for place in &player.explored_locations { searched.entry(*place).or_default().push(player.id); }
        }
        let mut rows: BTreeMap<(String, String), [usize; 5]> = BTreeMap::new();
        for player in world.players.iter().filter(|player| player.is_alive() && player.body.level >= least) {
            let Some(held) = player.mind.intention.as_ref() else { continue; };
            let plan = world.content.methods[held.method.index()].name.clone();
            if !matches!(plan.as_str(), "explore-frontier" | "scout-boss-room") { continue; }
            let view = world.observe(player.id);
            let probe = a2_sim::agent::position_probe(&view, &world.content, 1);
            let target = if plan == "explore-frontier" { probe.exploration_target } else { probe.boss_scouting_target };
            let Some(target) = target else { continue; };
            let row = rows.entry((plan, format!("{:?}", world.content.locations[target.index()].kind))).or_default();
            let others = searched.get(&target).map_or(&[][..], Vec::as_slice);
            row[0] += 1;
            row[1] += usize::from(!others.is_empty());
            row[2] += others.len();
            row[3] += usize::from(view.beliefs.iter().any(|belief| belief.fact.kind == danger && belief.fact.a == u32::from(target.0) && belief.confidence.get() >= world.content.tuning.assumption_confidence));
            row[4] += usize::from(view.relationships.iter().any(|known| known.friend && !known.dead && others.contains(&known.player)));
        }
        for ((plan, kind), row) in rows {
            println!("| {day} | {plan} | {kind} | {} | {} | {} | {} | {} |", row[0], row[1], row[2] / row[0].max(1), row[3], row[4]);
        }
    }
    Ok(())
}
