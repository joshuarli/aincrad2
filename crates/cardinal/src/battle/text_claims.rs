//! Functional wording is a contract: magnitude and anatomical tags do not prove a loss.

use a2_battle::ids::*;
use a2_battle::pack::{BattlePack, EquipKind};
use a2_battle::record::EVENT_KEYS;
use a2_battle_text::pack::*;
use a2_battle_text::storylet::{Qualifier, Relation, Storylet};
use crate::error::Result;
use crate::source::SourceNode;
use super::{At, PackNames};

pub(super) fn declared(at: At<'_>) -> Result<Vec<MechanicalClaim>> {
    let mut claims = Vec::new();
    for name in at.prop_str("claims").unwrap_or("").split_whitespace() {
        let claim = MechanicalClaim::ALL.into_iter().find(|claim| claim.key() == name).ok_or_else(|| at.error(format!("unknown mechanical claim {name}")))?;
        if claims.contains(&claim) { return Err(at.error(format!("duplicate mechanical claim {name}"))); }
        claims.push(claim);
    }
    Ok(claims)
}

fn asserted(text: &str) -> Vec<MechanicalClaim> {
    let words: Vec<String> = text.split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty()).map(str::to_lowercase).collect();
    let has = |variants: &[&str]| words.iter().any(|word| variants.contains(&word.as_str()));
    let pair = |a: &str, b: &str| words.windows(2).any(|words| words[0] == a && words[1] == b);
    let sequence=|phrase:&[&str]|words.windows(phrase.len()).any(|words|words.iter().map(String::as_str).eq(phrase.iter().copied()));
    let mut claims = Vec::new();
    if has(&["sever", "severs", "severed", "severing", "decapitate", "decapitates", "decapitated", "decapitating", "behead", "beheads", "beheaded", "beheading"]) { claims.push(MechanicalClaim::Severed); }
    if has(&["shatter", "shatters", "shattered", "shattering", "destroy", "destroys", "destroyed", "destroying"]) { claims.push(MechanicalClaim::Destroyed); }
    if has(&["blind", "blinds", "blinded", "blinding", "sightless"])||sequence(&["could","not","see"])||sequence(&["could","no","longer","see"])||sequence(&["cannot","see"])||sequence(&["can","no","longer","see"]) { claims.push(MechanicalClaim::Blinded); }
    if has(&["disarm", "disarms", "disarmed", "disarming"]) { claims.push(MechanicalClaim::Disarmed); }
    if has(&["twohand", "twohanded"]) || pair("two", "hand") || pair("two", "handed") || pair("both", "hands") { claims.push(MechanicalClaim::TwoHanded); }
    claims
}

fn literals(at: At<'_>, words: impl Iterator<Item = String>, declared: &[MechanicalClaim]) -> Result<()> {
    for wording in words {
        for claim in asserted(&wording) {
            if !declared.contains(&claim) { return Err(at.error(format!("wording `{wording}` asserts {}; declare claims=\"{}\" and supply its mechanical evidence", claim.key(), claim.key()))); }
        }
    }
    Ok(())
}

pub(super) fn phrase(at: At<'_>, names: &PackNames<'_>, key: &str, when: &[Cond], templates: &[Template], declared: &[MechanicalClaim], storylet: Option<&Storylet>) -> Result<()> {
    // Holes are roles and pack terms, not literal assertions in this template.
    literals(at, templates.iter().flat_map(|template| template.pieces.iter().filter_map(|piece| match piece { Piece::Text(text) => Some(text.clone()), _ => None })), declared)?;
    let event = storylet.map_or(key, |storylet| EVENT_KEYS[usize::from(storylet.anchor.kind)]);
    let striking = matches!(event, "attack-resolved" | "sweep-struck");
    for claim in declared {
        let proven = match claim {
            MechanicalClaim::Severed => event == "part-severed" || (striking || event == "entered-hurt") && when.contains(&Cond::Severed(true)),
            MechanicalClaim::Destroyed => event == "part-destroyed" || striking && when.contains(&Cond::Destroyed(true)),
            MechanicalClaim::Blinded => matches!(event, "anatomy-changed" | "anatomy-observed") && when.contains(&Cond::Sight(false)),
            MechanicalClaim::Disarmed => event == "item-dropped" && (when.contains(&Cond::ItemWeapon(true)) || storylet.is_some_and(|storylet| storylet.anchor.qualifier == Some(Qualifier::Weapon))) || storylet.is_some_and(|storylet| storylet.temporal.iter().any(|evidence| evidence.relation == Relation::Before && EVENT_KEYS[usize::from(evidence.pattern.kind)] == "item-dropped" && evidence.pattern.qualifier == Some(Qualifier::Weapon) && evidence.count > 0 && evidence.on.is_some_and(|role| templates.iter().all(|template| template.pieces.iter().any(|piece| matches!(piece, Piece::Hole(Hole::Person(named, _)) if Role::SLOTS[usize::from(role)] == *named)))))) || matches!(event, "status-applied" | "left") && names.pack.core.disarmed.is_some_and(|status| when.contains(&Cond::Status(status))),
            MechanicalClaim::TwoHanded => matches!(event, "action-started" | "action-resolved" | "action-launched" | "action-interrupted" | "reacted" | "action-intent-observed" | "attack-resolved" | "sweep-struck") && when.iter().any(|cond| matches!(cond, Cond::SourceHandsAtLeast(hands) if *hands >= 2)),
        };
        if !proven { return Err(at.error(format!("mechanical claim {} is unsupported by {event} and its conditions", claim.key()))); }
    }
    Ok(())
}

fn weapon_hands(pack: &BattlePack, equipment: EquipmentId) -> Option<u8> {
    match &pack.equipment[equipment.index()].kind { EquipKind::Weapon(weapon) => Some(weapon.hands), EquipKind::Armor(_) => None }
}

fn family_two_handed(pack: &BattlePack, family: FamilyId) -> bool {
    let hands: Vec<u8> = pack.equipment.iter().filter_map(|equipment| match &equipment.kind { EquipKind::Weapon(weapon) if weapon.family == family => Some(weapon.hands), _ => None }).collect();
    !hands.is_empty() && hands.iter().all(|hands| *hands >= 2)
}

fn ability_two_handed(pack: &BattlePack, ability: AbilityId) -> bool {
    // Learned or innate grants can exist without a granting weapon. The technique
    // must itself require the grip allocation before its name can promise it.
    pack.abilities[ability.index()].hands >= 2
}

pub(super) fn definitions(text: &NarrationPack, pack: &BattlePack, nodes: &[SourceNode]) -> Result<()> {
    for (term, source) in text.terms.iter().zip(nodes.iter().filter(|source| source.category() == "term")) {
        let at = At::top(source);
        literals(at, [Some(term.text.clone()), term.known.clone(), term.plural.clone(), term.note.clone()].into_iter().flatten(), &term.claims)?;
        for claim in &term.claims {
            let proven = match (claim, term.kind) {
                (MechanicalClaim::TwoHanded, TermKind::Equipment) => weapon_hands(pack, EquipmentId(term.id)).is_some_and(|hands| hands >= 2),
                (MechanicalClaim::TwoHanded, TermKind::Family) => family_two_handed(pack, FamilyId(term.id as u8)),
                (MechanicalClaim::TwoHanded, TermKind::Ability) => ability_two_handed(pack, AbilityId(term.id)),
                (MechanicalClaim::TwoHanded, TermKind::Cue) => {
                    let abilities: Vec<AbilityId> = pack.abilities.iter().enumerate().filter(|(_, ability)| ability.telegraph.iter().any(|tell| u16::from(tell.cue.0) == term.id)).map(|(index, _)| AbilityId(index as u16)).collect();
                    !abilities.is_empty() && abilities.iter().all(|ability| ability_two_handed(pack, *ability))
                }
                (MechanicalClaim::Disarmed, TermKind::Status) => pack.core.disarmed == Some(StatusId(term.id)),
                // A damaged organ is a local fact; it does not prove whole-body blindness.
                _ => false,
            };
            if !proven { return Err(at.error(format!("mechanical claim {} is unsupported by this {:?} term's definition", claim.key(), term.kind))); }
        }
    }
    for (table, source) in text.verbs.iter().zip(nodes.iter().filter(|source| source.category() == "verbs")) {
        let at = At::top(source);
        literals(at, table.tiers.iter().flatten().chain(&table.finishers).cloned(), &table.claims)?;
        // Verb tiers are selected from damage severity alone; that selection has no loss evidence.
        if let Some(claim) = table.claims.first() { return Err(at.error(format!("mechanical claim {} is unsupported by verb tiers; word the functional event in a conditioned phrase", claim.key()))); }
    }
    Ok(())
}
