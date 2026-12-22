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
pub use a2_protocol::StoredEvidence;

/// Its `evidence` also holds where it began ([`StoredEvidence::origin`]), which is saved as a field of its own.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Belief { pub evidence:StoredEvidence, pub key:FactKey, pub value:i32, pub confidence:Permille, pub source:Source, pub hops:u8, pub learned:SimTime, pub contested:bool,
    /// The chronicle event at which the held value was taken in: the recorded learning of a fact
    /// kind the chronicle follows, otherwise the telling, talk or reading that delivered it, and
    /// nothing for what was simply seen. The simulation's bookkeeping for why a later act
    /// happened; like the origin it never reaches a controller.
    pub learned_event:Option<EventId> }
/// A belief as it is saved.
#[derive(Serialize, Deserialize)]
struct SavedBelief { origin:Option<a2_protocol::EvidenceId>, evidence:a2_protocol::EvidenceStatus, key:FactKey, value:i32, confidence:Permille, source:Source, hops:u8, learned:SimTime, contested:bool, learned_event:Option<EventId> }
impl Serialize for Belief {
    fn serialize<S:serde::Serializer>(&self,serializer:S)->Result<S::Ok,S::Error> {
        let Self {evidence,key,value,confidence,source,hops,learned,contested,learned_event}=self;let (origin,evidence)=evidence.parts();
        SavedBelief {origin,evidence,key:*key,value:*value,confidence:*confidence,source:source.clone(),hops:*hops,learned:*learned,contested:*contested,learned_event:*learned_event}.serialize(serializer)
    }
}
impl<'de> Deserialize<'de> for Belief {
    fn deserialize<D:serde::Deserializer<'de>>(deserializer:D)->Result<Self,D::Error> {
        let SavedBelief {origin,evidence,key,value,confidence,source,hops,learned,contested,learned_event}=SavedBelief::deserialize(deserializer)?;
        Ok(Self {evidence:StoredEvidence::of(origin,evidence),key,value,confidence,source,hops,learned,contested,learned_event})
    }
}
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
pub use crate::chronicle::{CHUNK_EVENTS, ChronicleLog, Events, Held, LogIdentity};
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ChronicleEvent { pub id:EventId, pub time:SimTime, pub kind:ChronicleKindId, pub actors:Vec<PlayerId>, pub location:LocationId, pub reasons:Vec<a2_protocol::Reason>, pub item:Option<ItemId>, pub commitment:Option<CommitmentId>, pub fact:Option<FactKey>, pub value:i32, pub second:Option<i32>,
    /// The expedition it happened on: the one its first actor who was out on any was out on.
    pub expedition:Option<ExpeditionId> }

#[cfg(test)]
mod stored_evidence_tests {
    use super::*;
    use a2_protocol::{EvidenceId, EvidenceStatus};

    #[test]
    fn stored_evidence_matches_evidence_status_and_postcard_bytes() {
        assert_eq!(std::mem::size_of::<StoredEvidence>(), 24);
        assert_eq!(std::mem::size_of::<Belief>(), 64);
        assert!(std::mem::size_of::<a2_protocol::Incident>() <= 72);
        let mut rng = a2_base::rng::Pcg32::new(0x5354_4f52_4544_4556, 1);
        for case in 0..400u32 {
            let mut fast = StoredEvidence::default();
            let mut reference = EvidenceStatus::default();
            let mut origin = None;
            for _ in 0..16 {
                // Ids and times of every packed length.
                let wide = |rng: &mut a2_base::rng::Pcg32| { let shift = rng.range(0, 32); (rng.next_u32() | 1 << 31) >> shift };
                let id = EvidenceId { actor: PlayerId(wide(&mut rng).min(u32::MAX - 1)), at: SimTime(wide(&mut rng)) };
                let slot = rng.range(0, 4) as usize;
                match rng.range(0, 9) {
                    0 => { reference.known_origin = Some(id); reference.observed_at = Some(id.at); origin = Some(id); }
                    1 => reference.known_origin = None,
                    2 => reference.received = Some(id),
                    3 => reference.observed_at = (slot > 0).then_some(id.at),
                    4 => reference.push_prior_receipt(id),
                    5 => reference.push_support(id),
                    6 => reference.support[slot] = None,
                    7 => origin = (slot > 0).then_some(id),
                    _ => { reference.observed_remainder = id.at.0; reference.repetitions = id.at.0 as u16; }
                }
                fast.amend(|known, status| { *known = origin; *status = reference.clone(); });
                assert_eq!(fast.parts(), (origin, reference.clone()), "case={case}");
                assert_eq!((fast.origin(), fast.known_origin(), fast.observed_at(), fast.received()), (origin, reference.known_origin, reference.observed_at, reference.received));
                assert_eq!((fast.repetitions(), fast.observed_remainder()), (reference.repetitions, reference.observed_remainder));
                assert_eq!(fast.has_trail(), reference.support.iter().chain(&reference.prior_receipts).any(Option::is_some));
                assert_eq!(fast.has_prior_receipt(id), reference.prior_receipts.contains(&Some(id)));
                assert_eq!(fast.has_support(id), reference.support.contains(&Some(id)));
                assert!(fast.support().eq(reference.support.iter().flatten().copied()));
                assert_eq!(fast.support_full(), reference.support.iter().all(Option::is_some));
                let fast_bytes = postcard::to_allocvec(&fast).unwrap();
                let ref_bytes = postcard::to_allocvec(&reference).unwrap();
                assert_eq!(fast_bytes, ref_bytes, "wire mismatch case={case}");
                let decoded: StoredEvidence = postcard::from_bytes(&ref_bytes).unwrap();
                assert_eq!(decoded, StoredEvidence::from_status(reference.clone()), "equal evidence is packed alike");
            }
        }
    }
}
