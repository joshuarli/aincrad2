//! Tells a match as a card, as of a moment. Words come out as segments: text the pack authored, and
//! values and events for whoever tells the card to name in its own way (with links, with the
//! chronicle's own sentence, with a decision's reasons).

use a2_base::{SimTime, ids::EventId, prose::number_word};
use crate::{build::{CAUSE_DEPTH, Pattern, Program, Stage}, card::*, model::*, recognize::{bind_event, bind_pairs, eval, field_of}};

/// A piece of a told line.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Seg {
    Text(String),
    /// A person, place, item or number to be named as the teller names it.
    Value(Value),
    /// An event told as the chronicle tells it.
    Sentence(EventId),
    /// The recorded reasons of an event.
    Reasons(EventId),
}

/// Reads events by id. The story crate never holds the chronicle; whoever tells a card does, and answers here.
pub trait Record {
    fn event(&self, id: EventId) -> Event;
    /// The recorded direct causes of an event.
    fn causes(&self, id: EventId) -> Vec<EventId>;
    /// The events of these kinds recorded after one event and no later than a moment, among those with an id below `visible`, earliest
    /// first. A stage read forward is awaited only within its horizon, so the window is short.
    fn later(&self, kinds: &[KindId], after: EventId, until: SimTime, visible: u32) -> Vec<Event>;
}

/// How an episode stood at the moment it is told, by what was awaited after its core.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Standing {
    /// Nothing is awaited, or what was awaited has come.
    Settled,
    /// What is awaited has not come, and its horizon has not yet passed.
    Open,
    /// What was awaited did not come within its horizon.
    Lapsed,
}

/// Everything told of one match as of one moment: the events that had happened by then and the time it was.
pub struct Facts<'a> {
    program: &'a Program,
    pattern: u16,
    matched: &'a StoryMatch,
    record: &'a dyn Record,
    /// Events with an id below this had happened.
    visible: u32,
    as_of: SimTime,
    /// The match's variables, and the ones a stage after the core bound when it was read.
    values: Vec<Option<Value>>,
    /// The events each stage after the core found, with the value its roster variable took there.
    ahead: Vec<Vec<(EventId, Option<Value>)>>,
}

/// A stage told as a stage.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CardBeat { pub stage: usize, pub event: EventId, pub segs: Vec<Seg> }

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CardWhy { pub kind: WhyKind, pub from: usize, pub event: EventId, pub segs: Vec<Seg> }

/// A card's lines, before a teller names the people in them.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CardSegs {
    pub title: Vec<Seg>,
    pub lead: Vec<Seg>,
    pub dek: Option<Vec<Seg>>,
    pub beats: Vec<CardBeat>,
    pub feels: Vec<CardBeat>,
    pub whys: Vec<CardWhy>,
    pub outcome: Option<Vec<Seg>>,
    /// What the record lacks to say why, to be told if the teller could give no reason (a motive is given only where one was recorded).
    pub gap: Option<String>,
    /// The phases of the stages that were found.
    pub phases: Vec<Phase>,
    pub standing: Standing,
}

impl<'a> Facts<'a> {
    /// Everything told of one match as of one moment. The stages after the core are read from the record now: the events that had
    /// happened by then and fall within their horizons, so a tab told earlier finds less.
    pub fn new(program: &'a Program, pattern: u16, matched: &'a StoryMatch, record: &'a dyn Record, visible: u32, as_of: SimTime) -> Self {
        let plan = program.pattern_plan(pattern);
        let mut facts = Self { program, pattern, matched, record, visible, as_of, values: matched.values.clone(), ahead: vec![Vec::new(); plan.forward.len()] };
        facts.read_ahead();
        facts
    }

    /// Whether `earlier` is among the causes of `event`, within the links a `because` may cross.
    fn caused_by(&self, event: EventId, earlier: &[EventId], deep: bool) -> bool {
        let mut frontier = vec![event];
        let mut seen = vec![event];
        for _ in 0..(if deep { CAUSE_DEPTH } else { 1 }) {
            let mut next = Vec::new();
            for at in frontier {
                for cause in self.record.causes(at) {
                    if earlier.contains(&cause) { return true; }
                    if !seen.contains(&cause) { seen.push(cause); next.push(cause); }
                }
            }
            if next.is_empty() { break; }
            frontier = next;
        }
        false
    }

    fn read_ahead(&mut self) {
        let program = self.program;
        let pattern = program.pattern_plan(self.pattern);
        if pattern.forward.is_empty() { return; }
        let core = pattern.stages.len() - 1;
        let core_event = self.matched.completed;
        let core_time = self.record.event(core_event).time;
        for (at, forward) in pattern.forward.iter().enumerate() {
            let stage = &forward.stage;
            // What had not yet happened at the moment told cannot have been awaited.
            let until = SimTime(core_time.0.saturating_add(stage.horizon_minutes.expect("a stage after the core has a horizon")).min(self.as_of.0));
            let mut entries: Vec<(EventId, Option<Value>)> = Vec::new();
            let mut fresh: Option<Vec<Option<Value>>> = None;
            // A stage that must follow one that was not found is not found either.
            let held: Vec<Vec<(EventId, Option<Value>)>> = forward.links.iter().map(|link| self.entries(link.earlier)).collect();
            if held.iter().all(|earlier| !earlier.is_empty()) {
                for event in self.record.later(&stage.kinds, core_event, until, self.visible) {
                    let holds = forward.links.iter().zip(&held).all(|(link, earlier)| {
                        let ids: Vec<EventId> = earlier.iter().map(|(id, _)| *id).collect();
                        let before = self.record.event(ids[0]).time;
                        match link.kind {
                            LinkKind::After => event.time.0 >= before.0.saturating_add(link.minutes),
                            LinkKind::Within => event.time.0 <= before.0.saturating_add(link.minutes),
                            LinkKind::DirectlyBecause => self.caused_by(event.id, &ids, false),
                            LinkKind::Because => self.caused_by(event.id, &ids, true),
                        }
                    });
                    if !holds { continue; }
                    let mut envs = vec![self.values.clone()];
                    for bind in &stage.binds { envs = bind_event(stage, bind, &event, envs); }
                    if !stage.pairs.is_empty() { envs = bind_pairs(stage, &event, envs); }
                    let own = at + core + 1;
                    envs.retain(|env| forward.filters.iter().all(|filter| eval(&program.tables, filter, env, &|name, field| {
                        let name = name.expect("a filter of a stage after the core reads stages");
                        if name == own { return field_of(stage, field, &event); }
                        let (id, _) = self.entries(name).into_iter().next()?;
                        field_of(&pattern.stages[name], field, &self.record.event(id))
                    }) == Some(Value::Bool(true))));
                    for env in envs {
                        if fresh.is_none() { fresh = Some(env.clone()); }
                        entries.push((event.id, stage.roster.and_then(|variable| env[variable].clone())));
                    }
                    if !stage.many && !entries.is_empty() { break; }
                }
            }
            if let Some(env) = fresh {
                // What this stage alone bound is now known, but for the roster, which has a value for each event.
                for (variable, value) in env.into_iter().enumerate() {
                    if self.values[variable].is_none() && stage.roster != Some(variable) { self.values[variable] = value; }
                }
            }
            self.ahead[at] = entries;
        }
    }

    fn pattern(&self) -> &Pattern { self.program.pattern_plan(self.pattern) }
    fn plan(&self) -> &CardPlan { self.pattern().card.as_ref().expect("only a storylet with an episode is told as a card") }
    fn glue(&self) -> &Glue { &self.program.definition.glue }

    /// The events of a stage that had happened, earliest first, each with the value of its roster variable.
    pub fn entries(&self, stage: usize) -> Vec<(EventId, Option<Value>)> {
        let core = self.pattern().stages.len();
        let mut entries: Vec<(EventId, Option<Value>)> = if stage >= core { self.ahead[stage - core].clone() } else {
            match self.matched.folds.iter().find(|fold| usize::from(fold.stage) == stage) {
                Some(fold) => fold.entries.clone(),
                None => self.matched.stage_events.get(stage).copied().flatten().map(|event| (event, None)).into_iter().collect(),
            }
        };
        entries.retain(|(event, _)| event.0 < self.visible);
        let mut keyed: Vec<_> = entries.into_iter().map(|entry| (self.record.event(entry.0).time, entry)).collect();
        keyed.sort_by_key(|(time, (event, _))| (*time, *event));
        keyed.into_iter().map(|(_, entry)| entry).collect()
    }

    pub fn present(&self, stage: usize) -> bool { !self.entries(stage).is_empty() }

    /// The distinct values a roster's stage found, ascending, the first few of them, and how many more there were.
    pub fn roster(&self, role: usize) -> (Vec<Value>, usize) {
        let role = &self.pattern().roles[role];
        let mut values: Vec<Value> = self.entries(role.stage.expect("a roster has its folded stage")).into_iter().filter_map(|(_, value)| value).collect();
        values.sort();
        values.dedup();
        let shown = usize::from(role.many.expect("a roster is many"));
        let more = values.len().saturating_sub(shown);
        values.truncate(shown);
        (values, more)
    }

    /// Every value that plays a part in the episode as of now: each role's, and for a roster all of it, not only the names shown.
    pub fn cast(&self) -> Vec<Value> {
        // A storylet that names no roles has its cast.
        let mut cast = if self.pattern().roles.is_empty() { self.matched.cast.clone() } else { Vec::new() };
        for role in &self.pattern().roles {
            match role.stage {
                Some(stage) => cast.extend(self.entries(stage).into_iter().filter_map(|(_, value)| value)),
                None => cast.extend(self.values[role.variable].clone()),
            }
        }
        cast.sort();
        cast.dedup();
        cast
    }

    /// The people and things the episode is about: each part it names that is one value, and not its rosters.
    pub fn principals(&self) -> Vec<Value> {
        let mut principals = if self.pattern().roles.is_empty() { self.matched.cast.clone() } else {
            self.pattern().roles.iter().filter(|role| role.stage.is_none()).filter_map(|role| self.values[role.variable].clone()).collect()
        };
        principals.sort();
        principals.dedup();
        principals
    }

    fn earliest(&self, stage: usize) -> Option<EventId> { self.entries(stage).first().map(|(event, _)| *event) }

    /// Every event the card rests on that had happened, each once, in id order.
    pub fn events(&self) -> Vec<EventId> {
        let mut events: Vec<EventId> = (0..self.pattern().stages.len() + self.pattern().forward.len()).flat_map(|stage| self.entries(stage)).map(|(event, _)| event).collect();
        events.sort();
        events.dedup();
        events
    }

    fn day(&self, event: EventId) -> u32 { self.record.event(event).time.day() }

    fn guarded(&self, guard: &Guard) -> bool {
        match guard {
            Guard::Variable(variable) => self.values[*variable].is_some(),
            Guard::Roster(role) => !self.roster(*role).0.is_empty(),
            Guard::Stage(stage) => self.present(*stage),
            Guard::Again(stage) => self.entries(*stage).len() > 1,
            Guard::Field(stage, field) => self.earliest(*stage).is_some_and(|event| !matches!(self.field(*stage, *field, event), None | Some(Value::Number(0)))),
        }
    }

    fn stage(&self, stage: usize) -> &Stage {
        let pattern = self.pattern();
        pattern.stages.get(stage).unwrap_or_else(|| &pattern.forward[stage - pattern.stages.len()].stage)
    }

    /// The moment after which what a stage after the core awaits can no longer come, when an ending depends on one.
    pub fn awaited_until(&self) -> Option<SimTime> {
        let core = self.pattern().stages.len();
        let core_time = self.record.event(self.matched.completed).time;
        self.plan().outcomes.iter().filter_map(|(at, _)| match at { OutcomeAt::Stage(stage) if *stage >= core => self.stage(*stage).horizon_minutes, _ => None }).max()
            .map(|horizon| SimTime(core_time.0.saturating_add(horizon)))
    }

    /// What was awaited after the core, as of now: nothing, or it came, or it has not yet and may, or it did not and cannot.
    pub fn standing(&self) -> Standing {
        let core = self.pattern().stages.len();
        let came = self.plan().outcomes.iter().any(|(at, _)| matches!(at, OutcomeAt::Stage(stage) if *stage >= core && self.present(*stage)));
        match self.awaited_until() {
            Some(until) if !came => if self.as_of <= until { Standing::Open } else { Standing::Lapsed },
            _ => Standing::Settled,
        }
    }

    /// A field of a stage's event.
    fn field(&self, stage: usize, field: usize, event: EventId) -> Option<Value> {
        let event = self.record.event(event);
        field_of(self.stage(stage), field, &event)
    }

    fn list(&self, values: Vec<Value>, more: usize, segs: &mut Vec<Seg>) {
        let glue = self.glue();
        let count = values.len();
        for (at, value) in values.into_iter().enumerate() {
            if at > 0 { segs.push(Seg::Text(if more == 0 && at + 1 == count { glue.last_separator.clone() } else { glue.separator.clone() })); }
            segs.push(Seg::Value(value));
        }
        if more > 0 { segs.push(Seg::Text(format!(" {}", glue.more.replace("{n}", &number_word(more))))); }
    }

    fn days_between(&self, from: usize, to: usize) -> Option<u32> {
        let (from, to) = (self.earliest(from)?, self.earliest(to)?);
        Some(self.day(from).abs_diff(self.day(to)))
    }

    fn say(&self, parts: &[Part], outcome: Option<&[Seg]>, segs: &mut Vec<Seg>) {
        let glue = self.glue();
        for part in parts {
            match part {
                Part::Text(text) => segs.push(Seg::Text(text.clone())),
                Part::Variable(variable) => if let Some(value) = &self.values[*variable] { segs.push(Seg::Value(value.clone())); },
                Part::Roster(role) => { let (values, more) = self.roster(*role); self.list(values, more, segs); }
                Part::Stage(stage, what) => self.say_stage(*stage, *what, segs),
                Part::Counted(stage, singular, plural) => {
                    let found = self.entries(*stage).len();
                    segs.push(Seg::Text(format!("{} {}", number_word(found), if found == 1 { singular } else { plural })));
                }
                Part::Gap(from, to) => if let Some(days) = self.days_between(*from, *to) {
                    segs.push(Seg::Text(match days { 0 => glue.same_day.clone(), 1 => glue.one_day.clone(), n => glue.days.replace("{n}", &number_word(n as usize)) }));
                },
                Part::Since(from, to) => if let Some(days) = self.days_between(*from, *to) {
                    segs.push(Seg::Text(match days { 0 => glue.same_day.clone(), 1 => glue.day_after.clone(), n => glue.days_after.replace("{n}", &number_word(n as usize)) }));
                },
                Part::AsOfDay => segs.push(Seg::Text(self.as_of.day().to_string())),
                Part::Outcome => if let Some(outcome) = outcome { segs.extend(outcome.iter().cloned()); },
                Part::Span(guard, inner) => if self.guarded(guard) { self.say(inner, outcome, segs); },
            }
        }
    }

    fn say_stage(&self, stage: usize, what: StageWhat, segs: &mut Vec<Seg>) {
        let entries = self.entries(stage);
        let Some((event, _)) = entries.first() else { return; };
        let first = self.record.event(*event);
        match what {
            StageWhat::Place => segs.push(Seg::Value(Value::Entity(first.place))),
            StageWhat::Sentence => segs.push(Seg::Sentence(*event)),
            StageWhat::Reasons => segs.push(Seg::Reasons(*event)),
            StageWhat::TimeOfDay => segs.push(Seg::Text(self.glue().day_part(first.time.minute_of_day()).to_owned())),
            StageWhat::Day => segs.push(Seg::Text(first.time.day().to_string())),
            StageWhat::Count => segs.push(Seg::Text(number_word(entries.len()))),
            StageWhat::FirstDay => segs.push(Seg::Text(first.time.day().to_string())),
            StageWhat::Span => {
                let days = entries.iter().map(|(event, _)| self.day(*event)).max().unwrap_or(0) - first.time.day() + 1;
                segs.push(Seg::Text(if days == 1 { self.glue().one_day.clone() } else { self.glue().days.replace("{n}", &number_word(days as usize)) }));
            }
            StageWhat::LastDay => segs.push(Seg::Text(entries.iter().map(|(event, _)| self.day(*event)).max().unwrap_or(0).to_string())),
            StageWhat::Field(field) => match self.field(stage, field, *event) {
                Some(Value::Number(number)) => segs.push(Seg::Text(number.to_string())),
                Some(value) => segs.push(Seg::Value(value)),
                None => {}
            },
        }
    }

    /// The card as of this moment: its lines, the stages found and the ending reached.
    pub fn card(&self) -> CardSegs {
        let plan = self.plan();
        let pattern = self.pattern();
        let tell = |parts: &[Part], outcome: Option<&[Seg]>| { let mut segs = Vec::new(); self.say(parts, outcome, &mut segs); segs };
        // The ending reached is the latest stage found that has one; failing that, what was awaited has not come yet, or never came.
        let standing = self.standing();
        let outcome = plan.outcomes.iter().rev().find(|(at, _)| matches!(at, OutcomeAt::Stage(stage) if self.present(*stage)))
            .or_else(|| plan.outcomes.iter().find(|(at, _)| matches!((at, standing), (OutcomeAt::Open, Standing::Open) | (OutcomeAt::Lapsed, Standing::Lapsed)))).map(|(_, parts)| tell(parts, None))
            // An ending whose words were all in spans that were not kept says nothing, and is no ending.
            .filter(|segs| segs.iter().any(|seg| !matches!(seg, Seg::Text(text) if text.is_empty())));
        let beat = |(stage, parts): &(usize, Vec<Part>)| self.earliest(*stage).map(|event| CardBeat { stage: *stage, event, segs: tell(parts, None) });
        let whys: Vec<CardWhy> = plan.whys.iter().filter_map(|why| {
            let from = why.from.expect("a reason has its stage");
            self.earliest(from).map(|event| CardWhy { kind: why.kind, from, event, segs: tell(&why.parts, None) })
        }).collect();
        let mut phases: Vec<Phase> = (0..pattern.stages.len() + pattern.forward.len()).filter(|index| self.present(*index)).filter_map(|index| self.stage(index).phase).collect();
        phases.sort();
        phases.dedup();
        CardSegs {
            title: tell(&plan.title, None),
            lead: tell(&plan.lead, None),
            dek: plan.dek.as_ref().map(|dek| tell(dek, outcome.as_deref())),
            beats: plan.beats.iter().filter_map(beat).collect(),
            feels: plan.feels.iter().filter_map(beat).collect(),
            gap: plan.why_gap.clone(),
            whys,
            outcome,
            phases,
            standing,
        }
    }
}

/// Segments as plain text, naming values and sentences with the functions given.
pub fn plain(segs: &[Seg], name: &dyn Fn(&Value) -> String, sentence: &dyn Fn(EventId) -> String, reasons: &dyn Fn(EventId) -> String) -> String {
    segs.iter().map(|seg| match seg {
        Seg::Text(text) => text.clone(),
        Seg::Value(value) => name(value),
        Seg::Sentence(event) => sentence(*event),
        Seg::Reasons(event) => reasons(*event),
    }).collect()
}
