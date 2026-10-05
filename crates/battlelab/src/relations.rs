//! Sweep-based acceptance relations: what must be true of the distributions a scenario
//! produces. Each reads counters by name from a full seed sweep.

use crate::bounds;
use crate::check::SuiteResult;
use crate::lab::Lab;
use crate::sweep::{self, CellStats, Sweep};

pub(crate) fn sweep_of(lab: &Lab, scenario: &str) -> Result<Sweep, String> {
    let scenario = lab.scenario(scenario).map_err(|error| error.to_string())?;
    let result = sweep::run(lab, scenario, None);
    for run in &result.runs {
        if (run.timeouts * 1000) as i64 > i64::from(scenario.timeouts_below) * run.fights as i64 {
            return Err(format!("{} [{}]: {} of {} fights hit a structural limit", scenario.name, run.cell, run.timeouts, run.fights));
        }
    }
    Ok(result)
}

fn percent(permille: i64) -> String { format!("{}.{}%", permille / 10, permille % 10) }

/// Identical builds, sides swapped by seed parity: neither side is favored.
pub fn mirror_fairness(lab: &Lab, _: bool) -> SuiteResult {
    let sweep = sweep_of(lab, "duel-mirror")?;
    let run = &sweep.runs[0];
    for side in ["left", "right"] {
        let rate = run.win_rate(side);
        if !(bounds::MIRROR_WIN.0..=bounds::MIRROR_WIN.1).contains(&rate) { return Err(format!("{side} wins {} of mirror duels; wanted {}..{}", percent(rate), percent(bounds::MIRROR_WIN.0), percent(bounds::MIRROR_WIN.1))); }
    }
    Ok(format!("left {} / right {} over {} duels", percent(run.win_rate("left")), percent(run.win_rate("right")), run.fights))
}

/// Each further covered piece lowers the vitality a landed hit takes, and never costs
/// the wearer the fight (beyond noise).
pub fn armor_monotonicity(lab: &Lab, _: bool) -> SuiteResult {
    let sweep = sweep_of(lab, "duel-armor-ladder")?;
    // Mean vitality lost per attacker hit, in thousandths so the comparison is exact in integers.
    let per_hit = |run: &CellStats| run.ratio("vitality-dealt.attacker", "hits.attacker");
    for pair in sweep.runs.windows(2) {
        if per_hit(&pair[1]) >= per_hit(&pair[0]) { return Err(format!("vitality lost per hit does not fall from [{}] ({}) to [{}] ({})", pair[0].cell, per_hit(&pair[0]), pair[1].cell, per_hit(&pair[1]))); }
        if pair[1].win_rate("defender") < pair[0].win_rate("defender") - bounds::ARMOR_STEP_TOLERANCE {
            return Err(format!("defender win rate drops from {} at [{}] to {} at [{}]", percent(pair[0].win_rate("defender")), pair[0].cell, percent(pair[1].win_rate("defender")), pair[1].cell));
        }
    }
    let steps: Vec<String> = sweep.runs.iter().map(|run| format!("{}:{}", per_hit(run), percent(run.win_rate("defender")))).collect();
    Ok(format!("milli-vitality per hit : defender wins by piece count = {}", steps.join("  ")))
}

/// Edged weapons sever, blunt ones break; blunt wrecks plate, points pass through mail.
pub fn channel_identity(lab: &Lab, _: bool) -> SuiteResult {
    let sweep = sweep_of(lab, "duel-channel-matrix")?;
    let cell = |weapon: &str, armor: &str| sweep.cell(&format!("attacker={weapon} defender={armor}"));
    let (edged, blunt) = (cell("longsword", "none"), cell("warhammer", "none"));
    for (name, run) in [("edged", edged), ("blunt", blunt)] {
        if run.get("limb-hits.attacker") < bounds::CHANNEL_MIN_LIMB_HITS { return Err(format!("{name} vs unarmored landed only {} limb hits", run.get("limb-hits.attacker"))); }
        if run.get("severs-on.defender") == 0 || run.get("limb-fractures-on.defender") == 0 { return Err(format!("{name} vs unarmored never severed or never fractured, so its rate cannot be compared")); }
    }
    // Rates per limb hit, compared by cross-multiplication to stay in integers.
    let rate_at_least = |numerator: &str, a: &CellStats, b: &CellStats, factor: i64| a.get(numerator) * b.get("limb-hits.attacker") >= factor * b.get(numerator) * a.get("limb-hits.attacker");
    if !rate_at_least("severs-on.defender", edged, blunt, bounds::SEVER_EDGED_OVER_BLUNT) { return Err(format!("edged severs {} of {} limb hits, blunt {} of {}", edged.get("severs-on.defender"), edged.get("limb-hits.attacker"), blunt.get("severs-on.defender"), blunt.get("limb-hits.attacker"))); }
    if !rate_at_least("limb-fractures-on.defender", blunt, edged, bounds::FRACTURE_BLUNT_OVER_EDGED) { return Err(format!("blunt fractures {} of {} limb hits, edged {} of {}", blunt.get("limb-fractures-on.defender"), blunt.get("limb-hits.attacker"), edged.get("limb-fractures-on.defender"), edged.get("limb-hits.attacker"))); }
    let ablation = |run: &CellStats| run.ratio("ablation-on.defender", "hits.attacker");
    if ablation(cell("warhammer", "plate")) <= ablation(cell("longsword", "plate")) { return Err(format!("against plate, blunt ablates {} per hit and edged {}", ablation(cell("warhammer", "plate")), ablation(cell("longsword", "plate")))); }
    let through = |run: &CellStats| run.ratio("delivered.attacker", "hits.attacker");
    if through(cell("spear", "mail")) <= through(cell("longsword", "mail")) { return Err(format!("against mail, pierce delivers {} per hit and edged {}", through(cell("spear", "mail")), through(cell("longsword", "mail")))); }
    Ok(format!("sever/limb-hit edged {}:{} blunt {}:{}; fracture blunt {} edged {}; plate ablation blunt {} > edged {}; mail penetration pierce {} > edged {}",
        edged.get("severs-on.defender"), edged.get("limb-hits.attacker"), blunt.get("severs-on.defender"), blunt.get("limb-hits.attacker"),
        blunt.get("limb-fractures-on.defender"), edged.get("limb-fractures-on.defender"), ablation(cell("warhammer", "plate")), ablation(cell("longsword", "plate")), through(cell("spear", "mail")), through(cell("longsword", "mail"))))
}

/// Faster fighters win more, and act in proportion to their rate.
pub fn speed(lab: &Lab, _: bool) -> SuiteResult {
    let sweep = sweep_of(lab, "duel-speed")?;
    for pair in sweep.runs.windows(2) {
        if pair[1].win_rate("varied") <= pair[0].win_rate("varied") { return Err(format!("win rate does not rise from [{}] ({}) to [{}] ({})", pair[0].cell, percent(pair[0].win_rate("varied")), pair[1].cell, percent(pair[1].win_rate("varied")))); }
    }
    // Actions per tick relative to the steady fighter in the same fights, so fight length cancels.
    let pace = |run: &CellStats| run.ratio("actions.varied", "actions.steady");
    let mut notes = Vec::new();
    for run in &sweep.runs {
        let agility = i64::from(run.vary.expect("the speed ladder varies agility"));
        let expected = agility * 100;
        let error = (pace(run) - expected).abs() * 1000 / expected;
        notes.push(format!("{agility}:{}", pace(run)));
        if error > bounds::SPEED_SCALING_TOLERANCE { return Err(format!("at agility {agility} the fighter acts {}‰ as often as an ordinary one; expected {expected}‰ within {}‰", pace(run), bounds::SPEED_SCALING_TOLERANCE)); }
    }
    Ok(format!("wins rise with rate; relative action pace by agility {}", notes.join(" ")))
}

/// Doctrines differ in the right directions and none of them dominates.
pub fn doctrine_relations(lab: &Lab, _: bool) -> SuiteResult {
    let sweep = sweep_of(lab, "duel-doctrine-matrix")?;
    let doctrines = ["bold", "cautious", "opportunist"];
    // Pooled over every cell a doctrine fights in, on either side.
    let pooled = |doctrine: &str, what: &str| -> (i64, i64) {
        let mut total = (0, 0);
        for run in &sweep.runs {
            for side in ["left", "right"] {
                if run.matrix.get(side).map(String::as_str) == Some(doctrine) { total.0 += run.get(&format!("{what}.{side}")); total.1 += run.get(&format!("combatants.{side}")); }
            }
        }
        total
    };
    let rate = |doctrine: &str, what: &str| { let (count, of) = pooled(doctrine, what); count * 1000 / of.max(1) };
    if rate("cautious", "fled") < rate("bold", "fled") + bounds::CAUTIOUS_FLEES_MORE { return Err(format!("cautious flees {} of fights and bold {}", percent(rate("cautious", "fled")), percent(rate("bold", "fled")))); }
    if rate("bold", "deaths") < rate("cautious", "deaths") { return Err(format!("bold dies in {} of fights and cautious in {}", percent(rate("bold", "deaths")), percent(rate("cautious", "deaths")))); }
    let mut table = Vec::new();
    for doctrine in doctrines {
        let against: Vec<i64> = doctrines.iter().filter(|other| **other != doctrine).map(|other| sweep.cell(&format!("left={doctrine} right={other}")).win_rate("left")).collect();
        table.push(format!("{doctrine} {}", against.iter().map(|rate| percent(*rate)).collect::<Vec<_>>().join("/")));
        if against.iter().all(|rate| *rate > bounds::DOMINANT_WIN) { return Err(format!("{doctrine} wins more than {} against every other doctrine: {against:?}", percent(bounds::DOMINANT_WIN))); }
    }
    Ok(format!("flee cautious {} vs bold {}; deaths bold {} vs cautious {}; wins {}", percent(rate("cautious", "fled")), percent(rate("bold", "fled")), percent(rate("bold", "deaths")), percent(rate("cautious", "deaths")), table.join(", ")))
}

/// Ten thousand duels across the doctrines: almost none may end at a structural limit.
pub fn no_stalls(lab: &Lab, _: bool) -> SuiteResult {
    let scenario = lab.scenario("duel-doctrine-matrix").map_err(|error| error.to_string())?;
    let cells = scenario.cells();
    let per_cell = bounds::STALL_DUELS.div_ceil(cells.len() as u64);
    let mut total = (0, 0);
    for cell in &cells {
        let run = sweep::run_cell(lab, scenario, cell, (1, per_cell));
        total = (total.0 + run.timeouts, total.1 + run.fights);
    }
    if total.0 * 1000 > bounds::STALL_LIMIT * total.1 { return Err(format!("{} of {} duels ended at a structural limit", total.0, total.1)); }
    Ok(format!("{} of {} duels ended at a structural limit", total.0, total.1))
}

/// Someone standing in front means less reaches whoever stands behind.
pub fn interception(lab: &Lab, _: bool) -> SuiteResult {
    let sweep = sweep_of(lab, "party-guarded-rear")?;
    let (alone, guarded) = (sweep.cell("protector=0"), sweep.cell("protector=1"));
    let per_fight = |run: &CellStats| run.get("vitality-lost@rear") * 1000 / run.fights as i64;
    if per_fight(guarded) * 1000 > per_fight(alone) * (1000 - bounds::PROTECTOR_REDUCTION) { return Err(format!("the rear fighter loses {} milli-vitality per fight alone and {} behind a protector", per_fight(alone), per_fight(guarded))); }
    Ok(format!("rear fighter loses {} milli-vitality per fight alone, {} behind a front-liner ({} less)", per_fight(alone), per_fight(guarded), percent(1000 - per_fight(guarded) * 1000 / per_fight(alone).max(1))))
}

/// Breaking away succeeds less often the more enemies have hold of the runner.
pub fn flight_against_numbers(lab: &Lab, _: bool) -> SuiteResult {
    let sweep = sweep_of(lab, "flee-from-many")?;
    let success = |run: &CellStats| run.ratio("fled.runner", "flee-attempts.runner");
    for pair in sweep.runs.windows(2) {
        if success(&pair[1]) >= success(&pair[0]) { return Err(format!("flight succeeds {} of attempts at [{}] and {} at [{}]", percent(success(&pair[0])), pair[0].cell, percent(success(&pair[1])), pair[1].cell)); }
    }
    Ok(format!("attempts that got away, by pursuers: {}", sweep.runs.iter().map(|run| percent(success(run))).collect::<Vec<_>>().join(" > ")))
}

/// Losing the leader breaks someone; a leader who is still there keeps them together.
pub fn morale_cascade(lab: &Lab, _: bool) -> SuiteResult {
    let sweep = sweep_of(lab, "party-leader-death")?;
    let rout = |cell: &str| { let run = sweep.cell(cell); run.get("fights-with-rout.party") * 1000 / run.fights as i64 };
    let (fallen, present) = (rout("leader-falls=1"), rout("leader-falls=0"));
    if fallen < bounds::LEADER_LOSS_ROUTS { return Err(format!("only {} of fights see a rout after the leader is removed", percent(fallen))); }
    if fallen - present < bounds::LEADER_STEADIES { return Err(format!("a rout follows in {} of fights without the leader and {} with", percent(fallen), percent(present))); }
    Ok(format!("someone routs in {} of fights after the leader falls, {} with the leader standing", percent(fallen), percent(present)))
}

/// A level-appropriate pack is a real fight that the party usually wins and usually survives.
pub fn wolves(lab: &Lab, _: bool) -> SuiteResult {
    let sweep = sweep_of(lab, "party-3v3-wolves")?;
    let run = &sweep.runs[0];
    let (wins, deaths) = (run.win_rate("party"), run.ratio("deaths.party", "combatants.party"));
    if !(bounds::WOLVES_WIN.0..=bounds::WOLVES_WIN.1).contains(&wins) { return Err(format!("the party beats the pack in {} of fights; wanted {}..{}", percent(wins), percent(bounds::WOLVES_WIN.0), percent(bounds::WOLVES_WIN.1))); }
    if !(bounds::WOLVES_DEATHS.0..=bounds::WOLVES_DEATHS.1).contains(&deaths) { return Err(format!("{} of party members die per fight; wanted {}..{}", percent(deaths), percent(bounds::WOLVES_DEATHS.0), percent(bounds::WOLVES_DEATHS.1))); }
    Ok(format!("party wins {}, {} of members die per fight, {} timeouts", percent(wins), percent(deaths), run.timeouts))
}
