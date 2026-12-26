//! May a cheaper profile be asked what a change does? The trust rule, and the certificate that says where its answer holds.
//!
//! The rule is experiments/trust/README.md's and decides alone whether a domain is trusted. A certificate asks for more:
//! every world the study declared, and changes for the better *and* for the worse among the clear effects, since a
//! profile that was never shown a harmful change cannot be known to notice one. simlib's evaluator and policy check that, and bind the
//! result to what it was measured on. A certificate is no file of its own. It is worked out anew from the recorded
//! worlds each time it is asked for, so nothing can be edited into being qualified.
use std::fmt::Write;

use serde::{Deserialize, Serialize};
use sim_experiment::manifest::{
    Arm, ArmBudgets, DecisionThreshold, Digest, EngineIdentity, EnvironmentSpec, EstimatorVersion, ExperimentManifest, Fidelity,
    MANIFEST_SCHEMA, MANIFEST_SCHEMA_VERSION, ManifestSpec, MetricDirection, MetricSpec, ProvenanceSpec, ResourceBudget, ResourceUsage,
    RngNamespace, RulesetIdentity, SeedPair, StoppingRule, UncertaintyMethod,
};
use sim_experiment::executor::{ExecutionOptions, WorldOutcome, WorldTask};
use sim_experiment::report::{ExperimentReport, run_experiment};
use sim_experiment::stats::{Interval, MultipleComparison};
use sim_fidelity::{
    ArmObservation, CertificateKey, CertificateRegistry, Decision, EvaluationTarget, FidelityError, FidelitySelection, Horizon,
    InterventionClass, MetricClass, MetricEvaluation, MetricIdentity, PairedRecord, Profile, PromotionOutcome, PromotionPolicy,
    ScenarioPopulation, SplitBinding, SplitIdentity, Thresholds, UtilityWeights, evaluate,
};

use super::worlds::{UNCHANGED, is_control};
use super::{CONFIRMATION, Effect, Measure, Seeds, Worlds, Worse};
use crate::Result;

pub const REFERENCE: &str = "reference";
/// The name the scripts give the cheaper profile's side of the table, whichever profile it is.
pub const CANDIDATE: &str = "accelerated";
/// Fewer clear effects than this are no test.
const MIN_CLEAR: usize = 5;
/// The share of clear effects that must point the same way.
const MIN_AGREEMENT: f64 = 0.8;
/// For what the rule reports and does not judge.
const NO_LIMIT: f64 = 1e9;
const STUDY_FORMAT: u32 = 1;

/// A trust corpus, written before its first run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Study {
    pub format: u32,
    pub name: String,
    pub version: u32,
    pub candidate: String,
    /// What kind of change was asked about. A certificate answers for no other kind.
    pub class: String,
    pub worlds: Setting,
    pub seeds: Seeds,
    /// The file of changes, from the repository's root.
    pub changes: String,
    pub measures: Vec<Measure>,
}

/// The worlds a verdict speaks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setting {
    pub players: u32,
    pub floors: u32,
    /// The day the arms begin on. Before it every arm of a seed is one world.
    pub grown_days: u32,
    /// Days every arm then runs.
    pub days: u32,
}

/// What made the worlds, frozen before the first of them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Identity {
    /// The simulation's source, whatever else of the program changes.
    pub engine: String,
    /// The bytes of the program that ran.
    pub executable: String,
    /// The shipped pack at the study's population and floors, before any profile or change.
    pub content: String,
    pub reference: String,
    pub candidate: String,
    /// The file of changes.
    pub changes: String,
}

/// A question a cheaper profile might answer.
#[derive(Clone, Debug)]
pub struct Question { pub engine: String, pub content: String, pub candidate: String, pub candidate_digest: String, pub class: String, pub worlds: Setting, pub measure: String }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Trust { Trusted, NotTrusted, NotTested }

/// One change seen under both profiles.
#[derive(Clone, Debug)]
pub struct Seen { pub change: String, pub reference: Effect, pub candidate: Effect }

impl Seen {
    fn agrees(&self) -> bool { self.candidate.mean != 0.0 && (self.reference.mean > 0.0) == (self.candidate.mean > 0.0) }
    /// A clear change for the worse that comes out clearly for the better.
    fn falsely_promoted(&self, worse: Worse) -> bool {
        worse != Worse::Neither && self.reference.clear && self.candidate.clear && worse.gain(self.reference.mean) < 0.0 && worse.gain(self.candidate.mean) > 0.0
    }
}

/// The trust rule's answer for one measure.
#[derive(Clone, Debug)]
pub struct Verdict { pub measure: Measure, pub seen: Vec<Seen>, pub trust: Trust }

impl Verdict {
    pub fn of(worlds: &Worlds, measure: &Measure, index: usize) -> Self {
        let seen: Vec<_> = worlds.changes().map(|change| Seen {
            change: change.into(), reference: worlds.effect(REFERENCE, change, index), candidate: worlds.effect(CANDIDATE, change, index),
        }).collect();
        Self::judge(measure, seen)
    }
    /// The rule itself, over what was seen of every change.
    pub fn judge(measure: &Measure, seen: Vec<Seen>) -> Self {
        let mut verdict = Self { measure: measure.clone(), seen, trust: Trust::NotTested };
        let (tested, agreed) = (verdict.clear().count(), verdict.agreed());
        if tested >= MIN_CLEAR {
            verdict.trust = if agreed * 5 >= tested * 4 && verdict.false_promotions().next().is_none() { Trust::Trusted } else { Trust::NotTrusted };
        }
        verdict
    }
    fn clear(&self) -> impl Iterator<Item = &Seen> { self.seen.iter().filter(|seen| seen.reference.clear) }
    fn agreed(&self) -> usize { self.clear().filter(|seen| seen.agrees()).count() }
    fn false_promotions(&self) -> impl Iterator<Item = &str> {
        self.seen.iter().filter(|seen| seen.falsely_promoted(self.measure.worse)).map(|seen| seen.change.as_str())
    }

    pub fn line(&self) -> String {
        let promoted: String = self.false_promotions().map(|name| format!(" {name}")).collect();
        format!("{}: {} clear effects, {} agree, false promotions:{}: {}", self.measure.name, self.clear().count(), self.agreed(),
            if promoted.is_empty() { " none" } else { &promoted },
            match self.trust { Trust::Trusted => "trusted", Trust::NotTrusted => "NOT trusted", Trust::NotTested => "not tested" })
    }

    /// Spearman's rank correlation of the two profiles over every change both saw. It decides nothing.
    pub fn rank_agreement(&self) -> Option<f64> {
        let both: Vec<_> = self.seen.iter().filter(|seen| seen.reference.pairs > 0 && seen.candidate.pairs > 0).collect();
        let ranks = |values: Vec<f64>| -> Vec<f64> {
            values.iter().map(|value| {
                let below = values.iter().filter(|other| *other < value).count() as f64;
                let equal = values.iter().filter(|other| *other == value).count() as f64;
                below + (equal + 1.0) / 2.0
            }).collect()
        };
        let (left, right) = (ranks(both.iter().map(|seen| seen.reference.mean).collect()), ranks(both.iter().map(|seen| seen.candidate.mean).collect()));
        let middle = (both.len() as f64 + 1.0) / 2.0;
        let product = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| (x - middle) * (y - middle)).sum::<f64>();
        let spread = (product(&left, &left) * product(&right, &right)).sqrt();
        (spread > 0.0).then(|| product(&left, &right) / spread)
    }

    /// The clear effects as simlib judges them, one record a change. To accept a change is to find it clearly for the better.
    fn evaluation(&self, worlds: &Worlds, target: &EvaluationTarget, seeds: &[SeedPair]) -> Result<MetricEvaluation> {
        let accept = |effect: &Effect| if effect.clear && self.measure.worse.gain(effect.mean) > 0.0 { Decision::Accept } else { Decision::Reject };
        let cost = |profile: &str, change: &str| ResourceUsage {
            cpu_millis: (seeds.iter().map(|pair| worlds.micros(profile, change, pair.control_seed)).sum::<f64>() / 1000.0) as u64,
            actions: seeds.len() as u64,
        };
        let mut records = Vec::new();
        for (index, seen) in self.clear().enumerate() {
            let candidate = &seen.candidate;
            let (spent, cheaper) = (cost(REFERENCE, &seen.change), cost(CANDIDATE, &seen.change));
            records.push(PairedRecord {
                pair: SeedPair::matched(index as u64),
                reference: ArmObservation::measured(seen.reference.mean, accept(&seen.reference), spent),
                candidate: if candidate.pairs == 0 { ArmObservation::missing(cheaper) } else {
                    ArmObservation::measured_with_interval(candidate.mean, accept(candidate),
                        Interval { lower: candidate.mean - candidate.half_width, upper: candidate.mean + candidate.half_width }, cheaper)
                },
            });
        }
        let mut evaluation = evaluate(target, &records, &WEIGHTS)?;
        // simlib asks that the evaluated units be the sealed seeds. Here each record already sums up all of them.
        evaluation.units = seeds.to_vec();
        Ok(evaluation)
    }
}

const WEIGHTS: UtilityWeights = UtilityWeights { true_accept: 1.0, true_reject: 1.0, false_accept: -1.0, false_reject: 0.0 };

/// The trust rule in simlib's terms. What the rule reports without judging has no limit here either.
fn thresholds(worse: Worse) -> Thresholds {
    Thresholds {
        max_effect_size_error: NO_LIMIT,
        min_sign_agreement: MIN_AGREEMENT,
        max_false_acceptance_rate: if worse == Worse::Neither { 1.0 } else { 0.0 },
        max_false_rejection_rate: 1.0,
        min_interval_coverage: 0.0,
        min_decision_utility_ratio: 0.0,
        // The scripts time a world by the clock, which another load on the host moves. Cost is reported, and no part of trust.
        max_cpu_cost_ratio: NO_LIMIT,
        max_action_cost_ratio: 1.0,
        max_missing_fraction: 0.0,
        utility: WEIGHTS,
    }
}

/// Prints the table and verdicts the scripts have always printed.
pub fn table(worlds: &Worlds, measures: &[Measure]) -> String {
    let mark = |clear: bool| if clear { "yes" } else { "-" };
    let mut text = String::from("measure\tchange\treference\t±\tclear\taccelerated\t±\tclear\tagrees\n");
    let verdicts: Vec<_> = measures.iter().enumerate().map(|(index, measure)| Verdict::of(worlds, measure, index)).collect();
    for verdict in &verdicts {
        for seen in &verdict.seen {
            let (reference, candidate) = (&seen.reference, &seen.candidate);
            let agrees = if !reference.clear { "-" } else if seen.agrees() { "yes" } else { "NO" };
            writeln!(text, "{}\t{}\t{:.1}\t{:.1}\t{}\t{:.1}\t{:.1}\t{}\t{agrees}", verdict.measure.name, seen.change, reference.mean,
                reference.half_width, mark(reference.clear), candidate.mean, candidate.half_width, mark(candidate.clear)).expect("text grows");
        }
    }
    text.push('\n');
    for verdict in &verdicts {
        writeln!(text, "{}", verdict.line()).expect("text grows");
    }
    let mean = |profile| { let (count, micros) = worlds.spent(profile); if count == 0 { 0.0 } else { micros / count as f64 / 1e6 } };
    writeln!(text, "simulation time a world: reference {:.1} s, accelerated {:.1} s", mean(REFERENCE), mean(CANDIDATE)).expect("text grows");
    text
}

/// A declared world that has no row, or a row nobody declared.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Gap { pub profile: String, pub arm: String, pub seed: u64 }

/// What the certificate for one measure came to.
#[derive(Clone, Debug, Serialize)]
pub struct Judged {
    pub measure: String,
    pub domain: String,
    pub trust: Trust,
    pub clear_effects: usize,
    pub agreed: usize,
    pub false_promotions: Vec<String>,
    pub rank_agreement: Option<f64>,
    /// The mean error in size of the clear effects, in standard deviations of the reference's.
    pub effect_size_error: Option<f64>,
    /// The share of clear reference effects inside the cheaper profile's interval.
    pub interval_coverage: Option<f64>,
    pub certificate: Option<String>,
    /// Why there is no certificate.
    pub refused: Vec<String>,
}

/// A study with the worlds it recorded.
pub struct Corpus { pub study: Study, pub identity: Identity, pub changes: Vec<String>, pub worlds: Worlds }

impl Study {
    pub fn validate(&self) -> Result<()> {
        if self.format != STUDY_FORMAT { return Err(format!("study format {} is not {STUDY_FORMAT}", self.format).into()); }
        if self.measures.is_empty() || self.worlds.days == 0 || self.worlds.players == 0 { return Err("a study needs measures, people and days".into()); }
        if self.candidate == REFERENCE { return Err("a study judges a profile against the reference, not the reference against itself".into()); }
        self.seeds.catalog(&self.name, self.version)?;
        self.key(&Question { engine: "e".into(), content: "c".into(), candidate: self.candidate.clone(), candidate_digest: "0".repeat(64), class: self.class.clone(), worlds: self.worlds, measure: self.measures[0].name.clone() })?;
        Ok(())
    }

    /// Everything a certificate is bound to, as this study would name it for a question.
    fn key(&self, question: &Question) -> Result<CertificateKey> {
        let measure = self.measures.iter().find(|measure| measure.name == question.measure)
            .ok_or_else(|| format!("the study does not measure {}", question.measure))?;
        let digest = question.candidate_digest.get(..16).ok_or("a profile's digest is too short")?;
        let Setting { players, floors, grown_days, days } = question.worlds;
        let direction = if measure.worse == Worse::More { MetricDirection::LowerIsBetter } else { MetricDirection::HigherIsBetter };
        Ok(CertificateKey {
            engine: EngineIdentity { name: "aincrad2".into(), version: question.engine.clone() },
            ruleset: RulesetIdentity { name: "content".into(), version: question.content.clone() },
            // simlib lets a screening profile be judged on tuning seeds only. The trust rule wants seeds nobody tuned on,
            // which simlib gives the other kind alone. The name keeps it from passing for the game's own profile.
            profile: Profile::production_adaptive(&format!("research-only:{}:{digest}", question.candidate))?,
            scenario_population: ScenarioPopulation::new(&format!("people{players}.floors{floors}.day{grown_days}"))?,
            horizon: Horizon::new(u64::from(days) * u64::from(a2_base::time::MINUTES_PER_DAY))?,
            metric: MetricIdentity::new(&measure.name, MetricClass::DecisionSupport, direction)?,
            intervention_class: InterventionClass::new(&question.class)?,
            split: SplitIdentity::new(&self.name, self.version)?,
        })
    }
}

impl Corpus {
    /// The worlds the study declared and did not get, and those it got and never declared.
    pub fn gaps(&self) -> (Vec<Gap>, Vec<Gap>) {
        let arms: Vec<_> = std::iter::once(UNCHANGED).chain(self.changes.iter().map(String::as_str)).collect();
        let declared = &self.study.seeds.confirmation;
        let gap = |profile: &str, arm: &str, seed: u64| Gap { profile: profile.into(), arm: arm.into(), seed };
        let (mut missing, mut undeclared) = (Vec::new(), Vec::new());
        for profile in [REFERENCE, CANDIDATE] {
            for arm in &arms { for &seed in declared { if !self.worlds.has(profile, arm, seed) { missing.push(gap(profile, arm, seed)); } } }
            for arm in self.worlds.arms() { for &seed in self.worlds.seeds() {
                if self.worlds.has(profile, arm, seed) && !(arms.contains(&arm.as_str()) && declared.contains(&seed)) { undeclared.push(gap(profile, arm, seed)); }
            } }
        }
        (missing, undeclared)
    }

    fn question(&self, measure: &str) -> Question {
        Question { engine: self.identity.engine.clone(), content: self.identity.content.clone(), candidate: self.study.candidate.clone(),
            candidate_digest: self.identity.candidate.clone(), class: self.study.class.clone(), worlds: self.study.worlds, measure: measure.into() }
    }

    /// Judges every measure, and certifies those that are trusted on complete and two-sided evidence.
    pub fn judge(&self) -> Result<(Vec<Judged>, CertificateRegistry)> {
        self.study.validate()?;
        let catalog = self.study.seeds.catalog(&self.study.name, self.study.version)?;
        let seeds = catalog.pairs_for(CONFIRMATION);
        let (missing, undeclared) = self.gaps();
        let mut registry = CertificateRegistry::new();
        let mut judged = Vec::new();
        for (index, measure) in self.study.measures.iter().enumerate() {
            let verdict = Verdict::of(&self.worlds, measure, index);
            let mut refused = Vec::new();
            if !missing.is_empty() { refused.push(format!("{} of the declared worlds are missing", missing.len())); }
            if !undeclared.is_empty() { refused.push(format!("{} worlds were never declared", undeclared.len())); }
            if let Some(reason) = &measure.withheld { refused.push(format!("withheld: {reason}")); }
            match verdict.trust {
                Trust::Trusted => {}
                Trust::NotTrusted => refused.push("the trust rule fails".into()),
                Trust::NotTested => refused.push(format!("fewer than {MIN_CLEAR} clear effects")),
            }
            let key = self.study.key(&self.question(&measure.name))?;
            let evaluation = if verdict.clear().count() < sim_fidelity::MIN_USABLE_PAIRS { None } else {
                match verdict.evaluation(&self.worlds, &key.target(), seeds) {
                    Ok(evaluation) => Some(evaluation),
                    Err(error) if matches!(error.downcast_ref(), Some(FidelityError::InsufficientUsablePairs { .. } | FidelityError::ZeroReferenceSpread)) => { refused.push(error.to_string()); None }
                    Err(error) => return Err(error),
                }
            };
            let mut certificate = None;
            if let Some(evaluation) = &evaluation {
                let policy = PromotionPolicy::new(thresholds(measure.worse))?;
                match policy.assess(&key, &SplitBinding::new(&catalog, CONFIRMATION), evaluation)? {
                    PromotionOutcome::Rejected { reasons } => refused.extend(reasons.iter().map(ToString::to_string)),
                    PromotionOutcome::Promoted { certificate: issued } if refused.is_empty() => {
                        certificate = Some(issued.digest().to_owned());
                        registry.insert(*issued);
                    }
                    PromotionOutcome::Promoted { .. } => {}
                }
            }
            judged.push(Judged {
                measure: measure.name.clone(), domain: measure.domain.clone(), trust: verdict.trust,
                clear_effects: verdict.clear().count(), agreed: verdict.agreed(),
                false_promotions: verdict.false_promotions().map(Into::into).collect(), rank_agreement: verdict.rank_agreement(),
                effect_size_error: evaluation.as_ref().map(|found| found.effect_size_error),
                interval_coverage: evaluation.as_ref().and_then(|found| found.interval.rate), certificate, refused,
            });
        }
        Ok((judged, registry))
    }

    /// The certificate that answers a question, or why it has to go to the reference.
    pub fn ask(&self, question: &Question) -> Result<std::result::Result<String, String>> {
        let Some(measure) = self.study.measures.iter().find(|measure| measure.name == question.measure) else {
            return Ok(Err(format!("uncertified-metric metric={}", question.measure)));
        };
        let (_, registry) = self.judge()?;
        Ok(match registry.select(&self.study.key(question)?, &thresholds(measure.worse)) {
            FidelitySelection::Certified(certificate) => Ok(certificate.digest().to_owned()),
            FidelitySelection::ReferenceFallback { reason } => Err(reason.to_string()),
        })
    }

    /// One change under one profile as a simlib experiment, read from the recorded worlds. A world that is missing stays in
    /// the count as a failed run. simlib's own estimates stand beside the trust rule's and decide nothing.
    pub fn experiment(&self, profile: &str, change: &str, machine: &str) -> Result<ExperimentReport> {
        let catalog = self.study.seeds.catalog(&self.study.name, self.study.version)?;
        let blake3 = |value: &str| Digest { algorithm: "blake3".into(), value: value.into() };
        let budget = ResourceBudget { cpu_millis: WORLD_BUDGET_MILLIS * (1 + self.changes.iter().filter(|arm| is_control(arm)).count() as u64), actions: 1 };
        let Setting { players, floors, grown_days, days } = self.study.worlds;
        let manifest = ExperimentManifest::validate(ManifestSpec {
            schema: MANIFEST_SCHEMA.into(),
            schema_version: MANIFEST_SCHEMA_VERSION,
            engine: EngineIdentity { name: "aincrad2".into(), version: self.identity.engine.clone() },
            ruleset: RulesetIdentity { name: "changes".into(), version: self.identity.changes.clone() },
            // Every arm of a seed starts from the world its seed, engine and pack grow to, so the setting names it.
            initial_checkpoint_digest: Digest::fnv1a64(format!("{} {} {players} {floors} {grown_days}", self.identity.engine, self.identity.content).as_bytes()),
            initial_content_digest: blake3(&self.identity.content),
            intervention: Arm { id: change.into(), description: format!("{change} of {}", self.study.changes) },
            control: Arm { id: UNCHANGED.into(), description: "the mean of the unchanged world and the controls".into() },
            split: catalog.declaration(CONFIRMATION),
            seed_population: catalog.pairs_for(CONFIRMATION).to_vec(),
            rng_namespace: RngNamespace { name: "aincrad2-keyed-pcg32".into(), version: 1 },
            fidelity: if profile == REFERENCE { Fidelity::Reference } else { Fidelity::Approximate { profile: format!("{}:{}", self.study.candidate, self.identity.candidate) } },
            metrics: self.study.measures.iter().map(|measure| MetricSpec {
                name: measure.name.clone(), unit: measure.domain.clone(),
                direction: if measure.worse == Worse::More { MetricDirection::LowerIsBetter } else { MetricDirection::HigherIsBetter }, valid_range: None,
            }).collect(),
            budgets: ArmBudgets { intervention: budget, control: budget },
            stopping_rule: StoppingRule::FixedHorizon { steps: u64::from(days) * u64::from(a2_base::time::MINUTES_PER_DAY) },
            uncertainty: UncertaintyMethod { bootstrap_resamples: 2000, confidence_level: 0.95, bootstrap_seed: 1, multiple_comparison: MultipleComparison::HolmBonferroni },
            decision_threshold: DecisionThreshold { alpha: 0.05, practical_effect: 0.0, min_valid_pair_fraction: 1.0 },
            estimator: EstimatorVersion::StandardV1,
            environment: EnvironmentSpec { target: std::env::consts::ARCH.into(), toolchain: self.identity.executable.clone(), offline: true },
            provenance: ProvenanceSpec { origin: self.study.name.clone(), license: "unpublished".into() },
        })?;
        let world = |manifest: &ExperimentManifest, task: &WorldTask| {
            let (seed, control) = (task.seed(), task.arm_id(manifest) == UNCHANGED);
            let micros = if control { self.worlds.control_micros(profile, seed) } else { self.worlds.micros(profile, change, seed) };
            let usage = ResourceUsage { cpu_millis: (micros / 1000.0) as u64, actions: 1 };
            let values = self.study.measures.iter().enumerate().map(|(index, measure)| {
                let value = if control { self.worlds.control(profile, seed, index) } else { self.worlds.value(profile, change, seed, index) };
                Some((measure.name.clone(), value?))
            }).collect::<Option<_>>();
            values.map_or_else(|| WorldOutcome::failed("no-recorded-world", usage), |values| WorldOutcome::completed(values, usage))
        };
        Ok(run_experiment(&manifest, &catalog, &world, &ExecutionOptions::serial(machine))?)
    }
}

/// The scripts stop a world of the first corpus after this long, eight of them to a call.
const WORLD_BUDGET_MILLIS: u64 = 1_800_000;
