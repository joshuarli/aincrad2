//! Whom a wild place kills. The living of a saved day who are strong enough go there alone, meet what its own encounter table holds, and fight as the
//! engine fights. For each of them, how many in a thousand meetings kill them, and the state they went in with; those it kills come first. Read-only.
//!
//! usage: odds RUN_DIR DAY PLACE LEAST_LEVEL [MEETINGS]

use std::path::Path;
use a2_battle::{setup::Setup, Doctrine, Recorder};
use a2_worldlab::{storage, Result};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() < 5 { return Err("usage: odds RUN_DIR DAY PLACE LEAST_LEVEL [MEETINGS]".into()); }
    let least: u8 = args[4].parse()?;
    let meetings = args.get(5).map_or(Ok(12), |meetings| meetings.parse::<u32>())?;
    let mut world = storage::restore_day_to_run(Path::new(&args[1]), args[2].parse()?)?;
    let content = world.content.clone();
    let place = content.locations.iter().find(|place| place.name == args[3]).ok_or("no such place")?;
    let groups = &content.encounter_tables[place.encounter_table.ok_or("nothing is met there")?.index()].groups;
    let weights: u32 = groups.iter().map(|group| u32::from(group.weight)).sum();
    let who: Vec<_> = world.players.iter().filter(|player| player.is_alive() && player.weapon.is_some() && player.body.level >= least).map(|player| player.id).collect();
    let mut rows = Vec::new();
    for &id in &who {
        world.players[id.index()].body.location = place.id;
        let mut died = 0;
        let mut state = String::new();
        for (index, group) in groups.iter().enumerate() {
            for meeting in 0..meetings {
                let setup = world.encounter_setup(&[id], group.monster, group.count, a2_base::ids::EpisodeId(u32::MAX - meeting), u16::try_from(index)?);
                if state.is_empty() { state = wounds(&setup, &world.battle); }
                if a2_battle::resolve(&world.battle, &setup, &mut Doctrine::new(&world.battle), Recorder::Off).deaths.iter().any(|death| death.target.0 == 0) { died += u32::from(group.weight); }
            }
        }
        rows.push((died * 1000 / (weights * meetings), id.0, world.players[id.index()].body.level, state));
    }
    rows.sort_by_key(|row| (std::cmp::Reverse(row.0), row.1));
    println!("{} people of level {least} or above; {} of them die in one meeting of a hundred or more", rows.len(), rows.iter().filter(|row| row.0 >= 10).count());
    println!("| Die in 1,000 meetings | Person | Level | What they carry in |\n|---|---|---|---|");
    for (dead, person, level, state) in rows.iter().filter(|row| row.0 > 0) { println!("| {dead} | {person} | {level} | {state} |"); }
    Ok(())
}

/// The wounds and lost parts of whoever goes in, those that never mend apart from those that do.
fn wounds(setup: &Setup, pack: &a2_battle::BattlePack) -> String {
    let (mut lost, mut lasting, mut mending) = (0, Vec::new(), 0);
    for injury in &setup.combatants[0].injuries {
        match injury.wound {
            None => lost += 1,
            Some(wound) if injury.permanent => lasting.push(pack.wounds[usize::from(wound.0)].name.as_str()),
            Some(_) => mending += 1,
        }
    }
    format!("{lost} parts gone, {mending} wounds that mend, for good: {}", if lasting.is_empty() { "none".to_owned() } else { lasting.join(", ") })
}
