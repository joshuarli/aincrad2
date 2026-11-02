//! Passive tool measurements; the normal build executes the operation directly.

#[cfg(feature="allocation-audit")]
pub use a2_allocation_audit::{measure_phase as phase, Phase};

#[cfg(not(feature="allocation-audit"))]
#[derive(Clone, Copy)]
pub enum Phase { View, Review, Offers, Decision, Fight, Apply, Event, DayStart }

#[cfg(not(feature="allocation-audit"))]
#[inline]
pub fn phase<R>(_: Phase, operation: impl FnOnce() -> R) -> R { operation() }

#[cfg(feature="allocation-audit")]
pub use a2_allocation_audit::barrier::{measure_unit as unit, note_effect as effect, note_members as company_members, note_touch as touch, Outside, Touch, Unit};

#[cfg(not(feature="allocation-audit"))]
#[derive(Clone, Copy)]
pub enum Outside { Commitment, Tavern, Boss, Guild, CookOff, DayStart, Condition, Violence }

#[cfg(not(feature="allocation-audit"))]
#[derive(Clone, Copy)]
pub enum Unit { Company(u32), Outside(Outside) }

#[cfg(not(feature="allocation-audit"))]
#[inline]
pub fn unit<R>(_: u32, _: Unit, operation: impl FnOnce() -> R) -> R { operation() }

#[cfg(not(feature="allocation-audit"))]
#[inline]
pub fn effect(_: u16, _: impl FnOnce(u32) -> bool) {}

#[cfg(not(feature="allocation-audit"))]
#[derive(Clone, Copy)]
pub enum Touch { Read, Write, Scan }

#[cfg(not(feature="allocation-audit"))]
#[inline]
pub fn company_members(_: impl FnOnce() -> Vec<u32>) {}
