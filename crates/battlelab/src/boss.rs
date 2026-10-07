//! Suites about the lord of a floor: how often the company he is measured against
//! clears him, what going in on the old story costs, and what breaking a part of him
//! takes away from him for the rest of the fight.

use a2_battle::{ActorId, Condition, EventKind, Recorder};

use crate::bounds;
use crate::check::SuiteResult;
use crate::lab::Lab;
use crate::relations::sweep_of;

fn percent(permille: i64) -> String { format!("{}.{}%", permille / 10, permille % 10) }

/// The first authored company size is the reference; later sizes diagnose going short.
pub(crate) fn reference_company(scenario: &a2_battle::scenario::Scenario) -> Result<i32, String> {
    let vary = scenario.vary.as_ref().ok_or("the boss reference must vary company size")?;
    if vary.name != "company" { return Err("the boss reference must vary company size".into()); }
    vary.values.first().copied().ok_or_else(|| "the boss reference has no company size".into())
}

/// The reference company told the truth clears him about as often as not, the same
/// company told the old story does much worse, and a lone adventurer does not clear him.
pub fn clears(lab: &Lab, _: bool) -> SuiteResult {
    let reference = reference_company(lab.scenario("boss-floor1").map_err(|error| error.to_string())?)?;
    let sweep = sweep_of(lab, "boss-floor1")?;
    let wins = |cell: &str| sweep.cell(cell).win_rate("raid");
    let (known, stale, lone) = (wins(&format!("company={reference} raid=known")), wins(&format!("company={reference} raid=stale")), wins("company=1 raid=known"));
    let unbriefed = wins(&format!("company={reference} raid=unbriefed"));
    if !(bounds::BOSS_CLEAR.0..=bounds::BOSS_CLEAR.1).contains(&known) { return Err(format!("the reference company clears the lord in {} of fights (old story {}, no briefing {}, lone adventurer {}); wanted {}..{}", percent(known), percent(stale), percent(unbriefed), percent(lone), percent(bounds::BOSS_CLEAR.0), percent(bounds::BOSS_CLEAR.1))); }
    if known - stale < bounds::BOSS_STALE_COST { return Err(format!("told the old story the company clears in {}, against {} told the truth; at least {} apart wanted", percent(stale), percent(known), percent(bounds::BOSS_STALE_COST))); }
    if lone >= bounds::BOSS_SHORT_HANDED { return Err(format!("a lone adventurer clears the lord in {} of fights; under {} wanted", percent(lone), percent(bounds::BOSS_SHORT_HANDED))); }
    let timeouts: u64 = sweep.runs.iter().map(|run| run.timeouts).sum();
    Ok(format!("reference company {reference}: told the truth {}, told the old story {}, told nothing {}, lone adventurer {}, {timeouts} timeouts", percent(known), percent(stale), percent(unbriefed), percent(lone)))
}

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
