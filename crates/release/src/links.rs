//! Pure linkage checks over structurally valid world and battle packs.
use a2_battle::{BattlePack, ids::AbilityId, pack::EquipKind};
use crate::{PayloadRole, ReleaseError};

pub fn validate_world_battle(world: &a2_content::Content, pack: &BattlePack) -> Result<(), ReleaseError> {
    world.validate_integrity().map_err(|message| ReleaseError::InvalidRuntimeContent { role: Some(PayloadRole::World), message })?;
    pack.validate_runtime().map_err(|message| ReleaseError::InvalidRuntimeContent { role: Some(PayloadRole::Battle), message })?;
    check_world_battle_links(world, pack)
}
// Compiler output already has valid table indices. Keep linkage diagnostics
// separate so duplicate mirrors are reported by their semantic names; decoded
// packs must use the guarded validator before any indexed linkage check.
pub fn check_world_battle_links(world: &a2_content::Content, pack: &BattlePack) -> Result<(), ReleaseError> {
    check_bridge(world, pack).map_err(|message| ReleaseError::PackLinkMismatch { message })
}
fn check_stamps(world: &a2_content::Content, battle: &BattlePack) -> Result<(), String> {
    let path = a2_base::calibration::SOURCE_PATH;
    let world_stamp = world.meta.sources.iter().find(|source| source.path == path).map(|source| source.blake3);
    let battle_stamp = battle.sources.iter().find(|(source, _)| source == path).map(|(_, digest)| *digest);
    if world_stamp != battle_stamp {
        let identity = |value: Option<[u8; 32]>| value.map(|value| crate::Digest::from(value).hex()).unwrap_or_else(|| "absent".into());
        return Err(format!("world and battle packs were compiled with different calibration or boss classifications: battle stamp {}, expected world stamp {}", identity(battle_stamp), identity(world_stamp)));
    }
    Ok(())
}

/// Every world monster, weapon, armor and battle-usable consumable must have exactly one
/// counterpart in the battle pack, declared by `mirrors-monster` / `mirrors-item`. A
/// person's condition needs one only when it says it matters in a fight and moves
/// nothing a fight reads: then a status declares it with `mirrors-condition`.
fn check_bridge(world: &a2_content::Content, pack: &BattlePack) -> Result<(), String> {
    check_stamps(world,pack)?;
    if pack.bridge.is_none() { return Err("the battle pack has no `bridge` block: it cannot stand beside a world pack".into()); }
    let mut problems = Vec::new();
    if world.countryside.tastes.iter().any(|taste|taste.hated_response==a2_content::CreatureResponse::Enraged)&&!pack.statuses.iter().any(|status|status.name=="berserk") {problems.push("enraging a creature requires the authored berserk status".into());}
    if !pack.work.is_empty() {
        for fish in world.fish.iter().filter(|fish|fish.named&&named_fish_can_be_caught(world,fish.item)) {
            let name=&world.items[fish.item.index()].name;
            if pack.work.iter().filter(|profile|profile.kind==a2_battle::work::Kind::Line&&profile.fish.as_ref()==Some(name)).count()!=1 {problems.push(format!("named fish {name} requires exactly one line bout"));}
        }
        if pack.work.iter().filter(|profile|profile.kind==a2_battle::work::Kind::Cooking&&profile.default).count()!=1 {problems.push("cooking requires exactly one default work profile".into());}
        // A game is taken in one bout of stalking. The bouts name the game of every floor, so a pack
        // built from fewer floors has bouts that name game it does not hold; only the game it holds
        // must be taken.
        for game in &world.game {
            if pack.work.iter().filter(|profile|profile.kind==a2_battle::work::Kind::Stalk&&profile.game.contains(&game.name)).count()!=1 {problems.push(format!("game {} requires exactly one stalking bout",game.name));}
        }
    }
    // A trap's wound is an ordinary one: a part of a person's body and a wound, by the names the battle rules give them.
    if let Some(bridge) = &pack.bridge {
        let person = &pack.bodies[pack.species[bridge.player_species.index()].body.index()];
        for kind in &world.trap_kinds {
            let Some((part, wound)) = &kind.wound else { continue; };
            if !person.parts.iter().any(|def| def.name == *part) { problems.push(format!("trap-kind \"{}\" wounds the {part}, which is no part of a person", kind.kind.name())); }
            if !pack.wounds.iter().any(|def| def.name == *wound) { problems.push(format!("trap-kind \"{}\" leaves a {wound}, which is no wound of the battle rules", kind.kind.name())); }
        }
    }
    let mut tally = |what: &str, name: &str, count: usize| match count { 1 => {} 0 => problems.push(format!("{what} \"{name}\" has no battle counterpart")), many => problems.push(format!("{what} \"{name}\" has {many} battle counterparts")) };
    for monster in world.monsters.iter().filter(|monster| !world.is_retired(monster.id)) {
        tally("monster", &monster.name, pack.species.iter().filter(|species| species.mirrors.as_deref() == Some(monster.name.as_str())).count());
    }
    for item in world.items.iter().filter(|item| !world.is_retired(item.id)) {
        match item.kind {
            a2_content::ItemKind::Weapon | a2_content::ItemKind::Armor => tally(if item.kind == a2_content::ItemKind::Weapon { "weapon" } else { "armor" }, &item.name, pack.equipment.iter().filter(|equipment| equipment.mirrors.as_deref() == Some(item.name.as_str())).count()),
            a2_content::ItemKind::Consumable if world.remedy_kind(item.id).is_some_and(|kind| kind.fought_with()) => tally("consumable", &item.name, pack.items.iter().filter(|consumable| consumable.mirrors.as_deref() == Some(item.name.as_str())).count()),
            a2_content::ItemKind::Prosthetic => tally("prosthetic", &item.name, pack.prosthetics.iter().filter(|prosthetic| prosthetic.mirrors.as_deref() == Some(item.name.as_str())).count()),
            _ => {}
        }
    }
    // Things of one kind on the shelf are one thing in a fight, however good each is: a
    // belt holds one of a kind, so two that did different things there could never both be used.
    for &kind in a2_content::RemedyKind::ALL {
        let mut done: Vec<(&str, AbilityId)> = Vec::new();
        for remedy in world.remedies.iter().filter(|remedy| remedy.kind == kind && !world.is_retired(remedy.item)) {
            let name = world.items[remedy.item.index()].name.as_str();
            let mirrored = pack.items.iter().find(|consumable| consumable.mirrors.as_deref() == Some(name));
            if !kind.fought_with() { if mirrored.is_some() { problems.push(format!("remedy \"{name}\" is a {} and is not used in a fight, yet a battle item mirrors it", kind.name())); } continue; }
            if let Some(consumable) = mirrored { if let Some(ability) = consumable.ability { done.push((name, ability)); } }
        }
        if let Some((name, _)) = done.iter().find(|(_, ability)| *ability != done[0].1) { problems.push(format!("remedies \"{}\" and \"{name}\" are both a {} and do different things in a fight", done[0].0, kind.name())); }
    }
    // Armor uses the same body slot in the world and the fight; shields use the off hand.
    for item in world.items.iter().filter(|item| item.kind==a2_content::ItemKind::Armor&&!world.is_retired(item.id)) {
        let Some(slot)=item.armor_slot else {problems.push(format!("armor \"{}\" has no world armor slot",item.name));continue;};
        let battle_slot=if slot==a2_base::ArmorSlot::Shield {"off-hand"}else{slot.name()};
        for equipment in pack.equipment.iter().filter(|equipment|equipment.mirrors.as_deref()==Some(item.name.as_str())) {
            if !matches!(equipment.kind,EquipKind::Armor(_))||pack.slots[equipment.slot.index()]!=battle_slot {problems.push(format!("armor \"{}\" occupies {} in the world and {} in a fight",item.name,slot.name(),pack.slots[equipment.slot.index()]));}
        }
    }
    // A weapon is one type of weapon in the world and one family of weapon in a fight, and they are the same one.
    for item in world.items.iter().filter(|item| !world.is_retired(item.id)) {
        let Some(kind) = item.weapon_type else { continue; };
        let kind = &world.weapon_types[kind.index()].name;
        for equipment in pack.equipment.iter().filter(|equipment| equipment.mirrors.as_deref() == Some(item.name.as_str())) {
            let family = match &equipment.kind { EquipKind::Weapon(weapon) => Some(pack.families[weapon.family.index()].name.as_str()), EquipKind::Armor(_) => None };
            if family != Some(kind.as_str()) { problems.push(format!("weapon \"{}\" is a {kind} in the world and {} in a fight", item.name, family.map_or_else(|| "no weapon".to_owned(), |family| format!("of the {family} family"))) ); }
        }
    }
    for (what, name) in pack.species.iter().filter_map(|species| species.mirrors.as_deref().map(|name| ("species", name)))
        .chain(pack.equipment.iter().filter_map(|equipment| equipment.mirrors.as_deref().map(|name| ("equipment", name)))).chain(pack.items.iter().filter_map(|item| item.mirrors.as_deref().map(|name| ("item", name))))
        .chain(pack.prosthetics.iter().filter_map(|prosthetic| prosthetic.mirrors.as_deref().map(|name| ("prosthetic", name)))) {
        let known = world.monsters.iter().any(|monster| monster.name == name) || world.items.iter().any(|item| item.name == name);
        if !known { problems.push(format!("battle {what} mirrors \"{name}\", which the world pack does not define")); }
    }
    for status in &pack.statuses {
        if let Some(name) = status.mirrors.as_deref() && !world.conditions.iter().any(|condition| condition.name == name) { problems.push(format!("battle status `{}` mirrors condition \"{name}\", which the world pack does not define", status.name)); }
    }
    for condition in world.conditions.iter().filter(|condition| !world.is_retired(condition.id)) {
        let mirrored = pack.statuses.iter().filter(|status| status.mirrors.as_deref() == Some(condition.name.as_str())).count();
        if mirrored > 1 { problems.push(format!("condition \"{}\" has {mirrored} battle counterparts", condition.name)); }
        // What a fight reads of a person's state: their attributes, and the nerve they retreat on.
        let felt = condition.modifiers.iter().any(|modifier| matches!(modifier.stat, a2_content::stats::Stat::Fight(_) | a2_content::stats::Stat::ShakenAt));
        // A fight attribute a condition moves is the battle pack's attribute of that name.
        for modifier in &condition.modifiers {
            if let a2_content::stats::Stat::Fight(attribute) = modifier.stat && !pack.attributes.iter().any(|name| name == attribute.name()) { problems.push(format!("condition \"{}\" moves {}, which is no attribute of the battle pack", condition.name, attribute.name())); }
        }
        if condition.in_a_fight.is_some() && !felt && mirrored == 0 { problems.push(format!("condition \"{}\" says what it does in a fight and does nothing there: give it a modifier on a fight attribute or on shaken-at, or a battle status with mirrors-condition", condition.name)); }
    }
    // Who a person is in a fight is said in the world pack in the battle pack's names: a
    // knack's build node, the creature tags a fear is of, the doctrine a style fights by.
    for def in world.traits.iter().filter(|def| !world.is_retired(def.id)) {
        match &def.about {
            a2_content::TraitAbout::Knack(node) => match pack.spec_nodes.iter().find(|spec| spec.name == *node) {
                None => problems.push(format!("knack \"{}\" names the build node `{node}`, which the battle pack does not define", def.name)),
                Some(spec) if spec.levels < 5 => problems.push(format!("knack \"{}\" is held at up to five levels and its build node `{node}` has {}", def.name, spec.levels)),
                Some(_) => {}
            },
            a2_content::TraitAbout::Feared(feared) => for tag in &feared.creatures {
                if !pack.species.iter().any(|species| species.tags.iter().any(|id| pack.tags[id.index()] == *tag)) { problems.push(format!("fear \"{}\" is of creatures tagged `{tag}`, a tag no species of the battle pack carries", def.name)); }
            },
            _ => {}
        }
    }
    for style in &world.styles {
        if !pack.doctrines.iter().any(|doctrine| doctrine.name == style.fights_as) { problems.push(format!("fighting-style \"{}\" fights as `{}`, which is no doctrine of the battle pack", style.name, style.fights_as)); }
    }
    // Being afraid is taken on for the fight it begins with, so it has to be something in that fight, at every level a fear has.
    if let Some(afraid) = world.fighting.afraid {
        let name = &world.conditions[afraid.index()].name;
        match pack.statuses.iter().find(|status| status.mirrors.as_deref() == Some(name.as_str())) {
            None => problems.push(format!("condition \"{name}\" is what someone afraid takes on and no battle status mirrors it")),
            Some(status) if status.max_stacks < 5 => problems.push(format!("condition \"{name}\" is held at up to five levels and battle status `{}` stacks to {}", status.name, status.max_stacks)),
            Some(_) => {}
        }
    }
    // Every world boss fights as exactly one mapped species, phase for phase at the world's
    // own thresholds, with the world's sentinel for company and the world's names for
    // what its patterns and broken parts are.
    let bridge = pack.bridge.as_ref().expect("checked above");
    for boss in world.bosses.iter().filter(|boss| !world.is_retired(boss.id)) {
        let mapped: Vec<_> = bridge.bosses.iter().filter(|mapped| mapped.mirrors == boss.name).collect();
        let [mapped] = mapped[..] else { problems.push(format!("boss \"{}\" has {} battle counterparts", boss.name, mapped.len())); continue; };
        let thresholds: Vec<i32> = boss.phases.iter().map(|phase| i32::from(phase.below_hp.get())).collect();
        if mapped.phases.iter().map(|phase| phase.below).collect::<Vec<_>>() != thresholds { problems.push(format!("boss \"{}\": the battle pack's phases do not begin at the world's thresholds {thresholds:?}", boss.name)); }
        let sentinel = &world.monsters[boss.sentinel.index()].name;
        if mapped.sentinel.is_some_and(|species| pack.species[species.index()].mirrors.as_deref() != Some(sentinel.as_str())) { problems.push(format!("boss \"{}\": its company in the battle pack is not the world's sentinel \"{sentinel}\"", boss.name)); }
        for phase in &boss.phases {
            let pattern = &world.patterns[phase.pattern.index()].name;
            if !mapped.patterns.iter().any(|(name, _)| name == pattern) { problems.push(format!("boss \"{}\": pattern \"{pattern}\" is knowledge of nothing in the battle pack", boss.name)); }
        }
        for (name, _) in &mapped.patterns { if !world.patterns.iter().any(|pattern| pattern.name == *name) { problems.push(format!("boss \"{}\": the battle pack names a pattern \"{name}\" the world does not have", boss.name)); } }
        for (_, item) in &mapped.drops {
            match world.items.iter().find(|kind| kind.name == *item) {
                None => problems.push(format!("boss \"{}\": a broken part yields \"{item}\", which the world pack does not define", boss.name)),
                Some(kind) if kind.kind == a2_content::ItemKind::Food => problems.push(format!("boss \"{}\": a broken part yields \"{item}\", a cooked dish; only a cook makes one", boss.name)),
                Some(_) => {}
            }
        }
        if !pack.species[mapped.species.index()].tags.iter().any(|tag| pack.tags[tag.index()] == "boss") { problems.push(format!("boss \"{}\": species `{}` is not tagged boss", boss.name, pack.species[mapped.species.index()].name)); }
    }
    for mapped in &bridge.bosses { if !world.bosses.iter().any(|boss| boss.name == mapped.mirrors) { problems.push(format!("the battle pack maps a boss \"{}\" the world pack does not define", mapped.mirrors)); } }
    if problems.is_empty() { Ok(()) } else { Err(format!("the battle pack does not cover the world pack:\n  {}", problems.join("\n  "))) }
}

fn named_fish_can_be_caught(world: &a2_content::Content, fish: a2_base::ids::ItemKindId) -> bool {
    world.waters.iter().any(|water|water.catches.iter().any(|catch|catch.fish==fish))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_named_fish_in_a_catch_table_require_a_line_bout() {
        let mut world=a2_content::Content::empty("line-bout-link");
        let caught=a2_base::ids::ItemKindId(0);
        let uncaught=a2_base::ids::ItemKindId(1);
        world.waters.push(a2_content::WaterDef {
            id:a2_base::ids::WaterId(0), name:"Pool".into(), location:a2_base::ids::LocationId(0), hidden:false,
            describe:String::new(), stock_per_day:1, named_fish:Some(uncaught), catches:vec![a2_content::CatchDef {
                fish:caught, weight:1, min_proficiency:0, hours:None, weather:None, bait:None,
            }],
        });

        assert!(named_fish_can_be_caught(&world,caught));
        assert!(!named_fish_can_be_caught(&world,uncaught));
    }
}
