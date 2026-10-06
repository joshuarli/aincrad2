//! Subjective decisions over borrowed views. The simulation owns observation and mutation.
//!
//! The normal library dependency graph does not include the world crate:
//!
//! ```compile_fail
//! use a2_sim::World;
//!
//! fn inspect_world(_world: &World) {}
//! ```
#![deny(clippy::float_arithmetic)]
pub mod agent;
pub use agent::*;
pub use a2_model::{allocation, instrumentation, view};
