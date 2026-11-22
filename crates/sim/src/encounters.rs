//! Retained combat owns its mutable bodies until an ordered, one-time settlement.

use a2_base::{SimInstant,SimTime};
use a2_base::ids::*;
use a2_base::fixed::mul_div;
use a2_battle::{Battle,ActorId,ActionIntent,Decider,Doctrine,LifeState,Recorder};
use a2_battle::engine::{BoundedStep,BoundaryEvent,BoundaryReceipt};
use a2_content::DrawKind;
use serde::{Serialize,Deserialize};
use crate::{World,state::*,combat::{Met,PreparedEngagement},rng::RngTag};

#[derive(Default)]
pub(crate) struct EncounterReads(std::sync::Mutex<Vec<EncounterRead>>);
struct EncounterRead {id:EncounterId,bytes:Vec<u8>,snapshots:a2_battle::engine::BattleSnapshots,read:std::sync::Arc<a2_battle::engine::BattleSnapshotRead>}
impl Clone for EncounterReads {fn clone(&self)->Self {Self::default()}}
impl PartialEq for EncounterReads {fn eq(&self,_other:&Self)->bool {true}}
impl Eq for EncounterReads {}
impl std::fmt::Debug for EncounterReads {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {f.write_str("EncounterReads")}}
impl EncounterReads {
    fn lock(&self)->std::sync::MutexGuard<'_,Vec<EncounterRead>> {self.0.lock().expect("encounter projection cache lock poisoned")}
    fn retain(&self,encounters:&[ActiveEncounter]) {self.lock().retain(|entry|encounters.iter().any(|encounter|encounter.id==entry.id));}
    pub(crate) fn backing(&self)->u64 {
        let entries=self.lock();
        crate::memory::vec_backing(&entries)+entries.iter().map(|entry|crate::memory::vec_backing(&entry.bytes)+entry.read.resident_state_bytes()+u64::try_from(2*std::mem::size_of::<usize>()).expect("Arc header fits")).sum::<u64>()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub struct EncounterId {pub episode:EpisodeId,pub index:u16}

/// The body remains owned while an encounter frame is temporarily removed to reduce it.
#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct EncounterBinding {pub id:EncounterId,pub actor:ActorId,pub instant:SimInstant,pub terminal:bool}

#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct PendingBoundary {pub id:EncounterId,pub at:SimInstant,pub event:BoundaryEvent,pub cause:Option<StressCauseId>,pub source:Option<EventId>}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ScheduledEncounter {pub at:SimInstant,pub monster:MonsterId,pub count:u16,pub boss:Option<BossId>,pub index:u16,pub decision:Option<EventId>,pub depletes_pool:bool}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct BossContinuation {pub boss:BossId,pub leader:PlayerId,pub raid:Option<RaidId>,pub prepared:Vec<(u16,i32,a2_base::Permille)>,pub attempt:EventId}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub(crate) enum EncounterOwner {World(PreparedEngagement),Players(crate::violence::PendingViolence)}

impl EncounterOwner {
    pub(crate) fn setup(&self)->&a2_battle::Setup {match self {Self::World(world)=>&world.setup,Self::Players(players)=>&players.battle.setup}}
    fn setup_mut(&mut self)->&mut a2_battle::Setup {match self {Self::World(world)=>&mut world.setup,Self::Players(players)=>&mut players.battle.setup}}
    fn origins(&self)->&[crate::bridge::WoundOrigin] {match self {Self::World(world)=>&world.origins,Self::Players(players)=>&players.battle.origins}}
    fn starting_hp(&self)->&[u32] {match self {Self::World(world)=>&world.starting_hp,Self::Players(players)=>&players.battle.starting_hp}}
    fn location(&self)->LocationId {match self {Self::World(world)=>world.location,Self::Players(players)=>players.battle.location}}
    fn world(&self)->Option<&PreparedEngagement> {match self {Self::World(world)=>Some(world),Self::Players(_)=>None}}
}

/// The original activity budget remains exact; combat overruns postpone completion
/// and never produce additional work or retroactively schedule another meeting.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct EpisodeContinuation {
    pub activity:Activity,pub leader:PlayerId,pub members:Vec<PlayerId>,pub origin:LocationId,
    pub destination:LocationId,pub party:Option<PartyId>,pub raid:Option<RaidId>,
    pub encounters:Vec<ScheduledEncounter>,pub next_index:u16,pub wins:u16,pub danger_total:u32,
    pub retreated:bool,pub consumed_remedies:u32,pub fighting_millis:u64,
    pub(crate) before:Vec<crate::verbs::EpisodeBefore>,
    pub finished_work:Option<u32>,pub room_cursor:u16,pub rooms_pending:bool,
    pub secondary_anchor:SimInstant,
    pub trap_cursor:u16,pub traps_pending:bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn live_world(count:u16)->World {
        let mut content=crate::combat::tests::fixture_content(count);
        content.tuning.max_episode_minutes=60;
        content.locations[0].encounters_per_hour=1;
        content.conditions.push(a2_content::ConditionDef {id:ConditionId(0),name:"hungry".into(),title:"Hungry".into(),slot:None,describe:"Hungry".into(),lasts_minutes:1,graded:true,modifiers:Vec::new(),in_a_fight:None,then:None});
        let mut world=crate::combat::tests::world_of(&content);world.queue.clear();world.live_encounters=true;
        for player in &mut world.players {player.controller=Controller::External(u16::try_from(player.id.0).unwrap());player.policy.retreat_below=a2_base::Permille::new(999);}
        world
    }

    fn hunt(world:&mut World,player:PlayerId) {
        let id=EpisodeId(world.next_episode);world.next_episode+=1;
        world.players[player.index()].activity=Some(Activity {id,action:a2_protocol::Action::Hunt {hours:1},started:world.time,ends:world.time.plus_minutes(60),attribution:Default::default(),expedition:None});
        world.begin_live_episode(player);
    }

    #[test]
    fn retained_encounter_admission_seals_each_crossed_fame_day() {
        let mut world=live_world(1);world.move_clock(SimTime(359));hunt(&mut world,PlayerId(0));
        world.live_episodes[0].encounters[0].at=SimTime(360).into();
        assert_eq!(world.advance_encounters_through(SimTime(360).into(),1).unwrap(),1);
        assert_eq!(world.time,SimTime(360));
        assert_eq!(world.fame_series(PlayerId(0)),&[crate::state::FameDay {day:0,fame:0},crate::state::FameDay {day:1,fame:0}]);
        let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();
        assert_eq!(restored.hash(),world.hash());
    }

    #[test]
    fn retained_snapshot_decoder_matches_full_pack_verification_each_occurrence() {
        let mut cached=live_world(1);hunt(&mut cached,PlayerId(0));
        let mut verified=cached.clone();
        let mut checked_accounting=false;
        loop {
            verified.battle_snapshots.0=None;
            verified.encounter_reads.lock().clear();
            let next=cached.next_encounter_instant().unwrap();
            for encounter in &cached.active_encounters {
                let engine=Battle::try_restore(&cached.battle,&encounter.engine_snapshot).unwrap();
                let read=cached.encounter_read(encounter).unwrap();
                assert_eq!(read.is_over(),engine.is_over());assert_eq!(read.due_tick(),engine.next_tick().unwrap_or(engine.now()));
                for (slot,actor) in engine.carryover().iter().enumerate() {assert_eq!(read.consumed(ActorId(u16::try_from(slot).unwrap())).unwrap(),actor.consumed);}
            }
            if !checked_accounting&&!cached.encounter_reads.lock().is_empty() {
                let backing=cached.encounter_reads.backing();assert!(backing>0);
                let before=crate::memory::state_allocation_bound(&cached);
                let held=std::mem::take(&mut *cached.encounter_reads.lock());
                assert_eq!(before-crate::memory::state_allocation_bound(&cached),backing);
                *cached.encounter_reads.lock()=held;checked_accounting=true;
            }
            assert_eq!(verified.next_encounter_instant(),Some(next));
            cached.advance_encounters_through(next,1).unwrap();
            verified.advance_encounters_through(next,1).unwrap();
            assert_eq!(cached.snapshot(),verified.snapshot());
            assert_eq!(cached,verified);
            if !cached.active_encounters.is_empty()&&cached.active_encounters.iter().all(|encounter|encounter.settled) {break;}
        }
        assert!(checked_accounting);
        cached.next_encounter_instant();
        cached.encounter_read(&cached.active_encounters[0]).unwrap();
        assert!(!cached.encounter_reads.lock().is_empty());
        let retained=cached.active_encounters.remove(0);cached.next_encounter_instant();assert!(cached.encounter_reads.lock().is_empty());
        cached.active_encounters.push(retained);
        cached.encounter_read(&cached.active_encounters[0]).unwrap();
        let original=cached.active_encounters[0].engine_snapshot.clone();cached.active_encounters[0].engine_snapshot[8]^=1;
        assert!(cached.encounter_read(&cached.active_encounters[0]).is_err());cached.active_encounters[0].engine_snapshot=original;
        let mut changed=cached.battle.clone();
        std::sync::Arc::make_mut(&mut changed).tags.push("changed".into());
        cached.battle=changed;
        assert!(cached.encounter_read(&cached.active_encounters[0]).is_err());
        assert!(cached.battle_snapshots().uses(&cached.battle));
        assert!(cached.battle_snapshots().try_restore(&cached.active_encounters[0].engine_snapshot).is_err());
    }

    #[test]
    fn retained_encounters_restart_between_every_occurrence_and_settle_once() {
        let mut world=live_world(1);hunt(&mut world,PlayerId(0));
        let content=world.content.clone();let pack=world.battle.clone();
        world.advance_encounters_through(SimInstant::ZERO,1).unwrap();
        assert_eq!(world.active_encounters.len(),1,"the meeting starts at activity admission");
        let setup=world.active_encounters[0].owner.setup().clone();let starting_hp=world.players[0].body.hp;
        let expected=a2_battle::resolve(&pack,&setup,&mut Doctrine::new(&pack),Recorder::Log);
        let mut peak=0;
        while world.active_encounters.iter().any(|encounter|!encounter.settled) {
            let next=world.next_encounter_instant().unwrap();
            world.advance_encounters_through(next,1).unwrap();
            peak=peak.max(world.active_encounters[0].engine_snapshot.len());
            world=World::restore(&content,&pack,&world.snapshot()).unwrap();
        }
        let encounter=&world.active_encounters[0];let engine=Battle::try_restore(&pack,&encounter.engine_snapshot).unwrap();
        assert_eq!(engine.carryover(),expected.carryover);
        let hp=world.aftermath_at_hp(PlayerId(0),&expected.carryover[0],&setup.combatants[0],&encounter.owner.origins(),starting_hp).hp;
        assert_eq!(world.players[0].body.hp,hp,"intermediate projection does not apply final damage twice");
        let settled=world.hash();assert_eq!(world.advance_encounters_through(SimTime(60).into(),100).unwrap(),0);assert_eq!(world.hash(),settled);
        eprintln!("retained encounter peak engine bytes={peak}, duration_ticks={}, duration_millis={}",expected.duration,u64::from(expected.duration)*u64::from(world.battle_tick_millis));
    }

    #[test]
    fn encounter_read_hooks_are_parity_neutral() {
        let mut world=live_world(1);hunt(&mut world,PlayerId(0));
        world.advance_encounters_through(SimInstant::ZERO,1).unwrap();
        assert_eq!(world.active_encounters.len(),1);assert_eq!(world.live_episodes.len(),1);
        let (hash,snapshot)=(world.hash(),world.snapshot());
        let encounter=&world.active_encounters[0];
        assert_eq!(encounter.owner_kind(),EncounterOwnerKind::World);
        assert_eq!(encounter.owner_setup(),encounter.owner.setup());
        let nerve=encounter.nerve_watermarks();assert_eq!(nerve.stress,encounter.nerve.stress);assert_eq!(nerve.sources.len(),encounter.nerve.sources.len());
        let before=world.live_episodes[0].before_views();
        assert_eq!(before.len(),world.live_episodes[0].before.len());assert_eq!(before[0].id,PlayerId(0));
        assert_eq!(world.hash(),hash);assert_eq!(world.snapshot(),snapshot);
        let mut reference=world.clone();
        world.advance_encounters_through(SimTime(2).into(),200).unwrap();reference.advance_encounters_through(SimTime(2).into(),200).unwrap();
        for encounter in &world.active_encounters {let _=(encounter.owner_kind(),encounter.nerve_watermarks());}
        assert_eq!(world.hash(),reference.hash());
    }

    #[test]
    fn independent_encounters_progress_and_preserve_single_body_ownership() {
        let mut world=live_world(2);hunt(&mut world,PlayerId(0));hunt(&mut world,PlayerId(1));
        while world.active_encounters.len()<2 {assert_eq!(world.advance_encounters_through(SimInstant::ZERO,1).unwrap(),1);}
        assert_eq!(world.active_encounters.len(),2);
        let initial:Vec<_>=world.active_encounters.iter().map(|encounter|encounter.engine_snapshot.clone()).collect();
        world.advance_encounters_through(SimTime(1).into(),100).unwrap();
        assert!(world.active_encounters.iter().zip(&initial).all(|(encounter,before)|encounter.engine_snapshot!=*before));
        world.validate_live_encounters().unwrap();
        let mut corrupt=world.clone();let duplicate=corrupt.active_encounters[0].participants[0];corrupt.active_encounters[1].participants[0]=duplicate;
        assert!(corrupt.validate_live_encounters().is_err());
    }

    #[test]
    fn zero_budget_preserves_time_and_continuation() {
        let mut world=live_world(1);hunt(&mut world,PlayerId(0));
        let before=world.snapshot();assert_eq!(world.advance_encounters_through(SimTime(60).into(),0).unwrap(),0);assert_eq!(before,world.snapshot());
    }

    #[test]
    fn a_non_grid_world_boundary_keeps_the_2048_millisecond_frontier_after_restore() {
        let mut world=live_world(1);world.battle_tick_millis=2048;std::sync::Arc::make_mut(&mut world.content).world_physics.battle_tick_millis=2048;world.content_fp=world.content.fingerprint();
        hunt(&mut world,PlayerId(0));world.advance_encounters_through(SimTime(1).into(),200).unwrap();assert!(!world.active_encounters[0].settled);
        let before=Battle::try_restore(&world.battle,&world.active_encounters[0].engine_snapshot).unwrap().state().queue.clone().into_sorted_vec();
        world.time=SimTime(1);assert!(world.encounter_felt_stress(PlayerId(0),3,None,None));
        let boundary=a2_base::SimInstant::new(SimTime(1),0).unwrap();assert_eq!(world.next_encounter_instant(),Some(boundary));world.advance_encounters_through(boundary,1).unwrap();
        let engine=Battle::try_restore(&world.battle,&world.active_encounters[0].engine_snapshot).unwrap();assert_eq!(engine.state().queue.clone().into_sorted_vec(),before,"delivery through 60000ms runs no future native occurrence");assert_eq!(engine.now(),30);assert_eq!(world.active_encounters[0].frontier,boundary);
        let content=world.content.clone();let pack=world.battle.clone();world=World::restore(&content,&pack,&world.snapshot()).unwrap();
        let mut whole=World::restore(&content,&pack,&world.snapshot()).unwrap();whole.advance_encounters_through(SimTime(60).into(),u32::MAX).unwrap();
        let mut previous=boundary;
        while world.active_encounters.iter().any(|encounter|!encounter.settled) {
            let next=world.next_encounter_instant().unwrap();assert!(next>=previous,"world boundaries cannot backdate subsequent engine work");previous=next;
            world.advance_encounters_through(next,1).unwrap();world=World::restore(&content,&pack,&world.snapshot()).unwrap();
        }
        assert_eq!(world.hash(),whole.hash(),"between-tick delivery preserves sliced and unsliced execution");
    }

    #[test]
    fn publication_conditions_follow_the_body_owner_and_replay_after_restore() {
        let mut world=live_world(1);world.players[0].policy.retreat_below=a2_base::Permille::ZERO;hunt(&mut world,PlayerId(0));world.advance_encounters_through(SimInstant::ZERO,1).unwrap();
        let encounter=world.active_encounters.remove(0);
        world.apply_condition_lasting(PlayerId(0),ConditionId(0),2,60);
        assert!(!world.encounter_boundaries.is_empty(),"condition callbacks still find the removed body's owner");
        assert!(world.encounter_boundaries.iter().any(|boundary|matches!(boundary.event,BoundaryEvent::CarriedStatus {stacks:2,..})));
        world.active_encounters.push(encounter);
        let content=world.content.clone();let pack=world.battle.clone();
        while world.active_encounters.iter().any(|encounter|!encounter.settled) {
            world=World::restore(&content,&pack,&world.snapshot()).unwrap();
            let next=world.next_encounter_instant().unwrap();world.advance_encounters_through(next,1).unwrap();
        }
        assert!(world.encounter_boundaries.is_empty());
        let encounter=&world.active_encounters[0];let prepared=encounter.owner.world().unwrap();
        let mut terminal=Battle::try_restore(&pack,&encounter.engine_snapshot).unwrap();
        let BoundedStep::Done(expected)=terminal.advance_through(u32::MAX,1) else {panic!("encounter must be terminal");};
        let record=crate::bridge::FightRecord {id:FightId(0),started:encounter.anchor.minute,time:world.time,episode:prepared.episode,encounter_index:prepared.index,location:prepared.location,raid:None,expedition:None,monster:MonsterId(0),count:1,boss:None,players:encounter.participants.clone(),setup:prepared.setup.clone(),result:crate::bridge::FightResult::Stalemate,events:Vec::new(),significance:0,digest:expected.state_digest,choices:encounter.choices.clone(),boundaries:encounter.boundaries.clone(),rewards:Vec::new()};
        let replayed=record.resolve(&pack,Recorder::Log);
        assert_eq!(record.digest,replayed.state_digest);
        assert!(record.boundaries.iter().any(|boundary|matches!(boundary.event,BoundaryEvent::CarriedStatus {..})));
    }

    #[test]
    fn terminal_medical_boundaries_release_nerve_before_world_callbacks() {
        let mut world=live_world(1);hunt(&mut world,PlayerId(0));world.advance_encounters_through(SimInstant::ZERO,1).unwrap();
        assert!(world.encounter_medical_death(PlayerId(0)));
        assert!(world.encounter_owners[0].unwrap().terminal);
        assert!(world.active_encounters[0].nerve.finalized);
        assert!(!world.encounter_felt_stress(PlayerId(0),5,None,None));
        let content=world.content.clone();let pack=world.battle.clone();world=World::restore(&content,&pack,&world.snapshot()).unwrap();
        let next=world.next_encounter_instant().unwrap();world.advance_encounters_through(next,1).unwrap();
        assert!(world.encounter_owners[0].is_none());
        let record=world.fights.last().unwrap();assert_eq!(record.digest,record.resolve(&pack,Recorder::Log).state_digest);
    }

    #[test]
    fn condition_boundary_replay_and_execution_cleanup_preserve_one_settlement() {
        let mut world=live_world(1);hunt(&mut world,PlayerId(0));world.advance_encounters_through(SimInstant::ZERO,1).unwrap();
        world.apply_condition_lasting(PlayerId(0),ConditionId(0),2,0);
        world.end_condition(PlayerId(0),ConditionId(0),SimTime::ZERO);
        assert_eq!(world.active_encounters[0].boundaries.len(),2);
        let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();assert_eq!(world.hash(),restored.hash());
        while world.active_encounters.iter().any(|encounter|!encounter.settled) {let next=world.next_encounter_instant().unwrap();world.advance_encounters_through(next,1).unwrap();}
        let encounter=&world.active_encounters[0];let prepared=encounter.owner.world().expect("world encounter");
        let mut terminal=Battle::try_restore(&world.battle,&encounter.engine_snapshot).unwrap();
        let BoundedStep::Done(expected)=terminal.advance_through(u32::MAX,1) else {panic!("encounter must be terminal");};
        let record=crate::bridge::FightRecord {id:FightId(0),started:encounter.anchor.minute,time:world.time,episode:prepared.episode,encounter_index:prepared.index,location:prepared.location,raid:None,expedition:None,monster:MonsterId(0),count:1,boss:None,players:encounter.participants.clone(),setup:prepared.setup.clone(),result:crate::bridge::FightResult::Fled,events:Vec::new(),significance:1,digest:expected.state_digest,choices:encounter.choices.clone(),boundaries:encounter.boundaries.clone(),rewards:Vec::new()};
        let replayed=record.resolve(&world.battle,Recorder::Log);assert_eq!(replayed.state_digest,expected.state_digest);
        world.time=SimTime(60);world.complete_episode(PlayerId(0));
        assert!(world.active_encounters.is_empty());assert!(world.live_episodes.is_empty());
        assert_eq!(world.players[0].last_outcome.as_ref().unwrap().encounters_won,u16::from(replayed.results.iter().any(|(side,result)|*side==crate::bridge::PARTY&&*result==a2_battle::SideResult::Won)));
    }


    #[test]
    fn live_intention_consumption_reports_actual_legality_and_preserves_doctrine_order() {
        let mut world=live_world(1);hunt(&mut world,PlayerId(0));
        let mut plain=world.clone();
        let offered=loop {
            if let Some(offered)=world.live_battle_request(PlayerId(0)).unwrap()&&offered.cutoff>world.active_encounters[0].frontier {break offered;}
            let next=world.next_encounter_instant().expect("encounter continues");
            let before=plain.advance_encounters_through(next,1).unwrap();
            let after=world.advance_encounters_with_intents(next,1,&[]).unwrap();
            assert_eq!(before,after.work);assert!(after.consumptions.is_empty());assert_eq!(plain.snapshot(),world.snapshot());
        };
        let LiveBattleOpportunity {context,cutoff,request}=offered;
        let (option,offered)=request.options.iter().enumerate().find(|(_,option)|!option.sources.is_empty()&&!request.target_groups[option.target_group as usize].is_empty()).unwrap();
        let target=request.target_groups[offered.target_group as usize][0].actor;
        let turn=a2_protocol::Turn {acts:Vec::new(),action:a2_protocol::Action::BattleMove {option:option as u32,instance:offered.sources[0].instance,target,aim:None}};
        let intent=world.live_battle_intent(PlayerId(0),&context,&turn).unwrap();
        let before=&world.active_encounters[0].engine_snapshot;
        let engine=Battle::try_restore(&world.battle,before).unwrap();let mut changed=engine.state().clone();
        changed.actors[0].abilities[intent.instance.index()].ready_at=context.ready_tick+1;
        let frame=postcard::to_extend(&changed,before[..40].to_vec()).unwrap();Battle::try_restore(&world.battle,&frame).unwrap();
        world.active_encounters[0].engine_snapshot=frame;
        let candidate=LiveBattleIntent {context:context.clone(),actor:PlayerId(0),intent};
        let mut consumed=Vec::new();
        loop {let advanced=world.advance_encounters_with_intents(cutoff,1,std::slice::from_ref(&candidate)).unwrap();let work=advanced.work;consumed.extend(advanced.consumptions);if work==0 {break;}}
        assert_eq!(consumed.len(),1);assert_eq!(consumed[0].context,context);
        assert_eq!(consumed[0].result,Err(a2_battle::Reject::IllegalIntent(a2_battle::LegalityReason::Cooldown)));
        assert!(world.active_encounters[0].boundaries.iter().any(|boundary|matches!(boundary.event,BoundaryEvent::RejectedIntent {actor:ActorId(0),..})));
        assert!(!world.active_encounters[0].choices.is_empty());
        let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();assert_eq!(restored.snapshot(),world.snapshot());
    }

}

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct LiveBattleOpportunity {pub context:a2_protocol::EncounterContext,pub cutoff:SimInstant,pub request:a2_protocol::BattleRequest}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct LiveBattleIntent {pub context:a2_protocol::EncounterContext,pub actor:PlayerId,pub intent:ActionIntent}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct LiveBattleConsumption {pub context:a2_protocol::EncounterContext,pub actor:PlayerId,pub result:Result<(),a2_battle::Reject>}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct EncounterAdvance {pub work:u32,pub consumptions:Vec<LiveBattleConsumption>}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ActiveEncounter {
    pub id:EncounterId,pub generation:u32,pub battle_fingerprint:[u8;32],pub anchor:SimInstant,pub frontier:SimInstant,
    pub participants:Vec<PlayerId>,pub engine_snapshot:Vec<u8>,pub settled:bool,
    pub event_watermark:u32,pub choices:Vec<(ActorId,ActionIntent)>,
    pub boundaries:Vec<BoundaryReceipt>,
    pub boss:Option<BossContinuation>,
    pub(crate) owner:EncounterOwner,
    pub(crate) nerve:crate::bridge::NervePublication,
}

/// Which side of the engine prepared a retained encounter.
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum EncounterOwnerKind {World,Players}

/// One engine event's stress source, as the nerve publication retains it.
#[derive(Clone,PartialEq,Eq,Debug)]
pub struct NerveSourceView {pub engine_event:a2_battle::EventId,pub cause:Option<StressCauseId>,pub source:Option<EventId>,pub at:SimInstant}

/// Ledger cursors and causal sources already published for an encounter's nerve readings.
#[derive(Clone,PartialEq,Eq,Debug)]
pub struct NerveWatermarks {
    pub stress:u32,pub tests:u32,pub last:Vec<Option<EventId>>,pub causes:Vec<Option<StressCauseId>>,
    pub sources:Vec<NerveSourceView>,pub finalized:bool,pub anchor:Option<EventId>,
}

/// A member's state when an episode began, which the episode's outcome is measured against.
#[derive(Clone,PartialEq,Eq,Debug)]
pub struct EpisodeBeforeView {
    pub id:PlayerId,pub event_start:u32,pub col:u32,pub xp:u32,pub level:u8,
    pub inventory:Vec<(ItemKindId,u16)>,pub beliefs:Vec<(a2_model::state::FactKey,i32)>,
}

impl ActiveEncounter {
    pub fn owner_kind(&self)->EncounterOwnerKind {match &self.owner {EncounterOwner::World(_)=>EncounterOwnerKind::World,EncounterOwner::Players(_)=>EncounterOwnerKind::Players}}
    /// The battle setup the encounter was prepared with, whichever side owns it.
    pub fn owner_setup(&self)->&a2_battle::Setup {self.owner.setup()}
    pub fn nerve_watermarks(&self)->NerveWatermarks {
        let nerve=&self.nerve;
        NerveWatermarks {
            stress:nerve.stress,tests:nerve.tests,last:nerve.last.clone(),causes:nerve.causes.clone(),
            sources:nerve.sources.iter().map(|source|NerveSourceView {engine_event:source.engine_event,cause:source.cause,source:source.source,at:source.at}).collect(),
            finalized:nerve.finalized,anchor:nerve.anchor,
        }
    }
}

impl EpisodeContinuation {
    /// Per-member snapshots in member order.
    pub fn before_views(&self)->Vec<EpisodeBeforeView> {
        self.before.iter().map(|before|EpisodeBeforeView {id:before.id,event_start:before.event_start,col:before.col,xp:before.xp,level:before.level,inventory:before.inventory.clone(),beliefs:before.beliefs.clone()}).collect()
    }
}

fn tick_instant(anchor:SimInstant,tick:u32,millis:u16)->Result<SimInstant,String> {
    let elapsed=u64::from(tick)*u64::from(millis);
    let minutes=u32::try_from(elapsed/60_000).map_err(|_|"encounter timeline overflow")?;
    let minute=anchor.minute.0.checked_add(minutes).ok_or("encounter timeline overflow")?;
    SimInstant {minute:SimTime(minute),subminute_millis:anchor.subminute_millis}.checked_add_millis(u32::try_from(elapsed%60_000).expect("fraction fits"))
}

fn horizon_tick(anchor:SimInstant,horizon:SimInstant,millis:u16)->Result<u32,String> {
    if millis==0 {return Err("battle tick duration must be positive".into());}
    if horizon<anchor {return Err("encounter horizon precedes admission".into());}
    let elapsed=(i64::from(horizon.minute.0)-i64::from(anchor.minute.0))*60_000+i64::from(horizon.subminute_millis)-i64::from(anchor.subminute_millis);
    u32::try_from(mul_div(elapsed,1,i64::from(millis))).map_err(|_|"encounter tick horizon overflow".into())
}

fn boundary_tick(anchor:SimInstant,instant:SimInstant,millis:u16)->Result<u32,String> {
    let floor=horizon_tick(anchor,instant,millis)?;
    if tick_instant(anchor,floor,millis)?<instant {floor.checked_add(1).ok_or("encounter boundary tick overflow".into())} else {Ok(floor)}
}

impl World {
    pub(crate) fn live_admit_player_violence(&mut self,mut pending:crate::violence::PendingViolence)->Result<EncounterId,String> {
        if pending.battle.pair.iter().any(|player|self.encounter_for(*player).is_some()) {return Err("participant already belongs to an encounter".into());}
        let id=EncounterId {episode:pending.battle.episode,index:0};
        let anchor=self.encounter_owners.iter().flatten().map(|owner|owner.instant).max().unwrap_or(self.time.into()).max(self.time.into());
        self.retime_live_nerve(&pending.battle.pair,&mut pending.battle.setup,anchor);
        let engine_snapshot=Battle::try_new(&self.battle,&pending.battle.setup,Recorder::Log)?.snapshot();
        self.bind_encounter(id,&pending.battle.pair,anchor);
        self.active_encounters.push(ActiveEncounter {id,generation:1,battle_fingerprint:self.battle_fp,anchor,frontier:anchor,participants:pending.battle.pair.to_vec(),engine_snapshot,settled:false,event_watermark:0,choices:Vec::new(),boundaries:Vec::new(),boss:None,owner:EncounterOwner::Players(pending),nerve:Default::default()});
        self.active_encounters.sort_by_key(|encounter|encounter.id);Ok(id)
    }
    pub fn encounter_for(&self,player:PlayerId)->Option<&ActiveEncounter> {self.active_encounters.iter().find(|encounter|!encounter.settled&&encounter.participants.contains(&player))}

    fn bind_encounter(&mut self,id:EncounterId,participants:&[PlayerId],instant:SimInstant) {
        for (slot,&player) in participants.iter().enumerate() {
            assert!(self.encounter_owners[player.index()].is_none(),"body already belongs to an encounter");
            self.encounter_owners[player.index()]=Some(EncounterBinding {id,actor:ActorId(u16::try_from(slot).expect("actor binding fits")),instant,terminal:false});
        }
    }

    fn encounter_read(&self,encounter:&ActiveEncounter)->Result<std::sync::Arc<a2_battle::engine::BattleSnapshotRead>,String> {
        let mut entries=self.encounter_reads.lock();
        if let Some(entry)=entries.iter().find(|entry|entry.id==encounter.id&&entry.bytes==encounter.engine_snapshot&&entry.snapshots.uses(&self.battle)) {return Ok(entry.read.clone());}
        let snapshots=self.battle_snapshots();
        let read=std::sync::Arc::new(snapshots.read(&encounter.engine_snapshot)?);
        entries.retain(|entry|entry.id!=encounter.id&&self.active_encounters.iter().any(|held|held.id==entry.id));
        entries.push(EncounterRead {id:encounter.id,bytes:encounter.engine_snapshot.clone(),snapshots,read:read.clone()});
        Ok(read)
    }
    fn encounter_due(&self,encounter:&ActiveEncounter)->SimInstant {
        let read=self.encounter_read(encounter).expect("retained encounter is valid");
        if read.is_over() {return encounter.frontier;}
        let due=tick_instant(encounter.anchor,read.due_tick(),self.battle_tick_millis).expect("encounter timeline fits").max(encounter.frontier);
        self.encounter_boundaries.iter().filter(|boundary|boundary.id==encounter.id).map(|boundary|boundary.at).min().map_or(due,|boundary|due.min(boundary))
    }

    /// Resource ceilings constrain admission before any combat decision. The setup
    /// kept for replay contains exactly the supplies the encounter may consume.
    pub fn cap_encounter_supplies(&mut self,id:EncounterId,player:PlayerId,remaining:&[(ItemKindId,u16)])->Result<(),String> {
        let encounter=self.active_encounters.iter_mut().find(|encounter|encounter.id==id&&!encounter.settled).ok_or("encounter is not active")?;
        if encounter.event_watermark!=0||!encounter.choices.is_empty()||!encounter.boundaries.is_empty() {return Err("encounter supplies are already committed".into());}
        let slot=encounter.participants.iter().position(|member|*member==player).ok_or("player is not an encounter participant")?;
        let entered=&mut encounter.owner.setup_mut().combatants[slot];
        for (item,quantity) in &mut entered.consumables {
            let kind=self.links.consumables.iter().position(|linked|*linked==Some(*item)).map(|at|ItemKindId(u16::try_from(at).expect("item kind fits"))).ok_or("battle consumable has no world counterpart")?;
            *quantity=(*quantity).min(remaining.iter().find(|(allowed,_)|*allowed==kind).map_or(0,|(_,limit)|*limit));
        }
        entered.consumables.retain(|(_,quantity)|*quantity>0);
        let engine=Battle::try_new(&self.battle,encounter.owner.setup(),Recorder::Log)?;
        encounter.engine_snapshot=engine.snapshot();
        Ok(())
    }

    pub fn encounter_consumed(&self,id:EncounterId,player:PlayerId)->Result<Vec<(ItemKindId,u16)>,String> {
        let encounter=self.active_encounters.iter().find(|encounter|encounter.id==id).ok_or("encounter is unknown")?;
        let slot=encounter.participants.iter().position(|member|*member==player).ok_or("player is not an encounter participant")?;
        let read=self.encounter_read(encounter)?;
        read.consumed(ActorId(u16::try_from(slot).map_err(|_|"encounter actor slot exceeds domain")?))?.iter().map(|(item,quantity)|{
            let kind=self.links.consumables.iter().position(|linked|*linked==Some(*item)).ok_or("battle consumable has no world counterpart")?;
            Ok((ItemKindId(u16::try_from(kind).expect("item kind fits")),*quantity))
        }).collect()
    }

    pub(crate) fn sync_encounter_condition(&mut self,player:PlayerId,condition:ConditionId,stacks:u8) {
        let Some(binding)=self.encounter_owners[player.index()].filter(|binding|!binding.terminal) else {return;};
        let Some(at)=self.active_encounters.iter().position(|encounter|!encounter.settled&&encounter.participants.contains(&player)) else {
            // Publication callbacks still target the engine which owns this body,
            // even while its frame is temporarily outside the world's vector.
            let actor=binding.actor;let attributes=self.combatant(player,actor,false,&[]).attributes;
            let species=self.bridge().player_species;
            let at=self.encounter_owners.iter().flatten().map(|owner|owner.instant).max().unwrap_or(binding.instant).max(self.time.into());
            let mut events=Vec::new();
            if let Some(status)=self.links.conditions[condition.index()] {events.push(BoundaryEvent::CarriedStatus {actor,status,stacks});}
            for attribute in self.links.fight_attributes.iter().flatten().copied() {
                let value=attributes.iter().find(|(known,_)|*known==attribute).map_or(self.battle.species[species.index()].attributes[attribute.index()],|(_,value)|*value);
                events.push(BoundaryEvent::Attribute {actor,attribute,value});
            }
            for event in events {self.encounter_boundaries.push(PendingBoundary {id:binding.id,at,event,cause:None,source:None});}
            return;
        };
        let actor=ActorId(u16::try_from(self.active_encounters[at].participants.iter().position(|id|*id==player).expect("participant present")).expect("actor fits"));
        let attributes=self.combatant(player,actor,false,&[]).attributes;
        let species=self.bridge().player_species;
        let instant=self.encounter_owners.iter().flatten().map(|owner|owner.instant).max().unwrap_or(self.time.into()).max(self.time.into());
        let snapshots=self.battle_snapshots();
        let encounter=&mut self.active_encounters[at];
        let mut engine=snapshots.try_restore(&encounter.engine_snapshot).expect("active encounter restores");
        let tick=boundary_tick(encounter.anchor,instant,self.battle_tick_millis).expect("condition boundary fits battle time");let first_tests=engine.state().nerve_tests.len();
        let mut events=Vec::new();
        if let Some(status)=self.links.conditions[condition.index()] {events.push(BoundaryEvent::CarriedStatus {actor,status,stacks});}
        for attribute in self.links.fight_attributes.iter().flatten().copied() {
            let value=attributes.iter().find(|(known,_)|*known==attribute).map_or(self.battle.species[species.index()].attributes[attribute.index()],|(_,value)|*value);
            if engine.state().actors[actor.index()].attributes[attribute.index()]!=value {events.push(BoundaryEvent::Attribute {actor,attribute,value});}
        }
        let changed=!events.is_empty();for event in events {
            encounter.boundaries.push(BoundaryReceipt {tick,event_watermark:engine.state().next_event,occurrence_watermark:engine.occurrence_watermark(),event:event.clone()});
            engine.apply_boundary(tick,event).expect("condition changes after all earlier combat events");
        }
        if changed {encounter.frontier=instant;for test in &engine.state().nerve_tests[first_tests..] {encounter.nerve.sources.push(crate::bridge::NerveSource {engine_event:test.cause,cause:None,source:None,at:instant});}for &participant in &encounter.participants {self.encounter_owners[participant.index()].as_mut().expect("body has an encounter owner").instant=instant;}}
        encounter.engine_snapshot=engine.snapshot();
    }

    pub(crate) fn sync_encounter_weather(&mut self) {
        let instant=self.encounter_owners.iter().flatten().map(|owner|owner.instant).max().unwrap_or(self.time.into()).max(self.time.into());
        let snapshots=self.battle_snapshots();
        for encounter in self.active_encounters.iter_mut().filter(|encounter|!encounter.settled) {
            let mut engine=snapshots.try_restore(&encounter.engine_snapshot).expect("active encounter restores");
            let tick=boundary_tick(encounter.anchor,instant,self.battle_tick_millis).expect("weather boundary fits battle time");let mut changed=false;let first_tests=engine.state().nerve_tests.len();
            let dark=self.content.ground(encounter.owner.location()).contains(&a2_content::Ground::Dark);
            for (ground,present) in [(a2_battle::tempo::Ground::Soft,self.weather==a2_base::Weather::Rain),(a2_battle::tempo::Ground::Dim,dark||self.weather==a2_base::Weather::Fog)] {
                let Some(state)=self.battle.core.ground[ground.index()] else {continue;};
                let event=BoundaryEvent::Ground {state,present};
                encounter.boundaries.push(BoundaryReceipt {tick,event_watermark:engine.state().next_event,occurrence_watermark:engine.occurrence_watermark(),event:event.clone()});
                engine.apply_boundary(tick,event).expect("weather changes after earlier combat events");
                changed=true;
            }
            if changed {encounter.frontier=instant;for test in &engine.state().nerve_tests[first_tests..] {encounter.nerve.sources.push(crate::bridge::NerveSource {engine_event:test.cause,cause:None,source:None,at:instant});}for &participant in &encounter.participants {self.encounter_owners[participant.index()].as_mut().expect("body has an encounter owner").instant=instant;}}
            encounter.engine_snapshot=engine.snapshot();
        }
    }

    pub(crate) fn encounter_medical_death(&mut self,player:PlayerId)->bool {self.body_boundary(player,|actor|BoundaryEvent::MedicalDeath {actor})}
    pub(crate) fn encounter_part_destroyed(&mut self,player:PlayerId,part:u8)->bool {self.body_boundary(player,|actor|BoundaryEvent::PartDestroyed {actor,part:a2_battle::PartId(part)})}

    fn body_boundary(&mut self,player:PlayerId,event:impl FnOnce(ActorId)->BoundaryEvent)->bool {
        let Some(at)=self.active_encounters.iter().position(|encounter|!encounter.settled&&encounter.participants.contains(&player)) else {return false;};
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        let instant=self.encounter_owners.iter().flatten().map(|owner|owner.instant).max().unwrap_or(self.time.into()).max(self.time.into());
        let mut encounter=self.active_encounters.remove(at);
        let actor=ActorId(u16::try_from(encounter.participants.iter().position(|id|*id==player).expect("participant present")).expect("actor fits"));
        let snapshots=self.battle_snapshots();let mut engine=snapshots.try_restore(&encounter.engine_snapshot).expect("active encounter restores");
        let tick=boundary_tick(encounter.anchor,instant,self.battle_tick_millis).expect("body boundary fits battle time");let first_tests=engine.state().nerve_tests.len();
        let event=event(actor);encounter.boundaries.push(BoundaryReceipt {tick,event_watermark:engine.state().next_event,occurrence_watermark:engine.occurrence_watermark(),event:event.clone()});
        engine.apply_boundary(tick,event).expect("body boundary follows all earlier combat events");
        for test in &engine.state().nerve_tests[first_tests..] {encounter.nerve.sources.push(crate::bridge::NerveSource {engine_event:test.cause,cause:None,source:None,at:instant});}
        encounter.frontier=instant;
        for &participant in &encounter.participants {let binding=self.encounter_owners[participant.index()].as_mut().expect("body has an encounter owner");binding.instant=instant;binding.terminal=engine.is_over();}
        self.publish_battle_nerve(&encounter.participants,encounter.owner.setup(),encounter.owner.location(),&engine.state().stress,&engine.state().nerve_tests,&mut encounter.nerve);
        if engine.is_over() {self.finalize_battle_nerve(&encounter.participants,encounter.owner.setup(),&engine.carryover(),&mut encounter.nerve,Some((encounter.anchor,instant,engine.now())),&engine.state().nerve_tests);}
        encounter.engine_snapshot=engine.snapshot();
        self.active_encounters.insert(at,encounter);true
    }

    fn live_battle_choice(&self,player:PlayerId)->Result<Option<(a2_protocol::EncounterContext,SimInstant,PendingBattle)>,String> {
        let Some(encounter)=self.encounter_for(player) else {return Ok(None);};
        let slot=encounter.participants.iter().position(|member|*member==player).expect("encounter contains participant");
        let snapshots=self.battle_snapshots();let engine=snapshots.try_restore(&encounter.engine_snapshot)?;
        let Some(choice)=engine.upcoming_choice(ActorId(u16::try_from(slot).expect("actor slot fits"))) else {return Ok(None);};
        let context=a2_protocol::EncounterContext {episode:encounter.id.episode,index:encounter.id.index,generation:encounter.generation,clock:choice.clock,clock_generation:choice.generation,ready_tick:choice.ready_tick};
        let cutoff=tick_instant(encounter.anchor,choice.ready_tick,self.battle_tick_millis)?.max(encounter.frontier);
        let waiting=PendingBattle {player,episode:encounter.id.episode,index:encounter.id.index,actor:u16::try_from(slot).expect("actor slot fits"),view:Box::new(choice.view),party:encounter.participants.clone()};
        Ok(Some((context,cutoff,waiting)))
    }

    pub fn live_battle_request(&self,player:PlayerId)->Result<Option<LiveBattleOpportunity>,String> {
        Ok(self.live_battle_choice(player)?.map(|(context,cutoff,waiting)|LiveBattleOpportunity {context,cutoff,request:self.battle_request(&waiting)}))
    }

    pub fn live_battle_intent(&self,player:PlayerId,context:&a2_protocol::EncounterContext,turn:&a2_protocol::Turn)->Result<ActionIntent,String> {
        let (current,_,waiting)=self.live_battle_choice(player)?.ok_or("no upcoming combat opportunity")?;
        if &current!=context {return Err("stale encounter clock context".into());}
        if !turn.acts.is_empty() {return Err("instant acts cannot accompany a committed battle choice".into());}
        let a2_protocol::Action::BattleMove {option,instance,target,aim}=&turn.action else {return Err("battle opportunity requires a battle move".into());};
        self.battle_intent_for(&waiting,*option,*instance,*target,aim.as_deref()).map_err(|error|format!("illegal combat intention: {error:?}"))
    }

    pub(crate) fn begin_live_episode(&mut self,leader:PlayerId) {
        if !self.live_encounters {return;}
        let activity=self.players[leader.index()].activity.clone().expect("admitted activity");
        let origin=self.players[leader.index()].body.location;
        let (destination,rate)=match activity.action {a2_protocol::Action::Hunt {..}|a2_protocol::Action::Explore=>(origin,self.content.locations[origin.index()].encounters_per_hour),a2_protocol::Action::Forage {..}=>(origin,u16::try_from(mul_div(i64::from(self.content.locations[origin.index()].encounters_per_hour),i64::from(self.content.medicine.forage_encounters),1000)).expect("exposure rate fits")),a2_protocol::Action::Stalk {..}=>(origin,u16::try_from(mul_div(i64::from(self.content.locations[origin.index()].encounters_per_hour),i64::from(self.content.stalking.encounters),1000)).expect("exposure rate fits")),a2_protocol::Action::Travel {to}=>(to,self.edge_between(origin,to).expect("admitted route").encounter_rate),a2_protocol::Action::FightBoss=>(origin,0),_=>return};
        let members=self.group_members(leader);
        let before=members.iter().map(|&id|{let player=&self.players[id.index()];crate::verbs::EpisodeBefore {id,event_start:u32::try_from(self.chronicle.len()).expect("chronicle fits"),col:player.wallet,xp:player.body.xp,level:player.body.level,inventory:player.inventory.iter().map(|(&kind,&qty)|(kind,qty)).collect(),beliefs:player.beliefs.iter().map(|belief|(belief.key,belief.value)).collect()}}).collect();
        let mut encounters=Vec::new();
        if let a2_protocol::Action::FightBoss=activity.action {
            let boss=self.content.bosses.iter().find(|boss|boss.location==origin&&!self.content.is_retired(boss.id)).expect("admitted boss");
            encounters.push(ScheduledEncounter {at:activity.started.into(),monster:boss.sentinel,count:1,boss:Some(boss.id),index:0,decision:None,depletes_pool:false});
        } else if let Some(table)=self.content.locations[destination.index()].encounter_table {
            let minutes=activity.ends.0-activity.started.0;
            let (whole,remainder,denominator)=crate::combat::encounter_budget(rate,minutes,self.content.encounter_frequency);
            let mut rng=self.chance_stream(RngTag::Encounter,u64::from(leader.0),u64::from(activity.id.0));
            let extra=rng.range(self,DrawKind::EncounterCount,leader,0,denominator)<remainder;
            let count=u16::try_from((whole+i64::from(extra)).min(i64::from(self.locations[destination.index()].pool))).expect("encounters fit the pool");
            let mut groups=self.content.encounter_tables[table.index()].groups.clone();
            let greatest=groups.iter().map(|group|i64::from(self.content.monsters[group.monster.index()].level)*i64::from(group.count)).max().unwrap_or(1);
            for group in &mut groups {let danger=i64::from(self.content.monsters[group.monster.index()].level)*i64::from(group.count);let merit=-i32::try_from(mul_div(danger,1000,greatest)).expect("danger fits");group.weight=u16::try_from(self.chance_weight(DrawKind::EncounterKind,leader,u32::from(group.weight),merit)).expect("weight fits");}
            let weight=groups.iter().map(|group|u32::from(group.weight)).sum();
            for index in 0..count {
                let roll=rng.range(self,DrawKind::EncounterKind,leader,0,weight);let mut cumulative=0;
                let group=groups.iter().find(|group|{cumulative+=u32::from(group.weight);roll<cumulative}).expect("weighted encounter group");
                let offset=u32::try_from(mul_div(i64::from(minutes),i64::from(index),i64::from(count.max(1)))).expect("activity offset fits");
                encounters.push(ScheduledEncounter {at:activity.started.plus_minutes(offset).into(),monster:group.monster,count:group.count,boss:None,index,decision:None,depletes_pool:true});
            }
        }
        self.live_episodes.push(EpisodeContinuation {activity,leader,members,origin,destination,party:self.players[leader.index()].party,raid:self.players[leader.index()].raid,encounters,next_index:0,wins:0,danger_total:0,retreated:false,consumed_remedies:0,fighting_millis:0,before,finished_work:None,room_cursor:0,rooms_pending:false,secondary_anchor:self.time.into(),trap_cursor:0,traps_pending:false});
        self.live_episodes.sort_by_key(|episode|episode.activity.id);
    }

    pub fn next_encounter_instant(&self)->Option<SimInstant> {
        self.encounter_reads.retain(&self.active_encounters);
        let active=self.active_encounters.iter().filter(|encounter|!encounter.settled||encounter.owner.world().is_none()).map(|encounter|self.encounter_due(encounter));
        let scheduled=self.live_episodes.iter().filter(|episode|!episode.retreated&&!self.active_encounters.iter().any(|encounter|!encounter.settled&&encounter.id.episode==episode.activity.id)).filter_map(|episode|episode.encounters.get(usize::from(episode.next_index)).map(|meeting|meeting.at));
        active.chain(scheduled).min()
    }

    /// One unit is one encounter admission, engine occurrence or decision. Independent
    /// fights are selected by instant and then encounter identity, never viewer state.
    pub fn advance_encounters_through(&mut self,horizon:SimInstant,budget:u32)->Result<u32,String> {
        Ok(self.advance_encounters_with_intents(horizon,budget,&[])?.work)
    }

    pub fn advance_encounters_with_intents(&mut self,horizon:SimInstant,budget:u32,candidates:&[LiveBattleIntent])->Result<EncounterAdvance,String> {
        let mut used=0;let mut consumptions=Vec::new();
        while used<budget {
            let Some(next)=self.next_encounter_instant() else {break;};
            if next>horizon {break;}
            let active=self.active_encounters.iter().enumerate().filter(|(_,encounter)|!encounter.settled||encounter.owner.world().is_none()).map(|(at,encounter)|(self.encounter_due(encounter),encounter.id,at)).filter(|(instant,_,_)|*instant==next).min();
            self.move_clock(next.minute);
            if let Some((_,_,at))=active {
                #[cfg(feature = "memory-audit")] crate::memory::capture(self);
                let mut encounter=self.active_encounters.remove(at);
                // Releasing a finished player's execution frame is a due transition,
                // so yielding at a batch boundary cannot change the causal state.
                if encounter.settled {used+=1;continue;}
                encounter.frontier=next;
                for &player in &encounter.participants {self.encounter_owners[player.index()].as_mut().expect("encounter body has an owner").instant=next;}
                let alive_until=next.minute.plus_minutes(u32::from(next.subminute_millis>0));
                for &participant in &encounter.participants {if let Some(activity)=&mut self.players[participant.index()].activity {activity.ends=activity.ends.max(alive_until);}}
                let snapshots=self.battle_snapshots();let mut engine=snapshots.try_restore(&encounter.engine_snapshot)?;
                let tick=horizon_tick(encounter.anchor,next,self.battle_tick_millis)?;
                let was_pending=engine.state().pending.is_some();
                let boundary=self.encounter_boundaries.iter().enumerate().filter(|(_,boundary)|boundary.id==encounter.id&&boundary.at==next).min_by_key(|(at,boundary)|(boundary.at,*at)).map(|(at,_)|at);
                let step=if let Some(at)=boundary {
                    let boundary=self.encounter_boundaries.remove(at);let first=engine.state().stress.len();let first_tests=engine.state().nerve_tests.len();let felt=matches!(boundary.event,BoundaryEvent::FeltStress {..});
                    let mut event=boundary.event;
                    if let BoundaryEvent::FeltStress {actor,delta}=&mut event {if *delta>0 {let player=encounter.participants[actor.index()];let deadline=self.live_nerve_deadline(player,*actor,encounter.owner.setup(),&engine.state().nerve_tests,&encounter.nerve,encounter.anchor);let delivered=u64::from(boundary.at.minute.0)*60_000+u64::from(boundary.at.subminute_millis);if delivered<deadline {*delta=0;}}}
                    let delivered_tick=boundary_tick(encounter.anchor,next,self.battle_tick_millis)?;
                    encounter.boundaries.push(BoundaryReceipt {tick:delivered_tick,event_watermark:engine.state().next_event,occurrence_watermark:engine.occurrence_watermark(),event:event.clone()});
                    engine.apply_boundary(delivered_tick,event)?;
                    if felt {for change in &engine.state().stress[first..] {encounter.nerve.sources.push(crate::bridge::NerveSource {engine_event:change.cause,cause:boundary.cause,source:boundary.source,at:boundary.at});}}
                    for test in &engine.state().nerve_tests[first_tests..] {encounter.nerve.sources.push(crate::bridge::NerveSource {engine_event:test.cause,cause:boundary.cause,source:boundary.source,at:boundary.at});}
                    engine.advance_through(tick,0)
                } else {engine.advance_through(tick,1)};
                match step {
                    BoundedStep::Need(_) if !was_pending=>{},
                    BoundedStep::Need(request)=>{
                        let player=encounter.participants.get(request.actor.index()).copied();
                        let (_,clock)=engine.state().pending.expect("request has a pending clock");
                        let context=a2_protocol::EncounterContext {episode:encounter.id.episode,index:encounter.id.index,generation:encounter.generation,clock,clock_generation:engine.state().actors[request.actor.index()].clocks[usize::from(clock)].generation,ready_tick:engine.now()};
                        let candidate=player.and_then(|player|candidates.iter().find(|candidate|candidate.actor==player&&candidate.context==context));
                        let chosen=candidate.map(|candidate|candidate.intent.clone());
                        let mut doctrine=Doctrine::new(&self.battle);
                        let fallback=doctrine.choose(&request.view);
                        let intent=chosen.unwrap_or_else(||fallback.clone());
                        let submitted=engine.submit(request.actor,intent.clone());
                        if let Some(candidate)=candidate {consumptions.push(LiveBattleConsumption {context,actor:candidate.actor,result:submitted});}
                        let applied=if submitted.is_ok() {intent} else {
                            let event=BoundaryEvent::RejectedIntent {actor:request.actor,ability:intent.ability};
                            encounter.boundaries.push(BoundaryReceipt {tick:engine.now(),event_watermark:engine.state().next_event,occurrence_watermark:engine.occurrence_watermark(),event:event.clone()});
                            engine.apply_boundary(engine.now(),event)?;
                            engine.submit(request.actor,fallback.clone()).map_err(|error|format!("standing combat doctrine rejected: {error:?}"))?;fallback
                        };
                        encounter.choices.push((request.actor,applied));
                    },
                    BoundedStep::Done(outcome)=>{
                        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
                        encounter.engine_snapshot=engine.snapshot();
                        for &player in &encounter.participants {self.encounter_owners[player.index()].as_mut().expect("encounter body has an owner").terminal=true;}
                        if !encounter.nerve.finalized {
                            self.publish_battle_nerve(&encounter.participants,encounter.owner.setup(),encounter.owner.location(),&engine.state().stress,&engine.state().nerve_tests,&mut encounter.nerve);
                            self.finalize_battle_nerve(&encounter.participants,encounter.owner.setup(),&outcome.carryover,&mut encounter.nerve,Some((encounter.anchor,next,engine.now())),&outcome.nerve_tests);
                        }
                        self.publish_encounter_bodies(&mut encounter,&engine)?;
                        match encounter.owner.clone() {
                            EncounterOwner::Players(pending)=>{
                                let fight=self.settle_player_battle(&pending.battle,*outcome,encounter.choices.clone(),&pending.witnesses,Some(&mut encounter.nerve));
                                self.finish_player_violence_at(pending,fight,next);
                            },
                            EncounterOwner::World(prepared)=>{
                        let mut result=self.settle_engagement(prepared.clone(),*outcome,encounter.choices.clone(),Some(&mut encounter.nerve));
                        if let Some(record)=self.fights.iter_mut().find(|fight|fight.episode==encounter.id.episode&&fight.encounter_index==encounter.id.index) {record.started=encounter.anchor.minute;record.boundaries=encounter.boundaries.clone();}
                        if let Some(boss)=&encounter.boss {
                            let outcome=result.outcome.take().expect("boss settlement retains its outcome");
                            let fight=self.fights.iter().find(|fight|fight.episode==encounter.id.episode&&fight.encounter_index==encounter.id.index).expect("boss fight is retained").id;
                            self.settle_boss_attempt(boss.leader,boss.boss,prepared.members.clone(),encounter.id.episode,boss.raid,boss.prepared.clone(),boss.attempt,fight,result.clone(),*outcome);
                        }
                        if let Some(episode)=self.live_episodes.iter_mut().find(|episode|episode.activity.id==encounter.id.episode) {
                            episode.next_index=episode.next_index.checked_add(1).ok_or("encounter index exhausted")?;
                            if result.fought.won&&episode.encounters[usize::from(episode.next_index-1)].depletes_pool {episode.wins+=1;episode.danger_total+=u32::from(prepared.share);}
                            let leader_dead=!self.players[episode.leader.index()].is_alive();
                            episode.retreated|=result.fought.broke_off||leader_dead;
                            if leader_dead&&let Some(next_leader)=episode.members.iter().copied().find(|player|self.players[player.index()].is_alive()) {episode.leader=next_leader;}
                            episode.fighting_millis+=u64::try_from((i64::from(next.minute.0)-i64::from(encounter.anchor.minute.0))*60_000+i64::from(next.subminute_millis)-i64::from(encounter.anchor.subminute_millis)).expect("encounter duration is nonnegative");
                            episode.consumed_remedies=self.players[episode.leader.index()].episode_remedies.into();
                            let traveling=matches!(episode.activity.action,a2_protocol::Action::Travel {..});
                            if episode.finished_work.is_none()&&!traveling&&next>=episode.activity.ends.into() {episode.retreated=true;}
                            if !traveling&&let Some(meeting)=episode.encounters.get_mut(usize::from(episode.next_index)) {meeting.at=meeting.at.max(next);}
                        }
                        if let Some(episode)=self.live_episodes.iter_mut().find(|episode|episode.activity.id==encounter.id.episode) {episode.secondary_anchor=next;}
                        if encounter.id.index&0xC000==crate::dungeon::LAIR_FIGHTS {
                            if result.fought.won {self.rooms[usize::from(encounter.id.index&0x3fff)].emptied=true;}
                            self.resume_live_room_search(encounter.id.episode);
                        }
                        if encounter.id.index&0xC000==crate::dungeon::ALARM_FIGHTS {self.resume_live_traps(encounter.id.episode);}
                        let fighting=u64::try_from((i64::from(next.minute.0)-i64::from(encounter.anchor.minute.0))*60_000+i64::from(next.subminute_millis)-i64::from(encounter.anchor.subminute_millis)).expect("encounter duration is nonnegative");
                        self.extend_live_travel(encounter.id.episode,fighting);
                        self.resume_live_episode(encounter.id.episode,next);
                            },
                        }
                        if let Some(record)=self.fights.iter_mut().find(|fight|fight.episode==encounter.id.episode&&fight.encounter_index==encounter.id.index) {record.started=encounter.anchor.minute;record.boundaries=encounter.boundaries.clone();}
                        encounter.settled=true;
                        for &player in &encounter.participants {self.encounter_owners[player.index()]=None;}
                        assert!(!self.encounter_boundaries.iter().any(|boundary|boundary.id==encounter.id),"terminal encounter has unconsumed world changes");
                    },
                    BoundedStep::Yield {..}=>{},
                }
                if !encounter.settled {self.publish_battle_nerve(&encounter.participants,encounter.owner.setup(),encounter.owner.location(),&engine.state().stress,&engine.state().nerve_tests,&mut encounter.nerve);self.publish_encounter_bodies(&mut encounter,&engine)?;encounter.engine_snapshot=engine.snapshot();}
                if encounter.settled&&encounter.participants.iter().all(|player|!self.players[player.index()].is_alive()) {
                    self.live_episodes.retain(|episode|episode.activity.id!=encounter.id.episode);
                    self.active_encounters.retain(|other|other.id.episode!=encounter.id.episode);
                } else {self.active_encounters.insert(at,encounter);}
            } else {
                let at=self.live_episodes.iter().position(|episode|!episode.retreated&&episode.encounters.get(usize::from(episode.next_index)).is_some_and(|meeting|meeting.at==next)&&!self.active_encounters.iter().any(|encounter|!encounter.settled&&encounter.id.episode==episode.activity.id)).expect("scheduled meeting present");
                let episode=self.live_episodes[at].clone();let meeting=&episode.encounters[usize::from(episode.next_index)];
                let members=self.living_members(&episode.members);
                if members.is_empty()||meeting.depletes_pool&&self.locations[episode.destination.index()].pool==0 {self.live_episodes[at].retreated=true;used+=1;continue;}
                let boss=meeting.boss.map(|boss|{
                    let prepared=self.boss_preparation(boss,&members);
                    let attempt=self.record_with_decision(crate::receipt::Receipt::BossAttempt {raiders:members.iter().copied().collect(),boss},episode.destination,episode.leader);
                    crate::decision_corpus::attempt(episode.raid.and_then(|raid|self.raids[raid.index()].muster),attempt);
                    BossContinuation {boss,leader:episode.leader,raid:episode.raid,prepared,attempt}
                });
                if meeting.depletes_pool {self.locations[episode.destination.index()].pool-=1;}
                let decision=boss.as_ref().map(|boss|boss.attempt).or(meeting.decision).or_else(||self.players[episode.leader.index()].mind.intention.receipt());
                if meeting.depletes_pool&&self.countryside_encounter(&members,episode.destination,meeting.monster) {self.live_episodes[at].next_index+=1;used+=1;continue;}
                let met=meeting.boss.map_or(Met::Monsters {monster:meeting.monster,count:meeting.count},Met::Boss);
                if let Some(mut prepared)=self.prepare_engagement(&members,episode.destination,met,episode.activity.id,meeting.index,decision) {
                    self.retime_live_nerve(&prepared.party,&mut prepared.setup,next);
                    let engine_snapshot=Battle::try_new(&self.battle,&prepared.setup,Recorder::Log)?.snapshot();
                    let id=EncounterId {episode:episode.activity.id,index:meeting.index};self.bind_encounter(id,&prepared.party,next);
                    self.active_encounters.push(ActiveEncounter {id,generation:1,battle_fingerprint:self.battle_fp,anchor:next,frontier:next,participants:prepared.party.clone(),engine_snapshot,settled:false,event_watermark:0,choices:Vec::new(),boundaries:Vec::new(),boss,owner:EncounterOwner::World(prepared),nerve:Default::default()});
                    self.active_encounters.sort_by_key(|encounter|encounter.id);
                } else {self.live_episodes[at].next_index+=1;}
            }
            used+=1;
        }
        Ok(EncounterAdvance {work:used,consumptions})
    }

    fn publish_encounter_bodies(&mut self,encounter:&mut ActiveEncounter,engine:&Battle<'_>)->Result<(),String> {
        if let EncounterOwner::Players(pending)=&encounter.owner {self.publish_player_violence(pending,engine.state());}
        let carryover=engine.carryover();
        for (slot,&player) in encounter.participants.iter().enumerate() {
            let carry=&carryover[slot];let setup=encounter.owner.setup();let origins=encounter.owner.origins();let location=encounter.owner.location();
            let aftermath=self.aftermath_at_hp(player,carry,&setup.combatants[slot],origins,encounter.owner.starting_hp()[slot]);
            self.players[player.index()].body.hp=aftermath.hp;
            self.retain_carried_injuries(player,carry,origins);
            if self.players[player.index()].is_alive() {
                let entered=&setup.combatants[slot];
                let held=carry.equipment.iter().filter(|gear|gear.provenance>0&&matches!(self.battle.equipment[gear.equipment.index()].kind,a2_battle::pack::EquipKind::Weapon(_))&&gear.part.is_some_and(|part|self.battle.bodies[entered.body.index()].parts[part.index()].capacities.iter().any(|(capacity,amount)|Some(*capacity)==self.battle.core.grip&&*amount>0))).min_by_key(|gear|(self.battle.slots[gear.slot.index()]!="main-hand",gear.provenance));
                self.players[player.index()].weapon=held.map(|gear|ItemId(gear.provenance-1));
                let mounts=carry.equipment.iter().filter_map(|gear|gear.provenance.checked_sub(1).map(|raw|(ItemId(raw),crate::fighting::EquippedMount {slot:gear.slot,part:gear.part,visor_open:gear.visor_open}))).collect();
                self.players[player.index()].fighting.equipment=mounts;
                self.players[player.index()].fighting.equipment.sort_by_key(|(item,_)|*item);
            }
            for wound in aftermath.fresh {
                if self.players[player.index()].fighting.injuries.iter().any(|known|known.id==wound.id) {continue;}
                let mut wound=wound;
                let creature=match &encounter.owner {EncounterOwner::World(prepared)=>match prepared.met {Met::Monsters {monster,..}=>self.links.monster_foul[monster.index()],Met::Boss(boss)=>self.links.boss_foul[boss.index()]},EncounterOwner::Players(_)=>0};
                self.open_wound(&mut wound,self.foul_at(location,creature),0);
                self.players[player.index()].fighting.injuries.push(wound);
                let counts=&mut self.combat_metrics.injuries;
                let counter=if wound.permanent {&mut counts.permanent} else if wound.severity>=2 {&mut counts.serious} else {&mut counts.light};
                *counter=counter.checked_add(1).expect("injury count fits");
                if wound.lasting(&self.battle) {self.record(crate::receipt::Receipt::LastingInjury {injured:player,injury:wound.chronicle_value()},location);}
            }
            if carry.status==LifeState::Dead&&self.players[player.index()].is_alive() {
                let heirs:Vec<_>=encounter.participants.iter().zip(&carryover).filter(|(_,carry)|matches!(carry.status,LifeState::Active|LifeState::Downed)).map(|(id,_)|*id).collect();
                let cause=engine.state().deaths.iter().find(|death|death.target==carry.actor).and_then(|death|death.origin).map_or(DeathCause::Unknown,|origin|World::death_cause_from_source(origins[origin.index()].source));
                if encounter.owner.world().is_some() {self.die(player,location,&encounter.participants,&heirs,&[],cause);} else {self.die(player,location,&[],&[],&[],cause);}
            }
        }
        if let Some(boss)=&encounter.boss {
            let carry=&carryover[encounter.participants.len()];let state=&mut self.bosses[boss.boss.index()];
            state.life=carry.status;
            let total:u32=self.content.bosses[boss.boss.index()].phases.iter().map(|phase|phase.hp).sum();
            state.hp=if carry.alive {u32::try_from(mul_div(i64::from(carry.vitality.max(0)),i64::from(total),i64::from(carry.vitality_max.max(1)))).expect("boss hp fits").max(1)} else {0};
            state.blood=Some(carry.blood);state.stabilized_ticks=carry.stabilized_ticks;state.injuries=carry.injuries.clone();state.next_injury=carry.next_injury;state.origins=encounter.owner.origins().to_vec();state.injured_at=self.time;
        }
        encounter.event_watermark=engine.state().next_event;
        Ok(())
    }

    fn resume_live_episode(&mut self,id:EpisodeId,instant:SimInstant) {
        let Some(episode)=self.live_episodes.iter().find(|episode|episode.activity.id==id) else {return;};
        let deadline=self.players[episode.leader.index()].activity.as_ref().map_or(episode.activity.ends,|activity|activity.ends);
        if episode.finished_work.is_none()&&!episode.retreated&&instant<deadline.into() {return;}
        let leader=episode.leader;
        if !self.players[leader.index()].is_alive() {return;}
        let completion=instant.minute.plus_minutes(u32::from(instant.subminute_millis>0));
        if let Some(activity)=&mut self.players[leader.index()].activity {activity.ends=completion;}
        self.schedule(completion,EventKind::Wake {player:leader,generation:self.players[leader.index()].wake_gen});
    }

    pub(crate) fn defer_live_episode_completion(&self,player:PlayerId)->bool {
        if self.encounter_for(player).is_some() {return true;}
        self.players[player.index()].activity.as_ref().is_some_and(|activity|self.live_episodes.iter().find(|episode|episode.activity.id==activity.id).is_some_and(|episode|!episode.retreated&&usize::from(episode.next_index)<episode.encounters.len())||self.active_encounters.iter().any(|encounter|!encounter.settled&&encounter.id.episode==activity.id))
    }

    fn extend_live_travel(&mut self,id:EpisodeId,elapsed:u64) {
        let Some(at)=self.live_episodes.iter().position(|episode|episode.activity.id==id&&matches!(episode.activity.action,a2_protocol::Action::Travel {..})) else {return;};
        let episode=&mut self.live_episodes[at];
        if episode.retreated||episode.finished_work.is_some() {return;}
        for meeting in episode.encounters.iter_mut().skip(usize::from(episode.next_index)) {meeting.at=meeting.at.checked_add_millis(u32::try_from(elapsed).expect("encounter duration fits")).expect("travel meeting time fits");}
        let ends=episode.activity.ends.plus_minutes(u32::try_from(a2_base::fixed::ceil_div(i64::try_from(episode.fighting_millis).expect("duration fits"),60_000)).expect("travel overrun fits"));
        let leader=episode.leader;
        for &member in &episode.members {if let Some(activity)=&mut self.players[member.index()].activity {activity.ends=ends;}}
        self.players[leader.index()].wake_gen=self.players[leader.index()].wake_gen.checked_add(1).expect("wake generation fits");
        self.schedule(ends,EventKind::Wake {player:leader,generation:self.players[leader.index()].wake_gen});
    }

    pub(crate) fn live_work_minutes(&self,id:EpisodeId)->Option<u32> {
        self.live_episodes.iter().find(|episode|episode.activity.id==id).map(|episode|{
            let elapsed=u64::from(self.time.0-episode.activity.started.0)*60_000;
            let work=elapsed.saturating_sub(episode.fighting_millis);
            u32::try_from(mul_div(i64::try_from(work).expect("activity duration fits"),1,60_000)).expect("work minutes fit").min(episode.activity.ends.0-episode.activity.started.0)
        })
    }

    pub(crate) fn queue_live_secondary(&mut self,location:LocationId,monster:MonsterId,count:u16,episode:EpisodeId,index:u16,decision:Option<EventId>) {
        let continuation=self.live_episodes.iter_mut().find(|continuation|continuation.activity.id==episode).expect("live secondary combat belongs to its interrupted activity");
        assert_eq!(location,continuation.destination,"secondary meeting is at the activity destination");
        assert!(!continuation.encounters.iter().any(|meeting|meeting.index==index),"secondary encounter identity is unique within its episode");
        assert!(continuation.encounters.len()<usize::from(u16::MAX),"episode encounter bound exceeded");
        continuation.encounters.push(ScheduledEncounter {at:SimInstant::from(self.time).max(continuation.secondary_anchor),monster,count,boss:None,index,decision,depletes_pool:false});
    }

    pub(crate) fn live_episode_outcome(&self,id:EpisodeId)->Option<crate::combat::EncounterOutcome> {
        self.live_episodes.iter().find(|episode|episode.activity.id==id).map(|episode|crate::combat::EncounterOutcome {wins:episode.wins,retreated:episode.retreated,danger_share:if episode.wins==0 {0}else{u16::try_from(mul_div(i64::from(episode.danger_total),1,i64::from(episode.wins))).expect("danger share fits")}})
    }

    pub(crate) fn validate_live_encounters(&self)->Result<(),String> {
        if self.battle_tick_millis==0 {return Err("battle tick duration must be positive".into());}
        if self.encounter_owners.len()!=self.players.len() {return Err("encounter body index has the wrong cardinality".into());}
        if self.active_encounters.windows(2).any(|pair|pair[0].id>=pair[1].id)||self.live_episodes.windows(2).any(|pair|pair[0].activity.id>=pair[1].activity.id) {return Err("live encounter identity order violated".into());}
        for (at,encounter) in self.active_encounters.iter().enumerate() {
            let (members,episode,index,event_start)=match &encounter.owner {
                EncounterOwner::World(world)=>(world.party.as_slice(),world.episode,world.index,world.event_start),
                EncounterOwner::Players(players)=>(players.battle.pair.as_slice(),players.battle.episode,0,players.event_start),
            };
            if encounter.generation==0||encounter.battle_fingerprint!=self.battle_fp||encounter.participants!=members||encounter.participants.iter().any(|player|player.index()>=self.players.len())||encounter.participants.iter().enumerate().any(|(slot,player)|encounter.participants[..slot].contains(player))||encounter.owner.starting_hp().len()!=encounter.participants.len()||self.active_encounters[..at].iter().any(|other|!other.settled&&!encounter.settled&&other.participants.iter().any(|player|encounter.participants.contains(player))) {return Err("live encounter ownership violated".into());}
            let snapshots=self.battle_snapshots();
            let engine=snapshots.try_restore(&encounter.engine_snapshot)?;
            let engine_instant=tick_instant(encounter.anchor,engine.now(),self.battle_tick_millis)?;
            let lead=(i64::from(engine_instant.minute.0)-i64::from(encounter.frontier.minute.0))*60_000+i64::from(engine_instant.subminute_millis)-i64::from(encounter.frontier.subminute_millis);
            if encounter.frontier<encounter.anchor||encounter.frontier.minute>self.time||lead>=i64::from(self.battle_tick_millis)||!engine.is_over()&&lead<0 {return Err("encounter causal frontier violated".into());}
            if encounter.nerve.stress as usize>engine.state().stress.len()||encounter.nerve.tests as usize>engine.state().nerve_tests.len()||encounter.nerve.finalized&&!engine.is_over()||encounter.settled&&!encounter.nerve.finalized||(!encounter.nerve.last.is_empty()&&encounter.nerve.last.len()!=members.len())||(!encounter.nerve.causes.is_empty()&&encounter.nerve.causes.len()!=members.len()) {return Err("encounter nerve publication watermark violated".into());}
            if encounter.nerve.anchor.into_iter().chain(encounter.nerve.last.iter().flatten().copied()).any(|event|event.index()>=self.chronicle.len())||encounter.nerve.causes.iter().flatten().any(|cause|cause.index()>=self.content.stress_causes.len()) {return Err("encounter nerve causal source violated".into());}
            for (slot,source) in encounter.nerve.sources.iter().enumerate() {
                let tick=engine.state().stress.iter().find(|change|change.cause==source.engine_event).map(|change|change.tick).or_else(||engine.state().nerve_tests.iter().find(|test|test.cause==source.engine_event).map(|test|test.tick)).ok_or("encounter nerve source names no engine event")?;
                if source.at<encounter.anchor||source.at>encounter.frontier||boundary_tick(encounter.anchor,source.at,self.battle_tick_millis)?!=tick||encounter.nerve.sources[..slot].iter().any(|known|known.engine_event==source.engine_event)||source.cause.is_some_and(|cause|cause.index()>=self.content.stress_causes.len())||source.source.is_some_and(|event|event.index()>=self.chronicle.len()) {return Err("encounter nerve causal source violated".into());}
            }
            for (slot,&player) in members.iter().enumerate() {
                let binding=self.encounter_owners[player.index()];
                if !encounter.settled&&binding.is_none_or(|binding|binding.id!=encounter.id||binding.actor.index()!=slot||binding.terminal!=(engine.is_over()&&encounter.nerve.finalized)||binding.instant!=encounter.frontier) {return Err("encounter body binding violated".into());}
            }
            if encounter.boundaries.iter().any(|boundary|boundary.event_watermark>engine.state().next_event||boundary.occurrence_watermark>engine.state().seq)||encounter.event_watermark>engine.state().next_event||encounter.settled&&!engine.is_over()||encounter.id.episode!=episode||encounter.id.index!=index||encounter.anchor.minute>self.time||encounter.owner.location().index()>=self.locations.len()||event_start as usize>self.chronicle.len()||engine.state().actors.len()<encounter.participants.len()||encounter.participants.iter().enumerate().any(|(slot,_)|engine.state().actors[slot].id.index()!=slot||engine.state().actors[slot].species!=self.bridge().player_species)||encounter.boundaries.windows(2).any(|pair|pair[0].tick>pair[1].tick||pair[0].event_watermark>pair[1].event_watermark||pair[0].occurrence_watermark>pair[1].occurrence_watermark) {return Err("live encounter settlement watermark violated".into());}
            tick_instant(encounter.anchor,engine.now(),self.battle_tick_millis)?;
            encounter.owner.setup().validate(&self.battle)?;
        }
        for (slot,binding) in self.encounter_owners.iter().enumerate() {if let Some(binding)=binding {if self.active_encounters.iter().all(|encounter|encounter.settled||encounter.id!=binding.id||!encounter.participants.contains(&PlayerId(u32::try_from(slot).expect("player index fits")))) {return Err("encounter body index names no live owner".into());}}}
        for boundary in &self.encounter_boundaries {
            let encounter=self.active_encounters.iter().find(|encounter|encounter.id==boundary.id&&!encounter.settled).ok_or("pending encounter boundary has no live owner")?;
            let snapshots=self.battle_snapshots();
            snapshots.try_restore(&encounter.engine_snapshot)?;
            let actor=match boundary.event {
                BoundaryEvent::FeltStress {actor,..}=>actor,
                BoundaryEvent::CarriedStatus {actor,status,..}=>{if status.index()>=self.battle.statuses.len() {return Err("pending encounter status is unknown".into());}actor},
                BoundaryEvent::Attribute {actor,attribute,..}=>{if attribute.index()>=self.battle.attributes.len() {return Err("pending encounter attribute is unknown".into());}actor},
                _=>return Err("unsupported pending world boundary".into()),
            };
            if actor.index()>=encounter.participants.len()||boundary.at<encounter.frontier||boundary.cause.is_some_and(|cause|cause.index()>=self.content.stress_causes.len())||boundary.source.is_some_and(|source|source.index()>=self.chronicle.len()) {return Err("pending encounter boundary attribution violated".into());}
        }
        for episode in &self.live_episodes {
            if episode.leader.index()>=self.players.len()||episode.origin.index()>=self.locations.len()||episode.destination.index()>=self.locations.len()||usize::from(episode.next_index)>episode.encounters.len()||episode.encounters.iter().any(|meeting|meeting.monster.index()>=self.content.monsters.len()||meeting.count==0) {return Err("live episode continuation violated".into());}
        }
        Ok(())
    }
}
