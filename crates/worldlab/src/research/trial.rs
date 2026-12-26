//! A trial: one change against the unchanged world on fresh seeds, judged by a rule written before its first world.
//!
//! This is the form of the questions in experiments/opening/README.md. The rule there decides, in whole people and floors
//! summed over the seeds, and nothing else does. A world that failed, was stopped or is missing stays in the count, and a
//! rule that needs it is undecided: nothing passes by worlds that did not come.
use std::collections::BTreeMap;

use a2_content::Content;
use a2_sim::World;
use a2_sim::state::Life;
use serde::{Deserialize, Serialize};
use sim_experiment::executor::{WorldOutcome, WorldTask};
use sim_experiment::manifest::{Arm, ExperimentManifest, Fidelity, ResourceUsage};
use sim_experiment::report::ExperimentReport;

use super::trust::{REFERENCE, Setting};
use super::worlds::UNCHANGED;
use super::{Design, Seeds, Worse};
use crate::{Result, ready::Census};

const FORMAT: u32 = 1;
/// More than a world of a thousand people has ever taken.
const BUDGET_MILLIS: u64 = 8 * 3_600_000;
const DAY: u32 = a2_base::time::MINUTES_PER_DAY;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trial {
    pub format: u32,
    pub name: String,
    pub version: u32,
    /// The kind of change, as a certificate would name it.
    pub class: String,
    pub profile: String,
    /// The name of the changed arm. The other is `unchanged`.
    pub change: String,
    pub worlds: Setting,
    pub seeds: Seeds,
    pub measures: Vec<Measured>,
    pub rule: Vec<Clause>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Measured { pub name: String, pub domain: String, pub worse: Worse, pub read: Read }

/// What a measure reads from the world on its last day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Read {
    /// Deaths from the beginning of the first day to the beginning of the second.
    Deaths(u32, u32),
    /// Floors whose lord has fallen.
    Floors,
    /// Living people at or above the level the next lord asks.
    Ready,
    /// The day a floor's lord fell, with its fraction, if he has.
    FloorDay(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Over {
    /// All seeds together.
    Sum,
    /// All seeds together, for a bound on one world.
    Mean,
    /// Every seed by itself.
    Each,
}

/// One thing the change has to do. All must hold.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clause {
    pub measure: String,
    pub over: Over,
    #[serde(flatten)]
    pub bound: Bound,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Bound {
    /// At most this many thousandths of the unchanged worlds'.
    AtMostShare(u32),
    /// At least the unchanged worlds' and this many more, or fewer below zero.
    AtLeastMore(i32),
    /// From the first to the second, both included, whatever the unchanged worlds did.
    Between(u32, u32),
}

/// What one try at a world cost, each by itself. What nobody measured is absent and never nought.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cost {
    pub cpu_millis: Option<u64>,
    pub wall_millis: Option<u64>,
    pub peak_kib: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "status", content = "reason")]
pub enum Status {
    /// Begun, and no end recorded: what a try that was stopped leaves behind.
    Running,
    Completed,
    /// The program ended in error. The same seed would end so again, so it is not tried again.
    Failed(String),
    /// Finished, but not a world this trial froze.
    Invalid(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attempt { #[serde(flatten)] pub status: Status, pub cost: Cost }

/// Every try at one world. The last one counts, and what the others cost is spent all the same.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt { pub attempts: Vec<Attempt> }

/// A world of the trial: its receipt, and what was read from it if it completed. A measure is `None` when the thing never happened.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Run { pub receipt: Receipt, pub values: Option<Vec<Option<f64>>> }

/// The runs by arm and seed.
pub type Runs = BTreeMap<(String, u64), Run>;

/// What the frozen trial ran with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Frozen {
    /// The digest of the trial as it was written down.
    pub trial: String,
    /// The engine both releases were built for.
    pub engine: String,
    /// The digest of the program that runs the worlds.
    pub program: String,
    /// The release of each arm.
    pub releases: BTreeMap<String, String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Holds { Yes, No, Undecided }

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Judged { pub clause: Clause, pub holds: Holds, pub unchanged: Option<f64>, pub changed: Option<f64>, pub reason: Option<String> }

impl Status {
    fn completed(&self) -> bool { *self == Self::Completed }
}

impl Receipt {
    pub fn last(&self) -> Option<&Status> { self.attempts.last().map(|attempt| &attempt.status) }
    /// A world is due when it has no end of its own yet.
    pub fn due(&self) -> bool { matches!(self.last(), None | Some(Status::Running)) }
    /// What all tries cost together, and how many of them went unmeasured.
    pub fn spent(&self, read: impl Fn(&Cost) -> Option<u64>) -> (u64, usize) {
        self.attempts.iter().fold((0, 0), |(sum, unknown), attempt| read(&attempt.cost).map_or((sum, unknown + 1), |value| (sum + value, unknown)))
    }
}

impl Run {
    fn code(&self) -> &'static str {
        match self.receipt.last() {
            None => "missing",
            Some(Status::Running) => "interrupted",
            Some(Status::Failed(_)) => "failed",
            Some(Status::Invalid(_)) => "invalid",
            Some(Status::Completed) => if self.values.is_some() { "completed" } else { "unread" },
        }
    }
}

impl Read {
    /// Reads the world on the last day of its trial.
    pub fn of(self, world: &World, content: &Content) -> Option<f64> {
        let fell = |floor: &a2_content::FloorDef| Some(world.bosses[floor.boss?.index()].fallen?.0.0);
        Some(match self {
            Self::Deaths(from, to) => count(world.players.iter().filter(|player| matches!(player.life, Life::Dead { at, .. } if (from * DAY..to * DAY).contains(&at.0)))),
            Self::Floors => count(content.floors.iter().filter(|floor| fell(floor).is_some())),
            Self::Ready => f64::from(u32::try_from(Census::of(world).stock()).ok()?),
            Self::FloorDay(number) => f64::from(content.floors.iter().find(|floor| floor.number == number).and_then(fell)?) / f64::from(DAY),
        })
    }
}
fn count(found: impl Iterator) -> f64 { f64::from(u32::try_from(found.count()).expect("a world holds fewer people")) }

impl Trial {
    pub fn validate(&self) -> Result<()> {
        if self.format != FORMAT { return Err(format!("trial format {} is not {FORMAT}", self.format).into()); }
        if self.change == UNCHANGED || self.change.is_empty() { return Err("a trial needs a change by a name of its own".into()); }
        if self.worlds.players == 0 || self.worlds.days == 0 || self.measures.is_empty() || self.rule.is_empty() { return Err("a trial needs people, days, measures and a rule".into()); }
        if self.worlds.grown_days != 0 { return Err("a trial runs its worlds from their first day".into()); }
        for (index, measure) in self.measures.iter().enumerate() {
            if self.measures[..index].iter().any(|other| other.name == measure.name) { return Err(format!("{} is measured twice", measure.name).into()); }
            match measure.read {
                Read::Deaths(from, to) if from >= to || to > self.worlds.days => return Err(format!("{} asks for days the worlds do not have", measure.name).into()),
                Read::FloorDay(floor) if floor == 0 || u32::from(floor) > self.worlds.floors => return Err(format!("{} asks for a floor the worlds do not have", measure.name).into()),
                _ => {}
            }
        }
        for clause in &self.rule {
            self.index(&clause.measure)?;
            match (clause.bound, clause.over) {
                (Bound::Between(low, high), Over::Each | Over::Mean) if low <= high => {}
                (Bound::Between(..), _) => return Err(format!("the bounds on {} are for each world or the mean, lower first", clause.measure).into()),
                (_, Over::Mean) => return Err(format!("{} is compared by sum or each", clause.measure).into()),
                _ => {}
            }
        }
        self.seeds.catalog(&self.name, self.version)?;
        Ok(())
    }
    fn index(&self, measure: &str) -> Result<usize> {
        self.measures.iter().position(|known| known.name == measure).ok_or_else(|| format!("the rule asks for {measure}, which is not measured").into())
    }
    pub fn arms(&self) -> [&str; 2] { [UNCHANGED, &self.change] }
    /// The worlds to run, both arms of a seed after one another.
    pub fn jobs(&self) -> impl Iterator<Item = (&str, u64)> {
        self.seeds.confirmation.iter().flat_map(|&seed| self.arms().map(|arm| (arm, seed)))
    }
    pub fn read(&self, world: &World) -> Vec<Option<f64>> {
        self.measures.iter().map(|measure| measure.read.of(world, &world.content)).collect()
    }

    /// Whether each clause holds.
    pub fn judge(&self, runs: &Runs) -> Result<Vec<Judged>> {
        self.rule.iter().map(|clause| {
            let index = self.index(&clause.measure)?;
            let seeds = &self.seeds.confirmation;
            // The worlds of a sum that did not come leave it unknown. A thing that never happened in a world that did is a fact.
            let missing: Vec<_> = self.jobs().filter(|(arm, seed)| !(matches!(clause.bound, Bound::Between(..)) && *arm == UNCHANGED) && value(runs, arm, *seed, index).is_none())
                .map(|(arm, seed)| format!("{arm} {seed}")).collect();
            let of = |arm: &str, seed: u64| value(runs, arm, seed, index).flatten();
            let sum = |arm: &str| seeds.iter().map(|&seed| of(arm, seed)).sum::<Option<f64>>();
            let (unchanged, changed) = (sum(UNCHANGED), sum(&self.change));
            let judged = |holds, reason| Ok(Judged { clause: clause.clone(), holds, unchanged, changed, reason });
            let pairs: Vec<_> = match clause.over {
                Over::Sum => vec![(unchanged, changed)],
                Over::Mean => vec![(None, changed.map(|sum| sum / seeds.len() as f64))],
                Over::Each => seeds.iter().map(|&seed| (of(UNCHANGED, seed), of(&self.change, seed))).collect(),
            };
            // One world outside a bound on each breaks it, whatever the missing ones would have done.
            let broken = clause.over == Over::Each && seeds.iter().zip(&pairs).any(|(&seed, pair)| value(runs, &self.change, seed, index).is_some() && (value(runs, UNCHANGED, seed, index).is_some() || matches!(clause.bound, Bound::Between(..))) && !clause.bound.holds(*pair));
            if broken { return judged(Holds::No, None); }
            if !missing.is_empty() { return judged(Holds::Undecided, Some(format!("no world for {}", missing.join(", ")))); }
            judged(if pairs.iter().all(|&pair| clause.bound.holds(pair)) { Holds::Yes } else { Holds::No }, None)
        }).collect()
    }

    /// The verdict of the whole rule: one broken clause breaks it, and one undecided leaves it so.
    pub fn verdict(judged: &[Judged]) -> Holds {
        if judged.iter().any(|clause| clause.holds == Holds::No) { Holds::No }
        else if judged.iter().any(|clause| clause.holds == Holds::Undecided) { Holds::Undecided }
        else { Holds::Yes }
    }

    /// The trial as a simlib experiment. Every declared world is in it, with the reason when it did not complete.
    pub fn experiment(&self, frozen: &Frozen, runs: &Runs, machine: &str) -> Result<ExperimentReport> {
        let catalog = self.seeds.catalog(&self.name, self.version)?;
        let Setting { players, floors, grown_days, days } = self.worlds;
        let release = |arm: &str| frozen.releases.get(arm).map(String::as_str).ok_or_else(|| format!("no release was frozen for {arm}"));
        let design = Design {
            catalog: &catalog, origin: &frozen.trial, engine: &frozen.engine, executable: &frozen.program, content: release(UNCHANGED)?, ruleset: release(&self.change)?,
            start: format!("{} {} {players} {floors} {grown_days}", frozen.engine, release(UNCHANGED)?),
            intervention: Arm { id: self.change.clone(), description: format!("{} of {}", self.change, self.name) },
            control: Arm { id: UNCHANGED.into(), description: "the unchanged world".into() },
            fidelity: if self.profile == REFERENCE { Fidelity::Reference } else { Fidelity::Approximate { profile: self.profile.clone() } },
            metrics: self.measures.iter().map(|measure| super::metric(&measure.name, &measure.domain, measure.worse)).collect(),
            days, budget_millis: BUDGET_MILLIS,
        };
        let absent = Run::default();
        let world = |manifest: &ExperimentManifest, task: &WorldTask| {
            let run = runs.get(&(task.arm_id(manifest).to_owned(), task.seed())).unwrap_or(&absent);
            // simlib has no word for a cost nobody measured. Our own record beside this one keeps the difference.
            let usage = ResourceUsage { cpu_millis: run.receipt.spent(|cost| cost.cpu_millis).0, actions: 1 };
            match run.values.as_ref().filter(|_| run.receipt.last().is_some_and(Status::completed)) {
                Some(values) => WorldOutcome::completed(self.measures.iter().zip(values).filter_map(|(measure, value)| Some((measure.name.clone(), (*value)?))).collect(), usage),
                None => WorldOutcome::failed(run.code(), usage),
            }
        };
        design.run(machine, &world)
    }

    /// The table of worlds and the verdict, for a person.
    pub fn table(&self, runs: &Runs, judged: &[Judged]) -> String {
        let absent = Run::default();
        let mut text = format!("arm\tseed\tworld\t{}\ttries\tCPU s\twall s\tpeak MiB\n", self.measures.iter().map(|measure| measure.name.as_str()).collect::<Vec<_>>().join("\t"));
        for (arm, seed) in self.jobs() {
            let run = runs.get(&(arm.to_owned(), seed)).unwrap_or(&absent);
            let values = (0..self.measures.len()).map(|index| run.values.as_ref().map_or("?".into(), |values| shown(values[index]))).collect::<Vec<_>>().join("\t");
            let spent = |read: fn(&Cost) -> Option<u64>| match run.receipt.spent(read) { (_, unknown) if unknown > 0 || run.receipt.attempts.is_empty() => "?".into(), (sum, _) => format!("{:.1}", sum as f64 / 1000.0) };
            let peak = run.receipt.attempts.iter().filter_map(|attempt| attempt.cost.peak_kib).max().map_or("?".into(), |peak| (peak / 1024).to_string());
            text += &format!("{arm}\t{seed}\t{}\t{values}\t{}\t{}\t{}\t{peak}\n", run.code(), run.receipt.attempts.len(), spent(|cost| cost.cpu_millis), spent(|cost| cost.wall_millis));
        }
        text.push('\n');
        for found in judged {
            let sum = |sum: Option<f64>| sum.map_or("?".into(), |sum| shown(Some(sum)));
            text += &format!("{}: {}, {} unchanged and {} changed over all seeds, asked {}{}\n", found.clause.measure, found.holds.word(), sum(found.unchanged), sum(found.changed), found.clause,
                found.reason.as_ref().map_or(String::new(), |reason| format!(" ({reason})")));
        }
        text + &format!("{} {}\n", self.change, match Self::verdict(judged) { Holds::Yes => "passes", Holds::No => "does not pass", Holds::Undecided => "is undecided" })
    }
}

fn shown(value: Option<f64>) -> String {
    value.map_or("never".into(), |value| if value.fract() == 0.0 { format!("{value}") } else { format!("{value:.1}") })
}

/// Nothing for a world that did not come, and an empty value for a thing that did not happen in one that did.
fn value(runs: &Runs, arm: &str, seed: u64, index: usize) -> Option<Option<f64>> {
    runs.get(&(arm.to_owned(), seed))?.values.as_ref().map(|values| values[index])
}

impl Bound {
    /// Whether the changed value satisfies this beside the unchanged one. What never happened satisfies nothing.
    fn holds(self, (unchanged, changed): (Option<f64>, Option<f64>)) -> bool {
        let Some(changed) = changed else { return false; };
        match self {
            Self::AtMostShare(share) => unchanged.is_some_and(|unchanged| changed * 1000.0 <= unchanged * f64::from(share)),
            Self::AtLeastMore(more) => unchanged.is_some_and(|unchanged| changed >= unchanged + f64::from(more)),
            Self::Between(low, high) => (f64::from(low)..=f64::from(high)).contains(&changed),
        }
    }
}

impl Holds { fn word(self) -> &'static str { match self { Self::Yes => "holds", Self::No => "broken", Self::Undecided => "undecided" } } }

impl std::fmt::Display for Clause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let over = match self.over { Over::Sum => "in all", Over::Mean => "on average", Over::Each => "in each" };
        match self.bound {
            Bound::AtMostShare(share) => write!(f, "at most {share} thousandths of unchanged {over}"),
            Bound::AtLeastMore(more) => write!(f, "at least unchanged {more:+} {over}"),
            Bound::Between(low, high) => write!(f, "{low} to {high} {over}"),
        }
    }
}
