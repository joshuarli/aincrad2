//! The table of worlds an experiment recorded, and what a change did to them.
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::Result;

/// The arm whose worlds were left as they are.
pub const UNCHANGED: &str = "unchanged";
/// Two-sided 95 percent points of the t distribution, by the number of pairs, from two pairs up. More pairs take 2.
const STUDENT: [f64; 15] = [12.706, 4.303, 3.182, 2.776, 2.571, 2.447, 2.365, 2.306, 2.262, 2.228, 2.201, 2.179, 2.160, 2.145, 2.131];

/// Whether an arm is a control: `unchanged`, or a change too small to matter that sets the run on another course.
/// Controls are averaged, so that a change is not measured from one lucky run.
pub fn is_control(arm: &str) -> bool { arm == UNCHANGED || arm.starts_with("control-") }

/// Which way a measure is worse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Worse { Fewer, More, Neither }

impl Worse {
    /// The effect with its sign turned so that more is better. A measure that is worse neither way keeps its sign.
    pub const fn gain(self, effect: f64) -> f64 { match self { Self::More => -effect, Self::Fewer | Self::Neither => effect } }
}

/// One thing measured of a world, and the domain it speaks for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Measure {
    pub name: String,
    pub domain: String,
    pub worse: Worse,
    /// Why a pass here earns no certificate, said beforehand: the domain failed another corpus, for one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub withheld: Option<String>,
}

#[derive(Clone, Debug)]
struct Row { values: Vec<f64>, micros: f64 }

/// Every recorded world by profile, arm and seed.
#[derive(Clone, Debug, Default)]
pub struct Worlds { rows: BTreeMap<(String, String, u64), Row>, arms: Vec<String>, seeds: BTreeSet<u64> }

/// What a change did under one profile: the mean over seeds of its worlds less the mean of the controls' of the same seed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Effect { pub pairs: usize, pub mean: f64, pub half_width: f64, pub clear: bool }

impl Worlds {
    /// Reads rows of profile, arm, seed, the measures in order and the simulation's microseconds.
    pub fn parse(text: &str, measures: usize) -> Result<Self> {
        let mut worlds = Self::default();
        for (index, line) in text.lines().enumerate() {
            let fields: Vec<_> = line.split('\t').collect();
            let at = |reason: &str| format!("world table line {}: {reason}", index + 1);
            if fields.len() != measures + 4 { return Err(at(&format!("{} fields where {} were expected", fields.len(), measures + 4)).into()); }
            let numbers = fields[3..].iter().map(|field| field.parse::<f64>().ok().filter(|value| value.is_finite()))
                .collect::<Option<Vec<_>>>().ok_or_else(|| at("a measure is not a number"))?;
            let seed = fields[2].parse().map_err(|_| at("the seed is not a number"))?;
            let row = Row { values: numbers[..measures].to_vec(), micros: numbers[measures] };
            if !worlds.arms.iter().any(|arm| arm == fields[1]) { worlds.arms.push(fields[1].into()); }
            worlds.seeds.insert(seed);
            if worlds.rows.insert((fields[0].into(), fields[1].into(), seed), row).is_some() {
                return Err(at("this world is already in the table").into());
            }
        }
        Ok(worlds)
    }

    /// The arms in the order of the table.
    pub fn arms(&self) -> &[String] { &self.arms }
    pub fn seeds(&self) -> &BTreeSet<u64> { &self.seeds }
    /// The changes in the order of the table, without the controls.
    pub fn changes(&self) -> impl Iterator<Item = &str> { self.arms.iter().map(String::as_str).filter(|arm| !is_control(arm)) }

    pub fn has(&self, profile: &str, arm: &str, seed: u64) -> bool { self.row(profile, arm, seed).is_some() }
    pub fn value(&self, profile: &str, arm: &str, seed: u64, measure: usize) -> Option<f64> {
        self.row(profile, arm, seed).map(|row| row.values[measure])
    }
    fn row(&self, profile: &str, arm: &str, seed: u64) -> Option<&Row> {
        self.rows.get(&(profile.to_owned(), arm.to_owned(), seed))
    }

    /// The mean of a seed's controls under a profile.
    pub fn control(&self, profile: &str, seed: u64, measure: usize) -> Option<f64> {
        let values: Vec<_> = self.arms.iter().filter(|arm| is_control(arm)).filter_map(|arm| self.value(profile, arm, seed, measure)).collect();
        (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
    }

    /// Time spent on one world, and on all controls of a seed for the control's side.
    pub fn micros(&self, profile: &str, arm: &str, seed: u64) -> f64 { self.row(profile, arm, seed).map_or(0.0, |row| row.micros) }
    pub fn control_micros(&self, profile: &str, seed: u64) -> f64 {
        self.arms.iter().filter(|arm| is_control(arm)).map(|arm| self.micros(profile, arm, seed)).sum()
    }
    /// A profile's worlds and the time they took together.
    pub fn spent(&self, profile: &str) -> (usize, f64) {
        self.rows.iter().filter(|((held, ..), _)| held == profile).fold((0, 0.0), |(count, sum), (_, row)| (count + 1, sum + row.micros))
    }

    /// An effect is clear when the two-sided 95 percent interval of its paired differences excludes zero.
    pub fn effect(&self, profile: &str, change: &str, measure: usize) -> Effect {
        let differences: Vec<_> = self.seeds.iter().filter_map(|&seed| {
            Some(self.value(profile, change, seed, measure)? - self.control(profile, seed, measure)?)
        }).collect();
        let pairs = differences.len();
        if pairs == 0 { return Effect::default(); }
        let count = pairs as f64;
        let mean = differences.iter().sum::<f64>() / count;
        if pairs == 1 { return Effect { pairs, mean, ..Effect::default() }; }
        let square = differences.iter().map(|difference| difference * difference).sum::<f64>();
        // Equal differences can leave a rounding error below zero.
        let error = ((square - count * mean * mean).max(0.0) / (count - 1.0) / count).sqrt();
        let half_width = error * STUDENT.get(pairs - 2).copied().unwrap_or(2.0);
        Effect { pairs, mean, half_width, clear: mean != 0.0 && mean.abs() >= half_width }
    }
}
