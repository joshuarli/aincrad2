//! Reads a world's chronicle as the story program's typed events, and says what the
//! program recognised in the words its storylets give. This is the only place that
//! knows both a chronicle event's slots and a story value.

use std::collections::{BTreeMap, BTreeSet};
use a2_base::SimTime;
use a2_base::ids::{BossId, CareerId, EventId, ItemId, ItemKindId, LocationId, MonsterId, PlayerId, TraitId};
use a2_content::{ChronicleDomain, ChronicleFieldSlot, ChronicleValueType, Content, FactType};
use a2_sim::World;
use a2_sim::state::{ChronicleEvent, FactKey};
use a2_story::{DomainId, EntityId, Piece, Program, StoryError, StoryMatch, Value};
use crate::told::{Entity, Told};

fn entity(domain: ChronicleDomain, id: u32) -> Value { Value::Entity(EntityId { domain: DomainId(domain as u16), id }) }

/// A story program's domains are positions in the chronicle's list; a program built
/// against another list would read every id as something else.
fn check_domains(program: &Program) -> Result<(), StoryError> {
    if program.definition.domains.iter().map(String::as_str).eq(ChronicleDomain::ALL.iter().map(|(_, name)| *name)) { Ok(()) }
    else { Err(StoryError("the story program's value domains are not the chronicle's".into())) }
}

fn fact_value(content: &Content, fact: FactKey) -> Value {
    let mut parts = vec![entity(ChronicleDomain::Fact, u32::from(fact.kind.0))];
    for (kind, raw) in content.facts[fact.kind.index()].args.iter().zip([fact.a, fact.b]) {
        parts.push(match kind.domain() {
            Some(domain) => entity(domain, raw),
            None if *kind == FactType::Bool => Value::Bool(raw != 0),
            None => Value::Number(i32::try_from(raw).expect("a fact's numeric argument fits a story number")),
        });
    }
    Value::Fact(parts)
}

/// Reads chronicle events as the story program's typed events, one at a time.
pub struct Typist<'a> { world: &'a World, content: &'a Content, kinds: Vec<a2_story::KindId> }

impl<'a> Typist<'a> {
    pub fn new(world: &'a World, content: &'a Content, program: &Program) -> Result<Self, StoryError> {
        check_domains(program)?;
        let kinds = content.chronicle_kinds.iter().map(|kind| {
            let id = program.kind_id(&kind.name).ok_or_else(|| StoryError(format!("the story program has no schema for chronicle kind `{}`", kind.name)))?;
            let fields = &program.definition.schemas[usize::from(id.0)].fields;
            if !fields.iter().map(|field| &field.name).eq(kind.schema.roles.iter().map(|role| &role.name).chain(kind.schema.fields.iter().map(|field| &field.name))) {
                return Err(StoryError(format!("the story program's schema for `{}` is not the world pack's", kind.name)));
            }
            Ok(id)
        }).collect::<Result<Vec<_>, _>>()?;
        Ok(Self { world, content, kinds })
    }

    /// One event with the direct causes given.
    pub fn typed(&self, event: &ChronicleEvent, causes: Vec<EventId>) -> a2_story::Event {
        let (world, content) = (self.world, self.content);
        let definition = &content.chronicle_kinds[event.kind.index()];
        let mut values = Vec::with_capacity(definition.schema.roles.len() + definition.schema.fields.len());
        let mut actors = event.actors.iter();
        for role in &definition.schema.roles {
            values.push(match role.value_type {
                ChronicleValueType::Group { .. } => {
                    let members: BTreeSet<EntityId> = actors.by_ref().map(|actor| EntityId { domain: DomainId(ChronicleDomain::Person as u16), id: actor.0 }).collect();
                    Some(Value::Group(members.into_iter().collect()))
                }
                _ => actors.next().map(|actor| entity(ChronicleDomain::Person, actor.0)),
            });
        }
        for field in &definition.schema.fields {
            let typed = |raw: i32| match field.value_type {
                ChronicleValueType::Id(domain) => entity(domain, u32::try_from(raw).expect("a typed chronicle id is nonnegative")),
                _ => Value::Number(raw),
            };
            values.push(match field.slot {
                ChronicleFieldSlot::Item => event.item.map(|item| entity(ChronicleDomain::Item, item.0)),
                ChronicleFieldSlot::ItemKind => event.item.map(|item| entity(ChronicleDomain::ItemKind, u32::from(world.items[item.index()].kind.0))),
                ChronicleFieldSlot::Commitment => event.commitment.map(|commitment| entity(ChronicleDomain::Commitment, commitment.0)),
                ChronicleFieldSlot::Fact => event.fact.map(|fact| fact_value(content, fact)),
                ChronicleFieldSlot::Value => Some(typed(event.value)),
                ChronicleFieldSlot::Second => event.second.map(typed),
            });
        }
        a2_story::Event {
            id: event.id, time: event.time, kind: self.kinds[event.kind.index()],
            place: EntityId { domain: DomainId(ChronicleDomain::Location as u16), id: u32::from(event.location.0) },
            values, causes,
        }
    }
}

/// What a card reads of the chronicle: the events it rests on, the causes some of them cite, and the events of some kinds that came after one.
/// Only the kinds a story's stages after its core look for are indexed, so that a window of a few days is found without a scan of the run.
pub struct Reader<'a> { typist: Typist<'a>, causes: crate::history::Causes<'a>, wanted: Vec<Vec<u32>> }

impl<'a> Reader<'a> {
    pub fn new(world: &'a World, content: &'a Content, program: &Program) -> Result<Self, StoryError> {
        let typist = Typist::new(world, content, program)?;
        let mut wanted = vec![Vec::new(); content.chronicle_kinds.len()];
        let looked_for: BTreeSet<usize> = program.forward_kinds().into_iter().filter_map(|kind| typist.kinds.iter().position(|known| *known == kind)).collect();
        if !looked_for.is_empty() {
            for (position, event) in world.chronicle.iter().enumerate() {
                if looked_for.contains(&event.kind.index()) { wanted[event.kind.index()].push(u32::try_from(position).expect("a chronicle fits its ids")); }
            }
        }
        Ok(Self { causes: crate::history::Causes::new(world), typist, wanted })
    }
}

impl a2_story::Record for Reader<'_> {
    fn event(&self, id: EventId) -> a2_story::Event { self.typist.typed(&self.typist.world.chronicle[id.index()], Vec::new()) }
    fn causes(&self, id: EventId) -> Vec<EventId> {
        let event = &self.typist.world.chronicle[id.index()];
        if self.typist.content.chronicle_kinds[event.kind.index()].schema.caused { self.causes.direct(event) } else { Vec::new() }
    }
    fn later(&self, kinds: &[a2_story::KindId], after: EventId, until: SimTime, visible: u32) -> Vec<a2_story::Event> {
        let world = self.typist.world;
        let mut found: Vec<u32> = Vec::new();
        for kind in kinds {
            let Some(index) = self.typist.kinds.iter().position(|known| known == kind) else { continue; };
            let positions = &self.wanted[index];
            let from = positions.partition_point(|position| *position <= after.0);
            found.extend(positions[from..].iter().copied().take_while(|position| *position < visible && world.chronicle[*position as usize].time <= until));
        }
        found.sort_unstable();
        found.into_iter().map(|position| self.event(world.chronicle[position as usize].id)).collect()
    }
}

/// The chronicle as typed events, each with its recorded direct causes.
pub fn typed_events(world: &World, content: &Content, program: &Program) -> Result<Vec<a2_story::Event>, StoryError> {
    let typist = Typist::new(world, content, program)?;
    let causes = crate::history::Causes::new(world);
    Ok(world.chronicle.iter().map(|event| typist.typed(event, if content.chronicle_kinds[event.kind.index()].schema.caused { causes.direct(event) } else { Vec::new() })).collect())
}

/// Every match of the program in a world's chronicle.
pub fn recognise(program: &Program, world: &World, content: &Content) -> Result<Vec<StoryMatch>, StoryError> {
    a2_story::recognise(program, &typed_events(world, content, program)?)
}

#[cfg(test)]
struct ChronicleSource<'a> {
    typist: Typist<'a>,
    causes: crate::history::Causes<'a>,
    reader: std::cell::RefCell<a2_model::chronicle::ChronicleReader<'a>>,
}

#[cfg(test)]
impl a2_story::EventSource for ChronicleSource<'_> {
    fn len(&self) -> usize { self.typist.world.chronicle.len() }
    fn event(&self, ordinal: usize) -> std::borrow::Cow<'_, a2_story::Event> {
        let mut reader = self.reader.borrow_mut();
        let event = reader.get(ordinal).expect("an event source ordinal is within the chronicle");
        let causes = if self.typist.content.chronicle_kinds[event.kind.index()].schema.caused && !event.reasons.is_empty() { self.causes.direct_at_reader_slot(ordinal, event) } else { Vec::new() };
        std::borrow::Cow::Owned(self.typist.typed(event, causes))
    }
    fn event_fields(&self, ordinal: usize) -> std::borrow::Cow<'_, a2_story::Event> {
        let mut reader = self.reader.borrow_mut();
        let event = reader.get(ordinal).expect("an event source ordinal is within the chronicle");
        std::borrow::Cow::Owned(self.typist.typed(event, Vec::new()))
    }
}

struct CanonicalChronicleSource<'a> {
    typist: Typist<'a>,
    causes: crate::history::CanonicalCauses,
    view: a2_model::chronicle::ChronicleViewCell<'a>,
}

impl a2_story::EventSource for CanonicalChronicleSource<'_> {
    fn len(&self) -> usize { self.view.len() }
    fn event(&self, ordinal: usize) -> std::borrow::Cow<'_, a2_story::Event> {
        let mut view = self.view.borrow_mut();
        let event = view.get(ordinal).expect("an event source ordinal is within the chronicle").clone();
        let causes = if self.typist.content.chronicle_kinds[event.kind.index()].schema.caused { self.causes.direct(&mut view, &event) } else { Vec::new() };
        std::borrow::Cow::Owned(self.typist.typed(&event, causes))
    }
    fn event_fields(&self, ordinal: usize) -> std::borrow::Cow<'_, a2_story::Event> {
        let mut view = self.view.borrow_mut();
        let event = view.get(ordinal).expect("an event source ordinal is within the chronicle");
        std::borrow::Cow::Owned(self.typist.typed(event, Vec::new()))
    }
}

struct ResidentChronicleSource<'a> {
    typist: Typist<'a>,
    causes: crate::history::Causes<'a>,
    view: a2_model::chronicle::ChronicleViewCell<'a>,
}

impl a2_story::EventSource for ResidentChronicleSource<'_> {
    fn len(&self) -> usize { self.view.len() }
    fn event(&self, ordinal: usize) -> std::borrow::Cow<'_, a2_story::Event> {
        let mut view = self.view.borrow_mut();
        let event = view.get(ordinal).expect("an event source ordinal is within the chronicle");
        let causes = if self.typist.content.chronicle_kinds[event.kind.index()].schema.caused { self.causes.direct(event) } else { Vec::new() };
        std::borrow::Cow::Owned(self.typist.typed(event, causes))
    }
    fn event_fields(&self, ordinal: usize) -> std::borrow::Cow<'_, a2_story::Event> {
        let mut view = self.view.borrow_mut();
        let event = view.get(ordinal).expect("an event source ordinal is within the chronicle");
        std::borrow::Cow::Owned(self.typist.typed(event, Vec::new()))
    }
}

enum UnsealedStorySource<'a> { Reconstructed(CanonicalChronicleSource<'a>), Resident(ResidentChronicleSource<'a>) }
impl a2_story::EventSource for UnsealedStorySource<'_> {
    fn len(&self) -> usize { match self { Self::Reconstructed(source) => source.len(), Self::Resident(source) => source.len() } }
    fn event(&self, ordinal: usize) -> std::borrow::Cow<'_, a2_story::Event> { match self { Self::Reconstructed(source) => source.event(ordinal), Self::Resident(source) => source.event(ordinal) } }
    fn event_fields(&self, ordinal: usize) -> std::borrow::Cow<'_, a2_story::Event> { match self { Self::Reconstructed(source) => source.event_fields(ordinal), Self::Resident(source) => source.event_fields(ordinal) } }
}

fn unsealed_story_source<'a>(program: &Program, world: &'a World, content: &'a Content) -> Result<UnsealedStorySource<'a>, StoryError> {
    use a2_model::chronicle::UnsealedChronicleView;
    let view = world.chronicle.unsealed_view();
    let typist = Typist::new(world, content, program)?;
    Ok(match view {
        UnsealedChronicleView::Reconstructed(mut view) => {
            let causes = crate::history::CanonicalCauses::new(&mut view);
            UnsealedStorySource::Reconstructed(CanonicalChronicleSource { typist, causes, view: a2_model::chronicle::ChronicleViewCell::new(view) })
        }
        UnsealedChronicleView::Resident(view) => UnsealedStorySource::Resident(ResidentChronicleSource { typist, causes: crate::history::Causes::new(world), view: a2_model::chronicle::ChronicleViewCell::new(view) }),
    })
}

/// Recognises the sequence exposed by literal `unseal(); iter()`, constructing typed events on demand.
/// Directly sealed logs are reconstructed; shared logs retain their resident sequence and ordinary causes.
/// Defers validation errors until all events have been converted; conversion panics propagate.
/// Index allocation or indexing can panic before later conversions, unlike materializing first.
pub fn recognise_chronicle(program: &Program, world: &World, content: &Content) -> Result<Vec<StoryMatch>, StoryError> {
    let source = unsealed_story_source(program, world, content)?;
    a2_story::recognise_source_deferred_validation(program, &source)
}

struct BatchStorySource<'a, 'w> {
    typist: Typist<'w>,
    causes: Option<crate::history::CanonicalCauses>,
    resident_causes: Option<crate::history::Causes<'w>>,
    view: &'a a2_model::chronicle::ChronicleViewCell<'w>,
}
impl a2_story::EventSource for BatchStorySource<'_, '_> {
    fn len(&self) -> usize { self.view.len() }
    fn event(&self, ordinal: usize) -> std::borrow::Cow<'_, a2_story::Event> {
        let mut view = self.view.borrow_mut();
        let event = view.get(ordinal).expect("an event source ordinal is within the chronicle").clone();
        let causes = if self.typist.content.chronicle_kinds[event.kind.index()].schema.caused {
            match (&self.causes, &self.resident_causes) {
                (Some(causes), _) => causes.direct(&mut view, &event),
                (None, Some(causes)) => causes.direct(&event),
                (None, None) => unreachable!("one cause index is built per batch mode"),
            }
        } else { Vec::new() };
        std::borrow::Cow::Owned(self.typist.typed(&event, causes))
    }
    fn event_fields(&self, ordinal: usize) -> std::borrow::Cow<'_, a2_story::Event> {
        let mut view = self.view.borrow_mut();
        let event = view.get(ordinal).expect("an event source ordinal is within the chronicle");
        std::borrow::Cow::Owned(self.typist.typed(event, Vec::new()))
    }
}

/// What a recognised shape says in the life of one of its cast.
#[derive(Clone, Debug)]
pub struct StoryLine { pub player: PlayerId, pub pattern: u16, pub from: SimTime, pub to: SimTime, pub told: Told, pub evidence: Vec<EventId>, pub weight: u16 }

/// What was recognised in one world: its matches, counted and told. A world read with no
/// story program has none of either.
#[derive(Clone, Debug, Default)]
pub struct Recognised {
    pub matches: Vec<StoryMatch>,
    pub lines: Vec<StoryLine>,
    /// For each storylet of the program, how many matches it has that are not repeats.
    pub counts: BTreeMap<String, usize>,
}

impl Recognised {
    pub fn of(program: &Program, world: &World, content: &Content) -> Result<Self, StoryError> {
        Ok(Self::from_matches(program, world, content, recognise(program, world, content)?))
    }

    /// Recognises and tells stories from a chronicle that may contain sealed segments.
    pub fn of_chronicle(program: &Program, world: &World, content: &Content) -> Result<Self, StoryError> {
        let source = unsealed_story_source(program, world, content)?;
        let matches = a2_story::recognise_source_deferred_validation(program, &source)?;
        let view = match source {
            UnsealedStorySource::Reconstructed(source) => Some(source.view),
            UnsealedStorySource::Resident(_) => None,
        };
        let teller = Teller { program, world, content };
        let lines = teller.lines_with(&matches, view.as_ref());
        let counts = program.definition.patterns.iter().enumerate().map(|(index, pattern)| (pattern.name.clone(), matches.iter().filter(|matched| usize::from(matched.pattern) == index && !matched.repeat).count())).collect();
        Ok(Self { matches, lines, counts })
    }

    /// Recognises and tells using a batch view bound to its world.
    pub fn of_batch(program: &Program, batch: &a2_sim::world::BatchChronicle<'_>) -> Result<Self, StoryError> {
        let world = batch.world();
        let content = &world.content;
        let typist = Typist::new(world, content, program)?;
        let reconstructed = batch.reconstructed();
        let causes = reconstructed.then(|| crate::history::CanonicalCauses::new(&mut batch.view().borrow_mut()));
        let resident_causes = (!reconstructed).then(|| crate::history::Causes::new(world));
        let source = BatchStorySource { typist, causes, resident_causes, view: batch.view() };
        let matches = a2_story::recognise_source_deferred_validation(program, &source)?;
        let view = batch.reconstructed().then_some(batch.view());
        let lines = Teller { program, world, content }.lines_with(&matches, view);
        let counts = program.definition.patterns.iter().enumerate().map(|(index, pattern)| (pattern.name.clone(), matches.iter().filter(|matched| usize::from(matched.pattern) == index && !matched.repeat).count())).collect();
        Ok(Self { matches, lines, counts })
    }

    /// As `of`, for matches already rebuilt from this world and this program.
    pub fn from_matches(program: &Program, world: &World, content: &Content, matches: Vec<StoryMatch>) -> Self {
        let teller = Teller { program, world, content };
        let lines = teller.lines(&matches);
        let counts = program.definition.patterns.iter().enumerate().map(|(index, pattern)| (pattern.name.clone(), matches.iter().filter(|matched| usize::from(matched.pattern) == index && !matched.repeat).count())).collect();
        Self { matches, lines, counts }
    }
}

struct EvidenceTimes(Vec<(EventId, Option<SimTime>)>);

impl EvidenceTimes {
    fn new<'a>(reader: &mut a2_model::chronicle::ChronicleReader<'_>, view: Option<&crate::retelling::CanonicalView<'_>>, matches: impl Iterator<Item = &'a StoryMatch>) -> Self {
        let mut ids = BTreeSet::new();
        for matched in matches {
            ids.extend(matched.evidence.iter().copied());
            ids.insert(matched.completed);
            ids.extend(matched.stage_events.iter().flatten().copied());
        }
        Self(ids.into_iter().map(|id| (id, match view { Some(view) => view.borrow_mut().get(id.index()).map(|event| event.time), None => reader.get(id.index()).map(|event| event.time) })).collect())
    }
}

fn event_time(reader: &mut a2_model::chronicle::ChronicleReader<'_>, view: Option<&crate::retelling::CanonicalView<'_>>, times: Option<&EvidenceTimes>, id: EventId) -> SimTime {
    if let Some(times) = times && let Ok(at) = times.0.binary_search_by_key(&id, |(event, _)| *event) {
        return times.0[at].1.expect("a story event is in the chronicle");
    }
    match view { Some(view) => view.borrow_mut().get(id.index()).expect("a story event is in the chronicle").time, None => reader.get(id.index()).expect("a story event is in the chronicle").time }
}

/// Says matches in the words their storylets give, naming what a value is in its world.
pub struct Teller<'a> { pub program: &'a Program, pub world: &'a World, pub content: &'a Content }

impl Teller<'_> {
    fn template(&self, name: &str) -> &str {
        &self.world.telling.template(name).unwrap_or_else(|| panic!("missing presentation template {name}")).text
    }
    fn person(&self, player: PlayerId) -> Told { Told::naming(crate::history::player_name(self.world, self.content, player), Entity::Player(player)) }
    fn day(&self, reader: &mut a2_model::chronicle::ChronicleReader<'_>, view: Option<&crate::retelling::CanonicalView<'_>>, times: Option<&EvidenceTimes>, event: EventId) -> Told { event_time(reader, view, times, event).day().to_string().into() }
    fn row(&self, parts: Vec<Told>) -> Told {
        let last = parts.len().saturating_sub(1);
        let mut row = Told::default();
        for (index, part) in parts.into_iter().enumerate() {
            if index > 0 { row.push(self.template(if index == last { "biography-list-last-separator" } else { "biography-list-separator" })); }
            row.push(part);
        }
        row
    }

    pub(crate) fn value(&self, value: &Value) -> Told {
        self.value_with(&mut self.world.chronicle.reader(), None, value)
    }

    fn value_with(&self, reader: &mut a2_model::chronicle::ChronicleReader<'_>, view: Option<&crate::retelling::CanonicalView<'_>>, value: &Value) -> Told {
        let Value::Entity(named) = value else {
            return match value {
                Value::Number(number) => number.to_string().into(),
                Value::Bool(truth) => if *truth { "true" } else { "false" }.into(),
                Value::Event(event) => match view {
                    Some(view) => { let event = view.borrow_mut().get(event.index()).expect("a story event is in the chronicle").clone(); crate::history::sentence_canonical(self.world, &event, view) }
                    None => crate::history::sentence(self.world, reader.get(event.index()).expect("a story event is in the chronicle"), &[]),
                }.into(),
                Value::Group(members) => self.row(members.iter().map(|member| self.value_with(reader, view, &Value::Entity(*member))).collect()),
                Value::Fact(parts) => Told::join(parts.iter().map(|part| self.value_with(reader, view, part)), " "),
                Value::Entity(_) => unreachable!("handled above"),
            };
        };
        let domain = ChronicleDomain::ALL[usize::from(named.domain.0)].0;
        let id = named.id;
        let words = self.world.domain_words(domain, i32::try_from(id).expect("an id fits a chronicle value")).unwrap_or_else(|| panic!("a match names {} {id}, which the world does not have", domain.name()));
        let short = |id: u32| u16::try_from(id).expect("a content id fits its type");
        match domain {
            ChronicleDomain::Person => self.person(PlayerId(id)),
            ChronicleDomain::Location => Told::naming(&words, Entity::Location(LocationId(short(id)))),
            ChronicleDomain::Item => Told::naming(&words, Entity::Gear(ItemId(id))),
            ChronicleDomain::ItemKind => Told::naming(&words, Entity::Kind(ItemKindId(short(id)))),
            ChronicleDomain::Monster => Told::naming(&words, Entity::Monster(MonsterId(short(id)))),
            ChronicleDomain::Boss => Told::naming(&words, Entity::Boss(BossId(short(id)))),
            ChronicleDomain::Career => Told::naming(&words.replace('-', " "), Entity::Career(CareerId(short(id)))),
            ChronicleDomain::Trait => Told::naming(&words.to_lowercase(), Entity::Trait(TraitId(short(id)))),
            _ => words.replace('-', " ").into(),
        }
    }

    /// The people of a match's cast, in cast order.
    pub fn people(&self, matched: &StoryMatch) -> Vec<PlayerId> {
        let mut people: Vec<PlayerId> = matched.cast.iter().chain(self.program.role_variables(matched.pattern).iter().filter_map(|variable| matched.values[*variable].as_ref()))
            .filter_map(|value| match value { Value::Entity(named) if named.domain.0 == ChronicleDomain::Person as u16 => Some(PlayerId(named.id)), _ => None }).collect();
        // The cast comes first, in presentation order; a part named beside it follows once.
        let mut seen = BTreeSet::new();
        people.retain(|player| seen.insert(*player));
        people
    }

    /// One authored line of a match. `others` is whoever the line calls the others.
    pub fn say(&self, matched: &StoryMatch, pieces: &[Piece], others: &[PlayerId]) -> Told {
        self.say_with(&mut self.world.chronicle.reader(), None, None, matched, pieces, others)
    }

    fn say_with(&self, reader: &mut a2_model::chronicle::ChronicleReader<'_>, view: Option<&crate::retelling::CanonicalView<'_>>, times: Option<&EvidenceTimes>, matched: &StoryMatch, pieces: &[Piece], others: &[PlayerId]) -> Told {
        let mut told = Told::default();
        for piece in pieces {
            match piece {
                Piece::Text(text) => told.push(text.as_str()),
                // Only an argument a fact turned out not to have is unbound in a match; a schema cannot know a fact's arity.
                Piece::Variable(variable) => told.push(matched.values[*variable].as_ref().map_or_else(|| "something".into(), |value| self.value_with(reader, view, value))),
                Piece::Others => told.push(self.row(others.iter().map(|player| self.person(*player)).collect())),
                Piece::Count => told.push("1"),
                Piece::FirstDay => told.push(self.day(reader, view, times, matched.evidence[0])),
                Piece::LastDay => told.push(self.day(reader, view, times, *matched.evidence.last().expect("a match rests on events"))),
                Piece::StageDay(stage) => told.push(self.day(reader, view, times, matched.stage_events[*stage].expect("a day is told of a stage every match has"))),
            }
        }
        told
    }

    /// A counted line standing for several matches of one pattern in one life: how many, from the day
    /// the first began to the day the last ended, and everyone else who was in them.
    fn say_counted(&self, reader: &mut a2_model::chronicle::ChronicleReader<'_>, view: Option<&crate::retelling::CanonicalView<'_>>, times: Option<&EvidenceTimes>, matches: &[&StoryMatch], pieces: &[Piece], player: PlayerId) -> Told {
        let others: BTreeSet<PlayerId> = matches.iter().flat_map(|matched| self.people(matched)).filter(|other| *other != player).collect();
        let first = matches.iter().map(|matched| matched.evidence[0]).min_by_key(|event| (event_time(reader, view, times, *event), *event)).expect("several matches");
        let last = matches.iter().map(|matched| matched.completed).max_by_key(|event| (event_time(reader, view, times, *event), *event)).expect("several matches");
        let mut told = Told::default();
        for piece in pieces {
            match piece {
                Piece::Text(text) => told.push(text.as_str()),
                Piece::Count => told.push(crate::history::amount_word(self.world, matches.len()).as_str()),
                Piece::FirstDay => told.push(self.day(reader, view, times, first)),
                Piece::LastDay => told.push(self.day(reader, view, times, last)),
                Piece::Others => told.push(self.row(others.iter().map(|other| self.person(*other)).collect())),
                Piece::Variable(_) | Piece::StageDay(_) => unreachable!("a counted line names only count, days and others"),
            }
        }
        told
    }

    /// The lines the matches give each of their people. A line that speaks of the others
    /// is told once of each person, of everyone they shared that storylet with.
    pub fn lines(&self, matches: &[StoryMatch]) -> Vec<StoryLine> { self.lines_with(matches, None) }

    fn lines_with(&self, matches: &[StoryMatch], view: Option<&crate::retelling::CanonicalView<'_>>) -> Vec<StoryLine> {
        let reader = std::cell::RefCell::new(self.world.chronicle.reader());
        let mut shared = BTreeMap::<(u16, usize, PlayerId), Vec<&StoryMatch>>::new();
        let mut singles = BTreeMap::<(u16, usize, PlayerId), Vec<&StoryMatch>>::new();
        let mut lines = Vec::new();
        for matched in matches.iter().filter(|matched| !matched.repeat) {
            for (index, line) in self.program.told(matched.pattern).iter().enumerate() {
                for variable in &line.of {
                    let Some(Value::Entity(named)) = &matched.values[*variable] else { continue; };
                    if named.domain.0 != ChronicleDomain::Person as u16 { continue; }
                    let player = PlayerId(named.id);
                    if line.pieces.contains(&Piece::Others) { shared.entry((matched.pattern, index, player)).or_default().push(matched); continue; }
                    singles.entry((matched.pattern, index, player)).or_default().push(matched);
                }
            }
        }
        let times = EvidenceTimes::new(&mut reader.borrow_mut(), view, singles.values().chain(shared.values()).flatten().copied());
        let time = |event: &EventId| event_time(&mut reader.borrow_mut(), view, Some(&times), *event);
        for ((pattern, index, player), matches) in singles {
            let line = &self.program.told(pattern)[index];
            let weight = self.program.definition.patterns[usize::from(pattern)].weight;
            if let (Some(many), true) = (&line.many, matches.len() > 1) {
                let evidence: BTreeSet<EventId> = matches.iter().flat_map(|matched| matched.evidence.iter().copied()).collect();
                let evidence: Vec<EventId> = evidence.into_iter().collect();
                lines.push(StoryLine { player, pattern, from: evidence.iter().map(time).min().expect("a match rests on events"), to: evidence.iter().map(time).max().expect("a match rests on events"), told: self.say_counted(&mut reader.borrow_mut(), view, Some(&times), &matches, many, player), evidence, weight });
                continue;
            }
            for matched in matches {
                let to = time(&matched.completed);
                let from = if self.program.definition.patterns[usize::from(pattern)].tally.is_some() { time(&matched.evidence[0]) } else { to };
                lines.push(StoryLine { player, pattern, from, to, told: self.say_with(&mut reader.borrow_mut(), view, Some(&times), matched, &line.pieces, &[]), evidence: matched.evidence.clone(), weight });
            }
        }
        for ((pattern, index, player), matches) in shared {
            let others: BTreeSet<PlayerId> = matches.iter().flat_map(|matched| self.people(matched)).filter(|other| *other != player).collect();
            let evidence: BTreeSet<EventId> = matches.iter().flat_map(|matched| matched.evidence.iter().copied()).collect();
            let evidence: Vec<EventId> = evidence.into_iter().collect();
            let told = self.say_with(&mut reader.borrow_mut(), view, Some(&times), matches[0], &self.program.told(pattern)[index].pieces, &others.into_iter().collect::<Vec<_>>());
            lines.push(StoryLine { player, pattern, from: evidence.iter().map(time).min().expect("a match rests on events"), to: evidence.iter().map(time).max().expect("a match rests on events"), told, evidence, weight: self.program.definition.patterns[usize::from(pattern)].weight });
        }
        lines
    }

    #[cfg(test)]
    fn lines_oracle(&self, matches: &[StoryMatch]) -> Vec<StoryLine> {
        let reader = std::cell::RefCell::new(self.world.chronicle.reader());
        let time = |event: &EventId| reader.borrow_mut().get(event.index()).expect("a story event is in the chronicle").time;
        let mut shared = BTreeMap::<(u16, usize, PlayerId), Vec<&StoryMatch>>::new();
        let mut singles = BTreeMap::<(u16, usize, PlayerId), Vec<&StoryMatch>>::new();
        let mut lines = Vec::new();
        for matched in matches.iter().filter(|matched| !matched.repeat) {
            for (index, line) in self.program.told(matched.pattern).iter().enumerate() {
                for variable in &line.of {
                    let Some(Value::Entity(named)) = &matched.values[*variable] else { continue; };
                    if named.domain.0 != ChronicleDomain::Person as u16 { continue; }
                    let player = PlayerId(named.id);
                    if line.pieces.contains(&Piece::Others) { shared.entry((matched.pattern, index, player)).or_default().push(matched); continue; }
                    singles.entry((matched.pattern, index, player)).or_default().push(matched);
                }
            }
        }
        for ((pattern, index, player), matches) in singles {
            let line = &self.program.told(pattern)[index];
            let weight = self.program.definition.patterns[usize::from(pattern)].weight;
            if let (Some(many), true) = (&line.many, matches.len() > 1) {
                let evidence: BTreeSet<EventId> = matches.iter().flat_map(|matched| matched.evidence.iter().copied()).collect();
                let evidence: Vec<EventId> = evidence.into_iter().collect();
                lines.push(StoryLine { player, pattern, from: evidence.iter().map(time).min().expect("a match rests on events"), to: evidence.iter().map(time).max().expect("a match rests on events"), told: self.say_counted(&mut reader.borrow_mut(), None, None, &matches, many, player), evidence, weight });
                continue;
            }
            for matched in matches {
                let to = time(&matched.completed);
                let from = if self.program.definition.patterns[usize::from(pattern)].tally.is_some() { time(&matched.evidence[0]) } else { to };
                lines.push(StoryLine { player, pattern, from, to, told: self.say_with(&mut reader.borrow_mut(), None, None, matched, &line.pieces, &[]), evidence: matched.evidence.clone(), weight });
            }
        }
        for ((pattern, index, player), matches) in shared {
            let others: BTreeSet<PlayerId> = matches.iter().flat_map(|matched| self.people(matched)).filter(|other| *other != player).collect();
            let evidence: BTreeSet<EventId> = matches.iter().flat_map(|matched| matched.evidence.iter().copied()).collect();
            let evidence: Vec<EventId> = evidence.into_iter().collect();
            let told = self.say_with(&mut reader.borrow_mut(), None, None, matches[0], &self.program.told(pattern)[index].pieces, &others.into_iter().collect::<Vec<_>>());
            lines.push(StoryLine { player, pattern, from: evidence.iter().map(time).min().expect("a match rests on events"), to: evidence.iter().map(time).max().expect("a match rests on events"), told, evidence, weight: self.program.definition.patterns[usize::from(pattern)].weight });
        }
        lines
    }
}

#[cfg(test)]
mod source_tests {
    use super::*;
    use a2_base::ids::{CommitmentId, LocationId};
    use a2_protocol::{Reason, ReasonRef};
    use a2_story::{BindDef, CastDef, LinkDef, LinkKind, PatternDef, StageDef, ToldDef};

    #[test]
    fn chronicle_telling_matches_literal_unseal_after_retained_time_edit() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let content = a2_cardinal::compile(&root).unwrap();
        let mut definition = a2_cardinal::story::compile(&root, &[], &content).unwrap().definition;
        let stage = |name: &str| StageDef { name: name.into(), kinds: vec!["death".into()], binds: vec![BindDef { field: "who".into(), variables: vec!["p".into()], whole: false }], ..StageDef::default() };
        let mut later = stage("later");
        later.links.push(LinkDef { kind: LinkKind::DirectlyBecause, stage: "earlier".into(), minutes: 0 });
        definition.patterns = vec![PatternDef { name: "causal-deaths".into(), stages: vec![stage("earlier"), later], cast: vec![CastDef { variable: "p".into(), as_domain: None }], weight: 500, told: vec![ToldDef { of: vec!["p".into()], text: "{p}: {first-day}, {last-day}, {earlier.day}".into(), many: None }], ..PatternDef::default() }];
        let program = Program::build(definition).unwrap();
        let mut sealed = crate::test_run::told_world(&content, &a2_battle::BattlePack::default(), 1);
        let kind = content.chronicle_kinds.iter().find(|kind| kind.name == "death").unwrap().id;
        sealed.chronicle = (0..2).map(|id| ChronicleEvent { id: EventId(id), time: SimTime(id * 1440), kind, actors: vec![PlayerId(0)], location: LocationId(0), reasons: if id == 1 { vec![Reason { reference: ReasonRef::Event(EventId(0)), weight: 1 }] } else { vec![] }, item: None, commitment: None, value: 0, expedition: None, fact: None, second: None }).collect::<Vec<_>>().into();
        sealed.chronicle.seal(2, |_| true);
        sealed.chronicle[0].time = SimTime(7 * 1440);
        sealed.chronicle[1].time = SimTime(8 * 1440);
        let mut literal = sealed.clone();
        literal.chronicle.unseal();
        let expected = Recognised::of(&program, &literal, &content).unwrap();
        let actual = Recognised::of_chronicle(&program, &sealed, &content).unwrap();
        assert_eq!(actual.matches, expected.matches);
        assert!(!expected.lines.is_empty());
        let describe = |lines: Vec<StoryLine>| lines.into_iter().map(|line| (line.player, line.pattern, line.from, line.to, line.told, line.evidence, line.weight)).collect::<Vec<_>>();
        assert_eq!(describe(actual.lines), describe(expected.lines.clone()));
        let batch = a2_sim::world::BatchChronicle::new(&sealed);
        let actual_batch = Recognised::of_batch(&program, &batch).unwrap();
        assert_eq!(actual_batch.matches, expected.matches);
        assert_eq!(actual_batch.counts, expected.counts);
        assert_eq!(describe(actual_batch.lines), describe(expected.lines.clone()));
        let ordinary = Teller { program: &program, world: &sealed, content: &content }.lines(&expected.matches);
        assert_ne!(describe(ordinary), describe(expected.lines));
        let mut shared = sealed.clone();
        shared.chronicle = shared.chronicle.copy();
        let mut shared_literal = shared.clone();
        shared_literal.chronicle.unseal();
        let expected_shared = Recognised::of(&program, &shared_literal, &content).unwrap();
        let actual_shared = Recognised::of_chronicle(&program, &shared, &content).unwrap();
        assert_eq!(actual_shared.matches, expected_shared.matches);
        assert_eq!(describe(actual_shared.lines), describe(expected_shared.lines.clone()));
        let batch = a2_sim::world::BatchChronicle::new(&shared);
        let actual_batch = Recognised::of_batch(&program, &batch).unwrap();
        assert_eq!(actual_batch.matches, expected_shared.matches);
        assert_eq!(actual_batch.counts, expected_shared.counts);
        assert_eq!(describe(actual_batch.lines), describe(expected_shared.lines));
    }

    #[test]
    fn ordinary_event_value_reads_retained_nested_cause() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content = a2_cardinal::compile(&root).unwrap();
        content.population.count = 8;
        let program = Program::build(a2_cardinal::story::compile(&root, &[], &content).unwrap().definition).unwrap();
        let mut sealed = crate::test_run::told_world(&content, &a2_battle::BattlePack::default(), 1);
        let event = |id, name: &str, actors: Vec<PlayerId>, value, reasons| ChronicleEvent {
            id: EventId(id), time: SimTime(100 + id * 10), kind: content.chronicle_kinds.iter().find(|kind| kind.name == name).unwrap().id,
            actors, location: LocationId(0), reasons, item: None, commitment: None, value, expedition: None, fact: None, second: None,
        };
        sealed.chronicle = vec![event(0, "stole", vec![PlayerId(3), PlayerId(1)], 20, vec![]), event(1, "caught-stealing", vec![PlayerId(2), PlayerId(3)], 0, vec![Reason { reference: ReasonRef::Event(EventId(0)), weight: 1 }])].into();
        sealed.chronicle.seal(2, |event| event.id == EventId(0));
        sealed.chronicle[0].value = 99;
        let mut literal = sealed.clone();
        literal.chronicle.unseal();
        let value = Value::Event(EventId(1));
        let expected = Teller { program: &program, world: &literal, content: &content }.value(&value);
        let actual = Teller { program: &program, world: &sealed, content: &content }.value(&value);
        assert_ne!(actual, expected);
    }

    #[test]
    fn canonical_event_value_matches_literal_unseal_including_nested_causes() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content = a2_cardinal::compile(&root).unwrap();
        content.population.count = 8;
        let program = Program::build(a2_cardinal::story::compile(&root, &[], &content).unwrap().definition).unwrap();
        let mut sealed = crate::test_run::told_world(&content, &a2_battle::BattlePack::default(), 1);
        let event = |id, name: &str, actors: Vec<PlayerId>, value, reasons| ChronicleEvent {
            id: EventId(id), time: SimTime(100 + id * 10), kind: content.chronicle_kinds.iter().find(|kind| kind.name == name).unwrap().id,
            actors, location: LocationId(0), reasons, item: None, commitment: None, value, expedition: None, fact: None, second: None,
        };
        sealed.chronicle = vec![event(0, "stole", vec![PlayerId(3), PlayerId(1)], 20, vec![]), event(1, "fact-learned", vec![PlayerId(2)], 0, vec![Reason { reference: ReasonRef::Event(EventId(0)), weight: 1 }]), event(2, "caught-stealing", vec![PlayerId(2), PlayerId(3)], 0, vec![Reason { reference: ReasonRef::Event(EventId(1)), weight: 1 }])].into();
        sealed.chronicle.seal(1, |event| event.id == EventId(0));
        sealed.chronicle.seal(2, |_| false);
        sealed.chronicle.seal(3, |_| false);
        sealed.chronicle[0].value = 99;
        let mut literal = sealed.clone();
        literal.chronicle.unseal();
        let matched = StoryMatch { pattern: 0, cast: vec![], values: vec![Some(Value::Event(EventId(2)))], completed: EventId(2), evidence: vec![EventId(2)], repeat: false, stage_events: vec![Some(EventId(2))], folds: vec![] };
        let pieces = [Piece::Text("It was said: ".into()), Piece::Variable(0)];
        let expected = Teller { program: &program, world: &literal, content: &content }.say(&matched, &pieces, &[]);
        let batch = a2_sim::world::BatchChronicle::new(&sealed);
        let actual = Teller { program: &program, world: &sealed, content: &content }.say_with(&mut sealed.chronicle.reader(), Some(batch.view()), None, &matched, &pieces, &[]);
        assert_eq!(actual, expected);
        let nested = Value::Fact(vec![Value::Number(4), Value::Fact(vec![Value::Event(EventId(2))])]);
        let expected_nested = Teller { program: &program, world: &literal, content: &content }.value(&nested);
        let actual_nested = Teller { program: &program, world: &sealed, content: &content }.value_with(&mut sealed.chronicle.reader(), Some(batch.view()), &nested);
        assert_eq!(actual_nested, expected_nested);
        assert_ne!(Teller { program: &program, world: &sealed, content: &content }.say(&matched, &pieces, &[]), expected);
        let mut shared = sealed.clone();
        shared.chronicle = shared.chronicle.copy();
        let mut shared_literal = shared.clone();
        shared_literal.chronicle.unseal();
        assert_eq!(Teller { program: &program, world: &shared, content: &content }.value(&Value::Event(EventId(2))), Teller { program: &program, world: &shared_literal, content: &content }.value(&Value::Event(EventId(2))));
    }

    #[test]
    fn retained_edits_and_late_conversion_match_whole_oracle() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let content = a2_cardinal::compile(&root).unwrap();
        let mut definition = a2_cardinal::story::compile(&root, &[], &content).unwrap().definition;
        let stage = |name: &str| StageDef { name: name.into(), kinds: vec!["death".into()], binds: vec![BindDef { field: "who".into(), variables: vec!["p".into()], whole: false }], ..StageDef::default() };
        let mut later = stage("later");
        later.links.push(LinkDef { kind: LinkKind::DirectlyBecause, stage: "earlier".into(), minutes: 0 });
        definition.patterns = vec![PatternDef { name: "causal-deaths".into(), stages: vec![stage("earlier"), later], cast: vec![CastDef { variable: "p".into(), as_domain: None }], weight: 500, ..PatternDef::default() }];
        let program = Program::build(definition).unwrap();
        let mut sealed = crate::test_run::told_world(&content, &a2_battle::BattlePack::default(), 1);
        assert!(sealed.players.len() > 1);
        let kind = content.chronicle_kinds.iter().find(|kind| kind.name == "death").unwrap().id;
        sealed.chronicle = (0..2).map(|id| ChronicleEvent { id: EventId(id), time: SimTime(id), kind, actors: vec![PlayerId(0)], location: LocationId(0), reasons: if id == 1 { vec![Reason { reference: ReasonRef::Event(EventId(0)), weight: 1 }] } else { vec![] }, item: None, commitment: None, value: 0, expedition: None, fact: None, second: None }).collect::<Vec<_>>().into();
        sealed.chronicle.seal(2, |event| event.id == EventId(0));
        sealed.chronicle[0].actors[0] = PlayerId(1);

        let mut whole = sealed.clone();
        whole.chronicle.unseal();
        let baseline = recognise(&program, &whole, &content).unwrap();
        let candidate = recognise_chronicle(&program, &sealed, &content).unwrap();
        assert_eq!(baseline.len(), 1);
        assert_eq!(candidate, baseline);
        let mut shared_raw = sealed.clone();
        shared_raw.chronicle = shared_raw.chronicle.copy();
        let mut raw_unsealed = shared_raw.clone();
        raw_unsealed.chronicle.unseal();
        assert!(recognise(&program, &raw_unsealed, &content).unwrap().is_empty());
        assert_eq!(recognise_chronicle(&program, &shared_raw, &content), recognise(&program, &raw_unsealed, &content));
        let shared_empty = Recognised::of_chronicle(&program, &shared_raw, &content).unwrap();
        let expected_empty = Recognised::of(&program, &raw_unsealed, &content).unwrap();
        assert!(shared_empty.matches.is_empty() && shared_empty.lines.is_empty());
        assert_eq!(shared_empty.counts, expected_empty.counts);
        let mut sealed_empty = whole.clone();
        sealed_empty.chronicle[1].reasons.clear();
        sealed_empty.chronicle.seal(2, |_| true);
        sealed_empty.chronicle[0].actors[0] = PlayerId(1);
        let mut literal_empty = sealed_empty.clone();
        literal_empty.chronicle.unseal();
        let actual_empty = Recognised::of_chronicle(&program, &sealed_empty, &content).unwrap();
        let expected_empty = Recognised::of(&program, &literal_empty, &content).unwrap();
        assert!(actual_empty.matches.is_empty() && actual_empty.lines.is_empty());
        assert_eq!(actual_empty.counts, expected_empty.counts);
        let mut malformed = whole.clone();
        malformed.chronicle[0].time = SimTime(2);
        malformed.chronicle[1].time = SimTime(1);
        let mut late = malformed.chronicle[1].clone();
        late.id = EventId(2);
        late.time = SimTime(3);
        late.kind = a2_base::ids::ChronicleKindId(u16::MAX);
        malformed.chronicle.push(late);
        let original = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| recognise(&program, &malformed, &content)));
        let streamed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| recognise_chronicle(&program, &malformed, &content)));
        let panic_text = |failure: Box<dyn std::any::Any + Send>| failure.downcast_ref::<String>().cloned().or_else(|| failure.downcast_ref::<&str>().map(|text| (*text).to_owned())).unwrap();
        assert_eq!(panic_text(original.unwrap_err()), panic_text(streamed.unwrap_err()));

        let compare = |name: &str, world: &World| {
            let mut whole = world.clone();
            whole.chronicle.unseal();
            let expected = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| recognise(&program, &whole, &content)));
            let actual = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| recognise_chronicle(&program, world, &content)));
            match (expected, actual) {
                (Ok(expected), Ok(actual)) => assert_eq!(actual, expected, "{name}"),
                (Err(expected), Err(actual)) => assert_eq!(panic_text(actual), panic_text(expected), "{name}"),
                _ => panic!("recognition panics differ: {name}"),
            }
            let expected = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Recognised::of(&program, &whole, &content)));
            let actual = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Recognised::of_batch(&program, &a2_sim::world::BatchChronicle::new(world))));
            match (expected, actual) {
                (Ok(Ok(expected)), Ok(Ok(actual))) => { assert_eq!(actual.matches, expected.matches, "batch {name}"); assert_eq!(actual.counts, expected.counts, "batch {name}"); },
                (Ok(Err(expected)), Ok(Err(actual))) => assert_eq!(actual, expected, "batch {name}"),
                (Err(expected), Err(actual)) => assert_eq!(panic_text(actual), panic_text(expected), "batch {name}"),
                _ => panic!("batch recognition differs: {name}"),
            }
            let expected = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| typed_events(&whole, &content, &program)));
            let actual = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let source = unsealed_story_source(&program, world, &content)?;
                Ok::<_, StoryError>((0..a2_story::EventSource::len(&source)).map(|at| a2_story::EventSource::event(&source, at).into_owned()).collect::<Vec<_>>())
            }));
            match (expected, actual) {
                (Ok(expected), Ok(actual)) => assert_eq!(actual, expected, "typed {name}"),
                (Err(expected), Err(actual)) => assert_eq!(panic_text(actual), panic_text(expected), "typed {name}"),
                _ => panic!("conversion panics differ: {name}"),
            }
        };
        compare("retained actor", &sealed);
        let mut retained_time = sealed.clone();
        retained_time.chronicle[0].time = SimTime(50);
        compare("retained time", &retained_time);
        let mut retained_reason = sealed.clone();
        retained_reason.chronicle[0].reasons = vec![Reason { reference: ReasonRef::Event(EventId(1)), weight: 1 }];
        compare("retained reason", &retained_reason);
        let mut retained_id = sealed.clone();
        retained_id.chronicle[0].id = EventId(7);
        compare("retained id", &retained_id);
        compare("malformed with later conversion panic", &malformed);
        let mut invalid_order = whole.clone();
        invalid_order.chronicle[0].time = SimTime(2);
        compare("malformed order", &invalid_order);
        let mut missing_actor = whole.clone();
        missing_actor.chronicle[1].actors.clear();
        compare("missing required actor", &missing_actor);
        assert_eq!(Recognised::of_chronicle(&program, &missing_actor, &content).unwrap_err(), Recognised::of(&program, &missing_actor, &content).unwrap_err());
        compare("valid whole", &whole);
        let mut shared = retained_id.clone();
        shared.chronicle = shared.chronicle.copy();
        compare("shared sealed base", &shared);
        for (name, mut world) in [("shared retained actor", sealed.clone()), ("shared retained time", retained_time), ("shared retained reason", retained_reason), ("shared malformed order", invalid_order), ("shared missing actor", missing_actor)] {
            world.chronicle = world.chronicle.copy();
            compare(name, &world);
        }
        let mut retained_cause = whole.clone();
        retained_cause.chronicle.seal(2, |_| true);
        retained_cause.chronicle[1].reasons.clear();
        retained_cause.chronicle = retained_cause.chronicle.copy();
        let mut literal = retained_cause.clone();
        literal.chronicle.unseal();
        assert!(recognise(&program, &literal, &content).unwrap().is_empty());
        compare("shared removed retained cause", &retained_cause);

        let mut gap = whole.clone();
        let template = gap.chronicle[0].clone();
        gap.chronicle = (0..9).map(|id| { let mut event = template.clone(); event.id = EventId(if id == 3 { 5 } else { id }); event.time = SimTime(id); event }).collect::<Vec<_>>().into();
        gap.chronicle[1].commitment = Some(CommitmentId(0));
        gap.chronicle[4].commitment = Some(CommitmentId(0));
        gap.chronicle[7].reasons = vec![Reason { reference: ReasonRef::Event(EventId(5)), weight: 1 }, Reason { reference: ReasonRef::Commitment(CommitmentId(0)), weight: 1 }];
        gap.chronicle.seal(3, |_| false);
        gap.chronicle.seal(6, |_| false);
        compare("segment gap and cause lookup", &gap);
        let mut shared_gap = gap.clone();
        shared_gap.chronicle = shared_gap.chronicle.copy();
        compare("shared segment gap and cause lookup", &shared_gap);
        let mut duplicate = whole.clone();
        duplicate.chronicle = (0..5).map(|id| { let mut event = template.clone(); event.id = EventId(if id == 2 { 1 } else { id }); event.time = SimTime(4 - id); event }).collect::<Vec<_>>().into();
        duplicate.chronicle[0].commitment = Some(CommitmentId(0));
        duplicate.chronicle[4].reasons = vec![Reason { reference: ReasonRef::Event(EventId(1)), weight: 1 }, Reason { reference: ReasonRef::Commitment(CommitmentId(0)), weight: 1 }];
        duplicate.chronicle.seal(3, |_| false);
        compare("duplicate ids and unordered causes", &duplicate);
    }

    #[test]
    fn chronicle_source_matches_whole_oracle_and_errors() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let content = a2_cardinal::compile(&root).unwrap();
        let mut definition = a2_cardinal::story::compile(&root, &[], &content).unwrap().definition;
        let stage = |name: &str| StageDef { name: name.into(), kinds: vec!["death".into()], binds: vec![BindDef { field: "who".into(), variables: vec!["p".into()], whole: false }], ..StageDef::default() };
        let mut later = stage("later");
        later.links.push(LinkDef { kind: LinkKind::DirectlyBecause, stage: "earlier".into(), minutes: 0 });
        definition.patterns = vec![PatternDef { name: "causal-deaths".into(), stages: vec![stage("earlier"), later], cast: vec![CastDef { variable: "p".into(), as_domain: None }], weight: 500, told: vec![ToldDef { of: vec!["p".into()], text: "{p} on {first-day}, {last-day}, {earlier.day}".into(), many: Some("{count} from {first-day} to {last-day} with {others}".into()) }, ToldDef { of: vec!["p".into()], text: "{p} with {others} on {first-day} and {earlier.day}".into(), many: None }], ..PatternDef::default() }];
        let program = Program::build(definition).unwrap();
        let mut whole = crate::test_run::told_world(&content, &a2_battle::BattlePack::default(), 1);
        let kind = content.chronicle_kinds.iter().find(|kind| kind.name == "death").unwrap().id;
        let mut events: Vec<_> = (0..9).map(|id| ChronicleEvent { id: EventId(id), time: SimTime(id * 1440), kind, actors: vec![PlayerId(0)], location: LocationId(0), reasons: vec![], item: None, commitment: None, value: 0, expedition: None, fact: None, second: None }).collect();
        events[1].commitment = Some(CommitmentId(0));
        events[4].commitment = Some(CommitmentId(0));
        events[3].reasons = vec![Reason { reference: ReasonRef::Appeal(PlayerId(0)), weight: 1 }];
        events[7].reasons = vec![Reason { reference: ReasonRef::Event(EventId(0)), weight: 1 }, Reason { reference: ReasonRef::Commitment(CommitmentId(0)), weight: 1 }, Reason { reference: ReasonRef::Event(EventId(4)), weight: 1 }, Reason { reference: ReasonRef::Event(EventId(7)), weight: 1 }, Reason { reference: ReasonRef::Event(EventId(8)), weight: 1 }, Reason { reference: ReasonRef::Commitment(CommitmentId(0)), weight: 1 }];
        events[8].reasons = vec![Reason { reference: ReasonRef::Event(EventId(7)), weight: 1 }];
        whole.chronicle = events.into();
        let expected = recognise(&program, &whole, &content).unwrap();
        assert!(!expected.is_empty());
        assert!(expected.iter().any(|matched| matched.evidence.contains(&EventId(7)) && matched.evidence.iter().any(|id| id.0 < 7)));
        assert_eq!(recognise_chronicle(&program, &whole, &content), Ok(expected.clone()));
        let mut sealed = whole.clone();
        sealed.chronicle.seal(3, |event| event.id == EventId(1));
        sealed.chronicle.seal(7, |_| false);
        assert_eq!(recognise_chronicle(&program, &sealed, &content), Ok(expected.clone()));
        struct OriginalSource<'a>(&'a ChronicleSource<'a>);
        impl a2_story::EventSource for OriginalSource<'_> {
            fn len(&self) -> usize { self.0.typist.world.chronicle.len() }
            fn event(&self, ordinal: usize) -> std::borrow::Cow<'_, a2_story::Event> {
                let mut reader = self.0.reader.borrow_mut();
                let event = reader.get(ordinal).expect("an event source ordinal is within the chronicle");
                let causes = if self.0.typist.content.chronicle_kinds[event.kind.index()].schema.caused && !event.reasons.is_empty() { self.0.causes.direct(event) } else { Vec::new() };
                std::borrow::Cow::Owned(self.0.typist.typed(event, causes))
            }
        }
        let mut unordered = whole.clone();
        unordered.chronicle[2].time = SimTime(8 * 1440);
        let mut unordered_sealed = unordered.clone();
        unordered_sealed.chronicle.seal(3, |event| event.id == EventId(1));
        unordered_sealed.chronicle.seal(7, |_| false);
        let mut shifted = whole.clone();
        for event in shifted.chronicle.iter_mut() { event.id.0 += 2; }
        let mut shifted_sealed = shifted.clone();
        shifted_sealed.chronicle.seal(3, |_| false);
        shifted_sealed.chronicle.seal(7, |_| false);
        let mut malformed = whole.clone();
        malformed.chronicle[8].actors.clear();
        let mut altered_retained = sealed.clone();
        altered_retained.chronicle[1].reasons = vec![Reason { reference: ReasonRef::Event(EventId(0)), weight: 1 }];
        let mut incomplete = whole.clone();
        incomplete.chronicle[2].id = EventId(10);
        incomplete.chronicle[3].id = EventId(2);
        incomplete.chronicle[4].id = EventId(2);
        incomplete.chronicle.seal(2, |_| false);
        incomplete.chronicle.seal(4, |event| event.id == EventId(2));
        for world in [&whole, &sealed, &unordered, &unordered_sealed, &shifted, &shifted_sealed, &malformed, &altered_retained, &incomplete] {
            let source = ChronicleSource { typist: Typist::new(world, &content, &program).unwrap(), causes: crate::history::Causes::new(world), reader: std::cell::RefCell::new(world.chronicle.reader()) };
            let original = OriginalSource(&source);
            let mut reader = world.chronicle.reader();
            let panic_text = |panic: Box<dyn std::any::Any + Send>| panic.downcast_ref::<&str>().map(|s| (*s).to_owned()).or_else(|| panic.downcast_ref::<String>().cloned());
            for ordinal in 0..world.chronicle.len() {
                if let Some(event) = reader.get(ordinal) {
                    let direct = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| source.causes.direct(event)));
                    let projected = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| a2_story::EventSource::event(&source, ordinal)));
                    let original_event = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| a2_story::EventSource::event(&original, ordinal)));
                    match (direct, projected, original_event) {
                        (Ok(direct), Ok(projected), Ok(original_event)) => { assert_eq!(projected.causes, direct); assert_eq!(projected, original_event); }
                        (Err(direct), Err(projected), Err(original_event)) => { let projected = panic_text(projected); assert_eq!(panic_text(direct), projected); assert_eq!(projected, panic_text(original_event)); }
                        _ => panic!("event panics differ"),
                    }
                }
            }
            let recognise = |source: &dyn a2_story::EventSource| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| a2_story::recognise_source(&program, source)));
            let expected = recognise(&original);
            let actual = recognise(&source);
            match (expected, actual) {
                (Ok(Ok(expected)), Ok(Ok(actual))) => {
                    assert_eq!(actual, expected);
                    let tell = |matches| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| format!("{:?}", Recognised::from_matches(&program, world, &content, matches))));
                    match (tell(expected), tell(actual)) {
                        (Ok(expected), Ok(actual)) => assert_eq!(actual, expected),
                        (Err(expected), Err(actual)) => assert_eq!(panic_text(expected), panic_text(actual)),
                        _ => panic!("telling panics differ"),
                    }
                }
                (Ok(Err(expected)), Ok(Err(actual))) => assert_eq!(actual, expected),
                (Err(expected), Err(actual)) => assert_eq!(panic_text(expected), panic_text(actual)),
                _ => panic!("recognition panics differ"),
            }
        }
        for world in [&whole, &sealed] {
            let source = ChronicleSource { typist: Typist::new(world, &content, &program).unwrap(), causes: crate::history::Causes::new(world), reader: std::cell::RefCell::new(world.chronicle.reader()) };
            let mut reader = world.chronicle.reader();
            for ordinal in 0..world.chronicle.len() {
                let event = reader.get(ordinal).unwrap();
                let causes = if content.chronicle_kinds[event.kind.index()].schema.caused { source.causes.direct(event) } else { Vec::new() };
                assert_eq!(a2_story::EventSource::event(&source, ordinal).as_ref(), &source.typist.typed(event, causes));
            }
        }
        let whole_teller = Teller { program: &program, world: &whole, content: &content };
        let sealed_teller = Teller { program: &program, world: &sealed, content: &content };
        let mut matches = expected.clone();
        let mut repeated = matches[0].clone();
        repeated.repeat = true;
        matches.push(repeated);
        let describe = |lines: Vec<StoryLine>| lines.into_iter().map(|line| (line.player, line.pattern, line.from, line.to, line.told, line.evidence, line.weight)).collect::<Vec<_>>();
        let whole_recognised=Recognised::from_matches(&program,&whole,&content,expected.clone());
        let sealed_recognised=Recognised::of_chronicle(&program,&sealed,&content).unwrap();
        assert_eq!(sealed_recognised.matches,whole_recognised.matches);
        assert_eq!(sealed_recognised.counts,whole_recognised.counts);
        assert_eq!(describe(sealed_recognised.lines),describe(whole_recognised.lines));
        let whole_lines = describe(whole_teller.lines(&matches));
        assert_eq!(whole_lines.len(), 2);
        assert_eq!(describe(whole_teller.lines(&expected)), whole_lines);
        assert!(whole_lines.iter().all(|line| line.5.contains(&EventId(7)) && line.5.iter().any(|id| id.0 < 7)));
        assert_eq!(describe(sealed_teller.lines(&matches)), whole_lines);
        for matched in &matches {
            for line in program.told(matched.pattern) {
                assert_eq!(sealed_teller.say(matched, &line.pieces, &[PlayerId(0)]), whole_teller.say(matched, &line.pieces, &[PlayerId(0)]));
            }
        }
        let mut numeric = matches[0].clone();
        let variable = numeric.values.iter().position(Option::is_some).unwrap();
        numeric.values[variable] = Some(Value::Number(-42));
        let numeric_line = [Piece::Variable(variable), Piece::FirstDay, Piece::LastDay, Piece::StageDay(0)];
        assert_eq!(sealed_teller.say(&numeric, &numeric_line, &[]), whole_teller.say(&numeric, &numeric_line, &[]));
        numeric.values[variable] = Some(Value::Event(EventId(7)));
        assert_eq!(sealed_teller.say(&numeric, &numeric_line, &[]), whole_teller.say(&numeric, &numeric_line, &[]));
        for value in [Value::Number(-42), Value::Bool(true), Value::Event(EventId(0)), Value::Event(EventId(7)), Value::Entity(EntityId { domain: DomainId(ChronicleDomain::Location as u16), id: 0 }), Value::Group(vec![EntityId { domain: DomainId(ChronicleDomain::Person as u16), id: 0 }])] {
            assert_eq!(sealed_teller.value(&value), whole_teller.value(&value));
        }
        let mut varied = whole.clone();
        for (id, day) in [4, 1, 5, 2, 6, 2, 8, 1, 8].into_iter().enumerate() {
            varied.chronicle[id].time = SimTime(day * 1440);
        }
        let mut cases = Vec::new();
        for (evidence, completed, stage) in [(vec![7, 0], 8, 4), (vec![2, 5], 3, 1), (vec![6, 1], 6, 3)] {
            let mut matched = expected[0].clone();
            matched.evidence = evidence.into_iter().map(EventId).collect();
            matched.completed = EventId(completed);
            matched.stage_events[0] = Some(EventId(stage));
            matched.cast.push(entity(ChronicleDomain::Person, 1));
            cases.push(matched);
        }
        cases.reverse();
        let mut varied_sealed = varied.clone();
        varied_sealed.chronicle.seal(3, |event| event.id == EventId(1));
        varied_sealed.chronicle.seal(7, |_| false);
        for case in [&cases[..0], &cases[..1], &cases[..]] {
            let whole_teller = Teller { program: &program, world: &varied, content: &content };
            let sealed_teller = Teller { program: &program, world: &varied_sealed, content: &content };
            let oracle = describe(whole_teller.lines_oracle(case));
            assert_eq!(describe(whole_teller.lines(case)), oracle);
            assert_eq!(describe(sealed_teller.lines_oracle(case)), oracle);
            assert_eq!(describe(sealed_teller.lines(case)), oracle);
        }
        let mut untold = cases[0].clone();
        untold.values.iter_mut().for_each(|value| *value = None);
        untold.evidence = vec![EventId(999)];
        untold.completed = EventId(999);
        assert!(Teller { program: &program, world: &varied_sealed, content: &content }.lines(&[untold]).is_empty());
        let mut missing_unused = cases[0].clone();
        missing_unused.stage_events[1] = Some(EventId(999));
        let teller = Teller { program: &program, world: &varied_sealed, content: &content };
        assert_eq!(describe(teller.lines(&[missing_unused.clone()])), describe(teller.lines_oracle(&[missing_unused])));
        let mut missing_used = cases[0].clone();
        missing_used.completed = EventId(999);
        let original = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| teller.lines_oracle(&[missing_used.clone()])));
        let projected = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| teller.lines(&[missing_used])));
        let panic_text = |panic: Box<dyn std::any::Any + Send>| panic.downcast_ref::<&str>().map(|s| (*s).to_owned()).or_else(|| panic.downcast_ref::<String>().cloned());
        assert_eq!(panic_text(original.unwrap_err()), panic_text(projected.unwrap_err()));

        let mut shifted = varied.clone();
        shifted.chronicle = varied.chronicle.iter().cloned().map(|mut event| { event.id = EventId(event.id.0 + 2); event }).collect::<Vec<_>>().into();
        shifted.chronicle.seal(3, |_| false);
        shifted.chronicle.seal(7, |_| false);
        let shifted_teller = Teller { program: &program, world: &shifted, content: &content };
        let mut shifted_match = cases[0].clone();
        shifted_match.evidence = vec![EventId(7), EventId(3)];
        shifted_match.completed = EventId(8);
        shifted_match.stage_events[0] = Some(EventId(4));
        shifted_match.stage_events[1] = Some(EventId(0));
        assert_eq!(describe(shifted_teller.lines(&[shifted_match.clone()])), describe(shifted_teller.lines_oracle(&[shifted_match])));
        whole.chronicle[8].actors.clear();
        let error = recognise(&program, &whole, &content).unwrap_err();
        assert_eq!(recognise_chronicle(&program, &whole, &content), Err(error.clone()));
        let mut sealed = whole.clone();
        sealed.chronicle.seal(3, |event| event.id == EventId(1));
        sealed.chronicle.seal(7, |_| false);
        assert_eq!(recognise_chronicle(&program, &sealed, &content), Err(error));
    }
}
