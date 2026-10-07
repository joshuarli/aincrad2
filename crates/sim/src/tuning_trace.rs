//! Opt-in native measurements, kept outside snapshots and causal state.

use std::collections::BTreeMap;
use a2_base::{SimTime, ids::*};
use a2_protocol::Action;
use serde::{Deserialize, Serialize};
use crate::{Activity, World};

#[cfg(feature="allocation-audit")]
pub(crate) use a2_allocation_audit::unmeasured as observer;
#[cfg(not(feature="allocation-audit"))]
#[inline]
pub(crate) fn observer<R>(operation:impl FnOnce()->R)->R {operation()}


#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum SkillLearningSource { Combat, CombatAid, Treatment, Remedy, TrapSpotted, TrapDisarmed, HiddenRoom, DungeonAid, HuntingSearch, Exploration, Fishing, Foraging, Crafting, Repair, Tempering, Pastime }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum EpisodeEnd { Completed, Interrupted, Death, Censored }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum EncounterOutcome { Active, Downed, Fled, Dead, Surrendered }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct WoundTrace { pub part:u8, pub wound:Option<u8>, pub severity:u8, pub permanent:bool }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum TuningEvent {
    SkillGain { time:SimTime, player:PlayerId, skill:SkillId, before:u16, after:u16, source:SkillLearningSource,
        /// Actual timed practice where known; instantaneous application is zero, unmeasured combat time is absent.
        practice_minutes:Option<u32> },
    SkillSlotChanged { time:SimTime, player:PlayerId, slot:u8, before:Option<SkillId>, after:SkillId, reset_proficiency:Option<u16> },
    XpGain { time:SimTime, player:PlayerId, location:LocationId, xp:u32, level_before:u8, level_after:u8 },
    EpisodeStarted { player:PlayerId, episode:EpisodeId, action:Action, location:LocationId, start:SimTime, observed_from:SimTime, planned_end:SimTime },
    Episode { player:PlayerId, episode:EpisodeId, action:Action, location:LocationId, start:SimTime, observed_from:SimTime, end:SimTime, planned_end:SimTime, end_reason:EpisodeEnd,
        /// Changes since capture began; absent for activities installed without an observed start.
        xp:Option<u32>, col:Option<i64> },
    Encounter { fight:FightId, episode:Option<EpisodeId>, index:u16, time:SimTime, player:PlayerId, starting_level:u8,
        /// Monster level plus the authored group danger adjustment; absent for duels.
        effective_danger:Option<i32>, monster:Option<MonsterId>, count:u16, location:LocationId, boss:Option<BossId>, party_size:u16, nonlethal:bool,
        result:crate::bridge::FightResult, actor_outcome:EncounterOutcome, xp:u32, col:u32, new_wounds:Vec<WoundTrace>, combat_ticks:u32 },
    Consumed { time:SimTime, player:PlayerId, item:ItemKindId, grade:u8, hp_change:i64, fatigue_change:i32, stress_change:i32,
        /// Conditions delivered by the consumed fare, with their actual applied grades.
        conditions:Vec<(ConditionId,u8)>, lots:Vec<(LotId,u16)>, conditions_before:Vec<(ConditionId,u8,SimTime)>, conditions_after:Vec<(ConditionId,u8,SimTime)> },
    SkillLost { time:SimTime, player:PlayerId, skill:SkillId, before:u16, cause:EventId },
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct OpenEpisode { activity:Activity, location:LocationId, observed_from:SimTime, xp:u32, col:u32 }

// A world may clone and discard trial states inside a measured turn. The measurement
// buffer's allocation and destruction belong to the observer even in those trials.
#[derive(PartialEq, Eq, Debug, Default)]
pub(crate) struct TuningTrace(Option<Box<TraceBuffer>>);
impl Clone for TuningTrace {fn clone(&self)->Self {Self(observer(||self.0.clone()))}}
impl Drop for TuningTrace {fn drop(&mut self) {observer(||drop(self.0.take()));}}
impl TuningTrace {
    fn enabled()->Self {Self(observer(||Some(Box::default())))}
    pub(crate) fn is_some(&self)->bool {self.0.is_some()}
    pub(crate) fn is_none(&self)->bool {self.0.is_none()}
    pub(crate) fn as_ref(&self)->Option<&TraceBuffer> {self.0.as_deref()}
    fn as_mut(&mut self)->Option<&mut TraceBuffer> {self.0.as_deref_mut()}
}
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(crate) struct TraceBuffer { events:Vec<TuningEvent>, open:BTreeMap<PlayerId,OpenEpisode> }

impl TraceBuffer {
    pub(crate) fn state_bytes(&self)->u64 {
        let inline=std::mem::size_of::<TuningTrace>();
        let events=self.events.capacity()*std::mem::size_of::<TuningEvent>();
        // Ordered map nodes have allocator overhead; this bound includes spare node slots.
        let open=self.open.len()*((std::mem::size_of::<PlayerId>()+std::mem::size_of::<OpenEpisode>())*12+64);
        let nested:usize=self.events.iter().map(|event|match event {
            TuningEvent::Encounter {new_wounds,..}=>new_wounds.capacity()*std::mem::size_of::<WoundTrace>(),
            TuningEvent::Consumed {conditions,lots,conditions_before,conditions_after,..}=>conditions.capacity()*std::mem::size_of::<(ConditionId,u8)>()+lots.capacity()*std::mem::size_of::<(LotId,u16)>()+(conditions_before.capacity()+conditions_after.capacity())*std::mem::size_of::<(ConditionId,u8,SimTime)>(),
            TuningEvent::Episode {action,..}|TuningEvent::EpisodeStarted {action,..}=>action_bytes(action),_=>0,
        }).sum::<usize>()+self.open.values().map(|row|action_bytes(&row.activity.action)+row.activity.attribution.wrong_belief_causes.capacity()*std::mem::size_of::<EventId>()).sum::<usize>();
        u64::try_from(inline+std::mem::size_of::<Self>()+events+open+nested).expect("trace allocation fits")
    }
}
fn action_bytes(action:&Action)->usize {match action {Action::WriteGuide {facts}=>facts.capacity()*std::mem::size_of::<a2_protocol::FactRef>(),_=>0}}

pub(crate) struct BenefitBefore { hp:u32, fatigue:u16, stress:u16, conditions:Vec<(ConditionId,u8,SimTime)> }
impl Drop for BenefitBefore {fn drop(&mut self) {observer(||drop(std::mem::take(&mut self.conditions)));}}

impl World {
    /// Capture from this timestamp onward. Existing activity starts are marked as partially observed.
    pub fn enable_tuning_trace(&mut self) {observer(|| {
        assert!(self.tuning_trace.is_none(),"tuning trace is already enabled");
        self.tuning_trace=TuningTrace::enabled();
        for raw in 0..self.players.len() {self.tuning_episode_started(PlayerId(u32::try_from(raw).expect("player fits")));}
    })}
    /// Drain completed measurements while preserving observed starts of activities still in progress.
    pub fn take_tuning_trace(&mut self)->Vec<TuningEvent> {observer(|| {
        std::mem::take(&mut self.tuning_trace.as_mut().expect("tuning trace is not enabled").events)
    })}
    /// Close the observed portions of unfinished activity at the run horizon without completing simulation work.
    pub fn finish_tuning_trace(&mut self)->Vec<TuningEvent> {observer(|| {
        assert!(self.tuning_trace.is_some(),"tuning trace is not enabled");
        for raw in 0..self.players.len() {let player=PlayerId(u32::try_from(raw).expect("player fits"));if let Some(activity)=self.players[raw].activity.clone() {self.tuning_episode_ended(player,&activity,EpisodeEnd::Censored);}}
        assert!(self.tuning_trace.as_ref().expect("trace enabled").open.is_empty(),"every observed activity must close or remain active at capture end");
        let events=self.take_tuning_trace();self.tuning_trace=Default::default();events
    })}
    pub(crate) fn tuning_event(&mut self,event:TuningEvent) {observer(|| {if let Some(trace)=self.tuning_trace.as_mut() {trace.events.push(event);}})}
    // A group start may replace a member's unfinished activity; its elapsed interval still belongs to the earlier work.
    pub(crate) fn tuning_episode_started(&mut self,player:PlayerId) {observer(|| {
        if self.tuning_trace.is_none() {return;}
        let Some(activity)=self.players[player.index()].activity.clone() else {return;};
        if let Some(prior)=self.tuning_trace.as_ref().expect("trace enabled").open.get(&player).map(|row|row.activity.clone()) {
            assert_ne!(prior.id,activity.id,"a replacement activity has a new episode identity");
            self.tuning_episode_ended(player,&prior,EpisodeEnd::Interrupted);
        }
        let p=&self.players[player.index()];
        let xp=u32::from(p.body.level-1)*u32::from(self.content.tuning.xp_per_level)+p.body.xp;
        let row=OpenEpisode {activity:activity.clone(),location:p.body.location,observed_from:self.time,xp,col:p.wallet};
        let location=row.location;let observed_from=row.observed_from;
        let trace=self.tuning_trace.as_mut().expect("trace enabled");
        assert!(trace.open.insert(player,row).is_none(),"actor activity must close before another opens");
        trace.events.push(TuningEvent::EpisodeStarted {player,episode:activity.id,action:activity.action,location,start:activity.started,observed_from,planned_end:activity.ends});
    })}
    pub(crate) fn tuning_episode_ended(&mut self,player:PlayerId,activity:&Activity,end_reason:EpisodeEnd) {observer(|| {
        if self.tuning_trace.is_none() {return;}
        let p=&self.players[player.index()];
        let total=u32::from(p.body.level-1)*u32::from(self.content.tuning.xp_per_level)+p.body.xp;
        let trace=self.tuning_trace.as_mut().expect("trace enabled");let prior=trace.open.remove(&player);
        if let Some(prior)=&prior {assert_eq!(prior.activity.id,activity.id,"observed actor episode must match completion");}
        let (location,observed_from,xp,col)=prior.map_or((p.body.location,self.time,None,None),|row|(row.location,row.observed_from,Some(total.checked_sub(row.xp).expect("XP cannot decrease")),Some(i64::from(p.wallet)-i64::from(row.col))));
        trace.events.push(TuningEvent::Episode {player,episode:activity.id,action:activity.action.clone(),location,start:activity.started,observed_from,end:self.time,planned_end:activity.ends,end_reason,xp,col});
    })}
    pub(crate) fn tuning_current_episode_ended(&mut self,player:PlayerId,end_reason:EpisodeEnd) {
        if self.tuning_trace.is_none() {return;}
        observer(|| {if let Some(activity)=self.players[player.index()].activity.clone() {self.tuning_episode_ended(player,&activity,end_reason);}});
    }
    /// Crafting time is the paced activity actually worked, including slower attempts at unknown recipes.
    pub(crate) fn tuning_craft_minutes(&self,player:PlayerId)->Option<u32> {
        self.players[player.index()].activity.as_ref().filter(|activity|matches!(activity.action,Action::Make {..}|Action::Repair {..})).map(|activity|self.time.0.checked_sub(activity.started.0).expect("practice follows its start"))
    }
    pub(crate) fn tuning_benefit_before(&self,player:PlayerId)->Option<BenefitBefore> {observer(|| {
        self.tuning_trace.as_ref()?;let p=&self.players[player.index()];
        Some(BenefitBefore {hp:p.body.hp,fatigue:p.body.fatigue,stress:p.nerve.stress,conditions:p.conditions.iter().map(|held|(held.kind,held.grade,held.until)).collect()})
    })}
    pub(crate) fn tuning_consumed(&mut self,player:PlayerId,item:ItemKindId,grade:u8,lots:&[crate::life::LotHeld],before:Option<BenefitBefore>) {observer(|| {
        let Some(mut before)=before else {return;};let p=&self.players[player.index()];
        let conditions_after:Vec<_>=p.conditions.iter().map(|held|(held.kind,held.grade,held.until)).collect();
        let conditions=conditions_after.iter().filter(|held|!before.conditions.contains(held)).map(|&(kind,grade,_)|(kind,grade)).collect();
        self.tuning_event(TuningEvent::Consumed {time:self.time,player,item,grade,hp_change:i64::from(p.body.hp)-i64::from(before.hp),fatigue_change:i32::from(p.body.fatigue)-i32::from(before.fatigue),stress_change:i32::from(p.nerve.stress)-i32::from(before.stress),conditions,lots:lots.iter().map(|held|(held.lot,held.qty)).collect(),conditions_before:std::mem::take(&mut before.conditions),conditions_after});
    })}
    pub(crate) fn tuning_fight_gain(&mut self,fight:FightId,player:PlayerId,xp:u32,col:u32) {observer(|| {
        if let Some(trace)=self.tuning_trace.as_mut() {
            let event=trace.events.iter_mut().rev().find(|event|matches!(event,TuningEvent::Encounter {fight:known,player:actor,..} if *known==fight&&*actor==player)).expect("boss rewards follow captured encounter");
            if let TuningEvent::Encounter {xp:earned,col:paid,..}=event {*earned=earned.checked_add(xp).expect("fight XP fits");*paid=paid.checked_add(col).expect("fight col fits");}
        }
    })}
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_protocol::Turn;
    #[test]
    fn tuning_capture_does_not_change_snapshots_or_hashes() {
        let content=crate::tests::fixture();let mut plain=World::new(&content,&a2_battle::BattlePack::default(),7);let mut traced=plain.clone();
        traced.enable_tuning_trace();assert_eq!(plain.snapshot(),traced.snapshot());assert_eq!(plain.hash(),traced.hash());
        for world in [&mut plain,&mut traced] {
            assert!(world.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Travel {to:LocationId(1)}}).action_failure.is_none());
            world.time=SimTime(20);world.complete_episode(PlayerId(0));
            world.gain_xp(PlayerId(0),1000);
            world.grow_skill_id(PlayerId(0),SkillId(0),10,SkillLearningSource::Combat,None);
        }
        assert_eq!(plain.snapshot(),traced.snapshot());assert_eq!(plain.hash(),traced.hash());
        let snapshot=traced.snapshot();let events=traced.finish_tuning_trace();assert!(!events.is_empty());assert_eq!(traced.snapshot(),snapshot);
        assert!(events.iter().any(|event|matches!(event,TuningEvent::XpGain {level_before:1,level_after:2,location:LocationId(1),..})));
        assert!(events.iter().any(|event|matches!(event,TuningEvent::Episode {location:LocationId(0),start:SimTime(0),end:SimTime(20),end_reason:EpisodeEnd::Completed,..})));
    }
    #[test]
    fn tuning_trace_closes_member_activity_when_a_group_start_replaces_it() {
        let content=crate::tests::fixture();let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);
        let leader=PlayerId(0);let member=PlayerId(1);world.join_party(leader,member).unwrap();world.enable_tuning_trace();
        assert!(world.apply(leader,Turn {acts:Vec::new(),action:Action::Wait {minutes:60}}).action_failure.is_none());
        let old=world.players[member.index()].activity.as_ref().unwrap().id;
        world.time=SimTime(10);world.finish_wait(leader);
        assert!(world.apply(leader,Turn {acts:Vec::new(),action:Action::Wait {minutes:20}}).action_failure.is_none());
        let new=world.players[member.index()].activity.as_ref().unwrap().id;assert_ne!(old,new);
        world.time=SimTime(30);world.complete_episode(leader);let events=world.finish_tuning_trace();
        let rows:Vec<_>=events.iter().filter(|event|matches!(event,TuningEvent::Episode {player,..} if *player==member)).collect();
        assert_eq!(rows.len(),2);
        assert!(matches!(rows[0],TuningEvent::Episode {episode,start:SimTime(0),end:SimTime(10),end_reason:EpisodeEnd::Interrupted,..} if *episode==old));
        assert!(matches!(rows[1],TuningEvent::Episode {episode,start:SimTime(10),end:SimTime(30),end_reason:EpisodeEnd::Completed,..} if *episode==new));
    }
    #[test]
    fn replacing_a_skill_slot_records_the_discarded_proficiency() {
        let content=crate::tests::fixture();let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);
        world.players[0].proficiency.insert(SkillId(0),a2_base::Permille::new(400));world.enable_tuning_trace();
        let report=world.apply(PlayerId(0),Turn {acts:vec![a2_protocol::Act::SetSkillSlot {slot:0,skill:SkillId(1)}],action:Action::Wait {minutes:1}});assert!(report.act_failures.is_empty());
        assert!(world.take_tuning_trace().iter().any(|event|matches!(event,TuningEvent::SkillSlotChanged {player:PlayerId(0),slot:0,before:Some(SkillId(0)),after:SkillId(1),reset_proficiency:Some(400),..})));
        assert_eq!(world.players[0].proficiency[&SkillId(0)].get(),0);
    }
    #[test]
    fn enabling_during_an_activity_and_finishing_capture_marks_only_observed_minutes() {
        let content=crate::tests::fixture();let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);
        assert!(world.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Wait {minutes:60}}).action_failure.is_none());
        world.time=SimTime(20);world.enable_tuning_trace();world.time=SimTime(30);let snapshot=world.snapshot();
        let events=world.finish_tuning_trace();assert_eq!(world.snapshot(),snapshot);assert!(world.players[0].activity.is_some());
        assert!(events.iter().any(|event|matches!(event,TuningEvent::Episode {start:SimTime(0),observed_from:SimTime(20),end:SimTime(30),end_reason:EpisodeEnd::Censored,xp:Some(0),col:Some(0),..})));
    }
}
