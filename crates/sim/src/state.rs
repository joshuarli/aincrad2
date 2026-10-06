//! Persistent entities and the ordered scheduler's payloads.

use std::collections::BTreeMap;
use a2_base::ids::*;
use a2_base::{Permille, SimTime};
use a2_protocol::{Action, Failure, Policy, Proposal, Turn};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Controller { Heuristic, External(u16) }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Life { Alive, Dead { at: SimTime, event: EventId } }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Body { pub level:u8, pub xp:u32, pub hp:u32, pub hp_max:u32, pub fatigue:u16, pub location:LocationId }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Activity { pub id:EpisodeId, pub action:Action, pub started:SimTime, pub ends:SimTime, pub attribution:EpisodeAttribution,
    /// The expedition its doer was out on when it began.
    pub expedition:Option<ExpeditionId> }
// These flags deduplicate passive injury measurements for each participant's episode.
// Cause references preserve the claims used at action start after beliefs are corrected.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct EpisodeAttribution { pub known:bool, pub injured:bool, pub harm:Option<EventId>, pub wrong_belief_causes:Vec<EventId> }
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct MisinformationMetrics { pub injured_episodes:u32, pub attributed_harms:u32, pub unknown_episodes:u32 }
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct DriftWeek { pub changes:[i16;7], pub above_threshold:bool }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct KnowledgeSales { pub week:u32, pub count:u32 }
pub(crate) fn calendar_week(time:SimTime)->u32 {u32::try_from(a2_base::fixed::mul_div(i64::from(time.day()),1,7)).expect("calendar week fits")}
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct EncounterCounts { pub attempts:u32, pub deaths:u32 }
// These passive counters use encounter-start state and never feed decisions or combat.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct CombatMetrics {
    pub bands:BTreeMap<(i32,u16),EncounterCounts>,
    pub wins_by_level:BTreeMap<u8,u32>,
    pub injuries:InjuryCounts,
    /// People who left a fight that was still going, and people who went down in one and lived.
    pub flights:u32, pub rescues:u32,
    /// How people fared by the doctrine they fought by and by the family of the weapon in
    /// hand, each keyed by its index in the battle pack, and how those who went in afraid did.
    pub styles:BTreeMap<u16,StyleCounts>, pub families:BTreeMap<u8,StyleCounts>, pub afraid:StyleCounts,
}
/// Fights people entered, and of those the ones they died in, left while the fight was
/// still going, and were on the field for at the winning of.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct StyleCounts { pub entered:u32, pub deaths:u32, pub flights:u32, pub wins:u32 }
// Injuries the living carried out of encounters, by what they cost: a wound that never
// mends, one that keeps a person from full use of a part for days, and the rest.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct InjuryCounts { pub permanent:u32, pub serious:u32, pub light:u32 }
/// A condition a person holds now, and the minute it runs out. The scheduler carries an
/// end event for exactly this `until`; an end that names another minute is stale.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ActiveCondition { pub kind:ConditionId, pub grade:u8, pub until:SimTime }
/// How far a habit has hold of someone, 0..=1000, and the day they last gave in to it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct HabitState { pub kind:HabitId, pub level:u16, pub last_use_day:u32 }
/// Structural bounds on what one person holds: a condition in each of the seven slots and
/// three outside any slot; four habits.
pub const MAX_CONDITIONS:usize=10;
pub const MAX_UNSLOTTED_CONDITIONS:usize=3;
pub const MAX_HABITS:usize=4;
/// The most kinds of stack anyone holds, whatever their pack: a bound on what is kept, not a rule.
pub const MAX_STACK_KINDS:i64=48;
/// The most beliefs anyone holds, whatever the pack's limit and the person's memory.
pub const MAX_BELIEFS:i64=256;
/// How a person stood the first time they were asked what to do on one of their days:
/// the level they were, what was in their purse and what they were carrying through it.
/// A day spent wholly inside one long activity leaves no mark.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct DayMark { pub day:u16, pub level:u8,
    /// Which of the states below held: the first four as the day began, the last at any hour of it.
    pub held:u8, pub wallet:u32 }
impl DayMark {
    /// A home of their own.
    pub const HOUSED:u8=1;
    /// A wound that takes setting or never mends.
    pub const WOUNDED:u8=1<<1;
    /// A wound gone bad.
    pub const INFECTED:u8=1<<2;
    /// A nerve broken and not yet mended.
    pub const STRAINED:u8=1<<3;
    /// Drunk at some hour of the day.
    pub const DRUNK:u8=1<<4;
    pub fn holds(&self,state:u8)->bool {self.held&state!=0}
}
/// How many day marks a life makes room for at a time: marks are kept for the whole run,
/// and doubling would leave up to half of a long life's allocation empty.
pub(crate) const DAY_MARK_STEP:usize=32;
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Player {
    pub id:PlayerId, pub name:NameId, pub controller:Controller, pub life:Life,
    pub body:Body, pub activity:Option<Activity>, pub wake_gen:u32,
    pub party:Option<PartyId>, pub raid:Option<RaidId>,
    /// The expedition they are out on: none for someone standing in a safe place.
    pub expedition:Option<ExpeditionId>, pub wallet:u32,
    pub policy:Policy, pub inventory:BTreeMap<ItemKindId,u16>, pub unique_items:Vec<ItemId>,
    pub weapon:Option<ItemId>, pub armor:Option<ItemId>, pub slots:[Option<SkillId>;3],
    pub proficiency:BTreeMap<SkillId,Permille>, pub traits:BTreeMap<TraitId,Permille>,
    pub base_traits:BTreeMap<TraitId,Permille>, pub trait_drift:BTreeMap<TraitId,a2_base::Signed>, pub pending_drift:BTreeMap<TraitId,i16>,
    pub drift_week:BTreeMap<TraitId,DriftWeek>, pub drift_week_day:u32, pub wealth_loss_active:bool,
    pub knowledge_sales:KnowledgeSales,
    pub beliefs:Vec<Belief>, pub relations:Vec<Relationship>, pub commitments:Vec<CommitmentId>,
    pub inbox:Vec<MessageId>, pub quests:Vec<QuestId>, pub completed_quests:Vec<QuestId>,
    /// Where they have stood and the ways they have seen: kept for good, and no belief.
    pub map:crate::map::Map,
    pub explored_locations:Vec<LocationId>, pub rewarded_discoveries:Vec<LocationId>, pub failures:Vec<Failure>, pub last_inn:Option<SimTime>,
    pub episode_damage:u32, pub episode_remedies:u16,
    pub injuries:Vec<crate::bridge::Wounding>, pub stress:u16, pub build:a2_battle::Build,
    pub mind:a2_protocol::MindStatus, pub last_outcome:Option<a2_protocol::ActionOutcome>,
    pub cognition:crate::cognition_metrics::CognitionMetrics,
    pub wealth_history:[u32;7], pub last_review_day:u32,
    /// In the order they were taken on; a replacement takes the place of what it replaced.
    pub conditions:Vec<ActiveCondition>,
    /// Ascending by kind.
    pub habits:Vec<HabitState>,
    pub sheet:crate::sheet::Sheet,
    pub making:crate::life::Making, pub larder:crate::life::Larder, pub home:crate::life::Home, pub leisure:crate::life::Leisure, pub apothecary:crate::life::Apothecary, pub medicine:crate::life::Medicine,
    /// One mark for each day they were asked what to do on, ascending by day.
    pub days:Vec<DayMark>,
}
impl Player { pub fn is_alive(&self)->bool { self.life==Life::Alive } }
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub struct FactKey { pub kind:FactKindId, pub a:u32, pub b:u32 }
impl From<&a2_protocol::FactRef> for FactKey { fn from(f:&a2_protocol::FactRef)->Self { Self {kind:f.kind,a:f.a,b:f.b} } }
impl From<FactKey> for a2_protocol::FactRef { fn from(f:FactKey)->Self { Self {kind:f.kind,a:f.a,b:f.b} } }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Source { Observed, Told(PlayerId), Book(ItemId) }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Belief { pub key:FactKey, pub value:i32, pub confidence:Permille, pub source:Source, pub hops:u8, pub learned:SimTime, pub contested:bool }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Memory { pub kind:MemoryKindId, pub event:EventId, pub day:u32, pub magnitude:i16, pub commitment:Option<CommitmentId> }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Relationship { pub to:PlayerId, pub familiarity:Permille, pub trust:a2_base::Signed, pub affinity:a2_base::Signed, pub respect:Permille, pub friend:bool, pub last_contact:u32, pub memories:Vec<Memory>,
    /// What is known of them as a person in the world, by seeing them and by hearing of
    /// them: where they were last seen and when, that they are dead, and what they do.
    /// It is kept only as long as the relationship is.
    pub seen:Option<a2_protocol::Sighting>, pub dead:bool, pub occupation:Option<CareerId> }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ItemOwner { Player(PlayerId), Location(LocationId), Destroyed,
    /// Standing in a dwelling as one of its furnishings.
    Dwelling(DwellingId) }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ItemInstance { pub id:ItemId, pub kind:ItemKindId, pub owner:ItemOwner, pub plus:u8, pub durability:u16, pub created:SimTime, pub maker:Option<PlayerId>, pub owners:Vec<PlayerId>, pub upgrades:Vec<(SimTime,PlayerId,u8,bool)>, pub kills:u32, pub facts:Vec<Belief>, pub author:Option<PlayerId>, pub mended:Option<Mend>,
    /// For something that fell in a fight: who did most to win it, and from what.
    pub won:Option<(PlayerId,MonsterId)>,
    /// How good this one is, 1..=5; 0 for a thing that has no grade.
    pub grade:u8 }
/// The last mending of a piece and how many it has had: who did it (`None` for a shop) and
/// how whole it left the piece, permille of full durability.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Mend { pub time:SimTime, pub by:Option<PlayerId>, pub quality:u16, pub count:u16 }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Party { pub id:PartyId, pub leader:PlayerId, pub members:Vec<PlayerId>, pub pending_members:Vec<PlayerId>, pub active:bool, pub suspended:bool, pub hunts:u32, pub loot_cursor:u32 }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Raid { pub id:RaidId, pub leader:PlayerId, pub members:Vec<PlayerId>, pub active:bool, pub loot_cursor:u32, pub boss:BossId, pub prepared:Vec<(u16,i32,Permille)> }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Duty { BePresent, Give(a2_protocol::Bundle),
    /// Make what the recipe makes, on `item` where it works on one.
    Make { recipe:RecipeId, item:Option<ItemId> },
    /// Hand over what was made to order. Once it is made this becomes the handing over of that thing.
    Deliver,
    ReturnItem(ItemId), Pay(u32) }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum BreakReason { NoShow, GoodsUnavailable, InsufficientCol, LeftEarly }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum OStatus { Pending, Met, Broken(BreakReason), Withdrawn, Void }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Obligation { pub who:PlayerId, pub duty:Duty, pub status:OStatus }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum CPhase { Proposed, Refused, Expired, Open, Closed }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Commitment { pub id:CommitmentId, pub created:SimTime, pub created_by:PlayerId, pub recipient:PlayerId, pub proposal:Proposal, pub window:a2_protocol::Window, pub location:Option<LocationId>, pub obligations:Vec<Obligation>, pub phase:CPhase, pub via:Option<StoryletId> }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Message { pub id:MessageId, pub from:PlayerId, pub to:PlayerId, pub created:SimTime, pub commitment:CommitmentId, pub read:bool,
    /// How well it was put: the sender's persuasion when it was sent.
    pub appeal:i8 }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct LocationState { pub pool:u16, pub replenished:SimTime, pub discovered:bool }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct BossState { pub hp:u32, pub phase:u16, pub engaged_by:Option<PlayerId>, pub attempts:u32,
    /// When it fell and by whose blow. A fallen boss stays fallen: it is not fought again and never recovers.
    pub fallen:Option<(SimTime,PlayerId)> }
/// When something first happened, and who did it; nobody, for what was so from the start.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Opening { pub at:SimTime, pub by:Option<PlayerId> }
/// A built floor as the run has it: when the way up to it opened, and when someone first
/// stood on it. The floor people start on is open and reached from the first minute.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct FloorState { pub opened:Option<Opening>, pub reached:Option<Opening> }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum EventKind { Wake {player:PlayerId,generation:u32}, CommitmentWindowOpen {id:CommitmentId}, CommitmentDeadline {id:CommitmentId}, TavernSession {location:LocationId,slot:u8}, BossReset {boss:BossId}, DayStart,
    /// A condition taken on to last until `until` has run its time.
    ConditionEnd {player:PlayerId,condition:ConditionId,until:SimTime} }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum EndReason { FloorCleared {boss:BossId}, AllDead, Stalled }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct InputRecord { pub time:SimTime, pub seq:u64, pub player:PlayerId, pub attempt:u8, pub turn:Turn }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct PendingDecision { pub player:PlayerId, pub seq:u64, pub attempt:u8 }
/// One choice someone made in a fight of the episode now ending, in the order it was
/// made. The fight is resolved again from its start each time a choice is added, so the
/// choices are the whole of what has to be kept.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct BattleInput { pub episode:EpisodeId, pub index:u16, pub actor:u16, pub intent:a2_battle::ActionIntent }
/// A fight that cannot go on until `player` chooses: which fight, who they are in it, and
/// exactly what they could see and do when it stopped.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct PendingBattle { pub player:PlayerId, pub episode:EpisodeId, pub index:u16, pub actor:u16, pub view:Box<a2_battle::CombatView>,
    /// The people in the fight, in the order of their ids in it. Earlier fights of the same
    /// episode may already have cost the group someone, so this is not read from the group.
    pub party:Vec<PlayerId> }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct PropagationRecord { pub time:SimTime, pub learner:PlayerId, pub key:FactKey, pub value:i32, pub confidence:Permille, pub source:Source, pub hops:u8 }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ChronicleEvent { pub id:EventId, pub time:SimTime, pub kind:ChronicleKindId, pub actors:Vec<PlayerId>, pub location:LocationId, pub reasons:Vec<a2_protocol::Reason>, pub item:Option<ItemId>, pub commitment:Option<CommitmentId>, pub fact:Option<FactKey>, pub value:i32, pub second:Option<i32>,
    /// The expedition it happened on: the one its first actor who was out on any was out on.
    pub expedition:Option<ExpeditionId> }
/// A fight target needs one event domain even though monster and boss IDs each start at zero.
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub(crate) enum Combatant { Monster(MonsterId), Boss(BossId) }
/// The cause stored on a death receipt, including the four noncombat ways a person can die.
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub(crate) enum DeathCause { Combatant(Combatant), Trap, Bleeding, Infection, #[allow(dead_code)] Unknown }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct StoryMatch { pub storylet:StoryletId, pub time:SimTime, pub actors:Vec<PlayerId>, pub event:EventId }

/// A belief a traced decision rested on, as it was held when the decision was made:
/// what was believed, what was then so where the pack can say, and how it had come to
/// be held (from whom or what, at how many removes, and when) where it still was.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct BeliefUsed {pub key:FactKey,pub value:i32,pub truth:Option<i32>,pub held:Option<(Source,u8,SimTime)>}
/// One traced decision. `recorded` is the chronicle's length when it began, so whatever
/// the person is recorded doing from there until their next decision came of this one;
/// `method` is what they were pursuing once it was made.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct DecisionRecord {pub time:SimTime,pub player:PlayerId,pub trace:crate::agent::DecisionTrace,pub turn:Turn,pub report:a2_protocol::TurnReport,pub recorded:u32,pub method:Option<MethodId>,pub beliefs:Vec<BeliefUsed>}
