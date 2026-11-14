//! Read-only histories, biographies, causal recognition and integer run metrics.
#![deny(clippy::float_arithmetic)]

pub mod guilds;
pub mod countryside;
pub mod statistics;
pub mod history;
pub mod retelling;
pub mod chronicle_storage;
pub mod biography;
pub mod highlights;
pub mod cast;
mod fare;
mod apothecary;
mod medicine;
pub mod metrics;
pub mod stories;
pub mod cards;
pub mod economy;
pub mod ledger;
pub mod fields;
pub mod fights;
pub mod work_bouts;
pub mod expeditions;
pub mod floors;
pub mod frozen;
pub mod climb;
pub mod told;
pub mod scales;
pub mod character;
pub mod trait_value;
pub mod works;
pub mod notability;
pub mod verdicts;
pub mod outings;
pub mod aftermath;
pub mod episodes;
pub mod things;
pub mod timeline;
pub mod ties;
pub mod tie_tales;
pub mod why;
pub mod motive;
pub mod knowledge;
pub mod places;
pub mod stuck;
pub mod weekly;
pub mod forecast;
pub(crate) mod walk;

#[cfg(test)]
pub(crate) mod test_run;

mod social_psychology;
