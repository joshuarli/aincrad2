//! Work contests use the ordinary battle clock, perceptions, effects and recorder.
use serde::{Deserialize,Serialize};
use crate::{BattlePack,ActorId,SideId,Setup,CombatantSetup,Build,Arena,Limits,Objective,SideSetup,Placement,ActionIntent,TargetSpec,CombatView,Decider,Deciders,Outcome,Recorder};
use crate::ids::*;

#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub enum Kind {Cooking,Line,Stalk}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct Phase {pub name:String,pub ability:AbilityId,pub response:AbilityId,pub cue:CueId,pub mishap:StatusId}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct Profile {
    pub name:String,pub kind:Kind,pub title:String,pub worker:SpeciesId,pub challenge:SpeciesId,
    pub phases:Vec<Phase>,pub quality:GaugeId,pub grades:Vec<i32>,pub finish_ticks:u32,
    pub read_attribute:AttributeId,pub read_base:i32,pub read_skill:i32,pub trained_at:u16,
    pub recipes:Vec<String>,pub fish:Option<String>,pub default:bool,
    /// The world's game this stalking bout is the taking of, by name.
    #[serde(default)] pub game:Vec<String>,
}

/// The challenge advances only through its authored phases. The worker reacts only
/// to signs actually present in their perception, so a late reading leaves a mishap.
struct Participant<'p> {pack:&'p BattlePack,profile:&'p Profile,worker:bool,skill:u16,next:usize,answered:Vec<AbilityId>}
impl Decider for Participant<'_> {
    fn choose(&mut self,view:&CombatView)->ActionIntent {
        let ability=if self.worker {
            let read=if self.skill>=self.profile.trained_at {2}else{3};
            let response=view.intents.iter().filter(|sign|sign.at_me&&sign.specificity>=read)
                .filter_map(|sign|self.profile.phases.iter().find(|phase|phase.cue==sign.cue))
                .map(|phase|phase.response).find(|response|!self.answered.contains(response)&&view.legal.iter().any(|legal|legal.ability==*response));
            if let Some(response)=response {self.answered.push(response);response}else{self.pack.core.wait}
        } else if let Some(phase)=self.profile.phases.get(self.next).filter(|phase|view.legal.iter().any(|legal|legal.ability==phase.ability)) {
            self.next+=1;phase.ability
        }else{self.pack.core.wait};
        let target=self.pack.abilities[ability.index()].target;
        let targets=if matches!(target,crate::pack::TargetKind::Own) {TargetSpec::SelfOnly}else{TargetSpec::Actors(vec![ActorId(if self.worker {1}else{0})])};
        // Compulsion can remove even waiting. The ordinary doctrine then chooses
        // among the same subjective offers, preserving its authored escape policy.
        let Some(legal)=view.legal.iter().find(|legal|legal.ability==ability) else {return crate::Doctrine::new(self.pack).choose(view);};
        ActionIntent {instance:legal.instance,generation:legal.generation,ability,targets,aim:None,stance:None}
    }
}
struct Company<'p> {worker:Participant<'p>,challenge:Participant<'p>}
impl Deciders for Company<'_> {fn decider(&mut self,actor:ActorId)->&mut dyn Decider {if actor==ActorId(0) {&mut self.worker}else{&mut self.challenge}}}

pub fn setup(pack:&BattlePack,profile:&Profile,seed:u64,skill:u16,stress:u16)->Setup {
    let entrant=|id:u16,species:SpeciesId| {
        let def=&pack.species[species.index()];
        CombatantSetup {initial_life:None,secondary_doctrine: None,stabilized_ticks:0,damage_origin:None,origins:Vec::new(),next_injury:0,company:None,bonds:Vec::new(),nerve:None,orders:Vec::new(),order_scope:crate::OrderScope::Side,id:ActorId(id),side:SideId(u8::try_from(id).expect("two sides")),species,body:def.body,attributes:if id==0 {vec![(profile.read_attribute,profile.read_base+crate::num::pm(i32::from(skill),profile.read_skill))]}else{Vec::new()},
            build:Build::default(),equipment:Vec::new(),consumables:Vec::new(),qualities:Vec::new(),injuries:Vec::new(),start_shares:if id==0 {vec![(pack.core.morale,1000-i32::from(stress.min(1000)))].into_iter().filter_map(|(g,v)|g.map(|g|(g,v))).collect()}else{Vec::new()},
            start_gauges:Vec::new(),start_statuses:Vec::new(),knowledge:Vec::new(),doctrine:def.doctrine,placement:Placement::default(),leader:false,retreat_below:0,potion_below:0}
    };
    Setup {seed,limits:Limits {max_events:6000,max_ticks:profile.finish_ticks+100},arena:Arena {zones:Vec::new(),bands:1},sides:vec![SideSetup {id:SideId(0),objective:Objective::Survive(profile.finish_ticks),orders:Vec::new()},SideSetup {id:SideId(1),objective:Objective::Stall,orders:Vec::new()}],combatants:vec![entrant(0,profile.worker),entrant(1,profile.challenge)],script:Vec::new(),opening:None}
}

pub fn resolve(pack:&BattlePack,profile:&Profile,setup:&Setup,skill:u16,recorder:Recorder)->Outcome {
    let participant=|worker|Participant {pack,profile,worker,skill,next:0,answered:Vec::new()};
    crate::resolve(pack,setup,&mut Company {worker:participant(true),challenge:participant(false)},recorder)
}
pub fn grade(profile:&Profile,outcome:&Outcome)->u8 {
    let quality=outcome.carryover[0].gauges.iter().find(|(g,_)|*g==profile.quality).map_or(0,|(_,value)|*value);
    u8::try_from(1+profile.grades.iter().filter(|threshold|quality>=**threshold).count()).expect("four grade thresholds")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack::{AbilityDef,TargetKind};
    use crate::perception::LegalIntent;
    use crate::record::ActionSource;

    #[test]
    fn an_unoffered_challenge_phase_waits_without_consuming_or_skipping_the_phase() {
        let mut pack=BattlePack::default();pack.abilities=vec![AbilityDef {target:TargetKind::Own,..Default::default()},AbilityDef {target:TargetKind::Enemy,..Default::default()},AbilityDef {target:TargetKind::Enemy,..Default::default()}];
        let phase=|ability|Phase {name:format!("phase-{ability}"),ability:AbilityId(ability),response:AbilityId(0),cue:CueId(0),mishap:StatusId(0)};
        let profile=Profile {name:"work".into(),kind:Kind::Cooking,title:"work".into(),worker:SpeciesId(0),challenge:SpeciesId(0),phases:vec![phase(1),phase(2)],quality:GaugeId(0),grades:Vec::new(),finish_ticks:10,read_attribute:AttributeId(0),read_base:0,read_skill:0,trained_at:0,recipes:Vec::new(),fish:None,default:false,game:Vec::new()};
        let mut participant=Participant {pack:&pack,profile:&profile,worker:false,skill:0,next:0,answered:Vec::new()};
        let view=|offers:&[(u16,u32)]| {
            let mut view=CombatView::default();view.me.id=ActorId(1);
            view.legal=offers.iter().map(|&(ability,instance)| {let source=ActionSource {instance:AbilityInstanceId(instance),generation:SourceGeneration(3),clock:0,part:Some(PartId(0)),hands:0};LegalIntent {instance:source.instance,generation:source.generation,source,ability:AbilityId(ability),target:if ability==0 {None}else{Some(ActorId(0))}}}).collect::<Vec<_>>().try_into().unwrap();view
        };
        let waiting=participant.choose(&view(&[(0,41),(2,19)]));
        assert_eq!((waiting.ability,waiting.instance,waiting.generation,waiting.targets),(AbilityId(0),AbilityInstanceId(41),SourceGeneration(3),TargetSpec::SelfOnly));assert_eq!(participant.next,0,"a later legal phase cannot consume the unavailable first phase");
        let ready=view(&[(0,41),(1,17),(2,19)]);let first=participant.choose(&ready);
        assert_eq!((first.ability,first.instance,first.generation,first.targets),(AbilityId(1),AbilityInstanceId(17),SourceGeneration(3),TargetSpec::Actors(vec![ActorId(0)])));assert_eq!(participant.next,1);
        let second=participant.choose(&ready);assert_eq!((second.ability,second.instance),(AbilityId(2),AbilityInstanceId(19)));assert_eq!(participant.next,2);
        assert_eq!(participant.choose(&ready).ability,AbilityId(0));assert_eq!(participant.next,2);
    }

    #[test]
    fn a_compelled_worker_uses_an_offered_escape_instead_of_an_unoffered_wait() {
        let mut pack=BattlePack::default();pack.core.flee=Some(AbilityId(1));pack.core.surrender=Some(AbilityId(2));
        pack.abilities=vec![AbilityDef {target:TargetKind::Own,..Default::default()},AbilityDef {target:TargetKind::Own,intents:vec![crate::pack::IntentKind::Escape],effects:vec![crate::pack::Effect::Leave(crate::pack::Leave::Flee)],..Default::default()},AbilityDef {target:TargetKind::Own,intents:vec![crate::pack::IntentKind::Escape],effects:vec![crate::pack::Effect::Leave(crate::pack::Leave::Surrender)],..Default::default()}];
        pack.doctrines.push(crate::pack::DoctrineDef::default());
        let profile=Profile {name:"work".into(),kind:Kind::Cooking,title:"work".into(),worker:SpeciesId(0),challenge:SpeciesId(0),phases:Vec::new(),quality:GaugeId(0),grades:Vec::new(),finish_ticks:10,read_attribute:AttributeId(0),read_base:0,read_skill:0,trained_at:0,recipes:Vec::new(),fish:None,default:false,game:Vec::new()};
        let mut view=CombatView::default();view.me.id=ActorId(0);view.me.morale=crate::record::MoraleState::Broken;
        view.legal=[(1,17),(2,19)].into_iter().map(|(ability,instance)| {let source=ActionSource {instance:AbilityInstanceId(instance),generation:SourceGeneration(3),clock:0,part:Some(PartId(0)),hands:0};LegalIntent {instance:source.instance,generation:source.generation,source,ability:AbilityId(ability),target:None}}).collect::<Vec<_>>().try_into().unwrap();
        let expected=crate::Doctrine::new(&pack).choose(&view);
        let mut worker=Participant {pack:&pack,profile:&profile,worker:true,skill:0,next:0,answered:Vec::new()};let selected=worker.choose(&view);
        assert_eq!(selected,expected,"work uses the same ordinary doctrine policy when compulsion removes its intended action");
        assert!(view.legal.iter().any(|legal|legal.ability==selected.ability&&legal.instance==selected.instance&&legal.generation==selected.generation));assert_ne!(selected.ability,pack.core.wait);assert_eq!(worker.next,0);assert!(worker.answered.is_empty());
    }
}
