use std::collections::{BTreeMap, BTreeSet};
use a2_base::ids::EventId;
use crate::{build::{AccessPath, CompiledNegative, CompiledPattern, Program}, expr, model::*};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecognitionError {
    Event(crate::RecognitionEventError),
    DuplicateEvent(EventId),
    OutOfOrder(EventId),
    UnknownCause { event: EventId, cause: EventId },
    CauseNotEarlier { event: EventId, cause: EventId },
    Filter { event: EventId, pattern: String, message: String },
    TimeOverflow { event: EventId },
    UnknownStorylet(String),
    UnknownBinding { pattern: String, variable: String },
}

impl core::fmt::Display for RecognitionError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Event(error) => core::fmt::Display::fmt(error, f),
            Self::DuplicateEvent(event) => write!(f, "event id {} occurs more than once", event.0),
            Self::OutOfOrder(event) => write!(f, "event {} is not in chronicle order", event.0),
            Self::UnknownCause { event, cause } => write!(f, "event {} names unknown cause {}", event.0, cause.0),
            Self::CauseNotEarlier { event, cause } => write!(f, "event {} names non-earlier event {} as a cause", event.0, cause.0),
            Self::Filter { event, pattern, message } => write!(f, "storylet `{pattern}` filter at event {} failed: {message}", event.0),
            Self::TimeOverflow { event } => write!(f, "event {} has a time value outside the pattern language range", event.0),
            Self::UnknownStorylet(name) => write!(f, "unknown storylet `{name}`"),
            Self::UnknownBinding { pattern, variable } => write!(f, "storylet `{pattern}` has no variable `{variable}` to bind"),
        }
    }
}
impl std::error::Error for RecognitionError {}

#[derive(Clone, Debug)]
struct EventIndex<'a> {
    events: &'a [Event],
    by_id: BTreeMap<EventId, usize>,
    by_kind: Vec<Vec<usize>>,
    by_value: BTreeMap<(String, Value), Vec<usize>>,
}

impl<'a> EventIndex<'a> {
    fn build(program: &Program, events: &'a [Event]) -> Result<Self, RecognitionError> {
        let mut by_id = BTreeMap::new();
        let mut by_kind = vec![Vec::new(); program.schemas.len()];
        let mut by_value = BTreeMap::<(String, Value), Vec<usize>>::new();
        let mut previous = None;
        for (index, event) in events.iter().enumerate() {
            program.validate_event(event).map_err(RecognitionError::Event)?;
            if by_id.insert(event.id, index).is_some() { return Err(RecognitionError::DuplicateEvent(event.id)); }
            if previous.is_some_and(|last: (u32, EventId)| (event.time.0, event.id) < last) { return Err(RecognitionError::OutOfOrder(event.id)); }
            previous = Some((event.time.0, event.id));
            by_kind[usize::from(event.kind.0)].push(index);
            let mut fields = event.roles.clone();
            fields.extend(event.fields.clone());
            fields.insert("event".into(), Value::Event(event.id));
            fields.insert("time".into(), event.value("time").ok_or(RecognitionError::TimeOverflow { event: event.id })?);
            fields.insert("place".into(), event.value("place").expect("events have a place"));
            let fact_fields: Vec<_> = fields.iter().filter_map(|(name, value)| matches!(value, Value::Fact(_)).then(|| name.clone())).collect();
            for name in fact_fields {
                for suffix in ["kind", "first", "second"] {
                    if let Some(value) = event.value(&format!("{name}-{suffix}")) { fields.insert(format!("{name}-{suffix}"), value); }
                }
            }
            for (field, value) in fields { by_value.entry((field, value)).or_default().push(index); }
        }
        for event in events {
            for cause in &event.direct_causes {
                let Some(&cause_index) = by_id.get(cause) else { return Err(RecognitionError::UnknownCause { event: event.id, cause: *cause }); };
                let prior = &events[cause_index];
                if (prior.time.0, prior.id) >= (event.time.0, event.id) { return Err(RecognitionError::CauseNotEarlier { event: event.id, cause: *cause }); }
            }
        }
        Ok(Self { events, by_id, by_kind, by_value })
    }

    fn candidates(&self, program: &Program, pattern: &CompiledPattern, stage_index: usize, bindings: &BTreeMap<String, Value>, stages: &[Option<usize>]) -> Vec<usize> {
        let stage = &pattern.stages[stage_index];
        let mut candidates = match &stage.access {
            AccessPath::Scan => if stage.kinds.is_empty() { (0..self.events.len()).collect() } else { stage.kinds.iter().flat_map(|kind| self.by_kind[usize::from(kind.0)].iter().copied()).collect() },
            AccessPath::Lookup { field, variable } => bindings.get(variable).and_then(|value| self.by_value.get(&(field.clone(), value.clone()))).cloned().unwrap_or_default(),
            AccessPath::DirectCauses(later) => stages[*later].map(|index| self.direct_causes(index)).unwrap_or_default(),
            AccessPath::Ancestors(later) => stages[*later].map(|index| self.ancestors(index, 8)).unwrap_or_default(),
        };
        candidates.retain(|index| stage.kinds.is_empty() || stage.kinds.contains(&self.events[*index].kind));
        candidates.sort_by_key(|index| (std::cmp::Reverse(self.events[*index].time.0), std::cmp::Reverse(self.events[*index].id)));
        candidates.dedup();
        let _ = program;
        candidates
    }

    fn direct_causes(&self, index: usize) -> Vec<usize> {
        let mut candidates: Vec<_> = self.events[index].direct_causes.iter().filter_map(|id| self.by_id.get(id).copied()).collect();
        candidates.sort_by_key(|candidate| (std::cmp::Reverse(self.events[*candidate].time.0), std::cmp::Reverse(self.events[*candidate].id)));
        candidates
    }

    fn ancestors(&self, index: usize, maximum_depth: usize) -> Vec<usize> {
        let mut found = BTreeSet::new();
        let mut frontier = self.events[index].direct_causes.clone();
        for _ in 0..maximum_depth {
            let mut next = Vec::new();
            for id in frontier {
                let Some(&candidate) = self.by_id.get(&id) else { continue; };
                if found.insert(candidate) { next.extend(self.events[candidate].direct_causes.iter().copied()); }
            }
            if next.is_empty() { break; }
            frontier = next;
        }
        let mut candidates: Vec<_> = found.into_iter().collect();
        candidates.sort_by_key(|candidate| (std::cmp::Reverse(self.events[*candidate].time.0), std::cmp::Reverse(self.events[*candidate].id)));
        candidates
    }
}

#[derive(Clone, Debug)]
struct RawMatch { matched: StoryMatch, bindings: BTreeMap<String, Value>, time: u32 }

#[derive(Clone, Debug)]
struct FailureTrace { progress: usize, stopped_at: String, nearest: Option<EventId>, detail: String }

fn note_failure(trace: &mut Option<FailureTrace>, enabled: bool, progress: usize, stopped_at: String, nearest: Option<EventId>, detail: String) {
    if enabled && trace.as_ref().is_none_or(|prior| progress > prior.progress) {
        *trace = Some(FailureTrace { progress, stopped_at, nearest, detail });
    }
}

/// Rebuilds every match from the full event sequence. The input must be in time/id order;
/// causes must name earlier events, and every event must satisfy its authored schema.
pub fn recognise(program: &Program, events: &[Event]) -> Result<Vec<StoryMatch>, RecognitionError> {
    let index = EventIndex::build(program, events)?;
    let mut raw = Vec::new();
    for (pattern_index, pattern) in program.patterns.iter().enumerate() {
        let trigger = pattern.stages.len() - 1;
        let mut triggers: Vec<_> = if pattern.stages[trigger].kinds.is_empty() { (0..events.len()).collect() }
            else { pattern.stages[trigger].kinds.iter().flat_map(|kind| index.by_kind[usize::from(kind.0)].iter().copied()).collect() };
        triggers.sort_by_key(|event| (events[*event].time.0, events[*event].id));
        for trigger_event in triggers {
            let bindings = BTreeMap::new();
            let mut stage_events = vec![None; pattern.stages.len()];
            stage_events[trigger] = Some(trigger_event);
            let mut generated = Vec::new();
            let mut trace = None;
            bind_stage(program, pattern, trigger, trigger_event, &bindings, &mut stage_events, &index, &mut generated, &mut trace, false)?;
            for (bindings, stage_events) in generated {
                if let Some(raw_match) = finish_match(program, pattern_index, pattern, &bindings, &stage_events, &index, &mut trace, false)? { raw.push(raw_match); }
            }
        }
    }
    raw.sort_by_key(|item| (item.time, item.matched.completed, item.matched.pattern, instance_key(item, &program.patterns[usize::from(item.matched.pattern)])));
    raw.dedup_by(|right, left| {
        let pattern = &program.patterns[usize::from(left.matched.pattern)];
        right.matched.pattern == left.matched.pattern && right.matched.completed == left.matched.completed && instance_key(right, pattern) == instance_key(left, pattern)
    });
    let mut results = Vec::new();
    for (pattern_index, pattern) in program.patterns.iter().enumerate() {
        let matches: Vec<_> = raw.iter().filter(|item| usize::from(item.matched.pattern) == pattern_index).cloned().collect();
        if let Some(tally) = &pattern.source.tally { results.extend(tally_matches(pattern_index, pattern, tally, matches)); }
        else { results.extend(matches.into_iter().map(|item| item.matched)); }
    }
    results.sort_by_key(|matched| {
        let event = index.by_id.get(&matched.completed).map(|index| &events[*index]);
        (event.map_or(0, |event| event.time.0), matched.completed, matched.pattern, matched.cast.clone())
    });
    mark_repeats(program, &mut results, &index);
    Ok(results)
}

pub(crate) fn why_not(program: &Program, name: &str, events: &[Event], bindings: &BTreeMap<String, Value>) -> Result<Vec<crate::WhyNot>, RecognitionError> {
    let pattern_index = program.patterns.iter().position(|pattern| pattern.source.name == name).ok_or_else(|| RecognitionError::UnknownStorylet(name.to_owned()))?;
    let pattern = &program.patterns[pattern_index];
    let variables: BTreeSet<_> = pattern.source.stages.iter().flat_map(|stage|stage.binds.iter().flat_map(|bind|bind.variables.iter().cloned()))
        .chain(pattern.source.unless.iter().flat_map(|negative|negative.stage.binds.iter().flat_map(|bind|bind.variables.iter().cloned())))
        .collect();
    if let Some(variable) = bindings.keys().find(|variable| !variables.contains(*variable)) {
        return Err(RecognitionError::UnknownBinding { pattern: name.to_owned(), variable: variable.clone() });
    }
    let index = EventIndex::build(program, events)?;
    let trigger = pattern.stages.len() - 1;
    let mut trigger_events: Vec<_> = if pattern.stages[trigger].kinds.is_empty() { (0..events.len()).collect() }
        else { pattern.stages[trigger].kinds.iter().flat_map(|kind|index.by_kind[usize::from(kind.0)].iter().copied()).collect() };
    trigger_events.sort_by_key(|event| (events[*event].time.0, events[*event].id));
    let mut raw = Vec::new();
    let mut failures = BTreeMap::<EventId, FailureTrace>::new();
    for trigger_event in &trigger_events {
        let event = &events[*trigger_event];
        let mut stage_events = vec![None; pattern.stages.len()];
        stage_events[trigger] = Some(*trigger_event);
        let mut generated = Vec::new();
        let mut trace = None;
        bind_stage(program, pattern, trigger, *trigger_event, bindings, &mut stage_events, &index, &mut generated, &mut trace, true)?;
        for (bound, stage_events) in generated {
            if let Some(found) = finish_match(program, pattern_index, pattern, &bound, &stage_events, &index, &mut trace, true)? { raw.push(found); }
        }
        if let Some(trace) = trace { failures.insert(event.id, trace); }
    }
    raw.sort_by_key(|item| (item.time, item.matched.completed, instance_key(item, pattern)));
    raw.dedup_by(|right, left| right.matched.completed == left.matched.completed && instance_key(right, pattern) == instance_key(left, pattern));
    let matched: BTreeSet<_> = if let Some(tally) = &pattern.source.tally {
        tally_matches(pattern_index, pattern, tally, raw.clone()).into_iter().map(|matched|matched.completed).collect()
    } else { raw.iter().map(|item|item.matched.completed).collect() };
    let tally_progress = pattern.source.tally.as_ref().map(|tally| tally_progress(tally, &raw));
    Ok(trigger_events.into_iter().map(|event_index| {
        let event = &events[event_index];
        if matched.contains(&event.id) {
            return crate::WhyNot { event: event.id, matched: true, stopped_at: None, nearest: None, detail: "matched".into() };
        }
        if let Some(progress) = tally_progress.as_ref().and_then(|progress|progress.get(&event.id)) {
            let detail = if let Some(latched_at) = progress.1 { format!("key already latched at #{}", latched_at.0) }
                else { format!("{} of {} {}", progress.0, pattern.source.tally.as_ref().expect("progress belongs to a tally").at_least,
                    if pattern.source.tally.as_ref().and_then(|tally|tally.distinct.as_ref()).is_some() { "distinct" } else { "instances" }) };
            return crate::WhyNot { event: event.id, matched: false, stopped_at: Some("tally".into()), nearest: None, detail };
        }
        let trace = failures.get(&event.id);
        crate::WhyNot { event: event.id, matched: false, stopped_at: trace.map(|failure|failure.stopped_at.clone()).or_else(||Some(pattern.stages[trigger].source.name.clone())),
            nearest: trace.and_then(|failure|failure.nearest), detail: trace.map(|failure|failure.detail.clone()).unwrap_or_else(||"no complete binding reaches this trigger".into()) }
    }).collect())
}

fn tally_progress(tally: &TallyDef, matches: &[RawMatch]) -> BTreeMap<EventId, (u32, Option<EventId>)> {
    let mut buckets = BTreeMap::<Vec<Value>, Vec<RawMatch>>::new();
    let mut latched = BTreeMap::<Vec<Value>, EventId>::new();
    let mut progress = BTreeMap::new();
    for item in matches {
        let key: Vec<_> = tally.per.iter().map(|variable|item.bindings.get(variable).expect("compiled tally key is bound").clone()).collect();
        if let Some(&latched_at) = latched.get(&key) { progress.insert(item.matched.completed, (tally.at_least, Some(latched_at))); continue; }
        let bucket = buckets.entry(key.clone()).or_default();
        if let Some(span) = tally.span_minutes { bucket.retain(|prior|item.time.saturating_sub(prior.time) <= span); }
        if let Some(distinct) = &tally.distinct {
            let value = item.bindings.get(distinct).expect("compiled distinct value is bound");
            if let Some(existing) = bucket.iter_mut().find(|prior|prior.bindings.get(distinct) == Some(value)) {
                if tally.span_minutes.is_some() { *existing = item.clone(); }
                progress.insert(item.matched.completed, (u32::try_from(bucket.len()).expect("bounded tally count fits"), None));
                continue;
            }
        }
        bucket.push(item.clone());
        let count = u32::try_from(bucket.len()).expect("bounded tally count fits");
        progress.insert(item.matched.completed, (count, None));
        if count >= tally.at_least { latched.insert(key, item.matched.completed); }
    }
    progress
}

fn instance_key(item: &RawMatch, pattern: &CompiledPattern) -> Vec<Value> {
    if let Some(tally) = &pattern.source.tally {
        tally.per.iter().chain(tally.distinct.iter()).map(|variable| item.bindings.get(variable).expect("compiled tally variables are bound").clone()).collect()
    } else {
        pattern.source.cast.iter().map(|cast| item.bindings.get(&cast.variable).expect("compiled cast variables are bound").clone()).collect()
    }
}

fn bind_stage(
    program: &Program,
    pattern: &CompiledPattern,
    stage_index: usize,
    event_index: usize,
    bindings: &BTreeMap<String, Value>,
    stage_events: &mut [Option<usize>],
    index: &EventIndex<'_>,
    results: &mut Vec<(BTreeMap<String, Value>, Vec<Option<usize>>)>,
    trace: &mut Option<FailureTrace>,
    diagnose: bool,
) -> Result<(), RecognitionError> {
    let stage = &pattern.stages[stage_index];
    let progress = pattern.stages.len() - stage_index;
    if let Some(later_index) = (stage_index + 1..stage_events.len()).find(|later| stage_events[*later].is_some()) {
        let later = stage_events[later_index].unwrap();
        if (index.events[event_index].time.0, index.events[event_index].id) >= (index.events[later].time.0, index.events[later].id) {
            note_failure(trace, diagnose, progress, stage.source.name.clone(), Some(index.events[event_index].id), format!("candidate is not earlier than `{}`", pattern.stages[later_index].source.name));
            return Ok(());
        }
    }
    if let Some(detail) = failed_link(pattern, stage_index, event_index, stage_events, index) {
        note_failure(trace, diagnose, progress, stage.source.name.clone(), Some(index.events[event_index].id), detail);
        return Ok(());
    }
    let event = &index.events[event_index];
    let mut environments = vec![bindings.clone()];
    for bind in &stage.source.binds {
        let Some(value) = event.value(&bind.field) else {
            note_failure(trace, diagnose, progress, stage.source.name.clone(), Some(event.id), format!("event has no `{}` field", bind.field));
            return Ok(());
        };
        let mut next = Vec::new();
        let mut mismatch = None;
        for environment in environments {
            let choices = binding_choices(&value, bind.variables.len());
            if choices.is_empty() { mismatch = Some(format!("`{}` cannot bind {} variable(s)", bind.field, bind.variables.len())); }
            for choices in choices {
                let mut candidate = environment.clone();
                let mut fits = true;
                for (variable, value) in bind.variables.iter().zip(choices) {
                    if candidate.get(variable).is_some_and(|previous| previous != &value) { fits = false; mismatch = Some(format!("`{}` does not equal bound variable `{variable}`", bind.field)); break; }
                    candidate.insert(variable.clone(), value);
                }
                if fits { next.push(candidate); }
            }
        }
        environments = next;
        if environments.is_empty() {
            note_failure(trace, diagnose, progress, stage.source.name.clone(), Some(event.id), mismatch.unwrap_or_else(|| format!("no value satisfies `{}`", bind.field)));
            return Ok(());
        }
    }
    for mut environment in environments {
        let mut bound_events = stage_events.to_vec();
        bound_events[stage_index] = Some(event_index);
        if let Some(filter) = filters_failure(program, pattern, stage_index, event, &environment, &bound_events, index)? {
            note_failure(trace, diagnose, progress, stage.source.name.clone(), Some(event.id), filter);
            continue;
        }
        if stage_index == 0 {
            results.push((std::mem::take(&mut environment), bound_events));
        } else {
            let candidates = index.candidates(program, pattern, stage_index - 1, &environment, &bound_events);
            if candidates.is_empty() {
                let later = bound_events.iter().rev().find_map(|event| *event).map(|event| index.events[event].id);
                note_failure(trace, diagnose, progress + 1, pattern.stages[stage_index - 1].source.name.clone(), later,
                    format!("no candidate via {}", access_description(pattern, stage_index - 1)));
            }
            for candidate in candidates {
                bind_stage(program, pattern, stage_index - 1, candidate, &environment, &mut bound_events, index, results, trace, diagnose)?;
            }
        }
    }
    Ok(())
}

fn binding_choices(value: &Value, variables: usize) -> Vec<Vec<Value>> {
    let Value::Group(members) = value else { return if variables == 1 { vec![vec![value.clone()]] } else { Vec::new() }; };
    if variables == 0 || variables > members.len() { return Vec::new(); }
    let mut combinations = Vec::new();
    choose_members(members, variables, 0, &mut Vec::new(), &mut combinations);
    combinations.into_iter().map(|members| members.into_iter().map(Value::Entity).collect()).collect()
}

fn choose_members(members: &[EntityId], remaining: usize, start: usize, selected: &mut Vec<EntityId>, output: &mut Vec<Vec<EntityId>>) {
    if remaining == 0 { output.push(selected.clone()); return; }
    for index in start..=members.len() - remaining {
        selected.push(members[index].clone());
        choose_members(members, remaining - 1, index + 1, selected, output);
        selected.pop();
    }
}

fn filters_failure(program: &Program, pattern: &CompiledPattern, stage_index: usize, event: &Event, bindings: &BTreeMap<String, Value>, stage_events: &[Option<usize>], index: &EventIndex<'_>) -> Result<Option<String>, RecognitionError> {
    let named_events: BTreeMap<_, _> = stage_events.iter().enumerate().filter_map(|(bound_index, event_index)| {
        event_index.map(|event_index| (pattern.source.stages[bound_index].name.clone(), index.events[event_index].clone()))
    }).collect();
    for (filter_index, filter) in pattern.stages[stage_index].filters.iter().enumerate() {
        let result = expr::evaluate(filter, bindings, event, &named_events, &program.constants, &program.tables)
            .map_err(|message| RecognitionError::Filter { event: event.id, pattern: pattern.source.name.clone(), message })?;
        if !matches!(result, Value::Bool(true)) { return Ok(Some(format!("where `{}`", pattern.stages[stage_index].source.where_[filter_index]))); }
    }
    Ok(None)
}

fn failed_link(pattern: &CompiledPattern, stage_index: usize, event_index: usize, stage_events: &[Option<usize>], index: &EventIndex<'_>) -> Option<String> {
    let stage_name = &pattern.stages[stage_index].source.name;
    for later in stage_index + 1..pattern.stages.len() {
        let Some(later_event_index) = stage_events[later] else { continue; };
        let Some(link) = pattern.stages[later].source.links.iter().find(|link| link_name(link) == stage_name) else { continue; };
        let current = &index.events[event_index];
        let later_event = &index.events[later_event_index];
        let gap = later_event.time.0.saturating_sub(current.time.0);
        match link {
            LinkDef::After { minimum_minutes, .. } if gap < *minimum_minutes => return Some(format!("after `{stage_name}` needs at least {minimum_minutes} minutes")),
            LinkDef::Within { maximum_minutes, .. } if gap > *maximum_minutes => return Some(format!("within `{stage_name}` needs at most {maximum_minutes} minutes")),
            LinkDef::DirectlyBecause { .. } if !later_event.direct_causes.contains(&current.id) => return Some(format!("direct cause `{}` is not recorded", current.id.0)),
            LinkDef::Because { .. } if !index.ancestors(later_event_index, 8).contains(&event_index) => return Some(format!("no cause chain of at most eight links reaches `{}`", current.id.0)),
            _ => {}
        }
    }
    None
}

fn access_description(pattern: &CompiledPattern, stage_index: usize) -> String {
    match &pattern.stages[stage_index].access {
        AccessPath::Scan => "all events".into(),
        AccessPath::DirectCauses(later) => format!("direct causes of `{}`", pattern.stages[*later].source.name),
        AccessPath::Ancestors(later) => format!("ancestors of `{}`", pattern.stages[*later].source.name),
        AccessPath::Lookup { field, variable } => format!("events with {field} = {variable}"),
    }
}

fn link_name(link: &LinkDef) -> &str { match link { LinkDef::Because { stage } | LinkDef::DirectlyBecause { stage } | LinkDef::After { stage, .. } | LinkDef::Within { stage, .. } => stage } }

fn finish_match(program: &Program, pattern_index: usize, pattern: &CompiledPattern, bindings: &BTreeMap<String, Value>, stage_events: &[Option<usize>], index: &EventIndex<'_>, trace: &mut Option<FailureTrace>, diagnose: bool) -> Result<Option<RawMatch>, RecognitionError> {
    for negative in &pattern.negatives {
        if let Some(candidate) = negative_matches(program, pattern, negative, bindings, stage_events, index)? {
            note_failure(trace, diagnose, pattern.stages.len() + 1, format!("unless {}", negative.source.stage.name), Some(candidate),
                format!("event #{} fits `{}` between {} and {}", candidate.0, negative.source.stage.name, negative.source.between[0], negative.source.between[1]));
            return Ok(None);
        }
    }
    let cast = pattern.source.cast.iter().map(|cast| bindings.get(&cast.variable).cloned().ok_or_else(|| RecognitionError::Filter { event: index.events[stage_events[pattern.stages.len() - 1].unwrap()].id, pattern: pattern.source.name.clone(), message: format!("cast variable `{}` was not bound", cast.variable) })).collect::<Result<Vec<_>, _>>()?;
    let evidence: Vec<_> = stage_events.iter().filter_map(|event| event.map(|event| index.events[event].id)).collect();
    let completed_index = stage_events[pattern.stages.len() - 1].expect("trigger was bound before match completion");
    let completed = index.events[completed_index].id;
    Ok(Some(RawMatch { matched: StoryMatch { pattern: u16::try_from(pattern_index).expect("pattern count fits u16"), name: pattern.source.name.clone(), cast, completed, evidence, repeat: false }, bindings: bindings.clone(), time: index.events[completed_index].time.0 }))
}

fn negative_matches(program: &Program, pattern: &CompiledPattern, negative: &CompiledNegative, bindings: &BTreeMap<String, Value>, stage_events: &[Option<usize>], index: &EventIndex<'_>) -> Result<Option<EventId>, RecognitionError> {
    let Some(key) = bindings.get(&negative.key_variable) else { return Ok(None); };
    let Some(&start_stage) = pattern.source.stages.iter().position(|stage| stage.name == negative.source.between[0]).as_ref() else { return Ok(None); };
    let Some(&end_stage) = pattern.source.stages.iter().position(|stage| stage.name == negative.source.between[1]).as_ref() else { return Ok(None); };
    let Some(start) = stage_events[start_stage] else { return Ok(None); };
    let Some(end) = stage_events[end_stage] else { return Ok(None); };
    let Some(candidates) = index.by_value.get(&(negative.key_field.clone(), key.clone())) else { return Ok(None); };
    for candidate_index in candidates {
        let candidate = &index.events[*candidate_index];
        if !negative.kinds.is_empty() && !negative.kinds.contains(&candidate.kind) { continue; }
        if (candidate.time.0, candidate.id) <= (index.events[start].time.0, index.events[start].id)
            || (candidate.time.0, candidate.id) >= (index.events[end].time.0, index.events[end].id) { continue; }
        let mut environments = vec![bindings.clone()];
        for bind in &negative.source.stage.binds {
            let Some(value) = candidate.value(&bind.field) else { environments.clear(); break; };
            let mut next = Vec::new();
            for environment in environments {
                for choices in binding_choices(&value, bind.variables.len()) {
                    let mut updated = environment.clone();
                    let fits = bind.variables.iter().zip(choices).all(|(variable, value)| {
                        if updated.get(variable).is_some_and(|previous| previous != &value) { false }
                        else { updated.insert(variable.clone(), value); true }
                    });
                    if fits { next.push(updated); }
                }
            }
            environments = next;
            if environments.is_empty() { break; }
        }
        for environment in environments {
            let mut named_events: BTreeMap<_, _> = stage_events.iter().enumerate().filter_map(|(stage_index, event_index)| {
                event_index.map(|event_index| (pattern.source.stages[stage_index].name.clone(), index.events[event_index].clone()))
            }).collect();
            named_events.insert(negative.source.stage.name.clone(), candidate.clone());
            let mut fits = true;
            for filter in &negative.filters {
                let value = expr::evaluate(filter, &environment, candidate, &named_events, &program.constants, &program.tables)
                    .map_err(|message| RecognitionError::Filter { event: candidate.id, pattern: pattern.source.name.clone(), message })?;
                if !matches!(value, Value::Bool(true)) { fits = false; break; }
            }
            if fits { return Ok(Some(candidate.id)); }
        }
    }
    Ok(None)
}

fn tally_matches(pattern_index: usize, pattern: &CompiledPattern, tally: &TallyDef, matches: Vec<RawMatch>) -> Vec<StoryMatch> {
    let mut by_key = BTreeMap::<Vec<Value>, Vec<RawMatch>>::new();
    let mut latched = BTreeSet::new();
    let mut out = Vec::new();
    for item in matches {
        let key: Vec<_> = tally.per.iter().filter_map(|variable| item.bindings.get(variable).cloned()).collect();
        if latched.contains(&key) { continue; }
        let bucket = by_key.entry(key.clone()).or_default();
        if let Some(span) = tally.span_minutes {
            bucket.retain(|prior| item.time.saturating_sub(prior.time) <= span);
        }
        if let Some(distinct) = &tally.distinct {
            if let Some(value) = item.bindings.get(distinct) {
                if let Some(existing) = bucket.iter_mut().find(|prior| prior.bindings.get(distinct) == Some(value)) {
                    if tally.span_minutes.is_some() { *existing = item; }
                    continue;
                }
            }
        }
        bucket.push(item.clone());
        if bucket.len() >= usize::try_from(tally.at_least).unwrap_or(usize::MAX) {
            let evidence = bucket.iter().take(usize::try_from(tally.at_least).unwrap_or(usize::MAX)).flat_map(|prior| prior.matched.evidence.last().copied()).collect();
            let mut matched = item.matched;
            matched.pattern = u16::try_from(pattern_index).expect("pattern count fits u16");
            matched.evidence = evidence;
            out.push(matched);
            latched.insert(key);
        }
    }
    let _ = pattern;
    out
}

fn mark_repeats(program: &Program, matches: &mut [StoryMatch], index: &EventIndex<'_>) {
    let mut last = BTreeMap::<(u16, Vec<Value>), u32>::new();
    for matched in matches {
        let cooldown = program.patterns[usize::from(matched.pattern)].source.cooldown_minutes;
        let time = index.by_id.get(&matched.completed).map(|event_index| index.events[*event_index].time.0).unwrap_or(0);
        let key = (matched.pattern, matched.cast.clone());
        if let Some(previous) = last.get(&key) {
            matched.repeat = time.saturating_sub(*previous) < u32::from(cooldown);
        }
        if !matched.repeat { last.insert(key, time); }
    }
}
