//! Why people died in the fights a saved day still keeps: each fatal one fought again a few hundred times as it was, and with one thing about it changed.
//! What a change saves is that thing's share of the danger. The fights are those that ended in a death, so as they were they are worse than the usual ones. Read-only.
//!
//! usage: relive RUN_DIR SAVED_DAY FROM_DAY LEAST_LEVEL MOST_LEVEL [SEEDS]

use std::collections::BTreeMap;
use std::path::Path;
use a2_battle::setup::Setup;
use a2_battle::{Doctrine, Recorder};
use a2_worldlab::{storage, Result};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let number = |at: usize| args.get(at).ok_or("usage: relive RUN_DIR SAVED_DAY FROM_DAY LEAST_LEVEL MOST_LEVEL [SEEDS]")?.parse::<u32>().map_err(|error| error.to_string());
    let (day, from, least, most) = (number(2)?, number(3)?, number(4)?, number(5)?);
    let seeds = args.get(6).map_or(Ok(200), |seeds| seeds.parse::<u64>())?;
    let world = storage::restore_day_for_timing(Path::new(&args[1]), day)?;
    let pack = &world.battle;
    let mut tally: BTreeMap<&str, (u64, u64)> = BTreeMap::new();
    let mut fights = 0;
    let mut ails: BTreeMap<String, u32> = BTreeMap::new();
    let mut lost: BTreeMap<String, u32> = BTreeMap::new();
    let mut shares: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    for fight in world.fights.iter().filter(|fight| fight.boss.is_none() && fight.time.0 >= from * 1440 && world.players.iter().any(|player| matches!(player.life, a2_sim::state::Life::Dead { event, .. } if fight.events.binary_search(&event).is_ok()))) {
        let level = fight.players.iter().map(|id| u32::from(world.players[id.index()].body.level)).max().unwrap_or(0);
        if level < least || level > most { continue; }
        fights += 1;
        let people = fight.players.len();
        let mut shown = |what: &'static str, change: &dyn Fn(&mut Setup)| {
            for seed in 0..seeds {
                let mut setup = fight.setup.clone();
                setup.seed = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15);
                change(&mut setup);
                let outcome = a2_battle::resolve(pack, &setup, &mut Doctrine::new(pack), Recorder::Off);
                let row = tally.entry(what).or_default();
                row.0 += u64::try_from(people).expect("a party fits");
                row.1 += u64::try_from(outcome.deaths.iter().filter(|death| usize::from(death.target.0) < people).count()).expect("a party fits");
            }
        };
        shown("as it was", &|_| {});
        shown("without wounds", &|setup| for person in &mut setup.combatants[..people] { person.injuries.clear(); });
        shown("with every part back", &|setup| for person in &mut setup.combatants[..people] { person.injuries.retain(|injury| injury.wound.is_some()); });
        shown("with what mends mended", &|setup| for person in &mut setup.combatants[..people] { person.injuries.retain(|injury| injury.wound.is_none() || injury.permanent); });
        shown("fresh", &|setup| for person in &mut setup.combatants[..people] { person.injuries.clear(); person.start_shares.clear(); person.start_gauges.clear(); person.start_statuses.clear(); });
        shown("breaking off at 600", &|setup| for person in &mut setup.combatants[..people] { person.retreat_below = person.retreat_below.max(600); person.potion_below = person.potion_below.max(600); });
        shown("one creature fewer", &|setup| if setup.combatants.len() > people + 1 { setup.combatants.pop(); });
        shown("full gauges", &|setup| for person in &mut setup.combatants[..people] { person.start_shares.clear(); person.start_gauges.clear(); });
        shown("without what ails them", &|setup| for person in &mut setup.combatants[..people] { person.start_statuses.clear(); });
        for (slot, gauge) in pack.gauges.iter().enumerate() { shown(Box::leak(format!("full {}", gauge.name).into_boxed_str()), &|setup| for person in &mut setup.combatants[..people] { person.start_shares.retain(|(id, _)| usize::from(id.0) != slot); person.start_gauges.retain(|(id, _)| usize::from(id.0) != slot); }); }
        for person in &fight.setup.combatants[..people] { for (status, _) in &person.start_statuses { *ails.entry(pack.statuses[usize::from(status.0)].name.clone()).or_default() += 1; } for injury in person.injuries.iter().filter(|injury| injury.wound.is_none() && injury.prosthetic.is_none()) { *lost.entry(pack.bodies[usize::from(person.body.0)].parts[usize::from(injury.part.0)].name.clone()).or_default() += 1; } for (gauge, share) in &person.start_shares { let row = shares.entry(pack.gauges[usize::from(gauge.0)].name.clone()).or_default(); row.0 += 1; row.1 += i64::from(*share); } }
        shown("met from the front", &|setup| setup.opening = None);
    }
    println!("{fights} fights; going in with {ails:?}; without {lost:?}; mean start of a gauge, permille, where it was not full: {:?}", shares.iter().map(|(name, (count, sum))| (name, count, sum / count)).collect::<Vec<_>>());
    for (what, (met, dead)) in tally { println!("{what:28} {:.1}% die", dead as f64 * 100.0 / met as f64); }
    Ok(())
}
