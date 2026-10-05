//! Passive tool measurements; the normal build executes the operation directly.

#[cfg(feature="allocation-audit")]
pub(crate) use a2_allocation_audit::{measure_phase as phase, Phase};

#[cfg(not(feature="allocation-audit"))]
#[derive(Clone, Copy)]
pub(crate) enum Phase { View, Review, Offers, Decision, Fight }

#[cfg(not(feature="allocation-audit"))]
#[inline]
pub(crate) fn phase<R>(_: Phase, operation: impl FnOnce() -> R) -> R { operation() }
