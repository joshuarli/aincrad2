use super::trial::*;
use serde_json::json;

/// Question 24 as it was written down before its worlds.
fn healed() -> Trial {
    let trial: Trial = serde_json::from_str(include_str!("../../../../experiments/opening/question-24.json")).unwrap();
    trial.validate().unwrap();
    trial
}
fn finished(values: &[f64]) -> Run {
    Run { receipt: Receipt { attempts: vec![Attempt { status: Status::Completed, cost: Cost { cpu_millis: Some(2_000_000), wall_millis: Some(2_100_000), peak_kib: Some(500_000), at_least: false } }] }, values: Some(values.iter().copied().map(Some).collect()) }
}
/// Late deaths, floors, ready, the day of floor 1 and early deaths of three seeds.
fn runs(unchanged: [f64; 5], changed: [f64; 5]) -> Runs {
    healed().jobs().map(|(arm, seed)| ((arm.to_owned(), seed), finished(if arm == "unchanged" { &unchanged } else { &changed }))).collect()
}
fn holds(runs: &Runs) -> Vec<Holds> { healed().judge(runs).unwrap().iter().map(|found| found.holds).collect() }
fn frozen() -> Frozen {
    Frozen { trial: "b".repeat(64), engine: "e".repeat(64), program: "a".repeat(64), releases: [("unchanged".into(), "1".repeat(64)), ("mend".into(), "2".repeat(64))].into() }
}
use Holds::{No, Undecided, Yes};

#[test]
fn a_change_passes_only_when_every_clause_holds_to_the_last_person() {
    let unchanged = [100.0, 25.0, 100.0, 25.3, 195.0];
    assert_eq!(holds(&runs(unchanged, [75.0, 25.0, 100.0, 23.0, 150.0])), [Yes; 5]);
    // One death more in one seed of three is 226 against the 225 asked.
    let mut one = runs(unchanged, [75.0, 25.0, 100.0, 35.0, 250.0]);
    one.get_mut(&("mend".into(), 789)).unwrap().values.as_mut().unwrap()[0] = Some(76.0);
    assert_eq!(holds(&one), [No, Yes, Yes, Yes, Yes]);
    // One floor fewer is allowed in all three together, and not in each.
    let mut floors = runs(unchanged, [75.0, 25.0, 100.0, 30.0, 200.0]);
    floors.get_mut(&("mend".into(), 791)).unwrap().values.as_mut().unwrap()[1] = Some(24.0);
    assert_eq!(holds(&floors)[1], Yes);
    assert_eq!(holds(&runs(unchanged, [75.0, 24.0, 100.0, 30.0, 200.0]))[1], No);
    assert_eq!(holds(&runs(unchanged, [75.0, 25.0, 99.0, 35.1, 251.0])), [Yes, Yes, No, No, No]);
}

#[test]
fn nothing_passes_by_worlds_that_did_not_come() {
    let good = || runs([100.0, 25.0, 100.0, 25.0, 195.0], [50.0, 30.0, 120.0, 25.0, 195.0]);
    for (arm, status) in [("mend", None), ("unchanged", Some(Status::Running)), ("mend", Some(Status::Failed("exit 1".into()))), ("unchanged", Some(Status::Invalid("its seed is 1".into())))] {
        let mut runs = good();
        let run = runs.get_mut(&(arm.into(), 789)).unwrap();
        run.values = None;
        run.receipt = Receipt { attempts: status.into_iter().map(|status| Attempt { status, cost: Cost::default() }).collect() };
        let judged = healed().judge(&runs).unwrap();
        assert_eq!(judged[0].holds, Undecided);
        assert_eq!((judged[0].unchanged.is_none(), judged[0].changed.is_none()), (arm == "unchanged", arm == "mend"));
        assert_eq!(Trial::verdict(&judged), Undecided);
        // The world stays in simlib's count beside those that came.
        let report = healed().experiment(&frozen(), &runs, "test").unwrap();
        let deaths = report.metric("late-deaths").unwrap();
        assert_eq!((report.runs().len(), deaths.pairs_total, deaths.pairs_valid), (6, 3, 2));
        assert!(healed().table(&runs, &judged).contains("is undecided"));
    }
    // A bound broken in one world stays broken whatever the missing one would have done.
    let mut runs = good();
    runs.remove(&("mend".into(), 791));
    runs.get_mut(&("mend".into(), 787)).unwrap().values.as_mut().unwrap()[3] = Some(40.0);
    assert_eq!(holds(&runs), [Undecided, Undecided, Undecided, No, Undecided]);
}

#[test]
fn a_floor_that_never_fell_is_a_broken_bound_and_no_missing_world() {
    let mut runs = runs([100.0, 25.0, 100.0, 25.0, 195.0], [50.0, 30.0, 120.0, 25.0, 195.0]);
    runs.get_mut(&("mend".into(), 787)).unwrap().values.as_mut().unwrap()[3] = None;
    assert_eq!(holds(&runs), [Yes, Yes, Yes, No, Yes]);
    let table = healed().table(&runs, &healed().judge(&runs).unwrap());
    assert!(table.contains("never") && table.contains("mend does not pass"));
}

#[test]
fn a_cost_nobody_measured_is_unknown_and_a_stopped_try_is_still_paid_for() {
    let cost = |cpu| Cost { cpu_millis: cpu, ..Cost::default() };
    let receipt = Receipt { attempts: vec![Attempt { status: Status::Running, cost: cost(Some(700)) }, Attempt { status: Status::Running, cost: cost(None) }, Attempt { status: Status::Completed, cost: cost(Some(1000)) }] };
    assert_eq!(receipt.spent(|cost| cost.cpu_millis), (1700, 1));
    assert_eq!(receipt.spent(|cost| cost.peak_kib), (0, 3));
    assert!(!receipt.due() && Receipt::default().due() && Receipt { attempts: receipt.attempts[..1].to_vec() }.due());
    let cut = Receipt { attempts: vec![Attempt { status: Status::Completed, cost: Cost { cpu_millis: Some(700), at_least: true, ..Cost::default() } }] };
    assert_eq!(cut.spent(|cost| cost.cpu_millis), (700, 1));
    let written = serde_json::to_value(&receipt).unwrap();
    assert_eq!(written["attempts"][1], json!({"status": "running", "cost": {"cpu_millis": null, "wall_millis": null, "peak_kib": null, "at_least": false}}));
    assert_eq!(serde_json::from_value::<Receipt>(written).unwrap(), receipt);
}

#[test]
fn a_trial_that_cannot_be_judged_is_refused_before_it_runs() {
    let refused = |change: &dyn Fn(&mut Trial), because: &str| {
        let mut trial = healed();
        change(&mut trial);
        let error = trial.validate().unwrap_err().to_string();
        assert!(error.contains(because), "{error}");
    };
    refused(&|trial| trial.seeds.confirmation.push(781), "seed value 781");
    refused(&|trial| trial.rule[0].measure = "joy".into(), "not measured");
    refused(&|trial| trial.rule[0].over = Over::Mean, "sum or each");
    refused(&|trial| trial.rule[3].bound = Bound::Between(35, 23), "lower first");
    refused(&|trial| trial.measures[0].read = Read::Deaths(120, 171), "days the worlds do not have");
    refused(&|trial| trial.measures[3].read = Read::FloorDay(101), "a floor the worlds do not have");
    refused(&|trial| trial.change = "unchanged".into(), "name of its own");
    for name in ["v1.2", "../mend", "two words"] { refused(&|trial| trial.change = name.into(), "small letters"); }
    refused(&|trial| trial.measures[1].domain = String::new(), "cannot be recorded");
    refused(&|trial| trial.measures[2].name = "very ready".into(), "not measured");
    refused(&|trial| trial.rule.clear(), "a rule");
    let mut misspelt: serde_json::Value = serde_json::from_str(include_str!("../../../../experiments/opening/question-24.json")).unwrap();
    misspelt["rule"][0]["at-least-more"] = json!(3);
    assert!(serde_json::from_value::<Trial>(misspelt).is_err());
}

#[test]
fn the_record_names_what_ran_and_does_not_move_with_what_it_cost() {
    let mut runs = runs([100.0, 25.0, 100.0, 25.0, 195.0], [50.0, 30.0, 120.0, 25.0, 195.0]);
    let record = |frozen: &Frozen, runs: &Runs| healed().experiment(frozen, runs, "test").unwrap().manifest_semantic_digest().to_owned();
    let before = record(&frozen(), &runs);
    // A costly world is still a world.
    runs.values_mut().for_each(|run| run.receipt.attempts[0].cost.cpu_millis = Some(90 * 3_600_000));
    assert_eq!(healed().experiment(&frozen(), &runs, "test").unwrap().metric("floors").unwrap().pairs_valid, 3);
    runs.values_mut().for_each(|run| run.receipt.attempts[0].cost.wall_millis = None);
    assert_eq!(before, record(&frozen(), &runs));
    let mut other = frozen();
    other.releases.insert("mend".into(), "3".repeat(64));
    assert_ne!(before, record(&other, &runs));
}

#[test]
fn a_rule_of_figures_alone_needs_no_unchanged_world_and_is_broken_as_soon_as_a_sum_is_past() {
    let mut trial = healed();
    for (clause, bound) in trial.rule.iter_mut().zip([(0, 171), (61, 300), (386, 3000)]) { clause.bound = Bound::Between(bound.0, bound.1); }
    trial.validate().unwrap();
    assert_eq!(trial.jobs().collect::<Vec<_>>(), [("mend", 787), ("mend", 789), ("mend", 791)]);
    let world = |late: f64| finished(&[late, 21.0, 130.0, 25.0, 195.0]);
    let mut runs: Runs = [(("mend".to_owned(), 787), world(90.0))].into();
    let holds = |runs: &Runs| trial.judge(runs).unwrap().iter().map(|found| found.holds).collect::<Vec<_>>();
    assert_eq!(holds(&runs), [Undecided; 5]);
    runs.insert(("mend".into(), 789), world(82.0));
    // Fewer floors than asked so far may still be made up, and deaths cannot be taken back.
    assert_eq!(holds(&runs), [No, Undecided, Undecided, Undecided, Undecided]);
    runs.insert(("mend".into(), 791), world(40.0));
    assert_eq!(holds(&runs), [No, Yes, Yes, Yes, Yes]);
    assert!(!trial.table(&runs, &trial.judge(&runs).unwrap()).contains("unchanged"));
}
