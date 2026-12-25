//! What a company of a given size has to fear from a floor's lord: healthy people of the level it asks, sent in as a saved day has them.
//!
//! `boss_odds RUN_DIR DAY FLOOR DRAWS SIZE...`: for each size, how many of the draws are won, how many die in each, and how long a fight lasts.
use a2_base::ids::EpisodeId;
use a2_battle::{Doctrine, Recorder};
use a2_worldlab::{storage, Result};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let [_, root, day, floor, draws, sizes @ ..] = args.as_slice() else { return Err("usage: boss_odds RUN_DIR DAY FLOOR DRAWS SIZE...".into()); };
    let (floor, draws): (u8, u32) = (floor.parse()?, draws.parse()?);
    let world = storage::restore_day_to_run(std::path::Path::new(root), day.parse()?)?;
    let boss = world.content.floors.iter().find(|def| def.number == floor).and_then(|def| def.boss).ok_or("no such floor")?;
    if world.bosses[boss.index()].fallen.is_some() { return Err("that lord has fallen".into()); }
    let ask = world.content.bosses[boss.index()].raid_min_level;
    let ready: Vec<_> = world.players.iter().filter(|person| person.is_alive() && person.weapon.is_some() && (ask..=ask + 3).contains(&u16::from(person.body.level))
        && person.body.hp * 10 >= person.body.hp_max * 9 && person.fighting.injuries.iter().all(|injury| injury.permanent)).map(|person| person.id).collect();
    println!("floor {floor}, day {day}: asks {} of level {ask}; {} healthy people of level {ask} to {}", world.content.bosses[boss.index()].raid_min_size, ready.len(), ask + 3);
    for size in sizes {
        let size: usize = size.parse()?;
        if ready.len() < size { continue; }
        let (mut won, mut dead, mut ticks) = (0u32, 0usize, 0u64);
        let mut ends = std::collections::BTreeMap::new();
        for draw in 0..draws {
            // A different company each time, taken in turn from everybody ready.
            let company: Vec<_> = (0..size).map(|at| ready[(draw as usize * 7 + at * ready.len() / size) % ready.len()]).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
            let setup = world.boss_setup(&company, boss, EpisodeId(9_000_000 + draw), 0);
            let out = a2_battle::resolve(&world.battle, &setup, &mut Doctrine::new(&world.battle), Recorder::Off);
            let lives = out.carryover[..company.len()].iter().filter(|carry| carry.alive).count();
            let lord = &out.carryover[company.len()];
            // Side 0 is the company. As in the world, a lord who runs off isn't beaten, and one still lying there is finished off.
            won += u32::from(lives > 0 && out.results.iter().any(|(side, result)| side.0 == 0 && *result == a2_battle::SideResult::Won) && lord.status != a2_battle::LifeState::Fled);
            *ends.entry(format!("{:?}", lord.status)).or_insert(0u32) += 1;
            dead += out.deaths.iter().filter(|death| usize::from(death.target.0) < company.len()).count();
            ticks += u64::from(out.duration);
        }
        println!("{size:>3} people: {won} of {draws} won, {:.2} die in a fight, {:.0} ticks, the lord ends {ends:?}", dead as f64 / f64::from(draws), ticks as f64 / f64::from(draws));
    }
    Ok(())
}
