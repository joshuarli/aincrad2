//! The complete causal session root; hosts supply simulation horizons, never a clock.
use std::collections::{BTreeMap,VecDeque};
use serde::{Deserialize,Serialize};
use a2_base::ids::*;
use a2_content::Content;
use a2_battle::BattlePack;
use a2_protocol::{Action,LifecycleEvent,LifecycleHistoryError,LifecycleInterruption,LifecycleOutcome,LifecyclePage,LifecycleRefusal,Observation,Turn,TurnReport,MAX_EVENT_PAGE,MAX_RETAINED_LIFECYCLE_EVENTS};
use a2_sim::{World,EventKind};
use a2_sim::encounters::EncounterId;
pub use a2_base::SimInstant;
pub use a2_protocol::{ActivityCategory,AuthorityGeneration,PlanMode,StandingPlan,SessionInput,NormalizedInput,InputOutcome,InputStage,ResourceCeiling,EncounterContext};
pub use a2_protocol::SessionOpportunity as Opportunity;
pub const SESSION_FORMAT:u32=5;
const MAGIC:[u8;4]=*b"A2GS";

#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
struct Control {generation:AuthorityGeneration,active:bool,plan:Option<StandingPlan>,spent:u32,resource_spent:BTreeMap<ItemKindId,u32>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
struct QueuedTurn {order:u32,actor:PlayerId,generation:AuthorityGeneration,decision:QueuedDecision}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
enum QueuedDecision {Ordinary(Turn),Combat {turn:Turn,intent:a2_battle::ActionIntent}}
impl QueuedDecision {
    fn turn(&self)->&Turn {match self {Self::Ordinary(turn)|Self::Combat {turn,..}=>turn}}
    fn into_turn(self)->Turn {match self {Self::Ordinary(turn)|Self::Combat {turn,..}=>turn}}
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
struct LifecycleOrigin {order:u32,actor:PlayerId,generation:AuthorityGeneration,opportunity:u32,activity_action:Action,participants:Vec<PlayerId>,report:TurnReport}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
struct Slot {opportunity:Opportunity,wake_generation:u32}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct GameSession {
    pub world:World,
    now:SimInstant, controls:Vec<Control>, observed_debits:Vec<u64>, slots:Vec<Slot>,
    turns:BTreeMap<u32,QueuedTurn>, pending_inputs:Vec<NormalizedInput>,
    lifecycle_history:VecDeque<LifecycleEvent>,lifecycle_last_sequence:Vec<u32>,lifecycle_dropped_through:Vec<u32>,lifecycle_origins:BTreeMap<(PlayerId,EpisodeId),LifecycleOrigin>,
    input_log:Vec<NormalizedInput>, encounter_resources:BTreeMap<(EncounterId,PlayerId),Vec<(ItemKindId,u16)>>, decisions:Vec<DecisionOutcome>, next_opportunity:u32,last_order:u32,position:u32,paused:bool,
}
/// One actor's authority as the session holds it: generation, activity, standing plan and spending.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ControlView {pub generation:AuthorityGeneration,pub active:bool,pub plan:Option<StandingPlan>,pub spent:u32,pub resource_spent:Vec<(ItemKindId,u32)>}
/// The latest admitted intention for one opportunity.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct QueuedTurnView {pub opportunity:u32,pub order:u32,pub actor:PlayerId,pub generation:AuthorityGeneration,pub turn:Turn}
/// An open decision opportunity and the wake generation it was cut from.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct SlotView {pub opportunity:Opportunity,pub wake_generation:u32}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct DecisionOutcome {pub at:SimInstant,pub actor:PlayerId,pub opportunity:Option<u32>,pub standing:bool,pub result:Result<TurnReport,String>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct AdvanceResult {pub now:SimInstant,pub work:u32,pub more_due:bool,pub outcomes:Vec<InputOutcome>,pub lifecycle_events:Vec<LifecycleEvent>,pub decisions:Vec<DecisionOutcome>}
impl GameSession {
    pub fn new(mut world:World)->Self {
        world.live_encounters=true;
        world.enable_lifecycle_capture();
        let controls=world.players.iter().map(|player|Control {generation:AuthorityGeneration(0),active:matches!(player.controller,a2_sim::Controller::External(_)),plan:None,spent:0,resource_spent:BTreeMap::new()}).collect();
        let now=world.time.into();let observed_debits=world.wallet_debits.iter().copied().collect();
        let population=world.players.len();
        let mut session=Self {world,now,controls,observed_debits,slots:Vec::new(),turns:BTreeMap::new(),pending_inputs:Vec::new(),lifecycle_history:VecDeque::new(),lifecycle_last_sequence:vec![0;population],lifecycle_dropped_through:vec![0;population],lifecycle_origins:BTreeMap::new(),input_log:Vec::new(),encounter_resources:BTreeMap::new(),decisions:Vec::new(),next_opportunity:1,last_order:0,position:0,paused:false};
        session.refresh_slots();session
    }
    pub fn now(&self)->SimInstant {self.now}
    pub fn is_paused(&self)->bool {self.paused}
    pub fn position(&self)->u32 {self.position}
    /// Read-only views of the session's authority and ingress state, in the order it holds them.
    pub fn controls(&self)->Vec<ControlView> {
        self.controls.iter().map(|control|ControlView {generation:control.generation,active:control.active,plan:control.plan.clone(),spent:control.spent,resource_spent:control.resource_spent.iter().map(|(kind,used)|(*kind,*used)).collect()}).collect()
    }
    pub fn observed_debits(&self)->&[u64] {&self.observed_debits}
    /// Open decision opportunities with the wake generation each was cut from, ordered by opportunity id.
    pub fn slots(&self)->Vec<SlotView> {
        self.slots.iter().map(|slot|SlotView {opportunity:slot.opportunity.clone(),wake_generation:slot.wake_generation}).collect()
    }
    /// Queued intentions ordered by opportunity id.
    pub fn turns(&self)->Vec<QueuedTurnView> {
        self.turns.iter().map(|(opportunity,queued)|QueuedTurnView {opportunity:*opportunity,order:queued.order,actor:queued.actor,generation:queued.generation,turn:queued.decision.turn().clone()}).collect()
    }
    /// Admitted inputs not yet applied, ordered by `(at, order)`.
    pub fn pending_inputs(&self)->&[NormalizedInput] {&self.pending_inputs}
    /// Every admitted input in admission order.
    pub fn input_log(&self)->&[NormalizedInput] {&self.input_log}
    pub fn encounter_resources(&self)->&BTreeMap<(EncounterId,PlayerId),Vec<(ItemKindId,u16)>> {&self.encounter_resources}
    pub fn decisions(&self)->&[DecisionOutcome] {&self.decisions}
    pub fn lifecycle_events(&self,actor:PlayerId,after:u32,limit:u32)->Result<LifecyclePage,LifecycleHistoryError> {
        let Some(last)=self.lifecycle_last_sequence.get(actor.index()).copied() else {return Err(LifecycleHistoryError::UnknownActor {actor});};
        if limit==0||limit>MAX_EVENT_PAGE {return Err(LifecycleHistoryError::InvalidLimit {limit});}
        if after>last {return Err(LifecycleHistoryError::FutureCursor {after,latest_sequence:last});}
        let dropped=self.lifecycle_dropped_through[actor.index()];
        if after<dropped {return Err(LifecycleHistoryError::HistoryUnavailable {after,oldest_sequence:dropped.checked_add(1).unwrap_or(u32::MAX)});}
        let oldest_sequence=self.lifecycle_history.iter().find(|event|event.actor==actor).map_or_else(||dropped.checked_add(1).unwrap_or(u32::MAX),|event|event.sequence);
        let events:Vec<_>=self.lifecycle_history.iter().filter(|event|event.actor==actor&&event.sequence>after).take(usize::try_from(limit).expect("event page limit fits")).cloned().collect();
        let next_sequence=events.last().map_or(after,|event|event.sequence);
        Ok(LifecyclePage {events,oldest_sequence,next_sequence})
    }
    pub fn last_order(&self)->u32 {self.last_order}
    pub fn next_opportunity(&self)->u32 {self.next_opportunity}
    pub fn observe(&self,actor:PlayerId)->Result<Observation,String> {
        if actor.index()>=self.world.players.len() {return Err("unknown actor".into());}
        let mut observation=self.world.observe(actor);
        observation.scene=self.world.scene_status(actor,self.now);
        if let Some(offered)=self.world.live_battle_request(actor)? {observation.battle=Some(offered.request);}
        Ok(observation)
    }
    pub fn opportunities(&self)->Vec<Opportunity> {self.slots.iter().map(|slot|slot.opportunity.clone()).collect()}
    /// Order is assigned by the authoritative ingress. A client timestamp supplies no priority.
    pub fn submit_normalized(&mut self,input:NormalizedInput)->Result<(),String> {
        SimInstant::new(input.at.minute,input.at.subminute_millis)?;
        if let SessionInput::SetPlan {plan,..}=&input.input {SimInstant::new(plan.expires.minute,plan.expires.subminute_millis)?;}
        if input.at<self.now {return Err("input is before committed simulation time".into());}
        if input.order<=self.last_order {return Err("normalized input order must increase".into());}
        self.last_order=input.order;self.input_log.push(input.clone());self.pending_inputs.push(input);
        self.pending_inputs.sort_by_key(|input|(input.at,input.order));Ok(())
    }
    /// Includes retained capacity and nested buffers, with conservative B-tree node storage.
    /// The authoritative world's census and immutable packs are accounted for separately.
    pub fn resident_state_bytes(&self)->u64 {
        fn backing<T>(values:&Vec<T>)->u64 {u64::try_from(values.capacity()).expect("capacity fits").checked_mul(u64::try_from(std::mem::size_of::<T>()).expect("width fits")).expect("resident census overflow")}
        fn outcome_bytes(outcome:&a2_protocol::ActionOutcome)->u64 {backing(&outcome.loot)+backing(&outcome.learned)+backing(&outcome.events)+outcome.events.iter().map(|event|u64::try_from(event.capacity()).expect("event string fits")).sum::<u64>()}
        fn report_bytes(report:&TurnReport)->u64 {backing(&report.act_failures)}
        fn event_bytes(event:&LifecycleEvent)->u64 {match &event.outcome {
            LifecycleOutcome::Started {participants,report,..}|LifecycleOutcome::Interrupted {participants,report,..}=>backing(participants)+report_bytes(report),
            LifecycleOutcome::Completed {participants,report,evidence,..}=>backing(participants)+report_bytes(report)+outcome_bytes(evidence),
            LifecycleOutcome::Immediate {report,..}=>report_bytes(report),
            LifecycleOutcome::Refused {reason:LifecycleRefusal::Input {reason}|LifecycleRefusal::CombatFallback {reason}}=>u64::try_from(reason.capacity()).expect("refusal text fits"),
            LifecycleOutcome::Refused {reason:LifecycleRefusal::Turn {report}}=>report_bytes(report),
            LifecycleOutcome::Refused {reason:LifecycleRefusal::Superseded}=>0,
        }}
        fn origin_bytes(origin:&LifecycleOrigin)->u64 {a2_sim::memory::action_backing(&origin.activity_action)+backing(&origin.participants)+report_bytes(&origin.report)}
        fn plan_bytes(plan:&StandingPlan)->u64 {
            backing(&plan.allowed_activities)+backing(&plan.destinations)+backing(&plan.allowed_acts)+plan.allowed_acts.iter().map(a2_sim::memory::act_backing).sum::<u64>()+backing(&plan.resources)+backing(&plan.commitments)+a2_sim::memory::action_backing(&plan.fallback)
        }
        fn input_bytes(input:&NormalizedInput)->u64 {match &input.input {SessionInput::SetPlan {plan,..}=>plan_bytes(plan),SessionInput::Act {turn,..}=>a2_sim::memory::turn_backing(turn),_=>0}}
        let inline=std::mem::size_of::<Self>().checked_sub(std::mem::size_of::<World>()).expect("world is session member");
        u64::try_from(inline).expect("session size fits")+backing(&self.controls)+backing(&self.observed_debits)+self.controls.iter().map(|control|a2_sim::memory::tree_backing(&control.resource_spent)+control.plan.as_ref().map_or(0,plan_bytes)).sum::<u64>()
            +backing(&self.slots)+a2_sim::memory::tree_backing(&self.turns)+self.turns.values().map(|queued|a2_sim::memory::turn_backing(queued.decision.turn())+match &queued.decision {QueuedDecision::Combat {intent:a2_battle::ActionIntent {targets:a2_battle::TargetSpec::Actors(actors),..},..}=>backing(actors),_=>0}).sum::<u64>()
            +backing(&self.pending_inputs)+self.pending_inputs.iter().map(input_bytes).sum::<u64>()+backing(&self.input_log)+self.input_log.iter().map(input_bytes).sum::<u64>()
            +a2_sim::memory::tree_backing(&self.encounter_resources)+self.encounter_resources.values().map(backing).sum::<u64>()
            +backing(&self.decisions)+self.decisions.iter().map(|decision|match &decision.result {Ok(report)=>backing(&report.act_failures),Err(error)=>u64::try_from(error.capacity()).expect("error size fits")}).sum::<u64>()
            +u64::try_from(self.lifecycle_history.capacity()).expect("lifecycle capacity fits").checked_mul(u64::try_from(std::mem::size_of::<LifecycleEvent>()).expect("event width fits")).expect("lifecycle census overflow")+self.lifecycle_history.iter().map(event_bytes).sum::<u64>()
            +backing(&self.lifecycle_last_sequence)+backing(&self.lifecycle_dropped_through)+a2_sim::memory::tree_backing(&self.lifecycle_origins)+self.lifecycle_origins.values().map(origin_bytes).sum::<u64>()
    }
    pub fn checkpoint(&self)->Vec<u8> {
        let mut bytes=Vec::from(MAGIC);bytes.extend_from_slice(&SESSION_FORMAT.to_le_bytes());
        postcard::to_extend(self,bytes).expect("session serialization cannot fail")
    }
    pub fn digest(&self)->[u8;32] {*blake3::hash(&self.checkpoint()).as_bytes()}
    pub fn restore(content:&Content,battle:&BattlePack,bytes:&[u8])->Result<Self,String> {
        let header=bytes.get(..8).ok_or("truncated session header")?;
        if header[..4]!=MAGIC {return Err("not a game session".into());}
        let version=u32::from_le_bytes(header[4..8].try_into().expect("four bytes"));
        if version!=SESSION_FORMAT {return Err(format!("session format {version}, expected {SESSION_FORMAT}"));}
        let mut session:Self=postcard::from_bytes(&bytes[8..]).map_err(|error|error.to_string())?;
        session.world=World::restore_decoded(content,battle,session.world)?;
        if session.observed_debits.len()!=session.world.players.len()||!session.observed_debits.iter().eq(session.world.wallet_debits.iter())||session.controls.len()!=session.world.players.len()||session.now.minute!=session.world.time {return Err("session/world clock or population mismatch".into());}
        if !session.world.lifecycle_capture||!session.world.episode_transitions.is_empty()||session.lifecycle_history.len()>usize::try_from(MAX_RETAINED_LIFECYCLE_EVENTS).expect("lifecycle retention fits")||session.lifecycle_last_sequence.len()!=session.world.players.len()||session.lifecycle_dropped_through.len()!=session.world.players.len() {return Err("session lifecycle state is inconsistent".into());}
        let mut event_sequences=vec![0;session.world.players.len()];
        for event in &session.lifecycle_history {
            let Some(last)=event_sequences.get_mut(event.actor.index()) else {return Err("session lifecycle event actor is outside the population".into());};
            if event.sequence<=*last||event.sequence>session.lifecycle_last_sequence[event.actor.index()]||event.sequence<=session.lifecycle_dropped_through[event.actor.index()]||event.normalized_order>session.last_order||event.at>session.now {return Err("session lifecycle event ordering is inconsistent".into());}
            *last=event.sequence;
        }
        for index in 0..session.world.players.len() {
            if session.lifecycle_dropped_through[index]>session.lifecycle_last_sequence[index] {return Err("session lifecycle retention watermark is inconsistent".into());}
        }
        for ((actor,episode),origin) in &session.lifecycle_origins {
            let player=session.world.players.get(actor.index()).ok_or("session lifecycle origin actor is outside the population")?;
            if !player.activity.as_ref().is_some_and(|activity|activity.id==*episode)||origin.actor!=*actor||origin.order>session.last_order||origin.opportunity>=session.next_opportunity||origin.report.action_failure.is_some() {return Err("session lifecycle origin is inconsistent".into());}
        }
        if session.pending_inputs.windows(2).any(|pair|(pair[0].at,pair[0].order)>=(pair[1].at,pair[1].order))||session.pending_inputs.iter().any(|input|input.at<session.now||input.order>session.last_order) {return Err("session input ordering violated".into());}
        if session.input_log.windows(2).any(|pair|pair[0].order>=pair[1].order)||session.input_log.last().map_or(0,|input|input.order)!=session.last_order {return Err("session recorded ingress ordering violated".into());}
        if session.slots.windows(2).any(|pair|pair[0].opportunity.id>=pair[1].opportunity.id) {return Err("session opportunity ordering violated".into());}
        for slot in &session.slots {
            if let Some(context)=&slot.opportunity.encounter {
                let control=session.controls.get(slot.opportunity.actor.index()).ok_or("combat opportunity actor is outside the population")?;
                let offered=session.world.live_battle_request(slot.opportunity.actor)?.ok_or("combat opportunity has no scheduled clock")?;
                if !control.active||slot.opportunity.generation!=control.generation||context!=&offered.context||slot.opportunity.cutoff!=offered.cutoff||slot.opportunity.revision!=context.ready_tick||slot.opportunity.category!=Some(ActivityCategory::Combat) {return Err("combat opportunity clock context violated".into());}
            }
        }
        for (id,turn) in &session.turns {
            let slot=session.slots.iter().find(|slot|slot.opportunity.id==*id).ok_or("queued intention has no opportunity")?;
            if slot.opportunity.actor!=turn.actor||slot.opportunity.generation!=turn.generation||turn.order>session.last_order {return Err("queued intention authority violated".into());}
            match (&slot.opportunity.encounter,&turn.decision) {
                (None,QueuedDecision::Ordinary(_))=>{},
                (Some(_),QueuedDecision::Combat {turn,intent})=>{
                    let Action::BattleMove {instance,..}=&turn.action else {return Err("queued combat intention contains an ordinary action".into());};
                    if !turn.acts.is_empty()||intent.instance.0!=*instance||intent.ability.index()>=session.world.battle.abilities.len()||intent.stance.is_some()||matches!(&intent.targets,a2_battle::TargetSpec::Actors(actors) if actors.len()!=1) {return Err("queued combat intention source or target violated".into());}
                },
                _=>return Err("queued intention category differs from its opportunity".into()),
            }
        }
        for (index,control) in session.controls.iter().enumerate() {
            if control.active&&!matches!(session.world.players[index].controller,a2_sim::Controller::External(_)) {return Err("session control/world controller mismatch".into());}
            if let Some(plan)=&control.plan {
                if control.spent>plan.spending_limit||control.resource_spent.iter().any(|(kind,used)|plan.resources.iter().find(|limit|limit.kind==*kind).is_none_or(|limit|*used>limit.units)) {return Err("session plan ceiling accounting violated".into());}
            }else if control.spent!=0||!control.resource_spent.is_empty() {return Err("session resource counters have no plan".into());}

            let expected=control.plan.as_ref().map(|plan|a2_sim::world::ExternalConsent {expires:plan.expires,activities:plan.allowed_activities.clone(),commitments:plan.commitments.clone(),spending_remaining:plan.spending_limit-control.spent});
            if session.world.external_consent[index]!=expected {return Err("session/world authority projection differs".into());}
        }
        for slot in &session.slots {if slot.opportunity.actor.index()>=session.controls.len()||slot.opportunity.id>=session.next_opportunity||slot.opportunity.cutoff<session.now {return Err("session opportunity identity violated".into());}}
        Ok(session)
    }
    fn authorized(&self,actor:PlayerId,generation:AuthorityGeneration)->Result<(),String> {
        let control=self.controls.get(actor.index()).ok_or("unknown actor")?;
        if !control.active||control.generation!=generation {return Err("stale or revoked control generation".into());}
        if !self.world.players[actor.index()].is_alive() {return Err("actor is dead".into());}Ok(())
    }
    fn refresh_slots(&mut self) {
        let mut wanted=BTreeMap::new();
        for ((at,_),event) in &self.world.queue {if let EventKind::Wake {player,generation}=event {
            if self.controls[player.index()].active&&self.world.players[player.index()].is_alive()&&self.world.players[player.index()].wake_gen==*generation {
                wanted.entry(*player).or_insert((*at,*generation));
            }
        }}
        for actor in &self.world.decision_queue {if self.controls[actor.index()].active {wanted.insert(*actor,(self.world.time,self.world.players[actor.index()].wake_gen));}}
        if let Some(pending)=&self.world.pending {wanted.insert(pending.player,(self.world.time,self.world.players[pending.player.index()].wake_gen));}
        let mut battle_slots=BTreeMap::new();
        for (index,control) in self.controls.iter().enumerate() {if control.active {
            let actor=PlayerId(u32::try_from(index).expect("actor fits"));
            if self.world.encounter_for(actor).is_some() {wanted.remove(&actor);}
            if let Some(offered)=self.world.live_battle_request(actor).expect("retained battle projection is valid") {
                battle_slots.insert(actor,(offered.context,offered.cutoff));
            }
        }}
        self.slots.retain(|slot|if let Some(context)=&slot.opportunity.encounter {battle_slots.get(&slot.opportunity.actor).is_some_and(|(current,cutoff)|context==current&&slot.opportunity.cutoff==*cutoff&&slot.opportunity.generation==self.controls[slot.opportunity.actor.index()].generation)}else {wanted.get(&slot.opportunity.actor).is_some_and(|(at,generation)|slot.opportunity.cutoff==SimInstant::from(*at)&&slot.wake_generation==*generation&&slot.opportunity.generation==self.controls[slot.opportunity.actor.index()].generation)});
        for (actor,(cutoff,wake_generation)) in wanted {
            if self.slots.iter().any(|slot|slot.opportunity.actor==actor) {continue;}
            let id=self.next_opportunity;self.next_opportunity=self.next_opportunity.checked_add(1).expect("opportunity identity exhausted");
            self.slots.push(Slot {opportunity:Opportunity {id,actor,generation:self.controls[actor.index()].generation,opened:self.now,cutoff:cutoff.into(),revision:wake_generation,category:None,encounter:None},wake_generation});
        }
        for (actor,(context,cutoff)) in battle_slots {
            if self.slots.iter().any(|slot|slot.opportunity.actor==actor) {continue;}
            let id=self.next_opportunity;self.next_opportunity=self.next_opportunity.checked_add(1).expect("opportunity identity exhausted");
            self.slots.push(Slot {opportunity:Opportunity {id,actor,generation:self.controls[actor.index()].generation,opened:self.now,cutoff,revision:context.ready_tick,category:Some(ActivityCategory::Combat),encounter:Some(context)},wake_generation:self.world.players[actor.index()].wake_gen});
        }
        self.slots.sort_by_key(|slot|slot.opportunity.id);
    }
    fn emit_lifecycle(&mut self,order:u32,actor:PlayerId,generation:AuthorityGeneration,opportunity:u32,outcome:LifecycleOutcome,events:&mut Vec<LifecycleEvent>)->Result<(),String> {
        let sequence=self.lifecycle_last_sequence.get(actor.index()).copied().ok_or("lifecycle actor is outside the session population")?.checked_add(1).ok_or("lifecycle event sequence exhausted")?;
        self.lifecycle_last_sequence[actor.index()]=sequence;
        let event=LifecycleEvent {sequence,normalized_order:order,actor,generation,opportunity,at:self.now,outcome};
        self.lifecycle_history.push_back(event.clone());
        let limit=usize::try_from(MAX_RETAINED_LIFECYCLE_EVENTS).expect("lifecycle retention fits");
        if self.lifecycle_history.len()>limit {
            let removed=self.lifecycle_history.pop_front().expect("over-limit history has an oldest event");
            let dropped=&mut self.lifecycle_dropped_through[removed.actor.index()];
            *dropped=(*dropped).max(removed.sequence);
        }
        events.push(event);Ok(())
    }
    fn refused_input(&mut self,order:u32,actor:PlayerId,generation:AuthorityGeneration,opportunity:u32,reason:String,events:&mut Vec<LifecycleEvent>)->Result<(),String> {
        self.emit_lifecycle(order,actor,generation,opportunity,LifecycleOutcome::Refused {reason:LifecycleRefusal::Input {reason}},events)
    }
    fn refused_turn(&mut self,order:u32,actor:PlayerId,generation:AuthorityGeneration,opportunity:u32,report:TurnReport,events:&mut Vec<LifecycleEvent>)->Result<(),String> {
        self.emit_lifecycle(order,actor,generation,opportunity,LifecycleOutcome::Refused {reason:LifecycleRefusal::Turn {report}},events)
    }
    fn participants_for_episode(&self,episode:EpisodeId)->Vec<PlayerId> {
        self.world.players.iter().filter(|player|player.activity.as_ref().is_some_and(|activity|activity.id==episode)).map(|player|player.id).collect()
    }
    fn record_turn_application(&mut self,order:u32,actor:PlayerId,generation:AuthorityGeneration,opportunity:u32,action:&Action,previous_episode:Option<EpisodeId>,report:TurnReport,events:&mut Vec<LifecycleEvent>)->Result<(),String> {
        if report.action_failure.is_some() {return self.refused_turn(order,actor,generation,opportunity,report,events);}
        let activity=self.world.players[actor.index()].activity.clone();
        let is_battle_move=matches!(action,Action::BattleMove {..});
        let Some(activity)=activity else {
            return self.emit_lifecycle(order,actor,generation,opportunity,LifecycleOutcome::Immediate {episode:None,report},events);
        };
        let started=previous_episode!=Some(activity.id)&&activity.action==*action;
        if !started&&!(is_battle_move&&previous_episode==Some(activity.id)) {
            return self.emit_lifecycle(order,actor,generation,opportunity,LifecycleOutcome::Immediate {episode:None,report},events);
        }
        let participants=self.participants_for_episode(activity.id);
        if participants.is_empty() {return Err("accepted lifecycle episode has no active participant".into());}
        let outcome=if started {
            let origin=LifecycleOrigin {order,actor,generation,opportunity,activity_action:activity.action.clone(),participants:participants.clone(),report:report.clone()};
            if self.lifecycle_origins.insert((actor,activity.id),origin).is_some() {return Err("lifecycle episode already has an origin".into());}
            LifecycleOutcome::Started {episode:activity.id,participants,report}
        } else {LifecycleOutcome::Immediate {episode:Some(activity.id),report}};
        self.emit_lifecycle(order,actor,generation,opportunity,outcome,events)
    }
    fn collect_episode_transitions(&mut self,events:&mut Vec<LifecycleEvent>)->Result<(),String> {
        let transitions=self.world.take_episode_transitions();
        for transition in transitions {
            let Some(origin)=self.lifecycle_origins.remove(&(transition.player,transition.episode)) else {continue;};
            let outcome=match &transition.outcome {
                a2_sim::EpisodeTransitionOutcome::Completed {evidence}=>{
                    if evidence.action!=origin.activity_action {return Err("completed evidence action differs from its started episode".into());}
                    LifecycleOutcome::Completed {episode:transition.episode,participants:origin.participants,report:origin.report,evidence:evidence.clone()}
                }
                a2_sim::EpisodeTransitionOutcome::Interrupted=>LifecycleOutcome::Interrupted {episode:transition.episode,participants:origin.participants,report:origin.report,reason:LifecycleInterruption::ActivityInterrupted},
                a2_sim::EpisodeTransitionOutcome::Death=>LifecycleOutcome::Interrupted {episode:transition.episode,participants:origin.participants,report:origin.report,reason:LifecycleInterruption::Death},
            };
            self.emit_lifecycle(origin.order,origin.actor,origin.generation,origin.opportunity,outcome,events)?;
        }
        Ok(())
    }
    fn process_input(&mut self,input:&NormalizedInput,outcomes:&mut Vec<InputOutcome>,events:&mut Vec<LifecycleEvent>)->Result<Option<TurnReport>,String> {
        match &input.input {
            SessionInput::Admit {actor,name,population_limit}=>{
                let slot=u16::try_from(actor.0).map_err(|_|"external slot exceeds limit")?;
                self.world.admit_player(*actor,*name,*population_limit,slot)?;
                self.controls.push(Control {generation:AuthorityGeneration(1),active:true,plan:None,spent:0,resource_spent:BTreeMap::new()});
                self.observed_debits.push(0);
                self.lifecycle_last_sequence.push(0);
                self.lifecycle_dropped_through.push(0);
            }
            SessionInput::TakeControl {actor,generation}=>{
                let current=self.controls.get(actor.index()).ok_or("unknown actor")?;
                if generation.0<=current.generation.0 {return Err("control generation must increase".into());}
                self.world.setup_external(*actor,u16::try_from(actor.0).map_err(|_|"external slot exceeds limit")?)?;
                self.controls[actor.index()]=Control {generation:*generation,active:true,plan:None,spent:0,resource_spent:BTreeMap::new()};self.world.external_consent[actor.index()]=None;
            }
            SessionInput::RevokeControl {actor,generation}=>{
                let current=self.controls.get_mut(actor.index()).ok_or("unknown actor")?;
                if generation.0<=current.generation.0 {return Err("revocation generation must increase".into());}
                *current=Control {generation:*generation,active:false,plan:None,spent:0,resource_spent:BTreeMap::new()};self.world.external_consent[actor.index()]=None;
            }
            SessionInput::SetPlan {actor,generation,plan}=>{
                self.authorized(*actor,*generation)?;self.validate_plan(plan)?;
                if self.world.encounter_for(*actor).is_some() {return Err("standing plan cannot be replaced during committed combat".into());}
                self.world.apply_external_policy(*actor,plan.combat.clone()).map_err(|failure|format!("standing combat policy: {failure:?}"))?;
                self.world.external_consent[actor.index()]=Some(a2_sim::world::ExternalConsent {expires:plan.expires,activities:plan.allowed_activities.clone(),commitments:plan.commitments.clone(),spending_remaining:plan.spending_limit});
                self.controls[actor.index()].plan=Some(plan.clone());self.controls[actor.index()].spent=0;self.controls[actor.index()].resource_spent.clear();
            }
            SessionInput::MoveTo {actor,generation,scene,to}=>{
                self.authorized(*actor,*generation)?;
                self.world.move_to(*actor,*scene,*to,self.now)?;
            }
            SessionInput::Act {actor,generation,opportunity,turn}=>{
                self.authorized(*actor,*generation)?;
                let slot=self.slots.iter().find(|slot|slot.opportunity.id==*opportunity).ok_or("opportunity has settled or does not exist")?;
                if slot.opportunity.actor!=*actor||slot.opportunity.generation!=*generation||input.at<slot.opportunity.opened||input.at>slot.opportunity.cutoff {return Err("input outside its decision opportunity".into());}
                let decision=if let Some(context)=&slot.opportunity.encounter {
                    let intent=self.world.live_battle_intent(*actor,context,turn)?;
                    QueuedDecision::Combat {turn:turn.clone(),intent}
                } else {QueuedDecision::Ordinary(turn.clone())};
                if let Some(previous)=self.turns.insert(*opportunity,QueuedTurn {order:input.order,actor:*actor,generation:*generation,decision}) {
                    outcomes.push(InputOutcome {order:previous.order,at:self.now,stage:InputStage::Superseded,result:Err("intention superseded by a later admitted input".into())});
                    self.emit_lifecycle(previous.order,previous.actor,previous.generation,*opportunity,LifecycleOutcome::Refused {reason:LifecycleRefusal::Superseded},events)?;
                }
            }
            SessionInput::Pause {paused}=>self.paused=*paused,
        }
        self.refresh_slots();Ok(None)
    }
    fn validate_plan(&self,plan:&StandingPlan)->Result<(),String> {
        SimInstant::new(plan.expires.minute,plan.expires.subminute_millis)?;
        if plan.expires<=self.now {return Err("plan has expired".into());}
        if plan.allowed_activities.len()>5||plan.allowed_acts.len()>32||plan.destinations.len()>64||plan.commitments.len()>32||plan.resources.len()>64 {return Err("plan exceeds structural bounds".into());}
        if plan.destinations.iter().any(|id|id.index()>=self.world.locations.len())||plan.commitments.iter().any(|id|id.index()>=self.world.standing.commitments.len()) {return Err("plan contains unknown scope identity".into());}
        if plan.resources.iter().any(|ceiling|ceiling.kind.index()>=self.world.content.items.len())||plan.resources.iter().enumerate().any(|(at,ceiling)|plan.resources[..at].iter().any(|other|other.kind==ceiling.kind)) {return Err("resource ceilings contain unknown or duplicate item kinds".into());}
        if !matches!(plan.fallback,Action::Wait {minutes} if minutes>0)&&!matches!(plan.fallback,Action::Rest {hours} if hours>0) {return Err("fallback must be a positive wait or rest".into());}Ok(())
    }
    fn permits(&self,actor:PlayerId,turn:&Turn)->Result<(),String> {
        let control=&self.controls[actor.index()];
        let Some(plan)=&control.plan else {return Ok(());};
        if plan.expires<=self.now {return Err("plan has expired".into());}
        if !plan.allowed_activities.contains(&ActivityCategory::of(&turn.action)) {return Err("activity outside plan scope".into());}
        if let Action::Travel {to}=&turn.action&& !plan.destinations.contains(to) {return Err("destination outside plan scope".into());}
        if turn.acts.iter().any(|act|!plan.allowed_acts.contains(act)) {return Err("instant act outside plan scope".into());}
        if let Action::Relationship {commitment}|Action::Make {commission:Some(commitment),..}=&turn.action&& !plan.commitments.contains(commitment) {return Err("commitment outside plan scope".into());}
        Ok(())
    }
    fn apply_turn(&mut self,actor:PlayerId,turn:Turn)->Result<TurnReport,String> {
        self.permits(actor,&turn)?;
        let mut resource_debits=BTreeMap::<ItemKindId,u32>::new();
        for act in &turn.acts {
            let resource=match act {
                a2_protocol::Act::Use {kind,..}|a2_protocol::Act::Consume {kind,..}|a2_protocol::Act::Light {kind}|a2_protocol::Act::ThrowTreat {kind,..}=>Some((*kind,1)),
                a2_protocol::Act::Sell {item,qty,..}=>Some((*item,u32::from(*qty))),
                _=>None,
            };
            if let Some((kind,units))=resource {*resource_debits.entry(kind).or_default()+=units;}
        }
        if let Some(plan)=&self.controls[actor.index()].plan {for (kind,units) in &resource_debits {
            let permitted=plan.resources.iter().find(|limit|limit.kind==*kind).map_or(0,|limit|limit.units);
            let used=self.controls[actor.index()].resource_spent.get(kind).copied().unwrap_or(0);
            if used.checked_add(*units).is_none_or(|total|total>permitted) {return Err("plan resource ceiling exceeded".into());}
        }}
        let before=self.world.wallet_debits[actor.index()];
        if let Some(plan)=&self.controls[actor.index()].plan {
            let remaining=plan.spending_limit.checked_sub(self.controls[actor.index()].spent).ok_or("plan spending accounting violated")?;
            if self.world.external_turn_debit_quote(actor,&turn)?>remaining {return Err("plan spending ceiling exceeded".into());}
        }
        self.world.stop_scene_motion(actor,self.now);
        let acts=turn.acts.clone();let report=self.world.submit_external(actor,turn);
        if self.controls[actor.index()].plan.is_some() {for (index,act) in acts.iter().enumerate() {
            if report.act_failures.iter().any(|(failed,_)|usize::from(*failed)==index) {continue;}
            let resource=match act {a2_protocol::Act::Use {kind,..}|a2_protocol::Act::Consume {kind,..}|a2_protocol::Act::Light {kind}|a2_protocol::Act::ThrowTreat {kind,..}=>Some((*kind,1)),a2_protocol::Act::Sell {item,qty,..}=>Some((*item,u32::from(*qty))),_=>None};
            if let Some((kind,units))=resource {let used=self.controls[actor.index()].resource_spent.entry(kind).or_default();*used=used.checked_add(units).expect("admitted resource ceiling fits");}
        }}
        let debit=self.world.wallet_debits[actor.index()].checked_sub(before).expect("resolver debits never decrease");
        if let Some(plan)=&self.controls[actor.index()].plan {
            let spent=u64::from(self.controls[actor.index()].spent).checked_add(debit).expect("plan spending overflow");
            assert!(spent<=u64::from(plan.spending_limit),"resolver exceeded its admitted spending quote");
            self.controls[actor.index()].spent=u32::try_from(spent).expect("bounded spending fits");
        }
        self.observed_debits[actor.index()]=self.world.wallet_debits[actor.index()];
        self.sync_consent(actor);
        Ok(report)
    }

    fn settle_pending(&mut self,outcomes:&mut Vec<InputOutcome>,events:&mut Vec<LifecycleEvent>)->Result<(),String> {
        let Some(actor)=self.world.pending.as_ref().map(|pending|pending.player) else {return Ok(());};
        self.refresh_slots();
        let slot=self.slots.iter().find(|slot|slot.opportunity.actor==actor).map(|slot|slot.opportunity.id);
        if let Some(id)=slot&&let Some(command)=self.turns.remove(&id) {
            let previous_episode=self.world.players[actor.index()].activity.as_ref().map(|activity|activity.id);
            let action=command.decision.turn().action.clone();
            let result=self.authorized(actor,command.generation).and_then(|_|self.apply_turn(actor,command.decision.into_turn()));
            self.collect_episode_transitions(events)?;
            let stage=if result.is_ok(){InputStage::Applied}else{InputStage::Rejected};
            match &result {
                Ok(report)=>self.record_turn_application(command.order,actor,command.generation,id,&action,previous_episode,report.clone(),events)?,
                Err(reason)=>self.refused_input(command.order,actor,command.generation,id,reason.clone(),events)?,
            }
            self.decisions.push(DecisionOutcome {at:self.now,actor,opportunity:slot,standing:false,result:result.clone()});
            outcomes.push(InputOutcome {order:command.order,at:self.now,stage,result:result.map(Some)});
        }
        if self.world.pending.is_some() {
            if self.world.pending_battle.is_some() {self.world.resolve_pending_by_habit();}
            else {
                let plan=self.controls[actor.index()].plan.as_ref().filter(|plan|plan.expires>self.now).cloned();
                let fallback=plan.as_ref().map_or(Action::Wait {minutes:self.world.content.world_physics.rejected_turn_wait_minutes},|plan|plan.fallback.clone());
                let turn=match &plan {
                    Some(plan) if plan.mode==PlanMode::AuthorizedAutonomy=>a2_agent::decide(&self.world.observe(actor),&self.world.content),
                    Some(plan) if plan.mode==PlanMode::SeekSafety=>{
                        let observation=self.world.observe(actor);
                        Turn {acts:Vec::new(),action:a2_agent::safety_step(&observation,&self.world.content).map_or(fallback.clone(),|to|Action::Travel {to})}
                    }
                    None=>{
                        let observation=self.world.observe(actor);
                        Turn {acts:Vec::new(),action:a2_agent::safety_step(&observation,&self.world.content).map_or(fallback.clone(),|to|Action::Travel {to})}
                    }
                    _=>Turn {acts:Vec::new(),action:fallback.clone()},
                };
                let result=self.apply_turn(actor,turn);
                self.decisions.push(DecisionOutcome {at:self.now,actor,opportunity:slot,standing:true,result:result.clone()});
                if result.is_err()||self.world.pending.is_some() {
                    let baseline=Turn {acts:Vec::new(),action:Action::Wait {minutes:self.world.content.world_physics.rejected_turn_wait_minutes}};
                    let report=self.world.submit_external(actor,baseline);
                    self.decisions.push(DecisionOutcome {at:self.now,actor,opportunity:slot,standing:true,result:Ok(report)});
                }
                if self.world.pending.is_some() {self.world.resolve_pending_by_habit();}
            }
        }
        self.collect_episode_transitions(events)?;
        if let Some(id)=slot {self.slots.retain(|slot|slot.opportunity.id!=id);}
        self.refresh_slots();
        Ok(())
    }
    fn sync_consent(&mut self,actor:PlayerId) {
        let control=&self.controls[actor.index()];
        self.world.external_consent[actor.index()]=control.plan.as_ref().map(|plan|a2_sim::world::ExternalConsent {expires:plan.expires,activities:plan.allowed_activities.clone(),commitments:plan.commitments.clone(),spending_remaining:plan.spending_limit.checked_sub(control.spent).expect("spending remains within ceiling")});
    }
    fn reconcile_debits(&mut self) {
        for index in 0..self.controls.len() {
            let debit=self.world.wallet_debits[index].checked_sub(self.observed_debits[index]).expect("gross debits never decrease");
            if let Some(plan)=&self.controls[index].plan {let spent=u64::from(self.controls[index].spent).checked_add(debit).expect("plan spending overflow");assert!(spent<=u64::from(plan.spending_limit),"world admission exceeded group spending permission");self.controls[index].spent=u32::try_from(spent).expect("authorized spending fits");if debit>0 {self.sync_consent(PlayerId(u32::try_from(index).expect("actor fits")));}}
            self.observed_debits[index]=self.world.wallet_debits[index];
        }
    }
    fn discard_orphaned_turns(&mut self,outcomes:&mut Vec<InputOutcome>,events:&mut Vec<LifecycleEvent>)->Result<(),String> {
        let orphaned:Vec<_>=self.turns.keys().copied().filter(|id|!self.slots.iter().any(|slot|slot.opportunity.id==*id)).collect();
        for id in orphaned {let command=self.turns.remove(&id).expect("queued turn exists");self.refused_input(command.order,command.actor,command.generation,id,"decision opportunity invalidated".into(),events)?;outcomes.push(InputOutcome {order:command.order,at:self.now,stage:InputStage::Rejected,result:Err("decision opportunity invalidated".into())});}
        Ok(())
    }
    fn live_candidates(&mut self,outcomes:&mut Vec<InputOutcome>,events:&mut Vec<LifecycleEvent>)->Result<Vec<a2_sim::encounters::LiveBattleIntent>,String> {
        let due:Vec<_>=self.slots.iter().filter(|slot|slot.opportunity.encounter.is_some()&&slot.opportunity.cutoff<=self.now).map(|slot|slot.opportunity.clone()).collect();
        let mut candidates=Vec::new();
        for slot in due {
            let Some(command)=self.turns.get(&slot.id) else {continue;};
            let result=self.authorized(command.actor,command.generation).and_then(|_|self.permits(command.actor,command.decision.turn()));
            if let Err(reason)=result {
                let command=self.turns.remove(&slot.id).expect("queued command exists");
                self.refused_input(command.order,command.actor,command.generation,slot.id,reason.clone(),events)?;
                outcomes.push(InputOutcome {order:command.order,at:self.now,stage:InputStage::Rejected,result:Err(reason)});continue;
            }
            let QueuedDecision::Combat {intent,..}=&command.decision else {return Err("battle opportunity contains an ordinary queued turn".into());};
            candidates.push(a2_sim::encounters::LiveBattleIntent {context:slot.encounter.expect("battle slot has context"),actor:command.actor,intent:intent.clone()});
        }
        Ok(candidates)
    }

    fn settle_live_consumptions(&mut self,consumptions:Vec<a2_sim::encounters::LiveBattleConsumption>,outcomes:&mut Vec<InputOutcome>,events:&mut Vec<LifecycleEvent>)->Result<(),String> {
        for consumed in consumptions {
            let slot=self.slots.iter().find(|slot|slot.opportunity.actor==consumed.actor&&slot.opportunity.encounter.as_ref()==Some(&consumed.context)).map(|slot|slot.opportunity.clone()).ok_or("consumed combat intention has no matching opportunity")?;
            let command=self.turns.remove(&slot.id).ok_or("consumed combat intention has no queued command")?;
            let result=consumed.result.map(|()|TurnReport {act_failures:Vec::new(),action_failure:None}).map_err(|reason|format!("combat intention replaced by doctrine: {reason:?}"));
            self.decisions.push(DecisionOutcome {at:self.now,actor:command.actor,opportunity:Some(slot.id),standing:false,result:result.clone()});
            let stage=if result.is_ok() {InputStage::Applied}else{InputStage::Rejected};
            match &result {
                Ok(report)=>self.emit_lifecycle(command.order,command.actor,command.generation,slot.id,LifecycleOutcome::Immediate {episode:Some(consumed.context.episode),report:report.clone()},events)?,
                Err(reason)=>self.emit_lifecycle(command.order,command.actor,command.generation,slot.id,LifecycleOutcome::Refused {reason:LifecycleRefusal::CombatFallback {reason:reason.clone()}},events)?,
            }
            outcomes.push(InputOutcome {order:command.order,at:self.now,stage,result:result.map(Some)});
        }
        Ok(())
    }
    fn reconcile_encounter_resources(&mut self)->Result<(),String> {
        let bindings:Vec<_>=self.world.active_encounters.iter().flat_map(|encounter|encounter.participants.iter().map(|actor|(encounter.id,encounter.settled,*actor))).collect();
        for (id,settled,actor) in bindings {
            let key=(id,actor);
            if !self.encounter_resources.contains_key(&key) {
                if !settled&&let Some(plan)=&self.controls[actor.index()].plan {
                    let remaining:Vec<_>=plan.resources.iter().map(|limit|{
                        let used=self.controls[actor.index()].resource_spent.get(&limit.kind).copied().unwrap_or(0);
                        let quantity=limit.units.checked_sub(used).expect("resource accounting stays below ceiling");
                        (limit.kind,u16::try_from(quantity.min(u32::from(u16::MAX))).expect("battle quantity fits"))
                    }).collect();
                    self.world.cap_encounter_supplies(id,actor,&remaining)?;
                }
                self.encounter_resources.insert(key,Vec::new());
            }
            let consumed=self.world.encounter_consumed(id,actor)?;
            let prior=self.encounter_resources.get(&key).expect("encounter resource watermark exists");
            if self.controls[actor.index()].plan.is_some() {for (kind,quantity) in &consumed {
                let before=prior.iter().find(|(held,_)|held==kind).map_or(0,|(_,quantity)|*quantity);
                let delta=quantity.checked_sub(before).ok_or("encounter consumption watermark decreased")?;
                let used=self.controls[actor.index()].resource_spent.entry(*kind).or_default();
                *used=used.checked_add(u32::from(delta)).ok_or("plan resource accounting overflow")?;
            }}
            self.encounter_resources.insert(key,consumed);
        }
        self.encounter_resources.retain(|(id,_),_|self.world.active_encounters.iter().any(|encounter|encounter.id==*id));Ok(())
    }
    fn next_due(&self)->Option<SimInstant> {
        let input=self.pending_inputs.first().filter(|input|input.after<=self.position).map(|input|input.at);
        if self.paused {return input.filter(|at|*at<=self.now);}
        let world=if self.world.pending.is_some()||!self.world.decision_queue.is_empty() {Some(self.now)} else if self.world.ended.is_none() {self.world.queue.first_key_value().map(|((at,_),_)|SimInstant::from(*at))}else{None};
        [input,world,self.world.next_encounter_instant()].into_iter().flatten().min()
    }
    /// Inputs already assigned at a cutoff precede its settlement. A later admission cannot rewrite it.
    pub fn advance_through(&mut self,horizon:SimInstant,budget:u32)->Result<AdvanceResult,String> {
        SimInstant::new(horizon.minute,horizon.subminute_millis)?;
        if horizon<self.now {return Err("simulation horizon cannot rewind".into());}
        if budget==0 {return Err("work budget must be positive".into());}
        let mut work=0;let mut outcomes=Vec::new();let mut lifecycle_events=Vec::new();let decision_start=self.decisions.len();
        while work<budget {
            let Some(next)=self.next_due().filter(|next|*next<=horizon) else {break;};
            if self.pending_inputs.first().is_some_and(|input|input.at<next&&input.after>self.position) {return Err("input causal application position cannot be reached at its instant".into());}
            if next.minute>self.world.time {
                let earlier=self.world.queue.first_key_value().is_some_and(|((at,_),_)|*at<=next.minute)&&self.world.ended.is_none();
                if !earlier {self.world.advance_idle_clock(next.minute)?;}
            }
            self.now=self.now.max(next);
            self.world.settle_scene(self.now);
            if self.pending_inputs.first().is_some_and(|input|input.at<=self.now&&input.after<=self.position) {
                let input=self.pending_inputs.remove(0);let result=self.process_input(&input,&mut outcomes,&mut lifecycle_events);
                if let Err(reason)=&result&&let SessionInput::Act {actor,generation,opportunity,..}=&input.input&&actor.index()<self.controls.len() {self.refused_input(input.order,*actor,*generation,*opportunity,reason.clone(),&mut lifecycle_events)?;}
                let stage=if result.is_err(){InputStage::Rejected}else if matches!(input.input,SessionInput::Act {..}) {InputStage::Scheduled}else{InputStage::Applied};
                outcomes.push(InputOutcome {order:input.order,at:self.now,stage,result});self.discard_orphaned_turns(&mut outcomes,&mut lifecycle_events)?;work+=1;self.position=self.position.checked_add(1).expect("session causal position exhausted");continue;
            }
            if self.world.pending.is_some() {self.settle_pending(&mut outcomes,&mut lifecycle_events)?;self.reconcile_debits();self.reconcile_encounter_resources()?;work+=1;self.position=self.position.checked_add(1).expect("session causal position exhausted");continue;}
            if self.world.next_encounter_instant().is_some_and(|at|at<=self.now) {
                let candidates=self.live_candidates(&mut outcomes,&mut lifecycle_events)?;
                let advanced=self.world.advance_encounters_with_intents(self.now,1,&candidates)?;
                self.settle_live_consumptions(advanced.consumptions,&mut outcomes,&mut lifecycle_events)?;
                let used=advanced.work;
                if used==0 {return Err("encounter reported due work without advancing".into());}work+=used;
                self.collect_episode_transitions(&mut lifecycle_events)?;
            }else {let used=self.world.advance_bounded(self.now.minute,1);if used==0 {return Err("scheduler reported due work without advancing".into());}work+=used;self.collect_episode_transitions(&mut lifecycle_events)?;}
            self.position=self.position.checked_add(1).expect("session causal position exhausted");
            self.reconcile_debits();self.reconcile_encounter_resources()?;self.refresh_slots();self.discard_orphaned_turns(&mut outcomes,&mut lifecycle_events)?;
        }
        if self.pending_inputs.first().is_some_and(|input|input.at<=horizon&&input.after>self.position)&&self.next_due().is_none() {return Err("input causal application position has no preceding work".into());}
        let more_due=self.next_due().is_some_and(|next|next<=horizon);
        if !more_due&&!self.paused {
            self.world.advance_idle_clock(horizon.minute)?;self.now=horizon;self.world.settle_scene(self.now);self.refresh_slots();
        }
        Ok(AdvanceResult {now:self.now,work,more_due,outcomes,lifecycle_events,decisions:self.decisions[decision_start..].to_vec()})
    }
}
#[cfg(test)] mod tests;
#[cfg(test)] mod tolbana_tests;

#[cfg(test)] mod movement_tests;
