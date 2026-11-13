//! The authoritative owner of causal state and lockstep event processing.

use crate::receipt::Receipt;
use std::collections::BTreeMap;
use std::sync::Arc;
use a2_base::ids::*;
use a2_base::{Permille, SimTime};
use a2_battle::BattlePack;
use a2_content::Content;
use a2_content::runtime::{TraitName,ChronicleName, DriftName, FactName};
use a2_protocol::{Action, FightMode, Policy, Reason, ReasonRef, ShareMode, Turn, TurnReport, Failure};
use serde::{Deserialize, Serialize};
use crate::rng::{stream,RngTag};
pub use crate::state::*;

pub(crate) struct ValidationChronicle<'v, 'a> {
    log: &'a a2_model::chronicle::ChronicleLog,
    reconstructed: Option<ValidationView<'v, 'a>>,
}
enum ValidationView<'v, 'a> {
    #[cfg(test)]
    Owned(a2_model::chronicle::ChronicleViewCell<'a>),
    Shared(&'v a2_model::chronicle::ChronicleViewCell<'a>),
}
impl<'v, 'a> ValidationView<'v, 'a> {
    fn cell(&self) -> &a2_model::chronicle::ChronicleViewCell<'a> {
        match self { #[cfg(test)] Self::Owned(view) => view, Self::Shared(view) => view }
    }
}

/// A batch's literal-unseal chronicle bound to the world it reads.
pub struct BatchChronicle<'a> {
    world: &'a World,
    view: a2_model::chronicle::ChronicleViewCell<'a>,
    reconstructed: bool,
}
impl<'a> BatchChronicle<'a> {
    /// Constructs the view eagerly, opening each selected sealed segment in traversal order.
    pub fn new(world: &'a World) -> Self {
        let (view,reconstructed)=match world.chronicle.unsealed_view() {
            a2_model::chronicle::UnsealedChronicleView::Reconstructed(view)=>(view,true),
            a2_model::chronicle::UnsealedChronicleView::Resident(view)=>(view,false),
        };
        Self {world,view:a2_model::chronicle::ChronicleViewCell::new(view),reconstructed}
    }
    /// The world to which this view belongs.
    pub fn world(&self) -> &'a World { self.world }
    /// The sequential, single-segment cache for this world's literal-unseal sequence.
    pub fn view(&self) -> &a2_model::chronicle::ChronicleViewCell<'a> { &self.view }
    /// Whether literal unsealing reconstructs the sequence.
    pub fn reconstructed(&self) -> bool { self.reconstructed }
    /// Validates the world with the same semantics as literal unsealing.
    pub fn validate_invariants(&self) -> Result<(),String> {
        if !self.reconstructed { return self.world.validate_invariants(); }
        let chronicle=ValidationChronicle {log:&self.world.chronicle,reconstructed:Some(ValidationView::Shared(&self.view))};
        self.world.validate_invariants_from(ChronicleChecked::default(),&chronicle).map(|_| ())
    }
}

impl<'v, 'a> ValidationChronicle<'v, 'a> {
    pub(crate) fn resident(log: &'a a2_model::chronicle::ChronicleLog) -> Self { Self { log, reconstructed: None } }
    #[cfg(test)]
    pub(crate) fn reconstructed(log: &'a a2_model::chronicle::ChronicleLog, view: a2_model::chronicle::ChroniclePositionalView<'a>) -> Self { Self { log, reconstructed: Some(ValidationView::Owned(a2_model::chronicle::ChronicleViewCell::new(view))) } }
    pub(crate) fn len(&self) -> usize { self.reconstructed.as_ref().map_or_else(|| self.log.len(), |view| view.cell().len()) }
    pub(crate) fn get(&self, index: usize) -> Option<std::borrow::Cow<'_, a2_model::state::ChronicleEvent>> {
        match &self.reconstructed { Some(view) => view.cell().borrow_mut().get(index).cloned().map(std::borrow::Cow::Owned), None => self.log.get(index).map(std::borrow::Cow::Borrowed) }
    }
    fn is_sealed(&self) -> bool { self.reconstructed.is_none() && self.log.is_sealed() }
    fn first_recent(&self) -> usize { if self.reconstructed.is_some() { 0 } else { self.log.first_recent() } }
    fn kept_in_order(&self) -> bool { self.reconstructed.is_some() || self.log.kept_in_order() }
    fn resident_from(&self, from: usize) -> Box<dyn Iterator<Item=std::borrow::Cow<'_, a2_model::state::ChronicleEvent>> + '_> {
        match &self.reconstructed {
            Some(_) => Box::new(self.log.held(..).skip(from)),
            None => Box::new(self.log.resident_from(from).map(std::borrow::Cow::Borrowed)),
        }
    }
}

#[derive(Clone,Copy)]
struct PlayerEvent {
    id:EventId, time:SimTime, kind:ChronicleKindId, first_actor:Option<PlayerId>, single_actor:bool,
    value:i32, second:Option<i32>,
}
impl From<&a2_model::state::ChronicleEvent> for PlayerEvent {
    fn from(event:&a2_model::state::ChronicleEvent)->Self {
        Self {id:event.id,time:event.time,kind:event.kind,first_actor:event.actors.first().copied(),single_actor:event.actors.len()==1,value:event.value,second:event.second}
    }
}

pub const SAVE_FORMAT:u32=83;
/// The chronicle value of a thing changing hands, which says where it went: to someone
/// (the event then names them and, after them, whoever it left), to the ground of a
/// place, out of the world, or into a home as one of its furnishings. In the last three
/// the event names whoever had it last.
pub const TRANSFER_TO_SOMEONE:i32=0;
pub const TRANSFER_LEFT_LYING:i32=1;
pub const TRANSFER_DESTROYED:i32=2;
pub const TRANSFER_INTO_A_HOME:i32=3;
pub const TRANSFER_INTO_A_GROUP:i32=4;
/// The chronicle value of a mending, which says whose work it was: its owner's own, or a shop's.
pub const MENDED_BY_HAND:i32=0;
pub const MENDED_AT_A_SHOP:i32=1;
const SNAPSHOT_MAGIC:[u8;4]=*b"A2SV";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdmissionRefusal { Capacity, NoName, RealmEnded }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdmissionCandidate {pub actor:PlayerId,pub name:NameId}

fn empty_content()->Arc<Content> { Arc::new(Content::empty("snapshot")) }


/// A projection of current session permission used when another actor launches group work.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ExternalConsent {pub expires:a2_base::SimInstant,pub activities:Vec<a2_protocol::ActivityCategory>,pub commitments:Vec<CommitmentId>,pub spending_remaining:u32}

#[derive(Clone, Debug, Default)]
pub(crate) struct BattleSnapshotCache(pub(crate) Option<CachedBattleSnapshots>);
#[derive(Clone, Debug)]
pub(crate) struct CachedBattleSnapshots {snapshots:a2_battle::engine::BattleSnapshots,fingerprint:[u8;32]}
impl BattleSnapshotCache {
    fn new(pack:Arc<BattlePack>,fingerprint:[u8;32])->Self {Self(Some(CachedBattleSnapshots {snapshots:a2_battle::engine::BattleSnapshots::new(pack),fingerprint}))}
}
impl PartialEq for BattleSnapshotCache {fn eq(&self,_other:&Self)->bool {true}}
impl Eq for BattleSnapshotCache {}

use crate::by_person::ByPerson;
use crate::shared::Shared;
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct World {
    #[serde(skip)] pub(crate) company_work:Option<Box<crate::company_effects::CompanyWork>>,
    #[serde(skip)] pub(crate) battle_snapshots:BattleSnapshotCache,
    #[serde(skip)] pub(crate) encounter_reads:crate::encounters::EncounterReads,
    pub work:Shared<crate::bridge::work::Work>,
    pub active_encounters:Shared<Vec<crate::encounters::ActiveEncounter>>,
    pub live_episodes:Shared<Vec<crate::encounters::EpisodeContinuation>>,
    pub episode_transitions:Shared<Vec<crate::lifecycle::EpisodeTransition>>,
    pub lifecycle_capture:bool,
    pub live_encounters:bool, pub battle_tick_millis:u16,
    /// The same-minute decision guard persists across bounded scheduler yields.
    pub scheduler_minute:SimTime, pub scheduler_decided:u32,
    pub scheduler_watched:Vec<(PlayerId,Option<Turn>)>,
    /// Gross resolver debits keep spending ceilings independent of same-turn credits.
    pub wallet_debits:ByPerson<u64>,
    pub external_consent:ByPerson<Option<ExternalConsent>>,
    pub encounter_owners:ByPerson<Option<crate::encounters::EncounterBinding>>,
    pub encounter_boundaries:Shared<Vec<crate::encounters::PendingBoundary>>,
    pub crimes:Shared<crate::crime::CrimeState>,
    pub violence:Shared<crate::violence::ViolenceState>,
    pub moments:Shared<Vec<crate::life::whimsy::MomentState>>,
    pub seed:u64, pub content_fp:[u8;32],
    /// Fingerprint of the battle pack fights are resolved under; a snapshot restores only beside the same pack.
    pub battle_fp:[u8;32], pub time:SimTime, pub seq:u64,
    pub groups:Shared<Vec<crate::guilds::Group>>,
    pub players:PlayerTable, pub items:Shared<Vec<ItemInstance>>, pub parties:Shared<Vec<Party>>, pub raids:Shared<Vec<Raid>>,
    pub standing:Shared<CommitmentHistory>,
    pub marriages:Shared<Vec<a2_protocol::MarriageStatus>>,
    pub locations:Shared<Vec<LocationState>>, pub bosses:Shared<Vec<BossState>>,
    /// One for each built floor of the pack, in its order.
    pub floors:Shared<Vec<FloorState>>,
    pub market:Shared<Vec<Vec<u32>>>, pub queue:crate::event_queue::EventQueue,
    pub chronicle:ChronicleLog,
    /// How a run keeps the chronicle's old events. A harness setting, not part of what a run is.
    #[serde(skip)] pub chronicle_keeping:ChronicleKeeping,
    /// The last week of events the guilds' halls serve, which the weekly reckoning reads instead of the chronicle.
    #[serde(skip)] pub(crate) services:crate::service_log::ServiceLog,
    pub registries:Shared<Vec<crate::renown::RegistryBoard>>,
    pub(crate) fame_totals:ByPerson<u64>, pub(crate) fame_days:ByPerson<Vec<FameDay>>, pub(crate) fame_start_days:ByPerson<u32>,
    /// The adoption event for each live goal, by person.
    /// Goal slots are fixed at the same three-goal limit as `MindStatus`.
    pub(crate) goal_events:ByPerson<[Option<(GoalKindId,EventId)>;3]>,
    /// The event that put each person in the career they follow, by person; none before their first.
    pub(crate) career_events:ByPerson<Option<EventId>>,
    /// The wedding event of each marriage, indexed like `marriages`.
    pub(crate) wedding_events:Shared<Vec<EventId>>,
    /// Encounters worth keeping, ascending by id, and how many encounters were fought in all.
    pub fights:Shared<Vec<crate::bridge::FightRecord>>, pub fight_count:u32,
    /// The expeditions the run holds, ascending by id: every one that is out and the ended ones that weighed something. How many
    /// ever began, which of the ended keep their logs (ascending), and every ended one counted.
    pub expeditions:crate::shared::Rows<crate::expedition::Expedition>, pub expedition_count:u32, pub told:Shared<Vec<ExpeditionId>>, pub outings:Shared<crate::expedition::OutingCounts>, pub propagation:PropagationHistory,
    pub storylet_cooldowns:Shared<BTreeMap<(StoryletId,[u32;4]),SimTime>>,
    pub ended:Option<EndReason>, pub input_log:Vec<InputRecord>, pub pending:Option<PendingDecision>,
    /// The fight the pending decision is about, when it is a choice inside one, and the
    /// choices already made in fights of the episode it belongs to.
    pub pending_battle:Option<PendingBattle>, pub battle_inputs:Vec<BattleInput>,
    pub decision_queue:Vec<PlayerId>, pub next_episode:u32,
    pub money_initial:u64, pub money_sources:u64, pub money_sinks:u64,
    pub tallies:crate::instrumentation::Tallies,
    pub ledger:crate::ledger::Ledger,
    /// Native measurements never enter snapshots or controller observations; disabled worlds allocate no buffer.
    #[serde(skip)] pub(crate) tuning_trace:crate::tuning_trace::TuningTrace,
    #[serde(skip)] pub(crate) decision_scratch:crate::instrumentation::DecisionScratch,
    #[serde(skip)] pub(crate) live_commitments:Shared<crate::social::LiveCommitments>,
    #[serde(skip)] pub(crate) chartered:Shared<Vec<GroupId>>,
    #[serde(skip)] pub(crate) guild_deed_totals:Shared<Vec<u64>>,
    #[serde(skip)] pub(crate) presence:Shared<crate::presence::Presence>,
    #[serde(skip)] pub(crate) wanted_board:std::sync::OnceLock<std::sync::Arc<[a2_protocol::WantedEntry]>>,
    #[serde(skip)] pub(crate) episode_company:Shared<crate::attribution::EpisodeCompany>,
    #[serde(skip)] pub(crate) pending_wakes:PendingWakes,
    #[serde(skip)] pub(crate) replay_checks:Shared<crate::bridge::ReplayChecks>,
    #[serde(skip)] pub(crate) waiting_parties:Shared<crate::social::WaitingParties>,
    pub combat_metrics:Shared<CombatMetrics>,
    pub misinformation_metrics:Shared<MisinformationMetrics>,
    /// What daily life keeps beyond its people: one entry for each water, chest and
    /// dwelling of the pack, whatever stands until it is ready, and today's weather.
    pub waters:Shared<Vec<crate::life::WaterState>>,
    /// What each place holds of each game of the pack, by the game's id.
    pub game:Shared<Vec<crate::life::game::GameStock>>, pub chests:Shared<Vec<crate::life::ChestState>>, pub batches:Shared<Vec<crate::life::Batch>>, pub dwellings:Shared<Vec<crate::life::DwellingState>>, pub taverns:Shared<Vec<crate::life::Tavern>>, pub weather:a2_base::Weather,
    /// The apprenticeships under way, in the order they opened.
    pub apprenticeships:Shared<Vec<crate::life::making::apprenticeship::Term>>,
    /// The songs of the towns' taverns, ascending by town and then by when each was made.
    pub songs:Shared<Vec<crate::life::songs::Song>>,
    pub weather_history:[Option<a2_base::Weather>;2],pub weather_day:Option<u32>,
    /// One entry for each trap and each hidden room of the pack.
    pub traps:Shared<Vec<crate::dungeon::TrapState>>, pub rooms:Shared<Vec<crate::dungeon::RoomState>>,
    /// The recipes something has been made by, ascending.
    pub first_made:Shared<Vec<RecipeId>>,
    /// The best grade of work made of each craft yet, by craft: a piece is told only when it beats this.
    #[serde(skip)] pub(crate) made_best:[u8; crate::life::crafting::CRAFTS.len()],
    /// Every count of something made or caught that is followed from hand to hand, by its id.
    pub lots:Shared<Vec<crate::life::Lot>>,
    /// One state for each garden plot of the pack, and what the gardens have come to.
    pub garden:Shared<crate::life::garden::Gardens>,
    /// Each town's cook-off of the day, by town, while it takes entries; none outlives its feast day.
    pub cook_offs:Shared<Vec<crate::life::larder::feast::CookOff>>,
    /// The meals at counters that may still be reviewed, and the reviews on the towns' notice boards.
    pub patronage:Shared<crate::life::patronage::Patronage>,
    #[serde(skip)] pub trace_player:Option<PlayerId>,
    /// Everyone else whose decisions are traced too, ascending.
    #[serde(skip)] pub traced:Vec<PlayerId>,
    #[serde(skip)] pub traces:Vec<DecisionRecord>,
    #[serde(skip,default="empty_content")] pub content:Arc<Content>,
    #[serde(skip)] pub battle:Arc<BattlePack>,
    /// The words events and offers are told in. Nothing decides on them and nothing hashes them,
    /// so a world without a pack is the same world, and tells its events by their kind's name.
    #[serde(skip)] pub telling:Arc<a2_content::telling::TellingPack>,
    #[serde(skip)] pub links:Shared<crate::bridge::Links>,
    pub(crate) barrier:crate::barrier::BarrierState,
    #[serde(with="crate::company_effects::saved_continuations")]
    pub(crate) continuations:ByPerson<Option<Box<crate::company_effects::Continuation>>>,
}
/// How much of a world's chronicle has passed validation, and what its events said of the
/// commitments: the earliest receipt of each commitment the history held, and receipts naming
/// one it did not hold yet. See `World::validate_invariants_after`.
#[derive(Clone, Debug, Default)]
pub struct ChronicleChecked {events:usize,receipts:Vec<Option<(SimTime,EventId)>>,ahead:Vec<(usize,(SimTime,EventId))>}
/// How many entries a list that keeps a run's history makes room for at a time.
const HISTORY_STEP:usize=1024;
/// Makes room for one more entry in a list that only grows and is kept for the whole
/// run. Room is taken in fixed steps: doubling leaves up to half of a long history's
/// allocation empty, which a world of a hundred people pays for in megabytes.
pub(crate) fn room_for_one<T>(history:&mut Vec<T>) {if history.len()==history.capacity() {history.reserve_exact(HISTORY_STEP);}}

/// More decisions than this for each person in one minute of the clock is no crowd's
/// doing: it is people waking each other without end. A structural bound, not a rule.
const DECISIONS_A_MINUTE_EACH:usize=64;
/// How many decisions a head, at the end of a minute that will not end, are kept to say who made them.
const WATCHED_DECISIONS_EACH:usize=4;
/// How many of those deciders the stop names.
const LIVELOCK_NAMED:usize=8;
impl World {
    fn replay_pack_fingerprint(&self)->[u8;32] {
        if let Some(cache)=self.battle_snapshots.0.as_ref().filter(|cache|cache.snapshots.uses(&self.battle)) {cache.fingerprint}
        else {self.battle.fingerprint()}
    }

    pub(crate) fn battle_snapshots(&self)->a2_battle::engine::BattleSnapshots {
        match &self.battle_snapshots.0 {
            Some(cache) if cache.snapshots.uses(&self.battle)=>cache.snapshots.clone(),
            _=>a2_battle::engine::BattleSnapshots::new(self.battle.clone()),
        }
    }

    /// Saved gate counts plus reusable native working allocation, including spare
    /// capacity. Working counts are cleared before the allocation is returned here.
    pub fn instrumentation_state_bytes(&self)->u64 {self.tallies.state_bytes()+self.ledger.state_bytes()+u64::try_from(std::mem::size_of::<crate::instrumentation::DecisionScratch>()).expect("size fits")+self.decision_scratch.backing()+self.tuning_trace.as_ref().map_or(u64::try_from(std::mem::size_of::<crate::tuning_trace::TuningTrace>()).expect("size fits"),|trace|trace.state_bytes())}
    pub fn new(content:&Content,battle:&BattlePack,seed:u64)->Self {
        let mut content=content.clone();content.resolve_runtime().expect("content runtime references must resolve");
        Self::with_shared(Arc::new(content),Arc::new(battle.clone()),seed,&[])
    }
    /// The same world told in `telling`'s words. The pack must have been compiled against this
    /// world's content, since its sentences are found by chronicle kind.
    pub fn told_in(mut self,telling:Arc<a2_content::telling::TellingPack>)->Self {
        self.set_telling(telling);self
    }
    pub fn set_telling(&mut self,telling:Arc<a2_content::telling::TellingPack>) {
        telling.check_world(&self.content_fp).expect("a world is told in words compiled against its own content");
        self.telling=telling;
    }
    /// Independent worlds share immutable packs; simulation and histories stay private.
    pub fn new_shared(content:Arc<Content>,battle:Arc<BattlePack>,seed:u64)->Self {
        content.validate_runtime_cache().expect("shared worlds require current runtime references");
        content.validate_runtime().expect("shared worlds require a compiled playable pack");
        Self::with_shared(content,battle,seed,&[])
    }
    /// A world in which the people named in `given` have the sheets given for them and
    /// everyone else is dealt one. A given sheet is held to what any sheet is held to.
    pub fn new_shared_given(content:Arc<Content>,battle:Arc<BattlePack>,seed:u64,given:&[(PlayerId,crate::sheet::Sheet)])->Result<Self,String> {
        content.validate_runtime_cache()?;
        for (index,(player,sheet)) in given.iter().enumerate() {
            if player.0>=u32::from(content.population.count)||given[..index].iter().any(|(other,_)|other==player) {return Err(format!("player {} cannot be given a sheet: there is no such person, or they are given two",player.0));}
            crate::sheet::validate(&content,sheet).map_err(|error|format!("player {}: {error}",player.0))?;
        }
        Ok(Self::with_shared(content,battle,seed,given))
    }
    fn with_shared(content:Arc<Content>,battle:Arc<BattlePack>,seed:u64,given:&[(PlayerId,crate::sheet::Sheet)])->Self {
        validate_content_functions(&content).expect("compiled content references an unavailable function");
        let battle_fp=battle.fingerprint();
        let battle_snapshots=BattleSnapshotCache::new(battle.clone(),battle_fp);
        let mut world=Self {continuations:Default::default(),company_work:None,presence:Default::default(),wanted_board:std::sync::OnceLock::from(std::sync::Arc::<[a2_protocol::WantedEntry]>::from(Vec::new())),guild_deed_totals:Shared::from(Vec::new()),episode_company:Default::default(),pending_wakes:Default::default(),encounter_reads:Default::default(),battle_snapshots,active_encounters:Shared::from(Vec::new()),live_episodes:Shared::from(Vec::new()),episode_transitions:Shared::from(Vec::new()),lifecycle_capture:false,live_encounters:false,battle_tick_millis:content.world_physics.battle_tick_millis,scheduler_minute:SimTime::ZERO,scheduler_decided:0,scheduler_watched:Vec::new(),wallet_debits:vec![0;usize::from(content.population.count)].into(),external_consent:vec![None;usize::from(content.population.count)].into(),encounter_owners:vec![None;usize::from(content.population.count)].into(),encounter_boundaries:Shared::from(Vec::new()),crimes:Default::default(),violence:Default::default(), seed,content_fp:content.fingerprint(),battle_fp,battle:battle.clone(),telling:Arc::default(),links:Shared::from(crate::bridge::Links::new(&content,&battle)),time:SimTime::ZERO,seq:0,
            players:PlayerTable::default(),items:Shared::from(Vec::new()),groups:Shared::from(Vec::new()),parties:Shared::from(Vec::new()),raids:Shared::from(Vec::new()),standing:Shared::from(CommitmentHistory::default()),marriages:Shared::from(Vec::new()),
            locations:content.locations.iter().map(|l|LocationState {pool:l.spawn_pool,replenished:SimTime::ZERO,discovered:!l.hidden}).collect(),
            bosses:content.bosses.iter().map(|b|BossState {life:a2_battle::LifeState::Active,blood:None,stabilized_ticks:0,contribution:Vec::new(),origins:Vec::new(),next_injury:0,injured_at:SimTime::ZERO,guards:Vec::new(),killer:None,equipment_kept:false,injuries:Vec::new(),gear:Vec::new(),extracted:Vec::new(),hp:b.phases.iter().map(|p|p.hp).sum(),phase:0,engaged_by:None,attempts:0,fallen:None}).collect(),floors:Shared::from(Self::first_floors(&content)),
            work:Default::default(),weather_history:[None;2],weather_day:None,market:vec![Vec::new();content.items.len()].into(),queue:Default::default(),chronicle:ChronicleLog::new(),chronicle_keeping:ChronicleKeeping::Whole,services:Default::default(),registries:Shared::from(Vec::new()),fame_totals:vec![0;usize::from(content.population.count)].into(),fame_days:vec![vec![FameDay {day:0,fame:0}];usize::from(content.population.count)].into(),fame_start_days:vec![0;usize::from(content.population.count)].into(),goal_events:ByPerson::default(),career_events:ByPerson::default(),wedding_events:Shared::from(Vec::new()),fights:Shared::from(Vec::new()),fight_count:0,expeditions:Default::default(),expedition_count:0,told:Shared::from(Vec::new()),outings:Default::default(),propagation:PropagationHistory::default(),
            storylet_cooldowns:Shared::from(BTreeMap::new()),ended:None,input_log:Vec::new(),pending:None,pending_battle:None,battle_inputs:Vec::new(),decision_queue:Vec::new(),next_episode:0,
            trace_player:None,traced:Vec::new(),traces:Vec::new(),money_initial:u64::from(content.population.count)*u64::from(content.population.wallet),money_sources:0,money_sinks:0,tallies:crate::instrumentation::Tallies::new(content.bosses.len()),ledger:crate::ledger::Ledger::new(content.items.len()),decision_scratch:Default::default(),barrier:Default::default(),live_commitments:Default::default(),chartered:Shared::from(Vec::new()),replay_checks:Default::default(),waiting_parties:Default::default(),tuning_trace:Default::default(),combat_metrics:Shared::from(CombatMetrics::default()),misinformation_metrics:Shared::from(MisinformationMetrics::default()),
            moments:vec![Default::default();content.moments.len()].into(),waters:Shared::from(crate::life::larder::waters(&content)),game:Shared::from(crate::life::game::game_stocks(&content)),chests:Shared::from(crate::life::making::chests(&content)),batches:Shared::from(Vec::new()),apprenticeships:Shared::from(Vec::new()),songs:Shared::from(Vec::new()),traps:Shared::from(crate::dungeon::traps(&content)),rooms:Shared::from(crate::dungeon::rooms(&content)),first_made:Shared::from(Vec::new()),made_best:[0;crate::life::crafting::CRAFTS.len()],lots:Shared::from(Vec::new()),cook_offs:Shared::from(Vec::new()),dwellings:Shared::from(crate::life::home::dwellings(&content)),garden:Shared::from(crate::life::garden::gardens(&content)),taverns:Shared::from(crate::life::tavern::taverns(&content)),patronage:Default::default(),weather:crate::life::leisure::FIRST_WEATHER,content:content.clone() };
        world.spawn(given);
        world.made_best=world.best_work();
        world.ledger.money_source(crate::ledger::MoneySource::Birth,world.money_initial);
        #[cfg(feature = "memory-audit")] crate::memory::capture(&world);
        world
    }
    fn best_work(&self)->[u8;crate::life::crafting::CRAFTS.len()] {
        let mut best=[0u8;crate::life::crafting::CRAFTS.len()];
        for player in &self.players {
            for (at,grades) in player.making.works.made.iter().enumerate().take(best.len()) {
                if let Some(top)=grades.iter().rposition(|count|*count>0) {best[at]=best[at].max(u8::try_from(top+1).expect("a grade fits"));}
            }
        }
        best
    }
    fn spawn(&mut self,given:&[(PlayerId,crate::sheet::Sheet)]) {
        let population=self.content.population.clone();
        let mut rng=stream(self.seed,RngTag::Spawn,0,0);
        let content=Arc::clone(&self.content);
        let cast:Vec<_>=content.cast_present().collect();
        let mut names:Vec<NameId>=(0..self.content.names.len()).map(|i|NameId(u16::try_from(i).expect("name fits"))).filter(|id|!self.content.is_retired(*id)&&!content.cast.iter().any(|member|member.handle==*id)).collect();
        let mut name_rng=stream(self.seed,RngTag::Names,0,0);for i in (1..names.len()).rev(){let j=name_rng.range(0,u32::try_from(i+1).expect("names fit")) as usize;names.swap(i,j);}
        assert!(names.len()>=usize::from(population.count),"population requires distinct names");
        for raw in 0..u32::from(population.count) {self.spawn_person(PlayerId(raw),names[raw as usize],cast.get(raw as usize).copied(),given);}
        for (raw,member) in cast.iter().enumerate() {
            let mut friends:Vec<_>=member.friends.iter().filter_map(|friend|cast.iter().position(|other|other.id==*friend)).map(|at|PlayerId(u32::try_from(at).expect("players fit"))).collect();
            friends.sort();
            self.players[raw].relations.extend(friends.into_iter().map(|to|friend_from_before(to,&content.world_physics)));
            for &(target,affinity) in &member.affinities {
                let Some(at)=cast.iter().position(|other|other.id==target) else {continue;};
                let to=PlayerId(u32::try_from(at).expect("players fit"));
                let relations=&mut self.players[raw].relations;
                if let Some(tie)=relations.iter_mut().find(|tie|tie.to==to) {tie.affinity=affinity;} else {
                    relations.push(Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to,familiarity:Permille::ZERO,trust:a2_base::Signed::new(0),affinity,respect:Permille::ZERO,friend:false,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});
                }
            }
            self.players[raw].relations.sort_by_key(|tie|tie.to);
        }
        let first=u16::try_from(cast.len()).expect("the cast is within the population");
        let (grouping,mut grouped)=(population.friend_count.min(population.count-first),0u16);
        while grouped<grouping {
            let size=if population.friend_min==population.friend_max {population.friend_min} else {u16::try_from(rng.range(u32::from(population.friend_min),u32::from(population.friend_max)+1)).expect("group fits")};
            if size==0 {break;} let end=(grouped+size).min(grouping);
            for raw in grouped..end {for other in grouped..end {if raw!=other {self.players[usize::from(first+raw)].relations.push(friend_from_before(PlayerId(u32::from(first+other)),&content.world_physics));}}} grouped=end;
        }
        for raw in 0..u32::from(population.count) {self.life_spawn(PlayerId(raw));}
        if !self.players.is_empty() {self.schedule(SimTime(360),EventKind::DayStart);}
    }
    fn spawn_person(&mut self,id:PlayerId,generated_name:NameId,authored:Option<&a2_content::CastDef>,given:&[(PlayerId,crate::sheet::Sheet)]) {
        let population=self.content.population.clone();
        let gender=authored.map_or_else(||{
            let total:u32=population.gender_weights.iter().map(|(_,weight)|u32::from(*weight)).sum();
            let mut draw=stream(self.seed,RngTag::Gender,u64::from(id.0),0).range(0,total);
            for &(gender,weight) in &population.gender_weights {if draw<u32::from(weight) {return gender;}draw-=u32::from(weight);}
            unreachable!("gender weights cover their total")
        },|member|member.gender);
        let mut traits=BTreeMap::new();
        let mut rng=stream(self.seed,RngTag::Traits,u64::from(id.0),0);
        for &(kind,lo,mode,hi) in &population.trait_ranges {let value=if lo==hi {u32::from(lo)} else {sample_triangle(&mut rng,lo,mode,hi)};traits.insert(kind,Permille::new(i32::try_from(value).expect("trait fits")));}
        if let Some(member)=authored {traits.extend(member.temperament.iter().copied());}
        let sheet=given.iter().find(|(who,_)|*who==id).map_or_else(||authored.map_or_else(||crate::sheet::generate(&self.content,self.seed,id),|member|member.sheet.clone()),|(_,sheet)|sheet.clone());
        let hp=self.content.tuning.hp_at_level(1).checked_mul(u32::from(authored.map_or(1,|member|member.combat_multiplier.get()))).expect("starting HP fits");
        let name=authored.map_or(generated_name,|member|member.handle);
        let scene=self.scene_entry(id,population.start,None);
        let mind=a2_protocol::MindStatus {traits:traits.iter().map(|(id,value)|a2_protocol::TraitStatus {kind:*id,value:*value}).collect(),career:None,career_since:self.time,candidate_career:None,candidate_reviews:0,last_review_day:None,goals:a2_base::FixedVec::new(),intention:None,recent_shock:None,unproductive_training:Vec::new()};
        self.players.push(Player {id,name,gender,controller:Controller::Heuristic,life:Life::Alive,body:Body {level:1,xp:0,hp,hp_max:hp,fatigue:0,location:population.start},activity:None,wake_gen:0,group:None,party:None,raid:None,expedition:None,wallet:population.wallet,
            policy:Policy {potion_below:Permille::new(i32::from(self.content.tuning.default_potion_below)),retreat_below:Permille::new(i32::from(self.content.tuning.default_retreat_below)),tavern_talk:self.content.world_physics.starting_tavern_talk,share:ShareMode::Open, fights: FightMode::Habit, encounters: a2_protocol::EncounterPolicy::AvoidStronger, lodging: a2_base::Lodging::Bunk},inventory:BTreeMap::new(),unique_items:Vec::new(),weapon:None,armor:Default::default(),slots:[Some(population.combat_skill),None,None],proficiency:BTreeMap::from([(population.combat_skill,Permille::ZERO)]),base_traits:traits.clone(),trait_drift:BTreeMap::new(),pending_drift:BTreeMap::new(),drift_week:BTreeMap::new(),drift_week_day:self.time.day(),wealth_loss_active:false,knowledge_sales:KnowledgeSales {week:calendar_week(self.time),count:0},romance:Default::default(),renown:crate::renown::Renown::new(self.content.renown.karma_limit),traits,beliefs:Vec::new(),incidents:Default::default(),impressions:Vec::new(),relations:Vec::new(),standing:Standing::default(),quests:Vec::new(),completed_quests:Vec::new(),map:crate::map::Map::new(&self.content),explored_locations:Vec::new(),rewarded_discoveries:vec![population.start],failures:Vec::new(),last_inn:None,episode_damage:0,episode_remedies:0,whimsy:Default::default(),fighting:FightingCarry::default(),nerve:crate::life::leisure::Nerve::default(),cognition:Default::default(),mind:mind.into(),settling:Default::default(),last_outcome:None,wealth_history:[population.wallet;7],last_review_day:u32::MAX,conditions:Vec::new(),habits:Vec::new(),sheet,making:Default::default(),larder:Default::default(),home:Default::default(),apothecary:Default::default(),medicine:Default::default(),counter:None,days:Vec::new(),scene});
        self.goal_events.push([None;3]);self.career_events.push(None);
        self.standing.commitments.size_decoded_cache(self.players.len());
        let kind=authored.map(|member|member.weapon_type).or_else(||crate::sheet::starting_weapon_type(&self.content,self.players[id.index()].sheet.traits.iter().copied()));
        let weapon=self.create_item(crate::sheet::starting_weapon(&self.content,kind),id,crate::ledger::Source::Birth);self.players[id.index()].weapon=Some(weapon);
        self.observe_facts(id);self.schedule(self.time,EventKind::Wake {player:id,generation:0});
        if let Some(member)=authored {for &condition in &member.starts_with {self.apply_condition(id,condition,1);}}
    }
    pub fn admission_candidate(&self,population_limit:u16)->Result<AdmissionCandidate,AdmissionRefusal> {
        if self.ended.is_some()||(!self.players.is_empty()&&self.players.iter().all(|player|!player.is_alive())) {return Err(AdmissionRefusal::RealmEnded);}
        let names=self.eligible_admission_names();
        let used:BTreeMap<_,_>=self.players.iter().map(|player|(player.name,())).collect();
        let name=names.iter().copied().find(|name|!used.contains_key(name)).ok_or(AdmissionRefusal::NoName)?;
        let policy_limit=usize::from(population_limit).min(names.len());
        if self.players.len()>=policy_limit {return Err(AdmissionRefusal::Capacity);}
        Ok(AdmissionCandidate {actor:PlayerId(u32::try_from(self.players.len()).expect("birth domain fits")),name})
    }
    pub fn admit_player(&mut self,id:PlayerId,name:NameId,population_limit:u16,external_slot:u16)->Result<(),String> {
        if self.admission_candidate(population_limit).map_err(|reason|format!("{reason:?}"))?!=(AdmissionCandidate {actor:id,name}) {return Err("admission actor or name differs from the next roster slot".into());}
        self.wallet_debits.push(0);self.external_consent.push(None);self.encounter_owners.push(None);self.fame_totals.push(0);self.fame_days.push(vec![FameDay {day:self.time.day(),fame:0}]);self.fame_start_days.push(self.time.day());
        self.spawn_person(id,name,None,&[]);
        self.players[id.index()].controller=Controller::External(external_slot);
        self.money_initial=self.money_initial.checked_add(u64::from(self.content.population.wallet)).expect("birth purse total fits");
        self.ledger.money_source(crate::ledger::MoneySource::Birth,u64::from(self.content.population.wallet));
        self.life_spawn(id);
        Ok(())
    }
    fn eligible_admission_names(&self)->Vec<NameId> {
        (0..self.content.names.len()).map(|index|NameId(u16::try_from(index).expect("name fits"))).filter(|name|!self.content.is_retired(*name)&&!self.content.cast.iter().any(|member|member.handle==*name)).collect()
    }
    /// Read-only views of the future-causal records the chronicle's referential checks use.
    /// Each is indexed as the state holds it: by subject, by player, or by marriage.
    pub fn fame_totals(&self)->&ByPerson<u64> {&self.fame_totals}
    pub fn fame_days(&self)->&ByPerson<Vec<FameDay>> {&self.fame_days}
    pub fn goal_events(&self)->&ByPerson<[Option<(GoalKindId,EventId)>;3]> {&self.goal_events}
    pub fn career_events(&self)->&ByPerson<Option<EventId>> {&self.career_events}
    pub fn wedding_events(&self)->&[EventId] {&self.wedding_events}
    pub fn enable_lifecycle_capture(&mut self) {self.lifecycle_capture=true;}
    pub fn take_episode_transitions(&mut self)->Vec<crate::lifecycle::EpisodeTransition> {std::mem::take(&mut self.episode_transitions)}
    pub(crate) fn episode_ended(&mut self,player:PlayerId,activity:&crate::state::Activity,end:crate::tuning_trace::EpisodeEnd,evidence:Option<a2_protocol::ActionOutcome>) {
        let outcome=match end {
            crate::tuning_trace::EpisodeEnd::Completed=>Some(crate::lifecycle::EpisodeTransitionOutcome::Completed {evidence:evidence.expect("completed activity carries its resolver evidence")}),
            crate::tuning_trace::EpisodeEnd::Interrupted=>Some(crate::lifecycle::EpisodeTransitionOutcome::Interrupted),
            crate::tuning_trace::EpisodeEnd::Death=>Some(crate::lifecycle::EpisodeTransitionOutcome::Death),
            crate::tuning_trace::EpisodeEnd::Censored=>None,
        };
        if self.lifecycle_capture&&let Some(outcome)=outcome {self.episode_transitions.push(crate::lifecycle::EpisodeTransition {player,episode:activity.id,outcome});}
        if self.players[player.index()].scene.as_ref().is_some_and(|presence| presence.walk_of == Some(activity.id)) {
            self.stop_scene_motion(player,a2_base::SimInstant::from(self.time));
        }
        if end!=crate::tuning_trace::EpisodeEnd::Completed {self.release_unfought_boss(player,activity);}
        self.tuning_episode_ended(player,activity,end);
    }
    pub(crate) fn current_episode_ended(&mut self,player:PlayerId,end:crate::tuning_trace::EpisodeEnd) {
        if let Some(activity)=self.players[player.index()].activity.clone() {self.episode_ended(player,&activity,end,None);}
    }
    /// Seals the chronicle's events older than `days` days every `days` days, from the second such stretch on: every event
    /// stays in the history, compressed, and only those of a kind rare enough to tell and those the state of the world still
    /// names stay resident.
    pub fn seal_chronicle_older_than(&mut self,days:u32)->Result<(),String> {
        if days<MIN_CHRONICLE_WINDOW_DAYS {return Err(format!("a chronicle window of {days} days is shorter than the {MIN_CHRONICLE_WINDOW_DAYS} the simulation looks back over"));}
        self.chronicle_keeping=ChronicleKeeping::Seal {days};Ok(())
    }
    pub fn seal_chronicle_when_due(&mut self) {
        let ChronicleKeeping::Seal {days:window}=self.chronicle_keeping else {return;};
        let today=self.time.day();
        if today<2*window||today%window!=0 {return;}
        let upto=self.chronicle.partition_point(|event|event.time.day()+window<today);
        if upto<=self.chronicle.first_recent() {return;}
        let mut held=a2_base::ids::events_held(||{encoded_len(self);});
        held.retain(|id|(*id as usize)<upto);held.sort_unstable();held.dedup();
        let mut seen=vec![0u64;self.content.chronicle_kinds.len()];
        for (kind,count) in self.chronicle.unresident_by_kind().iter().enumerate() {seen[kind]+=count;}
        for event in self.chronicle.iter() {seen[event.kind.index()]+=1;}
        let person_days=u64::try_from(self.players.len()).expect("players fit")*u64::from(today.max(1));
        let bulk:Vec<bool>=seen.iter().zip(&self.content.chronicle_kinds).map(|(count,kind)|count.saturating_mul(BULK_KIND_ONE_IN)>=person_days&&!SEARCHED_KINDS.contains(&kind.name.as_str())).collect();
        let keep=|event:&ChronicleEvent|!bulk[event.kind.index()]||held.binary_search(&event.id.0).is_ok();
        self.chronicle.seal(upto,keep);
    }
    pub fn hash(&self)->[u8;32] {
        let mut hashed=SnapshotHasher {hasher:blake3::Hasher::new(),pending:Vec::with_capacity(SNAPSHOT_HASH_CHUNK)};
        hashed.hasher.update(&SNAPSHOT_MAGIC);hashed.hasher.update(&SAVE_FORMAT.to_le_bytes());
        *postcard::serialize_with_flavor::<Self,_,_>(self,hashed).expect("world serialization cannot fail").as_bytes()
    }
    /// The length of `snapshot()`, counted without building it.
    pub fn snapshot_len(&self)->usize {SNAPSHOT_MAGIC.len()+std::mem::size_of_val(&SAVE_FORMAT)+encoded_len(self)}
    pub fn snapshot(&self)->Vec<u8> {let mut bytes=Vec::from(SNAPSHOT_MAGIC);bytes.extend_from_slice(&SAVE_FORMAT.to_le_bytes());postcard::to_extend(self,bytes).expect("world serialization cannot fail") }
    pub fn restore(content:&Content,battle:&BattlePack,bytes:&[u8])->Result<Self,String> {validate_content_functions(content)?;let header=bytes.get(..8).ok_or("truncated snapshot header")?;if header[..4]!=SNAPSHOT_MAGIC{return Err("not a simulation snapshot".into());}let version=u32::from_le_bytes(header[4..8].try_into().expect("four bytes"));if version!=SAVE_FORMAT{return Err(format!("snapshot format {version}, expected {SAVE_FORMAT}"));}let world:Self=postcard::from_bytes(&bytes[8..]).map_err(|e|e.to_string())?;Self::restore_bound(content,battle,world)}
    /// Rebind and validate a world decoded from the current save format. Its owner
    /// must check the encoded format and any enclosing checksum before calling this.
    /// Pack fingerprints, native functions, runtime bindings and state invariants
    /// receive the same checks as a byte snapshot.
    pub fn restore_decoded(content:&Content,battle:&BattlePack,world:Self)->Result<Self,String> {
        validate_content_functions(content)?;Self::restore_bound(content,battle,world)
    }
    fn restore_bound(content:&Content,battle:&BattlePack,mut world:Self)->Result<Self,String> {
        world.pending_wakes=PendingWakes::of(&world.queue);
        world.chartered=world.groups.iter().filter(|group|group.guild.level>0).map(|group|group.id).collect();
        if world.content_fp!=content.fingerprint() {return Err("snapshot content fingerprint differs".into());}
        if world.battle_fp!=battle.fingerprint() {return Err("snapshot battle pack fingerprint differs".into());}
        let mut restored_content=content.clone();restored_content.resolve_runtime()?;world.content=Arc::new(restored_content);world.battle=Arc::new(battle.clone());world.battle_snapshots=BattleSnapshotCache::new(world.battle.clone(),world.battle_fp);world.links=Shared::from(crate::bridge::Links::new(&world.content,&world.battle));
        world.services=crate::service_log::ServiceLog::rebuilt(world.chronicle.iter(),&world.content.runtime,world.time);
        world.guild_deed_totals=Shared::from(world.counted_guild_deeds());
        world.made_best=world.best_work();
        if let Some(waiting)=&world.pending_battle {
            if waiting.player.index()>=world.players.len()||waiting.party.is_empty()||waiting.party.windows(2).any(|pair|pair[0]>=pair[1])||waiting.party.iter().any(|id|id.index()>=world.players.len())||waiting.party.get(usize::from(waiting.actor))!=Some(&waiting.player)||waiting.view.me.id!=a2_battle::ActorId(waiting.actor) {return Err("pending battle identity violated".into());}
            waiting.view.validate(&world.battle).map_err(|error|format!("pending battle view: {error}"))?;
        }
        if world.wallet_debits.len()!=world.players.len()||world.external_consent.len()!=world.players.len()||world.encounter_owners.len()!=world.players.len() {return Err("actor-indexed resolver state cardinality differs".into());}
        if world.episode_transitions.iter().any(|transition|transition.player.index()>=world.players.len()) {return Err("episode transition actor identity violated".into());}
        if world.scheduler_minute>world.time||world.scheduler_decided as usize>DECISIONS_A_MINUTE_EACH*world.players.len().max(1)||world.scheduler_watched.iter().any(|(actor,_)|actor.index()>=world.players.len()) {return Err("bounded scheduler guard violated".into());}
        if world.continuations.len()>world.players.len() {return Err("suspended turn actor is outside the population".into());}
        if world.barrier.inbox.iter().any(|(person,_)|person.index()>=world.players.len()) {return Err("an inboxed write is for someone outside the population".into());}
        if world.barrier_enabled() {
            world.continuations.resize(world.players.len(),None);
            if world.continuations.iter().enumerate().any(|(index,turn)|turn.is_some()&&!world.decision_queue.contains(&PlayerId(u32::try_from(index).expect("person index fits")))) {
                return Err("suspended turn has no ready decision".into());
            }
            world.enable_barrier_with(world.barrier_workers())?;
        }else if world.continuations.iter().any(Option::is_some)||world.barrier.decisions_at.is_some()||!world.barrier.inbox.is_empty() {
            return Err("serial snapshots cannot hold suspended barrier turns".into());
        }
        world.validate_invariants()?;world.validate_live_encounters()?;
        // Readers of a restored world ask after open commitments; list them once, not per question.
        world.live_commitments.refresh(&world.standing.commitments);
        world.live_commitments.refresh_raid_calls(&world.standing.commitments);world.standing.commitments.size_decoded_cache(world.players.len());
        #[cfg(feature = "memory-audit")] crate::memory::capture(&world);
        Ok(world)}
    /// Group authority never grants a leader permission to begin new danger for an absent controller.
    pub fn group_activity_authorized(&self,leader:PlayerId,action:&Action)->bool {
        if !self.live_encounters {return true;}
        let category=a2_protocol::ActivityCategory::of(action);
        if !matches!(category,a2_protocol::ActivityCategory::Combat|a2_protocol::ActivityCategory::Travel)&&!matches!(action,Action::Rest {..}|Action::RestToHeal {..}) {return true;}
        self.group_members(leader).iter().all(|member|{
            if *member==leader||!matches!(self.players[member.index()].controller,Controller::External(_)) {return true;}
            let fee=match action {Action::Rest {..}|Action::RestToHeal {..}=>self.lodging_quote(&self.players[member.index()]).map_or(0,|quote|quote.fee),Action::Travel {to}=>self.content.hub_travel_fee(self.players[member.index()].body.location,*to).unwrap_or(0),_=>0};
            if category==a2_protocol::ActivityCategory::Rest&&fee==0 {return true;}
            let Some(consent)=&self.external_consent[member.index()] else {return false;};
            if fee>consent.spending_remaining {return false;}

            if consent.expires<=self.time.into()||!consent.activities.contains(&category) {return false;}
            if matches!(action,Action::FightBoss) {
                let Some(boss)=self.content.bosses.iter().find(|boss|boss.location==self.players[leader.index()].body.location) else {return false;};
                return consent.commitments.iter().any(|id|self.standing.commitments.get(id.index()).is_some_and(|commitment|matches!(commitment.proposal,a2_protocol::Proposal::RaidSignup {boss:authorized} if authorized==boss.id)&&commitment.recipient==*member&&matches!(commitment.phase,CPhase::Open|CPhase::Proposed)));
            }
            true
        })
    }
    pub fn setup_external(&mut self,player:PlayerId,slot:u16)->Result<(),String> {let p=self.players.get_mut(player.index()).ok_or("unknown player")?;if !p.is_alive(){return Err("player is dead".into());}p.controller=Controller::External(slot);Ok(())}
    pub fn pending_decision(&self)->Option<&PendingDecision>{self.pending.as_ref()}
    pub fn pending_battle(&self)->Option<&PendingBattle>{self.pending_battle.as_ref()}
    /// Whether the episode `player` is about to finish could stop inside a fight: it is one
    /// that meets things, and someone living in the group fights by hand.
    fn fights_may_wait(&self,player:PlayerId)->bool {
        let meets=self.players[player.index()].activity.as_ref().is_some_and(|activity|matches!(activity.action,Action::Travel {..}|Action::Hunt {..}|Action::Explore|Action::FightBoss));
        meets&&self.group_members(player).iter().any(|member|self.players[member.index()].is_alive()&&self.players[member.index()].policy.fights==FightMode::ByHand)
    }
    /// Lets habit take the choice a fight is waiting for.
    fn fight_by_habit(&mut self,waiting:PendingBattle) {
        let intent=a2_battle::Decider::choose(&mut a2_battle::Doctrine::new(&self.battle),&waiting.view);
        self.battle_inputs.push(BattleInput {episode:waiting.episode,index:waiting.index,actor:waiting.actor,intent});
    }
    pub(crate) fn service_player_battle(&mut self) {
        while self.violence.pending.is_some() {
            let waiting=self.pending_battle.take().expect("a player fight waiting for a choice has its question");
            if matches!(self.players[waiting.player.index()].controller,Controller::External(_)) {
                self.pending=Some(PendingDecision {player:waiting.player,seq:self.seq,attempt:0});self.pending_battle=Some(waiting);return;
            }
            self.fight_by_habit(waiting);self.resume_player_violence();
        }
    }
    pub(crate) fn schedule(&mut self,time:SimTime,event:EventKind) {assert!(time>=self.time,"events cannot travel backward");self.seq=self.seq.checked_add(1).expect("scheduler sequence exhausted");self.pending_wakes.queued(&event);self.queue.insert((time,self.seq),event);}
    /// Removes the queued events `drop` names, keeping the pending wakes in step.
    pub(crate) fn unschedule(&mut self,drop:impl Fn(&EventKind)->bool) {let before=self.queue.len();self.queue.retain(|_,event|!drop(event));self.pending_wakes.untrack(before-self.queue.len());}
    /// Whether a wake of `player`'s current generation `generation` is queued from now on.
    pub(crate) fn wake_pending(&self,player:PlayerId,generation:u32)->bool {
        if self.pending_wakes.tracked==self.queue.len()&&self.queue.first_key_value().is_none_or(|((at,_),_)|*at>=self.time) {return self.pending_wakes.holds(player,generation);}
        self.queue.iter().any(|((at,_),event)|*at>=self.time&&matches!(event,EventKind::Wake {player:who,generation:held} if *who==player&&*held==generation))
    }
    pub fn finish_stalled(&mut self) {if self.ended.is_none()&&self.pending.is_none(){self.finish(EndReason::Stalled);self.standing.commitments.seal_all_terminal();}
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
    }
    pub(crate) fn finish(&mut self,reason:EndReason) {
        if self.ended.is_some(){return;}
        let invitations:Vec<_>=self.standing.commitments.iter().filter(|invitation|crate::relationships::romantic(&invitation.proposal)&&matches!(invitation.phase,CPhase::Proposed|CPhase::Open)).map(|invitation|(invitation.created_by,invitation.id)).collect();
        for (player,id) in invitations {self.interrupt_romantic(player,id);}
        let outstanding:Vec<_>=self.standing.commitments.iter().filter_map(|commitment| {
            let phase=commitment.phase.clone();
            let pending:Vec<_>=commitment.obligations.iter().enumerate().filter_map(|(index,obligation)|(obligation.status==OStatus::Pending).then_some(index)).collect();
            (!pending.is_empty()||matches!(phase,CPhase::Proposed|CPhase::Open)).then_some((commitment.id,phase,pending))
        }).collect();
        for (id,phase,pending) in outstanding {
            for index in pending {self.terminal_obligation(id,index,OStatus::Void);}
            let commitment=self.standing.commitments.get_mut(id.index()).expect("an outstanding commitment remains mutable");
            if phase==CPhase::Proposed {commitment.phase=CPhase::Expired;}else if phase==CPhase::Open {commitment.phase=CPhase::Closed;}
        }
        for group in &mut self.groups {group.guild.backing_promises.clear();}
        for player in &mut self.players {if let Some(member)=player.group.as_mut(){member.backing=None;}}
        let value=match &reason{EndReason::FloorCleared {..}=>1,EndReason::AllDead=>2,EndReason::Stalled=>3};self.ended=Some(reason);if !self.content.chronicle_kinds.is_empty(){self.record(Receipt::RunEnded {outcome:value},self.content.population.start);}
    }
    /// The session may move through an interval only after every due causal event is settled.
    pub fn advance_idle_clock(&mut self,until:SimTime)->Result<(),String> {
        if until<self.time {return Err("idle clock cannot rewind".into());}
        if self.pending.is_some()||!self.decision_queue.is_empty()||!self.barrier.inbox.is_empty()||self.ended.is_none()&&self.queue.first_key_value().is_some_and(|((at,_),_)|*at<=until) {return Err("idle clock would skip due work".into());}
        self.move_clock(until);Ok(())
    }
    pub fn run_until(&mut self,until:SimTime) {self.advance_to(until,None);}
    /// Runs as `run_until` does, but returns once the minute in which a floor's boss first fell has settled, before the
    /// clock moves on, and says whether it stopped there. Calling it again carries on as `run_until` would have.
    pub fn run_until_floor_falls(&mut self,until:SimTime)->bool {let fallen=self.floor_bosses_fallen();self.advance_to(until,Some(fallen))}
    pub(crate) fn floor_bosses_fallen(&self)->usize {self.content.floors.iter().filter_map(|floor|floor.boss).filter(|boss|self.bosses[boss.index()].fallen.is_some()).count()}
    pub fn advance_until_external(&mut self)->Option<PlayerId> {if !self.players.iter().any(|p|p.is_alive()&&matches!(p.controller,Controller::External(_))){return None;}self.advance_to(SimTime(u32::MAX),None);self.pending.as_ref().map(|p|p.player)}
    fn advance_to(&mut self,until:SimTime,stop_after_fallen:Option<usize>)->bool {
        let runnable=self.ended.is_none()&&self.pending.is_none();
        let advances=until.0!=u32::MAX||self.players.iter().any(|player|player.is_alive()&&matches!(player.controller,Controller::External(_)));
        let due=!self.decision_queue.is_empty()||self.queue.first_key_value().is_some_and(|((time,_),_)|*time<=until);
        if !self.barrier_enabled()&&runnable&&(self.violence.pending.is_some()||advances&&due) {self.scheduler_minute=self.time;self.scheduler_decided=0;self.scheduler_watched.clear();}
        self.begin_presence();
        let (_,stopped)=self.advance_bounded_within(until,u32::MAX,stop_after_fallen);
        self.end_presence();
        stopped
    }
    /// Each event or native decision consumes one work unit. Exhaustion never moves the clock.
    pub fn advance_bounded(&mut self,until:SimTime,budget:u32)->u32 {
        self.begin_presence();
        let (work,_)=self.advance_bounded_within(until,budget,None);
        self.end_presence();
        work
    }
    fn advance_bounded_within(&mut self,until:SimTime,budget:u32,stop_after_fallen:Option<usize>)->(u32,bool) {
        if self.barrier_enabled() { return self.advance_barrier(until,budget,stop_after_fallen); }
        let mut work=0u32;let mut stopped=false;
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        // Decisions made since the clock last moved. People who wake each other as fast as
        // they decide would never let it move again, so past any number a crowd could
        // honestly reach in one minute the run stops and says so. The last stretch of such a
        // minute is kept, who decided and what they did, so the stop names who is waking whom.
        let mut minute=self.scheduler_minute;let mut decided=self.scheduler_decided as usize;
        let limit=DECISIONS_A_MINUTE_EACH*self.players.len().max(1);
        let watched_from=limit-WATCHED_DECISIONS_EACH*self.players.len().max(1);
        let mut watched=std::mem::take(&mut self.scheduler_watched);
        loop {
            if work>=budget {break;}
            if self.pending.is_none()&&self.violence.pending.is_some() {crate::allocation::unit(self.time.0,crate::allocation::Unit::Outside(crate::allocation::Outside::Violence),||self.service_player_battle());}
            if self.ended.is_some()||self.pending.is_some(){break;}
            if until.0==u32::MAX&&!self.players.iter().any(|p|p.is_alive()&&matches!(p.controller,Controller::External(_))){break;}
            if let Some(before)=stop_after_fallen && self.decision_queue.is_empty() && self.queue.first_key_value().is_none_or(|((time,_),_)|*time>self.time) && self.floor_bosses_fallen()>before {stopped=true;break;}
            if let Some(player)=self.decision_queue.first().copied() {work+=1;self.decision_queue.remove(0);
                if minute!=self.time {(minute,decided)=(self.time,0);watched.clear();}
                decided+=1;
                assert!(decided<=limit,"minute {} does not end: {} decisions in it, the last one {}'s; {}",self.time.0,decided,self.player_name(player),self.who_kept_deciding(&watched));
                crate::allocation::company_members(||self.company_members(player));
                let unit=crate::allocation::Unit::Company(self.acting_company(player).0);
                #[cfg(feature="allocation-audit")] let census=crate::barrier::before(self,player,Some(&|copy:&mut World|{copy.decide_player(player);}));
                let turn=crate::allocation::unit(self.time.0,unit,||self.decide_player(player));
                #[cfg(feature="allocation-audit")] crate::barrier::after(census,self);
                if decided>watched_from {watched.push((player,turn));}
                continue;}
            let Some((&(time,_),_))=self.queue.first_key_value() else {if self.time<until&&until.0!=u32::MAX {self.move_clock(until);}break;};
            if time>until {self.move_clock(until);break;}
            #[cfg(feature = "memory-audit")] crate::memory::capture(self);
            work+=1;let ((time,event_seq),event)=self.queue.pop_first().expect("queue present");self.pending_wakes.dequeued(&event);self.move_clock(time);
            // The whole dispatch is one measured phase; an arm that used to `continue` the scheduler loop now reports it.
            if let EventKind::Wake {player,..}=&event {crate::allocation::company_members(||self.company_members(*player));}
            let unit={use crate::allocation::{Outside,Unit};match &event {
                EventKind::Wake {player,..}=>Unit::Company(self.acting_company(*player).0),
                EventKind::CommitmentWindowOpen {..}|EventKind::CommitmentDeadline {..}=>Unit::Outside(Outside::Commitment),
                EventKind::TavernSession {..}=>Unit::Outside(Outside::Tavern),
                EventKind::BossReset {..}=>Unit::Outside(Outside::Boss),
                EventKind::GuildMeal {..}|EventKind::GuildMeetingDeadline {..}=>Unit::Outside(Outside::Guild),
                EventKind::CookOffJudged {..}=>Unit::Outside(Outside::CookOff),
                EventKind::DayStart=>Unit::Outside(Outside::DayStart),
                _=>Unit::Outside(Outside::Condition),
            }};
            #[cfg(feature="allocation-audit")] let census=match &event {EventKind::Wake {player,generation}=>crate::barrier::before(self,*player,Some(&|copy:&mut World|{copy.wake_player(*player,*generation,time,event_seq);} )),_=>None};
            let skip_rest=crate::allocation::unit(time.0,unit,||crate::allocation::phase(crate::allocation::Phase::Event, || self.dispatch_event(time,event_seq,event)));
            #[cfg(feature="allocation-audit")] crate::barrier::after(census,self);
            if skip_rest {continue;}
            // Sequence identifies the precise event that requested the external decision.
            if let Some(player)=self.decision_queue.first().copied() && matches!(self.players[player.index()].controller,Controller::External(_)) {self.daily_review(player);self.pending=Some(PendingDecision {player,seq:event_seq,attempt:0});self.decision_queue.remove(0);}
            if !self.players.is_empty()&&self.players.iter().all(|p|!p.is_alive()){self.finish(EndReason::AllDead);}
        }
        self.scheduler_minute=minute;self.scheduler_decided=u32::try_from(decided).expect("decision guard fits");self.scheduler_watched=watched;
        if self.ended.is_some(){self.standing.commitments.seal_all_terminal();}else{self.standing.commitments.seal_terminal();}
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        (work,stopped)
    }
    /// Runs one due queued event, which the serial scheduler and a barrier minute share. Says
    /// whether the caller should skip the rest of this scheduler round.
    pub(crate) fn dispatch_event(&mut self,time:SimTime,event_seq:u64,event:EventKind)->bool {
        match event {
            EventKind::Wake {player,generation}=>return self.wake_player(player,generation,time,event_seq),
            EventKind::CommitmentWindowOpen {id}=>self.open_commitment(id),
            EventKind::CommitmentDeadline {id}=>self.deadline(id),
            EventKind::TavernSession {location,slot}=>self.gossip(location,slot),
            EventKind::BossReset {boss} if self.bosses[boss.index()].fallen.is_none()&&self.bosses[boss.index()].hp>0=>{let state=&mut self.bosses[boss.index()];state.hp=self.content.bosses[boss.index()].phases.iter().map(|p|p.hp).sum();state.phase=0;state.life=a2_battle::LifeState::Active;state.blood=None;state.stabilized_ticks=0;state.engaged_by=None;state.injuries.clear();state.contribution.clear();state.origins.clear();state.injured_at=self.time;state.gear.clear();state.equipment_kept=false;state.guards.clear();state.killer=None;state.extracted.clear();},
            EventKind::GuildMeal {day}=>{if self.time.day()==day {self.daily_guild_halls();}},
            EventKind::CookOffJudged {day}=>self.judge_cook_offs(day),
            EventKind::GuildMeetingDeadline {group,until}=>{if self.groups[group.index()].guild.meeting.as_ref().is_some_and(|meeting|meeting.until==until){self.guild_meeting_review(group);}},
            EventKind::DayStart=>{crate::allocation::phase(crate::allocation::Phase::DayStart, || self.day_start());},
            EventKind::ConditionEnd {player,condition,until}=>self.end_condition(player,condition,until),
            _=>{}
        }
        false
    }
    pub(crate) fn wake_player(&mut self,player:PlayerId,generation:u32,time:SimTime,event_seq:u64)->bool {
        if self.players[player.index()].wake_gen!=generation {return false;}
        let completed=self.players[player.index()].activity.is_some();
        if self.live_encounters&&self.defer_live_episode_completion(player) {return true;}
        if !self.live_encounters&&completed&&self.fights_may_wait(player) {
            let mut trial=self.clone();trial.complete_episode(player);
            if let Some(waiting)=trial.pending_battle.take() {
                if trial.violence.pending.is_some() {trial.pending_battle=Some(waiting);*self=trial;self.service_player_battle();return true;}
                self.pending_wakes.queued(&EventKind::Wake {player,generation});self.queue.insert((time,event_seq),EventKind::Wake {player,generation});
                if matches!(self.players[waiting.player.index()].controller,Controller::External(_)) {self.pending=Some(PendingDecision {player:waiting.player,seq:event_seq,attempt:0});self.pending_battle=Some(waiting);}
                else {self.fight_by_habit(waiting);}
                return true;
            }
        }
        let episode=self.players[player.index()].activity.as_ref().map(|activity|activity.id);
        self.complete_episode(player);
        assert!(self.pending_battle.is_none()||self.violence.pending.is_some(),"an episode that was tried through to its end asks nothing when it is run");
        if let Some(episode)=episode {self.battle_inputs.retain(|input|input.episode!=episode);}
        self.settle_commitments(player);if !completed&&self.players[player.index()].is_alive(){self.decision_queue.insert(0,player);}
        false
    }
    /// Resolve a pending legacy battle choice from the same doctrine used by native combat.
    pub fn resolve_pending_by_habit(&mut self) {
        if let Some(waiting)=self.pending_battle.take() {self.fight_by_habit(waiting);self.pending=None;if self.violence.pending.is_some(){self.resume_player_violence();}}
        else if let Some(pending)=self.pending.take() {self.wait_after_rejection(pending.player);}
    }
    /// Asks a living person for their turn and applies it, trying again on a rejected action.
    /// Gives back the last turn applied, or nothing when the person is dead or decides for
    /// themself outside the world.
    /// The people of the company `player` acts in: everyone joined to them through a formed raid or
    /// party, however many ties away, so a party member whose leader is in a raid acts in the raid's company.
    pub(crate) fn company_members(&self,player:PlayerId)->Vec<u32> {self.company_of(player).0}
    /// The leader whose key orders `player`'s company: its lowest-numbered raid leader, else its
    /// lowest-numbered party leader, else the one person.
    pub(crate) fn acting_company(&self,player:PlayerId)->PlayerId {self.company_of(player).1}
    fn company_of(&self,player:PlayerId)->(Vec<u32>,PlayerId) {
        let (mut members,mut raid_leader,mut party_leader)=(vec![player.0],None::<PlayerId>,None::<PlayerId>);
        let mut next=0;
        while let Some(&raw)=members.get(next) {
            next+=1;
            let person=&self.players[usize::try_from(raw).expect("person index fits")];
            let raid=person.raid.map(|raid|&self.raids[raid.index()]).filter(|raid|raid.active);
            let party=person.party.map(|party|&self.parties[party.index()]).filter(|party|party.active);
            if let Some(raid)=raid {raid_leader=Some(raid_leader.map_or(raid.leader,|held|held.min(raid.leader)));}
            if let Some(party)=party {party_leader=Some(party_leader.map_or(party.leader,|held|held.min(party.leader)));}
            let joined=raid.into_iter().flat_map(|raid|std::iter::once(raid.leader).chain(raid.members.iter().copied()))
                .chain(party.into_iter().flat_map(|party|std::iter::once(party.leader).chain(party.members.iter().copied())));
            for member in joined {if !members.contains(&member.0) {members.push(member.0);}}
        }
        members.sort_unstable();
        (members,raid_leader.or(party_leader).unwrap_or(player))
    }
    pub(crate) fn decide_player(&mut self,player:PlayerId)->Option<Turn> {
        if self.company_action_is_pending(player) {return None;}
        if self.continuations.get(player.index()).is_some_and(Option::is_some) {
            let continuation=self.continuations.get_mut(player.index()).expect("continuation entry exists").take().expect("continuation was present");
            if self.continuation_interrupted(player) {self.note_interrupted_continuation(&continuation);return None;}
            return Some(self.resume_company_turn(player,*continuation));
        }
        if !self.players[player.index()].is_alive(){return None;}
        self.daily_review(player);
        if matches!(self.players[player.index()].controller,Controller::External(_)) {self.pending=Some(PendingDecision {player,seq:self.seq,attempt:0});return None;}
        if let Some(turn)=self.settle(player) {return Some(turn);}
        let tracing=self.trace_player==Some(player)||self.traced.binary_search(&player).is_ok();
        let mut applied=None;
        for _ in 0..3 {
            // What a decision records from here on is its own doing: the review's changes, its acts and its episode.
            let recorded=u32::try_from(self.chronicle.len()).expect("chronicle fits");
            let mut diagnostics=self.decision_scratch.take();
            let (turn,uses,trace,bindable)=crate::allocation::phase(crate::allocation::Phase::Decision, || {
            let held=std::mem::take(&mut self.players[player.index()].mind);
            let previous_intention=held.intention.recorded();
            let held=held.into_status();
            let mut projection=self.observe_projection(player,Default::default());
            let mut view=self.borrow_frozen_projection(player,&projection,held);
            let old_career=view.mind.career;
            let old_intention=view.mind.intention.as_ref().map(|intention|(intention.goal,intention.method,intention.started));
            let (mind,cause,goal_transitions)=crate::agent::review_counted_in_view(&mut view,&self.content,Some(&diagnostics));
            // Review restores the prior subjective mind and perception, so career
            // evidence can be read here without copying the view at every wake.
            let career_reasons=if old_career!=mind.career {mind.career.as_ref().map(|career|crate::agent::career_reasons_for_change_view(&view,&self.content,*career,&view.mind,crate::agent::recent_career_shock(&view)))}else{None};
            let transitions:Vec<_>=goal_transitions.into_iter().map(|transition|{
                let (kind,goal)=match transition {crate::agent::GoalTransition::Adopted(goal)=>(ChronicleName::GoalAdopted,goal),crate::agent::GoalTransition::Achieved(goal)=>(ChronicleName::GoalAchieved,goal),crate::agent::GoalTransition::Abandoned(goal)=>(ChronicleName::GoalAbandoned,goal)};
                if kind==ChronicleName::GoalAdopted&&self.content.runtime.goal_name(goal.kind)==Some(a2_content::runtime::GoalName::ClearBoss) {diagnostics.note(crate::instrumentation::Stage::BossDesired,crate::agent::standing_boss(&view,&self.content).map(|boss|boss.id),Ok(()));}
                let reasons=crate::agent::goal_reasons_view(&view,&self.content,&goal);
                (kind,goal,reasons)
            }).collect();
            // Review restores the original mind. Keep it for passive review metrics;
            // the local perception survives recording without borrowing world state.
            let previous_mind=std::mem::take(&mut view.mind);
            drop(view);
            projection.mind=previous_mind;
            crate::cognition_metrics::record_review(&mut self.players[player.index()].cognition,&projection,&mind,self.time,cause==crate::agent::ReviewCause::Voluntary);
            self.players[player.index()].mind=crate::mind::Mind::reviewed(mind,previous_intention);
            let mut career_event=None;
            if let Some(reasons)=career_reasons {
                let career=self.players[player.index()].mind.career.as_ref().expect("review adopts a career");
                // The change the person left behind: the event that put them in the career they are leaving, when there was one.
                let mut reasons=reasons;
                if let Some(left)=self.career_events[player.index()] {reasons.push(Reason {reference:ReasonRef::Event(left),weight:1000});}
                career_event=Some(self.record_with_evidence(Receipt::CareerChange {who:player,career:*career},self.players[player.index()].body.location,reasons,None));
                self.career_events[player.index()]=career_event;
            }
            for (kind,goal,reasons) in transitions {
                let mut frozen=self.freeze_memory_causes(player,&reasons);
                // A goal the career itself sets is given by the change that put the person in it, however long ago.
                let given=if matches!(goal.origin,a2_protocol::GoalOrigin::Career(_)) {career_event.or(self.career_events[player.index()])} else {career_event};
                if kind==ChronicleName::GoalAdopted && let Some(event)=given {frozen.push(Reason {reference:ReasonRef::Event(event),weight:1000});}
                if kind!=ChronicleName::GoalAdopted && let Some(adoption)=self.goal_event(player,goal.kind) {
                    frozen.push(Reason {reference:ReasonRef::Event(adoption),weight:1000});
                }
                let receipt=match kind {
                    ChronicleName::GoalAdopted=>Receipt::GoalAdopted {seeker:player,goal:goal.kind},
                    ChronicleName::GoalAchieved=>Receipt::GoalAchieved {seeker:player,goal:goal.kind},
                    ChronicleName::GoalAbandoned=>Receipt::GoalAbandoned {seeker:player,goal:goal.kind},
                    _=>unreachable!("goal transitions use their lifecycle chronicle kinds"),
                };
                let event=self.record_with_causes(receipt,self.players[player.index()].body.location,Some(reasons),frozen,None);
                match kind {
                    ChronicleName::GoalAdopted=>self.set_goal_event(player,goal.kind,event),
                    ChronicleName::GoalAchieved|ChronicleName::GoalAbandoned=>self.clear_goal_event(player,goal.kind),
                    _=>unreachable!("goal transitions use their lifecycle chronicle kinds"),
                }
            }
            let intention=self.players[player.index()].mind.intention.as_ref().map(|intention|(intention.goal,intention.method,intention.started));
            if old_intention!=intention {
                let method=intention.map(|(_,method,_)|method);
                let mut causes=intention.and_then(|(slot,_,_)|self.players[player.index()].mind.goals.get(usize::from(slot)))
                    .and_then(|goal|self.goal_event(player,goal.kind)).map(|event|vec![Reason {reference:ReasonRef::Event(event),weight:1000}]).unwrap_or_default();
                // A plan rests on what its holder takes to be so: its adoption names where each assumed belief was
                // learned. With the goal's adoption that is five causes at most. They are the adoption's alone;
                // in the plan's own reasons every step would repeat them.
                let planner=&self.players[player.index()];
                if let Some(plan)=planner.mind.intention.as_ref() {
                    causes.extend(plan.assumptions.iter().filter_map(|assumption|planner.beliefs.binary_search_by_key(&FactKey::from(&assumption.fact),|belief|belief.key).ok().and_then(|at|planner.beliefs[at].learned_event)).map(crate::receipt::event_reason));
                }
                let reasons=self.players[player.index()].mind.intention.as_ref().map(|plan|plan.reasons.iter().cloned().collect()).unwrap_or_default();
                let event=self.record_with_causes(Receipt::IntentionChange {planner:player,active:i32::from(intention.is_some()),method},self.players[player.index()].body.location,Some(reasons),causes,None);
                if intention.is_some() {self.players[player.index()].mind.intention.record_adoption(event);}
            }
            let held=std::mem::take(&mut self.players[player.index()].mind);
            let previous_intention=held.intention.recorded();
            let mut view=self.borrow_frozen_projection(player,&projection,held.into_status());
            let opportunities=self.counted_offer_opportunities_view(&view,&diagnostics);view.set_opportunities(opportunities);
            let trace=tracing.then(||crate::agent::trace_view(&view,&self.content));
            let (turn,uses)=crate::agent::decide_counted_view(&view,&self.content,&diagnostics);
            let bindable=if self.tuning_trace.is_some() {crate::tuning_trace::observer(||!matches!(turn.action,Action::Wait {..})||crate::agent::has_bindable_method_view(&view,&self.content))}else{false};
            self.players[player.index()].mind=crate::mind::Mind::reviewed(view.mind,previous_intention);
            (turn,uses,trace,bindable)
            });
            self.tallies.merge(&mut diagnostics);
            self.decision_scratch.put(diagnostics);
            // A traced decision keeps the beliefs it rested on as they were held, beside what was so in that minute.
            let beliefs:Vec<BeliefUsed>=if tracing {uses.iter().map(|used|{
                let key=FactKey::from(&used.fact);
                BeliefUsed {key,value:used.value,truth:self.truth(&key),held:self.players[player.index()].beliefs.iter().find(|belief|belief.key==key).map(|belief|(belief.source.clone(),belief.hops,belief.learned))}
            }).collect()} else {Vec::new()};
            self.tuning_decision_made(player,bindable);
            let first_episode=self.next_episode;let report=self.apply(player,turn.clone());
            self.count_turn_report(player,&report);
            if report.action_failure.is_none(){self.capture_or_defer_decision_evidence(player,first_episode,&turn.action,uses);}
            if let Some(trace)=trace {
                let method=self.players[player.index()].mind.intention.as_ref().map(|intention|intention.method);
                self.traces.push(DecisionRecord {time:self.time,player,trace,turn:turn.clone(),report:report.clone(),recorded,method,beliefs});
            }
            applied=Some(turn);
            if report.action_failure.is_none(){return applied;}
        }
        self.wait_after_rejection(player);
        applied
    }
    /// Who decided most in the watched end of a minute that would not end, most first and then
    /// by id, each with how often they decided and the last turn they took.
    fn capture_or_defer_decision_evidence(&mut self,player:PlayerId,first_episode:u32,action:&Action,uses:Vec<crate::agent::DecisionBeliefUse>) {
        if let Some(held)=self.company_work.as_mut().and_then(|company|company.deferred_evidence_mut(player)) {*held=uses;}
        else {self.capture_decision_evidence(player,first_episode,action,uses);}
    }
    fn resume_company_turn(&mut self,player:PlayerId,continuation:crate::company_effects::Continuation)->Turn {
        let crate::company_effects::Continuation {turn,uses,scope,gate:_}=continuation;
        let mut failures=std::mem::take(&mut self.players[player.index()].failures);
        let first_episode=self.next_episode;let report=self.apply_scoped(player,turn.clone(),scope);
        let metrics=&mut self.players[player.index()].cognition;
        metrics.rejected_actions=metrics.rejected_actions.checked_add(u32::from(report.action_failure.is_some())).expect("action rejection count fits");
        metrics.rejected_acts=metrics.rejected_acts.checked_add(u32::try_from(report.act_failures.len()).expect("act failure count fits")).expect("act rejection count fits");
        failures.append(&mut self.players[player.index()].failures);self.players[player.index()].failures=failures;
        if report.action_failure.is_none() {self.capture_or_defer_decision_evidence(player,first_episode,&turn.action,uses);}
        else if self.players[player.index()].activity.is_none() {self.wait_after_rejection(player);}
        turn
    }
    fn who_kept_deciding(&self,watched:&[(PlayerId,Option<Turn>)])->String {
        let mut counts:BTreeMap<PlayerId,(usize,Option<&Turn>)>=BTreeMap::new();
        for (player,turn) in watched {let entry=counts.entry(*player).or_insert((0,None));entry.0+=1;entry.1=turn.as_ref();}
        let mut ranked:Vec<_>=counts.into_iter().collect();
        ranked.sort_by_key(|(player,(count,_))|(std::cmp::Reverse(*count),*player));
        let named:Vec<String>=ranked.iter().take(LIVELOCK_NAMED).map(|(player,(count,turn))|match turn {
            Some(turn)=>format!("{} ({}) {} times, last acts {:?} then {:?}",self.player_name(*player),player.0,count,turn.acts,turn.action),
            None=>format!("{} ({}) {} times, no turn of their own",self.player_name(*player),player.0,count),
        }).collect();
        format!("of its last {} decisions: {}",watched.len(),named.join("; "))
    }
    fn count_turn_report(&mut self,player:PlayerId,report:&TurnReport) {
        let metrics=&mut self.players[player.index()].cognition;
        metrics.turn_attempts=metrics.turn_attempts.checked_add(1).expect("turn attempt count overflow");
        metrics.rejected_actions=metrics.rejected_actions.checked_add(u32::from(report.action_failure.is_some())).expect("action rejection count overflow");
        metrics.rejected_acts=metrics.rejected_acts.checked_add(u32::try_from(report.act_failures.len()).expect("act failure count fits")).expect("act rejection count overflow");
    }
    pub(crate) fn wait_after_rejection(&mut self,player:PlayerId) {
        let minutes=self.content.world_physics.rejected_turn_wait_minutes;
        let metrics=&mut self.players[player.index()].cognition;metrics.retry_fallbacks=metrics.retry_fallbacks.checked_add(1).expect("retry fallback count overflow");
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        let failures=std::mem::take(&mut self.players[player.index()].failures);
        let report=self.apply(player,Turn {acts:Vec::new(),action:Action::Wait {minutes}});
        if report.action_failure.is_some()&&self.ended.is_none()&&self.players[player.index()].is_alive()&&self.players[player.index()].activity.is_none() {
            let generation=self.players[player.index()].wake_gen;
            let at=SimTime(self.time.0.checked_add(u32::from(minutes)).expect("retry time fits"));
            self.schedule(at,EventKind::Wake {player,generation});
        }
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        self.players[player.index()].failures=failures;
    }
    pub fn submit_external(&mut self,player:PlayerId,turn:Turn)->TurnReport {
        let Some(pending)=self.pending.clone() else {return TurnReport {act_failures:Vec::new(),action_failure:Some(Failure::InvalidParams)};};
        if pending.player!=player {return TurnReport {act_failures:Vec::new(),action_failure:Some(Failure::InvalidParams)};}
        self.daily_review(player);
        if self.tuning_trace.is_some() {let bindable=crate::tuning_trace::observer(||crate::agent::trace_view(&self.observe_view_minding(player,self.players[player.index()].mind.status()),&self.content).methods.iter().any(|row|row.allowed));self.tuning_decision_made(player,bindable);}
        self.input_log.push(InputRecord {time:self.time,seq:pending.seq,player,attempt:pending.attempt,turn:turn.clone()});
        // What the turn rests on is read from the view its chooser was shown, before the turn changes anything:
        // the reading a person's own decision is given. Only going somewhere or working a place rests on a belief.
        let uses=if matches!(turn.action,Action::Travel {..}|Action::Hunt {..}|Action::Explore) {crate::agent::belief_uses_view(&self.observe_view_minding(player,self.players[player.index()].mind.status()),&self.content,&turn)} else {Vec::new()};
        let (first_episode,action)=(self.next_episode,turn.action.clone());
        let report=self.apply(player,turn);
        if report.action_failure.is_none() {self.capture_decision_evidence(player,first_episode,&action,uses);}
        self.count_turn_report(player,&report);
        if report.action_failure.is_none(){self.pending=None;}
        else if pending.attempt>=2 {
            self.pending=None;
            // Refused three times: time moves on without them. In a fight that means habit
            // takes the choice, as it does for anyone who leaves fighting to habit.
            match self.pending_battle.take() {
                Some(waiting)=>{let metrics=&mut self.players[player.index()].cognition;metrics.retry_fallbacks=metrics.retry_fallbacks.checked_add(1).expect("retry fallback count overflow");self.fight_by_habit(waiting);if self.violence.pending.is_some() {self.resume_player_violence();}},
                None=>self.wait_after_rejection(player),
            }
        }else {self.pending.as_mut().expect("pending").attempt+=1;}
        if self.pending.is_none()&&self.violence.pending.is_some() {self.service_player_battle();}
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        report
    }
    pub fn replay_from_snapshot(content:&Content,battle:&BattlePack,snapshot:&[u8],inputs:&[InputRecord],until:SimTime)->Result<Self,String> {let mut world=Self::restore(content,battle,snapshot)?;world.replay_inputs(inputs,until)?;Ok(world)}
    pub fn replay_inputs(&mut self,inputs:&[InputRecord],until:SimTime)->Result<(),String> {for (index,input) in inputs.iter().enumerate(){self.advance_to(until,None);let pending=self.pending.as_ref().ok_or_else(||format!("replay divergence at input {index}: no decision"))?;if pending.player!=input.player||pending.seq!=input.seq||pending.attempt!=input.attempt||self.time!=input.time{return Err(format!("replay divergence at input {index}"));}let _=self.submit_external(input.player,input.turn.clone());}self.advance_to(until,None);if self.pending.is_some(){return Err("replay input log ended before decision".into());}Ok(())}
    pub fn replay(content:&Content,battle:&BattlePack,seed:u64,inputs:&[InputRecord],until:SimTime)->Result<Self,String> {
        let mut world=Self::new(content,battle,seed);let mut external:Vec<PlayerId>=inputs.iter().map(|i|i.player).collect();external.sort();external.dedup();for (slot,p) in external.into_iter().enumerate(){world.setup_external(p,u16::try_from(slot).map_err(|e|e.to_string())?)?;}
        for (index,input) in inputs.iter().enumerate() {world.advance_to(until,None);let pending=world.pending.as_ref().ok_or_else(||format!("replay divergence at input {index}: no decision"))?;if pending.player!=input.player||pending.seq!=input.seq||pending.attempt!=input.attempt||world.time!=input.time {return Err(format!("replay divergence at input {index}"));}let _=world.submit_external(input.player,input.turn.clone());}
        world.advance_to(until,None);if world.pending.is_some(){return Err("replay input log ended before decision".into());}Ok(world)
    }
    // Expired cooldowns allow the same offers as absent entries. Keep only
    // active restrictions; the separate story history retains successful casts.
    fn day_start(&mut self) {
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        self.seal_chronicle_when_due();
        if self.battle.bridge.is_some() {self.mend();}
        self.renown_day();
        self.crime_day();
        // An act ages out of an impression's window by the day, for everyone at once.
        for raw in 0..self.players.len() {self.read_impressions(self.players[raw].id);}
        self.habits_day();
        self.life_day();
        self.day_groups();
        if self.front_stalled() {self.finish(EndReason::Stalled);return;}
        self.storylet_cooldowns.retain(|_,until|*until>self.time);for (state,def) in self.locations.iter_mut().zip(&self.content.locations){let elapsed=self.time.0-state.replenished.0;let groups=a2_base::fixed::mul_div(i64::from(def.respawn_per_hour),i64::from(elapsed),60);state.pool=u16::try_from((i64::from(state.pool)+groups).min(i64::from(def.spawn_pool))).expect("pool fits");state.replenished=self.time;}self.schedule(SimTime(self.time.0.checked_add(1440).expect("time fits")),EventKind::DayStart);}
    pub(crate) fn review_wealth(&mut self,id:PlayerId) {
        let p=&self.players[id.index()];let baseline=p.wealth_history[0];let wallet=p.wallet;
        let lost=self.content.tuning.wealth_loss_threshold>0&&baseline>0&&wallet<=baseline&&i64::from(wallet)*1000<=i64::from(baseline)*i64::from(self.content.tuning.wealth_loss_threshold);
        if lost&&!p.wealth_loss_active {self.own_shock(id,ChronicleName::WealthLoss,i32::try_from(baseline-wallet).expect("wealth loss fits fact"));self.apply_drift(id,DriftName::WealthLoss);}
        self.players[id.index()].wealth_loss_active=lost;
    }
    pub(crate) fn note_knowledge_sale(&mut self,id:PlayerId) {
        let week=calendar_week(self.time);let sales=&mut self.players[id.index()].knowledge_sales;
        if sales.week!=week{*sales=KnowledgeSales {week,count:0};}
        sales.count=sales.count.checked_add(1).expect("knowledge sales count fits");
    }
    pub(crate) fn observe_own_skills(&mut self,id:PlayerId) {
        let Some(kind)=self.content.runtime.fact(FactName::PlayerSkill) else{return;};
        let skills:Vec<_>=self.players[id.index()].proficiency.iter().map(|(&skill,&value)|(skill,value)).collect();
        for (skill,value) in skills {self.learn(id,Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind,a:id.0,b:u32::from(skill.0)},value:i32::from(value.get()),confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});}
    }
    fn daily_review(&mut self,id:PlayerId) {
        let day=self.time.day();if self.players[id.index()].last_review_day==day{return;}
        self.players[id.index()].last_review_day=day;self.mark_day(id);self.review_wealth(id);self.apply_pending_drift(id);self.observe_facts(id);self.observe_own_skills(id);
        let fame_before=self.held_fame(id);
        let p=&mut self.players[id.index()];p.wealth_history.rotate_left(1);p.wealth_history[6]=p.wallet;
        for belief in &mut p.beliefs {let decay=if Some(belief.key.kind)==self.content.runtime.fact(FactName::Deed) {self.content.deeds[belief.key.b as usize].decay_per_day} else {self.content.facts[belief.key.kind.index()].decay_per_day};belief.confidence=Permille::new(i32::from(belief.confidence.get())-i32::from(decay));}
        let assumptions=p.mind.intention.as_ref().map(|i|&i.assumptions);
        p.beliefs.retain(|b|b.confidence.get()>=self.content.facts[b.key.kind.index()].floor||assumptions.is_some_and(|assumptions|assumptions.iter().any(|a|FactKey::from(&a.fact)==b.key))||self.content.facts[b.key.kind.index()].args.first()==Some(&a2_content::FactType::Player)&&p.relations.iter().any(|r|r.friend&&r.to.0==b.key.a));
        let loyalty=self.content.runtime.trait_kind(TraitName::Loyalty).and_then(|id|p.traits.get(&id)).copied().unwrap_or(Permille::ZERO);
        for relation in &mut p.relations {if relation.last_contact>=day {continue;}relation.familiarity=Permille::new(i32::from(relation.familiarity.get())-i32::from(self.content.tuning.relationship_familiarity_decay));let trust_decay=i32::try_from(a2_base::fixed::mul_div(i64::from(self.content.tuning.relationship_trust_decay),1000-i64::from(loyalty.get()),1000)).expect("decay fits");let trust=i32::from(relation.trust.get());relation.trust=a2_base::Signed::new(trust-trust.signum()*trust.abs().min(trust_decay));let affinity=i32::from(relation.affinity.get());let decay=i32::from(self.content.tuning.relationship_affinity_decay);relation.affinity=a2_base::Signed::new(affinity-affinity.signum()*affinity.abs().min(decay));}
        self.update_held_fame(id,fame_before);

    }
    /// Leaves the mark of how someone stands as one of their days begins.
    fn mark_day(&mut self,id:PlayerId) {
        let player=&self.players[id.index()];
        let mut held=0;
        if player.home.dwelling.is_some() {held|=DayMark::HOUSED;}
        if player.fighting.injuries.iter().any(|injury|injury.lasting(&self.battle)) {held|=DayMark::WOUNDED;}
        if player.fighting.injuries.iter().any(|injury|injury.infected) {held|=DayMark::INFECTED;}
        if self.withdrawn(player) {held|=DayMark::STRAINED;}
        let mark=DayMark {day:u16::try_from(self.time.day()).expect("a run's days fit a day mark"),level:player.body.level,held,wallet:player.wallet};
        let days=&mut self.players[id.index()].days;
        if days.len()==days.capacity() {days.reserve_exact(DAY_MARK_STEP);}
        days.push(mark);
    }
    /// Notes on today's mark that someone was drunk at some hour of the day.
    pub(crate) fn mark_drunk(&mut self,id:PlayerId) {
        let today=self.time.day();
        if let Some(mark)=self.players[id.index()].days.last_mut()&&u32::from(mark.day)==today {mark.held|=DayMark::DRUNK;}
    }
    pub(crate) fn create_item(&mut self,kind:ItemKindId,player:PlayerId,source:crate::ledger::Source)->ItemId {let id=ItemId(u32::try_from(self.items.len()).expect("items fit"));let durability=self.content.items[kind.index()].durability;self.items.push(ItemInstance {id,kind,owner:ItemOwner::Player(player),plus:0,durability,created:self.time,maker:None,owners:vec![player],upgrades:Vec::new(),kills:0,facts:Vec::new(),author:None,mended:None,won:None,grade:0});self.players[player.index()].unique_items.push(id);self.ledger.item_source(kind,source,1);id}
    pub(crate) fn transfer_item(&mut self,item:ItemId,owner:ItemOwner) {
        if owner==ItemOwner::Destroyed {self.ledger.item_loss(self.items[item.index()].kind,crate::ledger::Loss::Destroyed,1);}
        self.move_item(item,owner);
    }
    pub(crate) fn destroy_item(&mut self,item:ItemId,loss:crate::ledger::Loss) {assert!(self.items[item.index()].owner!=ItemOwner::Destroyed,"item already destroyed");self.ledger.item_loss(self.items[item.index()].kind,loss,1);self.move_item(item,ItemOwner::Destroyed);}
    fn move_item(&mut self,item:ItemId,owner:ItemOwner) {
        for group in &mut self.groups {
            if !matches!(owner,ItemOwner::Player(who) if self.players[who.index()].group.is_some_and(|member|member.group==group.id)) {group.loot_due.retain(|&held|held!=item);}
        }
        if self.items[item.index()].maker.is_some()&&matches!(owner,ItemOwner::Player(_))&&self.items[item.index()].owner!=owner {self.tallies.note(crate::instrumentation::Stage::MadeTransferred,None,Ok(()));}
        if let ItemOwner::Player(old)=self.items[item.index()].owner {self.players[old.index()].unique_items.retain(|id|*id!=item);if self.players[old.index()].weapon==Some(item){self.players[old.index()].weapon=None;}
        self.players[old.index()].armor.remove(item);self.players[old.index()].fighting.equipment.retain(|(held,_)|*held!=item);
        // A made limb that leaves its wearer stops being worn, like a weapon or armor does.
        for injury in &mut self.players[old.index()].fighting.injuries {if injury.prosthetic==Some(item) {injury.prosthetic=None;}}}
        if let ItemOwner::Player(p)=owner {self.players[p.index()].unique_items.push(item);self.players[p.index()].unique_items.sort();let owners=&mut self.items[item.index()].owners;if owners.len()>=16{owners.remove(0);}owners.push(p);}let left=match (&self.items[item.index()].owner,&owner) {(ItemOwner::Player(old),ItemOwner::Player(new)) if old!=new=>Some(*old),_=>None};let company=match (&self.items[item.index()].owner,&owner) {(ItemOwner::Group(group),_)|(_,ItemOwner::Group(group))=>Some(*group),_=>None};let went=match owner {ItemOwner::Player(_)=>TRANSFER_TO_SOMEONE,ItemOwner::Location(_)=>TRANSFER_LEFT_LYING,ItemOwner::Destroyed=>TRANSFER_DESTROYED,ItemOwner::Group(_)=>TRANSFER_INTO_A_GROUP,ItemOwner::Dwelling(_)=>TRANSFER_INTO_A_HOME};self.items[item.index()].owner=owner.clone();let actors:Vec<PlayerId>=self.items[item.index()].owners.last().copied().into_iter().chain(left).collect();let location=match owner{ItemOwner::Player(p)=>self.players[p.index()].body.location,ItemOwner::Location(l)=>l,ItemOwner::Destroyed=>self.content.population.start,ItemOwner::Group(group)=>self.groups[group.index()].address,ItemOwner::Dwelling(dwelling)=>self.content.dwellings[dwelling.index()].location};self.record({let mut receipt_actors:std::vec::IntoIter<PlayerId>=(actors).into_iter();let receipt=Receipt::ItemTransferred {keeper:receipt_actors.next().expect("receipt requires keeper"),previous_owner:receipt_actors.next(),piece:item,destination:went,company};assert!(receipt_actors.next().is_none(),"receipt has too many actors");receipt},location);}
    fn goal_event(&self,player:PlayerId,goal:GoalKindId)->Option<EventId> {
        self.goal_events.get(player.index())?.iter().flatten().find_map(|(kind,event)|(*kind==goal).then_some(*event))
    }
    fn set_goal_event(&mut self,player:PlayerId,goal:GoalKindId,event:EventId) {
        let slots=self.goal_events.get_mut(player.index()).expect("one cause record per player");
        if let Some(slot)=slots.iter_mut().find(|slot|slot.is_some_and(|(kind,_)|kind==goal)) {*slot=Some((goal,event));return;}
        let slot=slots.iter_mut().find(|slot|slot.is_none()).expect("at most three active goals");
        *slot=Some((goal,event));
    }
    fn clear_goal_event(&mut self,player:PlayerId,goal:GoalKindId) {
        if let Some(slot)=self.goal_events[player.index()].iter_mut().find(|slot|slot.is_some_and(|(kind,_)|kind==goal)) {*slot=None;}
    }
    fn freeze_memory_causes(&self,player:PlayerId,reasons:&[Reason])->Vec<Reason> {
        reasons.iter().filter_map(|reason|match &reason.reference {
            ReasonRef::Event(_)|ReasonRef::Commitment(_)=>Some(reason.clone()),
            ReasonRef::Memory {about,slot}=>self.players[player.index()].relations.iter().find(|relation|relation.to==*about)
                .and_then(|relation|relation.memories.get(usize::from(*slot))).map(|memory|Reason {reference:ReasonRef::Event(memory.event),weight:reason.weight}),
            _=>None,
        }).collect()
    }
    pub fn validate_invariants(&self)->Result<(),String> {self.validate_invariants_after(&mut ChronicleChecked::default())}
    /// `validate_invariants` for a caller that validated this world before, with `checked`,
    /// and has only appended to its chronicle since, as a checkpoint writer following one world
    /// does: the events checked then are not read again. A failure, or a chronicle shorter than
    /// was checked, leaves `checked` empty, so the next validation reads the whole chronicle.
    pub fn validate_invariants_after(&self,checked:&mut ChronicleChecked)->Result<(),String> {
        let from=std::mem::take(checked);
        let reached=self.validate_invariants_from(from,&ValidationChronicle::resident(&self.chronicle))?;
        *checked=reached;
        Ok(())
    }
    /// The ledger holds exactly the money the world created and has not retired, and its classified
    /// totals agree with the world's. Read-only; `validate_invariants` runs it in its fixed order.
    pub fn money_conservation(&self)->Result<(),String> {
        let holdings=self.ledger_holdings();
        let total=holdings.col;
        let available=self.money_initial.checked_add(self.money_sources).ok_or("money ledger overflow")?;
        let expected=available.checked_sub(self.money_sinks).ok_or("money sinks exceed sources")?;
        if total!=expected {return Err("money conservation violated".into());}
        self.ledger.validate(&holdings)?;
        if self.ledger.items.len()!=self.content.items.len()||self.ledger.money_sources[crate::ledger::MoneySource::Birth as usize]!=self.money_initial||self.ledger.money_sources.iter().skip(1).sum::<u64>()!=self.money_sources||self.ledger.money_sinks.iter().sum::<u64>()!=self.money_sinks {return Err("classified money ledger disagrees with world totals".into());}
        Ok(())
    }
    /// Every item slot has exactly the owner its own record names, and each owner lists it once.
    /// Read-only; `validate_invariants` runs it in its fixed order.
    pub fn item_ownership(&self)->Result<(),String> {
        // For each item slot, how many people list it and how many group store lots hold it,
        // counted once over the people and the stores: a person listing an item twice counts once.
        let mut listed=vec![0usize;self.items.len()];let mut lister=vec![usize::MAX;self.items.len()];
        for (person,p) in self.players.iter().enumerate() {
            for id in &p.unique_items {if id.index()<self.items.len()&&lister[id.index()]!=person {lister[id.index()]=person;listed[id.index()]+=1;}}
        }
        let mut stored=vec![0usize;self.items.len()];
        for lot in self.groups.iter().flat_map(|group|&group.store) {if let a2_protocol::Good::Item {item:id}=lot.good && id.index()<self.items.len() {stored[id.index()]+=1;}}
        for (index,item) in self.items.iter().enumerate() {
            if item.id.index()!=index||item.kind.index()>=self.content.items.len() {return Err("item identity violated".into());}
            let count=listed[index];
            match item.owner {
                ItemOwner::Group(group)=>if count!=0||stored[index]!=1||!self.groups.get(group.index()).is_some_and(|group|group.store.iter().any(|lot|matches!(lot.good,a2_protocol::Good::Item {item:id} if id==item.id))){return Err("group item ownership violated".into());},
                ItemOwner::Player(owner)=>{
                    if count!=1||!self.players.get(owner.index()).is_some_and(|p|p.unique_items.contains(&item.id)) {return Err("item ownership violated".into());}
                },
                ItemOwner::Location(location)=>{
                    if count!=0||location.index()>=self.locations.len(){return Err("dropped item ownership violated".into());}
                },
                ItemOwner::Destroyed=>if count!=0{return Err("destroyed item ownership violated".into());},
                ItemOwner::Dwelling(dwelling)=>if count!=0||!self.dwellings.get(dwelling.index()).is_some_and(|state|state.holds(item.id)){return Err("furnishing ownership violated".into());},
            }
            if item.owners.len()>16||item.upgrades.len()>16||item.facts.len()>16||item.grade>5 {return Err("item history budget violated".into());}
        }
        Ok(())
    }
    fn validate_invariants_from(&self,checked:ChronicleChecked,chronicle:&ValidationChronicle<'_, '_>)->Result<ChronicleChecked,String> {
        if self.players.len()>usize::from(u16::MAX) {return Err("population exceeds the birth domain".into());}
        self.validate_scene_presence()?;
        self.validate_romances()?;
        self.validate_crime_with_len(chronicle.len())?;
        self.validate_violence_with_len(chronicle.len())?;
        for person in &self.players {
            let grounds=&person.mind.unproductive_training;
            if grounds.len()>self.content.locations.len() || grounds.windows(2).any(|pair|pair[0].location>=pair[1].location)
                || grounds.iter().any(|ground|ground.location.index()>=self.content.locations.len() || ground.day>self.time.day()) {
                return Err("invalid subjective training-ground memory".into());
            }
            if person.beliefs.iter().any(|belief|belief.learned_event.is_some_and(|event|event.index()>=chronicle.len())) {return Err("a belief names a learning the chronicle does not hold".into());}
            person.incidents.validate(self.content.incidents.len())?;
            if person.incidents.len()>usize::from(self.content.tuning.incident_limit)||person.incidents.with_events().any(|(_,event)|event.is_some_and(|event|event.index()>=chronicle.len())) {return Err("a person's incidents exceed their bound or name a learning the chronicle does not hold".into());}
            a2_model::impression::validate(&person.impressions,self.content.impressions.len(),usize::from(self.content.tuning.impression_limit))?;
            let presumed_limit=usize::from(self.content.tuning.presumed_limit);
            if person.relations.iter().any(|edge|edge.presumed.len()>presumed_limit||edge.presumed.windows(2).any(|pair|pair[0].key()>=pair[1].key())) {return Err("a relationship's presumed entries exceed their bound or are not in key order".into());}
            // Impressions are kept, not worked out at each decision, so they must be what a fresh reading gives.
            if person.impressions!=self.impressions_read_afresh(person.id) {return Err("a person's impressions are not what their incidents make".into());}
            let state=&person.renown;let limit=self.content.renown.karma_limit;
            if state.karma < -limit||state.karma>state.ceiling||state.ceiling>limit||state.ceiling < -limit||state.next>=8||(!state.deeds.is_empty()&&state.deeds.len()!=self.content.deeds.len())||state.named_floors.windows(2).any(|pair|pair[0]>=pair[1])||state.read_boards.windows(2).any(|pair|pair[0].0>=pair[1].0) {return Err("invalid renown state".into());}
            if state.fortunes.iter().flatten().any(|fortune|fortune.kind.index()>=self.content.fortunes.len()) {return Err("fortune kind is outside the pack".into());}
        }
        self.validate_groups()?;
        self.tallies.validate(self.content.bosses.len())?;
        if self.goal_events.len()!=self.players.len()||self.career_events.len()!=self.players.len() {return Err("causal agent references do not match the roster".into());}
        if self.wedding_events.len()!=self.marriages.len()||self.wedding_events.iter().zip(&self.marriages).any(|(id,bond)|chronicle.get(id.index()).is_none_or(|event|event.id!=*id||self.content.runtime.chronicle_name(event.kind)!=Some(ChronicleName::Wedding)||event.value!=i32::try_from(bond.id.0).expect("marriage ids fit"))) {return Err("a marriage's wedding event does not name it".into());}
        if self.raids.iter().any(|raid|raid.muster.is_some_and(|id|chronicle.get(id.index()).is_none_or(|event|event.id!=id||self.content.runtime.chronicle_name(event.kind)!=Some(ChronicleName::RaidFormed)))) {return Err("a raid's muster event does not name its forming".into());}
        // Only receipts in the preceding prefix can justify a commitment cause.
        // Keep its earliest time/ID pair so repeated causes do not rescan history,
        // including when a malformed chronicle has receipts out of time order.
        let ChronicleChecked {events:from,receipts:mut commitment_receipts,mut ahead}=checked;
        if from>chronicle.len() {return Err("the chronicle is shorter than when it was last validated".into());}
        // The commitment history only grows: receipts found for commitments it did not yet hold
        // count from when it does.
        commitment_receipts.resize(self.standing.commitments.len().max(commitment_receipts.len()),None);
        ahead.retain(|(commitment,current)|{
            let Some(receipt)=commitment_receipts.get_mut(*commitment) else {return true;};
            *receipt=Some(receipt.map_or(*current,|prior|prior.min(*current)));false
        });
        // Each kind's actor bounds, reckoned once rather than for each of its events.
        let actor_bounds:Vec<(usize,usize)>=self.content.chronicle_kinds.iter().map(|kind|crate::receipt::actor_count_bounds(&kind.schema)).collect();
        let first_recent=chronicle.first_recent();
        if from==0&&!chronicle.kept_in_order() {return Err("resident sealed chronicle events are out of order".into());}
        let start=if chronicle.is_sealed() {from.max(first_recent)} else {from};
        let mut player_events=chronicle.reconstructed.as_ref().map(|_| {
            let references=||self.players.iter().enumerate().flat_map(|(index,player)| {
                let attribution=player.activity.as_ref().into_iter().flat_map(|activity|activity.attribution.wrong_belief_causes.iter().copied().take(crate::agent::MAX_DECISION_BELIEF_USES).chain(activity.attribution.harm));
                player.mind.intention.receipt().into_iter()
                    .chain(self.goal_events[index].iter().flatten().map(|(_,id)|*id))
                    .chain(self.career_events[index])
                    .chain(player.mind.recent_shock.as_ref().map(|shock|shock.event))
                    .chain(attribution)
            });
            let mut entries=Vec::with_capacity(references().count());
            entries.extend(references().map(|id|(id,None::<PlayerEvent>)));
            entries.sort_unstable_by_key(|(id,_)|*id);
            entries.dedup_by_key(|(id,_)|*id);
            entries
        });
        let mut player_event_at=0;
        let mut cause_index=chronicle.reconstructed.as_ref().map(|_| {
            assert_eq!(from,0,"reconstructed validation must start at the beginning");
            Vec::<(EventId,SimTime)>::with_capacity(chronicle.len())
        });
        for (index,event) in chronicle.resident_from(from).enumerate().map(|(offset,event)|(start+offset,event)) {
            if event.id.index()!=index||event.kind.index()>=self.content.chronicle_kinds.len()||event.actors.iter().any(|actor|actor.index()>=self.players.len()) {return Err("chronicle identity or actor reference violated".into());}
            if matches!(self.content.runtime.chronicle_name(event.kind),Some(ChronicleName::NerveStrained|ChronicleName::NerveEased))&&!(0..=i32::from(u16::MAX)).contains(&event.value) {
                return Err("stress reading exceeds the meter storage domain".into());
            }
            let schema=&self.content.chronicle_kinds[event.kind.index()].schema;
            let (min_actors,max_actors)=actor_bounds[event.kind.index()];
            if !(min_actors..=max_actors).contains(&event.actors.len()) {return Err("chronicle actor cardinality violates schema".into());}
            let mut causes=0usize;
            for reason in &event.reasons {match &reason.reference {
                ReasonRef::Event(prior)=>{
                    causes+=1;
                    let valid_source=|| match &cause_index {
                        Some(entries)=>entries.get(prior.index()).is_some_and(|&(id,time)|id==*prior&&(time,id)<(event.time,event.id)),
                        None=>chronicle.is_sealed()&&prior.index()<first_recent&&chronicle.get(prior.index()).is_none()||chronicle.get(prior.index()).is_some_and(|source|source.id==*prior&&(source.time,source.id)<(event.time,event.id)),
                    };
                    if !schema.caused||prior.index()>=index||!valid_source() {return Err(format!("chronicle `{}` event {} cites cause {} without permission or a strictly earlier receipt",self.content.chronicle_kinds[event.kind.index()].name,event.id.0,prior.0));}
                },
                ReasonRef::Commitment(prior)=>{
                    causes+=1;
                    if !schema.caused||prior.index()>=self.standing.commitments.len()||!chronicle.is_sealed()&&!commitment_receipts.get(prior.index()).is_some_and(|receipt|receipt.is_some_and(|receipt|receipt<(event.time,event.id))) {return Err("chronicle commitment cause has no earlier receipt".into());}
                },
                _=>{},
            }}
            if causes>8 {return Err("chronicle has more than eight direct causes".into());}
            if let Some(commitment)=event.commitment {
                let current=(event.time,event.id);
                match commitment_receipts.get_mut(commitment.index()) {
                    Some(receipt)=>*receipt=Some(receipt.map_or(current,|prior|prior.min(current))),
                    None=>ahead.push((commitment.index(),current)),
                }
            }
            if let Some(entries)=&mut cause_index {entries.push((event.id,event.time));}
            if let Some(entries)=&mut player_events && entries.get(player_event_at).is_some_and(|(id,_)|id.index()==index) {
                entries[player_event_at].1=Some(PlayerEvent::from(event.as_ref()));
                player_event_at+=1;
            }
        }
        drop(cause_index);
        if !chronicle.is_sealed()&&self.standing.commitments.iter().zip(&commitment_receipts).any(|(commitment,receipt)|commitment.receipt!=receipt.map(|(_,id)|id)) {return Err("commitment receipt index disagrees with chronicle".into());}
        let checked=ChronicleChecked {events:chronicle.len(),receipts:commitment_receipts,ahead};
        self.money_conservation()?;
        if self.queue.keys().any(|(time,_)|*time<self.time) {return Err("event queue contains past events".into());}
        self.item_ownership()?;
        let metrics=&self.misinformation_metrics;
        if u64::from(metrics.attributed_harms)+u64::from(metrics.unknown_episodes)>u64::from(metrics.injured_episodes) {return Err("misinformation counters disagree".into());}
        let mut condition_ends:Vec<(PlayerId,ConditionId,SimTime)>=self.queue.values().filter_map(|event|match event {EventKind::ConditionEnd {player,condition,until}=>Some((*player,*condition,*until)),_=>None}).collect();
        condition_ends.sort_unstable();condition_ends.dedup();
        let player_event=|id:EventId| match &player_events {
            Some(entries)=>entries[entries.binary_search_by_key(&id,|(position,_)|*position).expect("player reference was collected")].1,
            None=>chronicle.get(id.index()).as_deref().map(PlayerEvent::from),
        };
        for (index,p) in self.players.iter().enumerate() {
            if p.id.index()!=index||p.name.index()>=self.content.names.len()||p.body.level==0||p.body.hp>p.body.hp_max||p.body.location.index()>=self.locations.len() {return Err("player body invariant violated".into());}
            if let Some(id)=p.mind.intention.receipt() {
                let valid=player_event(id).is_some_and(|event|event.id==id&&event.single_actor&&event.first_actor==Some(p.id)&&event.value==1&&self.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::IntentionChange));
                if !valid||p.mind.intention.as_ref().is_none_or(|intention|player_event(id).expect("validated event").second!=Some(i32::from(intention.method.0))) {return Err(format!("player {} current decision event {} does not match their active intention",p.id.0,id.0));}
            }
            let goals=&self.goal_events[index];
            if goals.iter().flatten().any(|(goal,id)|{
                player_event(*id).is_none_or(|event|event.id!=*id||!event.single_actor||event.first_actor!=Some(p.id)||self.content.runtime.chronicle_name(event.kind)!=Some(ChronicleName::GoalAdopted)||event.value!=i32::from(goal.0))
                    ||!p.mind.goals.iter().any(|active|active.kind==*goal)
            })||goals.iter().enumerate().any(|(slot,entry)|entry.is_some_and(|(goal,_)|goals[..slot].iter().flatten().any(|(previous,_)|*previous==goal)))
                ||p.mind.goals.iter().any(|goal|!goals.iter().flatten().any(|(kind,_)|*kind==goal.kind)) {return Err("active goal event references violated".into());}
            if self.career_events[index].is_some_and(|id|player_event(id).is_none_or(|event|event.id!=id||event.first_actor!=Some(p.id)||self.content.runtime.chronicle_name(event.kind)!=Some(ChronicleName::CareerChange))) {return Err(format!("player {} career event does not name their career change",p.id.0));}
            if let Some(activity)=&p.activity {
                let nominal=self.live_episodes.iter().find(|continuation|continuation.activity.id==activity.id).map_or(activity,|continuation|&continuation.activity);
                let minutes=nominal.ends.0.checked_sub(nominal.started.0).ok_or("activity ends before it starts")?;
                if !matches!(activity.action,Action::Make {..})&&minutes>u32::from(self.content.tuning.max_episode_minutes) {
                    return Err("activity exceeds the episode minute limit".into());
                }
                if let Action::Rest {hours}|Action::RestToHeal {hours}=&activity.action {
                    if !(1..=6).contains(hours)||activity.ends.0.checked_sub(activity.started.0).is_none_or(|minutes|minutes>u32::from(*hours)*60) {
                        return Err("rest activity exceeds its requested hours".into());
                    }
                }
                if p.is_alive()&&activity.ends<self.time {return Err(format!("living player {} activity {:?} ended at {} before minute {}",p.id.0,activity.action,activity.ends.0,self.time.0));}
                let attribution=&activity.attribution;
                if attribution.wrong_belief_causes.len()>crate::agent::MAX_DECISION_BELIEF_USES||(!attribution.known&&!attribution.wrong_belief_causes.is_empty())||attribution.harm.is_some()&&(!attribution.injured||attribution.wrong_belief_causes.is_empty())||attribution.wrong_belief_causes.iter().any(|id|!player_event(*id).is_some_and(|event|self.content.chronicle_kinds[event.kind.index()].name=="wrong-belief-use"))||attribution.harm.is_some_and(|id|!player_event(id).is_some_and(|event|event.single_actor&&event.first_actor==Some(p.id)&&self.content.chronicle_kinds[event.kind.index()].name=="misinformation-harm")) {return Err("episode attribution violated".into());}
            }
            if p.is_alive()!=(p.body.hp>0) {return Err("life and HP disagree".into());}
            // Everyone stands somewhere on every temperament axis; nothing else is a value.
            let required_traits:Vec<_>=self.content.traits.iter().filter(|def|def.family==a2_content::TraitFamily::Temperament&&!self.content.is_retired(def.id)).map(|def|def.id).collect();
            if p.traits.len()!=required_traits.len()||p.base_traits.len()!=required_traits.len()||required_traits.iter().any(|id|!p.traits.contains_key(id)||!p.base_traits.contains_key(id)) {return Err("player trait set incomplete".into());}
            if p.drift_week.len()>required_traits.len()||p.drift_week.keys().chain(p.trait_drift.keys()).chain(p.pending_drift.keys()).any(|id|!required_traits.contains(id))||p.drift_week_day>self.time.day() {return Err("trait drift history violated".into());}
            if let Some(shock)=&p.mind.recent_shock && (!player_event(shock.event).is_some_and(|event|event.time==shock.time&&event.single_actor&&event.first_actor==Some(p.id)&&matches!(self.content.chronicle_kinds[event.kind.index()].name.as_str(),"near-death"|"wealth-loss"))||shock.time>self.time) {return Err("own shock reference violated".into());}
            // What a person holds is checked before any limit that is read from it.
            self.validate_conditions(p,&condition_ends)?;
            crate::sheet::validate(&self.content,&p.sheet)?;
            for (name,held,limit) in [("inventory",p.inventory.len(),usize::try_from(MAX_STACK_KINDS).expect("stack limit fits")),("unique items",p.unique_items.len(),16),("commitments",p.standing.commitments.len(),8),("inbox",p.standing.inbox.len(),32),("beliefs",p.beliefs.len(),self.belief_limit(p.id)),("relationships",p.relations.len(),usize::from(self.content.tuning.relationship_limit).min(64))] {
                if held>limit {return Err(format!("player {} {name} budget violated: {held} held, limit {limit}",p.id.0));}
            }
            if p.inventory.iter().any(|(kind,quantity)|kind.index()>=self.content.items.len()||*quantity==0)||p.unique_items.windows(2).any(|ids|ids[0]>=ids[1]) {return Err("inventory invariant violated".into());}
            if p.explored_locations.windows(2).any(|ids|ids[0]>=ids[1])||p.rewarded_discoveries.windows(2).any(|ids|ids[0]>=ids[1])||p.explored_locations.iter().chain(&p.rewarded_discoveries).any(|id|id.index()>=self.locations.len()) {return Err("personal location history violated".into());}
            // A map is of this pack and of what was seen: nothing past the pack's last place or way, and no way barred that is not on it.
            if !p.map.within(self.locations.len(),self.content.edges.len()) {return Err("map violated".into());}
            if p.days.windows(2).any(|pair|pair[0].day>=pair[1].day)||p.days.last().is_some_and(|mark|u32::from(mark.day)>self.time.day()) {return Err("day marks out of order".into());}
            if p.beliefs.windows(2).any(|pair|pair[0].key>=pair[1].key)||p.beliefs.iter().any(|b|b.key.kind.index()>=self.content.facts.len()) {return Err("belief ordering violated".into());}
            if p.relations.windows(2).any(|pair|pair[0].to>=pair[1].to)||p.relations.iter().any(|r|r.to.index()>=self.players.len()||r.memories.len()>4)||p.relations.iter().filter(|r|r.friend).count()>32 {return Err("relationship budget or ordering violated".into());}
            if p.mind.goals.len()>3||p.mind.intention.as_ref().is_some_and(|i|i.steps.len()>a2_content::registry::MAX_INTENTION_STEPS||i.assumptions.len()>4||i.reasons.len()>3) {return Err("mind budget violated".into());}
            if p.slots.iter().enumerate().any(|(slot,held)|held.is_some()&&p.slots[..slot].contains(held))||p.slots.iter().flatten().any(|id|id.index()>=self.content.skills.len()) {return Err("skill slots violated".into());}
            for item in p.weapon.into_iter().chain(p.armor.iter().copied()) {if !self.items.get(item.index()).is_some_and(|i|i.owner==ItemOwner::Player(p.id)){return Err("equipped item ownership violated".into());}}
            let battle_body=self.battle.bridge.as_ref().map(|bridge|&self.battle.bodies[self.battle.species[bridge.player_species.index()].body.index()]);
            if p.fighting.equipment.windows(2).any(|pair|pair[0].0>=pair[1].0)||p.fighting.equipment.iter().any(|(item,mount)|!self.items.get(item.index()).is_some_and(|piece|piece.owner==ItemOwner::Player(p.id))||mount.slot.index()>=self.battle.slots.len()||mount.part.is_some_and(|part|battle_body.is_none_or(|body|part.index()>=body.parts.len()||!body.parts[part.index()].slots.contains(&mount.slot)))) {return Err("persistent equipment ownership or mounting violated".into());}
            if p.weapon.is_some_and(|item|self.content.items[self.items[item.index()].kind.index()].kind!=a2_content::ItemKind::Weapon) {return Err("equipped weapon kind violated".into());}
            for (slot,item) in p.armor.slots() {
                let definition=&self.content.items[self.items[item.index()].kind.index()];
                if definition.kind!=a2_content::ItemKind::Armor||definition.armor_slot!=Some(slot) {return Err("equipped armor slot violated".into());}
            }
            if let Some(id)=p.party && p.is_alive()&&!self.parties.get(id.index()).is_some_and(|g|g.active&&g.members.contains(&p.id)){return Err("party membership violated".into());}
            if let Some(id)=p.raid && p.is_alive()&&!self.raids.get(id.index()).is_some_and(|g|g.active&&g.members.contains(&p.id)){return Err("raid membership violated".into());}
        }
        drop(player_events);
        for (index,party) in self.parties.iter().enumerate() {
            if party.id.index()!=index||party.members.len()+party.pending_members.len()>6||party.members.windows(2).any(|pair|pair[0]>=pair[1])||party.pending_members.windows(2).any(|pair|pair[0]>=pair[1])||party.pending_members.iter().any(|id|party.members.contains(id)||id.index()>=self.players.len()) {return Err("party roster invariant violated".into());}
            if party.active&&!party.members.contains(&party.leader){return Err("party leader absent from roster".into());}
        }
        for (index,raid) in self.raids.iter().enumerate() {
            if raid.id.index()!=index||raid.members.len()>48||raid.members.windows(2).any(|pair|pair[0]>=pair[1])||raid.members.iter().any(|id|id.index()>=self.players.len()) {return Err("raid roster invariant violated".into());}
            if raid.active&&!raid.members.contains(&raid.leader) {return Err("raid leader absent from roster".into());}
        }
        for c in &self.standing.commitments {
            if matches!(c.proposal,a2_protocol::Proposal::RaidSignup {..})&&c.obligations.len()>self.players.len() {
                return Err("raid signup obligations exceed the roster".into());
            }
            if c.created_by.index()>=self.players.len()||c.recipient.index()>=self.players.len()||c.obligations.iter().any(|o|o.who.index()>=self.players.len()) {return Err("commitment participants violated".into());}
            if matches!(c.phase,CPhase::Closed|CPhase::Refused|CPhase::Expired)&&c.obligations.iter().any(|o|o.status==OStatus::Pending) {return Err("terminal commitment contains pending duty".into());}
        }
        if self.ended.is_some()&&self.standing.commitments.iter().any(|c|c.obligations.iter().any(|o|o.status==OStatus::Pending)){return Err("ended run contains pending duty".into());}
        if self.combat_metrics.bands.iter().any(|((_,size),counts)|*size==0||usize::from(*size)>self.players.len()||counts.attempts==0||counts.deaths>counts.attempts)||self.combat_metrics.wins_by_level.iter().any(|(&level,&wins)|level==0||wins==0) {return Err("combat metric invariant violated".into());}
        let deaths:u64=self.combat_metrics.bands.values().map(|counts|u64::from(counts.deaths)).sum();
        if deaths>self.players.iter().filter(|player|!player.is_alive()).count() as u64 {return Err("combat death count exceeds tombstones".into());}
        let attempts:u64=self.combat_metrics.bands.values().map(|counts|u64::from(counts.attempts)).sum();let wins:u64=self.combat_metrics.wins_by_level.values().map(|&wins|u64::from(wins)).sum();
        if wins.checked_add(deaths).ok_or("combat counter sum overflow")?>attempts {return Err("combat terminal counts exceed attempts".into());}
        let mut replays=crate::bridge::ReplayKeys::from_fingerprint(self.replay_pack_fingerprint());
        self.validate_fights_with_chronicle(&mut replays,chronicle)?;
        self.validate_boss_carry()?;
        self.validate_work_with(&mut replays)?;
        self.validate_life_with_chronicle(chronicle)?;
        self.validate_floors()?;
        self.validate_expeditions_with_chronicle(chronicle)?;
        self.validate_dungeon()?;
        self.validate_fame_history()?;
        Ok(checked)
    }

}

fn validate_content_functions(content:&Content)->Result<(),String> {
    let refs=&content.registry_refs;
    for (category,names) in [("input",&refs.inputs),("selector",&refs.selectors),("condition",&refs.conditions),("resolver",&refs.resolvers),("truth",&refs.truths),("predicate",&refs.predicates)] {
        for name in names {if !a2_content::registry::contains(category,name){return Err(format!("content references unavailable {category} function {name}"));}}
    }
    Ok(())
}

/// The tie to someone who was a friend before the game began.
fn friend_from_before(to:PlayerId,physics:&a2_base::calibration::WorldPhysics)->Relationship {Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to,familiarity:Permille::new(i32::from(physics.prior_friend_familiarity)),trust:a2_base::Signed::new(i32::from(physics.prior_friend_trust)),affinity:a2_base::Signed::new(i32::from(physics.prior_friend_affinity)),respect:Permille::new(i32::from(physics.prior_friend_respect)),friend:true,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None}}


fn sample_triangle(rng:&mut a2_base::rng::Pcg32,lo:u16,mode:u16,hi:u16)->u32 {assert!(lo<=mode&&mode<=hi,"invalid trait distribution");let weights:Vec<(u32,u32)>=(u32::from(lo)..=u32::from(hi)).map(|v|{let w=if v<=u32::from(mode){u32::try_from(a2_base::fixed::mul_div(i64::from(v-u32::from(lo)+1),1000,i64::from(mode-lo)+1)).expect("weight fits")}else{u32::try_from(a2_base::fixed::mul_div(i64::from(u32::from(hi)-v+1),1000,i64::from(hi-mode)+1)).expect("weight fits")};(v,w)}).collect();let total:u32=weights.iter().map(|(_,w)|*w).sum();let roll=rng.range(0,total);let mut sum=0;weights.into_iter().find_map(|(v,w)|{sum+=w;(roll<sum).then_some(v)}).expect("weighted trait sample")}

pub fn hex(bytes:&[u8;32])->String {const DIGITS:&[u8;16]=b"0123456789abcdef";let mut s=String::with_capacity(64);for b in bytes {s.push(char::from(DIGITS[usize::from(b>>4)]));s.push(char::from(DIGITS[usize::from(b&15)]));}s}

#[cfg(test)]
mod tests {use super::*;#[test]fn same_seed_same_hash(){let c=crate::tests::empty_content("test");assert_eq!(World::new(&c,&BattlePack::default(),42).hash(),World::new(&c,&BattlePack::default(),42).hash());assert_ne!(World::new(&c,&BattlePack::default(),42).hash(),World::new(&c,&BattlePack::default(),43).hash());}#[test]fn a_world_hashes_as_the_bytes_of_its_snapshot(){let c=crate::tests::empty_content("test");let mut w=World::new(&c,&BattlePack::default(),9);w.run_until(SimTime(1440));assert_eq!(w.hash(),*blake3::hash(&w.snapshot()).as_bytes());let wide:Vec<(u64,String)>=(0..40_000u64).map(|i|(i.wrapping_mul(0x9e37_79b9_7f4a_7c15),"x".repeat(usize::try_from(i%7).unwrap()))).collect();let bytes=postcard::to_allocvec(&wide).unwrap();assert!(bytes.len()>3*SNAPSHOT_HASH_CHUNK,"the bytes span several chunks");assert_eq!(postcard::serialize_with_flavor::<_,_,_>(&wide,SnapshotHasher {hasher:blake3::Hasher::new(),pending:Vec::new()}).unwrap(),blake3::hash(&bytes));}#[test]fn a_snapshot_is_as_long_as_counted(){let c=crate::tests::empty_content("test");let mut w=World::new(&c,&BattlePack::default(),9);w.run_until(SimTime(1440));assert_eq!(w.snapshot_len(),w.snapshot().len());assert_eq!(encoded_len(&w.chronicle),postcard::to_allocvec(&w.chronicle).unwrap().len());}#[test]fn pending_wakes_answer_as_the_queue_does(){let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");let (c,battle)=(a2_cardinal::compile(&directory).unwrap(),a2_cardinal::battle::compile_battle(&directory).unwrap());let mut w=World::new(&c,&battle,9);assert!(!w.players.is_empty());for day in 1..=3u32 {w.run_until(SimTime(day*1440));assert_eq!(w.pending_wakes.tracked,w.queue.len());for person in &w.players {let generation=person.wake_gen;let walked=w.queue.iter().any(|((at,_),event)|*at>=w.time&&matches!(event,EventKind::Wake {player,generation:held} if *player==person.id&&*held==generation));assert_eq!(w.wake_pending(person.id,generation),walked);}}let restored=World::restore(&c,&battle,&w.snapshot()).unwrap();assert_eq!(restored.pending_wakes.tracked,restored.queue.len());}#[test]fn snapshot_roundtrip(){let c=crate::tests::empty_content("test");let mut w=World::new(&c,&BattlePack::default(),9);w.run_until(SimTime(1440));let restored=World::restore(&c,&BattlePack::default(),&w.snapshot()).unwrap();assert_eq!(restored.hash(),w.hash());}}

#[cfg(test)]
mod replay_pack_identity_tests {
    use super::*;

    #[test]
    fn replay_pack_fingerprint_does_not_trust_public_metadata() {
        let content=crate::tests::empty_content("test");
        let mut world=World::new(&content,&BattlePack::default(),3);
        let current=world.battle.fingerprint();
        world.battle_fp[0]^=1;
        assert_eq!(world.replay_pack_fingerprint(),current);
    }

    #[test]
    fn replay_pack_fingerprint_tracks_replacement_and_cache_absence() {
        let content=crate::tests::empty_content("test");
        let mut world=World::new(&content,&BattlePack::default(),3);
        assert_eq!(world.replay_pack_fingerprint(),world.battle_fp);
        std::sync::Arc::make_mut(&mut world.battle).rules.nerve_ticks_per_minute^=1;
        let current=world.battle.fingerprint();
        assert_ne!(current,world.battle_fp);
        assert_eq!(world.replay_pack_fingerprint(),current);
        world.battle_snapshots.0=None;
        assert_eq!(world.replay_pack_fingerprint(),current);
    }
}

#[cfg(test)]
mod admission_tests {
    use super::*;

    fn packs(count:u16,names:usize)->(Arc<Content>,Arc<BattlePack>) {
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&root).unwrap();content.population.count=count;content.population.cast=false;content.population.friend_count=0;content.cast.clear();content.retired.clear();content.names.truncate(names);content.resolve_runtime().unwrap();
        let battle=Arc::new(a2_cardinal::battle::compile_battle(&root).unwrap());(Arc::new(content),battle)
    }

    #[test]
    fn admission_preserves_seeded_cohort_and_accounts_a_new_birth() {
        let (content,battle)=packs(2,16);
        let mut world=World::new_shared(content.clone(),battle.clone(),47);
        let baseline=World::new_shared_given(content.clone(),battle.clone(),47,&[]).unwrap();
        assert_eq!(world.players,baseline.players);
        let original=world.players.clone();
        let candidate=world.admission_candidate(1000).unwrap();
        let expected=world.eligible_admission_names().into_iter().find(|name|original.iter().all(|player|player.name!=*name)).unwrap();
        assert_eq!(candidate.name,expected);
        world.admit_player(candidate.actor,candidate.name,1000,u16::try_from(candidate.actor.0).unwrap()).unwrap();
        assert!(world.players.iter().take(2).eq(original.iter()));
        assert_eq!(world.players[2].id,candidate.actor);
        assert_eq!(world.players[2].name,candidate.name);
        assert!(world.players[2].relations.is_empty());
        assert_eq!(world.players[2].wallet,content.population.wallet);
        assert_eq!(world.fame_days[2].last().unwrap().day,world.time.day());
        assert_eq!(world.money_initial,u64::from(content.population.count+1)*u64::from(content.population.wallet));
        assert_eq!(world.ledger.money_sources[crate::ledger::MoneySource::Birth as usize],world.money_initial);
        assert_eq!(world.admission_candidate(2),Err(AdmissionRefusal::Capacity));
        world.money_conservation().unwrap();world.validate_invariants().unwrap();
    }

    #[test]
    fn admission_refuses_ended_worlds_and_exhausted_names_without_mutation() {
        let (content,battle)=packs(2,2);
        let mut world=World::new_shared(content.clone(),battle.clone(),11);
        let before=world.snapshot();
        assert_eq!(world.admission_candidate(1000),Err(AdmissionRefusal::NoName));
        assert_eq!(world.snapshot(),before);
        world.ended=Some(EndReason::AllDead);
        assert_eq!(world.admission_candidate(1000),Err(AdmissionRefusal::RealmEnded));
    }

    #[test]
    fn admission_uses_unused_non_cast_names_and_counts_dead_slots() {
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&root).unwrap();
        let mut cast=content.cast[0].clone();
        cast.handle=NameId(0);
        content.cast.clear();
        content.cast.push(cast);
        content.names.truncate(4);
        content.population.count=2;
        content.population.cast=true;
        content.population.friend_count=0;
        content.resolve_runtime().unwrap();
        let content=Arc::new(content);
        let battle=Arc::new(a2_cardinal::battle::compile_battle(&root).unwrap());
        let mut world=World::new_shared(content.clone(),battle,13);
        let dead_name=world.players[1].name;
        world.players[1].life=Life::Dead {at:world.time,event:EventId(0)};
        world.players[1].body.hp=0;
        let eligible=world.eligible_admission_names();
        let expected=eligible.iter().copied().find(|name|world.players.iter().all(|player|player.name!=*name)).unwrap();
        let candidate=world.admission_candidate(u16::MAX).unwrap();
        assert_eq!(candidate.actor,PlayerId(u32::try_from(world.players.len()).unwrap()));
        assert_eq!(candidate.name,expected);
        assert_ne!(candidate.name,dead_name);
        assert!(!content.cast_present().any(|member|member.handle==candidate.name));
        world.admit_player(candidate.actor,candidate.name,u16::MAX,u16::try_from(candidate.actor.0).unwrap()).unwrap();
        assert_eq!(world.admission_candidate(u16::MAX),Err(AdmissionRefusal::Capacity));
    }

    #[test]
    fn all_dead_world_refuses_admission_before_end_marker_is_set() {
        let (content,battle)=packs(2,4);
        let mut world=World::new_shared(content,battle,17);
        for player in &mut world.players {
            player.life=Life::Dead {at:world.time,event:EventId(0)};
            player.body.hp=0;
        }
        let before=world.snapshot();
        assert_eq!(world.ended,None);
        assert_eq!(world.admission_candidate(1000),Err(AdmissionRefusal::RealmEnded));
        assert_eq!(world.snapshot(),before);
    }

    #[test]
    fn seeded_world_above_admission_cap_remains_readable_and_refuses_without_mutation() {
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&root).unwrap();
        content.population.count=1001;
        content.population.cast=false;
        content.population.friend_count=0;
        content.cast.clear();
        content.retired.clear();
        while content.names.len()<1001 {content.names.push(format!("Admission {}",content.names.len()));}
        content.resolve_runtime().unwrap();
        let world=World::new_shared(Arc::new(content),Arc::new(a2_cardinal::battle::compile_battle(&root).unwrap()),19);
        assert_eq!(world.players.len(),1001);
        let before=world.snapshot();
        assert_eq!(world.admission_candidate(1000),Err(AdmissionRefusal::Capacity));
        assert_eq!(world.observe(PlayerId(0)).me.id,PlayerId(0));
        assert_eq!(world.snapshot(),before);
    }
}

#[cfg(test)]
mod livelock_tests {
    use super::*;

    #[test]
    fn a_minute_that_will_not_end_names_who_decided_most_and_what_each_did_last() {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=3;content.population.cast=false;content.population.friend_count=0;
        let world=World::new(&content,&BattlePack::default(),9);
        let wait=|minutes|Some(Turn {acts:Vec::new(),action:Action::Wait {minutes}});
        let watched=[(PlayerId(1),wait(60)),(PlayerId(0),wait(30)),(PlayerId(1),wait(360)),(PlayerId(2),None)];
        let said=world.who_kept_deciding(&watched);
        let named=|id:u32|format!("{} ({id})",world.player_name(PlayerId(id)));
        let order:Vec<usize>=[1,0,2].into_iter().map(|id|said.find(&named(id)).unwrap_or_else(||panic!("{said}"))).collect();
        assert!(order.windows(2).all(|pair|pair[0]<pair[1]),"most first, then by id: {said}");
        assert!(said.starts_with("of its last 4 decisions: "),"{said}");
        assert!(said.contains(&format!("{} 2 times, last acts [] then Wait {{ minutes: 360 }}",named(1))),"{said}");
        assert!(said.contains(&format!("{} 1 times, no turn of their own",named(2))),"{said}");
    }
}

#[cfg(test)]
mod decoded_restore_tests {
    use super::*;

    #[test]
    fn decoded_world_restores_runtime_bindings_and_resumes_like_its_snapshot() {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=2;content.population.cast=false;content.population.friend_count=0;
        let battle=crate::combat::tests::battle_pack();
        let mut world=World::new(&content,battle,9);world.run_until(SimTime(100));
        let bytes=world.snapshot();let decoded=postcard::from_bytes(&bytes[8..]).unwrap();
        let mut direct=World::restore_decoded(&content,battle,decoded).unwrap();
        let mut from_bytes=World::restore(&content,battle,&bytes).unwrap();
        assert_eq!(direct.hash(),world.hash());assert_eq!(direct,from_bytes);
        direct.content.validate_runtime_cache().unwrap();
        direct.run_until(SimTime(1440));from_bytes.run_until(SimTime(1440));
        assert_eq!(direct.snapshot(),from_bytes.snapshot());
    }

    fn same_error(content:&Content,battle:&BattlePack,world:World)->String {
        let from_bytes=World::restore(content,battle,&world.snapshot()).unwrap_err();
        let direct=World::restore_decoded(content,battle,world).unwrap_err();
        assert_eq!(direct,from_bytes);direct
    }

    #[test]
    fn decoded_world_rejects_wrong_packs_invalid_runtime_and_invalid_state() {
        let content=crate::tests::fixture();let battle=BattlePack::default();
        let world=World::new(&content,&battle,9);
        let mut wrong=world.clone();wrong.content_fp[0]^=1;
        assert_eq!(same_error(&content,&battle,wrong),"snapshot content fingerprint differs");
        let mut wrong=world.clone();wrong.battle_fp[0]^=1;
        assert_eq!(same_error(&content,&battle,wrong),"snapshot battle pack fingerprint differs");
        let mut wrong=world.clone();wrong.money_sources+=1;
        assert_eq!(same_error(&content,&battle,wrong.clone()),wrong.validate_invariants().unwrap_err());
        let mut invalid=content.clone();invalid.skills[1].name=invalid.skills[0].name.clone();
        let mut wrong=world;wrong.content_fp=invalid.fingerprint();
        assert!(same_error(&invalid,&battle,wrong).contains("duplicate runtime name"));
    }

    #[test]
    fn content_function_errors_precede_snapshot_framing_and_pack_errors() {
        let mut content=crate::tests::fixture();let battle=BattlePack::default();
        let world=World::new(&content,&battle,9);
        content.registry_refs.inputs.push("unavailable-test-input".into());
        let error=same_error(&content,&battle,world);
        assert!(error.contains("content references unavailable input function"));
        assert_eq!(World::restore(&content,&battle,&[]).unwrap_err(),error);
    }
}

#[cfg(test)]
mod daily_fame_tests {
    use super::*;
    fn content()->Content {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=32;content.population.cast=false;content.population.friend_count=0;
        let kind=content.facts.iter_mut().find(|fact|fact.name=="deed").unwrap();kind.cap=24;kind.floor=100;
        content.deeds[0].weight=7;content.deeds[0].regard=0;content.deeds[0].decay_per_day=10;
        content.renown.cost_threshold=0;
        content.tuning.conflicting_evidence_divisor=4;
        content
    }
    fn world()->World {
        let mut world=World::new(&content(),crate::combat::tests::battle_pack(),751);
        for person in &mut world.players {person.beliefs.clear();}
        world.sync_fame_fixture();world
    }
    fn heard(world:&World,person:u32,value:i32,confidence:i32)->Belief {
        Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind:world.content.runtime.fact(FactName::Deed).unwrap(),a:person,b:0},value,confidence:Permille::new(confidence),source:Source::Told(PlayerId(1)),hops:2,learned:world.time,contested:false}
    }
    fn learn(world:&mut World,holder:u32,person:u32,value:i32,confidence:i32) {world.learn(PlayerId(holder),heard(world,person,value,confidence));}
    fn parity(world:&World) {
        for person in &world.players {
            let days=world.fame_series(person.id);
            assert_eq!(days.len(),usize::try_from(world.time.day()+1).unwrap());
            assert_eq!(days.last().unwrap().fame,world.fame(person.id),"subject {}",person.id.0);
            assert!(days.iter().enumerate().all(|(day,sample)|sample.day==u32::try_from(day).unwrap()));
        }
        world.validate_fame_history().unwrap();
    }

    #[test]
    fn fame_follows_reinforcement_conflicts_negative_counts_and_no_change() {
        let mut world=world();learn(&mut world,0,2,3,500);parity(&world);
        assert_eq!(world.fame_series(PlayerId(2))[0].fame,10);
        learn(&mut world,0,2,3,500);parity(&world);
        assert_eq!(world.fame_series(PlayerId(2))[0].fame,10);
        learn(&mut world,0,2,8,600);parity(&world);
        assert_eq!(world.fame_series(PlayerId(2))[0].fame,26);
        let mut observed=heard(&world,2,-4,1000);observed.source=Source::Observed;world.learn(PlayerId(0),observed.clone());parity(&world);
        assert_eq!(world.fame_series(PlayerId(2))[0].fame,0);
        observed.value=3;observed.hops=0;world.learn(PlayerId(0),observed.clone());parity(&world);
        assert_eq!(world.fame_series(PlayerId(2))[0].fame,21);
        let history=world.fame_series(PlayerId(2)).to_vec();world.learn(PlayerId(0),observed);parity(&world);
        assert_eq!(world.fame_series(PlayerId(2)),history);
    }

    #[test]
    fn fame_loses_cap_evictions_and_below_floor_conflicts() {
        let mut world=world();
        for person in 0..24 {learn(&mut world,0,person,1,500);parity(&world);}
        learn(&mut world,0,24,1,1000);parity(&world);
        assert_eq!(world.players[0].beliefs.len(),24);assert_eq!(world.fame(PlayerId(0)),0);
        learn(&mut world,1,31,10,100);assert_eq!(world.fame(PlayerId(31)),7);
        learn(&mut world,1,31,11,100);parity(&world);
        assert!(!world.players[1].beliefs.iter().any(|belief|belief.key.a==31));assert_eq!(world.fame(PlayerId(31)),0);
    }

    #[test]
    fn fame_loses_deeds_evicted_by_other_facts_and_capacity_trim() {
        let mut world=world();
        let kind=world.content.runtime.fact(FactName::Reputation).unwrap();
        {let content=Arc::make_mut(&mut world.content);content.tuning.belief_limit=2;content.tuning.belief_capacity_step=0;content.facts[kind.index()].cap=32;}
        learn(&mut world,0,2,10,100);assert_eq!(world.fame(PlayerId(2)),7);
        for person in [3,4] {world.learn(PlayerId(0),Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind,a:person,b:0},value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false});}
        parity(&world);assert_eq!(world.fame(PlayerId(2)),0);
        learn(&mut world,1,2,1,1000);learn(&mut world,1,3,1,500);
        Arc::make_mut(&mut world.content).tuning.belief_limit=1;world.trim_beliefs(PlayerId(1));parity(&world);
        assert_eq!(world.fame(PlayerId(3)),0);assert_eq!(world.fame(PlayerId(2)),7);
    }

    #[test]
    fn fame_records_long_activities_every_day_and_seals_before_daily_decay() {
        let mut world=world();learn(&mut world,0,2,1,1000);learn(&mut world,0,3,10,100);assert_eq!(world.fame(PlayerId(3)),7);
        world.queue.clear();world.decision_queue.clear();
        world.players[0].activity=Some(Activity {id:EpisodeId(0),action:Action::Wait {minutes:6000},started:world.time,ends:SimTime(6000),attribution:Default::default(),expedition:None});
        world.run_until(SimTime(3500));parity(&world);
        assert_eq!(world.time.day(),3);assert!(world.players[0].days.is_empty());
        assert_eq!(world.fame_series(PlayerId(2)),&[FameDay {day:0,fame:7},FameDay {day:1,fame:7},FameDay {day:2,fame:7},FameDay {day:3,fame:7}]);
        // Review can learn other facts; prevent perception from replacing these controlled claims.
        world.players[0].last_review_day=u32::MAX;world.daily_review(PlayerId(0));parity(&world);
        assert_eq!(world.fame_series(PlayerId(2))[2].fame,7);assert_eq!(world.fame_series(PlayerId(2))[3].fame,6);
        assert_eq!(world.fame(PlayerId(3)),0,"confidence below the floor is removed");
        let today=world.fame_series(PlayerId(2)).to_vec();world.daily_review(PlayerId(0));assert_eq!(world.fame_series(PlayerId(2)),today);
        world.finish_stalled();parity(&world);assert_eq!(world.time,SimTime(3500));
    }

    fn death(world:&mut World,person:u32) {
        let id=PlayerId(person);let location=world.players[id.index()].body.location;world.players[id.index()].body.hp=0;
        world.die(id,location,&[],&[],&[],DeathCause::Combatant(Combatant::Monster(MonsterId(0))));
    }
    #[test]
    fn fame_removes_dead_holders_but_dead_subjects_can_be_heard_later() {
        let mut world=world();learn(&mut world,0,2,2,1000);learn(&mut world,1,2,1,1000);parity(&world);
        death(&mut world,2);parity(&world);assert_eq!(world.fame(PlayerId(2)),21);
        death(&mut world,0);parity(&world);assert_eq!(world.fame(PlayerId(2)),7);
        death(&mut world,1);parity(&world);assert_eq!(world.fame(PlayerId(2)),0);
        world.queue.clear();world.decision_queue.clear();world.run_until(SimTime(1810));
        learn(&mut world,3,2,3,1000);parity(&world);
        assert_eq!(world.fame_series(PlayerId(2)),&[FameDay {day:0,fame:0},FameDay {day:1,fame:0},FameDay {day:2,fame:21}]);
        learn(&mut world,1,2,9,1000);parity(&world);assert_eq!(world.fame(PlayerId(2)),21,"a dead holder contributes nothing");
    }

    #[test]
    fn fame_survives_snapshot_resume_and_separate_worlds_with_identical_inputs() {
        let content=content();let battle=crate::combat::tests::battle_pack();
        let mut first=World::new(&content,battle,751);let mut second=World::new(&content,battle,751);
        first.run_until(SimTime(500));second.run_until(SimTime(500));parity(&first);assert_eq!(first.hash(),second.hash());
        let mut resumed=World::restore(&content,battle,&first.snapshot()).unwrap();parity(&resumed);
        for world in [&mut first,&mut second,&mut resumed] {world.run_until(SimTime(3000));parity(world);}
        assert_eq!(first.hash(),second.hash());assert_eq!(first.hash(),resumed.hash());assert_eq!(first.snapshot(),resumed.snapshot());
        let mut corrupt=first.clone();corrupt.fame_totals[0]=corrupt.fame_totals[0].checked_add(1).unwrap();
        assert!(World::restore(&content,battle,&corrupt.snapshot()).unwrap_err().contains("fame history"));
        let mut incomplete=first.clone();incomplete.fame_days[0].remove(0);
        assert!(World::restore(&content,battle,&incomplete.snapshot()).unwrap_err().contains("fame calendar"));
    }

    #[test]
    fn a_pack_without_deeds_still_records_each_subject_each_day() {
        let content=crate::tests::fixture();let battle=BattlePack::default();let mut world=World::new(&content,&battle,11);
        assert!(world.content.runtime.fact(FactName::Deed).is_none());world.queue.clear();world.decision_queue.clear();world.run_until(SimTime(3000));parity(&world);
        assert!(world.fame_series(PlayerId(0)).iter().all(|sample|sample.fame==0));
        let restored=World::restore(&content,&battle,&world.snapshot()).unwrap();assert_eq!(world.hash(),restored.hash());
    }

    #[test]
    fn read_hooks_are_parity_neutral_and_agree_with_validation() {
        let content=crate::tests::fixture();let battle=BattlePack::default();let mut world=World::new(&content,&battle,11);
        world.queue.clear();world.decision_queue.clear();world.run_until(SimTime(3000));
        let (hash,snapshot)=(world.hash(),world.snapshot());
        assert_eq!(world.fame_totals().len(),world.players.len());assert_eq!(world.fame_days().len(),world.players.len());
        assert_eq!(world.goal_events().len(),world.players.len());assert_eq!(world.career_events().len(),world.players.len());
        assert_eq!(world.wedding_events().len(),world.marriages.len());
        world.money_conservation().unwrap();world.item_ownership().unwrap();world.validate_invariants().unwrap();
        assert_eq!(world.hash(),hash);assert_eq!(world.snapshot(),snapshot);
        let mut reference=World::restore(&content,&battle,&snapshot).unwrap();
        world.run_until(SimTime(6000));reference.run_until(SimTime(6000));
        let _=(world.fame_totals(),world.fame_days(),world.goal_events(),world.career_events(),world.wedding_events());
        assert_eq!(world.hash(),reference.hash());
        let mut broken=world.clone();broken.money_sinks+=1;
        assert_eq!(broken.money_conservation().unwrap_err(),"money conservation violated");
        assert_eq!(broken.validate_invariants().unwrap_err(),"money conservation violated");
        if let Some(item)=broken.items.first_mut() {item.owner=ItemOwner::Destroyed;let named=broken.item_ownership().is_err();assert_eq!(named,broken.validate_invariants().is_err());}
    }
}

#[cfg(test)]
mod physics_tests {
    use super::*;

    #[test]
    fn packed_prior_friend_strength_changes_the_observed_initial_relationship() {
        let mut content=crate::tests::fixture();
        content.population.count=2;content.population.cast=false;content.population.friend_count=2;content.population.friend_min=2;content.population.friend_max=2;
        content.world_physics.prior_friend_familiarity=725;
        content.world_physics.prior_friend_trust=-100;
        content.world_physics.prior_friend_affinity=125;
        content.world_physics.prior_friend_respect=200;
        let battle=BattlePack::default();let world=World::new(&content,&battle,17);
        let seen=world.observe(PlayerId(0));let friend=&seen.relationships[0];
        assert_eq!(friend.player,PlayerId(1));assert!(friend.friend);
        assert_eq!((friend.familiarity.get(),friend.trust,friend.affinity,friend.respect),(725,-100,125,200));
    }

    #[test]
    fn packed_retry_delay_schedules_both_controller_kinds_and_preserves_rejection() {
        for controller in [Controller::Heuristic,Controller::External(0)] {
            for wandering in [false,true] {
                let mut content=crate::tests::fixture();content.world_physics.rejected_turn_wait_minutes=7;
                let battle=BattlePack::default();let mut world=World::new(&content,&battle,17);
                world.queue.clear();world.time=SimTime(10);world.players[0].controller=controller;
                world.players[0].failures=vec![Failure::UnknownRoute];
                if wandering {world.players[0].nerve.course.wandering_until=2;}
                world.wait_after_rejection(PlayerId(0));
                assert_eq!(world.observe(PlayerId(0)).failures,vec![Failure::UnknownRoute]);
                if wandering {
                    assert!(world.players[0].activity.is_none());
                    assert!(world.queue.iter().any(|((at,_),event)|*at==SimTime(17)&&matches!(event,EventKind::Wake {player:PlayerId(0),..})));
                } else {
                    let activity=world.players[0].activity.as_ref().unwrap();
                    assert_eq!(activity.action,Action::Wait {minutes:7});assert_eq!(activity.ends,SimTime(17));
                }
            }
        }
    }
    #[test]
    fn packed_starting_tavern_talk_is_observed_before_any_controller_decision() {
        let mut content=crate::tests::fixture();content.world_physics.starting_tavern_talk=4;
        let battle=BattlePack::default();let mut world=World::new(&content,&battle,17);
        world.setup_external(PlayerId(1),0).unwrap();
        for player in [PlayerId(0),PlayerId(1)] {
            assert_eq!(world.observe(player).me.policy.tavern_talk,4);
        }
    }

}

#[cfg(test)]
mod curve_ingress_tests {
    use a2_base::fixed::Curve;
    #[derive(serde::Serialize)]
    struct EncodedCurve {points:[(i32,i32);8],len:u8}
    #[test]
    fn restored_rest_cannot_exceed_the_existing_requested_hour_contract() {
        let content=crate::tests::fixture();let battle=a2_battle::BattlePack::default();
        let mut world=crate::World::new(&content,&battle,1);
        world.players[0].activity=Some(crate::state::Activity {id:a2_base::ids::EpisodeId(0),action:a2_protocol::Action::Rest {hours:1},started:a2_base::SimTime::ZERO,ends:a2_base::SimTime(61),attribution:Default::default(),expedition:None});
        assert!(crate::World::restore(&content,&battle,&world.snapshot()).unwrap_err().contains("rest activity exceeds"));
        assert!(crate::World::restore_decoded(&content,&battle,world).unwrap_err().contains("rest activity exceeds"));
    }

    #[test]
    fn restored_non_making_episodes_obey_the_existing_episode_duration_limit() {
        let content=crate::tests::fixture();let battle=a2_battle::BattlePack::default();
        let mut world=crate::World::new(&content,&battle,1);
        world.players[0].activity=Some(crate::state::Activity {id:a2_base::ids::EpisodeId(0),action:a2_protocol::Action::Wait {minutes:1},started:a2_base::SimTime::ZERO,ends:a2_base::SimTime(u32::from(content.tuning.max_episode_minutes)+1),attribution:Default::default(),expedition:None});
        assert!(crate::World::restore(&content,&battle,&world.snapshot()).unwrap_err().contains("episode minute limit"));
        assert!(crate::World::restore_decoded(&content,&battle,world).unwrap_err().contains("episode minute limit"));
    }

    #[test]
    fn restored_day_metrics_preserve_native_episode_completion_order() {
        let content=crate::tests::fixture();let battle=a2_battle::BattlePack::default();
        let mut world=crate::World::new(&content,&battle,1);world.queue.clear();
        let activity=crate::state::Activity {id:a2_base::ids::EpisodeId(0),action:a2_protocol::Action::Wait {minutes:120},started:a2_base::SimTime(300),ends:a2_base::SimTime(420),attribution:Default::default(),expedition:None};
        let player=&mut world.players[0];
        crate::cognition_metrics::record_episode(&mut player.cognition,&activity,a2_base::SimTime(420),&player.mind,&content);
        let next=crate::state::Activity {id:a2_base::ids::EpisodeId(1),started:a2_base::SimTime(330),ends:a2_base::SimTime(450),..activity};
        crate::cognition_metrics::record_episode(&mut player.cognition,&next,a2_base::SimTime(450),&player.mind,&content);
        assert_eq!(player.cognition.days.iter().map(|day|day.day).collect::<Vec<_>>(),vec![0,1,0,1]);
        world.run_until(a2_base::SimTime(450));
        let snapshot=world.snapshot();
        let restored=crate::World::restore(&content,&battle,&snapshot).unwrap();
        assert_eq!(restored.snapshot(),snapshot);
        assert_eq!(crate::World::restore_decoded(&content,&battle,world).unwrap().snapshot(),snapshot);
    }

    #[test]
    fn curve_decode_validates_active_segments_and_preserves_unused_padding() {
        let mut points=[(i32::MAX,i32::MIN);8];points[0]=(-10,7);points[1]=(10,-8);
        let valid=postcard::to_allocvec(&EncodedCurve {points,len:2}).unwrap();
        let curve:Curve=postcard::from_bytes(&valid).unwrap();
        assert_eq!(postcard::to_allocvec(&curve).unwrap(),valid);
        assert_eq!(curve.eval(0),-1);
        for len in [0,1,9,255] {
            let bytes=postcard::to_allocvec(&EncodedCurve {points,len}).unwrap();
            assert!(postcard::from_bytes::<Curve>(&bytes).is_err());
        }
        for active in [[(0,0),(0,1)],[(1,0),(0,1)],[(i32::MIN,i32::MIN),(i32::MAX,i32::MAX)]] {
            points[..2].copy_from_slice(&active);
            let bytes=postcard::to_allocvec(&EncodedCurve {points,len:2}).unwrap();
            assert!(postcard::from_bytes::<Curve>(&bytes).is_err());
        }
    }
}

#[cfg(test)]
mod handoff_boundary_tests {
    use super::*;

    fn fixture(count:u16)->World {
        let mut content=crate::tests::fixture();content.population.count=count;
        content.names=(0..count).map(|id|format!("Person {id}")).collect();
        for curve in &crate::tests::shipped_pack().curves {
            if !content.curves.iter().any(|existing|existing.name==curve.name) {
                let mut curve=curve.clone();curve.id=CurveId(u16::try_from(content.curves.len()).expect("fixture curves fit"));content.curves.push(curve);
            }
        }
        content.resolve_runtime().unwrap();
        let mut world=World::new(&content,&BattlePack::default(),7);
        world.queue.clear();world.decision_queue.clear();world
    }

    #[test]
    fn a_healing_deadline_can_reach_the_last_clock_minute() {
        let mut world=fixture(2);world.time=SimTime(u32::MAX-1440);
        assert_eq!(world.set_until(PlayerId(0),1),SimTime(u32::MAX));
    }

    #[test]
    #[should_panic(expected="simulation time overflow")]
    fn a_healing_deadline_cannot_hide_clock_exhaustion() {
        let mut world=fixture(2);world.time=SimTime(u32::MAX-1439);
        world.set_until(PlayerId(0),1);
    }

    #[test]
    #[should_panic(expected="minute 0 does not end: 129 decisions")]
    fn same_minute_decisions_stop_after_the_shared_roster_budget() {
        let mut world=fixture(2);
        world.decision_queue=vec![PlayerId(0);DECISIONS_A_MINUTE_EACH*2+1];
        world.run_until(SimTime(0));
    }

    #[test]
    fn same_minute_decision_budget_is_shared_and_restarts_on_reentry() {
        let mut world=fixture(2);
        for _ in 0..2 {
            world.decision_queue=vec![PlayerId(0);DECISIONS_A_MINUTE_EACH*2];
            world.run_until(SimTime(0));
            assert_eq!(world.time,SimTime(0));assert!(world.decision_queue.is_empty());
        }
    }

    #[test]
    fn legacy_calls_without_unblocked_work_preserve_the_recorded_guard() {
        let mut base=fixture(2);base.decision_queue.push(PlayerId(0));assert_eq!(base.advance_bounded(SimTime(0),1),1);
        for state in ["equal-horizon","idle-target","pending","ended"] {
            let mut actual=base.clone();let until=if state=="equal-horizon" {SimTime(0)}else{SimTime(1)};
            if state=="pending" {actual.setup_external(PlayerId(1),0).unwrap();actual.pending=Some(PendingDecision {player:PlayerId(1),seq:actual.seq,attempt:0});actual.decision_queue.push(PlayerId(0));}
            if state=="ended" {actual.finish_stalled();actual.decision_queue.push(PlayerId(0));}
            let mut expected=actual.clone();if state=="idle-target" {expected.advance_idle_clock(until).unwrap();}
            actual.run_until(until);assert!(actual.snapshot()==expected.snapshot(),"{state} changes the recorded guard");
        }
    }

    #[test]
    #[should_panic(expected="minute 0 does not end: 129 decisions")]
    fn bounded_decision_budget_survives_yields_and_snapshot_restore() {
        let mut world=fixture(2);let limit=DECISIONS_A_MINUTE_EACH*2;
        world.decision_queue=vec![PlayerId(0);limit];
        for _ in 0..limit {assert_eq!(world.advance_bounded(SimTime(0),1),1);}
        let mut restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();
        let before=restored.snapshot();assert_eq!(restored.advance_bounded(SimTime(0),0),0);assert_eq!(restored.snapshot(),before);
        restored.decision_queue.push(PlayerId(0));restored.advance_bounded(SimTime(0),1);
    }

    #[test]
    fn bounded_decision_guard_has_the_same_state_across_work_batches() {
        let mut sliced=fixture(2);sliced.decision_queue=vec![PlayerId(0);DECISIONS_A_MINUTE_EACH*2];let mut whole=sliced.clone();
        whole.advance_bounded(SimTime(0),u32::MAX);
        while !sliced.decision_queue.is_empty() {sliced.advance_bounded(SimTime(0),1);}
        assert_eq!(sliced.snapshot(),whole.snapshot());
        sliced.advance_idle_clock(SimTime(1)).unwrap();sliced.decision_queue.push(PlayerId(0));
        assert_eq!(sliced.advance_bounded(SimTime(1),1),1);assert_eq!(sliced.scheduler_decided,1);
    }

    #[test]
    fn restored_raid_rosters_cannot_exceed_the_active_raid_domain() {
        let mut world=fixture(49);world.validate_invariants().unwrap();
        world.raids.push(Raid {id:RaidId(0),leader:PlayerId(0),members:(0..49).map(PlayerId).collect(),active:false,muster:None,loot_cursor:0,boss:BossId(0)});
        let result=World::restore(&world.content,&world.battle,&world.snapshot());
        assert_eq!(result.err().as_deref(),Some("raid roster invariant violated"));
    }

    #[test]
    fn restored_chronicle_actor_counts_obey_the_recording_schema() {
        let mut world=fixture(2);
        let event=world.record_with_decision(Receipt::Travel {travelers:[PlayerId(0)].into(),minutes:1},LocationId(0),PlayerId(0));
        world.validate_invariants().unwrap();
        world.chronicle[event.index()].actors=vec![PlayerId(0);49];
        let result=World::restore(&world.content,&world.battle,&world.snapshot());
        assert_eq!(result.err().as_deref(),Some("chronicle actor cardinality violates schema"));
    }
}

const SNAPSHOT_HASH_CHUNK:usize=1<<16;
/// Hashes a snapshot's bytes as they are serialized, in chunks, without holding the snapshot.
struct SnapshotHasher {hasher:blake3::Hasher,pending:Vec<u8>}
impl SnapshotHasher {
    fn flush(&mut self) {self.hasher.update(&self.pending);self.pending.clear();}
}
impl postcard::ser_flavors::Flavor for SnapshotHasher {
    type Output=blake3::Hash;
    fn try_push(&mut self,data:u8)->postcard::Result<()> {
        self.pending.push(data);
        if self.pending.len()==SNAPSHOT_HASH_CHUNK {self.flush();}
        Ok(())
    }
    fn try_extend(&mut self,data:&[u8])->postcard::Result<()> {
        if self.pending.len()+data.len()>SNAPSHOT_HASH_CHUNK {self.flush();}
        if data.len()>=SNAPSHOT_HASH_CHUNK {self.hasher.update(data);} else {self.pending.extend_from_slice(data);}
        Ok(())
    }
    fn finalize(mut self)->postcard::Result<blake3::Hash> {self.flush();Ok(self.hasher.finalize())}
}

/// The length of `value`'s postcard encoding, counted without building it.
/// A kind of event is bulk, and sealed out of residence once old, when it happens more often than once in this many days for each person.
const BULK_KIND_ONE_IN:u64=100;
/// Kinds the simulation searches the whole chronicle for the latest of, which stay resident however often they happen.
const SEARCHED_KINDS:[&str;5]=["fidelity-breached","room-found","penance-done","attacked-player","pushed-on"];
/// The fewest days of chronicle a run may keep resident: the day's reading of what happened to people reads back one.
pub const MIN_CHRONICLE_WINDOW_DAYS:u32=2;

/// What a run does with the chronicle's old events: keep them all resident, or seal them (holding every one compressed and
/// only those the simulation still reads resident).
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default)]
pub enum ChronicleKeeping { #[default] Whole, Seal {days:u32} }
pub fn encoded_len<T:Serialize+?Sized>(value:&T)->usize {postcard::serialize_with_flavor::<T,_,_>(value,ByteCount(0)).expect("serialization cannot fail")}
struct ByteCount(usize);
impl postcard::ser_flavors::Flavor for ByteCount {
    type Output=usize;
    fn try_push(&mut self,_:u8)->postcard::Result<()> {self.0+=1;Ok(())}
    fn try_extend(&mut self,data:&[u8])->postcard::Result<()> {self.0+=data.len();Ok(())}
    fn finalize(self)->postcard::Result<usize> {Ok(self.0)}
}

/// How many wakes of each person and generation the queue holds, counted through every
/// change the simulation makes to it; trusted only while the queue is as long as counted.
#[derive(Clone,Debug,Default)]
pub(crate) struct PendingWakes {tracked:usize,settled:Shared<BTreeMap<(PlayerId,u32),u32>>,recent:BTreeMap<(PlayerId,u32),i32>}
impl PartialEq for PendingWakes {fn eq(&self,_:&Self)->bool {true}}
impl Eq for PendingWakes {}
impl PendingWakes {
    pub(crate) fn of(queue:&crate::event_queue::EventQueue)->Self {let mut wakes=Self::default();for event in queue.values() {wakes.queued(event);}wakes.settle();wakes}
    pub(crate) fn queued(&mut self,event:&EventKind) {
        self.tracked+=1;
        if let EventKind::Wake {player,generation}=event {self.shift((*player,*generation),1);}
    }
    pub(crate) fn dequeued(&mut self,event:&EventKind) {
        self.tracked=self.tracked.saturating_sub(1);
        if let EventKind::Wake {player,generation}=event && self.holds(*player,*generation) {self.shift((*player,*generation),-1);}
    }
    pub(crate) fn untrack(&mut self,events:usize) {self.tracked=self.tracked.saturating_sub(events);}
    pub(crate) fn holds(&self,player:PlayerId,generation:u32)->bool {self.count((player,generation))>0}
    fn count(&self,key:(PlayerId,u32))->i64 {i64::from(self.settled.get(&key).copied().unwrap_or(0))+i64::from(self.recent.get(&key).copied().unwrap_or(0))}
    fn shift(&mut self,key:(PlayerId,u32),by:i32) {
        let entry=self.recent.entry(key).or_insert(0);*entry+=by;
        if *entry==0 {self.recent.remove(&key);}
    }
    /// Folds this world's own changes into the part its company copies share.
    pub(crate) fn settle(&mut self) {
        if self.recent.is_empty() {return;}
        let settled=&mut *self.settled;
        for (key,by) in std::mem::take(&mut self.recent) {
            let count=i64::from(settled.get(&key).copied().unwrap_or(0))+i64::from(by);
            if count==0 {settled.remove(&key);} else {settled.insert(key,u32::try_from(count).expect("a queued wake count is positive"));}
        }
    }
    pub(crate) fn backing(&self)->u64 {crate::memory::tree_backing(&self.recent)+u64::try_from(size_of::<BTreeMap<(PlayerId,u32),u32>>()+2*size_of::<usize>()).expect("header fits")}
}
