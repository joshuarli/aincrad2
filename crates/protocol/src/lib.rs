//! # The aincrad2 contract
//!
//! The single source of truth for the types that cross the boundary between the
//! simulation and its controllers: [`Turn`], [`Act`], [`Action`], [`Failure`],
//! [`Observation`]. The heuristic agents and the text client use them identically.
//!
//! ## Wire rules
//!
//! - Enums are **externally tagged** (serde's default): `{"hunt":{"hours":3}}`,
//!   unit variants as plain strings (`"explore"`). Works with JSON and postcard alike.
//! - Enum variants are kebab-case on the wire; field names stay snake_case.
//! - No `u64`/`i64`/`usize` fields: JSON numbers stay exact in any consumer.
//! - Bump [`PROTOCOL_VERSION`] on any breaking change.
#![deny(clippy::float_arithmetic)]

pub mod session;
pub use session::*;
pub mod lifecycle;
pub use lifecycle::*;
pub mod observation;
pub mod turn;
pub mod romance;
pub use romance::*;
pub mod guilds;
pub use guilds::*;
pub mod crime;
pub mod violence;
pub use crime::*;
pub use violence::*;
pub mod counter;
pub use counter::*;
pub mod incident;
pub use incident::*;
pub mod impression;
mod minted_ids;
pub use impression::*;
pub mod minds;
pub use minds::*;

pub use observation::*;
pub use a2_base::{ArmorSlot, Facing, GroupLoot, SceneMotion, TilePoint};
pub use turn::{Gift, GroupLeaveReason, GroupStatus, BeltPlace, Care,
    Act, Action, Assertion, Bundle, FactRef, IncidentAssertion, IncidentRef, Failure, EncounterPolicy, FightMode, GardenWork, Good, NpcService, Policy, Proposal,
    ShareMode, Turn, TurnReport, Window,
};

/// Version of the wire contract. Checked by every client at connect time.
pub const PROTOCOL_VERSION: u32 = 50;

/// Maximum instant acts per turn (so `TurnReport` can index them with a `u8`).
pub const MAX_ACTS_PER_TURN: usize = 32;

#[cfg(test)]
mod relationship_wire_tests;
