//! The history grouped into stories: scenes, the threads that join them, and the lines each is told in.
//!
//! One pass turns events into beats before anything is ranked or cut, so every count (how many mourned,
//! how often a thief struck) is a count of the folded set:
//!
//! | beat | what it folds |
//! |---|---|
//! | single | one event |
//! | mirror | one thing recorded from each side (a duel and its loss, a liaison and the breach it was) |
//! | crowd | one thing many did, the actor lists differing in one place; that place is the roster |
//! | repeat | the same people doing the same thing again |
//! | series | the same person doing the same kind of thing over a whole story |
//! | story | events a recognised story of the story program summarises |
//!
//! Scenes join events on tight edges only: one outing at one place, a cause and its effect at one place, one
//! promise, one person at one place in one minute, and the aftermath of a death. Where the record leaves a gap
//! (a death names no cause, a grief is not caused by it) the last two edges bridge it, and the count of what each
//! edge was needed for is kept ([`Measure`]) so the gap can be judged. Scenes about the same subject join into
//! threads. The core works on [`Ev`], a small copy of what an event records, and a [`Rules`] value, and never
//! reads a world; [`rules_of`] and [`events_of`] build both from one.
//!
//! The whole run is grouped once, from the final world, so a story is scored, shaped and titled the same
//! whichever stretch of the run a reader is looking at.
use hashbrown::HashMap;
use a2_base::SimTime;
use a2_base::calibration::storytelling as tuning;
use a2_base::ids::{ChronicleKindId, CommitmentId, EventId, ExpeditionId, GroupId, LocationId, PlayerId};

mod death;
mod fall;
mod world;
pub use death::{Death, Spouse, deaths_of, widow_of};
pub use fall::{Fall, fall_at, falls_of};
pub use world::{events_of, rules_of};

/// One event as episodes see it: what it records and nothing about the world around it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ev {
    pub id: EventId,
    pub time: SimTime,
    pub place: LocationId,
    pub kind: ChronicleKindId,
    /// The people it names, in the order of its kind's roles.
    pub actors: Vec<PlayerId>,
    pub outing: Option<ExpeditionId>,
    pub commitment: Option<CommitmentId>,
    pub value: i32,
    pub second: Option<i32>,
    /// The earlier events its record names as its causes.
    pub causes: Vec<EventId>,
    /// What it is worth telling: the reckoning of the whole run.
    pub score: i64,
}

/// An event that is bookkeeping: told as no line, and kept only so a scene can say how much else happened in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quiet {
    pub id: EventId,
    pub time: SimTime,
    pub place: LocationId,
    pub kind: ChronicleKindId,
    pub outing: Option<ExpeditionId>,
    pub first: Option<PlayerId>,
}

/// Where in a story a line stands. A scene is told in this order, and in time order inside a phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Phase { Why, How, Event, Cost, Grief, Change }

/// What a kind of event is to the stories it can belong to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Plain,
    /// The first actor died.
    Death,
    /// What followed the death of the actor at this place of the roles; it joins that death's scene within the aftermath window.
    Aftermath { dead_at: u8 },
    Theft,
    Liaison,
    Duel,
    Founding,
    Raid,
}

/// What the rules know of one kind of event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KindRule {
    pub role: Role,
    pub phase: Phase,
    /// The telling family it belongs to, counted from 1; 0 for a kind of its own.
    pub family: u16,
    /// Has no stakes, nothing followed from it, no story rests on it and no promise carries it.
    pub bookkeeping: bool,
    /// Kinds of one mirror group record one thing from each side.
    pub mirror: Option<u8>,
    /// Must be covered by a line wherever its story is told: a death, a maiming, a break, an accusation, a clear.
    pub must_tell: bool,
    /// The value of an event tells it from another of its kind among the same people: three phases of a fight are three moments.
    pub by_value: bool,
    /// Though its value tells one event from another within a scene, the same person doing it again over a whole story is one line: a nerve
    /// that breaks again leaves a different mark each time, and a lord that changes form shows a different phase each time.
    pub folds_in_story: bool,
}
impl KindRule {
    pub const PLAIN: Self = Self { role: Role::Plain, phase: Phase::Event, family: 0, bookkeeping: false, mirror: None, must_tell: false, by_value: false, folds_in_story: false };
}

/// The rules of a world's kinds, indexed by kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rules { pub kinds: Vec<KindRule> }
impl Rules {
    fn of(&self, kind: ChronicleKindId) -> &KindRule { &self.kinds[kind.index()] }
    /// What kinds of one thing share: the telling family where it has one, else the kind itself.
    pub fn family_of(&self, kind: ChronicleKindId) -> u32 {
        match self.of(kind).family { 0 => u32::from(kind.0), family => FAMILY_BASE + u32::from(family) }
    }
}
const FAMILY_BASE: u32 = 1 << 16;

/// A recognised story and the events it rests on, for a scene to absorb.
#[derive(Clone, Copy, Debug)]
pub struct StoryHit<'a> { pub evidence: &'a [EventId] }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BeatKind { Single, Repeat, Crowd, Mirror, Series, Story }

/// One rendered line: a set of events told as one thing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Beat {
    pub phase: Phase,
    pub kind: BeatKind,
    /// The most notable of its events: the one that is told.
    pub lead: EventId,
    pub lead_kind: ChronicleKindId,
    /// Where the lead happened.
    pub place: LocationId,
    /// All its events, ascending.
    pub events: Vec<EventId>,
    /// For a crowd, the people who vary, ascending; for any other beat the people it is about.
    pub roster: Vec<PlayerId>,
    /// For a crowd, the place among the actors that varies.
    pub varies: Option<u8>,
    pub first_actor: Option<PlayerId>,
    /// The lead's value and second number, which tell which thing of its kind it was.
    pub marks: (i32, Option<i32>),
    pub span: (SimTime, SimTime),
    pub score: i64,
    /// The recognised story that absorbed it: an index into the stories given to [`build`].
    pub story: Option<usize>,
}
impl Beat {
    /// How many events it folds.
    pub fn count(&self) -> usize { self.events.len() }
}

/// The order a story is told in: by the day it began, so that the days of a story read forward, and inside a day by phase, so that a
/// call that came after the attempt it explains still opens it. One scene lies within a few days, so its phases keep their order.
pub fn told_order(beat: &Beat) -> (u32, Phase, SimTime, EventId) { (beat.span.0.day(), beat.phase, beat.span.0, beat.lead) }

/// What a story is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Subject { Person(PlayerId), Pair(PlayerId, PlayerId), Place(LocationId), Band(GroupId) }

/// The kind of thing a scene is, which decides how it is told.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shape {
    Death { dead: Vec<PlayerId> },
    Theft { thief: PlayerId },
    Liaison { pair: (PlayerId, PlayerId) },
    Duels { pair: (PlayerId, PlayerId) },
    Founding { band: GroupId },
    March { place: LocationId },
    Other,
}
impl Shape {
    /// Scenes of one family of shape can be one story.
    fn family(&self) -> u8 {
        match self { Shape::Death { .. } => 0, Shape::Theft { .. } => 1, Shape::Liaison { .. } => 2, Shape::Duels { .. } => 3, Shape::Founding { .. } => 4, Shape::March { .. } => 5, Shape::Other => 6 }
    }
}

/// A scene: one place, one time window, one cluster of causes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Episode {
    pub shape: Shape,
    /// The event the scene turns on: the death of a death scene, the best of the rest.
    pub turning: EventId,
    pub turning_time: SimTime,
    pub place: LocationId,
    pub span: (SimTime, SimTime),
    /// In the order they are told: by phase, then time.
    pub beats: Vec<Beat>,
    /// Bookkeeping that happened in it and is no line of it.
    pub quiet: Vec<EventId>,
    /// How many events the beats fold.
    pub events: usize,
    pub score: i64,
    /// The people it is about, the subject first.
    pub cast: Vec<PlayerId>,
}

/// Scenes about one subject: a story.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thread {
    pub subject: Subject,
    pub shape: Shape,
    pub turning: EventId,
    pub turning_time: SimTime,
    /// Indexes into [`Episodes::episodes`], in the order they began.
    pub episodes: Vec<usize>,
    pub score: i64,
    pub cast: Vec<PlayerId>,
    /// The beats of all its scenes with the same thing done again and again over the story folded into one.
    pub beats: Vec<Beat>,
    pub span: (SimTime, SimTime),
}

/// How the grouping fared on a run: what each kind records of its causes, and how much of the grouping rested on the heuristics
/// that bridge a gap in the record.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Measure {
    pub kinds: Vec<KindMeasure>,
    /// Unions made by each edge: outing, cause, promise, same person at one place in one minute, aftermath.
    pub joined: [u32; 5],
    /// Events that were alone after the recorded edges and in a scene of others after the bridging ones.
    pub rescued: u32,
    pub events: u32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KindMeasure {
    pub events: u32,
    /// Events of the kind that name a cause.
    pub caused: u32,
    /// Events of the kind that some later event names as its cause.
    pub causing: u32,
    pub rescued: u32,
    pub quiet: u32,
}
pub const EDGE_NAMES: [&str; 5] = ["same outing and place", "cause at the same place", "same promise", "same person, place and minute", "aftermath of a death"];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Episodes {
    pub episodes: Vec<Episode>,
    pub threads: Vec<Thread>,
    pub measure: Measure,
}

struct Sets { parent: Vec<u32>, size: Vec<u32> }
impl Sets {
    fn new(count: usize) -> Self { Self { parent: (0..count).map(|at| u32::try_from(at).expect("events fit")).collect(), size: vec![1; count] } }
    fn find(&mut self, mut at: u32) -> u32 {
        while self.parent[at as usize] != at { self.parent[at as usize] = self.parent[self.parent[at as usize] as usize]; at = self.parent[at as usize]; }
        at
    }
    /// Joins two sets unless the whole would pass `cap`; says whether it did.
    fn join(&mut self, a: usize, b: usize, cap: usize) -> bool {
        let (a, b) = (self.find(a as u32), self.find(b as u32));
        if a == b || (self.size[a as usize] + self.size[b as usize]) as usize > cap { return false; }
        let (big, small) = if (self.size[a as usize], std::cmp::Reverse(a)) >= (self.size[b as usize], std::cmp::Reverse(b)) { (a, b) } else { (b, a) };
        self.parent[small as usize] = big;
        self.size[big as usize] += self.size[small as usize];
        true
    }
    fn alone(&mut self, at: usize) -> bool { let root = self.find(at as u32); self.size[root as usize] == 1 }
}

const SCENE: u32 = tuning::SCENE_MINUTES;
const DAY: u32 = a2_base::time::MINUTES_PER_DAY;

/// Groups the events of a whole run. `events` are the events worth telling and `quiet` the bookkeeping, both in the order they were
/// recorded; `stories` are the recognised stories whose events a scene may absorb.
pub fn build(events: &[Ev], quiet: &[Quiet], stories: &[StoryHit<'_>], rules: &Rules) -> Episodes {
    let mut order: Vec<usize> = (0..events.len()).collect();
    order.sort_by_key(|at| (events[*at].time, events[*at].id));
    let events: Vec<&Ev> = order.iter().map(|at| &events[*at]).collect();
    let position: HashMap<EventId, usize> = events.iter().enumerate().map(|(at, event)| (event.id, at)).collect();
    let mut measure = Measure { kinds: vec![KindMeasure::default(); rules.kinds.len()], events: u32::try_from(events.len()).expect("events fit"), ..Measure::default() };
    for event in &events {
        let kind = &mut measure.kinds[event.kind.index()];
        kind.events += 1;
        kind.caused += u32::from(!event.causes.is_empty());
    }
    let mut cited = vec![false; events.len()];
    for event in &events { for cause in &event.causes { if let Some(at) = position.get(cause) { cited[*at] = true; } } }
    for (at, event) in events.iter().enumerate() { measure.kinds[event.kind.index()].causing += u32::from(cited[at]); }
    for event in quiet { measure.kinds[event.kind.index()].quiet += 1; }

    let mut sets = Sets::new(events.len());
    let cap = tuning::SCENE_EVENTS;
    // The edges the record itself holds.
    let mut by_outing: HashMap<(ExpeditionId, LocationId), usize> = HashMap::new();
    let mut by_promise: HashMap<CommitmentId, usize> = HashMap::new();
    for (at, event) in events.iter().enumerate() {
        for cause in &event.causes {
            let Some(cause_at) = position.get(cause).copied() else { continue; };
            let cause = events[cause_at];
            if cause.place == event.place && event.time.0.abs_diff(cause.time.0) <= SCENE && sets.join(at, cause_at, cap) { measure.joined[1] += 1; }
        }
        if let Some(outing) = event.outing {
            if let Some(last) = by_outing.insert((outing, event.place), at) {
                if event.time.0.abs_diff(events[last].time.0) <= SCENE && sets.join(at, last, cap) { measure.joined[0] += 1; }
            }
        }
        if let Some(promise) = event.commitment {
            if let Some(last) = by_promise.insert(promise, at) {
                if event.time.0.abs_diff(events[last].time.0) <= tuning::PROMISE_DAYS * DAY && sets.join(at, last, cap) { measure.joined[2] += 1; }
            }
        }
    }
    let alone_before: Vec<bool> = (0..events.len()).map(|at| sets.alone(at)).collect();
    // The edges that bridge what the record leaves out: one person, one place, one minute; and what follows a death.
    let mut by_minute: HashMap<(PlayerId, LocationId, SimTime), usize> = HashMap::new();
    let mut deaths: HashMap<PlayerId, usize> = HashMap::new();
    for (at, event) in events.iter().enumerate() {
        if matches!(rules.of(event.kind).role, Role::Death) { if let Some(dead) = event.actors.first() { deaths.insert(*dead, at); } }
    }
    for (at, event) in events.iter().enumerate() {
        // What follows a death is the death's by the window alone: the mourner's other doings in that minute are not.
        if matches!(rules.of(event.kind).role, Role::Aftermath { .. }) { continue; }
        for actor in event.actors.iter().take(tuning::SCENE_ACTORS) {
            if let Some(last) = by_minute.insert((*actor, event.place, event.time), at) { if sets.join(at, last, cap) { measure.joined[3] += 1; } }
        }
    }
    // Aftermath is never refused for the scene's size: a count of mourners must be a count of all of them.
    for (at, event) in events.iter().enumerate() {
        let Role::Aftermath { dead_at } = rules.of(event.kind).role else { continue; };
        let Some(dead) = event.actors.get(usize::from(dead_at)) else { continue; };
        let Some(death) = deaths.get(dead).copied() else { continue; };
        let after = event.time.0.checked_sub(events[death].time.0);
        if after.is_some_and(|after| after <= tuning::AFTERMATH_DAYS * DAY) && sets.join(at, death, usize::MAX) { measure.joined[4] += 1; }
    }
    for at in 0..events.len() {
        if alone_before[at] && !sets.alone(at) {
            measure.rescued += 1;
            measure.kinds[events[at].kind.index()].rescued += 1;
        }
    }

    // The scenes: each set of events, in the order of its first.
    let mut slot: HashMap<u32, usize> = HashMap::new();
    let mut members: Vec<Vec<usize>> = Vec::new();
    for at in 0..events.len() {
        let root = sets.find(at as u32);
        let scene = *slot.entry(root).or_insert_with(|| { members.push(Vec::new()); members.len() - 1 });
        members[scene].push(at);
    }
    let mut episodes: Vec<Episode> = members.iter().map(|members| scene(&events, members, rules)).collect();
    attach_quiet(&mut episodes, &events, &members, quiet);
    absorb_stories(&mut episodes, stories, rules);
    let threads = join_threads(&episodes, rules);
    Episodes { episodes, threads, measure }
}

/// One scene told: its events folded into beats, shaped and scored.
fn scene(events: &[&Ev], members: &[usize], rules: &Rules) -> Episode {
    let list: Vec<&Ev> = members.iter().map(|at| events[*at]).collect();
    let beats = fold(&list, rules);
    let first = list.iter().map(|event| event.time).min().expect("a scene has events");
    let last = list.iter().map(|event| event.time).max().expect("a scene has events");
    let (shape, turning, subject_cast) = shape_of(&list, rules);
    let turned = list.iter().find(|event| event.id == turning).expect("a scene turns on one of its events");
    let (place, turning_time) = (turned.place, turned.time);
    let mut counted: HashMap<PlayerId, usize> = HashMap::new();
    for event in &list { for actor in &event.actors { *counted.entry(*actor).or_default() += 1; } }
    let mut rest: Vec<(PlayerId, usize)> = counted.into_iter().filter(|(who, _)| !subject_cast.contains(who)).collect();
    rest.sort_by_key(|(who, count)| (std::cmp::Reverse(*count), *who));
    let cast = subject_cast.into_iter().chain(rest.into_iter().map(|(who, _)| who)).collect();
    let score = worth(beats.iter().map(|beat| beat.score));
    Episode { shape, turning, turning_time, place, span: (first, last), beats, quiet: Vec::new(), events: list.len(), score, cast }
}

/// What a story is worth: its best lines in full and the rest by a quarter.
fn worth(scores: impl Iterator<Item = i64>) -> i64 {
    let mut all: Vec<i64> = scores.collect();
    all.sort_unstable_by(|a, b| b.cmp(a));
    all.iter().enumerate().map(|(rank, score)| if rank < tuning::SCORED_IN_FULL { *score } else { *score / 4 }).sum()
}

/// The shape of a scene, the event it turns on and the people it is about, subject first.
fn shape_of(list: &[&Ev], rules: &Rules) -> (Shape, EventId, Vec<PlayerId>) {
    let best = |role: &dyn Fn(Role) -> bool| list.iter().filter(|event| role(rules.of(event.kind).role)).max_by_key(|event| (event.score, std::cmp::Reverse(event.id))).copied();
    let overall = list.iter().max_by_key(|event| (event.score, std::cmp::Reverse(event.id))).copied().expect("a scene has events");
    if let Some(death) = best(&|role| matches!(role, Role::Death)) {
        let mut dead: Vec<PlayerId> = list.iter().filter(|event| matches!(rules.of(event.kind).role, Role::Death)).filter_map(|event| event.actors.first().copied()).collect();
        dead.sort_unstable();
        dead.dedup();
        // The lowest event is the first death; the scene turns on the best-scored of them.
        return (Shape::Death { dead: dead.clone() }, death.id, dead);
    }
    if let Some(theft) = best(&|role| matches!(role, Role::Theft)) {
        let thief = theft.actors.first().copied().unwrap_or(PlayerId(0));
        return (Shape::Theft { thief }, theft.id, vec![thief]);
    }
    if let Some(liaison) = best(&|role| matches!(role, Role::Liaison)) {
        if let (Some(a), Some(b)) = (liaison.actors.first().copied(), liaison.actors.get(1).copied()) {
            return (Shape::Liaison { pair: (a.min(b), a.max(b)) }, liaison.id, vec![a, b]);
        }
    }
    if let Some(duel) = best(&|role| matches!(role, Role::Duel)) {
        if let (Some(a), Some(b)) = (duel.actors.first().copied(), duel.actors.get(1).copied()) {
            return (Shape::Duels { pair: (a.min(b), a.max(b)) }, duel.id, vec![a, b]);
        }
    }
    if let Some(founding) = best(&|role| matches!(role, Role::Founding)) {
        // The band is the company a founding kind records as its value; the founder is its first actor.
        return (Shape::Founding { band: GroupId(u32::try_from(founding.value.max(0)).unwrap_or(0)) }, founding.id, founding.actors.first().copied().into_iter().collect());
    }
    if let Some(raid) = best(&|role| matches!(role, Role::Raid)) {
        // The march is on the place it came to last: the room of the boss, not the town it mustered in.
        let last = list.iter().filter(|event| matches!(rules.of(event.kind).role, Role::Raid)).max_by_key(|event| (event.time, event.id)).unwrap_or(&raid);
        return (Shape::March { place: last.place }, raid.id, raid.actors.first().copied().into_iter().collect());
    }
    (Shape::Other, overall.id, overall.actors.first().copied().into_iter().collect())
}

/// Folds one scene's events into beats, in the order they are told.
fn fold(list: &[&Ev], rules: &Rules) -> Vec<Beat> {
    let mut taken = vec![false; list.len()];
    let mut beats: Vec<Beat> = Vec::new();
    // Mirrors: one thing recorded from each side, in one minute at one place, among the same people.
    let mut mirrored: HashMap<(u8, LocationId, SimTime, Vec<PlayerId>), Vec<usize>> = HashMap::new();
    for (at, event) in list.iter().enumerate() {
        if let Some(group) = rules.of(event.kind).mirror {
            let mut people = event.actors.clone();
            people.sort_unstable();
            people.dedup();
            mirrored.entry((group, event.place, event.time, people)).or_default().push(at);
        }
    }
    let mut groups: Vec<Vec<usize>> = mirrored.into_values().filter(|members| members.len() > 1).collect();
    groups.sort();
    for members in groups {
        for at in &members { taken[*at] = true; }
        beats.push(beat(list, &members, BeatKind::Mirror, None, rules));
    }
    // Crowds and repeats: one kind of thing, the actor lists alike but for one place.
    let mut buckets: HashMap<(ChronicleKindId, Option<LocationId>, Option<(i32, Option<i32>)>), Vec<usize>> = HashMap::new();
    for (at, event) in list.iter().enumerate() {
        if taken[at] { continue; }
        // What follows a death is one crowd wherever and whenever in the aftermath it came.
        let place = if matches!(rules.of(event.kind).role, Role::Aftermath { .. }) { None } else { Some(event.place) };
        buckets.entry((event.kind, place, rules.of(event.kind).by_value.then_some((event.value, event.second)))).or_default().push(at);
    }
    let mut keys: Vec<_> = buckets.keys().copied().collect();
    keys.sort();
    for key in keys {
        let members = &buckets[&key];
        // Open groups: the exemplar's actors, the place that varies, and the members.
        struct Open { exemplar: usize, varies: Option<usize>, members: Vec<usize>, last: SimTime }
        let mut open: Vec<Open> = Vec::new();
        for at in members {
            let event = list[*at];
            let mut placed = false;
            for group in open.iter_mut() {
                let exemplar = list[group.exemplar];
                if exemplar.actors.len() != event.actors.len() { continue; }
                if key.1.is_some() && event.time.0.saturating_sub(group.last.0) > SCENE { continue; }
                let different: Vec<usize> = (0..event.actors.len()).filter(|place| exemplar.actors[*place] != event.actors[*place]).collect();
                let fits = match (different.as_slice(), group.varies) {
                    ([], _) => true,
                    ([place], None) => { group.varies = Some(*place); true }
                    ([place], Some(known)) => *place == known,
                    _ => false,
                };
                if fits { group.members.push(*at); group.last = event.time; placed = true; break; }
            }
            if !placed { open.push(Open { exemplar: *at, varies: None, members: vec![*at], last: event.time }); }
        }
        for group in open {
            if group.members.len() == 1 { continue; }
            for at in &group.members { taken[*at] = true; }
            // The same people doing the same thing in one minute are one thing recorded more than once (a lending told from each
            // party's record), not a thing that happened again.
            let one_moment = group.members.iter().all(|at| list[*at].time == list[group.members[0]].time);
            let kind = if group.varies.is_some() { BeatKind::Crowd } else if one_moment { BeatKind::Mirror } else { BeatKind::Repeat };
            beats.push(beat(list, &group.members, kind, group.varies.map(|place| u8::try_from(place).expect("a role place fits")), rules));
        }
    }
    for (at, _) in list.iter().enumerate() { if !taken[at] { beats.push(beat(list, &[at], BeatKind::Single, None, rules)); } }
    beats.sort_by_key(|beat| (beat.phase, beat.span.0, beat.lead));
    beats
}

fn beat(list: &[&Ev], members: &[usize], kind: BeatKind, varies: Option<u8>, rules: &Rules) -> Beat {
    let lead = members.iter().map(|at| list[*at]).max_by_key(|event| (event.score, std::cmp::Reverse(event.id))).expect("a beat has events");
    let mut events: Vec<EventId> = members.iter().map(|at| list[*at].id).collect();
    events.sort_unstable();
    let mut roster: Vec<PlayerId> = match varies {
        Some(place) => members.iter().filter_map(|at| list[*at].actors.get(usize::from(place)).copied()).collect(),
        None => members.iter().flat_map(|at| list[*at].actors.iter().copied()).collect(),
    };
    roster.sort_unstable();
    roster.dedup();
    let first = members.iter().map(|at| list[*at].time).min().expect("a beat has events");
    let last = members.iter().map(|at| list[*at].time).max().expect("a beat has events");
    // A crowd is worth its best member and a little for each of the rest; a repeat the same.
    let extra = i64::try_from(members.len().saturating_sub(1)).unwrap_or(i64::MAX).min(8) * lead.score / 16;
    Beat { phase: rules.of(lead.kind).phase, kind, lead: lead.id, lead_kind: lead.kind, place: lead.place, events, roster, varies, first_actor: lead.actors.first().copied(), marks: (lead.value, lead.second), span: (first, last), score: lead.score + extra, story: None }
}

/// Files bookkeeping under the scene it happened in: the same outing at the same place within a scene's reach of one of its events, or
/// the same person at the same place in the same minute as one.
fn attach_quiet(episodes: &mut [Episode], events: &[&Ev], members: &[Vec<usize>], quiet: &[Quiet]) {
    let mut outing: HashMap<(ExpeditionId, LocationId), Vec<(SimTime, usize)>> = HashMap::new();
    let mut minute: HashMap<(PlayerId, LocationId, SimTime), usize> = HashMap::new();
    for (scene, members) in members.iter().enumerate() {
        for at in members {
            let event = events[*at];
            if let Some(known) = event.outing { outing.entry((known, event.place)).or_default().push((event.time, scene)); }
            for actor in event.actors.iter().take(tuning::SCENE_ACTORS) { minute.entry((*actor, event.place, event.time)).or_insert(scene); }
        }
    }
    for held in outing.values_mut() { held.sort_unstable(); }
    for event in quiet {
        let mut scene = event.first.and_then(|first| minute.get(&(first, event.place, event.time)).copied());
        if scene.is_none() {
            if let Some(held) = event.outing.and_then(|known| outing.get(&(known, event.place))) {
                let at = held.partition_point(|(time, _)| *time < event.time);
                scene = [at.checked_sub(1), Some(at)].into_iter().flatten().filter_map(|at| held.get(at)).filter(|(time, _)| time.0.abs_diff(event.time.0) <= SCENE).min_by_key(|(time, scene)| (time.0.abs_diff(event.time.0), *scene)).map(|(_, scene)| *scene);
            }
        }
        if let Some(scene) = scene { episodes[scene].quiet.push(event.id); }
    }
}

/// A recognised story replaces the lines of the scene it summarises: the scene that holds most of its events takes it, and the beats
/// led by those events become one story beat.
fn absorb_stories(episodes: &mut [Episode], stories: &[StoryHit<'_>], rules: &Rules) {
    let mut home: HashMap<EventId, usize> = HashMap::new();
    for (scene, episode) in episodes.iter().enumerate() { for beat in &episode.beats { for event in &beat.events { home.insert(*event, scene); } } }
    for (index, story) in stories.iter().enumerate() {
        let mut held: HashMap<usize, usize> = HashMap::new();
        for event in story.evidence { if let Some(scene) = home.get(event) { *held.entry(*scene).or_default() += 1; } }
        let Some((scene, count)) = held.into_iter().max_by_key(|(scene, count)| (*count, std::cmp::Reverse(*scene))) else { continue; };
        // A story spread over many scenes belongs to none of them: it is told on its own.
        if count * 2 < story.evidence.len() { continue; }
        let episode = &mut episodes[scene];
        let (absorbed, kept): (Vec<Beat>, Vec<Beat>) = std::mem::take(&mut episode.beats).into_iter().partition(|beat| beat.story.is_none() && story.evidence.contains(&beat.lead) && !rules.of(beat.lead_kind).must_tell);
        episode.beats = kept;
        if absorbed.is_empty() { continue; }
        let lead = absorbed.iter().max_by_key(|beat| (beat.score, std::cmp::Reverse(beat.lead))).expect("some beat was absorbed");
        let mut events: Vec<EventId> = absorbed.iter().flat_map(|beat| beat.events.iter().copied()).collect();
        events.sort_unstable();
        let mut roster: Vec<PlayerId> = absorbed.iter().flat_map(|beat| beat.roster.iter().copied()).collect();
        roster.sort_unstable();
        roster.dedup();
        let story_beat = Beat {
            phase: lead.phase, kind: BeatKind::Story, lead: lead.lead, lead_kind: lead.lead_kind, place: lead.place, events, roster, varies: None, first_actor: lead.first_actor, marks: lead.marks,
            span: (absorbed.iter().map(|beat| beat.span.0).min().expect("some"), absorbed.iter().map(|beat| beat.span.1).max().expect("some")),
            score: absorbed.iter().map(|beat| beat.score).max().expect("some"), story: Some(index),
        };
        // The stage lines it replaces wait behind it: they are kept in the scene's count, not told.
        episode.beats.push(story_beat);
        episode.beats.sort_by_key(|beat| (beat.phase, beat.span.0, beat.lead));
        episode.score = worth(episode.beats.iter().map(|beat| beat.score));
    }
}

/// Whose story a scene is.
fn subject_of(episode: &Episode) -> Subject {
    match &episode.shape {
        Shape::Death { dead } => Subject::Person(dead[0]),
        Shape::Theft { thief } => Subject::Person(*thief),
        Shape::Liaison { pair } | Shape::Duels { pair } => Subject::Pair(pair.0, pair.1),
        Shape::Founding { band } => Subject::Band(*band),
        Shape::March { place } => Subject::Place(*place),
        Shape::Other => episode.cast.first().map_or(Subject::Place(episode.place), |who| Subject::Person(*who)),
    }
}

/// Joins scenes about one subject into stories: the same pair and kind of thing within the pair window, the same person and kind within
/// the person window, the same place of a march or the same band within theirs. A scene of another subject that shares its subject's person
/// and follows from it is part of it too. Threads are in the order of their first scene.
fn join_threads(episodes: &[Episode], rules: &Rules) -> Vec<Thread> {
    let subjects: Vec<Subject> = episodes.iter().map(subject_of).collect();
    let mut sets = Sets::new(episodes.len());
    let mut last: HashMap<(Subject, u8), usize> = HashMap::new();
    for (at, episode) in episodes.iter().enumerate() {
        let window = match subjects[at] {
            Subject::Pair(..) => tuning::PAIR_DAYS,
            Subject::Person(_) => tuning::PERSON_DAYS,
            Subject::Place(_) => tuning::PLACE_DAYS,
            Subject::Band(_) => tuning::PAIR_DAYS,
        };
        // Scenes that are nothing in particular are not one story for happening to the same person.
        if matches!(episode.shape, Shape::Other) { continue; }
        if let Some(before) = last.insert((subjects[at], episode.shape.family()), at) {
            if episode.span.0 .0.saturating_sub(episodes[before].span.1 .0) <= window * DAY { sets.join(at, before, tuning::STORY_SCENES); }
        }
    }
    let mut slot: HashMap<u32, usize> = HashMap::new();
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for at in 0..episodes.len() {
        let root = sets.find(at as u32);
        let group = *slot.entry(root).or_insert_with(|| { groups.push(Vec::new()); groups.len() - 1 });
        groups[group].push(at);
    }
    groups.into_iter().map(|scenes| thread(episodes, &subjects, scenes, rules)).collect()
}

fn thread(episodes: &[Episode], subjects: &[Subject], scenes: Vec<usize>, rules: &Rules) -> Thread {
    let best = *scenes.iter().max_by_key(|at| (episodes[**at].score, std::cmp::Reverse(**at))).expect("a thread has scenes");
    let lead = &episodes[best];
    let mut beats: Vec<Beat> = scenes.iter().flat_map(|at| episodes[*at].beats.iter().cloned()).collect();
    beats = series(beats, rules);
    beats = gatherings(beats, rules);
    beats.sort_by_key(told_order);
    let score = worth(scenes.iter().map(|at| episodes[*at].score));
    let mut cast: Vec<PlayerId> = lead.cast.clone();
    for at in &scenes { for who in &episodes[*at].cast { if !cast.contains(who) && cast.len() < 8 { cast.push(*who); } } }
    let span = (scenes.iter().map(|at| episodes[*at].span.0).min().expect("scenes"), scenes.iter().map(|at| episodes[*at].span.1).max().expect("scenes"));
    Thread { subject: subjects[best], shape: lead.shape.clone(), turning: lead.turning, turning_time: lead.turning_time, episodes: scenes, score, cast, beats, span }
}

/// The same kind of thing done by the same person in several beats of one story is one beat: how many times, over what days, and the
/// most notable of them. A thing recorded from each side is one thing among the same two people.
fn series(beats: Vec<Beat>, rules: &Rules) -> Vec<Beat> {
    let mut at: HashMap<(ChronicleKindId, Vec<PlayerId>), Vec<usize>> = HashMap::new();
    for (index, beat) in beats.iter().enumerate() {
        // What the value tells apart is never one thing done again, unless the kind says its repeats are one line.
        let rule = rules.of(beat.lead_kind);
        if rule.by_value && !rule.folds_in_story { continue; }
        let who: Vec<PlayerId> = match (beat.kind, beat.first_actor) {
            (BeatKind::Single | BeatKind::Repeat, Some(first)) => vec![first],
            (BeatKind::Mirror, _) => beat.roster.clone(),
            _ => continue,
        };
        at.entry((beat.lead_kind, who)).or_default().push(index);
    }
    let mut folded = vec![false; beats.len()];
    let mut out: Vec<Beat> = Vec::new();
    let mut groups: Vec<Vec<usize>> = at.into_values().filter(|members| members.len() > 1).collect();
    groups.sort();
    for members in groups {
        let lead = members.iter().map(|index| &beats[*index]).max_by_key(|beat| (beat.score, std::cmp::Reverse(beat.lead))).expect("a series has beats");
        let mut events: Vec<EventId> = members.iter().flat_map(|index| beats[*index].events.iter().copied()).collect();
        events.sort_unstable();
        let mut roster: Vec<PlayerId> = members.iter().flat_map(|index| beats[*index].roster.iter().copied()).collect();
        roster.sort_unstable();
        roster.dedup();
        for index in &members { folded[*index] = true; }
        out.push(Beat {
            phase: lead.phase, kind: BeatKind::Series, lead: lead.lead, lead_kind: lead.lead_kind, place: lead.place, events, roster, varies: None, first_actor: lead.first_actor, marks: lead.marks,
            span: (members.iter().map(|index| beats[*index].span.0).min().expect("some"), members.iter().map(|index| beats[*index].span.1).max().expect("some")),
            score: lead.score + members.len().min(8) as i64 * lead.score / 16, story: None,
        });
    }
    out.extend(beats.into_iter().enumerate().filter(|(index, _)| !folded[*index]).map(|(_, beat)| beat));
    out
}

/// The same single act by many different people over a story, of a kind whose act is joining one thing (a band, a guild), is one crowd
/// beat: who joined, the first day to the last. Only acts done by one person alone are gathered, and only where the thing they joined
/// is the same.
fn gatherings(beats: Vec<Beat>, rules: &Rules) -> Vec<Beat> {
    let mut at: HashMap<(ChronicleKindId, (i32, Option<i32>)), Vec<usize>> = HashMap::new();
    for (index, beat) in beats.iter().enumerate() {
        let rule = rules.of(beat.lead_kind);
        if beat.kind == BeatKind::Single && matches!(rule.role, Role::Founding) && rule.by_value && beat.roster.len() == 1 {
            at.entry((beat.lead_kind, beat.marks)).or_default().push(index);
        }
    }
    let mut gathered = vec![false; beats.len()];
    let mut out: Vec<Beat> = Vec::new();
    let mut groups: Vec<Vec<usize>> = at.into_values().filter(|members| members.len() > 1).collect();
    groups.sort();
    for members in groups {
        let lead = members.iter().map(|index| &beats[*index]).max_by_key(|beat| (beat.score, std::cmp::Reverse(beat.lead))).expect("a gathering has beats");
        let mut events: Vec<EventId> = members.iter().flat_map(|index| beats[*index].events.iter().copied()).collect();
        events.sort_unstable();
        let mut roster: Vec<PlayerId> = members.iter().flat_map(|index| beats[*index].roster.iter().copied()).collect();
        roster.sort_unstable();
        roster.dedup();
        for index in &members { gathered[*index] = true; }
        out.push(Beat {
            phase: lead.phase, kind: BeatKind::Crowd, lead: lead.lead, lead_kind: lead.lead_kind, place: lead.place, events, roster, varies: Some(0), first_actor: lead.first_actor, marks: lead.marks,
            span: (members.iter().map(|index| beats[*index].span.0).min().expect("some"), members.iter().map(|index| beats[*index].span.1).max().expect("some")),
            score: lead.score + members.len().min(8) as i64 * lead.score / 16, story: None,
        });
    }
    out.extend(beats.into_iter().enumerate().filter(|(index, _)| !gathered[*index]).map(|(_, beat)| beat));
    out
}

#[cfg(test)]
mod tests;
