//! # The aincrad2 contract
//!
//! The single source of truth for every type that crosses a boundary:
//!
//! - **controllers ↔ simulation**: [`Turn`], [`Act`], [`Action`], [`Failure`],
//!   [`Observation`] — used identically by heuristic agents, the text client,
//!   the MCP server and the browser (`docs/mvp/protocol.md`);
//! - **simulation → renderer**: the flat [`projection`] layout read by the
//!   WebGPU client straight out of WASM memory.
//!
//! TypeScript types and JSON Schemas are generated from these definitions by
//! `make codegen` (see `docs/STRUCTURE.md`). Never hand-edit the generated
//! files; change the Rust and regenerate.
//!
//! ## Wire rules
//!
//! - Enums are **externally tagged** (serde's default): `{"hunt":{"hours":3}}`,
//!   unit variants as plain strings (`"explore"`). Works with JSON, postcard,
//!   and TypeScript discriminated unions alike.
//! - Enum variants are kebab-case on the wire; field names stay snake_case.
//! - No `u64`/`i64`/`usize` fields: JSON numbers must stay exact in JavaScript.
//! - Bump [`PROTOCOL_VERSION`] on any breaking change.
#![deny(clippy::float_arithmetic)]

pub mod observation;
pub mod projection;
pub mod turn;

#[cfg(feature = "codegen")]
pub mod codegen;

pub use observation::{Clock, Observation, SelfStatus};
pub use turn::{
    Act, Action, Assertion, Bundle, FactRef, Failure, Good, NpcService, Policy, Proposal,
    ShareMode, Turn, TurnReport, Window,
};

/// Version of the wire contract. Checked by every client at connect time.
pub const PROTOCOL_VERSION: u32 = 1;

/// Maximum instant acts per turn (so `TurnReport` can index them with a `u8`).
pub const MAX_ACTS_PER_TURN: usize = 32;
