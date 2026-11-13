//! The constructs of the pattern language, each on a chronicle small enough to read.
//! The shipped storylets are checked by their own fixtures when the story pack compiles;
//! these cover what a pattern may be written with beyond what those use.

use std::collections::BTreeMap;
use a2_base::{SimTime, ids::EventId};
use crate::*;

pub(crate) const DAY: u32 = 1440;
pub(crate) const PERSON: u16 = 1;

fn id(domain: &str) -> ValueType { ValueType::Id(domain.into()) }
fn schema(kind: &str, caused: bool, fields: &[(&str, ValueType, bool)]) -> SchemaDef {
    SchemaDef { kind: kind.into(), caused, fields: fields.iter().map(|(name, value_type, optional)| FieldDef { name: (*name).into(), value_type: value_type.clone(), optional: *optional }).collect() }
}
pub(crate) fn definition(patterns: Vec<PatternDef>) -> ProgramDef {
    ProgramDef {
        domains: ["location", "person", "fact", "career", "company"].map(String::from).to_vec(),
        constants: vec![ConstantDef { domain: "career".into(), name: "smith".into(), id: 0 }, ConstantDef { domain: "fact".into(), name: "water-here".into(), id: 7 }],
        tables: vec![TableDef { name: "hidden".into(), values: vec![place(9)] }],
        schemas: vec![
            schema("joined", true, &[("member", id("person"), false), ("company", id("company"), false)]),
            schema("left", true, &[("member", id("person"), false), ("company", id("company"), false)]),
            schema("trade", true, &[("who", id("person"), false), ("career", id("career"), false)]),
            schema("quarrel", false, &[("who", id("person"), false)]),
            schema("learned", false, &[("learner", id("person"), false), ("teller", id("person"), true), ("what", ValueType::Fact, false), ("hops", ValueType::Number, false)]),
            schema("fished", false, &[("angler", id("person"), false), ("water", id("location"), false)]),
            schema("hunt", false, &[("members", ValueType::Group { domain: "person".into(), max: 6 }, false)]),
            schema("stole", true, &[("thief", id("person"), false), ("victim", id("person"), true), ("amount", ValueType::Number, false)]),
            schema("seen", true, &[("thief", id("person"), false), ("witness", id("person"), false)]),
            schema("accused", true, &[("accuser", id("person"), false), ("accused", id("person"), false)]),
        ],
        patterns,
        glue: Glue {
            same_day: "the same day".into(), one_day: "a day".into(), days: "{n} days".into(), day_after: "the day after".into(), days_after: "{n} days after".into(),
            more: "and {n} more".into(), separator: ", ".into(), last_separator: " and ".into(),
            day_parts: vec![(0, "in the small hours".into()), (5, "at dawn".into()), (8, "in the morning".into()), (12, "at midday".into()), (14, "in the afternoon".into()), (17, "at dusk".into()), (20, "at night".into())],
            also_this_stretch: String::new(),
        },
    }
}
pub(crate) fn stage(name: &str, kinds: &[&str], binds: &[(&str, &[&str])], filters: &[&str], links: &[(LinkKind, &str, u32)]) -> StageDef {
    StageDef { name: name.into(), kinds: kinds.iter().map(|kind| (*kind).into()).collect(), binds: binds.iter().map(|(field, variables)| BindDef { field: (*field).into(), variables: variables.iter().map(|variable| (*variable).into()).collect(), whole: false }).collect(),
        filters: filters.iter().map(|filter| (*filter).into()).collect(), links: links.iter().map(|(kind, stage, minutes)| LinkDef { kind: *kind, stage: (*stage).into(), minutes: *minutes }).collect(), ..StageDef::default() }
}
pub(crate) fn pattern(name: &str, stages: Vec<StageDef>, cast: &[&str]) -> PatternDef {
    PatternDef { name: name.into(), stages, unless: Vec::new(), tally: None, cast: cast.iter().map(|variable| CastDef { variable: (*variable).into(), as_domain: None }).collect(), weight: 500, ..PatternDef::default() }
}
pub(crate) fn person(id: u32) -> Value { Value::Entity(EntityId { domain: DomainId(PERSON), id }) }
pub(crate) fn place(id: u32) -> Value { Value::Entity(EntityId { domain: DomainId(0), id }) }
pub(crate) fn of(domain: u16, id: u32) -> Value { Value::Entity(EntityId { domain: DomainId(domain), id }) }

/// A chronicle under construction: each event takes the next id, in the order given.
pub(crate) struct Chronicle<'a> { pub(crate) program: &'a Program, pub(crate) events: Vec<Event> }
impl Chronicle<'_> {
    pub(crate) fn add(&mut self, kind: &str, minute: u32, values: Vec<Option<Value>>, causes: &[u32]) -> u32 {
        let id = self.events.len() as u32;
        self.events.push(Event { id: EventId(id), time: SimTime(minute), kind: self.program.kind_id(kind).unwrap(), place: EntityId { domain: DomainId(0), id: 0 }, values, causes: causes.iter().copied().map(EventId).collect() });
        id
    }
    pub(crate) fn completed(&self) -> Vec<(u32, Vec<Value>)> { recognise(self.program, &self.events).unwrap().into_iter().map(|matched| (matched.completed.0, matched.cast)).collect() }
    pub(crate) fn stopped(&self, name: &str, event: u32) -> String { self.program.why_not(name, &self.events, &BTreeMap::new()).unwrap().into_iter().find(|answer| answer.event == EventId(event)).unwrap().stopped_at.unwrap() }
}

#[test]
fn a_filter_is_decided_when_what_it_reads_is_bound_and_state_is_read_through_its_events() {
    // A working smith left one company and joined another within a day.
    let mut poached = pattern("poached", vec![
        stage("trade", &["trade"], &[("who", &["p"])], &["eq(career, career:smith)"], &[]),
        stage("leaving", &["left"], &[("member", &["p"]), ("company", &["g"])], &[], &[]),
        stage("joining", &["joined"], &[("member", &["p"]), ("company", &["h"])], &["ne(h, g)"], &[(LinkKind::Within, "leaving", DAY)]),
    ], &["p", "g", "h"]);
    poached.unless.push(NegativeDef { stage: stage("retrained", &["trade"], &[("who", &["p"])], &[], &[]), between: ["trade".into(), "leaving".into()] });
    let program = Program::build(definition(vec![poached])).unwrap();
    let mut chronicle = Chronicle { program: &program, events: Vec::new() };
    let company = |id| Some(of(4, id));
    chronicle.add("trade", 0, vec![Some(person(1)), Some(of(3, 0))], &[]);
    chronicle.add("left", DAY, vec![Some(person(1)), company(1)], &[]);
    let back = chronicle.add("joined", DAY + 10, vec![Some(person(1)), company(1)], &[]);
    let poached = chronicle.add("joined", DAY + 20, vec![Some(person(1)), company(2)], &[]);
    // Someone who took up another trade before leaving is no smith to poach.
    chronicle.add("trade", 0, vec![Some(person(2)), Some(of(3, 0))], &[]);
    chronicle.add("trade", 3 * DAY, vec![Some(person(2)), Some(of(3, 1))], &[]);
    chronicle.add("left", 4 * DAY, vec![Some(person(2)), company(1)], &[]);
    let retrained = chronicle.add("joined", 4 * DAY + 5, vec![Some(person(2)), company(2)], &[]);
    chronicle.add("left", 6 * DAY, vec![Some(person(1)), company(2)], &[]);
    let late = chronicle.add("joined", 8 * DAY, vec![Some(person(1)), company(3)], &[]);
    chronicle.events.sort_by_key(|event| (event.time, event.id));
    assert_eq!(chronicle.completed(), [(poached, vec![person(1), of(4, 1), of(4, 2)])]);
    // The filter of the last stage reads `g`, which only the stage before it binds.
    assert_eq!(chronicle.stopped("poached", back), "joining");
    assert_eq!(chronicle.stopped("poached", retrained), "unless retrained");
    assert_eq!(chronicle.stopped("poached", late), "leaving");
}

#[test]
fn a_tally_under_a_span_counts_what_lies_within_it_and_a_stage_of_no_kind_is_any_cause() {
    // Three members left one company within a week, each citing the same event.
    let mut schism = pattern("schism", vec![
        stage("grievance", &[], &[("event", &["why"])], &[], &[]),
        stage("leaving", &["left"], &[("member", &["m"]), ("company", &["g"])], &[], &[(LinkKind::DirectlyBecause, "grievance", 0)]),
    ], &["g", "why"]);
    schism.tally = Some(TallyDef { per: vec!["g".into(), "why".into()], distinct: Some("m".into()), at_least: 3, span_minutes: Some(7 * DAY) });
    let program = Program::build(definition(vec![schism])).unwrap();
    let mut chronicle = Chronicle { program: &program, events: Vec::new() };
    let quarrel = chronicle.add("quarrel", 0, vec![Some(person(9))], &[]);
    let left = |chronicle: &mut Chronicle, member, day: u32, cause: &[u32]| chronicle.add("left", day * DAY, vec![Some(person(member)), Some(of(4, 1))], cause);
    left(&mut chronicle, 1, 1, &[quarrel]);
    left(&mut chronicle, 2, 2, &[quarrel]);
    left(&mut chronicle, 2, 3, &[quarrel]);
    let stale = left(&mut chronicle, 3, 9, &[quarrel]);
    left(&mut chronicle, 4, 10, &[]);
    let third = left(&mut chronicle, 5, 10, &[quarrel]);
    // The first leaving is more than a week before the fourth; the second member's later one is not.
    assert_eq!(chronicle.stopped("schism", stale), "tally");
    assert_eq!(chronicle.completed(), [(third, vec![of(4, 1), Value::Event(EventId(quarrel))])]);
    let matched = &recognise(&program, &chronicle.events).unwrap()[0];
    assert_eq!(matched.evidence, [3, stale, third].map(EventId), "each member's latest leaving inside the span is what is counted");
}

#[test]
fn a_fact_is_bound_whole_and_by_its_parts_and_a_stage_is_found_by_whichever_is_known() {
    // Found a hidden water, fished it three times, and told nobody.
    let mut secret = pattern("secret", vec![
        stage("found", &["learned"], &[("learner", &["p"]), ("what", &["f"])], &["eq(f-kind, fact:water-here)", "hidden(f-first)", "eq(hops, 0)"], &[]),
        stage("cast", &["fished"], &[("angler", &["p"]), ("water", &["f-first"])], &[], &[]),
    ], &["p"]);
    secret.unless.push(NegativeDef { stage: stage("told", &["learned"], &[("teller", &["p"]), ("what", &["f"])], &[], &[]), between: ["found".into(), "cast".into()] });
    secret.tally = Some(TallyDef { per: vec!["p".into(), "f-first".into()], distinct: None, at_least: 3, span_minutes: None });
    let program = Program::build(definition(vec![secret])).unwrap();
    assert!(program.explain("secret").unwrap().contains("events with learner = p"), "{}", program.explain("secret").unwrap());
    let water = |at| Some(Value::Fact(vec![of(2, 7), place(at)]));
    let mut chronicle = Chronicle { program: &program, events: Vec::new() };
    for angler in [1, 2] { chronicle.add("learned", 0, vec![Some(person(angler)), None, water(9), Some(Value::Number(0))], &[]); }
    chronicle.add("learned", 1, vec![Some(person(3)), None, water(4), Some(Value::Number(0))], &[]);
    let mut last = BTreeMap::new();
    for cast in 0..3 {
        for (angler, at) in [(1, 9), (2, 9), (3, 4)] { last.insert(angler, chronicle.add("fished", 10 + cast * 10, vec![Some(person(angler)), Some(place(at))], &[])); }
        // After their second cast the second angler tells someone, and it is a secret no longer.
        if cast == 1 { chronicle.add("learned", 25, vec![Some(person(8)), Some(person(2)), water(9), Some(Value::Number(1))], &[]); }
    }
    assert_eq!(chronicle.completed(), [(last[&1], vec![person(1)])]);
    assert_eq!(chronicle.stopped("secret", last[&2]), "unless told");
    assert_eq!(chronicle.stopped("secret", last[&3]), "found", "a water anyone can see is no secret");
}

#[test]
fn because_follows_recorded_causes_eight_links_back_and_no_further() {
    let turned = pattern("turned", vec![
        stage("quarrel", &["quarrel"], &[("who", &["q"])], &[], &[]),
        stage("change", &["trade"], &[("who", &["p"])], &[], &[(LinkKind::Because, "quarrel", 0)]),
    ], &["p", "q"]);
    let program = Program::build(definition(vec![turned])).unwrap();
    for links in [8, 9] {
        let mut chronicle = Chronicle { program: &program, events: Vec::new() };
        let mut cause = chronicle.add("quarrel", 0, vec![Some(person(1))], &[]);
        for link in 1..links { cause = chronicle.add("left", link, vec![Some(person(2)), Some(of(4, 1))], &[cause]); }
        let change = chronicle.add("trade", 100, vec![Some(person(2)), Some(of(3, 0))], &[cause]);
        if links == 8 { assert_eq!(chronicle.completed(), [(change, vec![person(2), person(1)])]); }
        else { assert!(chronicle.completed().is_empty()); assert_eq!(chronicle.stopped("turned", change), "quarrel"); }
    }
}

#[test]
fn a_group_binds_distinct_members_as_one_cast_and_a_repeat_is_marked_and_kept() {
    let mut pair = pattern("pair", vec![stage("hunt", &["hunt"], &[("members", &["x", "y"])], &[], &[])], &["x", "y"]);
    pair.cooldown_minutes = DAY;
    let program = Program::build(definition(vec![pair])).unwrap();
    let members = |ids: &[u32]| vec![Some(Value::Group(ids.iter().map(|id| EntityId { domain: DomainId(PERSON), id: *id }).collect()))];
    let mut chronicle = Chronicle { program: &program, events: Vec::new() };
    chronicle.add("hunt", 0, members(&[1, 2, 3]), &[]);
    chronicle.add("hunt", 60, members(&[1, 2]), &[]);
    chronicle.add("hunt", 2 * DAY, members(&[1, 2]), &[]);
    let matches = recognise(&program, &chronicle.events).unwrap();
    assert_eq!(matches.iter().map(|matched| (matched.completed.0, matched.cast.clone(), matched.repeat)).collect::<Vec<_>>(), [
        (0, vec![person(1), person(2)], false), (0, vec![person(1), person(3)], false), (0, vec![person(2), person(3)], false),
        (1, vec![person(1), person(2)], true), (2, vec![person(1), person(2)], false),
    ]);
}

#[test]
fn a_single_group_binding_preserves_every_member_past_the_combinatorial_budget() {
    let binding=pattern("participant",vec![stage("hunt",&["hunt"],&[("members",&["who"])],&[],&[])],&["who"]);
    let mut def=definition(vec![binding]);
    let max=u16::MAX-1;
    def.schemas[6].fields[0].value_type=ValueType::Group {domain:"person".into(),max};
    let program=Program::build(def).unwrap();
    let members=(0..u32::from(max)).map(|id|EntityId {domain:DomainId(PERSON),id}).collect();
    let mut chronicle=Chronicle {program:&program,events:Vec::new()};
    chronicle.add("hunt",0,vec![Some(Value::Group(members))],&[]);
    let matches=recognise(&program,&chronicle.events).unwrap();
    assert_eq!(matches.len(),usize::from(max));
    assert_eq!(matches.iter().map(|matched|matched.cast.clone()).collect::<Vec<_>>(),(0..u32::from(max)).map(|id|vec![person(id)]).collect::<Vec<_>>());
}

#[test]
fn a_pattern_with_no_bounded_plan_or_ill_typed_parts_is_refused_naming_what_is_wrong() {
    let refused = |pattern: PatternDef| Program::build(definition(vec![pattern])).unwrap_err().0;
    let unbound = refused(pattern("p", vec![stage("before", &["quarrel"], &[("who", &["q"])], &[], &[]), stage("after", &["trade"], &[("who", &["p"])], &[], &[])], &["p"]));
    assert!(unbound.contains("stage `before` cannot be found") && unbound.contains("unbound: q"), "{unbound}");
    // Three of six is twenty casts; three of forty-eight is too many to try for every event.
    let mut wide = definition(vec![pattern("p", vec![stage("hunt", &["hunt"], &[("members", &["a", "b", "c"])], &[], &[])], &["a"])]);
    wide.schemas[6].fields[0].value_type = ValueType::Group { domain: "person".into(), max: 48 };
    assert!(Program::build(wide).unwrap_err().0.contains("17296 choices"));
    let mut outside = pattern("p", vec![stage("change", &["trade"], &[("who", &["p"]), ("career", &["k"])], &[], &[])], &["k"]);
    outside.tally = Some(TallyDef { per: vec!["p".into()], distinct: None, at_least: 2, span_minutes: None });
    assert!(refused(outside).contains("cast `k` is not part of the tally's key"));
    let typed = refused(pattern("p", vec![stage("change", &["trade"], &[("who", &["p"])], &["eq(career, p)"], &[])], &["p"]));
    assert!(typed.contains("compares values of different types"), "{typed}");
    let misspelt = refused(pattern("p", vec![stage("change", &["trade"], &[("who", &["p"])], &["eq(career, career:smyth)"], &[])], &["p"]));
    assert!(misspelt.contains("`career:smyth` names nothing in the pack"), "{misspelt}");
    let uncaused = refused(pattern("p", vec![stage("a", &["trade"], &[("who", &["p"])], &[], &[]), stage("b", &["quarrel"], &[("who", &["p"])], &[], &[(LinkKind::Because, "a", 0)])], &["p"]));
    assert!(uncaused.contains("chronicle kind `quarrel` records none"), "{uncaused}");
    let any = refused(pattern("p", vec![stage("anything", &[], &[("event", &["e"])], &[], &[])], &["e"]));
    assert!(any.contains("needs a kind"), "{any}");
    let mut worded = pattern("p", vec![stage("change", &["trade"], &[("who", &["p"])], &[], &[])], &["p"]);
    worded.told.push(ToldDef { of: vec!["p".into()], text: "Took up {career}.".into(), many: None });
    assert!(refused(worded).contains("unknown token `{career}`"));
}

#[test]
fn a_chronicle_that_breaks_its_schemas_or_its_order_is_refused() {
    let program = Program::build(definition(Vec::new())).unwrap();
    let refused = |build: &dyn Fn(&mut Chronicle)| { let mut chronicle = Chronicle { program: &program, events: Vec::new() }; build(&mut chronicle); recognise(&program, &chronicle.events).unwrap_err().0 };
    assert!(refused(&|chronicle| { chronicle.add("quarrel", 0, vec![None], &[]); }).contains("lacks `who`"));
    assert!(refused(&|chronicle| { chronicle.add("quarrel", 0, vec![Some(place(1))], &[]); }).contains("wrong type"));
    assert!(refused(&|chronicle| { chronicle.add("quarrel", 5, vec![Some(person(1))], &[]); chronicle.add("quarrel", 4, vec![Some(person(1))], &[]); }).contains("not in chronicle order"));
    assert!(refused(&|chronicle| { chronicle.add("quarrel", 0, vec![Some(person(1))], &[0]); }).contains("declares none"));
    assert!(refused(&|chronicle| { chronicle.add("left", 0, vec![Some(person(1)), Some(of(4, 1))], &[0]); }).contains("not an earlier event"));
}

#[test]
fn owned_event_source_matches_slices_and_checks_in_order() {
    use std::{borrow::Cow, cell::RefCell};
    struct Owned<'a> { events: &'a [Event], calls: RefCell<Vec<usize>> }
    impl EventSource for Owned<'_> {
        fn len(&self) -> usize { self.events.len() }
        fn event(&self, ordinal: usize) -> Cow<'_, Event> {
            self.calls.borrow_mut().push(ordinal);
            Cow::Owned(self.events[ordinal].clone())
        }
    }
    let mut causal = pattern("causal", vec![
        stage("quarrel", &["quarrel"], &[("who", &["q"])], &[], &[]),
        stage("change", &["trade"], &[("who", &["p"])], &[], &[(LinkKind::Because, "quarrel", 0)]),
    ], &["p", "q"]);
    causal.cooldown_minutes = DAY;
    let program = Program::build(definition(vec![causal])).unwrap();
    let mut chronicle = Chronicle { program: &program, events: Vec::new() };
    chronicle.add("quarrel", 0, vec![Some(person(1))], &[]);
    chronicle.add("left", 1, vec![Some(person(2)), Some(of(4, 1))], &[0]);
    chronicle.add("trade", 2, vec![Some(person(2)), Some(of(3, 0))], &[1]);
    chronicle.add("trade", 3, vec![Some(person(2)), Some(of(3, 0))], &[1]);
    let source = Owned { events: &chronicle.events, calls: RefCell::new(Vec::new()) };
    let expected = recognise(&program, &chronicle.events).unwrap();
    assert_eq!(expected.len(), 2);
    assert_eq!(expected[0].evidence, [EventId(0), EventId(2)]);
    assert!(expected[1].repeat);
    assert_eq!(recognise_source(&program, &source).unwrap(), expected);
    let calls = source.calls.borrow();
    assert_eq!(&calls[..chronicle.events.len()], &[0, 1, 2, 3]);
    assert!(calls.len() > chronicle.events.len());
    drop(calls);

    for mutate in 0..4 {
        let mut invalid = chronicle.events.clone();
        match mutate {
            0 => invalid[1].causes = vec![EventId(2)],
            1 => invalid[1].values[0] = None,
            2 => invalid[1].time = SimTime(0),
            _ => invalid[0].causes = vec![EventId(0)],
        }
        if mutate == 2 { invalid[1].id = invalid[0].id; }
        let source = Owned { events: &invalid, calls: RefCell::new(Vec::new()) };
        assert_eq!(recognise_source(&program, &source), recognise(&program, &invalid));
        assert!(source.calls.borrow().len() < invalid.len());
    }

    let empty_program = Program::build(definition(vec![])).unwrap();
    let source = Owned { events: &chronicle.events, calls: RefCell::new(Vec::new()) };
    assert_eq!(recognise_source(&empty_program, &source).unwrap(), Vec::new());
    assert_eq!(*source.calls.borrow(), [0, 1, 2, 3]);
}

#[test]
fn cross_segment_link_checks_use_bounded_source_reads() {
    use std::{borrow::Cow, cell::{Cell, RefCell}};
    struct Segmented<'a> { events: &'a [Event], calls: Cell<usize>, opened: Cell<Option<usize>>, switches: Cell<usize>, ordinals: RefCell<Vec<usize>> }
    impl EventSource for Segmented<'_> {
        fn len(&self) -> usize { self.events.len() }
        fn event(&self, ordinal: usize) -> Cow<'_, Event> {
            self.calls.set(self.calls.get() + 1);
            let segment = ordinal / 64;
            if self.opened.replace(Some(segment)) != Some(segment) { self.switches.set(self.switches.get() + 1); }
            self.ordinals.borrow_mut().push(ordinal);
            Cow::Owned(self.events[ordinal].clone())
        }
    }
    let program = Program::build(definition(vec![pattern("return", vec![
        stage("leaving", &["left"], &[("member", &["p"])], &[], &[]),
        stage("joining", &["joined"], &[("member", &["p"])], &[], &[(LinkKind::Within, "leaving", 0)]),
    ], &["p"] )])).unwrap();
    let mut chronicle = Chronicle { program: &program, events: Vec::new() };
    for _ in 0..64 { chronicle.add("left", 0, vec![Some(person(1)), Some(of(4, 1))], &[]); }
    chronicle.add("joined", 0, vec![Some(person(1)), Some(of(4, 1))], &[]);
    for _ in 0..64 { chronicle.add("joined", 1, vec![Some(person(1)), Some(of(4, 1))], &[]); }
    let source = Segmented { events: &chronicle.events, calls: Cell::new(0), opened: Cell::new(None), switches: Cell::new(0), ordinals: RefCell::new(Vec::new()) };
    let expected = recognise(&program, &chronicle.events).unwrap();
    assert_eq!(expected, [StoryMatch { pattern: 0, cast: vec![person(1)], values: vec![Some(person(1))], completed: EventId(64),
        evidence: vec![EventId(63), EventId(64)], repeat: false, stage_events: vec![Some(EventId(63)), Some(EventId(64))], folds: vec![] }]);
    assert_eq!(recognise_source(&program, &source).unwrap(), expected);
    assert_eq!(&source.ordinals.borrow()[..chronicle.events.len()], (0..chronicle.events.len()).collect::<Vec<_>>());
    eprintln!("{} calls, {} segment switches", source.calls.get(), source.switches.get());
    assert!(source.calls.get() <= 2 * chronicle.events.len() + 1, "{} calls, {} segment switches", source.calls.get(), source.switches.get());
    assert!(source.switches.get() <= 7, "{} segment switches", source.switches.get());
}

#[test]
fn field_only_source_preserves_matches_and_validates_full_events_first() {
    use std::{borrow::Cow, cell::RefCell};
    struct Counted<'a> { events: &'a [Event], full: RefCell<Vec<usize>>, fields: RefCell<Vec<usize>>, optimized: bool }
    impl EventSource for Counted<'_> {
        fn len(&self) -> usize { self.events.len() }
        fn event(&self, ordinal: usize) -> Cow<'_, Event> {
            self.full.borrow_mut().push(ordinal);
            Cow::Owned(self.events[ordinal].clone())
        }
        fn event_fields(&self, ordinal: usize) -> Cow<'_, Event> {
            if !self.optimized { return self.event(ordinal); }
            self.fields.borrow_mut().push(ordinal);
            let mut event = self.events[ordinal].clone();
            event.causes.clear();
            Cow::Owned(event)
        }
    }
    let causal = pattern("causal", vec![
        stage("quarrel", &["quarrel"], &[("who", &["q"])], &[], &[]),
        stage("change", &["trade"], &[("who", &["p"])], &["eq(career, career:smith)"], &[(LinkKind::Because, "quarrel", 0)]),
    ], &["p", "q"]);
    let mut returner = pattern("return", vec![
        stage("leaving", &["left"], &[("member", &["p"]), ("company", &["g"])], &[], &[]),
        stage("joining", &["joined"], &[("member", &["p"]), ("company", &["g"])], &[], &[]),
    ], &["p", "g"]);
    returner.unless.push(NegativeDef { stage: stage("retrained", &["trade"], &[("who", &["p"])], &["eq(career, career:smith)"], &[]), between: ["leaving".into(), "joining".into()] });
    let program = Program::build(definition(vec![causal, returner])).unwrap();
    let mut chronicle = Chronicle { program: &program, events: Vec::new() };
    chronicle.add("quarrel", 0, vec![Some(person(9))], &[]);
    chronicle.add("left", 1, vec![Some(person(1)), Some(of(4, 1))], &[0]);
    chronicle.add("left", 2, vec![Some(person(2)), Some(of(4, 1))], &[]);
    chronicle.add("trade", 3, vec![Some(person(2)), Some(of(3, 0))], &[1]);
    chronicle.add("joined", 4, vec![Some(person(1)), Some(of(4, 1))], &[]);
    chronicle.add("joined", 5, vec![Some(person(2)), Some(of(4, 1))], &[]);
    fn source(events: &[Event], optimized: bool) -> Counted<'_> { Counted { events, full: RefCell::new(Vec::new()), fields: RefCell::new(Vec::new()), optimized } }
    let reference = source(&chronicle.events, false);
    let optimized = source(&chronicle.events, true);
    let expected = recognise_source(&program, &reference).unwrap();
    assert_eq!(expected, recognise(&program, &chronicle.events).unwrap());
    assert_eq!(expected.len(), 2);
    assert!(expected.iter().any(|matched| matched.pattern == 0 && matched.completed == EventId(3)));
    assert!(expected.iter().any(|matched| matched.pattern == 1 && matched.completed == EventId(4)));
    assert_eq!(recognise_source(&program, &optimized).unwrap(), expected);
    assert_eq!(*optimized.full.borrow(), (0..chronicle.events.len()).collect::<Vec<_>>());
    assert!(!optimized.fields.borrow().is_empty());
    assert_eq!(reference.full.borrow().len(), optimized.full.borrow().len() + optimized.fields.borrow().len());
    eprintln!("reference full reads: {}; optimized full reads: {}; optimized field reads: {}", reference.full.borrow().len(), optimized.full.borrow().len(), optimized.fields.borrow().len());

    for mutate in 0..5 {
        let mut invalid = chronicle.events.clone();
        match mutate {
            0 => invalid[1].causes = vec![EventId(3)],
            1 => invalid[1].values[0] = None,
            2 => invalid[1].kind = KindId(u16::MAX),
            3 => invalid[0].causes = vec![EventId(0)],
            _ => invalid[1].time = SimTime(10),
        }
        let reference = source(&invalid, false);
        let optimized = source(&invalid, true);
        let error = recognise_source(&program, &reference);
        assert!(error.is_err());
        assert_eq!(recognise_source(&program, &optimized), error);
        assert_eq!(*optimized.full.borrow(), *reference.full.borrow());
        assert!(optimized.fields.borrow().is_empty());
    }
}

#[test]
fn repeated_candidate_bindings_do_not_reopen_segments() {
    use std::{borrow::Cow, cell::Cell};
    struct Segmented<'a> { events: &'a [Event], calls: Cell<usize>, opened: Cell<Option<usize>>, switches: Cell<usize> }
    impl EventSource for Segmented<'_> {
        fn len(&self) -> usize { self.events.len() }
        fn event(&self, ordinal: usize) -> Cow<'_, Event> {
            self.calls.set(self.calls.get() + 1);
            let segment = ordinal / 64;
            if self.opened.replace(Some(segment)) != Some(segment) { self.switches.set(self.switches.get() + 1); }
            Cow::Owned(self.events[ordinal].clone())
        }
    }
    let program = Program::build(definition(vec![pattern("return", vec![
        stage("leaving", &["left"], &[("member", &["p"]), ("company", &["g"])], &[], &[]),
        stage("joining", &["joined"], &[("member", &["p"]), ("company", &["g"])], &[], &[]),
    ], &["p", "g"])] )).unwrap();
    let mut chronicle = Chronicle { program: &program, events: Vec::new() };
    chronicle.add("left", 0, vec![Some(person(1)), Some(of(4, 2))], &[]);
    for _ in 1..64 { chronicle.add("left", 0, vec![Some(person(1)), Some(of(4, 1))], &[]); }
    for _ in 0..64 { chronicle.add("joined", 1, vec![Some(person(1)), Some(of(4, 2))], &[]); }
    let expected: Vec<_> = (64..128).map(|id| StoryMatch { pattern: 0, cast: vec![person(1), of(4, 2)], values: vec![Some(person(1)), Some(of(4, 2))],
        completed: EventId(id), evidence: vec![EventId(0), EventId(id)], repeat: false, stage_events: vec![Some(EventId(0)), Some(EventId(id))], folds: vec![] }).collect();
    assert_eq!(recognise(&program, &chronicle.events).unwrap(), expected);
    let source = Segmented { events: &chronicle.events, calls: Cell::new(0), opened: Cell::new(None), switches: Cell::new(0) };
    assert_eq!(recognise_source(&program, &source).unwrap(), expected);
    eprintln!("{} calls, {} segment switches", source.calls.get(), source.switches.get());
    assert!(source.calls.get() <= 2 * chronicle.events.len(), "{} calls", source.calls.get());
    assert!(source.switches.get() <= 6, "{} segment switches", source.switches.get());
}

#[test]
fn colliding_binding_cache_entries_preserve_matches() {
    let program = Program::build(definition(vec![pattern("return", vec![
        stage("leaving", &["left"], &[("member", &["p"]), ("company", &["g"])], &[], &[]),
        stage("joining", &["joined"], &[("member", &["p"]), ("company", &["g"])], &[], &[]),
    ], &["p", "g"])] )).unwrap();
    let mut chronicle = Chronicle { program: &program, events: Vec::new() };
    chronicle.add("left", 0, vec![Some(person(1)), Some(of(4, 2))], &[]);
    for _ in 1..4096 { chronicle.add("quarrel", 0, vec![Some(person(1))], &[]); }
    chronicle.add("left", 0, vec![Some(person(1)), Some(of(4, 1))], &[]);
    for _ in 0..2 { chronicle.add("joined", 1, vec![Some(person(1)), Some(of(4, 2))], &[]); }
    let matches = recognise(&program, &chronicle.events).unwrap();
    assert_eq!(matches.len(), 2);
    for (matched, id) in matches.iter().zip(4097..4099) {
        assert_eq!(matched.evidence, [EventId(0), EventId(id)]);
        assert_eq!(matched.cast, [person(1), of(4, 2)]);
    }
}

#[test]
fn repeated_negative_candidates_across_segments_have_bounded_reads() {
    use std::{borrow::Cow, cell::Cell};
    struct Segmented<'a> { events: &'a [Event], calls: Cell<usize>, opened: Cell<Option<usize>>, switches: Cell<usize> }
    impl EventSource for Segmented<'_> {
        fn len(&self) -> usize { self.events.len() }
        fn event(&self, ordinal: usize) -> Cow<'_, Event> {
            self.calls.set(self.calls.get() + 1);
            let segment = ordinal / 64;
            if self.opened.replace(Some(segment)) != Some(segment) { self.switches.set(self.switches.get() + 1); }
            Cow::Owned(self.events[ordinal].clone())
        }
    }
    let mut p = pattern("return", vec![
        stage("leaving", &["left"], &[("member", &["p"]), ("company", &["g"])], &[], &[]),
        stage("joining", &["joined"], &[("member", &["p"]), ("company", &["g"])], &[], &[]),
    ], &["p", "g"]);
    p.unless.push(NegativeDef { stage: stage("intervening", &["left"], &[("member", &["p"]), ("company", &["g"])], &[], &[]), between: ["leaving".into(), "joining".into()] });
    let program = Program::build(definition(vec![p])).unwrap();
    let mut chronicle = Chronicle { program: &program, events: Vec::new() };
    chronicle.add("left", 0, vec![Some(person(1)), Some(of(4, 2))], &[]);
    for _ in 1..64 { chronicle.add("left", 0, vec![Some(person(1)), Some(of(4, 1))], &[]); }
    for _ in 0..64 { chronicle.add("joined", 1, vec![Some(person(1)), Some(of(4, 2))], &[]); }
    let expected: Vec<_> = (64..128).map(|id| StoryMatch { pattern: 0, cast: vec![person(1), of(4, 2)], values: vec![Some(person(1)), Some(of(4, 2))],
        completed: EventId(id), evidence: vec![EventId(0), EventId(id)], repeat: false, stage_events: vec![Some(EventId(0)), Some(EventId(id))], folds: vec![] }).collect();
    assert_eq!(recognise(&program, &chronicle.events).unwrap(), expected);
    let source = Segmented { events: &chronicle.events, calls: Cell::new(0), opened: Cell::new(None), switches: Cell::new(0) };
    assert_eq!(recognise_source(&program, &source).unwrap(), expected);
    eprintln!("{} calls, {} segment switches", source.calls.get(), source.switches.get());
    assert!(source.calls.get() <= 3 * chronicle.events.len(), "{} calls", source.calls.get());
    assert!(source.switches.get() <= 8, "{} segment switches", source.switches.get());
}

#[test]
fn negative_stages_keep_identity_order_and_filtered_fallback() {
    let core = || vec![
        stage("trade", &["trade"], &[("who", &["p"])], &[], &[]),
        stage("joining", &["joined"], &[("member", &["p"]), ("company", &["g"])], &[], &[]),
    ];
    let mut two = pattern("two", core(), &["p", "g"]);
    two.unless.push(NegativeDef { stage: stage("same-company", &["left"], &[("member", &["p"]), ("company", &["g"])], &[], &[]), between: ["trade".into(), "joining".into()] });
    two.unless.push(NegativeDef { stage: stage("any-company", &["left"], &[("member", &["p"])], &[], &[]), between: ["trade".into(), "joining".into()] });
    let mut filtered = pattern("filtered", core(), &["p", "g"]);
    filtered.unless.push(NegativeDef { stage: stage("same-company", &["left"], &[("member", &["p"])], &["eq(company, g)"], &[]), between: ["trade".into(), "joining".into()] });
    let program = Program::build(definition(vec![two, filtered])).unwrap();
    let mut chronicle = Chronicle { program: &program, events: Vec::new() };
    chronicle.add("trade", 0, vec![Some(person(1)), Some(of(3, 0))], &[]);
    for _ in 0..2 { chronicle.add("left", 1, vec![Some(person(1)), Some(of(4, 1))], &[]); }
    chronicle.add("joined", 2, vec![Some(person(1)), Some(of(4, 2))], &[]);
    for _ in 0..2 { chronicle.add("left", 3, vec![Some(person(1)), Some(of(4, 2))], &[]); }
    chronicle.add("joined", 4, vec![Some(person(1)), Some(of(4, 2))], &[]);
    assert_eq!(recognise(&program, &chronicle.events).unwrap(), [StoryMatch { pattern: 1, cast: vec![person(1), of(4, 2)], values: vec![Some(person(1)), Some(of(4, 2))], completed: EventId(3), evidence: vec![EventId(0), EventId(3)], repeat: false, stage_events: vec![Some(EventId(0)), Some(EventId(3))], folds: vec![] }]);
    let why = program.why_not("two", &chronicle.events, &BTreeMap::new()).unwrap();
    assert_eq!((why[0].stopped_at.as_deref(), why[0].nearest), (Some("unless any-company"), Some(EventId(1))));
    assert_eq!((why[1].stopped_at.as_deref(), why[1].nearest), (Some("unless same-company"), Some(EventId(4))));
    let why = program.why_not("filtered", &chronicle.events, &BTreeMap::new()).unwrap();
    assert!(why[0].matched);
    assert_eq!((why[1].stopped_at.as_deref(), why[1].nearest), (Some("unless same-company"), Some(EventId(4))));
}
