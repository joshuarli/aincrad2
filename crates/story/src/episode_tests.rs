//! Episodes: optional and folded stages, folding matches into one episode, and the words a card is told in.

use std::collections::BTreeMap;
use a2_base::{SimTime, ids::EventId};
use crate::{tests::*, *};

fn role(name: &str, variable: &str, optional: bool, many: Option<u8>) -> RoleDef { RoleDef { name: name.into(), variable: variable.into(), optional, many } }

/// A thief seen taking from someone: the sightings after the first are one more of the same episode,
/// and earlier thefts by the same hand, if there were any within a fortnight, are its precedent.
fn theft(words: Option<EpisodeDef>) -> PatternDef {
    let mut habit = stage("habit", &["stole"], &[("thief", &["t"])], &[], &[]);
    habit.optional = true;
    habit.many = true;
    let taking = stage("taking", &["stole"], &[("thief", &["t"]), ("victim", &["v"]), ("amount", &["n"])], &[], &[(LinkKind::Within, "habit", 14 * DAY)]);
    let mut seen = stage("seen", &["seen"], &[("thief", &["t"]), ("witness", &["w"])], &[], &[(LinkKind::DirectlyBecause, "taking", 0)]);
    seen.many = true;
    seen.phase = Some(Phase::Complication);
    let mut pattern = pattern("theft-seen", vec![habit, taking, seen], &[]);
    pattern.roles = vec![role("thief", "t", false, None), role("victim", "v", false, None), role("witness", "w", false, Some(2))];
    pattern.identity = vec!["t".into()];
    pattern.episode_gap_minutes = Some(3 * DAY);
    pattern.episode = words;
    pattern
}

fn words() -> EpisodeDef {
    EpisodeDef {
        title: "{thief}'s theft from {victim}".into(),
        lead: "{thief} took {taking.amount} col from {victim} at {taking.place}, and {seen.people} saw it{?habit|, after {habit.count} earlier}.".into(),
        dek: Some("Seen {seen.count} times. {outcome}".into()),
        whys: vec![WhyDef { kind: WhyKind::Precedent, from: Some("habit".into()), text: "It was not the first time: {habit.count} earlier, the first on day {habit.first-day}.".into() }],
        outcomes: vec![OutcomeDef { when: OutcomeWhen::Stage("seen".into()), text: "The last sighting was on day {seen.last-day}.".into() }],
        why_gap: Some("Nothing recorded says why.".into()),
        ..EpisodeDef::default()
    }
}

fn stole(chronicle: &mut Chronicle<'_>, minute: u32, thief: u32, victim: u32, amount: i32) -> u32 {
    chronicle.add("stole", minute, vec![Some(person(thief)), Some(person(victim)), Some(Value::Number(amount))], &[])
}
fn saw(chronicle: &mut Chronicle<'_>, minute: u32, thief: u32, witness: u32, theft: u32) -> u32 {
    chronicle.add("seen", minute, vec![Some(person(thief)), Some(person(witness))], &[theft])
}

struct Events<'a>(&'a [Event]);
impl Record for Events<'_> { fn event(&self, id: EventId) -> Event { self.0[id.0 as usize].clone() } }

fn say(segs: &[Seg]) -> String {
    plain(segs, &|value| match value { Value::Entity(EntityId { domain: DomainId(0), id }) => format!("L{id}"), Value::Entity(entity) => format!("P{}", entity.id), other => format!("{other:?}") }, &|event| format!("<{}>", event.0), &|event| format!("<reasons {}>", event.0))
}

#[test]
fn sightings_of_one_thief_within_the_gap_are_one_episode_that_keeps_every_witness() {
    let program = Program::build(definition(vec![theft(None)])).unwrap();
    let mut chronicle = Chronicle { program: &program, events: Vec::new() };
    let early = stole(&mut chronicle, 0, 1, 2, 10);
    let taking = stole(&mut chronicle, DAY, 1, 3, 30);
    let first = saw(&mut chronicle, DAY + 5, 1, 4, taking);
    saw(&mut chronicle, DAY + 6, 1, 5, taking);
    saw(&mut chronicle, DAY + 7, 1, 6, taking);
    // The same thief seen again two days later, inside the gap: one episode.
    let again = stole(&mut chronicle, 3 * DAY, 1, 2, 40);
    let last = saw(&mut chronicle, 3 * DAY + 5, 1, 4, again);
    // And again a fortnight on, which is another.
    let later = stole(&mut chronicle, 20 * DAY, 1, 2, 50);
    let second = saw(&mut chronicle, 20 * DAY + 5, 1, 7, later);
    // Someone else's theft is its own.
    let other = stole(&mut chronicle, DAY, 8, 3, 5);
    saw(&mut chronicle, DAY + 2, 8, 4, other);
    chronicle.events.sort_by_key(|event| (event.time, event.id));
    let matches = recognise(&program, &chronicle.events).unwrap();
    let thief_one: Vec<_> = matches.iter().filter(|matched| matched.cast == [person(1)]).collect();
    assert_eq!(thief_one.len(), 2, "{matches:#?}");
    assert_eq!(matches.len(), 3);
    assert_eq!(thief_one[0].completed, EventId(first));
    assert_eq!(thief_one[1].completed, EventId(second));
    let seen = thief_one[0].folds.iter().find(|fold| fold.stage == 2).unwrap();
    assert_eq!(seen.entries.iter().map(|(event, _)| event.0).collect::<Vec<_>>(), [first, first + 1, first + 2, last].map(|id| chronicle.events.iter().find(|event| event.id.0 == id).unwrap().id.0));
    assert_eq!(thief_one[0].stage_events[0], Some(EventId(early)), "the earlier theft is found as the optional setup");
    assert_eq!(thief_one[1].stage_events[0], None, "the earlier thefts were more than a fortnight before");
    assert!(thief_one[1].folds.iter().all(|fold| fold.stage != 0));
    assert!(matches.iter().all(|matched| !matched.repeat));
}

#[test]
fn an_event_folded_into_an_episode_is_reported_as_part_of_it() {
    let program = Program::build(definition(vec![theft(None)])).unwrap();
    let mut chronicle = Chronicle { program: &program, events: Vec::new() };
    let taking = stole(&mut chronicle, DAY, 1, 3, 30);
    saw(&mut chronicle, DAY + 5, 1, 4, taking);
    let folded = saw(&mut chronicle, DAY + 6, 1, 5, taking);
    assert_eq!(chronicle.stopped("theft-seen", folded), "episode");
}

#[test]
fn a_card_is_told_from_the_match_as_of_a_moment() {
    let program = Program::build(definition(vec![theft(Some(words()))])).unwrap();
    let mut chronicle = Chronicle { program: &program, events: Vec::new() };
    stole(&mut chronicle, 0, 1, 2, 10);
    let taking = stole(&mut chronicle, DAY, 1, 3, 30);
    saw(&mut chronicle, DAY + 5, 1, 4, taking);
    saw(&mut chronicle, DAY + 6, 1, 5, taking);
    saw(&mut chronicle, DAY + 7, 1, 6, taking);
    let again = stole(&mut chronicle, 3 * DAY, 1, 2, 40);
    saw(&mut chronicle, 3 * DAY + 5, 1, 4, again);
    let matches = recognise(&program, &chronicle.events).unwrap();
    assert_eq!(matches.len(), 1);
    let record = Events(&chronicle.events);
    let told = |visible: u32| Facts { program: &program, pattern: 0, matched: &matches[0], record: &record, visible, as_of: SimTime(3 * DAY) }.card();

    let card = told(chronicle.events.len() as u32);
    assert_eq!(say(&card.title), "P1's theft from P3");
    assert_eq!(say(&card.lead), "P1 took 30 col from P3 at L0, and P4, P5 and one more saw it, after one earlier.");
    assert_eq!(say(card.dek.as_deref().unwrap()), "Seen four times. The last sighting was on day 3.");
    assert_eq!(card.whys.len(), 1);
    assert_eq!(say(&card.whys[0].segs), "It was not the first time: one earlier, the first on day 0.");
    assert_eq!(card.phases, [Phase::Complication]);

    // Told on the day of the first sighting, the later ones had not happened: the card is the card of that day.
    let early = told(taking + 2);
    assert_eq!(say(early.dek.as_deref().unwrap()), "Seen one times. The last sighting was on day 1.");
}

#[test]
fn a_reason_from_a_stage_is_not_told_when_that_stage_was_not_found() {
    let program = Program::build(definition(vec![theft(Some(words()))])).unwrap();
    let mut chronicle = Chronicle { program: &program, events: Vec::new() };
    // The earlier theft was by someone else, so there is no precedent between these people.
    stole(&mut chronicle, 0, 9, 2, 10);
    let taking = stole(&mut chronicle, DAY, 1, 3, 30);
    saw(&mut chronicle, DAY + 5, 1, 4, taking);
    saw(&mut chronicle, DAY + 6, 1, 5, taking);
    let matches = recognise(&program, &chronicle.events).unwrap();
    let record = Events(&chronicle.events);
    let card = Facts { program: &program, pattern: 0, matched: &matches[0], record: &record, visible: chronicle.events.len() as u32, as_of: SimTime(DAY) }.card();
    assert!(card.whys.is_empty());
    assert_eq!(say(&card.lead), "P1 took 30 col from P3 at L0, and P4 and P5 saw it.");
}

fn refused(words: EpisodeDef, roles: &[RoleDef]) -> String {
    let mut pattern = theft(Some(words));
    if !roles.is_empty() { pattern.roles = roles.to_vec(); }
    Program::build(definition(vec![pattern])).unwrap_err().0
}

#[test]
fn a_flat_episode_does_not_build() {
    // A lead that names one person and nothing else.
    let mut flat = words();
    flat.lead = "{thief} stole something.".into();
    assert!(refused(flat, &[]).contains("lead names 1"), "one person is no story");
    // A role nobody tells.
    let mut silent = words();
    silent.lead = "{thief} took {taking.amount} col at {taking.place}, and {seen.people} saw it.".into();
    silent.title = "{thief}'s theft".into();
    silent.dek = None;
    silent.outcomes.clear();
    assert!(refused(silent, &[]).contains("role `victim` is never told"));
    // A cause nobody recorded.
    let mut hearsay = words();
    hearsay.whys[0].text = "It happened again because of the earlier {habit.count}.".into();
    assert!(refused(hearsay, &[]).contains("causal word"));
    // The same word is allowed where a stage cites its cause, but never in a precedent.
    let mut cited = words();
    cited.beats.push(BeatDef { stage: "seen".into(), text: "{seen.people} saw it, and it was seen because it was done in the open.".into() });
    Program::build(definition(vec![theft(Some(cited))])).unwrap();
    // Something that may be absent, told as if it were not.
    let mut absent = words();
    absent.lead = "{thief} took {taking.amount} col from {victim} at {taking.place}, and {seen.people} saw it after {habit.count} earlier.".into();
    assert!(refused(absent, &[]).contains("may be absent"));
    // A dek that ends in an ending nobody keeps for a stage every match has.
    let mut open = words();
    open.outcomes.clear();
    assert!(refused(open, &[]).contains("{outcome}"));
    // No reason and no admission of the gap.
    let mut unexplained = words();
    unexplained.whys.clear();
    unexplained.why_gap = None;
    assert!(refused(unexplained, &[]).contains("why-gap"));
}

#[test]
fn a_lead_that_is_only_good_when_its_optional_stages_are_found_does_not_build() {
    // With the earlier thefts found this lead names a thief, a victim and a place; in a world with none it names the thief alone.
    let mut only_with_a_habit = words();
    only_with_a_habit.lead = "{thief}{?habit| took {taking.amount} col from {victim} at {taking.place}} and was seen.".into();
    let error = refused(only_with_a_habit, &[]);
    assert!(error.contains("lead names 1"), "{error}");
}

#[test]
fn a_fold_counts_in_the_noun_that_agrees_with_it() {
    let program = Program::build(definition(vec![theft(Some(EpisodeDef { dek: Some("{#seen.count sighting|sightings}.".into()), ..words() }))])).unwrap();
    let mut chronicle = Chronicle { program: &program, events: Vec::new() };
    let taking = stole(&mut chronicle, DAY, 1, 3, 30);
    saw(&mut chronicle, DAY + 5, 1, 4, taking);
    let one = recognise(&program, &chronicle.events).unwrap();
    saw(&mut chronicle, DAY + 6, 1, 5, taking);
    let two = recognise(&program, &chronicle.events).unwrap();
    let record = Events(&chronicle.events);
    let told = |matched: &StoryMatch| say(Facts { program: &program, pattern: 0, matched, record: &record, visible: chronicle.events.len() as u32, as_of: SimTime(DAY) }.card().dek.as_deref().unwrap());
    assert_eq!(told(&one[0]), "one sighting.");
    assert_eq!(told(&two[0]), "two sightings.");
}

#[test]
fn the_events_an_episode_folds_in_are_part_of_what_it_rests_on_and_a_stage_that_was_absent_leaves_no_gap_in_its_days() {
    let program = Program::build(definition(vec![theft(None)])).unwrap();
    let mut chronicle = Chronicle { program: &program, events: Vec::new() };
    let taking = stole(&mut chronicle, DAY, 1, 3, 30);
    let first = saw(&mut chronicle, DAY + 5, 1, 4, taking);
    let second = saw(&mut chronicle, DAY + 6, 1, 5, taking);
    let matches = recognise(&program, &chronicle.events).unwrap();
    assert_eq!(matches[0].evidence, [EventId(taking), EventId(first), EventId(second)]);
    // The stage before the taking found nothing; the taking is still the second stage of the match.
    assert_eq!(matches[0].stage_events, [None, Some(EventId(taking)), Some(EventId(first))]);
}

#[test]
fn episodes_need_their_parts_named_and_a_gap() {
    let mut no_gap = theft(None);
    no_gap.episode_gap_minutes = None;
    assert!(Program::build(definition(vec![no_gap])).unwrap_err().0.contains("episode gap"));
    let mut no_roles = theft(None);
    no_roles.roles.clear();
    no_roles.cast = vec![CastDef { variable: "t".into(), as_domain: None }];
    assert!(Program::build(definition(vec![no_roles])).unwrap_err().0.contains("role"));
    let mut optional_core = theft(None);
    optional_core.stages[2].optional = true;
    assert!(Program::build(definition(vec![optional_core])).unwrap_err().0.contains("cannot be optional"));
    // A roster is bound by one folded stage and nothing else.
    let mut tied = theft(None);
    tied.stages[1].binds.push(BindDef { field: "victim".into(), variables: vec!["w".into()] });
    tied.stages[1].binds.remove(1);
    assert!(Program::build(definition(vec![tied])).is_err());
}

#[test]
fn nothing_after_a_stage_that_may_be_absent_depends_on_it() {
    let mut pattern = theft(None);
    // The victim is found only through the optional habit: without it nothing could be looked up.
    pattern.stages[0].binds.push(BindDef { field: "victim".into(), variables: vec!["u".into()] });
    pattern.stages[1].filters.push("ne(u, v)".into());
    let error = Program::build(definition(vec![pattern])).unwrap_err().0;
    assert!(error.contains("optional or folded"), "{error}");
    let _: BTreeMap<String, Value> = BTreeMap::new();
}
