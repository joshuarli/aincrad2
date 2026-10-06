//! Authoritative, deterministic simulation with ordered causal mutation.
#![deny(clippy::float_arithmetic)]
pub mod rng;
pub mod state;
pub mod memory;
pub mod cognition_metrics;
pub mod instrumentation;
pub mod ledger;
pub mod world;
pub mod agent;
pub mod view;
pub mod storylet;
pub(crate) mod topics;
mod attribution;
mod allocation;
mod observation;
mod verbs;
mod combat;
pub mod bridge;
mod boss;
mod floors;
pub mod map;
mod people;
pub mod expedition;
pub mod dungeon;
mod social;
mod conditions;
mod fighting;
pub mod sheet;
pub mod life;
pub use world::World;
pub use state::*;
pub use sheet::Sheet;

#[cfg(test)]
mod tests;


#[cfg(test)]
mod fixed_vec_tests;
