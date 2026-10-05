//! Suites about what combatants know: reading a technique they have watched before,
//! acting on a briefing that is wrong, and being read after repeating themselves.

use a2_battle::scenario::Cell;
use a2_battle::{ActorId, Degree, EventKind, Outcome, Recorder};

use crate::bounds;
use crate::check::SuiteResult;
use crate::lab::Lab;

fn percent(permille: u64) -> String { format!("{}.{}%", permille / 10, permille % 10) }

fn ability(lab: &Lab, name: &str) -> Result<a2_battle::AbilityId, String> {
    lab.pack.abilities.iter().position(|def| def.name == name).map(|index| a2_battle::AbilityId(index as u16)).ok_or_else(|| format!("the pack has no ability {name}"))
}

fn actor(actors: &[(String, ActorId)], name: &str) -> Result<ActorId, String> {
    actors.iter().find(|(known, _)| known == name).map(|(_, id)| *id).ok_or_else(|| format!("the scenario has no combatant {name}"))
}

/// Whether the first use of `ability` by `who` was broken before it resolved.
fn first_use_broken(outcome: &Outcome, who: ActorId, ability: a2_battle::AbilityId) -> Option<bool> {
    let events = &outcome.log.events;
    let started = events.iter().position(|event| matches!(event.kind, EventKind::ActionStarted { actor, ability: used, .. } if actor == who && used == ability))?;
    events[started..].iter().find_map(|event| match event.kind {
        EventKind::ActionInterrupted { actor, ability: lost, .. } if actor == who && lost == ability => Some(true),
        EventKind::ActionResolved { actor, ability: done } if actor == who && done == ability => Some(false),
        _ => None,
    })
}

/// Someone who has watched a cast before stops it; someone who has not, cannot tell when to.
pub fn recognition(lab: &Lab, _: bool) -> SuiteResult {
    let scenario = lab.scenario("duel-caster-vs-veteran").map_err(|error| error.to_string())?;
    let firebolt = ability(lab, "firebolt")?;
    let mut rates = Vec::new();
    for cell in scenario.cells() {
        let (mut casts, mut broken) = (0u64, 0u64);
        for seed in scenario.seeds.0..=scenario.seeds.1 {
            let (instance, outcome) = lab.fight(scenario, seed, &cell, Recorder::Log);
            let Some(stopped) = first_use_broken(&outcome, actor(&instance.actors, "mage")?, firebolt) else { continue; };
            casts += 1;
            broken += u64::from(stopped);
        }
        if casts == 0 { return Err("the caster never cast".to_owned()); }
        rates.push(broken * 1000 / casts);
    }
    let [novice, veteran] = rates[..] else { return Err("the scenario should vary between a novice and a veteran".to_owned()); };
    if novice > bounds::NOVICE_INTERRUPTS { return Err(format!("someone who never watched the cast broke the first one in {} of fights; at most {} allowed", percent(novice), percent(bounds::NOVICE_INTERRUPTS))); }
    if veteran < bounds::VETERAN_INTERRUPTS { return Err(format!("someone who watched the cast three times broke the first one in only {} of fights; {} wanted", percent(veteran), percent(bounds::VETERAN_INTERRUPTS))); }
    Ok(format!("first cast broken by a veteran in {}, by a novice in {}; same fighter, same throw, different knowledge", percent(veteran), percent(novice)))
}

struct Hunt { first: u64, second: u64, wasted: u64, fights: u64 }

fn hunt(lab: &Lab, scenario: &a2_battle::scenario::Scenario, cell: &Cell) -> Result<Hunt, String> {
    let wasted = ability(lab, "ice-shard")?;
    let mut total = Hunt { first: 0, second: 0, wasted: 0, fights: 0 };
    for seed in scenario.seeds.0..=scenario.seeds.1 {
        let (instance, outcome) = lab.fight(scenario, seed, cell, Recorder::Log);
        let wild = [actor(&instance.actors, "near")?, actor(&instance.actors, "far")?];
        let deaths: Vec<u32> = outcome.log.events.iter().filter(|event| matches!(event.kind, EventKind::Died { actor, .. } if wild.contains(&actor))).map(|event| event.tick).collect();
        // Only fights in which the party finished both say how long each took.
        let [first, second] = deaths[..] else { continue; };
        total.first += u64::from(first);
        total.second += u64::from(second - first);
        total.wasted += outcome.log.events.iter().filter(|event| matches!(event.kind, EventKind::AttackResolved { ability, .. } if ability == wasted)).count() as u64;
        total.fights += 1;
    }
    if total.fights < (scenario.seeds.1 - scenario.seeds.0).div_ceil(2) { return Err(format!("the party finished both creatures in only {} fights", total.fights)); }
    Ok(total)
}

/// A wrong briefing costs time until the eyes correct it; after that the party is as quick as one told the truth.
pub fn misinformation(lab: &Lab, _: bool) -> SuiteResult {
    let scenario = lab.scenario("party-wrong-briefing").map_err(|error| error.to_string())?;
    let cells = scenario.cells();
    let [right, wrong] = &cells[..] else { return Err("the scenario should have a right and a wrong briefing".to_owned()); };
    let (right, wrong) = (hunt(lab, scenario, right)?, hunt(lab, scenario, wrong)?);
    let mean = |ticks: u64, fights: u64| ticks / fights.max(1);
    let (told_true, told_false) = (mean(right.first, right.fights), mean(wrong.first, wrong.fights));
    if right.wasted != 0 { return Err(format!("a party told the truth still threw {} shards at a shell", right.wasted)); }
    if wrong.wasted == 0 { return Err("a party told a point would go through never tried one".to_owned()); }
    if told_false * 1000 < told_true * bounds::WRONG_BRIEFING_SLOWER { return Err(format!("the first kill took {told_false} ticks on a wrong briefing against {told_true} on a right one; at least {}‰ of it wanted", bounds::WRONG_BRIEFING_SLOWER)); }
    let (again_true, again_false) = (mean(right.second, right.fights), mean(wrong.second, wrong.fights));
    if again_false >= told_false { return Err(format!("having seen the truth, the party was no quicker: {again_false} ticks for the second against {told_false} for the first")); }
    if again_false * 1000 > again_true * bounds::CORRECTED_AS_QUICK { return Err(format!("having seen the truth, the party took {again_false} ticks over the second creature against {again_true} for a party told it from the start")); }
    Ok(format!("first kill in {told_true} ticks told true, {told_false} told false ({}.{} shards per fight spent on the shell); second kill in {again_true} and {again_false}", wrong.wasted / wrong.fights.max(1), wrong.wasted * 10 / wrong.fights.max(1) % 10))
}

/// Doing one thing over and over teaches the other when it is coming.
pub fn conditioning(lab: &Lab, _: bool) -> SuiteResult {
    let scenario = lab.scenario("duel-conditioning").map_err(|error| error.to_string())?;
    let slant = ability(lab, "slant")?;
    let cell = scenario.cells().remove(0);
    const USES: usize = 5;
    let (mut tried, mut countered) = ([0u64; USES], [0u64; USES]);
    for seed in scenario.seeds.0..=scenario.seeds.1 {
        let (instance, outcome) = lab.fight(scenario, seed, &cell, Recorder::Log);
        let habit = actor(&instance.actors, "one-trick")?;
        let blows = outcome.log.events.iter().filter_map(|event| match event.kind { EventKind::AttackResolved { attacker, ability, degree, .. } if attacker == habit && ability == slant => Some(degree), _ => None });
        for (use_index, degree) in blows.take(USES).enumerate() {
            tried[use_index] += 1;
            // Slipped: the cut found nothing, or only the edge of what it was meant for.
            countered[use_index] += u64::from(degree <= Degree::Graze);
        }
    }
    if tried[USES - 1] < 100 { return Err(format!("only {} fights reached a fifth use", tried[USES - 1])); }
    let rate = |index: usize| countered[index] * 1000 / tried[index].max(1);
    let (first, fifth) = (rate(0), rate(USES - 1));
    if fifth < bounds::HABIT_COUNTERED { return Err(format!("the fifth use was slipped in only {}; {} wanted", percent(fifth), percent(bounds::HABIT_COUNTERED))); }
    if fifth < first * bounds::HABIT_COUNTERED_TIMES { return Err(format!("the fifth use was slipped in {} against {} for the first; {}× wanted", percent(fifth), percent(first), bounds::HABIT_COUNTERED_TIMES)); }
    Ok(format!("the same cut slipped by use: {}", (0..USES).map(|index| percent(rate(index))).collect::<Vec<_>>().join(" → ")))
}

/// Feints thrown at the watcher of `duel-feint`, and how many of them left the watcher staggered.
fn feints(lab: &Lab, scenario: &a2_battle::scenario::Scenario, cell: &Cell) -> Result<(u64, u64), String> {
    let feint = ability(lab, "feint")?;
    let staggered = lab.pack.core.staggered.ok_or("the pack names no staggered status")?;
    let (mut thrown, mut caught) = (0, 0);
    for seed in scenario.seeds.0..=scenario.seeds.1 {
        let (instance, outcome) = lab.fight(scenario, seed, cell, Recorder::Log);
        let watcher = actor(&instance.actors, "anticipator")?;
        let events = &outcome.log.events;
        for event in events {
            match event.kind {
                EventKind::ActionResolved { ability, .. } if ability == feint => thrown += 1,
                // The stagger hangs from the feint's own resolution, not from a blow that happened to follow it.
                EventKind::StatusApplied { actor, status, .. } if actor == watcher && status == staggered => {
                    let cause = event.cause.and_then(|cause| events.iter().find(|known| known.id == cause));
                    caught += u64::from(cause.is_some_and(|cause| matches!(cause.kind, EventKind::ActionResolved { ability, .. } | EventKind::AttackResolved { ability, .. } if ability == feint)));
                }
                _ => {}
            }
        }
    }
    Ok((thrown, caught))
}

/// A feint catches whoever was taught to answer the first sign of the skill, and nobody who waits to be sure.
pub fn feinting(lab: &Lab, _: bool) -> SuiteResult {
    let scenario = lab.scenario("duel-feint").map_err(|error| error.to_string())?;
    let cells = scenario.cells();
    let [taught, patient] = &cells[..] else { return Err("the scenario should set an anticipating watcher against a patient one".to_owned()); };
    let ((thrown, caught), (control, fooled)) = (feints(lab, scenario, taught)?, feints(lab, scenario, patient)?);
    if thrown < 100 || control < 100 { return Err(format!("too few feints were thrown to say anything: {thrown} and {control}")); }
    if fooled != 0 { return Err(format!("{fooled} feints staggered a watcher who never moves before a blow can be timed")); }
    let rate = caught * 1000 / thrown;
    if rate < bounds::FEINT_CATCHES { return Err(format!("only {} of {thrown} feints caught the watcher who had learned the habit; {} wanted", percent(rate), percent(bounds::FEINT_CATCHES))); }
    Ok(format!("{} of {thrown} feints caught the watcher taught to expect the skill; 0 of {control} caught the one who waits", percent(rate)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::lab;
    use a2_battle::{FactKey, Provenance};
    use a2_battle_text::reading::{Reading, Source};

    #[test]
    fn seeing_a_blow_shrugged_off_ends_the_briefing_that_said_it_would_go_through() {
        let lab = lab();
        let scenario = lab.scenario("party-wrong-briefing").unwrap();
        let cells = scenario.cells();
        let fact = |name: &str| FactKey(lab.pack.facts.iter().position(|def| def.name == name).unwrap() as u16);
        let (resists, weak_to, shard) = (fact("resists"), fact("weak-to"), ability(&lab, "ice-shard").unwrap());
        // Who found out they had been told wrong, how many shards they began afterward, and the story shapes the fight was read as.
        let told = |cell: &Cell| {
            let (instance, outcome) = lab.fight(scenario, 3, cell, Recorder::Log);
            let events = &outcome.log.events;
            let mut corrected = Vec::new();
            for (position, event) in events.iter().enumerate() {
                let EventKind::FactLearned { actor, fact, overturned: Some(overturned), .. } = event.kind else { continue; };
                assert_eq!((fact, overturned), (resists, weak_to), "what was seen is the shell, and what it ended is the word about a weakness");
                let later = events[position..].iter().filter(|later| matches!(later.kind, EventKind::ActionStarted { actor: thrower, ability, .. } if thrower == actor && ability == shard)).count();
                assert_eq!(later, 0, "nobody goes on acting on what their own eyes have ended");
                assert!(outcome.learned.iter().any(|(learner, known)| *learner == actor && known.key == resists && known.provenance == Provenance::Observed), "what was seen leaves the fight with whoever saw it");
                corrected.push(actor);
            }
            let dossier = lab.dossier(&instance);
            let reading = Reading::new(Source { pack: &lab.pack, text: &lab.text, setup: &instance.setup, dossier: &dossier, log: &outcome.log, trace: None });
            let shapes: Vec<String> = reading.beats.iter().filter_map(|beat| beat.storylet).map(|storylet| lab.text.storylets[usize::from(storylet)].name.clone()).collect();
            (corrected, shapes, [actor(&instance.actors, "first").unwrap(), actor(&instance.actors, "second").unwrap()])
        };
        let (corrected, shapes, _) = told(&cells[0]);
        assert!(corrected.is_empty() && !shapes.iter().any(|shape| shape.starts_with("wrong-briefing")), "a party told the truth has nothing to unlearn: {shapes:?}");
        let (corrected, shapes, casters) = told(&cells[1]);
        assert_eq!(corrected, casters, "each caster saw it for themself, once");
        assert_eq!(shapes.iter().filter(|shape| shape.starts_with("wrong-briefing")).count(), 2, "{shapes:?}");
    }

    #[test]
    fn a_habit_is_read_sooner_each_time_it_is_shown_and_never_before_it_is_one() {
        let lab = lab();
        let scenario = lab.scenario("duel-conditioning").unwrap();
        let slant = ability(&lab, "slant").unwrap();
        let (instance, outcome) = lab.fight(scenario, 1, &scenario.cells()[0], Recorder::Log);
        let (habit, reader) = (actor(&instance.actors, "one-trick").unwrap(), actor(&instance.actors, "reader").unwrap());
        // The sharpest reading the watcher had of each slant, in the order they were thrown.
        let events = &outcome.log.events;
        let readings: Vec<u8> = events.iter().filter(|event| matches!(event.kind, EventKind::ActionStarted { actor, ability, .. } if actor == habit && ability == slant)).map(|started| {
            events.iter().filter(|event| event.cause == Some(started.id)).filter_map(|event| match event.kind { EventKind::ActionIntentObserved { observer, specificity, .. } if observer == reader => Some(specificity), _ => None }).max().unwrap_or(0)
        }).collect();
        assert!(readings.len() >= 5, "the fight ran to a fifth slant: {readings:?}");
        assert!(readings.windows(2).all(|pair| pair[0] <= pair[1]), "watching never makes a habit harder to read: {readings:?}");
        assert!(readings[0] < 2 && readings[4] >= 2, "the first could not be timed and the fifth could: {readings:?}");
    }
}
