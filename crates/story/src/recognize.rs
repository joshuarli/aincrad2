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
    columns: Vec<Column>,
}

const PROJECTION_BUDGET: usize = 1024 * 1024 * 1024;

const COLUMN_CHUNK_ROWS: usize = 256;

type ColumnChunks = Box<[Option<Box<[u8]>>]>;
type GroupRows = Box<[Option<Box<[u32]>>]>;
type GroupChunks = Box<[Option<GroupRows>]>;
struct Column { kind: KindId, access: Access, value_type: Type, width: usize, uses: usize, chunks: Option<ColumnChunks>, groups: Option<GroupChunks>, charged: usize }

fn expression_reads(expr: &Expr, stage: Option<usize>, field: usize) -> bool {
    match expr {
        Expr::Field { stage: found, field: at } => *found == stage && *at == field,
        Expr::Compare(_, a, b) | Expr::Member(a, b) => expression_reads(a, stage, field) || expression_reads(b, stage, field),
        Expr::And(parts) | Expr::Or(parts) => parts.iter().any(|part| expression_reads(part, stage, field)),
        Expr::Not(part) | Expr::In(_, part) => expression_reads(part, stage, field),
        Expr::Const(_) | Expr::Var(_) => false,
    }
}

fn stage_access(stage: &Stage, field: usize, kind: KindId) -> Option<Access> {
    let position = if stage.kinds.is_empty() { 0 } else { stage.kinds.iter().position(|known| *known == kind)? };
    Some(stage.fields[field].2[position])
}

fn uses(program: &Program, kind: KindId, access: Access) -> usize {
    program.patterns.iter().map(|pattern| {
        let positive = pattern.stages.iter().enumerate().filter(|(at, stage)| stage.fields.iter().enumerate().any(|(field, _)| {
            stage_access(stage, field, kind) == Some(access) && (stage.binds.iter().any(|bind| bind.field == field)
                || stage.pairs.iter().any(|pair| pair.fields.contains(&field))
                || pattern.filters.iter().any(|filter| expression_reads(&filter.expr, Some(*at), field))
                || pattern.negatives.iter().any(|negative| negative.filters.iter().any(|expr| expression_reads(expr, Some(*at), field))))
        })).count();
        let negative = pattern.negatives.iter().filter(|negative| negative.stage.fields.iter().enumerate().any(|(field, _)| {
            stage_access(&negative.stage, field, kind) == Some(access) && (negative.stage.binds.iter().any(|bind| bind.field == field)
                || negative.stage.pairs.iter().any(|pair| pair.fields.contains(&field))
                || negative.filters.iter().any(|expr| expression_reads(expr, None, field)))
        })).count();
        positive + negative
    }).sum()
}

fn column_specs(program: &Program) -> impl Iterator<Item = (KindId, Access, Type, usize, usize)> + '_ {
    program.schemas.iter().enumerate().flat_map(|(kind, schema)| {
        let kind = KindId(kind as u16);
        std::iter::once((kind, Access::Place, Type::Any, 7)).chain(schema.fields.iter().enumerate().flat_map(move |(slot, (_, value_type, _))| {
            let slot = u16::try_from(slot).ok();
            let scalar = slot.and_then(|slot| match value_type {
                Type::Number | Type::Id(_) => Some((kind, Access::Slot(slot), *value_type, 5)),
                Type::Group(_, max) => Some((kind, Access::Slot(slot), *value_type, 3 + usize::from(*max) * 4)),
                _ => None,
            });
            let fact = slot.filter(|_| matches!(value_type, Type::Fact));
            std::iter::once(scalar).chain((0..3).map(move |part| fact.map(|slot| (kind, Access::Part(slot, part), Type::Any, 7)))).flatten()
        }))
    }).filter_map(|(kind, access, value_type, width)| {
        let uses = uses(program, kind, access);
        (uses != 0).then_some((kind, access, value_type, width, uses))
    })
}

impl Column {
    fn discard(&mut self, remaining: &mut usize) {
        *remaining += self.charged;
        self.chunks = None;
        self.groups = None;
        self.charged = 0;
    }

    fn write(&mut self, row: usize, event: &Event, total: usize, remaining: &mut usize) {
        if matches!(self.value_type, Type::Group(_, max) if max > 64) {
            let Some(groups) = &mut self.groups else { return; };
            let chunk = row / COLUMN_CHUNK_ROWS;
            if groups[chunk].is_none() {
                let rows = (total - chunk * COLUMN_CHUNK_ROWS).min(COLUMN_CHUNK_ROWS);
                let Some(size) = rows.checked_mul(std::mem::size_of::<Option<Box<[u32]>>>()) else { self.discard(remaining); return; };
                if size > *remaining { self.discard(remaining); return; }
                groups[chunk] = Some(vec![None; rows].into_boxed_slice());
                self.charged += size;
                *remaining -= size;
            }
            let Access::Slot(slot) = self.access else { unreachable!() };
            if let Some(Value::Group(members)) = &event.values[usize::from(slot)] {
                let Some(size) = members.len().checked_mul(std::mem::size_of::<u32>()) else { self.discard(remaining); return; };
                if size > *remaining { self.discard(remaining); return; }
                let mut ids = vec![0u32; members.len()].into_boxed_slice();
                for (id, member) in ids.iter_mut().zip(members) { *id = member.id; }
                groups[chunk].as_mut().unwrap()[row % COLUMN_CHUNK_ROWS] = Some(ids);
                self.charged += size;
                *remaining -= size;
            }
            return;
        }
        let part = match self.access {
            Access::Part(slot, part) => match &event.values[usize::from(slot)] {
                Some(Value::Fact(parts)) => parts.get(usize::from(part)),
                _ => None,
            },
            _ => None,
        };
        if matches!(self.access, Access::Part(..)) && matches!(part, Some(Value::Fact(_) | Value::Group(_))) {
            *remaining += self.charged;
            self.chunks = None;
            self.charged = 0;
            return;
        }
        let Some(chunks) = &mut self.chunks else { return; };
        let chunk = row / COLUMN_CHUNK_ROWS;
        if chunks[chunk].is_none() {
            let rows = (total - chunk * COLUMN_CHUNK_ROWS).min(COLUMN_CHUNK_ROWS);
            let Some(size) = rows.checked_mul(self.width) else { *remaining += self.charged; self.chunks = None; self.charged = 0; return; };
            if size > *remaining { *remaining += self.charged; self.chunks = None; self.charged = 0; return; }
            chunks[chunk] = Some(vec![0; size].into_boxed_slice());
            self.charged += size;
            *remaining -= size;
        }
        let offset = (row % COLUMN_CHUNK_ROWS) * self.width;
        let bytes = &mut chunks[chunk].as_mut().expect("a retained chunk was allocated")[offset..offset + self.width];
        let value = match self.access {
            Access::Place => {
                bytes[0] = 1;
                bytes[1..5].copy_from_slice(&event.place.id.to_le_bytes());
                bytes[5..7].copy_from_slice(&event.place.domain.0.to_le_bytes());
                return;
            }
            Access::Slot(slot) => event.values[usize::from(slot)].as_ref(),
            Access::Part(..) => {
                match part {
                    None => {},
                    Some(Value::Number(number)) => { bytes[0] = 1; bytes[1..5].copy_from_slice(&number.to_le_bytes()); }
                    Some(Value::Bool(value)) => { bytes[0] = 2; bytes[1] = u8::from(*value); }
                    Some(Value::Entity(entity)) => { bytes[0] = 3; bytes[1..5].copy_from_slice(&entity.id.to_le_bytes()); bytes[5..7].copy_from_slice(&entity.domain.0.to_le_bytes()); }
                    Some(Value::Event(id)) => { bytes[0] = 4; bytes[1..5].copy_from_slice(&id.0.to_le_bytes()); }
                    Some(Value::Fact(_) | Value::Group(_)) => unreachable!(),
                }
                return;
            }
            _ => unreachable!(),
        };
        match value {
            Some(Value::Number(number)) => { bytes[0] = 1; bytes[1..5].copy_from_slice(&number.to_le_bytes()); }
            Some(Value::Entity(entity)) => { bytes[0] = 1; bytes[1..5].copy_from_slice(&entity.id.to_le_bytes()); }
            Some(Value::Group(members)) => {
                bytes[0] = 1;
                bytes[1..3].copy_from_slice(&(members.len() as u16).to_le_bytes());
                for (member, id) in members.iter().zip(bytes[3..].chunks_exact_mut(4)) { id.copy_from_slice(&member.id.to_le_bytes()); }
            }
            None => {}
            _ => unreachable!("validated scalar column"),
        }
    }

    fn read(&self, row: usize) -> Option<Value> {
        if let Type::Group(domain, max) = self.value_type && max > 64 {
            let groups = self.groups.as_ref().expect("a retained column has groups");
            return groups[row / COLUMN_CHUNK_ROWS].as_ref().expect("a retained row was allocated")[row % COLUMN_CHUNK_ROWS].as_ref()
                .map(|ids| Value::Group(ids.iter().map(|id| EntityId { domain, id: *id }).collect()));
        }
        let chunks = self.chunks.as_ref().expect("a retained column has chunks");
        let offset = (row % COLUMN_CHUNK_ROWS) * self.width;
        let bytes = &chunks[row / COLUMN_CHUNK_ROWS].as_ref().expect("a retained row was allocated")[offset..offset + self.width];
        if bytes[0] == 0 { return None; }
        if matches!(self.access, Access::Part(..)) {
            return Some(match bytes[0] {
                1 => Value::Number(i32::from_le_bytes(bytes[1..5].try_into().unwrap())),
                2 => Value::Bool(bytes[1] != 0),
                3 => Value::Entity(EntityId { domain: DomainId(u16::from_le_bytes(bytes[5..7].try_into().unwrap())), id: u32::from_le_bytes(bytes[1..5].try_into().unwrap()) }),
                4 => Value::Event(EventId(u32::from_le_bytes(bytes[1..5].try_into().unwrap()))),
                _ => unreachable!(),
            });
        }
        if let Type::Group(domain, _) = self.value_type {
            let len = usize::from(u16::from_le_bytes(bytes[1..3].try_into().unwrap()));
            return Some(Value::Group(bytes[3..3 + len * 4].chunks_exact(4).map(|id| EntityId { domain, id: u32::from_le_bytes(id.try_into().unwrap()) }).collect()));
        }
        let payload = u32::from_le_bytes(bytes[1..5].try_into().unwrap());
        match self.value_type {
            Type::Number => Some(Value::Number(payload as i32)),
            Type::Id(domain) => Some(Value::Entity(EntityId { domain, id: payload })),
            Type::Any => Some(Value::Entity(EntityId { domain: DomainId(u16::from_le_bytes(bytes[5..7].try_into().unwrap())), id: payload })),
            _ => unreachable!(),
        }
    }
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
        Self::build_with_budget(program, events, PROJECTION_BUDGET)
    }

    fn build_with_budget(program: &Program, events: &'a dyn EventSource, budget: usize) -> Result<Self, StoryError> {
        Self::build_with_policy(program, events, budget, false)
    }

    fn build_with_policy(program: &Program, events: &'a dyn EventSource, budget: usize, drain_after_error: bool) -> Result<Self, StoryError> {
        let directory = column_specs(program).count().min(budget / std::mem::size_of::<Column>());
        let mut columns = Vec::<Column>::with_capacity(directory);
        let mut remaining = budget.saturating_sub(columns.capacity() * std::mem::size_of::<Column>());
        for (kind, access, value_type, width, uses) in column_specs(program) {
            let at = columns.partition_point(|column| (std::cmp::Reverse(column.uses), column.kind, column.access) < (std::cmp::Reverse(uses), kind, access));
            if at >= directory { continue; }
            if columns.len() == directory { columns.pop(); }
            columns.insert(at, Column { kind, access, value_type, width, uses, chunks: None, groups: None, charged: 0 });
        }
        columns.retain_mut(|column| {
            let count = events.len() / COLUMN_CHUNK_ROWS + usize::from(events.len() % COLUMN_CHUNK_ROWS != 0);
            let entry = if matches!(column.value_type, Type::Group(_, max) if max > 64) { std::mem::size_of::<Option<GroupRows>>() } else { std::mem::size_of::<Option<Box<[u8]>>>() };
            let Some(size) = count.checked_mul(entry) else { return false; };
            if size > remaining { return false; }
            if matches!(column.value_type, Type::Group(_, max) if max > 64) { column.groups = Some(vec![None; count].into_boxed_slice()); }
            else { column.chunks = Some(vec![None; count].into_boxed_slice()); }
            column.charged = size;
            remaining -= size;
            true
        });
        columns.sort_unstable_by_key(|column| (column.kind, column.access));
        let mut lookups = vec![Vec::new(); program.schemas.len()];
        for (kind, access) in &program.lookups { lookups[usize::from(kind.0)].push(*access); }
        let mut index = Self { metadata: Vec::with_capacity(events.len()), causes: Vec::new(), events, ids: Vec::with_capacity(events.len()), by_kind: vec![Vec::new(); program.schemas.len()], keyed: HashMap::new(), columns };
        let mut seen = HashMap::with_capacity(events.len());
        let mut previous = None;
        let mut first_error = None;
        for position in 0..events.len() {
            let event = events.event(position);
            if first_error.is_some() { continue; }
            let result = (|| -> Result<(), StoryError> {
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
                match seen.entry(event.id) {
                    hashbrown::hash_map::Entry::Occupied(_) => return Err(wrong("occurs more than once".into())),
                    hashbrown::hash_map::Entry::Vacant(entry) => { entry.insert(at); }
                }
                previous = Some((event.time, event.id));
                let start = index.causes.len();
                index.causes.extend_from_slice(&event.causes);
                index.metadata.push(EventMeta { id: event.id, time: event.time, kind: event.kind, causes: start..index.causes.len() });
                let row = index.by_kind[usize::from(event.kind.0)].len();
                let from = index.columns.partition_point(|column| column.kind < event.kind);
                let to = index.columns.partition_point(|column| column.kind <= event.kind);
                for column in &mut index.columns[from..to] { column.write(row, &event, events.len(), &mut remaining); }
                index.by_kind[usize::from(event.kind.0)].push(at);
                for access in &lookups[usize::from(event.kind.0)] {
                    let keys = match read(&event, *access) { Some(Value::Group(members)) => members.into_iter().map(Value::Entity).collect(), Some(value) => vec![value], None => Vec::new() };
                    for key in keys { index.keyed.entry((event.kind, *access)).or_default().entry(key).or_default().push(at); }
                }
                Ok(())
            })();
            if let Err(error) = result {
                if !drain_after_error { return Err(error); }
                first_error = Some(error);
            }
        }
        if let Some(error) = first_error { return Err(error); }
        index.columns.retain(|column| column.chunks.is_some() || column.groups.is_some());
        index.ids = seen.into_iter().collect();
        index.ids.sort_unstable_by_key(|(id, _)| *id);
        Ok(index)
    }

    fn position(&self, id: EventId) -> u32 { self.ids[self.ids.binary_search_by_key(&id, |(known, _)| *known).expect("a recorded cause is an event of the chronicle")].1 }
    fn event(&self, at: u32) -> Cow<'_, Event> { self.events.event_fields(at as usize) }
    fn meta(&self, at: u32) -> &EventMeta { &self.metadata[at as usize] }
    fn causes(&self, at: u32) -> &[EventId] { &self.causes[self.meta(at).causes.clone()] }

    fn source_backed(&self, stage: &Stage, field: usize, at: u32) -> bool {
        let kind = self.meta(at).kind;
        let access = stage_access(stage, field, kind).expect("a candidate has a stage kind");
        !matches!(access, Access::Event | Access::Time)
            && self.columns.binary_search_by_key(&(kind, access), |column| (column.kind, column.access)).is_err()
    }

    fn field_cached<'b>(&'b self, stage: &Stage, field: usize, at: u32, source: &std::cell::OnceCell<Cow<'b, Event>>) -> Option<Value> {
        if self.source_backed(stage, field, at) {
            let access = stage_access(stage, field, self.meta(at).kind).expect("a candidate has a stage kind");
            return read(source.get_or_init(|| self.event(at)), access);
        }
        self.field(stage, field, at)
    }

    fn field(&self, stage: &Stage, field: usize, at: u32) -> Option<Value> {
        let meta = self.meta(at);
        let access = stage_access(stage, field, meta.kind).expect("a candidate has a stage kind");
        match access {
            Access::Event => return Some(Value::Event(meta.id)),
            Access::Time => return i32::try_from(meta.time.0).ok().map(Value::Number),
            _ => {}
        }
        if let Ok(column) = self.columns.binary_search_by_key(&(meta.kind, access), |column| (column.kind, column.access)) {
            let column = &self.columns[column];
            let row = self.by_kind[usize::from(meta.kind.0)].binary_search(&at).expect("event belongs to its kind");
            return column.read(row);
        }
        read(&self.event(at), access)
    }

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

fn scalar_bindings(stage: &Stage) -> bool {
    stage.fields.len() <= BINDING_CACHE_FIELDS && stage.binds.iter().map(|bind| bind.field)
        .chain(stage.pairs.iter().flat_map(|pair| pair.fields))
        .all(|field| matches!(stage.fields[field].1, Type::Number | Type::Bool | Type::Id(_) | Type::Event))
}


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
    fn binding_values(&mut self, at: usize, stage: &Stage, event: u32, filter_fields: bool) -> Option<Vec<Option<Value>>> {
        let kind = self.index.meta(event).kind;
        let schema = &self.program.schemas[usize::from(kind.0)];
        let scalar_sources = stage.fields.iter().enumerate().filter(|(_, (_, value_type, _))| matches!(value_type, Type::Number | Type::Bool | Type::Id(_) | Type::Event)).all(|(field, _)| {
            match stage_access(stage, field, kind) {
                Some(Access::Event | Access::Time | Access::Place) => true,
                Some(Access::Slot(slot)) => schema.fields.get(usize::from(slot)).is_some_and(|(_, value_type, _)| matches!(value_type, Type::Number | Type::Bool | Type::Id(_) | Type::Event)),
                Some(Access::Part(..)) | None => false,
            }
        });
        let bindings = stage.binds.iter().map(|bind| bind.field).chain(stage.pairs.iter().flat_map(|pair| pair.fields));
        let filter_fields = stage.fields.iter().enumerate().filter(|(_, (_, value_type, _))| filter_fields && matches!(value_type, Type::Number | Type::Bool | Type::Id(_) | Type::Event)).map(|(field, _)| field);
        if !scalar_bindings(stage) || !scalar_sources || !bindings.chain(filter_fields).any(|field| self.index.source_backed(stage, field, event)) { return None; }
        let slot = (event as usize).wrapping_mul(17).wrapping_add(at.wrapping_mul(683)) % BINDING_CACHE_SLOTS;
        if let Some(Some(known)) = self.bindings.get(slot) && known.stage == at && known.event == event { return Some(known.values.clone()); }
        let typed = self.index.event(event);
        let mut values = vec![None; stage.fields.len()];
        for (field, (_, value_type, _)) in stage.fields.iter().enumerate() {
            if matches!(value_type, Type::Number | Type::Bool | Type::Id(_) | Type::Event) { values[field] = field_of(stage, field, &typed); }
        }
        if self.bindings.is_empty() { self.bindings.resize_with(BINDING_CACHE_SLOTS, || None); }
        self.bindings[slot] = Some(BindingFields { stage: at, event, values: values.clone() });
        Some(values)
    }

    fn note(&mut self, depth: usize, stopped_at: &str, nearest: Option<u32>, detail: impl FnOnce() -> String) {
        if self.diagnose && self.trace.as_ref().is_none_or(|trace| depth > trace.depth) {
            self.trace = Some(Trace { depth, stopped_at: stopped_at.to_owned(), nearest: nearest.map(|at| self.index.meta(at).id), detail: detail() });
        }
    }

    /// The value of a filter's expression, or nothing where it reads what an event lacks.
    fn value(&self, expr: &Expr, env: &Env, bound: &[u32], trying: Option<&dyn Fn(usize) -> Option<Value>>) -> Option<Value> {
        eval(&self.program.tables, expr, env, &|stage, field| match stage {
            Some(stage) => self.index.field(&self.pattern.stages[stage], field, bound[stage]),
            None => trying?(field)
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
        let values = self.binding_values(at, stage, event, false);
        let source = std::cell::OnceCell::new();
        for bind in &stage.binds {
            envs = bind_value(bind, values.as_ref().map_or_else(|| index.field_cached(stage, bind.field, event, &source), |values| values[bind.field].clone()), envs);
            if envs.is_empty() { self.note(depth, &stage.name, Some(event), || format!("{} is not {}", stage.fields[bind.field].0, bind.vars.iter().map(|variable| pattern.variables[*variable].as_str()).collect::<Vec<_>>().join(", "))); return envs; }
        }
        if !stage.pairs.is_empty() {
            envs = bind_pair_values(stage, envs, |field| values.as_ref().map_or_else(|| index.field_cached(stage, field, event, &source), |values| values[field].clone()));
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
            let happened = index.keyed(&negative.stage, *field, key, Some(bound[negative.between[0]]), bound[negative.between[1]]).into_iter().find(|candidate| {
                let values = self.binding_values(pattern.stages.len() + at, &negative.stage, *candidate, true);
                let source = std::cell::OnceCell::new();
                let field = |field: usize| {
                    if let Some(values) = &values && matches!(negative.stage.fields[field].1, Type::Number | Type::Bool | Type::Id(_) | Type::Event) { return values[field].clone(); }
                    index.field_cached(&negative.stage, field, *candidate, &source)
                };
                let mut envs = vec![env.clone()];
                for bind in &negative.stage.binds { envs = bind_value(bind, field(bind.field), envs); }
                envs.iter().any(|env| negative.filters.iter().all(|filter| self.value(filter, env, bound, Some(&field)) == Some(Value::Bool(true))))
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
    Ok(recognise_index(program, &index))
}

/// Recognises a source while deferring the first event validation error until every
/// full event has been read once in ordinal order during indexing. After an error,
/// later full events are still read but are not validated or indexed; a panic while
/// reading them propagates instead of returning the saved error. On success,
/// recognition may read `event_fields` as usual, whose default calls `event` again.
/// Index allocation and earlier indexing can panic before later events are read,
/// unlike materializing all events before recognition.
pub fn recognise_source_deferred_validation(program: &Program, events: &dyn EventSource) -> Result<Vec<StoryMatch>, StoryError> {
    let index = Index::build_with_policy(program, events, PROJECTION_BUDGET, true)?;
    Ok(recognise_index(program, &index))
}

fn recognise_index(program: &Program, index: &Index<'_>) -> Vec<StoryMatch> {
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
    matches
}

impl Program {
    /// Answers, for every event that could have completed a storylet under the given
    /// bindings, whether it did, or else the clause that stopped it where the search got
    /// furthest and the candidate that came nearest.
    pub fn why_not(&self, name: &str, events: &[Event], bindings: &BTreeMap<String, Value>) -> Result<Vec<WhyNot>, StoryError> {
        self.why_not_with_budget(name, events, bindings, PROJECTION_BUDGET)
    }

    fn why_not_with_budget(&self, name: &str, events: &[Event], bindings: &BTreeMap<String, Value>, budget: usize) -> Result<Vec<WhyNot>, StoryError> {
        let number = self.pattern_id(name).ok_or_else(|| StoryError(format!("unknown storylet `{name}`")))?;
        let pattern = &self.patterns[usize::from(number)];
        let mut given = vec![None; pattern.variables.len()];
        for (variable, value) in bindings {
            let at = pattern.variables.iter().position(|known| known == variable).ok_or_else(|| StoryError(format!("storylet `{name}` has no variable `{variable}`")))?;
            given[at] = Some(value.clone());
        }
        let index = Index::build_with_budget(self, &events, budget)?;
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

#[cfg(test)]
mod projection_tests {
    use super::*;
    use crate::tests::{Chronicle, DAY, PERSON, definition, of, pattern, person, stage};

    #[test]
    fn deferred_validation_drains_full_events_and_preserves_first_error() {
        use std::cell::RefCell;
        struct Traced<'a> { events: &'a [Event], calls: RefCell<Vec<(&'static str, usize)>>, panic_at: Option<usize> }
        impl EventSource for Traced<'_> {
            fn len(&self) -> usize { self.events.len() }
            fn event(&self, at: usize) -> Cow<'_, Event> {
                self.calls.borrow_mut().push(("event", at));
                if self.panic_at == Some(at) { panic!("conversion {at}"); }
                Cow::Borrowed(&self.events[at])
            }
            fn event_fields(&self, at: usize) -> Cow<'_, Event> {
                self.calls.borrow_mut().push(("fields", at));
                Cow::Borrowed(&self.events[at])
            }
        }
        let program = Program::build(definition(vec![pattern("quarrel", vec![stage("event", &["quarrel"], &[("who", &["p"])], &[], &[])], &["p"])])).unwrap();
        let mut log = Chronicle { program: &program, events: Vec::new() };
        for at in 0..4 { log.add("quarrel", at, vec![Some(person(at))], &[]); }
        fn source(events: &[Event], panic_at: Option<usize>) -> Traced<'_> { Traced { events, calls: RefCell::new(Vec::new()), panic_at } }
        let valid = source(&log.events, None);
        let expected = recognise(&program, &log.events).unwrap();
        assert!(!expected.is_empty());
        assert_eq!(recognise_source_deferred_validation(&program, &valid).unwrap(), expected);
        let generic_valid = source(&log.events, None);
        assert_eq!(recognise_source(&program, &generic_valid).unwrap(), expected);
        assert_eq!(*valid.calls.borrow(), *generic_valid.calls.borrow());
        let full_calls: Vec<_> = valid.calls.borrow().iter().filter(|(kind, _)| *kind == "event").copied().collect();
        assert_eq!(full_calls, [("event", 0), ("event", 1), ("event", 2), ("event", 3)]);

        for (case, message) in [(0, "unknown chronicle kind"), (1, "not in chronicle order"), (2, "does not give the fields"), (3, "lacks `who`"), (4, "wrong type"), (5, "declares none"), (6, "not an earlier event"), (7, "occurs more than once")] {
            let mut invalid = log.events.clone();
            match case {
                0 => invalid[1].kind = KindId(u16::MAX),
                1 => invalid[1].time = SimTime(0),
                2 => invalid[1].values.clear(),
                3 => invalid[1].values[0] = None,
                4 => invalid[1].values[0] = Some(Value::Number(1)),
                5 => invalid[1].causes.push(EventId(0)),
                6 => { invalid[1].kind = program.kind_id("left").unwrap(); invalid[1].values.push(Some(of(4, 1))); invalid[1].causes.push(EventId(2)); }
                7 => invalid[1].id = invalid[0].id,
                _ => unreachable!(),
            }
            if case == 1 { invalid[1].id = invalid[0].id; }
            invalid[2].kind = KindId(u16::MAX);
            let generic = source(&invalid, None);
            let first = recognise_source(&program, &generic).unwrap_err();
            assert!(first.0.contains(message), "{case}: {first}");
            assert_eq!(*generic.calls.borrow(), [("event", 0), ("event", 1)]);
            let deferred = source(&invalid, None);
            assert_eq!(recognise_source_deferred_validation(&program, &deferred), Err(first));
            assert_eq!(*deferred.calls.borrow(), [("event", 0), ("event", 1), ("event", 2), ("event", 3)]);
            let panicking = source(&invalid, Some(3));
            let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| recognise_source_deferred_validation(&program, &panicking))).unwrap_err();
            assert_eq!(failure.downcast_ref::<String>().map(String::as_str), Some("conversion 3"));
            assert_eq!(*panicking.calls.borrow(), [("event", 0), ("event", 1), ("event", 2), ("event", 3)]);
        }
    }

    #[test]
    fn wide_scalar_alias_does_not_cache_a_nested_fact() {
        let mut spec=definition(vec![pattern("wide",vec![stage("found",&["wide"],&[("who",&["p"])],&["eq(late-number, late-number)"],&[])],&["p"])]);
        let mut fields=vec![FieldDef {name:"who".into(),value_type:ValueType::Id("person".into()),optional:false},FieldDef {name:"fact".into(),value_type:ValueType::Fact,optional:false}];
        fields.extend((2..65537).map(|at|FieldDef {name:format!("unused-{at}"),value_type:ValueType::Fact,optional:true}));
        fields.push(FieldDef {name:"late-number".into(),value_type:ValueType::Number,optional:true});
        spec.schemas.push(SchemaDef {kind:"wide".into(),fields,caused:false});
        let program=Program::build(spec).unwrap();
        let mut values=vec![None;65538];
        values[0]=Some(person(1));values[1]=Some(Value::Fact(vec![of(2,7),Value::Group(vec![crate::model::EntityId {domain:DomainId(PERSON),id:1}])]));
        let mut log=Chronicle {program:&program,events:Vec::new()};log.add("wide",0,values,&[]);
        let source=log.events.as_slice();let index=Index::build_with_budget(&program,&source,0).unwrap();
        let pattern=&program.patterns[0];let mut search=Search {program:&program,pattern,index:&index,diagnose:false,trace:None,bindings:Vec::new()};
        assert!(search.binding_values(0,&pattern.stages[0],0,false).is_none());
        assert_eq!(recognise_index(&program,&index).len(),1);
    }

    #[test]
    fn wide_unused_scalar_slot_does_not_alias_a_fact_field() {
        let mut spec=definition(vec![pattern("fact",vec![stage("found",&["wide"],&[("what",&["f"]),("who",&["p"])],&[],&[])],&["p"])]);
        let mut fields=vec![FieldDef {name:"what".into(),value_type:ValueType::Fact,optional:false},FieldDef {name:"who".into(),value_type:ValueType::Id("person".into()),optional:false}];
        fields.extend((2..65536).map(|at|FieldDef {name:format!("unused-{at}"),value_type:ValueType::Fact,optional:true}));
        fields.push(FieldDef {name:"late-number".into(),value_type:ValueType::Number,optional:true});
        spec.schemas.push(SchemaDef {kind:"wide".into(),fields,caused:false});
        let program=Program::build(spec).unwrap();
        let mut values=vec![None;65537];
        values[0]=Some(Value::Fact(vec![of(2,7)]));values[1]=Some(person(1));
        let mut log=Chronicle {program:&program,events:Vec::new()};
        log.add("wide",0,values,&[]);
        let source=log.events.as_slice();
        let baseline=Index::build_with_budget(&program,&source,0).unwrap();
        let expected=recognise_index(&program,&baseline);
        assert_eq!(expected.len(),1);
        assert_eq!(recognise(&program,&log.events).unwrap(),expected);
    }

    #[test]
    fn fact_part_slots_at_and_beyond_u16_limit_match_whole_event_access() {
        let mut def = definition(vec![pattern("edge", vec![stage("found", &["wide"], &[("who", &["p"])], &["eq(beyond-first, beyond-first)"], &[])], &["p"])]);
        let mut fields = vec![FieldDef { name: "who".into(), value_type: ValueType::Id("person".into()), optional: false }];
        fields.extend((1..=usize::from(u16::MAX)).map(|at| FieldDef { name: format!("unused-{at}"), value_type: ValueType::Fact, optional: true }));
        fields.push(FieldDef { name: "beyond".into(), value_type: ValueType::Fact, optional: true });
        def.schemas.push(SchemaDef { kind: "wide".into(), fields, caused: false });
        let program = Program::build(def).unwrap();
        let mut values = vec![None; usize::from(u16::MAX) + 2];
        values[0] = Some(person(1));
        values[usize::from(u16::MAX) + 1] = Some(Value::Fact(vec![of(2, 1), Value::Number(-1)]));
        let mut log = Chronicle { program: &program, events: Vec::new() };
        log.add("wide", 0, values, &[]);
        let events = log.events.as_slice();
        let stage = &program.patterns[0].stages[0];
        let field = stage.fields.iter().position(|(name, _, _)| name == "beyond-first").unwrap();
        let index = Index::build_with_budget(&program, &events, PROJECTION_BUDGET).unwrap();
        assert_eq!(field_of(stage, field, &events[0]), index.field(stage, field, 0));
        assert_eq!(recognise_index(&program, &index), recognise_index(&program, &Index::build_with_budget(&program, &events, 0).unwrap()));
    }

    #[test]
    fn shared_columns_preserve_matches_diagnostics_and_budget_fallback() {
        let mut returning = pattern("return", vec![
            stage("leaving", &["left"], &[("member", &["p"]), ("company", &["g"])], &[], &[]),
            stage("joining", &["joined"], &[("member", &["p"]), ("company", &["g"])], &[], &[]),
        ], &["p", "g"]);
        returning.unless.push(NegativeDef { stage: stage("intervening", &["trade"], &[("who", &["p"])], &["eq(career, career:smith)"], &[]), between: ["leaving".into(), "joining".into()] });
        let mut second = returning.clone();
        second.name = "return-again".into();
        let fact = pattern("fact", vec![stage("learning", &["learned"], &[("learner", &["p"]), ("what", &["f"])], &[], &[])], &["p"]);
        let mut group_stage = stage("hunt", &["hunt"], &[], &[], &[]);
        group_stage.binds.push(BindDef { field: "members".into(), variables: vec!["party".into()], whole: true });
        let group = pattern("group", vec![group_stage], &["party"]);
        let mut pair_stage = stage("accusation", &["accused"], &[], &[], &[]);
        pair_stage.pairs.push(PairDef { fields: ["accuser".into(), "accused".into()], variables: ["p".into(), "q".into()] });
        let pair = pattern("pair", vec![pair_stage], &["p", "q"]);
        let mut habit = stage("habit", &["stole"], &[("thief", &["t"])], &[], &[]);
        habit.optional = true;
        habit.many = true;
        let taking = stage("taking", &["stole"], &[("thief", &["t"]), ("victim", &["v"]), ("amount", &["n"])], &[], &[(LinkKind::Within, "habit", DAY)]);
        let mut folded = pattern("folded", vec![habit, taking], &[]);
        folded.roles = vec![RoleDef { name: "thief".into(), variable: "t".into(), optional: false, many: None }, RoleDef { name: "victim".into(), variable: "v".into(), optional: false, many: None }];
        let common = pattern("common", vec![stage("joining", &["joined"], &[("member", &["p"]), ("place", &["location"]), ("time", &["n"])], &[], &[])], &["p"]);
        let program = Program::build(definition(vec![returning, second, fact, group, pair, folded, common])).unwrap();
        let mut chronicle = Chronicle { program: &program, events: Vec::new() };
        chronicle.add("left", 0, vec![Some(person(1)), Some(of(4, 1))], &[]);
        chronicle.add("trade", 1, vec![Some(person(1)), Some(of(3, 1))], &[]);
        chronicle.add("joined", 2, vec![Some(person(1)), Some(of(4, 1))], &[]);
        chronicle.add("left", 3, vec![Some(person(2)), Some(of(4, 1))], &[]);
        chronicle.add("trade", 4, vec![Some(person(2)), Some(of(3, 0))], &[]);
        chronicle.add("joined", 5, vec![Some(person(2)), Some(of(4, 1))], &[]);
        let nested = Value::Group((0..4096).map(|id| EntityId { domain: DomainId(PERSON), id }).collect());
        chronicle.add("learned", 6, vec![Some(person(3)), None, Some(Value::Fact(vec![of(2, 7), nested])), Some(Value::Number(-7))], &[]);
        chronicle.add("hunt", 7, vec![Some(Value::Group(vec![EntityId { domain: DomainId(PERSON), id: 1 }, EntityId { domain: DomainId(PERSON), id: 3 }]))], &[]);
        chronicle.add("accused", 8, vec![Some(person(3)), Some(person(1))], &[]);
        chronicle.add("stole", 9, vec![Some(person(3)), None, Some(Value::Number(-1))], &[]);
        chronicle.add("stole", 10, vec![Some(person(3)), Some(person(1)), Some(Value::Number(2))], &[]);
        chronicle.add("stole", 11, vec![Some(person(4)), Some(person(1)), Some(Value::Number(3))], &[]);
        let last = chronicle.add("joined", u32::MAX, vec![Some(person(5)), Some(of(4, 1))], &[]);
        chronicle.events[last as usize].place = EntityId { domain: DomainId(77), id: 42 };
        chronicle.events[2].place = EntityId { domain: DomainId(77), id: 19 };
        let events = &chronicle.events[..];
        let projected = Index::build_with_budget(&program, &events, PROJECTION_BUDGET).unwrap();
        let fallback = Index::build_with_budget(&program, &events, 0).unwrap();
        let tiny = Index::build_with_budget(&program, &events, std::mem::size_of::<Column>() + 5).unwrap();
        let partial_budget = column_specs(&program).count() * (std::mem::size_of::<Column>() + std::mem::size_of::<Option<Box<[u8]>>>()) + events.len() * 5;
        let partial = Index::build_with_budget(&program, &events, partial_budget).unwrap();
        let populated: Vec<_> = partial.columns.iter().filter(|column| column.chunks.as_ref().unwrap().iter().any(Option::is_some)).collect();
        assert!(!populated.is_empty() && populated.len() < column_specs(&program).count());
        let matches = recognise_index(&program, &projected);
        assert!(!matches.is_empty());
        assert!(matches.iter().any(|matched| !matched.folds.is_empty()));
        assert!(matches.iter().any(|matched| matched.pattern == 5 && matched.stage_events[0].is_none()));
        assert!(matches.iter().any(|matched| matched.pattern == 6 && matched.values.contains(&Some(of(77, 19)))));
        assert!(!matches.iter().any(|matched| matched.pattern == 6 && matched.completed == EventId(last)));
        assert!(matches.iter().any(|matched| matched.pattern == 2));
        assert!(matches.iter().any(|matched| matched.pattern == 3));
        assert!(matches.iter().any(|matched| matched.pattern == 4));
        assert_eq!(matches, recognise_index(&program, &fallback));
        assert_eq!(matches, recognise_index(&program, &tiny));
        assert_eq!(matches, recognise_index(&program, &partial));
        for name in ["return", "return-again", "fact", "group", "pair", "folded", "common"] {
            assert_eq!(program.why_not_with_budget(name, events, &BTreeMap::new(), PROJECTION_BUDGET), program.why_not_with_budget(name, events, &BTreeMap::new(), 0));
        }
        let left = program.kind_id("left").unwrap();
        assert_eq!(projected.columns.iter().filter(|column| column.kind == left && column.access == Access::Slot(0)).count(), 1);
        assert!(projected.columns.iter().all(|column| !matches!(column.value_type, Type::Fact)));
        assert!(projected.columns.iter().any(|column| matches!(column.value_type, Type::Group(..))));
        let charged = |index: &Index<'_>| index.columns.capacity() * std::mem::size_of::<Column>() + index.columns.iter().map(|column| {
            let chunks = column.chunks.as_ref().unwrap();
            let actual = chunks.len() * std::mem::size_of::<Option<Box<[u8]>>>() + chunks.iter().flatten().map(|chunk| chunk.len()).sum::<usize>();
            assert_eq!(column.charged, actual);
            actual
        }).sum::<usize>();
        assert!(charged(&projected) <= PROJECTION_BUDGET);
        assert!(charged(&tiny) <= std::mem::size_of::<Column>() + 5);
        assert!(charged(&partial) <= partial_budget);
        assert!(tiny.columns.is_empty());
        let mut invalid = chronicle.events.clone();
        invalid[4].values[0] = None;
        let invalid = &invalid[..];
        let expected_error = Index::build_with_budget(&program, &invalid, 0).err();
        assert!(expected_error.is_some());
        assert_eq!(Index::build_with_budget(&program, &invalid, PROJECTION_BUDGET).err(), expected_error);
    }

    #[test]
    fn zero_budget_segmented_bindings_keep_the_existing_cache_read_bound() {
        use std::cell::Cell;
        struct Segmented<'a> { events: &'a [Event], calls: Cell<usize>, opened: Cell<Option<usize>>, switches: Cell<usize> }
        impl EventSource for Segmented<'_> {
            fn len(&self) -> usize { self.events.len() }
            fn event(&self, at: usize) -> Cow<'_, Event> {
                self.calls.set(self.calls.get() + 1);
                let segment = at / 64;
                if self.opened.replace(Some(segment)) != Some(segment) { self.switches.set(self.switches.get() + 1); }
                Cow::Borrowed(&self.events[at])
            }
        }
        for mode in 0..3 {
            let mut returning = pattern("return", vec![
                stage("leaving", &["left"], &[("member", &["p"]), ("company", &["g"])], &[], &[]),
                stage("joining", &["joined"], &[("member", &["p"]), ("company", &["g"])], &[], &[]),
            ], &["p", "g"]);
            if mode == 1 { returning.unless.push(NegativeDef { stage: stage("intervening", &["left"], &[("member", &["p"]), ("company", &["g"])], &[], &[]), between: ["leaving".into(), "joining".into()] }); }
            if mode == 2 { returning.unless.push(NegativeDef { stage: stage("intervening", &["left"], &[("member", &["p"])], &["eq(company, g)"], &[]), between: ["leaving".into(), "joining".into()] }); }
            let program = Program::build(definition(vec![returning])).unwrap();
            let mut chronicle = Chronicle { program: &program, events: Vec::new() };
            chronicle.add("left", 0, vec![Some(person(1)), Some(of(4, 2))], &[]);
            for _ in 1..64 { chronicle.add("left", 0, vec![Some(person(1)), Some(of(4, 1))], &[]); }
            for _ in 0..64 { chronicle.add("joined", 1, vec![Some(person(1)), Some(of(4, 2))], &[]); }
            let expected = recognise(&program, &chronicle.events).unwrap();
            assert_eq!(expected.len(), 64);
            let source = Segmented { events: &chronicle.events, calls: Cell::new(0), opened: Cell::new(None), switches: Cell::new(0) };
            let index = Index::build_with_budget(&program, &source, 0).unwrap();
            assert_eq!(recognise_index(&program, &index), expected);
            let bound = [256, 319, 4288][mode];
            assert!(source.calls.get() <= bound, "mode={mode}: {} reads, bound {bound}", source.calls.get());
            eprintln!("mode={mode}: {} reads, {} switches, bound {bound}", source.calls.get(), source.switches.get());
        }
    }


    #[test]
    fn sparse_columns_grow_within_budget_and_overflow_discards_the_whole_column() {
        use std::cell::Cell;
        struct Counted<'a> { events: &'a [Event], reads: Cell<usize> }
        impl EventSource for Counted<'_> {
            fn len(&self) -> usize { self.events.len() }
            fn event(&self, at: usize) -> Cow<'_, Event> { self.reads.set(self.reads.get() + 1); Cow::Borrowed(&self.events[at]) }
        }
        let returning = pattern("return", vec![
            stage("leaving", &["left"], &[("member", &["p"]), ("company", &["g"])], &[], &[]),
            stage("joining", &["joined"], &[("member", &["p"]), ("company", &["g"])], &[], &[]),
        ], &["p", "g"]);
        let program = Program::build(definition(vec![returning])).unwrap();
        let mut chronicle = Chronicle { program: &program, events: Vec::new() };
        chronicle.add("left", 0, vec![Some(person(1)), Some(of(4, 2))], &[]);
        for _ in 0..4094 { chronicle.add("quarrel", 0, vec![Some(person(2))], &[]); }
        chronicle.add("joined", 1, vec![Some(person(1)), Some(of(4, 2))], &[]);
        let total = chronicle.events.len();
        let count = column_specs(&program).count();
        assert_eq!(count, 4);
        let chunks = total.div_ceil(COLUMN_CHUNK_ROWS);
        let budget = count * (std::mem::size_of::<Column>() + chunks * std::mem::size_of::<Option<Box<[u8]>>>() + COLUMN_CHUNK_ROWS * 5);
        assert!(budget < total * 5);
        let source = Counted { events: &chronicle.events, reads: Cell::new(0) };
        let index = Index::build_with_budget(&program, &source, budget).unwrap();
        assert_eq!(index.columns.len(), 4);
        assert_eq!(recognise_index(&program, &index), recognise(&program, &chronicle.events).unwrap());
        assert_eq!(source.reads.get(), total);
        let actual = index.columns.capacity() * std::mem::size_of::<Column>() + index.columns.iter().map(|column| {
            let chunks = column.chunks.as_ref().unwrap();
            chunks.len() * std::mem::size_of::<Option<Box<[u8]>>>() + chunks.iter().flatten().map(|chunk| chunk.len()).sum::<usize>()
        }).sum::<usize>();
        assert!(actual <= budget);

        let program = Program::build(definition(vec![pattern("quarrel", vec![stage("quarrel", &["quarrel"], &[("who", &["p"])], &[], &[])], &["p"])])).unwrap();
        let mut chronicle = Chronicle { program: &program, events: Vec::new() };
        for _ in 0..=COLUMN_CHUNK_ROWS { chronicle.add("quarrel", 0, vec![Some(person(1))], &[]); }
        let events = &chronicle.events[..];
        let budget = std::mem::size_of::<Column>() + 2 * std::mem::size_of::<Option<Box<[u8]>>>() + COLUMN_CHUNK_ROWS * 5;
        let fallback = Index::build_with_budget(&program, &events, budget).unwrap();
        assert!(fallback.columns.is_empty());
        let expected = recognise(&program, events).unwrap();
        assert_eq!(recognise_index(&program, &fallback), expected);
        let source = Counted { events, reads: Cell::new(0) };
        let retained = Index::build_with_budget(&program, &source, budget + 5).unwrap();
        assert_eq!(retained.columns.len(), 1);
        assert_eq!(recognise_index(&program, &retained), expected);
        assert_eq!(source.reads.get(), events.len());
    }

    #[test]
    fn group_columns_preserve_presence_domains_cross_kind_and_validation() {
        let member = pattern("member", vec![stage("hunt", &["hunt", "other-hunt"], &[("members", &["p"])], &["member(p, members)"], &[])], &["p"]);
        let mut whole_stage = stage("hunt", &["hunt", "other-hunt"], &[], &[], &[]);
        whole_stage.binds.push(BindDef { field: "members".into(), variables: vec!["party".into()], whole: true });
        let whole = pattern("whole", vec![whole_stage], &["party"]);
        let mut def = definition(vec![member, whole]);
        def.schemas[6].fields[0].optional = true;
        def.schemas.push(SchemaDef { kind: "other-hunt".into(), fields: vec![
            FieldDef { name: "unused".into(), value_type: ValueType::Number, optional: false },
            FieldDef { name: "members".into(), value_type: ValueType::Group { domain: "person".into(), max: 6 }, optional: true },
        ], caused: false });
        let program = Program::build(def).unwrap();
        let group = |ids: &[u32]| Some(Value::Group(ids.iter().map(|id| EntityId { domain: DomainId(PERSON), id: *id }).collect()));
        let mut log = Chronicle { program: &program, events: Vec::new() };
        log.add("hunt", 0, vec![None], &[]);
        log.add("hunt", 1, vec![group(&[])], &[]);
        log.add("hunt", 2, vec![group(&[0, 3, u32::MAX])], &[]);
        log.add("other-hunt", 3, vec![Some(Value::Number(9)), group(&[2, 4])], &[]);
        let events = log.events.as_slice();
        let projected = Index::build_with_budget(&program, &events, PROJECTION_BUDGET).unwrap();
        let fallback = Index::build_with_budget(&program, &events, 0).unwrap();
        let expected = recognise_index(&program, &fallback);
        assert_eq!(recognise_index(&program, &projected), expected);
        assert!(expected.iter().any(|m| m.completed == EventId(1) && m.cast == vec![Value::Group(vec![])]));
        assert!(!expected.iter().any(|m| m.completed == EventId(0)));
        for name in ["member", "whole"] {
            assert_eq!(program.why_not_with_budget(name, events, &BTreeMap::new(), PROJECTION_BUDGET), program.why_not_with_budget(name, events, &BTreeMap::new(), 0));
        }
        for value in [
            Value::Group((0..7).map(|id| EntityId { domain: DomainId(PERSON), id }).collect()),
            Value::Group(vec![EntityId { domain: DomainId(0), id: 1 }]),
            Value::Group(vec![EntityId { domain: DomainId(PERSON), id: 2 }, EntityId { domain: DomainId(PERSON), id: 1 }]),
            Value::Group(vec![EntityId { domain: DomainId(PERSON), id: 1 }; 2]),
        ] {
            let mut invalid = log.events.clone();
            invalid[2].values[0] = Some(value);
            let invalid = invalid.as_slice();
            let error = Index::build_with_budget(&program, &invalid, 0).err();
            assert!(error.is_some());
            assert_eq!(Index::build_with_budget(&program, &invalid, PROJECTION_BUDGET).err(), error);
        }
    }

    #[test]
    fn segmented_group_bindings_use_columns_and_fall_back_at_the_budget() {
        use std::cell::Cell;
        struct Segmented<'a> { events: &'a [Event], fields: Cell<usize> }
        impl EventSource for Segmented<'_> {
            fn len(&self) -> usize { self.events.len() }
            fn event(&self, at: usize) -> Cow<'_, Event> { Cow::Borrowed(&self.events[at]) }
            fn event_fields(&self, at: usize) -> Cow<'_, Event> { self.fields.set(self.fields.get() + 1); Cow::Borrowed(&self.events[at]) }
        }
        let mut returning = pattern("return", vec![
            stage("hunting", &["hunt"], &[("members", &["p"])], &[], &[]),
            stage("joining", &["joined"], &[("member", &["p"])], &[], &[]),
        ], &["p"]);
        returning.unless.push(NegativeDef { stage: stage("intervening", &["hunt"], &[("members", &["p"])], &["member(p, members)"], &[]), between: ["hunting".into(), "joining".into()] });
        let program = Program::build(definition(vec![returning])).unwrap();
        let group = |id| Some(Value::Group(vec![EntityId { domain: DomainId(PERSON), id }]));
        let mut log = Chronicle { program: &program, events: Vec::new() };
        log.add("hunt", 0, vec![group(1)], &[]);
        for _ in 1..64 { log.add("hunt", 0, vec![group(2)], &[]); }
        for _ in 0..64 { log.add("joined", 1, vec![Some(person(1)), Some(of(4, 2))], &[]); }
        let source = Segmented { events: &log.events, fields: Cell::new(0) };
        let projected = Index::build_with_budget(&program, &source, PROJECTION_BUDGET).unwrap();
        let expected = recognise_index(&program, &projected);
        assert_eq!(expected.len(), 64);
        assert_eq!(source.fields.get(), 0);
        let fallback = Index::build_with_budget(&program, &source, 0).unwrap();
        assert_eq!(recognise_index(&program, &fallback), expected);
        assert!(source.fields.get() > 0);
        let group_column = projected.columns.iter().find(|column| matches!(column.value_type, Type::Group(..))).unwrap();
        assert_eq!(group_column.width, 3 + 6 * 4);
        let total = projected.columns.capacity() * std::mem::size_of::<Column>() + projected.columns.iter().map(|column| column.charged).sum::<usize>();
        assert!(total <= PROJECTION_BUDGET);
        let tiny = Index::build_with_budget(&program, &source, std::mem::size_of::<Column>() + 1).unwrap();
        assert!(tiny.columns.is_empty());
        assert_eq!(recognise_index(&program, &tiny), expected);
        let size = std::mem::size_of::<Column>() + std::mem::size_of::<Option<Box<[u8]>>>() + 64 * group_column.width;
        let single = Program::build(definition(vec![pattern("one", vec![stage("hunt", &["hunt"], &[("members", &["p"])], &[], &[])], &["p"])])).unwrap();
        let events = &log.events[..64];
        let too_small = Index::build_with_budget(&single, &events, size - 1).unwrap();
        assert!(too_small.columns.is_empty());
        let fits = Index::build_with_budget(&single, &events, size).unwrap();
        assert_eq!(fits.columns.len(), 1);
        assert_eq!(fits.columns[0].charged + fits.columns.capacity() * std::mem::size_of::<Column>(), size);
        assert_eq!(recognise_index(&single, &fits), recognise_index(&single, &too_small));
        let mut log = Chronicle { program: &single, events: Vec::new() };
        for _ in 0..=COLUMN_CHUNK_ROWS { log.add("hunt", 0, vec![group(1)], &[]); }
        let events = log.events.as_slice();
        let budget = std::mem::size_of::<Column>() + 2 * std::mem::size_of::<Option<Box<[u8]>>>() + COLUMN_CHUNK_ROWS * group_column.width;
        let discarded = Index::build_with_budget(&single, &events, budget).unwrap();
        assert!(discarded.columns.is_empty());
        let retained = Index::build_with_budget(&single, &events, budget + group_column.width).unwrap();
        assert_eq!(retained.columns.len(), 1);
        assert_eq!(recognise_index(&single, &discarded), recognise_index(&single, &retained));
    }

    #[test]
    fn optional_folded_groups_and_maximum_width_preserve_fallback() {
        let mut hunting = stage("hunting", &["hunt"], &[("members", &["p"])], &[], &[]);
        hunting.optional = true;
        hunting.many = true;
        let joining = stage("joining", &["joined"], &[("member", &["p"])], &[], &[]);
        let mut folded = pattern("folded-group", vec![hunting, joining], &[]);
        folded.roles = vec![RoleDef { name: "person".into(), variable: "p".into(), optional: false, many: None }];
        let program = Program::build(definition(vec![folded])).unwrap();
        let mut log = Chronicle { program: &program, events: Vec::new() };
        for time in 0..2 { log.add("hunt", time, vec![Some(Value::Group(vec![EntityId { domain: DomainId(PERSON), id: 1 }]))], &[]); }
        log.add("joined", 2, vec![Some(person(1)), Some(of(4, 1))], &[]);
        log.add("joined", 3, vec![Some(person(2)), Some(of(4, 1))], &[]);
        let events = log.events.as_slice();
        let fallback = Index::build_with_budget(&program, &events, 0).unwrap();
        let projected = Index::build_with_budget(&program, &events, PROJECTION_BUDGET).unwrap();
        let expected = recognise_index(&program, &fallback);
        assert_eq!(recognise_index(&program, &projected), expected);
        assert!(expected.iter().any(|matched| !matched.folds.is_empty()));
        assert!(expected.iter().any(|matched| matched.stage_events[0].is_none()));
        assert_eq!(program.why_not_with_budget("folded-group", events, &BTreeMap::new(), PROJECTION_BUDGET), program.why_not_with_budget("folded-group", events, &BTreeMap::new(), 0));

        let mut def = definition(vec![pattern("one", vec![stage("hunt", &["hunt"], &[("members", &["p"])], &[], &[])], &["p"])]);
        def.schemas[6].fields[0].value_type = ValueType::Group { domain: "person".into(), max: u16::MAX };
        let program = Program::build(def).unwrap();
        let mut log = Chronicle { program: &program, events: Vec::new() };
        for _ in 0..COLUMN_CHUNK_ROWS { log.add("hunt", 0, vec![Some(Value::Group(vec![]))], &[]); }
        let events = log.events.as_slice();
        let budget = std::mem::size_of::<Column>() + std::mem::size_of::<Option<Box<[u8]>>>() + 1024;
        let fallback = Index::build_with_budget(&program, &events, budget).unwrap();
        assert!(fallback.columns.is_empty());
        assert_eq!(recognise_index(&program, &fallback), recognise(&program, events).unwrap());
    }

    #[test]
    fn fact_part_columns_preserve_segmented_reads_values_errors_and_fallback() {
        use std::cell::Cell;
        struct Segmented<'a> { events: &'a [Event], fields: Cell<usize> }
        impl EventSource for Segmented<'_> {
            fn len(&self) -> usize { self.events.len() }
            fn event(&self, at: usize) -> Cow<'_, Event> { Cow::Borrowed(&self.events[at]) }
            fn event_fields(&self, at: usize) -> Cow<'_, Event> { self.fields.set(self.fields.get() + 1); Cow::Borrowed(&self.events[at]) }
        }
        let one = pattern("parts", vec![stage("learning", &["learned"], &[("learner", &["p"]), ("what-kind", &["k"])], &["eq(what-first, what-first)"], &[])], &["p"]);
        let mut prior = stage("prior", &[], &[("event", &["e"])], &[], &[]);
        prior.optional = true;
        let later = stage("later", &["learned"], &[("learner", &["p"])], &["eq(what-second, what-second)"], &[(LinkKind::DirectlyBecause, "prior", 0)]);
        let optional = pattern("optional", vec![prior, later], &["p"]);
        let mut def = definition(vec![one, optional]);
        def.schemas[4].fields[2].optional = true;
        def.schemas[4].caused = true;
        let program = Program::build(def).unwrap();
        let mut log = Chronicle { program: &program, events: Vec::new() };
        log.add("quarrel", 0, vec![Some(person(1))], &[]);
        let scalars = [Value::Number(i32::MIN), Value::Number(i32::MAX), Value::Bool(false), Value::Bool(true), of(u16::MAX, u32::MAX), Value::Event(EventId(u32::MAX))];
        for i in 0..260 {
            let fact = match i % 8 {
                0 => None,
                1 => Some(Value::Fact(vec![of(99, i)])),
                _ => Some(Value::Fact(vec![of(99, i), scalars[(i as usize - 2) % scalars.len()].clone(), scalars[(i as usize - 2) % scalars.len()].clone()])),
            };
            log.add("learned", i + 1, vec![Some(person(i)), None, fact, Some(Value::Number(0))], if i % 2 == 0 { &[0] } else { &[] });
        }
        let source = Segmented { events: &log.events, fields: Cell::new(0) };
        let projected = Index::build_with_budget(&program, &source, PROJECTION_BUDGET).unwrap();
        let fallback = Index::build_with_budget(&program, &source, 0).unwrap();
        let kind = program.kind_id("learned").unwrap();
        for part in 0..3 {
            let column = projected.columns.iter().find(|column| column.kind == kind && column.access == Access::Part(2, part)).unwrap();
            assert_eq!(column.width, 7);
            for (row, event) in log.events[1..].iter().enumerate() { assert_eq!(column.read(row), read(event, Access::Part(2, part))); }
        }
        let expected = recognise_index(&program, &fallback);
        assert!(!expected.is_empty());
        source.fields.set(0);
        assert_eq!(recognise_index(&program, &projected), expected);
        assert_eq!(source.fields.get(), 0);
        for name in ["parts", "optional"] { assert_eq!(program.why_not_with_budget(name, &log.events, &BTreeMap::new(), PROJECTION_BUDGET), program.why_not_with_budget(name, &log.events, &BTreeMap::new(), 0)); }
        let charged = |index: &Index<'_>| index.columns.capacity() * std::mem::size_of::<Column>() + index.columns.iter().map(|column| column.charged).sum::<usize>();
        assert!(charged(&projected) <= PROJECTION_BUDGET);
        let tiny_budget = std::mem::size_of::<Column>() + std::mem::size_of::<Option<Box<[u8]>>>() * 2 + COLUMN_CHUNK_ROWS * 7;
        let tiny = Index::build_with_budget(&program, &source, tiny_budget).unwrap();
        assert!(charged(&tiny) <= tiny_budget);
        assert_eq!(recognise_index(&program, &tiny), expected);
        assert!(tiny.columns.len() < projected.columns.len());
        for nested in [Value::Group(vec![EntityId { domain: DomainId(1), id: 0 }; 100_000]), Value::Fact(vec![Value::Fact(vec![Value::Group(vec![EntityId { domain: DomainId(2), id: 4 }; 100_000])])])] {
            let mut events = log.events.clone();
            events[200].values[2] = Some(Value::Fact(vec![of(99, 1), nested, Value::Bool(true)]));
            let segmented = Segmented { events: &events, fields: Cell::new(0) };
            let indexed = Index::build_with_budget(&program, &segmented, PROJECTION_BUDGET).unwrap();
            assert!(!indexed.columns.iter().any(|column| column.kind == kind && column.access == Access::Part(2, 1)));
            assert!(indexed.columns.iter().any(|column| column.kind == kind && column.access == Access::Part(2, 2)));
            assert!(charged(&indexed) <= PROJECTION_BUDGET);
            let baseline = Index::build_with_budget(&program, &segmented, 0).unwrap();
            let expected = recognise_index(&program, &baseline);
            segmented.fields.set(0);
            assert_eq!(recognise_index(&program, &indexed), expected);
            assert!(segmented.fields.get() > 0);
            for name in ["parts", "optional"] { assert_eq!(program.why_not_with_budget(name, &events, &BTreeMap::new(), PROJECTION_BUDGET), program.why_not_with_budget(name, &events, &BTreeMap::new(), 0)); }
            events[201].values[0] = None;
            events[202].values[3] = None;
            let events = events.as_slice();
            let error = Index::build_with_budget(&program, &events, 0).err();
            assert!(error.as_ref().is_some_and(|error| error.0.contains("event 201")));
            assert_eq!(Index::build_with_budget(&program, &events, PROJECTION_BUDGET).err(), error);
        }
    }

    #[test]
    fn fact_part_binding_and_exact_budget_fallback() {
        use std::cell::Cell;
        struct Segmented<'a> { events: &'a [Event], fields: Cell<usize> }
        impl EventSource for Segmented<'_> {
            fn len(&self) -> usize { self.events.len() }
            fn event(&self, at: usize) -> Cow<'_, Event> { Cow::Borrowed(&self.events[at]) }
            fn event_fields(&self, at: usize) -> Cow<'_, Event> { self.fields.set(self.fields.get() + 1); Cow::Borrowed(&self.events[at]) }
        }
        let program = Program::build(definition(vec![pattern("part", vec![stage("learned", &["learned"], &[("what-first", &["v"])], &[], &[])], &["v"])])).unwrap();
        let mut log = Chronicle { program: &program, events: Vec::new() };
        for i in 0..=COLUMN_CHUNK_ROWS { log.add("learned", i as u32, vec![Some(person(1)), None, Some(Value::Fact(vec![of(2, 7), Value::Number(i as i32)])), Some(Value::Number(0))], &[]); }
        let source = Segmented { events: &log.events, fields: Cell::new(0) };
        let budget = std::mem::size_of::<Column>() + 2 * std::mem::size_of::<Option<Box<[u8]>>>() + COLUMN_CHUNK_ROWS * 7;
        let discarded = Index::build_with_budget(&program, &source, budget).unwrap();
        assert!(discarded.columns.is_empty());
        let expected = recognise_index(&program, &discarded);
        assert_eq!(expected.len(), COLUMN_CHUNK_ROWS + 1);
        let retained = Index::build_with_budget(&program, &source, budget + 7).unwrap();
        assert_eq!(retained.columns.len(), 1);
        assert_eq!(retained.columns.capacity() * std::mem::size_of::<Column>() + retained.columns[0].charged, budget + 7);
        source.fields.set(0);
        assert_eq!(recognise_index(&program, &retained), expected);
        assert_eq!(source.fields.get(), 0);

        let mut events = log.events.clone();
        events[100].values[2] = Some(Value::Fact(vec![of(2, 7), Value::Fact(vec![of(2, 3)])]));
        let events = events.as_slice();
        let stage = &program.patterns[0].stages[0];
        let oracle = std::panic::catch_unwind(|| bind_event(stage, &stage.binds[0], &events[100], vec![vec![None; program.patterns[0].variables.len()]]));
        assert!(oracle.is_err());
        for budget in [0, PROJECTION_BUDGET] {
            let index = Index::build_with_budget(&program, &events, budget).unwrap();
            assert!(index.columns.is_empty());
            let actual = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| recognise_index(&program, &index)));
            assert_eq!(actual.is_err(), oracle.is_err());
        }
    }

    #[test]
    fn fact_part_group_binding_matches_whole_event_oracle() {
        let program = Program::build(definition(vec![pattern("part", vec![stage("learned", &["learned"], &[("what-first", &["v"])], &[], &[])], &["v"])])).unwrap();
        let mut log = Chronicle { program: &program, events: Vec::new() };
        let groups = [vec![], vec![EntityId { domain: DomainId(PERSON), id: 1 }, EntityId { domain: DomainId(PERSON), id: 2 }]];
        for (i, members) in groups.iter().enumerate() { log.add("learned", i as u32, vec![Some(person(1)), None, Some(Value::Fact(vec![of(2, 7), Value::Group(members.clone())])), Some(Value::Number(0))], &[]); }
        let stage = &program.patterns[0].stages[0];
        let mut expected = Vec::new();
        for event in &log.events {
            for env in bind_event(stage, &stage.binds[0], event, vec![vec![None; program.patterns[0].variables.len()]]) { expected.push((event.id, env[stage.binds[0].vars[0]].clone().unwrap())); }
        }
        assert_eq!(expected, vec![(EventId(1), person(1)), (EventId(1), person(2))]);
        let events = log.events.as_slice();
        for budget in [0, PROJECTION_BUDGET] {
            let index = Index::build_with_budget(&program, &events, budget).unwrap();
            assert!(!index.columns.iter().any(|column| column.access == Access::Part(2, 1)));
            let actual: Vec<_> = recognise_index(&program, &index).into_iter().map(|m| (m.completed, m.cast[0].clone())).collect();
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn fact_part_group_lookup_matches_whole_event_member_keys() {
        let repeat = pattern("repeat", vec![stage("earlier", &["learned"], &[("what-first", &["v"])], &[], &[]), stage("later", &["learned"], &[("what-first", &["v"])], &[], &[])], &["v"]);
        let program = Program::build(definition(vec![repeat])).unwrap();
        let mut log = Chronicle { program: &program, events: Vec::new() };
        for (i, members) in [vec![], vec![EntityId { domain: DomainId(PERSON), id: 1 }, EntityId { domain: DomainId(PERSON), id: 2 }], vec![], vec![EntityId { domain: DomainId(PERSON), id: 1 }, EntityId { domain: DomainId(PERSON), id: 2 }]].into_iter().enumerate() {
            log.add("learned", i as u32, vec![Some(person(1)), None, Some(Value::Fact(vec![of(2, 7), Value::Group(members)])), Some(Value::Number(0))], &[]);
        }
        let kind = program.kind_id("learned").unwrap();
        let events = log.events.as_slice();
        let baseline = Index::build_with_budget(&program, &events, 0).unwrap();
        let keys = &baseline.keyed[&(kind, Access::Part(2, 1))];
        assert_eq!(keys.len(), 2);
        assert_eq!(keys.get(&person(1)), Some(&vec![1, 3]));
        assert_eq!(keys.get(&person(2)), Some(&vec![1, 3]));
        let expected = recognise_index(&program, &baseline);
        assert_eq!(expected.len(), 2);
        let projected = Index::build_with_budget(&program, &events, PROJECTION_BUDGET).unwrap();
        assert_eq!(recognise_index(&program, &projected), expected);
    }
    #[test]
    fn fact_part_group_negative_lookup_preserves_member_semantics() {
        let mut story = pattern("unless", vec![stage("earlier", &["old"], &[("what-first", &["v"])], &[], &[]), stage("later", &["new"], &[("what-first", &["v"])], &[], &[])], &["v"]);
        story.unless.push(NegativeDef { stage: stage("between", &["middle"], &[("what-first", &["v"])], &[], &[]), between: ["earlier".into(), "later".into()] });
        let mut def = definition(vec![story]);
        for name in ["old", "middle", "new"] { let mut schema = def.schemas[4].clone(); schema.kind = name.into(); def.schemas.push(schema); }
        let program = Program::build(def).unwrap();
        let mut log = Chronicle { program: &program, events: Vec::new() };
        let group = |ids: &[u32]| Value::Group(ids.iter().map(|id| EntityId { domain: DomainId(PERSON), id: *id }).collect());
        for (i, (kind, value)) in [("old", group(&[1, 2])), ("middle", group(&[1])), ("new", group(&[1, 2]))].into_iter().enumerate() {
            log.add(kind, i as u32, vec![Some(person(1)), None, Some(Value::Fact(vec![of(2, 7), value])), Some(Value::Number(0))], &[]);
        }
        let events = log.events.as_slice();
        let baseline = Index::build_with_budget(&program, &events, 0).unwrap();
        let expected = recognise_index(&program, &baseline);
        assert_eq!(expected.len(), 1);
        assert_eq!(expected[0].cast, vec![person(2)]);
        assert_eq!(expected[0].evidence, vec![EventId(0), EventId(2)]);
        let projected = Index::build_with_budget(&program, &events, PROJECTION_BUDGET).unwrap();
        assert_eq!(recognise_index(&program, &projected), expected);
        assert_eq!(program.why_not_with_budget("unless", events, &BTreeMap::new(), PROJECTION_BUDGET), program.why_not_with_budget("unless", events, &BTreeMap::new(), 0));
    }

    #[test]
    fn large_declared_groups_use_actual_size_and_discard_on_oversize() {
        use std::cell::Cell;
        struct Counted<'a> { events: &'a [Event], full: Cell<usize>, fields: Cell<usize> }
        impl EventSource for Counted<'_> {
            fn len(&self) -> usize { self.events.len() }
            fn event(&self, at: usize) -> Cow<'_, Event> { self.full.set(self.full.get() + 1); Cow::Borrowed(&self.events[at]) }
            fn event_fields(&self, at: usize) -> Cow<'_, Event> { self.fields.set(self.fields.get() + 1); Cow::Borrowed(&self.events[at]) }
        }
        let mut whole = stage("hunt", &["hunt"], &[], &[], &[]);
        whole.binds.push(BindDef { field: "members".into(), variables: vec!["party".into()], whole: true });
        let mut def = definition(vec![pattern("whole", vec![whole], &["party"]), pattern("member", vec![stage("hunt", &["hunt"], &[("members", &["p"])], &["member(p, members)"], &[])], &["p"])]);
        def.schemas[6].fields[0].value_type = ValueType::Group { domain: "person".into(), max: 65534 };
        def.schemas[6].fields[0].optional = true;
        let program = Program::build(def).unwrap();
        let mut log = Chronicle { program: &program, events: Vec::new() };
        let group = |ids: &[u32]| Some(Value::Group(ids.iter().map(|id| EntityId { domain: DomainId(PERSON), id: *id }).collect()));
        log.add("hunt", 0, vec![None], &[]);
        log.add("hunt", 1, vec![group(&[])], &[]);
        log.add("hunt", 2, vec![group(&[0, 3, u32::MAX])], &[]);
        for time in 3..260 { log.add("hunt", time, vec![group(&[1])], &[]); }
        let source = Counted { events: &log.events, full: Cell::new(0), fields: Cell::new(0) };
        let rows = log.events.len();
        let directory = rows.div_ceil(COLUMN_CHUNK_ROWS) * std::mem::size_of::<Option<GroupRows>>();
        let size = std::mem::size_of::<Column>() + directory + rows * std::mem::size_of::<Option<Box<[u32]>>>() + (3 + 257) * std::mem::size_of::<u32>();
        let index = Index::build_with_budget(&program, &source, size).unwrap();
        assert_eq!(index.columns.len(), 1);
        let column = &index.columns[0];
        assert_eq!(column.charged + index.columns.capacity() * std::mem::size_of::<Column>(), size);
        let groups = column.groups.as_ref().unwrap();
        let actual = groups.len() * std::mem::size_of::<Option<GroupRows>>() + groups.iter().flatten().map(|rows| rows.len() * std::mem::size_of::<Option<Box<[u32]>>>() + rows.iter().flatten().map(|ids| ids.len() * std::mem::size_of::<u32>()).sum::<usize>()).sum::<usize>();
        assert_eq!(actual, column.charged);
        for (row, event) in log.events.iter().enumerate() { assert_eq!(column.read(row), read(event, Access::Slot(0))); }
        let baseline = Index::build_with_budget(&program, &source, 0).unwrap();
        let expected = recognise_index(&program, &baseline);
        assert!(expected.iter().any(|m| m.completed == EventId(1) && m.cast == vec![Value::Group(vec![])]));
        assert!(!expected.iter().any(|m| m.completed == EventId(0)));
        source.full.set(0);
        source.fields.set(0);
        assert_eq!(recognise_index(&program, &index), expected);
        assert_eq!(source.full.get(), 0);
        assert_eq!(source.fields.get(), 0);
        let too_small = Index::build_with_budget(&program, &source, size - 1).unwrap();
        assert!(too_small.columns.is_empty());
        assert!(too_small.columns.capacity() * std::mem::size_of::<Column>() <= size - 1);
        source.fields.set(0);
        assert_eq!(recognise_index(&program, &too_small), expected);
        assert!(source.fields.get() > 0);

        let mut events = log.events.clone();
        events[259].values[0] = group(&(0..4096).collect::<Vec<_>>());
        let oversize = Counted { events: &events, full: Cell::new(0), fields: Cell::new(0) };
        let index = Index::build_with_budget(&program, &oversize, size).unwrap();
        assert!(index.columns.is_empty());
        let baseline = Index::build_with_budget(&program, &oversize, 0).unwrap();
        assert_eq!(recognise_index(&program, &index), recognise_index(&program, &baseline));
        events[100].values[0] = Some(Value::Number(3));
        events[200].values[0] = Some(Value::Number(4));
        let events = events.as_slice();
        let error = Index::build_with_budget(&program, &events, 0).err();
        assert!(error.as_ref().is_some_and(|error| error.0.contains("event 100")));
        assert_eq!(Index::build_with_budget(&program, &events, size).err(), error);
    }

}
