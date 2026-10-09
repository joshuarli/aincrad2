//! Static checks on a compiled battle pack. Everything here is something the engine
//! would otherwise discover mid-fight, or never: a rule nobody can use is silent.

use a2_battle::ids::*;
use a2_battle::pack::*;
use crate::error::Result;

use crate::source::SourceNode;

fn node<'a>(nodes: &'a [SourceNode], category: &str, index: usize) -> &'a SourceNode {
    nodes.iter().filter(|source| source.category() == category).nth(index).expect("a compiled entry has a source node")
}

/// Calls `visit` on every effect in a list, including those nested in conditions,
/// repetitions and on-hit blocks.
fn walk<'a>(effects: &'a [Effect], visit: &mut dyn FnMut(&'a Effect)) {
    for effect in effects {
        visit(effect);
        match effect {
            Effect::Damage(spec) => {walk(&spec.on_hit,visit);walk(&spec.on_contact,visit);walk(&spec.on_guard,visit);},
            Effect::If { then, otherwise, .. } => { walk(then, visit); walk(otherwise, visit); }
            Effect::Repeat { effects, .. } => walk(effects, visit),
            _ => {}
        }
    }
}

/// Every effect list a status carries.
fn status_effects(status: &StatusDef) -> impl Iterator<Item = &[Effect]> {
    std::iter::once(status.periodic.as_slice()).chain(status.triggers.iter().map(|(_, effects)| effects.as_slice()))
}

/// Effect lists a status runs with nobody else's help: on being applied, on ending, and on its own clock.
fn spontaneous(status: &StatusDef) -> impl Iterator<Item = &[Effect]> {
    std::iter::once(status.periodic.as_slice()).chain(status.triggers.iter().filter(|(kind, _)| matches!(kind, TriggerKind::Applied | TriggerKind::Expired)).map(|(_, effects)| effects.as_slice()))
}

pub(crate) fn check(pack: &BattlePack, nodes: &[SourceNode]) -> Result<()> {
    for (index,wound) in pack.wounds.iter().enumerate() {if wound.treat_tags.len()>64||wound.treat_tags.iter().enumerate().any(|(i,tag)|wound.treat_tags[..i].contains(tag)) {return Err(node(nodes,"wound",index).error("wound treatment dimensions must be unique and bounded to 64"));}}
    let ability_node = |index: usize| node(nodes, "ability", index);
    let status_node = |index: usize| node(nodes, "status", index);

    for (index,doctrine) in pack.doctrines.iter().enumerate() {for rule in &doctrine.rules {
        if let (AbilityRef::Id(id),Some(aim))=(rule.ability,rule.aim) {
            if let Some(required)=pack.abilities[id.index()].restricted {
                if !pack.bodies.iter().any(|body|body.parts.iter().any(|part|part.tags.contains(&required)&&part.tags.contains(&aim))) {return Err(node(nodes,"doctrine",index).error("doctrine aim contradicts restricted anatomy"));}
            }
        }
    }}
    // ── abilities: purpose, time, reach of telegraphs, affordability ──────────────
    let granted = |ability: usize| {
        let id = AbilityId(ability as u16);
        id == pack.core.wait || Some(id) == pack.core.flee || Some(id) == pack.core.surrender
            || pack.species.iter().any(|species| species.abilities.contains(&id))
            || pack.families.iter().any(|family| family.abilities.contains(&id))
            || pack.equipment.iter().any(|equipment| equipment.abilities.contains(&id))
            || pack.items.iter().any(|item| item.ability == id)
            || pack.spec_nodes.iter().any(|spec| spec.abilities.contains(&id))
    };
    let mut triggered = vec![false; pack.abilities.len()];
    let mut mark = |effects: &[Effect]| walk(effects, &mut |effect| if let Effect::Trigger { ability } = effect { triggered[ability.index()] = true; });
    for ability in &pack.abilities { mark(&ability.effects); }
    for status in &pack.statuses { for effects in status_effects(status) { mark(effects); } }
    for reaction in &pack.reactions { mark(&reaction.effects); }
    for (index, ability) in pack.abilities.iter().enumerate() {
        let source = ability_node(index);
        if ability.costs.len()>a2_battle::state::MAX_COSTS {return Err(source.error("an action supports at most three gauge costs"));}
        if ability.target==TargetKind::Zone {return Err(source.error("zone-target actions are unsupported; use a ground-state effect on an actor"));}
        // The decision layer scores abilities by what they are for; one that says nothing can never be chosen on purpose.
        if ability.intents.is_empty() { return Err(source.error("ability declares no intent, so no doctrine can weigh it")); }
        if !granted(index) && !triggered[index] { return Err(source.error("nothing grants this ability: no species, weapon family, equipment, item or spec node has it, and no effect triggers it")); }
        for telegraph in &ability.telegraph {
            if telegraph.specificity == 0 || usize::from(telegraph.specificity) > pack.rules.read_thresholds.len() {
                return Err(source.error(format!("telegraph specificity {} can never be read: the rules define {} levels", telegraph.specificity, pack.rules.read_thresholds.len())));
            }
            // A cue shown as the blow lands gives nobody anything to act on.
            if telegraph.at >= ability.startup { return Err(source.error(format!("telegraph at tick {} comes no earlier than the action's resolution at {}: no observer could respond to it", telegraph.at, ability.startup))); }
        }
        for &(gauge, amount) in &ability.costs {
            let def = &pack.gauges[gauge.index()];
            if def.max_stat.is_none() && amount > def.max_base { return Err(source.error(format!("costs {amount} {} but that gauge never holds more than {}: nobody can ever afford it", def.name, def.max_base))); }
            if gauge != pack.core.vitality && !pack.species.iter().any(|species| species.gauges.contains(&gauge)) { return Err(source.error(format!("costs {} but no species has that gauge", def.name))); }
        }
        // Largest damage the ability could ask the pipeline for must stay far inside an i32.
        let mut worst: i64 = 0;
        walk(&ability.effects, &mut |effect| if let Effect::Damage(spec) = effect {
            let base = match spec.power { Power::Fixed(power) => i64::from(power), Power::Weapon => pack.equipment.iter().filter_map(|equipment| match &equipment.kind { EquipKind::Weapon(weapon) => Some(i64::from(weapon.power)), EquipKind::Armor(_) => None }).max().unwrap_or(0) };
            let stat = pack.core.power.map_or(1000, |stat| i64::from(pack.stats[stat.index()].max.min(1_000_000)));
            worst = worst.max(base.abs() * i64::from(spec.scale.abs()) / 1000 * stat / 1000);
        });
        if worst > i64::from(i32::MAX / 16) { return Err(source.error(format!("could deliver {worst} damage, which leaves no room before overflow"))); }
    }
    let wait = &pack.abilities[pack.core.wait.index()];
    if wait.target != TargetKind::Own || !wait.costs.is_empty() || !matches!(wait.requires, a2_battle::expr::Predicate::True) {
        return Err(ability_node(pack.core.wait.index()).error("the core wait ability must be free, unconditional and self-targeted so a decision always has a legal answer"));
    }

    // ── statuses: a way on and a way off ──────────────────────────────────────────
    let mut applied = vec![false; pack.statuses.len()];
    // Whether every place that applies the status gives it a duration of its own.
    let mut timed = vec![true; pack.statuses.len()];
    let mut removable_tags: Vec<TagId> = Vec::new();
    let mut treated: Vec<TagId> = Vec::new();
    {
        let mut note = |effects: &[Effect]| walk(effects, &mut |effect| match effect {
            Effect::ApplyStatus { status, ticks, .. } | Effect::Protect { status, ticks } => { applied[status.index()] = true; if *ticks == 0 { timed[status.index()] = false; } }
            Effect::RemoveStatus { tag, .. } => removable_tags.push(*tag),
            Effect::Treat { class, .. } => treated.push(*class),
            _ => {}
        });
        for ability in &pack.abilities { note(&ability.effects); }
        for status in &pack.statuses { for effects in status_effects(status) { note(effects); } }
        for reaction in &pack.reactions { note(&reaction.effects); }
    }
    let held_by_threshold = |status: usize| pack.gauges.iter().any(|gauge| gauge.thresholds.iter().any(|threshold| threshold.status.index() == status));
    let held_by_ground = |status: usize| pack.zone_tags.iter().any(|zone| zone.status.is_some_and(|held| held.index() == status));
    // Statuses the engine itself applies and lifts as state changes.
    let engine_held = |status: usize| [pack.core.downed, pack.core.disarmed, pack.core.stabilized, pack.core.heartened, pack.core.exultant, pack.core.cornered].iter().any(|core| core.is_some_and(|core| core.index() == status));
    let engine_applied = |status: usize| engine_held(status) || [pack.core.staggered, pack.core.shaken, pack.core.broken, pack.core.surprised].iter().any(|core| core.is_some_and(|core| core.index() == status));
    for (index, status) in pack.statuses.iter().enumerate() {
        let source = status_node(index);
        // A boss's phase puts its status on through the fight's script.
        let scripted = pack.bridge.as_ref().is_some_and(|bridge| bridge.bosses.iter().any(|boss| boss.phases.iter().any(|phase| phase.status.is_some_and(|held| held.index() == index))));
        // A person's condition is put on by whoever sets the fight up, and may be theirs for the whole of it.
        let carried_in = status.mirrors.is_some();
        if !applied[index] && !held_by_threshold(index) && !held_by_ground(index) && !engine_applied(index) && !scripted && !carried_in { return Err(source.error("nothing ever applies this status: no effect, gauge threshold, ground state or core binding")); }
        let ends = status.duration > 0 || carried_in || (applied[index] && timed[index]) || held_by_threshold(index) || held_by_ground(index) || engine_held(index)
            || status.tags.iter().any(|tag| removable_tags.contains(tag)) || status.treat_tags.iter().any(|tag| treated.contains(tag));
        if !ends { return Err(source.error("this status can never be removed: it has no duration, nothing that holds it lets go, and no effect removes or treats it")); }
        if status.control && status.immunity == 0 { return Err(source.error("a control status needs an immunity window after it, or it can be chained without end")); }
    }

    // ── trigger graph: nothing may set itself off without outside help ────────────
    // Nodes are abilities followed by statuses. An ability reaches what its effects trigger or
    // apply; a status reaches what it does on its own (applied, expired, periodic).
    let abilities = pack.abilities.len();
    let total = abilities + pack.statuses.len();
    let mut edges: Vec<Vec<usize>> = vec![Vec::new(); total];
    {
        let mut link = |from: usize, effects: &[Effect]| walk(effects, &mut |effect| match effect {
            Effect::Trigger { ability } => edges[from].push(ability.index()),
            Effect::ApplyStatus { status, .. } | Effect::Protect { status, .. } => edges[from].push(abilities + status.index()),
            _ => {}
        });
        for (index, ability) in pack.abilities.iter().enumerate() { link(index, &ability.effects); }
        for (index, status) in pack.statuses.iter().enumerate() { for effects in spontaneous(status) { link(abilities + index, effects); } }
    }
    let mut state = vec![0u8; total];
    fn visit(at: usize, edges: &[Vec<usize>], state: &mut [u8]) -> Option<usize> {
        match state[at] { 2 => return None, 1 => return Some(at), _ => {} }
        state[at] = 1;
        for &next in &edges[at] { if let Some(found) = visit(next, edges, state) { return Some(found); } }
        state[at] = 2;
        None
    }
    for start in 0..total {
        if let Some(on_cycle) = visit(start, &edges, &mut state) {
            let source = if on_cycle < abilities { ability_node(on_cycle) } else { status_node(on_cycle - abilities) };
            return Err(source.error("trigger cycle: this sets itself off again through what it triggers or applies, with nothing outside needed to keep it going"));
        }
    }

    // ── spec nodes: each must change behavior, and none may be strictly worse than another ──
    for (index, spec) in pack.spec_nodes.iter().enumerate() {
        let source = node(nodes, "spec", index);
        if spec.abilities.is_empty() && spec.tunes.is_empty() { return Err(source.error("a spec node must grant an ability or tune a technique: a node of bare numbers changes no decision")); }
        // A tune on a tag no technique carries could never do anything.
        if let Some(tune) = spec.tunes.iter().find(|tune| !pack.abilities.iter().any(|ability| ability.tags.contains(&tune.tag))) { return Err(source.error(format!("tunes the tag {}, which no technique carries", pack.tags[tune.tag.index()]))); }
        for (other_index, other) in pack.spec_nodes.iter().enumerate() {
            if other_index == index || other.requires_family != spec.requires_family { continue; }
            let covers = spec.abilities.iter().all(|ability| other.abilities.contains(ability)) && spec.tunes.iter().all(|tune| other.tunes.contains(tune))
                && spec.modifiers.iter().all(|modifier| other.modifiers.iter().any(|better| better.stat == modifier.stat && better.kind == modifier.kind && better.amount >= modifier.amount));
            let strictly = other.abilities.len() > spec.abilities.len() || other.tunes.len() > spec.tunes.len() || other.modifiers.len() > spec.modifiers.len() || other.modifiers.iter().any(|better| spec.modifiers.iter().any(|modifier| better.stat == modifier.stat && better.kind == modifier.kind && better.amount > modifier.amount));
            if covers && strictly { return Err(source.error(format!("dominated on every axis by spec node {}: nobody would ever pick this one", other.name))); }
        }
    }

    for (index, species) in pack.species.iter().enumerate() {
        let source = node(nodes, "species", index);
        let body = &pack.bodies[species.body.index()];
        for &equipment in &species.equipment {
            let def = &pack.equipment[equipment.index()];
            if !def.natural { return Err(source.error(format!("{} is not natural equipment", def.name))); }
            if !body.parts.iter().any(|part| part.slots.contains(&def.slot)) { return Err(source.error(format!("body plan {} has no part with the slot {} needs", body.name, def.name))); }
        }
        if species.sources.len()>256||species.sources.iter().enumerate().any(|(index,name)|species.sources[..index].contains(name)) {return Err(source.error("source instance names must be unique and bounded to 256"));}
        for (part,def) in body.parts.iter().enumerate() {
            if let Some(clock)=def.source {
                if usize::from(clock)>=species.sources.len().max(1)||body.parts[..part].iter().any(|other|other.source==Some(clock)) {return Err(source.error("body source mount is duplicate or absent in this species"));}
            }
        }
        for &equipment in &species.loadout {
            if !body.parts.iter().any(|part|part.slots.contains(&pack.equipment[equipment.index()].slot)) {return Err(source.error("carried equipment has no authored mount"));}
        }
        // A doctrine rule that asks for "a technique tagged so" takes the first one its
        // fighter holds: weapon in hand before the body's own before what anyone can do,
        // ascending id within each. A rule that aims wants one that can be aimed, so an
        // unaimable technique ahead of an aimable one under the same tag means the one
        // the rule was written for is never chosen by it.
        let mut order: Vec<(u8, AbilityId)> = Vec::new();
        for (list, natural) in [(&species.loadout, false), (&species.equipment, true)] {
            for &equipment in list {
                let def = &pack.equipment[equipment.index()];
                if def.natural != natural { continue; }
                order.extend(def.abilities.iter().map(|&ability| (u8::from(natural), ability)));
                if let EquipKind::Weapon(weapon) = &def.kind { order.extend(pack.families[weapon.family.index()].abilities.iter().map(|&ability| (u8::from(natural), ability))); }
            }
        }
        order.extend(species.abilities.iter().map(|&ability| (2, ability)));
        order.retain(|(_, ability)| { let def = &pack.abilities[ability.index()]; def.reaction.is_none() && def.proficiency == 0 });
        order.sort();
        for rule in &pack.doctrines[species.doctrine.index()].rules {
            let (AbilityRef::Tag(tag), Some(_)) = (rule.ability, rule.aim) else { continue };
            let mut tagged = order.iter().map(|(_, ability)| &pack.abilities[ability.index()]).filter(|ability| ability.tags.contains(&tag));
            let Some(first) = tagged.next() else { continue };
            if first.aimable { continue; }
            if let Some(shadowed) = tagged.find(|ability| ability.aimable) {
                return Err(source.error(format!("doctrine {} aims its {} technique, but {} comes first in this species' hands and cannot be aimed, so {}, which can, is never chosen by that rule", pack.doctrines[species.doctrine.index()].name, pack.tags[tag.index()], first.name, shadowed.name)));
            }
        }
        // A boss is harder to bring to a state, never beyond it: what holds a state on
        // everyone else must be able to hold it on a boss, and nothing of the boss's own
        // may simply take such a state off again.
        if !pack.tags.iter().position(|tag| tag == "boss").is_some_and(|boss| species.tags.contains(&TagId(boss as u16))) { continue; }
        for gauge in [pack.core.poise, pack.core.shock].into_iter().flatten() {
            if species.gauges.contains(&gauge) { continue; }
            return Err(source.error(format!("a boss cannot be immune by lacking the {0} gauge: nothing could ever stagger or drop it. Give it the gauge, and a `scale` if it should take more", pack.gauges[gauge.index()].name)));
        }
        let own = species.abilities.iter().chain(species.equipment.iter().chain(&species.loadout).flat_map(|equipment| &pack.equipment[equipment.index()].abilities));
        for &ability in own {
            let def = &pack.abilities[ability.index()];
            let mut shed = None;
            walk(&def.effects, &mut |effect| if let Effect::RemoveStatus { tag, who: Who::Actor } = effect && let Some(status) = pack.statuses.iter().find(|status| status.control && status.tags.contains(tag)) { shed = Some(status.name.as_str()); });
            if let Some(status) = shed { return Err(source.error(format!("a boss cannot shake off control at will: {} takes {status} off whoever uses it. Use resistance or a `scale` instead", def.name))); }
        }
    }
    Ok(())
}

/// Expected damage per tick of every damaging ability at its nominal power, and which
/// stand far above the rest. A report, not a rule: an outlier is a question, not an error.
pub fn budget_report(pack: &BattlePack) -> Vec<String> {
    let mut rows: Vec<(String, i64)> = Vec::new();
    for ability in &pack.abilities {
        let mut power: i64 = 0;
        walk(&ability.effects, &mut |effect| if let Effect::Damage(spec) = effect {
            let base = match spec.power { Power::Fixed(power) => i64::from(power), Power::Weapon => 14 };
            power += base * i64::from(spec.scale) / 1000;
        });
        let ticks = i64::from(ability.startup + ability.active + ability.recovery).max(1);
        if power > 0 && ability.reaction.is_none() { rows.push((ability.name.clone(), power * 1000 / ticks)); }
    }
    let mut sorted: Vec<i64> = rows.iter().map(|(_, rate)| *rate).collect();
    sorted.sort_unstable();
    let median = sorted.get(sorted.len() / 2).copied().unwrap_or(0).max(1);
    rows.sort_by_key(|(name, rate)| (std::cmp::Reverse(*rate), name.clone()));
    rows.into_iter().map(|(name, rate)| format!("{name}: {}.{:03} damage per tick{}", rate / 1000, rate % 1000, if rate > median * 2 { "  <-- more than twice the median" } else { "" })).collect()
}
