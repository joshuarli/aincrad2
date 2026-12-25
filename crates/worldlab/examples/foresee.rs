//! Whether a morning can foresee a day: how many of a day's decisions pursue a plan the same person ranked high at their first
//! decision of the morning. Read-only.
//!
//! usage: foresee RUN_DIR DAY
use std::collections::BTreeMap;
use std::path::Path;
use a2_base::ids::{MethodId, PlayerId};
use a2_base::time::{SimTime, MINUTES_PER_DAY, MINUTES_PER_HOUR};
use a2_protocol::Action;
use a2_worldlab::{storage, Result};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// How often what has been traced is read and let go.
const READ_EVERY: u32 = 30;

#[derive(Default)]
struct Day { morning: Vec<u16>, last: Option<Option<MethodId>>, failed: bool, seen: u32, unforeseen: u32 }

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let [_, root, day] = args.as_slice() else { return Err("usage: foresee RUN_DIR DAY".into()); };
    let mut world = storage::restore_day_to_run(Path::new(root), day.parse()?)?;
    storage::page_history(Path::new(root), &mut world)?;
    let front = |level: u8| if level <= 10 { "levels 1 to 10" } else { "level 11 and up" };
    let band: Vec<_> = world.players.iter().map(|player| front(player.body.level)).collect();
    world.traced = world.players.iter().filter(|player| player.is_alive()).map(|player| player.id).collect();
    let end = world.time.plus_minutes(MINUTES_PER_DAY);
    let mut days: BTreeMap<PlayerId, Day> = BTreeMap::new();
    let mut counts: BTreeMap<(&str, String), u32> = BTreeMap::new();
    let mut surprises: BTreeMap<(&str, String), u32> = BTreeMap::new();
    while world.time < end {
        world.run_until(SimTime((world.time.0 + READ_EVERY).min(end.0)));
        for made in std::mem::take(&mut world.traces) {
            let band = band[made.player.index()];
            let held = days.entry(made.player).or_default();
            let mut note = |what: &str| *counts.entry((band, what.to_owned())).or_default() += 1;
            if held.morning.is_empty() && made.time.minute_of_day() >= 6 * MINUTES_PER_HOUR && !made.trace.methods.is_empty() {
                let mut ranked: Vec<_> = made.trace.methods.iter().filter(|method| method.allowed).collect();
                ranked.sort_by_key(|method| (std::cmp::Reverse(method.utility), method.id));
                for method in ranked { if !held.morning.contains(&method.id) { held.morning.push(method.id); } }
                if !held.morning.is_empty() { note("the morning's own"); (held.last, held.failed) = (Some(made.method), made.report.action_failure.is_some()); continue; }
            }
            if held.morning.is_empty() { note("before the morning"); continue; }
            held.seen += 1;
            let rank = made.method.map(|method| held.morning.iter().position(|id| *id == method.0));
            let what = if held.last == Some(made.method) && made.method.is_some() { "goes on with the plan in hand".to_owned() }
                else { match rank {
                    None => "has no plan".to_owned(),
                    Some(Some(rank)) if rank < 4 => format!("turns to the morning's plan {}", rank + 1),
                    Some(Some(_)) => "turns to a plan the morning ranked lower".to_owned(),
                    Some(None) => "turns to a plan the morning did not allow".to_owned(),
                } };
            note(&what);
            let cause = if !made.trace.proposals.is_empty() { "somebody's offer lies unanswered" } else if held.failed { "the last act failed" }
                else if matches!(made.turn.action, Action::RestToHeal { .. } | Action::Treat { .. }) { "hurt" } else { "nothing seen" };
            if matches!(rank, Some(None)) || matches!(rank, Some(Some(place)) if place >= 4) {
                if held.last != Some(made.method) { held.unforeseen += 1; *surprises.entry((band, format!("{cause}: {}", world.content.methods[made.method.expect("a ranked plan").index()].name))).or_default() += 1; }
            }
            note(&format!("  and {cause}"));
            (held.last, held.failed) = (Some(made.method), made.report.action_failure.is_some());
        }
    }
    for ((band, what), count) in &counts { println!("{band:<16} {count:>7} {what}"); }
    for band in ["levels 1 to 10", "level 11 and up"] {
        let mut rows: Vec<_> = surprises.iter().filter(|((of, _), _)| *of == band).collect(); rows.sort_by_key(|(_, count)| std::cmp::Reverse(**count));
        println!("{band}: plans the morning had not among its best four"); for ((_, what), count) in rows.into_iter().take(14) { println!("  {count:>6} {what}"); }
    }
    let people = days.values().filter(|day| day.seen > 0).count().max(1);
    println!("{people} people with a morning and a day, {} surprises, {} of them had none", days.values().map(|day| day.unforeseen).sum::<u32>(), days.values().filter(|day| day.seen > 0 && day.unforeseen == 0).count());
    Ok(())
}
