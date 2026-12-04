//! `battlelab check`: one command that says whether the battle system is healthy.
//! Suites are plain functions over the loaded packs, each listed in the tier it runs in.

use a2_battle::{Battle, Doctrine, Recorder, Step, resolve};
use a2_base::native_parallel;

use crate::bounds;
use crate::fuzz;
use crate::lab::{Lab, root};

pub type SuiteResult = Result<String, String>;

pub struct Suite {
    pub name: &'static str,
    /// Heavy suites run only under `--full`.
    pub full_only: bool,
    pub run: fn(&Lab, bool) -> SuiteResult,
}

pub fn suites() -> Vec<Suite> {
    vec![
        Suite { name: "dependencies", full_only: false, run: dependencies },
        Suite { name: "determinism", full_only: false, run: determinism },
        Suite { name: "recorder-equivalence", full_only: false, run: recorder_equivalence },
        Suite { name: "order-independence", full_only: false, run: order_independence },
        Suite { name: "snapshot-resume", full_only: false, run: snapshot_resume },
        Suite { name: "limits", full_only: false, run: limits },
        Suite { name: "scenario-equivalence", full_only: false, run: scenario_equivalence },
        Suite { name: "invariants-random", full_only: false, run: crate::invariants::random_fights },
        Suite { name: "invariants-scenarios", full_only: false, run: crate::invariants::scenario_fights },
        Suite { name: "mirror-fairness", full_only: false, run: crate::relations::mirror_fairness },
        Suite { name: "armor-monotonicity", full_only: false, run: crate::relations::armor_monotonicity },
        Suite { name: "channel-identity", full_only: false, run: crate::relations::channel_identity },
        Suite { name: "speed", full_only: false, run: crate::relations::speed },
        Suite { name: "doctrine-relations", full_only: false, run: crate::relations::doctrine_relations },
        Suite { name: "no-stalls", full_only: true, run: crate::relations::no_stalls },
        Suite { name: "view-leak", full_only: false, run: view_leak },
        Suite { name: "interception", full_only: false, run: crate::relations::interception },
        Suite { name: "flight-vs-numbers", full_only: false, run: crate::relations::flight_against_numbers },
        Suite { name: "morale-cascade", full_only: false, run: crate::relations::morale_cascade },
        Suite { name: "wolves", full_only: false, run: crate::relations::wolves },
        Suite { name: "boss-tail", full_only: false, run: crate::boss::tail },
        Suite { name: "recognition", full_only: false, run: crate::knowing::recognition },
        Suite { name: "misinformation", full_only: false, run: crate::knowing::misinformation },
        Suite { name: "conditioning", full_only: false, run: crate::knowing::conditioning },
        Suite { name: "feinting", full_only: false, run: crate::knowing::feinting },
        Suite { name: "narration-parties", full_only: false, run: crate::prose::party_fights },
        Suite { name: "narration-fallbacks", full_only: false, run: crate::prose::fallbacks },
        Suite { name: "narration-duels", full_only: false, run: crate::prose::mirror_duels },
        Suite { name: "narration-quality", full_only: false, run: crate::prose::quality },
        Suite { name: "narration-reads-well", full_only: false, run: crate::prose::reads_well },
        Suite { name: "recorder-cost", full_only: true, run: recorder_cost },
    ]
}

/// Runs the suites of the chosen tier, printing one line each. Returns whether all passed.
#[allow(clippy::print_stdout)]
pub fn run(lab: &Lab, full: bool, only: Option<&str>) -> bool {
    let mut ok = true;
    for suite in suites() {
        if (suite.full_only && !full) || only.is_some_and(|only| only != suite.name) { continue; }
        match (suite.run)(lab, full) {
            Ok(summary) => println!("ok    {:<24} {summary}", suite.name),
            Err(failure) => { ok = false; println!("FAIL  {:<24} {failure}", suite.name); }
        }
    }
    ok
}

/// The engine must stay independent of the world: it may never link the simulation,
/// the world content types or the compiler.
fn dependencies(_: &Lab, _: bool) -> SuiteResult {
    let output = std::process::Command::new(env!("CARGO")).args(["metadata", "--format-version", "1", "--all-features", "--offline"]).current_dir(root()).output().map_err(|error| error.to_string())?;
    if !output.status.success() { return Err(String::from_utf8_lossy(&output.stderr).into_owned()); }
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout).map_err(|error| error.to_string())?;
    let graph = CrateGraph::from_metadata(&metadata)?;
    for (krate, allowed) in [("a2-battle", &["a2-base", "serde", "postcard", "blake3"][..]), ("a2-battle-text", &["a2-base", "a2-battle", "serde", "postcard", "blake3", "hashbrown", "minijinja"][..])] {
        let direct = graph.dependencies_of(krate)?;
        if direct.iter().any(|dep| !allowed.contains(&dep.as_str())) { return Err(format!("{krate} depends directly on {direct:?}; allowed: {allowed:?}")); }
        for next in graph.reachable_from(krate)? {
            if ["a2-sim", "a2-content", "a2-cardinal", "kdl"].contains(&next.as_str()) { return Err(format!("{krate} reaches {next}")); }
        }
    }
    for (krate, forbidden) in [("a2-agent", "a2-sim"), ("a2-model", "a2-agent"), ("a2-model", "a2-sim")] {
        if graph.reachable_from(krate)?.iter().any(|next| next == forbidden) {
            return Err(format!("{krate} reaches {forbidden} through non-dev dependencies"));
        }
    }
    for (krate, forbidden) in [("a2-sim", &["a2-analysis", "a2-story", "a2-worldlab", "minijinja"][..])] {
        if let Some(next) = graph.reachable_from(krate)?.iter().find(|next| forbidden.contains(&next.as_str())) {
            return Err(format!("{krate} reaches {next}; the simulation must not link the export, recognition or render stack"));
        }
    }
    for (krate, allowed) in [
        ("a2-runtime", &["a2-base", "a2-content", "a2-protocol", "a2-sim", "a2-battle", "a2-agent", "serde", "postcard", "blake3"][..]),
        ("a2-server", &["a2-base", "a2-content", "a2-help", "a2-protocol", "a2-runtime", "a2-release", "a2-sim", "serde", "serde_json", "postcard", "blake3", "postgres-protocol"][..]),
    ] {
        let direct = graph.dependencies_of(krate)?;
        if direct.iter().any(|dep| !allowed.contains(&dep.as_str())) { return Err(format!("{krate} depends directly on {direct:?}; allowed: {allowed:?}")); }
        for next in graph.reachable_from(krate)? {
            if ["a2-cardinal", "a2-worldlab", "kdl"].contains(&next.as_str()) { return Err(format!("{krate} reaches authoring/tool dependency {next}")); }
            if krate == "a2-runtime" && ["postgres-protocol", "tokio", "reqwest", "a2-server"].contains(&next.as_str()) { return Err(format!("runtime reaches host dependency {next}")); }
            // The server's PostgreSQL client is synchronous; an async runtime has no place in either crate.
            if next == "tokio" { return Err(format!("{krate} reaches tokio")); }
        }
    }
    Ok("battle crates remain isolated; a2-agent and a2-model cannot reach the world in production".into())
}

/// Cargo's resolved graph includes dev-dependencies for workspace members. Keep package IDs
/// in the graph and omit edges whose every declared kind is `dev`.
struct CrateGraph {
    packages: Vec<(String, String)>,
    dependencies: Vec<(String, Vec<String>)>,
}

impl CrateGraph {
    fn from_metadata(metadata: &serde_json::Value) -> Result<Self, String> {
        let packages = metadata["packages"].as_array().ok_or("cargo metadata has no packages")?;
        let mut package_ids = Vec::with_capacity(packages.len());
        for package in packages {
            let name = package["name"].as_str().ok_or("cargo metadata package has no name")?.to_owned();
            let id = package["id"].as_str().ok_or_else(|| format!("cargo metadata package {name} has no id"))?.to_owned();
            package_ids.push((id, name));
        }
        let nodes = metadata["resolve"]["nodes"].as_array().ok_or("cargo metadata has no resolve graph")?;
        let mut dependencies = Vec::with_capacity(nodes.len());
        for node in nodes {
            let id = node["id"].as_str().ok_or("cargo metadata resolve node has no id")?.to_owned();
            let edges = node["deps"].as_array().ok_or_else(|| format!("cargo metadata node {id} has no dependency kinds"))?;
            let mut production = Vec::new();
            for edge in edges {
                let kinds = edge["dep_kinds"].as_array().ok_or_else(|| format!("cargo metadata dependency in {id} has no kinds"))?;
                if kinds.is_empty() { return Err(format!("cargo metadata dependency in {id} has no dependency kinds")); }
                let mut is_production = false;
                for kind in kinds {
                    match kind.get("kind") {
                        Some(serde_json::Value::Null) => is_production = true,
                        Some(serde_json::Value::String(kind)) if kind == "dev" => {}
                        Some(serde_json::Value::String(kind)) if kind == "normal" || kind == "build" => is_production = true,
                        Some(serde_json::Value::String(kind)) => return Err(format!("cargo metadata has unknown dependency kind {kind} in {id}")),
                        _ => return Err(format!("cargo metadata dependency in {id} has an invalid kind")),
                    }
                }
                if is_production {
                    production.push(edge["pkg"].as_str().ok_or_else(|| format!("cargo metadata dependency in {id} has no package id"))?.to_owned());
                }
            }
            production.sort();
            production.dedup();
            dependencies.push((id, production));
        }
        Ok(Self { packages: package_ids, dependencies })
    }

    fn package_id(&self, name: &str) -> Result<&str, String> {
        self.packages.iter().find(|(_, package)| package == name).map(|(id, _)| id.as_str())
            .ok_or_else(|| format!("cargo metadata has no package {name}"))
    }

    fn package_name(&self, id: &str) -> Result<&str, String> {
        self.packages.iter().find(|(package_id, _)| package_id == id).map(|(_, name)| name.as_str())
            .ok_or_else(|| format!("cargo metadata has no package id {id}"))
    }

    fn dependency_ids_of(&self, id: &str) -> Result<&[String], String> {
        self.dependencies.iter().find(|(node, _)| node == id).map(|(_, edges)| edges.as_slice())
            .ok_or_else(|| format!("cargo metadata has no resolve node for package id {id}"))
    }

    fn dependencies_of(&self, name: &str) -> Result<Vec<String>, String> {
        let id = self.package_id(name)?;
        let ids = self.dependency_ids_of(id)?;
        ids.iter().map(|dependency| self.package_name(dependency).map(str::to_owned)).collect()
    }

    fn reachable_from(&self, name: &str) -> Result<Vec<String>, String> {
        let root = self.package_id(name)?.to_owned();
        let mut seen = vec![root.clone()];
        let mut stack = self.dependency_ids_of(&root)?.to_vec();
        let mut reached = Vec::new();
        while let Some(next) = stack.pop() {
            if seen.contains(&next) { continue; }
            let package = self.package_name(&next)?.to_owned();
            stack.extend_from_slice(self.dependency_ids_of(&next)?);
            seen.push(next);
            reached.push(package);
        }
        Ok(reached)
    }
}

#[cfg(test)]
mod dependency_graph_tests {
    use super::CrateGraph;
    use serde_json::json;

    #[test]
    fn world_access_in_dev_dependencies_is_ignored_but_transitive_production_edges_are_not() {
        let metadata = json!({
            "packages": [
                {"name": "a2-agent", "id": "agent"},
                {"name": "a2-model", "id": "model"},
                {"name": "a2-content", "id": "content"},
                {"name": "a2-base", "id": "base"},
                {"name": "a2-sim", "id": "sim"}
            ],
            "resolve": {"nodes": [
                {"id": "agent", "deps": [
                    {"pkg": "model", "dep_kinds": [{"kind": null}]},
                    {"pkg": "sim", "dep_kinds": [{"kind": "dev"}]}
                ]},
                {"id": "model", "deps": [
                    {"pkg": "content", "dep_kinds": [{"kind": null}]},
                    {"pkg": "agent", "dep_kinds": [{"kind": "dev"}]},
                    {"pkg": "sim", "dep_kinds": [{"kind": "dev"}]}
                ]},
                {"id": "content", "deps": [{"pkg": "base", "dep_kinds": [{"kind": null}]}]},
                {"id": "base", "deps": []},
                {"id": "sim", "deps": []}
            ]}
        });
        let graph = CrateGraph::from_metadata(&metadata).unwrap();
        assert!(!graph.reachable_from("a2-agent").unwrap().contains(&"a2-sim".to_owned()));
        assert!(!graph.reachable_from("a2-model").unwrap().contains(&"a2-agent".to_owned()));
        assert!(!graph.reachable_from("a2-model").unwrap().contains(&"a2-sim".to_owned()));

        let mut metadata_with_leak = metadata;
        metadata_with_leak["resolve"]["nodes"][2]["deps"] = json!([{"pkg": "sim", "dep_kinds": [{"kind": null}]}]);
        let graph = CrateGraph::from_metadata(&metadata_with_leak).unwrap();
        assert!(graph.reachable_from("a2-agent").unwrap().contains(&"a2-sim".to_owned()));
        assert!(graph.reachable_from("a2-model").unwrap().contains(&"a2-sim".to_owned()));
    }
}

/// Every scenario, every cell, a handful of seeds: two native runs must agree exactly.
fn determinism(lab: &Lab, _: bool) -> SuiteResult {
    let mut fights = 0;
    for scenario in &lab.scenarios.scenarios {
        for cell in scenario.cells() {
            for seed in scenario.seeds.0..=scenario.seeds.1.min(scenario.seeds.0 + bounds::DETERMINISM_SEEDS - 1) {
                let (_, first) = lab.fight(scenario, seed, &cell, Recorder::Log);
                let (_, second) = lab.fight(scenario, seed, &cell, Recorder::Log);
                if first.state_digest != second.state_digest || first.log_digest != second.log_digest {
                    return Err(format!("{} [{}] seed {seed}: two runs differ", scenario.name, scenario.cell_label(&cell)));
                }
                fights += 1;
            }
        }
    }
    Ok(format!("{fights} fights reproduced"))
}

/// Recording never changes outcomes: the final state is identical under every recorder,
/// and the Log is identical whether or not a Trace is kept beside it.
fn recorder_equivalence(lab: &Lab, full: bool) -> SuiteResult {
    let count = if full { bounds::EQUIVALENCE_FIGHTS.1 } else { bounds::EQUIVALENCE_FIGHTS.0 };
    let seeds: Vec<_> = (0..count).collect();
    let failure = native_parallel::map(&seeds, |&seed| {
        let setup = fuzz::random_setup(&lab.pack, seed);
        let run = |recorder| resolve(&lab.pack, &setup, &mut Doctrine::new(&lab.pack), recorder);
        let (off, log, traced) = (run(Recorder::Off), run(Recorder::Log), run(Recorder::Full));
        if off.state_digest != log.state_digest || log.state_digest != traced.state_digest { return Some(format!("fuzz seed {seed}: state differs between recorders")); }
        if log.log_digest != traced.log_digest || off.log_digest.is_some() || !off.log.events.is_empty() || log.trace.is_some() { return Some(format!("fuzz seed {seed}: log differs between recorders")); }
        None
    }).into_iter().flatten().next();
    failure.map_or_else(|| Ok(format!("{count} random battles agree under off, log and full")), Err)
}

/// Permuting the order combatants and sides are listed in, with ids fixed, changes nothing.
fn order_independence(lab: &Lab, _: bool) -> SuiteResult {
    let seeds: Vec<_> = (0..bounds::ORDER_PERMUTATIONS).collect();
    let failure = native_parallel::map(&seeds, |&seed| {
        let setup = fuzz::random_setup(&lab.pack, seed % 40);
        let shuffled = fuzz::shuffled(&setup, seed);
        let run = |setup| resolve(&lab.pack, setup, &mut Doctrine::new(&lab.pack), Recorder::Log);
        let (first, second) = (run(&setup), run(&shuffled));
        (first.state_digest != second.state_digest || first.log_digest != second.log_digest).then(|| format!("fuzz seed {} permutation {seed}: listing order changed the result", seed % 40))
    }).into_iter().flatten().next();
    failure.map_or_else(|| Ok(format!("{} permutations agree", bounds::ORDER_PERMUTATIONS)), Err)
}

/// A battle snapshotted at every decision and resumed from the bytes ends exactly as
/// the uninterrupted one does. A snapshot has to carry everything later decisions read:
/// what each combatant knows, what they have watched an opponent make a habit of, and
/// what they were told, so the fights about knowing are resumed alongside the random ones.
fn snapshot_resume(lab: &Lab, full: bool) -> SuiteResult {
    /// Resolves `setup` with a snapshot and restore before every choice. Returns the outcome
    /// and whether any combatant was carrying a watched habit when it was put away.
    fn resumed(lab: &Lab, setup: &a2_battle::Setup) -> Result<(a2_battle::Outcome, bool), &'static str> {
        let mut battle = Battle::new(&lab.pack, setup, Recorder::Log);
        let mut doctrine = Doctrine::new(&lab.pack);
        let mut habits = false;
        loop {
            match battle.advance() {
                Step::Done(outcome) => return Ok((*outcome, habits)),
                Step::Need(request) => {
                    habits |= battle.state().actors.iter().any(|fighter| !fighter.patterns.is_empty());
                    battle = Battle::restore(&lab.pack, &battle.snapshot());
                    let intent = a2_battle::Decider::choose(&mut doctrine, &request.view);
                    if battle.submit(request.actor, intent).is_err() { return Err("the doctrine's own choice was rejected after a resume"); }
                }
            }
        }
    }
    let same = |straight: &a2_battle::Outcome, again: &a2_battle::Outcome| again.state_digest == straight.state_digest && again.log_digest == straight.log_digest;
    let count: u64 = if full { 500 } else { 60 };
    let seeds: Vec<_> = (0..count).collect();
    let failure = native_parallel::map(&seeds, |&seed| {
        let setup = fuzz::random_setup(&lab.pack, seed);
        let straight = resolve(&lab.pack, &setup, &mut Doctrine::new(&lab.pack), Recorder::Log);
        match resumed(lab, &setup) {
            Ok((again, _)) => (!same(&straight, &again)).then(|| format!("fuzz seed {seed}: resuming from snapshots changed the result")),
            Err(why) => Some(format!("fuzz seed {seed}: {why}")),
        }
    }).into_iter().flatten().next();
    if let Some(failure) = failure { return Err(failure); }
    let seeds: u64 = if full { 25 } else { 5 };
    let (mut knowing, mut learned, mut habits) = (0u64, 0u64, 0u64);
    for name in ["duel-caster-vs-veteran", "party-wrong-briefing", "duel-conditioning", "duel-feint"] {
        let scenario = lab.scenario(name).map_err(|error| error.to_string())?;
        for cell in scenario.cells() {
            for seed in 1..=seeds {
                let setup = scenario.instantiate(&lab.pack, seed, &cell).setup;
                let straight = resolve(&lab.pack, &setup, &mut Doctrine::new(&lab.pack), Recorder::Log);
                let (again, watched) = resumed(lab, &setup).map_err(|why| format!("{name} seed {seed}: {why}"))?;
                if !same(&straight, &again) { return Err(format!("{name} seed {seed}: resuming from snapshots changed the result")); }
                knowing += 1;
                learned += u64::from(!again.learned.is_empty());
                habits += u64::from(watched);
            }
        }
    }
    if learned == 0 || habits == 0 { return Err(format!("the fights about knowing taught nothing to resume: {learned} with learned facts, {habits} with watched habits")); }
    Ok(format!("{} battles survive a snapshot at every decision, {learned} of them with facts learned and {habits} with habits watched", count + knowing))
}

/// Structural limits end stuck fights as stalemates, and scenarios stay under their timeout allowance.
fn limits(lab: &Lab, full: bool) -> SuiteResult {
    let seeds: u64 = if full { 2000 } else { 100 };
    let mut worst = (0u64, 0u64, String::new());
    for scenario in &lab.scenarios.scenarios {
        for cell in scenario.cells() {
            let range: Vec<u64> = (scenario.seeds.0..=scenario.seeds.1.min(scenario.seeds.0 + seeds - 1)).collect();
            let stalled = native_parallel::map(&range, |&seed| lab.fight(scenario, seed, &cell, Recorder::Off).1.stalled).into_iter().filter(|stalled| *stalled).count() as u64;
            let total = range.len() as u64;
            // A fixture whose whole point is the limit may allow every seed to hit it.
            if stalled * 1000 > u64::from(scenario.timeouts_below) * total { return Err(format!("{} [{}]: {stalled}/{total} fights hit a structural limit (allowed {}‰)", scenario.name, scenario.cell_label(&cell), scenario.timeouts_below)); }
            if scenario.timeouts_below < 1000 && stalled * worst.1.max(1) > worst.0 * total { worst = (stalled, total, scenario.name.clone()); }
        }
    }
    Ok(if worst.0 == 0 { "no unexpected stalemates".to_owned() } else { format!("worst: {} with {}/{} stalemates", worst.2, worst.0, worst.1) })
}

/// Fast and full runs of every authored scenario end in the identical state.
fn scenario_equivalence(lab: &Lab, full: bool) -> SuiteResult {
    let seeds: u64 = if full { 100 } else { 20 };
    let mut cells = Vec::new();
    for scenario in &lab.scenarios.scenarios {
        for cell in scenario.cells() {
            cells.push((scenario, cell));
        }
    }
    let mut fights = Vec::new();
    for (scenario, cell) in &cells {
        for seed in scenario.seeds.0..scenario.seeds.0 + seeds {
            fights.push((*scenario, cell, seed));
        }
    }
    let failure = native_parallel::map(&fights, |&(scenario, cell, seed)| {
        let (_, fast) = lab.fight(scenario, seed, cell, Recorder::Off);
        let (_, traced) = lab.fight(scenario, seed, cell, Recorder::Full);
        (fast.state_digest != traced.state_digest).then(|| format!("{} [{}] seed {seed}: the fast and full runs end differently", scenario.name, scenario.cell_label(cell)))
    }).into_iter().flatten().next();
    failure.map_or_else(|| Ok(format!("{} scenario fights end identically fast and full", fights.len())), Err)
}

/// A duel whose second copy hides different truth from the first: the opponent's exact
/// vitality inside one health band, its hidden gauges, its doctrine and a cooldown it
/// never shows. The viewer must not be able to tell.
pub fn hidden_twin(lab: &Lab, seed: u64) -> Result<crate::leak::Twin, String> {
    let scenario = lab.scenario("duel-mirror").map_err(|error| error.to_string())?;
    let instance = scenario.instantiate(&lab.pack, seed, &scenario.cells()[0]);
    let (viewer, other) = (instance.setup.combatants[0].id, instance.setup.combatants[1].id);
    let mut hidden = instance.setup.clone();
    let pack = &lab.pack;
    let named = |name: &str| pack.doctrines.iter().position(|doctrine| doctrine.name == name).map(|index| a2_battle::DoctrineId(index as u16)).ok_or(format!("no doctrine {name}"));
    let mut plain = instance.setup.clone();
    fn opponent(setup: &mut a2_battle::Setup, other: a2_battle::ActorId) -> &mut a2_battle::CombatantSetup { setup.combatants.iter_mut().find(|combatant| combatant.id == other).expect("the duel has two fighters") }
    // Same band (the top one), different numbers; the two doctrines choose alike.
    opponent(&mut plain, other).start_gauges = vec![(pack.core.vitality, 100)];
    opponent(&mut plain, other).doctrine = named("swing")?;
    opponent(&mut hidden, other).start_gauges = vec![(pack.core.vitality, 99)];
    opponent(&mut hidden, other).doctrine = named("bold")?;
    if let Some(poise) = pack.core.poise { opponent(&mut hidden, other).start_gauges.push((poise, 41)); }
    if let Some(stamina) = pack.core.stamina { opponent(&mut hidden, other).start_gauges.push((stamina, 83)); }
    Ok(crate::leak::Twin { a: plain, b: hidden, viewer, edit: |pack, state| {
        // A cooldown on something the opponent will not use in this fight.
        let dodge = pack.abilities.iter().position(|ability| ability.name == "dodge");
        for fighter in state.actors.iter_mut().skip(1) { for known in &mut fighter.abilities { if Some(known.ability.index()) == dodge { known.ready_at = 5000; } } }
    } })
}

fn view_leak(lab: &Lab, full: bool) -> SuiteResult {
    let seeds: u64 = if full { 200 } else { 40 };
    let mut compared = 0;
    for seed in 1..=seeds {
        let twin = hidden_twin(lab, seed)?;
        let views = crate::leak::compare(&lab.pack, &twin).map_err(|leak| format!("duel-mirror seed {seed}: {leak}"))?;
        compared += views;
    }
    // A twin may legitimately part ways early (a blow that puts the two on either side of a
    // health band); on average the fixture must stay comparable long enough to mean something.
    if compared < bounds::LEAK_MIN_VIEWS * seeds as usize { return Err(format!("only {compared} decisions were comparable across {seeds} twin duels; the fixture hides too little for too short")); }
    Ok(format!("{compared} viewer decisions across {seeds} twin duels saw byte-identical views"))
}

/// Not recording must be worth it: a ratio of two timings on the same machine.
fn recorder_cost(lab: &Lab, _: bool) -> SuiteResult {
    let scenario = lab.scenario("duel-mirror").map_err(|error| error.to_string())?;
    let lines = crate::bench::measure(lab, scenario, 2000);
    let cost = |name: &str| lines.iter().find(|line| line.recorder == name).map_or(1, |line| line.nanos_per_fight.max(1));
    let share = cost("off") * 1000 / cost("full");
    if share > bounds::OFF_COST_OF_FULL { return Err(format!("off costs {share}‰ of full per fight ({} ns vs {} ns); allowed {}‰", cost("off"), cost("full"), bounds::OFF_COST_OF_FULL)); }
    Ok(format!("off costs {share}‰ of full per fight"))
}

/// Mechanical check that both crate inventories name every crate.
pub fn docs() -> Result<Vec<String>, String> {
    let root = root();
    let read = |path: &str| std::fs::read_to_string(root.join(path)).map_err(|error| format!("{path}: {error}"));
    let mut notes = Vec::new();

    let (agents, structure) = (read("AGENTS.md")?, read("docs/STRUCTURE.md")?);
    let mut crates = Vec::new();
    for entry in std::fs::read_dir(root.join("crates")).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        if entry.path().join("Cargo.toml").exists() { crates.push(format!("crates/{}", entry.file_name().to_string_lossy())); }
    }
    crates.sort();
    for krate in &crates {
        // A layout block names a crate by path (`crates/battle`) or as a tree entry (`── battle/`).
        // What follows must end the name, so `battle` is not satisfied by `battlelab` or `battle-text`.
        let name = krate.trim_start_matches("crates/");
        let ends = |text: &str, at: usize| text[at..].chars().next().is_none_or(|next| next.is_whitespace() || next == '/' || next == '`');
        let listed = |text: &str| text.match_indices(krate.as_str()).any(|(at, _)| ends(text, at + krate.len()))
            || text.match_indices(&format!("── {name}/")).next().is_some();
        if !listed(&agents) { return Err(format!("{krate} is missing from the AGENTS.md layout block")); }
        if !listed(&structure) { return Err(format!("{krate} is missing from the docs/STRUCTURE.md layout block")); }
    }
    notes.push(format!("{} crates appear in both layout blocks", crates.len()));

    Ok(notes)
}
