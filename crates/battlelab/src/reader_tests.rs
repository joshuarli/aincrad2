//! What readers of the battle logs found wrong, kept as properties of the tellings: a headline
//! labelled as a defeat over a victory, the same death told three ways, a count that says
//! nothing, an ordinal named twice for one thing. Each test reads whole fights of a scenario
//! and asserts what a reader would be told, and that the situation it guards against does arise
//! in the range it reads.

use std::ops::RangeInclusive;

use a2_battle::record::EventKind;
use a2_battle_text::lint::{self, Findings};
use a2_battle_text::narrate::{Narration, Tier, narrate};
use a2_battle_text::reading::{Reading, Viewpoint};

use crate::lab::Lab;
use crate::tell::Told;
use crate::tests::lab;

/// Every fight of `scenario` over `seeds`: told in full and as a headline, with what the lint finds in them.
fn read(lab: &Lab, scenario: &str, seeds: RangeInclusive<u64>, mut each: impl FnMut(u64, &Told, &Narration, &Narration, &Findings)) {
    for seed in seeds {
        let told = Told::new(lab, lab.scenario(scenario).unwrap(), seed, 0).unwrap();
        let source = told.source(lab);
        let reading = Reading::new(source);
        let full = narrate(&reading, Tier::Full, Viewpoint::Omniscient);
        let headline = narrate(&reading, Tier::Headline, Viewpoint::Omniscient);
        let found = lint::findings(source, &full, &headline);
        each(seed, &told, &full, &headline, &found);
    }
}

fn key<'a>(lab: &'a Lab, sentence: &a2_battle_text::narrate::Sentence) -> &'a str { lab.text.keys[usize::from(sentence.key.0)].as_str() }

#[test]
fn a_fight_is_headlined_by_its_sides_and_how_it_ended_and_never_counts_anyone_twice() {
    let lab = lab();
    let (mut ran_and_fell, mut labelled) = (0, 0);
    for scenario in ["party-vs-windwasps", "party-3v3-wolves", "boss-floor1", "party-vs-kobolds", "duel-mirror"] {
        read(&lab, scenario, 1..=40, |seed, told, _, headline, found| {
            assert!(found.headline.is_empty(), "{scenario} seed {seed}: {:?}", found.headline);
            let text = headline.text();
            labelled += usize::from(text.contains(':'));
            // Some of the losing side ran and some fell: the ones who ran are the ones who lived.
            let log = &told.outcome.log;
            let fell = log.events.iter().any(|event| matches!(event.kind, EventKind::Died { .. }));
            let ran = log.events.iter().any(|event| matches!(event.kind, EventKind::Fled { .. }));
            ran_and_fell += usize::from(fell && ran && text.contains("broke and ran"));
        });
    }
    assert_eq!(labelled, 0, "no headline is labelled before its sides");
    assert!(ran_and_fell >= 3, "the corpus holds {ran_and_fell} fights in which some ran and some fell");
}

#[test]
fn the_dead_are_not_said_to_have_run() {
    let lab = lab();
    let mut checked = 0;
    read(&lab, "party-vs-windwasps", 1..=40, |seed, told, _, headline, _| {
        let log = &told.outcome.log;
        let died = log.events.iter().filter(|event| matches!(event.kind, EventKind::Died { .. })).count();
        let fled = log.events.iter().filter(|event| matches!(event.kind, EventKind::Fled { .. })).count();
        if died == 0 || fled == 0 || !headline.text().contains("broke and ran") { return; }
        checked += 1;
        // Three windwasps came: one that ran and two that fell are not "three windwasps broke and ran".
        assert!(!headline.text().contains("three windwasps broke and ran"), "seed {seed}: {}", headline.text());
    });
    assert!(checked >= 2, "only {checked} fights in the range have both runners and dead");
}

#[test]
fn a_part_destroyed_in_the_blow_that_killed_its_owner_is_not_told_after_the_fall() {
    let lab = lab();
    let mut destroyed_in_a_kill = 0;
    for scenario in ["floor2-windwasp", "party-vs-windwasps", "solo-vs-windwasps"] {
        read(&lab, scenario, 1..=40, |seed, told, full, _, found| {
            assert!(found.deed_twice.is_empty(), "{scenario} seed {seed}: {:?}", found.deed_twice);
            let events = &told.outcome.log.events;
            destroyed_in_a_kill += events.iter().filter(|event| matches!(event.kind, EventKind::PartDestroyed { actor, .. } if events.iter().any(|other| other.tick == event.tick && matches!(other.kind, EventKind::Died { actor: dead, .. } if dead == actor)))).count();
            // What is told of a part destroyed is a loss by someone who lived through the blow.
            for sentence in full.sentences.iter().filter(|sentence| key(&lab, sentence) == "part-destroyed") {
                let lost = told.outcome.log.get(sentence.evidence[0]).unwrap();
                let EventKind::PartDestroyed { actor, .. } = lost.kind else { continue; };
                assert!(!events.iter().any(|event| event.tick == lost.tick && matches!(event.kind, EventKind::Died { actor: dead, .. } if dead == actor)), "{scenario} seed {seed}: {}", sentence.text);
            }
        });
    }
    assert!(destroyed_in_a_kill > 0, "no fight in the range destroys a part in a killing blow");
}

#[test]
fn a_creature_with_several_eyes_does_not_have_them_numbered() {
    let lab = lab();
    let mut eyes = 0;
    for scenario in ["party-vs-windwasps", "solo-vs-windwasps"] {
        read(&lab, scenario, 1..=40, |seed, _, full, _, found| {
            let text = full.text();
            for number in ["first eye", "second eye", "third eye", "fourth eye"] { assert!(!text.contains(number), "{scenario} seed {seed}: {text}"); }
            assert!(found.grammar.is_empty(), "{scenario} seed {seed}: {:?}", found.grammar);
            eyes += full.sentences.iter().filter(|sentence| sentence.text.contains("eye")).count();
        });
    }
    assert!(eyes > 0, "no windwasp lost an eye in the range");
}

#[test]
fn a_lone_fighters_fall_is_not_told_again_by_the_closing_line() {
    let lab = lab();
    let mut falls = 0;
    for scenario in ["duel-mirror", "floor2-windwasp", "floor3-dark-elf-skirmisher", "floor2-storm-hornet"] {
        read(&lab, scenario, 1..=40, |seed, told, full, _, _| {
            let died = told.outcome.log.events.iter().filter(|event| matches!(event.kind, EventKind::Died { .. })).count();
            if died != 1 { return; }
            falls += 1;
            let last = full.sentences.last().expect("a fight is told");
            assert_ne!(key(&lab, last), "battle-ended", "{scenario} seed {seed}: the last line only says again who died: {}", last.text);
        });
    }
    assert!(falls >= 20, "only {falls} of the fights had exactly one fall");
}

#[test]
fn first_blood_is_not_told_of_someone_who_then_fell() {
    let lab = lab();
    let first_blood = lab.text.storylets.iter().position(|storylet| storylet.name == "first-blood").unwrap() as u16;
    let (mut told_of_survivors, mut fights_with_deaths) = (0, 0);
    for scenario in ["party-3v3-wolves", "party-vs-kobolds", "duel-mirror", "party-vs-windwasps"] {
        read(&lab, scenario, 1..=40, |seed, told, full, _, _| {
            let log = &told.outcome.log;
            fights_with_deaths += usize::from(log.events.iter().any(|event| matches!(event.kind, EventKind::Died { .. })));
            for sentence in full.sentences.iter().filter(|sentence| sentence.storylet == Some(first_blood)) {
                let EventKind::WoundCreated { target, .. } = log.get(sentence.evidence[0]).unwrap().kind else { panic!("first blood is anchored on a wound") };
                assert!(!log.events.iter().any(|event| matches!(event.kind, EventKind::Died { actor, .. } if actor == target)), "{scenario} seed {seed}: {}", sentence.text);
                told_of_survivors += 1;
            }
        });
    }
    assert!(told_of_survivors > 10 && fights_with_deaths > 10, "{told_of_survivors} first bloods, {fights_with_deaths} fights with a death");
}

#[test]
fn a_turn_is_told_only_of_a_fight_that_had_a_course_to_turn() {
    let lab = lab();
    let turn = lab.text.storylets.iter().position(|storylet| storylet.name == "the-turn").unwrap() as u16;
    for scenario in ["party-vs-windwasps", "party-3v3-wolves", "party-vs-kobolds", "boss-floor1", "party-leader-death"] {
        read(&lab, scenario, 1..=40, |seed, fight, full, _, _| {
            let shape = a2_battle_text::tempo::shape(fight.source(&lab));
            for sentence in full.sentences.iter().filter(|sentence| sentence.storylet == Some(turn)) {
                assert_eq!(shape, a2_battle_text::tempo::Shape::Comeback, "{scenario} seed {seed}: {}", sentence.text);
                assert!(sentence.text.contains("blow"), "a turn names what turned it: {}", sentence.text);
            }
        });
    }
}

#[test]
fn a_run_of_blows_that_all_drew_blood_says_all_and_never_a_number_equal_to_the_blows() {
    let lab = lab();
    const NUMBERS: [&str; 13] = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    let word_before = |text: &str, marker: &str| -> Option<String> {
        let lower = text.to_lowercase();
        let at = lower.find(marker)?;
        lower[..at].rsplit(' ').next().map(str::to_owned)
    };
    let (mut all, mut runs) = (0, 0);
    for scenario in ["duel-mirror", "party-vs-kobolds", "party-3v3-wolves", "floor1-ruin-kobold-trooper-pair"] {
        read(&lab, scenario, 1..=40, |seed, _, full, _, _| {
            for sentence in full.sentences.iter().filter(|sentence| key(&lab, sentence) == "exchange-run") {
                runs += 1;
                all += usize::from(sentence.text.contains("all"));
                let blows = word_before(&sentence.text, " blows").filter(|word| NUMBERS.contains(&word.as_str()));
                let drew = [" of the blows", " drawing blood", " drew blood"].iter().find_map(|marker| word_before(&sentence.text, marker)).filter(|word| NUMBERS.contains(&word.as_str()));
                if let (Some(blows), Some(drew)) = (blows, drew) { assert_ne!(blows, drew, "{scenario} seed {seed}: {}", sentence.text); }
            }
        });
    }
    assert!(runs > 20 && all > 0, "{runs} runs, {all} in which every blow drew blood");
}

#[test]
fn nobody_calls_out_advice_to_a_line_of_one() {
    let lab = lab();
    let mut said_in_company = 0;
    for scenario in ["floor3-dark-elf-skirmisher", "floor2-storm-hornet", "floor2-windwasp", "duel-mirror"] {
        read(&lab, scenario, 1..=40, |seed, _, full, _, _| {
            let text = full.text();
            assert!(!text.contains("what to watch for") && !text.contains("what they knew of these") && !text.contains("all of you") && !text.contains("bring down"), "{scenario} seed {seed}: {text}");
        });
    }
    read(&lab, "boss-floor1", 1..=40, |_, _, full, _, _| { said_in_company += usize::from(full.text().contains("what to watch for") || full.text().contains("what they knew of these")); });
    assert!(said_in_company > 5, "advice is still called to a line of three: {said_in_company} of 40 fights of the boss room");
}

#[test]
fn a_part_named_in_the_plural_takes_a_plural_verb() {
    let lab = lab();
    let mut told = 0;
    read(&lab, "floor1-little-nepent-pair", 1..=40, |seed, _, full, _, _| {
        let text = full.text();
        assert!(!text.contains("roots was") && !text.contains("roots has") && !text.contains("roots is"), "seed {seed}: {text}");
        told += text.matches("roots were").count();
    });
    assert!(told > 0, "no nepent had its roots hurt in the range");
}
