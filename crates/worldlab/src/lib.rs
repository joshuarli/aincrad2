//! Native run storage shared by command-line controller adapters.
/// The Cargo profile that built this crate (`release`, `iteration`, `dev`, …). Timing is
/// acceptance evidence only from `release`.
pub const BUILD_PROFILE: &str = env!("A2_BUILD_PROFILE");

/// What the tool commands return: one line of text is all anyone does with an error.
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

pub mod storage;
#[cfg(feature="presentation")]
pub mod report;
pub mod story_cards;
#[cfg(feature="presentation")]
pub mod decisions;
#[cfg(feature="authoring")]
pub mod tuning_catalogue;
pub mod weekly;

#[cfg(test)]
pub(crate) mod test_support;

#[cfg(test)]
mod recruitment_tests;

// The build script cannot run its own tests; they run with this crate's.
#[cfg(test)]
#[path = "../build_profile.rs"]
mod build_profile;
