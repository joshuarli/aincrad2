//! Opt-in native measurements, kept outside snapshots and causal state.

use std::collections::{BTreeMap,BTreeSet};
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
pub enum SkillLearningSource { Combat, CombatAid, Treatment, Remedy, TrapSpotted, TrapDisarmed, HiddenRoom, DungeonAid, HuntingSearch, Exploration, Fishing, Foraging, Crafting, Repair, Tempering, Pastime, Stalking, Gardening, Apprenticeship, Settled }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum EpisodeEnd { Completed, Interrupted, Death, Censored }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum EncounterOutcome { Active, Downed, Fled, Dead, Surrendered }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum SupportKind { Made, Sold, Mended, Cooked, Healed, Told }

/// Where a serving that was eaten came into the eater's pantry, as far as the trace saw it.
/// `Cooked` names the maker and whether it changed hands in a paid exchange; a serving
/// the trace cannot follow back (carried in when capture began, or given without a maker
/// on record) is `Unknown`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum EatenFrom { Bought, Cooked { by:PlayerId, traded:bool }, Birth, Dropped, Found, Quest, Unknown }

/// What made someone ill: a double taken for its harmless twin, a raw thing that carries a hazard,
/// or a step of preparation that went wrong in a cook's hands.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum HarmCause { Double, Raw, Slip }

/// What col paid out of the world for the means of food, rather than for food itself, was for:
/// a station's hours spent cooking (a kitchen, a campfire or a curing rack, whoever lets it)
/// or a street stall's pitch for a day.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum FoodFee { Kitchen, Pitch }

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
    /// A serving of food, an ingredient or a drink eaten or drunk, with where it came from. Measurement
    /// only: it records the source at the moment of eating and keeps nothing on the lots.
    Eaten { time:SimTime, player:PlayerId, location:LocationId, item:ItemKindId, grade:u8, qty:u16, from:EatenFrom },
    /// Someone made ill by what they ate or cooked: a double taken for its harmless twin, a raw thing that
    /// carries a hazard, or a step of preparation gone wrong. `knew` is whether they held the harm as
    /// knowledge when it came. Measurement only.
    Harmed { time:SimTime, player:PlayerId, item:ItemKindId, cause:HarmCause, knew:bool },
    SkillLost { time:SimTime, player:PlayerId, skill:SkillId, before:u16, cause:EventId },
    NerveState { time:SimTime, player:PlayerId, stress:u16, band:u8, actor_level:u8, alive:bool },
    DecisionMade { time:SimTime, player:PlayerId, any_bindable_step:bool },
    WaitingState { time:SimTime, player:PlayerId, episode:Option<EpisodeId>, waiting:bool, any_bindable_step:bool },
    SleepingState { time:SimTime, player:PlayerId, sleeping:bool },
    Slept { time:SimTime, player:PlayerId, location:LocationId, bed:bool },
    SupportUsed { time:SimTime, provider:PlayerId, recipient:PlayerId, source_event:Option<EventId>, provider_action_at:SimTime, kind:SupportKind },
    /// A serving sold at a counter and eaten or drunk there, at the price paid. Measurement only.
    Served { time:SimTime, keeper:PlayerId, diner:PlayerId, location:LocationId, item:ItemKindId, grade:u8, price:u32, counter:a2_protocol::CounterKind, mixed:bool },
    /// A tavern's bed let for the night, the price going to its keeper. `home` is the guest's own
    /// home's town, if they have one. Measurement only.
    RoomLet { time:SimTime, keeper:PlayerId, guest:PlayerId, location:LocationId, fee:u32, home:Option<LocationId> },
    /// Col a person paid out of the world for the means of food: the station hours of a dish or
    /// food that keeps, or a stall's pitch. Shop makings are the ledger's food sink. Measurement only.
    FoodFee { time:SimTime, player:PlayerId, col:u32, fee:FoodFee },
}

impl TuningEvent {
    pub fn time(&self)->SimTime {match self {
        Self::Episode {end,..}=>*end,Self::EpisodeStarted {observed_from,..}=>*observed_from,
        Self::SkillGain {time,..}|Self::SkillSlotChanged {time,..}|Self::XpGain {time,..}|Self::Encounter {time,..}|Self::Consumed {time,..}|Self::Eaten {time,..}|Self::Harmed {time,..}|Self::SkillLost {time,..}|Self::NerveState {time,..}|Self::DecisionMade {time,..}|Self::WaitingState {time,..}|Self::SleepingState {time,..}|Self::Slept {time,..}|Self::SupportUsed {time,..}|Self::Served {time,..}|Self::RoomLet {time,..}|Self::FoodFee {time,..}=>*time,
    }}
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct OpenEpisode { activity:Activity, location:LocationId, observed_from:SimTime, xp:u64, col:u32 }

// The clock cannot distinguish attaching after an instant fare was paid from
// observing the activity's start. Only an observed start includes that payment.
enum EpisodeCapture { Existing, Started }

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
pub(crate) struct TraceBuffer { events:Vec<TuningEvent>, open:BTreeMap<PlayerId,OpenEpisode>, nerve:BTreeMap<PlayerId,(u16,u8,u8,bool)>, bindable:BTreeMap<PlayerId,bool>, waiting:BTreeMap<PlayerId,(Option<EpisodeId>,bool,bool)>, sleeping:BTreeMap<PlayerId,bool>, item_support:BTreeMap<ItemId,Vec<SupportOrigin>>, goods:BTreeMap<(PlayerId,TraceGood),Vec<SupportCount>>, removed:BTreeMap<(PlayerId,TraceGood),Vec<SupportCount>>, stored:BTreeMap<(TraceStore,PlayerId,TraceGood),Vec<SupportCount>>, lessons:BTreeMap<(PlayerId,RecipeId),SupportOrigin>, used:BTreeSet<(PlayerId,PlayerId,Option<EventId>,SimTime,u8)> }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct SupportOrigin { provider:PlayerId, source_event:Option<EventId>, at:SimTime, kind:SupportKind }

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum TraceGood { Items(ItemKindId), Graded(ItemKindId,u8), Stock(a2_base::Stock), Parts(a2_base::Part) }
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum TraceStore { Home(DwellingId), Group(GroupId), Estate(DwellingId) }
#[derive(Clone, PartialEq, Eq, Debug)]
struct SupportCount { qty:u16, origins:Vec<SupportOrigin>, source:Option<crate::ledger::Source> }
fn support_cut(rows:&mut Vec<SupportCount>,qty:u16)->Vec<SupportCount> {
    let mut remaining=qty;let mut cut=Vec::new();
    for row in rows.iter_mut() {let taken=row.qty.min(remaining);remaining-=taken;row.qty-=taken;if taken>0 {cut.push(SupportCount {qty:taken,origins:row.origins.clone(),source:row.source});}if remaining==0 {break;}}
    rows.retain(|row|row.qty>0);cut
}

impl TraceBuffer {
    /// What the giver's taking of `qty` said of where it came from replaces the unfollowed rows
    /// its arrival added to the taker; a sale adds itself to each origin.
    fn hand_rows(&mut self,from:PlayerId,to:PlayerId,key:TraceGood,qty:u16,sale:Option<SupportOrigin>) {
        let mut cut=self.removed.get_mut(&(from,key)).map_or_else(Vec::new,|rows|support_cut(rows,qty));let followed:u16=cut.iter().map(|row|row.qty).sum();
        if followed<qty {cut.push(SupportCount {qty:qty-followed,origins:Vec::new(),source:None});}
        let held=self.goods.entry((to,key)).or_default();let mut replace=qty;
        for row in held.iter_mut().rev() {let taken=row.qty.min(replace);row.qty-=taken;replace-=taken;if replace==0 {break;}}
        held.retain(|row|row.qty>0);
        if let Some(sale)=sale {for row in &mut cut {row.origins.push(sale);}}
        held.extend(cut);
    }
    pub(crate) fn state_bytes(&self)->u64 {
        use crate::memory::{tree_backing,tree_set_backing};
        let inline=std::mem::size_of::<TuningTrace>();
        let events=self.events.capacity()*std::mem::size_of::<TuningEvent>();
        // Charge the same conservative nodes as other resident state, including
        // a possibly retained empty root rather than a full node for each entry.
        let open=tree_backing(&self.open);
        let caches=tree_backing(&self.nerve)+tree_backing(&self.bindable)+tree_backing(&self.waiting)+tree_backing(&self.sleeping)+tree_backing(&self.item_support)+tree_backing(&self.goods)+tree_backing(&self.removed)+tree_backing(&self.stored)+tree_backing(&self.lessons)+tree_set_backing(&self.used);
        let provenance=self.item_support.values().map(|rows|rows.capacity()*std::mem::size_of::<SupportOrigin>()).sum::<usize>()+self.goods.values().chain(self.removed.values()).chain(self.stored.values()).map(|rows|rows.capacity()*std::mem::size_of::<SupportCount>()+rows.iter().map(|row|row.origins.capacity()*std::mem::size_of::<SupportOrigin>()).sum::<usize>()).sum::<usize>();
        let nested:usize=self.events.iter().map(|event|match event {
            TuningEvent::Encounter {new_wounds,..}=>new_wounds.capacity()*std::mem::size_of::<WoundTrace>(),
            TuningEvent::Consumed {conditions,lots,conditions_before,conditions_after,..}=>conditions.capacity()*std::mem::size_of::<(ConditionId,u8)>()+lots.capacity()*std::mem::size_of::<(LotId,u16)>()+(conditions_before.capacity()+conditions_after.capacity())*std::mem::size_of::<(ConditionId,u8,SimTime)>(),
            TuningEvent::Episode {action,..}|TuningEvent::EpisodeStarted {action,..}=>action_bytes(action),_=>0,
        }).sum::<usize>()+self.open.values().map(|row|action_bytes(&row.activity.action)+row.activity.attribution.wrong_belief_causes.capacity()*std::mem::size_of::<EventId>()).sum::<usize>();
        u64::try_from(inline+std::mem::size_of::<Self>()+events+nested+provenance).expect("trace allocation fits")+open+caches
    }
}
fn action_bytes(action:&Action)->usize {match action {Action::WriteGuide {facts}=>facts.capacity()*std::mem::size_of::<a2_protocol::FactRef>(),_=>0}}
fn trace_good(good:&a2_protocol::Good)->Option<(TraceGood,u16)> {Some(match good {
    a2_protocol::Good::Items {kind,qty}=>(TraceGood::Items(*kind),*qty),a2_protocol::Good::Graded {kind,grade,qty}=>(TraceGood::Graded(*kind,*grade),*qty),
    a2_protocol::Good::Stock {stock,amount}=>(TraceGood::Stock(*stock),*amount),a2_protocol::Good::Parts {part,qty}=>(TraceGood::Parts(*part),u16::from(*qty)),_=>return None,
})}

pub(crate) struct BenefitBefore { hp:u32, fatigue:u16, stress:u16, conditions:Vec<(ConditionId,u8,SimTime)> }
impl Drop for BenefitBefore {fn drop(&mut self) {observer(||drop(std::mem::take(&mut self.conditions)));}}

impl World {
    /// Capture serial measurements from this timestamp; existing activity is partially observed.
    /// Returns an error for barrier mode or an already enabled trace.
    pub fn enable_tuning_trace(&mut self)->Result<(),String> {
        if self.barrier_enabled() {return Err("barrier mode does not keep tuning traces".into());}
        if self.tuning_trace.is_some() {return Err("tuning trace is already enabled".into());}
        observer(|| {
        self.tuning_trace=TuningTrace::enabled();
        for raw in 0..self.players.len() {let player=PlayerId(u32::try_from(raw).expect("player fits"));
        let p=&self.players[raw];let goods:Vec<_>=p.inventory.iter().map(|(&kind,&qty)|(TraceGood::Items(kind),qty)).chain(p.larder.pantry.iter().map(|row|(TraceGood::Graded(row.kind,row.grade),row.qty))).chain(a2_base::Stock::ALL.iter().map(|&stock|(TraceGood::Stock(stock),p.making.stocks[stock.index()]))).chain(a2_base::Part::ALL.iter().map(|&part|(TraceGood::Parts(part),u16::from(p.making.parts[part.index()])))).filter(|(_,qty)|*qty>0).collect();
        for (good,qty) in goods {self.tuning_good_added(player,good,qty,Some(crate::ledger::Source::Birth));}
        self.tuning_nerve_state(player);if self.players[raw].activity.as_ref().is_some_and(|a|matches!(a.action,Action::Wait {..})) {let bindable=crate::agent::has_bindable_method_view(&self.observe_view_minding(player,self.players[raw].mind.status()),&self.content);self.tuning_trace.as_mut().expect("trace enabled").bindable.insert(player,bindable);}self.tuning_activity_state(player);self.capture_tuning_episode(player,EpisodeCapture::Existing);}
        });
        Ok(())
    }
    /// Drain completed measurements while preserving observed starts of activities still in progress.
    pub fn take_tuning_trace(&mut self)->Vec<TuningEvent> {observer(|| {
        std::mem::take(&mut self.tuning_trace.as_mut().expect("tuning trace is not enabled").events)
    })}
    /// Close the observed portions of unfinished activity at the run horizon without completing simulation work.
    pub fn finish_tuning_trace(&mut self)->Vec<TuningEvent> {observer(|| {
        assert!(self.tuning_trace.is_some(),"tuning trace is not enabled");
        for raw in 0..self.players.len() {let player=PlayerId(u32::try_from(raw).expect("player fits"));if let Some(activity)=self.players[raw].activity.clone() {self.tuning_episode_ended(player,&activity,EpisodeEnd::Censored);}}
        assert!(self.tuning_trace.as_ref().expect("trace enabled").open.is_empty(),"every observed activity must close or remain active at capture end");
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        let events=self.take_tuning_trace();self.tuning_trace=Default::default();events
    })}
    pub(crate) fn tuning_harmed(&mut self,player:PlayerId,item:ItemKindId,cause:HarmCause,knew:bool) {observer(|| {if self.tuning_trace.is_some() {let time=self.time;self.tuning_event(TuningEvent::Harmed {time,player,item,cause,knew});}})}
    pub(crate) fn tuning_room_let(&mut self,keeper:PlayerId,guest:PlayerId,fee:u32) {observer(|| {if self.tuning_trace.is_some() {let (time,location)=(self.time,self.players[guest.index()].body.location);let home=self.players[guest.index()].home.dwelling.map(|dwelling|self.dwelling_place(dwelling));self.tuning_event(TuningEvent::RoomLet {time,keeper,guest,location,fee,home});}})}
    pub(crate) fn tuning_event(&mut self,event:TuningEvent) {observer(|| {if let Some(trace)=self.tuning_trace.as_mut() {trace.events.push(event);}})}
    pub(crate) fn tuning_nerve_state(&mut self,player:PlayerId) {observer(|| {
        if self.tuning_trace.is_none() {return;}
        let p=&self.players[player.index()];let state=(p.nerve.stress,self.nerve_level(player),p.body.level,p.is_alive());
        let trace=self.tuning_trace.as_mut().expect("trace enabled");
        if trace.nerve.insert(player,state)==Some(state) {return;}
        let (stress,band,actor_level,alive)=state;
        trace.events.push(TuningEvent::NerveState {time:self.time,player,stress,band,actor_level,alive});
    })}
    pub(crate) fn tuning_decision_made(&mut self,player:PlayerId,any_bindable_step:bool) {observer(|| {
        if let Some(trace)=self.tuning_trace.as_mut() {trace.bindable.insert(player,any_bindable_step);trace.events.push(TuningEvent::DecisionMade {time:self.time,player,any_bindable_step});}
        self.tuning_activity_state(player);
    })}
    pub(crate) fn tuning_activity_state(&mut self,player:PlayerId) {observer(|| {
        if self.tuning_trace.is_none() {return;}
        let p=&self.players[player.index()];let activity=p.activity.as_ref().filter(|_|p.is_alive());
        let sleeping=activity.is_some_and(|activity|matches!(activity.action,Action::Rest {..}|Action::RestToHeal {..}));
        let episode=activity.map(|activity|activity.id);let waiting=activity.is_some_and(|activity|matches!(activity.action,Action::Wait {..}));
        let trace=self.tuning_trace.as_mut().expect("trace enabled");let any_bindable_step=trace.bindable.get(&player).copied().unwrap_or(false);
        let state=(episode,waiting,any_bindable_step);
        if trace.waiting.insert(player,state)!=Some(state) {trace.events.push(TuningEvent::WaitingState {time:self.time,player,episode,waiting,any_bindable_step});}
        if trace.sleeping.insert(player,sleeping)!=Some(sleeping) {trace.events.push(TuningEvent::SleepingState {time:self.time,player,sleeping});}
    })}
    pub(crate) fn tuning_support_used(&mut self,provider:PlayerId,recipient:PlayerId,source_event:Option<EventId>,provider_action_at:SimTime,kind:SupportKind) {
        observer(|| {if provider==recipient {return;}let Some(trace)=self.tuning_trace.as_mut() else {return;};if trace.used.insert((provider,recipient,source_event,provider_action_at,kind as u8)) {trace.events.push(TuningEvent::SupportUsed {time:self.time,provider,recipient,source_event,provider_action_at,kind});}})
    }
    pub(crate) fn tuning_slept(&mut self,player:PlayerId,bed:bool) {
        if self.tuning_trace.is_some() {self.tuning_event(TuningEvent::Slept {time:self.time,player,location:self.players[player.index()].body.location,bed});}
    }
    pub(crate) fn tuning_good_added(&mut self,player:PlayerId,good:TraceGood,qty:u16,source:Option<crate::ledger::Source>) {observer(|| {
        let Some(trace)=self.tuning_trace.as_mut() else {return;};
        let origins=if source==Some(crate::ledger::Source::Made) {vec![SupportOrigin {provider:player,source_event:None,at:self.time,kind:if matches!(good,TraceGood::Graded(kind,_) if self.content.items[kind.index()].kind==a2_content::ItemKind::Food) {SupportKind::Cooked}else{SupportKind::Made}}]}else{Vec::new()};
        trace.goods.entry((player,good)).or_default().push(SupportCount {qty,origins,source});
    })}
    pub(crate) fn tuning_good_removed(&mut self,player:PlayerId,good:TraceGood,qty:u16,loss:Option<crate::ledger::Loss>) {observer(|| {
        if self.tuning_trace.is_none() {return;}
        let location=self.players[player.index()].body.location;
        let trace=self.tuning_trace.as_mut().expect("trace enabled");
        let mut remaining=qty;let mut cut=Vec::new();
        if let Some(held)=trace.goods.get_mut(&(player,good)) {
            for row in held.iter_mut() {if remaining==0 {break;}let taken=row.qty.min(remaining);remaining-=taken;row.qty-=taken;if taken>0 {cut.push(SupportCount {qty:taken,origins:row.origins.clone(),source:row.source});}}
            held.retain(|row|row.qty>0);
        }
        if loss==Some(crate::ledger::Loss::Eaten)&&let TraceGood::Graded(item,grade)=good {
            // What the trace could not follow is still eaten; it is counted as unknown, not left out.
            if remaining>0 {cut.push(SupportCount {qty:remaining,origins:Vec::new(),source:None});}
            for row in &cut {
                let made=row.origins.iter().find(|origin|matches!(origin.kind,SupportKind::Cooked|SupportKind::Made));
                let from=if row.source==Some(crate::ledger::Source::Bought) {EatenFrom::Bought}
                    else if let Some(made)=made {EatenFrom::Cooked {by:made.provider,traded:row.origins.iter().any(|origin|origin.kind==SupportKind::Sold)}}
                    else {match row.source {Some(crate::ledger::Source::Birth)=>EatenFrom::Birth,Some(crate::ledger::Source::Dropped)=>EatenFrom::Dropped,Some(crate::ledger::Source::Found)=>EatenFrom::Found,Some(crate::ledger::Source::Quest)=>EatenFrom::Quest,_=>EatenFrom::Unknown}};
                trace.events.push(TuningEvent::Eaten {time:self.time,player,location,item,grade,qty:row.qty,from});
            }
        }
        match loss {
            Some(crate::ledger::Loss::Eaten|crate::ledger::Loss::Used|crate::ledger::Loss::Recipe|crate::ledger::Loss::ConvertedToStock|crate::ledger::Loss::ConvertedToParts|crate::ledger::Loss::Quest)=>for row in cut {for origin in row.origins {if origin.provider!=player&&trace.used.insert((origin.provider,player,origin.source_event,origin.at,origin.kind as u8)) {trace.events.push(TuningEvent::SupportUsed {time:self.time,provider:origin.provider,recipient:player,source_event:origin.source_event,provider_action_at:origin.at,kind:origin.kind});}}},
            None=>trace.removed.entry((player,good)).or_default().extend(cut),
            _=>{},
        }
    })}
    pub(crate) fn tuning_bundle_received(&mut self,from:PlayerId,to:PlayerId,bundle:&a2_protocol::Bundle,under:CommitmentId) {observer(|| {
        if self.tuning_trace.is_none() {return;}
        let paid=match &self.standing.commitments.get(under.index()).expect("commitment ID is valid").proposal {a2_protocol::Proposal::Exchange {give,want,..}=>give.goods.iter().chain(&want.goods).any(|good|matches!(good,a2_protocol::Good::Col {amount} if *amount>0)),_=>false};
        let source_event=self.standing.commitments.get(under.index()).expect("commitment ID is valid").receipt;
        let sale=SupportOrigin {provider:from,source_event,at:self.time,kind:SupportKind::Sold};
        let trace=self.tuning_trace.as_mut().expect("trace enabled");
        for good in &bundle.goods {
            let (key,qty)=match good {
                a2_protocol::Good::Items {kind,qty}=>(TraceGood::Items(*kind),*qty),
                a2_protocol::Good::Graded {kind,grade,qty}=>(TraceGood::Graded(*kind,*grade),*qty),
                a2_protocol::Good::Stock {stock,amount}=>(TraceGood::Stock(*stock),*amount),
                a2_protocol::Good::Parts {part,qty}=>(TraceGood::Parts(*part),u16::from(*qty)),
                a2_protocol::Good::Item {item}=>{if paid {trace.item_support.entry(*item).or_default().push(sale);}continue;},
                _=>continue,
            };
            trace.hand_rows(from,to,key,qty,paid.then_some(sale));
        }
    })}
    /// A serving handed across a table, given and not sold: who cooked it stays on record for
    /// whoever eats it. The giver's taking is followed, as a bundle's is.
    pub(crate) fn tuning_served(&mut self,from:PlayerId,to:PlayerId,kind:ItemKindId,grade:u8) {observer(|| {
        if let Some(trace)=self.tuning_trace.as_mut() {trace.hand_rows(from,to,TraceGood::Graded(kind,grade),1,None);}
    })}
    /// A serving passed across a counter for its price: what the keeper's pantry knew of where it
    /// came from goes with it, marked as sold, so the diner's meal keeps its cook.
    pub(crate) fn tuning_served_received(&mut self,from:PlayerId,to:PlayerId,kind:ItemKindId,grade:u8) {observer(|| {
        let Some(trace)=self.tuning_trace.as_mut() else {return;};
        let sale=SupportOrigin {provider:from,source_event:None,at:self.time,kind:SupportKind::Sold};
        let key=TraceGood::Graded(kind,grade);
        let mut cut=trace.removed.get_mut(&(from,key)).map_or_else(Vec::new,|rows|support_cut(rows,1));
        if cut.iter().map(|row|row.qty).sum::<u16>()==0 {cut.push(SupportCount {qty:1,origins:Vec::new(),source:None});}
        let held=trace.goods.entry((to,key)).or_default();let mut replace=1u16;
        for row in held.iter_mut().rev() {let taken=row.qty.min(replace);row.qty-=taken;replace-=taken;if replace==0 {break;}}
        held.retain(|row|row.qty>0);
        for row in &mut cut {row.origins.push(sale);}
        held.extend(cut);
    })}
    pub(crate) fn tuning_bundle_debit(&mut self,from:PlayerId,bundle:&a2_protocol::Bundle) {
        if self.tuning_trace.is_none() {return;}
        self.tuning_transfer_begin(from);
        for good in &bundle.goods {if let a2_protocol::Good::Items {kind,qty}=good {self.tuning_good_removed(from,TraceGood::Items(*kind),*qty,None);}}
    }
    pub(crate) fn tuning_transfer_begin(&mut self,from:PlayerId) {observer(|| {if let Some(trace)=self.tuning_trace.as_mut() {trace.removed.retain(|(player,_),_|*player!=from);}})}
    pub(crate) fn tuning_store_put(&mut self,player:PlayerId,store:TraceStore,good:&a2_protocol::Good) {observer(|| {
        let Some((key,_))=trace_good(good) else {return;};let Some(trace)=self.tuning_trace.as_mut() else {return;};
        if let Some(rows)=trace.removed.remove(&(player,key)) {trace.stored.entry((store,player,key)).or_default().extend(rows);}
    })}
    pub(crate) fn tuning_store_take(&mut self,player:PlayerId,store:TraceStore,from:PlayerId,good:&a2_protocol::Good) {observer(|| {
        let Some((key,qty))=trace_good(good) else {return;};let Some(trace)=self.tuning_trace.as_mut() else {return;};
        let Some(rows)=trace.stored.get_mut(&(store,from,key)) else {return;};let mut remaining=qty;let mut cut=Vec::new();
        for row in rows.iter_mut() {let taken=row.qty.min(remaining);remaining-=taken;row.qty-=taken;if taken>0 {cut.push(SupportCount {qty:taken,origins:row.origins.clone(),source:row.source});}if remaining==0 {break;}}
        rows.retain(|row|row.qty>0);let followed=qty-remaining;let held=trace.goods.entry((player,key)).or_default();let mut replace=followed;
        for row in held.iter_mut().rev() {let taken=row.qty.min(replace);row.qty-=taken;replace-=taken;if replace==0 {break;}}held.retain(|row|row.qty>0);held.extend(cut);
    })}
    pub(crate) fn tuning_store_move(&mut self,from:TraceStore,owner:PlayerId,to:Option<(TraceStore,PlayerId)>,good:&a2_protocol::Good) {observer(|| {
        let Some((key,qty))=trace_good(good) else {return;};let Some(trace)=self.tuning_trace.as_mut() else {return;};let Some(rows)=trace.stored.get_mut(&(from,owner,key)) else {return;};
        let cut=support_cut(rows,qty);if let Some((to,owner))=to {trace.stored.entry((to,owner,key)).or_default().extend(cut);}
    })}
    pub(crate) fn tuning_item_used(&mut self,player:PlayerId,item:ItemId) {observer(|| {
        if self.tuning_trace.is_none() {return;}
        let origins=self.tuning_trace.as_ref().expect("trace enabled").item_support.get(&item).cloned().unwrap_or_default();
        for origin in origins {self.tuning_support_used(origin.provider,player,origin.source_event,origin.at,origin.kind);}
    })}
    pub(crate) fn tuning_mended(&mut self,item:ItemId,smith:Option<PlayerId>,before:u16) {observer(|| {
        if let Some(provider)=smith&&self.items[item.index()].durability>before&&let Some(trace)=self.tuning_trace.as_mut() {trace.item_support.entry(item).or_default().push(SupportOrigin {provider,source_event:None,at:self.time,kind:SupportKind::Mended});}
    })}
    pub(crate) fn tuning_belief_used(&mut self,player:PlayerId,key:crate::FactKey) {observer(|| {
        if self.tuning_trace.is_none() {return;}
        let Some(belief)=self.knowledge_of(player,&key) else {return;};let crate::Source::Told(provider)=belief.source else {return;};
        // Support belongs to the held belief's learned minute, including untracked facts.
        let at=belief.learned;
        let from=self.chronicle.partition_point(|event|event.time<at);let end=self.chronicle.partition_point(|event|event.time<=at);
        let event=self.chronicle.range(from..end).rev().find(|event|event.fact==Some(key)&&event.actors.contains(&player)&&matches!(self.content.runtime.chronicle_name(event.kind),Some(a2_content::runtime::ChronicleName::FactLearned|a2_content::runtime::ChronicleName::FactSold))).map(|event|event.id);
        self.tuning_support_used(provider,player,event,at,SupportKind::Told);
    })}
    pub(crate) fn tuning_route_used(&mut self,player:PlayerId,from:LocationId,to:LocationId) {observer(|| {
        if self.tuning_trace.is_none()||self.edge_between(from,to).is_some_and(|edge|self.players[player.index()].map.has_way(edge.id)) {return;}
        let Some(kind)=self.content.runtime.fact(a2_content::runtime::FactName::Route) else {return;};
        let key=self.players[player.index()].beliefs.iter().find(|belief|belief.key.kind==kind&&belief.confidence>a2_base::Permille::ZERO&&((belief.key.a==u32::from(from.0)&&belief.key.b==u32::from(to.0))||(belief.key.a==u32::from(to.0)&&belief.key.b==u32::from(from.0)))).map(|belief|belief.key);
        if let Some(key)=key {self.tuning_belief_used(player,key);}
    })}
    pub(crate) fn tuning_receipt(&mut self,event:EventId) {observer(|| {
        if self.tuning_trace.is_none() {return;}
        let receipt=&self.chronicle[event.index()];let name=self.content.runtime.chronicle_name(receipt.kind);
        use a2_content::runtime::ChronicleName;
        match name {
            Some(ChronicleName::Made|ChronicleName::Upgrade|ChronicleName::ProstheticMade|ChronicleName::GuideWritten|ChronicleName::GuideCopied|ChronicleName::BookCopied)=>if let Some(item)=receipt.item&&let Some(&provider)=receipt.actors.first() {
                if name==Some(ChronicleName::Upgrade)&&receipt.value<=0 {return;}
                self.tuning_trace.as_mut().expect("trace enabled").item_support.entry(item).or_default().push(SupportOrigin {provider,source_event:Some(event),at:self.time,kind:SupportKind::Made});
                if name==Some(ChronicleName::ProstheticMade)&&let Some(&patient)=receipt.actors.get(1) {self.tuning_item_used(patient,item);}
            },
            Some(ChronicleName::LessonGiven)=>if let [provider,recipient]=receipt.actors.as_slice() {let recipe=RecipeId(u16::try_from(receipt.value).expect("lesson names a recipe"));self.tuning_trace.as_mut().expect("trace enabled").lessons.insert((*recipient,recipe),SupportOrigin {provider:*provider,source_event:Some(event),at:self.time,kind:SupportKind::Told});},
            Some(ChronicleName::Treated)=>if receipt.value>0&&let [provider,recipient]=receipt.actors.as_slice() {self.tuning_support_used(*provider,*recipient,Some(event),self.time,SupportKind::Healed);},
            Some(ChronicleName::BleedingStoppedBy|ChronicleName::InfectionCuredBy)=>if let [provider,recipient]=receipt.actors.as_slice() {self.tuning_support_used(*provider,*recipient,Some(event),self.time,SupportKind::Healed);},
            Some(ChronicleName::GuideRead|ChronicleName::BookRead)=>if let (Some(&player),Some(item))=(receipt.actors.first(),receipt.item) {self.tuning_item_used(player,item);},
            _=>{},
        }
    })}
    pub(crate) fn tuning_recipe_used(&mut self,player:PlayerId,recipe:RecipeId) {observer(|| {
        let Some(origin)=self.tuning_trace.as_ref().and_then(|trace|trace.lessons.get(&(player,recipe))).copied() else {return;};self.tuning_support_used(origin.provider,player,origin.source_event,origin.at,origin.kind);
    })}
    // The ordinary fight recorder is off. Only fights with actual aid are replayed
    // for recipient attribution, against the same frozen setup and accepted choices.
    pub(crate) fn tuning_battle_support(&mut self,party:&[PlayerId],setup:&a2_battle::Setup,choosers:&[a2_battle::ActorId],choices:&[(a2_battle::ActorId,a2_battle::ActionIntent)],outcome:&a2_battle::Outcome) {observer(|| {
        if self.tuning_trace.is_none()||!outcome.contribution.iter().take(party.len()).any(|row|row.mended>0||row.tended>0) {return;}
        let mut deciders=crate::bridge::Chosen::new(&self.battle,choosers,choices.iter().cloned());
        let replay=a2_battle::resolve(&self.battle,setup,&mut deciders,a2_battle::Recorder::Log);
        assert_eq!(replay.state_digest,outcome.state_digest,"passive aid attribution reproduces the resolved fight");assert!(deciders.waiting.is_none(),"resolved fight has every accepted choice");
        for event in &replay.log.events {
            use a2_battle::EventKind;
            let pair=match event.kind {
                EventKind::Treated {actor,by,..}|EventKind::Stabilized {actor,by}=>Some((by,actor)),
                EventKind::GaugeChanged {actor,gauge,from,to} if gauge==self.battle.core.vitality&&to>from=>battle_cause_actor(&replay.log,event.cause).map(|by|(by,actor)),
                EventKind::StatusExpired {actor,..}=>battle_cause_actor(&replay.log,event.cause).map(|by|(by,actor)),
                _=>None,
            };
            if let Some((by,on))=pair&&let (Some(&provider),Some(&recipient))=(party.get(usize::from(by.0)),party.get(usize::from(on.0))) {self.tuning_support_used(provider,recipient,None,self.time,SupportKind::Healed);}
        }
    })}
    // A group start may replace a member's unfinished activity; its elapsed interval still belongs to the earlier work.
    pub(crate) fn tuning_episode_started(&mut self,player:PlayerId) {
        self.capture_tuning_episode(player,EpisodeCapture::Started);
    }
    fn capture_tuning_episode(&mut self,player:PlayerId,capture:EpisodeCapture) {observer(|| {
        if self.tuning_trace.is_none() {return;}
        self.tuning_activity_state(player);
        let Some(activity)=self.players[player.index()].activity.clone() else {return;};
        if let Some(prior)=self.tuning_trace.as_ref().expect("trace enabled").open.get(&player).map(|row|row.activity.clone()) {
            assert_ne!(prior.id,activity.id,"a replacement activity has a new episode identity");
            self.tuning_episode_ended(player,&prior,EpisodeEnd::Interrupted);
        }
        let p=&self.players[player.index()];
        let xp=self.content.tuning.total_xp(p.body.level,p.body.xp);
        // A gate fare is paid before its instant activity starts, and belongs in
        // that activity's money change when the observer sees the whole episode.
        let fare=if matches!(capture,EpisodeCapture::Started)&&matches!(activity.action,Action::Travel {..})&&activity.started==activity.ends {u32::from(self.content.tuning.gate_fee)}else{0};
        let col=p.wallet.checked_add(fare).expect("wallet before the gate fare fits");
        let row=OpenEpisode {activity:activity.clone(),location:p.body.location,observed_from:self.time,xp,col};
        let location=row.location;let observed_from=row.observed_from;
        let equipment=[p.weapon,p.armor.head,p.armor.torso,p.armor.arms,p.armor.legs,p.armor.shield];for item in equipment.into_iter().flatten() {self.tuning_item_used(player,item);}
        let trace=self.tuning_trace.as_mut().expect("trace enabled");
        assert!(trace.open.insert(player,row).is_none(),"actor activity must close before another opens");
        trace.events.push(TuningEvent::EpisodeStarted {player,episode:activity.id,action:activity.action,location,start:activity.started,observed_from,planned_end:activity.ends});
    })}
    pub(crate) fn tuning_episode_ended(&mut self,player:PlayerId,activity:&Activity,end_reason:EpisodeEnd) {observer(|| {
        if self.tuning_trace.is_none() {return;}
        let p=&self.players[player.index()];
        let total=self.content.tuning.total_xp(p.body.level,p.body.xp);
        let trace=self.tuning_trace.as_mut().expect("trace enabled");let prior=trace.open.remove(&player);
        if let Some(prior)=&prior {assert_eq!(prior.activity.id,activity.id,"observed actor episode must match completion");}
        let (location,observed_from,xp,col)=prior.map_or((p.body.location,self.time,None,None),|row|(row.location,row.observed_from,Some(u32::try_from(total.checked_sub(row.xp).expect("XP cannot decrease")).expect("episode XP fits")),Some(i64::from(p.wallet)-i64::from(row.col))));
        trace.events.push(TuningEvent::Episode {player,episode:activity.id,action:activity.action.clone(),location,start:activity.started,observed_from,end:self.time,planned_end:activity.ends,end_reason,xp,col});
    })}
    /// Crafting time is the paced activity actually worked, including slower attempts at unknown recipes.
    pub(crate) fn tuning_craft_minutes(&self,player:PlayerId)->Option<u32> {
        self.players[player.index()].activity.as_ref().filter(|activity|matches!(activity.action,Action::Make {..}|Action::Repair {..})).map(|activity|self.time.0.checked_sub(activity.started.0).expect("practice follows its start"))
    }
    pub(crate) fn tuning_benefit_before(&self,player:PlayerId)->Option<BenefitBefore> {observer(|| {
        self.tuning_trace.as_ref()?;let p=&self.players[player.index()];
        Some(BenefitBefore {hp:p.body.hp,fatigue:p.body.fatigue,stress:p.nerve.stress,conditions:p.conditions.iter().map(|held|(held.kind,held.grade,held.until)).collect()})
    })}
    pub(crate) fn tuning_remedy_aid(&mut self,provider:PlayerId,recipient:PlayerId,before:Option<&BenefitBefore>,treated:bool,condition:Option<ConditionId>) {observer(|| {
        let Some(before)=before else {return;};let p=&self.players[recipient.index()];
        let applied=condition.is_some_and(|kind|p.conditions.iter().any(|held|held.kind==kind&&!before.conditions.contains(&(held.kind,held.grade,held.until))));
        if treated||applied||p.body.hp>before.hp||p.nerve.stress<before.stress {self.tuning_support_used(provider,recipient,None,self.time,SupportKind::Healed);}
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

fn battle_cause_actor(log:&a2_battle::Log,mut cause:Option<a2_battle::EventId>)->Option<a2_battle::ActorId> {
    while let Some(id)=cause {let event=log.get(id).expect("recorded aid has its earlier cause");match event.kind {
        a2_battle::EventKind::ActionStarted {actor,..}|a2_battle::EventKind::ActionResolved {actor,..}|a2_battle::EventKind::Reacted {actor,..}=>return Some(actor),
        _=>cause=event.cause,
    }}None
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_protocol::Turn;
    #[test]
    fn barrier_mode_cannot_start_a_serial_tuning_buffer() {
        let content=a2_content::Content::empty("barrier trace exclusion");
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);
        world.enable_barrier_with(1).unwrap();
        let before=world.snapshot();
        assert!(world.enable_tuning_trace().is_err());
        assert!(world.tuning_trace.is_none());
        assert_eq!(world.snapshot(),before);
        let mut serial=World::new(&content,&a2_battle::BattlePack::default(),1);
        serial.enable_tuning_trace().unwrap();
        assert!(serial.enable_barrier_with(1).is_err());
        assert!(serial.enable_tuning_trace().is_err());
    }

    fn trace_tree_bytes(trace:&TraceBuffer)->u64 {
        use crate::memory::{tree_backing,tree_set_backing};
        tree_backing(&trace.open)+tree_backing(&trace.nerve)+tree_backing(&trace.bindable)+tree_backing(&trace.waiting)+tree_backing(&trace.sleeping)+tree_backing(&trace.item_support)+tree_backing(&trace.goods)+tree_backing(&trace.removed)+tree_backing(&trace.stored)+tree_backing(&trace.lessons)+tree_set_backing(&trace.used)
    }
    #[test]
    fn observer_bound_uses_the_shared_tree_proof_and_keeps_all_owned_buffers() {
        use std::mem::size_of;
        let mut trace=TraceBuffer::default();
        let inline=u64::try_from(size_of::<TuningTrace>()+size_of::<TraceBuffer>()).unwrap();
        assert_eq!(trace.state_bytes(),inline+trace_tree_bytes(&trace),"empty trees can retain a root; the boxed trace is resident too");
        fn rows(origin:SupportOrigin)->Vec<SupportCount> {
            let mut origins=Vec::with_capacity(7);origins.push(origin);
            let mut rows=Vec::with_capacity(5);rows.push(SupportCount {qty:1,origins,source:None});rows
        }
        for raw in 0..128u32 {
            let player=PlayerId(raw);let episode=EpisodeId(raw);let origin=SupportOrigin {provider:player,source_event:Some(EventId(raw)),at:SimTime(100),kind:SupportKind::Made};
            trace.open.insert(player,OpenEpisode {activity:Activity {id:episode,action:Action::WriteGuide {facts:Vec::with_capacity(3)},started:SimTime(100),ends:SimTime(200),attribution:crate::state::EpisodeAttribution {wrong_belief_causes:Vec::with_capacity(4),..Default::default()},expedition:None},location:LocationId(0),observed_from:SimTime(100),xp:0,col:0});
            trace.nerve.insert(player,(1,1,1,true));trace.bindable.insert(player,true);trace.waiting.insert(player,(Some(episode),false,true));trace.sleeping.insert(player,false);
            let mut origins=Vec::with_capacity(6);origins.push(origin);trace.item_support.insert(ItemId(raw),origins);
            trace.goods.insert((player,TraceGood::Items(ItemKindId(0))),rows(origin));trace.removed.insert((player,TraceGood::Items(ItemKindId(0))),rows(origin));trace.stored.insert((TraceStore::Home(DwellingId(u16::try_from(raw).unwrap())),player,TraceGood::Items(ItemKindId(0))),rows(origin));
            trace.lessons.insert((player,RecipeId(u16::try_from(raw).unwrap())),origin);trace.used.insert((player,PlayerId(raw+1),Some(EventId(raw)),SimTime(100),SupportKind::Made as u8));
        }
        trace.events=Vec::with_capacity(11);
        trace.events.push(TuningEvent::Consumed {time:SimTime(100),player:PlayerId(0),item:ItemKindId(0),grade:1,hp_change:0,fatigue_change:0,stress_change:0,conditions:Vec::with_capacity(2),lots:Vec::with_capacity(3),conditions_before:Vec::with_capacity(4),conditions_after:Vec::with_capacity(5)});
        trace.events.push(TuningEvent::EpisodeStarted {player:PlayerId(0),episode:EpisodeId(0),action:Action::WriteGuide {facts:Vec::with_capacity(7)},location:LocationId(0),start:SimTime(100),observed_from:SimTime(100),planned_end:SimTime(200)});
        let events=trace.events.capacity()*size_of::<TuningEvent>();
        let consumed=match &trace.events[0] {TuningEvent::Consumed {conditions,lots,conditions_before,conditions_after,..}=>conditions.capacity()*size_of::<(ConditionId,u8)>()+lots.capacity()*size_of::<(LotId,u16)>()+(conditions_before.capacity()+conditions_after.capacity())*size_of::<(ConditionId,u8,SimTime)>(),_=>unreachable!()};
        let action=match &trace.events[1] {TuningEvent::EpisodeStarted {action:Action::WriteGuide {facts},..}=>facts.capacity()*size_of::<a2_protocol::FactRef>(),_=>unreachable!()};
        let open=trace.open.values().map(|row|match &row.activity.action {Action::WriteGuide {facts}=>facts.capacity()*size_of::<a2_protocol::FactRef>()+row.activity.attribution.wrong_belief_causes.capacity()*size_of::<EventId>(),_=>unreachable!()}).sum::<usize>();
        let origins=trace.item_support.values().map(|rows|rows.capacity()*size_of::<SupportOrigin>()).sum::<usize>();
        let goods=trace.goods.values().chain(trace.removed.values()).chain(trace.stored.values()).map(|rows|rows.capacity()*size_of::<SupportCount>()+rows.iter().map(|row|row.origins.capacity()*size_of::<SupportOrigin>()).sum::<usize>()).sum::<usize>();
        let expected=inline+trace_tree_bytes(&trace)+u64::try_from(events+consumed+action+open+origins+goods).unwrap();
        assert_eq!(trace.state_bytes(),expected);
        let mut world=shipped();let before=crate::memory::state_allocation_bound(&world);
        assert_eq!(crate::memory::observer_allocation_bound(&world),0);
        world.tuning_trace=TuningTrace(Some(Box::new(trace)));
        let observer=expected-u64::try_from(size_of::<TuningTrace>()).unwrap();
        assert_eq!(crate::memory::observer_allocation_bound(&world),observer);
        assert_eq!(crate::memory::state_allocation_bound(&world)-before,observer,"the gate includes the live observer, not just serialized state");
        let trace=world.tuning_trace.as_mut().unwrap();let before=trace.state_bytes();let roots=trace_tree_bytes(trace);
        trace.used.clear();trace.lessons.clear();trace.item_support.clear();
        let after=trace.state_bytes();
        assert_eq!(before-after,(roots-trace_tree_bytes(trace))+u64::try_from(origins).unwrap(),"dropping map values releases their vectors while empty roots remain conservatively charged");
    }

    #[test]
    fn belief_support_attribution_is_identical_with_matching_or_missing_propagation() {
        let mut base=shipped();let (learner,provider)=(PlayerId(0),PlayerId(1));
        let kind=base.content.runtime.fact(a2_content::runtime::FactName::Route).unwrap();let key=crate::FactKey {kind,a:0,b:1};let other=crate::FactKey {kind,a:1,b:0};
        let learned=SimTime(100);base.time=SimTime(200);
        base.players[learner.index()].map=crate::map::Map::new(&base.content);
        base.players[learner.index()].beliefs=vec![crate::Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:20,confidence:a2_base::Permille::ONE,source:crate::Source::Told(provider),hops:1,learned,contested:false}];
        assert_eq!(base.knowledge_of(learner,&key).unwrap().source,crate::Source::Told(provider),"the fixture uses a heard route rather than one already observed on the map");
        let learned_kind=base.content.chronicle_kinds.iter().find(|kind|kind.name=="fact-learned").unwrap().id;
        let sold_kind=base.content.chronicle_kinds.iter().find(|kind|kind.name=="fact-sold").unwrap().id;
        let receipt=|id,time,kind,fact|crate::ChronicleEvent {id:EventId(id),time:SimTime(time),kind,actors:vec![provider,learner],location:LocationId(0),reasons:Vec::new(),item:None,commitment:None,value:20,expedition:None,fact:Some(fact),second:None};
        let record=|time,learner,key,value,source|crate::PropagationRecord::new(SimTime(time),learner,key,value,a2_base::Permille::ONE,source,1);
        for with_receipt in [true,false] {
            base.chronicle=if with_receipt {vec![receipt(0,99,learned_kind,key),receipt(1,100,learned_kind,key),receipt(2,100,sold_kind,key),receipt(3,100,sold_kind,other),receipt(4,101,sold_kind,key)].into()}else{a2_model::state::ChronicleLog::new()};
            let histories=[Vec::new(),vec![record(100,learner,key,20,crate::Source::Observed)],vec![record(99,learner,key,20,crate::Source::Told(provider)),record(100,learner,key,21,crate::Source::Told(provider)),record(100,provider,key,20,crate::Source::Told(learner)),record(100,learner,other,20,crate::Source::Told(provider)),record(101,learner,key,20,crate::Source::Told(provider))],vec![record(100,learner,key,20,crate::Source::Told(provider)),record(100,learner,key,20,crate::Source::Book(ItemId(0))),record(101,learner,key,21,crate::Source::Observed)]];
            for history in histories {
                let mut world=base.clone();world.propagation=history.into_iter().collect();world.enable_tuning_trace().unwrap();world.take_tuning_trace();let before=world.snapshot();
                world.tuning_belief_used(learner,key);world.tuning_belief_used(learner,key);
                assert_eq!(world.take_tuning_trace(),vec![TuningEvent::SupportUsed {time:SimTime(200),provider,recipient:learner,source_event:with_receipt.then_some(EventId(2)),provider_action_at:learned,kind:SupportKind::Told}]);
                assert_eq!(world.snapshot(),before,"support attribution never changes causal state");
            }
        }
    }

    fn shipped()->World {
        static PACK:std::sync::OnceLock<(a2_content::Content,a2_battle::BattlePack)>=std::sync::OnceLock::new();
        let (content,battle)=PACK.get_or_init(||{let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");(a2_cardinal::compile(&root).unwrap(),a2_cardinal::battle::compile_battle(&root).unwrap())});
        let mut content=content.clone();content.population.count=3;
        let mut world=World::new(&content,battle,7);world.queue.clear();world.decision_queue.clear();for player in &mut world.players {player.activity=None;}
        world
    }
    #[test]
    fn passive_nerve_records_cover_threshold_modifiers_expiry_xp_and_relief_without_mutation() {
        let mut plain=shipped();let player=PlayerId(0);plain.players[0].sheet.traits.clear();plain.players[0].conditions.clear();plain.players[0].nerve.stress=plain.content.nerve.levels[2].at;
        let content=std::sync::Arc::make_mut(&mut plain.content);let condition=ConditionId(u16::try_from(content.conditions.len()).unwrap());
        content.conditions.push(a2_content::ConditionDef {id:condition,name:"passive-test-steadiness".into(),title:String::new(),slot:None,describe:String::new(),lasts_minutes:10,graded:false,modifiers:vec![a2_content::stats::ModifierDef {stat:a2_content::stats::Stat::Steadiness,kind:a2_content::stats::ModifierKind::Flat,amount:60,per_level:false}],in_a_fight:None,then:None});content.resolve_runtime().unwrap();
        let mut traced=plain.clone();traced.enable_tuning_trace().unwrap();
        for world in [&mut plain,&mut traced] {world.apply_condition(player,condition,1);world.time=SimTime(10);world.end_condition(player,condition,SimTime(10));world.gain_xp(player,2*u32::from(world.content.tuning.xp_first_level));world.ease_nerve(player,100);}
        assert_eq!(plain.snapshot(),traced.snapshot());assert_eq!(plain.hash(),traced.hash());
        let states:Vec<_>=traced.take_tuning_trace().into_iter().filter(|event|matches!(event,TuningEvent::NerveState {player:PlayerId(0),..})).collect();
        assert!(matches!(states[0],TuningEvent::NerveState {band:3,..}));assert!(states.iter().any(|event|matches!(event,TuningEvent::NerveState {time:SimTime(0),band:0,..})));
        assert!(states.iter().any(|event|matches!(event,TuningEvent::NerveState {time:SimTime(10),band:3,actor_level,..} if *actor_level==plain.players[0].body.level)));assert!(matches!(states.last().unwrap(),TuningEvent::NerveState {band:0,stress:0,..}));
    }
    #[test]
    fn passive_wait_and_sleep_intervals_close_after_interruptions_and_actual_nights() {
        let mut plain=shipped();let player=PlayerId(0);plain.players[0].policy.lodging=a2_base::Lodging::Bunk;
        let mut traced=plain.clone();traced.enable_tuning_trace().unwrap();
        for world in [&mut plain,&mut traced] {
            assert!(world.apply(player,Turn {acts:Vec::new(),action:Action::Wait {minutes:60}}).action_failure.is_none());world.time=SimTime(10);world.finish_wait(player);
            world.time=SimTime(360);assert!(world.apply(player,Turn {acts:Vec::new(),action:Action::Rest {hours:6}}).action_failure.is_none());world.time=SimTime(720);world.complete_episode(player);
        }
        assert_eq!(plain.snapshot(),traced.snapshot());assert_eq!(plain.hash(),traced.hash());let events=traced.take_tuning_trace();
        assert!(events.iter().any(|event|matches!(event,TuningEvent::WaitingState {time:SimTime(0),player:PlayerId(0),waiting:true,..})));
        assert!(events.iter().any(|event|matches!(event,TuningEvent::WaitingState {time:SimTime(10),player:PlayerId(0),waiting:false,..})));
        assert!(events.iter().any(|event|matches!(event,TuningEvent::SleepingState {time:SimTime(360),player:PlayerId(0),sleeping:true})));
        assert!(events.iter().any(|event|matches!(event,TuningEvent::Slept {time:SimTime(720),player:PlayerId(0),location,bed:true} if *location==plain.players[0].body.location)));
        assert!(events.iter().any(|event|matches!(event,TuningEvent::SleepingState {time:SimTime(720),player:PlayerId(0),sleeping:false})));
    }
    #[test]
    fn passive_support_requires_actual_other_person_use_of_plain_player_cooked_fare() {
        use a2_protocol::{Act,Bundle,Good,Proposal,Window};
        let mut plain=shipped();let (maker,buyer)=(PlayerId(0),PlayerId(1));let dish=plain.content.dishes[0].item;
        plain.players[0].larder.pantry.clear();plain.players[1].larder.pantry.clear();let mut traced=plain.clone();traced.enable_tuning_trace().unwrap();
        for world in [&mut plain,&mut traced] {
            world.add_graded(maker,dish,1,2,Some(crate::ledger::Source::Made)).unwrap();
            let window=Window {start:SimTime(1),end:SimTime(61)};
            world.propose(maker,buyer,Proposal::Exchange {give:Bundle {goods:vec![Good::Graded {kind:dish,grade:1,qty:2}]},want:Bundle {goods:vec![Good::Col {amount:1}]},at:world.players[0].body.location,window},None).unwrap();
            let message=world.standing.messages.last().unwrap().id;world.reply(buyer,message,true).unwrap();world.time=SimTime(1);world.settle_commitments(maker);
        }
        assert!(!traced.take_tuning_trace().iter().any(|event|matches!(event,TuningEvent::SupportUsed {..})),"production and handoff alone are insufficient");
        for world in [&mut plain,&mut traced] {assert!(world.apply(buyer,Turn {acts:vec![Act::Consume {kind:dish,grade:1}],action:Action::Wait {minutes:1}}).act_failures.is_empty());}
        assert_eq!(plain.snapshot(),traced.snapshot());assert_eq!(plain.hash(),traced.hash());let events=traced.take_tuning_trace();
        assert!(events.iter().any(|event|matches!(event,TuningEvent::SupportUsed {provider:PlayerId(0),recipient:PlayerId(1),provider_action_at:SimTime(0),kind:SupportKind::Cooked,..})));
        assert!(events.iter().any(|event|matches!(event,TuningEvent::SupportUsed {provider:PlayerId(0),recipient:PlayerId(1),provider_action_at:SimTime(1),kind:SupportKind::Sold,..})));
        assert!(events.iter().any(|event|matches!(event,TuningEvent::Consumed {player:PlayerId(1),grade:1,..})));
        assert!(events.iter().any(|event|matches!(event,TuningEvent::Eaten {player:PlayerId(1),item,qty:1,from:EatenFrom::Cooked {by:PlayerId(0),traded:true},..} if *item==dish)),"a paid exchange keeps the cook on record");
    }
    #[test]
    fn a_meal_served_at_a_hosts_table_is_eaten_as_the_hosts_cooking_and_not_as_a_sale() {
        use a2_protocol::{Proposal,Window};
        let mut world=shipped();let (host,guest)=(PlayerId(0),PlayerId(1));
        let dish=world.content.dishes.iter().map(|dish|dish.item).find(|kind|world.content.cooked_dish(*kind)).expect("the pack has a cooked dish");
        world.players[0].larder.pantry.clear();world.players[1].larder.pantry.clear();
        world.enable_tuning_trace().unwrap();
        world.add_graded(host,dish,1,2,Some(crate::ledger::Source::Made)).unwrap();
        let at=world.players[0].body.location;
        world.propose(host,guest,Proposal::Meal {dish,at,window:Window {start:world.time,end:world.time.plus_minutes(60)}},None).unwrap();
        let message=world.standing.messages.last().unwrap().id;world.reply(guest,message,true).unwrap();
        let events=world.take_tuning_trace();
        assert!(events.iter().any(|event|matches!(event,TuningEvent::Eaten {player:PlayerId(1),item,qty:1,from:EatenFrom::Cooked {by:PlayerId(0),traded:false},..} if *item==dish)),"{events:?}");
    }
    #[test]
    fn passive_eaten_names_the_source_of_each_serving_at_the_moment_it_is_eaten() {
        use a2_protocol::{Act};
        let mut world=shipped();let dish=world.content.dishes[0].item;let people=[PlayerId(0),PlayerId(1),PlayerId(2)];
        for person in people {world.players[person.index()].larder.pantry.clear();}
        world.enable_tuning_trace().unwrap();
        world.add_graded(people[0],dish,1,1,Some(crate::ledger::Source::Made)).unwrap();
        world.add_graded(people[1],dish,1,1,Some(crate::ledger::Source::Bought)).unwrap();
        world.add_graded(people[2],dish,1,1,Some(crate::ledger::Source::Found)).unwrap();
        for person in people {assert!(world.apply(person,Turn {acts:vec![Act::Consume {kind:dish,grade:1}],action:Action::Wait {minutes:1}}).act_failures.is_empty());}
        let from:Vec<_>=world.take_tuning_trace().into_iter().filter_map(|event|match event {TuningEvent::Eaten {player,from,..}=>Some((player,from)),_=>None}).collect();
        assert_eq!(from,vec![(people[0],EatenFrom::Cooked {by:people[0],traded:false}),(people[1],EatenFrom::Bought),(people[2],EatenFrom::Found)]);
    }
    #[test]
    fn passive_support_follows_household_storage_and_failed_stows_restore_provenance() {
        use a2_protocol::{Act,Bundle,Good};
        let mut plain=shipped();let (maker,diner)=(PlayerId(0),PlayerId(1));let dish=plain.content.dishes.iter().find(|dish|dish.keeps).expect("the pack has food that keeps").item;
        let dwelling=plain.content.dwellings.iter().find(|row|row.location==plain.players[0].body.location&&row.beds>=2).unwrap().id;
        plain.dwellings[dwelling.index()].tenants=vec![maker,diner];plain.dwellings[dwelling.index()].paid_through_day=10;
        for player in plain.players.iter_mut().take(2) {player.home.dwelling=Some(dwelling);player.larder.pantry.clear();}
        let good=Good::Graded {kind:dish,grade:1,qty:1};let bundle=Bundle {goods:vec![good.clone()]};let mut traced=plain.clone();traced.enable_tuning_trace().unwrap();
        for world in [&mut plain,&mut traced] {world.add_graded(maker,dish,1,1,Some(crate::ledger::Source::Made)).unwrap();}
        let trace_before=traced.tuning_trace.clone();
        for world in [&mut plain,&mut traced] {assert!(world.stow(maker,&Bundle {goods:vec![good.clone(),good.clone()]}).is_err());}
        assert_eq!(trace_before,traced.tuning_trace,"failed storage must not discard observed stock provenance");
        for world in [&mut plain,&mut traced] {world.stow(maker,&bundle).unwrap();world.take_stowed(diner,&bundle).unwrap();assert!(world.apply(diner,Turn {acts:vec![Act::Consume {kind:dish,grade:1}],action:Action::Wait {minutes:1}}).act_failures.is_empty());}
        assert_eq!(plain.snapshot(),traced.snapshot());assert_eq!(plain.hash(),traced.hash());
        assert!(traced.take_tuning_trace().iter().any(|event|matches!(event,TuningEvent::SupportUsed {provider:PlayerId(0),recipient:PlayerId(1),kind:SupportKind::Cooked,..})));
    }
    #[test]
    fn passive_telling_counts_only_an_accepted_action_that_uses_the_heard_route() {
        let mut content=crate::tests::fixture();content.edges[0].hidden=true;content.tuning.hop_decay=1000;
        content.facts=vec![a2_content::FactKindDef {id:FactKindId(0),name:"route".into(),args:vec![a2_content::FactType::Location,a2_content::FactType::Location],value:a2_content::FactType::Minutes,secrecy:a2_base::Permille::ZERO,news:a2_base::Permille::ZERO,decay_per_day:0,price:0,lie_allowed:false,truth:Some("route".into()),track:false,floor:0,cap:256}];
        let mut plain=World::new(&content,&a2_battle::BattlePack::default(),7);let mut traced=plain.clone();traced.enable_tuning_trace().unwrap();
        let key=crate::FactKey {kind:FactKindId(0),a:0,b:1};
        for world in [&mut plain,&mut traced] {world.tell_fact(PlayerId(1),PlayerId(0),crate::Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:20,confidence:a2_base::Permille::ONE,source:crate::Source::Observed,hops:0,learned:SimTime::ZERO,contested:false});}
        assert!(!traced.take_tuning_trace().iter().any(|event|matches!(event,TuningEvent::SupportUsed {..})),"being told a route is not using it");
        for world in [&mut plain,&mut traced] {assert!(world.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Travel {to:LocationId(1)}}).action_failure.is_none());}
        assert_eq!(plain.snapshot(),traced.snapshot());assert_eq!(plain.hash(),traced.hash());
        assert!(traced.take_tuning_trace().iter().any(|event|matches!(event,TuningEvent::SupportUsed {provider:PlayerId(1),recipient:PlayerId(0),kind:SupportKind::Told,..})));
    }
    #[test]
    fn bindability_matches_full_trace_for_borrowed_and_owned_subjective_views() {
        let mut world=shipped();
        for raw in 0..world.players.len() {world.decision_queue.push(PlayerId(u32::try_from(raw).unwrap()));}
        let mut saw_bindable=false;
        for until in [0,60,1440] {
            world.run_until(SimTime(until));
            for player in &world.players {
                let borrowed=world.observe_view_minding(player.id,player.mind.status());
                let expected=crate::agent::trace_view(&borrowed,&world.content).methods.iter().any(|method|method.allowed);
                saw_bindable|=expected;
                assert_eq!(crate::agent::has_bindable_method_view(&borrowed,&world.content),expected);
                let observed=borrowed.into_observation();
                assert_eq!(crate::agent::has_bindable_method_view(&crate::view::AgentView::from_observation(&observed),&world.content),expected);
            }
        }
        assert!(saw_bindable);
    }
    #[test]
    fn passive_native_decisions_do_not_change_the_run_and_begin_at_the_actual_decision() {
        let mut plain=shipped();for raw in 0..plain.players.len() {plain.decision_queue.push(PlayerId(raw as u32));}let mut traced=plain.clone();traced.enable_tuning_trace().unwrap();
        assert!(!traced.take_tuning_trace().iter().any(|event|matches!(event,TuningEvent::DecisionMade {..})));
        plain.run_until(SimTime(60));traced.run_until(SimTime(60));assert_eq!(plain.snapshot(),traced.snapshot());assert_eq!(plain.hash(),traced.hash());
        assert!(traced.take_tuning_trace().iter().any(|event|matches!(event,TuningEvent::DecisionMade {time:SimTime(0),..})));
    }
    #[test]
    fn passive_mending_requires_improved_equipment_that_the_other_owner_then_uses() {
        let mut plain=shipped();let (smith,owner)=(PlayerId(0),PlayerId(1));let item=plain.players[owner.index()].weapon.unwrap();plain.items[item.index()].durability=1;
        let mut traced=plain.clone();traced.enable_tuning_trace().unwrap();
        for world in [&mut plain,&mut traced] {world.mend_item(item,Some(smith));}
        assert!(plain.items[item.index()].durability>1);assert!(!traced.take_tuning_trace().iter().any(|event|matches!(event,TuningEvent::SupportUsed {kind:SupportKind::Mended,..})));
        for world in [&mut plain,&mut traced] {assert!(world.apply(owner,Turn {acts:Vec::new(),action:Action::Wait {minutes:1}}).action_failure.is_none());}
        assert_eq!(plain.snapshot(),traced.snapshot());assert_eq!(plain.hash(),traced.hash());
        assert!(traced.take_tuning_trace().iter().any(|event|matches!(event,TuningEvent::SupportUsed {provider:PlayerId(0),recipient:PlayerId(1),kind:SupportKind::Mended,..})));
    }
    #[test]
    fn passive_healing_requires_a_benefit_to_the_other_patient() {
        let mut plain=shipped();let (medic,patient)=(PlayerId(0),PlayerId(1));let kind=plain.content.items.iter().find(|item|plain.content.remedy(item.id).is_some_and(|remedy|remedy.kind==a2_content::RemedyKind::QuickDraught)).unwrap().id;
        for player in plain.players.iter_mut().take(2) {player.conditions.clear();player.nerve.stress=0;}
        plain.add_graded(medic,kind,1,2,Some(crate::ledger::Source::Bought)).unwrap();let mut traced=plain.clone();traced.enable_tuning_trace().unwrap();
        for world in [&mut plain,&mut traced] {world.use_remedy(medic,kind,1,Some(patient)).unwrap();}
        assert!(!traced.take_tuning_trace().iter().any(|event|matches!(event,TuningEvent::SupportUsed {kind:SupportKind::Healed,..})),"giving a full-health patient a health draught has healed nothing");
        for world in [&mut plain,&mut traced] {world.players[patient.index()].body.hp=1;world.use_remedy(medic,kind,1,Some(patient)).unwrap();}
        assert_eq!(plain.snapshot(),traced.snapshot());assert_eq!(plain.hash(),traced.hash());
        assert!(traced.take_tuning_trace().iter().any(|event|matches!(event,TuningEvent::SupportUsed {provider:PlayerId(0),recipient:PlayerId(1),kind:SupportKind::Healed,..})));
    }
    #[test]
    fn tuning_capture_does_not_change_snapshots_or_hashes() {
        let content=crate::tests::fixture();let mut plain=World::new(&content,&a2_battle::BattlePack::default(),7);let mut traced=plain.clone();
        traced.enable_tuning_trace().unwrap();assert_eq!(plain.snapshot(),traced.snapshot());assert_eq!(plain.hash(),traced.hash());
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
        let leader=PlayerId(0);let member=PlayerId(1);world.join_party(leader,member).unwrap();world.enable_tuning_trace().unwrap();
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
        world.players[0].proficiency.insert(SkillId(0),a2_base::Permille::new(400));world.enable_tuning_trace().unwrap();
        let report=world.apply(PlayerId(0),Turn {acts:vec![a2_protocol::Act::SetSkillSlot {slot:0,skill:SkillId(1)}],action:Action::Wait {minutes:1}});assert!(report.act_failures.is_empty());
        assert!(world.take_tuning_trace().iter().any(|event|matches!(event,TuningEvent::SkillSlotChanged {player:PlayerId(0),slot:0,before:Some(SkillId(0)),after:SkillId(1),reset_proficiency:Some(400),..})));
        assert_eq!(world.players[0].proficiency[&SkillId(0)].get(),0);
    }
    #[test]
    fn enabling_during_an_activity_and_finishing_capture_marks_only_observed_minutes() {
        let content=crate::tests::fixture();let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);
        assert!(world.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Wait {minutes:60}}).action_failure.is_none());
        world.time=SimTime(20);world.enable_tuning_trace().unwrap();world.time=SimTime(30);let snapshot=world.snapshot();
        let events=world.finish_tuning_trace();assert_eq!(world.snapshot(),snapshot);assert!(world.players[0].activity.is_some());
        assert!(events.iter().any(|event|matches!(event,TuningEvent::Episode {start:SimTime(0),observed_from:SimTime(20),end:SimTime(30),end_reason:EpisodeEnd::Censored,xp:Some(0),col:Some(0),..})));
    }
    #[cfg(feature = "memory-audit")]
    #[test]
    fn finish_tuning_trace_peak_includes_the_observer_before_it_is_cleared() {
        let content=crate::tests::fixture();let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);
        assert!(world.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Wait {minutes:60}}).action_failure.is_none());
        world.time=SimTime(20);world.enable_tuning_trace().unwrap();world.time=SimTime(30);
        let (events,audit)=crate::memory::audit(||world.finish_tuning_trace());
        let after=crate::memory::state_allocation_bound(&world);
        assert!(!events.is_empty());
        assert!(world.tuning_trace.is_none());
        assert!(audit.peak_bytes>after,"peak {} did not include the observer cleared down to {after}",audit.peak_bytes);
    }
}
