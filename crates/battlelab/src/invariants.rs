//! Invariant audits: step random fights decision by decision and check what must
//! always hold of the state and the log, whatever the content.

use a2_battle::pack::{BattlePack, EquipKind};
use a2_battle::record::{Condition, EventKind};
use a2_battle::state::State;
use a2_battle::{ActorId, Battle, Decider, Doctrine, LifeState, Recorder, Setup, Step};
use a2_base::native_parallel;

use crate::bounds;
use crate::check::SuiteResult;
use crate::fuzz;
use crate::lab::Lab;

/// What was true of a combatant the last time the state was inspected.
#[derive(Clone, Default)]
struct Seen {
    vitality: i32,
    blood: i32,
    integrity: Vec<i32>,
    stable: bool,
}

fn worst_condition(pack: &BattlePack, state: &State, actor: usize, part: usize) -> Condition {
    let fighter = &state.actors[actor];
    let body = &pack.bodies[fighter.body.index()];
    let mut worst = fighter.parts[part].condition;
    let mut at = body.parts[part].parent;
    while let Some(parent) = at {
        // A break passes down a limb; only loss passes down from the trunk.
        let above = fighter.parts[parent.index()].condition;
        let limb = pack.core.tag_limb.is_some_and(|limb| body.parts[parent.index()].tags.contains(&limb));
        if above == Condition::Gone || (above == Condition::Crippled && limb) { worst = worst.max(above); }
        at = body.parts[parent.index()].parent;
    }
    worst
}

fn usable_hands(pack: &BattlePack, state: &State, actor: usize) -> usize {
    let Some(grip) = pack.core.grip else { return usize::MAX; };
    let fighter = &state.actors[actor];
    let body = &pack.bodies[fighter.body.index()];
    (0..body.parts.len()).filter(|&part| body.parts[part].capacities.iter().any(|(capacity, amount)| *capacity == grip && *amount > 0) && worst_condition(pack, state, actor, part) < Condition::Crippled).count()
}

/// Checks the state at one decision point against the last one.
fn inspect(pack: &BattlePack, state: &State, seen: &mut Vec<Seen>, healed: &[ActorId]) -> Result<(), String> {
    seen.resize(state.actors.len(), Seen::default());
    for (index, fighter) in state.actors.iter().enumerate() {
        let who = fighter.id.0;
        for (gauge, value) in fighter.gauges.iter().enumerate() {
            if value.present && !(0..=value.max).contains(&value.cur) { return Err(format!("actor {who}: gauge {} is {} outside 0..={}", pack.gauges[gauge].name, value.cur, value.max)); }
        }
        if fighter.parts.iter().any(|part| part.damage < 0) { return Err(format!("actor {who}: negative part damage")); }
        for (slot, gear) in fighter.gear.iter().enumerate() {
            if gear.integrity < 0 { return Err(format!("actor {who}: negative equipment integrity")); }
            if let Some(&before) = seen[index].integrity.get(slot) && gear.integrity > before { return Err(format!("actor {who}: damage repaired a piece of equipment ({before} -> {})", gear.integrity)); }
            let def = &pack.equipment[gear.def.index()];
            // A hand that cannot close holds nothing, and neither does a hand that is gone.
            if !gear.lost && !def.natural && matches!(def.kind, EquipKind::Weapon(_)) && let Some(part) = gear.part && worst_condition(pack, state, index, part.index()) >= Condition::Crippled {
                return Err(format!("actor {who}: still holds {} in a part that cannot grip", def.name));
            }
        }
        let vitality = fighter.gauges[pack.core.vitality.index()].cur;
        let first = seen[index].integrity.is_empty() && seen[index].vitality == 0;
        if !first && vitality > seen[index].vitality && !healed.contains(&fighter.id) { return Err(format!("actor {who}: vitality rose from {} to {vitality} with nothing restoring it", seen[index].vitality)); }
        let blood = pack.core.blood.map_or(0, |blood| fighter.gauges[blood.index()].cur);
        if seen[index].stable && fighter.stable && blood < seen[index].blood { return Err(format!("actor {who}: blood kept falling after stabilization")); }
        seen[index] = Seen { vitality, blood, integrity: fighter.gear.iter().map(|gear| gear.integrity).collect(), stable: fighter.stable };
    }
    Ok(())
}

/// Runs one fight to its end under audit.
pub fn audit(pack: &BattlePack, setup: &Setup) -> Result<(), String> {
    let mut battle = Battle::new(pack, setup, Recorder::Log);
    let mut doctrine = Doctrine::new(pack);
    let mut seen = Vec::new();
    let mut cursor = 0;
    let outcome = loop {
        match battle.advance() {
            Step::Done(outcome) => break outcome,
            Step::Need(request) => {
                let log = &battle.log().events;
                let healed: Vec<ActorId> = log[cursor..].iter().filter_map(|event| match event.kind { EventKind::GaugeChanged { actor, gauge, from, to } if gauge == pack.core.vitality && to > from => Some(actor), _ => None }).collect();
                cursor = log.len();
                inspect(pack, battle.state(), &mut seen, &healed)?;
                let state = battle.state();
                let actor = state.actors.iter().position(|fighter| fighter.id == request.actor).ok_or("a choice was requested from nobody")?;
                if state.actors[actor].life != LifeState::Active { return Err(format!("actor {}: asked to act while {:?}", request.actor.0, state.actors[actor].life)); }
                let hands = usable_hands(pack, state, actor);
                for legal in &request.view.legal {
                    let def = &pack.abilities[legal.ability.index()];
                    let via = state.actors[actor].abilities.iter().find(|known| known.ability == legal.ability).and_then(|known| known.via);
                    let weapon_hands = via.and_then(|gear| match &pack.equipment[state.actors[actor].gear[usize::from(gear)].def.index()] { def if !def.natural => match &def.kind { EquipKind::Weapon(weapon) => Some(usize::from(weapon.hands)), EquipKind::Armor(_) => None }, _ => None }).unwrap_or(0);
                    if usize::from(def.hands).max(weapon_hands) > hands { return Err(format!("actor {}: offered {} needing more hands than the {hands} that work", request.actor.0, def.name)); }
                }
                let intent = doctrine.choose(&request.view);
                battle.submit(request.actor, intent).map_err(|reject| format!("actor {}: the doctrine's own choice was rejected: {reject:?}", request.actor.0))?;
            }
        }
    };
    // The log: time never regresses, causes precede effects, the dead stay down, and a
    // destroyed vital part is death on the spot.
    let mut dead: Vec<ActorId> = Vec::new();
    let mut last_tick = 0;
    let vital = pack.core.tag_vital;
    for (index, event) in outcome.log.events.iter().enumerate() {
        if event.tick < last_tick { return Err(format!("event {}: time ran backwards", event.id.0)); }
        last_tick = event.tick;
        if event.cause.is_some_and(|cause| cause >= event.id) { return Err(format!("event {}: its cause does not precede it", event.id.0)); }
        match event.kind {
            EventKind::Died { actor, .. } => dead.push(actor),
            EventKind::ActionStarted { actor, .. } | EventKind::Reacted { actor, .. } if dead.contains(&actor) => return Err(format!("actor {}: acted after dying", actor.0)),
            EventKind::PartConditionChanged { actor, part, to: Condition::Gone, .. } => {
                let body = setup.combatants.iter().find(|combatant| combatant.id == actor).map(|combatant| &pack.bodies[combatant.body.index()]);
                if let (Some(vital), Some(body)) = (vital, body) && body.parts[part.index()].tags.contains(&vital) {
                    let died = outcome.log.events[index..].iter().take_while(|later| later.tick == event.tick).any(|later| matches!(later.kind, EventKind::Died { actor: who, .. } if who == actor));
                    if !died { return Err(format!("actor {}: lost a vital part at tick {} and lived", actor.0, event.tick)); }
                }
            }
            EventKind::TriggerCapped { .. } => {}
            _ => {}
        }
    }
    for carry in &outcome.carryover {
        let setup = setup.combatants.iter().find(|combatant| combatant.id == carry.actor);
        for (item, used) in &carry.consumed {
            let carried = setup.and_then(|setup| setup.consumables.iter().find(|(held, _)| held == item)).map_or(0, |(_, count)| *count);
            if *used > carried { return Err(format!("actor {}: used {used} of an item it carried {carried} of", carry.actor.0)); }
        }
    }
    Ok(())
}

/// Anatomy and bookkeeping invariants over random fights.
pub fn random_fights(lab: &Lab, full: bool) -> SuiteResult {
    let count = if full { bounds::INVARIANT_FIGHTS.1 } else { bounds::INVARIANT_FIGHTS.0 };
    let range: Vec<_> = (0..count).collect();
    let failure = native_parallel::map(&range, |&seed| audit(&lab.pack, &fuzz::random_setup(&lab.pack, seed)).err().map(|error| format!("fuzz seed {seed}: {error}"))).into_iter().flatten().next();
    failure.map_or_else(|| Ok(format!("{count} random fights hold every invariant")), Err)
}

/// The same audit over the authored scenarios, where fights run long enough to maim.
pub fn scenario_fights(lab: &Lab, full: bool) -> SuiteResult {
    let seeds: u64 = if full { 400 } else { 60 };
    let mut fights = 0;
    for scenario in &lab.scenarios.scenarios {
        for cell in scenario.cells() {
            let range: Vec<_> = (scenario.seeds.0..scenario.seeds.0 + seeds).collect();
            let failure = native_parallel::map(&range, |&seed| audit(&lab.pack, &scenario.instantiate(&lab.pack, seed, &cell).setup).err().map(|error| format!("{} [{}] seed {seed}: {error}", scenario.name, scenario.cell_label(&cell)))).into_iter().flatten().next();
            if let Some(failure) = failure { return Err(failure); }
            fights += seeds;
        }
    }
    Ok(format!("{fights} scenario fights hold every invariant"))
}
