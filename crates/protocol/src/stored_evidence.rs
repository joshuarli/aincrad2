//! Evidence as a person keeps it: where the claim began, and the rest packed only where there is any.
use a2_base::{SimTime, ids::PlayerId};
use serde::{Deserialize, Serialize};
use crate::{EvidenceId, EvidenceStatus};

/// No person has this id, so it stands for no known origin.
const NOBODY: u32 = u32::MAX;
const OBSERVED: u16 = 1;
const RECEIVED: u16 = 2;
const REPEATED: u16 = 4;
const REMAINDER: u16 = 8;
/// The holder's own account of the origin is another than the known one, or there is none beside a known one.
const OTHER_ORIGIN: u16 = 16;
const NO_ORIGIN: u16 = 32;
/// Bits 8..12 are the held `prior_receipts` and bits 12..16 the held `support`.
const TRAIL: u32 = 8;

/// [`EvidenceStatus`] in 24 bytes inline instead of 136.
///
/// Most of what a person believes they saw once themselves: it was observed at the minute its origin names and nothing
/// else is on record. That is kept in the origin alone. Anything more is packed behind the pointer: two bytes of flags,
/// then each number held in as many bytes as it needs. The packing is canonical, so equal evidence is equal bytes.
/// It serializes exactly as [`EvidenceStatus`] does.
///
/// A belief also has an `origin`, which no controller is shown and which almost always is the known one. It is packed here
/// when it is not, and [`StoredEvidence::of`] is the only way to give one.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct StoredEvidence {
    actor: u32,
    at: u32,
    rest: Option<Box<[u8]>>,
}
impl Default for StoredEvidence {
    #[inline]
    fn default() -> Self { Self { actor: NOBODY, at: 0, rest: None } }
}

/// The packed part read one number at a time, in the order it was written.
struct Reader<'a> { bytes: &'a [u8], flags: u16 }
impl<'a> Reader<'a> {
    fn new(rest: &'a [u8]) -> Self { Self { bytes: &rest[2..], flags: u16::from_le_bytes([rest[0], rest[1]]) } }
    fn number(&mut self) -> u32 {
        let mut value = 0;
        for (index, byte) in self.bytes.iter().enumerate() {
            value |= u32::from(byte & 0x7f) << (7 * index);
            if byte & 0x80 == 0 { self.bytes = &self.bytes[index + 1..]; return value; }
        }
        unreachable!("packed evidence ends inside a number")
    }
    fn id(&mut self) -> EvidenceId { EvidenceId { actor: PlayerId(self.number()), at: SimTime(self.number()) } }
    fn if_held<T>(&mut self, flag: u16, read: impl Fn(&mut Self) -> T) -> Option<T> { (self.flags & flag != 0).then(|| read(self)) }
}
struct Writer { bytes: [u8; 2 + 5 * 24], len: usize }
impl Writer {
    fn number(&mut self, mut value: u32) {
        while value >= 0x80 { self.bytes[self.len] = value as u8 | 0x80; self.len += 1; value >>= 7; }
        self.bytes[self.len] = value as u8;
        self.len += 1;
    }
    fn id(&mut self, id: EvidenceId) { self.number(id.actor.0); self.number(id.at.0); }
}

impl StoredEvidence {
    /// Evidence of what its origin saw at that minute, and nothing more.
    #[inline]
    pub fn seen(origin: EvidenceId) -> Self { Self { actor: origin.actor.0, at: origin.at.0, rest: None } }
    #[inline]
    pub fn known_origin(&self) -> Option<EvidenceId> {
        (self.actor != NOBODY).then_some(EvidenceId { actor: PlayerId(self.actor), at: SimTime(self.at) })
    }
    #[inline]
    pub fn observed_at(&self) -> Option<SimTime> {
        match &self.rest {
            None => self.known_origin().map(|origin| origin.at),
            Some(rest) => Reader::new(rest).if_held(OBSERVED, |rest| SimTime(rest.number())),
        }
    }
    /// Where the holder's belief began, whether or not they can name it to another.
    #[inline]
    pub fn origin(&self) -> Option<EvidenceId> { if self.rest.is_none() { self.known_origin() } else { self.parts().0 } }
    pub fn received(&self) -> Option<EvidenceId> {
        let mut rest = Reader::new(self.rest.as_deref()?);
        rest.if_held(OBSERVED, Reader::number);
        rest.if_held(RECEIVED, Reader::id)
    }
    /// What of a count too small to show has been seen so far.
    pub fn observed_remainder(&self) -> u32 { if self.rest.is_none() { 0 } else { self.to_status().observed_remainder } }
    pub fn repetitions(&self) -> u16 { if self.rest.is_none() { 0 } else { self.to_status().repetitions } }
    /// The origins that support it, in slot order.
    pub fn support(&self) -> impl Iterator<Item = EvidenceId> + use<> {
        (if self.has_trail() { self.to_status().support } else { [None; 4] }).into_iter().flatten()
    }
    pub fn has_support(&self, origin: EvidenceId) -> bool { self.support().any(|held| held == origin) }
    #[inline]
    pub fn support_full(&self) -> bool { self.rest.as_deref().is_some_and(|rest| rest[1] >> 4 == 0x0f) }
    pub fn has_prior_receipt(&self, receipt: EvidenceId) -> bool { self.has_trail() && self.to_status().prior_receipts.contains(&Some(receipt)) }
    /// Whether it holds earlier receipts or support.
    #[inline]
    pub fn has_trail(&self) -> bool { self.rest.as_deref().is_some_and(|rest| rest[1] != 0) }
    /// What it takes beyond itself, by the allocator's steps of 16.
    pub fn heap_bytes(&self) -> u64 { self.rest.as_ref().map_or(0, |rest| rest.len().next_multiple_of(16) as u64) }

    pub fn to_status(&self) -> EvidenceStatus { self.parts().1 }
    /// Its origin and the rest of it, unpacked.
    pub fn parts(&self) -> (Option<EvidenceId>, EvidenceStatus) {
        let known = self.known_origin();
        let mut status = EvidenceStatus { known_origin: known, observed_at: known.map(|origin| origin.at), ..EvidenceStatus::default() };
        let Some(rest) = self.rest.as_deref() else { return (known, status); };
        let mut rest = Reader::new(rest);
        status.observed_at = rest.if_held(OBSERVED, |rest| SimTime(rest.number()));
        status.received = rest.if_held(RECEIVED, Reader::id);
        status.repetitions = rest.if_held(REPEATED, Reader::number).unwrap_or(0) as u16;
        status.observed_remainder = rest.if_held(REMAINDER, Reader::number).unwrap_or(0);
        for (slot, held) in status.prior_receipts.iter_mut().chain(&mut status.support).enumerate() { *held = rest.if_held(1 << (TRAIL + slot as u32), Reader::id); }
        let origin = if rest.flags & NO_ORIGIN != 0 { None } else { rest.if_held(OTHER_ORIGIN, Reader::id).or(known) };
        (origin, status)
    }
    /// Evidence whose origin is the known one.
    pub fn from_status(status: EvidenceStatus) -> Self { Self::of(status.known_origin, status) }
    pub fn of(origin: Option<EvidenceId>, status: EvidenceStatus) -> Self {
        let EvidenceStatus { known_origin, observed_at, received, prior_receipts, support, repetitions, observed_remainder } = status;
        debug_assert!(known_origin.is_none_or(|origin| origin.actor.0 != NOBODY));
        let mut out = known_origin.map_or_else(Self::default, Self::seen);
        let mut flags = 0;
        let mut rest = Writer { bytes: [0; 2 + 5 * 24], len: 2 };
        if let Some(at) = observed_at { flags |= OBSERVED; rest.number(at.0); }
        if let Some(id) = received { flags |= RECEIVED; rest.id(id); }
        if repetitions != 0 { flags |= REPEATED; rest.number(u32::from(repetitions)); }
        if observed_remainder != 0 { flags |= REMAINDER; rest.number(observed_remainder); }
        for (slot, held) in prior_receipts.into_iter().chain(support).enumerate() {
            if let Some(id) = held { flags |= 1 << (TRAIL + slot as u32); rest.id(id); }
        }
        if origin != known_origin { match origin { Some(id) => { flags |= OTHER_ORIGIN; rest.id(id); } None => flags |= NO_ORIGIN } }
        if flags & !OBSERVED != 0 || observed_at != known_origin.map(|origin| origin.at) {
            rest.bytes[..2].copy_from_slice(&flags.to_le_bytes());
            out.rest = Some(rest.bytes[..rest.len].into());
        }
        out
    }
    /// Changes it unpacked and packs it again, its origin being the known one.
    pub fn edit(&mut self, change: impl FnOnce(&mut EvidenceStatus)) {
        let mut status = self.to_status();
        change(&mut status);
        *self = Self::from_status(status);
    }
    /// The same for a belief, whose origin may be another.
    pub fn amend(&mut self, change: impl FnOnce(&mut Option<EvidenceId>, &mut EvidenceStatus)) {
        let (mut origin, mut status) = self.parts();
        change(&mut origin, &mut status);
        *self = Self::of(origin, status);
    }
}
impl EvidenceStatus {
    /// Keeps the last four receipts before the present one.
    pub fn push_prior_receipt(&mut self, receipt: EvidenceId) {
        self.prior_receipts.rotate_left(1);
        self.prior_receipts[3] = Some(receipt);
    }
    /// Keeps `origin` in the first free support slot, if there is one.
    pub fn push_support(&mut self, origin: EvidenceId) {
        if let Some(slot) = self.support.iter_mut().find(|slot| slot.is_none()) { *slot = Some(origin); }
    }
    /// Puts `now` in the first support slot that holds `held`, empty slots included, or changes nothing when none does.
    pub fn replace_support(&mut self, held: Option<EvidenceId>, now: Option<EvidenceId>) {
        if let Some(slot) = self.support.iter_mut().find(|root| **root == held) { *slot = now; }
    }
}
impl From<EvidenceStatus> for StoredEvidence {
    #[inline]
    fn from(s: EvidenceStatus) -> Self { Self::from_status(s) }
}
impl From<&StoredEvidence> for EvidenceStatus {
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
        EvidenceStatus::deserialize(deserializer).map(Self::from_status)
    }
}
