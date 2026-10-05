//! Seed sweeps: run every cell of a scenario over a seed range and count what happened.
//! Balance is judged on these distributions, never on one fight.

use std::collections::BTreeMap;

use a2_battle::record::{Degree, EventKind};
use a2_battle::scenario::{Cell, Scenario};
use a2_battle::{ActorId, LifeState, Outcome, Recorder, SideId, SideResult};
use a2_base::native_parallel;
use serde::Serialize;

use crate::lab::Lab;

/// Counters for one cell. Keys are `<what>.<side name>` so suites assert by name.
#[derive(Clone, Debug, Default, Serialize)]
pub struct CellStats {
    pub cell: String,
    pub vary: Option<i32>,
    pub matrix: BTreeMap<String, String>,
    pub fights: u64,
    pub timeouts: u64,
    pub ticks: u64,
    pub side_wins: BTreeMap<String, u64>,
    pub metrics: BTreeMap<String, i64>,
}

impl CellStats {
    pub fn get(&self, key: &str) -> i64 { self.metrics.get(key).copied().unwrap_or(0) }
    /// Wins of a side as permille of fights that did not time out.
    pub fn win_rate(&self, side: &str) -> i64 {
        (self.side_wins.get(side).copied().unwrap_or(0) * 1000).checked_div(self.fights - self.timeouts).unwrap_or(0) as i64
    }
    /// `numerator / denominator` in permille; 0 when there is nothing to divide by.
    pub fn ratio(&self, numerator: &str, denominator: &str) -> i64 {
        (self.get(numerator) * 1000).checked_div(self.get(denominator)).unwrap_or(0)
    }
    fn add(&mut self, key: String, amount: i64) { *self.metrics.entry(key).or_default() += amount; }
    fn merge(&mut self, other: CellStats) {
        self.fights += other.fights;
        self.timeouts += other.timeouts;
        self.ticks += other.ticks;
        for (side, wins) in other.side_wins { *self.side_wins.entry(side).or_default() += wins; }
        for (key, value) in other.metrics { *self.metrics.entry(key).or_default() += value; }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Sweep {
    pub scenario: String,
    pub seeds: (u64, u64),
    pub runs: Vec<CellStats>,
}

impl Sweep {
    pub fn cell(&self, label: &str) -> &CellStats {
        self.runs.iter().find(|run| run.cell == label).unwrap_or_else(|| panic!("{} has no cell `{label}`; cells: {:?}", self.scenario, self.runs.iter().map(|run| &run.cell).collect::<Vec<_>>()))
    }
}

/// What one fight adds to its cell's counters.
pub fn tally(lab: &Lab, scenario: &Scenario, sides: &[(String, SideId)], actors: &[(String, ActorId)], setup: &a2_battle::Setup, outcome: &Outcome) -> CellStats {
    let name_of = |actor: ActorId| actors.iter().find(|(_, id)| *id == actor).map_or("?", |(name, _)| name.as_str());
    let mut stats = CellStats { fights: 1, timeouts: u64::from(outcome.stalled), ticks: u64::from(outcome.duration), ..CellStats::default() };
    let side_name = |side: SideId| sides.iter().find(|(_, id)| *id == side).map_or("?", |(name, _)| name.as_str());
    let side_of = |actor: ActorId| setup.combatants.iter().find(|combatant| combatant.id == actor).map_or("?", |combatant| side_name(combatant.side));
    let body_of = |actor: ActorId| setup.combatants.iter().find(|combatant| combatant.id == actor).map(|combatant| &lab.pack.bodies[combatant.body.index()]);
    for (side, result) in &outcome.results {
        let name = side_name(*side);
        stats.side_wins.entry(name.to_owned()).or_default();
        if *result == SideResult::Won { *stats.side_wins.get_mut(name).expect("just inserted") += 1; }
        match result {
            SideResult::Fled => stats.add(format!("fled-sides.{name}"), 1),
            SideResult::Surrendered => stats.add(format!("surrendered-sides.{name}"), 1),
            _ => {}
        }
    }
    for carry in &outcome.carryover {
        let side = side_of(carry.actor);
        stats.add(format!("combatants.{side}"), 1);
        match carry.status {
            LifeState::Dead => {
                stats.add(format!("deaths.{side}"), 1);
                // How they died, as far as the carryover can say: out of blood, or not.
                if lab.pack.core.blood.is_some() && carry.blood == 0 { stats.add(format!("bled-out.{side}"), 1); }
            }
            LifeState::Fled => stats.add(format!("fled.{side}"), 1),
            LifeState::Surrendered => stats.add(format!("surrendered.{side}"), 1),
            LifeState::Downed => stats.add(format!("downed.{side}"), 1),
            LifeState::Active => {}
        }
        stats.add(format!("present@{}", name_of(carry.actor)), 1);
        stats.add(format!("permanent-injuries.{side}"), carry.injuries.iter().filter(|injury| injury.permanent).count() as i64);
        stats.add(format!("injuries.{side}"), carry.injuries.len() as i64);
        stats.add(format!("serious-injuries.{side}"), carry.injuries.iter().filter(|injury| !injury.permanent && injury.severity >= 2).count() as i64);
    }
    let limb = lab.pack.core.tag_limb;
    for event in &outcome.log.events {
        match event.kind {
            EventKind::ActionStarted { actor, .. } => stats.add(format!("actions.{}", side_of(actor)), 1),
            EventKind::AttackResolved { attacker, target, location, degree, .. } => {
                let side = side_of(attacker);
                stats.add(format!("attacks.{side}"), 1);
                if degree >= Degree::Graze { stats.add(format!("hits.{side}"), 1); }
                if degree >= Degree::Hit { stats.add(format!("solid-hits.{side}"), 1); }
                if degree == Degree::Precise { stats.add(format!("precise.{side}"), 1); }
                if degree >= Degree::Graze && let (Some(part), Some(limb), Some(body)) = (location, limb, body_of(target)) && body.parts[part.index()].tags.contains(&limb) {
                    stats.add(format!("limb-hits.{side}"), 1);
                }
            }
            EventKind::GuardResolved { defender, held, absorbed, .. } => {
                stats.add(format!("guards.{}", side_of(defender)), i64::from(held));
                stats.add(format!("guard-absorbed.{}", side_of(defender)), i64::from(absorbed));
            }
            EventKind::DamageApplied { target, by, amount, vitality, part, .. } => {
                if let Some(by) = by {
                    let side = side_of(by);
                    stats.add(format!("vitality-dealt.{side}"), i64::from(vitality));
                    stats.add(format!("delivered.{side}"), i64::from(amount));
                    stats.add(format!("blows-landed.{side}"), 1);
                    if part.is_some() && amount > 0 { stats.add(format!("blows-through.{side}"), 1); }
                }
                stats.add(format!("vitality-lost.{}", side_of(target)), i64::from(vitality));
                // Also by name, so a suite can ask what happened to one particular combatant.
                stats.add(format!("vitality-lost@{}", name_of(target)), i64::from(vitality));
            }
            EventKind::ArmorDamaged { actor, amount, broken, .. } => {
                stats.add(format!("ablation-on.{}", side_of(actor)), i64::from(amount));
                stats.add(format!("armor-broken.{}", side_of(actor)), i64::from(broken));
            }
            EventKind::WoundCreated { target, kind, part, .. } => {
                let side = side_of(target);
                stats.add(format!("wounds-on.{side}"), 1);
                if lab.pack.wounds[kind.index()].cripples { stats.add(format!("fractures-on.{side}"), 1); }
                if let (Some(limb), Some(body)) = (limb, body_of(target)) && body.parts[part.index()].tags.contains(&limb) && lab.pack.wounds[kind.index()].cripples { stats.add(format!("limb-fractures-on.{side}"), 1); }
            }
            EventKind::PartSevered { actor, .. } => stats.add(format!("severs-on.{}", side_of(actor)), 1),
            EventKind::ItemDropped { actor, .. } => stats.add(format!("drops.{}", side_of(actor)), 1),
            EventKind::StatusApplied { actor, status, .. } => {
                if Some(status) == lab.pack.core.staggered { stats.add(format!("staggers-on.{}", side_of(actor)), 1); }
            }
            EventKind::ActionInterrupted { actor, .. } => stats.add(format!("interrupted.{}", side_of(actor)), 1),
            EventKind::Intercepted { protector, .. } => stats.add(format!("intercepts.{}", side_of(protector)), 1),
            EventKind::Reacted { actor, .. } => stats.add(format!("reactions.{}", side_of(actor)), 1),
            EventKind::Routed { actor } => stats.add(format!("routs.{}", side_of(actor)), 1),
            EventKind::Caught { actor, .. } => stats.add(format!("caught.{}", side_of(actor)), 1),
            _ => {}
        }
    }
    // Fights in which at least one member of a side broke: a rout rate is per fight, not per fighter.
    for (name, _) in sides {
        if stats.get(&format!("routs.{name}")) > 0 { stats.add(format!("fights-with-rout.{name}"), 1); }
        if stats.get(&format!("fled.{name}")) > 0 { stats.add(format!("fights-with-flight.{name}"), 1); }
        stats.add(format!("flee-attempts.{name}"), stats.get(&format!("fled.{name}")) + stats.get(&format!("caught.{name}")));
    }
    let _ = scenario;
    stats
}

/// Runs `cell` over `seeds`. Every cell sees the same seeds, so cells differ by what
/// was varied and not by luck.
pub fn run_cell(lab: &Lab, scenario: &Scenario, cell: &Cell, seeds: (u64, u64)) -> CellStats {
    let range: Vec<_> = (seeds.0..=seeds.1).collect();
    let results = native_parallel::fold(&range, CellStats::default, |total, &seed| {
        let (instance, outcome) = lab.fight(scenario, seed, cell, Recorder::Log);
        total.merge(tally(lab, scenario, &instance.sides, &instance.actors, &instance.setup, &outcome));
    });
    let mut total = CellStats::default();
    for result in results { total.merge(result); }
    total.cell = scenario.cell_label(cell);
    total.vary = scenario.vary.as_ref().zip(cell.vary).map(|(vary, index)| vary.values[index]);
    total.matrix = scenario.matrices.iter().zip(&cell.matrix).map(|(matrix, &choice)| (matrix.target.clone(), matrix.options[choice].0.clone())).collect();
    for side in &scenario.sides { total.side_wins.entry(side.name.clone()).or_default(); }
    total
}

pub fn run(lab: &Lab, scenario: &Scenario, seeds: Option<(u64, u64)>) -> Sweep {
    let seeds = seeds.unwrap_or(scenario.seeds);
    Sweep { scenario: scenario.name.clone(), seeds, runs: scenario.cells().iter().map(|cell| run_cell(lab, scenario, cell, seeds)).collect() }
}

pub fn text(sweep: &Sweep) -> String {
    let mut out = format!("{} seeds {}..{}\n", sweep.scenario, sweep.seeds.0, sweep.seeds.1);
    for run in &sweep.runs {
        let wins: Vec<String> = run.side_wins.keys().map(|side| format!("{side} {}.{}%", run.win_rate(side) / 10, run.win_rate(side) % 10)).collect();
        out.push_str(&format!("  [{}] fights {} timeouts {} mean ticks {}  wins: {}\n", if run.cell.is_empty() { "-" } else { &run.cell }, run.fights, run.timeouts, run.ticks / run.fights.max(1), wins.join(", ")));
        let metrics: Vec<String> = run.metrics.iter().map(|(key, value)| format!("{key}={value}")).collect();
        for chunk in metrics.chunks(6) { out.push_str(&format!("      {}\n", chunk.join("  "))); }
    }
    out
}

/// Parses `A..B` (inclusive) as a seed range.
pub fn parse_seeds(text: &str) -> Result<(u64, u64), String> {
    let (from, to) = text.split_once("..").ok_or("seeds are A..B")?;
    let (from, to): (u64, u64) = (from.parse().map_err(|_| "seeds are A..B")?, to.parse().map_err(|_| "seeds are A..B")?);
    if from > to { return Err("the seed range is empty".into()); }
    Ok((from, to))
}
