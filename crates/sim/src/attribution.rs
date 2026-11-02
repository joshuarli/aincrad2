//! Passive measurement of recorded belief use and subsequent episode injury.
use crate::receipt::Receipt;
use a2_content::runtime::*;
use a2_base::ids::*;
use a2_protocol::{Action, Reason, ReasonRef};
use crate::{FactKey, World};

impl World {
    pub(crate) fn truth_diagnostic(&self,kind:ChronicleKindId)->bool {
        matches!(self.content.runtime.chronicle_name(kind),Some(ChronicleName::WrongBeliefUse|ChronicleName::MisinformationHarm|ChronicleName::MisinformationAttributionUnknown))
    }
    // Capture only the successful new episode; a follower's neutral acknowledgement
    // must not replace the leader's evidence or classify an opaque existing action.
    pub(crate) fn capture_decision_evidence(&mut self,actor:PlayerId,first_episode:u32,action:&Action,uses:Vec<crate::agent::DecisionBeliefUse>) {
        let Some(activity)=self.players[actor.index()].activity.as_ref() else{return;};
        if activity.id.0<first_episode||activity.started!=self.time||&activity.action!=action{return;}
        let episode=activity.id;
        assert!(uses.len()<=crate::agent::MAX_DECISION_BELIEF_USES,"decision evidence exceeds its bound");
        let mut causes=Vec::new();
        for used in uses {
            assert_eq!(used.decision_maker,actor,"decision evidence belongs to its actor");
            let key=FactKey::from(&used.fact);self.tuning_belief_used(actor,key);
            if let Some(actual)=self.truth(&key) && actual!=used.value {causes.push(self.record_wrong_use(actor,key,used.value,actual));}
        }
        let company:Vec<PlayerId>=if self.episode_company.episode==Some(episode) {self.episode_company.members.clone()} else {self.players.iter().map(|player|player.id).collect()};
        for member in company {
            if self.players[member.index()].activity.as_ref().is_some_and(|activity|activity.id==episode) {
                #[cfg(feature = "memory-audit")] crate::memory::capture(self);
                let activity=self.players[member.index()].activity.as_mut().expect("matching activity");
                activity.attribution.known=true;activity.attribution.wrong_belief_causes=causes.clone();
            }
        }
    }
    /// A wrong belief acted on names where it was learned, while its user still holds it as they used it.
    fn record_wrong_use(&mut self,actor:PlayerId,key:FactKey,believed:i32,actual:i32)->EventId {
        let user=&self.players[actor.index()];
        let learned=user.beliefs.binary_search_by_key(&key,|belief|belief.key).ok().map(|at|&user.beliefs[at]).filter(|belief|belief.value==believed).and_then(|belief|belief.learned_event);
        self.record_with_causes(Receipt::WrongBeliefUse {user:actor,what:key,actual,believed},user.body.location,None,learned.map(crate::receipt::event_reason).into_iter().collect(),None)
    }
    pub(crate) fn record_combat_injury(&mut self,victim:PlayerId,hp_damage:u32) {
        if hp_damage==0{return;}
        let Some(activity)=self.players[victim.index()].activity.as_mut() else{return;};
        if activity.attribution.injured{return;}
        activity.attribution.injured=true;
        let unknown=!activity.attribution.known;
        self.misinformation_metrics.injured_episodes=self.misinformation_metrics.injured_episodes.checked_add(1).expect("injured episode count exhausted");
        if unknown {
            self.misinformation_metrics.unknown_episodes=self.misinformation_metrics.unknown_episodes.checked_add(1).expect("unknown episode count exhausted");
            self.record_with_causes(Receipt::MisinformationAttributionUnknown {victim,damage:i32::try_from(hp_damage).expect("HP damage fits chronicle")},self.players[victim.index()].body.location,Some(Vec::new()),Vec::new(),None);
        }
    }
    // Regular encounters use saved selected-step evidence. Boss preparation supplies
    // direct evidence only for a wrong existing briefing that increased actual injury.
    // Hooks run before lethal damage clears the participant's activity.
    pub(crate) fn record_combat_belief_harm(&mut self,victim:PlayerId,hp_damage:u32,_died:bool,explicit_wrong:Option<(FactKey,i32,PlayerId)>) {
        if hp_damage==0||self.players[victim.index()].activity.is_none(){return;}
        self.record_combat_injury(victim,hp_damage);
        if let Some((key,believed,actor))=explicit_wrong {
            let actual=self.truth(&key).expect("mechanically used boss fact has truth");
            assert_ne!(actual,believed,"boss attribution requires a wrong briefing");
            let existing=self.players[victim.index()].activity.as_ref().expect("injury retains activity").attribution.clone();
            if existing.harm.is_some(){return;}
            if !existing.known {self.misinformation_metrics.unknown_episodes=self.misinformation_metrics.unknown_episodes.checked_sub(1).expect("opaque injured episode was counted");}
            let cause=self.record_wrong_use(actor,key,believed,actual);
            #[cfg(feature = "memory-audit")] crate::memory::capture(self);
            let attribution=&mut self.players[victim.index()].activity.as_mut().expect("injury retains activity").attribution;
            attribution.known=true;attribution.wrong_belief_causes=vec![cause];
        } else if !matches!(self.players[victim.index()].activity.as_ref().expect("injury retains activity").action,Action::Hunt {..}|Action::Explore|Action::Travel {..}) {return;}
        let attribution=&self.players[victim.index()].activity.as_ref().expect("injury retains activity").attribution;
        if attribution.harm.is_some()||attribution.wrong_belief_causes.is_empty(){return;}
        let reasons=attribution.wrong_belief_causes.iter().map(|&event|Reason {reference:ReasonRef::Event(event),weight:1}).collect();
        let event=self.record_with_evidence(Receipt::MisinformationHarm {victim,damage:i32::try_from(hp_damage).expect("HP damage fits chronicle")},self.players[victim.index()].body.location,reasons,None);
        self.players[victim.index()].activity.as_mut().expect("injury retains activity").attribution.harm=Some(event);
        self.misinformation_metrics.attributed_harms=self.misinformation_metrics.attributed_harms.checked_add(1).expect("attributed harm count exhausted");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::{Permille,SimTime};
    use a2_content::{FactKindDef,FactType};
    use a2_protocol::Turn;
    fn world()->World {
        let mut content=crate::tests::fixture();
        content.facts.push(FactKindDef {id:FactKindId(0),name:"zone-danger".into(),args:vec![FactType::Location],value:FactType::Level,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:Some("zone-danger".into()),track:false,floor:0,cap:256});
        content.tuning.explore_minutes=60;
        // Exploring can meet a fight, and every fight is recorded as fought.
        content.chronicle_kinds.push(a2_content::ChronicleKindDef {id:a2_base::ids::ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:"fight-fought".into(),significance:10,magnitude_curve:None,schema:crate::tests::shipped_schema("fight-fought"),consequences:crate::tests::shipped_consequences("fight-fought")});
        let mut world=World::new(&content,crate::combat::tests::battle_pack(),3);world.queue.clear();world.players[0].body.location=LocationId(1);world
    }
    fn begin(world:&mut World,evidence:bool)->Action {
        let action=Action::Explore;let first=world.next_episode;
        assert!(world.apply(PlayerId(0),Turn {acts:vec![],action:action.clone()}).action_failure.is_none());
        if evidence {world.capture_decision_evidence(PlayerId(0),first,&action,vec![crate::agent::DecisionBeliefUse {decision_maker:PlayerId(0),fact:FactKey {kind:FactKindId(0),a:1,b:0}.into(),value:1}]);}action
    }
    #[test]
    fn captured_wrong_use_survives_correction_and_deduplicates_saved_episode_harm() {
        let mut world=world();begin(&mut world,true);
        assert_eq!(world.misinformation_metrics,crate::shared::Shared::from(crate::MisinformationMetrics::default()));
        world.observe_facts(PlayerId(0));
        world.record_combat_belief_harm(PlayerId(0),5,false,None);
        let mut restored=World::restore(&world.content,crate::combat::tests::battle_pack(),&world.snapshot()).unwrap();
        restored.record_combat_belief_harm(PlayerId(0),7,true,None);
        assert_eq!(restored.misinformation_metrics,crate::shared::Shared::from(crate::MisinformationMetrics {injured_episodes:1,attributed_harms:1,unknown_episodes:0}));
        let harms:Vec<_>=restored.chronicle.iter().filter(|event|restored.content.chronicle_kinds[event.kind.index()].name=="misinformation-harm").collect();
        assert_eq!(harms.len(),1);assert_eq!(harms[0].value,5);
        assert!(matches!(harms[0].reasons[0].reference,ReasonRef::Event(_)));
        assert!(restored.journal(PlayerId(0)).iter().all(|event|!matches!(restored.content.chronicle_kinds[event.kind.index()].name.as_str(),"wrong-belief-use"|"misinformation-harm"|"misinformation-attribution-unknown")));
        restored.validate_invariants().unwrap();
    }
    #[test]
    fn held_unused_beliefs_and_zero_damage_never_supply_harm_attribution() {
        let mut world=world();begin(&mut world,false);
        world.players[0].beliefs.push(crate::Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind:FactKindId(0),a:1,b:0},value:1,confidence:Permille::ONE,source:crate::Source::Observed,hops:0,learned:world.time,contested:false});
        world.record_combat_belief_harm(PlayerId(0),0,false,None);
        assert_eq!(world.misinformation_metrics,crate::shared::Shared::from(crate::MisinformationMetrics::default()));
        world.record_combat_belief_harm(PlayerId(0),10,true,None);
        world.record_combat_belief_harm(PlayerId(0),8,false,None);
        assert_eq!(world.misinformation_metrics,crate::shared::Shared::from(crate::MisinformationMetrics {injured_episodes:1,attributed_harms:0,unknown_episodes:1}));
        assert!(world.journal(PlayerId(0)).is_empty());
        world.validate_invariants().unwrap();
    }
    #[test]
    fn failed_actions_do_not_capture_evidence_or_classify_an_existing_episode() {
        let mut world=world();let action=begin(&mut world,false);
        let next=world.next_episode;
        world.capture_decision_evidence(PlayerId(0),next,&action,vec![]);
        assert!(!world.players[0].activity.as_ref().unwrap().attribution.known);
        world.time=SimTime(60);world.complete_episode(PlayerId(0));
        assert!(world.players[0].last_outcome.as_ref().unwrap().events.iter().all(|kind|!matches!(kind.as_str(),"wrong-belief-use"|"misinformation-harm"|"misinformation-attribution-unknown")));
    }
    #[test]
    fn completed_combat_keeps_truth_diagnostics_out_of_the_controller_outcome() {
        use a2_content::{MonsterDef,EncounterTableDef,EncounterGroupDef};
        let mut world=world();
        std::sync::Arc::make_mut(&mut world.content).tuning.party_xp=vec![1000];
        std::sync::Arc::make_mut(&mut world.content).monsters.push(MonsterDef {id:MonsterId(0),name:"Dire Wolf".into(),level:3,col_min:0,col_max:0,drops:vec![]});
        world.links=crate::shared::Shared::from(crate::bridge::Links::new(&world.content,&world.battle));
        std::sync::Arc::make_mut(&mut world.content).encounter_tables.push(EncounterTableDef {id:EncounterTableId(0),name:"field".into(),groups:vec![EncounterGroupDef {monster:MonsterId(0),count:1,weight:1}]});
        std::sync::Arc::make_mut(&mut world.content).locations[1].encounter_table=Some(EncounterTableId(0));std::sync::Arc::make_mut(&mut world.content).locations[1].encounters_per_hour=1;world.locations[1].pool=1;
        begin(&mut world,true);world.time=SimTime(60);world.complete_episode(PlayerId(0));
        let outcome=world.players[0].last_outcome.as_ref().unwrap();
        assert!(outcome.damage_taken>0);assert_eq!(world.misinformation_metrics.attributed_harms,1);
        assert!(outcome.events.iter().any(|kind|kind=="explore"));
        assert!(outcome.events.iter().all(|kind|!matches!(kind.as_str(),"wrong-belief-use"|"misinformation-harm"|"misinformation-attribution-unknown")));
        assert!(world.journal(PlayerId(0)).iter().all(|event|!world.truth_diagnostic(event.kind)));
        world.validate_invariants().unwrap();
    }

}

/// Who an episode was last started for, in id order: those who share the episode a decision
/// has just begun hold it from that start.
#[derive(Clone,Debug,Default)]
pub(crate) struct EpisodeCompany {pub(crate) episode:Option<EpisodeId>,pub(crate) members:Vec<PlayerId>}
impl PartialEq for EpisodeCompany {fn eq(&self,_:&Self)->bool {true}}
impl Eq for EpisodeCompany {}
impl World {
    pub(crate) fn episode_started_for(&mut self,episode:EpisodeId,members:&[PlayerId]) {
        self.episode_company.episode=Some(episode);
        self.episode_company.members.clear();self.episode_company.members.extend_from_slice(members);self.episode_company.members.sort_unstable();self.episode_company.members.dedup();
    }
}
