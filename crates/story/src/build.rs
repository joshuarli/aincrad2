//! Checks an authored program and plans how each pattern is bound backwards from its
//! last stage. Every name is resolved here, so recognition compares positions and never
//! strings, and a pattern with no bounded plan is refused before it can run.

use std::collections::{BTreeMap, BTreeSet};
use crate::{StoryError, expr::{self, Source}, model::*};

/// A way into one event: a schema field by position, a part of a fact field (its kind,
/// then its arguments), or what every event has.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub(crate) enum Access { Event, Time, Place, Slot(u16), Part(u16, u8) }

/// `Any` is a fact's argument, whose type its fact kind decides and a schema cannot know.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Type { Number, Bool, Id(DomainId), Fact, Group(DomainId, u16), Event, Any }

impl Type {
    /// Whether a lookup may be keyed by a value of this type: anything but a number.
    fn keys(self) -> bool { !matches!(self, Type::Number | Type::Bool | Type::Group(..)) }
    fn unifies(self, other: Type) -> bool {
        self == other || (matches!(self, Type::Any) && !matches!(other, Type::Fact | Type::Group(..) | Type::Event)) || (matches!(other, Type::Any) && !matches!(self, Type::Fact | Type::Group(..) | Type::Event))
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Schema { pub name: String, pub fields: Vec<(String, Type, bool)>, pub caused: bool }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Op { Eq, Ne, Lt, Le, Ge, Gt }

#[derive(Clone, Debug)]
pub(crate) enum Expr {
    Const(Value),
    Var(usize),
    /// A field of a stage's event. No stage means the event a negative stage is trying.
    Field { stage: Option<usize>, field: usize },
    Compare(Op, Box<Expr>, Box<Expr>),
    And(Vec<Expr>),
    Or(Vec<Expr>),
    Not(Box<Expr>),
    In(usize, Box<Expr>),
    /// Whether a person is among the members of a group.
    Member(Box<Expr>, Box<Expr>),
}

#[derive(Clone, Debug)]
pub(crate) struct Bind {
    pub field: usize,
    pub vars: Vec<usize>,
    /// For a fact field, the variables of its kind and its two arguments.
    pub parts: Option<[usize; 3]>,
    /// For a group field, the one variable holds the whole group.
    pub whole: bool,
}

/// Two fields that name the same two people in either order.
#[derive(Clone, Debug)]
pub(crate) struct Pair { pub fields: [usize; 2], pub vars: [usize; 2] }

#[derive(Clone, Debug)]
pub(crate) enum Path { Trigger, DirectCauses(usize), Ancestors(usize), Lookup { field: usize, var: usize }, PairLookup { fields: [usize; 2], var: usize } }

#[derive(Clone, Debug)]
pub(crate) struct Link { pub later: usize, pub kind: LinkKind, pub minutes: u32 }

#[derive(Clone, Debug)]
pub(crate) struct Stage {
    pub name: String,
    pub kinds: Vec<KindId>,
    /// Each field the pattern reads from this stage, with its way into an event of each
    /// of the stage's kinds (one way, into any event, for a stage with no kind).
    pub fields: Vec<(String, Type, Vec<Access>)>,
    pub binds: Vec<Bind>,
    pub pairs: Vec<Pair>,
    pub path: Path,
    /// Links from later stages to this one, decided when this stage is bound.
    pub links: Vec<Link>,
    /// The filters whose every input is bound once this stage is.
    pub decides: Vec<usize>,
    /// Whether the match's identity is fixed before this stage is searched, so that the
    /// latest candidate that completes is the only one wanted.
    pub settled: bool,
    pub optional: bool,
    pub many: bool,
    pub phase: Option<Phase>,
    /// Bounded by the core and by nothing between (see `StageDef::unordered`).
    pub unordered: bool,
    /// For a folded stage, the one variable only it binds: the values a roster is drawn from.
    pub roster: Option<usize>,
    /// How long after the core event a stage after the core is awaited.
    pub horizon_minutes: Option<u32>,
}

impl Stage {
    /// Whether a match may lack this stage's event, or has it only as a fold, so that nothing else may depend on it.
    pub(crate) fn soft(&self, trigger: bool) -> bool { self.optional || (self.many && !trigger) }
}

#[derive(Clone, Debug)]
pub(crate) struct Filter { pub stage: usize, pub expr: Expr, pub source: String }

/// A link from a stage after the core to an earlier stage, read forward.
#[derive(Clone, Debug)]
pub(crate) struct ForwardLink { pub earlier: usize, pub kind: LinkKind, pub minutes: u32 }

/// A stage after the core. It is never searched for backwards: when a card is told, the events after the core that fit it are read,
/// as of that moment, within its horizon.
#[derive(Clone, Debug)]
pub(crate) struct Forward { pub stage: Stage, pub links: Vec<ForwardLink>, pub filters: Vec<Expr> }

#[derive(Clone, Debug)]
pub(crate) struct Negative { pub stage: Stage, pub filters: Vec<Expr>, pub between: [usize; 2] }

#[derive(Clone, Debug)]
pub(crate) struct Tally { pub per: Vec<usize>, pub distinct: Option<usize>, pub at_least: usize, pub span_minutes: Option<u32> }

/// A line told of whoever holds one of the `of` variables.
#[derive(Clone, Debug)]
pub struct ToldLine { pub of: Vec<usize>, pub pieces: Vec<Piece>, pub many: Option<Vec<Piece>> }

#[derive(Clone, Debug)]
pub struct HistoryLine { pub chapter: Chapter, pub pieces: Vec<Piece> }

/// A named part of an episode, resolved to its variable and, for a roster, to the folded stage that binds it.
#[derive(Clone, Debug)]
pub struct Role { pub name: String, pub variable: usize, pub optional: bool, pub many: Option<u8>, pub stage: Option<usize> }

#[derive(Clone, Debug)]
pub(crate) struct Pattern {
    pub variables: Vec<String>,
    /// The stages up to and including the core, which is the last of them. Stages after the core are in `forward`, and a stage's
    /// index counts them after these.
    pub stages: Vec<Stage>,
    pub forward: Vec<Forward>,
    pub filters: Vec<Filter>,
    pub negatives: Vec<Negative>,
    pub tally: Option<Tally>,
    pub cast: Vec<(usize, Option<DomainId>)>,
    pub told: Vec<ToldLine>,
    pub history: Vec<HistoryLine>,
    pub form: Form,
    pub roles: Vec<Role>,
    /// How matches fold into episodes, when they do: matches of one identity (the cast) within the gap are one.
    pub episode: Option<Episode>,
    pub card: Option<crate::card::CardPlan>,
}

#[derive(Clone, Debug)]
pub(crate) struct Episode { pub gap_minutes: u32 }

#[derive(Clone, Debug)]
pub struct Program {
    pub definition: ProgramDef,
    pub(crate) schemas: Vec<Schema>,
    pub(crate) patterns: Vec<Pattern>,
    pub(crate) tables: Vec<Vec<Value>>,
    /// Every keyed lookup some plan makes; recognition indexes these and nothing else.
    pub(crate) lookups: BTreeSet<(KindId, Access)>,
    kinds: BTreeMap<String, KindId>,
    domains: BTreeMap<String, DomainId>,
}

/// The most choices of members one group binding may make.
const GROUP_CHOICES: usize = 64;
/// The most links a `because` chain may cross.
pub(crate) const CAUSE_DEPTH: usize = 8;

fn fail<T>(message: String) -> Result<T, StoryError> { Err(StoryError(message)) }

/// The words cards are glued with must all be there, or a card would silently lose a gap or a roster's overflow.
fn check_glue(glue: &Glue) -> Result<(), StoryError> {
    for (name, words, needs_count) in [("same-day", &glue.same_day, false), ("one-day", &glue.one_day, false), ("days", &glue.days, true), ("day-after", &glue.day_after, false), ("days-after", &glue.days_after, true), ("more", &glue.more, true), ("separator", &glue.separator, false), ("last-separator", &glue.last_separator, false)] {
        if words.is_empty() || (needs_count && !words.contains("{n}")) { return fail(format!("the pack's words for cards lack `{name}`{}", if needs_count { " with its {n}" } else { "" })); }
    }
    if glue.day_parts.first().map(|(hour, _)| *hour) != Some(0) || glue.day_parts.windows(2).any(|pair| pair[0].0 >= pair[1].0) || glue.day_parts.iter().any(|(hour, words)| *hour >= 24 || words.is_empty()) {
        return fail("the pack's parts of the day start at hour 0 and ascend within the day".into());
    }
    Ok(())
}

impl Program {
    pub fn build(definition: ProgramDef) -> Result<Self, StoryError> {
        let mut domains = BTreeMap::new();
        for (index, name) in definition.domains.iter().enumerate() {
            let id = DomainId(u16::try_from(index).map_err(|_| StoryError("too many value domains".into()))?);
            if name.is_empty() || domains.insert(name.clone(), id).is_some() { return fail(format!("empty or duplicate value domain `{name}`")); }
        }
        let domain = |name: &str, context: &str| domains.get(name).copied().ok_or_else(|| StoryError(format!("{context} names unknown value domain `{name}`")));
        let mut kinds = BTreeMap::new();
        let mut schemas = Vec::new();
        for (index, schema) in definition.schemas.iter().enumerate() {
            let id = KindId(u16::try_from(index).map_err(|_| StoryError("too many chronicle kinds".into()))?);
            if kinds.insert(schema.kind.clone(), id).is_some() { return fail(format!("duplicate chronicle schema `{}`", schema.kind)); }
            let context = format!("chronicle schema `{}`", schema.kind);
            let mut names = BTreeSet::new();
            let mut fields = Vec::new();
            for field in &schema.fields {
                if field.name.is_empty() || matches!(field.name.as_str(), "event" | "time" | "place") || !names.insert(&field.name) { return fail(format!("{context} has an empty, reserved or repeated field `{}`", field.name)); }
                let value_type = match &field.value_type {
                    ValueType::Number => Type::Number,
                    ValueType::Fact => Type::Fact,
                    ValueType::Id(name) => Type::Id(domain(name, &context)?),
                    ValueType::Group { max: 0, .. } => return fail(format!("{context} has an empty group `{}`", field.name)),
                    ValueType::Group { domain: name, max } => Type::Group(domain(name, &context)?, *max),
                };
                fields.push((field.name.clone(), value_type, field.optional));
            }
            schemas.push(Schema { name: schema.kind.clone(), fields, caused: schema.caused });
        }
        let mut constants = BTreeMap::new();
        for constant in &definition.constants {
            let value = Value::Entity(EntityId { domain: domain(&constant.domain, "a constant")?, id: constant.id });
            // Two things of one category may share a name; neither can then be written.
            constants.entry(format!("{}:{}", constant.domain, constant.name)).and_modify(|held| *held = None).or_insert(Some(value));
        }
        let mut table_names = BTreeMap::new();
        let mut tables = Vec::new();
        for table in &definition.tables {
            if table_names.insert(table.name.clone(), tables.len()).is_some() { return fail(format!("duplicate content table `{}`", table.name)); }
            let mut values = table.values.clone();
            values.sort();
            tables.push(values);
        }
        if definition.patterns.iter().any(|pattern| pattern.episode.is_some()) { check_glue(&definition.glue)?; }
        let mut program = Self { definition, schemas, patterns: Vec::new(), tables, lookups: BTreeSet::new(), kinds, domains };
        let mut names = BTreeSet::new();
        for index in 0..program.definition.patterns.len() {
            let source = &program.definition.patterns[index];
            if u16::try_from(index).is_err() { return fail("too many storylets".into()); }
            if !names.insert(source.name.clone()) { return fail(format!("duplicate storylet `{}`", source.name)); }
            let core = source.stages.iter().rposition(|stage| stage.horizon_minutes.is_none()).unwrap_or(0);
            let pattern = Compiler { program: &program, constants: &constants, tables: &table_names, source, core, variables: Vec::new(), binders: Vec::new(), firm_binders: Vec::new(), binding: Vec::new() }.pattern()
                .map_err(|error| StoryError(format!("storylet `{}`: {}", source.name, error.0)))?;
            for stage in pattern.stages.iter().chain(pattern.negatives.iter().map(|negative| &negative.stage)) {
                let fields: Vec<usize> = match stage.path { Path::Lookup { field, .. } => vec![field], Path::PairLookup { fields, .. } => fields.to_vec(), _ => Vec::new() };
                for field in fields {
                    for (kind, access) in stage.kinds.iter().zip(&stage.fields[field].2) { program.lookups.insert((*kind, *access)); }
                }
            }
            program.patterns.push(pattern);
        }
        Ok(program)
    }

    pub fn kind_id(&self, name: &str) -> Option<KindId> { self.kinds.get(name).copied() }
    pub fn domain_id(&self, name: &str) -> Option<DomainId> { self.domains.get(name).copied() }
    pub fn pattern_id(&self, name: &str) -> Option<u16> { self.definition.patterns.iter().position(|pattern| pattern.name == name).map(|index| index as u16) }
    /// The variables a match's `values` are aligned with.
    pub fn variables(&self, pattern: u16) -> &[String] { &self.patterns[usize::from(pattern)].variables }
    pub fn told(&self, pattern: u16) -> &[ToldLine] { &self.patterns[usize::from(pattern)].told }
    pub fn history(&self, pattern: u16) -> &[HistoryLine] { &self.patterns[usize::from(pattern)].history }
    pub fn form(&self, pattern: u16) -> Form { self.patterns[usize::from(pattern)].form }
    /// Whether a storylet is told as a card of its own.
    pub fn has_card(&self, pattern: u16) -> bool { self.patterns[usize::from(pattern)].card.is_some() }
    /// The variables of the parts a storylet names that are one value each: its cast and its other roles, not its rosters.
    pub fn role_variables(&self, pattern: u16) -> Vec<usize> { self.patterns[usize::from(pattern)].roles.iter().filter(|role| role.many.is_none()).map(|role| role.variable).collect() }
    pub fn stage_names(&self, pattern: u16) -> Vec<&str> { self.definition.patterns[usize::from(pattern)].stages.iter().map(|stage| stage.name.as_str()).collect() }
    /// Every chronicle kind some storylet's stage after its core looks for, which is all a reader of cards need index.
    pub fn forward_kinds(&self) -> BTreeSet<KindId> {
        self.patterns.iter().flat_map(|pattern| pattern.forward.iter().flat_map(|forward| forward.stage.kinds.iter().copied())).collect()
    }
    pub(crate) fn pattern_plan(&self, pattern: u16) -> &Pattern { &self.patterns[usize::from(pattern)] }
}

pub(crate) struct Compiler<'a> {
    program: &'a Program,
    constants: &'a BTreeMap<String, Option<Value>>,
    tables: &'a BTreeMap<String, usize>,
    pub(crate) source: &'a PatternDef,
    /// The index of the core stage: the last that is not read forward.
    pub(crate) core: usize,
    pub(crate) variables: Vec<(String, Type)>,
    /// For each variable, the positive stage that binds it first in the search: the last
    /// in stage order.
    binders: Vec<Option<usize>>,
    /// As `binders`, counting only stages every match has an event of: a variable only an optional or folded
    /// stage binds may be unbound in a match, and nothing but its own stage may depend on it.
    pub(crate) firm_binders: Vec<Option<usize>>,
    /// Every positive stage that binds each variable.
    pub(crate) binding: Vec<BTreeSet<usize>>,
}

impl Compiler<'_> {
    pub(crate) fn program(&self) -> &Program { self.program }

    fn pattern(mut self) -> Result<Pattern, StoryError> {
        let source = self.source;
        if source.stages.is_empty() { return fail("has no stage".into()); }
        if source.cast.is_empty() && source.roles.is_empty() { return fail("has no cast".into()); }
        if !source.roles.is_empty() && !source.cast.is_empty() { return fail("names its roles and also lists a cast; roles replace the cast".into()); }
        let mut names = BTreeSet::new();
        for stage in source.stages.iter().chain(source.unless.iter().map(|negative| &negative.stage)) {
            if stage.name.is_empty() || !names.insert(&stage.name) { return fail(format!("has an empty or repeated stage name `{}`", stage.name)); }
        }
        let trigger = self.core;
        // Stages read forward come last, and each says how long it is awaited.
        if source.stages[..trigger].iter().any(|stage| stage.horizon_minutes.is_some()) { return fail("has a stage with a horizon before a stage without one: stages after the core come last".into()); }
        if source.stages[trigger].horizon_minutes.is_some() { return fail("has no stage that is not read forward".into()); }
        if source.stages[trigger + 1..].iter().any(|stage| stage.horizon_minutes == Some(0)) { return fail("has a stage after the core with a horizon of no time".into()); }
        if source.stages[trigger].kinds.is_empty() { return fail(format!("its last stage `{}` needs a kind: a stage with no kind is reached only as a cause", source.stages[trigger].name)); }
        let index_of = |name: &str| source.stages.iter().position(|stage| stage.name == name);
        if source.stages[trigger].optional { return fail(format!("its last stage `{}` is the core of the shape and cannot be optional", source.stages[trigger].name)); }
        if let Some(stage) = source.stages.iter().find(|stage| stage.unordered && (stage.horizon_minutes.is_some() || !stage.optional || !stage.links.iter().all(|link| matches!(link.kind, LinkKind::After | LinkKind::Within)))) {
            return fail(format!("stage `{}` is unordered, which is for an optional stage found by its key and held to the others by time alone", stage.name));
        }
        if source.stages[trigger].unordered { return fail(format!("its last stage `{}` is the core of the shape and cannot be unordered", source.stages[trigger].name)); }
        if source.tally.is_some() && (source.stages.iter().any(|stage| stage.optional || stage.many || stage.horizon_minutes.is_some() || !stage.pairs.is_empty()) || !source.roles.is_empty() || !source.identity.is_empty() || source.episode.is_some() || source.episode_gap_minutes.is_some()) {
            return fail("is a tally, which is kept by its key; optional and folded stages, roles and episodes are for shapes found whole".into());
        }

        // Bindings first, last stage to first, which is the order the search binds them in.
        let mut stages = vec![None; source.stages.len()];
        for index in (0..source.stages.len()).rev() {
            let mut stage = self.stage(&source.stages[index])?;
            for (bind, names) in stage.binds.iter_mut().zip(&source.stages[index].binds) { self.declare(bind, &stage.fields, &stage.name, &names.variables, Some(index))?; }
            self.pairs(&mut stage, &source.stages[index], Some(index))?;
            stages[index] = Some(stage);
        }
        let mut stages: Vec<Stage> = stages.into_iter().map(|stage| stage.expect("every stage was compiled")).collect();
        for (index, stage) in stages.iter_mut().enumerate().filter(|(_, stage)| stage.many) {
            let fresh: Vec<usize> = (0..self.variables.len()).filter(|variable| self.binding[*variable].iter().eq([index].iter())).collect();
            if fresh.len() > 1 { return fail(format!("folded stage `{}` binds several variables nothing else binds ({}); a fold names at most one", stage.name, fresh.iter().map(|variable| self.variables[*variable].0.as_str()).collect::<Vec<_>>().join(", "))); }
            stage.roster = fresh.first().copied();
        }

        // What a stage after the core holds to is read forward from the events of the stages before it, not searched for.
        let mut ahead: Vec<Vec<ForwardLink>> = vec![Vec::new(); source.stages.len() - trigger - 1];
        for (later, stage) in source.stages.iter().enumerate() {
            for link in &stage.links {
                let earlier = index_of(&link.stage).filter(|earlier| *earlier < later).ok_or_else(|| StoryError(format!("stage `{}` links to `{}`, which is not an earlier stage", stage.name, link.stage)))?;
                if later > trigger {
                    if matches!(link.kind, LinkKind::Because | LinkKind::DirectlyBecause) {
                        if let Some(kind) = stages[later].kinds.iter().find(|kind| !self.program.schemas[usize::from(kind.0)].caused) {
                            return fail(format!("stage `{}` cites a cause, but chronicle kind `{}` records none", stage.name, self.program.schemas[usize::from(kind.0)].name));
                        }
                    }
                    if earlier <= trigger && stages[earlier].soft(earlier == trigger) { return fail(format!("stage `{}` links to `{}`, which may be absent or is a fold, so there is no one event to hold it to", stage.name, link.stage)); }
                    ahead[later - trigger - 1].push(ForwardLink { earlier, kind: link.kind, minutes: link.minutes });
                    continue;
                }
                if matches!(link.kind, LinkKind::Because | LinkKind::DirectlyBecause) && let Some(kind) = stages[later].kinds.iter().find(|kind| !self.program.schemas[usize::from(kind.0)].caused) {
                    return fail(format!("stage `{}` cites a cause, but chronicle kind `{}` records none", stage.name, self.program.schemas[usize::from(kind.0)].name));
                }
                if matches!(link.kind, LinkKind::Because | LinkKind::DirectlyBecause) {
                    if stages[later].many && later != trigger { return fail(format!("stage `{}` is folded and cannot cite `{}` as its cause: a fold has no one event to take causes from", stage.name, link.stage)); }
                    if stages[later].optional && !stages[earlier].optional { return fail(format!("stage `{}` is found from the causes of optional stage `{}`, so it must be optional too", link.stage, stage.name)); }
                }
                stages[earlier].links.push(Link { later, kind: link.kind, minutes: link.minutes });
            }
        }

        stages[trigger].path = Path::Trigger;
        for index in 0..trigger {
            let known = |variable: usize| self.firm_binders[variable].is_some_and(|binder| binder > index);
            let cause = stages[index].links.iter().filter(|link| matches!(link.kind, LinkKind::Because | LinkKind::DirectlyBecause)).min_by_key(|link| (link.later, link.kind == LinkKind::Because))
                .map(|link| if link.kind == LinkKind::DirectlyBecause { Path::DirectCauses(link.later) } else { Path::Ancestors(link.later) });
            let path = match cause {
                Some(path) => path,
                None if stages[index].kinds.is_empty() => return fail(format!("stage `{}` has no kind and is not a cause of a later stage", stages[index].name)),
                None => self.lookup(&mut stages[index], &source.stages[index], &known)?.ok_or_else(|| {
                    let unbound: Vec<_> = stages[index].binds.iter().flat_map(|bind| &bind.vars).filter(|variable| !known(**variable)).map(|variable| self.variables[*variable].0.as_str()).collect();
                    StoryError(format!("stage `{}` cannot be found from the stages after it: it is no cause of one, and none of its bindings is bound by then (unbound: {})", stages[index].name, unbound.join(", ")))
                })?,
            };
            stages[index].path = path;
        }

        let mut filters = Vec::new();
        let mut ahead_filters: Vec<Vec<Expr>> = vec![Vec::new(); source.stages.len() - trigger - 1];
        for (index, stage) in source.stages.iter().enumerate() {
            for text in &stage.filters {
                let mut needs = index;
                let expr = self.filter(text, Some(index), &mut stages, None, &mut needs).map_err(|error| StoryError(format!("stage `{}` filter `{text}`: {}", stage.name, error.0)))?;
                if index > trigger { ahead_filters[index - trigger - 1].push(expr); continue; }
                if needs != index && stages[index].soft(index == trigger) { return fail(format!("stage `{}` filter `{text}` reads what only the stages before it bind; a stage that may be absent or is a fold is decided as it is found", stage.name)); }
                stages[needs].decides.push(filters.len());
                filters.push(Filter { stage: index, expr, source: text.clone() });
            }
        }

        let mut negatives = Vec::new();
        for negative in &source.unless {
            let name = &negative.stage.name;
            if !negative.stage.links.is_empty() { return fail(format!("unless `{name}` takes `between`, not a link")); }
            let between = [&negative.between[0], &negative.between[1]].map(|boundary| index_of(boundary));
            let [Some(from), Some(to)] = between else { return fail(format!("unless `{name}` lies between stages that do not exist")); };
            if from >= to { return fail(format!("unless `{name}` lies between stages that are out of order")); }
            if to > trigger { return fail(format!("unless `{name}` lies between stages that are read forward")); }
            if let Some(soft) = [from, to].into_iter().find(|boundary| stages[*boundary].soft(*boundary == trigger)) { return fail(format!("unless `{name}` lies between stage `{}`, which may be absent or is a fold", stages[soft].name)); }
            let mut stage = self.stage(&negative.stage)?;
            if stage.kinds.is_empty() { return fail(format!("unless `{name}` needs a kind")); }
            for (bind, names) in stage.binds.iter_mut().zip(&negative.stage.binds) { self.declare(bind, &stage.fields, name, &names.variables, None)?; }
            stage.path = self.lookup(&mut stage, &negative.stage, &|_| true)?.ok_or_else(|| StoryError(format!("unless `{name}` binds nothing its candidates can be looked up by")))?;
            let mut compiled = Vec::new();
            for text in &negative.stage.filters {
                compiled.push(self.filter(text, None, &mut stages, Some(&mut stage), &mut 0).map_err(|error| StoryError(format!("unless `{name}` filter `{text}`: {}", error.0)))?);
            }
            negatives.push(Negative { stage, filters: compiled, between: [from, to] });
        }

        let bound = |name: &str| self.variables.iter().position(|(known, _)| known == name).filter(|variable| self.binders[*variable].is_some())
            .ok_or_else(|| StoryError(format!("`{name}` is not bound by any stage")));
        let mut cast = Vec::new();
        for entry in &source.cast {
            let variable = bound(&entry.variable)?;
            let domain = entry.as_domain.as_ref().map(|name| self.program.domain_id(name).ok_or_else(|| StoryError(format!("cast `{}` is read as unknown domain `{name}`", entry.variable)))).transpose()?;
            if let (Some(domain), Type::Id(actual)) = (domain, self.variables[variable].1) && domain != actual { return fail(format!("cast `{}` is read as a domain it is not", entry.variable)); }
            if self.firm_binders[variable].is_none() { return fail(format!("cast `{}` is bound only by an optional or folded stage, so a match might lack it", entry.variable)); }
            cast.push((variable, domain));
        }
        let mut roles = Vec::new();
        for role in &source.roles {
            if role.name.is_empty() || roles.iter().any(|known: &Role| known.name == role.name) { return fail(format!("has an empty or repeated role `{}`", role.name)); }
            let variable = bound(&role.variable)?;
            let firm = self.firm_binders[variable].is_some();
            let stage = match role.many {
                Some(shown) => {
                    if shown == 0 { return fail(format!("role `{}` is a roster of none", role.name)); }
                    let fold = self.binding[variable].iter().next().copied().filter(|stage| self.binding[variable].len() == 1 && stages[*stage].many && stages[*stage].roster == Some(variable));
                    Some(fold.ok_or_else(|| StoryError(format!("roster `{}` must be bound by one folded stage and by no other", role.name)))?)
                }
                None => None,
            };
            if role.many.is_some() && role.optional { return fail(format!("role `{}` is a roster, which may be empty without being optional", role.name)); }
            if role.many.is_none() && role.optional && firm { return fail(format!("role `{}` is optional, but `{}` is bound by a stage every match has", role.name, role.variable)); }
            if role.many.is_none() && !role.optional && !firm { return fail(format!("role `{}` is bound only by an optional or folded stage; mark it optional", role.name)); }
            roles.push(Role { name: role.name.clone(), variable, optional: role.optional, many: role.many, stage });
        }
        if !roles.is_empty() {
            let identity = if source.identity.is_empty() { roles.iter().filter(|role| role.many.is_none() && !role.optional).map(|role| role.variable).collect::<Vec<_>>() }
                else { source.identity.iter().map(|name| bound(name)).collect::<Result<Vec<_>, _>>()? };
            for variable in &identity {
                if self.firm_binders[*variable].is_none() || roles.iter().any(|role| role.variable == *variable && (role.many.is_some() || role.optional)) { return fail(format!("`{}` cannot be the identity of a shape: a match might lack it or it is a roster", self.variables[*variable].0)); }
            }
            if identity.is_empty() { return fail("has no role that every match has to be its identity".into()); }
            cast = identity.iter().map(|variable| (*variable, None)).collect();
        } else if !source.identity.is_empty() || source.episode_gap_minutes.is_some() || stages.iter().any(|stage| stage.many) {
            return fail("folds matches into episodes and so needs its parts named with `role`".into());
        }
        let episode = match (source.episode_gap_minutes, stages[trigger].many) {
            (Some(gap_minutes), true) => {
                if source.cooldown_minutes != 0 { return fail("has an episode gap and a cooldown; an episode ends by its gap".into()); }
                Some(Episode { gap_minutes })
            }
            (None, false) => None,
            (Some(_), false) => return fail("has an episode gap, and its last stage folds nothing: mark the last stage `many`".into()),
            (None, true) => return fail("folds its last stage, which needs an episode gap to say when an episode ends".into()),
        };
        let tally = source.tally.as_ref().map(|tally| -> Result<Tally, StoryError> {
            if tally.per.is_empty() || tally.at_least == 0 { return fail("a tally needs a key and a positive threshold".into()); }
            let keyed = |name: &String| { let variable = bound(name)?; if self.variables[variable].1.keys() { Ok(variable) } else { fail(format!("`{name}` is a number, and a tally is kept and counted by ids")) } };
            let per = tally.per.iter().map(keyed).collect::<Result<Vec<_>, _>>()?;
            if let Some((variable, _)) = cast.iter().find(|(variable, _)| !per.contains(variable)) { return fail(format!("cast `{}` is not part of the tally's key", self.variables[*variable].0)); }
            Ok(Tally { per, distinct: tally.distinct.as_ref().map(keyed).transpose()?, at_least: tally.at_least as usize, span_minutes: tally.span_minutes })
        }).transpose()?;

        // A match is identified by its cast, or under a tally by its key and what it counts.
        let identity: Vec<usize> = match &tally { Some(tally) => tally.per.iter().copied().chain(tally.distinct).collect(), None => cast.iter().map(|(variable, _)| *variable).collect() };
        for (index, stage) in stages.iter_mut().enumerate() { stage.settled = identity.iter().all(|variable| self.binders[*variable].is_some_and(|binder| binder > index)); }

        let told = source.told.iter().map(|line| {
            let of = line.of.iter().map(|name| bound(name).and_then(|variable| if cast.iter().any(|(member, _)| *member == variable) || roles.iter().any(|role| role.variable == variable && role.many.is_none()) { Ok(variable) } else { fail(format!("a line is told of `{name}`, who is not in the cast")) })).collect::<Result<Vec<_>, _>>()?;
            if of.is_empty() { return fail("a told line names nobody it is told of".into()); }
            Ok(ToldLine { of, pieces: self.line(&line.text, tally.as_ref(), true)?, many: line.many.as_deref().map(|many| self.many_line(many)).transpose()? })
        }).collect::<Result<Vec<_>, StoryError>>()?;
        let history = source.history.iter().map(|line| Ok(HistoryLine { chapter: line.chapter, pieces: self.line(&line.text, tally.as_ref(), false)? })).collect::<Result<Vec<_>, StoryError>>()?;

        let form = source.form.unwrap_or(if tally.is_some() { Form::Habit } else if source.stages.len() == 1 { Form::Moment } else { Form::Episode });
        if form == Form::Habit && source.episode.is_some() { return fail("is a habit, which is told in the lives it touches and has no card".into()); }
        let card = match &source.episode {
            Some(words) => Some(self.card(words, &roles, &mut stages)?),
            None => None,
        };
        if source.family.as_deref() == Some("") { return fail("has an empty family".into()); }
        let forward: Vec<Forward> = stages.split_off(trigger + 1).into_iter().zip(ahead).zip(ahead_filters).map(|((stage, links), filters)| Forward { stage, links, filters }).collect();
        Ok(Pattern { variables: self.variables.into_iter().map(|(name, _)| name).collect(), stages, forward, filters, negatives, tally, cast, told, history, form, roles, episode, card })
    }

    /// A stage's kinds and the fields its bindings read, before any variable is declared.
    fn stage(&self, source: &StageDef) -> Result<Stage, StoryError> {
        let kinds = source.kinds.iter().map(|name| self.program.kind_id(name).ok_or_else(|| StoryError(format!("stage `{}` names unknown chronicle kind `{name}`", source.name)))).collect::<Result<Vec<_>, _>>()?;
        // A stage read forward may always be absent: nothing need have come after the core.
        let mut stage = Stage { name: source.name.clone(), kinds, fields: Vec::new(), binds: Vec::new(), pairs: Vec::new(), path: Path::Trigger, links: Vec::new(), decides: Vec::new(), settled: false, optional: source.optional || source.horizon_minutes.is_some(), many: source.many, phase: source.phase, unordered: source.unordered, roster: None, horizon_minutes: source.horizon_minutes };
        let mut bound = BTreeSet::new();
        for bind in &source.binds {
            if !bound.insert((&bind.field, bind.whole)) { return fail(format!("stage `{}` binds `{}` twice", source.name, bind.field)); }
            let field = self.field(&mut stage, &bind.field)?.ok_or_else(|| StoryError(format!("stage `{}` binds `{}`, which its events do not have", source.name, bind.field)))?;
            stage.binds.push(Bind { field, vars: Vec::new(), parts: None, whole: bind.whole });
        }
        Ok(stage)
    }

    /// Finds or adds a field the stage reads. A stage of several kinds reads a field only
    /// if each kind has it with one type; a stage of no kind reads only what every event has.
    pub(crate) fn field(&self, stage: &mut Stage, name: &str) -> Result<Option<usize>, StoryError> {
        if let Some(index) = stage.fields.iter().position(|(known, ..)| known == name) { return Ok(Some(index)); }
        let common = match name { "event" => Some((Access::Event, Type::Event)), "time" => Some((Access::Time, Type::Number)), "place" => self.program.domain_id("location").map(|domain| (Access::Place, Type::Id(domain))), _ => None };
        let (value_type, accesses) = if let Some((access, value_type)) = common { (value_type, vec![access; stage.kinds.len().max(1)]) } else {
            let mut found = None;
            let mut accesses = Vec::new();
            for kind in &stage.kinds {
                let schema = &self.program.schemas[usize::from(kind.0)];
                let slot = |name: &str| schema.fields.iter().position(|(known, ..)| known == name);
                let (access, value_type) = if let Some(index) = slot(name) { (Access::Slot(index as u16), schema.fields[index].1) } else {
                    // A fact field is also read by its parts: its kind and its two arguments.
                    let part = name.rsplit_once('-').and_then(|(base, suffix)| Some((slot(base).filter(|index| schema.fields[*index].1 == Type::Fact)?, match suffix { "kind" => 0u8, "first" => 1, "second" => 2, _ => return None })));
                    let Some((index, part)) = part else { return Ok(None); };
                    (Access::Part(index as u16, part), if part == 0 { Type::Id(self.program.domain_id("fact").ok_or_else(|| StoryError("the program has no `fact` domain".into()))?) } else { Type::Any })
                };
                if found.is_some_and(|previous| previous != value_type) { return fail(format!("stage `{}` reads `{name}`, which its kinds give different types", stage.name)); }
                found = Some(value_type);
                accesses.push(access);
            }
            let Some(value_type) = found else { return Ok(None); };
            (value_type, accesses)
        };
        stage.fields.push((name.to_owned(), value_type, accesses));
        Ok(Some(stage.fields.len() - 1))
    }

    fn variable(&mut self, name: &str, value_type: Type, binder: Option<usize>) -> Result<usize, StoryError> {
        let variable = match self.variables.iter().position(|(known, _)| known == name) {
            Some(variable) => {
                if !self.variables[variable].1.unifies(value_type) { return fail(format!("`{name}` is bound to values of different types")); }
                if self.variables[variable].1 == Type::Any { self.variables[variable].1 = value_type; }
                variable
            }
            None => { self.variables.push((name.to_owned(), value_type)); self.binders.push(None); self.firm_binders.push(None); self.binding.push(BTreeSet::new()); self.variables.len() - 1 }
        };
        match binder {
            Some(stage) => {
                self.binders[variable] = self.binders[variable].max(Some(stage));
                self.binding[variable].insert(stage);
                let source = &self.source.stages[stage];
                if !(source.optional || source.horizon_minutes.is_some() || (source.many && stage != self.core)) { self.firm_binders[variable] = self.firm_binders[variable].max(Some(stage)); }
            }
            None if self.firm_binders[variable].is_none() => return fail(format!("`{name}` is used by an unless stage but bound by no stage every match has")),
            None => {}
        }
        Ok(variable)
    }

    /// Gives a binding its variables. `binder` is the positive stage binding them, or
    /// none for a negative stage, which may only use variables that already are.
    fn declare(&mut self, bind: &mut Bind, fields: &[(String, Type, Vec<Access>)], stage: &str, names: &[String], binder: Option<usize>) -> Result<(), StoryError> {
        let (field, value_type, _) = &fields[bind.field];
        if names.is_empty() || names.iter().collect::<BTreeSet<_>>().len() != names.len() { return fail(format!("stage `{stage}` binds `{field}` to no variable or to one twice")); }
        match *value_type {
            Type::Group(domain, max) if bind.whole => {
                if names.len() != 1 { return fail(format!("stage `{stage}` binds the whole of `{field}` to several variables")); }
                bind.vars.push(self.variable(&names[0], Type::Group(domain, max), binder)?);
            }
            _ if bind.whole => return fail(format!("stage `{stage}` binds the whole of `{field}`, which is not a group")),
            Type::Group(domain, max) => {
                if names.len() > usize::from(max) { return fail(format!("stage `{stage}` binds {} members of `{field}`, which holds at most {max}", names.len())); }
                let choices = if names.len() == 1 { usize::from(max) } else { combinations(usize::from(max), names.len()) };
                // One member is a linear traversal of the actual group. Multiple
                // members combine choices and retain the declared complexity bound.
                if names.len()>1 && choices > GROUP_CHOICES { return fail(format!("stage `{stage}` binds {} members of `{field}` (up to {max}), which is {choices} choices and more than {GROUP_CHOICES}", names.len())); }
                for name in names { let variable = self.variable(name, Type::Id(domain), binder)?; bind.vars.push(variable); }
            }
            _ if names.len() != 1 => return fail(format!("stage `{stage}` binds several variables to `{field}`, which is not a group")),
            Type::Fact => {
                let name = &names[0];
                bind.vars.push(self.variable(name, Type::Fact, binder)?);
                let fact = self.program.domain_id("fact").ok_or_else(|| StoryError("the program has no `fact` domain".into()))?;
                bind.parts = Some([self.variable(&format!("{name}-kind"), Type::Id(fact), binder)?, self.variable(&format!("{name}-first"), Type::Any, binder)?, self.variable(&format!("{name}-second"), Type::Any, binder)?]);
            }
            other => bind.vars.push(self.variable(&names[0], other, binder)?),
        }
        Ok(())
    }

    /// The keyed lookup a stage's candidates come from: its first binding to a variable
    /// that is bound by then and is not a number.
    fn lookup(&self, stage: &mut Stage, source: &StageDef, known: &dyn Fn(usize) -> bool) -> Result<Option<Path>, StoryError> {
        for index in 0..stage.binds.len() {
            let bind = stage.binds[index].clone();
            let keyed = |variable: &usize| known(*variable) && self.variables[*variable].1.keys();
            if let Some(variable) = bind.vars.iter().copied().find(|variable| keyed(variable)) { return Ok(Some(Path::Lookup { field: bind.field, var: variable })); }
            // A fact not yet bound whole is still found by an argument that is, or by its kind.
            if let Some(parts) = bind.parts && let Some(part) = [1, 2, 0].into_iter().find(|part| keyed(&parts[*part])) {
                let name = format!("{}-{}", source.binds[index].field, ["kind", "first", "second"][part]);
                let field = self.field(stage, &name)?.expect("a fact field has its parts");
                return Ok(Some(Path::Lookup { field, var: parts[part] }));
            }
        }
        for pair in &stage.pairs {
            if let Some(variable) = pair.vars.iter().copied().find(|variable| known(*variable)) { return Ok(Some(Path::PairLookup { fields: pair.fields, var: variable })); }
        }
        Ok(None)
    }

    /// Gives a stage its symmetric pairs: two fields of one type that name the same two things in either order.
    fn pairs(&mut self, stage: &mut Stage, source: &StageDef, binder: Option<usize>) -> Result<(), StoryError> {
        for pair in &source.pairs {
            let [first, second] = &pair.fields;
            let (Some(a), Some(b)) = (self.field(stage, first)?, self.field(stage, second)?) else { return fail(format!("stage `{}` pairs `{first}` and `{second}`, which its events do not both have", stage.name)); };
            let value_type = stage.fields[a].1;
            if value_type != stage.fields[b].1 || !matches!(value_type, Type::Id(_)) { return fail(format!("stage `{}` pairs `{first}` and `{second}`, which are not two ids of one kind", stage.name)); }
            if pair.variables[0] == pair.variables[1] { return fail(format!("stage `{}` pairs `{first}` and `{second}` with one variable twice", stage.name)); }
            let vars = [self.variable(&pair.variables[0], value_type, binder)?, self.variable(&pair.variables[1], value_type, binder)?];
            stage.pairs.push(Pair { fields: [a, b], vars });
        }
        Ok(())
    }

    /// Compiles one filter. `own` is the positive stage it belongs to; a negative stage's
    /// filter passes its stage as `trying` instead. `needs` is lowered to the earliest
    /// stage that must be bound before the filter can be decided.
    fn filter(&self, text: &str, own: Option<usize>, stages: &mut [Stage], mut trying: Option<&mut Stage>, needs: &mut usize) -> Result<Expr, StoryError> {
        let source = expr::parse(text).map_err(StoryError)?;
        let (expr, value_type) = self.expr(&source, own, stages, &mut trying, needs)?;
        if value_type != Type::Bool { return fail("is not a condition".into()); }
        Ok(expr)
    }

    fn expr(&self, source: &Source, own: Option<usize>, stages: &mut [Stage], trying: &mut Option<&mut Stage>, needs: &mut usize) -> Result<(Expr, Type), StoryError> {
        match source {
            Source::Integer(value) => Ok((Expr::Const(Value::Number(*value)), Type::Number)),
            Source::Name(name) if name.contains(':') => match self.constants.get(name) {
                Some(Some(value)) => { let Value::Entity(entity) = value else { unreachable!("constants are ids") }; Ok((Expr::Const(value.clone()), Type::Id(entity.domain))) }
                Some(None) => fail(format!("`{name}` names more than one thing")),
                None => fail(format!("`{name}` names nothing in the pack")),
            },
            Source::Name(name) => {
                if let Some((stage, field)) = name.split_once('.') {
                    let index = stages.iter().position(|candidate| candidate.name == stage).ok_or_else(|| StoryError(format!("`{name}` reads a stage that does not exist")))?;
                    let field = self.field(&mut stages[index], field)?.ok_or_else(|| StoryError(format!("`{name}` reads a field stage `{stage}` does not have")))?;
                    if stages[index].soft(index == self.core) && own != Some(index) { return fail(format!("`{name}` reads stage `{stage}`, which may be absent or is a fold; only that stage's own filters can read it")); }
                    *needs = (*needs).min(index);
                    return Ok((Expr::Field { stage: Some(index), field }, stages[index].fields[field].1));
                }
                // A name that is both a field of this stage and a variable means the field.
                let of = if trying.is_some() { None } else { own };
                let stage = match trying { Some(stage) => &mut **stage, None => &mut stages[own.expect("a positive filter has its stage")] };
                if let Some(field) = self.field(stage, name)? { return Ok((Expr::Field { stage: of, field }, stage.fields[field].1)); }
                let variable = self.variables.iter().position(|(known, _)| known == name).ok_or_else(|| StoryError(format!("`{name}` is neither a field of this stage nor a variable")))?;
                let binder = self.binders[variable].ok_or_else(|| StoryError(format!("`{name}` is bound by no stage")))?;
                let binder = match self.firm_binders[variable] {
                    Some(firm) => firm,
                    None if own.is_some_and(|own| trying.is_none() && self.binding[variable].contains(&own)) => binder,
                    None => return fail(format!("`{name}` is bound only by optional or folded stages, so only their own filters can read it")),
                };
                *needs = (*needs).min(binder);
                Ok((Expr::Var(variable), self.variables[variable].1))
            }
            Source::Call { name, args } => {
                let mut compiled = Vec::new();
                for arg in args { compiled.push(self.expr(arg, own, stages, trying, needs)?); }
                let conditions = |compiled: &[(Expr, Type)]| if compiled.iter().all(|(_, value_type)| *value_type == Type::Bool) { Ok(()) } else { fail(format!("`{name}` joins conditions")) };
                let op = match name.as_str() { "eq" => Some(Op::Eq), "ne" => Some(Op::Ne), "lt" => Some(Op::Lt), "le" => Some(Op::Le), "ge" => Some(Op::Ge), "gt" => Some(Op::Gt), _ => None };
                Ok((match name.as_str() {
                    "and" => { conditions(&compiled)?; Expr::And(compiled.into_iter().map(|(expr, _)| expr).collect()) }
                    "or" => { conditions(&compiled)?; Expr::Or(compiled.into_iter().map(|(expr, _)| expr).collect()) }
                    "not" => { conditions(&compiled)?; Expr::Not(Box::new(compiled.remove(0).0)) }
                    _ if op.is_some() => {
                        let op = op.expect("checked");
                        let (right, right_type) = compiled.remove(1);
                        let (left, left_type) = compiled.remove(0);
                        if !left_type.unifies(right_type) { return fail(format!("`{name}` compares values of different types")); }
                        if !matches!(op, Op::Eq | Op::Ne) && ![left_type, right_type].iter().all(|value_type| matches!(value_type, Type::Number | Type::Any)) { return fail(format!("`{name}` orders numbers only")); }
                        Expr::Compare(op, Box::new(left), Box::new(right))
                    }
                    "member" => {
                        if compiled.len() != 2 { return fail("`member` takes a person and a group".into()); }
                        let (group, group_type) = compiled.remove(1);
                        let (who, who_type) = compiled.remove(0);
                        match (who_type, group_type) {
                            (Type::Id(left), Type::Group(right, _)) if left == right => Expr::Member(Box::new(who), Box::new(group)),
                            _ => return fail("`member` asks whether an id is among a group of the same kind".into()),
                        }
                    }
                    table => Expr::In(*self.tables.get(table).ok_or_else(|| StoryError(format!("`{table}` is not a content table")))?, Box::new(compiled.remove(0).0)),
                }, Type::Bool))
            }
        }
    }

    /// A counted line stands for several matches, so it may name only how many, when they began and ended, and who else was in them.
    fn many_line(&self, text: &str) -> Result<Vec<Piece>, StoryError> {
        let mut pieces = Vec::new();
        let mut rest = text;
        while let Some(open) = rest.find('{') {
            if open > 0 { pieces.push(Piece::Text(rest[..open].to_owned())); }
            let close = rest[open..].find('}').map(|close| open + close).ok_or_else(|| StoryError(format!("line `{text}` has an unclosed token")))?;
            pieces.push(match &rest[open + 1..close] {
                "count" => Piece::Count, "first-day" => Piece::FirstDay, "last-day" => Piece::LastDay, "others" => Piece::Others,
                other => return fail(format!("counted line `{text}` names `{{{other}}}`; it may name only count, first-day, last-day and others")),
            });
            rest = &rest[close + 1..];
        }
        if !rest.is_empty() { pieces.push(Piece::Text(rest.to_owned())); }
        Ok(pieces)
    }

    /// Resolves the tokens of an authored line. Under a tally a match holds only its key,
    /// and has no single event for a stage.
    fn line(&self, text: &str, tally: Option<&Tally>, told: bool) -> Result<Vec<Piece>, StoryError> {
        let mut pieces = Vec::new();
        let mut rest = text;
        while let Some(open) = rest.find('{') {
            if open > 0 { pieces.push(Piece::Text(rest[..open].to_owned())); }
            let close = rest[open..].find('}').map(|close| open + close).ok_or_else(|| StoryError(format!("line `{text}` has an unclosed token")))?;
            let token = &rest[open + 1..close];
            pieces.push(match token {
                "first-day" => Piece::FirstDay,
                "last-day" => Piece::LastDay,
                "others" if told => Piece::Others,
                _ => if let Some(stage) = token.strip_suffix(".day") {
                    let index = self.source.stages.iter().position(|candidate| candidate.name == stage).ok_or_else(|| StoryError(format!("line `{text}` reads the day of unknown stage `{stage}`")))?;
                    if tally.is_some() { return fail(format!("line `{text}` reads one stage's day, and a tally has many")); }
                    if self.source.stages[index].optional || self.source.stages[index].horizon_minutes.is_some() || (self.source.stages[index].many && index != self.core) { return fail(format!("line `{text}` reads the day of stage `{stage}`, which may be absent or has many events")); }
                    Piece::StageDay(index)
                } else {
                    let variable = self.variables.iter().position(|(known, _)| known == token).filter(|variable| self.binders[*variable].is_some())
                        .ok_or_else(|| StoryError(format!("line `{text}` has unknown token `{{{token}}}`")))?;
                    if tally.is_some_and(|tally| !tally.per.contains(&variable)) { return fail(format!("line `{text}` reads `{token}`, which is not part of the tally's key")); }
                    Piece::Variable(variable)
                },
            });
            rest = &rest[close + 1..];
        }
        if !rest.is_empty() { pieces.push(Piece::Text(rest.to_owned())); }
        Ok(pieces)
    }
}

fn combinations(n: usize, k: usize) -> usize {
    (0..k.min(n - k)).fold(1usize, |count, index| count.saturating_mul(n - index) / (index + 1))
}

/// The plan of one pattern, as `explain` prints it.
impl Program {
    pub fn explain(&self, name: &str) -> Result<String, StoryError> {
        let index = self.pattern_id(name).ok_or_else(|| StoryError(format!("unknown storylet `{name}`")))?;
        let (pattern, source) = (&self.patterns[usize::from(index)], &self.definition.patterns[usize::from(index)]);
        let kinds = |stage: &StageDef| if stage.kinds.is_empty() { "any event".to_owned() } else { stage.kinds.join(", ") };
        let binds = |stage: &Stage| stage.binds.iter().map(|bind| {
            let variables = bind.vars.iter().map(|variable| pattern.variables[*variable].as_str()).collect::<Vec<_>>().join(", ");
            match stage.fields[bind.field].1 { Type::Group(_, max) => format!("{variables} <- {} (distinct members, at most {max})", stage.fields[bind.field].0), _ => format!("{variables} <- {}", stage.fields[bind.field].0) }
        }).collect::<Vec<_>>();
        let mut out = format!("{name}\n");
        for index in (0..pattern.stages.len()).rev() {
            let stage = &pattern.stages[index];
            let path = match &stage.path {
                Path::Trigger => "every event of its kind, in order".to_owned(),
                Path::DirectCauses(later) => format!("direct causes of {}", pattern.stages[*later].name),
                Path::Ancestors(later) => format!("causes of {} within {CAUSE_DEPTH} links", pattern.stages[*later].name),
                Path::Lookup { field, var } => format!("events with {} = {}", stage.fields[*field].0, pattern.variables[*var]),
                Path::PairLookup { fields, var } => format!("events with {} or {} = {}", stage.fields[fields[0]].0, stage.fields[fields[1]].0, pattern.variables[*var]),
            };
            let mut clauses = binds(stage);
            clauses.extend(stage.pairs.iter().map(|pair| format!("{} and {} are {} and {}, either way round", stage.fields[pair.fields[0]].0, stage.fields[pair.fields[1]].0, pattern.variables[pair.vars[0]], pattern.variables[pair.vars[1]])));
            if stage.optional { clauses.push("optional: a match without it is the same match".to_owned()); }
            if stage.many { clauses.push(format!("folded: every event that fits{}", stage.roster.map_or_else(String::new, |variable| format!(", roster of {}", pattern.variables[variable])))); }
            clauses.extend(stage.links.iter().map(|link| match link.kind {
                LinkKind::After => format!("at least {} minutes before {}", link.minutes, pattern.stages[link.later].name),
                LinkKind::Within => format!("at most {} minutes before {}", link.minutes, pattern.stages[link.later].name),
                LinkKind::DirectlyBecause => format!("a direct cause of {}", pattern.stages[link.later].name),
                LinkKind::Because => format!("a cause of {}", pattern.stages[link.later].name),
            }));
            clauses.extend(stage.decides.iter().map(|filter| format!("where {} (of {})", pattern.filters[*filter].source, pattern.stages[pattern.filters[*filter].stage].name)));
            out.push_str(&format!("  {:<8} {:<10} {path:<36} {}; {}\n", if index + 1 == pattern.stages.len() { "trigger" } else { "then" }, stage.name, kinds(&source.stages[index]), clauses.join("; ")));
        }
        for (at, forward) in pattern.forward.iter().enumerate() {
            let stage = &forward.stage;
            let mut clauses = binds(stage);
            clauses.extend(stage.pairs.iter().map(|pair| format!("{} and {} are {} and {}, either way round", stage.fields[pair.fields[0]].0, stage.fields[pair.fields[1]].0, pattern.variables[pair.vars[0]], pattern.variables[pair.vars[1]])));
            if stage.many { clauses.push("folded: every event that fits".to_owned()); }
            clauses.extend(forward.links.iter().map(|link| format!("{} {}", match link.kind { LinkKind::After => "at least a while after", LinkKind::Within => "soon after", LinkKind::DirectlyBecause => "a direct effect of", LinkKind::Because => "an effect of" }, if link.earlier < pattern.stages.len() { pattern.stages[link.earlier].name.as_str() } else { pattern.forward[link.earlier - pattern.stages.len()].stage.name.as_str() })));
            out.push_str(&format!("  {:<8} {:<10} {:<36} {}; {}\n", "after", stage.name, format!("within {} days of the core, read when told", stage.horizon_minutes.unwrap_or(0) / 1440), kinds(&source.stages[pattern.stages.len() + at]), clauses.join("; ")));
        }
        for (negative, source) in pattern.negatives.iter().zip(&source.unless) {
            let Path::Lookup { field, var } = &negative.stage.path else { unreachable!("a negative stage is looked up") };
            let mut clauses = binds(&negative.stage);
            clauses.extend(source.stage.filters.iter().map(|filter| format!("where {filter}")));
            out.push_str(&format!("  {:<8} {:<10} {} with {} = {} between {} and {}; {}\n", "unless", negative.stage.name, kinds(&source.stage), negative.stage.fields[*field].0, pattern.variables[*var],
                pattern.stages[negative.between[0]].name, pattern.stages[negative.between[1]].name, clauses.join("; ")));
        }
        if let Some(tally) = &source.tally {
            out.push_str(&format!("  tally    {} per {} at least {}{}\n", tally.distinct.as_ref().map_or_else(|| "instances".to_owned(), |variable| format!("distinct {variable}")), tally.per.join(", "), tally.at_least,
                tally.span_minutes.map_or_else(String::new, |minutes| format!(" within {minutes} minutes"))));
        }
        if pattern.roles.is_empty() {
            out.push_str(&format!("  cast {}\n", source.cast.iter().map(|cast| cast.variable.as_str()).collect::<Vec<_>>().join(", ")));
        } else {
            out.push_str(&format!("  roles {}\n", pattern.roles.iter().map(|role| format!("{} = {}{}", role.name, pattern.variables[role.variable], if role.many.is_some() { " (roster)" } else if role.optional { " (optional)" } else { "" })).collect::<Vec<_>>().join(", ")));
            out.push_str(&format!("  identity {}\n", pattern.cast.iter().map(|(variable, _)| pattern.variables[*variable].as_str()).collect::<Vec<_>>().join(", ")));
        }
        if let Some(episode) = &pattern.episode { out.push_str(&format!("  one episode while its identity recurs within {} days\n", episode.gap_minutes / 1440)); }
        Ok(out)
    }
}
