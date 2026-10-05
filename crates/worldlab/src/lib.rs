//! Native run storage shared by command-line controller adapters.
/// The Cargo profile that built this crate (`release`, `iteration`, `dev`, …). Timing is
/// acceptance evidence only from `release`.
pub const BUILD_PROFILE: &str = env!("A2_BUILD_PROFILE");

pub mod storage;
pub mod report;

#[cfg(test)]
mod recruitment_tests;

// The build script cannot run its own tests; they run with this crate's.
#[cfg(test)]
#[path = "../build_profile.rs"]
mod build_profile;
