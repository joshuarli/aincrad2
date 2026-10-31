//! What waits in a place beyond its creatures: traps noticed or sprung, hidden rooms
//! found by searching, and what chance brings to a group coming in. Where a trap or a
//! room is, is a fact: whoever sees one holds it, can tell it and can sell it, and a
//! trap someone in a group holds to be there is looked for and found.
use crate::tuning_trace::SkillLearningSource;

use crate::receipt::Receipt;
use std::sync::Arc;
use a2_base::fixed::mul_div;
use a2_base::ids::*;
use a2_base::time::MINUTES_PER_DAY;
use a2_base::{Permille,SimTime};
use a2_content::runtime::{ChronicleName,FactName,RelRuleName,SkillName};
use a2_content::{ChanceKind,RoomHolds,TrapDef,TrapKindDef};
use a2_protocol::{Reason,ReasonRef};
use serde::{Deserialize,Serialize};
use crate::bridge::Wounding;
use crate::rng::RngTag;
use a2_content::DrawKind;
use crate::chance::Odds;
use crate::state::*;
use crate::World;

/// Where in an episode a trap's or a lair's fight stands among its encounters: past
/// every encounter an hour's hunting can hold, so the fight a trap brings is its own.
pub(crate) const ALARM_FIGHTS:u16=0x8000;
pub(crate) const LAIR_FIGHTS:u16=0xC000;
/// The most groups one alarm brings: what its place among an episode's fights has room for.
pub const MAX_ALARM_GROUPS:u8=4;

/// A trap as the run has it: until when it is safe after being made so, and how often
/// it has been sprung, spotted and made safe.
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
pub struct TrapState {pub safe_until:SimTime,pub sprung:u16,pub spotted:u16,pub disarmed:u16,pub idol_active:bool}
/// A hidden room as the run has it: who first found it, and whether what it held once is gone.
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
pub struct RoomState {pub found:Option<Opening>,pub emptied:bool}

pub(crate) fn traps(content:&a2_content::Content)->Vec<TrapState> {vec![TrapState::default();content.traps.len()]}
pub(crate) fn rooms(content:&a2_content::Content)->Vec<RoomState> {vec![RoomState::default();content.hidden_rooms.len()]}

impl World {
    fn dungeon_key(&self,name:FactName,subject:u16)->Option<FactKey> {self.content.runtime.fact(name).map(|kind|FactKey {kind,a:u32::from(subject),b:0})}
    /// Whether someone holds that a trap is set, or a room is hidden, where it is.
    pub(crate) fn holds_dungeon(&self,player:PlayerId,name:FactName,subject:u16)->bool {
        let Some(key)=self.dungeon_key(name,subject) else {return false;};
        let beliefs=&self.players[player.index()].beliefs;
        beliefs.binary_search_by_key(&key,|belief|belief.key).is_ok_and(|at|beliefs[at].value==1&&beliefs[at].confidence.get()>=self.content.tuning.assumption_confidence)
    }
    /// What someone has seen with their own eyes of a trap or a room.
    fn learn_dungeon(&mut self,player:PlayerId,name:FactName,subject:u16) {
        if let Some(key)=self.dungeon_key(name,subject) {self.learn(player,Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});}
    }

    /// A group has walked into a wild place: the traps set there, and what chance brings.
    pub(crate) fn walk_into(&mut self,members:&[PlayerId],location:LocationId,episode:EpisodeId) {
        self.meet_traps(members,location,episode,false);
        if self.live_episodes.iter().find(|continuation|continuation.activity.id==episode).is_some_and(|continuation|continuation.traps_pending) {return;}
        self.meet_chance(members,location,episode);
    }
    /// A group has searched a place: its traps looked for and made safe, its rooms found.
    pub(crate) fn search_dungeon(&mut self,members:&[PlayerId],location:LocationId,episode:EpisodeId) {
        self.meet_traps(members,location,episode,true);
        if self.live_episodes.iter().find(|continuation|continuation.activity.id==episode).is_some_and(|continuation|continuation.traps_pending) {return;}
        self.find_rooms(members,location,episode);
    }

    /// Each armed trap of a place, in turn: noticed by the best eye among the group, or
    /// sprung on one of them. Searching, a trap noticed is made safe by whoever has the
    /// hand for it; walking, it is gone round.
    fn meet_traps(&mut self,members:&[PlayerId],location:LocationId,episode:EpisodeId,searching:bool) {
        let content=Arc::clone(&self.content);
        let rules=content.dungeon;
        for trap in content.traps_at(location) {
            if let Some(continuation)=self.live_episodes.iter_mut().find(|continuation|continuation.activity.id==episode) {
                if trap.id.0<continuation.trap_cursor {continue;}
                continuation.trap_cursor=trap.id.0.checked_add(1).expect("trap cursor fits");
            }
            let living=self.living_members(members);
            if living.is_empty() {return;}
            if self.traps[trap.id.index()].safe_until>self.time {continue;}
            let Some(kind)=content.trap_kind(trap.kind) else {continue;};
            // A trap anyone here holds to be there is looked for, and found.
            let known=living.iter().any(|member|self.holds_dungeon(*member,FactName::TrapSet,trap.id.0));
            let eye=living.iter().map(|member|self.reach(*member,SkillName::Searching)).max().expect("someone is living");
            let eye=if living.iter().any(|member|self.players[member.index()].nerve.course.light_until>self.time) {eye.saturating_add(rules.notice_walking)} else {eye};
            let odds=if known {1000} else {(i32::from(eye)+i32::from(if searching {rules.notice_searching} else {rules.notice_walking})-i32::from(trap.difficulty)).clamp(0,1000)};
            let mut rng=self.chance_stream(RngTag::Trap,u64::from(episode.0),u64::from(trap.id.0));
            if !known&&!rng.roll(self,DrawKind::TrapNotice,living[0],Permille::new(odds)) {
                let weights:Vec<_>=living.iter().map(|person|self.chance_weight(DrawKind::TrapTarget,*person,1000,-1000)).collect();
                let mut roll=rng.range(self,DrawKind::TrapTarget,living[0],0,weights.iter().sum());
                let victim=living.iter().zip(weights).find_map(|(person,weight)|if roll<weight {Some(*person)} else {roll-=weight;None}).expect("victim weights cover draw");
                self.spring(trap,kind,victim,&living,location,episode);
                if self.live_episodes.iter_mut().find(|continuation|continuation.activity.id==episode).is_some_and(|continuation|{
                    let pending=usize::from(continuation.next_index)<continuation.encounters.len();continuation.traps_pending=pending;pending
                }) {return;}
                continue;
            }
            // Seeing one is told when it is news to them; a trap they knew of is gone round and nothing is said.
            if !known {
                let state=&mut self.traps[trap.id.index()];state.spotted=state.spotted.saturating_add(1);
                self.record(Receipt::TrapSpotted {spotters:living.iter().copied().collect(),trap:trap.id},location);
                for &member in &living {self.grow_skill(member,SkillName::Searching,rules.practice,SkillLearningSource::TrapSpotted,None);}
            }
            for &member in &living {self.learn_dungeon(member,FactName::TrapSet,trap.id.0);}
            if !searching||kind.disarm==0 {continue;}
            let hand=living.iter().copied().max_by_key(|member|(self.reach(*member,SkillName::Searching),std::cmp::Reverse(*member))).expect("someone is living");
            if self.reach(hand,SkillName::Searching)<kind.disarm {continue;}
            let state=&mut self.traps[trap.id.index()];
            state.safe_until=self.time.plus_minutes(rules.rearm_minutes);state.disarmed=state.disarmed.saturating_add(1);
            self.traps[trap.id.index()].idol_active=false;
            self.record(Receipt::TrapDisarmed {disarmer:hand,trap:trap.id},location);
            self.grow_skill(hand,SkillName::Searching,rules.practice,SkillLearningSource::TrapDisarmed,None);
        }
    }

    /// A trap goes off under `victim`: what its kind does, and everyone there now knows it is there.
    fn spring(&mut self,trap:&TrapDef,kind:&TrapKindDef,victim:PlayerId,members:&[PlayerId],location:LocationId,episode:EpisodeId) {
        let state=&mut self.traps[trap.id.index()];state.sprung=state.sprung.saturating_add(1);
        let sprung=self.record(Receipt::TrapSprung {victim,trap:trap.id},location);
        for &member in members {self.learn_dungeon(member,FactName::TrapSet,trap.id.0);}
        self.trap_nerve(victim,members,trap,location);
        let player=&mut self.players[victim.index()];
        let harm=u32::try_from(mul_div(i64::from(player.body.hp_max),i64::from(kind.harm),1000)).expect("harm fits").min(player.body.hp);
        player.body.hp-=harm;player.episode_damage=player.episode_damage.saturating_add(harm);
        player.body.fatigue=player.body.fatigue.saturating_add(kind.fatigue).min(1000);
        self.expedition_harm(victim,harm);
        if self.players[victim.index()].body.hp==0 {
            let heirs:Vec<PlayerId>=members.iter().copied().filter(|member|*member!=victim).collect();
            let outing=self.players[victim.index()].expedition;
            self.die(victim,location,members,&heirs,&[Reason {reference:ReasonRef::Event(sprung),weight:1000}],DeathCause::Trap);
            // No fight is waiting to be logged: the outing can be judged over now.
            if let Some(outing)=outing {self.expedition_settle(outing);}
            return;
        }
        if let Some(condition)=kind.condition {self.apply_condition(victim,condition,1);}
        if let Some((part,wound))=self.links.trap_wounds.get(trap.kind as usize).copied().flatten() {self.trap_wound(victim,location,part,wound,sprung);}
        // An alarm brings the place's creatures down on everyone there.
        let Some(table)=self.content.locations[location.index()].encounter_table else {return;};
        let mut groups=self.content.encounter_tables[table.index()].groups.clone();
        let greatest=groups.iter().map(|group|i64::from(self.content.monsters[group.monster.index()].level)*i64::from(group.count)).max().unwrap_or(1);
        for group in &mut groups {let danger=i64::from(self.content.monsters[group.monster.index()].level)*i64::from(group.count);let merit=-i32::try_from(a2_base::fixed::mul_div(danger,1000,greatest)).expect("relative danger fits");group.weight=u16::try_from(self.chance_weight(DrawKind::TrapEncounter,members[0],u32::from(group.weight),merit)).expect("encounter weight fits");}
        let weight:u32=groups.iter().map(|group|u32::from(group.weight)).sum();
        if weight==0 {return;}
        let mut rng=self.chance_stream(RngTag::Trap,u64::from(episode.0),u64::from(trap.id.0)|1<<32);
        for extra in 0..kind.brings.min(MAX_ALARM_GROUPS) {
            let living=self.living_members(members);
            if living.is_empty()||self.pending_battle.is_some() {return;}
            let roll=rng.range(self,DrawKind::TrapEncounter,living[0],0,weight);let mut cumulative=0;
            let group=groups.iter().find(|group|{cumulative+=u32::from(group.weight);roll<cumulative}).expect("weighted group");
            let index=ALARM_FIGHTS|(trap.id.0&0x0fff)<<2|u16::from(extra);
            self.combat(&living,location,group.monster,group.count,episode,index,Some(sprung));
        }
    }

    /// The wound a trap leaves: an ordinary wound, open and undressed, that mends as any does.
    fn trap_wound(&mut self,victim:PlayerId,location:LocationId,part:u8,wound:u8,sprung:EventId) {
        let (pack,bridge)=(&self.battle,self.bridge());
        let def=&pack.wounds[usize::from(wound)];
        let days=if def.needs_treatment {mul_div(i64::from(def.heal_days),i64::from(bridge.untreated_heal),1000)} else {i64::from(def.heal_days)};
        let mends=(!def.permanent).then(||self.time.plus_minutes(u32::try_from(days).expect("heal days fit").checked_mul(MINUTES_PER_DAY).expect("healing duration overflows simulation time")));
        let mut made=Wounding::fresh(part,Some(wound),def.severity,def.permanent,false,self.time,mends);
        made.origin=Some(crate::bridge::WoundOrigin {source:crate::bridge::WorldDamageSource::Environment,episode:self.players[victim.index()].activity.as_ref().map_or(EpisodeId(self.next_episode),|activity|activity.id),index:0});
        self.open_wound(&mut made,self.foul_at(location,0),0);
        made.dealt_in=Some(sprung);
        let lasting=made.lasting(&self.battle);
        self.add_wounding(victim,made);
        if lasting {self.record_with_causes(Receipt::LastingInjury {injured:victim,injury:made.chronicle_value()},location,Some(Vec::new()),vec![crate::receipt::event_reason(sprung)],None);}
        // A trap cannot erase active impairment or earlier injury history.
    }

    /// Each hidden room off a place, in turn: found against its difficulty as a hidden way
    /// is, by the best searcher of the group, and found at once by anyone who holds it to
    /// be there. What it holds is theirs: a cache once, a rest every time, a lair until it is cleared.
    fn find_rooms(&mut self,members:&[PlayerId],location:LocationId,episode:EpisodeId) {
        let content=Arc::clone(&self.content);
        let rules=content.dungeon;
        for room in content.rooms_at(location) {
            if let Some(continuation)=self.live_episodes.iter_mut().find(|continuation|continuation.activity.id==episode) {
                if room.id.0<continuation.room_cursor {continue;}
                continuation.room_cursor=room.id.0.checked_add(1).expect("room cursor fits");
            }
            let living=self.living_members(members);
            if living.is_empty()||self.pending_battle.is_some() {return;}
            let finder=living.iter().copied().max_by_key(|member|(self.reach(*member,SkillName::Searching),std::cmp::Reverse(*member))).expect("someone is living");
            let known=living.iter().any(|member|self.holds_dungeon(*member,FactName::HiddenRoom,room.id.0));
            let odds=if known {1000} else {(i32::from(self.reach(finder,SkillName::Searching))+1000-i32::from(room.difficulty)).clamp(0,1000)};
            if !self.chance(DrawKind::HiddenRoom,finder,u64::from(finder.0),u64::from(episode.0)<<16|u64::from(room.id.0),Odds::roll(Permille::new(odds))).happened() {continue;}
            // Told when it is news to one of them, not each time they walk back into it.
            let room_event=if living.iter().any(|member|!self.holds_dungeon(*member,FactName::HiddenRoom,room.id.0)) {
                if self.rooms[room.id.index()].found.is_none() {self.rooms[room.id.index()].found=Some(Opening {at:self.time,by:Some(finder)});}
                let event=self.record(Receipt::RoomFound {discoverers:living.iter().copied().collect(),room:room.id},location);
                for &member in &living {self.learn_dungeon(member,FactName::HiddenRoom,room.id.0);}
                self.grow_skill(finder,SkillName::Searching,rules.practice,SkillLearningSource::HiddenRoom,None);
                Some(event)
            }else{self.chronicle.iter().rev().find(|event|self.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::RoomFound)&&event.location==location&&event.value==i32::from(room.id.0)).map(|event|event.id)};
            match room.holds {
                RoomHolds::Quiet=>{},
                RoomHolds::Nothing=>{},
                RoomHolds::Cache {col,item}=>if !self.rooms[room.id.index()].emptied {
                    self.rooms[room.id.index()].emptied=true;
                    self.share_col(&living,col);
                    if let Some(item)=item {self.combat_drop(&living,location,item,None);}
                },
                RoomHolds::Rest=>{
                    for &member in &living {
                        let body=&mut self.players[member.index()].body;
                        let back=u32::try_from(mul_div(i64::from(body.hp_max),i64::from(rules.rest_heals),1000)).expect("rest fits");
                        body.hp=body.hp.saturating_add(back).min(body.hp_max);body.fatigue=body.fatigue.saturating_sub(rules.rest_eases);
                    }
                    self.record(Receipt::RoomRested {resters:living.iter().copied().collect(),room:room.id},location);
                },
                RoomHolds::Lair {monster,count}=>if !self.rooms[room.id.index()].emptied {
                    let fought=self.combat(&living,location,monster,count,episode,LAIR_FIGHTS|room.id.0&0x3fff,room_event);
                    if fought.won {self.rooms[room.id.index()].emptied=true;}
                    if self.live_encounters {if let Some(continuation)=self.live_episodes.iter_mut().find(|continuation|continuation.activity.id==episode) {continuation.rooms_pending=true;}return;}
                },
            }
        }
    }

    pub(crate) fn resume_live_room_search(&mut self,episode:EpisodeId) {
        let Some(continuation)=self.live_episodes.iter_mut().find(|continuation|continuation.activity.id==episode) else {return;};
        if !continuation.rooms_pending {return;}
        continuation.rooms_pending=false;
        if continuation.retreated {return;}
        let members=continuation.members.clone();let location=continuation.destination;
        self.find_rooms(&members,location,episode);
    }

    pub(crate) fn resume_live_traps(&mut self,episode:EpisodeId) {
        let Some(continuation)=self.live_episodes.iter_mut().find(|continuation|continuation.activity.id==episode) else {return;};
        if !continuation.traps_pending||usize::from(continuation.next_index)<continuation.encounters.len() {return;}
        continuation.traps_pending=false;
        if continuation.retreated {return;}
        let searching=matches!(continuation.activity.action,a2_protocol::Action::Explore);
        let members=continuation.members.clone();let location=continuation.destination;
        if searching {self.search_dungeon(&members,location,episode);} else {self.walk_into(&members,location,episode);}
    }

    /// Col found by a group, shared among them: the first takes what does not divide.
    fn share_col(&mut self,living:&[PlayerId],col:u32) {
        let heads=u32::try_from(living.len()).expect("a group fits");
        if heads==0||col==0 {return;}
        let each=col/heads;
        for (place,&member) in living.iter().enumerate() {
            let share=each+if place==0 {col-each*heads} else {0};
            self.players[member.index()].wallet=self.players[member.index()].wallet.checked_add(share).expect("wallet fits");self.money_sources+=u64::from(share);self.ledger.money_source(crate::ledger::MoneySource::Chest,u64::from(share));self.note_group_earnings(member,share);
            self.expedition_takings(member,share);
        }
    }

    /// What chance brings to a group coming into a place: at most one thing, the first of
    /// those the place lists whose odds come up.
    fn meet_chance(&mut self,members:&[PlayerId],location:LocationId,episode:EpisodeId) {
        let content=Arc::clone(&self.content);
        for place in content.chance_places.iter().filter(|place|place.location==location) {
            let Some(def)=content.chance(place.kind) else {continue;};
            let living=self.living_members(members);
            if living.is_empty() {return;}
            if !self.chance(match def.kind {ChanceKind::Spring=>DrawKind::Spring,ChanceKind::Cache=>DrawKind::Cache,ChanceKind::Collapse=>DrawKind::Collapse,ChanceKind::Flooded=>DrawKind::Flooded,ChanceKind::Stranger=>DrawKind::Stranger,ChanceKind::Meeting=>DrawKind::Meeting},living[0],u64::from(episode.0),u64::from(location.0)<<8|def.kind as u64,Odds::roll(Permille::new(i32::from(place.odds.min(1000))))).happened() {continue;}
            let amount=i32::try_from(def.amount).unwrap_or(i32::MAX);
            match def.kind {
                ChanceKind::Spring=>{
                    for &member in &living {let body=&mut self.players[member.index()].body;let back=u32::try_from(mul_div(i64::from(body.hp_max),i64::from(def.amount.min(1000)),1000)).expect("a share fits");body.hp=body.hp.saturating_add(back).min(body.hp_max);}
                    self.record(Receipt::ChanceSpring {drinkers:(living).into_iter().collect(),healing:amount},location);
                },
                ChanceKind::Collapse=>{
                    for &member in &living {let body=&mut self.players[member.index()].body;body.fatigue=body.fatigue.saturating_add(u16::try_from(def.amount.min(1000)).expect("clamped")).min(1000);}
                    self.record(Receipt::ChanceCollapse {diggers:(living).into_iter().collect(),fatigue:amount},location);
                },
                ChanceKind::Flooded=>{
                    for &member in &living {let body=&mut self.players[member.index()].body;body.fatigue=body.fatigue.saturating_add(u16::try_from(def.amount.min(1000)).expect("clamped")).min(1000);}
                    self.record(Receipt::ChanceCollapse {diggers:(living).into_iter().collect(),fatigue:amount},location);
                },
                ChanceKind::Cache=>{self.share_col(&living,def.amount);self.record(Receipt::ChanceCache {finders:(living).into_iter().collect(),col:amount},location);},
                // A hurt party met on the way: someone here who has given a slot to first aid sees to
                // them and is thanked; a group with nobody who can passes by with nothing to give.
                ChanceKind::Stranger=>match living.iter().copied().filter(|member|self.has_skill(*member,SkillName::FirstAid)).max_by_key(|member|(self.skill(*member,SkillName::FirstAid),std::cmp::Reverse(*member))) {
                    Some(medic)=>{
                        self.share_col(&living,def.amount);self.grow_skill(medic,SkillName::FirstAid,content.dungeon.practice,SkillLearningSource::DungeonAid,Some(0));
                        let mut told=vec![medic];told.extend(living.iter().copied().filter(|member|*member!=medic));
                        self.record(Receipt::ChanceStranger {travelers:(told).into_iter().collect(),reward:amount},location);
                    },
                    None=>{self.record(Receipt::ChanceStranger {travelers:(living).into_iter().collect(),reward:0},location);},
                },
                // Another group standing in the same place: each tells the other what it holds of the place's traps and rooms.
                ChanceKind::Meeting=>{
                    let met:Vec<PlayerId>=self.players_at(location).iter().map(|present|&self.players[present.index()]).filter(|player|player.is_alive()&&player.body.location==location&&!living.contains(&player.id)).map(|player|player.id).collect();
                    let Some(&other)=met.first() else {continue;};
                    let traps:Vec<u16>=content.traps_at(location).map(|trap|trap.id.0).collect();let rooms:Vec<u16>=content.rooms_at(location).map(|room|room.id.0).collect();
                    let mut passed=0;
                    for (name,subjects) in [(FactName::TrapSet,&traps),(FactName::HiddenRoom,&rooms)] {for &subject in subjects {
                        let Some(key)=self.dungeon_key(name,subject) else {continue;};
                        for (tellers,hearers) in [(&living,&met),(&met,&living)] {
                            let Some(&teller)=tellers.iter().find(|member|self.holds_dungeon(**member,name,subject)) else {continue;};
                            let belief=self.players[teller.index()].beliefs.iter().find(|belief|belief.key==key).expect("held").clone();
                            for &hearer in hearers.iter().filter(|member|!self.holds_dungeon(**member,name,subject)).collect::<Vec<_>>() {self.tell_fact(teller,hearer,belief.clone());passed+=1;}
                        }
                    }}
                    let event=self.record(Receipt::ChanceMeeting {traveler:living[0],stranger:other,facts_told:passed},location);
                    if self.content.runtime.rel_rule(RelRuleName::Conversation).is_some() {self.relation_effect(living[0],other,RelRuleName::Conversation,event,None);self.relation_effect(other,living[0],RelRuleName::Conversation,event,None);}
                },
            }
            return;
        }
    }

    pub(crate) fn validate_dungeon(&self)->Result<(),String> {
        if self.traps.len()!=self.content.traps.len()||self.rooms.len()!=self.content.hidden_rooms.len() {return Err("trap or hidden room table does not match the pack".into());}
        if self.rooms.iter().any(|room|room.found.is_some_and(|found|found.at>self.time||found.by.is_some_and(|by|by.index()>=self.players.len()))) {return Err("hidden room state violated".into());}
        Ok(())
    }
}

#[cfg(test)]
mod tests;
