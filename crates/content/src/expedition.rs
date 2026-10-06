//! What a run keeps of its outings.

use serde::{Deserialize, Serialize};

/// How much of its expeditions a run keeps. Every expedition is whole while it is out and
/// is counted when it ends. One that weighs nothing is then no more than its count. Of
/// the rest, the `kept` that weigh most keep who went, where and what it came to, and the
/// `told` that weigh most of those keep their path and log as well; among equals the
/// oldest goes first.
///
/// `log_entries` is the most entries one log holds: past it an outing is still counted
/// in its tally, and its log says how many entries it has no room for.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct ExpeditionRules { pub kept: u16, pub told: u16, pub log_entries: u16, pub weigh: ExpeditionWeights }

/// What makes an outing worth telling: each is multiplied by how many of it the outing
/// had, and an outing that weighs nothing keeps no log once it is over.
///
/// `raid` is for having been a raid against a boss and `boss` for a boss having fallen
/// to it; `fight` is for each of its fights that was kept; `depth` for each labyrinth
/// level it got down to.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct ExpeditionWeights { pub death: u32, pub raid: u32, pub boss: u32, pub fight: u32, pub find: u32, pub trap: u32, pub chance: u32, pub chest: u32, pub depth: u32 }
