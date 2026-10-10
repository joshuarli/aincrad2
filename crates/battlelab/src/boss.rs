//! Checks that breaking the lord's tail disables its attacks and persists in carryover.

use a2_battle::{ActorId, Condition, EventKind, Recorder};

use crate::bounds;
use crate::check::SuiteResult;
use crate::lab::Lab;

/// Once his tail is broken nothing more comes from it, in any fight where it breaks.
pub fn tail(lab: &Lab, _: bool) -> SuiteResult {
    let scenario = lab.scenario("boss-floor1-tail").map_err(|error| error.to_string())?;
    let sweep = lab.pack.abilities.iter().position(|def| def.name == "tail-sweep").map(|index| a2_battle::AbilityId(index as u16)).ok_or("the pack has no tail-sweep")?;
    let cell = scenario.cells().remove(0);
    let (mut broken, mut before, mut fights) = (0u64, 0u64, 0u64);
    for seed in scenario.seeds.0..=scenario.seeds.1 {
        let (instance, outcome) = lab.fight(scenario, seed, &cell, Recorder::Log);
        let lord: ActorId = instance.actors.iter().find(|(name, _)| name == "illfang").map(|(_, id)| *id).ok_or("the scenario has no illfang")?;
        let body = &lab.pack.bodies[instance.setup.combatants.iter().find(|combatant| combatant.id == lord).ok_or("the lord is not set up")?.body.index()];
        let is_tail = |part: a2_battle::PartId| body.parts[part.index()].name == "tail";
        fights += 1;
        let events = &outcome.log.events;
        let swept = |kind: &EventKind| matches!(kind, EventKind::ActionStarted { actor, ability, .. } if *actor == lord && *ability == sweep);
        let Some(broke) = events.iter().position(|event| matches!(event.kind, EventKind::PartConditionChanged { actor, part, to, .. } if actor == lord && is_tail(part) && to >= Condition::Crippled)) else { continue; };
        broken += 1;
        before += events[..broke].iter().filter(|event| swept(&event.kind)).count() as u64;
        if let Some(after) = events[broke..].iter().find(|event| swept(&event.kind)) { return Err(format!("seed {seed}: the lord began a tail sweep at tick {} with his tail already broken", after.tick)); }
        let carried = outcome.carryover.iter().find(|carry| carry.actor == lord).ok_or("the lord has no carryover")?;
        if !carried.broken.iter().any(|part| is_tail(*part)) { return Err(format!("seed {seed}: the tail broke and is not among the parts the fight says it broke")); }
    }
    if broken * 1000 < fights * bounds::TAIL_BROKEN { return Err(format!("a company told to take the tail broke it in {broken} of {fights} fights")); }
    if before < broken { return Err(format!("the tail swept only {before} times before breaking across {broken} fights: nothing was taken from the lord")); }
    Ok(format!("the tail broke in {broken} of {fights} fights, after {before} sweeps and before none"))
}
