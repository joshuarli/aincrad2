//! Passive tool measurements; the normal build executes the operation directly.

#[cfg(feature="allocation-audit")]
pub use a2_allocation_audit::{measure_phase as phase, Phase};

#[cfg(not(feature="allocation-audit"))]
#[derive(Clone, Copy)]
pub enum Phase { View, Review, Offers, Decision, Fight, Apply, Event, DayStart }

#[cfg(not(feature="allocation-audit"))]
#[inline]
pub fn phase<R>(_: Phase, operation: impl FnOnce() -> R) -> R { operation() }
