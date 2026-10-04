//! Authoritative, deterministic, single-threaded simulation.
#![deny(clippy::float_arithmetic)]
pub const CODE_IDENTITY: &str = env!("A2_CODE_IDENTITY");
pub const BUILD_PROFILE: &str = env!("A2_BUILD_PROFILE");
pub mod registry;
pub mod rng;
pub mod state;
pub mod memory;
pub mod cognition_metrics;
pub mod world;
pub mod agent;
pub mod storylet;
pub(crate) mod topics;
mod attribution;
mod observation;
mod verbs;
mod combat;
mod social;
pub use world::World;
pub use state::*;

#[cfg(test)]
mod tests;
