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
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct EvidenceTrail {
    prior_receipts: [a2_protocol::EvidenceId; 4],
    support: [a2_protocol::EvidenceId; 4],
    /// Bits 0..4: `prior_receipts[i]` present; bits 4..8: `support[i]` present.
    mask: u8,
}
impl EvidenceTrail {
    const ZERO_ID: a2_protocol::EvidenceId = a2_protocol::EvidenceId { actor: PlayerId(0), at: SimTime(0) };
    fn empty() -> Self { Self { prior_receipts: [Self::ZERO_ID; 4], support: [Self::ZERO_ID; 4], mask: 0 } }
}

/// Compact in-memory representation of [`a2_protocol::EvidenceStatus`] (40 bytes inline vs 136 bytes).
/// Spills the rarely-populated `prior_receipts` and `support` arrays to a heap block only when non-empty,
/// while serializing and deserializing with the exact wire layout of `EvidenceStatus`.
#[derive(Clone, Debug)]
pub struct StoredEvidence {
    known_origin: a2_protocol::EvidenceId,
    received: a2_protocol::EvidenceId,
    observed_at: SimTime,
    pub observed_remainder: u32,
    pub repetitions: u16,
    flags: u8,
    trail: Option<std::sync::Arc<EvidenceTrail>>,
}
impl Default for StoredEvidence {
    #[inline]
    fn default() -> Self {
        Self {
            known_origin: EvidenceTrail::ZERO_ID,
            received: EvidenceTrail::ZERO_ID,
            observed_at: SimTime(0),
            observed_remainder: 0,
            repetitions: 0,
            flags: 0,
            trail: None,
        }
    }
}
impl PartialEq for StoredEvidence {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.flags == other.flags
            && self.repetitions == other.repetitions
            && self.observed_remainder == other.observed_remainder
            && ((self.flags & 1) == 0 || self.known_origin == other.known_origin)
            && ((self.flags & 2) == 0 || self.received == other.received)
            && ((self.flags & 4) == 0 || self.observed_at == other.observed_at)
            && match (&self.trail, &other.trail) {
                (None, None) => true,
                (Some(a), Some(b)) => std::sync::Arc::ptr_eq(a, b) || (a.mask == b.mask
                    && (0..4).all(|i| ((a.mask >> i) & 1) == 0 || a.prior_receipts[i] == b.prior_receipts[i])
                    && (0..4).all(|i| ((a.mask >> (i + 4)) & 1) == 0 || a.support[i] == b.support[i])),
                _ => false,
            }
    }
}
impl Eq for StoredEvidence {}
impl StoredEvidence {
    const HAS_ORIGIN: u8 = 1;
    const HAS_RECEIVED: u8 = 2;
    const HAS_OBSERVED: u8 = 4;

    #[inline]
    pub fn known_origin(&self) -> Option<a2_protocol::EvidenceId> {
        ((self.flags & Self::HAS_ORIGIN) != 0).then_some(self.known_origin)
    }
    #[inline]
    pub fn set_known_origin(&mut self, value: Option<a2_protocol::EvidenceId>) {
        match value {
            Some(v) => { self.known_origin = v; self.flags |= Self::HAS_ORIGIN; }
            None => { self.known_origin = EvidenceTrail::ZERO_ID; self.flags &= !Self::HAS_ORIGIN; }
        }
    }
    #[inline]
    pub fn received(&self) -> Option<a2_protocol::EvidenceId> {
        ((self.flags & Self::HAS_RECEIVED) != 0).then_some(self.received)
    }
    #[inline]
    pub fn set_received(&mut self, value: Option<a2_protocol::EvidenceId>) {
        match value {
            Some(v) => { self.received = v; self.flags |= Self::HAS_RECEIVED; }
            None => { self.received = EvidenceTrail::ZERO_ID; self.flags &= !Self::HAS_RECEIVED; }
        }
    }
    #[inline]
    pub fn observed_at(&self) -> Option<SimTime> {
        ((self.flags & Self::HAS_OBSERVED) != 0).then_some(self.observed_at)
    }
    #[inline]
    pub fn set_observed_at(&mut self, value: Option<SimTime>) {
        match value {
            Some(v) => { self.observed_at = v; self.flags |= Self::HAS_OBSERVED; }
            None => { self.observed_at = SimTime(0); self.flags &= !Self::HAS_OBSERVED; }
        }
    }
    #[inline]
    pub fn has_prior_receipt(&self, receipt: a2_protocol::EvidenceId) -> bool {
        let Some(trail) = self.trail.as_deref() else { return false; };
        let m = trail.mask & 0x0f;
        m != 0 && (0..4).any(|i| ((m >> i) & 1) != 0 && trail.prior_receipts[i] == receipt)
    }
    #[inline]
    pub fn push_prior_receipt(&mut self, receipt: a2_protocol::EvidenceId) {
        let trail = std::sync::Arc::make_mut(self.trail.get_or_insert_with(|| std::sync::Arc::new(EvidenceTrail::empty())));
        trail.prior_receipts.rotate_left(1);
        trail.prior_receipts[3] = receipt;
        let prior_bits = ((trail.mask & 0x0f) >> 1) | 0x08;
        trail.mask = (trail.mask & 0xf0) | prior_bits;
    }
    #[inline]
    pub fn has_support(&self, origin: a2_protocol::EvidenceId) -> bool {
        let Some(trail) = self.trail.as_deref() else { return false; };
        let m = trail.mask >> 4;
        m != 0 && (0..4).any(|i| ((m >> i) & 1) != 0 && trail.support[i] == origin)
    }
    #[inline]
    pub fn support_full(&self) -> bool {
        self.trail.as_deref().is_some_and(|t| (t.mask & 0xf0) == 0xf0)
    }
    #[inline]
    pub fn push_support(&mut self, origin: a2_protocol::EvidenceId) {
        let trail = std::sync::Arc::make_mut(self.trail.get_or_insert_with(|| std::sync::Arc::new(EvidenceTrail::empty())));
        let s = trail.mask >> 4;
        if let Some(slot) = (0..4).position(|i| ((s >> i) & 1) == 0) {
            trail.support[slot] = origin;
            trail.mask |= 1 << (slot + 4);
        }
    }
    #[inline]
    pub fn clear_support(&mut self) {
        if let Some(arc) = self.trail.as_mut() {
            if (arc.mask & 0x0f) == 0 {
                self.trail = None;
            } else {
                let trail = std::sync::Arc::make_mut(arc);
                trail.mask &= 0x0f;
                trail.support = [EvidenceTrail::ZERO_ID; 4];
            }
        }
    }
    #[inline]
    pub fn has_trail(&self) -> bool { self.trail.is_some() }
    #[inline]
    pub fn heap_bytes(&self) -> u64 {
        if self.trail.is_some() { (std::mem::size_of::<EvidenceTrail>() + 2 * std::mem::size_of::<usize>()) as u64 } else { 0 }
    }
    pub fn to_status(&self) -> a2_protocol::EvidenceStatus {
        let (prior_receipts, support) = match self.trail.as_deref() {
            None => ([None; 4], [None; 4]),
            Some(t) => (
                std::array::from_fn(|i| (((t.mask >> i) & 1) != 0).then_some(t.prior_receipts[i])),
                std::array::from_fn(|i| (((t.mask >> (i + 4)) & 1) != 0).then_some(t.support[i])),
            ),
        };
        a2_protocol::EvidenceStatus {
            known_origin: self.known_origin(),
            observed_at: self.observed_at(),
            received: self.received(),
            prior_receipts,
            support,
            repetitions: self.repetitions,
            observed_remainder: self.observed_remainder,
        }
    }
    pub fn from_status(s: a2_protocol::EvidenceStatus) -> Self {
        let mut out = Self {
            observed_remainder: s.observed_remainder,
            repetitions: s.repetitions,
            ..Self::default()
        };
        out.set_known_origin(s.known_origin);
        out.set_observed_at(s.observed_at);
        out.set_received(s.received);
        let mut mask = 0u8;
        for i in 0..4 {
            if s.prior_receipts[i].is_some() { mask |= 1 << i; }
            if s.support[i].is_some() { mask |= 1 << (i + 4); }
        }
        if mask != 0 {
            let mut trail = EvidenceTrail::empty();
            trail.mask = mask;
            for i in 0..4 {
                if let Some(v) = s.prior_receipts[i] { trail.prior_receipts[i] = v; }
                if let Some(v) = s.support[i] { trail.support[i] = v; }
            }
            out.trail = Some(std::sync::Arc::new(trail));
        }
        out
    }
}
impl From<a2_protocol::EvidenceStatus> for StoredEvidence {
    #[inline]
    fn from(s: a2_protocol::EvidenceStatus) -> Self { Self::from_status(s) }
}
impl From<&StoredEvidence> for a2_protocol::EvidenceStatus {
    #[inline]
    fn from(s: &StoredEvidence) -> Self { s.to_status() }
}
impl Serialize for StoredEvidence {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.to_status().serialize(serializer)
    }
}
impl<'de> Deserialize<'de> for StoredEvidence {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        a2_protocol::EvidenceStatus::deserialize(deserializer).map(Self::from_status)
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Belief { pub origin:Option<a2_protocol::EvidenceId>, pub evidence:StoredEvidence, pub key:FactKey, pub value:i32, pub confidence:Permille, pub source:Source, pub hops:u8, pub learned:SimTime, pub contested:bool,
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
        assert!(std::mem::size_of::<StoredEvidence>() <= 40);
        assert!(std::mem::size_of::<Belief>() <= 96);
        let mut rng = a2_base::rng::Pcg32::new(0x5354_4f52_4544_4556, 1);
        for case in 0..200u32 {
            let mut fast = StoredEvidence::default();
            let mut reference = EvidenceStatus::default();
            for _ in 0..16 {
                let id = EvidenceId { actor: PlayerId(rng.range(0, 50)), at: SimTime(rng.range(0, 10000)) };
                match rng.range(0, 8) {
                    0 => { fast.set_known_origin(Some(id)); reference.known_origin = Some(id); }
                    1 => { fast.set_known_origin(None); reference.known_origin = None; }
                    2 => { fast.set_received(Some(id)); reference.received = Some(id); }
                    3 => { fast.set_observed_at(Some(id.at)); reference.observed_at = Some(id.at); }
                    4 => {
                        fast.push_prior_receipt(id);
                        reference.prior_receipts.rotate_left(1);
                        reference.prior_receipts[3] = Some(id);
                    }
                    5 => {
                        fast.push_support(id);
                        if let Some(slot) = reference.support.iter().position(Option::is_none) { reference.support[slot] = Some(id); }
                    }
                    6 => { fast.clear_support(); reference.support = [None; 4]; }
                    _ => {
                        let rem = rng.range(0, 500);
                        fast.observed_remainder = rem; reference.observed_remainder = rem;
                        fast.repetitions = fast.repetitions.saturating_add(1);
                        reference.repetitions = reference.repetitions.saturating_add(1);
                    }
                }
                assert_eq!(fast.to_status(), reference, "status mismatch case={case}");
                assert_eq!(fast.has_prior_receipt(id), reference.prior_receipts.contains(&Some(id)));
                assert_eq!(fast.has_support(id), reference.support.contains(&Some(id)));
                assert_eq!(fast.support_full(), reference.support.iter().all(Option::is_some));
                let fast_bytes = postcard::to_allocvec(&fast).unwrap();
                let ref_bytes = postcard::to_allocvec(&reference).unwrap();
                assert_eq!(fast_bytes, ref_bytes, "wire mismatch case={case}");
                let decoded: StoredEvidence = postcard::from_bytes(&ref_bytes).unwrap();
                assert_eq!(decoded, fast);
            }
        }
    }
}
