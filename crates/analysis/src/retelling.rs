//! Events whose wording turns on a fact the event does not hold but the record does.
//!
//! A kind's sentence is chosen by the event alone, so it cannot know who of a company was still
//! alive when the lord fell, whether a mourner was standing where the death happened, or that a
//! member "leaving" a band was a death. A reading that has the whole record can: it picks one of
//! the pack's templates by those facts and says nothing the record does not hold. A wording is
//! never chosen by an event's number: a sentence has several wordings only where the situations
//! differ, and the situation is read from the record.

use std::{borrow::Cow, cell::RefCell, collections::BTreeMap, rc::Rc};
use a2_base::ids::{EventId, GroupId, LocationId, PlayerId};
use a2_content::runtime::{ChronicleName, FactName, DEATHS_OUTSIDE_A_FIGHT};
use a2_sim::state::{ChronicleEvent, Life};
use a2_sim::World;

/// How close in time a mourner's grief has to be to the death, at the place of the death, for
/// the mourner to have been standing there.
const PRESENT_FOR_MINUTES: u32 = 60;

/// How many links of cause the search for what a claim rests on will follow, and how many events it will look at.
const CAUSE_DEPTH: usize = 8;
const CAUSE_BUDGET: usize = 96;

/// What a token of a retold template stands for, so that a surface which links the people and
/// places it names can fill the same template the plain reading does.
pub enum Named {
    People(Vec<PlayerId>),
    Place(LocationId),
    Band(GroupId),
    /// Words that name nothing a page links: a thing taken, a deed, a number of days.
    Words(String),
}

/// What a frozen chronicle says about its own past that a retelling would otherwise look for by reading
/// it from the start: whether an earlier death came before, and what two people had been to each
/// other before they wed. Reading the chronicle once for all of them turns each retelling from a read
/// of everything that came before it into a lookup.
pub struct Landmarks {
    first_death: Option<EventId>,
    /// Whether the chronicle is in strict (time, id) order with every event at the slot its ID names, which is
    /// what makes "the events before this one" the slots before its own.
    in_order: bool,
    /// For each wedding between two people: the dates they had kept and whoever of them had been widowed first.
    weddings: BTreeMap<EventId, WeddingPast>,
}

#[derive(Clone, Copy)]
struct WeddingPast {
    dates: usize,
    widowed: Option<PlayerId>,
}

impl Landmarks {
    pub fn of(world: &World) -> Self {
        let mut landmarks = Self { first_death: None, in_order: true, weddings: BTreeMap::new() };
        let mut previous = None;
        let mut dates: BTreeMap<(PlayerId, PlayerId), usize> = BTreeMap::new();
        // The first widowing each person was the survivor of, as the slot it was recorded at.
        let mut widowed: BTreeMap<PlayerId, usize> = BTreeMap::new();
        for (slot, event) in world.chronicle.held(..).enumerate() {
            if event.id.index() != slot || previous.is_some_and(|key| key >= (event.time, event.id)) { landmarks.in_order = false; }
            previous = Some((event.time, event.id));
            match world.content.runtime.chronicle_name(event.kind) {
                Some(ChronicleName::Death) if landmarks.first_death.is_none() => landmarks.first_death = Some(event.id),
                Some(ChronicleName::DateKept) => {
                    if let [first, second] = event.actors.as_slice() && first != second { *dates.entry((*first.min(second), *first.max(second))).or_default() += 1; }
                }
                Some(ChronicleName::Widowed) => {
                    if let Some(survivor) = event.actors.first() { widowed.entry(*survivor).or_insert(slot); }
                }
                Some(ChronicleName::Wedding) => {
                    if let [first, second] = event.actors.as_slice() && first != second {
                        let dates = dates.get(&(*first.min(second), *first.max(second))).copied().unwrap_or(0);
                        let widowed = match (widowed.get(first), widowed.get(second)) {
                            (Some(a), Some(b)) => Some(if a <= b { *first } else { *second }),
                            (Some(_), None) => Some(*first),
                            (None, Some(_)) => Some(*second),
                            (None, None) => None,
                        };
                        landmarks.weddings.insert(event.id, WeddingPast { dates, widowed });
                    }
                }
                _ => {}
            }
        }
        landmarks
    }
}

thread_local! {
    /// The landmarks of the one world a render on this thread is reading, and where that world is.
    static LANDMARKS: RefCell<Option<(*const World, Rc<Landmarks>)>> = const { RefCell::new(None) };
}

/// Runs `read` with the landmarks of `world` found once for every retelling of an event of `world` on this
/// thread. `world` stays borrowed for the whole run, so it cannot change under them; a retelling of any
/// other world, or on another thread, reads the chronicle itself and says the same.
pub fn with_landmarks<R>(world: &World, read: impl FnOnce() -> R) -> R {
    struct Restore(Option<(*const World, Rc<Landmarks>)>);
    impl Drop for Restore { fn drop(&mut self) { LANDMARKS.with(|slot| *slot.borrow_mut() = self.0.take()); } }
    let landmarks = crate::frozen::landmarks(world);
    let _restore = Restore(LANDMARKS.with(|slot| slot.borrow_mut().replace((std::ptr::from_ref(world), landmarks))));
    read()
}

fn landmarks_of(world: &World) -> Option<Rc<Landmarks>> {
    LANDMARKS.with(|slot| slot.borrow().as_ref().filter(|(known, _)| std::ptr::eq(*known, world)).map(|(_, landmarks)| landmarks.clone()))
}

/// The template an event's record calls for, with what each of its tokens names.
pub struct Retelling<'a> {
    /// A pack template, or several of its templates told one after the other.
    pub template: Cow<'a, str>,
    pub tokens: Vec<(&'static str, Named)>,
}

/// The template an event's record calls for, or `None` where the kind's own sentence is true of every event of it.
pub fn retelling<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    retelling_with(world, event, None)
}

pub(crate) type CanonicalView<'a> = RefCell<a2_model::chronicle::ChroniclePositionalView<'a>>;

fn retelling_with<'a>(world: &'a World, event: &ChronicleEvent, view: Option<&CanonicalView<'_>>) -> Option<Retelling<'a>> {
    match world.content.chronicle_kinds[event.kind.index()].name.as_str() {
        "boss-cleared" => cleared(world, event, view),
        "death" => death(world, event, view),
        "trap-sprung" => trap_sprung(world, event, view),
        "vista-found" => vista_found(world, event),
        "heir-named" => heir_named(world, event, view),
        "outing-broken" => outing_broken(world, event),
        "outing-kept" => outing_kept(world, event),
        "commitment-refused" => refused(world, event),
        "mercy" => mercy(world, event),
        "fortune" => fortune(world, event),
        "grief" => grief(world, event, view),
        "group-left" => departed_in_death(world, event),
        "guild-pact-made" => pact_made(world, event),
        "accused" => accused(world, event, view),
        "stole" => stole(world, event, view),
        "caught-stealing" => caught_stealing(world, event, view),
        "forgave-incident" => forgave_incident(world, event, view),
        "wedding" => wedding(world, event, view),
        "widowed" => widowed(world, event),
        "reconciled" => reconciled(world, event, view),
        "affair-accused" => told_to_a_spouse(world, event, "affair-accused-by-spouse"),
        "affair-confessed" => told_to_a_spouse(world, event, "affair-confessed-to-spouse"),
        "affair-denied" => told_to_a_spouse(world, event, "affair-denied-to-spouse"),
        "fidelity-breached" => fidelity_breached(world, event),
        "moment-echo" => echo(world, event),
        _ => None,
    }
}

/// The event told by the template its record calls for, as plain words.
pub fn retold(world: &World, event: &ChronicleEvent) -> Option<String> {
    retold_with(world, event, None)
}

pub(crate) fn retold_with(world: &World, event: &ChronicleEvent, view: Option<&CanonicalView<'_>>) -> Option<String> {
    let retelling = retelling_with(world, event, view)?;
    let mut text = retelling.template.to_string();
    for (token, named) in &retelling.tokens { text = text.replace(&format!("{{{token}}}"), &plain(world, named)); }
    Some(a2_base::prose::agree_articles(&text))
}

fn plain(world: &World, named: &Named) -> String {
    match named {
        Named::People(people) => names(world, people),
        Named::Place(place) => world.content.locations[place.index()].name.clone(),
        Named::Band(group) => world.groups[group.index()].title(&world.content.bands),
        Named::Words(words) => words.clone(),
    }
}

fn template<'a>(world: &'a World, name: &str) -> Option<Cow<'a, str>> {
    world.telling.template(name).map(|template| Cow::Borrowed(template.text.as_str()))
}

/// Several of the pack's templates told one after the other with a space between, or `None` if the pack lacks any.
fn told_together<'a>(world: &'a World, names: &[&str]) -> Option<Cow<'a, str>> {
    let mut text = String::new();
    for name in names {
        if !text.is_empty() { text.push(' '); }
        text.push_str(&world.telling.template(name)?.text);
    }
    Some(Cow::Owned(text))
}

fn names(world: &World, people: &[PlayerId]) -> String {
    if people.is_empty() { return String::new(); }
    World::people_listed(&people.iter().map(|id| world.player_name(*id)).collect::<Vec<_>>())
}

fn person(who: PlayerId) -> Named { Named::People(vec![who]) }

fn recorded<'a>(world: &'a World, id: EventId, view: Option<&CanonicalView<'_>>) -> Option<Cow<'a, ChronicleEvent>> {
    if let Some(view) = view { return view.borrow_mut().get(id.index()).filter(|event| event.id == id).cloned().map(Cow::Owned); }
    if let Some(event) = world.chronicle.get(id.index()) { return (event.id == id).then_some(Cow::Borrowed(event)); }
    let mut reader = world.chronicle.reader();
    reader.get(id.index()).filter(|event| event.id == id).cloned().map(Cow::Owned)
}

fn before(world: &World, reader: &mut a2_model::chronicle::ChronicleReader<'_>, event: &ChronicleEvent, view: Option<&CanonicalView<'_>>) -> usize {
    let (mut low, mut high) = (0, view.map_or_else(|| world.chronicle.len(), |view| view.borrow().len()));
    while low < high {
        let middle = low + (high - low) / 2;
        let known = read_event(reader, middle, view).expect("a chronicle holds every recorded position");
        if (known.time, known.id) < (event.time, event.id) { low = middle + 1; } else { high = middle; }
    }
    low
}

fn read_event<'a>(reader: &'a mut a2_model::chronicle::ChronicleReader<'_>, at: usize, view: Option<&CanonicalView<'_>>) -> Option<Cow<'a, ChronicleEvent>> {
    match view { Some(view) => view.borrow_mut().get(at).cloned().map(Cow::Owned), None => reader.get(at).map(Cow::Borrowed) }
}

fn kind_is(world: &World, event: &ChronicleEvent, name: ChronicleName) -> bool { world.content.runtime.chronicle_name(event.kind) == Some(name) }

/// Whether a player was dead before the event was recorded.
fn dead_before(world: &World, player: PlayerId, event: &ChronicleEvent) -> bool {
    match world.players[player.index()].life {
        Life::Alive => false,
        Life::Dead { at, event: death } => (at, death) < (event.time, event.id),
    }
}

/// How long before a boss's fall its fight can have begun; a fight's record is searched back no further.
const FIGHT_WITHIN_MINUTES: u32 = 12 * 60;

/// What the record holds of the fight a boss fell in, beyond the roster of those who went in.
struct Fight {
    /// Who struck the last blow, where the record has it.
    striker: Option<PlayerId>,
    /// Those who ran from the fight or broke from it, in the order the record names them.
    ran: Vec<PlayerId>,
}

/// The fight a boss fell in: back from its fall to the door being stepped through, at the boss's place.
fn the_fight(world: &World, cleared: &ChronicleEvent, view: Option<&CanonicalView<'_>>) -> Fight {
    // A combatant of a fight is numbered after the monsters, bosses next.
    let opponent = cleared.value + i32::try_from(world.content.monsters.len()).expect("monsters fit");
    let mut reader = world.chronicle.reader();
    let before = before(world, &mut reader, cleared, view);
    let mut fight = Fight { striker: None, ran: Vec::new() };
    for at in (0..before).rev() {
        let earlier = read_event(&mut reader, at, view).expect("a chronicle holds every recorded position");
        if cleared.time.0.saturating_sub(earlier.time.0) > FIGHT_WITHIN_MINUTES { break; }
        if earlier.location != cleared.location { continue; }
        let runner = match world.content.runtime.chronicle_name(earlier.kind) {
            Some(ChronicleName::BossAttempt) if earlier.value == cleared.value => break,
            Some(ChronicleName::LastAttack) if earlier.value == cleared.value => { fight.striker = fight.striker.or_else(|| earlier.actors.first().copied()); None }
            // The deserter is the second person the event names; the first is who was left.
            Some(ChronicleName::Abandoned) if earlier.value == opponent => earlier.actors.get(1),
            Some(ChronicleName::Flight) if earlier.value == opponent => earlier.actors.first(),
            _ => None,
        };
        if let Some(runner) = runner && !fight.ran.contains(runner) { fight.ran.push(*runner); }
    }
    fight
}

/// A boss fell to a company that may have lost some of its own on the way, and some who ran. It is told for who struck the
/// last blow, who stood at the end, who fell and who ran: the leader of the march is not always the one on their feet, and a
/// company is two or more.
fn cleared<'a>(world: &'a World, event: &ChronicleEvent, view: Option<&CanonicalView<'_>>) -> Option<Retelling<'a>> {
    let leader = *event.actors.first()?;
    let fight = the_fight(world, event, view);
    let (fallen, rest): (Vec<PlayerId>, Vec<PlayerId>) = event.actors.iter().copied().partition(|player| dead_before(world, *player, event));
    let (ran, standing): (Vec<PlayerId>, Vec<PlayerId>) = rest.into_iter().partition(|player| fight.ran.contains(player));
    let leader_stood = standing.contains(&leader);
    // Everyone else on their feet: not the leader, whom the sentence names first, nor the one who struck the blow.
    let others: Vec<PlayerId> = standing.iter().copied().filter(|player| *player != leader && Some(*player) != fight.striker).collect();
    let others_fallen: Vec<PlayerId> = fallen.iter().copied().filter(|player| *player != leader).collect();
    let others_ran: Vec<PlayerId> = ran.iter().copied().filter(|player| *player != leader).collect();
    let went_in_alone = event.actors.len() == 1;
    let main = match (fight.striker.filter(|striker| *striker != leader), leader_stood, others.len()) {
        (Some(_), true, 0) => "boss-cleared-struck",
        (Some(_), true, _) => "boss-cleared-struck-with",
        (Some(_), false, 0) => "boss-cleared-struck-lone",
        (Some(_), false, _) => "boss-cleared-struck-lone-with",
        (None, true, _) if went_in_alone => "boss-cleared-alone",
        (None, true, 0) => "boss-cleared-last",
        (None, true, 1) => "boss-cleared-pair",
        (None, true, _) => "boss-cleared-led",
        (None, false, 0) => "boss-cleared-fell",
        (None, false, _) => "boss-cleared-fell-to",
    };
    // What befell those who did not stand at the end, one sentence for the dead and one for those who ran.
    let fell = match (fallen.contains(&leader), others_fallen.is_empty()) {
        (true, true) => Some("boss-cleared-after-fallen-led"),
        (true, false) => Some("boss-cleared-after-fallen-led-and"),
        (false, false) => Some("boss-cleared-after-fallen"),
        (false, true) => None,
    };
    let fled = match (ran.contains(&leader), others_ran.is_empty()) {
        (true, true) => Some("boss-cleared-after-ran-led"),
        (true, false) => Some("boss-cleared-after-ran-led-and"),
        (false, false) => Some("boss-cleared-after-ran"),
        (false, true) => None,
    };
    let names: Vec<&str> = std::iter::once(main).chain(fell).chain(fled).collect();
    let boss = usize::try_from(event.value).ok().and_then(|boss| world.content.bosses.get(boss)).map_or_else(|| "the boss".to_owned(), |boss| boss.name.clone());
    // The striker is named only where the template names them; the leader stands in where the record has no striker.
    Some(Retelling { template: told_together(world, &names)?, tokens: vec![
        ("leader", person(leader)), ("striker", person(fight.striker.unwrap_or(leader))), ("boss", Named::Words(boss)), ("loc", Named::Place(event.location)),
        ("companions", Named::People(others)), ("fallen", Named::People(others_fallen)), ("ran", Named::People(others_ran)),
    ] })
}

/// A name said inside a sentence: "The Rim" is "the Rim" there.
pub(crate) fn inline_name(name: &str) -> String {
    match name.strip_prefix("The ") { Some(rest) => format!("the {rest}"), None => name.to_owned() }
}

/// A death is told for how it came: a creature, a boss, a person's blow, or one of the ways to die outside a fight. The first death
/// of a world is the kind's own sentence, which says there is no coming back; saying it at every death would make it a refrain.
fn death<'a>(world: &'a World, event: &ChronicleEvent, view: Option<&CanonicalView<'_>>) -> Option<Retelling<'a>> {
    let [who] = event.actors.as_slice() else { return None; };
    let first = match if view.is_some() { None } else { landmarks_of(world) } {
        Some(landmarks) => landmarks.first_death,
        None => if let Some(view) = view { (0..{ view.borrow().len() }).find_map(|at| { let event = view.borrow_mut().get(at)?.clone(); kind_is(world, &event, ChronicleName::Death).then_some(event.id) }) } else { world.chronicle.held(..).find(|known| kind_is(world, known, ChronicleName::Death)).map(|first| first.id) },
    };
    if first.is_none_or(|first| first == event.id) { return None; }
    let (monsters, bosses) = (world.content.monsters.len(), world.content.bosses.len());
    let at = usize::try_from(event.value).ok()?;
    let name = if at < monsters { "death-by-creature" }
        else if at < monsters + bosses { "death-by-boss" }
        else if at < monsters + bosses + DEATHS_OUTSIDE_A_FIGHT.len() { "death-outside-a-fight" }
        else { "death-by-person" };
    let cause = world.domain_words(a2_content::ChronicleDomain::DeathCause, event.value)?;
    Some(Retelling { template: template(world, name)?, tokens: vec![("who", person(*who)), ("loc", Named::Place(event.location)), ("cause", Named::Words(cause))] })
}

/// The share of a person's hit points, in thousandths, up to which a trap only grazes them.
const GRAZE_PERMILLE: u16 = 50;

/// A trap that went off is told for what it did to the one it caught: it killed them, or it left them unhurt, grazed or hurt, by
/// what that kind of trap takes. Where the death it caused is on record, the death is the outcome.
fn trap_sprung<'a>(world: &'a World, event: &ChronicleEvent, view: Option<&CanonicalView<'_>>) -> Option<Retelling<'a>> {
    use a2_protocol::ReasonRef;
    let [victim] = event.actors.as_slice() else { return None; };
    // The way to die that a trap is, numbered after every creature and boss.
    let by_a_trap = world.content.monsters.len() + world.content.bosses.len() + DEATHS_OUTSIDE_A_FIGHT.iter().position(|way| *way == "a trap")?;
    let killed = match world.players[victim.index()].life {
        Life::Dead { event: death, .. } => recorded(world, death, view).is_some_and(|death| usize::try_from(death.value) == Ok(by_a_trap) && death.reasons.iter().any(|reason| reason.reference == ReasonRef::Event(event.id))),
        Life::Alive => false,
    };
    let trap = world.content.traps.get(usize::try_from(event.value).ok()?)?;
    let name = if killed { "trap-sprung-killed" } else {
        match world.content.trap_kind(trap.kind)?.harm {
            0 => "trap-sprung-unhurt",
            1..=GRAZE_PERMILLE => "trap-sprung-grazed",
            _ => "trap-sprung-hurt",
        }
    };
    // The trap is named by its kind, as the kind's own sentence names it.
    let words = world.content.trap_kind(trap.kind)?.title.to_lowercase();
    Some(Retelling { template: template(world, name)?, tokens: vec![("victim", person(*victim)), ("trap", Named::Words(words)), ("loc", Named::Place(event.location))] })
}

/// A view found is told by its name where the place has just one.
fn vista_found<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    let [finder] = event.actors.as_slice() else { return None; };
    let mut here = world.content.vistas.iter().filter(|vista| vista.location == event.location);
    let (vista, None) = (here.next()?, here.next()) else { return None; };
    Some(Retelling { template: template(world, "vista-found-named")?, tokens: vec![("finder", person(*finder)), ("vista", Named::Words(inline_name(&vista.name))), ("loc", Named::Place(event.location))] })
}

/// Where someone lived when the event happened, if the record says: the home they took or moved into last, unless they have left
/// or been put out of one since.
fn home_of(world: &World, who: PlayerId, event: &ChronicleEvent, view: Option<&CanonicalView<'_>>) -> Option<String> {
    let mut reader = world.chronicle.reader();
    let before = before(world, &mut reader, event, view);
    for at in (0..before).rev() {
        let earlier = read_event(&mut reader, at, view).expect("a chronicle holds every recorded position");
        if earlier.actors.first() != Some(&who) { continue; }
        match world.content.runtime.chronicle_name(earlier.kind) {
            Some(ChronicleName::HomeTaken | ChronicleName::HouseholdFormed) => return world.content.dwellings.get(usize::try_from(earlier.value).ok()?).map(|home| home.name.clone()),
            Some(ChronicleName::HouseholdSplit | ChronicleName::Evicted) => return None,
            _ => {}
        }
    }
    None
}

/// An heir named is told with the place the owner left them, where the record puts the owner in one.
fn heir_named<'a>(world: &'a World, event: &ChronicleEvent, view: Option<&CanonicalView<'_>>) -> Option<Retelling<'a>> {
    let [owner, heir] = event.actors.as_slice() else { return None; };
    // The home the naming recorded is the owner's; a naming recorded without one is told for the place the record puts the owner.
    let recorded_home = event.second.and_then(|home| usize::try_from(home).ok()).and_then(|home| world.content.dwellings.get(home)).map(|home| home.name.clone());
    let home = inline_name(&recorded_home.or_else(|| home_of(world, *owner, event, view))?);
    Some(Retelling { template: template(world, "heir-named-at")?, tokens: vec![("owner", person(*owner)), ("heir", person(*heir)), ("dwelling", Named::Words(home))] })
}

/// What a pastime is called inside a sentence.
fn pastime_words(world: &World, value: i32) -> Option<String> {
    Some(world.content.pastimes.get(usize::try_from(value).ok()?)?.title.to_lowercase())
}

/// A plan that came to nothing is told as a promise unkept, and by whom it left waiting.
fn outing_broken<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    let (absentee, waiter) = (event.actors.first()?, event.actors.get(1));
    let pastime = Named::Words(pastime_words(world, event.value)?);
    match waiter {
        Some(waiter) => Some(Retelling { template: template(world, "outing-broken-waited")?, tokens: vec![("absentee", person(*absentee)), ("waiter", person(*waiter)), ("loc", Named::Place(event.location)), ("pastime", pastime)] }),
        None => Some(Retelling { template: template(world, "outing-broken-unmet")?, tokens: vec![("absentee", person(*absentee)), ("loc", Named::Place(event.location)), ("pastime", pastime)] }),
    }
}

/// A plan kept is told by what the two met for.
fn outing_kept<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    let [organizer, guest] = event.actors.as_slice() else { return None; };
    let pastime = Named::Words(pastime_words(world, event.value)?);
    Some(Retelling { template: template(world, "outing-kept-met")?, tokens: vec![("organizer", person(*organizer)), ("guest", person(*guest)), ("loc", Named::Place(event.location)), ("pastime", pastime)] })
}

/// A refusal is told for who was refused: a friend or a spouse, or otherwise the kind's own sentence.
fn refused<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    let [refuser, proposer] = event.actors.as_slice() else { return None; };
    let name = match tie_to(world, *refuser, *proposer) { Tie::Spouse => "commitment-refused-spouse", Tie::Friend => "commitment-refused-friend", Tie::Other => return None };
    let promise = Named::Words(world.promise_words(event.commitment?));
    Some(Retelling { template: template(world, name)?, tokens: vec![("refuser", person(*refuser)), ("proposer", person(*proposer)), ("promise", promise)] })
}

/// Mercy is told for who was spared: a friend or a spouse, or otherwise the kind's own sentence.
fn mercy<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    let [spared, merciful] = event.actors.as_slice() else { return None; };
    let name = match tie_to(world, *merciful, *spared) { Tie::Spouse => "mercy-spouse", Tie::Friend => "mercy-friend", Tie::Other => return None };
    Some(Retelling { template: template(world, name)?, tokens: vec![("spared", person(*spared)), ("merciful", person(*merciful)), ("loc", Named::Place(event.location))] })
}

/// A turn of fortune is told as good luck or bad, as the turn itself was.
fn fortune<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    let [who] = event.actors.as_slice() else { return None; };
    let good = world.content.fortunes.get(usize::try_from(event.value).ok()?)?.good;
    let turn = world.domain_words(a2_content::ChronicleDomain::Fortune, event.value)?;
    Some(Retelling { template: template(world, if good { "fortune-good" } else { "fortune-bad" })?, tokens: vec![("who", person(*who)), ("loc", Named::Place(event.location)), ("turn", Named::Words(turn))] })
}

/// What a mourner was to the dead: a spouse they had married, a friend, or neither.
enum Tie { Spouse, Friend, Other }

fn tie_to(world: &World, mourner: PlayerId, deceased: PlayerId) -> Tie {
    let married = world.marriages.iter().any(|bond| (bond.first_spouse == mourner && bond.second_spouse == deceased) || (bond.first_spouse == deceased && bond.second_spouse == mourner));
    if married { Tie::Spouse }
    else if world.players[mourner.index()].relations.iter().any(|edge| edge.to == deceased && edge.friend) { Tie::Friend }
    else { Tie::Other }
}

/// Grief is told for what the mourner was to the dead and where they were. At the place of the death, within the hour of it, a
/// mourner stood over the dead; anywhere else or later a mourner heard. A friend or a spouse is told as one.
fn grief<'a>(world: &'a World, event: &ChronicleEvent, view: Option<&CanonicalView<'_>>) -> Option<Retelling<'a>> {
    let [mourner, deceased] = event.actors.as_slice() else { return None; };
    let Life::Dead { event: death, .. } = world.players[deceased.index()].life else { return None; };
    let death = recorded(world, death, view)?;
    let present = death.location == event.location && event.time.0.abs_diff(death.time.0) <= PRESENT_FOR_MINUTES;
    let name = match (present, tie_to(world, *mourner, *deceased)) {
        (true, Tie::Spouse) => "grief-present-spouse",
        (true, Tie::Friend) => "grief-present-friend",
        (true, Tie::Other) => "grief-present",
        (false, Tie::Spouse) => "grief-far-spouse",
        (false, Tie::Friend) => "grief-far-friend",
        (false, Tie::Other) => return None,
    };
    Some(Retelling { template: template(world, name)?, tokens: vec![("mourner", person(*mourner)), ("deceased", person(*deceased))] })
}

/// A pact is between two companies. The record holds the one it was made for and, as its detail, the other; the kind's own sentence has
/// no way to name a company from a number, so a reading with the record says both.
fn pact_made<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    let member = event.actors.first()?;
    let group = |raw: i32| u32::try_from(raw).ok().filter(|group| (*group as usize) < world.groups.len()).map(GroupId);
    let (company, other_company) = (group(event.value)?, group(event.second?)?);
    let mut tokens = vec![("member", person(*member)), ("company", Named::Band(company)), ("detail", Named::Band(other_company))];
    match event.actors.get(1) {
        Some(other) => { tokens.push(("other", person(*other))); Some(Retelling { template: template(world, "guild-pact-between")?, tokens }) }
        None => Some(Retelling { template: template(world, "guild-pact-between-alone")?, tokens }),
    }
}

/// A band's member who died is not told as one who left it.
fn departed_in_death<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    let death = a2_protocol::GroupLeaveReason::ALL.iter().position(|reason| *reason == a2_protocol::GroupLeaveReason::Death)?;
    if event.second != Some(i32::try_from(death).expect("a departure code fits")) { return None; }
    let member = event.actors.first()?;
    let company = u32::try_from(event.value).ok().filter(|group| (*group as usize) < world.groups.len())?;
    Some(Retelling { template: template(world, "group-left-death")?, tokens: vec![("member", person(*member)), ("company", Named::Band(GroupId(company)))] })
}

/// The theft an accusation of theft or robbery rests on, found by following what the accuser's knowledge was learned from.
fn theft_behind(world: &World, accusation: &ChronicleEvent, thief: PlayerId, view: Option<&CanonicalView<'_>>) -> Option<ChronicleEvent> {
    use a2_protocol::ReasonRef;
    let mut pending: Vec<(EventId, usize)> = accusation.reasons.iter().filter_map(|reason| match reason.reference { ReasonRef::Event(id) => Some((id, 1)), _ => None }).collect();
    let mut looked = Vec::new();
    let mut reader = world.chronicle.reader();
    while let Some((id, depth)) = pending.pop() {
        if looked.contains(&id) || looked.len() >= CAUSE_BUDGET { continue; }
        looked.push(id);
        let Some(cause) = read_event(&mut reader, id.index(), view).filter(|cause| cause.id == id) else { continue; };
        if (kind_is(world, &cause, ChronicleName::Stole) || kind_is(world, &cause, ChronicleName::Robbed)) && cause.actors.first() == Some(&thief) { return Some(cause.into_owned()); }
        if depth < CAUSE_DEPTH {
            pending.extend(cause.reasons.iter().filter_map(|reason| match reason.reference { ReasonRef::Event(id) => Some((id, depth + 1)), _ => None }));
        }
    }
    None
}

/// What a theft took, said as the sentence would say it: the col, the thing, or both.
fn goods_taken(world: &World, theft: &ChronicleEvent) -> String {
    let mut goods = Vec::new();
    if theft.value > 0 { goods.push(format!("{} col", theft.value)); }
    if let Some(item) = theft.item.and_then(|item| world.items.get(item.index())) { goods.push(format!("a {}", world.content.items[item.kind.index()].name)); }
    let goods = match goods.as_slice() { [] => "goods".to_owned(), [one] => one.clone(), [first, second] => format!("{first} and {second}"), many => many.join(", ") };
    a2_base::prose::agree_articles(&goods)
}

/// An accusation of a deed is told for what it accused them of: where the record leads back to the theft or the robbery, who was
/// robbed and of what; otherwise the deed, in the words the pack gives it.
fn accused<'a>(world: &'a World, event: &ChronicleEvent, view: Option<&CanonicalView<'_>>) -> Option<Retelling<'a>> {
    let [accuser, accused] = event.actors.as_slice() else { return None; };
    let fact = event.fact?;
    if world.content.runtime.fact(FactName::Deed) != Some(fact.kind) { return None; }
    let tokens = |extra: Vec<(&'static str, Named)>| {
        let mut tokens = vec![("accuser", person(*accuser)), ("accused", person(*accused)), ("loc", Named::Place(event.location))];
        tokens.extend(extra);
        tokens
    };
    if let Some(theft) = theft_behind(world, event, *accused, view) {
        let goods = Named::Words(goods_taken(world, &theft));
        let robbery = kind_is(world, &theft, ChronicleName::Robbed);
        // Who was robbed is the accuser themselves, or someone else, or nobody the record names.
        let name = match (robbery, theft.actors.get(1)) {
            (false, Some(victim)) if victim == accuser => "accused-theft-own",
            (false, Some(_)) => "accused-theft",
            (false, None) => "accused-theft-unowned",
            (true, Some(victim)) if victim == accuser => "accused-robbery-own",
            (true, Some(_)) => "accused-robbery",
            (true, None) => return None,
        };
        let victim = theft.actors.get(1).map_or_else(Vec::new, |victim| vec![*victim]);
        return Some(Retelling { template: template(world, name)?, tokens: tokens(vec![("goods", goods), ("victim", Named::People(victim))]) });
    }
    let deed = world.domain_words(a2_content::ChronicleDomain::Deed, i32::try_from(fact.b).ok()?)?;
    Some(Retelling { template: template(world, "accused-deed")?, tokens: tokens(vec![("deed", Named::Words(deed))]) })
}

/// A theft is told for a victim the thief had taken from before; any other is the kind's own sentence.
fn stole<'a>(world: &'a World, event: &ChronicleEvent, view: Option<&CanonicalView<'_>>) -> Option<Retelling<'a>> {
    let [thief, victim] = event.actors.as_slice() else { return None; };
    let mut reader = world.chronicle.reader();
    let before = before(world, &mut reader, event, view);
    drop(reader);
    let from_victim_before = if let Some(view) = view { (0..before).any(|at| { let known = view.borrow_mut().get(at).expect("a chronicle holds every recorded position").clone(); kind_is(world, &known, ChronicleName::Stole) && known.actors.first() == Some(thief) && known.actors.get(1) == Some(victim) }) } else { world.chronicle.held(..before).any(|known| kind_is(world, &known, ChronicleName::Stole) && known.actors.first() == Some(thief) && known.actors.get(1) == Some(victim)) };
    if !from_victim_before { return None; }
    Some(Retelling { template: template(world, "stole-again")?, tokens: vec![("thief", person(*thief)), ("victim", person(*victim)), ("goods", Named::Words(goods_taken(world, event))), ("loc", Named::Place(event.location))] })
}

/// A thief seen with the goods is told for the theft the record leads back to: what was taken and from whom, and whether the one who
/// saw is the one it was taken from.
fn caught_stealing<'a>(world: &'a World, event: &ChronicleEvent, view: Option<&CanonicalView<'_>>) -> Option<Retelling<'a>> {
    let [witness, thief] = event.actors.as_slice() else { return None; };
    let theft = theft_behind(world, event, *thief, view)?;
    let victim = theft.actors.get(1).copied();
    let name = match victim {
        Some(victim) if victim == *witness => "caught-stealing-own",
        Some(_) => "caught-stealing-taken",
        None => "caught-stealing-unowned",
    };
    let mut tokens = vec![("witness", person(*witness)), ("thief", person(*thief)), ("goods", Named::Words(goods_taken(world, &theft))), ("loc", Named::Place(event.location))];
    tokens.extend(victim.map(|victim| ("victim", person(victim))));
    Some(Retelling { template: template(world, name)?, tokens })
}

/// A private forgiveness is told for the accusation of an affair it settled: the forgiver's own, against the person forgiven.
fn forgave_incident<'a>(world: &'a World, event: &ChronicleEvent, view: Option<&CanonicalView<'_>>) -> Option<Retelling<'a>> {
    let [forgiver, accused] = event.actors.as_slice() else { return None; };
    let mut reader = world.chronicle.reader();
    let before = before(world, &mut reader, event, view);
    let accusation = (0..before).rev().find_map(|at| {
        let known = read_event(&mut reader, at, view).expect("a chronicle holds every recorded position");
        (kind_is(world, &known, ChronicleName::AffairAccused) && known.actors.first() == Some(forgiver) && known.actors.get(1) == Some(accused)).then(|| known.into_owned())
    })?;
    let lover = *accusation.actors.get(2)?;
    Some(Retelling { template: template(world, "forgave-incident-affair")?, tokens: vec![("forgiver", person(*forgiver)), ("accused", person(*accused)), ("lover", person(lover))] })
}

/// A wedding is told for what the record knows of the two before it: a spouse already lost, or dates already kept together.
fn wedding<'a>(world: &'a World, event: &ChronicleEvent, view: Option<&CanonicalView<'_>>) -> Option<Retelling<'a>> {
    let [first, second] = event.actors.as_slice() else { return None; };
    let known_past = (if view.is_some() { None } else { landmarks_of(world) }).filter(|landmarks| landmarks.in_order && recorded(world, event.id, view).is_some_and(|slot| slot.time == event.time && slot.actors == event.actors)).and_then(|landmarks| landmarks.weddings.get(&event.id).copied());
    let WeddingPast { dates, widowed } = match known_past {
        Some(past) => past,
        None => {
            let before: Box<dyn Iterator<Item = Cow<'_, ChronicleEvent>> + '_> = if let Some(view) = view { Box::new((0..{ view.borrow().len() }).map(|at| Cow::Owned(view.borrow_mut().get(at).expect("a chronicle holds every recorded position").clone()))) } else { Box::new(world.chronicle.held(..)) };
            let before = before.take_while(|known| (known.time, known.id) < (event.time, event.id));
            let (mut dates, mut widowed) = (0usize, None);
            for known in before {
                if kind_is(world, &known, ChronicleName::DateKept) && known.actors.len() == 2 && known.actors.contains(first) && known.actors.contains(second) { dates += 1; }
                if kind_is(world, &known, ChronicleName::Widowed) && widowed.is_none() {
                    widowed = known.actors.first().copied().filter(|survivor| survivor == first || survivor == second);
                }
            }
            WeddingPast { dates, widowed }
        }
    };
    let tokens = |extra: Vec<(&'static str, Named)>| {
        let mut tokens = vec![("first_spouse", person(*first)), ("second_spouse", person(*second)), ("loc", Named::Place(event.location))];
        tokens.extend(extra);
        tokens
    };
    if let Some(survivor) = widowed {
        let other = if survivor == *first { *second } else { *first };
        return Some(Retelling { template: template(world, "wedding-after-loss")?, tokens: tokens(vec![("survivor", person(survivor)), ("other", person(other))]) });
    }
    match dates {
        0 => None,
        1 => Some(Retelling { template: template(world, "wedding-after-a-date")?, tokens: tokens(Vec::new()) }),
        many => Some(Retelling { template: template(world, "wedding-after-dates")?, tokens: tokens(vec![("dates", Named::Words(many.to_string()))]) }),
    }
}

/// A widowing is told for how long the marriage had lasted when it ended.
fn widowed<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    const BRIEF_DAYS: u32 = 14;
    let [survivor, deceased] = event.actors.as_slice() else { return None; };
    let bond = world.marriages.get(usize::try_from(event.value).ok()?)?;
    let days = event.time.day().checked_sub(bond.began.day())?;
    let name = match days { 0 => "widowed-same-day", 1 => "widowed-next-day", 2..=BRIEF_DAYS => "widowed-brief", _ => "widowed-long" };
    Some(Retelling { template: template(world, name)?, tokens: vec![("survivor", person(*survivor)), ("deceased", person(*deceased)), ("days", Named::Words(days.to_string()))] })
}

/// A reconciliation is told for what it settled, where the record holds the accusation the talk was arranged about.
fn reconciled<'a>(world: &'a World, event: &ChronicleEvent, view: Option<&CanonicalView<'_>>) -> Option<Retelling<'a>> {
    let [forgiver, spouse] = event.actors.as_slice() else { return None; };
    let promise = world.standing.commitments.get(event.commitment?.index())?;
    let a2_protocol::Proposal::Reconcile { incident, .. } = &promise.proposal else { return None; };
    let accusation = recorded(world, *incident, view).filter(|known| kind_is(world, &known, ChronicleName::AffairAccused))?;
    let [accuser, _, lover] = accusation.actors.as_slice() else { return None; };
    Some(Retelling { template: template(world, "reconciled-over-accusation")?, tokens: vec![("forgiver", person(*forgiver)), ("spouse", person(*spouse)), ("loc", Named::Place(event.location)), ("accuser", person(*accuser)), ("lover", person(*lover))] })
}

/// Whether two people were married to each other when the event happened: the marriage had begun and had not yet ended.
fn married_when(world: &World, first: PlayerId, second: PlayerId, event: &ChronicleEvent) -> bool {
    world.marriages.iter().any(|bond| {
        let pair = (bond.first_spouse == first && bond.second_spouse == second) || (bond.first_spouse == second && bond.second_spouse == first);
        pair && bond.began <= event.time && bond.ended.is_none_or(|(ended, _)| event.time < ended)
    })
}

/// What is said of an affair to the one it wrongs, or by them, is a spoken word between spouses; said between anyone else it is the
/// kind's own account. The speaker is the first person the event names, the one spoken to is the second, and the lover is the third.
fn told_to_a_spouse<'a>(world: &'a World, event: &ChronicleEvent, name: &str) -> Option<Retelling<'a>> {
    let [speaker, spoken_to, lover] = event.actors.as_slice() else { return None; };
    // An accusation is made to the accused; a confession and a denial are made to the one wronged, who is the speaker's spouse.
    if !married_when(world, *speaker, *spoken_to, event) { return None; }
    let (first, second) = if name == "affair-accused-by-spouse" { ("accuser", "accused") } else if name == "affair-confessed-to-spouse" { ("confessor", "listener") } else { ("denier", "listener") };
    Some(Retelling { template: template(world, name)?, tokens: vec![(first, person(*speaker)), (second, person(*spoken_to)), ("lover", person(*lover))] })
}

/// A breach of faith is told as the wrong it did the spouse, where the marriage is on record.
fn fidelity_breached<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    let [unfaithful, lover] = event.actors.as_slice() else { return None; };
    let bond = world.marriages.get(usize::try_from(event.value).ok()?)?;
    let spouse = bond.other(*unfaithful)?;
    Some(Retelling { template: template(world, "fidelity-breached-spouse")?, tokens: vec![("unfaithful", person(*unfaithful)), ("spouse", person(spouse)), ("lover", person(*lover))] })
}

/// Another visit to a small wonder is told for who had found it first.
fn echo<'a>(world: &'a World, event: &ChronicleEvent) -> Option<Retelling<'a>> {
    let [finder] = event.actors.as_slice() else { return None; };
    let moment = world.content.moments.get(usize::try_from(event.value).ok()?)?;
    let first = world.moments.get(moment.id.index())?.first_finder?;
    let tokens = |extra: Vec<(&'static str, Named)>| {
        let mut tokens = vec![("finder", person(*finder)), ("title", Named::Words(moment.title.clone())), ("loc", Named::Place(event.location))];
        tokens.extend(extra);
        tokens
    };
    if first == *finder { Some(Retelling { template: template(world, "moment-echo-again")?, tokens: tokens(Vec::new()) }) }
    else { Some(Retelling { template: template(world, "moment-echo-after")?, tokens: tokens(vec![("first", person(first))]) }) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::{EventId, LocationId};
    use a2_base::SimTime;
    use a2_content::Content;

    fn fixture() -> (Content, World) {
        let mut content = a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count = 8;
        let mut world = crate::test_run::told_world(&content, &a2_battle::BattlePack::default(), 1);
        world.chronicle.clear();
        (content, world)
    }

    fn recorded(content: &Content, id: u32, minute: u32, kind: &str, actors: &[u32], value: i32, second: Option<i32>) -> ChronicleEvent {
        ChronicleEvent {
            id: EventId(id), time: SimTime(minute), kind: content.chronicle_kinds.iter().find(|definition| definition.name == kind).unwrap().id,
            actors: actors.iter().copied().map(PlayerId).collect(), location: LocationId(0), reasons: vec![], item: None, commitment: None, value, expedition: None, fact: None, second,
        }
    }

    fn died(world: &mut World, player: u32, event: &ChronicleEvent) {
        world.players[player as usize].life = Life::Dead { at: event.time, event: event.id };
    }

    #[test]
    fn sealed_history_preserves_retellings_and_sentences() {
        use a2_protocol::{Reason, ReasonRef};
        let (content, mut whole) = fixture();
        let cause = |id| Reason { reference: ReasonRef::Event(EventId(id)), weight: 1000 };
        let deed = content.runtime.fact(FactName::Deed).unwrap();
        let thief = content.deeds.iter().find(|deed| deed.name == "thief").unwrap().id;
        let mut events = vec![
            recorded(&content, 0, 10, "stole", &[3, 1], 20, None),
            recorded(&content, 1, 20, "fact-learned", &[2], 0, None),
            recorded(&content, 2, 30, "stole", &[3, 1], 30, None),
            recorded(&content, 3, 40, "caught-stealing", &[2, 3], 0, None),
            recorded(&content, 4, 50, "accused", &[2, 3], 600, None),
            recorded(&content, 5, 60, "duel-lost", &[0, 1], 0, None),
            recorded(&content, 6, 70, "bleeding-stopped", &[0], 80, None),
            recorded(&content, 7, 80, "date-kept", &[0, 1], 0, None),
            recorded(&content, 8, 90, "wedding", &[0, 1], 0, None),
            recorded(&content, 9, 100, "death", &[4], 0, None),
            recorded(&content, 10, 110, "grief", &[0, 4], 30, None),
            recorded(&content, 11, 120, "death", &[5], 0, None),
            recorded(&content, 12, 130, "home-taken", &[1], 0, None),
            recorded(&content, 13, 140, "heir-named", &[1, 2], 0, None),
            recorded(&content, 14, 150, "affair-accused", &[2, 3, 4], 0, None),
            recorded(&content, 15, 160, "forgave-incident", &[2, 3], 0, None),
            recorded(&content, 16, 170, "boss-attempt", &[0, 1, 2], 0, None),
            recorded(&content, 17, 180, "last-attack", &[1], 0, None),
            recorded(&content, 18, 190, "flight", &[2], i32::try_from(content.monsters.len()).unwrap(), None),
            recorded(&content, 19, 200, "boss-cleared", &[0, 1, 2], 0, None),
            recorded(&content, 20, 210, "trap-sprung", &[6], 0, None),
            recorded(&content, 21, 220, "death", &[6], i32::try_from(content.monsters.len() + content.bosses.len() + DEATHS_OUTSIDE_A_FIGHT.iter().position(|way| *way == "a trap").unwrap()).unwrap(), None),
            recorded(&content, 22, 230, "intention-change", &[0], 1, Some(0)),
        ];
        events[1].reasons.push(cause(0));
        events[3].reasons.push(cause(1));
        events[4].reasons.push(cause(1));
        events[4].fact = Some(a2_sim::state::FactKey { kind: deed, a: 3, b: u32::from(thief.0) });
        events[6].reasons.push(cause(5));
        events[21].reasons.push(cause(20));
        events[22].reasons.push(cause(2));
        died(&mut whole, 4, &events[9]);
        died(&mut whole, 6, &events[21]);
        whole.chronicle = events.clone().into();
        let expected: Vec<_> = events.iter().map(|event| (retold(&whole, event), crate::history::sentence(&whole, event, &event.reasons))).collect();
        assert!(expected[2].0.as_ref().unwrap().contains("again"));
        assert!(expected[3].0.as_ref().unwrap().contains("20 col"));
        assert!(expected[4].0.as_ref().unwrap().contains("20 col"));
        assert!(expected[6].1.contains("clash"));
        assert!(expected[8].0.is_some() && expected[10].0.is_some() && expected[11].0.is_some() && expected[13].0.is_some() && expected[15].0.is_some());
        assert!(expected[19].0.as_ref().unwrap().contains(whole.player_name(PlayerId(1))));
        assert!(expected[20].0.as_ref().unwrap().contains("was killed by it"));
        assert!(expected[22].1.contains("again"));
        let mut sealed = whole.clone();
        sealed.chronicle.seal(3, |_| false);
        sealed.chronicle.seal(7, |_| false);
        sealed.chronicle.seal(12, |_| false);
        sealed.chronicle.seal(16, |_| false);
        sealed.chronicle.seal(20, |_| false);
        sealed.chronicle.seal(23, |_| false);
        assert_eq!(sealed.chronicle.resident(), 0);
        let mut reader = sealed.chronicle.reader();
        assert!(matches!(read_event(&mut reader, 0, None), Some(Cow::Borrowed(_))));
        drop(reader);
        let actual: Vec<_> = sealed.chronicle.held(..).map(|event| (retold(&sealed, &event), crate::history::sentence(&sealed, &event, &event.reasons))).collect();
        assert_eq!(actual, expected);
        let with_landmarks = with_landmarks(&sealed, || sealed.chronicle.held(..).map(|event| retold(&sealed, &event)).collect::<Vec<_>>());
        assert_eq!(with_landmarks, expected.into_iter().map(|(retold, _)| retold).collect::<Vec<_>>());

        let mut edited = whole.clone();
        edited.chronicle.seal(23, |_| true);
        edited.chronicle[0].value = 99;
        edited.chronicle[5].actors[1] = PlayerId(2);
        edited.chronicle[7].actors[1] = PlayerId(2);
        edited.chronicle[12].actors[0] = PlayerId(2);
        let mut literal = edited.clone();
        literal.chronicle.unseal();
        let view = match edited.chronicle.unsealed_view() { a2_model::chronicle::UnsealedChronicleView::Reconstructed(view) => RefCell::new(view), _ => unreachable!() };
        let canonical = crate::retelling::with_landmarks(&edited, || (0..events.len()).map(|at| {
            let event = view.borrow_mut().get(at).unwrap().clone();
            crate::history::sentence_canonical(&edited, &event, &view)
        }).collect::<Vec<_>>());
        let literal_sentences = literal.chronicle.iter().map(|event| crate::history::sentence(&literal, event, &[])).collect::<Vec<_>>();
        assert_eq!(canonical, literal_sentences);
        assert_ne!(crate::history::sentence(&edited, &events[3], &[]), literal_sentences[3]);
    }

    #[test]
    fn those_who_fell_before_the_lord_did_not_stand_beside_the_leader() {
        let (content, mut world) = fixture();
        let first = recorded(&content, 0, 400, "death", &[1], 0, None);
        let second = recorded(&content, 1, 410, "death", &[2], 0, None);
        died(&mut world, 1, &first);
        died(&mut world, 2, &second);
        let (leader, lind, mori, kept) = (world.player_name(PlayerId(0)).to_owned(), world.player_name(PlayerId(1)).to_owned(), world.player_name(PlayerId(2)).to_owned(), world.player_name(PlayerId(3)).to_owned());
        let clear = |id: u32, companions: &[u32]| { let mut actors = vec![0]; actors.extend_from_slice(companions); recorded(&content, id, 500, "boss-cleared", &actors, 0, None) };

        let told = retold(&world, &clear(2, &[1, 2])).unwrap();
        assert!(told.contains(&leader) && told.contains("the last of the company on their feet"), "{told}");
        assert!(told.contains(&format!("{lind} and {mori} did not live to see it")), "{told}");
        assert!(!told.contains("stood beside") && !told.contains("beside them"), "the dead did not stand beside anyone: {told}");

        // One who stood beside the leader is no company: a company is two or more on their feet.
        let told = retold(&world, &clear(3, &[1, 3])).unwrap();
        assert!(told.contains(&format!("with {kept} beside them")) && told.contains(&format!("{lind} did not live to see it")) && !told.contains("company"), "{told}");

        let told = retold(&world, &clear(4, &[3, 4])).unwrap();
        assert!(!told.contains("did not live") && told.contains("led the company") && told.contains("stood beside them"), "a company that lost nobody is told as one: {told}");

        let told = retold(&world, &clear(5, &[])).unwrap();
        assert!(told.contains("alone") && !told.contains("company"), "a leader on their own led no company: {told}");
    }

    /// A raid of `roster`, led by the first, that went in at minute 400 and whose boss fell at minute 460, with `fight` recorded between.
    fn raid_world(fight: Vec<ChronicleEvent>, roster: &[u32]) -> (World, ChronicleEvent) {
        let (content, mut world) = fixture();
        let mut events = vec![recorded(&content, 0, 400, "boss-attempt", roster, 0, None)];
        events.extend(fight);
        let cleared = recorded(&content, 9, 460, "boss-cleared", roster, 0, None);
        events.push(cleared.clone());
        world.chronicle = events.into();
        (world, cleared)
    }

    #[test]
    fn a_boss_that_fell_to_a_blow_from_someone_other_than_the_leader_is_told_for_who_struck_who_fell_and_who_ran() {
        let (content, _) = fixture();
        let combatant = i32::try_from(content.monsters.len()).unwrap();
        let fight = vec![
            recorded(&content, 1, 420, "abandoned", &[0, 2], combatant, None),
            recorded(&content, 2, 430, "death", &[0], 0, None),
            recorded(&content, 3, 440, "last-attack", &[1], 0, None),
        ];
        let (mut world, cleared) = raid_world(fight.clone(), &[0, 1, 2]);
        died(&mut world, 0, &fight[1]);
        let (leader, striker, runner) = (world.player_name(PlayerId(0)).to_owned(), world.player_name(PlayerId(1)).to_owned(), world.player_name(PlayerId(2)).to_owned());
        let told = retold(&world, &cleared).unwrap();
        assert!(told.starts_with(&format!("{striker} struck the last blow on ")), "{told}");
        assert!(told.contains(&format!("{leader}, who had led the march, did not live to see it")), "the leader who fell is not said to have led a company: {told}");
        assert!(told.contains(&format!("{runner} ran before the end")) && !told.contains("company"), "{told}");

        // The same fight with the leader on their feet: the blow was another's, and the company was the leader's.
        let (mut world, cleared) = raid_world(vec![recorded(&content, 3, 440, "last-attack", &[1], 0, None), recorded(&content, 4, 445, "flight", &[3], combatant, None)], &[0, 1, 2, 3]);
        world.players[3].life = Life::Alive;
        let told = retold(&world, &cleared).unwrap();
        assert!(told.contains("in the company") && told.contains(&format!("{leader} led")) && told.contains(&format!("{} ran before the end", world.player_name(PlayerId(3)))), "{told}");
        assert!(told.contains(&format!("{runner} stood beside them")), "{told}");
    }

    #[test]
    fn a_mourner_stands_over_the_dead_only_where_and_when_it_happened() {
        let (content, mut world) = fixture();
        let death = recorded(&content, 0, 1000, "death", &[1], 0, None);
        died(&mut world, 1, &death);
        world.chronicle.push(death);
        let near = recorded(&content, 1, 1030, "grief", &[0, 1], 30, None);
        assert!(retold(&world, &near).unwrap().contains("stood over"));
        let mut later = near.clone();
        later.time = SimTime(1000 + 3 * 1440);
        assert_eq!(retold(&world, &later), None, "three days on, the mourner heard of it");
        let mut elsewhere = near.clone();
        elsewhere.location = LocationId(1);
        assert_eq!(retold(&world, &elsewhere), None, "in another town, the mourner heard of it");
        let said = crate::history::sentence(&world, &later, &[]);
        assert!(said.contains("mourned") && !said.contains("stood over"), "{said}");
    }

    #[test]
    fn a_death_in_a_band_is_not_a_departure_from_it() {
        let (content, world) = crate::test_run::twelve_days();
        let company = world.groups.first().expect("twelve days of a hundred people found a band");
        let death = a2_protocol::GroupLeaveReason::ALL.iter().position(|reason| *reason == a2_protocol::GroupLeaveReason::Death).unwrap();
        let member = company.members.first().copied().unwrap_or(PlayerId(0));
        let left = |reason: usize| recorded(content, 0, 10, "group-left", &[member.0], 0, Some(i32::try_from(reason).unwrap()));
        let told = crate::history::sentence(world, &left(death), &[]);
        assert!(told.contains("died") && !told.contains("left"), "{told}");
        let told = crate::history::sentence(world, &left(0), &[]);
        assert!(told.contains("left"), "{told}");
    }

    #[test]
    fn a_pact_is_told_between_the_two_companies_it_joins() {
        let (content, world) = crate::test_run::twelve_days();
        assert!(world.groups.len() >= 2, "twelve days of a hundred people found more than one band");
        let (made_for, other) = (world.groups[0].title(&content.bands), world.groups[1].title(&content.bands));
        let pact = |actors: &[u32]| recorded(content, 0, 10, "guild-pact-made", actors, 0, Some(1));
        let told = crate::history::sentence(world, &pact(&[1, 2]), &[]);
        assert!(told.contains(&format!("made a pact between {made_for} and {other}")), "{told}");
        let alone = crate::history::sentence(world, &pact(&[1]), &[]);
        assert!(alone.contains(&format!("made a pact between {made_for} and {other}")), "{alone}");
    }

    fn marriage(world: &mut World, first: u32, second: u32, began: u32) {
        let id = a2_base::ids::MarriageId(u32::try_from(world.marriages.len()).unwrap());
        world.marriages.push(a2_protocol::MarriageStatus { exclusive: true, id, first_spouse: PlayerId(first), second_spouse: PlayerId(second), began: a2_base::SimTime(began), ended: None });
    }

    #[test]
    fn an_accusation_of_theft_names_whom_it_was_taken_from_and_what() {
        let (content, mut world) = fixture();
        let deed = content.runtime.fact(FactName::Deed).expect("the pack has deeds");
        let thief = content.deeds.iter().find(|deed| deed.name == "thief").expect("a deed of theft").id;
        let cause = |id: u32| a2_protocol::Reason { reference: a2_protocol::ReasonRef::Event(EventId(id)), weight: 1000 };
        let theft = recorded(&content, 0, 100, "stole", &[3, 1], 20, None);
        let mut learned = recorded(&content, 1, 110, "fact-learned", &[2], 0, None);
        learned.reasons = vec![cause(0)];
        let mut accusation = recorded(&content, 2, 120, "accused", &[2, 3], 600, None);
        accusation.fact = Some(a2_sim::state::FactKey { kind: deed, a: 3, b: u32::from(thief.0) });
        accusation.reasons = vec![cause(1)];
        world.chronicle = vec![theft, learned, accusation.clone()].into();
        let (thief_name, victim, accuser) = (world.player_name(PlayerId(3)).to_owned(), world.player_name(PlayerId(1)).to_owned(), world.player_name(PlayerId(2)).to_owned());
        let told = retold(&world, &accusation).expect("a theft stands behind the accusation");
        assert!(told.contains(&format!("{accuser} named {thief_name}")) && told.contains(&format!("taken 20 col from {victim}.")), "{told}");
        // The accuser is the one who was robbed.
        world.chronicle[0].actors = vec![PlayerId(3), PlayerId(2)];
        let told = retold(&world, &accusation).unwrap();
        assert!(told.contains("taken 20 col from them."), "{told}");
        // Nothing behind it that the record holds: the deed, in the pack's words.
        accusation.reasons.clear();
        let told = retold(&world, &accusation).unwrap();
        assert!(told.contains("saying they stole from someone"), "{told}");
    }

    #[test]
    fn a_thief_seen_with_the_goods_names_what_was_taken_and_from_whom() {
        let (content, mut world) = fixture();
        let cause = |id: u32| a2_protocol::Reason { reference: a2_protocol::ReasonRef::Event(EventId(id)), weight: 1000 };
        let theft = recorded(&content, 0, 100, "stole", &[3, 1], 20, None);
        let mut seen = recorded(&content, 1, 110, "caught-stealing", &[2, 3], 0, None);
        seen.reasons = vec![cause(0)];
        world.chronicle = vec![theft, seen.clone()].into();
        let (thief, victim, witness) = (world.player_name(PlayerId(3)).to_owned(), world.player_name(PlayerId(1)).to_owned(), world.player_name(PlayerId(2)).to_owned());
        let told = retold(&world, &seen).expect("a theft stands behind the sighting");
        assert!(told.starts_with(&format!("{witness} saw {thief} holding 20 col taken from {victim}")), "{told}");
        // The one who saw is the one it was taken from.
        world.chronicle[0].actors = vec![PlayerId(3), PlayerId(2)];
        assert!(retold(&world, &seen).unwrap().starts_with(&format!("{witness} caught {thief} holding 20 col taken from them")));
        // Nothing behind it that the record holds: the kind's own sentence.
        world.chronicle[1].reasons.clear();
        assert_eq!(retold(&world, &world.chronicle[1].clone()), None);
    }

    #[test]
    fn a_theft_is_told_for_a_victim_taken_from_before() {
        let (content, mut world) = fixture();
        let first = recorded(&content, 0, 100, "stole", &[3, 1], 20, None);
        let again = recorded(&content, 1, 200, "stole", &[3, 1], 20, None);
        let other = recorded(&content, 2, 300, "stole", &[3, 2], 20, None);
        world.chronicle = vec![first.clone(), again.clone(), other.clone()].into();
        let thief = world.player_name(PlayerId(3)).to_owned();
        assert_eq!(retold(&world, &first), None, "a first theft is the kind's own sentence");
        let told = retold(&world, &again).unwrap();
        assert!(told.ends_with("again.") && told.starts_with(&format!("{thief} stole 20 col from")), "{told}");
        assert_eq!(retold(&world, &other), None, "a theft from someone new is the kind's own sentence");
    }

    #[test]
    fn a_private_forgiveness_names_the_accusation_of_an_affair_it_settled() {
        let (content, mut world) = fixture();
        let accusation = recorded(&content, 0, 100, "affair-accused", &[2, 3, 4], 0, None);
        let forgave = recorded(&content, 1, 200, "forgave-incident", &[2, 3], 0, None);
        world.chronicle = vec![accusation, forgave.clone()].into();
        let name = |at: u32| world.player_name(PlayerId(at)).to_owned();
        assert_eq!(retold(&world, &forgave).unwrap(), format!("{} privately forgave {}, whom they had accused of an affair with {}.", name(2), name(3), name(4)));
        // The forgiver had accused someone else: nothing the record holds says what was forgiven.
        world.chronicle[0].actors = vec![PlayerId(2), PlayerId(5), PlayerId(4)];
        assert_eq!(retold(&world, &forgave), None);
    }

    #[test]
    fn a_wedding_is_told_for_the_dates_and_the_loss_the_record_holds() {
        let (content, mut world) = fixture();
        let wedding = recorded(&content, 3, 500, "wedding", &[0, 1], 0, None);
        world.chronicle = vec![wedding.clone()].into();
        assert_eq!(retold(&world, &wedding), None, "two strangers' wedding is the kind's own sentence");
        world.chronicle = vec![recorded(&content, 0, 100, "date-kept", &[0, 1], 0, None), recorded(&content, 1, 200, "date-kept", &[1, 0], 0, None), recorded(&content, 2, 250, "date-kept", &[0, 2], 0, None), wedding.clone()].into();
        let told = retold(&world, &wedding).unwrap();
        assert!(told.contains("after 2 dates together"), "{told}");
        world.chronicle[1].actors = vec![PlayerId(5), PlayerId(6)];
        assert!(retold(&world, &wedding).unwrap().contains("after a date together"));
        world.chronicle.insert(0, recorded(&content, 7, 50, "widowed", &[1, 4], 0, None));
        let told = retold(&world, &wedding).unwrap();
        assert!(told.contains(", who had been widowed before, married"), "{told}");
    }

    #[test]
    fn the_landmarks_of_an_ordered_chronicle_say_what_reading_it_from_its_start_says() {
        let (content, mut world) = fixture();
        let events = vec![
            recorded(&content, 0, 10, "date-kept", &[0, 1], 0, None),
            recorded(&content, 1, 20, "date-kept", &[1, 0], 0, None),
            recorded(&content, 2, 30, "widowed", &[1, 4], 0, None),
            recorded(&content, 3, 40, "death", &[2], 0, None),
            recorded(&content, 4, 50, "death", &[3], 0, None),
            recorded(&content, 5, 60, "wedding", &[0, 1], 0, None),
            recorded(&content, 6, 70, "wedding", &[3, 5], 0, None),
            recorded(&content, 7, 80, "date-kept", &[3, 5], 0, None),
            recorded(&content, 8, 90, "wedding", &[3, 5], 0, None),
        ];
        world.chronicle = events.clone().into();
        let outside: Vec<_> = events.iter().map(|event| retold(&world, event)).collect();
        let inside = with_landmarks(&world, || events.iter().map(|event| retold(&world, event)).collect::<Vec<_>>());
        assert_eq!(outside, inside);
        assert_eq!(inside[3], None, "the first death is the kind's own sentence");
        assert!(inside[4].is_some());
        assert!(inside[5].as_ref().unwrap().contains(", who had been widowed before, married"));
        assert_eq!(inside[6], None);
        assert!(inside[8].as_ref().unwrap().contains("after a date together"));
        // Another world read inside the scope is read from its own chronicle.
        let (_, mut other) = fixture();
        other.chronicle = vec![events[4].clone()].into();
        assert_eq!(with_landmarks(&world, || retold(&other, &events[4])), None);
    }

    #[test]
    fn a_widowing_is_told_for_how_long_the_marriage_had_lasted() {
        let (content, mut world) = fixture();
        marriage(&mut world, 0, 1, 1440);
        let widowed = |minute: u32| recorded(&content, 0, minute, "widowed", &[0, 1], 0, None);
        assert!(retold(&world, &widowed(1440 + 60)).unwrap().contains("on the day they married"));
        assert!(retold(&world, &widowed(2 * 1440)).unwrap().contains("the day after they married"));
        assert!(retold(&world, &widowed(5 * 1440)).unwrap().contains("4 days after they married"));
        assert!(retold(&world, &widowed(30 * 1440)).unwrap().contains("had been married 29 days when"));
    }

    #[test]
    fn grief_for_a_spouse_is_told_as_one_whether_the_mourner_stood_over_them_or_heard() {
        let (content, mut world) = fixture();
        marriage(&mut world, 0, 1, 0);
        let death = recorded(&content, 0, 1000, "death", &[1], 0, None);
        world.players[1].life = Life::Dead { at: death.time, event: death.id };
        world.chronicle.push(death);
        let near = recorded(&content, 1, 1030, "grief", &[0, 1], 30, None);
        assert!(retold(&world, &near).unwrap().contains("whom they had married, and for a while said nothing"));
        let mut later = near.clone();
        later.time = a2_base::SimTime(1000 + 3 * 1440);
        assert!(retold(&world, &later).unwrap().contains("mourned") && retold(&world, &later).unwrap().contains("whom they had married"));
    }

    #[test]
    fn a_reconciliation_is_told_for_the_accusation_it_settled() {
        let (content, mut world) = fixture();
        let accusation = recorded(&content, 0, 100, "affair-accused", &[2, 0, 3], 1, None);
        world.chronicle = vec![accusation].into();
        let promise = world.standing.commitments.len();
        let window = a2_protocol::Window { start: a2_base::SimTime(0), end: a2_base::SimTime(500) };
        world.standing.commitments.push(a2_sim::state::Commitment { id: a2_base::ids::CommitmentId(u32::try_from(promise).unwrap()), created: a2_base::SimTime(0), created_by: PlayerId(0), recipient: PlayerId(1), proposal: a2_protocol::Proposal::Reconcile { incident: EventId(0), at: LocationId(0), window: window.clone() }, window, location: None, obligations: Vec::new(), phase: a2_sim::state::CPhase::Closed, via: None, receipt: None });
        let mut reconciled = recorded(&content, 1, 300, "reconciled", &[0, 1], 0, None);
        reconciled.commitment = Some(a2_base::ids::CommitmentId(u32::try_from(promise).unwrap()));
        let told = retold(&world, &reconciled).expect("the incident is an accusation of an affair");
        let (accuser, lover) = (world.player_name(PlayerId(2)).to_owned(), world.player_name(PlayerId(3)).to_owned());
        assert!(told.contains(&format!("over {accuser}'s accusation about {lover}")), "{told}");
        let whole_sentence = crate::history::sentence(&world, &reconciled, &reconciled.reasons);
        world.chronicle.push(reconciled.clone());
        world.chronicle.seal(1, |_| false);
        world.chronicle.seal(2, |_| false);
        let sealed = world.chronicle.held(1..2).next().unwrap();
        assert_eq!(retold(&world, &sealed).as_deref(), Some(told.as_str()));
        assert_eq!(crate::history::sentence(&world, &sealed, &sealed.reasons), whole_sentence);
    }

    #[test]
    fn what_is_said_of_an_affair_to_a_spouse_is_their_own_word_and_to_anyone_else_the_kinds_account() {
        let (content, mut world) = fixture();
        let confessed = recorded(&content, 0, 100, "affair-confessed", &[0, 1, 2], 0, None);
        let denied = recorded(&content, 1, 110, "affair-denied", &[0, 1, 2], 0, None);
        let accused = recorded(&content, 2, 120, "affair-accused", &[1, 0, 2], 1, None);
        for event in [&confessed, &denied, &accused] { assert_eq!(retold(&world, event), None, "strangers' words are the kind's own sentence"); }
        marriage(&mut world, 0, 1, 0);
        world.marriages[0].ended = Some((a2_base::SimTime(500), a2_protocol::MarriageEnd::Death));
        assert!(retold(&world, &confessed).unwrap().contains("\"It is true. I have been with"), "a marriage that later ended was a marriage then");
        let after = recorded(&content, 4, 600, "affair-confessed", &[0, 1, 2], 0, None);
        assert_eq!(retold(&world, &after), None, "and was not one once it had ended");
        assert!(retold(&world, &denied).unwrap().contains("\"It is not true,\""));
        assert!(retold(&world, &accused).unwrap().contains("of an affair with ") && retold(&world, &accused).unwrap().contains("\"You and"));
        let breach = recorded(&content, 3, 130, "fidelity-breached", &[0, 2], 0, None);
        let (spouse, lover) = (world.player_name(PlayerId(1)).to_owned(), world.player_name(PlayerId(2)).to_owned());
        assert!(retold(&world, &breach).unwrap().ends_with(&format!("was unfaithful to {spouse}, with {lover}.")));
    }

    #[test]
    fn a_trap_that_went_off_is_told_for_what_it_did_to_the_one_it_caught() {
        let (content, mut world) = fixture();
        let by_a_trap = i32::try_from(content.monsters.len() + content.bosses.len()).unwrap();
        // One trap of each kind of harm the pack has: none, a graze, and more than a graze.
        let kinds = [(0u16, "unhurt"), (GRAZE_PERMILLE, "with a scratch"), (GRAZE_PERMILLE + 1, "hurt")];
        for (harm, said) in kinds {
            let Some(trap) = content.traps.iter().find(|trap| { let own = content.trap_kind(trap.kind).unwrap().harm; if harm == 0 { own == 0 } else if harm == GRAZE_PERMILLE { (1..=GRAZE_PERMILLE).contains(&own) } else { own > GRAZE_PERMILLE } }) else { continue };
            let sprung = recorded(&content, 0, 100, "trap-sprung", &[1], i32::from(trap.id.0), None);
            world.chronicle = vec![sprung.clone()].into();
            let told = retold(&world, &sprung).unwrap();
            assert!(told.contains(said) && !told.contains("killed"), "{told}");
        }
        // The same trap, when the death it caused is on record, killed them; a death that merely followed did not.
        let trap = &content.traps[0];
        let sprung = recorded(&content, 0, 100, "trap-sprung", &[1], i32::from(trap.id.0), None);
        let mut death = recorded(&content, 1, 100, "death", &[1], by_a_trap, None);
        death.reasons = vec![a2_protocol::Reason { reference: a2_protocol::ReasonRef::Event(sprung.id), weight: 1000 }];
        world.chronicle = vec![sprung.clone(), death.clone()].into();
        died(&mut world, 1, &death);
        assert!(retold(&world, &sprung).unwrap().contains("was killed by it"));
        world.chronicle[1].value = 0;
        assert!(!retold(&world, &sprung).unwrap().contains("killed"), "a death by a creature after the trap is not the trap's");
    }

    #[test]
    fn a_death_is_told_for_how_it_came_and_the_first_for_what_it_meant() {
        let (content, mut world) = fixture();
        let first = recorded(&content, 0, 100, "death", &[1], 0, None);
        let second = recorded(&content, 1, 200, "death", &[2], 0, None);
        world.chronicle = vec![first.clone(), second.clone()].into();
        assert_eq!(retold(&world, &first), None, "the first death is the kind's own sentence, which says there is no coming back");
        let told = retold(&world, &second).unwrap();
        assert!(told.contains("was killed by a ") && !told.contains("respawn"), "{told}");
        let boss = i32::try_from(content.monsters.len()).unwrap();
        let by_a_boss = recorded(&content, 2, 300, "death", &[3], boss, None);
        assert!(retold(&world, &by_a_boss).unwrap().contains(" killed "), "a boss is not said to be 'a' anything");
        let outside = recorded(&content, 3, 400, "death", &[3], i32::try_from(content.monsters.len() + content.bosses.len()).unwrap(), None);
        assert!(retold(&world, &outside).unwrap().contains("was lost to a trap"));
    }

    #[test]
    fn a_view_is_found_by_name_and_an_heir_is_named_with_the_place_the_record_gives_the_owner() {
        let (content, mut world) = fixture();
        let vista = &content.vistas[0];
        let mut found = recorded(&content, 0, 100, "vista-found", &[1], 0, None);
        found.location = vista.location;
        let told = retold(&world, &found).unwrap();
        assert!(told.contains(&crate::retelling::inline_name(&vista.name)) && !told.contains("worth the walk"), "{told}");

        let named = recorded(&content, 5, 300, "heir-named", &[1, 2], 0, None);
        assert_eq!(retold(&world, &named), None, "an owner the record does not put in a home is told by the kind's own sentence");
        let taken = recorded(&content, 3, 200, "home-taken", &[1], 0, None);
        world.chronicle = vec![taken.clone(), named.clone()].into();
        let told = retold(&world, &named).unwrap();
        assert!(told.contains(&inline_name(&content.dwellings[0].name)), "{told}");
        // Having left the home since, they are in none.
        let left = recorded(&content, 4, 250, "household-split", &[1], 0, None);
        world.chronicle = vec![taken, left, named.clone()].into();
        assert_eq!(retold(&world, &named), None);
    }

    #[test]
    fn a_plan_that_came_to_nothing_names_what_was_planned_and_who_waited() {
        let (content, world) = fixture();
        let pastime = content.pastimes[0].title.to_lowercase();
        let broken = recorded(&content, 0, 100, "outing-broken", &[0, 1], 0, None);
        let told = retold(&world, &broken).unwrap();
        assert!(told.contains(&format!("who had promised {pastime} and never came")) && told.contains(" waited at "), "{told}");
        let alone = recorded(&content, 1, 100, "outing-broken", &[0], 0, None);
        assert!(retold(&world, &alone).unwrap().contains(&format!("had promised {pastime} at ")));
        let kept = recorded(&content, 2, 100, "outing-kept", &[0, 1], 0, None);
        assert!(retold(&world, &kept).unwrap().contains(&format!("for {pastime}, as they had planned")));
    }

    #[test]
    fn a_refusal_a_mercy_and_a_turn_of_fortune_are_told_for_who_they_were_to_and_which_way_it_went() {
        let (content, mut world) = fixture();
        let mut refused = recorded(&content, 0, 100, "commitment-refused", &[0, 1], 0, None);
        refused.commitment = Some(a2_base::ids::CommitmentId(0));
        let spared = recorded(&content, 1, 100, "mercy", &[1, 0], 0, None);
        assert_eq!((retold(&world, &refused), retold(&world, &spared)), (None, None), "between strangers the kind's own sentence is true");
        marriage(&mut world, 0, 1, 0);
        assert!(retold(&world, &refused).unwrap().contains("whom they had married, who had offered"));
        assert!(retold(&world, &spared).unwrap().contains("whom they had married, beaten"));
        let good = content.fortunes.iter().position(|fortune| fortune.good).expect("the pack has good fortune");
        let bad = content.fortunes.iter().position(|fortune| !fortune.good).expect("the pack has bad fortune");
        let fortune = |turn: usize| recorded(&content, 2, 100, "fortune", &[0], i32::try_from(turn).unwrap(), Some(0));
        assert!(retold(&world, &fortune(good)).unwrap().contains("a stroke of luck"));
        assert!(retold(&world, &fortune(bad)).unwrap().contains("a stroke of bad luck"));
    }
}
