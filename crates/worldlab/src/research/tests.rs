use super::trust::{CANDIDATE, Corpus, Identity, Question, REFERENCE, Seen, Setting, Study, Trust, Verdict, table};
use super::worlds::UNCHANGED;
use super::*;

/// Every corpus the repository has judged, its table as the scripts printed it, and what its measures count as worse.
const JUDGED: [(&str, &str); 6] = [
    (include_str!("../../../../experiments/trust/results-20261222.tsv"), YOUNG),
    (include_str!("../../../../experiments/trust/results-20261222-town.tsv"), YOUNG),
    (include_str!("../../../../experiments/trust/results-20261223-careers.tsv"), YOUNG),
    (include_str!("../../../../experiments/trust/results-20261222-late.tsv"), GROWN),
    (include_str!("../../../../experiments/trust/results-20261222-raids.tsv"), GROWN),
    (include_str!("../../../../experiments/trust/results-20261223-gates.tsv"), GROWN),
];
const YOUNG: &str = "levels:fewer deaths:more col:fewer kept:fewer careers:neither";
const GROWN: &str = "clears:fewer raiders:fewer deaths:more kept:fewer friends:fewer levels:fewer money:fewer";

fn measures(text: &str) -> Vec<Measure> {
    text.split_whitespace().map(|word| {
        let (name, worse) = word.split_once(':').unwrap();
        let worse = match worse { "fewer" => Worse::Fewer, "more" => Worse::More, _ => Worse::Neither };
        Measure { name: name.into(), domain: name.into(), worse, withheld: None }
    }).collect()
}

#[test]
fn every_recorded_corpus_keeps_its_verdicts() {
    let mut judged = 0;
    for (recorded, worse) in JUDGED {
        for measure in measures(worse) {
            let effect = |mean: &str, half_width: &str, clear: &str| Effect { pairs: 8, mean: mean.parse().unwrap(), half_width: half_width.parse().unwrap(), clear: clear == "yes" };
            let seen: Vec<_> = recorded.lines().map(|line| line.split('\t').collect::<Vec<_>>()).filter(|row| row.len() == 9 && row[0] == measure.name)
                .map(|row| Seen { change: row[1].into(), reference: effect(row[2], row[3], row[4]), candidate: effect(row[5], row[6], row[7]) }).collect();
            if seen.is_empty() { continue; }
            let line = Verdict::judge(&measure, seen).line();
            assert!(recorded.lines().any(|held| held == line), "{line}");
            judged += 1;
        }
    }
    assert_eq!(judged, JUDGED.iter().map(|(text, _)| text.lines().filter(|line| line.contains("clear effects")).count()).sum::<usize>());
}

#[test]
fn the_table_is_the_one_the_scripts_printed() {
    // 24 worlds of three seeds and `trust.awk`'s own output for them, from the last revision that had it.
    let worlds = Worlds::parse(include_str!("../../tests/trust/worlds.tsv"), 2).unwrap();
    assert_eq!(table(&worlds, &measures("levels:fewer deaths:more")), include_str!("../../tests/trust/verdict.tsv"));
}

#[test]
fn a_table_with_a_broken_or_repeated_world_is_refused() {
    let row = "reference\tunchanged\t1\t5\t100";
    assert!(Worlds::parse(row, 1).is_ok());
    for broken in ["reference\tunchanged\t1\t5", "reference\tunchanged\t1\t\t100", "reference\tunchanged\t1\tnan\t100", "reference\tunchanged\tx\t5\t100", &format!("{row}\n{row}")] {
        assert!(Worlds::parse(broken, 1).is_err(), "{broken}");
    }
}

const SEEDS: [u64; 4] = [21, 22, 23, 24];
/// Six changes: levels go up in two of them and down in four, deaths only ever down.
const CHANGES: [(&str, f64, f64); 6] = [("up", 40.0, -8.0), ("rise", 25.0, -6.0), ("down", -30.0, -9.0), ("sink", -50.0, -7.0), ("fall", -20.0, -12.0), ("drop", -35.0, -5.0)];

fn study() -> Study {
    Study {
        format: 1, name: "fixture".into(), version: 1, candidate: "accelerated".into(), class: "tuning".into(),
        worlds: Setting { players: 500, floors: 20, grown_days: 20, days: 8 },
        seeds: Seeds { development: vec![1, 2], confirmation: SEEDS.to_vec(), reserve: vec![31, 32] },
        changes: "changes.tsv".into(), measures: measures("levels:fewer deaths:more"),
    }
}
fn rows() -> Vec<String> {
    let mut rows = Vec::new();
    for (profile, share, micros) in [(REFERENCE, 1.0, 30_000_000), (CANDIDATE, 0.8, 14_000_000)] {
        for (arm, levels, deaths) in [(UNCHANGED, 0.0, 0.0)].into_iter().chain(CHANGES) {
            for (index, seed) in SEEDS.into_iter().enumerate() {
                let wobble = index as f64 - 1.5;
                rows.push(format!("{profile}\t{arm}\t{seed}\t{}\t{}\t{micros}", 1000.0 + levels * share + wobble, 100.0 + deaths * share + wobble / 2.0));
            }
        }
    }
    rows
}
fn corpus(rows: &[String]) -> Corpus {
    let digest = |digit: &str| digit.repeat(64);
    Corpus {
        study: study(), changes: CHANGES.iter().map(|(name, ..)| (*name).into()).collect(),
        identity: Identity { study: study().digest(), engine: digest("1"), executable: digest("2"), content: digest("3"), reference: digest("4"), candidate: digest("5"), changes: digest("6") },
        worlds: Worlds::parse(&rows.join("\n"), 2).unwrap(),
    }
}
fn question(measure: &str) -> Question {
    Question { engine: "1".repeat(64), content: "3".repeat(64), reference_digest: "4".repeat(64), candidate: "accelerated".into(), candidate_digest: "5".repeat(64), class: "tuning".into(), worlds: study().worlds, measure: measure.into() }
}

#[test]
fn a_certificate_answers_only_for_what_it_was_measured_on() {
    let corpus = corpus(&rows());
    let held = corpus.ask(&question("levels")).unwrap().unwrap();
    assert_eq!(corpus.ask(&question("levels")).unwrap().unwrap(), held);
    let other = |change: &dyn Fn(&mut Question)| { let mut asked = question("levels"); change(&mut asked); corpus.ask(&asked).unwrap().unwrap_err() };
    for (reason, refusal) in [
        ("engine-changed", other(&|asked| asked.engine = "7".repeat(64))),
        ("ruleset-changed", other(&|asked| asked.content = "7".repeat(64))),
        ("profile-changed", other(&|asked| asked.candidate_digest = "7".repeat(64))),
        ("profile-changed", other(&|asked| asked.reference_digest = "7".repeat(64))),
        ("profile-changed", other(&|asked| asked.candidate = "selective".into())),
        ("scenario-population-changed", other(&|asked| asked.worlds.players = 10_000)),
        ("scenario-population-changed", other(&|asked| asked.worlds.grown_days = 170)),
        ("scenario-population-changed", other(&|asked| asked.worlds.floors = 100)),
        ("horizon-changed", other(&|asked| asked.worlds.days = 30)),
        ("intervention-class-changed", other(&|asked| asked.class = "engine".into())),
        ("uncertified-metric", other(&|asked| asked.measure = "friends".into())),
    ] { assert!(refusal.contains(reason), "{reason}: {refusal}"); }
}

#[test]
fn a_domain_that_never_saw_a_change_for_the_worse_earns_no_certificate() {
    let corpus = corpus(&rows());
    let (judged, registry) = corpus.judge().unwrap();
    assert_eq!((judged[0].trust, judged[1].trust, registry.len()), (Trust::Trusted, Trust::Trusted, 1));
    assert_eq!(judged[1].refused, ["false-acceptance-unobserved"]);
    assert!(corpus.ask(&question("deaths")).unwrap().is_err());
}

#[test]
fn a_domain_withheld_beforehand_earns_no_certificate_by_passing() {
    let mut corpus = corpus(&rows());
    corpus.study.measures[0].withheld = Some("failed on seeds 11 to 14".into());
    // Written into the study once it is frozen, it is another study.
    assert!(corpus.judge().unwrap_err().to_string().contains("not the one that was frozen") && corpus.ask(&question("levels")).is_err() && corpus.audit("levels", 0.2).is_err());
    corpus.identity.study = corpus.study.digest();
    let (judged, registry) = corpus.judge().unwrap();
    assert_eq!((judged[0].trust, registry.is_empty()), (Trust::Trusted, true));
    assert_eq!(judged[0].refused, ["withheld: failed on seeds 11 to 14"]);
}

#[test]
fn the_corpora_kept_whole_still_say_what_they_said_and_nothing_of_todays_engine() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../experiments/trust");
    for (name, recorded, certified) in [("gates", "results-20261223-gates.tsv", vec!["levels"]), ("careers", "results-20261223-careers.tsv", vec!["careers"])] {
        let read = |file: &str| std::fs::read_to_string(root.join(name).join(file)).unwrap();
        let study: Study = serde_json::from_str(&read("study.json")).unwrap();
        let corpus = Corpus {
            changes: read("changes.tsv").lines().filter(|line| !line.starts_with('#')).map(|line| line.split('\t').next().unwrap().into()).collect(),
            identity: serde_json::from_str(&read("identity.json")).unwrap(), worlds: Worlds::parse(&read("worlds.tsv"), study.measures.len()).unwrap(), study,
        };
        assert_eq!(table(&corpus.worlds, &corpus.study.measures), std::fs::read_to_string(root.join(recorded)).unwrap());
        let (judged, _) = corpus.judge().unwrap();
        assert_eq!(judged.iter().filter(|found| found.certificate.is_some()).map(|found| found.measure.as_str()).collect::<Vec<_>>(), certified);
        let asked = Question { engine: "f".repeat(64), content: corpus.identity.content.clone(), reference_digest: corpus.identity.reference.clone(), candidate: "accelerated".into(), candidate_digest: corpus.identity.candidate.clone(),
            class: corpus.study.class.clone(), worlds: corpus.study.worlds, measure: certified[0].into() };
        assert!(corpus.ask(&asked).unwrap().unwrap_err().contains("engine-changed"));
        assert!(corpus.ask(&Question { engine: corpus.identity.engine.clone(), ..asked }).unwrap().is_ok());
    }
}

#[test]
fn evidence_with_a_hole_a_stranger_or_a_false_promotion_is_refused() {
    let whole = rows();
    let refused = |rows: &[String]| { let (judged, registry) = corpus(rows).judge().unwrap(); assert!(registry.is_empty()); judged[0].refused.join("; ") };
    // One world short: the trust rule alone would still pass on three seeds.
    let short: Vec<_> = whole.iter().filter(|row| !row.starts_with("accelerated\tup\t24")).cloned().collect();
    assert_eq!(corpus(&short).judge().unwrap().0[0].trust, Trust::Trusted);
    assert!(refused(&short).contains("1 of the declared worlds are missing"));
    let mut strange = whole.clone();
    // A seed the change was tuned on, slipped in among the judges.
    strange.push("reference\tup\t1\t1040\t92\t1".into());
    assert!(refused(&strange).contains("1 worlds were never declared"));
    let turned: Vec<_> = whole.iter().map(|row| if row.starts_with("accelerated\tsink") { row.replace("\t96", "\t104") .replace("\t95", "\t105") } else { row.clone() }).collect();
    let (judged, _) = corpus(&turned).judge().unwrap();
    assert_eq!((judged[0].trust, judged[0].false_promotions.as_slice()), (Trust::NotTrusted, ["sink".to_owned()].as_slice()));
    let few: Vec<_> = whole.iter().filter(|row| ["up", "rise"].iter().all(|name| !row.contains(&format!("\t{name}\t")))).cloned().collect();
    assert_eq!(corpus(&few).judge().unwrap().0[0].trust, Trust::NotTested);
}

#[test]
fn no_seed_has_two_uses() {
    for spoil in [|seeds: &mut Seeds| seeds.development.push(21), |seeds: &mut Seeds| seeds.reserve.push(21), |seeds: &mut Seeds| seeds.confirmation.push(21), |seeds: &mut Seeds| seeds.reserve.clear()] {
        let mut spoiled = study(); spoil(&mut spoiled.seeds); assert!(spoiled.validate().is_err());
    }
    let mut twice = study(); twice.measures.push(twice.measures[0].clone()); assert!(twice.validate().is_err());
    study().validate().unwrap();
}

/// Twelve changes the cheaper profile finds nothing in and one it likes. `hidden` helps under the reference.
fn screened(reference: &[&str]) -> Corpus {
    let dropped: Vec<String> = (0..12).map(|index| format!("quiet-{index:02}")).chain(["hidden".into()]).collect();
    let mut rows = Vec::new();
    for seed in SEEDS {
        for (profile, share) in [(REFERENCE, 1.0), (CANDIDATE, 0.8)] {
            rows.push(format!("{profile}\t{UNCHANGED}\t{seed}\t1000\t100\t1"));
            for change in dropped.iter().map(String::as_str).chain(["liked"]) {
                if profile == REFERENCE && !reference.contains(&change) { continue; }
                let gain = match change { "liked" => 30.0 * share, "hidden" if profile == REFERENCE => 20.0, _ => -5.0 };
                rows.push(format!("{profile}\t{change}\t{seed}\t{}\t100\t1", 1000.0 + gain));
            }
        }
    }
    let mut corpus = corpus(&rows);
    corpus.changes = dropped.into_iter().chain(["liked".into()]).collect();
    corpus
}

#[test]
fn a_draw_from_the_dropped_is_fixed_and_waits_for_its_reference_worlds() {
    let audit = screened(&[]).audit("levels", 0.2).unwrap();
    assert_eq!((audit.promising.as_slice(), audit.dropped, audit.drawn.len()), (["liked".to_owned()].as_slice(), 13, 3));
    assert!((audit.chance - 3.0 / 13.0).abs() < 1e-12);
    assert!(audit.outstanding == audit.drawn && audit.wrong.is_none() && audit.record.is_none());
    // What the reference has seen so far cannot move the draw.
    let drawn: Vec<_> = audit.drawn.iter().map(String::as_str).collect();
    let done = screened(&drawn).audit("levels", 0.2).unwrap();
    assert!(done.drawn == audit.drawn && done.outstanding.is_empty() && done.wrong.is_some());
    let partly = screened(&drawn[..2]).audit("levels", 0.2).unwrap();
    assert_eq!((partly.outstanding.as_slice(), partly.wrong), (&audit.drawn[2..], None));
    assert!(screened(&[]).audit("levels", 0.19).is_err());
    assert!(screened(&[]).audit("friends", 0.2).is_err());
}

#[test]
fn a_full_audit_finds_the_change_that_was_dropped_by_mistake() {
    let all: Vec<_> = (0..12).map(|index| format!("quiet-{index:02}")).chain(["hidden".into()]).collect();
    let audit = screened(&all.iter().map(String::as_str).collect::<Vec<_>>()).audit("levels", 1.0).unwrap();
    assert_eq!(audit.overturned, ["hidden"]);
    let (wrong, low, high) = audit.wrong.unwrap();
    assert!((wrong - 1.0 / 13.0).abs() < 1e-12 && low < wrong && wrong < high && low > 0.0);
    // A control that is missing on one side, or a world nobody declared, would move the effect without a word.
    let mut short = screened(&["hidden"]);
    short.changes.push("control-a".into());
    assert!(short.audit("levels", 1.0).unwrap_err().to_string().contains("has not all its accelerated worlds"));
    let mut strange = rows();
    strange.push("reference\tup\t1\t1040\t92\t1".into());
    assert!(corpus(&strange).audit("levels", 1.0).unwrap_err().to_string().contains("never declared"));
    // Under ten are always all drawn, and one without its cheaper worlds is not passed over.
    let small = corpus(&rows());
    assert_eq!(small.audit("levels", 0.2).unwrap().drawn, ["down", "drop", "fall", "sink"]);
    assert!(corpus(&rows()[..50]).audit("levels", 0.2).unwrap_err().to_string().contains("has not all its accelerated worlds"));
}
