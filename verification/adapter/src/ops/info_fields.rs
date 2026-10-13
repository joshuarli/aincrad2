//! Exhaustive field lists of the controller-visible headline types. Each list sits beside a
//! destructuring or a `match` with no wildcard, so a field or variant added to the
//! production type does not compile until it is named here; the test then holds the list
//! to the register, where the new name has no class until a reviewer gives it one.

#![allow(dead_code)]

use a2_model::view::AgentView;
use a2_protocol::{
    ActionOutcome, BattleRequest, LocalPerception, Observation, Presumed, PresumedWhat, Reason, ReasonRef,
    RelationshipStatus,
};

pub const AGENT_VIEW: &[&str] = &["protocol", "run_end", "time", "me", "mind", "here", "last_outcome", "map", "beliefs", "relationships", "inbox", "commitments", "opportunities", "failures", "battle",];

fn exhaustive_agent_view(v: &AgentView<'_>) {
    let AgentView {
        protocol: _,
        run_end: _,
        time: _,
        me: _,
        mind: _,
        here: _,
        last_outcome: _,
        map: _,
        beliefs: _,
        relationships: _,
        inbox: _,
        commitments: _,
        opportunities: _,
        failures: _,
        battle: _,
    } = v;
}

pub const OBSERVATION: &[&str] = &["protocol", "run_end", "time", "me", "mind", "here", "last_outcome", "map", "beliefs", "relationships", "inbox", "commitments", "opportunities", "failures", "battle",];

fn exhaustive_observation(v: &Observation) {
    let Observation {
        protocol: _,
        run_end: _,
        time: _,
        me: _,
        mind: _,
        here: _,
        last_outcome: _,
        map: _,
        beliefs: _,
        relationships: _,
        inbox: _,
        commitments: _,
        opportunities: _,
        failures: _,
        battle: _,
    } = v;
}

pub const RELATIONSHIP_STATUS: &[&str] = &["reliability", "routine_kept", "routine_broken", "fights", "player", "affinity", "trust", "respect", "familiarity", "friend", "memories", "presumed", "answers", "seen", "dead", "occupation",];

fn exhaustive_relationship_status(v: &RelationshipStatus) {
    let RelationshipStatus {
        reliability: _,
        routine_kept: _,
        routine_broken: _,
        fights: _,
        player: _,
        affinity: _,
        trust: _,
        respect: _,
        familiarity: _,
        friend: _,
        memories: _,
        presumed: _,
        answers: _,
        seen: _,
        dead: _,
        occupation: _,
    } = v;
}

pub const REASON: &[&str] = &["reference", "weight"];

fn exhaustive_reason(v: &Reason) {
    let Reason { reference: _, weight: _ } = v;
}

pub const REASON_REF: &[&str] = &["Consideration.id", "Consideration.name", "Belief._0", "Memory.about", "Memory.slot", "Commitment._0", "Event._0", "Trait._0", "Appeal._0", "Condition._0", "Impression.impression", "Impression.about", "ExpectedAnswer.of", "ExpectedAnswer.class"];

fn exhaustive_reason_ref(v: &ReasonRef) {
    match v {
        ReasonRef::Consideration { id: _, name: _ } => (),
        ReasonRef::Belief(_) => (),
        ReasonRef::Memory { about: _, slot: _ } => (),
        ReasonRef::Commitment(_) => (),
        ReasonRef::Event(_) => (),
        ReasonRef::Trait(_) => (),
        ReasonRef::Appeal(_) => (),
        ReasonRef::Condition(_) => (),
        ReasonRef::Impression { impression: _, about: _ } => (),
        ReasonRef::ExpectedAnswer { of: _, class: _ } => (),
    }
}

pub const BATTLE_REQUEST: &[&str] = &["encounter", "actor", "tick", "me", "allies", "enemies", "intents", "target_groups", "options"];

fn exhaustive_battle_request(v: &BattleRequest) {
    let BattleRequest {
        encounter: _,
        actor: _,
        tick: _,
        me: _,
        allies: _,
        enemies: _,
        intents: _,
        target_groups: _,
        options: _,
    } = v;
}

pub const PRESUMED: &[&str] = &["what", "when"];

fn exhaustive_presumed(v: &Presumed) {
    let Presumed { what: _, when: _ } = v;
}

pub const PRESUMED_WHAT: &[&str] = &["Fact.fact", "Fact.value", "Incident.incident"];

fn exhaustive_presumed_what(v: &PresumedWhat) {
    match v {
        PresumedWhat::Fact { fact: _, value: _ } => (),
        PresumedWhat::Incident { incident: _ } => (),
    }
}

pub const ACTION_OUTCOME: &[&str] = &["action", "minutes", "encounters_won", "damage_taken", "remedies_used", "col", "xp", "loot", "learned", "events"];

fn exhaustive_action_outcome(v: &ActionOutcome) {
    let ActionOutcome {
        action: _,
        minutes: _,
        encounters_won: _,
        damage_taken: _,
        remedies_used: _,
        col: _,
        xp: _,
        loot: _,
        learned: _,
        events: _,
    } = v;
}

pub const LOCAL_PERCEPTION: &[&str] = &["crime", "location", "inn", "players", "vendors", "quest_givers", "landmarks", "routes", "barred", "life"];

fn exhaustive_local_perception(v: &LocalPerception) {
    let LocalPerception {
        crime: _,
        location: _,
        inn: _,
        players: _,
        vendors: _,
        quest_givers: _,
        landmarks: _,
        routes: _,
        barred: _,
        life: _,
    } = v;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn register(ty: &str, path_suffix: &str) -> BTreeSet<String> {
        let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../surfaces.json")).unwrap();
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        v["surfaces"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| s["type"] == ty && s["path"].as_str().unwrap().contains(path_suffix))
            .flat_map(|s| s["fields"].as_array().unwrap().iter().map(|f| f["name"].as_str().unwrap().to_string()))
            .collect()
    }

    fn same(ty: &str, path: &str, list: &[&str]) {
        let listed: BTreeSet<String> = list.iter().map(|s| s.to_string()).collect();
        assert_eq!(listed, register(ty, path), "{ty}: the production fields and the register disagree");
    }

    #[test]
    fn the_headline_types_are_classified_field_for_field() {
        same("AgentView", "model/src/view.rs", AGENT_VIEW);
        same("Observation", "protocol/src/observation.rs", OBSERVATION);
        same("RelationshipStatus", "protocol/src/observation.rs", RELATIONSHIP_STATUS);
        same("Reason", "protocol/src/observation.rs", REASON);
        same("ReasonRef", "protocol/src/observation.rs", REASON_REF);
        same("BattleRequest", "protocol/src/observation.rs", BATTLE_REQUEST);
        same("Presumed", "protocol/src/minds.rs", PRESUMED);
        same("PresumedWhat", "protocol/src/minds.rs", PRESUMED_WHAT);
        same("ActionOutcome", "protocol/src/observation.rs", ACTION_OUTCOME);
        same("LocalPerception", "protocol/src/observation.rs", LOCAL_PERCEPTION);
    }
}
