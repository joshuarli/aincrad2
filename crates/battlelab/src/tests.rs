use std::path::PathBuf;

use a2_battle::Recorder;

use crate::lab::{Lab, Sources, root};
use crate::{check, diff};

#[test]
fn coverage_counts_each_key_in_the_full_tier() {
    use a2_battle_text::narrate::{Tier,narrate};
    use a2_battle_text::pack::KeyId;
    use a2_battle_text::reading::{Reading,Viewpoint};
    let lab=lab();
    let told=crate::tell::Told::new(&lab,lab.scenario("duel-mirror").unwrap(),1,0).unwrap();
    let reading=Reading::new(told.source(&lab));
    let full=narrate(&reading,Tier::Full,Viewpoint::Omniscient);
    let headline=narrate(&reading,Tier::Headline,Viewpoint::Omniscient);
    let mut coverage=crate::coverage::Coverage::new(&lab);
    assert_eq!(coverage.distinct_keys(),0);
    coverage.add(&reading,&full,&headline);
    let mut distinct=0;
    for index in 0..lab.text.keys.len() {
        let key=KeyId(u16::try_from(index).unwrap());
        let count=full.sentences.iter().filter(|sentence|sentence.key==key).count() as u64;
        assert_eq!(coverage.key_count(key),count);
        distinct+=usize::from(count>0);
    }
    assert_eq!(coverage.distinct_keys(),distinct);
}

pub(crate) fn sources() -> Sources {
    Sources { content: root().join("content"), layer: root().join("tests/battle/content"), scenarios: root().join("tests/battle/scenarios"), text: root().join("content") }
}

/// Fixture extensions belong to their scratch directory; compilation must not
/// replace the committed source locks with IDs assigned to those extensions.
fn fixture_lab(sources: &Sources) -> crate::lab::Result<Lab> {
    let pack = if sources.layer.is_dir() {
        a2_cardinal::battle::compile_layers_unlocked(&[&sources.content, &sources.layer])?.0
    } else {
        a2_cardinal::battle::compile_battle_unlocked(&sources.content)?.0
    };
    let scenarios = a2_cardinal::battle::compile_scenarios(&sources.scenarios, &pack)?;
    let text = a2_cardinal::battle::text::compile_text_unlocked(&sources.text, &pack)?.0;
    Ok(Lab { pack, scenarios, text })
}

pub(crate) fn lab() -> Lab {
    static LAB: std::sync::OnceLock<Lab> = std::sync::OnceLock::new();
    LAB.get_or_init(|| fixture_lab(&sources()).expect("the shipped packs compile")).clone()
}

/// Every `.kdl` file under a directory.
fn kdl_files(dir: &std::path::Path, into: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() { kdl_files(&path, into); } else if path.extension().is_some_and(|extension| extension == "kdl") { into.push(path); }
    }
}

/// The battle rules of the shipped tree, alone, in a scratch directory a test may change.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("a2-battlelab-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    a2_cardinal::export_facet(&root().join("content"), "battle", &dir).unwrap();
    dir
}

/// A scratch copy of the battle pack with one piece of text replaced.
pub(crate) fn variant(name: &str, from: &str, to: &str) -> (PathBuf, Lab) {
    let dir = scratch(name);
    let mut replaced = false;
    let mut files = Vec::new();
    kdl_files(&dir, &mut files);
    for path in files {
        let text = std::fs::read_to_string(&path).unwrap();
        if replaced || !text.contains(from) { continue; }
        replaced = true;
        std::fs::write(&path, text.replacen(from, to, 1)).unwrap();
    }
    assert!(replaced, "the variant must change something: `{from}` not found");
    let lab = fixture_lab(&Sources { content: dir.clone(), ..sources() }).unwrap();
    (dir, lab)
}

#[test]
fn boss_reference_company_matches_the_authored_minimum_raid() {
    let lab = lab();
    let content = a2_cardinal::compile(&sources().content).unwrap();
    let boss = content.bosses.iter().find(|boss| boss.name == "Illfang the Kobold Lord").unwrap();
    let company = lab.scenario("boss-floor1").unwrap().vary.as_ref().expect("the boss reference varies company size");
    assert_eq!(company.name, "company");
    assert_eq!(company.values.first().copied(), Some(i32::from(boss.raid_min_size)));
}

#[test]
fn every_fast_check_suite_passes_on_the_shipped_packs() {
    let lab = lab();
    for suite in check::suites().into_iter().filter(|suite| !suite.full_only) {
        if let Err(failure) = (suite.run)(&lab, false) { panic!("{}: {failure}", suite.name); }
    }
}

#[test]
fn every_crate_appears_in_both_layout_blocks() {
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
    let (dir, changed) = variant("trace-diff", "family=\"sword\" power=14 channel=\"slash\"", "family=\"sword\" power=15 channel=\"slash\"");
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
    let first_action = outcome.log.events.iter().find(|event| matches!(event.kind, a2_battle::EventKind::ActionStarted { .. })).expect("the three fighters begin acting").tick;
    let started: Vec<u16> = outcome.log.events.iter().filter_map(|event| match event.kind { a2_battle::EventKind::ActionStarted { actor, .. } if event.tick == first_action => Some(actor.0), _ => None }).collect();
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
fn the_gauges_that_move_after_a_blow_are_one_line_of_its_calculation_for_each_combatant() {
    use a2_battle::EventKind;
    use a2_battle_text::explain::{explain, fold_gauge_moves, GAUGE_MOVES};
    let lab = lab();
    let vitality = lab.pack.core.vitality;
    let mut folded_any = false;
    for (name, seed) in [("floor1-hill-wolf-pair", 3), ("floor1-thornback-wasp-pair", 2), ("duel-mirror", 5)] {
        let told = crate::tell::Told::new(&lab, lab.scenario(name).unwrap(), seed, 0).unwrap();
        let source = told.source(&lab);
        for strike in told.outcome.log.events.iter().filter(|event| matches!(event.kind, EventKind::AttackResolved { .. })) {
            let lines = explain(source, strike.id);
            let shown = fold_gauge_moves(source, lines.clone(), vitality);
            folded_any |= shown.len() < lines.len();
            // A combatant keeps fewer than GAUGE_MOVES changes as lines of their own, vitality aside, which the sheet counts blow by blow;
            // a line that says several is the only one of its combatant's and tells a span of ticks.
            let mut alone: Vec<a2_battle::ActorId> = Vec::new();
            for line in shown.iter().filter(|line| line.stage == "event") {
                if let Some(EventKind::GaugeChanged { actor, gauge, .. }) = source.log.get(line.event).map(|event| event.kind) {
                    if gauge != vitality && line.text.contains(" tick ") { alone.push(actor); }
                }
            }
            for actor in &alone { assert!(alone.iter().filter(|other| *other == actor).count() < GAUGE_MOVES, "{name}: one combatant's gauge changes after a blow are not folded"); }
            // Nothing but those lines is dropped: the stages of the calculation and every other event stay.
            assert_eq!(lines.iter().filter(|line| line.stage != "event").count(), shown.iter().filter(|line| line.stage != "event").count(), "{name}");
            assert!(shown.iter().filter(|line| line.stage == "event").count() <= lines.iter().filter(|line| line.stage == "event").count());
        }
    }
    assert!(folded_any, "gauges set moving by a blow are folded somewhere in these fights");
}

#[test]
fn the_battle_sheet_has_one_article_no_tier_switches_and_strikes_that_carry_their_calculation() {
    use a2_battle_text::reading::{Reading, Viewpoint};
    let lab = lab();
    let told = crate::tell::Told::new(&lab, lab.scenario("duel-mirror").unwrap(), 5, 0).unwrap();
    let reading = Reading::new(told.source(&lab));
    let sheet = a2_battle_text::sheet::sheet(&reading, Viewpoint::Omniscient, &a2_battle_text::Plain);
    assert_eq!(sheet.matches("<article class=\"battle-sheet\"").count(), 1);
    assert_eq!(sheet.matches("</article>").count(), 1);
    assert!(sheet.contains("data-battle-sheet"), "missing data-battle-sheet");
    assert!(!sheet.contains("data-tier"), "the sheet has no tiers to switch between");
    // The headline is the fight's, placed above its sheet by the report, so the sheet itself tells none.
    assert!(!sheet.contains("data-tier-text=\"headline\""), "the sheet leaves the headline to the fight");
    assert!(!a2_battle_text::sheet::headline_with_templates(&reading, Viewpoint::Omniscient, &a2_battle_text::Plain, a2_battle_text::sheet::built_in()).is_empty(), "the fight has a headline");
    // A strike carries its recorded calculation behind its sentence, which opens on a click; nothing is computed in the page.
    let strikes = sheet.matches("<details class=\"hit\"").count();
    assert!(strikes > 0 && strikes == sheet.matches("<div class=\"calc\">").count());
    assert!(sheet.contains("data-stage=\"margin\"") && sheet.contains("data-stage=\"location\"") && sheet.contains("data-stage=\"damage\""));
    assert_eq!(sheet.matches("<ol class=\"steps\">").count(), 1, "the blow by blow is one list, each step placed by when it happened");
    let page = crate::tell::html(&lab, &told, Viewpoint::Omniscient, "duel <mirror>");
    assert!(page.starts_with("<!doctype html>") && page.contains("duel &lt;mirror&gt;") && !page.contains("duel <mirror>"));
    assert!(page.contains("--serif:"), "the page embeds the shared stylesheet");
    // The page tells the fight as the report does: rounds of one move to a line, one working open.
    assert!(page.contains("<p class=\"lede\">") && page.contains("<div class=\"told\" data-battle-sheet>") && page.contains("<section class=\"round\"><h3>Round 1</h3><ol class=\"log\">"), "the page lays the log out in rounds");
    assert!(!page.contains("<article class=\"battle-sheet\"") && !page.contains("<ol class=\"steps\">"));
    assert!(page.matches("<details class=\"hit\"").count() == page.matches("<dl class=\"calc\">").count() && page.matches("<details class=\"hit\" open>").count() == 1);
}

/// The vitality each blow of a fight took from whoever it was at, as it landed: a blow that
/// asked for more than its target had left took what was left.
fn taken_by_blow(lab: &Lab, told: &crate::tell::Told) -> std::collections::BTreeMap<a2_battle::EventId, i32> {
    use a2_battle::EventKind;
    let (source, log) = (told.source(lab), &told.outcome.log);
    let vitality = lab.pack.core.vitality;
    let mut left: std::collections::BTreeMap<a2_battle::ActorId, i32> = source.opening().state().actors.iter().map(|fighter| (fighter.id, fighter.gauges[vitality.index()].cur)).collect();
    let mut taken = std::collections::BTreeMap::new();
    for event in &log.events {
        match event.kind {
            EventKind::DamageApplied { target, vitality: asked, .. } => {
                let remaining = left.entry(target).or_default();
                let took = asked.clamp(0, *remaining);
                *remaining -= took;
                if let Some(blow) = event.cause.and_then(|cause| log.get(cause)).filter(|blow| matches!(blow.kind, EventKind::AttackResolved { target: struck, .. } if struck == target) && blow.tick == event.tick) { *taken.entry(blow.id).or_default() += took; }
            }
            EventKind::GaugeChanged { actor, gauge, to, .. } if gauge == vitality => { left.insert(actor, to); }
            _ => {}
        }
    }
    taken
}

#[test]
fn a_blow_is_one_sentence_that_names_its_technique_says_how_it_came_out_and_what_it_left_and_its_figure_is_in_the_sentence() {
    use a2_battle::{Degree, EventKind};
    use a2_battle_text::narrate::{Tier, narrate};
    use a2_battle_text::pack::Standing;
    use a2_battle_text::reading::{Reading, Viewpoint};
    use a2_battle_text::{Concept, Mention};
    let lab = lab();
    let (mut quoted, mut figures, mut named, mut by_verb, mut graded, mut stopped, mut states, mut wounds) = (0, 0, 0, 0, 0, 0, 0, 0);
    for name in ["party-3v3-wolves", "party-vs-kobolds", "duel-mirror", "boss-floor1", "boss-floor1-tail"] {
        for seed in 1..=20 {
            let told = crate::tell::Told::new(&lab, lab.scenario(name).unwrap(), seed, 0).unwrap();
            let reading = Reading::new(told.source(&lab));
            let full = narrate(&reading, Tier::Full, Viewpoint::Omniscient);
            let sheet = a2_battle_text::sheet::sheet(&reading, Viewpoint::Omniscient, &a2_battle_text::Plain);
            let label = format!("{name} seed {seed}");
            // A step is its sentence: nothing is hung after it.
            assert!(!sheet.contains("class=\"tag") && !sheet.contains("class=\"outcome"), "{label}: something trails a sentence");
            for line in sheet.split("<span class=\"line\">").skip(1) {
                let end = ["</span></summary>", "</span></div>"].iter().filter_map(|end| line.find(end)).min().unwrap();
                assert!(plain_text(&line[..end]).ends_with(['.', '!', '?', '"']), "{label}: `{}` does not end as a sentence", plain_text(&line[..end]));
            }
            // The figures beside the sentences (and the few a sentence quotes) never exceed what the log recorded as taken from
            // vitality, and account for everything its blows took: no blow's damage goes unshown.
            let told_damage: i32 = sheet.split("data-damage=\"").skip(1).map(|rest| rest.split('"').next().unwrap().parse::<i32>().unwrap()).sum();
            let recorded: i32 = told.outcome.log.events.iter().map(|event| match event.kind { EventKind::DamageApplied { vitality, .. } => vitality.max(0), _ => 0 }).sum();
            let taken = taken_by_blow(&lab, &told);
            assert!(told_damage <= recorded && told_damage >= taken.values().sum::<i32>(), "{label}: shown {told_damage} of {recorded}, blows took {}", taken.values().sum::<i32>());
            for event in &told.outcome.log.events {
                let EventKind::AttackResolved { target, ability, degree, .. } = event.kind else { continue; };
                let Some(&took) = taken.get(&event.id).filter(|took| **took > 0) else {
                    // A graze or a precise blow that took nothing still says how it came out, where it is told for itself.
                    let grade = match degree { Degree::Graze => Concept::Graze, Degree::Precise => Concept::Precise, _ => continue };
                    let felled = |sentence: &a2_battle_text::Sentence| sentence.evidence.iter().any(|id| matches!(told.outcome.log.get(*id).map(|other| other.kind), Some(EventKind::Died { .. } | EventKind::Downed { .. })));
                    let blows = |sentence: &a2_battle_text::Sentence| sentence.evidence.iter().filter(|id| matches!(told.outcome.log.get(**id).map(|other| other.kind), Some(EventKind::AttackResolved { .. }))).count();
                    if let Some(sentence) = full.sentences.iter().find(|sentence| sentence.storylet.is_none() && sentence.evidence.first() == Some(&event.id) && blows(sentence) == 1 && !felled(sentence)) {
                        assert!(sentence.spans.iter().any(|span| span.mention == Mention::Concept(grade)), "{label}: `{}` took nothing and does not say it was a {grade:?}", sentence.text);
                        stopped += 1;
                    }
                    continue;
                };
                // The blow is told by one sentence of its own beat (an interruption it caused is told by another), which quotes the figure it took when it tells that blow alone, and quotes the right one.
                let telling: Vec<_> = full.sentences.iter().filter(|sentence| sentence.storylet.is_none() && sentence.evidence.contains(&event.id) && reading.beats[sentence.beat as usize].key == "attack-resolved" && reading.beats[sentence.beat as usize].evidence.contains(&event.id)).collect();
                if telling.is_empty() {
                    assert!(full.sentences.iter().any(|sentence| sentence.evidence.contains(&event.id)), "{label}: blow #{} is told by no sentence", event.id.0);
                    continue;
                }
                assert_eq!(telling.len(), 1, "{label}: blow #{} is told by {} sentences", event.id.0, telling.len());
                let sentence = telling[0];
                let spans = |wanted: &dyn Fn(Mention) -> bool| sentence.spans.iter().filter(|span| wanted(span.mention)).count();
                let alone = sentence.evidence.iter().filter(|id| matches!(told.outcome.log.get(**id).map(|other| other.kind), Some(EventKind::AttackResolved { .. }))).count() == 1;
                if alone { assert!(sentence.spans.iter().any(|span| span.mention == Mention::Damage { target, amount: took }), "{label}: `{}` does not say the {took} the blow took", sentence.text); quoted += 1; }
                figures += 1;
                // A technique that stands above a basic blow is named, once; a basic blow is told by its verb.
                let mentions = spans(&|mention| mention == Mention::Ability(ability));
                if lab.text.standing(&lab.pack, ability) > Standing::Basic { assert_eq!(mentions, 1, "{label}: `{}` names its technique {mentions} times", sentence.text); named += 1; }
                else if mentions == 1 { assert_eq!(sentence.verb.as_deref(), sentence.spans.iter().find(|span| span.mention == Mention::Ability(ability)).map(|span| &sentence.text[span.range.clone()]), "{label}: a basic blow's only word for its technique is its verb"); by_verb += 1; }
                // How it came out is said by a wording written for that degree where there is one; a blow that took nothing always says it.
                let grade = match degree { Degree::Graze => Some(Concept::Graze), Degree::Precise => Some(Concept::Precise), _ => None };
                if let Some(grade) = grade && (spans(&|mention| mention == Mention::Concept(grade)) >= 1 || lab.text.phrases[sentence.phrase as usize].when.contains(&a2_battle_text::pack::Cond::Degree(degree))) { graded += 1; }
                states += spans(&|mention| matches!(mention, Mention::Status(_)));
                wounds += spans(&|mention| matches!(mention, Mention::Wound(_)));
            }
        }
    }
    assert!(figures > 200 && named > 20 && by_verb > 50 && graded > 20, "blows are told ({figures}), by name ({named}) or by verb ({by_verb}), and by how they came out ({graded})");
    assert!(quoted * 2 > figures, "a blow told alone quotes its figure ({quoted} of {figures} blows)");
    assert!(states > 0 && wounds > 0, "a state ({states}) and a wound ({wounds}) a blow left its target with are told in its sentence");
    assert!(stopped > 0, "a graze or a precise blow that was wholly stopped is among them");
}

#[test]
fn a_technique_that_strikes_several_at_once_is_told_as_one_move_with_a_calculation_for_each_blow() {
    use a2_battle::EventKind;
    use a2_battle_text::narrate::{Tier, narrate};
    use a2_battle_text::reading::{Reading, Viewpoint};
    use a2_battle_text::Mention;
    let mut lab = lab();
    // Force a mixed-contact sample; production win rates do not guarantee misses.
    let human=lab.pack.species.iter().position(|species|species.name=="human").unwrap();
    lab.pack.species[human].modifiers.push(a2_battle::pack::Modifier {stat:lab.pack.core.evasion.unwrap(),kind:a2_battle::pack::ModKind::Flat,amount:400,category:0,per_stack:false});
    let (mut moves, mut missed) = (0, 0);
    for seed in 1..=8 {
        let told = crate::tell::Told::new(&lab, lab.scenario("boss-floor1-tail").unwrap(), seed, 0).unwrap();
        let reading = Reading::new(told.source(&lab));
        let log = &told.outcome.log;
        let full = narrate(&reading, Tier::Full, Viewpoint::Omniscient);
        let sheet = a2_battle_text::sheet::sheet(&reading, Viewpoint::Omniscient, &a2_battle_text::Plain);
        let taken = taken_by_blow(&lab, &told);
        // The blows of each action, by the action that struck them.
        let mut actions: std::collections::BTreeMap<a2_battle::EventId, Vec<&a2_battle::Event>> = std::collections::BTreeMap::new();
        for event in &log.events {
            if matches!(event.kind, EventKind::AttackResolved { .. }) && let Some(action) = event.cause.and_then(|cause| log.get(cause)).filter(|action| matches!(action.kind, EventKind::ActionResolved { .. })) { actions.entry(action.id).or_default().push(event); }
        }
        for blows in actions.values().filter(|blows| blows.len() > 1) {
            let EventKind::AttackResolved { ability, .. } = blows[0].kind else { unreachable!() };
            // One sentence tells the move, and no other sentence tells any blow of it for itself.
            let telling: Vec<_> = full.sentences.iter().filter(|sentence| sentence.storylet.is_none() && sentence.evidence.first().is_some_and(|lead| blows.iter().any(|blow| blow.id == *lead))).collect();
            assert_eq!(telling.len(), 1, "seed {seed}: a move of {} blows is told by {} sentences", blows.len(), telling.len());
            let sentence = telling[0];
            assert!(blows.iter().all(|blow| sentence.evidence.contains(&blow.id)), "seed {seed}: `{}` leaves out a blow of its move", sentence.text);
            assert_eq!(sentence.spans.iter().filter(|span| span.mention == Mention::Ability(ability)).count(), 1, "seed {seed}: `{}` names its technique once", sentence.text);
            for blow in blows.iter() {
                let EventKind::AttackResolved { target, degree, .. } = blow.kind else { unreachable!() };
                // Everyone it was at is in the sentence by name: struck, or let off.
                assert!(sentence.spans.iter().any(|span| span.mention == Mention::Combatant(target)), "seed {seed}: `{}` does not say what became of one it was at", sentence.text);
                let took = taken.get(&blow.id).copied().unwrap_or(0);
                assert_eq!(sentence.spans.iter().any(|span| span.mention == Mention::Damage { target, amount: took }), took > 0, "seed {seed}: `{}` and the {took} it took from one it was at", sentence.text);
                missed += u32::from(degree == a2_battle::Degree::Miss);
            }
            // The step carries one calculation for each blow.
            let step = sheet.split("<details class=\"hit\"").find(|step| { let opening = &step[..step.find('>').unwrap_or(step.len())]; opening.contains(&format!(" data-beat=\"{}\"", sentence.beat)) && opening.contains(&format!(" data-blows=\"{}\"", blows.len())) }).unwrap_or_else(|| panic!("seed {seed}: no step of {} blows for `{}`", blows.len(), sentence.text));
            let step = step.split("<div class=\"beat\"").next().unwrap();
            assert_eq!(step.matches("<section class=\"blow\"").count(), blows.len(), "seed {seed}");
            assert_eq!(step.matches("data-stage=\"margin\"").count(), blows.len(), "seed {seed}: each blow has its own margin");
            moves += 1;
        }
    }
    assert!(moves >= 8 && missed > 0, "the lord's sweeps were told as moves ({moves}), and some of them missed someone ({missed})");
}

#[test]
fn an_ultimate_is_earned_in_the_fight_thrown_once_and_told_by_name_as_what_it_is() {
    use a2_battle::{Battle, Decider, EventKind, Recorder, Step};
    use a2_battle_text::narrate::{Tier, narrate};
    use a2_battle_text::pack::Standing;
    use a2_battle_text::reading::{Reading, Source, Viewpoint};
    use a2_battle_text::Mention;
    let lab = lab();
    let sword = a2_battle::FamilyId(lab.pack.families.iter().position(|def| def.name == "sword").unwrap() as u8);
    let (strike, wait) = (ability(&lab, "vorpal-strike"), lab.pack.core.wait);
    assert_eq!(lab.text.standing(&lab.pack, strike), Standing::Ultimate);
    let (mut thrown, mut told, mut basic_told) = (0, 0, 0);
    for seed in 1..=30 {
        let mut master = human(&lab, 0, 0);
        master.build.proficiency = vec![(sword, 1000)];
        let mut journeyman = human(&lab, 1, 1);
        journeyman.build.proficiency = vec![(sword, lab.pack.abilities[strike.index()].proficiency - 1)];
        // Someone who only stands there: momentum is built by blows that land, and between equals a duel is over before two have.
        journeyman.doctrine = doctrine(&lab, "idle");
        let fight = setup(vec![master, journeyman], seed);
        let mut battle = Battle::new(&lab.pack, &fight, Recorder::Log);
        let mut anyone = a2_battle::Doctrine::new(&lab.pack);
        let mut opened = false;
        let outcome = loop {
            match battle.advance() {
                Step::Done(outcome) => break outcome,
                Step::Need(request) => {
                    let offered = request.view.legal.iter().any(|legal| legal.ability == strike);
                    if request.actor.0 == 1 { assert!(!offered, "seed {seed}: a hair under the proficiency it asks, it is never offered"); }
                    else if !opened { assert!(!offered, "seed {seed}: nobody opens a fight with it, for the fight has paid for nothing yet"); opened = true; }
                    // The master throws it the moment it is allowed, and otherwise fights as anyone would.
                    let choice = if request.actor.0 == 0 && offered { Single { want: strike, wait }.choose(&request.view) } else { anyone.choose(&request.view) };
                    battle.submit(request.actor, choice).unwrap();
                }
            }
        };
        let starts = outcome.log.events.iter().filter(|event| matches!(event.kind, EventKind::ActionStarted { actor, ability, .. } if actor.0 == 0 && ability == strike)).count();
        assert!(starts <= 1, "seed {seed}: it has one use in a fight and was begun {starts} times");
        thrown += starts;
        let Some(blow) = outcome.log.events.iter().find(|event| matches!(event.kind, EventKind::AttackResolved { ability, .. } if ability == strike)) else { continue; };
        let dossier = a2_battle_text::Dossier { people: fight.combatants.iter().map(|combatant| a2_battle_text::PersonCard { actor: combatant.id, name: if combatant.id.0 == 0 { "Asha".into() } else { "Bren".into() }, ..Default::default() }).collect(), ..Default::default() };
        let reading = Reading::new(Source { pack: &lab.pack, text: &lab.text, setup: &fight, dossier: &dossier, log: &outcome.log, trace: None });
        let full = narrate(&reading, Tier::Full, Viewpoint::Omniscient);
        let sentence = full.sentences.iter().find(|sentence| sentence.storylet.is_none() && sentence.evidence.first() == Some(&blow.id)).unwrap_or_else(|| panic!("seed {seed}: the ultimate is not told"));
        assert!(sentence.text.contains("Asha") && sentence.text.contains("Vorpal Strike") && sentence.spans.iter().filter(|span| span.mention == Mention::Ability(strike)).count() == 1, "seed {seed}: `{}`", sentence.text);
        // Whoever renders the telling is handed the technique, and can mark it by where it stands.
        let page = a2_battle_text::sheet::sheet(&reading, Viewpoint::Omniscient, &|mention: Mention, label: &str| match mention {
            Mention::Ability(named) => format!("<b data-standing=\"{}\">{}</b>", lab.text.standing(&lab.pack, named).name(), a2_battle_text::sheet::escape(label)),
            _ => a2_battle_text::sheet::escape(label),
        });
        assert!(page.contains("<b data-standing=\"ultimate\">Vorpal Strike</b>"), "seed {seed}: the sheet marks the ultimate");
        basic_told += usize::from(page.contains("data-standing=\"basic\""));
        told += 1;
    }
    assert!(thrown >= 8 && told >= 5, "a master willing to throw it gets to in some fights ({thrown} of 30) and it is told ({told})");
    assert!(basic_told>0,"the corpus also marks named basic moves apart from ultimates");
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

/// A decider that does one thing when legal, waits when possible, and follows any remaining legal choice.
pub(crate) struct Single { pub want: a2_battle::AbilityId, pub wait: a2_battle::AbilityId }
impl a2_battle::Decider for Single {
    fn choose(&mut self, view: &a2_battle::CombatView) -> a2_battle::ActionIntent {
        let legal = view.legal.iter().find(|legal| legal.ability == self.want)
            .or_else(|| view.legal.iter().find(|legal| legal.ability == self.wait))
            .or_else(|| view.legal.first())
            .expect("a battle decision has a legal action");
        a2_battle::ActionIntent { instance:legal.instance,generation:legal.generation,ability: legal.ability, targets: legal.target.map_or(a2_battle::TargetSpec::SelfOnly, |target| a2_battle::TargetSpec::Actors(vec![target])), aim: None, stance: None }
    }
}

pub(crate) fn ability(lab: &Lab, name: &str) -> a2_battle::AbilityId { a2_battle::AbilityId(lab.pack.abilities.iter().position(|def| def.name == name).unwrap() as u16) }

pub(crate) fn human(lab: &Lab, id: u16, side: u8) -> a2_battle::CombatantSetup {
    let species = lab.pack.species.iter().position(|def| def.name == "human").unwrap();
    let sword = lab.pack.equipment.iter().position(|def| def.name == "longsword").unwrap();
    a2_battle::CombatantSetup {initial_life:None,stabilized_ticks:0,damage_origin:None,origins:Vec::new(),next_injury:0,
        id: a2_battle::ActorId(id), side: a2_battle::SideId(side), species: a2_battle::SpeciesId(species as u16), body: lab.pack.species[species].body, attributes: vec![], build: Default::default(),
        equipment: vec![a2_battle::Equipped {visor_open:false,part:None, slot: lab.pack.equipment[sword].slot, equipment: a2_battle::EquipmentId(sword as u16), integrity: 100, quality: 1000, provenance: 0 }], consumables: vec![], qualities: vec![], injuries: vec![], start_shares: Vec::new(), start_gauges: vec![], start_statuses: vec![],
        order_scope:a2_battle::OrderScope::Side, orders: Vec::new(), company: None, bonds: Vec::new(), nerve: None, knowledge: vec![], doctrine: lab.pack.species[species].doctrine, secondary_doctrine: None, placement: Default::default(), leader: false, retreat_below: 0, potion_below: 0,
    }
}

pub(crate) fn setup(combatants: Vec<a2_battle::CombatantSetup>, seed: u64) -> a2_battle::Setup {
    let mut sides: Vec<u8> = combatants.iter().map(|combatant| combatant.side.0).collect();
    sides.sort();
    sides.dedup();
    a2_battle::Setup { opening: None, seed, limits: a2_battle::Limits { max_events: 20_000, max_ticks: 3000 }, arena: a2_battle::Arena { zones: vec![], bands: 1 },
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
    hurt.injuries = vec![a2_battle::Injury {id:a2_battle::InjuryInstanceId(0),origin:None,origin_event:None,bled:0,condition:a2_battle::record::Condition::Sound,damage:0,detached:false,care:0, part: a2_battle::PartId(0), wound: Some(deep_cut), severity: 2, permanent: false, treated: false, prosthetic: None }];
    let battle_setup = setup(vec![hurt, human(&lab, 1, 0), human(&lab, 2, 1)], 11);
    let mut battle = Battle::new(&lab.pack, &battle_setup, Recorder::Log);
    let mut medic = Single { want: ability(&lab, "stabilize"), wait: lab.pack.core.wait };
    let mut enemy = a2_battle::Doctrine::new(&lab.pack);
    let mut idle = Single { want: lab.pack.core.wait, wait: lab.pack.core.wait };
    let mut blood_after: Option<(u32,i32)> = None;
    let outcome = loop {
        match battle.advance() {
            Step::Done(outcome) => break outcome,
            Step::Need(request) => {
                let fallen = &battle.state().actors[0];
                if fallen.stable && fallen.life == LifeState::Downed {
                    let now = fallen.gauges[blood.index()].cur;
                    let window = fallen.statuses.iter().find(|status| Some(status.status) == lab.pack.core.stabilized).expect("a stable fighter has a safety window").uid;
                    assert!(blood_after.is_none_or(|(previous,before)| window != previous || now == before), "blood kept falling during the stabilization window");
                    blood_after = Some((window,now));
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
    let intent = a2_battle::ActionIntent {instance:crate::tests::intent(&battle,request.actor,stabilize,None).instance,generation:a2_battle::SourceGeneration(0),ability: stabilize, targets: a2_battle::TargetSpec::Actors(vec![a2_battle::ActorId(1)]), aim: None, stance: None };
    assert_eq!(battle.submit(request.actor, intent), Err(a2_battle::Reject::IllegalIntent(a2_battle::LegalityReason::BadTarget)));
}

#[test]
fn a_fighter_who_guards_when_hurt_soaks_blows_on_the_guard() {
    use a2_battle::EventKind;
    let lab = lab();
    let doctrine = a2_battle::DoctrineId(lab.pack.doctrines.iter().position(|def| def.name == "guard-when-low").unwrap() as u16);
    let mut careful = human(&lab, 0, 0);
    careful.doctrine = doctrine;careful.start_shares=vec![(lab.pack.core.vitality,350)];
    let mut absorbed = 0;let mut guard_actions=0;let mut guards=Vec::new();
    for seed in 1..=20 {
        let mut attacker=human(&lab,1,1);let agility=a2_battle::AttributeId(lab.pack.attributes.iter().position(|attribute|attribute=="agility").unwrap() as u8);attacker.attributes.push((agility,14));
        let outcome = a2_battle::resolve(&lab.pack, &setup(vec![careful.clone(), attacker], seed), &mut a2_battle::Doctrine::new(&lab.pack), a2_battle::Recorder::Log);
        for event in &outcome.log.events {
            if matches!(event.kind,EventKind::ActionStarted {ability,..} if lab.pack.abilities[ability.index()].name=="guard") {guard_actions+=1;}
            if let EventKind::GuardResolved {held,absorbed,..}=event.kind {guards.push((held,absorbed));}
            if let EventKind::GuardResolved { defender, held: true, absorbed: soaked, .. } = event.kind { assert_eq!(defender.0, 0, "only the careful fighter ever guards"); absorbed += soaked; }
        }
    }
    assert!(absorbed > 0, "a held guard takes force that would have reached the body: {guard_actions} guards: {guards:?}");
}

#[test]
fn a_two_handed_weapon_cannot_be_used_or_taken_back_up_with_one_working_hand() {
    use a2_battle::{Battle, Condition, Recorder, Step};
    let lab = lab();
    let spear = lab.pack.equipment.iter().position(|def| def.name == "spear").unwrap();
    let mut spearman = human(&lab, 0, 0);
    spearman.equipment = vec![a2_battle::Equipped {visor_open:false,part:None, slot: lab.pack.equipment[spear].slot, equipment: a2_battle::EquipmentId(spear as u16), integrity: 90, quality: 1000, provenance: 0 }];
    // The left hand was lost in an earlier fight.
    let body = &lab.pack.bodies[spearman.body.index()];
    let left_hand = body.parts.iter().position(|part| part.name == "left-hand").unwrap();
    spearman.injuries = vec![a2_battle::Injury {id:a2_battle::InjuryInstanceId(0),origin:None,origin_event:None,bled:0,condition:a2_battle::record::Condition::Sound,damage:0,detached:false,care:0, part: a2_battle::PartId(left_hand as u8), wound: None, severity: 3, permanent: true, treated: true, prosthetic: None }];
    let mut battle = Battle::new(&lab.pack, &setup(vec![spearman, human(&lab, 1, 1)], 5), Recorder::Off);
    // The burdened spearman is a little slower to the first decision; let the other fighter wait.
    let request = loop {
        let Step::Need(request) = battle.advance() else { panic!("the fight ended before the spearman chose") };
        if request.actor.0 == 0 { break request; }
        battle.submit(request.actor, a2_battle::ActionIntent {instance:request.view.legal.iter().find(|legal|legal.ability==lab.pack.core.wait).unwrap().instance,generation:a2_battle::SourceGeneration(0),ability: lab.pack.core.wait, targets: a2_battle::TargetSpec::SelfOnly, aim: None, stance: None }).unwrap();
    };
    assert_eq!(battle.state().actors[0].parts[left_hand].condition, Condition::Gone);
    let (thrust, punch, recover) = (ability(&lab, "thrust"), ability(&lab, "punch"), ability(&lab, "recover-weapon"));
    assert!(request.view.legal.iter().all(|legal| legal.ability != thrust), "a spear needs two hands");
    assert!(request.view.legal.iter().any(|legal| legal.ability == punch), "the fighter can still strike with what is left");
    assert!(request.view.legal.iter().all(|legal| legal.ability != recover), "there is nothing to take up that one hand could wield");
}

/// The shipped packs plus one more rules file.
pub(crate) fn extended(name: &str, extra: &str) -> (PathBuf, Lab) {
    let dir = scratch(name);
    std::fs::write(dir.join("zz-extra.kdl"), extra).unwrap();
    let lab = fixture_lab(&Sources { content: dir.clone(), ..sources() }).unwrap();
    (dir, lab)
}

#[test]
fn extended_fixtures_leave_the_shared_layer_lock_unchanged() {
    let lock = sources().layer.join("ids.lock");
    let before = std::fs::read(&lock).unwrap();
    let (dir, lab) = extended("lock-regression", r#"ability "fixture-lock-step" tags="movement" {
    intent "mobility"
    phases startup=0 recovery=8
    effect "move" dir="away" bands=1
}
family "fixture-lock-family" {
    ability "fixture-lock-step"
}
"#);
    assert!(lab.pack.abilities.iter().any(|ability| ability.name == "fixture-lock-step"));
    let after = std::fs::read(&lock).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    assert!(before == after, "loading a test fixture must leave the shared layer lock unchanged");
}

pub(crate) fn doctrine(lab: &Lab, name: &str) -> a2_battle::DoctrineId { a2_battle::DoctrineId(lab.pack.doctrines.iter().position(|def| def.name == name).unwrap() as u16) }

#[test]
fn the_leak_harness_stops_at_visible_changes_and_reports_changed_offers() {
    let lab = lab();
    // Hidden differences pass.
    let twin = check::hidden_twin(&lab, 1).unwrap();
    assert!(crate::leak::compare(&lab.pack, &twin).unwrap() >= 1);
    // The same harness, with the opponent visibly wearing a helm in one battle only.
    let mut visible = check::hidden_twin(&lab, 1).unwrap();
    let helm = lab.pack.equipment.iter().position(|def| def.name == "plate-helm").unwrap();
    visible.b = visible.a.clone();
    visible.b.combatants[1].equipment.push(a2_battle::Equipped {visor_open:false,part:None, slot: lab.pack.equipment[helm].slot, equipment: a2_battle::EquipmentId(helm as u16), integrity: 160, quality: 1000, provenance: 0 });
    visible.edit = |_, _| {};
    assert_eq!(crate::leak::compare(&lab.pack, &visible).unwrap(), 0, "visible armor establishes the observation boundary before any comparable decision");
    // An offer mismatch with the same projected observations must still fail.
    let mut changed = check::hidden_twin(&lab, 1).unwrap();
    changed.b = changed.a.clone();
    changed.edit = |pack, state| {
        let viewer = &mut state.actors[0];
        for known in &mut viewer.abilities { if pack.abilities[known.ability.index()].intents.contains(&a2_battle::pack::IntentKind::Damage) { known.ready_at = 5000; } }
    };
    let report = crate::leak::compare(&lab.pack, &changed).unwrap_err();
    assert!(report.contains("views differ"), "{report}");
}

#[test]
fn a_decision_weighs_the_complete_offer_however_many_abilities_exist() {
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
    showman.equipment = vec![a2_battle::Equipped {visor_open:false,part:None, slot: lab.pack.equipment[showpiece].slot, equipment: a2_battle::EquipmentId(showpiece as u16), integrity: 100, quality: 1000, provenance: 0 }];
    showman.doctrine = doctrine(&lab, "weigher");
    let fight = setup(vec![showman, human(&lab, 1, 1), human(&lab, 2, 1)], 1);
    let mut battle = Battle::new(&lab.pack, &fight, Recorder::Off);
    let request = loop {
        let Step::Need(request) = battle.advance() else { panic!("the fight ended early") };
        if request.actor.0 == 0 { break request; }
        battle.submit(request.actor, a2_battle::ActionIntent {instance:request.view.legal.iter().find(|legal|legal.ability==lab.pack.core.wait).unwrap().instance,generation:a2_battle::SourceGeneration(0),ability: lab.pack.core.wait, targets: a2_battle::TargetSpec::SelfOnly, aim: None, stance: None }).unwrap();
    };
    assert!(request.view.legal.len()>=80,"all forty techniques against both opponents remain legal");
    let choices:Vec<_>=request.view.legal.iter().collect();
    let mut sorted = choices.clone();
    sorted.sort();
    assert_eq!(sorted, choices, "candidates come in ascending (instance, target) order");
    let mut first = a2_battle::Doctrine::new(&lab.pack);
    let chosen = first.choose(&request.view);
    assert_eq!(first.last.2,request.view.legal.len(),"the doctrine weighed the complete offer");
    assert_eq!(chosen, a2_battle::Doctrine::new(&lab.pack).choose(&request.view), "the same view draws the same choice");
    assert!(request.view.legal.iter().any(|legal|legal.instance==chosen.instance&&legal.generation==chosen.generation&&legal.ability==chosen.ability&&legal.target==match &chosen.targets {a2_battle::TargetSpec::Actors(ids)=>ids.first().copied(),_=>None}));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn every_way_a_person_fights_closes_with_an_enemy_who_will_not_come_to_them() {
    use a2_battle::SideResult;
    let lab = lab();
    for name in ["adventurer", "bold", "cautious", "opportunist", "skilled", "honorable", "duelist"] {
        let mut fighter = human(&lab, 0, 0);
        fighter.doctrine = doctrine(&lab, name);
        // Two bands off and never moving: nothing happens unless the fighter crosses the ground.
        let mut still = human(&lab, 1, 1);
        still.doctrine = doctrine(&lab, "idle");
        still.placement.band = 2;
        let mut fight = setup(vec![fighter, still], 3);
        fight.arena.bands = 3;
        let outcome = a2_battle::resolve(&lab.pack, &fight, &mut a2_battle::Doctrine::new(&lab.pack), a2_battle::Recorder::Off);
        assert!(!outcome.stalled, "{name} stood where it was until the fight was called off");
        assert_eq!(outcome.results, vec![(a2_battle::SideId(0), SideResult::Won), (a2_battle::SideId(1), SideResult::Lost)], "{name} against someone who only stands there");
    }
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
    // Which sentence a blow gets depends on what it did, so look across a handful of
    // fights: every one must keep the rule, and some sentence among them names the skill.
    let (mut named, mut chronicled) = (0, false);
    for seed in 1..=12 {
    let fight = setup(vec![veteran.clone(), human(&lab, 1, 1)], seed);
    let outcome = a2_battle::resolve(&lab.pack, &fight, &mut a2_battle::Doctrine::new(&lab.pack), a2_battle::Recorder::Log);
    let slant = ability(&lab, "slant");
    if !outcome.log.events.iter().any(|event| matches!(event.kind, EventKind::AttackResolved { ability, .. } if ability == slant)) { continue; }
    let dossier = a2_battle_text::Dossier { people: fight.combatants.iter().map(|combatant| a2_battle_text::PersonCard { actor: combatant.id, name: if combatant.id.0 == 0 { "Asha".into() } else { "Bren".into() }, ..Default::default() }).collect(), ..Default::default() };
    let source = Source { pack: &lab.pack, text: &lab.text, setup: &fight, dossier: &dossier, log: &outcome.log, trace: None };
    let reading = Reading::new(source);
    // Hold the observer and their physical evidence fixed: briefing changes the name
    // they know, while another participant would also have different private source facts.
    let mut informed=fight.clone();
    informed.combatants[1].knowledge.push(a2_battle::KnowledgeFact {key:lab.pack.core.signature.unwrap(),subject:a2_battle::Subject::Ability(slant),value:1,confidence:255,provenance:a2_battle::Provenance::Briefed,last_confirmed:0});
    let known_source=Source {setup:&informed,..source};
    let known_reading=Reading::new(known_source);
    let viewpoint=Viewpoint::Participant(a2_battle::ActorId(1));
    let (knowing, unknowing) = (narrate(&known_reading, Tier::Full, viewpoint), narrate(&reading, Tier::Full, viewpoint));
    // Authored interpretations can choose knowledge-dependent phrases; ordinary events
    // keep their sentence identity while technique names follow what the viewpoint knows.
    for (source,narration) in [(known_source,&knowing),(source,&unknowing)] {
        for sentence in &narration.sentences {
            for span in &sentence.spans {
                if let a2_battle_text::Mention::Ability(ability)=span.mention
                    && let Some(term)=lab.text.term(a2_battle_text::pack::TermKind::Ability,ability.0)
                    && let Some(name)=&term.known
                    && &sentence.text[span.range.clone()]==name {
                    assert!(source.knows(viewpoint,ability,reading.beats[sentence.beat as usize].lead),"an unknown technique's proper name leaked: {}",sentence.text);
                }
            }
        }
    }
    let gauge_key = lab.text.key("gauge-changed").unwrap();
    let public = |sentences: &[a2_battle_text::Sentence]| sentences.iter().enumerate().filter_map(|(index, sentence)| {
        (sentence.storylet.is_none() && sentence.key != gauge_key).then_some(index)
    }).collect::<Vec<_>>();
    // Interpreted storylets may change with a briefing; ordinary public events stay aligned.
    let known_events = public(&knowing.sentences);
    let unknown_events = public(&unknowing.sentences);
    let identity = |sentence: &a2_battle_text::Sentence| (sentence.phrase, sentence.variant, sentence.beat);
    let unknown_identity: Vec<_> = unknown_events.iter().map(|index| identity(&unknowing.sentences[*index])).collect();
    let known_only: Vec<_> = known_events.iter().map(|index| &knowing.sentences[*index]).filter(|sentence| !unknown_identity.contains(&identity(sentence))).map(|sentence| (sentence.key, sentence.beat, sentence.evidence.clone())).collect();
    assert_eq!(known_events.len(),unknown_events.len(), "known-only sentences: {known_only:?}");
    for (known, unknown) in known_events.iter().zip(&unknown_events) {
        let (told, untold) = (&knowing.sentences[*known], &unknowing.sentences[*unknown]);
        assert_eq!((told.phrase, told.variant, told.beat), (untold.phrase, untold.variant, untold.beat), "knowledge changes names, never which sentence is said: `{}` / `{}`", told.text, untold.text);
        // The verb of a blow is drawn from the table of the weapon's family, which only the one who wielded it sees:
        // a different verb in the same sentence is the same sentence.
        let plain = |sentence: &a2_battle_text::Sentence| match &sentence.verb { Some(verb) => sentence.text.replacen(verb.as_str(), "V", 1), None => sentence.text.clone() };
        let (told_plain, untold_plain) = (plain(told), plain(untold));
        if told_plain == untold_plain { continue; }
        // The only other difference allowed is the technique's name, in a template that mentions the technique.
        let template = &lab.text.phrases[told.phrase as usize].texts[usize::from(told.variant)];
        assert!(template.pieces.iter().any(|piece| matches!(piece, Piece::Hole(Hole::Ability))), "`{}` differs from `{}` without mentioning a technique", told.text, untold.text);
        assert!(told.text.contains("Slant") && !untold.text.contains("Slant") && untold.text.contains("rapid diagonal cut"), "{} / {}", told.text, untold.text);
        assert_eq!(told_plain.replace("Slant", "rapid diagonal cut"), untold_plain);
        named += 1;
    }
    // The chronicler knows every name.
    chronicled |= narrate(&reading, Tier::Full, Viewpoint::Omniscient).text().contains("Slant");
    }
    assert!(named > 0, "at least one sentence names the technique");
    assert!(chronicled, "the chronicler knows every name");
}

#[test]
fn mentions_say_who_a_stretch_names_and_plain_rendering_is_the_escaped_text() {
    use a2_battle_text::explain::explain;
    use a2_battle_text::narrate::{Tier, narrate};
    use a2_battle_text::reading::{Reading, Viewpoint};
    use a2_battle_text::sheet::escape;
    use a2_battle_text::{Mention, Plain};
    let lab = lab();
    for name in ["duel-mirror", "duel-armor-ladder", "party-3v3-wolves"] {
        let told = crate::tell::Told::new(&lab, lab.scenario(name).unwrap(), 7, 0).unwrap();
        let source = told.source(&lab);
        let reading = Reading::new(source);
        let mut mentioned = 0;
        for tier in [Tier::Headline, Tier::Full] {
            let narration = narrate(&reading, tier, Viewpoint::Omniscient);
            // The default resolver is what the text always was.
            assert_eq!(narration.html(&Plain), escape(&narration.text()), "{name} {tier:?}");
            for sentence in &narration.sentences {
                let mut end = 0;
                for span in &sentence.spans {
                    assert!(end <= span.range.start && span.range.start < span.range.end && sentence.text.is_char_boundary(span.range.start) && sentence.text.is_char_boundary(span.range.end), "`{}` has a span out of order or off a character", sentence.text);
                    end = span.range.end;
                    let label = &sentence.text[span.range.clone()];
                    // A named combatant is mentioned by exactly their name, with no grammar inside it.
                    if let Mention::Combatant(actor) = span.mention && let Some(card) = told.dossier.person(actor).filter(|card| !card.name.is_empty()) { assert_eq!(label, card.name); }
                    // A creature is mentioned by its kind; the article and the ordinal are grammar around it.
                    else if let Mention::Combatant(_) = span.mention { assert!(!["the ", "another ", "first ", "second ", "third "].iter().any(|lead| label.to_lowercase().starts_with(lead)), "`{label}` carries grammar inside the mention"); }
                    mentioned += 1;
                }
            }
        }
        assert!(mentioned > 0, "{name}: nothing was mentioned");
        // The calculation names the same people, not engine keys and actor numbers.
        let strike = told.outcome.log.events.iter().find(|event| matches!(event.kind, a2_battle::EventKind::AttackResolved { .. })).unwrap();
        let lines = explain(source, strike.id);
        assert!(lines.iter().any(|line| line.spans.iter().any(|span| matches!(span.mention, Mention::Combatant(_)))), "{name}: the calculation names no one");
        for line in &lines { assert_eq!(line.html(&Plain), escape(&line.text)); }
        assert!(!lines.iter().any(|line| told.instance.actors.iter().any(|(key, id)| line.text.contains(&format!("{key} {}", id.0)))), "{name}: an engine key and actor number reached the calculation");
    }
}

#[test]
fn terms_of_the_rules_are_mentions_and_the_plain_resolver_gives_the_text_as_it_always_was() {
    use a2_battle::EventKind;
    use a2_battle_text::explain::{describe, explain};
    use a2_battle_text::narrate::{Tier, narrate};
    use a2_battle_text::reading::{Reading, Viewpoint};
    use a2_battle_text::sheet::{escape, sheet};
    use a2_battle_text::{Mention, Plain, Span};
    let lab = lab();
    let pack = &lab.pack;
    let well_formed = |text: &str, spans: &[Span]| {
        let mut end = 0;
        for span in spans {
            assert!(end <= span.range.start && span.range.start < span.range.end && text.is_char_boundary(span.range.start) && text.is_char_boundary(span.range.end), "`{text}` has a span out of order or off a character");
            end = span.range.end;
        }
    };
    let family = |mention: Mention| match mention {
        Mention::Combatant(_) | Mention::Species(_) | Mention::Equipment { .. } | Mention::Consumable(_) | Mention::Outsider(_) => "entity",
        Mention::Status(_) => "status", Mention::Wound(_) => "wound", Mention::Part { .. } => "part", Mention::Ability(_) => "ability", Mention::Gauge(_) => "gauge",
        Mention::Stat(_) => "stat", Mention::Channel(_) => "channel", Mention::Family(_) => "family", Mention::Cue(_) => "cue", Mention::Attribute(_) => "attribute",
        Mention::Capacity(_) => "capacity", Mention::Stance(_) => "stance", Mention::Prosthetic(_) => "prosthetic", Mention::Fact(_) => "fact", Mention::Concept(_) => "concept",
        Mention::Damage { .. } => "figure",
    };
    let mut in_prose = std::collections::BTreeSet::new();
    let mut in_calculation = std::collections::BTreeSet::new();
    let (mut pinned, mut outcomes) = (0, 0);
    for name in ["duel-mirror", "duel-armor-ladder", "duel-conditioning", "party-3v3-wolves", "boss-floor1"] {
        let told = crate::tell::Told::new(&lab, lab.scenario(name).unwrap(), 7, 0).unwrap();
        let source = told.source(&lab);
        let reading = Reading::new(source);
        // Prose: marking a term changes no word of it, so the plain rendering is the text escaped.
        for tier in [Tier::Headline, Tier::Full] {
            let narration = narrate(&reading, tier, Viewpoint::Omniscient);
            assert_eq!(narration.html(&Plain), escape(&narration.text()), "{name} {tier:?}");
            for sentence in &narration.sentences {
                well_formed(&sentence.text, &sentence.spans);
                in_prose.extend(sentence.spans.iter().map(|span| family(span.mention)));
            }
        }
        // The terse lines of the calculation view read exactly as they did before their terms
        // were marked: what follows the subject of each is the engine's own wording.
        let part = |owner: a2_battle::ActorId, part: a2_battle::PartId| pack.bodies[source.entrant(owner).unwrap().body.index()].parts[part.index()].name.clone();
        for event in &told.outcome.log.events {
            let (text, spans) = describe(source, event).into_parts();
            well_formed(&text, &spans);
            in_calculation.extend(spans.iter().map(|span| family(span.mention)));
            let ending = match event.kind {
                EventKind::AttackResolved { target, ability, location, margin, degree, .. } => Some(format!(" with {}: {} (margin {margin}){}", pack.abilities[ability.index()].name,
                    match degree { a2_battle::Degree::Miss => "miss", a2_battle::Degree::Graze => "graze", a2_battle::Degree::Hit => "hit", a2_battle::Degree::Precise => "precise hit" }, location.map_or(String::new(), |struck| format!(" at {}", part(target, struck))))),
                EventKind::DamageApplied { target, part: struck, channel, amount, vitality, .. } => Some(format!(" took {amount} {} damage{}, vitality −{vitality}", pack.channels[channel.index()].name, struck.map_or(String::new(), |struck| format!(" to {}", part(target, struck))))),
                EventKind::WoundCreated { target, part: struck, kind, severity } => Some(format!(" wounded: {} on {} (severity {severity})", pack.wounds[kind.index()].name, part(target, struck))),
                EventKind::PartConditionChanged { actor, part: changed, from, to } => Some(format!("'s {}: {from:?} → {to:?}", part(actor, changed)).to_lowercase()),
                EventKind::GuardResolved { kind, held, absorbed, .. } => Some(format!(" {:?} {}: absorbed {absorbed}", kind, if held { "held" } else { "failed" }).to_lowercase()),
                EventKind::StatusApplied { status, stacks, .. } => Some(format!(" gained {} ×{stacks}", pack.statuses[status.index()].name)),
                EventKind::StatusExpired { status, .. } => Some(format!(" lost {}", pack.statuses[status.index()].name)),
                EventKind::GaugeChanged { gauge, from, to, .. } => Some(format!("'s {}: {from} → {to}", pack.gauges[gauge.index()].name)),
                EventKind::ActionResolved { ability, .. } => Some(format!("'s {} resolved", pack.abilities[ability.index()].name)),
                EventKind::Downed { .. } => Some(" went down".to_owned()),
                EventKind::Died { .. } => Some(" died".to_owned()),
                _ => None,
            };
            if let Some(ending) = ending {
                assert!(text.ends_with(&ending), "{name}: `{text}` no longer ends `{ending}`");
                pinned += 1;
            }
        }
        for strike in told.outcome.log.events.iter().filter(|event| matches!(event.kind, EventKind::AttackResolved { .. })).take(40) {
            for line in explain(source, strike.id) {
                well_formed(&line.text, &line.spans);
                assert_eq!(line.html(&Plain), escape(&line.text));
                in_calculation.extend(line.spans.iter().map(|span| family(span.mention)));
                if line.stage == "margin" { assert!(line.text.starts_with("attack ") && line.text.contains(" − defense ") && line.text.contains(" + perturbation ") && line.text.contains("; miss below ") && line.text.contains(", graze below 0, precise from "), "{name}: `{}`", line.text); }
            }
        }
        // The whole sheet: a resolver that only wraps what is mentioned differs from the plain one by its wrappers alone.
        let plain = sheet(&reading, Viewpoint::Omniscient, &Plain);
        let wrapped = sheet(&reading, Viewpoint::Omniscient, &|_: Mention, label: &str| format!("\u{1}{}\u{2}", escape(label)));
        assert!(wrapped.contains('\u{1}'));
        assert_eq!(wrapped.replace(['\u{1}', '\u{2}'], ""), plain, "{name}");
        // The sheet adds no word to the blow by blow: under its markup every sentence is the narrator's.
        // It leaves out only the sentences that say nothing but that a gauge moved.
        let bare = plain_text(&plain);
        for sentence in narrate(&reading, Tier::Full, Viewpoint::Omniscient).sentences.iter().filter(|sentence| !a2_battle_text::sheet::only_gauges(reading.source, sentence)) { assert!(bare.contains(&escape(&sentence.text)), "{name}: the sheet changed the sentence `{}`", sentence.text); }
        outcomes += plain.matches("data-damage=").count();
    }
    assert!(outcomes > 0, "the fights deal damage the sheet tells");
    assert!(pinned > 500, "the fights exercise the calculation's wording: {pinned} lines");
    // Between them these fights name every family of term the engine's own vocabulary has a word for.
    for wanted in ["entity", "part", "ability", "status"] { assert!(in_prose.contains(wanted), "no {wanted} is named in any telling: {in_prose:?}"); }
    for wanted in ["entity", "part", "ability", "status", "wound", "gauge", "stat", "channel", "attribute", "capacity", "concept"] { assert!(in_calculation.contains(wanted), "no {wanted} is named in any calculation: {in_calculation:?}"); }
}

/// Markup without its tags.
fn plain_text(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some(start) = rest.find('<') {
        out.push_str(&rest[..start]);
        rest = &rest[start + rest[start..].find('>').expect("a tag closes") + 1..];
    }
    out.push_str(rest);
    out
}

#[test]
fn a_possessive_stays_outside_the_name_it_follows_and_hostile_names_are_escaped_once() {
    use a2_battle_text::narrate::{Tier, narrate};
    use a2_battle_text::reading::{Reading, Source, Viewpoint};
    use a2_battle_text::Mention;
    let lab = lab();
    let told = crate::tell::Told::new(&lab, lab.scenario("duel-mirror").unwrap(), 5, 0).unwrap();
    let mut dossier = told.dossier.clone();
    for card in &mut dossier.people { card.name = format!("X<{}&co>", card.actor.0); }
    let reading = Reading::new(Source { dossier: &dossier, ..told.source(&lab) });
    let full = narrate(&reading, Tier::Full, Viewpoint::Omniscient);
    let possessive = full.sentences.iter().any(|sentence| sentence.spans.iter().any(|span| matches!(span.mention, Mention::Combatant(_)) && sentence.text[span.range.end..].starts_with("'s")));
    assert!(possessive, "a name followed by 's somewhere in the telling");
    let seen = std::cell::RefCell::new(Vec::new());
    let html = full.html(&|mention: Mention, label: &str| { seen.borrow_mut().push((mention, label.to_owned())); format!("<a>{}</a>", a2_battle_text::sheet::escape(label)) });
    assert!(!html.contains("X<0&co>") && html.contains("<a>X&lt;0&amp;co&gt;</a>&#39;s"), "escaped once, with the possessive outside the link");
    assert!(seen.borrow().iter().all(|(mention, label)| match mention { Mention::Combatant(actor) => *label == format!("X<{}&co>", actor.0), _ => true }));
}

pub(crate) fn intent(battle:&a2_battle::Battle<'_>,actor:a2_battle::ActorId,ability: a2_battle::AbilityId, target: Option<u16>) -> a2_battle::ActionIntent {
    let fighter=battle.state().actors.iter().find(|fighter|fighter.id==actor).expect("fixture actor");
    let slot=fighter.abilities.iter().position(|known|known.ability==ability);
    let instance=slot.map_or(a2_battle::AbilityInstanceId(u32::MAX),|slot|a2_battle::AbilityInstanceId(slot as u32));
    let generation=slot.map_or(a2_battle::SourceGeneration(0),|slot|fighter.abilities[slot].generation);
    a2_battle::ActionIntent { instance,generation,ability, targets: target.map_or(a2_battle::TargetSpec::SelfOnly, |target| a2_battle::TargetSpec::Actors(vec![a2_battle::ActorId(target)])), aim: None, stance: None }
}

#[test]
fn turning_away_from_an_enemy_in_reach_draws_a_reaction_from_everyone_able_to_give_one() {
    use a2_battle::pack::TriggerKind;
    use a2_battle::{Battle, EventKind, LifeState, Recorder, Step};
    // A way to leave that resolves the moment it is chosen, so who can react is known exactly.
    let (dir, lab) = extended("opportunity", "ability \"bolt\" tags=\"movement\" {\n    intent \"mobility\"\n    phases startup=0 recovery=8\n    effect \"move\" dir=\"away\" bands=1\n}\nability \"slip\" tags=\"movement\" {\n    intent \"mobility\"\n    phases startup=0 recovery=8\n    effect \"move\" dir=\"away\" bands=1 careful=#true\n}\nfamily \"footwork\" {\n    ability \"bolt\"\n    ability \"slip\"\n}\n");
    let (bolt, slip, slash, watch, guard, wait) = (ability(&lab, "bolt"), ability(&lab, "slip"), ability(&lab, "slash"), ability(&lab, "watch"), ability(&lab, "guard"), lab.pack.core.wait);
    let (mut eligible_cases, mut ineligible_cases) = (0, 0);
    for seed in 1..=200u64 {
        let watchers = 1 + (seed % 3) as u16;
        let mut runner = human(&lab, 0, 0);
        runner.build.abilities = vec![bolt, slip];
        runner.start_shares.push((lab.pack.core.morale.unwrap(), 1000));
        let mut fighters = vec![runner];
        for id in 1..=watchers { fighters.push(human(&lab, id, 1)); }
        let mut fight = setup(fighters, seed);
        fight.arena.bands = 3;
        for combatant in &mut fight.combatants { combatant.placement.band = 1; }
        let mut battle = Battle::new(&lab.pack, &fight, Recorder::Log);
        let mut left = false;
        // Right after locking on, every watcher is still recovering from its own blow. The runner
        // waits a few moments for someone to be ready, and on some seeds leaves regardless.
        let mut patience = seed % 7;
        let outcome = loop {
            let request = match battle.advance() { Step::Done(outcome) => break outcome, Step::Need(request) => request };
            let who = request.actor.0;
            let state = battle.state();
            if who != 0 {
                // Each watcher strikes once to lock on, then alternates between standing ready and being caught mid-motion.
                let engaged = !state.actors[usize::from(who)].engaged.is_empty();
                let striking = !engaged || (seed + u64::from(who) + u64::from(request.view.now)) % 3 == 0;
                let choice = if striking { intent(&battle,request.actor,slash, Some(0)) } else if seed % 2 == 0 { intent(&battle,request.actor,watch, None) } else { intent(&battle,request.actor,guard, None) };
                if battle.submit(request.actor, choice).is_err() { battle.submit(request.actor, intent(&battle,request.actor,wait, None)).unwrap(); }
                continue;
            }
            let locked: Vec<u16> = state.actors[0].engaged.clone();
            if left || locked.len() < usize::from(watchers) {
                let choice = intent(&battle,request.actor,wait, None);
                let statuses: Vec<String> = state.actors[0].statuses.iter().map(|status| lab.pack.statuses[status.status.index()].name.clone()).collect();
                battle.submit(request.actor, choice).unwrap_or_else(|error| {
                    panic!("seed {seed}: runner could not wait ({error:?}); statuses {statuses:?}; legal {:?}", request.view.legal);
                });
                continue;
            }
            // Everyone has hold of the runner. Who could answer if it turned its back now?
            let ready: Vec<u16> = locked.iter().copied().filter(|other| battle.would_react(a2_battle::ActorId(*other), TriggerKind::LeavesReach, a2_battle::ActorId(0))).collect();
            if ready.is_empty() && patience > 0 { patience -= 1; battle.submit(request.actor, intent(&battle,request.actor,wait, None)).unwrap(); continue; }
            let careful = seed % 5 == 0;
            let before = battle.log().events.len();
            battle.submit(request.actor, intent(&battle,request.actor,if careful { slip } else { bolt }, None)).unwrap();
            left = true;
            // The departure resolves on this tick: advance once more and read what it caused.
            let next = battle.advance();
            // Completion transfers the recorder into the outcome; the live battle's
            // log is empty after a fatal reaction finishes this departure.
            let events=match &next {Step::Done(outcome)=>&outcome.log.events,_=>&battle.log().events};
            let caused=&events[before..];
            let reacted: Vec<u16> = caused.iter().filter_map(|event| match event.kind { EventKind::Reacted { actor, against, .. } if against.0 == 0 => Some(actor.0), _ => None }).collect();
            if careful { assert!(reacted.is_empty(), "seed {seed}: a careful withdrawal gave {reacted:?} an opening"); }
            else {
                // A blow that drops the runner ends the departure: later watchers never get their turn.
                let felled = caused.iter().any(|event| matches!(event.kind, EventKind::Downed { actor, .. } | EventKind::Died { actor, .. } if actor.0 == 0))
                    || caused.iter().any(|event| matches!(event.kind, EventKind::StatusApplied { actor, status, .. } if actor.0 == 0 && lab.pack.statuses[status.index()].helpless));
                if felled { assert!(!reacted.is_empty() && reacted.iter().all(|who| ready.contains(who)), "seed {seed}"); }
                else { assert_eq!(reacted, ready, "seed {seed}: everyone able to react must, and nobody else may"); }
                if ready.is_empty() { ineligible_cases += 1; } else { eligible_cases += 1; }
            }
            if let Step::Done(outcome) = next { break outcome; }
            if let Step::Need(request) = next {
                let choice = if request.actor.0 == 0 { intent(&battle,request.actor,wait, None) } else { intent(&battle,request.actor,watch, None) };
                if battle.submit(request.actor, choice).is_err() { battle.submit(request.actor, intent(&battle,request.actor,wait, None)).unwrap(); }
            }
            if battle.state().actors[0].life != LifeState::Active { continue; }
        };
        let _ = outcome;
    }
    assert!(eligible_cases >= 40 && ineligible_cases >= 10, "the property was exercised both ways: {eligible_cases} with reactors, {ineligible_cases} without");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn area_shapes_land_on_exactly_who_the_line_of_bands_puts_in_them_friend_or_foe() {
    use a2_battle::{Battle, EventKind, Recorder, SocialKind, Step};
    let shapes = "ability \"spray\" tags=\"area\" {\n    intent \"damage\" \"area\"\n    phases startup=0 recovery=20\n    selector \"enemy\" range=\"9\" shape=\"cone(1)\"\n    effect \"damage\" power=6 channel=\"blunt\" unavoidable=#true\n}\nability \"lance\" tags=\"area\" {\n    intent \"damage\" \"area\"\n    phases startup=0 recovery=20\n    selector \"enemy\" range=\"9\" shape=\"line\"\n    effect \"damage\" power=6 channel=\"blunt\" unavoidable=#true\n}\nability \"arc\" tags=\"area\" {\n    intent \"damage\" \"area\"\n    phases startup=0 recovery=20\n    selector \"enemy\" range=\"9\" shape=\"chain(2)\"\n    effect \"damage\" power=6 channel=\"blunt\" unavoidable=#true\n}\nability \"sweep\" tags=\"area\" {\n    intent \"damage\" \"area\"\n    phases startup=0 recovery=20\n    selector \"enemy\" range=\"9\" shape=\"row(front)\"\n    effect \"damage\" power=6 channel=\"blunt\" unavoidable=#true\n}\nfamily \"shapes\" {\n    ability \"spray\"\n    ability \"lance\"\n    ability \"arc\"\n    ability \"sweep\"\n}\n";
    let (dir, lab) = extended("shapes", shapes);
    // Bands 0..4. The caster (0) stands at band 0 with an ally (1) ahead at band 1.
    // Enemies: 2 at band 2 (front rank), 3 at band 3 (front rank), 4 at band 3 (rear rank), 5 at band 4 (rear rank).
    let place = |id: u16, side: u8, band: u8, slot: u8| { let mut fighter = human(&lab, id, side); fighter.placement = a2_battle::Placement { band, slot, zone: None }; fighter };
    let hit_by = |name: &str, primary: u16| -> (Vec<u16>, usize) {
        let mut caster = place(0, 0, 0, 2);
        caster.build.abilities = vec![ability(&lab, name)];
        let mut fight = setup(vec![caster, place(1, 0, 1, 0), place(2, 1, 2, 0), place(3, 1, 3, 0), place(4, 1, 3, 2), place(5, 1, 4, 2)], 1);
        fight.arena.bands = 5;
        let mut battle = Battle::new(&lab.pack, &fight, Recorder::Log);
        loop {
            let Step::Need(request) = battle.advance() else { panic!("the fight ended before the caster acted") };
            if request.actor.0 != 0 { battle.submit(request.actor, intent(&battle,request.actor,lab.pack.core.wait, None)).unwrap(); continue; }
            battle.submit(request.actor, intent(&battle,request.actor,ability(&lab, name), Some(primary))).unwrap();
            let _ = battle.advance();
            let mut struck: Vec<u16> = battle.log().events.iter().filter_map(|event| match event.kind { EventKind::DamageApplied { target, by: Some(by), .. } if by.0 == 0 => Some(target.0), _ => None }).collect();
            struck.sort();
            let friendly = battle.state().social.iter().filter(|event| event.kind == SocialKind::FriendlyFire).count();
            return (struck, friendly);
        }
    };
    // A cone opens one band past its target: bands 2 and 3, whoever stands there.
    assert_eq!(hit_by("spray", 2).0, [2, 3, 4]);
    // A line passes through everyone between the caster and the target, the ally included.
    assert_eq!(hit_by("lance", 3).0, [1, 2, 3, 4]);
    assert_eq!(hit_by("lance", 2).0, [1, 2]);
    // A chain jumps to the nearest others on the target's side: from 5 at band 4 to the two at band 3.
    assert_eq!(hit_by("arc", 5).0, [3, 4, 5]);
    // A row is a formation rank on the target's side, wherever its members stand.
    assert_eq!(hit_by("sweep", 3).0, [2, 3]);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn blows_that_land_on_a_friend_are_recorded_as_friendly_fire_once_each_with_their_cause() {
    use a2_battle::{Battle, EventKind, Recorder, SocialKind, Step};
    let (dir, lab) = extended("friendly", "ability \"lance\" tags=\"area\" {\n    intent \"damage\" \"area\"\n    phases startup=0 recovery=20\n    selector \"enemy\" range=\"9\" shape=\"line\"\n    effect \"damage\" power=6 channel=\"blunt\" accuracy=200\n}\nfamily \"lances\" {\n    ability \"lance\"\n}\n");
    let place = |id: u16, side: u8, band: u8| { let mut fighter = human(&lab, id, side); fighter.placement = a2_battle::Placement { band, slot: 0, zone: None }; fighter };
    let mut caster = place(0, 0, 0);
    caster.build.abilities = vec![ability(&lab, "lance")];
    let mut fight = setup(vec![caster, place(1, 0, 1), place(2, 1, 2)], 3);
    fight.arena.bands = 3;
    let mut battle = Battle::new(&lab.pack, &fight, Recorder::Log);
    loop {
        let Step::Need(request) = battle.advance() else { panic!("the fight ended early") };
        if request.actor.0 != 0 { battle.submit(request.actor, intent(&battle,request.actor,lab.pack.core.wait, None)).unwrap(); continue; }
        battle.submit(request.actor, intent(&battle,request.actor,ability(&lab, "lance"), Some(2))).unwrap();
        let _ = battle.advance();
        break;
    }
    let friendly: Vec<_> = battle.state().social.iter().filter(|event| event.kind == SocialKind::FriendlyFire).collect();
    assert_eq!(friendly.len(), 1, "one friend was struck, once");
    assert_eq!((friendly[0].subject.0, friendly[0].object.map(|object| object.0)), (0, Some(1)));
    let cause = battle.log().get(friendly[0].cause).unwrap();
    assert!(matches!(cause.kind, EventKind::AttackResolved { attacker, target, .. } if attacker.0 == 0 && target.0 == 1), "the social fact points at the blow that made it");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn rescue_abandonment_and_mercy_are_each_recorded_once_per_situation() {
    use a2_battle::{EventKind, LifeState, SocialKind};
    let lab = lab();
    // Rescue: a party that holds the field reaches its fallen. Abandonment: a runner leaves someone down or dead behind.
    let scenario = lab.scenario("party-3v3-wolves").unwrap();
    let (mut rescues, mut abandonments) = (0, 0);
    for seed in 1..=300 {
        let (_, outcome) = lab.fight(scenario, seed, &scenario.cells()[0], a2_battle::Recorder::Log);
        for carry in &outcome.carryover {
            let rescued: Vec<_> = outcome.social.iter().filter(|event| event.kind == SocialKind::AllyRescued && event.object == Some(carry.actor)).collect();
            let stabilized = outcome.log.events.iter().filter(|event| matches!(event.kind, EventKind::Stabilized { actor, by } if actor == carry.actor && by != actor)).count();
            assert_eq!(rescued.len(), stabilized, "seed {seed}: one rescue per stabilization of {:?}", carry.actor);
            for event in &rescued { assert!(matches!(outcome.log.get(event.cause).unwrap().kind, EventKind::Stabilized { actor, .. } if actor == carry.actor)); }
            rescues += rescued.len();
            let abandoned: Vec<_> = outcome.social.iter().filter(|event| event.kind == SocialKind::AllyAbandoned && event.subject == carry.actor).collect();
            assert!(abandoned.len() <= 1, "seed {seed}: a fugitive abandons their side once, not once per casualty");
            if !abandoned.is_empty() { assert_eq!(carry.status, LifeState::Fled); }
            abandonments += abandoned.len();
        }
    }
    assert!(rescues > 0 && abandonments > 0, "both situations arose: {rescues} rescues, {abandonments} abandonments");

    // Mercy: a victor who takes prisoners leaves the fallen alive, and it is recorded once per person spared.
    let mut merciful = human(&lab, 0, 0);
    merciful.doctrine = doctrine(&lab, "honorable");
    let mut spared = 0;
    for seed in 1..=40 {
        let outcome = a2_battle::resolve(&lab.pack, &setup(vec![merciful.clone(), human(&lab, 1, 1)], seed), &mut a2_battle::Doctrine::new(&lab.pack), a2_battle::Recorder::Log);
        let loser = outcome.carryover.iter().find(|carry| carry.actor.0 == 1).unwrap();
        let mercy: Vec<_> = outcome.social.iter().filter(|event| event.kind == SocialKind::MercyShown).collect();
        if loser.status == LifeState::Downed {
            assert_eq!(mercy.len(), 1, "seed {seed}");
            assert!(loser.alive);
            assert!(matches!(outcome.log.get(mercy[0].cause).unwrap().kind, EventKind::MercyShown { actor, to } if actor.0 == 0 && to.0 == 1));
            spared += 1;
        } else { assert!(mercy.is_empty(), "seed {seed}: mercy with nobody to spare"); }
    }
    assert!(spared > 0, "an honorable victor spared someone");
}

#[test]
fn a_timed_parry_turns_the_blow_and_draws_the_answering_cut() {
    use a2_battle::pack::GuardKind;
    use a2_battle::{Battle, Decider, EventKind, Recorder, Step};
    let lab = lab();
    let (parry, counter, wait) = (ability(&lab, "parry"), ability(&lab, "counter-cut"), lab.pack.core.wait);
    let stamina = lab.pack.core.stamina.unwrap();
    let mut turned = 0;
    for seed in 1..=30 {
        let mut battle = Battle::new(&lab.pack, &setup(vec![human(&lab, 0, 0), human(&lab, 1, 1)], seed), Recorder::Full);
        let mut swinger = a2_battle::Doctrine::new(&lab.pack);
        let outcome = loop {
            match battle.advance() {
                Step::Done(outcome) => break outcome,
                Step::Need(request) => {
                    // The defender does nothing but hold a parry ready, again and again, while
                    // there is breath to pay for a turned blow and its answer; short of that
                    // it gathers itself.
                    let want = if request.view.gauge_share(stamina) >= 400 { parry } else { wait };
                    let choice = if request.actor.0 == 1 { Single { want, wait }.choose(&request.view) } else { swinger.choose(&request.view) };
                    battle.submit(request.actor, choice).unwrap();
                }
            }
        };
        let trace = outcome.trace.as_ref().unwrap();
        for (index, event) in outcome.log.events.iter().enumerate() {
            let EventKind::GuardResolved { defender, kind: GuardKind::Parry, held: true, absorbed, .. } = event.kind else { continue; };
            assert_eq!(defender.0, 1);
            assert!(absorbed > 0, "a parry that holds takes the whole blow");
            let blow = event.cause.unwrap();
            assert!(!outcome.log.events.iter().any(|later| later.cause == Some(blow) && matches!(later.kind, EventKind::DamageApplied { target, .. } if target.0 == 1)), "seed {seed}: a turned blow reached the body");
            // Turning it is paid for in breath.
            let paid = trace.for_event(event.id).find_map(|detail| match detail { a2_battle::record::Detail::Guard { stamina, .. } => Some(*stamina), _ => None }).unwrap();
            assert!(paid > 0, "seed {seed}: a blow was turned for nothing");
            // The answer follows as a reaction caused by the parry itself.
            assert!(outcome.log.events[index..].iter().any(|later| later.cause == Some(event.id) && matches!(later.kind, EventKind::Reacted { actor, ability, against, .. } if actor.0 == 1 && ability == counter && against.0 == 0)), "seed {seed}: no answering cut after a held parry");
            turned += 1;
        }
    }
    assert!(turned > 0, "a parry held at the right moment across thirty fights");
}

#[test]
fn a_parry_that_takes_the_last_breath_still_turns_the_blow_and_has_no_answer_left() {
    use a2_battle::pack::GuardKind;
    use a2_battle::{Battle, Decider, EventKind, Recorder, Step};
    let lab = lab();
    let (parry, counter) = (ability(&lab, "parry"), ability(&lab, "counter-cut"));
    let (mut turned, mut unanswered) = (0, 0);
    for seed in 1..=30 {
        // Enough breath to set the parry, not enough to pay for the blow it turns.
        let mut spent = human(&lab, 1, 1);
        spent.start_gauges = vec![(lab.pack.core.stamina.unwrap(), 10)];
        let mut battle = Battle::new(&lab.pack, &setup(vec![human(&lab, 0, 0), spent], seed), Recorder::Log);
        let mut swinger = a2_battle::Doctrine::new(&lab.pack);
        let outcome = loop {
            match battle.advance() {
                Step::Done(outcome) => break outcome,
                Step::Need(request) => {
                    let choice = if request.actor.0 == 1 { Single { want: parry, wait: lab.pack.core.wait }.choose(&request.view) } else { swinger.choose(&request.view) };
                    battle.submit(request.actor, choice).unwrap();
                }
            }
        };
        for event in &outcome.log.events {
            let EventKind::GuardResolved { kind: GuardKind::Parry, held: true, .. } = event.kind else { continue; };
            let blow = event.cause.unwrap();
            assert!(!outcome.log.events.iter().any(|later| later.cause == Some(blow) && matches!(later.kind, EventKind::DamageApplied { target, .. } if target.0 == 1)), "seed {seed}: a turned blow reached the body");
            turned += 1;
            unanswered += u32::from(!outcome.log.events.iter().any(|later| later.cause == Some(event.id) && matches!(later.kind, EventKind::Reacted { ability, .. } if ability == counter)));
        }
    }
    assert!(turned > 0, "a parry held at the right moment across thirty fights");
    assert!(unanswered * 2 > turned, "an arm with nothing left turned {turned} blows and answered all but {unanswered}");
}

#[test]
fn a_medic_stabilizes_once_and_can_get_the_fallen_back_up_when_nothing_is_near() {
    use a2_battle::{Battle, Decider, EventKind, LifeState, Recorder, Step};
    let lab = lab();
    let (stabilize, rouse) = (ability(&lab, "stabilize"), ability(&lab, "rouse"));
    let mut hurt = human(&lab, 0, 0);
    hurt.start_gauges = vec![(lab.pack.core.vitality, 1)];
    // The enemy strikes once and is then removed by the game layer, leaving the medic free to work.
    let mut fight = setup(vec![hurt, human(&lab, 1, 0), human(&lab, 2, 1)], 2);
    fight.script = vec![a2_battle::ScriptStep { when: a2_battle::ScriptWhen::At(40), action: a2_battle::ScriptAction::Remove(a2_battle::ActorId(2)) }];
    fight.sides[1].objective = a2_battle::Objective::Stall;
    // A third side keeps the fight open after the enemy is gone, far away and idle.
    let mut bystander = human(&lab, 3, 2);
    bystander.doctrine = doctrine(&lab, "idle");
    bystander.placement.band = 3;
    fight.arena.bands = 4;
    fight.sides.push(a2_battle::SideSetup { id: a2_battle::SideId(2), objective: a2_battle::Objective::Stall, orders: vec![] });
    fight.combatants.push(bystander);
    fight.limits.max_ticks = 400;
    let mut battle = Battle::new(&lab.pack, &fight, Recorder::Log);
    let mut enemy = a2_battle::Doctrine::new(&lab.pack);
    let mut stabilized = false;
    let outcome = loop {
        match battle.advance() {
            Step::Done(outcome) => break outcome,
            Step::Need(request) => {
                stabilized |= battle.log().events.iter().any(|event| matches!(event.kind, EventKind::Stabilized { actor, by } if actor.0 == 0 && by.0 == 1));
                let choice = match request.actor.0 {
                    1 => {
                        let wanted = if stabilized { rouse } else { stabilize };
                        Single { want: wanted, wait: lab.pack.core.wait }.choose(&request.view)
                    }
                    2 => enemy.choose(&request.view),
                    _ => intent(&battle,request.actor,lab.pack.core.wait, None),
                };
                battle.submit(request.actor, choice).unwrap();
            }
        }
    };
    let count = |test: fn(&EventKind) -> bool| outcome.log.events.iter().filter(|event| test(&event.kind)).count();
    assert_eq!(count(|kind| matches!(kind, EventKind::Stabilized { actor, .. } if actor.0 == 0)), 1, "the medic stabilizes once before rousing the fighter");
    let roused = outcome.carryover.iter().find(|carry| carry.actor.0 == 0).unwrap();
    assert_eq!(roused.status, LifeState::Active, "the fallen fighter was got back up");
    assert_eq!(roused.vitality, 15, "they rise with what rousing gives and no more");
}

/// The engine knows combatants, not who is behind them. Who decides for whom is the
/// business of whatever calls it, so nothing in the engine may branch on a controller.
#[test]
fn the_engine_never_names_a_kind_of_controller() {
    let source = root().join("crates/battle/src");
    let mut read = 0;
    for entry in std::fs::read_dir(&source).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "rs") { continue; }
        let text = std::fs::read_to_string(&path).unwrap();
        for word in ["External", "Heuristic", "Controller", "is_human", "human_player"] {
            assert!(!text.contains(word), "{} names `{word}`: the engine must not know who is deciding", path.display());
        }
        read += 1;
    }
    assert!(read >= 15, "the engine's sources were read: {read} files");
}

#[test]
fn tempo_openings_delay_only_the_surprised_side_and_knowledge_shortens_it() {
    use a2_battle::{Battle,EventKind,ActorId};
    use a2_battle::tempo::Meeting;
    let lab=lab();let scenario=lab.scenario("tempo-ambush").unwrap();let mut instance=scenario.instantiate(&lab.pack,1,&scenario.cells()[0]);
    let battle=Battle::new(&lab.pack,&instance.setup,Recorder::Log);
    assert!(battle.log().events.iter().any(|e|matches!(e.kind,EventKind::Opening {kind:Meeting::Ambush(1),..})));
    let delay=battle.state().actors[0].clocks[0].ready_at;
    assert!(battle.state().tempo.surprised.iter().any(|(actor,_)|*actor==ActorId(0)));
    assert!(battle.state().actors[2].clocks[0].ready_at<delay);
    instance.setup.opening.as_mut().unwrap().warned.push(ActorId(0));
    let informed=Battle::new(&lab.pack,&instance.setup,Recorder::Log);
    assert!(informed.state().actors[0].clocks[0].ready_at<delay);
}

#[test]
fn tempo_first_blood_happens_once_and_witnesses_gain_morale_with_a_cause() {
    use a2_battle::{EventKind,ActorId};
    use a2_battle::tempo::Deed;
    let lab=lab();let scenario=lab.scenario("tempo-prepared").unwrap();
    let (_,outcome)=lab.fight(scenario,1,&scenario.cells()[0],Recorder::Log);
    let first:Vec<_>=outcome.log.events.iter().filter(|e|matches!(e.kind,EventKind::Deed {kind:Deed::FirstBlood,..})).collect();
    assert_eq!(first.len(),1);
    let EventKind::Deed {actor,..}=first[0].kind else {unreachable!()};
    let morale=lab.pack.core.morale.unwrap();
    assert!(outcome.log.events.iter().any(|e|matches!(e.kind,EventKind::GaugeChanged {actor:who,gauge,from,to} if who==actor&&gauge==morale&&to>from)&&e.cause==Some(first[0].id)));
    assert!(outcome.log.events.iter().any(|e|matches!(e.kind,EventKind::GaugeChanged {actor:ActorId(1),gauge,from,to} if gauge==morale&&to>from)));
    assert!(outcome.log.events.iter().any(|e|matches!(e.kind,EventKind::TideChanged {by:Some(_),..})));
}

/// Hold companions' action clocks while a real attack creates the first witnessed deed.
/// This keeps party support observable before it can alter subsequent choices.
fn company_first_blood(pack: &a2_battle::BattlePack, companions: usize, reverse: bool, alter: impl FnOnce(&mut a2_battle::state::State)) -> a2_battle::state::State {
    use a2_battle::{ActorId, Battle, Decider, SideId, Step};
    let lab=lab();let scenario=lab.scenario("tempo-prepared").unwrap();
    let mut setup=scenario.instantiate(pack,1,&scenario.cells()[0]).setup;
    setup.opening=None;setup.script.clear();setup.limits.max_ticks=5000;
    let mut doer=setup.combatants[0].clone();doer.leader=false;doer.placement.band=0;
    let mut foe=setup.combatants[2].clone();foe.id=ActorId(1);foe.placement.band=0;
    setup.combatants=vec![doer.clone(),foe];
    for next in 0..companions {
        let mut companion=doer.clone();companion.id=ActorId(u16::try_from(next+2).unwrap());
        setup.combatants.push(companion);
    }
    if reverse {for actor in &mut setup.combatants {actor.side=SideId(1-actor.side.0);}}
    let battle=Battle::new(pack,&setup,Recorder::Full);let mut state=battle.state().clone();
    state.tempo.surprised.clear();state.tempo.tide=0;
    let morale=pack.core.morale.unwrap();let momentum=pack.core.momentum.unwrap();
    for (index,actor) in state.actors.iter_mut().enumerate() {
        actor.gauges[morale.index()].max=1000;actor.gauges[morale.index()].cur=500;
        actor.gauges[momentum.index()].cur=0;
        actor.stats[pack.core.perception.unwrap().index()]=pack.rules.tempo_witness_watch+100;
        if index!=0 {for clock in &mut actor.clocks {clock.generation+=1;}}
    }
    alter(&mut state);
    let mut battle=Battle::restore(pack,&state_bytes(pack,&state));
    let slash = a2_battle::AbilityId(pack.abilities.iter().position(|ability| ability.name == "slash").unwrap() as u16);
    let mut striker = Single { want: slash, wait: pack.core.wait };
    for _ in 0..1000 {
        let step=battle.advance();
        if battle.log().events.iter().any(|event|matches!(event.kind,a2_battle::EventKind::Deed {kind:a2_battle::tempo::Deed::FirstBlood,..})) {return battle.state().clone();}
        match step {Step::Need(request)=>battle.submit(request.actor,striker.choose(&request.view)).unwrap(),Step::Done(_)=>panic!("the controlled attack must draw blood")}
    }
    panic!("the controlled attack must resolve");
}

fn company_rules() -> a2_battle::BattlePack {
    let mut pack=lab().pack;
    pack.rules.tempo_first_blood=20;pack.rules.tempo_first_blood_personal_share=1000;
    pack.rules.tempo_company_deed_share=100;pack.rules.tempo_company_deed_cap=300;pack.rules.tempo_company_momentum=3;
    pack
}

fn company_deed(state: &a2_battle::state::State) -> a2_battle::EventId {
    let event=state.log.events.iter().find(|event|matches!(event.kind,a2_battle::EventKind::Deed {kind:a2_battle::tempo::Deed::FirstBlood,..})).unwrap();
    assert!(matches!(event.kind,a2_battle::EventKind::Deed {actor:a2_battle::ActorId(0),target:a2_battle::ActorId(1),..}));
    event.id
}

fn company_gauge(state: &a2_battle::state::State, actor: a2_battle::ActorId, gauge: a2_battle::GaugeId, deed: a2_battle::EventId) -> Option<i32> {
    state.log.events.iter().find_map(|event|match event.kind {a2_battle::EventKind::GaugeChanged {actor:who,gauge:changed,from,to} if who==actor&&changed==gauge&&event.cause==Some(deed)=>Some(to-from),_=>None})
}

#[test]
fn tempo_company_success_scales_friendly_morale_caps_and_shares_momentum_with_a_cause() {
    use a2_battle::{ActorId,Detail};
    let pack=company_rules();let morale=pack.core.morale.unwrap();let momentum=pack.core.momentum.unwrap();
    for reverse in [false,true] {
        for companions in [0,1,2,4,6] {
            let state=company_first_blood(&pack,companions,reverse, |_|{});let deed=company_deed(&state);
            let doer_scale=1000+100*i32::try_from(companions.min(3)).unwrap();
            assert_eq!(company_gauge(&state,ActorId(0),morale,deed),Some(a2_battle::num::pm(20,doer_scale)));
            assert_eq!(company_gauge(&state,ActorId(0),momentum,deed),None,"personal momentum keeps its existing attack cause");
            assert_eq!(company_gauge(&state,ActorId(1),momentum,deed),None,"enemies receive no shared momentum");
            for next in 0..companions {
                let actor=ActorId(u16::try_from(next+2).unwrap());let company_scale=1000+100*i32::try_from(companions.min(3)).unwrap();
                assert_eq!(company_gauge(&state,actor,morale,deed),Some(a2_battle::num::pm(20,company_scale)));
                assert_eq!(company_gauge(&state,actor,momentum,deed),Some(3));
                assert!(state.trace.records.iter().any(|record|matches!(record.detail,Detail::Nerve {actor:who,company_scale:scale,delta,..} if who==actor&&scale==company_scale&&delta==a2_battle::num::pm(20,company_scale))));
            }
        }
    }
}

#[test]
fn tempo_company_ineligible_companions_do_not_count_or_receive_shared_momentum() {
    use a2_battle::{ActorId,LifeState};
    let pack=company_rules();let morale=pack.core.morale.unwrap();let momentum=pack.core.momentum.unwrap();
    for exclusion in ["downed","dead","fled","surprised","low perception","facing away"] {
        let state=company_first_blood(&pack,2,false,|state| {
            let actor=&mut state.actors[3];
            match exclusion {
                "downed"=>actor.life=LifeState::Downed,
                "dead"=>actor.life=LifeState::Dead,
                "fled"=>actor.life=LifeState::Fled,
                "surprised"=>state.tempo.surprised.push((ActorId(3),5000)),
                "low perception"=>actor.stats[pack.core.perception.unwrap().index()]=pack.rules.tempo_witness_watch-1,
                "facing away"=>{state.bands=3;actor.band=1;actor.engaged=vec![2];state.actors[2].band=2;},
                _=>unreachable!(),
            }
        });let deed=company_deed(&state);
        assert_eq!(company_gauge(&state,ActorId(0),morale,deed),Some(22),"{exclusion}");
        assert_eq!(company_gauge(&state,ActorId(2),momentum,deed),Some(3),"{exclusion}");
        assert_eq!(company_gauge(&state,ActorId(3),momentum,deed),None,"{exclusion}");
    }
}

#[test]
fn tempo_company_zero_rules_preserve_gains_and_support_does_not_change_first_attack() {
    use a2_battle::{ActorId,Detail,EventKind};
    let pack=company_rules();let supported=company_first_blood(&pack,4,false, |_|{});
    let mut zero=pack.clone();zero.rules.tempo_company_deed_share=0;zero.rules.tempo_company_deed_cap=0;zero.rules.tempo_company_momentum=0;
    let baseline=company_first_blood(&zero,4,false, |_|{});let deed=company_deed(&baseline);
    for actor in [ActorId(0),ActorId(2),ActorId(3),ActorId(4),ActorId(5)] {
        assert_eq!(company_gauge(&baseline,actor,zero.core.morale.unwrap(),deed),Some(20));
        assert_eq!(company_gauge(&baseline,actor,zero.core.momentum.unwrap(),deed),None);
    }
    assert!(baseline.trace.records.iter().filter_map(|record|match record.detail {Detail::Nerve {company_scale,..}=>Some(company_scale),_=>None}).all(|scale|scale==1000));
    let attacks=|state:&a2_battle::state::State|state.log.events.iter().filter_map(|event|match event.kind {EventKind::AttackResolved {attacker,target,margin,degree,..}=>Some((attacker,target,margin,degree)),_=>None}).collect::<Vec<_>>();
    assert_eq!(attacks(&supported),attacks(&baseline));
    let tide=|state:&a2_battle::state::State|state.log.events.iter().filter_map(|event|match event.kind {EventKind::TideChanged {from,to,..}=>Some((from,to)),_=>None}).collect::<Vec<_>>();
    assert_eq!(tide(&supported),tide(&baseline));
}

/// Queue ordinary authored scripts against a snapshot whose first attack supplied attribution.
fn company_scripts(pack: &a2_battle::BattlePack, mut state: a2_battle::state::State, actions: Vec<a2_battle::ScriptAction>) -> a2_battle::state::State {
    use a2_battle::state::{Occ,OccPhase,What};
    state.pending=None;state.queue.clear();
    for (next,action) in actions.into_iter().enumerate() {
        let tick=state.now+u32::try_from(next+1).unwrap();let step=u16::try_from(state.script.len()).unwrap();
        state.script.push((a2_battle::ScriptStep {when:a2_battle::ScriptWhen::At(tick),action},false));
        state.queue.push(std::cmp::Reverse(Occ {tick,phase:OccPhase::Script,source:0,seq:state.seq,what:What::Script(step)}));state.seq+=1;
    }
    let mut battle=a2_battle::Battle::restore(pack,&state_bytes(pack,&state));
    let a2_battle::Step::Done(outcome)=battle.advance() else {panic!("scripts need no controller choices");};
    let mut state=battle.state().clone();
    state.log=outcome.log;state.trace=outcome.trace.expect("the fixture records full detail");
    state
}

#[test]
fn tempo_company_one_fall_pays_once_and_an_inactive_doer_adds_no_support() {
    use a2_battle::{ActorId,Battle,Detail,EventKind,LifeState,StatusId,Step,WoundId};use a2_battle::pack::{Effect,StatusDef,Who,WoundDef};use a2_battle::expr::Quantity;
    use a2_battle::state::{ControlScope,Occ,OccPhase,StatusState,What,WoundState};
    let mut pack=company_rules();let scenario=lab().scenario("tempo-prepared").unwrap().clone();
    let foe=scenario.instantiate(&pack,1,&scenario.cells()[0]).setup.combatants[2].species;
    pack.species[foe.index()].downed=true;
    let collapse=StatusId(pack.statuses.len() as u16);
    pack.statuses.push(StatusDef {name:"attributed-collapse".into(),interval:1,periodic:vec![Effect::Gauge {gauge:pack.core.vitality,amount:Quantity::Const(-10000),share:false,who:Who::Target}],..Default::default()});
    let bleeding=WoundId(pack.wounds.len() as u8);
    pack.wounds.push(WoundDef {name:"attributed-bleeding".into(),bleed:400,..Default::default()});
    for inactive in [false,true] {
        let mut state=company_first_blood(&pack,2,false, |_|{});
        // Another foe keeps both sides in the fight while the first is downed and then dies.
        let mut survivor=state.actors[1].clone();survivor.id=ActorId(4);state.actors.push(survivor);
        if inactive {state.actors[0].life=LifeState::Downed;state.actors[0].stable=true;}
        // Delayed harm keeps its source explicitly; an environmental self-drain
        // cannot inherit credit from an earlier attacker.
        let cause=state.impacts[0].cause;let now=state.now;
        let victim=&mut state.actors[1];let injury=a2_battle::InjuryInstanceId(victim.next_injury);victim.next_injury+=1;
        victim.wounds.push(WoundState {id:injury,origin:None,origin_event:Some(cause),cause:Some(cause),care:0,by:Some(0),part:a2_battle::PartId(0),wound:bleeding,severity:1,treated:false,bled:0});
        let blood=&mut victim.gauges[pack.core.blood.unwrap().index()];blood.max=1000;blood.cur=600;
        victim.statuses.push(StatusState {scope:ControlScope::Body,owner:None,status:collapse,stacks:1,until:0,by:Some(0),next_tick:now+1,uid:state.next_uid,held:false});state.next_uid+=1;
        state.pending=None;state.queue.clear();
        state.queue.push(std::cmp::Reverse(Occ {tick:now+1,phase:OccPhase::Upkeep,source:256,seq:state.seq,what:What::Upkeep {actor:1}}));state.seq+=1;
        let mut battle=Battle::restore(&pack,&state_bytes(&pack,&state));
        let Step::Done(finished)=battle.advance() else {panic!("delayed harm needs no controller choice");};
        let mut outcome=battle.state().clone();outcome.log=finished.log;outcome.trace=finished.trace.expect("the fixture records full detail");
        assert!(outcome.log.events.iter().any(|event|matches!(event.kind,EventKind::Downed {actor:ActorId(1),by:Some(ActorId(0))})));
        assert!(outcome.log.events.iter().any(|event|matches!(event.kind,EventKind::Died {actor:ActorId(1),by:Some(ActorId(0))})));
        let falls:Vec<_>=outcome.log.events.iter().filter(|event|matches!(event.kind,EventKind::Deed {target:ActorId(1),kind:a2_battle::tempo::Deed::FoeFelled,..})).collect();
        assert_eq!(falls.len(),1,"downing and death share one fall");let deed=falls[0].id;
        for actor in [ActorId(2),ActorId(3)] {
            assert_eq!(company_gauge(&outcome,actor,pack.core.momentum.unwrap(),deed),if inactive {None} else {Some(3)});
            assert!(outcome.trace.records.iter().any(|record|matches!(record.detail,Detail::Nerve {actor:who,company_scale,..} if who==actor&&company_scale==if inactive {1000} else {1200})));
        }
    }
}

#[test]
fn tempo_company_a_surprised_doer_adds_no_support() {
    use a2_battle::{ActorId,Detail};
    let pack=company_rules();let state=company_first_blood(&pack,2,false,|state|state.tempo.surprised.push((ActorId(0),5000)));let deed=company_deed(&state);
    for actor in [ActorId(0),ActorId(2),ActorId(3)] {
        assert_eq!(company_gauge(&state,actor,pack.core.morale.unwrap(),deed),Some(20));
        assert_eq!(company_gauge(&state,actor,pack.core.momentum.unwrap(),deed),None);
    }
    assert!(state.trace.records.iter().filter_map(|record|match record.detail {Detail::Nerve {company_scale,..}=>Some(company_scale),_=>None}).all(|scale|scale==1000));
}

#[test]
fn tempo_company_voices_rescues_abandonment_and_phase_expectations_gain_no_support() {
    use a2_battle::{ActorId,Battle,EventKind,LifeState,ScriptAction,Step};use a2_battle::pack::{Effect,Leave};use a2_battle::tempo::Deed;
    let pack=company_rules();let morale=pack.core.morale.unwrap();let momentum=pack.core.momentum.unwrap();let lab=lab();
    for (name,wanted) in [("rally",Deed::Rallied),("stabilize",Deed::Rescued)] {
        let mut state=company_first_blood(&pack,2,false, |_|{});
        if wanted==Deed::Rescued {
            state.actors[2].life=LifeState::Downed;state.actors[2].gauges[pack.core.vitality.index()].cur=0;
            state.actors[2].statuses.push(a2_battle::state::StatusState {owner:None,scope:a2_battle::state::ControlScope::Body,status:pack.core.downed.unwrap(),stacks:1,until:0,by:None,next_tick:0,uid:state.next_uid,held:true});state.next_uid+=1;
        }
        let mut battle=Battle::restore(&pack,&state_bytes(&pack,&state));
        let Step::Need(request)=battle.advance() else {panic!("the doer can help a companion");};assert_eq!(request.actor,ActorId(0));
        let ability=ability(&lab,name);let target=if wanted==Deed::Rallied {None} else {Some(ActorId(2))};
        assert!(request.view.legal.iter().any(|choice|choice.ability==ability&&choice.target==target));
        let targets=target.map_or(a2_battle::TargetSpec::SelfOnly,|actor|a2_battle::TargetSpec::Actors(vec![actor]));
        battle.submit(ActorId(0),a2_battle::ActionIntent {instance:request.view.legal.iter().find(|legal|legal.ability==ability).unwrap().instance,generation:a2_battle::SourceGeneration(0),ability,targets,aim:None,stance:None}).unwrap();
        let _=battle.advance();
        let deed=battle.log().events.iter().find(|event|matches!(event.kind,EventKind::Deed {kind,..} if kind==wanted)).expect("the action produces its existing deed").id;
        let state=battle.state();
        assert!(!state.log.events.iter().any(|event|matches!(event.kind,EventKind::GaugeChanged {gauge,..} if gauge==momentum)&&event.cause==Some(deed)));
        if wanted==Deed::Rallied {assert!(state.log.events.iter().any(|event|matches!(event.kind,EventKind::GaugeChanged {actor:ActorId(2),gauge,from,to} if gauge==morale&&to-from==22)),"the authored rally amount stays exact");}
        else {assert!(state.trace.records.iter().any(|record|matches!(record.detail,a2_battle::Detail::Nerve {deed:Deed::Rescued,company_scale:1000,..})));}
    }
    let mut state=company_first_blood(&pack,2,false, |_|{});state.actors[2].life=LifeState::Downed;
    // Leave from outside melee so this fixture observes abandonment without a pursuit roll.
    for actor in &mut state.actors {actor.engaged.clear();}
    let abandoned=company_scripts(&pack,state,vec![ScriptAction::Effect(ActorId(0),Effect::Leave(Leave::Flee))]);
    let deed=abandoned.log.events.iter().find(|event|matches!(event.kind,EventKind::Deed {kind:Deed::Abandoned,..})).unwrap().id;
    assert_eq!(company_gauge(&abandoned,ActorId(3),momentum,deed),None);
    assert!(abandoned.trace.records.iter().any(|record|matches!(record.detail,a2_battle::Detail::Nerve {deed:Deed::Abandoned,company_scale:1000,..})));
    let mut state=company_first_blood(&pack,2,false, |_|{});let doctrine=a2_battle::DoctrineId(pack.doctrines.iter().position(|def|def.name=="lord-nodachi").unwrap() as u16);
    let signature=pack.doctrines[doctrine.index()].rules.iter().find_map(|rule|match rule.ability {a2_battle::pack::AbilityRef::Id(id)=>Some(id),a2_battle::pack::AbilityRef::Tag(tag)=>pack.abilities.iter().position(|ability|ability.tags.contains(&tag)).map(|id|a2_battle::AbilityId(id as u16))}).unwrap();
    state.actors[0].facts.push(a2_battle::KnowledgeFact {key:pack.core.signature.unwrap(),subject:a2_battle::Subject::Ability(signature),value:1,confidence:255,provenance:a2_battle::Provenance::Briefed,last_confirmed:0});
    let phases=company_scripts(&pack,state,vec![ScriptAction::Doctrine(ActorId(1),doctrine)]);
    let deeds:Vec<_>=phases.log.events.iter().filter(|event|matches!(event.kind,EventKind::Deed {kind:Deed::ExpectedPhase|Deed::UnknownPhase,..})).collect();assert!(deeds.iter().any(|event|matches!(event.kind,EventKind::Deed {kind:Deed::ExpectedPhase,..})));assert!(deeds.iter().any(|event|matches!(event.kind,EventKind::Deed {kind:Deed::UnknownPhase,..})));
    for deed in deeds {assert!(!phases.log.events.iter().any(|event|matches!(event.kind,EventKind::GaugeChanged {gauge,..} if gauge==momentum)&&event.cause==Some(deed.id)));}
}

#[test]
fn tempo_company_snapshot_resume_and_recorder_preserve_state() {
    use a2_battle::Battle;
    let pack=company_rules();let state=company_first_blood(&pack,3,false, |_|{});let bytes=state_bytes(&pack,&state);
    let mut continued=Battle::restore(&pack,&bytes);let resumed=Battle::restore(&pack,&continued.snapshot());
    let expected=continued.run(&mut a2_battle::Doctrine::new(&pack));let mut resumed=resumed;let actual=resumed.run(&mut a2_battle::Doctrine::new(&pack));
    assert_eq!(expected.state_digest,actual.state_digest);assert_eq!(expected.log,actual.log);assert_eq!(expected.trace,actual.trace);
    let mut silent=state;silent.recorder=Recorder::Off;let mut battle=Battle::restore(&pack,&state_bytes(&pack,&silent));let silent=battle.run(&mut a2_battle::Doctrine::new(&pack));
    assert_eq!(expected.state_digest,silent.state_digest);assert_eq!(expected.social,silent.social);assert_eq!(expected.carryover,silent.carryover);
}

#[test]
fn tempo_rules_and_facts_do_not_depend_on_the_recorder() {
    let lab=lab();let scenario=lab.scenario("tempo-prepared").unwrap();let cell=&scenario.cells()[0];
    let (_,off)=lab.fight(scenario,3,cell,Recorder::Off);
    let (_,logged)=lab.fight(scenario,3,cell,Recorder::Log);
    assert_eq!(off.state_digest,logged.state_digest);
    assert_eq!(off.social,logged.social);
    assert_eq!(off.carryover,logged.carryover);
}

#[test]
fn tempo_blunders_surprise_everyone_at_arms_length() {
    use a2_battle::{Battle,EventKind};use a2_battle::tempo::Meeting;
    let lab=lab();let scenario=lab.scenario("tempo-blunder").unwrap();let instance=scenario.instantiate(&lab.pack,2,&scenario.cells()[0]);
    let battle=Battle::new(&lab.pack,&instance.setup,Recorder::Log);
    assert_eq!(battle.state().tempo.surprised.len(),4);
    assert!(battle.state().actors.iter().all(|a|a.band==0));
    assert!(battle.log().events.iter().any(|e|matches!(e.kind,EventKind::Opening {kind:Meeting::Blunder,distance:0,..})));
}

#[test]
fn tempo_underdog_deeds_are_worth_more_and_do_not_change_the_first_blows_dice() {
    use a2_battle::{Battle,EventKind};use a2_battle::tempo::Deed;
    let lab=lab();let scenario=lab.scenario("tempo-prepared").unwrap();let instance=scenario.instantiate(&lab.pack,1,&scenario.cells()[0]);
    let run=|tide| {
        let battle=Battle::new(&lab.pack,&instance.setup,Recorder::Full);
        let mut state=battle.state().clone();state.tempo.tide=tide;
        let mut battle=Battle::restore(&lab.pack,&state_bytes(&lab.pack,&state));
        battle.run(&mut a2_battle::Doctrine::new(&lab.pack))
    };
    let behind=run(-80);let ahead=run(80);
    let first=|out:&a2_battle::Outcome|out.log.events.iter().find(|e|matches!(e.kind,EventKind::Deed {kind:Deed::FirstBlood,..})).unwrap().clone();
    let b=first(&behind);let a=first(&ahead);
    assert_eq!(b.kind,a.kind);
    let EventKind::Deed {actor,..}=b.kind else {unreachable!()};
    let lift=|out:&a2_battle::Outcome,deed|out.log.events.iter().find_map(|e|match e.kind {EventKind::GaugeChanged {actor:who,gauge,from,to} if who==actor&&Some(gauge)==lab.pack.core.morale&&e.cause==Some(deed)=>Some(to-from),_=>None}).unwrap();
    assert!(lift(&behind,b.id)>lift(&ahead,a.id));
    let attack=|out:&a2_battle::Outcome|out.log.events.iter().find_map(|e|match e.kind {EventKind::AttackResolved {attacker,target,margin,degree,..}=>Some((attacker,target,margin,degree)),_=>None}).unwrap();
    assert_eq!(attack(&behind),attack(&ahead));
}

#[test]
fn tempo_a_second_wind_is_paid_once_and_cornered_nerve_has_a_floor() {
    use a2_battle::{Battle,EventKind,ActorId,ScriptStep,ScriptWhen,ScriptAction};
    use a2_battle::pack::{Effect,Who};use a2_battle::expr::Quantity;
    let lab=lab();let scenario=lab.scenario("tempo-prepared").unwrap();let mut instance=scenario.instantiate(&lab.pack,1,&scenario.cells()[0]);
    let morale=lab.pack.core.morale.unwrap();let stamina=lab.pack.core.stamina.unwrap();
    let battle=Battle::new(&lab.pack,&instance.setup,Recorder::Log);let mut state=battle.state().clone();
    let max=state.actors[0].gauges[morale.index()].max;
    state.actors[0].gauges[morale.index()].cur=a2_battle::num::pm(max,lab.pack.rules.tempo_heartened_share)-1;
    state.actors[0].gauges[stamina.index()].cur=0;
    let mut battle=Battle::restore(&lab.pack,&state_bytes(&lab.pack,&state));let outcome=battle.run(&mut a2_battle::Doctrine::new(&lab.pack));
    assert_eq!(outcome.tempo.second_wind.iter().filter(|id|**id==ActorId(0)).count(),1);
    assert!(outcome.log.events.iter().any(|e|matches!(e.kind,EventKind::GaugeChanged {actor:ActorId(0),gauge,from,to} if gauge==stamina&&to>from)));
    let will=a2_battle::AttributeId(lab.pack.attributes.iter().position(|name|name=="will").unwrap() as u8);
    if let Some(value)=instance.setup.combatants[0].attributes.iter_mut().find(|(id,_)|*id==will) {value.1=5;} else {instance.setup.combatants[0].attributes.push((will,5));}
    instance.setup.script.push(ScriptStep {when:ScriptWhen::At(0),action:ScriptAction::Effect(ActorId(0),Effect::Gauge {gauge:morale,amount:Quantity::Const(-1000),share:false,who:Who::Target})});
    let battle=Battle::new(&lab.pack,&instance.setup,Recorder::Log);let mut state=battle.state().clone();let max=state.actors[0].gauges[morale.index()].max;state.tempo.escape=false;state.tempo.tide=-80;
    let mut battle=Battle::restore(&lab.pack,&state_bytes(&lab.pack,&state));let outcome=battle.run(&mut a2_battle::Doctrine::new(&lab.pack));
    let floor=outcome.log.events.iter().find_map(|event|match event.kind {EventKind::GaugeChanged {actor:ActorId(0),gauge,from,to} if gauge==morale&&to<from=>Some(to),_=>None}).expect("the scripted loss reached the protected floor");
    assert!(a2_battle::num::share(floor,max)>=lab.pack.rules.tempo_cornered_share+lab.pack.rules.threshold_slack,"the protected floor must not round into broken nerve or keep its status held");
    assert!(outcome.log.events.iter().any(|e|matches!(e.kind,EventKind::StatusApplied {actor:ActorId(0),status,..} if Some(status)==lab.pack.core.cornered)));
}

#[test]
fn tempo_sheet_shows_causes_pips_and_keeps_other_peoples_hidden_gauges_private() {
    use a2_battle_text::{Reading,Viewpoint};
    let lab=lab();let told=crate::tell::Told::new(&lab,lab.scenario("tempo-prepared").unwrap(),1,0).unwrap();let reading=Reading::new(told.source(&lab));
    let full=a2_battle_text::sheet::sheet(&reading,Viewpoint::Omniscient,&a2_battle_text::Plain);
    for hook in ["step-ledger","gauge-chip","data-cause"] {assert!(full.contains(hook),"missing {hook}");}
    // Nerve is drawn beside each fighter's vitality in the summary, not as a section of the sheet.
    assert!(!full.contains("nerve-pips") && !full.contains("Nerve and effort"),"the sheet still carries the nerve ledger");
    let nerve=a2_battle_text::sheet::nerve_bars(&reading,Viewpoint::Omniscient);
    assert!(!nerve.is_empty(),"the tempo fight tracks nerve for its fighters");
    // Bare gauge movements are neither told as steps nor listed after the fight, and no mechanic is explained beside a step.
    for gone in ["gauge changes","show-gauges","data-kind=\"gauge\"","at moment","mechanic-note","↳"] {assert!(!full.contains(gone),"still shows {gone}");}
    // A tide chip names two different bands.
    for band in ["routed","on the back foot","even","pressing","surging"] {assert!(!full.contains(&format!("{band} → {band}</span>")),"a tide chip stays within {band}");}
    let own=a2_battle_text::sheet::sheet(&reading,Viewpoint::Participant(a2_battle::ActorId(0)),&a2_battle_text::Plain);
    let own_nerve=a2_battle_text::sheet::nerve_bars(&reading,Viewpoint::Participant(a2_battle::ActorId(0)));
    assert!(own_nerve.iter().all(|bar|bar.actor==a2_battle::ActorId(0)),"a participant sees only their own nerve");
    assert!(!own.contains("nerve-pips"),"the participant's sheet carries no nerve");
    let first_blood=told.outcome.log.events.iter().find(|event|matches!(event.kind,a2_battle::EventKind::Deed {kind:a2_battle::tempo::Deed::FirstBlood,..})).expect("the tempo fixture draws first blood");
    let narration=a2_battle_text::narrate(&reading,a2_battle_text::Tier::Full,Viewpoint::Omniscient);
    // First blood is told by its own story where a wound opens; the deed alone is a line only when it moved someone, so here it rides in the evidence of the blow it came with.
    assert!(narration.covers(first_blood.id),"first blood is accounted for in the telling even when it also turns the tide");
}

#[test]
fn tempo_a_known_phase_steadies_its_witness_and_exultation_lowers_guard_by_one_stage() {
    use a2_battle::{Battle,EventKind,ActorId,ScriptStep,ScriptWhen,ScriptAction,KnowledgeFact,Subject,Provenance,Step};
    use a2_battle::pack::{AbilityRef,Effect,Who};use a2_battle::expr::Quantity;use a2_battle::tempo::Deed;
    let lab=lab();let scenario=lab.scenario("tempo-prepared").unwrap();let mut instance=scenario.instantiate(&lab.pack,1,&scenario.cells()[0]);
    let doctrine=a2_battle::DoctrineId(lab.pack.doctrines.iter().position(|d|d.name=="lord-nodachi").unwrap() as u16);
    let ability=lab.pack.doctrines[doctrine.index()].rules.iter().find_map(|rule|match rule.ability {AbilityRef::Id(id)=>Some(id),AbilityRef::Tag(tag)=>lab.pack.abilities.iter().position(|a|a.tags.contains(&tag)).map(|id|a2_battle::AbilityId(id as u16))}).unwrap();
    instance.setup.combatants[0].knowledge.push(KnowledgeFact {key:lab.pack.core.signature.unwrap(),subject:Subject::Ability(ability),value:1,confidence:255,provenance:Provenance::Briefed,last_confirmed:0});
    instance.setup.script.push(ScriptStep {when:ScriptWhen::At(0),action:ScriptAction::Doctrine(ActorId(2),doctrine)});
    let mut battle=Battle::new(&lab.pack,&instance.setup,Recorder::Log);let outcome=battle.run(&mut a2_battle::Doctrine::new(&lab.pack));
    assert!(outcome.log.events.iter().any(|e|matches!(e.kind,EventKind::Deed {actor:ActorId(0),kind:Deed::ExpectedPhase,..})));
    assert!(outcome.log.events.iter().any(|e|matches!(e.kind,EventKind::Deed {actor:ActorId(1),kind:Deed::UnknownPhase,..})));
    instance.setup.script.clear();
    let morale=lab.pack.core.morale.unwrap();let guard=lab.pack.core.guard.unwrap();
    let baseline=Battle::new(&lab.pack,&instance.setup,Recorder::Off).state().actors[0].stats[guard.index()];
    instance.setup.script.push(ScriptStep {when:ScriptWhen::At(0),action:ScriptAction::Effect(ActorId(0),Effect::Gauge {gauge:morale,amount:Quantity::Const(1000),share:false,who:Who::Target})});
    let mut battle=Battle::new(&lab.pack,&instance.setup,Recorder::Log);
    let Step::Need(request)=battle.advance() else {panic!("the first actor must have a choice");};
    assert_eq!(request.actor,ActorId(0));assert_eq!(request.view.me.morale,a2_battle::MoraleState::Exultant);
    assert_eq!(request.view.me.stats[guard.index()],a2_battle::num::pm(baseline,1000-lab.pack.stats[guard.index()].stage_step));
}

#[test]
fn tempo_both_sides_can_turn_a_fight_and_the_turn_has_a_doer() {
    use a2_battle::{Battle,EventKind};
    let lab=lab();
    for (name,start,wanted) in [("tempo-prepared",-10,1),("tempo-prepared",10,-1)] {
        let scenario=lab.scenario(name).unwrap();
        let mut found=false;
        for seed in 1..=8 {
            let mut instance=scenario.instantiate(&lab.pack,seed,&scenario.cells()[0]);
            if wanted<0 {for actor in &mut instance.setup.combatants {actor.side=a2_battle::SideId(1-actor.side.0);}if let Some(opening)=&mut instance.setup.opening {opening.approaches.swap(0,1);opening.watch.swap(0,1);opening.stealth.swap(0,1);opening.distance_shift.swap(0,1);}}
            let battle=Battle::new(&lab.pack,&instance.setup,Recorder::Log);
            let mut state=battle.state().clone();state.tempo.tide=start;
            let mut battle=Battle::restore(&lab.pack,&state_bytes(&lab.pack,&state));
            let outcome=battle.run(&mut a2_battle::Doctrine::new(&lab.pack));
            if outcome.log.events.iter().any(|e|matches!(e.kind,EventKind::TideChanged {from,to,by:Some(_)} if from*to<0&&to.signum()==wanted)&&e.cause.is_some()) {found=true;break;}
        }
        assert!(found,"{name} must show a witnessed turn against the initial run of play");
    }
}

mod violence_objectives;
#[test]
fn nerve_crossings_keep_tests_and_stress_without_a_recorder_and_break_reprieve_blocks_cascades() {
    use a2_battle::{ActorId,NerveSetup,NerveLevel,NerveEntry,NerveEffect,ScriptStep,ScriptWhen,ScriptAction};
    use a2_battle::pack::{Effect,Who};
    let lab=lab();let mut who=human(&lab,0,0);
    who.nerve=Some(NerveSetup {armed:3,strain_share:1000,reprieve_ticks:100,reprieve_remaining:0,levels:vec![
        NerveLevel {level:1,threshold:10,rearm_below:0,hold_permille:0,entries:vec![NerveEntry {entry:7,mark:8,weight:1,held:false,effect:NerveEffect::Freeze {ticks:20}}]},
        NerveLevel {level:2,threshold:20,rearm_below:5,hold_permille:0,entries:vec![NerveEntry {entry:9,mark:10,weight:1,held:false,effect:NerveEffect::Run}]},
    ]});
    let mut fight=setup(vec![who,human(&lab,1,0),human(&lab,2,1)],1);fight.limits.max_ticks=80;
    fight.script=vec![ScriptStep {when:ScriptWhen::At(0),action:ScriptAction::Effect(ActorId(0),Effect::Strain {amount:30,who:Who::Target})},ScriptStep {when:ScriptWhen::At(1),action:ScriptAction::Effect(ActorId(0),Effect::Strain {amount:30,who:Who::Target})}];
    let run=|recorder|a2_battle::resolve(&lab.pack,&fight,&mut a2_battle::Doctrine::new(&lab.pack),recorder);
    let off=run(Recorder::Off);let full=run(Recorder::Full);
    assert_eq!(off.state_digest,full.state_digest);assert_eq!(off.nerve_tests,full.nerve_tests);assert_eq!(off.stress,full.stress);
    let tests:Vec<_>=off.nerve_tests.iter().filter(|test|test.actor==ActorId(0)).collect();
    assert_eq!(tests.len(),2);assert_eq!(tests[0].entry,7);assert!(!tests[0].held);
    assert!(off.stress.iter().any(|change|change.actor==ActorId(0)&&change.delta==30&&change.tick==0));
    assert!(!off.stress.iter().any(|change|change.actor==ActorId(0)&&change.delta>0&&change.tick>0));
}

#[test]
fn teamwork_shared_fights_advance_the_switch_and_its_first_blow_keeps_the_call_as_cause() {
    use a2_battle::{ActorId,Bond,Battle,EventKind,ScriptStep,ScriptWhen,ScriptAction,Step};
    use a2_battle::pack::{Effect,Who};
    let mut lab=lab();let switch=ability(&lab,"switch");let basic=ability(&lab,"slash");
    if let Effect::Damage(spec)=&mut lab.pack.abilities[basic.index()].effects[0] {spec.unavoidable=true;}
    let run=|fights| {
        let mut caller=human(&lab,0,0);caller.placement.slot=0;
        let mut partner=human(&lab,1,0);partner.placement.slot=2;partner.bonds=vec![Bond {other:ActorId(0),strength:500,fights}];
        let mut fight=setup(vec![caller,partner,human(&lab,2,1)],3);fight.limits.max_ticks=80;
        fight.script=vec![ScriptStep {when:ScriptWhen::At(0),action:ScriptAction::Effect(ActorId(2),Effect::ApplyStatus {scope:a2_battle::pack::StatusScope::Body,status:lab.pack.core.staggered.unwrap(),ticks:34,stacks:1,who:Who::Target})}];
        let mut battle=Battle::new(&lab.pack,&fight,Recorder::Log);let mut submitted=false;
        loop {match battle.advance() {
            Step::Done(outcome)=>break *outcome,
            Step::Need(request)=>{
                let called=battle.log().events.iter().any(|event|matches!(event.kind,EventKind::Switched {..}));
                let want=if request.actor==ActorId(0)&&!submitted {switch} else if request.actor==ActorId(1)&&called {basic} else {lab.pack.core.wait};
                let choice=request.view.legal.iter().find(|legal|legal.ability==want).or_else(||request.view.legal.iter().find(|legal|legal.ability==lab.pack.core.wait)).unwrap();
                if choice.ability==switch {submitted=true;}
                let intent=a2_battle::ActionIntent {instance:choice.instance,generation:choice.generation,ability:choice.ability,targets:choice.target.map_or(a2_battle::TargetSpec::SelfOnly,|target|a2_battle::TargetSpec::Actors(vec![target])),aim:None,stance:None};
                battle.submit(request.actor,intent).unwrap();
            }
        }}
    };
    let strangers=run(0);let familiar=run(6);
    let called=|outcome:&a2_battle::Outcome|outcome.log.events.iter().find(|event|matches!(event.kind,EventKind::Switched {..})).unwrap().clone();
    let first=|outcome:&a2_battle::Outcome|outcome.log.events.iter().find(|event|matches!(event.kind,EventKind::ActionStarted {actor:ActorId(1),ability,..} if ability==basic)&&event.cause.is_some()).unwrap().clone();
    assert!(first(&familiar).tick<first(&strangers).tick);
    assert_eq!(first(&familiar).cause,Some(called(&familiar).id));
    assert!(matches!(called(&familiar).kind,EventKind::Switched {timely:true,..}));
    assert!(matches!(called(&strangers).kind,EventKind::Switched {timely:false,..}));
    assert!(familiar.log.events.iter().any(|event|matches!(event.kind,EventKind::Deed {kind:a2_battle::tempo::Deed::Switched,..})));
    assert!(!strangers.log.events.iter().any(|event|matches!(event.kind,EventKind::Deed {kind:a2_battle::tempo::Deed::Switched,..})));
}

#[test]
fn teamwork_cover_intercepts_while_the_defender_is_committed_and_keeps_a_cornered_floor() {
    use a2_battle::{ActorId,Battle,EventKind,LifeState,Step};
    let lab=lab();let mut fight=setup(vec![human(&lab,0,0),human(&lab,1,0),human(&lab,2,1)],5);fight.limits.max_ticks=100;
    let battle=Battle::new(&lab.pack,&fight,Recorder::Log);let mut state=battle.state().clone();
    state.actors[1].life=LifeState::Downed;state.actors[1].gauges[lab.pack.core.vitality.index()].cur=0;state.actors[1].stable=true;
    state.actors[1].statuses.push(a2_battle::state::StatusState {owner:None,scope:a2_battle::state::ControlScope::Body,status:lab.pack.core.downed.unwrap(),stacks:1,until:0,by:None,next_tick:0,uid:state.next_uid,held:true});state.next_uid+=1;
    state.tempo.tide=-80;
    let mut battle=Battle::restore(&lab.pack,&state_bytes(&lab.pack,&state));let cover=ability(&lab,"cover");let cut=ability(&lab,"slash");let mut covered=false;
    loop {match battle.advance() {
        Step::Done(outcome)=>{assert!(outcome.log.events.iter().any(|event|matches!(event.kind,EventKind::Covered {actor:ActorId(0),target:ActorId(1),..})));assert!(outcome.log.events.iter().any(|event|matches!(event.kind,EventKind::Intercepted {protector:ActorId(0),protected:ActorId(1),..})));break;}
        Step::Need(request)=>{
            let want=if request.actor==ActorId(0)&&!covered {cover} else if request.actor==ActorId(2) {cut} else {lab.pack.core.wait};
            let choice=request.view.legal.iter().find(|legal|legal.ability==want&&(request.actor!=ActorId(2)||legal.target==Some(ActorId(1)))).or_else(||request.view.legal.iter().find(|legal|legal.ability==lab.pack.core.wait)).unwrap();
            if choice.ability==cover {covered=true;}
            battle.submit(request.actor,a2_battle::ActionIntent {instance:choice.instance,generation:choice.generation,ability:choice.ability,targets:choice.target.map_or(a2_battle::TargetSpec::SelfOnly,|target|a2_battle::TargetSpec::Actors(vec![target])),aim:None,stance:None}).unwrap();
        }
    }}
}

#[test]
fn nerve_disarmed_level_five_stays_broken_until_stress_is_eased_and_rearming_is_strict() {
    use a2_battle::{ActorId,NerveSetup,NerveLevel,NerveEntry,NerveEffect,ScriptStep,ScriptWhen,ScriptAction,Battle,Step,MoraleState};
    use a2_battle::pack::{Effect,Who};
    let mut lab=lab();lab.pack.rules.nerve_held_ease=0;
    let (flee,surrender)=(lab.pack.core.flee,lab.pack.core.surrender);
    for species in &mut lab.pack.species {species.abilities.retain(|ability|Some(*ability)!=flee&&Some(*ability)!=surrender);}
    lab.pack.core.flee=None;lab.pack.core.surrender=None;
    let stress=lab.pack.core.stress.unwrap();let mut who=human(&lab,0,0);who.doctrine=doctrine(&lab,"idle");who.start_gauges=vec![(stress,100)];
    who.nerve=Some(NerveSetup {armed:0,strain_share:1000,reprieve_ticks:0,reprieve_remaining:0,levels:vec![NerveLevel {level:5,threshold:100,rearm_below:80,hold_permille:0,entries:vec![NerveEntry {entry:7,mark:8,weight:1,held:false,effect:NerveEffect::Drop}]}]});
    let mut opponent=human(&lab,1,1);opponent.doctrine=doctrine(&lab,"idle");
    let mut fight=setup(vec![who,opponent],3);fight.limits.max_ticks=120;
    fight.script=vec![ScriptStep {when:ScriptWhen::At(70),action:ScriptAction::Effect(ActorId(0),Effect::Ease {amount:20,who:Who::Target})},ScriptStep {when:ScriptWhen::At(71),action:ScriptAction::Effect(ActorId(0),Effect::Strain {amount:20,who:Who::Target})},ScriptStep {when:ScriptWhen::At(90),action:ScriptAction::Effect(ActorId(0),Effect::Ease {amount:21,who:Who::Target})},ScriptStep {when:ScriptWhen::At(91),action:ScriptAction::Effect(ActorId(0),Effect::Strain {amount:21,who:Who::Target})}];
    let mut battle=Battle::new(&lab.pack,&fight,Recorder::Log);assert_eq!(battle.state().actors[0].morale,MoraleState::Broken);
    let outcome=loop {match battle.advance() {Step::Done(outcome)=>break *outcome,Step::Need(request)=>{if request.view.now<70 {assert_eq!(battle.state().actors[0].morale,MoraleState::Broken);}let mut wait=Single {want:lab.pack.core.wait,wait:lab.pack.core.wait};use a2_battle::Decider;battle.submit(request.actor,wait.choose(&request.view)).unwrap();}}};
    assert_eq!(outcome.nerve_tests.len(),1);assert_eq!(outcome.nerve_tests[0].tick,91);
}

#[test]
fn nerve_holding_is_a_witnessed_deed_that_eases_a_companion_and_grants_reprieve() {
    use a2_battle::{ActorId,NerveSetup,NerveLevel,NerveEntry,NerveEffect,ScriptStep,ScriptWhen,ScriptAction,EventKind};use a2_battle::pack::{Effect,Who};
    let lab=lab();let stress=lab.pack.core.stress.unwrap();let mut who=human(&lab,0,0);let mut companion=human(&lab,1,0);let mut opponent=human(&lab,2,1);
    for person in [&mut who,&mut companion,&mut opponent] {person.doctrine=doctrine(&lab,"idle");}
    companion.start_gauges=vec![(stress,20)];who.nerve=Some(NerveSetup {armed:1,strain_share:1000,reprieve_ticks:100,reprieve_remaining:0,levels:vec![NerveLevel {level:1,threshold:10,rearm_below:10,hold_permille:1000,entries:vec![NerveEntry {entry:7,mark:8,weight:1,held:true,effect:NerveEffect::Hold}]}]});
    let mut fight=setup(vec![who,companion,opponent],4);fight.limits.max_ticks=30;fight.script=vec![ScriptStep {when:ScriptWhen::At(0),action:ScriptAction::Effect(ActorId(0),Effect::Strain {amount:20,who:Who::Target})}];
    let outcome=a2_battle::resolve(&lab.pack,&fight,&mut a2_battle::Doctrine::new(&lab.pack),Recorder::Full);
    assert_eq!(outcome.nerve_tests.len(),1);assert!(outcome.nerve_tests[0].held);
    assert!(outcome.log.events.iter().any(|event|matches!(event.kind,EventKind::Deed {kind:a2_battle::tempo::Deed::Held,..})));
    assert!(outcome.stress.iter().any(|change|change.actor==ActorId(1)&&change.delta==-lab.pack.rules.nerve_held_ease));
    assert!(outcome.carryover.iter().find(|carry|carry.actor==ActorId(0)).unwrap().nerve_reprieve_ticks>0);
}

#[test]
fn nerve_equal_personal_thresholds_test_every_armed_level_on_one_gain() {
    use a2_battle::{ActorId,NerveSetup,NerveLevel,NerveEntry,NerveEffect,ScriptStep,ScriptWhen,ScriptAction};use a2_battle::pack::{Effect,Who};
    let lab=lab();let mut who=human(&lab,0,0);who.doctrine=doctrine(&lab,"idle");
    who.nerve=Some(NerveSetup {armed:3,strain_share:1000,reprieve_ticks:100,reprieve_remaining:0,levels:(1..=2).map(|level|NerveLevel {level,threshold:10,rearm_below:10,hold_permille:0,entries:vec![NerveEntry {entry:u16::from(level),mark:u16::from(level),weight:1,held:false,effect:NerveEffect::Freeze {ticks:20}}]}).collect()});
    let mut opponent=human(&lab,1,1);opponent.doctrine=doctrine(&lab,"idle");let mut fight=setup(vec![who,opponent],8);fight.limits.max_ticks=25;fight.script=vec![ScriptStep {when:ScriptWhen::At(0),action:ScriptAction::Effect(ActorId(0),Effect::Strain {amount:10,who:Who::Target})}];
    let outcome=a2_battle::resolve(&lab.pack,&fight,&mut a2_battle::Doctrine::new(&lab.pack),Recorder::Off);
    assert_eq!(outcome.nerve_tests.iter().map(|test|test.level).collect::<Vec<_>>(),[1,2]);
}

#[test]
fn inspired_resolve_enters_heartened_at_a_rounded_threshold_without_an_attack_modifier() {
    use a2_battle::{Battle,MoraleState};
    let mut lab=lab();let morale=lab.pack.core.morale.unwrap();let resolve=lab.pack.core.resolve.unwrap();
    lab.pack.stats[resolve.index()].base=47;lab.pack.stats[resolve.index()].terms.clear();
    let mut fight=setup(vec![human(&lab,0,0),human(&lab,1,1)],9);let plain=Battle::new(&lab.pack,&fight,Recorder::Log);
    fight.combatants[0].start_statuses.push((lab.pack.core.inspired_resolve.unwrap(),1));
    let inspired=Battle::new(&lab.pack,&fight,Recorder::Log);let actor=&inspired.state().actors[0];let gauge=actor.gauges[morale.index()];
    assert_eq!(gauge.cur,i32::try_from(a2_base::fixed::ceil_div(i64::from(gauge.max)*i64::from(lab.pack.rules.tempo_heartened_share),1000)).unwrap());
    assert_eq!(actor.morale,MoraleState::Heartened);
    for stat in [lab.pack.core.accuracy,lab.pack.core.power].into_iter().flatten() {assert_eq!(actor.stats[stat.index()],plain.state().actors[0].stats[stat.index()]);}
    fight.combatants[0].start_shares=vec![(morale,1000)];let high=Battle::new(&lab.pack,&fight,Recorder::Off);
    assert_eq!(high.state().actors[0].gauges[morale.index()].cur,47);
}

#[test]
fn guild_standards_require_same_company_and_shield_neighbours_and_scouts_are_visible() {
    use a2_battle::{Battle,CompanyId,EventKind};use a2_battle::tempo::{Opening,Approach};
    let lab=lab();let mut fight=setup(vec![human(&lab,0,0),human(&lab,1,0),human(&lab,2,1)],1);
    for actor in &mut fight.combatants[..2] {actor.company=Some(CompanyId(4));for name in ["guild-shield-wall","guild-scouts-eyes","guild-iron-discipline"] {actor.start_statuses.push((a2_battle::StatusId(lab.pack.statuses.iter().position(|status|status.name==name).unwrap() as u16),1));}}
    fight.combatants[0].leader=true;fight.combatants[0].start_shares=vec![(lab.pack.core.morale.unwrap(),0)];
    fight.opening=Some(Opening {escape:true,ground:vec![],approaches:[Approach::Travelling;2],watch:[20,20],stealth:[0,0],obscurity:0,distance:0,distance_shift:[0,0],warned:vec![]});
    let together=Battle::new(&lab.pack,&fight,Recorder::Log);let guard=lab.pack.core.guard.unwrap();
    let morale=together.state().actors[0].gauges[lab.pack.core.morale.unwrap().index()];
    assert!(a2_battle::num::share(morale.cur,morale.max)>=lab.pack.rules.tempo_cornered_share+lab.pack.rules.threshold_slack);
    assert!(together.log().events.iter().any(|event|matches!(event.kind,EventKind::Opening {parts,..} if parts[0].watch==20+lab.pack.rules.guild_scouts_watch)));
    fight.combatants[1].company=Some(CompanyId(5));let separate=Battle::new(&lab.pack,&fight,Recorder::Log);
    assert!(together.state().actors[1].stats[guard.index()]>separate.state().actors[1].stats[guard.index()]);
    assert!(separate.log().events.iter().any(|event|matches!(event.kind,EventKind::Opening {parts,..} if parts[0].watch==20)));
}

#[test]
fn guild_shield_wall_stops_helping_when_a_member_moves_out_of_the_line() {
    use a2_battle::{Battle,CompanyId,ActorId,Step,ScriptStep,ScriptWhen,ScriptAction};use a2_battle::pack::{Effect,MoveDir};
    let lab=lab();let mut fight=setup(vec![human(&lab,0,0),human(&lab,1,0),human(&lab,2,1)],2);fight.arena.bands=5;fight.combatants[0].placement.band=2;fight.combatants[1].placement.band=2;
    let shield=a2_battle::StatusId(lab.pack.statuses.iter().position(|status|status.name=="guild-shield-wall").unwrap() as u16);
    for actor in &mut fight.combatants {actor.doctrine=doctrine(&lab,"idle");}
    for actor in &mut fight.combatants[..2] {actor.company=Some(CompanyId(4));actor.start_statuses.push((shield,1));}
    fight.script=vec![ScriptStep {when:ScriptWhen::At(1),action:ScriptAction::Effect(ActorId(1),Effect::Move {dir:MoveDir::Away,bands:2,careful:false})}];
    let mut battle=Battle::new(&lab.pack,&fight,Recorder::Log);let guard=lab.pack.core.guard.unwrap();let before=battle.state().actors[0].stats[guard.index()];
    assert!(matches!(battle.advance(),Step::Need(_)));assert_eq!(battle.state().actors[1].band,4);
    assert!(battle.state().actors[0].stats[guard.index()]<before,"leaving the line must remove its guard stage immediately");
}

#[test]
fn one_effect_on_a_whole_party_is_one_sentence_and_one_group_of_chips() {
    use a2_battle_text::narrate::{Tier, narrate};
    use a2_battle_text::reading::{Reading, Viewpoint};
    let lab = lab();
    let told = crate::tell::Told::new(&lab, lab.scenario("boss-floor1").unwrap(), 1, 0).unwrap();
    let reading = Reading::new(told.source(&lab));
    let full = narrate(&reading, Tier::Full, Viewpoint::Omniscient);
    let text = full.text();
    // The party did the same thing together and is told as one subject, whoever acted first.
    assert!(["Ren, Kaito and Mei got over", "Ren, Kaito and Mei called out", "Ren, Kaito and Mei had been told"].iter().any(|chorus| text.contains(chorus)), "{text}");
    let mut seen = std::collections::BTreeSet::new();
    for sentence in full.sentences.iter().filter(|sentence| ["action-started", "deed"].iter().any(|key| reading.source.text.key(key) == Some(sentence.key))) {
        let tick = reading.beats[sentence.beat as usize].span.0;
        // Two techniques or targets can share a tick without being one party effect.
        let features=&reading.beats[sentence.beat as usize].features;
        assert!(seen.insert((sentence.key, tick, sentence.phrase, features.ability, features.target, features.deed.map(|deed|deed as u8))), "`{}` repeats an effect already told for the same moment: {sentence:?}, {:?}", sentence.text, reading.beats[sentence.beat as usize]);
    }
    let sheet = a2_battle_text::sheet::sheet(&reading, Viewpoint::Omniscient, &a2_battle_text::Plain);
    // Gauge chips are grouped by entity: no entity's name heads two groups in one step's ledger.
    for ledger in sheet.split("class=\"step-ledger\"").skip(1) {
        let ledger = &ledger[..ledger.find("</li>").unwrap_or(ledger.len())];
        let heads: Vec<&str> = ledger.split("class=\"gauge-actors\">").skip(1).map(|head| &head[..head.find(':').unwrap_or(0)]).collect();
        let unique: std::collections::BTreeSet<_> = heads.iter().collect();
        assert!(heads.len() == unique.len() || heads.iter().any(|head| head.contains(" and ")), "{heads:?}");
    }
}

fn state_bytes(pack:&a2_battle::BattlePack,state:&a2_battle::state::State)->Vec<u8> {let mut bytes=b"A2BS".to_vec();bytes.extend_from_slice(&2u32.to_le_bytes());bytes.extend_from_slice(&pack.fingerprint());postcard::to_extend(state,bytes).unwrap()}
