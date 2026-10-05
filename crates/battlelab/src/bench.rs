//! `battlelab bench`: per-fight cost under each recorder. The only place a clock is used.

use a2_battle::Recorder;

use crate::lab::Lab;

pub struct BenchLine {
    pub recorder: &'static str,
    pub nanos_per_fight: u64,
    pub events_per_fight: u64,
}

// Benchmarks measure wall time by definition; nothing here feeds a simulation.
#[allow(clippy::disallowed_types)]
pub fn measure(lab: &Lab, scenario: &a2_battle::scenario::Scenario, fights: u64) -> Vec<BenchLine> {
    let cell = scenario.cells().into_iter().next().expect("a scenario has a cell");
    [("off", Recorder::Off), ("log", Recorder::Log), ("full", Recorder::Full)].into_iter().map(|(name, recorder)| {
        let instances: Vec<_> = (0..fights).map(|seed| scenario.instantiate(&lab.pack, scenario.seeds.0 + seed % (scenario.seeds.1 - scenario.seeds.0 + 1), &cell)).collect();
        let mut events = 0u64;
        // Best of three passes: the minimum is the least disturbed by the machine.
        let mut best = u128::MAX;
        for _ in 0..3 {
            let started = std::time::Instant::now();
            events = 0;
            for instance in &instances {
                let outcome = a2_battle::resolve(&lab.pack, &instance.setup, &mut a2_battle::Doctrine::new(&lab.pack), recorder);
                events += outcome.log.events.len() as u64;
            }
            best = best.min(started.elapsed().as_nanos());
        }
        BenchLine { recorder: name, nanos_per_fight: u64::try_from(best / u128::from(fights.max(1))).unwrap_or(u64::MAX), events_per_fight: events / fights.max(1) }
    }).collect()
}

pub fn table(scenario: &str, fights: u64, lines: &[BenchLine]) -> String {
    let full = lines.iter().find(|line| line.recorder == "full").map_or(1, |line| line.nanos_per_fight.max(1));
    let mut out = String::from("| scenario | fights | recorder | µs / fight | events / fight | cost vs full |\n|---|---|---|---|---|---|\n");
    for line in lines {
        out.push_str(&format!("| {scenario} | {fights} | {} | {}.{:01} | {} | {}% |\n", line.recorder, line.nanos_per_fight / 1000, line.nanos_per_fight % 1000 / 100, line.events_per_fight, line.nanos_per_fight * 100 / full));
    }
    out
}
