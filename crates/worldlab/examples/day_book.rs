//! How people of one level and career spend a day: the hours each kind of action takes, the experience it comes to, and a few days told hour by hour.
//! Continues a saved day in memory; writes nothing.
//!
//! `BOOK_SETTLE` sets `settle-full-every` first, `BOOK_BRIEFINGS` and `BOOK_AFTER` as told below.
//!
//! usage: day_book RUN_DIR DAY LEVEL CAREER [SHOWN] [POOLS: what the grounds of floors 2 to 11 hold, in tenths of what they do]

use std::collections::BTreeMap;
use std::path::Path;
use a2_base::time::SimTime;
use a2_worldlab::{storage, Result};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let (Some(root), Some(day), Some(level), Some(career)) = (args.get(1), args.get(2), args.get(3), args.get(4)) else { return Err("usage: day_book RUN_DIR DAY LEVEL CAREER [SHOWN]".into()); };
    let shown: usize = args.get(5).map_or(Ok(3), |count| count.parse())?;
    let (day, level): (u32, u8) = (day.parse()?, level.parse()?);
    let mut world = storage::restore_day_to_run(Path::new(root), day)?;
    // Set for a look at a change: a pack whose towns' briefings to take, and how many days to live by them first.
    if let Ok(pack) = std::env::var("BOOK_BRIEFINGS") {
        let pack = a2_cardinal::compile_with_overlays(Path::new(&pack), &[])?;
        std::sync::Arc::make_mut(&mut world.content).public_briefings = pack.public_briefings;
    }
    if let Ok(every) = std::env::var("BOOK_SETTLE") { std::sync::Arc::make_mut(&mut world.content).tuning.settle_full_every = every.parse()?; }
    let later: u32 = std::env::var("BOOK_AFTER").map_or(Ok(0), |days| days.parse())?;
    world.run_until(SimTime((day + later) * 1440));
    let day = day + later;
    if let Some(tenths) = args.get(6) {
        let tenths: u16 = tenths.parse()?;
        let content = std::sync::Arc::make_mut(&mut world.content);
        for index in 0..content.locations.len() {
            let place = &mut content.locations[index];
            if (2..=11).contains(&content.runtime.floor_of(place.id)) { place.spawn_pool = place.spawn_pool * tenths / 10; }
        }
    }
    let people: Vec<_> = world.players.iter().filter(|player| player.is_alive() && player.body.level == level
        && player.mind.career.is_some_and(|held| world.content.careers[held.index()].name == *career)).map(|player| player.id).collect();
    let experience = |world: &a2_sim::World, id: a2_base::ids::PlayerId| { let body = &world.players[id.index()].body; world.content.tuning.total_xp(body.level, body.xp) };
    let before: Vec<u64> = people.iter().map(|id| experience(&world, *id)).collect();
    let mut spent: BTreeMap<String, u32> = BTreeMap::new();
    let (mut waits, mut promises) = (BTreeMap::<String, u32>::new(), BTreeMap::<String, u32>::new());
    let wins = |world: &a2_sim::World| world.combat_metrics.wins_by_level.get(&level).copied().unwrap_or(0);
    let won = wins(&world);
    let at_level = world.players.iter().filter(|player| player.is_alive() && player.body.level == level).count();
    // How many of a floor's wild places have no creature left in them, sampled with the hours.
    let mut spent_places: BTreeMap<u8, (u32, u32)> = BTreeMap::new();
    // What stands between them and ground that pays, and how far above or below them the creatures are where they hunt.
    let (mut barriers, mut ground) = (BTreeMap::<String, u32>::new(), BTreeMap::<i32, u32>::new());
    let mut books = vec![Vec::new(); shown.min(people.len())];
    // Of the ground they hold a danger for, how far the hardest that is not above them stands from their level, and how confident they are.
    let danger = world.content.runtime.fact(a2_content::runtime::FactName::ZoneDanger).expect("a world has danger");
    let (mut hardest, mut above) = (BTreeMap::<i32, u32>::new(), BTreeMap::<i32, u32>::new());
    for id in &people {
        let view = world.observe(*id);
        let held: Vec<i32> = view.beliefs.iter().filter(|belief| belief.fact.kind == danger && belief.confidence.get() >= world.content.tuning.assumption_confidence)
            .filter(|belief| world.content.locations.get(belief.fact.a as usize).is_some_and(|place| !place.safe && place.encounter_table.is_some()))
            .map(|belief| belief.value - i32::from(view.me.level)).collect();
        *hardest.entry(held.iter().copied().filter(|gap| *gap <= 0).max().unwrap_or(-99)).or_default() += 1;
        *above.entry(held.iter().copied().max().unwrap_or(-99)).or_default() += 1;
    }
    println!("hardest ground known that is not above them, less their level: {hardest:?}; hardest known at all: {above:?}");
    for hour in 0..24 {
        world.run_until(SimTime(day * 1440 + hour * 60 + 30));
        for place in world.content.locations.iter().filter(|place| place.encounter_table.is_some() && place.spawn_pool > 0) {
            let row = spent_places.entry(world.content.runtime.floor_of(place.id)).or_default();
            row.0 += u32::from(world.locations[place.id.index()].pool == 0);
            row.1 += 1;
        }
        for (index, id) in people.iter().enumerate() {
            let player = &world.players[id.index()];
            let action = player.activity.as_ref().map_or("idle".to_owned(), |activity| {
                let told = format!("{:?}", activity.action);
                told.split([' ', '{', '(']).next().unwrap_or_default().to_owned()
            });
            if player.is_alive() && hour % 6 == 3 { *barriers.entry(format!("{:?}", a2_sim::agent::training_barrier(&world.observe(*id), &world.content))).or_default() += 1; }
            if action == "Hunt" && let Some(table) = world.content.locations[player.body.location.index()].encounter_table {
                let groups = &world.content.encounter_tables[table.index()].groups;
                let common = groups.iter().max_by_key(|group| group.weight).expect("a table has a group");
                *ground.entry(i32::from(world.content.monsters[common.monster.index()].level) - i32::from(player.body.level)).or_default() += 1;
            }
            if action == "Wait" {
                let plan = player.mind.intention.as_ref().map_or("none".to_owned(), |held| format!("{} step {} {:.40}", world.content.methods[held.method.index()].name, held.step, format!("{:?}", held.steps.get(usize::from(held.step)))));
                let role = player.party.map_or("alone".to_owned(), |party| {
                    let party = &world.parties[party.index()];
                    if party.leader == *id { format!("leads {}{}", party.members.len(), if party.pending_members.is_empty() { "" } else { " with some pending" }) }
                    else { format!("follows who does {}", world.players[party.leader.index()].activity.as_ref().map_or("idle".to_owned(), |activity| format!("{:?}", activity.action).split([' ', '{', '(']).next().unwrap_or_default().to_owned())) }
                });
                let now = world.time.0;
                let mut due: Vec<_> = player.standing.commitments.iter().filter_map(|id| world.standing.commitments.get(id.index()))
                    .filter(|c| matches!(c.phase, a2_sim::state::CPhase::Open | a2_sim::state::CPhase::Proposed) && !matches!(c.proposal, a2_protocol::Proposal::Membership))
                    .filter(|c| c.window.end.0 >= now && c.window.start.0 <= now + 720)
                    .map(|c| (c.window.start.0.saturating_sub(now), format!("{} {} {} {}", format!("{:?}", c.proposal).split([' ', '{', '(']).next().unwrap_or_default(), if c.created_by == *id { "own" } else { "theirs" }, if matches!(c.phase, a2_sim::state::CPhase::Proposed) { "asked" } else { "agreed" },
                        if c.window.start.0 <= now { format!("under way {} h, {} h left", (now - c.window.start.0) / 60, (c.window.end.0 - now) / 60) } else { format!("in {} h", (c.window.start.0 - now) / 60 + 1) }))).collect();
                due.sort();
                let promised = due.first().map_or("nothing due".to_owned(), |(_, what)| what.clone());
                *waits.entry(format!("{role} | {plan}")).or_default() += 1;
                *promises.entry(format!("{} | {promised}", role.split(' ').next().unwrap_or_default())).or_default() += 1;
            }
            *spent.entry(action.clone()).or_default() += 1;
            if index < books.len() {
                let plan = player.mind.intention.as_ref().map_or("-", |held| world.content.methods[held.method.index()].name.as_str());
                books[index].push(format!("{hour:2}h {action} at {} (floor {}), plan {plan}, hp {}/{}, fatigue {}{}", world.content.locations[player.body.location.index()].name,
                    world.content.runtime.floor_of(player.body.location), player.body.hp, player.body.hp_max, player.body.fatigue, if player.party.is_some() { ", in company" } else { "" }));
            }
        }
    }
    world.run_until(SimTime((day + 1) * 1440));
    println!("fights won by anyone of level {level}: {} by {at_level} people", wins(&world) - won);
    println!("wild places found empty of creatures, by floor: {}", spent_places.iter().map(|(floor, (empty, all))| format!("{floor}: {}%", empty * 100 / all)).collect::<Vec<_>>().join(", "));
    let cost = f64::from(world.content.tuning.xp_to_next(level));
    let gained: Vec<f64> = people.iter().zip(&before).map(|(id, had)| (experience(&world, *id) - had) as f64 / cost).collect();
    println!("{} people, {:.3} of a level each, {} gained nothing", people.len(), gained.iter().sum::<f64>() / people.len().max(1) as f64, gained.iter().filter(|got| **got == 0.0).count());
    println!("search for ground, at four hours of the day: {barriers:?}");
    println!("hours hunted, by the commonest creature's level less their own: {ground:?}");
    for tally in [&waits, &promises] {
        let mut rows: Vec<_> = tally.iter().collect();
        rows.sort_by_key(|(_, count)| std::cmp::Reverse(**count));
        for (what, count) in rows.iter().take(32) { println!("    waits {count:5} {what}"); }
    }
    let all: u32 = spent.values().sum();
    let mut spent: Vec<_> = spent.into_iter().collect();
    spent.sort_by_key(|(_, hours)| std::cmp::Reverse(*hours));
    for (action, hours) in spent { println!("  {action:16} {:.1} h", f64::from(hours) * 24.0 / f64::from(all)); }
    for (id, book) in people.iter().zip(books) { println!("person {}:", id.0); for line in book { println!("  {line}"); } }
    Ok(())
}
