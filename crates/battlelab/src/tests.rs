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
    let (dir, changed) = variant("trace-diff", "power=14 channel=\"slash\"", "power=15 channel=\"slash\"");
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

#[test]
fn explain_tells_a_blow_in_pipeline_order_and_only_from_the_trace() {
    use a2_battle::{EventKind, Degree};
    use a2_battle_text::explain::explain;
    let lab = lab();
    // The fully armored defender: every defense layer has something to say.
    let scenario = lab.scenario("duel-armor-ladder").unwrap();
    let told = crate::tell::Told::new(&lab, scenario, 7, 4).unwrap();
    let source = told.source(&lab);
    let log = &told.outcome.log;
    let trace = told.outcome.trace.as_ref().unwrap();
    // A blow that armor met and that still wounded: margin, location, armor, damage and wound all apply.
    let hit = log.events.iter().find(|event| matches!(event.kind, EventKind::AttackResolved { degree, .. } if degree >= Degree::Hit)
        && log.events.iter().any(|later| later.cause == Some(event.id) && matches!(later.kind, EventKind::ArmorDamaged { .. }))
        && log.events.iter().any(|later| matches!(later.kind, EventKind::WoundCreated { .. }) && later.cause.and_then(|cause| log.get(cause)).is_some_and(|damage| damage.cause == Some(event.id)))).expect("an armored blow that wounds");
    let lines = explain(source, hit.id);
    assert_eq!(lines[0].stage, "event");
    assert_eq!(lines[0].event, hit.id);
    let stages: Vec<&str> = lines.iter().filter(|line| line.stage != "event").map(|line| line.stage).collect();
    let position = |stage: &str| stages.iter().position(|known| *known == stage).unwrap_or_else(|| panic!("no {stage} line in {stages:?}"));
    assert!(position("margin") < position("location"));
    assert!(position("location") < position("armor"));
    assert!(position("armor") < position("damage"));
    assert!(position("damage") < position("wound"));
    // Every calculation line is a record in the Trace for an event the blow caused, and none is missing.
    let caused: Vec<_> = lines.iter().filter(|line| line.stage == "event").map(|line| line.event).collect();
    let recorded = trace.records.iter().filter(|record| caused.contains(&record.event)).count();
    assert_eq!(stages.len(), recorded);
    for line in lines.iter().filter(|line| line.stage != "event") { assert!(trace.for_event(line.event).next().is_some(), "{} line has no trace record", line.stage); }
    let margin = &lines.iter().find(|line| line.stage == "margin").unwrap().text;
    assert!(margin.contains("attack") && margin.contains("defense") && margin.contains("perturbation") && margin.contains("stream"), "{margin}");
    let text = crate::tell::explain_event(&lab, &told, hit.id.0).unwrap();
    assert!(text.lines().next().unwrap().starts_with(&format!("#{}", hit.id.0)));
    assert!(crate::tell::explain_event(&lab, &told, 1_000_000).is_err());
}

#[test]
fn the_battle_sheet_has_one_article_tier_switches_and_strikes_that_expand_in_place() {
    use a2_battle_text::reading::{Reading, Viewpoint};
    let lab = lab();
    let told = crate::tell::Told::new(&lab, lab.scenario("duel-mirror").unwrap(), 5, 0).unwrap();
    let reading = Reading::new(told.source(&lab));
    let sheet = a2_battle_text::sheet::sheet(&reading, Viewpoint::Omniscient);
    assert_eq!(sheet.matches("<article class=\"battle-sheet\"").count(), 1);
    assert_eq!(sheet.matches("</article>").count(), 1);
    for hook in ["data-battle-sheet", "data-tier=\"summary\"", "data-tier=\"full\"", "data-tier-panel=\"summary\"", "data-tier-panel=\"full\"", "data-tier-text=\"headline\""] { assert!(sheet.contains(hook), "missing {hook}"); }
    // A strike opens onto its recorded calculation where it stands; nothing is computed in the page.
    let strikes = sheet.matches("<details class=\"hit\"").count();
    assert!(strikes > 0 && strikes == sheet.matches("<div class=\"calc\">").count());
    assert!(sheet.contains("data-stage=\"margin\"") && sheet.contains("data-stage=\"location\"") && sheet.contains("data-stage=\"damage\""));
    assert_eq!(sheet.matches("<section class=\"round\">").count(), sheet.matches("<ol class=\"steps\">").count());
    let page = crate::tell::html(&lab, &told, Viewpoint::Omniscient, "duel <mirror>");
    assert!(page.starts_with("<!doctype html>") && page.contains("duel &lt;mirror&gt;") && !page.contains("duel <mirror>"));
    assert!(page.contains("--font-serif"), "the page embeds the shared stylesheet");
}

#[test]
fn pronouns_come_from_the_dossier_and_default_to_they() {
    use a2_battle_text::narrate::{Tier, narrate};
    use a2_battle_text::reading::{Reading, Source, Viewpoint};
    use a2_battle_text::Pronouns;
    let lab = lab();
    let told = crate::tell::Told::new(&lab, lab.scenario("duel-mirror").unwrap(), 3, 0).unwrap();
    assert!(told.dossier.people.iter().all(|card| card.pronouns == Pronouns::They), "a synthetic dossier never guesses pronouns from a name");
    let plain = narrate(&Reading::new(told.source(&lab)), Tier::Full, Viewpoint::Omniscient).text();
    assert!(!plain.contains(" his ") && !plain.contains(" her ") && !plain.contains(" he ") && !plain.contains(" she "), "{plain}");
    let mut dossier = told.dossier.clone();
    for card in &mut dossier.people { card.pronouns = Pronouns::She; }
    let told_as_she = narrate(&Reading::new(Source { dossier: &dossier, ..told.source(&lab) }), Tier::Full, Viewpoint::Omniscient).text();
    assert!(!told_as_she.contains(" their ") && !told_as_she.contains(" they "), "{told_as_she}");
}

#[test]
fn narrating_a_fight_twice_gives_the_same_words_and_never_changes_the_fight() {
    use a2_battle_text::narrate::{Tier, narrate};
    use a2_battle_text::reading::{Reading, Viewpoint};
    let lab = lab();
    let scenario = lab.scenario("duel-mirror").unwrap();
    let told = crate::tell::Told::new(&lab, scenario, 9, 0).unwrap();
    let first = narrate(&Reading::new(told.source(&lab)), Tier::Full, Viewpoint::Omniscient).text();
    let second = narrate(&Reading::new(told.source(&lab)), Tier::Full, Viewpoint::Omniscient).text();
    assert_eq!(first, second);
    let again = crate::tell::Told::new(&lab, scenario, 9, 0).unwrap();
    assert_eq!(told.outcome.state_digest, again.outcome.state_digest);
    assert_eq!(told.outcome.log_digest, again.outcome.log_digest);
}

/// A decider that does one thing whenever it is legal and otherwise waits.
struct Single { want: a2_battle::AbilityId, wait: a2_battle::AbilityId }
impl a2_battle::Decider for Single {
    fn choose(&mut self, view: &a2_battle::CombatView) -> a2_battle::ActionIntent {
        match view.legal.iter().find(|legal| legal.ability == self.want) {
            Some(legal) => a2_battle::ActionIntent { ability: legal.ability, targets: legal.target.map_or(a2_battle::TargetSpec::SelfOnly, |target| a2_battle::TargetSpec::Actors(vec![target])), aim: None, stance: None },
            None => a2_battle::ActionIntent { ability: self.wait, targets: a2_battle::TargetSpec::SelfOnly, aim: None, stance: None },
        }
    }
}

fn ability(lab: &Lab, name: &str) -> a2_battle::AbilityId { a2_battle::AbilityId(lab.pack.abilities.iter().position(|def| def.name == name).unwrap() as u16) }

fn human(lab: &Lab, id: u16, side: u8) -> a2_battle::CombatantSetup {
    let species = lab.pack.species.iter().position(|def| def.name == "human").unwrap();
    let sword = lab.pack.equipment.iter().position(|def| def.name == "longsword").unwrap();
    a2_battle::CombatantSetup {
        id: a2_battle::ActorId(id), side: a2_battle::SideId(side), species: a2_battle::SpeciesId(species as u16), body: lab.pack.species[species].body, attributes: vec![], build: Default::default(),
        equipment: vec![a2_battle::Equipped { slot: lab.pack.equipment[sword].slot, equipment: a2_battle::EquipmentId(sword as u16), integrity: 100, provenance: 0 }], consumables: vec![], injuries: vec![], start_gauges: vec![],
        knowledge: vec![], doctrine: lab.pack.species[species].doctrine, placement: Default::default(), leader: false, retreat_below: 0, potion_below: 0,
    }
}

fn setup(combatants: Vec<a2_battle::CombatantSetup>, seed: u64) -> a2_battle::Setup {
    let mut sides: Vec<u8> = combatants.iter().map(|combatant| combatant.side.0).collect();
    sides.sort();
    sides.dedup();
    a2_battle::Setup { seed, limits: a2_battle::Limits { max_events: 20_000, max_ticks: 3000 }, arena: a2_battle::Arena { zones: vec![], bands: 1 },
        sides: sides.into_iter().map(|side| a2_battle::SideSetup { id: a2_battle::SideId(side), objective: a2_battle::Objective::Kill, orders: vec![] }).collect(), combatants, script: vec![] }
}

#[test]
fn stabilization_halts_blood_loss_without_restoring_the_fallen() {
    use a2_battle::{Battle, Decider, EventKind, LifeState, Recorder, Step};
    let lab = lab();
    let blood = lab.pack.core.blood.unwrap();
    let deep_cut = a2_battle::WoundId(lab.pack.wounds.iter().position(|def| def.name == "deep-cut").unwrap() as u8);
    // One fighter starts a breath from collapse and bleeding; their ally only ever tends the fallen.
    let mut hurt = human(&lab, 0, 0);
    hurt.start_gauges = vec![(lab.pack.core.vitality, 1)];
    hurt.injuries = vec![a2_battle::Injury { part: a2_battle::PartId(0), wound: Some(deep_cut), severity: 2, permanent: false, treated: false }];
    let battle_setup = setup(vec![hurt, human(&lab, 1, 0), human(&lab, 2, 1)], 11);
    let mut battle = Battle::new(&lab.pack, &battle_setup, Recorder::Log);
    let mut medic = Single { want: ability(&lab, "stabilize"), wait: lab.pack.core.wait };
    let mut enemy = a2_battle::Doctrine::new(&lab.pack);
    let mut idle = Single { want: lab.pack.core.wait, wait: lab.pack.core.wait };
    let mut blood_after: Option<i32> = None;
    let outcome = loop {
        match battle.advance() {
            Step::Done(outcome) => break outcome,
            Step::Need(request) => {
                let fallen = &battle.state().actors[0];
                if fallen.stable && fallen.life == LifeState::Downed {
                    let now = fallen.gauges[blood.index()].cur;
                    assert!(blood_after.is_none_or(|before| now == before), "blood kept falling after stabilization");
                    blood_after = Some(now);
                    assert_eq!(fallen.gauges[lab.pack.core.vitality.index()].cur, 0, "stabilizing restores nothing");
                }
                let intent = match request.actor.0 { 0 => idle.choose(&request.view), 1 => medic.choose(&request.view), _ => enemy.choose(&request.view) };
                battle.submit(request.actor, intent).unwrap();
            }
        }
    };
    let log = &outcome.log;
    let downed = log.events.iter().position(|event| matches!(event.kind, EventKind::Downed { actor, .. } if actor.0 == 0)).expect("the hurt fighter goes down");
    let stabilized = log.events.iter().position(|event| matches!(event.kind, EventKind::Stabilized { actor, by } if actor.0 == 0 && by.0 == 1)).expect("their ally reaches them");
    assert!(downed < stabilized);
    assert!(blood_after.is_some(), "the fight lasted long enough to observe the fallen after stabilization");
}

#[test]
fn stabilize_is_only_offered_for_someone_who_is_down() {
    use a2_battle::{Battle, Recorder, Step};
    let lab = lab();
    let mut battle = Battle::new(&lab.pack, &setup(vec![human(&lab, 0, 0), human(&lab, 1, 0), human(&lab, 2, 1)], 3), Recorder::Off);
    let Step::Need(request) = battle.advance() else { panic!("a fresh fight needs a choice") };
    let stabilize = ability(&lab, "stabilize");
    assert!(request.view.legal.iter().all(|legal| legal.ability != stabilize));
    let intent = a2_battle::ActionIntent { ability: stabilize, targets: a2_battle::TargetSpec::Actors(vec![a2_battle::ActorId(1)]), aim: None, stance: None };
    assert_eq!(battle.submit(request.actor, intent), Err(a2_battle::Reject::IllegalIntent(a2_battle::LegalityReason::BadTarget)));
}

#[test]
fn a_fighter_who_guards_when_hurt_soaks_blows_on_the_guard() {
    use a2_battle::EventKind;
    let lab = lab();
    let doctrine = a2_battle::DoctrineId(lab.pack.doctrines.iter().position(|def| def.name == "guard-when-low").unwrap() as u16);
    let mut careful = human(&lab, 0, 0);
    careful.doctrine = doctrine;
    let mut absorbed = 0;
    for seed in 1..=20 {
        let outcome = a2_battle::resolve(&lab.pack, &setup(vec![careful.clone(), human(&lab, 1, 1)], seed), &mut a2_battle::Doctrine::new(&lab.pack), a2_battle::Recorder::Log);
        for event in &outcome.log.events {
            if let EventKind::GuardResolved { defender, held: true, absorbed: soaked, .. } = event.kind { assert_eq!(defender.0, 0, "only the careful fighter ever guards"); absorbed += soaked; }
        }
    }
    assert!(absorbed > 0, "a held guard takes force that would have reached the body");
}

#[test]
fn a_two_handed_weapon_cannot_be_used_or_taken_back_up_with_one_working_hand() {
    use a2_battle::{Battle, Condition, Recorder, Step};
    let lab = lab();
    let spear = lab.pack.equipment.iter().position(|def| def.name == "spear").unwrap();
    let mut spearman = human(&lab, 0, 0);
    spearman.equipment = vec![a2_battle::Equipped { slot: lab.pack.equipment[spear].slot, equipment: a2_battle::EquipmentId(spear as u16), integrity: 90, provenance: 0 }];
    // The left hand was lost in an earlier fight.
    let body = &lab.pack.bodies[spearman.body.index()];
    let left_hand = body.parts.iter().position(|part| part.name == "left-hand").unwrap();
    spearman.injuries = vec![a2_battle::Injury { part: a2_battle::PartId(left_hand as u8), wound: None, severity: 3, permanent: true, treated: true }];
    let mut battle = Battle::new(&lab.pack, &setup(vec![spearman, human(&lab, 1, 1)], 5), Recorder::Off);
    // The burdened spearman is a little slower to the first decision; let the other fighter wait.
    let request = loop {
        let Step::Need(request) = battle.advance() else { panic!("the fight ended before the spearman chose") };
        if request.actor.0 == 0 { break request; }
        battle.submit(request.actor, a2_battle::ActionIntent { ability: lab.pack.core.wait, targets: a2_battle::TargetSpec::SelfOnly, aim: None, stance: None }).unwrap();
    };
    assert_eq!(battle.state().actors[0].parts[left_hand].condition, Condition::Gone);
    let (thrust, punch, recover) = (ability(&lab, "thrust"), ability(&lab, "punch"), ability(&lab, "recover-weapon"));
    assert!(request.view.legal.iter().all(|legal| legal.ability != thrust), "a spear needs two hands");
    assert!(request.view.legal.iter().any(|legal| legal.ability == punch), "the fighter can still strike with what is left");
    assert!(request.view.legal.iter().all(|legal| legal.ability != recover), "there is nothing to take up that one hand could wield");
}

/// The shipped packs plus one more rules file.
fn extended(name: &str, extra: &str) -> (PathBuf, Lab) {
    let dir = std::env::temp_dir().join(format!("a2-battlelab-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for entry in std::fs::read_dir(root().join("content/battle")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "kdl") { std::fs::copy(&path, dir.join(path.file_name().unwrap())).unwrap(); }
    }
    std::fs::write(dir.join("zz-extra.kdl"), extra).unwrap();
    let lab = Lab::load(&Sources { content: dir.clone(), ..sources() }).unwrap();
    (dir, lab)
}

fn doctrine(lab: &Lab, name: &str) -> a2_battle::DoctrineId { a2_battle::DoctrineId(lab.pack.doctrines.iter().position(|def| def.name == name).unwrap() as u16) }

#[test]
fn a_view_that_differs_in_something_observable_is_reported_by_the_leak_harness() {
    let lab = lab();
    // Hidden differences pass.
    let twin = check::hidden_twin(&lab, 1).unwrap();
    assert!(crate::leak::compare(&lab.pack, &twin).unwrap() >= 1);
    // The same harness, with the opponent visibly wearing a helm in one battle only.
    let mut visible = check::hidden_twin(&lab, 1).unwrap();
    let helm = lab.pack.equipment.iter().position(|def| def.name == "plate-helm").unwrap();
    visible.b = visible.a.clone();
    visible.b.combatants[1].equipment.push(a2_battle::Equipped { slot: lab.pack.equipment[helm].slot, equipment: a2_battle::EquipmentId(helm as u16), integrity: 160, provenance: 0 });
    visible.edit = |_, _| {};
    let report = crate::leak::compare(&lab.pack, &visible).unwrap_err();
    assert!(report.contains("views differ"), "{report}");
}

#[test]
fn a_decision_weighs_at_most_the_structural_cap_of_candidates_however_many_abilities_exist() {
    use a2_battle::{Battle, Decider, Recorder, Step};
    // Forty techniques on one weapon, against two opponents: eighty pairs before the cap.
    let mut extra = String::from("family \"many\" {\n");
    for index in 0..40 { extra.push_str(&format!("    ability \"flourish-{index}\"\n")); }
    extra.push_str("}\nequipment \"showpiece\" slot=\"main-hand\" {\n    weapon family=\"many\" power=10 channel=\"slash\"\n}\n");
    for index in 0..40 { extra.push_str(&format!("ability \"flourish-{index}\" tags=\"melee\" {{\n    intent \"damage\" \"single\"\n    phases startup={} recovery=10\n    selector \"enemy\"\n    effect \"damage\" scale={}\n}}\n", 6 + index % 5, 900 + index)); }
    extra.push_str("doctrine \"weigher\" {\n    utility damage=1000 idle=10\n}\n");
    let (dir, lab) = extended("candidates", &extra);
    let showpiece = lab.pack.equipment.iter().position(|def| def.name == "showpiece").unwrap();
    let mut showman = human(&lab, 0, 0);
    showman.equipment = vec![a2_battle::Equipped { slot: lab.pack.equipment[showpiece].slot, equipment: a2_battle::EquipmentId(showpiece as u16), integrity: 100, provenance: 0 }];
    showman.doctrine = doctrine(&lab, "weigher");
    let fight = setup(vec![showman, human(&lab, 1, 1), human(&lab, 2, 1)], 1);
    let mut battle = Battle::new(&lab.pack, &fight, Recorder::Off);
    let request = loop {
        let Step::Need(request) = battle.advance() else { panic!("the fight ended early") };
        if request.actor.0 == 0 { break request; }
        battle.submit(request.actor, a2_battle::ActionIntent { ability: lab.pack.core.wait, targets: a2_battle::TargetSpec::SelfOnly, aim: None, stance: None }).unwrap();
    };
    assert_eq!(request.view.legal.len(), a2_battle::perception::LEGAL_CAP, "the offer is cut at the structural cap");
    let mut sorted = request.view.legal.clone();
    sorted.sort();
    assert_eq!(sorted, request.view.legal, "candidates come in ascending (ability, target) order");
    let mut first = a2_battle::Doctrine::new(&lab.pack);
    let chosen = first.choose(&request.view);
    assert_eq!(first.last.2 as usize, a2_battle::perception::LEGAL_CAP, "the doctrine weighed exactly what it was offered");
    assert_eq!(chosen, a2_battle::Doctrine::new(&lab.pack).choose(&request.view), "the same view draws the same choice");
    assert!(request.view.legal.contains(&a2_battle::LegalIntent { ability: chosen.ability, target: match &chosen.targets { a2_battle::TargetSpec::Actors(ids) => ids.first().copied(), _ => None } }));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn flight_ends_the_fight_as_fled_and_leaves_the_fugitive_alive_in_the_outcome() {
    use a2_battle::{EventKind, LifeState, SideResult};
    let lab = lab();
    let mut runner = human(&lab, 0, 0);
    // Leaves at the first scratch.
    runner.retreat_below = 999;
    runner.doctrine = doctrine(&lab, "cautious");
    let mut fled = 0;
    for seed in 1..=40 {
        let outcome = a2_battle::resolve(&lab.pack, &setup(vec![runner.clone(), human(&lab, 1, 1)], seed), &mut a2_battle::Doctrine::new(&lab.pack), a2_battle::Recorder::Log);
        let carry = outcome.carryover.iter().find(|carry| carry.actor.0 == 0).unwrap();
        if carry.status != LifeState::Fled { continue; }
        fled += 1;
        assert!(carry.alive && carry.vitality > 0, "a fugitive is still a living person");
        assert_eq!(outcome.results, vec![(a2_battle::SideId(0), SideResult::Fled), (a2_battle::SideId(1), SideResult::Won)]);
        assert!(outcome.log.events.iter().any(|event| matches!(event.kind, EventKind::Fled { actor } if actor.0 == 0)));
        assert!(!outcome.stalled);
    }
    assert!(fled >= 20, "a fighter who wants out usually gets out of a duel: {fled} of 40");
}

#[test]
fn surrender_is_accepted_by_those_who_take_prisoners_and_refused_by_those_who_do_not() {
    use a2_battle::{EventKind, KnowledgeFact, LifeState, Provenance, SideResult, SocialKind, Subject};
    let lab = lab();
    let takes_prisoners = a2_battle::FactKey(lab.pack.facts.iter().position(|def| def.name == "takes-prisoners").unwrap() as u16);
    let mut yielder = human(&lab, 0, 0);
    yielder.doctrine = doctrine(&lab, "honorable");
    // Hurt enough to want out, and believing the other side takes prisoners.
    yielder.start_gauges = vec![(lab.pack.core.vitality, 20)];
    yielder.knowledge = vec![KnowledgeFact { key: takes_prisoners, subject: Subject::Species(yielder.species), value: 1, confidence: 220, provenance: Provenance::Rumor, last_confirmed: 0 }];

    let mut merciful = human(&lab, 1, 1);
    merciful.doctrine = doctrine(&lab, "honorable");
    let outcome = a2_battle::resolve(&lab.pack, &setup(vec![yielder.clone(), merciful], 4), &mut a2_battle::Doctrine::new(&lab.pack), a2_battle::Recorder::Log);
    let carry = outcome.carryover.iter().find(|carry| carry.actor.0 == 0).unwrap();
    assert_eq!((carry.status, carry.alive), (LifeState::Surrendered, true));
    assert_eq!(outcome.results, vec![(a2_battle::SideId(0), SideResult::Surrendered), (a2_battle::SideId(1), SideResult::Won)]);
    let surrendered: Vec<_> = outcome.social.iter().filter(|event| event.kind == SocialKind::Surrendered).collect();
    assert_eq!(surrendered.len(), 1, "one surrender, recorded once");
    assert!(outcome.log.get(surrendered[0].cause).is_some_and(|event| matches!(event.kind, EventKind::Surrendered { actor } if actor.0 == 0)));

    // The belief was wrong: this opponent does not take prisoners.
    let outcome = a2_battle::resolve(&lab.pack, &setup(vec![yielder, human(&lab, 1, 1)], 4), &mut a2_battle::Doctrine::new(&lab.pack), a2_battle::Recorder::Log);
    assert!(outcome.log.events.iter().any(|event| matches!(event.kind, EventKind::SurrenderRefused { actor, by } if actor.0 == 0 && by.0 == 1)), "the refusal is recorded");
    assert!(outcome.social.iter().all(|event| event.kind != SocialKind::Surrendered));
    assert_ne!(outcome.carryover.iter().find(|carry| carry.actor.0 == 0).unwrap().status, LifeState::Surrendered);
}

#[test]
fn a_technique_is_named_only_for_a_viewpoint_that_knows_it() {
    use a2_battle::EventKind;
    use a2_battle_text::narrate::{Tier, narrate};
    use a2_battle_text::pack::{Hole, Piece};
    use a2_battle_text::reading::{Reading, Source, Viewpoint};
    let lab = lab();
    let sword = a2_battle::FamilyId(lab.pack.families.iter().position(|def| def.name == "sword").unwrap() as u8);
    let mut veteran = human(&lab, 0, 0);
    veteran.doctrine = doctrine(&lab, "skilled");
    veteran.build.proficiency = vec![(sword, 600)];
    let fight = setup(vec![veteran, human(&lab, 1, 1)], 6);
    let outcome = a2_battle::resolve(&lab.pack, &fight, &mut a2_battle::Doctrine::new(&lab.pack), a2_battle::Recorder::Log);
    let slant = ability(&lab, "slant");
    assert!(outcome.log.events.iter().any(|event| matches!(event.kind, EventKind::AttackResolved { ability, .. } if ability == slant)), "the veteran used the skill");
    let dossier = a2_battle_text::Dossier { people: fight.combatants.iter().map(|combatant| a2_battle_text::PersonCard { actor: combatant.id, name: if combatant.id.0 == 0 { "Asha".into() } else { "Bren".into() }, ..Default::default() }).collect(), ..Default::default() };
    let source = Source { pack: &lab.pack, text: &lab.text, setup: &fight, dossier: &dossier, log: &outcome.log, trace: None };
    let reading = Reading::new(source);
    // The one who performs the skill knows its name; the one who only met it this once does not.
    let (knowing, unknowing) = (narrate(&reading, Tier::Full, Viewpoint::Participant(a2_battle::ActorId(0))), narrate(&reading, Tier::Full, Viewpoint::Participant(a2_battle::ActorId(1))));
    assert_eq!(knowing.sentences.len(), unknowing.sentences.len());
    let mut named = 0;
    for (told, untold) in knowing.sentences.iter().zip(&unknowing.sentences) {
        assert_eq!((told.phrase, told.variant, told.beat), (untold.phrase, untold.variant, untold.beat), "knowledge changes names, never which sentence is said");
        if told.text == untold.text { continue; }
        // The only difference allowed is the technique's name, in a template that mentions the technique.
        let template = &lab.text.phrases[told.phrase as usize].texts[usize::from(told.variant)];
        assert!(template.pieces.iter().any(|piece| matches!(piece, Piece::Hole(Hole::Ability))), "`{}` differs from `{}` without mentioning a technique", told.text, untold.text);
        assert!(told.text.contains("Slant") && !untold.text.contains("Slant") && untold.text.contains("rapid diagonal cut"), "{} / {}", told.text, untold.text);
        assert_eq!(told.text.replace("Slant", "rapid diagonal cut"), untold.text);
        named += 1;
    }
    assert!(named > 0, "at least one sentence names the technique");
    // The chronicler knows every name.
    assert!(narrate(&reading, Tier::Full, Viewpoint::Omniscient).text().contains("Slant"));
}
