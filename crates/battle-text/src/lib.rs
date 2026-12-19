//! Battle narration: turns a battle's Log into beats and prose.
//!
//! The engine emits typed events and nothing else. This crate reads them: it groups
//! events into beats, recognizes story shapes among them with authored storylets,
//! weighs them, and realizes them through an authored phrasebook
//! at a chosen tier (headline or full) and viewpoint. It sees the fight and a
//! [`Dossier`], never the world, and nothing it produces can reach back into a battle.
//!
//! Enable `presentation` for HTML, battle sheets and templated explanations.
#![deny(clippy::float_arithmetic)]

pub mod bounds;
pub mod dossier;
#[cfg(feature = "presentation")]
pub mod explain;
#[cfg(feature = "presentation")]
mod explanation_templates;
pub mod lint;
#[cfg(test)]
mod lint_tests;
pub mod mention;
mod naming;
pub mod narrate;
pub mod pack;
pub mod reading;
#[cfg(feature = "presentation")]
pub mod sheet;
#[cfg(feature = "presentation")]
mod sheet_templates;
pub mod storylet;
pub mod tempo;

pub use dossier::{Citation, Dossier, History, ItemCard, Outsider, PersonCard, Pronouns, Relation};
#[doc(inline)]
pub use mention::{Concept, Marked, Mention, Span};
#[cfg(feature = "presentation")]
#[doc(inline)]
pub use mention::{Links, Plain};
pub use narrate::{Narration, Narrator, Sentence, Tier, narrate};
pub use pack::NarrationPack;
pub use reading::{Beat, Features, Reading, Source, Viewpoint};
#[cfg(feature = "presentation")]
#[doc(inline)]
pub use sheet::DeferredLinks;
pub use storylet::{Match, Matcher, Storylet};
