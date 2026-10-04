//! Foundation of every aincrad2 crate.
//!
//! Everything here is deterministic across native and `wasm32` targets:
//! no floats, no hashing-order dependence, no wall clock, no platform-width
//! integers in anything serialized. See `docs/mvp/architecture.md`.
#![deny(clippy::float_arithmetic)]

pub mod fixed;
pub mod ids;
pub mod rng;
pub mod time;

pub use fixed::{Curve, Permille, Score, Signed};
pub use time::SimTime;
