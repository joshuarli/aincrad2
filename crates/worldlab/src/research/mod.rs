//! Judges experiments from the worlds they recorded, with simlib's manifests, split catalogs, evaluator and certificates.
//!
//! Aincrad's own rules stay here: how a control is averaged, the interval that makes an effect clear, and the trust rule
//! (experiments/trust/README.md). simlib holds what is the same for any simulation: which worlds were asked for and which came,
//! what a verdict was bound to, and when it stops holding. Nothing here runs a world or reaches the simulation.

pub mod trial;
pub mod trust;
mod worlds;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod trial_tests;

pub use worlds::{Effect, Measure, Worlds, Worse};

use serde::{Deserialize, Serialize};
use sim_experiment::manifest::{MetricDirection, SeedPair, SplitRole};
use sim_experiment::split::SplitCatalog;

use crate::Result;

/// The seeds of a study by what they may be used for. No seed may have two uses.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seeds {
    /// Worlds a change or a profile was chosen or tuned on. They judge nothing.
    pub development: Vec<u64>,
    /// Worlds that judge, each once.
    pub confirmation: Vec<u64>,
    /// Worlds nobody runs for this study: the ones its next version confirms on.
    pub reserve: Vec<u64>,
}

impl Seeds {
    /// Seals the seeds under a study's name, or refuses a seed with two uses.
    pub fn catalog(&self, name: &str, version: u32) -> Result<SplitCatalog> {
        let pairs = |seeds: &[u64]| seeds.iter().copied().map(SeedPair::matched).collect();
        Ok(SplitCatalog::new(name, version, pairs(&self.development), pairs(&self.confirmation), pairs(&self.reserve))?)
    }
}

/// The role simlib gives the worlds that judge.
const CONFIRMATION: SplitRole = SplitRole::Qualification;

fn direction(worse: Worse) -> MetricDirection {
    if worse == Worse::More { MetricDirection::LowerIsBetter } else { MetricDirection::HigherIsBetter }
}
