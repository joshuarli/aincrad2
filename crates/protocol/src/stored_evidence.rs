//! Evidence as a person keeps it: the common fields inline and the rare ones behind one pointer.
use a2_base::{SimTime, ids::PlayerId};
use serde::{Deserialize, Serialize};
use crate::{EvidenceId, EvidenceStatus};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct EvidenceTrail {
    prior_receipts: [EvidenceId; 4],
    support: [EvidenceId; 4],
    /// Bits 0..4: `prior_receipts[i]` present; bits 4..8: `support[i]` present.
    mask: u8,
}
impl EvidenceTrail {
    const ZERO_ID: EvidenceId = EvidenceId { actor: PlayerId(0), at: SimTime(0) };
    fn empty() -> Self { Self { prior_receipts: [Self::ZERO_ID; 4], support: [Self::ZERO_ID; 4], mask: 0 } }
}

/// Compact in-memory representation of [`EvidenceStatus`] (40 bytes inline vs 136 bytes).
/// Spills the rarely-populated `prior_receipts` and `support` arrays to a heap block only when non-empty,
/// while serializing and deserializing with the exact wire layout of `EvidenceStatus`.
#[derive(Clone, Debug)]
pub struct StoredEvidence {
    known_origin: EvidenceId,
    received: EvidenceId,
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
    pub fn known_origin(&self) -> Option<EvidenceId> {
        ((self.flags & Self::HAS_ORIGIN) != 0).then_some(self.known_origin)
    }
    #[inline]
    pub fn set_known_origin(&mut self, value: Option<EvidenceId>) {
        match value {
            Some(v) => { self.known_origin = v; self.flags |= Self::HAS_ORIGIN; }
            None => { self.known_origin = EvidenceTrail::ZERO_ID; self.flags &= !Self::HAS_ORIGIN; }
        }
    }
    #[inline]
    pub fn received(&self) -> Option<EvidenceId> {
        ((self.flags & Self::HAS_RECEIVED) != 0).then_some(self.received)
    }
    #[inline]
    pub fn set_received(&mut self, value: Option<EvidenceId>) {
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
    pub fn has_prior_receipt(&self, receipt: EvidenceId) -> bool {
        let Some(trail) = self.trail.as_deref() else { return false; };
        let m = trail.mask & 0x0f;
        m != 0 && (0..4).any(|i| ((m >> i) & 1) != 0 && trail.prior_receipts[i] == receipt)
    }
    #[inline]
    pub fn push_prior_receipt(&mut self, receipt: EvidenceId) {
        let trail = std::sync::Arc::make_mut(self.trail.get_or_insert_with(|| std::sync::Arc::new(EvidenceTrail::empty())));
        trail.prior_receipts.rotate_left(1);
        trail.prior_receipts[3] = receipt;
        let prior_bits = ((trail.mask & 0x0f) >> 1) | 0x08;
        trail.mask = (trail.mask & 0xf0) | prior_bits;
    }
    #[inline]
    pub fn has_support(&self, origin: EvidenceId) -> bool {
        let Some(trail) = self.trail.as_deref() else { return false; };
        let m = trail.mask >> 4;
        m != 0 && (0..4).any(|i| ((m >> i) & 1) != 0 && trail.support[i] == origin)
    }
    /// The origins that support it, in slot order.
    pub fn support(&self) -> impl Iterator<Item = EvidenceId> + '_ {
        self.trail.as_deref().into_iter().flat_map(|trail| (0..4).filter(|i| ((trail.mask >> (i + 4)) & 1) != 0).map(|i| trail.support[i]))
    }
    #[inline]
    pub fn support_full(&self) -> bool {
        self.trail.as_deref().is_some_and(|t| (t.mask & 0xf0) == 0xf0)
    }
    #[inline]
    pub fn push_support(&mut self, origin: EvidenceId) {
        let trail = std::sync::Arc::make_mut(self.trail.get_or_insert_with(|| std::sync::Arc::new(EvidenceTrail::empty())));
        let s = trail.mask >> 4;
        if let Some(slot) = (0..4).position(|i| ((s >> i) & 1) == 0) {
            trail.support[slot] = origin;
            trail.mask |= 1 << (slot + 4);
        }
    }
    /// Puts `now` in the first support slot that holds `held`, empty slots included, or changes nothing when none does.
    pub fn replace_support(&mut self, held: Option<EvidenceId>, now: Option<EvidenceId>) {
        let mut status = self.to_status();
        if let Some(slot) = status.support.iter().position(|root| *root == held) {
            status.support[slot] = now;
            *self = Self::from_status(status);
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
        if self.trail.is_some() { (size_of::<EvidenceTrail>() + 2 * size_of::<usize>()) as u64 } else { 0 }
    }
    pub fn to_status(&self) -> EvidenceStatus {
        let (prior_receipts, support) = match self.trail.as_deref() {
            None => ([None; 4], [None; 4]),
            Some(t) => (
                std::array::from_fn(|i| (((t.mask >> i) & 1) != 0).then_some(t.prior_receipts[i])),
                std::array::from_fn(|i| (((t.mask >> (i + 4)) & 1) != 0).then_some(t.support[i])),
            ),
        };
        EvidenceStatus {
            known_origin: self.known_origin(),
            observed_at: self.observed_at(),
            received: self.received(),
            prior_receipts,
            support,
            repetitions: self.repetitions,
            observed_remainder: self.observed_remainder,
        }
    }
    pub fn from_status(s: EvidenceStatus) -> Self {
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
