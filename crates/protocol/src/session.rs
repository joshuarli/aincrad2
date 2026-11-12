//! Normalized realm inputs contain game authority and simulation positions, never credentials.
use a2_base::{ids::*,SimInstant,TilePoint};
use serde::{Deserialize,Serialize};
use crate::{Act,Action,Policy,Turn,TurnReport};

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,PartialOrd,Ord,Serialize,Deserialize)]
#[serde(transparent)]
pub struct AuthorityGeneration(pub u32);
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum ActivityCategory { Rest, Travel, Combat, Work, Social }
impl ActivityCategory {
    pub fn of(action:&Action)->Self {match action {
        Action::Rest {..}|Action::RestToHeal {..}|Action::Wait {..}=>Self::Rest,
        Action::Travel {..}=>Self::Travel,
        Action::Hunt {..}|Action::Explore|Action::FightBoss|Action::BattleMove {..}|Action::Stalk {..}=>Self::Combat,
        Action::HangOut {..}|Action::Relax {..}|Action::Picnic {..}|Action::Confide {..}|Action::KeepWake {..}|Action::Relationship {..}|Action::CareForSpouse=>Self::Social,
        _=>Self::Work,
    }}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum PlanMode { LiveIntervention, AuthorizedAutonomy, SeekSafety }
/// An item kind has one cumulative limit across explicit use and live combat.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct ResourceCeiling {pub kind:ItemKindId,pub units:u32}
/// Spending and resource ceilings persist through retries and snapshot restoration.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct StandingPlan {
    pub mode:PlanMode, pub allowed_activities:Vec<ActivityCategory>,
    pub destinations:Vec<LocationId>, pub allowed_acts:Vec<Act>,
    pub spending_limit:u32, pub resources:Vec<ResourceCeiling>, pub expires:SimInstant,
    pub commitments:Vec<CommitmentId>, pub combat:Policy, pub fallback:Action,
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct EncounterContext {pub episode:EpisodeId,pub index:u16,pub generation:u32,pub clock:u8,pub clock_generation:u32,pub ready_tick:u32}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct SessionOpportunity {
    pub id:u32, pub actor:PlayerId, pub generation:AuthorityGeneration,
    pub opened:SimInstant, pub cutoff:SimInstant, pub revision:u32,
    pub category:Option<ActivityCategory>,pub encounter:Option<EncounterContext>,
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum SessionInput {
    Admit {actor:PlayerId,name:NameId,population_limit:u16},
    TakeControl {actor:PlayerId,generation:AuthorityGeneration},
    RevokeControl {actor:PlayerId,generation:AuthorityGeneration},
    SetPlan {actor:PlayerId,generation:AuthorityGeneration,plan:StandingPlan},
    MoveTo {actor:PlayerId,generation:AuthorityGeneration,scene:SceneId,to:TilePoint},
    Act {actor:PlayerId,generation:AuthorityGeneration,opportunity:u32,turn:Turn},
    Pause {paused:bool},
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct NormalizedInput {pub at:SimInstant,pub order:u32,pub after:u32,pub input:SessionInput}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum InputStage { Scheduled, Applied, Rejected, Superseded }
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct InputOutcome {pub order:u32,pub at:SimInstant,pub stage:InputStage,#[serde(with="outcome_result")] pub result:Result<Option<TurnReport>,String>}

// JSON tags follow controller enum casing; variant order preserves binary result indices.
mod outcome_result {
    use super::TurnReport;
    use serde::{Deserialize,Deserializer,Serialize,Serializer};
    #[derive(Serialize,Deserialize)]
    #[serde(rename_all="kebab-case")]
    enum WireResult<T,E> {Ok(T),Err(E)}
    pub fn serialize<S:Serializer>(result:&Result<Option<TurnReport>,String>,serializer:S)->Result<S::Ok,S::Error> {
        let wire:WireResult<&Option<TurnReport>,&str>=match result {Ok(report)=>WireResult::Ok(report),Err(error)=>WireResult::Err(error)};
        wire.serialize(serializer)
    }
    pub fn deserialize<'de,D:Deserializer<'de>>(deserializer:D)->Result<Result<Option<TurnReport>,String>,D::Error> {
        Ok(match WireResult::<Option<TurnReport>,String>::deserialize(deserializer)? {WireResult::Ok(report)=>Ok(report),WireResult::Err(error)=>Err(error)})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Deserialize,Serialize)]
    struct SeededSessionCorpus {
        protocol:u32,
        session_format:u32,
        save_format:u32,
        seed:u64,
        actor:PlayerId,
        inputs:Vec<NormalizedInput>,
        outcomes:Vec<InputOutcome>,
        final_observation:crate::Observation,
    }
    #[test]
    fn seeded_wire_corpus_roundtrips_through_rust_types() {
        let full_value:serde_json::Value=serde_json::from_str(include_str!("../../../tests/conformance/full-observation-v49.json")).unwrap();
        let full:crate::Observation=serde_json::from_value(full_value.clone()).unwrap();
        let mut expected_full=full_value;
        for person in expected_full["here"]["players"].as_array_mut().unwrap() {person["joining_party"]=serde_json::Value::Null;}
        assert_eq!(serde_json::to_value(full).unwrap(),expected_full);
        let corpus_value:serde_json::Value=serde_json::from_str(include_str!("../../../tests/conformance/seeded-session-outcomes-v49.json")).unwrap();
        let corpus:SeededSessionCorpus=serde_json::from_value(corpus_value.clone()).unwrap();
        assert_eq!((corpus.protocol,corpus.session_format,corpus.save_format,corpus.seed,corpus.actor),(49,5,81,51,PlayerId(0)));
        assert_eq!(corpus.inputs.iter().map(|input|input.order).collect::<Vec<_>>(),[1,2]);
        assert_eq!(corpus.outcomes.iter().map(|outcome|(outcome.order,outcome.stage)).collect::<Vec<_>>(),[(1,InputStage::Applied),(2,InputStage::Scheduled),(2,InputStage::Applied)]);
        assert_eq!(corpus.final_observation.protocol,corpus.protocol);
        assert!(corpus.final_observation.last_outcome.is_some());
        let mut expected_corpus=corpus_value;
        for person in expected_corpus["final_observation"]["here"]["players"].as_array_mut().unwrap() {person["joining_party"]=serde_json::Value::Null;}
        assert_eq!(serde_json::to_value(corpus).unwrap(),expected_corpus);
    }
    #[test]
    fn input_outcomes_use_lowercase_result_tags_and_reject_capitalized_tags() {
        for (result,expected,capitalized) in [(Ok(None),serde_json::json!({"ok":null}),serde_json::json!({"Ok":null})),(Err("revoked".to_string()),serde_json::json!({"err":"revoked"}),serde_json::json!({"Err":"revoked"}))] {
            let stage=if result.is_ok() {InputStage::Applied}else{InputStage::Rejected};
            let outcome=InputOutcome {order:3,at:SimInstant::ZERO,stage,result};
            let mut value=serde_json::to_value(&outcome).unwrap();assert_eq!(value["result"],expected);
            assert_eq!(serde_json::from_value::<InputOutcome>(value.clone()).unwrap(),outcome);
            value["result"]=capitalized;assert!(serde_json::from_value::<InputOutcome>(value).is_err());
        }
    }
}
