//! Persistent entities and the ordered scheduler's payloads.

use std::collections::BTreeMap;
use a2_base::ids::*;
use a2_base::{Permille, SimTime};
use a2_protocol::{Action, Failure, Policy, Proposal, Turn};
use serde::ser::SerializeSeq;
use serde::{Deserialize, Serialize};
pub use a2_model::state::*;
use a2_model::pages::{Dormant,Page,Pages};
pub use crate::fighting::FightingCarry;
pub use crate::social::{CommitmentHistory, CommitmentStore, Standing};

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
    pub tempo: crate::bridge::TempoMetrics,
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
/// Structural bounds on what one person holds: a condition in each of the seven slots and
/// three outside any slot; four habits.
pub const MAX_CONDITIONS:usize=10;
pub const MAX_UNSLOTTED_CONDITIONS:usize=3;
pub const MAX_HABITS:usize=4;
/// The most kinds of stack anyone holds, whatever their pack: a bound on what is kept, not a rule.
pub const MAX_STACK_KINDS:i64=48;
/// The most beliefs anyone holds, whatever the pack's limit and the person's memory.
pub const MAX_BELIEFS:i64=768;
/// How a person stood the first time they were asked what to do on one of their days:
/// the level they were, what was in their purse and what they were carrying through it.
/// A day spent wholly inside one long activity leaves no mark.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct DayMark { pub day:u16, pub level:u8,
    /// Which of the states below held: the first four as the day began, the last at any hour of it.
    pub held:u8, pub wallet:u32 }
/// Fame held by living observers at the end of a calendar day. The final entry
/// is the current minute's value until the clock crosses into the next day.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct FameDay {pub day:u32,pub fame:u64}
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
    pub id:PlayerId, pub name:NameId, pub gender:a2_base::Gender, pub controller:Controller, pub life:Life,
    pub body:Body, pub activity:Option<Activity>, pub wake_gen:u32,
    pub group:Option<crate::guilds::Membership>,
    pub party:Option<PartyId>, pub raid:Option<RaidId>, pub settling:crate::settling::Settling,
    /// The expedition they are out on: none for someone standing in a safe place.
    pub expedition:Option<ExpeditionId>, pub wallet:u32,
    pub policy:Policy, pub inventory:BTreeMap<ItemKindId,u16>, pub unique_items:Vec<ItemId>,
    pub weapon:Option<ItemId>, pub armor:a2_base::ArmorLoadout, pub slots:[Option<SkillId>;3],
    pub proficiency:BTreeMap<SkillId,Permille>, pub traits:BTreeMap<TraitId,Permille>,
    pub base_traits:BTreeMap<TraitId,Permille>, pub trait_drift:BTreeMap<TraitId,a2_base::Signed>, pub pending_drift:BTreeMap<TraitId,i16>,
    pub drift_week:BTreeMap<TraitId,DriftWeek>, pub drift_week_day:u32, pub wealth_loss_active:bool,
    pub knowledge_sales:KnowledgeSales,
    pub renown:crate::renown::Renown,
    pub romance:crate::relationships::Romance,
    pub beliefs:Dormant<Vec<Belief>>,
    /// The particular acts they hold of people, in key order.
    pub incidents:Dormant<a2_model::incident::IncidentStore>,
    /// What those incidents add up to, kept as they were last read: ascending by whom each
    /// impression is of and then by impression. It is read again whenever the incidents or the day change.
    pub impressions:Vec<a2_protocol::Impression>,
    pub relations:Dormant<Vec<Relationship>>, pub standing:Standing, pub quests:Vec<QuestId>, pub completed_quests:Vec<QuestId>,
    /// Where they have stood and the ways they have seen: kept for good, and no belief.
    pub map:Dormant<crate::map::Map>,
    pub explored_locations:Vec<LocationId>, pub rewarded_discoveries:Vec<LocationId>, pub failures:Vec<Failure>, pub last_inn:Option<SimTime>,
    pub episode_damage:u32, pub episode_remedies:u16,
    pub whimsy:a2_model::whimsy::Whimsy,
    pub fighting:FightingCarry, pub nerve:crate::life::leisure::Nerve,
    pub mind:crate::mind::Mind, pub last_outcome:Option<a2_protocol::ActionOutcome>,
    pub cognition:crate::cognition_metrics::CognitionMetrics,
    pub wealth_history:[u32;7], pub last_review_day:u32,
    /// In the order they were taken on; a replacement takes the place of what it replaced.
    pub conditions:Vec<ActiveCondition>,
    /// Ascending by kind.
    pub habits:Vec<HabitState>,
    pub sheet:crate::sheet::Sheet,
    pub making:crate::life::Making, pub larder:crate::life::Larder, pub home:crate::life::Home, pub apothecary:crate::life::Apothecary, pub medicine:crate::life::Medicine,
    /// The counter they keep: a house, a stall or a bar.
    pub counter:Option<crate::life::Counter>,
    /// One mark for each day they were asked what to do on, ascending by day.
    pub days:Vec<DayMark>,
}
impl Player { pub fn is_alive(&self)->bool { self.life==Life::Alive } }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Party { pub id:PartyId, pub leader:PlayerId, pub members:Vec<PlayerId>, pub pending_members:Vec<PlayerId>, pub active:bool, pub suspended:bool, pub hunts:u32, pub loot_cursor:u32 }
/// A march on a boss. `muster` is the chronicle event of its forming; only a raid assembled outside the
/// muster (a hand-built world) has none.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Raid { pub id:RaidId, pub leader:PlayerId, pub members:Vec<PlayerId>, pub active:bool, pub muster:Option<EventId>, pub loot_cursor:u32, pub boss:BossId }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Duty { GuildBacking {group:GroupId,challenger:PlayerId}, GuildPact {group:GroupId}, Membership(GroupId), Dues {group:GroupId,amount:u32}, BePresent, Give(a2_protocol::Bundle),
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
pub struct Commitment { pub id:CommitmentId, pub created:SimTime, pub created_by:PlayerId, pub recipient:PlayerId, pub proposal:Proposal, pub window:a2_protocol::Window, pub location:Option<LocationId>, pub obligations:Vec<Obligation>, pub phase:CPhase, pub via:Option<StoryletId>,
    /// The earliest recorded receipt for this promise, by time then event ID.
    /// It is absent until recording the promise, and checked against history on load.
    pub receipt:Option<EventId> }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Message { pub id:MessageId, pub from:PlayerId, pub to:PlayerId, pub created:SimTime, pub commitment:CommitmentId, pub read:bool,
    /// How well it was put: the sender's persuasion when it was sent.
    pub appeal:i8 }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct LocationState { pub pool:u16, pub replenished:SimTime, pub discovered:bool }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct BossState {pub life:a2_battle::LifeState,pub blood:Option<i32>,pub stabilized_ticks:u32,pub contribution:Vec<(PlayerId,u32)>,pub origins:Vec<crate::bridge::WoundOrigin>,pub next_injury:u32,pub injured_at:SimTime,pub guards:Vec<a2_battle::CombatantSetup>,pub killer:Option<PlayerId>,pub equipment_kept:bool,pub injuries:Vec<a2_battle::Injury>,pub gear:Vec<a2_battle::Equipped>,pub extracted:Vec<a2_battle::PartId>, pub hp:u32, pub phase:u16, pub engaged_by:Option<PlayerId>, pub attempts:u32,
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
pub enum EventKind { GuildMeal {day:u32}, GuildMeetingDeadline {group:GroupId,until:SimTime}, Wake {player:PlayerId,generation:u32}, CommitmentWindowOpen {id:CommitmentId}, CommitmentDeadline {id:CommitmentId}, TavernSession {location:LocationId,slot:u8}, BossReset {boss:BossId}, DayStart,
    /// A condition taken on to last until `until` has run its time.
    ConditionEnd {player:PlayerId,condition:ConditionId,until:SimTime},
    /// The cook-offs of a feast day are judged and its feast shared.
    CookOffJudged {day:u32} }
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
/// Every tracked learning keeps its typed fact and provenance. Flattening their
/// backing shares alignment padding while serialization retains the field order.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(from="PropagationFields",into="PropagationFields")]
pub struct PropagationRecord {
    pub time:SimTime, pub learner:PlayerId, pub value:i32, pub confidence:Permille, pub hops:u8,
    kind:FactKindId, a:u32, b:u32, source_kind:PropagationSourceKind, source_id:u32,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[repr(u8)]
enum PropagationSourceKind {Observed,Told,Book,Registry}
impl PropagationRecord {
    pub fn new(time:SimTime,learner:PlayerId,key:FactKey,value:i32,confidence:Permille,source:Source,hops:u8)->Self {
        let (source_kind,source_id)=match source {
            Source::Observed=>(PropagationSourceKind::Observed,0),
            Source::Told(player)=>(PropagationSourceKind::Told,player.0),
            Source::Book(item)=>(PropagationSourceKind::Book,item.0),
            Source::Registry(location)=>(PropagationSourceKind::Registry,u32::from(location.0)),
        };
        Self {time,learner,value,confidence,hops,kind:key.kind,a:key.a,b:key.b,source_kind,source_id}
    }
    pub fn key(&self)->FactKey {FactKey {kind:self.kind,a:self.a,b:self.b}}
    pub fn source(&self)->Source {
        match self.source_kind {
            PropagationSourceKind::Observed=>Source::Observed,
            PropagationSourceKind::Told=>Source::Told(PlayerId(self.source_id)),
            PropagationSourceKind::Book=>Source::Book(ItemId(self.source_id)),
            PropagationSourceKind::Registry=>Source::Registry(LocationId(u16::try_from(self.source_id).expect("registry source was constructed from a location ID"))),
        }
    }
}
const PROPAGATION_CHUNK_RECORDS:usize=4096;
const PROPAGATION_COMPRESSION_LEVEL:i32=1;

#[derive(Clone)]
struct PropagationChunk {records:usize,decoded_bytes:usize,compressed:bool,bytes:Page}

#[derive(Clone,Default)]
pub struct PropagationHistory {chunks:std::sync::Arc<Vec<PropagationChunk>>,pending:Vec<PropagationRecord>,len:usize,pages:Pages}

impl std::fmt::Debug for PropagationHistory {
    fn fmt(&self,formatter:&mut std::fmt::Formatter<'_>)->std::fmt::Result {
        formatter.debug_struct("PropagationHistory").field("len",&self.len).field("chunks",&self.chunks.len()).field("pending",&self.pending.len()).finish()
    }
}

impl PartialEq for PropagationHistory {
    fn eq(&self,other:&Self)->bool {self.len==other.len&&self.iter().eq(other.iter())}
}
impl Eq for PropagationHistory {}

impl PropagationHistory {
    pub fn len(&self)->usize {self.len}
    pub fn is_empty(&self)->bool {self.len==0}
    pub fn clear(&mut self) {*self=Self::default();}
    /// Keeps the closed stretches, those there are and those to come, in `pages`.
    pub fn keep_in(&mut self,pages:&Pages) {
        self.pages=pages.clone();
        for chunk in std::sync::Arc::make_mut(&mut self.chunks) {chunk.bytes.put_away(pages);}
    }
    fn unsealed(&self)->PropagationTail<'_> {self.pending.iter()}
    pub fn push(&mut self,record:PropagationRecord) {
        if self.pending.capacity()==0 {self.pending.reserve_exact(PROPAGATION_CHUNK_RECORDS);}
        self.pending.push(record);
        self.len=self.len.checked_add(1).expect("propagation length fits usize");
        if self.pending.len()==PROPAGATION_CHUNK_RECORDS {self.seal_pending();}
    }
    pub fn get(&self,index:usize)->Option<PropagationRecord> {
        if index>=self.len {return None;}
        self.reader().get(index).cloned()
    }
    pub fn rposition_before(&self,end:usize,mut matches:impl FnMut(&PropagationRecord)->bool)->Option<usize> {
        if end>self.len {return None;}
        let chunked=self.chunks.len().checked_mul(PROPAGATION_CHUNK_RECORDS).expect("propagation length fits usize");
        let pending=end.saturating_sub(chunked);
        if let Some(offset)=self.pending[..pending].iter().rposition(&mut matches) {return Some(chunked+offset);}
        let full=end.min(chunked)/PROPAGATION_CHUNK_RECORDS;
        let partial=end.min(chunked)%PROPAGATION_CHUNK_RECORDS;
        if partial>0 {
            let records=self.chunks[full].decode();
            if let Some(offset)=records[..partial].iter().rposition(&mut matches) {return Some(full*PROPAGATION_CHUNK_RECORDS+offset);}
        }
        self.chunks[..full].iter().enumerate().rev().find_map(|(chunk,stored)|stored.decode().iter().rposition(&mut matches).map(|offset|chunk*PROPAGATION_CHUNK_RECORDS+offset))
    }
    pub fn reader(&self)->PropagationReader<'_> {PropagationReader {history:self,cached:None}}
    pub fn iter(&self)->PropagationIter<'_> {
        PropagationIter {chunks:self.chunks.iter(),pending:Vec::new().into_iter().skip(0),tail:self.unsealed().skip(0),remaining:self.len}
    }
    pub fn iter_from(&self,start:usize)->Option<PropagationIter<'_>> {        if start>self.len {return None;}
        let chunked=self.chunks.len().checked_mul(PROPAGATION_CHUNK_RECORDS).expect("propagation length fits usize");
        if start<chunked {
            let chunk=start/PROPAGATION_CHUNK_RECORDS;
            let offset=start%PROPAGATION_CHUNK_RECORDS;
            Some(PropagationIter {chunks:self.chunks[chunk+1..].iter(),pending:self.chunks[chunk].decode().into_iter().skip(offset),tail:self.unsealed().skip(0),remaining:self.len-start})
        } else {
            Some(PropagationIter {chunks:self.chunks[self.chunks.len()..].iter(),pending:Vec::new().into_iter().skip(0),tail:self.unsealed().skip(start-chunked),remaining:self.len-start})
        }
    }
    pub fn iter_rev(&self)->PropagationIterRev<'_> {
        PropagationIterRev {chunks:self.chunks.iter().rev(),pending:Vec::new().into_iter().rev(),tail:self.unsealed().rev(),remaining:self.len}
    }
    pub fn prefix_eq(&self,other:&Self,len:usize)->bool {
        len<=self.len&&len<=other.len&&self.iter().take(len).eq(other.iter().take(len))
    }
    pub fn prefix(&self,len:usize)->Option<Self> {
        if len>self.len {return None;}
        let full=(len/PROPAGATION_CHUNK_RECORDS).min(self.chunks.len());
        let shared=full*PROPAGATION_CHUNK_RECORDS;
        let mut prefix=Self {chunks:std::sync::Arc::new(self.chunks[..full].to_vec()),pending:Vec::new(),len:shared,pages:self.pages.clone()};
        for record in self.iter_from(shared)?.take(len-shared) {prefix.push(record);}
        Some(prefix)
    }
    /// How many records the bytes `Serialize` wrote of a history say it holds, from the start of them, and where the first is.
    pub fn stored_len(start:&[u8])->Result<(u64,usize),String> {
        postcard::take_from_bytes(start).map(|(count,rest)|(count,start.len()-rest.len())).map_err(|error|format!("a stored propagation count: {error}"))
    }
    /// Reads the first `len` records of a history from the bytes `Serialize` wrote of it, and hands those records' bytes on in
    /// order. The rest is not read.
    pub fn read_prefix(stored:impl std::io::Read,len:usize,mut bytes_of:impl FnMut(&[u8]))->Result<Self,String> {
        use std::io::Read;
        const BLOCK:u64=1<<20;
        // A record is ten variable-length integers of at most five bytes, a flag and two bytes.
        const RECORD_BOUND:usize=64;
        let decoding=|error:postcard::Error|format!("a stored propagation record: {error}");
        let (mut stored,mut buffer,mut at)=(stored,Vec::new(),0usize);
        let mut fill=|buffer:&mut Vec<u8>,at:&mut usize,wanted:usize|->Result<(),String> {
            if buffer.len()-*at>=wanted {return Ok(());}
            buffer.drain(..*at);*at=0;
            while buffer.len()<wanted {
                if stored.by_ref().take(BLOCK).read_to_end(buffer).map_err(|error|format!("reading stored propagation: {error}"))?==0 {break;}
            }
            Ok(())
        };
        fill(&mut buffer,&mut at,RECORD_BOUND)?;
        let count;(count,at)=Self::stored_len(&buffer)?;
        if u64::try_from(len).expect("length fits")>count {return Err(format!("a stored propagation history of {count} records has no first {len}"));}
        let mut history=Self::default();
        while history.len<len {
            let records=(len-history.len).min(PROPAGATION_CHUNK_RECORDS);
            fill(&mut buffer,&mut at,records*RECORD_BOUND)?;
            let start=at;let mut decoded=Vec::with_capacity(PROPAGATION_CHUNK_RECORDS);
            for _ in 0..records {
                let (record,rest)=postcard::take_from_bytes::<PropagationRecord>(&buffer[at..]).map_err(decoding)?;at=buffer.len()-rest.len();
                decoded.push(record);
            }
            bytes_of(&buffer[start..at]);
            history.pending=decoded;history.len+=records;
            if records==PROPAGATION_CHUNK_RECORDS {history.seal_pending();}
        }
        Ok(history)
    }
    pub fn allocation_bytes(&self)->u64 {
        let records=self.pending.capacity().checked_mul(std::mem::size_of::<PropagationRecord>()).expect("propagation allocation fits");
        let chunks=self.chunks.capacity().checked_mul(std::mem::size_of::<PropagationChunk>()).expect("propagation allocation fits");
        let compressed=self.chunks.iter().map(|chunk|chunk.bytes.resident()).sum::<usize>();
        let shared=std::mem::size_of::<[usize;2]>()+std::mem::size_of::<Vec<PropagationChunk>>();
        u64::try_from(records.checked_add(chunks).and_then(|bytes|bytes.checked_add(compressed)).and_then(|bytes|bytes.checked_add(shared)).expect("propagation allocation fits")).expect("propagation allocation fits")
    }
    fn seal_pending(&mut self) {
        if self.pending.is_empty() {return;}
        let pending=std::mem::take(&mut self.pending);
        std::sync::Arc::make_mut(&mut self.chunks).push(PropagationChunk::of(&pending,&self.pages));
    }
}

pub struct PropagationReader<'a> {history:&'a PropagationHistory,cached:Option<(usize,Vec<PropagationRecord>)>}
impl PropagationReader<'_> {
    pub fn get(&mut self,index:usize)->Option<&PropagationRecord> {
        if index>=self.history.len {return None;}
        let chunked=self.history.chunks.len().checked_mul(PROPAGATION_CHUNK_RECORDS).expect("propagation length fits usize");
        if index>=chunked {return self.history.pending.get(index-chunked);}
        let chunk=index/PROPAGATION_CHUNK_RECORDS;
        if self.cached.as_ref().is_none_or(|(cached,_)|*cached!=chunk) {self.cached=Some((chunk,self.history.chunks[chunk].decode()));}
        self.cached.as_ref().and_then(|(_,records)|records.get(index%PROPAGATION_CHUNK_RECORDS))
    }
}

impl FromIterator<PropagationRecord> for PropagationHistory {
    fn from_iter<T:IntoIterator<Item=PropagationRecord>>(records:T)->Self {
        let mut history=Self::default();
        for record in records {history.push(record);}
        history
    }
}

impl Serialize for PropagationHistory {
    fn serialize<S:serde::Serializer>(&self,serializer:S)->Result<S::Ok,S::Error> {
        if a2_base::ids::events_held_walk() {return serializer.collect_seq(std::iter::empty::<u8>());}
        let mut sequence=serializer.serialize_seq(Some(self.len))?;
        for record in self.iter() {sequence.serialize_element(&record)?;}
        sequence.end()
    }
}

impl<'de> Deserialize<'de> for PropagationHistory {
    fn deserialize<D:serde::Deserializer<'de>>(deserializer:D)->Result<Self,D::Error> {
        struct Records;
        impl<'de> serde::de::Visitor<'de> for Records {
            type Value=PropagationHistory;
            fn expecting(&self,formatter:&mut std::fmt::Formatter<'_>)->std::fmt::Result {formatter.write_str("an ordered propagation history")}
            fn visit_seq<A:serde::de::SeqAccess<'de>>(self,mut sequence:A)->Result<Self::Value,A::Error> {
                let mut history=PropagationHistory::default();
                while let Some(record)=sequence.next_element()? {history.push(record);}
                Ok(history)
            }
        }
        deserializer.deserialize_seq(Records)
    }
}

type PropagationTail<'a>=std::slice::Iter<'a,PropagationRecord>;

pub struct PropagationIter<'a> {chunks:std::slice::Iter<'a,PropagationChunk>,pending:std::iter::Skip<std::vec::IntoIter<PropagationRecord>>,tail:std::iter::Skip<PropagationTail<'a>>,remaining:usize}
impl Iterator for PropagationIter<'_> {
    type Item=PropagationRecord;
    fn next(&mut self)->Option<Self::Item> {
        if self.remaining==0 {return None;}
        loop {
            if let Some(record)=self.pending.next() {self.remaining-=1;return Some(record);}
            if let Some(chunk)=self.chunks.next() {self.pending=chunk.decode().into_iter().skip(0);continue;}
            self.remaining-=1;return self.tail.next().cloned();
        }
    }
    fn size_hint(&self)->(usize,Option<usize>) {(self.remaining,Some(self.remaining))}
}
impl ExactSizeIterator for PropagationIter<'_> {}

pub struct PropagationIterRev<'a> {chunks:std::iter::Rev<std::slice::Iter<'a,PropagationChunk>>,pending:std::iter::Rev<std::vec::IntoIter<PropagationRecord>>,tail:std::iter::Rev<PropagationTail<'a>>,remaining:usize}
impl Iterator for PropagationIterRev<'_> {
    type Item=PropagationRecord;
    fn next(&mut self)->Option<Self::Item> {
        if self.remaining==0 {return None;}
        loop {
            if let Some(record)=self.pending.next() {self.remaining-=1;return Some(record);}
            if let Some(record)=self.tail.next() {self.remaining-=1;return Some(record.clone());}
            if let Some(chunk)=self.chunks.next() {self.pending=chunk.decode().into_iter().rev();continue;}
            unreachable!("propagation iterator length matches its records")
        }
    }
    fn size_hint(&self)->(usize,Option<usize>) {(self.remaining,Some(self.remaining))}
}
impl ExactSizeIterator for PropagationIterRev<'_> {}

/// A chunk's records as columns, each like with like, with each time as minutes since the one before.
#[derive(Default,Serialize,Deserialize)]
struct PropagationColumns {time:Vec<i64>,learner:Vec<PlayerId>,kind:Vec<FactKindId>,a:Vec<u32>,b:Vec<u32>,value:Vec<i32>,confidence:Vec<Permille>,source:Vec<PropagationSourceKind>,source_id:Vec<u32>,hops:Vec<u8>}
impl PropagationChunk {
    fn of(records:&[PropagationRecord],pages:&Pages)->Self {
        let mut columns=PropagationColumns::default();let mut before=0;
        for record in records {
            let time=i64::from(record.time.0);columns.time.push(time-before);before=time;
            columns.learner.push(record.learner);columns.kind.push(record.kind);columns.a.push(record.a);columns.b.push(record.b);
            columns.value.push(record.value);columns.confidence.push(record.confidence);
            columns.source.push(record.source_kind);columns.source_id.push(record.source_id);columns.hops.push(record.hops);
        }
        let raw=postcard::to_allocvec(&columns).expect("propagation records serialize");
        let decoded_bytes=raw.len();
        let compressed=zstd::bulk::compress(&raw,PROPAGATION_COMPRESSION_LEVEL).expect("propagation records compress");
        let (bytes,compressed)=if compressed.len()<raw.len() {(compressed,true)} else {(raw,false)};
        Self {records:records.len(),decoded_bytes,compressed,bytes:Page::new(bytes,pages)}
    }
    fn decode(&self)->Vec<PropagationRecord> {
        let stored=self.bytes.bytes();
        let bytes=if self.compressed {zstd::bulk::decompress(&stored,self.decoded_bytes).expect("propagation chunk decompresses")} else {stored.into_owned()};
        assert_eq!(bytes.len(),self.decoded_bytes,"propagation chunk keeps its decoded byte count");
        let columns:PropagationColumns=postcard::from_bytes(&bytes).expect("propagation chunk decodes");
        assert_eq!(columns.time.len(),self.records,"propagation chunk keeps its record count");
        let mut time=0;
        (0..self.records).map(|at|{
            time+=columns.time[at];
            PropagationRecord {
                time:SimTime(u32::try_from(time).expect("a propagation time fits")),learner:columns.learner[at],value:columns.value[at],confidence:columns.confidence[at],hops:columns.hops[at],
                kind:columns.kind[at],a:columns.a[at],b:columns.b[at],source_kind:columns.source[at],source_id:columns.source_id[at],
            }
        }).collect()
    }
}

impl<'a> IntoIterator for &'a PropagationHistory {
    type Item=PropagationRecord;
    type IntoIter=PropagationIter<'a>;
    fn into_iter(self)->Self::IntoIter {self.iter()}
}
// The serialized fields keep the domain types, independent of their compact backing.
#[derive(Serialize, Deserialize)]
#[serde(rename="PropagationRecord")]
struct PropagationFields {time:SimTime,learner:PlayerId,key:FactKey,value:i32,confidence:Permille,source:Source,hops:u8}
impl From<PropagationFields> for PropagationRecord {
    fn from(fields:PropagationFields)->Self {Self::new(fields.time,fields.learner,fields.key,fields.value,fields.confidence,fields.source,fields.hops)}
}
impl From<PropagationRecord> for PropagationFields {
    fn from(record:PropagationRecord)->Self {Self {time:record.time,learner:record.learner,key:record.key(),value:record.value,confidence:record.confidence,source:record.source(),hops:record.hops}}
}
/// A fight target needs one event domain even though monster and boss IDs each start at zero.
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum Combatant { Monster(MonsterId), Boss(BossId) }
/// The cause stored on a death receipt, including the four noncombat ways a person can die.
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum DeathCause { Combatant(Combatant), Trap, Bleeding, Infection, #[allow(dead_code)] Unknown, Player(PlayerId) }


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

#[cfg(test)]
mod propagation_tests {
    use super::*;

    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct OriginalPropagationRecord {time:SimTime,learner:PlayerId,key:FactKey,value:i32,confidence:Permille,source:Source,hops:u8}

    fn originals()->Vec<OriginalPropagationRecord> {
        [Source::Observed,Source::Told(PlayerId(0)),Source::Told(PlayerId(u32::MAX)),Source::Book(ItemId(0)),Source::Book(ItemId(u32::MAX)),Source::Registry(LocationId(0)),Source::Registry(LocationId(u16::MAX))].into_iter().flat_map(|source| {
            [(0,0,0,0,0,i32::MIN,Permille::ZERO,0),(u32::MAX,u32::MAX,u16::MAX,u32::MAX,u32::MAX,i32::MAX,Permille::ONE,u8::MAX),(17,31,47,63,79,-97,Permille::new(531),7)].into_iter().map(move |(time,learner,kind,a,b,value,confidence,hops)|OriginalPropagationRecord {time:SimTime(time),learner:PlayerId(learner),key:FactKey {kind:FactKindId(kind),a,b},value,confidence,source:source.clone(),hops})
        }).collect()
    }
    fn records()->PropagationHistory {originals().into_iter().map(|record|PropagationRecord::new(record.time,record.learner,record.key,record.value,record.confidence,record.source,record.hops)).collect()}

    #[test]
    fn propagation_record_uses_32_bytes_without_heap_backing() {
        assert_eq!(std::mem::size_of::<PropagationRecord>(),32);
    }

    #[test]
    fn propagation_record_preserves_original_postcard_fields_and_order() {
        let records=records();
        let originals=originals();
        let bytes=postcard::to_allocvec(&originals).unwrap();
        assert_eq!(postcard::to_allocvec(&records).unwrap(),bytes);
        assert_eq!(postcard::from_bytes::<PropagationHistory>(&bytes).unwrap(),records);
        assert_eq!(postcard::from_bytes::<Vec<PropagationRecord>>(&bytes).unwrap(),records.iter().collect::<Vec<_>>());
        assert_eq!(postcard::from_bytes::<Vec<OriginalPropagationRecord>>(&postcard::to_allocvec(&records).unwrap()).unwrap(),originals);
    }

    #[test]
    fn propagation_history_keeps_its_records_across_chunk_boundaries() {
        let records:Vec<_>=(0..PROPAGATION_CHUNK_RECORDS*2+3).map(|index|PropagationRecord::new(SimTime(u32::try_from(index).unwrap()),PlayerId(0),FactKey {kind:FactKindId(1),a:0,b:0},2,Permille::ONE,Source::Observed,0)).collect();
        for length in [0,3,PROPAGATION_CHUNK_RECORDS-1,PROPAGATION_CHUNK_RECORDS+3] {
            let mut history:PropagationHistory=records[..length].iter().cloned().collect();
            for record in &records[length..] {history.push(record.clone());}
            assert_eq!(history.iter().collect::<Vec<_>>(),records);
            assert_eq!(history.prefix(length).unwrap().iter().collect::<Vec<_>>(),records[..length]);
            assert_eq!(history.iter_rev().collect::<Vec<_>>(),records.iter().rev().cloned().collect::<Vec<_>>());
            assert_eq!(postcard::to_allocvec(&history).unwrap(),postcard::to_allocvec(&records).unwrap());
            for end in [0,length,history.len()] {
                assert_eq!(history.rposition_before(end,|_|true),end.checked_sub(1));
                assert_eq!(history.iter_from(end).unwrap().collect::<Vec<_>>(),records[end..]);
            }
            let mut reader=history.reader();
            for (index,record) in records.iter().enumerate() {assert_eq!(reader.get(index),Some(record));}
        }
    }

    #[test]
    fn propagation_history_compresses_chunks_and_reads_in_both_orders() {
        let records:Vec<_>=(0..PROPAGATION_CHUNK_RECORDS+3).map(|index|PropagationRecord::new(SimTime(u32::try_from(index/8).unwrap()),PlayerId(u32::try_from(index%4).unwrap()),FactKey {kind:FactKindId(1),a:4,b:0},2,Permille::ONE,Source::Observed,0)).collect();
        let history:PropagationHistory=records.iter().cloned().collect();
        assert!(history.chunks[0].compressed);
        assert!(history.chunks[0].bytes.resident()<postcard::to_allocvec(&records[..PROPAGATION_CHUNK_RECORDS]).unwrap().len());
        assert_eq!(history.iter().collect::<Vec<_>>(),records);
        assert_eq!(history.iter_rev().collect::<Vec<_>>(),records.iter().rev().cloned().collect::<Vec<_>>());
        for start in [0,1,PROPAGATION_CHUNK_RECORDS-1,PROPAGATION_CHUNK_RECORDS,records.len()-1,records.len()] {assert_eq!(history.iter_from(start).unwrap().collect::<Vec<_>>(),records[start..]);}
        for len in [0,1,PROPAGATION_CHUNK_RECORDS-1,PROPAGATION_CHUNK_RECORDS,records.len()-1,records.len()] {
            let prefix=history.prefix(len).unwrap();
            assert_eq!(prefix.iter().collect::<Vec<_>>(),records[..len]);
            assert_eq!(prefix,records[..len].iter().cloned().collect::<PropagationHistory>());
            if len>=PROPAGATION_CHUNK_RECORDS {assert!(std::ptr::eq(prefix.chunks[0].bytes.bytes().as_ptr(),history.chunks[0].bytes.bytes().as_ptr()),"a prefix shares the sealed chunks it holds whole");}
        }
        assert!(history.prefix(records.len()+1).is_none());
        for at in [0,PROPAGATION_CHUNK_RECORDS-1,PROPAGATION_CHUNK_RECORDS,records.len()-1] {assert_eq!(history.get(at),records.get(at).cloned());}
        assert_eq!(history.get(records.len()),None);
        assert!(history.iter_from(records.len()+1).is_none());
        for end in [0,1,PROPAGATION_CHUNK_RECORDS,PROPAGATION_CHUNK_RECORDS+1,records.len()] {
            let expected=records[..end].iter().rposition(|record|record.learner==PlayerId(1));
            assert_eq!(history.rposition_before(end,|record|record.learner==PlayerId(1)),expected);
        }
        let mut reader=history.reader();
        for at in [records.len()-1,PROPAGATION_CHUNK_RECORDS,PROPAGATION_CHUNK_RECORDS-1,0] {assert_eq!(reader.get(at),records.get(at));}
    }

    #[test]
    fn propagation_records_survive_world_snapshot_without_changing_bytes() {
        let content=crate::tests::empty_content("propagation snapshot");let battle=a2_battle::BattlePack::default();
        let mut world=crate::World::new(&content,&battle,17);world.propagation=records();
        let bytes=world.snapshot();let restored=crate::World::restore(&content,&battle,&bytes).unwrap();
        assert_eq!(restored.propagation,world.propagation);
        assert_eq!(restored.snapshot(),bytes);
        assert_eq!(restored.hash(),world.hash());
    }
}

/// The people of a world, by id.
pub type PlayerTable = Vec<Player>;
