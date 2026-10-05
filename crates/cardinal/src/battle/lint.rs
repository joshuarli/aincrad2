//! Static checks on a compiled battle pack. Everything here is something the engine
//! would otherwise discover mid-fight, or never: a rule nobody can use is silent.

use a2_battle::pack::*;
use miette::Result;

use crate::source::SourceNode;

fn node<'a>(nodes: &'a [SourceNode], category: &str, index: usize) -> &'a SourceNode {
    nodes.iter().filter(|source| source.category() == category).nth(index).expect("a compiled entry has a source node")
}

pub(crate) fn check(pack: &BattlePack, nodes: &[SourceNode]) -> Result<()> {
    for (index, ability) in pack.abilities.iter().enumerate() {
        let source = node(nodes, "ability", index);
        // The decision layer scores abilities by what they are for; one that says nothing can never be chosen on purpose.
        if ability.intents.is_empty() { return Err(source.error("ability declares no intent, so no doctrine can weigh it")); }
        if ability.reaction.is_none() && ability.startup == 0 && ability.active == 0 && ability.recovery == 0 && pack.rules.recovery_floor == 0 {
            return Err(source.error("an action that takes no time needs a recovery floor"));
        }
    }
    let wait = &pack.abilities[pack.core.wait.index()];
    if wait.target != TargetKind::Own || !wait.costs.is_empty() || !matches!(wait.requires, a2_battle::expr::Predicate::True) {
        return Err(node(nodes, "ability", pack.core.wait.index()).error("the core wait ability must be free, unconditional and self-targeted so a decision always has a legal answer"));
    }
    for (index, species) in pack.species.iter().enumerate() {
        let source = node(nodes, "species", index);
        let body = &pack.bodies[species.body.index()];
        for &equipment in &species.equipment {
            let def = &pack.equipment[equipment.index()];
            if !def.natural { return Err(source.error(format!("{} is not natural equipment", def.name))); }
            if !body.parts.iter().any(|part| part.slots.contains(&def.slot)) { return Err(source.error(format!("body plan {} has no part with the slot {} needs", body.name, def.name))); }
        }
    }
    Ok(())
}
