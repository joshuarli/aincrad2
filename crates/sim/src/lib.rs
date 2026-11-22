//! Authoritative, deterministic simulation with ordered causal mutation.
#![deny(clippy::float_arithmetic)]
pub mod rng;
pub mod by_person;
pub mod copy_table;
pub mod shared;
pub mod event_queue;
mod company_copy;
mod company_effects;
mod place_claims;
pub mod chance;
pub mod renown;
mod incidents;
mod presence;
mod settling;
mod service_log;
mod impressions;
mod minds;
pub mod crime;
mod evidence;
pub mod violence;
pub mod state;
pub mod mind;
pub mod scene;
pub mod receipt;
pub mod memory;
pub mod cognition_metrics;
pub mod instrumentation;
pub mod tuning_trace;
pub mod decision_corpus;
pub mod lifecycle;
pub mod guilds;
mod guild_admin;
#[cfg(test)] mod guild_admin_tests;
#[cfg(test)] mod blindness_tests;
#[cfg(test)] mod presumption_tests;
mod guild_works;
mod guild_politics;
pub mod ledger;
pub mod world;
pub use a2_agent as agent;
pub mod view;
pub mod storylet;
pub(crate) mod topics;
mod attribution;
mod allocation;
mod minted_ids;
pub mod barrier;
mod observation;
mod telling_words;
mod verbs;
mod combat;
pub mod encounters;
pub mod bridge;
mod boss;
mod floors;
pub mod map;
mod people;
pub mod expedition;
pub mod dungeon;
mod social;
pub mod relationships;
mod conditions;
mod consequences;
mod fighting;
pub mod sheet;
pub mod life;
pub use world::World;
pub use state::*;
pub use lifecycle::*;
pub use sheet::Sheet;

#[cfg(test)]
mod tests;
#[cfg(test)] mod chronicle_window_tests;


#[cfg(test)]
mod fixed_vec_tests;

#[cfg(test)]
mod state_groups_tests;

#[cfg(test)]
mod armor_tests;

#[cfg(test)]
mod numeric_envelope_tests;

#[cfg(test)]
mod scene_tests;
