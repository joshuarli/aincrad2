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
use sim_experiment::executor::{ExecutionOptions, World};
use sim_experiment::manifest::*;
use sim_experiment::report::{run_experiment, ExperimentReport};
use sim_experiment::split::SplitCatalog;
use sim_experiment::stats::MultipleComparison;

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
fn metric(name: &str, unit: &str, worse: Worse) -> MetricSpec {
    MetricSpec { name: name.into(), unit: unit.into(), direction: direction(worse), valid_range: None }
}

/// One change against the unchanged world, as simlib writes an experiment down. Its estimates stand beside our own rules and decide nothing.
struct Design<'a> {
    catalog: &'a SplitCatalog,
    origin: &'a str,
    engine: &'a str,
    executable: &'a str,
    content: &'a str,
    /// The digest of what the change changes.
    ruleset: &'a str,
    /// Everything the first moment of a world follows from, besides its seed.
    start: String,
    intervention: Arm,
    control: Arm,
    fidelity: Fidelity,
    metrics: Vec<MetricSpec>,
    days: u32,
    budget_millis: u64,
}

impl Design<'_> {
    fn run(self, machine: &str, world: &dyn World) -> Result<ExperimentReport> {
        let budget = ResourceBudget { cpu_millis: self.budget_millis, actions: 1 };
        let manifest = ExperimentManifest::validate(ManifestSpec {
            schema: MANIFEST_SCHEMA.into(),
            schema_version: MANIFEST_SCHEMA_VERSION,
            engine: EngineIdentity { name: "aincrad2".into(), version: self.engine.into() },
            ruleset: RulesetIdentity { name: "changes".into(), version: self.ruleset.into() },
            initial_checkpoint_digest: Digest::fnv1a64(self.start.as_bytes()),
            initial_content_digest: Digest { algorithm: "blake3".into(), value: self.content.into() },
            intervention: self.intervention,
            control: self.control,
            split: self.catalog.declaration(CONFIRMATION),
            seed_population: self.catalog.pairs_for(CONFIRMATION).to_vec(),
            rng_namespace: RngNamespace { name: "aincrad2-keyed-pcg32".into(), version: 1 },
            fidelity: self.fidelity,
            metrics: self.metrics,
            budgets: ArmBudgets { intervention: budget, control: budget },
            stopping_rule: StoppingRule::FixedHorizon { steps: u64::from(self.days) * u64::from(a2_base::time::MINUTES_PER_DAY) },
            uncertainty: UncertaintyMethod { bootstrap_resamples: 2000, confidence_level: 0.95, bootstrap_seed: 1, multiple_comparison: MultipleComparison::HolmBonferroni },
            decision_threshold: DecisionThreshold { alpha: 0.05, practical_effect: 0.0, min_valid_pair_fraction: 1.0 },
            estimator: EstimatorVersion::StandardV1,
            environment: EnvironmentSpec { target: std::env::consts::ARCH.into(), toolchain: self.executable.into(), offline: true },
            provenance: ProvenanceSpec { origin: self.origin.into(), license: "unpublished".into() },
        })?;
        Ok(run_experiment(&manifest, self.catalog, world, &ExecutionOptions::serial(machine))?)
    }
}
