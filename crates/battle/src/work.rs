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
        } else if let Some(phase)=self.profile.phases.get(self.next) {
            self.next+=1;phase.ability
        }else{self.pack.core.wait};
        let target=self.pack.abilities[ability.index()].target;
        let targets=if matches!(target,crate::pack::TargetKind::Own) {TargetSpec::SelfOnly}else{TargetSpec::Actors(vec![ActorId(if self.worker {1}else{0})])};
        let legal=view.legal.iter().find(|legal|legal.ability==ability).expect("work participant uses an offered grant");
        ActionIntent {instance:legal.instance,generation:legal.generation,ability,targets,aim:None,stance:None}
    }
}
struct Company<'p> {worker:Participant<'p>,challenge:Participant<'p>}
impl Deciders for Company<'_> {fn decider(&mut self,actor:ActorId)->&mut dyn Decider {if actor==ActorId(0) {&mut self.worker}else{&mut self.challenge}}}

pub fn setup(pack:&BattlePack,profile:&Profile,seed:u64,skill:u16,stress:u16)->Setup {
    let entrant=|id:u16,species:SpeciesId| {
        let def=&pack.species[species.index()];
        CombatantSetup {initial_life:None,stabilized_ticks:0,damage_origin:None,origins:Vec::new(),next_injury:0,company:None,bonds:Vec::new(),nerve:None,orders:Vec::new(),order_scope:crate::OrderScope::Side,id:ActorId(id),side:SideId(u8::try_from(id).expect("two sides")),species,body:def.body,attributes:if id==0 {vec![(profile.read_attribute,profile.read_base+crate::num::pm(i32::from(skill),profile.read_skill))]}else{Vec::new()},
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
