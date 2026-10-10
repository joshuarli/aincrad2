//! Battle storylets: authored recognizers of story shapes in a finished Log.
//!
//! An observe storylet starts from each event of its anchor kind, casts its roles from
//! that event's participants and their sides, checks typed predicates over the cast and
//! the Log, and yields a match the reader turns into a beat. Matching only reads: it is
//! given the same `Source` as the narrator and has nothing through which to reach a battle.
//!
//! The whole vocabulary is closed and lives here: role sources ([`RoleSource`]), event
//! qualifiers ([`Qualifier`]), predicates over the cast ([`Require`]) and predicates over
//! time ([`Temporal`]). An author can combine them but never write an expression.

use a2_battle::ids::*;
use a2_battle::record::{Degree, EVENT_KINDS, Event, EventKind};
use a2_battle::setup::{SideResult, Subject};
use a2_battle::Condition;
use serde::{Deserialize, Serialize};

use crate::pack::{KeyId, Role, roles};
use crate::reading::Source;

/// Most roles one storylet may cast: the people a single sentence can keep apart.
pub const MAX_ROLES: usize = 4;
/// Most combatants tried for one role cast from a side. With `MAX_ROLES` this bounds the
/// work one anchor can cost whatever the size of the fight.
pub const MAX_CANDIDATES: usize = 16;
/// How far up the causal chain the blow behind a consequence is looked for.
const CAUSE_DEPTH: usize = 12;

/// What a storylet may do. A narration pack holds only observers: storylets that read a
/// finished Log and write a beat, with no way to act on a fight.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum StoryletKind {
    Observe,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Storylet {
    pub name: String,
    pub kind: StoryletKind,
    /// Matching starts from each event this fits.
    pub anchor: Pattern,
    /// At most `MAX_ROLES`; role `n` fills the `n`th person slot of the beat.
    pub roles: Vec<CastRole>,
    pub requires: Vec<Require>,
    pub temporal: Vec<Temporal>,
    /// Base significance of the beat, 0..=1000.
    pub weight: i32,
    /// The phrase key that realizes the beat. No prose lives in a storylet.
    pub present: KeyId,
    /// Storylets, by index, whose reading of a moment this one replaces: where both find
    /// the same anchor about the same people, only this one is told.
    pub supersedes: Vec<u16>,
}

/// An event kind, optionally narrowed by a qualifier that kind supports and by a tag its
/// technique must carry.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Pattern {
    /// `EventKind::index` of the kind.
    pub kind: u8,
    pub qualifier: Option<Qualifier>,
    /// The technique the event belongs to, as [`technique`] finds it, carries this tag.
    pub tagged: Option<TagId>,
}

/// What can be asked of a single event beyond its kind.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Qualifier {
    /// `attack-resolved`: the blow at least grazed.
    Landed,
    /// `attack-resolved`: the blow missed.
    Missed,
    /// `action-intent-observed`: the watcher could tell when it would land.
    Timed,
    /// `fact-learned`: what was seen replaced something held on another's word.
    Overturning,
    /// `part-condition-changed`: the part stopped working, having worked until then.
    Broken,
    Turned,
    /// `item-dropped`: a carried weapon, rather than armor or a natural appendage.
    Weapon,
}

impl Qualifier {
    pub const NAMES: [(&'static str, Qualifier); 7] = [("landed", Qualifier::Landed), ("missed", Qualifier::Missed), ("timed", Qualifier::Timed), ("overturning", Qualifier::Overturning), ("broken", Qualifier::Broken), ("turned", Qualifier::Turned), ("weapon", Qualifier::Weapon)];

    /// The event kind key this qualifier narrows.
    pub fn kind(self) -> &'static str {
        match self {
            Qualifier::Landed | Qualifier::Missed => "attack-resolved",
            Qualifier::Timed => "action-intent-observed",
            Qualifier::Overturning => "fact-learned",
            Qualifier::Broken => "part-condition-changed",
            Qualifier::Turned => "tide-changed",
            Qualifier::Weapon => "item-dropped",
        }
    }

    fn holds(self, kind: &EventKind) -> bool {
        match (self, kind) {
            (Qualifier::Landed, EventKind::AttackResolved { degree, .. }) => *degree >= Degree::Graze,
            (Qualifier::Missed, EventKind::AttackResolved { degree, .. }) => *degree == Degree::Miss,
            (Qualifier::Timed, EventKind::ActionIntentObserved { eta, .. }) => eta.is_some(),
            (Qualifier::Overturning, EventKind::FactLearned { overturned, .. }) => overturned.is_some(),
            (Qualifier::Broken, EventKind::PartConditionChanged { from, to, .. }) => *from < Condition::Crippled && *to >= Condition::Crippled,
            _ => false,
        }
    }
}

impl Pattern {
    fn fits(&self, source: Source<'_>, position: usize) -> bool {
        let kind = &source.log.events[position].kind;
        kind.index() == usize::from(self.kind) && self.qualifier.is_none_or(|qualifier| match qualifier {
            Qualifier::Turned => crate::tempo::turned(source,&source.log.events[position]),
            Qualifier::Weapon => matches!(kind, EventKind::ItemDropped {equipment,..} if !source.pack.equipment[equipment.index()].natural && matches!(source.pack.equipment[equipment.index()].kind,a2_battle::pack::EquipKind::Weapon(_))),
            _ => qualifier.holds(kind),
        })
            && self.tagged.is_none_or(|tag| tagged(source, position, tag))
    }
}

#[cfg(test)]
mod weapon_drop_tests {
    use super::*;
    use a2_battle::pack::{ArmorDef, BattlePack, EquipKind, EquipmentDef, WeaponDef};
    use a2_battle::record::Log;
    use a2_battle::setup::{Arena, Limits, Setup};

    #[test]
    fn disarming_evidence_excludes_dropped_armor_and_natural_sources() {
        let equipment=|kind,natural|EquipmentDef {name:String::new(),slot:EquipSlot(0),kind,integrity:100,encumbrance:0,abilities:Vec::new(),modifiers:Vec::new(),tags:Vec::new(),natural,mirrors:None};
        let pack=BattlePack {equipment:vec![equipment(EquipKind::Weapon(WeaponDef::default()),false),equipment(EquipKind::Armor(ArmorDef::default()),false),equipment(EquipKind::Weapon(WeaponDef::default()),true)],..BattlePack::default()};
        let setup=Setup {seed:1,limits:Limits {max_events:100,max_ticks:100},arena:Arena::default(),sides:Vec::new(),combatants:Vec::new(),script:Vec::new(),opening:None};
        let dossier=crate::dossier::Dossier::default();
        let text=crate::pack::NarrationPack::default();
        let mut log=Log::default();
        for index in 0..3 {
            log.events.push(Event {id:EventId(index),tick:0,kind:EventKind::ItemDropped {actor:ActorId(0),equipment:EquipmentId(index as u16),slot:EquipSlot(0)},cause:None});
        }
        let source=Source {pack:&pack,text:&text,setup:&setup,dossier:&dossier,log:&log,trace:None};
        let pattern=Pattern {kind:log.events[0].kind.index() as u8,qualifier:Some(Qualifier::Weapon),tagged:None};
        assert!(pattern.fits(source,0));
        assert!(!pattern.fits(source,1),"losing armor cannot prove a weapon loss");
        assert!(!pattern.fits(source,2),"a natural source is anatomy, not a carried weapon");
    }
}

/// Whether an event is tagged: its technique carries the tag, or the status it puts on
/// or lifts does, or the part it happens to does.
fn tagged(source: Source<'_>, position: usize, tag: TagId) -> bool {
    let pack = source.pack;
    if technique(source, position).is_some_and(|ability| pack.abilities[ability.index()].tags.contains(&tag)) { return true; }
    match source.log.events[position].kind {
        EventKind::StatusApplied { status, .. } | EventKind::StatusExpired { status, .. } => pack.statuses[status.index()].tags.contains(&tag),
        EventKind::PartConditionChanged { actor, part, .. } | EventKind::PartSevered { actor, part, .. } =>
            source.body(actor).is_some_and(|body| body.parts[part.index()].tags.contains(&tag)),
        _ => false,
    }
}


#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct CastRole {
    pub name: String,
    pub from: RoleSource,
}

/// Where a role's combatant comes from. Every source starts at the anchor event or at a
/// role bound before it, so a cast is always found by walking outward from one event.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum RoleSource {
    /// The anchor's own participants, as [`participants`] names them.
    EventActor,
    EventTarget,
    EventOther,
    /// Another member of the side of an earlier role.
    AllyOf(u8),
    /// A member of a side opposed to an earlier role's.
    EnemyOf(u8),
    /// A member of the side the battle the anchor belongs to was won by, or lost by.
    WinningSide,
    LosingSide,
    OpeningAdvantage,
}

/// A predicate over the bound cast and the Log. Roles are indices into `Storylet::roles`.
/// "At the anchor" means with every event before the anchor applied and the anchor not yet.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Require {
    /// No earlier event fits the anchor pattern.
    FirstOfKind,
    SameSide(u8, u8),
    DifferentSide(u8, u8),
    /// The two roles are different combatants.
    Distinct(u8, u8),
    /// The role's vitality was in the lowest health band at the anchor.
    Desperate(u8),
    /// The role was fighting at the anchor and nobody else of its side was.
    LastStanding(u8),
    /// More enemies than members of the role's own side were fighting at the anchor.
    Outnumbered(u8),
    /// The role was down, dead or gone from the field at the anchor.
    OutOfFight(u8),
    SideWon(u8),
    /// The role's side was resolved as anything but a win or a stalemate.
    SideLost(u8),
    /// The role had been wounded or downed before the anchor, or was desperate at it.
    WasEndangered(u8),
    /// The role did not die in the battle.
    Survived(u8),
    /// The role died in the battle.
    Fell(u8),
    /// The anchor is a blow whose degree lies in this range, inclusive.
    Degree(Degree, Degree),
    /// At some point before the anchor the first role stood at least this many health
    /// bands below the second.
    Trailed(u8, u8, u8),
    /// The role knew the look of the anchor's technique by then: came in sure of it, or
    /// became sure of it earlier in this fight.
    Knew(u8),
    /// The role is of a kind that carries this tag.
    Tagged(u8, TagId),
    /// The opening surprised this role's side.
    Surprised(u8),
    HadDrop(u8),
    NeverRecovered(u8),
    FirstStrike(u8),
    /// This role's deed recovered the lead, which never returned to the opposing band.
    SustainedTurn(u8),
    /// The second role had the largest named friendly morale lift caused by the anchor's deed.
    LargestLift(u8, u8),
    HeartenedBlow(u8),
    WasExultant(u8),
    CorneredReturned(u8),
    /// Continuous cover lasted until the second role was tended, died, or the fight ended.
    CoveredToEnd(u8, u8),
    /// An in-time switch's first landed blow finished or crippled; a late one took harm.
    SwitchFinish(bool),
    /// The role's side fled with more than half its maximum vitality still present.
    NerveFirst(u8),
    TurnsAtLeast(u16),
    Shape(crate::tempo::Shape),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Relation {
    /// Earlier in the log than the anchor, no more than `ticks` before it.
    Before,
    /// Later in the log than the anchor, no more than `ticks` after it.
    After,
    /// Either side of the anchor, no more than `ticks` away.
    Within,
    /// Nowhere in the log (the anchor itself aside).
    Never,
}

/// A predicate over events around the anchor. `on` is who the event happened to and `by`
/// who did it, as [`participants`] names them.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Temporal {
    pub relation: Relation,
    /// The window, in ticks; the whole fight on that side of the anchor when absent.
    pub ticks: Option<u32>,
    pub pattern: Pattern,
    pub on: Option<u8>,
    pub by: Option<u8>,
    /// How many fitting events are needed at least. Ignored by `Never`.
    pub count: u16,
    /// Only events of the technique the anchor belongs to fit.
    pub same_technique: bool,
}

impl Require {
    /// The latest-declared role the predicate reads, if it reads any.
    fn needs(&self) -> Option<u8> {
        match *self {
            Require::FirstOfKind | Require::Degree(..) | Require::SwitchFinish(_) | Require::TurnsAtLeast(_) | Require::Shape(_) => None,
            Require::SameSide(a, b) | Require::DifferentSide(a, b) | Require::Distinct(a, b) | Require::Trailed(a, b, _) | Require::LargestLift(a, b) | Require::CoveredToEnd(a,b) => Some(a.max(b)),
            Require::Desperate(role) | Require::LastStanding(role) | Require::Outnumbered(role) | Require::OutOfFight(role) | Require::SideWon(role) | Require::SideLost(role)
            | Require::Surprised(role) | Require::HadDrop(role) | Require::NeverRecovered(role) | Require::FirstStrike(role) | Require::SustainedTurn(role) | Require::HeartenedBlow(role) | Require::WasExultant(role) | Require::CorneredReturned(role) | Require::NerveFirst(role) | Require::WasEndangered(role) | Require::Survived(role) | Require::Fell(role) | Require::Knew(role) | Require::Tagged(role, _) => Some(role),
        }
    }
}

impl Temporal {
    fn needs(&self) -> Option<u8> { match (self.on, self.by) { (Some(on), Some(by)) => Some(on.max(by)), (role, None) | (None, role) => role } }
}

/// Which of `event-actor`, `event-target` and `event-other` events of this kind can supply.
pub fn anchor_slots(key: &str) -> [bool; 3] {
    match key {
        "opening" | "battle-started" | "battle-ended" | "side-resolved" | "objective-met" | "zone-changed" => [false, false, false],
        "intercepted" | "switched" => [true, true, true],
        // The one who dropped it, and whoever's blow made them.
        "item-dropped" => [true, true, false],
        key if roles(key).iter().any(|(_, role)| *role == Role::Target) => [true, true, false],
        _ => [true, false, false],
    }
}

/// The technique an event belongs to: the one it names, or the one behind the nearest
/// cause that names one. A wound, a status or a stagger belongs to the blow that made it.
pub fn technique(source: Source<'_>, position: usize) -> Option<AbilityId> {
    let events = &source.log.events;
    let mut at = Some(position);
    for _ in 0..=CAUSE_DEPTH {
        let event = &events[at?];
        match event.kind {
            EventKind::ActionStarted { ability, .. } | EventKind::ActionInterrupted { ability, .. } | EventKind::ActionResolved { ability, .. } | EventKind::ActionLaunched { ability, .. } | EventKind::AttackResolved { ability, .. }
            | EventKind::SpeechAct { ability, .. } | EventKind::Reacted { ability, .. } => return Some(ability),
            EventKind::ActionIntentObserved { ability: Some(ability), .. } => return Some(ability),
            _ => at = event.cause.and_then(|cause| source.index_of(cause)),
        }
    }
    None
}

/// Who an event involves. `actor`, `target` and `other` follow the phrase role table of
/// the kind; `on` and `by` are the same people named by what happened: whom it happened
/// to, and who did it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Participants {
    pub actor: Option<ActorId>,
    pub target: Option<ActorId>,
    pub other: Option<ActorId>,
    pub on: Option<ActorId>,
    pub by: Option<ActorId>,
}

/// The participants of the event at `position`. Where the event does not itself name who
/// caused it (a wound, a dropped weapon, a failing limb), the agent is whoever struck the
/// blow found by walking its causal parents.
pub fn participants(source: Source<'_>, position: usize) -> Participants {
    let events = &source.log.events;
    let agent = || {
        let mut cause = events[position].cause;
        for _ in 0..CAUSE_DEPTH {
            let at = source.index_of(cause?)?;
            match events[at].kind {
                EventKind::AttackResolved { attacker, .. } => return Some(attacker),
                EventKind::DamageApplied { by: Some(by), .. } => return Some(by),
                _ => cause = events[at].cause,
            }
        }
        None
    };
    let doing = |actor: ActorId, target: Option<ActorId>| Participants { actor: Some(actor), target, other: None, on: target, by: Some(actor) };
    let suffering = |actor: ActorId, by: Option<ActorId>| Participants { actor: Some(actor), target: by, other: None, on: Some(actor), by };
    let harmed = |by: Option<ActorId>, target: ActorId| Participants { actor: by, target: Some(target), other: None, on: Some(target), by };
    match events[position].kind {
        EventKind::AttackResolved { attacker, target, .. } => harmed(Some(attacker), target),
        EventKind::DamageApplied { target, by, .. } => harmed(by.or_else(agent), target),
        EventKind::WoundCreated { target, .. } => harmed(agent(), target),
        EventKind::PartDestroyed {actor,by,..} | EventKind::BossDefeated {actor,by,..} | EventKind::PartSevered { actor, by, .. } => harmed(by.or_else(agent), actor),
        EventKind::GuardResolved { defender, attacker, .. } => suffering(defender, Some(attacker)),
        EventKind::ActionStarted { actor, target, .. } | EventKind::SpeechAct { actor, target, .. } => doing(actor, target),
        EventKind::DefeatReported {actor,defeated,..}=>doing(actor,Some(defeated)),
        EventKind::ActionResolved { actor, .. } | EventKind::ActionLaunched { actor, .. } | EventKind::AnatomyChanged { actor, .. } | EventKind::AnatomyObserved { actor, .. } => doing(actor, None),
        EventKind::Reacted { actor, against: target, .. } | EventKind::Engaged { actor, with: target } | EventKind::Disengaged { actor, from: target } | EventKind::MercyShown { actor, to: target } => doing(actor, Some(target)),
        EventKind::ActionIntentObserved { observer, source: watched, .. } => doing(observer, Some(watched)),
        EventKind::ActionInterrupted { actor, by, .. } | EventKind::StatusApplied { actor, by, .. } | EventKind::Downed { actor, by } | EventKind::Died { actor, by } | EventKind::Summoned { actor, by } => suffering(actor, by.or_else(agent)),
        EventKind::Stabilized { actor, by } | EventKind::Treated { actor, by, .. } | EventKind::TempoGranted { actor, by } | EventKind::SurrenderRefused { actor, by } | EventKind::Caught { actor, by } => suffering(actor, Some(by)),
        EventKind::PartConditionChanged { actor, .. } | EventKind::ItemDropped { actor, .. } => suffering(actor, agent()),
        EventKind::Intercepted { protector, protected, attacker } => Participants { actor: Some(protector), target: Some(protected), other: Some(attacker), on: Some(protected), by: Some(protector) },
        EventKind::ArmorDamaged { actor, .. } | EventKind::WeaponWorn { actor, .. } | EventKind::EnteredHurt { actor, .. } | EventKind::WeaponDrawn {actor,..} | EventKind::ItemRecovered { actor, .. } | EventKind::StatusExpired { actor, .. } | EventKind::GaugeChanged { actor, .. } | EventKind::MoraleStateChanged { actor, .. }
        | EventKind::Moved { actor, .. } | EventKind::Fled { actor } | EventKind::Routed { actor } | EventKind::Surrendered { actor } | EventKind::TriggerCapped { actor } | EventKind::ItemUsed { actor, .. }
        | EventKind::IntentRejected { actor, .. } | EventKind::FactLearned { actor, .. } | EventKind::Left { actor, .. } => Participants { actor: Some(actor), target: None, other: None, on: Some(actor), by: agent() },
        EventKind::ScriptEvent { actor, .. } => Participants { actor, target: None, other: None, on: actor, by: None },
        EventKind::Switched {actor,partner,enemy,..} => Participants {actor:Some(actor),target:Some(partner),other:Some(enemy),on:Some(partner),by:Some(actor)},
        EventKind::Covered {actor,target,..} => doing(actor,Some(target)),
        EventKind::NerveTest {actor,..} => suffering(actor,None),
        EventKind::Deed {actor,target,..} => doing(actor,Some(target)),
        EventKind::PhaseEntered {actor,..} | EventKind::SecondWind {actor,..} | EventKind::FirstMove {actor,..} => doing(actor,None),
        EventKind::TideChanged {by,..} => Participants {actor:by,..Participants::default()},
        EventKind::Opening {..} | EventKind::BattleStarted | EventKind::BattleEnded { .. } | EventKind::SideResolved { .. } | EventKind::ObjectiveMet { .. } | EventKind::ZoneChanged { .. } => Participants::default(),
    }
}

/// Causal parents are bounded even for synthetic logs with an invalid cycle.
fn descends_from(source:Source<'_>,mut event:EventId,ancestor:EventId)->bool {
    for _ in 0..=CAUSE_DEPTH {
        if event==ancestor {return true;}
        let Some(parent)=source.log.get(event).and_then(|event|event.cause) else {return false;};
        event=parent;
    }
    false
}

/// One combatant's course through the fight, as far as predicates ask about it.
struct Course {
    actor: ActorId,
    side: SideId,
    vitality_max: i32,
    /// `(position, vitality once that event is applied)`, ascending; the first entry is the opening value.
    vitality: Vec<(usize, i32)>,
    /// `(position, fighting once that event is applied)`, ascending.
    fighting: Vec<(usize, bool)>,
    /// Position of the first wound or fall.
    first_hurt: Option<usize>,
    died: bool,
}

fn course_mut(courses: &mut [Course], actor: ActorId) -> Option<&mut Course> {
    courses.binary_search_by_key(&actor, |course| course.actor).ok().map(|at| &mut courses[at])
}

/// One recognized shape: the storylet, where it was found, and who plays its roles.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Match {
    pub storylet: u16,
    /// Position of the anchor event in the log.
    pub anchor: usize,
    /// One combatant per role, in role order.
    pub cast: Vec<ActorId>,
    /// The anchor and every event a temporal predicate counted, ascending.
    pub evidence: Vec<EventId>,
    pub span: (u32, u32),
}

/// A finished Log indexed for storylet matching: event positions by kind and each
/// combatant's course, so a predicate never scans the whole log.
pub struct Matcher<'a> {
    source: Source<'a>,
    /// Positions of the events of each kind, ascending.
    by_kind: Vec<Vec<usize>>,
    /// Ascending by actor id.
    courses: Vec<Course>,
    results: Vec<(SideId, SideResult)>,
}

impl<'a> Matcher<'a> {
    /// Indexes the log. The opening vitality of each combatant is `(actor, current, maximum)`.
    pub fn new(source: Source<'a>, opening: &[(ActorId, i32, i32)]) -> Matcher<'a> {
        let pack = source.pack;
        let events = &source.log.events;
        let mut courses: Vec<Course> = source.entrants().map(|combatant| {
            let (current, max) = opening.iter().find(|(actor, _, _)| *actor == combatant.id).map_or((1, 1), |&(_, current, max)| (current, max.max(1)));
            Course { actor: combatant.id, side: combatant.side, vitality_max: max, vitality: vec![(0, current)], fighting: vec![(0, true)], first_hurt: None, died: false }
        }).collect();
        courses.sort_by_key(|course| course.actor);
        let mut by_kind: Vec<Vec<usize>> = vec![Vec::new(); EVENT_KINDS];
        let mut results = Vec::new();
        for (position, event) in events.iter().enumerate() {
            by_kind[event.kind.index()].push(position);
            match event.kind {
                EventKind::DamageApplied { target, vitality, .. } => if let Some(course) = course_mut(&mut courses, target) {
                    let now = (course.vitality.last().map_or(0, |last| last.1) - vitality).max(0);
                    course.vitality.push((position, now));
                },
                EventKind::GaugeChanged { actor, gauge, from, to } if gauge == pack.core.vitality => if let Some(course) = course_mut(&mut courses, actor) {
                    let now = (course.vitality.last().map_or(0, |last| last.1) + to - from).max(0);
                    course.vitality.push((position, now));
                },
                EventKind::WoundCreated { target, .. } => if let Some(course) = course_mut(&mut courses, target) { course.first_hurt.get_or_insert(position); },
                EventKind::Downed { actor, .. } => if let Some(course) = course_mut(&mut courses, actor) { course.first_hurt.get_or_insert(position); course.fighting.push((position, false)); },
                EventKind::Died { actor, .. } => if let Some(course) = course_mut(&mut courses, actor) { course.died = true; course.fighting.push((position, false)); },
                EventKind::Fled { actor } | EventKind::Surrendered { actor } | EventKind::Left { actor, .. } => if let Some(course) = course_mut(&mut courses, actor) { course.fighting.push((position, false)); },
                // Losing the downed state is how the log shows someone got back up.
                EventKind::StatusExpired { actor, status, .. } if Some(status) == pack.core.downed => if let Some(course) = course_mut(&mut courses, actor) && !course.died { course.fighting.push((position, true)); },
                EventKind::SideResolved { side, result } => results.push((side, result)),
                _ => {}
            }
        }
        Matcher { source, by_kind, courses, results }
    }

    /// Indexes the log, reading opening vitality from the engine's own opening state.
    pub fn open(source: Source<'a>) -> Matcher<'a> {
        let opening = source.opening();
        let vitality = source.pack.core.vitality.index();
        let vitals: Vec<(ActorId, i32, i32)> = opening.state().actors.iter().map(|fighter| (fighter.id, fighter.gauges[vitality].cur, fighter.gauges[vitality].max)).collect();
        Matcher::new(source, &vitals)
    }

    fn course(&self, actor: ActorId) -> Option<&Course> { self.courses.binary_search_by_key(&actor, |course| course.actor).ok().map(|at| &self.courses[at]) }
    fn event(&self, position: usize) -> &'a Event { &self.source.log.events[position] }

    /// The last value recorded strictly before `position`.
    fn at<T: Copy>(track: &[(usize, T)], position: usize) -> Option<T> {
        let upto = track.partition_point(|(at, _)| *at < position);
        // The opening value stands at position 0 and holds for an anchor there too.
        track.get(upto.max(1) - 1).map(|entry| entry.1)
    }

    fn fighting(&self, actor: ActorId, position: usize) -> bool { self.course(actor).and_then(|course| Self::at(&course.fighting, position)).unwrap_or(false) }

    fn desperate(&self, actor: ActorId, position: usize) -> bool {
        let bands = i32::from(self.source.pack.rules.health_bands.max(1));
        self.course(actor).is_some_and(|course| Self::at(&course.vitality, position).is_some_and(|vitality| vitality * bands <= course.vitality_max))
    }

    /// The health band the actor stood in at `position`: 1 is the lowest, the one `desperate` names.
    fn band(&self, actor: ActorId, position: usize) -> Option<i32> {
        let bands = i32::from(self.source.pack.rules.health_bands.max(1));
        let course = self.course(actor)?;
        let vitality = Self::at(&course.vitality, position)?;
        (1..=bands).find(|band| vitality * bands <= course.vitality_max * band).or(Some(bands))
    }

    fn result(&self, actor: ActorId) -> Option<SideResult> {
        let side = self.course(actor)?.side;
        self.results.iter().find(|(known, _)| *known == side).map(|(_, result)| *result)
    }

    /// Members of sides for which `wanted` holds of `(side, actor)`, ascending by id, capped.
    fn members(&self, taken: &[ActorId], wanted: impl Fn(SideId, ActorId) -> bool) -> Vec<ActorId> {
        self.courses.iter().filter(|course| wanted(course.side, course.actor) && !taken.contains(&course.actor)).map(|course| course.actor).take(MAX_CANDIDATES).collect()
    }

    /// Who may play role `role` of `storylet` at the anchor at `anchor`, given the roles
    /// bound so far (`cast[n]` plays role `n`). Ascending by id, never more than
    /// `MAX_CANDIDATES`; a combatant already cast is not offered a second role from a side.
    pub fn candidates(&self, storylet: &Storylet, role: usize, anchor: usize, cast: &[ActorId]) -> Vec<ActorId> {
        let people = participants(self.source, anchor);
        let side_of = |role: u8| cast.get(usize::from(role)).and_then(|actor| self.course(*actor)).map(|course| course.side);
        let won = |side: SideId| self.results.iter().any(|(known, result)| *known == side && *result == SideResult::Won);
        let lost = |side: SideId| self.results.iter().any(|(known, result)| *known == side && !matches!(result, SideResult::Won | SideResult::Stalemate));
        match storylet.roles[role].from {
            RoleSource::EventActor => people.actor.into_iter().collect(),
            RoleSource::EventTarget => people.target.into_iter().collect(),
            RoleSource::EventOther => people.other.into_iter().collect(),
            RoleSource::AllyOf(of) => side_of(of).map_or_else(Vec::new, |side| self.members(cast, |other, _| other == side)),
            RoleSource::EnemyOf(of) => side_of(of).map_or_else(Vec::new, |side| self.members(cast, |other, _| other != side)),
            RoleSource::WinningSide => self.members(cast, |side, _| won(side)),
            RoleSource::LosingSide => self.members(cast, |side, _| lost(side)),
            RoleSource::OpeningAdvantage => {
                let ahead=self.source.log.events.iter().find_map(|event|match event.kind {EventKind::Opening {kind:a2_battle::tempo::Meeting::Drop(side) | a2_battle::tempo::Meeting::Ambush(side),..}=>Some(SideId(side)),_=>None});
                self.members(cast,|side,_|Some(side)==ahead)
            }
        }
    }

    fn require(&self, require: &Require, storylet: &Storylet, anchor: usize, cast: &[ActorId]) -> bool {
        let who = |role: u8| cast[usize::from(role)];
        let side = |role: u8| self.course(who(role)).map(|course| course.side);
        match *require {
            Require::Shape(shape) => crate::tempo::shape(self.source) == shape,
            Require::TurnsAtLeast(count) => crate::tempo::turns(self.source) >= usize::from(count),
            Require::Surprised(role) => self.source.log.events.iter().any(|event| matches!(event.kind, EventKind::Opening {kind:a2_battle::tempo::Meeting::Ambush(ahead),..} if side(role) != Some(SideId(ahead))) || matches!(event.kind,EventKind::Opening {kind:a2_battle::tempo::Meeting::Blunder,..})),
            Require::HadDrop(role) => self.source.log.events.iter().any(|event| matches!(event.kind,EventKind::Opening {kind:a2_battle::tempo::Meeting::Drop(ahead) | a2_battle::tempo::Meeting::Ambush(ahead),..} if side(role)==Some(SideId(ahead)))),
            Require::NeverRecovered(role) => {
                let own = side(role);
                let mut behind = false;
                let mut recovered = false;
                for event in &self.source.log.events {
                    if let EventKind::TideChanged {to,..} = event.kind {
                        let band = a2_battle::tempo::TideBand::read(if own==Some(SideId(1)) {-to} else {to},&self.source.pack.rules);
                        if matches!(band,a2_battle::tempo::TideBand::Routed | a2_battle::tempo::TideBand::BackFoot) {behind=true;}
                        else if behind {recovered=true;}
                    }
                }
                behind && !recovered
            }
            Require::FirstStrike(role) => {
                let Some(blow) = self.source.log.events.iter().find(|event| matches!(event.kind,EventKind::AttackResolved {attacker,..} if self.source.side(attacker)==side(role))) else {return false;};
                !self.source.log.events.iter().any(|event| (event.tick<blow.tick || (event.tick==blow.tick && event.id<blow.id)) && matches!(event.kind,EventKind::ActionStarted {actor,..} | EventKind::AttackResolved {attacker:actor,..} if self.source.side(actor)!=side(role)))
            }
            Require::SustainedTurn(role) => {
                let EventKind::TideChanged {to,by:Some(actor),..} = self.event(anchor).kind else {return false;};
                let direction = if side(role)==Some(SideId(0)) {1} else {-1};
                let ahead = |value| matches!(a2_battle::tempo::TideBand::read(value*direction,&self.source.pack.rules),a2_battle::tempo::TideBand::Pressing | a2_battle::tempo::TideBand::Surging);
                let behind = |value| matches!(a2_battle::tempo::TideBand::read(value*direction,&self.source.pack.rules),a2_battle::tempo::TideBand::BackFoot | a2_battle::tempo::TideBand::Routed);
                actor==who(role) && ahead(to) && !ahead(crate::tempo::tide_before(self.source,anchor))
                    && self.source.log.events[..anchor].iter().any(|event|matches!(event.kind,EventKind::TideChanged {to,..} if behind(to)))
                    && !self.source.log.events[anchor+1..].iter().any(|event|matches!(event.kind,EventKind::TideChanged {to,..} if behind(to)))
            }
            Require::LargestLift(doer,witness) => {
                let Some(morale)=self.source.pack.core.morale else {return false;};
                let cause=self.event(anchor).cause;
                let mut lifts:Vec<_>=self.source.log.events.iter().filter_map(|event|match event.kind {
                    EventKind::GaugeChanged {actor,gauge,from,to} if gauge==morale && to>from && actor!=who(doer) && self.source.side(actor)==side(doer) && event.cause==cause && self.source.dossier.person(actor).is_some_and(|card|!card.name.is_empty()) => Some((to-from,actor,event.id)),_=>None,
                }).collect();
                lifts.sort_by_key(|(change,actor,id)|(std::cmp::Reverse(*change),*actor,*id));
                lifts.first().is_some_and(|(_,actor,_)|*actor==who(witness))
            }
            Require::HeartenedBlow(role) => {
                let EventKind::Deed {actor,kind:a2_battle::tempo::Deed::TellingBlow,..}=self.event(anchor).kind else {return false;};
                let shaken=self.source.log.events[..anchor].iter().position(|event|matches!(event.kind,EventKind::StatusApplied {actor,status,..} if actor==who(role) && Some(status)==self.source.pack.core.shaken));
                actor==who(role) && shaken.is_some_and(|at|self.source.log.events[at+1..anchor].iter().any(|event|matches!(event.kind,EventKind::GaugeChanged {actor,gauge,from,to} if actor==who(role) && Some(gauge)==self.source.pack.core.morale && to>from) && event.cause.and_then(|cause|self.source.log.get(cause)).is_some_and(|cause|matches!(cause.kind,EventKind::Deed {actor,..} if actor!=who(role) && self.source.side(actor)==side(role)))))
            }
            Require::WasExultant(role) => {
                let mut exultant=false;
                for event in &self.source.log.events[..anchor] {if let EventKind::MoraleStateChanged {actor,state,..}=event.kind && actor==who(role) {exultant=state==a2_battle::record::MoraleState::Exultant;}}
                exultant
            }
            Require::CorneredReturned(role) => matches!(self.event(anchor).kind,EventKind::StatusApplied {actor,status,..} if actor==who(role) && Some(status)==self.source.pack.core.cornered)
                && !self.source.log.events[anchor+1..].iter().any(|event|matches!(event.kind,EventKind::Fled {actor} | EventKind::Died {actor,..} if actor==who(role)))
                && self.source.log.events[anchor+1..].iter().enumerate().any(|(offset,_)|matches!(crate::tempo::band(self.source,Some(who(role)),anchor+offset+2),a2_battle::tempo::TideBand::Pressing | a2_battle::tempo::TideBand::Surging)),
            Require::CoveredToEnd(coverer,fallen) => {
                let EventKind::Covered {actor,target,until}=self.event(anchor).kind else {return false;};
                let end=self.source.log.events[anchor+1..].iter().find(|event|matches!(event.kind,EventKind::Died {actor,..} | EventKind::Stabilized {actor,..} if actor==who(fallen)) || matches!(event.kind,EventKind::BattleEnded {..}));
                actor==who(coverer) && target==who(fallen) && end.is_some_and(|end| {
                    let mut covered_until=until;
                    for event in self.source.log.events[anchor+1..].iter().take_while(|event|event.id<end.id) {
                        if matches!(event.kind,EventKind::Died {actor,..} | EventKind::Downed {actor,..} | EventKind::Fled {actor} if actor==who(coverer)) {return false;}
                        if let EventKind::Covered {actor,target,until}=event.kind && actor==who(coverer) && target==who(fallen) {
                            if event.tick>covered_until {return false;}
                            covered_until=covered_until.max(until);
                        }
                    }
                    covered_until>=end.tick
                })
            }
            Require::SwitchFinish(timely) => {
                let EventKind::Switched {partner,enemy,until,timely:actual,..}=self.event(anchor).kind else {return false;};
                if actual!=timely {return false;}
                if timely {
                    let Some(blow)=self.source.log.events[anchor+1..].iter().find(|event|matches!(event.kind,EventKind::AttackResolved {attacker,target,degree,..} if attacker==partner && target==enemy && degree>=Degree::Graze)) else {return false;};
                    if blow.tick>=until {return false;}
                    self.source.log.events[anchor+1..].iter().filter(|event|descends_from(self.source,event.id,blow.id)).any(|event|matches!(event.kind,EventKind::Downed {actor,by:Some(by)} | EventKind::Died {actor,by:Some(by)} if actor==enemy && by==partner) || matches!(event.kind,EventKind::PartConditionChanged {actor,to,..} if actor==enemy && to>=Condition::Crippled))
                } else {
                    self.source.log.events[anchor+1..].iter().take_while(|event|!matches!(event.kind,EventKind::Switched {partner:new,..} if new==partner)).any(|event|matches!(event.kind,EventKind::DamageApplied {target,by:Some(by),vitality,..} if target==partner && by==enemy && vitality>0))
                }
            }
            Require::NerveFirst(role) => {
                let Some(own)=side(role) else {return false;};
                let members:Vec<_>=self.courses.iter().filter(|course|course.side==own).collect();
                let current:i32=members.iter().map(|course|Self::at(&course.vitality,anchor).unwrap_or(0)).sum();
                let maximum:i32=members.iter().map(|course|course.vitality_max).sum();
                current*2>maximum && self.result(who(role))==Some(SideResult::Fled)
            }
            Require::FirstOfKind => !self.by_kind[usize::from(storylet.anchor.kind)].iter().take_while(|position| **position < anchor).any(|position| storylet.anchor.fits(self.source, *position)),
            Require::SameSide(a, b) => side(a).is_some() && side(a) == side(b),
            Require::DifferentSide(a, b) => side(a).is_some() && side(b).is_some() && side(a) != side(b),
            Require::Distinct(a, b) => who(a) != who(b),
            Require::Desperate(role) => self.desperate(who(role), anchor),
            Require::LastStanding(role) => self.fighting(who(role), anchor) && side(role).is_some_and(|own| !self.courses.iter().any(|course| course.side == own && course.actor != who(role) && self.fighting(course.actor, anchor))),
            Require::Outnumbered(role) => side(role).is_some_and(|own| {
                let standing = |mine: bool| self.courses.iter().filter(|course| (course.side == own) == mine && self.fighting(course.actor, anchor)).count();
                standing(false) > standing(true)
            }),
            Require::OutOfFight(role) => self.course(who(role)).is_some() && !self.fighting(who(role), anchor),
            Require::SideWon(role) => self.result(who(role)) == Some(SideResult::Won),
            Require::SideLost(role) => self.result(who(role)).is_some_and(|result| !matches!(result, SideResult::Won | SideResult::Stalemate)),
            Require::WasEndangered(role) => self.course(who(role)).is_some_and(|course| course.first_hurt.is_some_and(|position| position < anchor)) || self.desperate(who(role), anchor),
            Require::Survived(role) => self.course(who(role)).is_some_and(|course| !course.died),
            Require::Fell(role) => self.course(who(role)).is_some_and(|course| course.died),
            Require::Degree(least, most) => matches!(self.event(anchor).kind, EventKind::AttackResolved { degree, .. } if degree >= least && degree <= most),
            Require::Trailed(behind, ahead, bands) => {
                // The gap can only change when one of the two is hurt or mended.
                let moments = |actor: ActorId| self.course(actor).into_iter().flat_map(|course| course.vitality.iter().map(|(position, _)| position + 1)).take_while(move |position| *position <= anchor);
                let trails = |position: usize| matches!((self.band(who(behind), position), self.band(who(ahead), position)), (Some(low), Some(high)) if high >= low + i32::from(bands));
                moments(who(behind)).chain(moments(who(ahead))).any(trails)
            }
            Require::Tagged(role, tag) => self.source.species(who(role)).is_some_and(|species| self.source.pack.species[species.index()].tags.contains(&tag)),
            Require::Knew(role) => {
                let (pack, setup) = (self.source.pack, self.source.setup);
                let (Some(signature), Some(ability)) = (pack.core.signature, technique(self.source, anchor)) else { return false; };
                let subject = Subject::Ability(ability);
                setup.combatants.iter().any(|combatant| combatant.id == who(role) && combatant.knowledge.iter().any(|fact| fact.key == signature && fact.subject == subject && fact.confidence >= pack.rules.known_confidence))
                    || self.by_kind[EventKind::FactLearned { actor: ActorId(0), fact: signature, subject, value: 0, overturned: None }.index()].iter().take_while(|position| **position < anchor)
                        .any(|position| matches!(self.event(*position).kind, EventKind::FactLearned { actor, fact, subject: learned, .. } if actor == who(role) && fact == signature && learned == subject))
            }
        }
    }

    /// The events that satisfy `temporal` around `anchor`, nearest first, or nothing when
    /// it does not hold. `Never` holds with no events.
    fn temporal(&self, temporal: &Temporal, anchor: usize, cast: &[ActorId]) -> Option<Vec<usize>> {
        let positions = &self.by_kind[usize::from(temporal.pattern.kind)];
        let tick = self.event(anchor).tick;
        let same = temporal.same_technique.then(|| technique(self.source, anchor));
        let fits = |position: usize| {
            if position == anchor || !temporal.pattern.fits(self.source, position) { return false; }
            // One creature can offer the same technique from several sources, or
            // begin it again. A reading supports only the exact startup it observed.
            if let EventKind::ActionIntentObserved {started,..}=self.event(position).kind {
                let startup=match self.event(anchor).kind {
                    EventKind::ActionInterrupted {started,..}=>Some(started),
                    EventKind::AttackResolved {..}=>self.event(anchor).cause.and_then(|cause|self.source.log.get(cause)).and_then(|action|match action.kind {EventKind::ActionStarted {..}=>Some(action.id),EventKind::ActionResolved {..}|EventKind::ActionLaunched {..}=>action.cause,_=>None}),
                    _=>None,
                };
                if matches!(self.event(anchor).kind,EventKind::ActionInterrupted {..}|EventKind::AttackResolved {..})&&startup!=Some(started) {return false;}
            }
            if same.is_some_and(|wanted| wanted.is_none() || technique(self.source, position) != wanted) { return false; }
            if temporal.on.is_none() && temporal.by.is_none() { return true; }
            let people = participants(self.source, position);
            temporal.on.is_none_or(|role| people.on == Some(cast[usize::from(role)])) && temporal.by.is_none_or(|role| people.by == Some(cast[usize::from(role)]))
        };
        let split = positions.partition_point(|position| *position < anchor);
        let near = |position: &usize| temporal.ticks.is_none_or(|ticks| self.event(*position).tick.abs_diff(tick) <= ticks);
        // Each side of the anchor is walked outward and abandoned at the edge of the window.
        let before = || positions[..split].iter().rev().take_while(|position| near(position)).copied().filter(|position| fits(*position));
        let after = || positions[split..].iter().take_while(|position| near(position)).copied().filter(|position| fits(*position));
        let wanted = usize::from(temporal.count.max(1));
        let found: Vec<usize> = match temporal.relation {
            Relation::Before => before().take(wanted).collect(),
            Relation::After => after().take(wanted).collect(),
            Relation::Within => before().chain(after()).take(wanted).collect(),
            Relation::Never => return if positions.iter().any(|position| fits(*position)) { None } else { Some(Vec::new()) },
        };
        (found.len() >= wanted).then_some(found)
    }

    /// Binds roles from `role` on, depth first in ascending id, checking each predicate as
    /// soon as the roles it reads are bound. The first full cast wins.
    fn cast(&self, storylet: &Storylet, anchor: usize, cast: &mut Vec<ActorId>, evidence: &mut Vec<usize>) -> bool {
        let role = cast.len();
        if role == storylet.roles.len() { return true; }
        for candidate in self.candidates(storylet, role, anchor, cast) {
            cast.push(candidate);
            let kept = evidence.len();
            if self.checks(storylet, anchor, cast, Some(role as u8), evidence) && self.cast(storylet, anchor, cast, evidence) { return true; }
            evidence.truncate(kept);
            cast.pop();
        }
        false
    }

    /// The predicates that become decidable once role `bound` is cast (`None`: those that read no role).
    fn checks(&self, storylet: &Storylet, anchor: usize, cast: &[ActorId], bound: Option<u8>, evidence: &mut Vec<usize>) -> bool {
        if !storylet.requires.iter().filter(|require| require.needs() == bound).all(|require| self.require(require, storylet, anchor, cast)) { return false; }
        for temporal in storylet.temporal.iter().filter(|temporal| temporal.needs() == bound) {
            let Some(found) = self.temporal(temporal, anchor, cast) else { return false; };
            evidence.extend(found);
        }
        true
    }

    /// Every match in the log, in anchor order then storylet order. A storylet fires at
    /// most once for a given cast: the earliest anchor keeps it.
    pub fn matches(&self) -> Vec<Match> {
        let storylets = &self.source.text.storylets;
        let mut found: Vec<Match> = Vec::new();
        for (id, storylet) in storylets.iter().enumerate() {
            for &anchor in &self.by_kind[usize::from(storylet.anchor.kind)] {
                if !storylet.anchor.fits(self.source, anchor) { continue; }
                let (mut cast, mut evidence) = (Vec::with_capacity(storylet.roles.len()), vec![anchor]);
                if !self.checks(storylet, anchor, &cast, None, &mut evidence) || !self.cast(storylet, anchor, &mut cast, &mut evidence) { continue; }
                if found.iter().any(|known| usize::from(known.storylet) == id && known.cast == cast) { continue; }
                evidence.sort_unstable();
                evidence.dedup();
                let ticks = || evidence.iter().map(|position| self.event(*position).tick);
                let span = (ticks().min().unwrap_or(0), ticks().max().unwrap_or(0));
                found.push(Match { storylet: id as u16, anchor, cast, evidence: evidence.iter().map(|position| self.event(*position).id).collect(), span });
            }
        }
        // A moment a sharper shape also claims, about the same people, is told as the sharper one only.
        let people = |known: &Match| { let mut cast = known.cast.clone(); cast.sort_unstable(); cast };
        let outdone: Vec<bool> = found.iter().map(|known| found.iter().any(|other| other.anchor == known.anchor && storylets[usize::from(other.storylet)].supersedes.contains(&known.storylet) && people(other) == people(known))).collect();
        let mut keep = outdone.iter();
        found.retain(|_| !*keep.next().expect("one verdict per match"));
        found.sort_by_key(|known| (known.anchor, known.storylet));
        found
    }
}
