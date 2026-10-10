//! The battle engine: a pure, deterministic, event-driven resolver.
//!
//! `resolve(pack, setup, deciders, recorder) -> Outcome`. The engine never sees the
//! world; everything arrives in [`Setup`] and leaves in [`Outcome`]. State is a
//! reduction of typed events, decisions are made from a perception-limited
//! [`CombatView`], and every rule is authored data in a [`BattlePack`].
//!
//! Integers only, one rounding rule, keyed random streams: a battle reproduces
//! bit-for-bit from its pack, setup and the intents submitted.
#![deny(clippy::float_arithmetic)]

pub mod anatomy;
pub mod decide;
pub mod effects;
pub mod engine;
pub mod expr;
mod footprint;
pub mod ids;
pub mod knowledge;
pub mod num;
pub mod pack;
mod pack_validation;
pub mod perception;
pub mod pipeline;
pub mod record;
pub mod scenario;
pub mod setup;
pub mod space;
pub mod state;
pub mod stats;
pub mod statuses;
pub mod tempo;
pub mod work;
mod nerve;
mod teamwork;
mod guild;
#[cfg(test)]
mod physics_tests;

pub use decide::{ActionIntent, ChoiceRequest, Decider, Deciders, Doctrine, LegalityReason, Reject, Step, TargetSpec};
pub use engine::{Battle, resolve};
pub use ids::*;
pub use num::{RngTag, scaled};
pub use pack::BattlePack;
pub use perception::{CombatView, LegalIntent, ObservedIntent, Perceived, PerceivedAlly, PerceivedEnemy, SelfState, ZoneTag};
pub use record::{Condition, Degree, Detail, Event, EventKind, Log, MoraleState, Trace, TraceRecord};
pub use setup::*;

/// Lowercase hex of a digest.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

mod contracts;
mod boundary;
