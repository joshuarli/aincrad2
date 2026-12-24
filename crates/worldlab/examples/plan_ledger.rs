//! What each plan cost and brought the people behind the front: hours given to it, experience gained while it was held, and who died holding it.
//! Continues a saved day in memory, hour by hour; writes nothing.
//!
//! usage: plan_ledger RUN_DIR DAY DAYS BELOW: people up to BELOW levels short of the next boss's ask on DAY

use std::collections::BTreeMap;
use std::path::Path;
use a2_base::time::SimTime;
use a2_worldlab::{storage, Result};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[derive(Default)]
struct Row { hours: u32, wild: u32, gained: u64, deaths: u32, doing: BTreeMap<String, u32>, ground: BTreeMap<i32, u32>, company: BTreeMap<usize, u32> }

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let [_, root, day, days, below] = args.as_slice() else { return Err("usage: plan_ledger RUN_DIR DAY DAYS BELOW".into()); };
    let (day, days, below): (u32, u32, u16) = (day.parse()?, days.parse()?, below.parse()?);
    let mut world = storage::restore_day_for_timing(Path::new(root), day)?;
    let ask_of = |world: &a2_sim::World| world.content.runtime.boss_order().iter().find(|id| world.bosses[id.index()].fallen.is_none()).map_or(0, |id| world.content.bosses[id.index()].raid_min_level);
    let ask = ask_of(&world);
    let near: Vec<_> = world.players.iter().filter(|player| player.is_alive() && u16::from(player.body.level) < ask && u16::from(player.body.level) + below >= ask).map(|player| player.id).collect();
    let experience = |world: &a2_sim::World, id: a2_base::ids::PlayerId| { let body = &world.players[id.index()].body; world.content.tuning.total_xp(body.level, body.xp) };
    let plan = |world: &a2_sim::World, id: a2_base::ids::PlayerId| world.players[id.index()].mind.intention.as_ref().map_or("none".to_owned(), |held| world.content.methods[held.method.index()].name.clone());
    let start: Vec<_> = near.iter().map(|id| world.players[id.index()].body.level).collect();
    let mut last: Vec<_> = near.iter().map(|id| (plan(&world, *id), experience(&world, *id), true)).collect();
    let mut rows: BTreeMap<String, Row> = BTreeMap::new();
    for hour in 1..=days * 24 {
        world.run_until(SimTime(day * 1440 + hour * 60));
        for (id, (held, had, alive)) in near.iter().zip(&mut last) {
            if !*alive { continue; }
            let row = rows.entry(held.clone()).or_default();
            let player = &world.players[id.index()];
            row.hours += 1;
            row.wild += u32::from(!world.content.locations[player.body.location.index()].safe);
            if player.is_alive() {
                let action = player.activity.as_ref().map_or("idle".to_owned(), |activity| format!("{:?}", activity.action).split([' ', '{', '(']).next().unwrap_or_default().to_owned());
                if action == "Hunt" {
                    if let Some(table) = world.content.locations[player.body.location.index()].encounter_table {
                        let common = world.content.encounter_tables[table.index()].groups.iter().max_by_key(|group| group.weight).expect("a table has a group");
                        *row.ground.entry(i32::from(world.content.monsters[common.monster.index()].level) - i32::from(player.body.level)).or_default() += 1;
                    }
                    *row.company.entry(player.party.map_or(1, |party| world.parties[party.index()].members.len())).or_default() += 1;
                }
                *row.doing.entry(action).or_default() += 1;
            }
            row.gained += experience(&world, *id).saturating_sub(*had);
            *alive = player.is_alive();
            row.deaths += u32::from(!*alive);
            (*held, *had) = (plan(&world, *id), experience(&world, *id));
        }
    }
    let up: u32 = near.iter().zip(&start).filter(|(id, _)| world.players[id.index()].is_alive()).map(|(id, was)| u32::from(world.players[id.index()].body.level - was)).sum();
    println!("day {day}, ask {ask}: {} people up to {below} short; {} alive {days} days on, {up} levels gained by them; the ask is then {}", near.len(), last.iter().filter(|row| row.2).count(), ask_of(&world));
    let next = world.content.tuning.total_xp(ask as u8, 0) - world.content.tuning.total_xp(ask as u8 - 1, 0);
    println!("{:28}{:>8}{:>8}{:>10}{:>8}{:>18}{:>16}", "plan", "hours", "in wild", "xp", "deaths", "levels at the ask", "levels a death");
    let mut rows: Vec<_> = rows.into_iter().collect();
    rows.sort_by_key(|(_, row)| std::cmp::Reverse((row.deaths, row.gained)));
    for (name, row) in rows.iter().filter(|(_, row)| row.deaths > 0 || row.gained > next / 2) {
        let levels = row.gained as f64 / next as f64;
        println!("{name:28}{:>8}{:>8}{:>10}{:>8}{levels:>18.1}{:>16.2}", row.hours, row.wild, row.gained, row.deaths, levels / f64::from(row.deaths.max(1)));
        let mut doing: Vec<_> = row.doing.iter().map(|(what, hours)| (*hours, what)).collect();
        doing.sort_unstable_by(|one, other| other.cmp(one));
        println!("    doing: {}", doing.iter().take(7).map(|(hours, what)| format!("{what} {hours}")).collect::<Vec<_>>().join(", "));
        println!("    hunting, by the common creature less their level: {:?}; by the size of the party: {:?}", row.ground, row.company);
    }
    Ok(())
}
