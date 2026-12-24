//! A run beside canon: when each floor fell, how many had died, and who they were, against `experiments/canon`.
//! Reads the last saved day it is given and the saved days before it; writes nothing.
//!
//! usage: canon RUN_DIR LAST_DAY [DAY...]: the days to read the ready flow and the levels at

use std::collections::BTreeMap;
use std::path::Path;
use a2_content::runtime::ChronicleName;
use a2_sim::state::Life;
use a2_worldlab::{ready::Census, storage, Result};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn table(path: &str) -> Result<Vec<Vec<String>>> {
    Ok(std::fs::read_to_string(path)?.lines().skip(1).map(|line| line.split('\t').map(str::to_owned).collect()).collect())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let Some((root, last)) = args.get(1).zip(args.get(2)) else { return Err("usage: canon RUN_DIR LAST_DAY [DAY...]".into()); };
    let (observed, bands) = (table("experiments/canon/observations.tsv")?, table("experiments/canon/bands.tsv")?);
    let canon = |floor: u8| observed.iter().find(|row| row[0] == "floor-cleared-day" && row[1] == floor.to_string()).map_or("-", |row| &row[2]);
    let band = |quantity: &str, subject: u32| bands.iter().find(|row| row[0] == quantity && row[1] == subject.to_string()).map_or("-".to_owned(), |row| format!("{} to {}", row[2], row[3]));
    let last: u32 = last.parse()?;
    let world = storage::restore_day_for_timing(Path::new(root), last)?;
    let content = &world.content;
    let people = world.players.iter().count();
    let mut plans: BTreeMap<u32, String> = BTreeMap::new();
    for event in world.chronicle.held(..) {
        if content.runtime.chronicle_name(event.kind) == Some(ChronicleName::IntentionChange) && let (Some(who), Some(method)) = (event.actors.first(), event.second.and_then(|method| content.methods.get(method as usize))) {
            plans.insert(who.0, method.name.clone());
        }
    }
    println!("{people} people to day {last}, seed {}\n\n| Floor | Fell on day | Days it took | Canon | Band |\n|---|---|---|---|---|", world.seed);
    let mut before = 0.0;
    for floor in &content.floors {
        let Some((at, _)) = floor.boss.and_then(|boss| world.bosses[boss.index()].fallen) else { continue; };
        let day = f64::from(at.0) / 1440.0;
        println!("| {} | {day:.1} | {:.1} | {} | {} |", floor.number, day - before, canon(floor.number), band("floor-cleared-day", floor.number.into()));
        before = day;
    }
    let deaths: Vec<_> = world.players.iter().filter_map(|player| match player.life { Life::Dead { at, event } => Some((player, at, event)), _ => None }).collect();
    println!("\n| To day | Dead in all | Permille | In those days | Of 1,000 living a day | Band, permille |\n|---|---|---|---|---|---|");
    let mut dead = 0;
    for to in (10..=last).step_by(10) {
        let now = deaths.iter().filter(|(_, at, _)| at.0 < to * 1440).count();
        println!("| {to} | {now} | {} | {} | {:.2} | {} |", now * 1000 / people, now - dead, (now - dead) as f64 * 100.0 / (people - dead) as f64, band("dead-permille", to));
        dead = now;
    }
    let mut tallies: BTreeMap<&str, BTreeMap<String, usize>> = BTreeMap::new();
    let mut note = |what, value: String| *tallies.entry(what).or_default().entry(value).or_default() += 1;
    for (player, at, event) in &deaths {
        let month = if at.0 < 30 * 1440 { "to day 30" } else { "after" };
        note("level", format!("{month}, {}", match player.body.level { 0..=1 => "1", 2..=4 => "2 to 4", 5..=7 => "5 to 7", 8..=10 => "8 to 10", 11..=13 => "11 to 13", _ => "14 up" }));
        note("career", player.mind.career.map_or("none".into(), |career| content.careers[career.index()].name.clone()));
        note("plan", plans.get(&player.id.0).cloned().unwrap_or_else(|| "none".into()));
        note("people in the fight, where it was kept", world.fights.iter().find(|fight| fight.events.binary_search(event).is_ok()).map_or("not kept".into(), |fight| fight.players.len().to_string()));
    }
    println!();
    for (what, counts) in tallies {
        let mut counts: Vec<_> = counts.into_iter().collect();
        counts.sort_by_key(|(value, count)| (std::cmp::Reverse(*count), value.clone()));
        println!("- Dead by {what}: {}.", counts.iter().take(12).map(|(value, count)| format!("{value} {count}")).collect::<Vec<_>>().join("; "));
    }
    let mut earlier: Option<(u32, Census)> = None;
    for day in args.iter().skip(3) {
        let day: u32 = day.parse()?;
        let then = storage::restore_day_for_timing(Path::new(root), day)?;
        let mut levels: Vec<_> = then.players.iter().filter(|player| player.is_alive()).map(|player| player.body.level).collect();
        levels.sort_unstable();
        let at = |permille: usize| levels[(levels.len() - 1) * permille / 1000];
        let census = Census::of(&then);
        println!("- Day {day}: {} living; levels {} at the median, {} at the top tenth, {} at the top hundredth, {} the highest.", levels.len(), at(500), at(900), at(990), at(1000));
        if let Some((from, before)) = &earlier { println!("  - Ready flow from day {from}: {}", before.flow(&census)); }
        earlier = Some((day, census));
    }
    Ok(())
}
