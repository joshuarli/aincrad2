//! Authoritative, deterministic simulation with ordered causal mutation.
#![deny(clippy::float_arithmetic)]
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
pub mod bridge;
mod boss;
mod social;
pub use world::World;
pub use state::*;

#[cfg(test)]
mod tests;

#[cfg(not(target_arch = "wasm32"))]
pub mod native_parallel;
