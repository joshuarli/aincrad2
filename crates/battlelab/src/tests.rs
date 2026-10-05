use std::path::PathBuf;

use a2_battle::Recorder;

use crate::lab::{Lab, Sources, root};
use crate::{check, diff};

pub(crate) fn sources() -> Sources {
    Sources { content: root().join("content/battle"), scenarios: root().join("tests/battle/scenarios"), text: root().join("content/battle-text") }
}

pub(crate) fn lab() -> Lab { Lab::load(&sources()).expect("the shipped packs compile") }

/// A scratch copy of the battle pack with one piece of text replaced.
fn variant(name: &str, from: &str, to: &str) -> (PathBuf, Lab) {
    let dir = std::env::temp_dir().join(format!("a2-battlelab-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut replaced = false;
    for entry in std::fs::read_dir(root().join("content/battle")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "kdl") { continue; }
        let text = std::fs::read_to_string(&path).unwrap();
        replaced |= text.contains(from);
        std::fs::write(dir.join(path.file_name().unwrap()), text.replacen(from, to, 1)).unwrap();
    }
    assert!(replaced, "the variant must change something: `{from}` not found");
    let lab = Lab::load(&Sources { content: dir.clone(), ..sources() }).unwrap();
    (dir, lab)
}

#[test]
fn every_fast_check_suite_passes_on_the_shipped_packs() {
    let lab = lab();
    for suite in check::suites().into_iter().filter(|suite| !suite.full_only) {
        if let Err(failure) = (suite.run)(&lab, false) { panic!("{}: {failure}", suite.name); }
    }
}

#[test]
fn project_records_pass_the_mechanical_docs_check() {
    check::docs().unwrap();
}

#[test]
fn trace_diff_reports_identical_runs_and_the_first_divergence_after_a_content_change() {
    let lab = lab();
    let scenario = lab.scenario("kernel-mirror-pair").unwrap();
    let cell = scenario.cells().remove(0);
    let (_, first) = lab.fight(scenario, 7, &cell, Recorder::Log);
    let (_, second) = lab.fight(scenario, 7, &cell, Recorder::Log);
    assert_eq!(diff::report(&first.log, &second.log), "identical");

    // One changed number: the sword hits a little harder.
    let (dir, changed) = variant("trace-diff", "power=10", "power=11");
    let (_, third) = changed.fight(changed.scenario("kernel-mirror-pair").unwrap(), 7, &cell, Recorder::Log);
    let (index, left, right) = diff::first_divergence(&first.log, &third.log).expect("a stronger sword changes the fight");
    let (left, right) = (left.unwrap(), right.unwrap());
    // Everything before the first blow lands is the same; the divergence is the damage itself.
    assert_eq!(left.kind.key(), "damage-applied");
    assert_eq!(right.kind.key(), "damage-applied");
    assert!(first.log.events[..index].iter().zip(&third.log.events[..index]).all(|(a, b)| a == b));
    let report = diff::report(&first.log, &third.log);
    assert!(report.starts_with(&format!("diverge at event {index}")) && report.contains("damage-applied"), "{report}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_stuck_fight_ends_as_a_recorded_stalemate_at_the_structural_limit() {
    let lab = lab();
    let scenario = lab.scenario("kernel-stalemate").unwrap();
    let (_, outcome) = lab.fight(scenario, 1, &scenario.cells()[0], Recorder::Log);
    assert!(outcome.stalled);
    assert!(outcome.results.iter().all(|(_, result)| *result == a2_battle::SideResult::Stalemate));
    assert!(outcome.duration <= scenario.limits.max_ticks);
    assert!(matches!(outcome.log.events.last().unwrap().kind, a2_battle::EventKind::BattleEnded { stalled: true }));
}

#[test]
fn simultaneous_blows_both_land_and_ties_resolve_in_ascending_id() {
    let lab = lab();
    let scenario = lab.scenario("kernel-three-way").unwrap();
    let (_, outcome) = lab.fight(scenario, 1, &scenario.cells()[0], Recorder::Log);
    // All three are ready on the same tick: their first actions start, and resolve, in id order.
    let started: Vec<u16> = outcome.log.events.iter().filter_map(|event| match event.kind { a2_battle::EventKind::ActionStarted { actor, .. } if event.tick == outcome.log.events[1].tick => Some(actor.0), _ => None }).collect();
    assert_eq!(started, [0, 1, 2]);
    let mut last = 0;
    for event in &outcome.log.events { assert!(event.tick >= last, "timestamps never regress"); last = event.tick; }
    for event in &outcome.log.events { if let Some(cause) = event.cause { assert!(cause < event.id, "a cause precedes its effect, so the causal log is acyclic"); } }
}
