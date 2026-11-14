use a2_base::ids::{EventId, PlayerId};
use a2_base::SimTime;
use a2_content::Content;
pub use a2_content::runtime::CauseRole;
use a2_sim::state::ChronicleEvent;
use a2_sim::World;

#[derive(Default)]
pub struct ChronicleFilter<'a> {
    pub kind: Option<&'a str>,
    pub actor: Option<PlayerId>,
    pub from: Option<SimTime>,
    pub to: Option<SimTime>,
}

pub fn query<'a>(world: &'a World, content: &Content, filter: &ChronicleFilter<'_>) -> Vec<&'a ChronicleEvent> {
    world.chronicle.iter().filter(|event| {
        filter.kind.is_none_or(|kind| content.chronicle_kinds[event.kind.index()].name == kind)
            && filter.actor.is_none_or(|actor| event.actors.contains(&actor))
            && filter.from.is_none_or(|from| event.time >= from)
            && filter.to.is_none_or(|to| event.time <= to)
    }).collect()
}

pub fn player_name<'a>(world: &World, content: &'a Content, player: PlayerId) -> &'a str {
    &content.names[world.players[player.index()].name.index()]
}

/// One line for an event: its day, its id, what happened and the kind it was recorded as.
pub fn render(world: &World, content: &Content, event: &ChronicleEvent) -> String {
    format!("d{} #{:<6} {} [{}]", event.time.day(), event.id.0, sentence(world,event, &event.reasons), content.chronicle_kinds[event.kind.index()].name)
}

/// A kind's template as it is told when there are no reasons to give: a plain sentence,
/// with the colon or the brackets that would have introduced them gone with them.
pub fn without_reasons(template: &str) -> String {
    // Most templates give no place for reasons; both wordings below hold the token.
    if !template.contains("{reasons}") { return template.to_owned(); }
    template.replace(" ({reasons})", "").replace(": {reasons}", "")
}

/// What happened, as the event's kind tells it, giving `reasons` for it. A reader who may
/// not know everyone's reasons is told the event with the ones they do know.
pub fn sentence(world: &World, event: &ChronicleEvent, reasons: &[a2_protocol::Reason]) -> String {
    let told = recorded_sentence(world, event, reasons);
    match held_recorded_cause(world, event).and_then(|cause| clash_clause(world, event, &cause)) {
        // The clause goes before the sentence's full stop, so it reads as part of it.
        Some(clause) => match told.strip_suffix('.') { Some(bare) => format!("{bare}{clause}."), None => format!("{told}{clause}") },
        None => told,
    }
}

/// Tells an event against the reconstructed sequence of a directly sealed log.
pub(crate) fn sentence_canonical(world: &World, event: &ChronicleEvent, view: &crate::retelling::CanonicalView<'_>) -> String {
    use a2_content::runtime::ChronicleName as Kind;
    use a2_protocol::ReasonRef;
    let text = tidy(&crate::retelling::retold_with(world, event, Some(view)).unwrap_or_else(|| world.event_words(event)));
    let told = without_reasons(&text);
    let cause = if matches!(world.content.runtime.chronicle_name(event.kind), Some(Kind::LastingInjury | Kind::BleedingStopped | Kind::BleedingStoppedBy)) {
        event.reasons.iter().find_map(|reason| match reason.reference {
            ReasonRef::Event(id) => {
                let mut view = view.borrow_mut();
                if let Some(found) = view.get(id.index()).filter(|found| found.id == id) { return Some(found.clone()); }
                (0..view.len()).filter_map(|at| view.get(at).filter(|found| found.id == id).cloned()).last()
            }
            _ => None,
        })
    } else { None };
    match cause.and_then(|cause| clash_clause(world, event, &cause)) {
        Some(clause) => match told.strip_suffix('.') { Some(bare) => format!("{bare}{clause}."), None => format!("{told}{clause}") },
        None => told,
    }
}

/// The cause of a wound, in the sentence, only where it adds someone the sentence does not name: a duel, a blow or a
/// killing between people tells who the wounded one was set against. A fight in the same place with the same company
/// would restate what the sentence already says, so it is left unsaid.
fn clash_clause(world: &World, event: &ChronicleEvent, cause: &ChronicleEvent) -> Option<String> {
    use a2_content::runtime::ChronicleName as Kind;
    if !matches!(world.content.runtime.chronicle_name(cause.kind), Some(Kind::Duel | Kind::DuelLost | Kind::AttackedPlayer | Kind::KilledPlayer | Kind::FriendlyFire)) { return None; }
    let hurt = hurt_of(world, event)?;
    let others: Vec<&str> = cause.actors.iter().filter(|person| *person != hurt).map(|person| world.player_name(*person)).collect();
    let names = match others.as_slice() {
        [] => return None,
        [only] => (*only).to_owned(),
        [first, last] => format!("{first} and {last}"),
        many => format!("{}, and {}", many[..many.len() - 1].join(", "), many[many.len() - 1]),
    };
    Some(world.told_word("wound-clash")?.replace("{others}", &names))
}

/// The one a wound or a bleeding is of: the first person an injury names, and the patient of a treatment.
fn hurt_of<'a>(world: &World, event: &'a ChronicleEvent) -> Option<&'a a2_base::ids::PlayerId> {
    use a2_content::runtime::ChronicleName as Kind;
    if matches!(world.content.runtime.chronicle_name(event.kind), Some(Kind::BleedingStoppedBy)) { event.actors.get(1) } else { event.actors.first() }
}

/// What the record says of the event and no more: the sentence of its kind with nothing guessed about what led to it, for a
/// teller that keeps a guess where a reader can weigh it and not inside the sentence.
pub fn recorded_sentence(world: &World, event: &ChronicleEvent, reasons: &[a2_protocol::Reason]) -> String {
    let text = words(world, event);
    if reasons.is_empty() { without_reasons(&text) } else { text.replace("{reasons}", &reasons.iter().map(|reason| reason_text(world, reason)).collect::<Vec<_>>().join(", ")) }
}

/// An event in its words, retold where the record lets it be and with the stumbles of filling a
/// template taken out: its reasons are still to be given.
fn words(world: &World, event: &ChronicleEvent) -> String { tidy(&crate::retelling::retold(world, event).unwrap_or_else(|| world.event_words(event))) }

/// A sentence with the stumbles that filling a template with text leaves in it taken out: a signed
/// number that was already negative ("+-1"), a full stop met by the comma or full stop that follows
/// it, and a comma met by another. A run of three full stops is an ellipsis and stays.
pub fn tidy(text: &str) -> String {
    // Most sentences have none of these stumbles in them and are copied as they are.
    if !["+-", ".,", ", ,", ",,", " ,", ",.", ".."].iter().any(|stumble| text.contains(stumble)) { return text.to_owned(); }
    let text = text.replace("+-", "-").replace(".,", ",").replace(", ,", ",").replace(",,", ",").replace(" ,", ",").replace(",.", ".");
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(letter) = chars.next() {
        if letter != '.' { out.push(letter); continue; }
        let mut run = 1;
        while chars.peek() == Some(&'.') { chars.next(); run += 1; }
        out.push_str(&".".repeat(if run == 2 { 1 } else { run }));
    }
    out
}

/// A sentence told under a heading that already names `place`, without the place: "met a friend in Tolbana"
/// is "met a friend", and a place set between commas ("found, in Tolbana, that") goes with its commas.
pub fn without_place(text: &str, place: &str) -> String {
    tidy(&text.replace(&format!(", in {place},"), "").replace(&format!(", at {place},"), "").replace(&format!(" in {place}"), "").replace(&format!(" at {place}"), ""))
}

/// The resident event the record cites as the cause of a wound or a bleeding stopped: the earlier event its reasons name, a fight or a trap.
/// Sealed events that are not resident cannot be returned by reference; `sentence` also reads those events.
pub fn recorded_cause<'a>(world: &'a World, event: &ChronicleEvent) -> Option<&'a ChronicleEvent> {
    use a2_content::runtime::ChronicleName as Kind;
    use a2_protocol::ReasonRef;
    if !matches!(world.content.runtime.chronicle_name(event.kind), Some(Kind::LastingInjury | Kind::BleedingStopped | Kind::BleedingStoppedBy)) { return None; }
    event.reasons.iter().find_map(|reason| match reason.reference {
        ReasonRef::Event(id) => world.chronicle.get(id.index()).filter(|known| known.id == id).or_else(|| world.chronicle.iter().rfind(|known| known.id == id)),
        _ => None,
    })
}

fn held_recorded_cause<'a>(world: &'a World, event: &ChronicleEvent) -> Option<std::borrow::Cow<'a, ChronicleEvent>> {
    use a2_content::runtime::ChronicleName as Kind;
    use a2_protocol::ReasonRef;
    if !matches!(world.content.runtime.chronicle_name(event.kind), Some(Kind::LastingInjury | Kind::BleedingStopped | Kind::BleedingStoppedBy)) { return None; }
    let mut reader = world.chronicle.reader();
    event.reasons.iter().find_map(|reason| match reason.reference {
        ReasonRef::Event(id) => {
            if let Some(event) = world.chronicle.get(id.index()).filter(|known| known.id == id) { return Some(std::borrow::Cow::Borrowed(event)); }
            if let Some(event) = reader.get(id.index()).filter(|known| known.id == id) { return Some(std::borrow::Cow::Owned(event.clone())); }
            world.chronicle.held(..).filter(|known| known.id == id).last()
        }
        _ => None,
    })
}

/// A reason by what it was, in the telling pack's words: a consideration as the clause it is
/// ("they were bold", or the clause against where it counted against), a belief by what it
/// was a belief of, a promise by its terms, and an earlier event by what it told. How much it
/// weighed is arithmetic, which a decision trace keeps and a told event leaves out. A world with
/// no words for a reason names it by what it refers to.
pub fn reason_text(world: &World, reason: &a2_protocol::Reason) -> String {
    use a2_protocol::ReasonRef;
    let said = |template: &str, values: &[(&str, String)]| world.told_word(template).map(|text| values.iter().fold(text.to_owned(), |said, (token, value)| said.replace(&format!("{{{token}}}"), value)));
    match &reason.reference {
        ReasonRef::Consideration { name, .. } => said(&format!("reason-{name}{}", if reason.weight < 0 { "-against" } else { "" }), &[]).unwrap_or_else(|| name.clone()),
        ReasonRef::Belief(fact) => said("reason-belief-told", &[("fact", world.fact_words(a2_sim::state::FactKey::from(fact)))])
            .unwrap_or_else(|| format!("belief {}({},{})", world.content.facts[fact.kind.index()].name, fact.a, fact.b)),
        ReasonRef::Memory { about, .. } => said("reason-memory", &[("other", world.player_name(*about).to_owned())]).unwrap_or_else(|| format!("memory of {}", world.player_name(*about))),
        ReasonRef::Commitment(id) => said("reason-promise", &[("promise", world.promise_words(*id))]).unwrap_or_else(|| format!("commitment {}", id.0)),
        ReasonRef::Event(id) => match world.chronicle.reader().get(id.index()).filter(|cause| cause.id == *id).cloned() {
            // What led to this is told by the event itself, once: its own reasons are its own to give.
            Some(cause) => said("reason-cause", &[("cause", without_reasons(&words(world, &cause)).trim_end_matches('.').to_owned())]).unwrap_or_else(|| format!("event {}", id.0)),
            None => format!("event {}", id.0),
        },
        ReasonRef::Trait(kind) => said("reason-trait", &[("trait", world.content.traits[kind.index()].name.to_lowercase())]).unwrap_or_else(|| world.content.traits[kind.index()].name.clone()),
        ReasonRef::Appeal(by) => said("reason-appeal", &[("other", world.player_name(*by).to_owned())]).unwrap_or_else(|| format!("how {} put it", world.player_name(*by))),
        ReasonRef::Impression { impression, about } => { let says = world.content.impressions[impression.index()].says.clone(); said("reason-impression", &[("other", world.player_name(*about).to_owned()), ("impression", says.clone())]).unwrap_or_else(|| format!("holding {} to be {says}", world.player_name(*about))) }
        ReasonRef::ExpectedAnswer { of, .. } => said("reason-expected-answer", &[("other", world.player_name(*of).to_owned())]).unwrap_or_else(|| format!("how {} had answered them before", world.player_name(*of))),
        ReasonRef::Condition(kind) => said("reason-condition", &[("condition", world.content.conditions[kind.index()].title.to_lowercase())]).unwrap_or_else(|| format!("being {}", world.content.conditions[kind.index()].title.to_lowercase())),
    }
}

/// Rank events using authored base and signed magnitude curves, first-kind rarity,
/// current inbound familiarity of distinct actors, and explicit negative memories.
/// Scores follow chronicle order and are computed in one pass over relations and events.
pub fn significance_scores(world:&World,content:&Content)->Vec<i64> {
    let mut scores=SignificanceScores::new(world,content);
    for event in world.chronicle.held(..) {scores.observe(&event,content);}
    scores.finish()
}

pub(crate) struct SignificanceScores {
    known_by:Vec<u32>,
    first_kind:Vec<bool>,
    seen_actors:Vec<bool>,
    scores:Vec<i64>,
}

impl SignificanceScores {
    pub(crate) fn new(world:&World,content:&Content)->Self {
        let mut known_by=vec![0u32;world.players.len()];
        for player in &world.players {for edge in &player.relations {if edge.familiarity.get()>0{known_by[edge.to.index()]+=1;}}}
        Self {known_by,first_kind:vec![true;content.chronicle_kinds.len()],seen_actors:vec![false;world.players.len()],scores:Vec::with_capacity(world.chronicle.len())}
    }

    pub(crate) fn observe(&mut self,event:&ChronicleEvent,content:&Content) {
        use a2_protocol::ReasonRef;
        let kind=&content.chronicle_kinds[event.kind.index()];
        let mut score=i64::from(kind.significance);
        if let Some(curve)=kind.magnitude_curve{score+=i64::from(content.curves[curve.index()].curve.eval(event.value));}
        if self.first_kind[event.kind.index()]{score+=i64::from(content.tuning.significance_rarity_bonus);self.first_kind[event.kind.index()]=false;}
        for actor in &event.actors {if !self.seen_actors[actor.index()]{score+=i64::from(self.known_by[actor.index()])*i64::from(content.tuning.significance_participant_weight);self.seen_actors[actor.index()]=true;}}
        for actor in &event.actors {self.seen_actors[actor.index()]=false;}
        if event.reasons.iter().any(|reason|reason.weight<0&&matches!(reason.reference,ReasonRef::Memory{..})){score+=i64::from(content.tuning.significance_reversal_bonus);}
        self.scores.push(score);
    }

    pub(crate) fn finish(self)->Vec<i64> {self.scores}
}

pub fn biography(world:&World,content:&Content,player:PlayerId,why:bool)->Vec<String> {
    biography_with_scores(world,content,player,why,&significance_scores(world,content))
}

pub fn biography_with_scores(world: &World, content: &Content, player: PlayerId, why: bool, scores:&[i64]) -> Vec<String> {
    crate::biography::BiographyIndex::new(world,content,scores).lines(player).iter().map(|line|line.render(why)).collect()
}

/// A chronicle's recorded cause relation. An event's direct causes are the earlier events
/// its reasons name and, for a reason naming a commitment, the earlier events that carry
/// it. Nothing else is a cause: a memory slot is never read, because what it holds now is
/// not what it held then.
pub struct Causes<'a> {
    world: &'a World,
    shape: std::sync::Arc<CauseShape>,
    reader: std::cell::RefCell<a2_model::chronicle::ChronicleReader<'a>>,
}

/// One direct cause of an event and why it is one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CauseEdge { pub cause: EventId, pub role: CauseRole }

/// Which way a walk follows the cause relation from where it starts.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Toward { Causes, Effects }

/// How far a walk goes: links from where it starts, and events held with the start among them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WalkLimits { pub max_hops: usize, pub max_nodes: usize }
impl WalkLimits {
    /// Everything the relation reaches.
    pub const WHOLE: Self = Self { max_hops: usize::MAX, max_nodes: usize::MAX };
}

/// What a bounded walk reached, in chronicle order, and whether that is all there was to reach.
#[derive(Clone, Debug)]
pub struct Walk<'a> { pub events: Vec<&'a ChronicleEvent>, pub complete: bool }
impl Walk<'_> {
    /// `complete`, or `truncated at N` for a walk that stopped at a limit holding N events.
    pub fn status(&self) -> String { if self.complete { "complete".to_owned() } else { format!("truncated at {}", self.events.len()) } }
}

/// Where each event of a chronicle sits and which events carry each commitment. It borrows nothing, so
/// whoever reads the same chronicle again can be handed it instead of reading the chronicle once more.
pub struct CauseShape {
    positions: Vec<(EventId, usize)>,
    carrying: hashbrown::HashMap<a2_base::ids::CommitmentId, Vec<usize>>,
    /// (cause position, effect position), ascending: the relation read forwards. Read from the whole chronicle the
    /// first time an effect is asked for, and never by whoever asks only for causes.
    effects: std::sync::OnceLock<Vec<(u32, u32)>>,
    relation: std::sync::OnceLock<CauseRelation>,
    direct_relation: std::sync::OnceLock<CauseRelation>,
    /// Whether every event sits at the slot its ID names and the slots run in strictly rising (time, ID) order, as
    /// a recorded chronicle does. Then "earlier" is "at a lower slot" and an ID is its own position.
    in_order: bool,
}
impl CauseShape {
    pub fn of(world: &World) -> Self {
        let mut shape = Self { positions: Vec::new(), carrying: Default::default(), effects: std::sync::OnceLock::new(), relation: std::sync::OnceLock::new(), direct_relation: std::sync::OnceLock::new(), in_order: true };
        let mut previous = None;
        let mut count = 0;
        for (position, event) in world.chronicle.held(..).enumerate() {
            count = position + 1;
            if shape.in_order && (event.id.index() != position || previous.is_some_and(|key| key >= (event.time, event.id))) {
                shape.positions = (0..position).map(|at| (EventId(u32::try_from(at).expect("a chronicle fits its ids")), at)).collect();
                shape.in_order = false;
            }
            if !shape.in_order { shape.positions.push((event.id, position)); }
            previous = Some((event.time, event.id));
            if let Some(commitment) = event.commitment { shape.carrying.entry(commitment).or_default().push(position); }
        }
        shape.positions.sort_unstable_by_key(|(id, position)| (*id, *position));
        // A repeated ID names its last record, just as replacing an index entry does.
        shape.positions.dedup_by(|later, earlier| {
            if later.0 != earlier.0 { return false; }
            earlier.1 = later.1;
            true
        });
        if world.chronicle.is_sealed() && (!shape.in_order || count != world.chronicle.len()) {
            let _ = shape.direct_relation.set(CauseRelation::for_reader(world));
        }
        shape
    }
}

/// The shape of the cause relation of the chronicle a batch view holds, read through the view.
pub(crate) fn cause_shape_view<'v,'x>(world:&'v World,cell:&'v a2_model::chronicle::ChronicleViewCell<'x>)->std::sync::Arc<CauseShape> {
    let mut guard=cell.borrow_mut();
    let canonical=CanonicalCauses::new(&mut guard);
    let count=canonical.len;
    let shape=canonical.shape;
    drop(guard);
    if world.chronicle.is_sealed() && (!shape.in_order || count != world.chronicle.len()) {
        let _ = shape.direct_relation.set(CauseRelation::of(world,false,Some(cell)));
    }
    std::sync::Arc::new(shape)
}

pub(crate) trait PositionalRead {
    fn len(&self) -> usize;
    fn get(&mut self, ordinal: usize) -> Option<&ChronicleEvent>;
}
impl PositionalRead for a2_model::chronicle::ChroniclePositionalView<'_> {
    fn len(&self) -> usize { self.len() }
    fn get(&mut self, ordinal: usize) -> Option<&ChronicleEvent> { self.get(ordinal) }
}
impl PositionalRead for a2_model::chronicle::ChronicleViewGuard<'_, '_> {
    fn len(&self) -> usize { self.len() }
    fn get(&mut self, ordinal: usize) -> Option<&ChronicleEvent> { self.get(ordinal) }
}

pub(crate) struct CanonicalCauses { shape: CauseShape, len: usize }

impl CanonicalCauses {
    pub(crate) fn new(view: &mut impl PositionalRead) -> Self {
        let mut shape = CauseShape { positions: Vec::new(), carrying: Default::default(), effects: std::sync::OnceLock::new(), relation: std::sync::OnceLock::new(), direct_relation: std::sync::OnceLock::new(), in_order: true };
        let mut previous = None;
        for position in 0..view.len() {
            let event = view.get(position).expect("an event source ordinal is within the chronicle");
            if shape.in_order && (event.id.index() != position || previous.is_some_and(|key| key >= (event.time, event.id))) {
                shape.positions = (0..position).map(|at| (EventId(u32::try_from(at).expect("a chronicle fits its ids")), at)).collect();
                shape.in_order = false;
            }
            if !shape.in_order { shape.positions.push((event.id, position)); }
            previous = Some((event.time, event.id));
            if let Some(commitment) = event.commitment { shape.carrying.entry(commitment).or_default().push(position); }
        }
        shape.positions.sort_unstable_by_key(|(id, position)| (*id, *position));
        shape.positions.dedup_by(|later, earlier| {
            if later.0 != earlier.0 { return false; }
            earlier.1 = later.1;
            true
        });
        Self { shape, len: view.len() }
    }

    pub(crate) fn direct(&self, view: &mut impl PositionalRead, event: &ChronicleEvent) -> Vec<EventId> {
        use a2_protocol::ReasonRef;
        let position_of = |id: EventId| {
            if self.shape.in_order { return (id.index() < self.len).then_some(id.index()); }
            self.shape.positions.binary_search_by_key(&id, |(known, _)| *known).ok().map(|at| self.shape.positions[at].1)
        };
        let own_slot = self.shape.in_order.then_some(event.id.index()).filter(|slot| view.get(*slot).is_some_and(|known| known.id == event.id && known.time == event.time));
        let mut slots = Vec::new();
        for reason in &event.reasons {
            let candidates: &[usize] = match &reason.reference {
                ReasonRef::Event(id) => {
                    if let Some(position) = position_of(*id) {
                        let earlier = if let Some(slot) = own_slot { position < slot } else { let prior = view.get(position).expect("a cause is recorded"); (prior.time, prior.id) < (event.time, event.id) };
                        if earlier { slots.push(position); }
                    }
                    continue;
                }
                ReasonRef::Commitment(id) => self.shape.carrying.get(id).map(Vec::as_slice).unwrap_or(&[]),
                _ => continue,
            };
            for &position in candidates {
                let earlier = if let Some(slot) = own_slot { position < slot } else { let prior = view.get(position).expect("a cause is recorded"); (prior.time, prior.id) < (event.time, event.id) };
                if earlier { slots.push(position); }
            }
        }
        if own_slot.is_some() { slots.sort_unstable(); }
        else { slots.sort_by_key(|position| { let prior = view.get(*position).expect("a cause is recorded"); (prior.time, prior.id) }); }
        slots.dedup();
        slots.into_iter().map(|position| if self.shape.in_order { EventId(u32::try_from(position).expect("a chronicle fits its ids")) } else { view.get(position).expect("a direct cause is recorded").id }).collect()
    }
}

#[derive(Clone, Copy)]
enum CauseReference { Event(EventId), Commitment(a2_base::ids::CommitmentId) }

struct CauseRelation {
    offsets: Vec<usize>,
    references: Vec<CauseReference>,
    keys: Vec<Option<(SimTime, EventId)>>,
}
impl CauseRelation {
    fn push(&mut self, event: &ChronicleEvent, in_order: bool) {
        use a2_protocol::ReasonRef;
        if !in_order { self.keys.push(Some((event.time, event.id))); }
        self.references.extend(event.reasons.iter().filter_map(|reason| match reason.reference {
            ReasonRef::Event(id) => Some(CauseReference::Event(id)),
            ReasonRef::Commitment(id) => Some(CauseReference::Commitment(id)),
            _ => None,
        }));
        self.offsets.push(self.references.len());
    }
    fn of(world: &World, in_order: bool, view: Option<&a2_model::chronicle::ChronicleViewCell<'_>>) -> Self {
        let mut relation = Self { offsets: Vec::with_capacity(world.chronicle.len()+1), references: Vec::new(), keys: Vec::new() };
        relation.offsets.push(0);
        crate::walk::for_each_event(world, view, |_, event| relation.push(event, in_order));
        relation
    }

    fn for_reader(world: &World) -> Self {
        use a2_protocol::ReasonRef;
        let mut relation = Self { offsets: Vec::with_capacity(world.chronicle.len()+1), references: Vec::new(), keys: Vec::with_capacity(world.chronicle.len()) };
        let mut reader = world.chronicle.reader();
        relation.offsets.push(0);
        for position in 0..world.chronicle.len() {
            let event = reader.get(position);
            relation.keys.push(event.map(|event| (event.time, event.id)));
            if let Some(event) = event {
                relation.references.extend(event.reasons.iter().filter_map(|reason| match reason.reference {
                    ReasonRef::Event(id) => Some(CauseReference::Event(id)),
                    ReasonRef::Commitment(id) => Some(CauseReference::Commitment(id)),
                    _ => None,
                }));
            }
            relation.offsets.push(relation.references.len());
        }
        relation
    }
}

impl<'a> Causes<'a> {
    pub fn new(world: &'a World) -> Self { Self::over(world, crate::frozen::cause_shape(world)) }

    /// The causes of the chronicle of `world` from a shape already read from that same chronicle.
    pub fn over(world: &'a World, shape: std::sync::Arc<CauseShape>) -> Self { Self { world, shape, reader: std::cell::RefCell::new(world.chronicle.reader()) } }
    /// As `over`, with the chronicle read through the batch view once, so the compact cause relation the readers build is built through the view and never by decoding the chronicle again.
    pub(crate) fn over_view(world: &'a World, shape: std::sync::Arc<CauseShape>, view: &a2_model::chronicle::ChronicleViewCell<'_>) -> Self {
        if shape.relation.get().is_none() {
            let _ = shape.relation.set(CauseRelation::of(world, shape.in_order, Some(view)));
        }
        Self { world, shape, reader: std::cell::RefCell::new(world.chronicle.reader()) }
    }

    pub fn shape(&self) -> std::sync::Arc<CauseShape> { self.shape.clone() }

    /// Whether the chronicle is recorded in order, so that an event's ID is its position.
    pub fn in_order(&self) -> bool { self.shape.in_order }

    pub fn position_of(&self, id: EventId) -> Option<usize> {
        if self.shape.in_order { return (id.index() < self.world.chronicle.len()).then_some(id.index()); }
        self.shape.positions.binary_search_by_key(&id, |(known, _)| *known).ok().map(|at| self.shape.positions[at].1)
    }

    /// An event's direct causes, in chronicle order.
    pub fn direct(&self, event: &ChronicleEvent) -> Vec<EventId> {
        let mut slots = Vec::new();
        self.direct_slots(event, &mut slots);
        if self.shape.in_order { return slots.into_iter().map(|position| EventId(u32::try_from(position).expect("a chronicle fits its ids"))).collect(); }
        let mut reader = self.reader.borrow_mut();
        slots.into_iter().map(|position| reader.get(position).expect("a direct cause is recorded").id).collect()
    }

    #[cfg(test)]
    pub(crate) fn direct_at_reader_slot(&self, ordinal: usize, event: &ChronicleEvent) -> Vec<EventId> {
        if !self.world.chronicle.is_sealed() || !self.shape.in_order || self.shape.direct_relation.get().is_some() || event.id.index() != ordinal { return self.direct(event); }
        let mut slots = Vec::new();
        self.ordered_slots(event, ordinal, &mut slots);
        slots.into_iter().map(|position| EventId(u32::try_from(position).expect("a chronicle fits its ids"))).collect()
    }

    fn ordered_slots(&self, event: &ChronicleEvent, slot: usize, causes: &mut Vec<usize>) {
        use a2_protocol::ReasonRef;
        for reason in &event.reasons {
            match &reason.reference {
                ReasonRef::Event(id) => causes.extend(Some(id.index()).filter(|before| *before < slot)),
                ReasonRef::Commitment(id) => causes.extend(self.shape.carrying.get(id).into_iter().flatten().copied().take_while(|before| *before < slot)),
                _ => {}
            }
        }
        causes.sort_unstable();
        causes.dedup();
    }

    /// The chronicle positions of an event's direct causes, in chronicle order, put into `causes` after clearing it so that
    /// whoever asks for every event's causes can reuse the one buffer.
    pub fn direct_slots(&self, event: &ChronicleEvent, causes: &mut Vec<usize>) {
        use a2_protocol::ReasonRef;
        causes.clear();
        // An event at its own slot of an ordered chronicle is preceded by exactly the lower slots, which needs no look at the events.
        let mut reader = self.reader.borrow_mut();
        let own_slot = self.shape.in_order.then_some(event.id.index()).filter(|slot| reader.get(*slot).is_some_and(|known| known.id == event.id && known.time == event.time));
        if let Some(slot) = own_slot {
            self.ordered_slots(event, slot, causes);
            return;
        }
        let mut earlier = |position: &usize| { let prior = reader.get(*position).expect("a cause is recorded"); (prior.time, prior.id) < (event.time, event.id) };
        for reason in &event.reasons {
            match &reason.reference {
                ReasonRef::Event(id) => causes.extend(self.position_of(*id).filter(&mut earlier)),
                ReasonRef::Commitment(id) => causes.extend(self.shape.carrying.get(id).into_iter().flatten().copied().filter(&mut earlier)),
                _ => {}
            }
        }
        causes.sort_by_key(|position| { let prior = reader.get(*position).expect("a cause is recorded"); (prior.time, prior.id) });
        causes.dedup();
    }

    pub(crate) fn direct_ids_at(&self, position: usize) -> Vec<EventId> {
        if position >= self.world.chronicle.len() { return Vec::new(); }
        let positional = self.shape.direct_relation.get();
        let relation = positional.unwrap_or_else(|| self.shape.relation.get_or_init(|| CauseRelation::of(self.world, self.shape.in_order, None)));
        let key = |at: usize| relation.keys[at].expect("a cause is recorded");
        if (!self.shape.in_order || positional.is_some()) && relation.keys[position].is_none() { return Vec::new(); }
        let own_slot = if self.shape.in_order {
            if positional.is_some() {
                let event = key(position);
                relation.keys.get(event.1.index()).filter(|known| **known == Some(event)).map(|_| event.1.index())
            } else { Some(position) }
        } else { None };
        let earlier = |prior: usize| if let Some(slot) = own_slot { prior < slot } else { key(prior) < key(position) };
        let mut slots = Vec::new();
        for reference in &relation.references[relation.offsets[position]..relation.offsets[position+1]] {
            match *reference {
                CauseReference::Event(id) => slots.extend(self.position_of(id).filter(|prior| earlier(*prior))),
                CauseReference::Commitment(id) => slots.extend(self.shape.carrying.get(&id).into_iter().flatten().copied().filter(|prior| earlier(*prior))),
            }
        }
        if own_slot.is_some() { slots.sort_unstable(); } else { slots.sort_by_key(|prior| key(*prior)); }
        slots.dedup();
        slots.into_iter().map(|prior| if self.shape.in_order { EventId(u32::try_from(prior).expect("a chronicle fits its ids")) } else { key(prior).1 }).collect()
    }

    pub(crate) fn cached_direct_ids_at(&self, position: usize) -> Option<Vec<EventId>> {
        let log=&self.world.chronicle;
        if !log.is_sealed() || !self.shape.in_order || self.shape.direct_relation.get().is_some() || log.get(position).is_some() || self.shape.relation.get().is_none() { return None; }
        Some(self.direct_ids_at(position))
    }

    /// An event's direct causes with the role of each, in chronicle order. A cause the event names outright is read
    /// by its kind even where a promise the event names also carries it.
    pub fn direct_edges(&self, event: &ChronicleEvent) -> Vec<CauseEdge> {
        use a2_protocol::ReasonRef;
        let content = &self.world.content;
        let named: Vec<EventId> = event.reasons.iter().filter_map(|reason| match reason.reference { ReasonRef::Event(id) => Some(id), _ => None }).collect();
        self.direct(event).into_iter().map(|cause| {
            let kind = self.world.chronicle[self.position_of(cause).expect("a direct cause is recorded")].kind;
            CauseEdge { cause, role: content.cause_role(event.kind, kind, !named.contains(&cause)) }
        }).collect()
    }

    /// The events an event is a direct cause of, in chronicle order.
    pub fn effects(&self, event: EventId) -> Vec<EventId> {
        let Some(position) = self.position_of(event).and_then(|position| u32::try_from(position).ok()) else { return Vec::new(); };
        let table = self.shape.effects.get_or_init(|| {
            let mut table = Vec::new();
            let mut direct = Vec::new();
            for (effect, recorded) in self.world.chronicle.iter().enumerate() {
                self.direct_slots(recorded, &mut direct);
                table.extend(direct.iter().map(|cause| (u32::try_from(*cause).expect("chronicle fits"), u32::try_from(effect).expect("chronicle fits"))));
            }
            table.sort_unstable();
            table.dedup();
            table
        });
        let from = table.partition_point(|(cause, _)| *cause < position);
        let mut effects: Vec<&ChronicleEvent> = table[from..].iter().take_while(|(cause, _)| *cause == position).map(|(_, effect)| &self.world.chronicle[*effect as usize]).collect();
        effects.sort_by_key(|effect| (effect.time, effect.id));
        effects.into_iter().map(|effect| effect.id).collect()
    }

    /// An event and what the relation reaches from it within `limits`, in chronicle order, and whether that is all
    /// of it. The walk goes a link at a time, so what the link limit leaves out is what is furthest from the start;
    /// where one link reaches more events than there is room for, the earliest in the chronicle are kept, ties by
    /// ID. It is not complete when a limit left out an event one more link or one more place would have held.
    pub fn walk(&self, event: EventId, toward: Toward, limits: WalkLimits) -> Walk<'a> {
        let Some(start) = self.position_of(event).map(|position| &self.world.chronicle[position]) else { return Walk { events: Vec::new(), complete: true }; };
        let mut visited = hashbrown::HashSet::new();
        visited.insert(start.id);
        let (mut events, mut frontier, mut complete) = (vec![start], vec![start], true);
        let mut hops = 0;
        loop {
            let mut reached: Vec<&'a ChronicleEvent> = Vec::new();
            for from in &frontier {
                let linked = match toward { Toward::Causes => self.direct(from), Toward::Effects => self.effects(from.id) };
                reached.extend(linked.into_iter().filter(|id| visited.insert(*id)).map(|id| &self.world.chronicle[self.position_of(id).expect("a linked event is recorded")]));
            }
            if reached.is_empty() { break; }
            // Something lies one link further than the walk may go.
            if hops >= limits.max_hops { complete = false; break; }
            reached.sort_by_key(|event| (event.time, event.id));
            let room = limits.max_nodes.saturating_sub(events.len());
            if reached.len() > room { complete = false; reached.truncate(room); }
            events.extend(reached.iter().copied());
            frontier = reached;
            hops += 1;
        }
        events.sort_by_key(|event| (event.time, event.id));
        Walk { events, complete }
    }

    /// An event and everything its causes lead back to, in chronicle order.
    pub fn chain(&self, event: EventId) -> Vec<&'a ChronicleEvent> {
        let mut pending = vec![event];
        let mut visited = hashbrown::HashSet::new();
        let mut events = Vec::new();
        while let Some(id) = pending.pop() {
            if !visited.insert(id) { continue; }
            let Some(event) = self.position_of(id).map(|position| &self.world.chronicle[position]) else { continue; };
            events.push(event);
            pending.extend(self.direct(event));
        }
        events.sort_by_key(|event| (event.time, event.id));
        events
    }

    /// The identities in a cause chain, including events held in sealed segments, in chronicle order.
    pub fn chain_ids(&self, event: EventId) -> Vec<EventId> {
        if self.position_of(event).is_none() { return Vec::new(); }
        let relation = self.shape.relation.get_or_init(|| CauseRelation::of(self.world, self.shape.in_order, None));
        let mut pending = vec![event];
        let mut visited = hashbrown::HashSet::new();
        visited.insert(event);
        let mut positions = Vec::new();
        while let Some(id) = pending.pop() {
            let Some(position) = self.position_of(id) else { continue; };
            positions.push(position);
            let earlier = |prior: usize| if self.shape.in_order { prior < position } else { relation.keys[prior].expect("a cause is recorded") < relation.keys[position].expect("an event is recorded") };
            let id_at = |prior: usize| if self.shape.in_order { EventId(u32::try_from(prior).expect("a chronicle fits its ids")) } else { relation.keys[prior].expect("a cause is recorded").1 };
            for reference in &relation.references[relation.offsets[position]..relation.offsets[position+1]] {
                match *reference {
                    CauseReference::Event(id) => {
                        if self.position_of(id).is_some_and(earlier) && visited.insert(id) { pending.push(id); }
                    }
                    CauseReference::Commitment(id) => {
                        for prior in self.shape.carrying.get(&id).into_iter().flatten().copied().filter(|prior| earlier(*prior)) {
                            let id=id_at(prior);
                            if visited.insert(id) { pending.push(id); }
                        }
                    }
                }
            }
        }
        if self.shape.in_order { positions.sort_unstable(); positions.into_iter().map(|position| EventId(u32::try_from(position).expect("a chronicle fits its ids"))).collect() }
        else { positions.sort_unstable_by_key(|position| relation.keys[*position]); positions.into_iter().map(|position| relation.keys[position].expect("an event is recorded").1).collect() }
    }
}

/// How well the chronicle records why things happened, for one kind of event: how many
/// there are, how many name a cause, and how many of those name a cause that itself has one.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct CauseShare {pub kind:String,pub events:u32,pub caused:u32,pub chained:u32}

/// The cause shares of every kind that happened, in the pack's kind order.
pub fn cause_shares(world:&World,content:&Content)->Vec<CauseShare> {
    let causes=Causes::new(world);
    let mut shares:Vec<CauseShare>=content.chronicle_kinds.iter().map(|kind|CauseShare {kind:kind.name.clone(),events:0,caused:0,chained:0}).collect();
    for event in &world.chronicle {
        let direct=causes.direct(event);
        let share=&mut shares[event.kind.index()];
        share.events+=1;
        if direct.is_empty() {continue;}
        share.caused+=1;
        // A cause that has a cause of its own lets the chain reach a second link.
        if direct.iter().any(|cause|causes.position_of(*cause).is_some_and(|at|!causes.direct(&world.chronicle[at]).is_empty())) {share.chained+=1;}
    }
    shares.retain(|share|share.events>0);shares
}

/// How many, said as the telling pack says a count: in a word up to three and by how much past that,
/// since a figure is for a record, a first or a last.
pub fn amount_word(world: &World, count: usize) -> String {
    let word = |name: String| world.telling.template(&name).unwrap_or_else(|| panic!("missing template {name}")).text.clone();
    match count { 0..=3 => word(format!("biography-count-{count}")), 4..=9 => word("biography-amount-several".into()), 10..=29 => word("biography-amount-many".into()), 30..=99 => word("biography-amount-dozens".into()), 100..=999 => word("biography-amount-hundreds".into()), _ => word("biography-amount-thousands".into()) }
}

/// How often, in the same terms: "twice", "three times", "many times".
pub fn times_word(world: &World, count: usize) -> String {
    match count { 1 => "once".to_owned(), 2 => "twice".to_owned(), _ => format!("{} times", amount_word(world, count)) }
}

/// One event's chain. Whoever asks about many events builds a `Causes` once instead.
pub fn causal_chain(world: &World, event: EventId) -> Vec<&ChronicleEvent> { Causes::new(world).chain(event) }

/// Follow the value actually received through earlier tracked records, stopping at
/// observation roots. Index ordering also disambiguates simultaneous gossip.
pub fn propagation_chain(world: &World, learner: PlayerId, key: a2_sim::state::FactKey, at: SimTime) -> Vec<a2_sim::state::PropagationRecord> {
    use a2_sim::state::Source;
    let Some(mut index)=world.propagation.rposition_before(world.propagation.len(),|record|record.learner==learner&&record.key()==key&&record.time<=at) else{return Vec::new();};
    let mut chain=Vec::new();
    loop {
        let record=world.propagation.get(index).expect("propagation position exists");
        let (key,value,time)=(record.key(),record.value,record.time);
        let source=match record.source() {
            Source::Told(player)=>Some(player),
            Source::Book(item)=>world.items.get(item.index()).and_then(|book|book.author),
            Source::Observed|Source::Registry(_)=>None,
        };
        chain.push(record);
        let Some(source)=source else{break;};
        let Some(prior)=world.propagation.rposition_before(index,|prior|prior.learner==source&&prior.key()==key&&prior.value==value&&prior.time<=time) else{break;};
        index=prior;
    }
    chain
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::{ChronicleKindId, LocationId};
    use a2_content::ChronicleKindDef;
    use a2_protocol::{Reason, ReasonRef};

    fn event(id: u32, time: u32, actor: u32, reason: Option<EventId>) -> ChronicleEvent {
        ChronicleEvent { id:EventId(id), time:SimTime(time), kind:ChronicleKindId(0),
            actors:vec![PlayerId(actor)], location:LocationId(0),
            reasons:reason.into_iter().map(|id|Reason {reference:ReasonRef::Event(id),weight:100}).collect(),
            item:None,commitment:None,value:0,expedition:None,fact:None,second:None }
    }
    #[test]
    fn direct_causes_match_across_sealed_segments() {
        use a2_base::ids::CommitmentId;
        let content=Content::empty("sealed-causes");
        let mut whole=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);
        let mut events:Vec<_>=(0..9).map(|id|event(id,id*10,0,None)).collect();
        events[1].commitment=Some(CommitmentId(0));
        events[4].commitment=Some(CommitmentId(0));
        events[7].reasons=vec![Reason {reference:ReasonRef::Event(EventId(0)),weight:1},Reason {reference:ReasonRef::Commitment(CommitmentId(0)),weight:1}];
        events[8].reasons=vec![Reason {reference:ReasonRef::Event(EventId(7)),weight:1}];
        whole.chronicle=events.into();
        let expected={let causes=Causes::new(&whole);whole.chronicle.iter().map(|event|causes.direct(event)).collect::<Vec<_>>()};
        let mut sealed=whole.clone();
        sealed.chronicle.seal(3,|event|event.id==EventId(1));
        sealed.chronicle.seal(8,|_|false);
        let causes=Causes::new(&sealed);
        let actual=sealed.chronicle.held(..).map(|event|causes.direct(&event)).collect::<Vec<_>>();
        assert_eq!(actual,expected);
        assert_eq!(actual[7],vec![EventId(0),EventId(1),EventId(4)]);
        assert_eq!(actual[8],vec![EventId(7)]);
        let mut reader=sealed.chronicle.reader();
        let event=reader.get(7).unwrap();
        let _cause_reader=causes.reader.borrow_mut();
        assert_eq!(causes.direct_at_reader_slot(7,event),actual[7]);
        drop(_cause_reader);
        let expected_chain=Causes::new(&whole).chain(EventId(8)).into_iter().map(|event|event.id).collect::<Vec<_>>();
        assert_eq!(causes.chain_ids(EventId(8)),expected_chain);
        assert_eq!(causes.chain_ids(EventId(99)),Vec::<EventId>::new());
    }
    #[test]
    fn direct_ids_at_matches_reader_oracle_without_borrowing_cause_reader() {
        use a2_base::ids::CommitmentId;
        let content=Content::empty("direct-index-oracle");
        let mut whole=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);
        let promise=CommitmentId(3);
        let mut events:Vec<_>=(0..8).map(|id|event(id,id*10,0,None)).collect();
        events[0].commitment=Some(promise);events[2].commitment=Some(promise);events[6].commitment=Some(promise);
        events[5].reasons=vec![Reason {reference:ReasonRef::Commitment(promise),weight:1},Reason {reference:ReasonRef::Event(EventId(2)),weight:1},Reason {reference:ReasonRef::Commitment(promise),weight:1},Reason {reference:ReasonRef::Event(EventId(7)),weight:1}];
        events[7].reasons=vec![Reason {reference:ReasonRef::Event(EventId(5)),weight:1},Reason {reference:ReasonRef::Commitment(promise),weight:1}];
        whole.chronicle=events.clone().into();
        let mut sealed=whole.clone();sealed.chronicle.seal(3,|event|event.id==EventId(2));sealed.chronicle.seal(7,|_|false);
        let mut sparse=whole.clone();
        for (event,(id,time)) in sparse.chronicle.iter_mut().zip([(90,10),(7,20),(4,20),(7,20),(2,50),(8,40),(1,70),(6,80)]) {event.id=EventId(id);event.time=SimTime(time);}
        sparse.chronicle[1].commitment=Some(promise);sparse.chronicle[3].commitment=Some(promise);
        sparse.chronicle[5].reasons.push(Reason {reference:ReasonRef::Event(EventId(7)),weight:1});
        assert_eq!(Causes::new(&sparse).direct(&sparse.chronicle[5]),[EventId(90),EventId(4),EventId(7),EventId(7),EventId(7),EventId(7)]);
        let mut nonchronological=whole.clone();nonchronological.chronicle[1].time=SimTime(50);nonchronological.chronicle[4].time=SimTime(5);
        let mut nonchronological_sealed=nonchronological.clone();nonchronological_sealed.chronicle.seal(3,|event|event.id==EventId(1));nonchronological_sealed.chronicle.seal(7,|_|false);
        let mut shifted=whole.clone();
        for (event,id) in shifted.chronicle.iter_mut().zip([2,1,0,9,4,5,6,7]) {event.id=EventId(id);event.reasons.clear();event.commitment=None;}
        shifted.chronicle[0].commitment=Some(promise);
        shifted.chronicle[1].time=SimTime(40);
        shifted.chronicle[1].reasons=vec![Reason {reference:ReasonRef::Event(EventId(2)),weight:1},Reason {reference:ReasonRef::Commitment(promise),weight:1}];
        shifted.chronicle.seal(4,|event|event.id==EventId(0));
        assert_eq!(Causes::new(&shifted).direct(shifted.chronicle.reader().get(3).unwrap()),[EventId(0)]);
        let mut truncated=whole.clone();
        truncated.chronicle=vec![event(0,0,0,None),event(1,10,0,None),event(10,20,0,None),event(2,40,0,Some(EventId(0))),event(2,100,0,Some(EventId(1)))].into();
        truncated.chronicle.seal(2,|_|false);truncated.chronicle.seal(4,|event|event.id==EventId(2));
        assert!(Causes::new(&truncated).in_order());
        for source in [&whole,&sealed,&sparse,&nonchronological,&nonchronological_sealed,&shifted,&truncated] {
            let causes=Causes::new(source);
            let mut reader=source.chronicle.reader();
            let expected:Vec<_>=(0..source.chronicle.len()).map(|position|reader.get(position).map(|event|causes.direct(event))).collect();
            let _reader=causes.reader.borrow_mut();
            for (position,expected) in expected.into_iter().enumerate() {
                if let Some(expected)=expected {assert_eq!(causes.direct_ids_at(position),expected,"position {position}, sealed {}",source.chronicle.is_sealed());}
            }
            assert!(causes.direct_ids_at(source.chronicle.len()).is_empty());
        }
    }
    #[test]
    fn cached_direct_causes_match_reader_for_ordered_sealed_events() {
        let content=Content::empty("cached-direct");
        let mut whole=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);
        whole.chronicle=(0..9).map(|id|event(id,id*10,0,id.checked_sub(1).map(EventId))).collect();
        let mut sealed=whole.clone();sealed.chronicle.seal(3,|_|false);sealed.chronicle.seal(6,|_|false);sealed.chronicle.seal(9,|_|false);
        let mut shared=sealed.clone();let _copy=shared.chronicle.copy();
        let mut shared_recent=whole.clone();shared_recent.chronicle.seal(3,|_|false);let _copy=shared_recent.chronicle.copy();
        let mut retained=whole.clone();retained.chronicle.seal(3,|event|event.id==EventId(1));retained.chronicle.seal(6,|_|false);retained.chronicle.seal(9,|_|false);
        retained.chronicle[1].reasons.clear();
        let mut shared_retained=retained.clone();let _copy=shared_retained.chronicle.copy();
        let mut shifted=whole.clone();shifted.chronicle[1].id=EventId(2);shifted.chronicle[2].id=EventId(1);shifted.chronicle.seal(3,|_|false);shifted.chronicle.seal(6,|_|false);shifted.chronicle.seal(9,|_|false);
        let mut duplicate=whole.clone();duplicate.chronicle[2].id=EventId(1);duplicate.chronicle.seal(3,|_|false);duplicate.chronicle.seal(6,|_|false);duplicate.chronicle.seal(9,|_|false);
        for (source,eligible) in [(&whole,false),(&sealed,true),(&shared,true),(&shared_recent,true),(&retained,true),(&shared_retained,true),(&shifted,false),(&duplicate,false)] {
            let causes=Causes::new(source);
            assert!(causes.shape.relation.get().is_none());
            assert_eq!(causes.cached_direct_ids_at(1),None);
            assert!(causes.shape.relation.get().is_none());
            let mut reader=source.chronicle.reader();
            let expected:Vec<_>=(0..source.chronicle.len()).map(|position|reader.get(position).map(|event|causes.direct(event))).collect();
            causes.direct_ids_at(0);
            let relation=causes.shape.relation.get().map(std::ptr::from_ref);
            if eligible {assert!(relation.is_some());}
            let shared_shape=Causes::over(source,causes.shape());
            assert!(std::sync::Arc::ptr_eq(&causes.shape,&shared_shape.shape));
            for (position,expected) in expected.into_iter().enumerate() {
                let cached=causes.cached_direct_ids_at(position);
                if eligible&&source.chronicle.get(position).is_none() {assert_eq!(cached,expected);} else {assert_eq!(cached,None);}
            }
            assert_eq!(causes.shape.relation.get().map(std::ptr::from_ref),relation);
            assert_eq!(shared_shape.shape.relation.get().map(std::ptr::from_ref),relation);
        }
        assert_eq!(Causes::new(&retained).direct(retained.chronicle.reader().get(1).unwrap()),Vec::<EventId>::new());
        let causes=Causes::new(&retained);
        causes.direct_ids_at(0);
        assert_eq!(causes.cached_direct_ids_at(1),None);
        assert_eq!(causes.cached_direct_ids_at(2),Some(causes.direct(retained.chronicle.reader().get(2).unwrap())));
    }
    #[test]
    fn chain_ids_reuses_compact_relation_across_sealed_segments() {
        use a2_base::ids::CommitmentId;
        let content=Content::empty("chain-index");
        let mut whole=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);
        let mut events:Vec<_>=(0..12).map(|id|event(id,id*10,0,id.checked_sub(1).map(EventId))).collect();
        events[1].commitment=Some(CommitmentId(3));events[6].commitment=Some(CommitmentId(3));
        events[10].reasons.push(Reason {reference:ReasonRef::Commitment(CommitmentId(3)),weight:1});
        whole.chronicle=events.into();
        let expected:Vec<_>=(0..12).map(|id|Causes::new(&whole).chain(EventId(id)).into_iter().map(|event|event.id).collect::<Vec<_>>()).collect();
        let mut sealed=whole.clone();sealed.chronicle.seal(3,|event|event.id==EventId(1));sealed.chronicle.seal(7,|_|false);sealed.chronicle.seal(11,|_|false);
        let mut shared=sealed.clone();let _copy=shared.chronicle.copy();
        for source in [&whole,&sealed,&shared] {
            let causes=Causes::new(source);
            let _reader=causes.reader.borrow_mut();
            for _ in 0..3 {for id in 0..12 {assert_eq!(causes.chain_ids(EventId(id)),expected[id as usize]);}}
        }
        crate::frozen::scoped(|| {
            let first=Causes::new(&sealed);let second=Causes::new(&sealed);
            assert_eq!(first.chain_ids(EventId(11)),expected[11]);
            assert!(std::sync::Arc::ptr_eq(&first.shape,&second.shape));
            let _reader=second.reader.borrow_mut();
            assert_eq!(second.chain_ids(EventId(11)),expected[11]);
        });
    }
    #[test]
    fn chain_ids_match_nonchronological_sealed_history() {
        let content=Content::empty("nonchronological-chain-index");
        let mut whole=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);
        whole.chronicle=vec![event(0,30,0,Some(EventId(1))),event(1,10,0,None),event(2,20,0,Some(EventId(1))),event(3,40,0,Some(EventId(0)))].into();
        let causes=Causes::new(&whole);
        let expected:Vec<_>=(0..4).map(|id|causes.chain(EventId(id)).into_iter().map(|event|event.id).collect::<Vec<_>>()).collect();
        let mut sealed=whole.clone();sealed.chronicle.seal(2,|event|event.id==EventId(1));sealed.chronicle.seal(3,|_|false);
        let causes=Causes::new(&sealed);let _reader=causes.reader.borrow_mut();
        for id in 0..4 {assert_eq!(causes.chain_ids(EventId(id)),expected[id as usize]);}
    }
    #[test]
    fn chain_ids_match_frozen_and_shared_chronicles() {
        let content=Content::empty("frozen-chain-index");
        let mut whole=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);
        let count=a2_model::chronicle::CHUNK_EVENTS;
        let events:Vec<_>=(0..count).map(|id|event(id as u32,id as u32,0,if id==count-1 {Some(EventId(0))} else {None})).collect();
        whole.chronicle=events.clone().into();
        let mut frozen=whole.clone();frozen.chronicle=a2_model::chronicle::ChronicleLog::frozen([events]);
        let mut shared=frozen.clone();let _copy=shared.chronicle.copy();
        let last=EventId((count-1) as u32);
        let expected=Causes::new(&whole).chain(last).into_iter().map(|event|event.id).collect::<Vec<_>>();
        for source in [&frozen,&shared] {
            let causes=Causes::new(source);let _reader=causes.reader.borrow_mut();
            assert_eq!(causes.chain_ids(last),expected);
        }
    }
    #[test]
    fn chain_ids_matches_whole_oracle_for_sparse_out_of_order_ids() {
        use a2_base::ids::CommitmentId;
        let content=Content::empty("sparse-chain-index");
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);
        let mut first=event(90,10,0,None);first.commitment=Some(CommitmentId(2));
        let mut middle=event(7,20,0,Some(EventId(90)));middle.commitment=Some(CommitmentId(2));
        let mut last=event(4,30,0,Some(EventId(7)));last.reasons.push(Reason {reference:ReasonRef::Commitment(CommitmentId(2)),weight:1});
        world.chronicle=vec![last,first,middle,event(2,5,0,Some(EventId(4)))].into();
        let causes=Causes::new(&world);
        for id in [90,7,4,2,99] {assert_eq!(causes.chain_ids(EventId(id)),causes.chain(EventId(id)).into_iter().map(|event|event.id).collect::<Vec<_>>());}
        assert_eq!(causes.chain_ids(EventId(4)),[EventId(90),EventId(7),EventId(4)]);
    }
    #[test]
    fn chronicle_queries_respect_actor_kind_and_inclusive_time_bounds() {
        let mut content=Content::empty("query");
        content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(0),name:"death".into(),significance:10,magnitude_curve:None,schema:crate::test_run::shipped_schema("death"),consequences:Vec::new()});
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);
        world.chronicle=vec![event(0,10,1,None),event(1,20,2,None),event(2,30,1,None)].into();
        let matches=query(&world,&content,&ChronicleFilter{kind:Some("death"),actor:Some(PlayerId(1)),from:Some(SimTime(10)),to:Some(SimTime(20))});
        assert_eq!(matches.iter().map(|event|event.id).collect::<Vec<_>>(),vec![EventId(0)]);
        assert!(query(&world,&content,&ChronicleFilter{kind:Some("upgrade"),..Default::default()}).is_empty());
    }
    #[test]
    fn rescue_text_names_the_rescuer_before_the_saved_member_without_resurrection() {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=2;content.names[0]="Shun Ito".into();content.names[1]="Riku Sasaki".into();
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);world.players[0].name=a2_base::ids::NameId(0);world.players[1].name=a2_base::ids::NameId(1);
        let mut saved=event(0,1440,0,None);saved.kind=content.chronicle_kinds.iter().find(|kind|kind.name=="saved").unwrap().id;
        saved.actors=vec![PlayerId(0),PlayerId(1)];saved.location=content.population.start;
        let text=render(&world,&content,&saved);
        assert!(text.contains("Riku Sasaki saved Shun Ito in a fight against"));
        assert!(!text.contains("zero HP"));assert!(!text.contains("resurrect"));
        assert_eq!(saved.actors,vec![PlayerId(0),PlayerId(1)]);
    }

    #[test]
    fn a_told_event_names_its_reasons_and_leaves_out_what_each_weighed() {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=2;content.names[0]="Shun Ito".into();content.names[1]="Riku Sasaki".into();
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);world.players[0].name=a2_base::ids::NameId(0);world.players[1].name=a2_base::ids::NameId(1);
        let mut adopted=event(0,1440,0,None);adopted.kind=content.chronicle_kinds.iter().find(|kind|kind.name=="goal-adopted").unwrap().id;adopted.location=content.population.start;
        let (fact,held)=(&content.facts[0],&content.traits[0]);
        adopted.reasons=vec![Reason {reference:ReasonRef::Consideration {id:a2_base::ids::ConsiderationId(0),name:"timid".into()},weight:801},
            Reason {reference:ReasonRef::Belief(a2_protocol::FactRef {kind:fact.id,a:4,b:0}),weight:-998},
            Reason {reference:ReasonRef::Memory {about:PlayerId(1),slot:2},weight:-640},Reason {reference:ReasonRef::Trait(held.id),weight:73}];
        // A reason is the clause the pack has for it, a belief is told by what it was a belief of, and no figure survives.
        let told=format!("they were careful, they had their own idea of {}, they remembered Riku Sasaki, of their {}",world.fact_words(a2_sim::state::FactKey {kind:fact.id,a:4,b:0}),held.name.to_lowercase());
        let text=render(&world,&content,&adopted);
        assert!(text.contains(&told),"{text}");
        for figure in ["801","998","640","73","slot"] {assert!(!text.contains(figure),"{figure} is the trace's to show: {text}");}
        assert!(text.starts_with("d1 #0 ")&&text.ends_with("[goal-adopted]"),"{text}");
        // Told to someone who knows none of the reasons, the event keeps its words.
        let bare=sentence(&world,&adopted,&[]);
        assert!(bare.starts_with("Shun Ito ")&&!bare.contains("timid")&&!bare.contains('{'),"{bare}");
        // With no reasons to give, nothing is left of where they would have stood: no kind of the pack ends on a colon or empty brackets.
        for kind in content.chronicle_kinds.iter().filter(|kind|world.telling.sentence(kind.id).is_some_and(|said|said.contains("{reasons}"))) {
            let mut plain=event(1,1440,0,None);plain.kind=kind.id;plain.location=content.population.start;plain.actors.push(PlayerId(1));
            let told=sentence(&world,&plain,&[]);
            assert!(!told.contains(": .")&&!told.contains("()")&&!told.ends_with(':')&&!told.contains(" ."),"{}: {told}",kind.name);
        }
        // A trade in which no coin moved still reads as a trade.
        let mut trade=event(2,1440,0,None);trade.kind=content.chronicle_kinds.iter().find(|kind|kind.name=="fair-trade").unwrap().id;trade.actors.push(PlayerId(1));
        let told=sentence(&world,&trade,&[]);
        assert!(told.contains("Riku Sasaki")&&!told.contains("on 0 col"),"{told}");
    }

    /// A world of the shipped pack with two named people, and a way to record an event of a kind by name.
    fn two_people() -> (Content, World) {
        let mut content = a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count = 2;
        content.names[0] = "Shun Ito".into();
        content.names[1] = "Riku Sasaki".into();
        let mut world = crate::test_run::told_world(&content, &a2_battle::BattlePack::default(), 1);
        world.players[0].name = a2_base::ids::NameId(0);
        world.players[1].name = a2_base::ids::NameId(1);
        (content, world)
    }
    fn of_kind(content: &Content, name: &str, id: u32, minute: u32, actors: &[u32], value: i32) -> ChronicleEvent {
        let mut recorded = event(id, minute, actors[0], None);
        recorded.kind = content.chronicle_kinds.iter().find(|kind| kind.name == name).unwrap().id;
        recorded.actors = actors.iter().map(|actor| PlayerId(*actor)).collect();
        recorded.location = content.population.start;
        recorded.value = value;
        recorded
    }

    #[test]
    fn a_theft_names_whose_goods_and_how_much() {
        let (content, world) = two_people();
        let theft = |actors: &[u32], amount: i32| sentence(&world, &of_kind(&content, "stole", 1, 10, actors, amount), &[]);
        assert_eq!(theft(&[0, 1], 20), "Shun Ito stole 20 col from Riku Sasaki at Town of Beginnings.");
        assert_eq!(theft(&[0], 20), "Shun Ito stole 20 col at Town of Beginnings.");
        assert_eq!(theft(&[0, 1], 0), "Shun Ito stole goods from Riku Sasaki at Town of Beginnings.");
        assert_eq!(sentence(&world, &of_kind(&content, "robbed", 2, 10, &[0, 1], 45), &[]), "Shun Ito robbed Riku Sasaki of 45 col at Town of Beginnings.");
    }

    #[test]
    fn a_death_names_its_cause_in_every_wording_whoever_dealt_it() {
        let (content, world) = two_people();
        let past_the_fight = content.monsters.len() + content.bosses.len() + a2_content::runtime::DEATHS_OUTSIDE_A_FIGHT.len();
        let cause = |value: usize, id: u32| sentence(&world, &of_kind(&content, "death", id, 10, &[0], i32::try_from(value).unwrap()), &[]);
        for wording in 0..5 {
            let by_a_person = cause(past_the_fight + 1, wording);
            assert!(by_a_person.contains("Riku Sasaki's blow") && !by_a_person.contains("player "), "{by_a_person}");
            let by_a_wound = cause(content.monsters.len() + content.bosses.len() + 1, wording);
            assert!(by_a_wound.contains("bleeding out"), "{by_a_wound}");
            let by_a_monster = cause(0, wording);
            assert!(by_a_monster.contains(&content.monsters[0].name), "{by_a_monster}");
        }
    }

    #[test]
    fn a_gain_and_a_loss_are_told_in_their_own_words_and_a_missing_part_leaves_no_gap() {
        let (content, world) = two_people();
        let trait_name = content.traits[0].title.to_lowercase();
        let drift = |change: i32| { let mut drifted = of_kind(&content, "trait-drift", 1, 10, &[0], change); drifted.second = Some(0); sentence(&world, &drifted, &[]) };
        assert_eq!(drift(120), format!("Shun Ito's {trait_name} rose by 120 at Town of Beginnings."));
        assert_eq!(drift(-140), format!("Shun Ito's {trait_name} fell by 140 at Town of Beginnings."));
        // A plan taken up names its method and one let go says so; neither leaves a space or a word behind.
        let method = &content.methods[0].says;
        let mut plan = of_kind(&content, "intention-change", 2, 10, &[0], 1);
        plan.second = Some(0);
        assert_eq!(sentence(&world, &plan, &[]), format!("Shun Ito chose to {method} at Town of Beginnings."));
        // A moment with no keepsake and no strain eased is only found.
        let mut found = of_kind(&content, "moment-found", 3, 10, &[0], 0);
        found.second = Some(0);
        let told = sentence(&world, &found, &[]);
        assert!(told.starts_with("Shun Ito stopped in Town of Beginnings and found \"") && told.ends_with('.') && !told.contains("taking") && !told.contains("easing") && !told.contains(".."), "{told}");
    }

    #[test]
    fn a_figure_of_a_thousand_or_more_in_a_told_event_sets_its_thousands_apart() {
        let (content, world) = two_people();
        let mut bought = of_kind(&content, "buy", 1, 10, &[0], 1203);
        bought.item = None;
        let told = sentence(&world, &bought, &[]);
        assert!(told.contains("paid 1,203 col for"), "{told}");
        let pay = world.promise_terms(&a2_protocol::Proposal::Pay { amount: 2056, at: content.population.start, window: a2_protocol::Window { start: SimTime(0), end: SimTime(1440) } });
        assert!(pay.1.contains(&("amount", "2,056".to_owned())), "{pay:?}");
    }

    #[test]
    fn a_count_in_a_told_event_agrees_with_its_noun() {
        let (content, world) = two_people();
        let handed = |hands: i32| { let mut handed = of_kind(&content, "recipe-handed-down", 1, 10, &[0, 1], 0); handed.second = Some(hands); sentence(&world, &handed, &[]) };
        assert!(handed(1).contains("1 hand from the first") && handed(3).contains("3 hands from the first"), "{} / {}", handed(1), handed(3));
        // A route sold as one fact and one sold with others each name what they hold.
        let fact = |a: u32| a2_protocol::Good::Fact { fact: a2_protocol::FactRef { kind: a2_base::ids::FactKindId(0), a, b: 0 } };
        let said = |facts: Vec<a2_protocol::Good>| world.promise_terms(&a2_protocol::Proposal::Exchange { give: a2_protocol::Bundle { goods: facts }, want: a2_protocol::Bundle { goods: Vec::new() }, at: content.population.start, window: a2_protocol::Window { start: SimTime(0), end: SimTime(1440) } }).1.into_iter().find(|(name, _)| *name == "give").map(|(_, words)| words).expect("an exchange names what is given");
        let (two, three) = (said(vec![fact(1), fact(2)]), said(vec![fact(1), fact(2), fact(3)]));
        assert!(two.ends_with("and 1 other matter") && three.ends_with("and 2 other matters"), "{two} / {three}");
    }

    #[test]
    fn a_broken_promise_is_told_by_its_terms_for_each_kind_of_proposal() {
        use a2_protocol::{Proposal, Window};
        let (content, mut world) = two_people();
        let win = || Window { start: SimTime(0), end: SimTime(1440 * 12) };
        let at = content.population.start;
        let proposals = [
            (Proposal::Meet { at, window: win() }, "a meeting at Town of Beginnings by day 12"),
            (Proposal::Date { at, window: win() }, "a date at Town of Beginnings by day 12"),
            (Proposal::Pay { amount: 90, at, window: win() }, "a payment of 90 col at Town of Beginnings by day 12"),
            (Proposal::Duel { terms: a2_protocol::DuelTerms::Death, public: true, at, window: win() }, "a duel to the death at Town of Beginnings by day 12"),
            (Proposal::Exchange { give: a2_protocol::Bundle { goods: vec![a2_protocol::Good::Col { amount: 120 }] }, want: a2_protocol::Bundle { goods: vec![a2_protocol::Good::Items { kind: a2_base::ids::ItemKindId(0), qty: 3 }] }, at, window: win() },
                &format!("an exchange of 120 col for 3 {} at Town of Beginnings by day 12", content.items[0].name)),
            (Proposal::Escort { to: at, payment: a2_protocol::Bundle { goods: vec![a2_protocol::Good::Col { amount: 40 }, a2_protocol::Good::Col { amount: 5 }] }, window: win() }, "an escort to Town of Beginnings by day 12, paid with 40 col and 5 col"),
            (Proposal::Lesson { recipe: a2_base::ids::RecipeId(0), fee: 30, at, window: win() }, &format!("a lesson in making {}, for 30 col, at Town of Beginnings by day 12", content.made_name(&content.recipes[0]))),
            (Proposal::RaidSignup { boss: a2_base::ids::BossId(0) }, &format!("a place in the raid on {}", content.bosses[0].name)),
            (Proposal::Outing { pastime: a2_base::ids::PastimeId(0), at, window: win() }, &format!("an outing for {} at Town of Beginnings by day 12", content.pastimes[0].title.to_lowercase())),
        ];
        for (index, (proposal, terms)) in proposals.into_iter().enumerate() {
            let id = a2_base::ids::CommitmentId(u32::try_from(index).unwrap());
            world.standing.commitments.push(a2_sim::state::Commitment { id, created: SimTime(0), created_by: PlayerId(0), recipient: PlayerId(1), proposal, window: win(), location: None, obligations: Vec::new(), phase: a2_sim::state::CPhase::Open, via: None, receipt: None });
            let mut broken = of_kind(&content, "commitment-broken", u32::try_from(index).unwrap(), 10, &[0, 1], 0);
            broken.commitment = Some(id);
            assert_eq!(sentence(&world, &broken, &[]), format!("Shun Ito broke their word to Riku Sasaki on {terms}."));
        }
    }

    #[test]
    fn every_kind_of_proposal_gives_the_tokens_its_template_may_name() {
        use a2_protocol::{Proposal, Window};
        let (content, world) = two_people();
        let win = || Window { start: SimTime(0), end: SimTime(60) };
        let at = content.population.start;
        let nothing = a2_protocol::Bundle { goods: Vec::new() };
        let proposals = vec![
            Proposal::Duel { terms: a2_protocol::DuelTerms::Half, public: false, at, window: win() }, Proposal::Bribe { amount: 1, purpose: a2_protocol::BribePurpose::BlindEye { group: a2_base::ids::GroupId(0) }, at, window: win() },
            Proposal::Exchange { give: nothing.clone(), want: nothing.clone(), at, window: win() }, Proposal::Commission { recipe: a2_base::ids::RecipeId(0), item: None, materials: nothing.clone(), payment: nothing.clone(), at, window: win() },
            Proposal::Pay { amount: 1, at, window: win() }, Proposal::Meet { at, window: win() }, Proposal::Escort { to: at, payment: nothing, window: win() },
            Proposal::GuildAttackOrder { target: PlayerId(1) }, Proposal::GuildBacking { challenger: PlayerId(1), bribe: 1 }, Proposal::GuildOrder { at, window: win() },
            Proposal::Membership, Proposal::PartyInvite, Proposal::Friend, Proposal::RaidSignup { boss: a2_base::ids::BossId(0) },
            Proposal::Lesson { recipe: a2_base::ids::RecipeId(0), fee: 1, at, window: win() }, Proposal::Apprenticeship { skill: a2_base::ids::SkillId(0), fee: 1, days: 1, at, window: win() },
            Proposal::Outing { pastime: a2_base::ids::PastimeId(0), at, window: win() }, Proposal::Spar { at, window: win() }, Proposal::Tenancy { dwelling: a2_base::ids::DwellingId(0) },
            Proposal::Date { at, window: win() }, Proposal::Marriage { exclusive: true, at, window: win() }, Proposal::Intimacy { at, window: win() },
            Proposal::Reconcile { incident: EventId(0), at, window: win() }, Proposal::Meal { dish: a2_base::ids::ItemKindId(0), at, window: win() },
        ];
        for proposal in &proposals {
            let (kind, values) = world.promise_terms(proposal);
            let table = a2_content::telling::PROMISE_TERMS.iter().find(|(known, _)| *known == kind).unwrap_or_else(|| panic!("promise kind {kind} is in the table")).1;
            assert_eq!(values.iter().map(|(token, _)| *token).collect::<Vec<_>>(), table, "the tokens {kind} fills are the tokens its template may name");
        }
    }

    #[test]
    fn a_fact_is_told_by_what_it_is_of_and_not_by_its_name_and_arguments() {
        let (content, mut world) = two_people();
        let deed = content.facts.iter().find(|fact| fact.name == "deed").unwrap().id;
        let kept = content.deeds.iter().find(|deed| deed.name == "kept-word").unwrap().id;
        let mut sold = of_kind(&content, "fact-sold", 1, 10, &[0, 1], 280);
        sold.fact = Some(a2_sim::state::FactKey { kind: deed, a: 0, b: u32::from(kept.0) });
        assert_eq!(sentence(&world, &sold, &[]), "Shun Ito sold Riku Sasaki word of the report that Shun Ito kept word for 280 col.");
        // A deed is a clause after whoever did it: one the pack describes as a noun phrase ("Broken word.") is worded as the act.
        let broken = content.deeds.iter().find(|deed| deed.name == "broken-word").unwrap().id;
        sold.fact = Some(a2_sim::state::FactKey { kind: deed, a: 0, b: u32::from(broken.0) });
        assert_eq!(sentence(&world, &sold, &[]), "Shun Ito sold Riku Sasaki word of the report that Shun Ito broke their word for 280 col.");
        let skill = content.facts.iter().find(|fact| fact.name == "player-skill").unwrap().id;
        sold.fact = Some(a2_sim::state::FactKey { kind: skill, a: 1, b: 0 });
        assert_eq!(sentence(&world, &sold, &[]), format!("Shun Ito sold Riku Sasaki word of what Riku Sasaki can do with {} for 280 col.", content.skills[0].name));
        world.telling = std::sync::Arc::new(Default::default());
        assert!(!sentence(&world, &sold, &[]).contains("what Riku"), "a world with no words falls back to the kind's name");
    }

    #[test]
    fn a_plan_is_told_by_its_method_and_a_reason_by_the_event_it_follows() {
        let (content, mut world) = two_people();
        let method = &content.methods[0];
        let mut chose = of_kind(&content, "intention-change", 5, 30, &[0], 1);
        chose.second = Some(0);
        let theft = of_kind(&content, "stole", 4, 10, &[1, 0], 20);
        let cause = a2_protocol::Reason { reference: ReasonRef::Event(EventId(4)), weight: 1000 };
        world.chronicle = vec![event(0, 0, 0, None), event(1, 0, 0, None), event(2, 0, 0, None), event(3, 0, 0, None), theft, event(5, 30, 0, None)].into();
        world.chronicle[5] = chose.clone();
        assert_eq!(sentence(&world, &chose, &[cause]), format!("Shun Ito chose to {} at Town of Beginnings: after Riku Sasaki stole 20 col from Shun Ito at Town of Beginnings.", method.says));
        chose.value = 0;
        chose.second = None;
        assert_eq!(sentence(&world, &chose, &[]), "Shun Ito gave up the plan they had at Town of Beginnings.");
    }

    #[test]
    fn a_code_a_kind_records_is_told_in_the_packs_words_for_it_and_a_habit_by_its_name() {
        let (content, world) = two_people();
        let said = |name: &str, value: i32, second: Option<i32>| {
            let mut recorded = of_kind(&content, name, 0, 10, &[0, 1], value);
            recorded.second = second;
            sentence(&world, &recorded, &[])
        };
        assert!(said("run-ended", 3, None).ends_with("the days given to the record ran out."));
        assert!(said("repair", 1, None).contains("had a shop mend"));
        assert!(said("marked", 2, None).contains("a red cursor, a killer's"));
        assert!(said("counter-closed", 2, None).contains("for they had died"));
        // A term that ended before any lesson says so, and one that gave lessons counts them; a zero is never told as a figure.
        let released = |lessons: i32| said("apprentice-released", 0, Some(lessons));
        assert!(released(0).contains("before a single lesson had been given") && !released(0).contains("0 lessons"), "{}", released(0));
        assert!(released(1).contains("after 1 lesson ") || released(1).ends_with("after 1 lesson."), "{}", released(1));
        assert!(released(3).contains("after 3 lessons"), "{}", released(3));
        let habit = content.habits.iter().position(|habit| habit.name == "caffeine").expect("a habit of caffeine");
        assert!(said("became-dependent", i32::try_from(habit).unwrap(), None).contains("a day without caffeine"), "{}", said("became-dependent", 0, None));
        let work = content.guilds.works.iter().position(|work| work.name == "library").expect("a library to build");
        assert_eq!(world.number_words("guild-work-built", "detail", i32::try_from(work).unwrap()).as_deref(), Some("library"));
        assert_eq!(world.number_words("guild-work-built", "detail", 999), None, "a figure that names nothing is told as the figure");
    }

    /// The wound at `at` in the chronicle names the event at `cause` among its reasons, as the record of a real run does.
    fn citing(world: &mut World, at: usize, cause: usize) {
        let id = world.chronicle[cause].id;
        world.chronicle[at].reasons = vec![a2_protocol::Reason { reference: a2_protocol::ReasonRef::Event(id), weight: 100 }];
    }

    #[test]
    fn a_wound_names_who_it_was_set_against_from_the_cause_the_record_cites_and_guesses_nothing() {
        let (content, mut world) = two_people();
        world.chronicle = vec![of_kind(&content, "duel-lost", 0, 100, &[0, 1], 0), of_kind(&content, "bleeding-stopped", 1, 130, &[0], 80), of_kind(&content, "bleeding-stopped", 2, 140, &[0], 80), of_kind(&content, "bleeding-stopped", 3, 410, &[1], 80)].into();
        citing(&mut world, 1, 0);
        let told = sentence(&world, &world.chronicle[1], &[]);
        let (_, clash) = told.split_once(", after a clash with ").unwrap_or_else(|| panic!("a duel the record cites is a clash: {told}"));
        assert!(clash.ends_with('.') && !told.contains("inferred") && !told.contains("probably"), "{told}");
        assert!(clash.starts_with(world.player_name(PlayerId(0))) || clash.starts_with(world.player_name(PlayerId(1))), "it names one of the two who fought: {told}");
        // A wound that cites nothing is not tied to the duel an hour before it: nothing is guessed.
        assert!(!sentence(&world, &world.chronicle[2], &[]).contains("clash") && recorded_cause(&world, &world.chronicle[2]).is_none());
        assert!(!sentence(&world, &world.chronicle[3], &[]).contains("clash"), "a wound of someone else that cites nothing is told plainly");
    }

    #[test]
    fn a_wound_after_a_fight_in_the_same_place_does_not_restate_the_fight_in_its_sentence() {
        let (content, mut world) = two_people();
        world.chronicle = vec![of_kind(&content, "fight-fought", 0, 100, &[0, 1], 0), of_kind(&content, "bleeding-stopped", 1, 130, &[0], 80)].into();
        citing(&mut world, 1, 0);
        let told = sentence(&world, &world.chronicle[1], &[]);
        assert!(!told.contains("fought") && !told.contains("after"), "{told}");
        assert!(recorded_cause(&world, &world.chronicle[1]).is_some_and(|cause| cause.id == world.chronicle[0].id), "the recorded cause is the fight");
    }

    #[test]
    fn every_event_of_a_real_run_is_told_in_full_and_gives_one_chain_however_it_is_asked() {
        let (content,world)=crate::test_run::twelve_days();
        let causes=Causes::new(world);
        for recorded in &world.chronicle {
            let told=sentence(world,recorded,&recorded.reasons);
            assert!(!told.contains('{')&&!told.contains('}'),"`{}` leaves a token unsaid: {told}",content.chronicle_kinds[recorded.kind.index()].name);
            // A chain is every event its causes lead back to, each earlier than the one it caused.
            let chain=causes.chain(recorded.id);
            assert_eq!(chain.last().map(|last|last.id),Some(recorded.id));
            assert!(chain.windows(2).all(|pair|(pair[0].time,pair[0].id)<(pair[1].time,pair[1].id)));
        }
        // Every person's journal is the same telling with their own reasons, and none of it panics.
        for player in &world.players {assert!(world.journal(player.id).iter().all(|entry|!entry.text.contains('{')));}
    }
    #[test]
    fn no_event_of_a_real_run_is_told_with_an_id_a_name_in_arguments_or_a_stray_stop() {
        let (content,world)=crate::test_run::twelve_days();
        let ids:Vec<&str>=content.goals.iter().map(|goal|goal.name.as_str()).chain(content.careers.iter().map(|career|career.name.as_str())).chain(content.methods.iter().map(|method|method.name.as_str())).filter(|name|name.contains('-')).collect();
        for recorded in &world.chronicle {
            let told=sentence(world,recorded,&recorded.reasons);
            let kind=&content.chronicle_kinds[recorded.kind.index()].name;
            for stray in ["commitment ","event ","belief ","+-"," ()","..",".,",", ."," ;"] {
                // "event " may begin a sentence only as a word of the sentence ("event" is no one's name), never followed by a figure.
                let found=told.match_indices(stray).any(|(at,_)|!matches!(stray,"commitment "|"event ")||told[at+stray.len()..].starts_with(|next:char|next.is_ascii_digit()));
                assert!(!found,"`{kind}` is told with `{stray}`: {told}");
            }
            for fact in &content.facts {assert!(!told.contains(&format!("{}(",fact.name)),"`{kind}` names a fact as name(args): {told}");}
            for id in &ids {assert!(!told.contains(id),"`{kind}` names `{id}` as the pack does: {told}");}
        }
    }

    #[test]
    fn causal_references_survive_cycles_without_duplicate_events() {
        let content=Content::empty("causes");let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);
        world.chronicle=vec![event(0,10,1,Some(EventId(1))),event(1,20,1,Some(EventId(0)))].into();
        assert_eq!(causal_chain(&world,EventId(1)).iter().map(|event|event.id).collect::<Vec<_>>(),vec![EventId(0),EventId(1)],"in the order they happened, each once");
    }
    #[test]
    fn causal_indexes_preserve_sparse_ids_and_chronological_commitment_causes() {
        use a2_base::ids::CommitmentId;
        let content=Content::empty("sparse-causes");let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);
        let commitment=CommitmentId(99);
        let mut first=event(u32::MAX,10,0,None);first.commitment=Some(commitment);
        let mut middle=event(7,20,0,Some(first.id));middle.commitment=Some(commitment);
        let mut last=event(u32::MAX-1,30,0,Some(middle.id));
        last.reasons.push(Reason {reference:ReasonRef::Commitment(commitment),weight:100});
        let mut future=event(9,40,0,None);future.commitment=Some(commitment);
        world.chronicle=vec![first,middle,last,future].into();
        let causes=Causes::new(&world);
        assert_eq!(causes.direct(&world.chronicle[2]),[EventId(u32::MAX),EventId(7)]);
        assert_eq!(causes.chain(EventId(u32::MAX-1)).iter().map(|event|event.id).collect::<Vec<_>>(),[EventId(u32::MAX),EventId(7),EventId(u32::MAX-1)]);
        assert_eq!(causes.chain_ids(EventId(u32::MAX-1)),[EventId(u32::MAX),EventId(7),EventId(u32::MAX-1)]);
        assert!(causes.chain(EventId(8)).is_empty());
    }
    #[test]
    fn a_bounded_walk_says_whether_it_reached_everything() {
        let content=Content::empty("walk");let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);
        // Ten events, each the cause of the next.
        world.chronicle=(0..10).map(|id|event(id,id*10,0,id.checked_sub(1).map(EventId))).collect();
        let causes=Causes::new(&world);
        let ids=|walk:&Walk|walk.events.iter().map(|event|event.id.0).collect::<Vec<_>>();
        let back=|max_hops,max_nodes|causes.walk(EventId(9),Toward::Causes,WalkLimits {max_hops,max_nodes});
        let whole=causes.walk(EventId(9),Toward::Causes,WalkLimits::WHOLE);
        assert_eq!((ids(&whole),whole.complete,whole.status()),((0..10).collect(),true,"complete".to_owned()));
        assert_eq!(ids(&whole),causes.chain(EventId(9)).iter().map(|event|event.id.0).collect::<Vec<_>>(),"with no limit it is the whole closure");
        // A chain longer than the links allowed is cut where it is furthest from the start, and says so.
        let short=back(3,usize::MAX);assert_eq!((ids(&short),short.complete,short.status()),(vec![6,7,8,9],false,"truncated at 4".to_owned()));
        // Nine links reach all ten; a limit that is exactly enough leaves nothing out.
        assert!(back(9,usize::MAX).complete);assert!(!back(8,usize::MAX).complete);
        let few=back(usize::MAX,5);assert_eq!((ids(&few),few.status()),(vec![5,6,7,8,9],"truncated at 5".to_owned()));
        assert!(back(usize::MAX,10).complete);assert_eq!(back(usize::MAX,9).status(),"truncated at 9");
        assert_eq!(back(0,usize::MAX).status(),"truncated at 1");
        // The same relation read forwards.
        assert_eq!(causes.effects(EventId(4)),vec![EventId(5)]);assert!(causes.effects(EventId(9)).is_empty());
        let on=causes.walk(EventId(0),Toward::Effects,WalkLimits {max_hops:2,max_nodes:usize::MAX});assert_eq!((ids(&on),on.status()),(vec![0,1,2],"truncated at 3".to_owned()));
        let all=causes.walk(EventId(7),Toward::Effects,WalkLimits::WHOLE);assert_eq!((ids(&all),all.complete),(vec![7,8,9],true));
        assert!(causes.walk(EventId(9),Toward::Effects,WalkLimits {max_hops:0,max_nodes:1}).complete,"nothing lies beyond the last event");
        let unknown=causes.walk(EventId(99),Toward::Causes,WalkLimits::WHOLE);assert!(unknown.events.is_empty()&&unknown.complete);
    }
    #[test]
    fn a_link_that_reaches_more_than_there_is_room_for_keeps_the_earliest() {
        let content=Content::empty("fan");let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);
        // Three events at the same minute are each a cause of the fourth, and each of those has one effect more.
        let mut last=event(3,20,0,None);last.reasons=(0..3).map(|id|Reason {reference:ReasonRef::Event(EventId(id)),weight:1}).collect();
        world.chronicle=vec![event(0,10,0,None),event(1,10,0,None),event(2,10,0,None),last,event(4,30,0,Some(EventId(0)))].into();
        let causes=Causes::new(&world);
        let ids=|walk:&Walk|walk.events.iter().map(|event|event.id.0).collect::<Vec<_>>();
        let room=causes.walk(EventId(3),Toward::Causes,WalkLimits {max_hops:usize::MAX,max_nodes:3});
        assert_eq!((ids(&room),room.status()),(vec![0,1,3],"truncated at 3".to_owned()),"equal minutes go by ID");
        assert_eq!(causes.effects(EventId(0)),vec![EventId(3),EventId(4)]);
        let all=causes.walk(EventId(3),Toward::Causes,WalkLimits {max_hops:1,max_nodes:4});assert_eq!((ids(&all),all.complete),(vec![0,1,2,3],true));
    }
    #[test]
    fn an_edge_is_a_plan_a_promise_a_learning_or_what_the_resolver_named() {
        use a2_base::ids::CommitmentId;
        let content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        let world=&mut crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);
        let kind=|name:&str|content.chronicle_kinds.iter().find(|kind|kind.name==name).unwrap_or_else(||panic!("no kind {name}")).id;
        let promise=CommitmentId(0);
        let recorded=|id:u32,name:&str,reasons:Vec<ReasonRef>,carries:bool|{let mut made=event(id,id,0,None);made.kind=kind(name);made.reasons=reasons.into_iter().map(|reference|Reason {reference,weight:1}).collect();made.commitment=carries.then_some(promise);made};
        let cites=|ids:&[u32]|ids.iter().map(|id|ReasonRef::Event(EventId(*id))).collect::<Vec<_>>();
        world.chronicle=vec![
            recorded(0,"conversation",Vec::new(),false),
            recorded(1,"fact-learned",cites(&[0]),false),
            recorded(2,"goal-adopted",Vec::new(),false),
            recorded(3,"intention-change",cites(&[2,1]),false),
            // A proposal is its proposer's decision: it follows from their plan.
            recorded(4,"commitment-proposed",cites(&[3]),true),
            // Keeping the promise names the promise, and so every earlier event that carries it.
            recorded(5,"commitment-kept",vec![ReasonRef::Commitment(promise)],true),
            // A goal given up is nobody's planned act: the plan it cites is only what the resolver named.
            recorded(6,"goal-abandoned",cites(&[3,2]),false),
            // Named outright and also carried by the promise it names: read by its kind.
            recorded(7,"commitment-broken",vec![ReasonRef::Commitment(promise),ReasonRef::Event(EventId(4))],true),
        ].into();
        let causes=Causes::new(world);
        let edges=|id:usize|causes.direct_edges(&world.chronicle[id]).into_iter().map(|edge|(edge.cause.0,edge.role.name())).collect::<Vec<_>>();
        assert_eq!(edges(0),Vec::new());
        assert_eq!(edges(1),vec![(0,"recorded")]);
        assert_eq!(edges(3),vec![(1,"learned"),(2,"recorded")]);
        assert_eq!(edges(4),vec![(3,"plan")]);
        assert_eq!(edges(5),vec![(4,"promise")]);
        assert_eq!(edges(6),vec![(2,"recorded"),(3,"recorded")]);
        assert_eq!(edges(7),vec![(4,"recorded"),(5,"promise")]);
        assert_eq!(causes.direct_edges(&world.chronicle[7]).iter().map(|edge|edge.cause).collect::<Vec<_>>(),causes.direct(&world.chronicle[7]),"the roles are of the direct causes and of nothing else");
    }
    #[test]
    fn propagation_causes_keep_the_received_value_before_later_corrections() {
        use a2_base::ids::FactKindId;
        use a2_sim::state::{FactKey,PropagationRecord,Source};
        let mut world=crate::test_run::told_world(&Content::empty("propagation"),&a2_battle::BattlePack::default(),1);
        let key=FactKey {kind:FactKindId(0),a:0,b:0};
        for (time,learner,value,source) in [(1,0,7,Source::Observed),(2,1,7,Source::Told(PlayerId(0))),(3,0,9,Source::Observed),(4,2,7,Source::Told(PlayerId(1)))] {
            world.propagation.push(PropagationRecord::new(SimTime(time),PlayerId(learner),key,value,a2_base::Permille::new(800),source,0));
        }
        let chain=propagation_chain(&world,PlayerId(2),key,SimTime(4));
        assert_eq!(chain.iter().map(|record|(record.learner,record.value)).collect::<Vec<_>>(),vec![(PlayerId(2),7),(PlayerId(1),7),(PlayerId(0),7)]);
        assert_eq!(propagation_chain(&world,PlayerId(0),key,SimTime(4))[0].value,9);
    }

    #[test]
    fn significance_ranks_stakes_rarity_familiarity_and_explicit_reversals() {
        use a2_base::ids::CurveId;
        use a2_content::CurveDef;
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=2;
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);
        for player in &mut world.players {player.relations.clear();}
        world.players[1].relations.push(a2_sim::state::Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:PlayerId(0),familiarity:a2_base::Permille::new(500),trust:a2_base::Signed::new(0),affinity:a2_base::Signed::new(0),respect:a2_base::Permille::ZERO,friend:false,last_contact:0,memories:vec![],seen:None,dead:false,occupation:None});
        content.tuning.significance_rarity_bonus=10;content.tuning.significance_participant_weight=3;content.tuning.significance_reversal_bonus=11;
        content.curves=vec![CurveDef {id:CurveId(0),name:"stakes".into(),curve:a2_base::fixed::Curve::new(&[(-10,-50),(0,0),(10,50)]).unwrap()}];
        content.chronicle_kinds=vec![ChronicleKindDef {id:ChronicleKindId(0),name:"upgrade".into(),significance:10,magnitude_curve:Some(CurveId(0)),schema:crate::test_run::shipped_schema("upgrade"),consequences:Vec::new()},ChronicleKindDef {id:ChronicleKindId(1),name:"commitment-refused".into(),significance:20,magnitude_curve:None,schema:crate::test_run::shipped_schema("commitment-refused"),consequences:Vec::new()}];
        let mut small=event(0,1,0,None);small.value=1;
        let mut large=event(1,2,0,None);large.value=10;large.actors.push(PlayerId(0));
        let mut refusal=event(2,3,0,None);refusal.kind=ChronicleKindId(1);refusal.value=1000000;
        refusal.reasons.push(Reason {reference:ReasonRef::Memory {about:PlayerId(1),slot:0},weight:-1});
        let mut positive=refusal.clone();positive.id=EventId(3);positive.reasons[0].weight=1;
        let mut negative=event(4,4,0,None);negative.value=-10;
        world.chronicle=vec![small,large,refusal,positive,negative].into();
        let check=|world:&World,expected:&[i64]| {
            let mut shared=SignificanceScores::new(world,&content);
            for event in world.chronicle.held(..) {shared.observe(&event,&content);}
            assert_eq!(shared.finish(),expected);
            assert_eq!(significance_scores(world,&content),expected);
        };
        check(&world,&[28,63,44,23,-37]);
        let mut shifted=world.clone();
        for (event,id) in shifted.chronicle.iter_mut().zip([7,30,9,42,15]) {event.id=EventId(id);}
        check(&shifted,&[28,63,44,23,-37]);
        world.chronicle.seal(3,|event|event.id==EventId(1));
        check(&world,&[28,63,44,23,-37]);
        world.chronicle.clear();
        check(&world,&[]);
    }

    #[test]
    fn a_sentence_filled_in_badly_is_tidied_and_a_place_goes_with_its_commas() {
        assert_eq!(tidy("risked steel and col on a +-1 upgrade at X."), "risked steel and col on a -1 upgrade at X.");
        assert_eq!(tidy("met a turn of fortune: a gift., with a lean"), "met a turn of fortune: a gift, with a lean");
        assert_eq!(tidy("stopped and discovered a view.."), "stopped and discovered a view.");
        assert_eq!(tidy("and then... nothing"), "and then... nothing");
        assert_eq!(tidy("went out, came back. Twice."), "went out, came back. Twice.", "a sentence with no stumble is as it was");
        assert_eq!(without_place("Griselda found, in \0L3\0, that a day had come.", "\0L3\0"), "Griselda found that a day had come.");
        assert_eq!(without_place("Ren met a friend in \0L3\0.", "\0L3\0"), "Ren met a friend.");
    }

    #[test]
    fn biographies_keep_misinformation_evidence_on_a_close_call_without_capture_diagnostics() {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=1;
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);
        world.chronicle=["wrong-belief-use","misinformation-attribution-unknown","misinformation-harm"].iter().enumerate().map(|(index,name)| {
            let mut recorded=event(index as u32,index as u32,0,None);
            recorded.kind=content.chronicle_kinds.iter().find(|kind|kind.name==*name).unwrap().id;
            recorded.location=world.players[0].body.location;
            if *name=="misinformation-harm" {recorded.reasons.push(Reason {reference:ReasonRef::Event(EventId(0)),weight:1});}
            recorded
        }).collect();
        let mut close_call=event(3,3,0,Some(EventId(2)));
        close_call.kind=content.chronicle_kinds.iter().find(|kind|kind.name=="near-death").unwrap().id;
        close_call.location=world.players[0].body.location;world.chronicle.push(close_call);world.time=SimTime(4);
        let lines=biography_with_scores(&world,&content,PlayerId(0),true,&[1000,1000,1000,1000]);
        assert_eq!(lines.len(),1);
        assert!(lines[0].contains("Nearly died"));assert!(lines[0].contains("misinformation"));
        assert!(lines[0].contains("#3, #2"));
        assert!(!lines[0].contains("[misinformation-harm]"));
        assert_eq!(query(&world,&content,&ChronicleFilter {kind:Some("misinformation-attribution-unknown"),..Default::default()}).len(),1);
        assert_eq!(causal_chain(&world,EventId(3)).iter().map(|recorded|recorded.id).collect::<Vec<_>>(),vec![EventId(0),EventId(2),EventId(3)]);
    }

}
