//! The plain state a view borrows: what a person believes, whom they know, what a thing
//! is and what the chronicle holds. The world owns these; a decision reads its own.
use a2_base::ids::*;
use a2_base::{Permille, SimTime};
use serde::{Deserialize, Serialize};

/// A condition a person holds now, and the minute it runs out. The scheduler carries an
/// end event for exactly this `until`; an end that names another minute is stale.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ActiveCondition { pub kind:ConditionId, pub grade:u8, pub until:SimTime }
/// How far a habit has hold of someone, 0..=1000, and the day they last gave in to it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct HabitState { pub kind:HabitId, pub level:u16, pub last_use_day:u32 }
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub struct FactKey { pub kind:FactKindId, pub a:u32, pub b:u32 }
impl From<&a2_protocol::FactRef> for FactKey { fn from(f:&a2_protocol::FactRef)->Self { Self {kind:f.kind,a:f.a,b:f.b} } }
impl From<FactKey> for a2_protocol::FactRef { fn from(f:FactKey)->Self { Self {kind:f.kind,a:f.a,b:f.b} } }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Source { Observed, Told(PlayerId), Book(ItemId), Registry(LocationId) }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Belief { pub origin:Option<a2_protocol::EvidenceId>, pub evidence:a2_protocol::EvidenceStatus, pub key:FactKey, pub value:i32, pub confidence:Permille, pub source:Source, pub hops:u8, pub learned:SimTime, pub contested:bool,
    /// The chronicle event at which the held value was taken in: the recorded learning of a fact
    /// kind the chronicle follows, otherwise the telling, talk or reading that delivered it, and
    /// nothing for what was simply seen. The simulation's bookkeeping for why a later act
    /// happened; like `origin` it never reaches a controller.
    pub learned_event:Option<EventId> }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Memory { pub kind:MemoryKindId, pub event:EventId, pub day:u32, pub magnitude:i16, pub commitment:Option<CommitmentId> }
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Relationship {
    /// Information, craft, care and promise reliability; integrity remains trust.
    pub reliability:[i16;4],pub routine_kept:u16,pub routine_broken:u16,
    /// Saturating same-side encounter count, retained with the personal tie; timing
    /// drills cap their benefit well before the counter can fill.
    pub fights:u16, pub to:PlayerId, pub familiarity:Permille, pub trust:a2_base::Signed, pub affinity:a2_base::Signed, pub respect:Permille, pub friend:bool, pub last_contact:u32, pub memories:Vec<Memory>,
    /// What is known of them as a person in the world, by seeing them and by hearing of
    /// them: where they were last seen and when, that they are dead, and what they do.
    /// It is kept only as long as the relationship is.
    pub seen:Option<a2_protocol::Sighting>, pub dead:bool, pub occupation:Option<CareerId>,
    /// What the holder takes them to know, ascending by what, never more than the pack's `presumed-limit`.
    pub presumed:Vec<a2_protocol::Presumed>,
    /// How they have answered the holder's proposals, as the holder saw each.
    pub answers:a2_protocol::Answers }
/// Where the tie with `to` stands among a person's relationships, which are held ascending
/// by whom each is with, one to a person.
#[inline]
pub fn tie(relations:&[Relationship],to:PlayerId)->Option<usize> {relations.binary_search_by_key(&to,|tie|tie.to).ok()}
/// Whether `to` is among a person's friends.
#[inline]
pub fn befriended(relations:&[Relationship],to:PlayerId)->bool {tie(relations,to).is_some_and(|at|relations[at].friend)}
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ItemOwner { Group(a2_base::ids::GroupId), Player(PlayerId), Location(LocationId), Destroyed,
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
/// Everything that happened, in order, indexed by event id. The events are all held; `as_slice` is the whole of them.
#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ChronicleLog(Vec<ChronicleEvent>);
impl ChronicleLog {
    pub fn new()->Self {Self(Vec::new())}
    pub fn len(&self)->usize {self.0.len()}
    pub fn is_empty(&self)->bool {self.0.is_empty()}
    pub fn capacity(&self)->usize {self.0.capacity()}
    pub fn reserve_exact(&mut self,additional:usize) {self.0.reserve_exact(additional);}
    pub fn push(&mut self,event:ChronicleEvent) {self.0.push(event);}
    pub fn get(&self,index:usize)->Option<&ChronicleEvent> {self.0.get(index)}
    pub fn last(&self)->Option<&ChronicleEvent> {self.0.last()}
    pub fn last_mut(&mut self)->Option<&mut ChronicleEvent> {self.0.last_mut()}
    pub fn iter(&self)->std::slice::Iter<'_,ChronicleEvent> {self.0.iter()}
    pub fn iter_mut(&mut self)->std::slice::IterMut<'_,ChronicleEvent> {self.0.iter_mut()}
    pub fn truncate(&mut self,len:usize) {self.0.truncate(len);}
    pub fn pop(&mut self)->Option<ChronicleEvent> {self.0.pop()}
    pub fn clear(&mut self) {self.0.clear();}
    pub fn partition_point(&self,before:impl FnMut(&ChronicleEvent)->bool)->usize {self.0.partition_point(before)}
    pub fn as_slice(&self)->&[ChronicleEvent] {&self.0}
    pub fn insert(&mut self,index:usize,event:ChronicleEvent) {self.0.insert(index,event);}
    pub fn sort_by_key<K:Ord>(&mut self,key:impl FnMut(&ChronicleEvent)->K) {self.0.sort_by_key(key);}
    pub fn chunks(&self,size:usize)->std::slice::Chunks<'_,ChronicleEvent> {self.0.chunks(size)}
}
impl std::ops::Index<usize> for ChronicleLog {type Output=ChronicleEvent;fn index(&self,index:usize)->&ChronicleEvent {&self.0[index]}}
impl std::ops::IndexMut<usize> for ChronicleLog {fn index_mut(&mut self,index:usize)->&mut ChronicleEvent {&mut self.0[index]}}
impl std::ops::Index<std::ops::Range<usize>> for ChronicleLog {type Output=[ChronicleEvent];fn index(&self,range:std::ops::Range<usize>)->&[ChronicleEvent] {&self.0[range]}}
impl std::ops::Index<std::ops::RangeFrom<usize>> for ChronicleLog {type Output=[ChronicleEvent];fn index(&self,range:std::ops::RangeFrom<usize>)->&[ChronicleEvent] {&self.0[range]}}
impl std::ops::Index<std::ops::RangeTo<usize>> for ChronicleLog {type Output=[ChronicleEvent];fn index(&self,range:std::ops::RangeTo<usize>)->&[ChronicleEvent] {&self.0[range]}}
impl std::ops::Index<std::ops::RangeInclusive<usize>> for ChronicleLog {type Output=[ChronicleEvent];fn index(&self,range:std::ops::RangeInclusive<usize>)->&[ChronicleEvent] {&self.0[range]}}
impl std::ops::Index<std::ops::RangeFull> for ChronicleLog {type Output=[ChronicleEvent];fn index(&self,_:std::ops::RangeFull)->&[ChronicleEvent] {&self.0[..]}}
impl FromIterator<ChronicleEvent> for ChronicleLog {fn from_iter<I:IntoIterator<Item=ChronicleEvent>>(events:I)->Self {Self(events.into_iter().collect())}}
impl<'a> IntoIterator for &'a ChronicleLog {type Item=&'a ChronicleEvent;type IntoIter=std::slice::Iter<'a,ChronicleEvent>;fn into_iter(self)->Self::IntoIter {self.0.iter()}}
impl Extend<ChronicleEvent> for ChronicleLog {fn extend<I:IntoIterator<Item=ChronicleEvent>>(&mut self,events:I) {self.0.extend(events);}}
impl From<Vec<ChronicleEvent>> for ChronicleLog {fn from(events:Vec<ChronicleEvent>)->Self {Self(events)}}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ChronicleEvent { pub id:EventId, pub time:SimTime, pub kind:ChronicleKindId, pub actors:Vec<PlayerId>, pub location:LocationId, pub reasons:Vec<a2_protocol::Reason>, pub item:Option<ItemId>, pub commitment:Option<CommitmentId>, pub fact:Option<FactKey>, pub value:i32, pub second:Option<i32>,
    /// The expedition it happened on: the one its first actor who was out on any was out on.
    pub expedition:Option<ExpeditionId> }
