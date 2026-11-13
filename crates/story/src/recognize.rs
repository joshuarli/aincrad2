//! Finds every match of a program in a chronicle, starting each pattern at the events
//! that could complete it and binding its earlier stages backwards.

use std::{borrow::Cow, collections::{BTreeMap, BTreeSet}};
use hashbrown::{HashMap, HashSet};
use a2_base::{SimTime, ids::EventId};
use serde::Serialize;
use crate::{StoryError, build::{Access, Bind, CAUSE_DEPTH, Episode, Expr, Op, Path, Pattern, Program, Stage, Tally, Type}, model::*};

pub(crate) type Env = Vec<Option<Value>>;
const UNBOUND: u32 = u32::MAX;

/// The value a stage's event holds in a field.
pub(crate) fn field_of(stage: &Stage, field: usize, event: &Event) -> Option<Value> {
    let accesses = &stage.fields[field].2;
    read(event, accesses[stage.kinds.iter().position(|kind| *kind == event.kind).unwrap_or(0)])
}

/// Every environment in which one binding holds of an event. A group gives one for each choice of members; anything else at most one.
pub(crate) fn bind_event(stage: &Stage, bind: &Bind, event: &Event, envs: Vec<Env>) -> Vec<Env> {
    bind_value(bind, field_of(stage, bind.field, event), envs)
}

fn bind_value(bind: &Bind, value: Option<Value>, envs: Vec<Env>) -> Vec<Env> {
    let Some(value) = value else { return Vec::new(); };
    let mut out = Vec::new();
    match value {
        Value::Group(members) if bind.whole => for mut env in envs { if set(&mut env, bind.vars[0], Value::Group(members.clone())) { out.push(env); } },
        Value::Group(members) => for mut env in envs {
            match (bind.vars.as_slice(), bind.vars.first().and_then(|variable| env[*variable].clone())) {
                ([_], Some(Value::Entity(held))) => if members.binary_search(&held).is_ok() { out.push(env); },
                ([variable], None) => for member in &members { let mut next = env.clone(); next[*variable] = Some(Value::Entity(*member)); out.push(next); },
                ([_], Some(_)) => {}
                _ => choose(&members, &bind.vars, std::mem::take(&mut env), &mut out),
            }
        },
        Value::Fact(parts) => {
            let variables = bind.parts.expect("a fact binding has its part variables");
            for mut env in envs {
                let whole = set(&mut env, bind.vars[0], Value::Fact(parts.clone()));
                // A part the fact lacks cannot equal anything already bound.
                let each = (0..3).all(|part| match parts.get(part) { Some(value) => set(&mut env, variables[part], value.clone()), None => env[variables[part]].is_none() });
                if whole && each { out.push(env); }
            }
        }
        value => for mut env in envs { if set(&mut env, bind.vars[0], value.clone()) { out.push(env); } },
    }
    out
}

/// Every environment in which an event's two paired fields hold the pair of variables, whichever way round. Two people the event gives
/// as one are not a pair, and where neither variable is bound the pair is taken lower id first, so one pair is one environment.
pub(crate) fn bind_pairs(stage: &Stage, event: &Event, envs: Vec<Env>) -> Vec<Env> {
    bind_pair_values(stage, envs, |field| field_of(stage, field, event))
}

fn bind_pair_values(stage: &Stage, envs: Vec<Env>, mut field: impl FnMut(usize) -> Option<Value>) -> Vec<Env> {
    let mut envs = envs;
    for pair in &stage.pairs {
        let (Some(a), Some(b)) = (field(pair.fields[0]), field(pair.fields[1])) else { return Vec::new(); };
        if a == b { return Vec::new(); }
        let mut out = Vec::new();
        for env in envs {
            let free = env[pair.vars[0]].is_none() && env[pair.vars[1]].is_none();
            for (first, second) in [(&a, &b), (&b, &a)] {
                if free && first > second { continue; }
                let mut next = env.clone();
                if set(&mut next, pair.vars[0], first.clone()) && set(&mut next, pair.vars[1], second.clone()) { out.push(next); }
            }
        }
        envs = out;
    }
    envs
}

/// The value of an expression, or nothing where it reads what an event lacks. `field` reads a field of a stage's event, or of the event
/// a negative stage is trying when it names no stage.
pub(crate) fn eval(tables: &[Vec<Value>], expr: &Expr, env: &Env, field: &dyn Fn(Option<usize>, usize) -> Option<Value>) -> Option<Value> {
    let truth = |expr: &Expr| match eval(tables, expr, env, field)? { Value::Bool(value) => Some(value), _ => None };
    Some(match expr {
        Expr::Const(value) => value.clone(),
        Expr::Var(variable) => env[*variable].clone()?,
        Expr::Field { stage, field: at } => field(*stage, *at)?,
        Expr::Compare(op, left, right) => {
            let (left, right) = (eval(tables, left, env, field)?, eval(tables, right, env, field)?);
            Value::Bool(match op {
                Op::Eq => left == right,
                Op::Ne => left != right,
                _ => { let (Value::Number(left), Value::Number(right)) = (left, right) else { return None; }; match op { Op::Lt => left < right, Op::Le => left <= right, Op::Ge => left >= right, _ => left > right } }
            })
        }
        Expr::And(parts) => { let mut all = true; for part in parts { all &= truth(part)?; } Value::Bool(all) }
        Expr::Or(parts) => { let mut any = false; for part in parts { any |= truth(part)?; } Value::Bool(any) }
        Expr::Not(part) => Value::Bool(!truth(part)?),
        Expr::In(table, part) => Value::Bool(tables[*table].binary_search(&eval(tables, part, env, field)?).is_ok()),
        Expr::Member(who, group) => match (eval(tables, who, env, field)?, eval(tables, group, env, field)?) {
            (Value::Entity(who), Value::Group(members)) => Value::Bool(members.binary_search(&who).is_ok()),
            _ => return None,
        },
    })
}

/// Stable, random-access events in chronicle order. Each ordinal below `len` must
/// return the same event throughout recognition.
pub trait EventSource {
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool { self.len() == 0 }
    fn event(&self, ordinal: usize) -> Cow<'_, Event>;
    /// Returns the same event as `event`, except its causes may be omitted or otherwise differ.
    /// Recognition calls this only after validating all full events and never reads its causes.
    fn event_fields(&self, ordinal: usize) -> Cow<'_, Event> { self.event(ordinal) }
}

impl EventSource for &[Event] {
    fn len(&self) -> usize { <[Event]>::len(self) }
    fn event(&self, ordinal: usize) -> Cow<'_, Event> { Cow::Borrowed(&self[ordinal]) }
}

struct EventMeta { id: EventId, time: SimTime, kind: KindId, causes: std::ops::Range<usize> }

/// A checked chronicle. Events are in chronicle order (time, then id), so a position in
/// `events` orders two events and every list below is ascending.
struct Index<'a> {
    metadata: Vec<EventMeta>,
    causes: Vec<EventId>,
    events: &'a dyn EventSource,
    ids: Vec<(EventId, u32)>,
    by_kind: Vec<Vec<u32>>,
    keyed: HashMap<(KindId, Access), HashMap<Value, Vec<u32>>>,
}

pub(crate) fn read(event: &Event, access: Access) -> Option<Value> {
    match access {
        Access::Event => Some(Value::Event(event.id)),
        Access::Time => i32::try_from(event.time.0).ok().map(Value::Number),
        Access::Place => Some(Value::Entity(event.place)),
        Access::Slot(slot) => event.values[usize::from(slot)].clone(),
        Access::Part(slot, part) => match &event.values[usize::from(slot)] { Some(Value::Fact(parts)) => parts.get(usize::from(part)).cloned(), _ => None },
    }
}

fn fits(value: &Value, value_type: Type) -> bool {
    match (value, value_type) {
        (Value::Number(_), Type::Number) => true,
        (Value::Entity(entity), Type::Id(domain)) => entity.domain == domain,
        (Value::Fact(parts), Type::Fact) => matches!(parts.first(), Some(Value::Entity(_))) && parts.len() <= 3,
        (Value::Group(members), Type::Group(domain, max)) => members.len() <= usize::from(max) && members.iter().all(|member| member.domain == domain) && members.windows(2).all(|pair| pair[0] < pair[1]),
        _ => false,
    }
}

impl<'a> Index<'a> {
    fn build(program: &Program, events: &'a dyn EventSource) -> Result<Self, StoryError> {
        let mut lookups = vec![Vec::new(); program.schemas.len()];
        for (kind, access) in &program.lookups { lookups[usize::from(kind.0)].push(*access); }
        let mut index = Self { metadata: Vec::with_capacity(events.len()), causes: Vec::new(), events, ids: Vec::with_capacity(events.len()), by_kind: vec![Vec::new(); program.schemas.len()], keyed: HashMap::new() };
        let mut seen = HashMap::with_capacity(events.len());
        let mut previous = None;
        for position in 0..events.len() {
            let event = events.event(position);
            let at = u32::try_from(position).map_err(|_| StoryError("the chronicle has too many events".into()))?;
            let wrong = |what: String| StoryError(format!("event {} {what}", event.id.0));
            let schema = program.schemas.get(usize::from(event.kind.0)).ok_or_else(|| wrong("is of an unknown chronicle kind".into()))?;
            if previous.is_some_and(|previous| previous >= (event.time, event.id)) { return Err(wrong("is not in chronicle order".into())); }
            if event.values.len() != schema.fields.len() { return Err(wrong(format!("does not give the fields of `{}`", schema.name))); }
            for (value, (name, value_type, optional)) in event.values.iter().zip(&schema.fields) {
                match value {
                    None if !optional => return Err(wrong(format!("lacks `{name}`, which `{}` requires", schema.name))),
                    Some(value) if !fits(value, *value_type) => return Err(wrong(format!("gives `{name}` a value of the wrong type for `{}`", schema.name))),
                    _ => {}
                }
            }
            if !schema.caused && !event.causes.is_empty() { return Err(wrong(format!("records causes, and `{}` declares none", schema.name))); }
            // Only events already seen are earlier, so this is also the check that a cause is.
            if let Some(cause) = event.causes.iter().find(|cause| !seen.contains_key(*cause)) { return Err(wrong(format!("names event {} as a cause, which is not an earlier event", cause.0))); }
            if seen.insert(event.id, at).is_some() { return Err(wrong("occurs more than once".into())); }
            previous = Some((event.time, event.id));
            let start = index.causes.len();
            index.causes.extend_from_slice(&event.causes);
            index.metadata.push(EventMeta { id: event.id, time: event.time, kind: event.kind, causes: start..index.causes.len() });
            index.by_kind[usize::from(event.kind.0)].push(at);
            for access in &lookups[usize::from(event.kind.0)] {
                let keys = match read(&event, *access) { Some(Value::Group(members)) => members.into_iter().map(Value::Entity).collect(), Some(value) => vec![value], None => Vec::new() };
                for key in keys { index.keyed.entry((event.kind, *access)).or_default().entry(key).or_default().push(at); }
            }
        }
        index.ids = seen.into_iter().collect();
        index.ids.sort_unstable_by_key(|(id, _)| *id);
        Ok(index)
    }

    fn position(&self, id: EventId) -> u32 { self.ids[self.ids.binary_search_by_key(&id, |(known, _)| *known).expect("a recorded cause is an event of the chronicle")].1 }
    fn event(&self, at: u32) -> Cow<'_, Event> { self.events.event_fields(at as usize) }
    fn meta(&self, at: u32) -> &EventMeta { &self.metadata[at as usize] }
    fn causes(&self, at: u32) -> &[EventId] { &self.causes[self.meta(at).causes.clone()] }

    fn field(&self, stage: &Stage, field: usize, event: &Event) -> Option<Value> { field_of(stage, field, event) }

    /// Every event a chain of at most `CAUSE_DEPTH` direct causes leads back to, latest first.
    fn ancestors(&self, at: u32) -> Vec<u32> {
        let mut found = BTreeSet::new();
        let mut frontier = vec![at];
        for _ in 0..CAUSE_DEPTH {
            let mut next = Vec::new();
            for event in frontier { for cause in self.causes(event) { let cause = self.position(*cause); if found.insert(cause) { next.push(cause); } } }
            if next.is_empty() { break; }
            frontier = next;
        }
        found.into_iter().rev().collect()
    }

    /// As `keyed`, for a pair of fields that name the same two people in either order: the events that hold `key` in either.
    fn paired(&self, stage: &Stage, fields: [usize; 2], key: &Value, after: Option<u32>, before: u32) -> Vec<u32> {
        let mut found = self.keyed(stage, fields[0], key, after, before);
        found.extend(self.keyed(stage, fields[1], key, after, before));
        found.sort_unstable();
        found.dedup();
        found
    }

    /// The events of a stage's kinds that hold `key` where its lookup reads, between two
    /// positions, both excluded.
    fn keyed(&self, stage: &Stage, field: usize, key: &Value, after: Option<u32>, before: u32) -> Vec<u32> {
        let mut found = Vec::new();
        for (kind, access) in stage.kinds.iter().zip(&stage.fields[field].2) {
            let Some(events) = self.keyed.get(&(*kind, *access)).and_then(|values| values.get(key)) else { continue; };
            let from = after.map_or(0, |after| events.partition_point(|event| *event <= after));
            found.extend_from_slice(&events[from..events.partition_point(|event| *event < before)]);
        }
        if stage.kinds.len() > 1 { found.sort_unstable(); }
        found
    }
}

/// The answer of `why_not` for one event that could have completed a pattern.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct WhyNot { pub event: EventId, pub matched: bool, pub stopped_at: Option<String>, pub nearest: Option<EventId>, pub detail: String }

/// Where a search for one trigger got furthest before it failed.
struct Trace { depth: usize, stopped_at: String, nearest: Option<EventId>, detail: String }

/// An event a folded stage found, and the value its roster variable took there.
#[derive(Clone)]
struct FoldHit { event: u32, value: Option<Value> }

/// One way a pattern completed. `events` holds each stage's event, and `UNBOUND` for an optional stage that was
/// absent; a folded stage stands there by its earliest event and keeps all its hits in `folds`.
struct Instance { env: Env, events: Vec<u32>, folds: Vec<Vec<FoldHit>> }

/// The event of the nearest stage after `at` that was found and is in order with it: every stage before it must come earlier. A stage
/// that is unordered is bounded by the core alone and bounds nothing before it.
fn before(stages: &[Stage], bound: &[u32], at: usize) -> u32 {
    if stages[at].unordered { return bound[stages.len() - 1]; }
    bound[at + 1..].iter().zip(&stages[at + 1..]).find(|(event, stage)| **event != UNBOUND && !stage.unordered).map(|(event, _)| *event).expect("the trigger is bound before any earlier stage")
}

struct Search<'a> {
    program: &'a Program,
    pattern: &'a Pattern,
    index: &'a Index<'a>,
    diagnose: bool,
    trace: Option<Trace>,
    bindings: Vec<Option<BindingFields>>,
}

const BINDING_CACHE_SLOTS: usize = 4096;
const BINDING_CACHE_FIELDS: usize = 16;
struct BindingFields { stage: usize, event: u32, values: Vec<Option<Value>> }

fn set(env: &mut Env, variable: usize, value: Value) -> bool {
    match &env[variable] { Some(held) => *held == value, None => { env[variable] = Some(value); true } }
}

/// Assigns distinct members to the variables in ascending order, as one cast however they stood.
fn choose(members: &[EntityId], variables: &[usize], env: Env, out: &mut Vec<Env>) {
    let Some((first, rest)) = variables.split_first() else { out.push(env); return; };
    for at in 0..(members.len() + 1).saturating_sub(variables.len()) {
        let mut next = env.clone();
        if set(&mut next, *first, Value::Entity(members[at])) { choose(&members[at + 1..], rest, next, out); }
    }
}

impl<'a> Search<'a> {
    fn binding_values(&mut self, at: usize, stage: &Stage, event: u32) -> Vec<Option<Value>> {
        let slot = (event as usize).wrapping_mul(17).wrapping_add(at.wrapping_mul(683)) % BINDING_CACHE_SLOTS;
        if let Some(Some(known)) = self.bindings.get(slot) && known.stage == at && known.event == event { return known.values.clone(); }
        let typed = self.index.event(event);
        let mut values = vec![None; stage.fields.len()];
        for bind in &stage.binds { values[bind.field] = field_of(stage, bind.field, &typed); }
        for pair in &stage.pairs { for field in pair.fields { values[field] = field_of(stage, field, &typed); } }
        if self.bindings.is_empty() { self.bindings.resize_with(BINDING_CACHE_SLOTS, || None); }
        self.bindings[slot] = Some(BindingFields { stage: at, event, values: values.clone() });
        values
    }

    fn note(&mut self, depth: usize, stopped_at: &str, nearest: Option<u32>, detail: impl FnOnce() -> String) {
        if self.diagnose && self.trace.as_ref().is_none_or(|trace| depth > trace.depth) {
            self.trace = Some(Trace { depth, stopped_at: stopped_at.to_owned(), nearest: nearest.map(|at| self.index.meta(at).id), detail: detail() });
        }
    }

    /// Every environment in which one binding holds of an event.
    fn apply(&self, stage: &Stage, bind: &Bind, event: &Event, envs: Vec<Env>) -> Vec<Env> { bind_event(stage, bind, event, envs) }

    /// The value of a filter's expression, or nothing where it reads what an event lacks.
    fn value(&self, expr: &Expr, env: &Env, bound: &[u32], trying: Option<(&Stage, &Event)>) -> Option<Value> {
        eval(&self.program.tables, expr, env, &|stage, field| match stage {
            Some(stage) => self.index.field(&self.pattern.stages[stage], field, &self.index.event(bound[stage])),
            None => { let (stage, event) = trying?; self.index.field(stage, field, event) }
        })
    }

    /// The events that could be stage `at`, latest first.
    fn candidates(&self, at: usize, env: &Env, bound: &[u32]) -> Vec<u32> {
        let stage = &self.pattern.stages[at];
        let before = before(&self.pattern.stages, bound, at);
        let mut found = match &stage.path {
            Path::Trigger => unreachable!("only the last stage is a trigger"),
            // A stage found from the causes of an optional stage that was absent has nothing to be found from.
            Path::DirectCauses(later) | Path::Ancestors(later) if bound[*later] == UNBOUND => Vec::new(),
            Path::DirectCauses(later) => { let mut causes: Vec<_> = self.index.causes(bound[*later]).iter().map(|cause| self.index.position(*cause)).collect(); causes.sort_unstable(); causes }
            Path::Ancestors(later) => { let mut causes = self.index.ancestors(bound[*later]); causes.reverse(); causes }
            Path::Lookup { field, var } => env[*var].as_ref().map_or_else(Vec::new, |key| self.index.keyed(stage, *field, key, None, before)),
            Path::PairLookup { fields, var } => env[*var].as_ref().map_or_else(Vec::new, |key| self.index.paired(stage, *fields, key, None, before)),
        };
        found.retain(|event| *event < before && (stage.kinds.is_empty() || stage.kinds.contains(&self.index.meta(*event).kind)));
        found.reverse();
        found
    }

    /// Whether an event can be stage `at` as far as the stages after it go: every link to a later stage that was found.
    fn links_hold(&mut self, at: usize, event: u32, bound: &[u32]) -> bool {
        let (pattern, index) = (self.pattern, self.index);
        let (stage, depth) = (&pattern.stages[at], pattern.stages.len() - at);
        for link in &stage.links {
            if bound[link.later] == UNBOUND { continue; }
            let (earlier, later) = (index.meta(event), index.meta(bound[link.later]));
            // An unordered stage may lie on either side of the one it is held to.
            let gap = i64::from(later.time.0) - i64::from(earlier.time.0);
            let holds = match link.kind {
                LinkKind::After => gap >= i64::from(link.minutes),
                LinkKind::Within => (0..=i64::from(link.minutes)).contains(&gap),
                LinkKind::DirectlyBecause => index.causes(bound[link.later]).contains(&earlier.id),
                // The stage's own candidates already come from that chain.
                LinkKind::Because => matches!(stage.path, Path::Ancestors(found) if found == link.later) || index.ancestors(bound[link.later]).contains(&event),
            };
            if !holds {
                self.note(depth, &stage.name, Some(event), || match link.kind {
                    LinkKind::After => format!("is less than {} minutes before {}", link.minutes, pattern.stages[link.later].name),
                    LinkKind::Within => format!("is more than {} minutes before {}", link.minutes, pattern.stages[link.later].name),
                    _ => format!("is not a recorded cause of {}", pattern.stages[link.later].name),
                });
                return false;
            }
        }
        true
    }

    /// Every environment in which an event is stage `at`: its links to the later stages hold and its bindings agree with what is bound.
    fn admit(&mut self, at: usize, event: u32, env: &Env, bound: &[u32]) -> Vec<Env> {
        let (pattern, index) = (self.pattern, self.index);
        let (stage, depth) = (&pattern.stages[at], pattern.stages.len() - at);
        if !self.links_hold(at, event, bound) { return Vec::new(); }
        let mut envs = vec![env.clone()];
        let cacheable = stage.fields.len() <= BINDING_CACHE_FIELDS && stage.binds.iter().all(|bind| !matches!(stage.fields[bind.field].1, Type::Fact | Type::Group(..) | Type::Any));
        let values = (cacheable && (!stage.binds.is_empty() || !stage.pairs.is_empty())).then(|| self.binding_values(at, stage, event));
        let typed = (!cacheable && (!stage.binds.is_empty() || !stage.pairs.is_empty())).then(|| index.event(event));
        for bind in &stage.binds {
            envs = match &values { Some(values) => bind_value(bind, values[bind.field].clone(), envs), None => self.apply(stage, bind, typed.as_deref().expect("a binding reads its event"), envs) };
            if envs.is_empty() { self.note(depth, &stage.name, Some(event), || format!("{} is not {}", stage.fields[bind.field].0, bind.vars.iter().map(|variable| pattern.variables[*variable].as_str()).collect::<Vec<_>>().join(", "))); return envs; }
        }
        if !stage.pairs.is_empty() {
            envs = match &values { Some(values) => bind_pair_values(stage, envs, |field| values[field].clone()), None => bind_pairs(stage, typed.as_deref().expect("a pair reads its event"), envs) };
            if envs.is_empty() { self.note(depth, &stage.name, Some(event), || format!("{} are not {}", stage.pairs.iter().map(|pair| format!("{} and {}", stage.fields[pair.fields[0]].0, stage.fields[pair.fields[1]].0)).collect::<Vec<_>>().join(", "), stage.pairs.iter().map(|pair| format!("{} and {}", pattern.variables[pair.vars[0]], pattern.variables[pair.vars[1]])).collect::<Vec<_>>().join(", "))); }
        }
        envs
    }

    /// Whether an environment satisfies the filters decided once stage `at` is bound.
    fn decided(&mut self, at: usize, env: &Env, bound: &[u32]) -> bool {
        let (pattern, depth) = (self.pattern, self.pattern.stages.len() - at);
        for filter in &pattern.stages[at].decides {
            let filter = &pattern.filters[*filter];
            if self.value(&filter.expr, env, bound, None) != Some(Value::Bool(true)) { self.note(depth, &pattern.stages[filter.stage].name, Some(bound[filter.stage]), || format!("where {}", filter.source)); return false; }
        }
        true
    }

    /// Tries one event as stage `at`, and through it every earlier stage. Says whether
    /// any instance was completed.
    fn stage(&mut self, at: usize, event: u32, env: &Env, bound: &mut [u32], folds: &mut Vec<Vec<FoldHit>>, out: &mut Vec<Instance>) -> bool {
        let envs = self.admit(at, event, env, bound);
        bound[at] = event;
        let mut found = false;
        for env in envs {
            if !self.decided(at, &env, bound) { continue; }
            found |= if at == 0 { self.complete(&env, bound, folds, out) } else { self.earlier(at - 1, &env, bound, folds, out) };
        }
        bound[at] = UNBOUND;
        found
    }

    /// Finds stage `at` and every stage before it, given the stages after it. A folded stage takes every event that fits; an
    /// optional one is left out of a match that has nothing to put there.
    fn earlier(&mut self, at: usize, env: &Env, bound: &mut [u32], folds: &mut Vec<Vec<FoldHit>>, out: &mut Vec<Instance>) -> bool {
        let (pattern, depth) = (self.pattern, self.pattern.stages.len() - at);
        let stage = &pattern.stages[at];
        let mut found = false;
        if stage.many {
            let hits = self.fold(at, env, bound);
            if hits.is_empty() { self.note(depth, &stage.name, None, || "no candidate".to_owned()); }
            if hits.is_empty() && !stage.optional { return false; }
            bound[at] = hits.iter().map(|hit| hit.event).min().unwrap_or(UNBOUND);
            folds[at] = hits;
            found = if at == 0 { self.complete(env, bound, folds, out) } else { self.earlier(at - 1, env, bound, folds, out) };
            bound[at] = UNBOUND;
            folds[at] = Vec::new();
            return found;
        }
        let candidates = self.candidates(at, env, bound);
        if candidates.is_empty() { self.note(depth, &stage.name, None, || "no candidate".to_owned()); }
        for candidate in candidates {
            // Once the identity is fixed, the latest earlier events that complete it are the match.
            if self.stage(at, candidate, env, bound, folds, out) { found = true; if stage.settled { break; } }
        }
        if !found && stage.optional {
            bound[at] = UNBOUND;
            found = if at == 0 { self.complete(env, bound, folds, out) } else { self.earlier(at - 1, env, bound, folds, out) };
        }
        found
    }

    /// Every event that fits a folded stage, latest first, with the roster variable's value at each.
    fn fold(&mut self, at: usize, env: &Env, bound: &mut [u32]) -> Vec<FoldHit> {
        let roster = self.pattern.stages[at].roster;
        let mut hits = Vec::new();
        for event in self.candidates(at, env, bound) {
            let envs = self.admit(at, event, env, bound);
            bound[at] = event;
            for env in envs { if self.decided(at, &env, bound) { hits.push(FoldHit { event, value: roster.and_then(|variable| env[variable].clone()) }); } }
            bound[at] = UNBOUND;
        }
        hits
    }

    fn complete(&mut self, env: &Env, bound: &[u32], folds: &[Vec<FoldHit>], out: &mut Vec<Instance>) -> bool {
        let (pattern, index) = (self.pattern, self.index);
        for (at, negative) in pattern.negatives.iter().enumerate() {
            let Path::Lookup { field, var } = &negative.stage.path else { unreachable!("a negative stage is looked up") };
            let Some(key) = &env[*var] else { continue; };
            let cacheable = negative.filters.is_empty() && negative.stage.fields.len() <= BINDING_CACHE_FIELDS && negative.stage.binds.iter().all(|bind| !matches!(negative.stage.fields[bind.field].1, Type::Fact | Type::Group(..) | Type::Any));
            let happened = index.keyed(&negative.stage, *field, key, Some(bound[negative.between[0]]), bound[negative.between[1]]).into_iter().find(|candidate| {
                let values = cacheable.then(|| self.binding_values(pattern.stages.len() + at, &negative.stage, *candidate));
                let event = (!cacheable).then(|| index.event(*candidate));
                let mut envs = vec![env.clone()];
                for bind in &negative.stage.binds {
                    envs = match &values { Some(values) => bind_value(bind, values[bind.field].clone(), envs), None => self.apply(&negative.stage, bind, event.as_deref().expect("a binding reads its event"), envs) };
                }
                envs.iter().any(|env| negative.filters.iter().all(|filter| self.value(filter, env, bound, Some((&negative.stage, event.as_deref().expect("a filter reads its event")))) == Some(Value::Bool(true))))
            });
            if let Some(happened) = happened {
                self.note(pattern.stages.len() + 1, &format!("unless {}", negative.stage.name), Some(happened), || format!("happened between {} and {}", pattern.stages[negative.between[0]].name, pattern.stages[negative.between[1]].name));
                return false;
            }
        }
        // A cast member read as a domain is one only where the value turned out to be of it.
        if pattern.cast.iter().any(|(variable, domain)| domain.is_some_and(|domain| !matches!(&env[*variable], Some(Value::Entity(entity)) if entity.domain == domain))) { return false; }
        out.push(Instance { env: env.clone(), events: bound.to_vec(), folds: folds.to_vec() });
        true
    }

    /// Every instance of the pattern in chronicle order of its trigger, one for each
    /// identity a trigger gives, with `given` bound beforehand.
    fn instances(&mut self, given: &Env, mut each: impl FnMut(u32, Option<Trace>)) -> Vec<Instance> {
        let pattern = self.pattern;
        let trigger = pattern.stages.len() - 1;
        let mut triggers: Vec<u32> = pattern.stages[trigger].kinds.iter().flat_map(|kind| self.index.by_kind[usize::from(kind.0)].iter().copied()).collect();
        triggers.sort_unstable();
        let mut all = Vec::new();
        for event in triggers {
            let mut found = Vec::new();
            self.trace = None;
            self.stage(trigger, event, given, &mut vec![UNBOUND; pattern.stages.len()], &mut vec![Vec::new(); pattern.stages.len()], &mut found);
            each(event, self.trace.take());
            // Stable, so of two bindings with one identity the one found first, from the latest events, is kept.
            found.sort_by_cached_key(|instance| identity(pattern, &instance.env));
            found.dedup_by_key(|instance| identity(pattern, &instance.env));
            all.extend(found);
        }
        all
    }
}

fn identity(pattern: &Pattern, env: &Env) -> Vec<Value> {
    let variables: Vec<usize> = match &pattern.tally { Some(tally) => tally.per.iter().copied().chain(tally.distinct).collect(), None => pattern.cast.iter().map(|(variable, _)| *variable).collect() };
    variables.into_iter().map(|variable| env[variable].clone().expect("an instance binds its identity")).collect()
}

/// How far one trigger brought its tally's key.
enum Progress { Counted(usize), Latched(u32) }

/// Folds instances into a tally. A key matches once, at the instance that first brings
/// it to the threshold, and rests on the trigger events counted there.
fn tally(pattern: &Pattern, tally: &Tally, number: u16, index: &Index<'_>, instances: Vec<Instance>, progress: &mut HashMap<u32, Progress>) -> Vec<StoryMatch> {
    struct Counted { value: Option<Value>, trigger: u32 }
    let mut buckets = HashMap::<Vec<Value>, Vec<Counted>>::new();
    let mut latched = HashMap::<Vec<Value>, u32>::new();
    let mut matches = Vec::new();
    for instance in instances {
        let trigger = *instance.events.last().expect("an instance has its trigger");
        let key: Vec<Value> = tally.per.iter().map(|variable| instance.env[*variable].clone().expect("an instance binds its key")).collect();
        if let Some(at) = latched.get(&key) { progress.insert(trigger, Progress::Latched(*at)); continue; }
        let bucket = buckets.entry(key.clone()).or_default();
        let time = index.meta(trigger).time.0;
        if let Some(span) = tally.span_minutes { bucket.retain(|counted| time - index.meta(counted.trigger).time.0 <= span); }
        let value = tally.distinct.map(|variable| instance.env[variable].clone().expect("an instance binds what it counts"));
        match bucket.iter_mut().find(|counted| value.is_some() && counted.value == value) {
            // Under a span it is each value's latest contribution that counts.
            Some(counted) => if tally.span_minutes.is_some() { counted.trigger = trigger; },
            None => bucket.push(Counted { value, trigger }),
        }
        progress.insert(trigger, Progress::Counted(bucket.len()));
        if bucket.len() < tally.at_least { continue; }
        let mut evidence: Vec<u32> = bucket.iter().map(|counted| counted.trigger).collect();
        // One event may be counted for several values, and is cited once.
        evidence.sort_unstable();
        evidence.dedup();
        let values = instance.env.iter().enumerate().map(|(variable, value)| value.clone().filter(|_| tally.per.contains(&variable))).collect();
        matches.push(StoryMatch { pattern: number, cast: pattern.cast.iter().map(|(variable, _)| instance.env[*variable].clone().expect("the cast is part of the key")).collect(), values,
            completed: index.meta(trigger).id, evidence: evidence.into_iter().map(|event| index.meta(event).id).collect(), repeat: false, stage_events: Vec::new(), folds: Vec::new() });
        latched.insert(key, trigger);
    }
    matches
}

/// A match from the instance that first completes it. A folded stage keeps every event it found, earliest first.
fn staged(pattern: &Pattern, number: u16, index: &Index<'_>, instance: Instance) -> StoryMatch {
    let stage_events: Vec<Option<EventId>> = instance.events.iter().map(|event| (*event != UNBOUND).then(|| index.meta(*event).id)).collect();
    let folds = instance.folds.iter().enumerate().filter(|(_, hits)| !hits.is_empty()).map(|(stage, hits)| {
        let mut hits: Vec<&FoldHit> = hits.iter().collect();
        hits.sort_by_key(|hit| hit.event);
        Fold { stage: u16::try_from(stage).expect("a pattern has few stages"), entries: hits.into_iter().map(|hit| (index.meta(hit.event).id, hit.value.clone())).collect() }
    }).collect();
    StoryMatch {
        pattern: number, cast: identity(pattern, &instance.env), completed: index.meta(*instance.events.last().expect("an instance has its trigger")).id,
        evidence: stage_events.iter().flatten().copied().collect(), stage_events, folds, values: instance.env, repeat: false,
    }
}

/// A match rests on the events of its stages and on every event its folds took in, in chronicle order, each once.
fn rest_on_folds(index: &Index<'_>, matched: &mut StoryMatch) {
    if matched.folds.is_empty() { return; }
    let mut evidence: Vec<EventId> = matched.stage_events.iter().flatten().copied().chain(matched.folds.iter().flat_map(|fold| fold.entries.iter().map(|(event, _)| *event))).collect();
    evidence.sort_by_key(|event| index.position(*event));
    evidence.dedup();
    matched.evidence = evidence;
}

/// Folds the instances of an episode into one match each: instances of one identity, each within the gap of the one before it,
/// are one episode that began at the first, and the last stage's events are folded into it.
fn episodes(pattern: &Pattern, episode: &Episode, number: u16, index: &Index<'_>, instances: Vec<Instance>) -> Vec<StoryMatch> {
    let trigger = pattern.stages.len() - 1;
    let mut matches: Vec<StoryMatch> = Vec::new();
    let mut open = HashMap::<Vec<Value>, (usize, u32)>::new();
    for instance in instances {
        let key = identity(pattern, &instance.env);
        let event = index.meta(*instance.events.last().expect("an instance has its trigger"));
        let value = pattern.stages[trigger].roster.and_then(|variable| instance.env[variable].clone());
        if let Some((at, last)) = open.get_mut(&key) && event.time.0 - *last <= episode.gap_minutes {
            let fold = matches[*at].folds.iter_mut().find(|fold| usize::from(fold.stage) == trigger).expect("an episode folds its last stage");
            fold.entries.push((event.id, value));
            *last = event.time.0;
            continue;
        }
        let mut found = staged(pattern, number, index, instance);
        found.folds.retain(|fold| usize::from(fold.stage) != trigger);
        found.folds.push(Fold { stage: u16::try_from(trigger).expect("a pattern has few stages"), entries: vec![(event.id, value)] });
        open.insert(key, (matches.len(), event.time.0));
        matches.push(found);
    }
    for matched in &mut matches { rest_on_folds(index, matched); }
    matches
}

fn matches_of(program: &Program, number: u16, index: &Index<'_>, instances: Vec<Instance>, progress: &mut HashMap<u32, Progress>) -> Vec<StoryMatch> {
    let pattern = &program.patterns[usize::from(number)];
    if let Some(counted) = &pattern.tally { return tally(pattern, counted, number, index, instances, progress); }
    if let Some(episode) = &pattern.episode { return episodes(pattern, episode, number, index, instances); }
    instances.into_iter().map(|instance| { let mut matched = staged(pattern, number, index, instance); rest_on_folds(index, &mut matched); matched }).collect()
}

/// Rebuilds every match from a whole chronicle. Events must be in chronicle order, each
/// must satisfy its kind's schema, and a cause must be an earlier event. Matches are
/// ordered by completing event, then storylet, then cast.
pub fn recognise(program: &Program, events: &[Event]) -> Result<Vec<StoryMatch>, StoryError> {
    recognise_source(program, &events)
}

/// Recognises matches from a stable random-access event source.
pub fn recognise_source(program: &Program, events: &dyn EventSource) -> Result<Vec<StoryMatch>, StoryError> {
    let index = Index::build(program, events)?;
    let mut matches = Vec::new();
    for (number, pattern) in program.patterns.iter().enumerate() {
        let mut search = Search { program, pattern, index: &index, diagnose: false, trace: None, bindings: Vec::new() };
        let instances = search.instances(&vec![None; pattern.variables.len()], |_, _| {});
        matches.extend(matches_of(program, number as u16, &index, instances, &mut HashMap::new()));
    }
    matches.sort_by_cached_key(|matched| (index.position(matched.completed), matched.pattern, matched.cast.clone()));
    // A match is a repeat when one of the same identity that was not itself a repeat
    // completed less than the storylet's cooldown before it.
    let mut told = HashMap::<(u16, Vec<Value>), u32>::new();
    for matched in &mut matches {
        // An episode ends by its gap, and folds what repeats it.
        if program.patterns[usize::from(matched.pattern)].episode.is_some() { continue; }
        let time = index.meta(index.position(matched.completed)).time.0;
        let key = (matched.pattern, matched.cast.clone());
        matched.repeat = told.get(&key).is_some_and(|last| time - last < program.definition.patterns[usize::from(matched.pattern)].cooldown_minutes);
        if !matched.repeat { told.insert(key, time); }
    }
    Ok(matches)
}

impl Program {
    /// Answers, for every event that could have completed a storylet under the given
    /// bindings, whether it did, or else the clause that stopped it where the search got
    /// furthest and the candidate that came nearest.
    pub fn why_not(&self, name: &str, events: &[Event], bindings: &BTreeMap<String, Value>) -> Result<Vec<WhyNot>, StoryError> {
        let number = self.pattern_id(name).ok_or_else(|| StoryError(format!("unknown storylet `{name}`")))?;
        let pattern = &self.patterns[usize::from(number)];
        let mut given = vec![None; pattern.variables.len()];
        for (variable, value) in bindings {
            let at = pattern.variables.iter().position(|known| known == variable).ok_or_else(|| StoryError(format!("storylet `{name}` has no variable `{variable}`")))?;
            given[at] = Some(value.clone());
        }
        let index = Index::build(self, &events)?;
        let mut search = Search { program: self, pattern, index: &index, diagnose: true, trace: None, bindings: Vec::new() };
        let mut traces = Vec::new();
        let instances = search.instances(&given, |event, trace| traces.push((event, trace)));
        let mut progress = HashMap::new();
        let found = matches_of(self, number, &index, instances, &mut progress);
        let matched: HashSet<EventId> = found.iter().map(|matched| matched.completed).collect();
        // The events an episode folded in are matches of it, but not where it began.
        let folded: HashMap<EventId, EventId> = found.iter().flat_map(|matched| matched.folds.iter().filter(|fold| usize::from(fold.stage) + 1 == pattern.stages.len() && pattern.episode.is_some())
            .flat_map(move |fold| fold.entries.iter().skip(1).map(move |(event, _)| (*event, matched.completed)))).collect();
        let source = &self.definition.patterns[usize::from(number)];
        Ok(traces.into_iter().map(|(at, trace)| {
            let event = index.meta(at).id;
            if matched.contains(&event) { return WhyNot { event, matched: true, stopped_at: None, nearest: None, detail: "matched".into() }; }
            if let Some(began) = folded.get(&event) { return WhyNot { event, matched: false, stopped_at: Some("episode".into()), nearest: Some(*began), detail: format!("one more of the episode that began at event {}", began.0) }; }
            match (progress.get(&at), trace) {
                (Some(Progress::Latched(first)), _) => WhyNot { event, matched: false, stopped_at: Some("tally".into()), nearest: Some(index.meta(*first).id), detail: "its key had already matched".into() },
                (Some(Progress::Counted(count)), _) => { let tally = source.tally.as_ref().expect("only a tally counts"); WhyNot { event, matched: false, stopped_at: Some("tally".into()), nearest: None, detail: format!("{count} of {} {}", tally.at_least, if tally.distinct.is_some() { "distinct" } else { "instances" }) } }
                (None, Some(trace)) => WhyNot { event, matched: false, stopped_at: Some(trace.stopped_at), nearest: trace.nearest, detail: trace.detail },
                (None, None) => WhyNot { event, matched: false, stopped_at: None, nearest: None, detail: "its cast is not what the storylet reads it as".into() },
            }
        }).collect())
    }
}
