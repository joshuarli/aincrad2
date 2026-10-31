//! A combatant's bounded store of combat facts: what it was told, what it has seen,
//! and how sure it is. Wrong facts are stored exactly like right ones.

use crate::ids::*;
use crate::pack::BattlePack;
use crate::setup::{KnowledgeFact, Provenance, Subject};
use crate::state::Fighter;

/// Facts an ordinary combatant carries.
pub const CAPACITY: u16 = 48;

/// What a fact is worth keeping: salience × confidence, with recency breaking ties.
fn worth(pack: &BattlePack, fact: &KnowledgeFact) -> (u32, u32) {
    (u32::from(pack.facts[fact.key.index()].salience) * u32::from(fact.confidence), fact.last_confirmed)
}

/// Stores a fact, merging with what is already believed about the same thing and
/// evicting the least valuable fact when memory is full.
pub fn remember(pack: &BattlePack, fighter: &mut Fighter, fact: KnowledgeFact) {
    if let Some(existing) = fighter.facts.iter_mut().find(|known| known.key == fact.key && known.subject == fact.subject) {
        // Seeing for oneself overrides hearsay; otherwise the surer account stands.
        let replaces = fact.provenance == Provenance::Observed || (existing.provenance != Provenance::Observed && fact.confidence >= existing.confidence);
        if replaces { *existing = fact; }
        return;
    }
    if fighter.facts.len() >= usize::from(fighter.fact_capacity) {
        let weakest = (0..fighter.facts.len()).min_by_key(|&index| (worth(pack, &fighter.facts[index]), index)).expect("memory is full, so not empty");
        if worth(pack, &fighter.facts[weakest]) >= worth(pack, &fact) { return; }
        fighter.facts.remove(weakest);
    }
    fighter.facts.push(fact);
}

pub fn confidence(fighter: &Fighter, key: FactKey, subject: Subject) -> u8 {
    fighter.facts.iter().find(|known| known.key == key && known.subject == subject).map_or(0, |known| known.confidence)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack::FactDef;

    fn fighter(capacity: u16) -> Fighter {
        // Only memory is exercised here, so everything about the body is left empty.
        Fighter {anatomy_ready:true,next_injury:0,damage_origin:None,last_origin:None,orders:vec![],order_scope:Default::default(),company:None,bonds:vec![],nerve:None,nerve_reprieve_until:0,nerve_counter:0,frozen_until:0,nerve_running:false,nerve_berserk_until:0,incoming_switch:None,switching:None,covering:false,
            id: ActorId(0), side: 0, species: SpeciesId(0), body: BodyPlanId(0), bulk: 1000, life: crate::setup::LifeState::Active, leader: false, attributes: vec![], stats: vec![], dirty: false, mods_dirty: false, hands: 0, covered: 0, vital_lost: false,
            capacities: vec![], parts: vec![], anatomy:None,wounds: vec![], gauges: vec![], drifting: vec![], statuses: vec![], gear: vec![], abilities: vec![], items: vec![], qualities: vec![], clocks: vec![], band: 0, slot: 0,
            engaged: vec![], stance: None, doctrine: DoctrineId(0), secondary_doctrine: None, retreat_below: 0, potion_below: 0, nodes: vec![], proficiency: vec![], family_uses: vec![], facts: vec![],
            fact_capacity: capacity, intents: vec![], patterns: vec![], moments: [0; crate::expr::MOMENTS], counter: 0, dealt: 0, mended: 0, kills: 0, assists: 0, rescues: 0, tended: 0, last_hit: false,
            morale: crate::record::MoraleState::Steady, downed_for: 0, stable: false, immune_until: 0,part_immunity:Vec::new(),protecting: None, last_attacker: None, attackers: vec![], threat: vec![], reactions_this_tick: (0, 0), joined: 0, vitality_start: 0,
        }
    }

    fn pack() -> BattlePack {
        BattlePack { facts: vec![FactDef { name: "minor".into(), salience: 1, contradicts: None }, FactDef { name: "major".into(), salience: 50, contradicts: None }], ..BattlePack::default() }
    }

    fn fact(key: u16, subject: u16, confidence: u8, provenance: Provenance, at: u32) -> KnowledgeFact {
        KnowledgeFact { key: FactKey(key), subject: Subject::Species(SpeciesId(subject)), value: 1, confidence, provenance, last_confirmed: at }
    }

    #[test]
    fn a_full_memory_evicts_the_least_salient_least_certain_fact() {
        let (pack, mut fighter) = (pack(), fighter(2));
        remember(&pack, &mut fighter, fact(0, 1, 200, Provenance::Briefed, 0));
        remember(&pack, &mut fighter, fact(1, 2, 100, Provenance::Briefed, 0));
        remember(&pack, &mut fighter, fact(1, 3, 90, Provenance::Briefed, 0));
        assert_eq!(fighter.facts.len(), 2);
        assert!(fighter.facts.iter().all(|known| known.key == FactKey(1)), "the minor fact goes first");
        remember(&pack, &mut fighter, fact(0, 4, 255, Provenance::Briefed, 0));
        assert!(fighter.facts.iter().all(|known| known.key == FactKey(1)), "a fact worth less than everything held is not stored");
    }

    #[test]
    fn observation_overrides_hearsay_but_hearsay_does_not_override_observation() {
        let (pack, mut fighter) = (pack(), fighter(8));
        remember(&pack, &mut fighter, fact(1, 1, 255, Provenance::Briefed, 0));
        let mut seen = fact(1, 1, 120, Provenance::Observed, 40);
        seen.value = 7;
        remember(&pack, &mut fighter, seen);
        assert_eq!((fighter.facts[0].value, fighter.facts[0].provenance), (7, Provenance::Observed));
        remember(&pack, &mut fighter, fact(1, 1, 255, Provenance::Rumor, 50));
        assert_eq!(fighter.facts[0].value, 7, "a rumor cannot unsee what was seen");
        assert_eq!(confidence(&fighter, FactKey(1), Subject::Species(SpeciesId(1))), 120);
    }
}
