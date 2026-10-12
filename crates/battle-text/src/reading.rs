//! Reading a battle: the Log reduced into beats. A beat is the unit of narration: one
//! action's resolution with everything it caused, cast into roles and weighed, or a
//! story shape a storylet recognized across several such moments.

use a2_battle::ids::*;
use a2_battle::pack::{BattlePack, EquipKind, GuardKind, Leave};
use a2_battle::record::{ActionSource, Condition, Degree, Event, EventKind, Log, MoraleState, ObservationAudience, ObservedActionSource, Trace};
use a2_battle::setup::{CombatantSetup, ScriptAction, Setup, SideResult, Subject};
use a2_battle::{Battle, Recorder};

use crate::dossier::Dossier;
use crate::pack::{Ending, NarrationPack};
use crate::storylet::Matcher;

/// Everything the narrator is given. It never sees the world, only this.
#[derive(Clone, Copy)]
pub struct Source<'a> {
    pub pack: &'a BattlePack,
    pub text: &'a NarrationPack,
    pub setup: &'a Setup,
    pub dossier: &'a Dossier,
    pub log: &'a Log,
    pub trace: Option<&'a Trace>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Viewpoint {
    /// The chronicler: knows every name and saw everything.
    Omniscient,
    /// One of the combatants: names only the techniques they know.
    Participant(ActorId),
}

/// Own and omniscient source identity is exact; another actor's inventory remains
/// private even when a participant distinguished the physical emitting source.
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum SourceDetail {Exact(ActionSource),Observed(ObservedActionSource)}

impl SourceDetail {
    pub fn clock(self)->u8 {match self {Self::Exact(source)=>source.clock,Self::Observed(source)=>source.clock}}
    pub fn part(self)->Option<PartId> {match self {Self::Exact(source)=>source.part,Self::Observed(source)=>source.part}}
    pub fn hands(self)->u8 {match self {Self::Exact(source)=>source.hands,Self::Observed(source)=>source.hands}}
    pub fn exact(self)->Option<ActionSource> {match self {Self::Exact(source)=>Some(source),Self::Observed(_)=>None}}
}

/// What can be said of a beat, for template conditions and holes.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Features {
    pub deed: Option<a2_battle::tempo::Deed>,
    pub tide: Option<a2_battle::tempo::TideBand>,
    pub turn: bool,
    pub nerve_held: Option<bool>,
    pub nerve_break: Option<crate::pack::NerveBreak>,
    pub opening: Option<crate::pack::OpeningKind>,
    pub timely: Option<bool>,
    pub actor: Option<ActorId>,
    /// Others the same thing befell in the same moment, told with `actor` as one group.
    pub chorus: Vec<ActorId>,
    pub target: Option<ActorId>,
    pub other: Option<ActorId>,
    /// A fourth person: only a storylet's cast reaches this far.
    pub fourth: Option<ActorId>,
    pub ability: Option<AbilityId>,
    pub source: Option<SourceDetail>,
    pub source_owner: Option<ActorId>,
    pub source_action: Option<EventId>,
    pub interruption: Option<a2_battle::record::InterruptionReason>,
    pub source_part: Option<PartId>,
    pub source_clock: Option<u8>,
    pub anatomy_of: Option<ActorId>,
    pub anatomy_change: bool,
    pub live_heads: Option<u8>,
    pub working_heads: Option<u8>,
    pub live_eyes: Option<u8>,
    pub working_eyes: Option<u8>,
    pub sight: Option<bool>,
    pub destroyed: bool,
    pub channel: Option<ChannelId>,
    /// The acting combatant's weapon at that moment.
    pub weapon: Option<EquipmentId>,
    pub weapon_provenance: u32,
    pub family: Option<FamilyId>,
    /// The part the beat is about, and whose body it belongs to.
    pub part: Option<PartId>,
    pub part_of: Option<ActorId>,
    /// The struck part was holding its owner's weapon of this family.
    pub part_holds: Option<FamilyId>,
    /// What that part had already come to before this moment; `Wounded` once it carried any wound.
    pub part_was: Option<Condition>,
    pub degree: Option<Degree>,
    pub severity: u8,
    pub wound: Option<WoundId>,
    pub status: Option<StatusId>,
    /// The stance the one struck was holding when a blow came: a dodge, a guard, a parry.
    pub stance: Option<StatusId>,
    /// Witnesses of a deed whose nerve rose to heartened or exultant, in the order it happened.
    pub uplifted: Vec<ActorId>,
    /// Witnesses of a deed whose nerve fell to shaken or broken, in the order it happened.
    pub unnerved: Vec<ActorId>,
    pub condition: Option<Condition>,
    pub guard: Option<GuardKind>,
    pub held: Option<bool>,
    /// Armor or a guard took the whole blow.
    pub stopped: bool,
    pub finisher: bool,
    pub killed: bool,
    pub severed: bool,
    /// The part the moment is about is a made one, worn where a lost part was.
    pub made: bool,
    pub prosthetic: Option<ProstheticId>,
    pub dropped: bool,
    pub item: Option<EquipmentId>,
    pub item_provenance: u32,
    pub consumable: Option<ItemRef>,
    pub armor: Option<EquipmentId>,
    pub cue: Option<CueId>,
    pub gauge: Option<GaugeId>,
    pub fact: Option<FactKey>,
    /// Rendered counts cover the u32 event-identity envelope; authored thresholds are narrower.
    pub count: u32,
    /// For a run of exchanges: how many of the blows landed.
    pub landed: u16,
    /// For a run of exchanges: how many wounds the blows opened.
    pub wounds: u16,
    /// For a run of exchanges: blows landed from both sides.
    pub mutual: bool,
    /// For a run of exchanges: the first striker's side landed more blows than the other.
    pub ahead: bool,
    /// For a run of exchanges: those of the other side who took part, told with `target` as a group.
    pub rivals: Vec<ActorId>,
    pub desperate: bool,
    pub ending: Option<Ending>,
    pub side: Option<SideId>,
    /// The vitality a blow took from its target as it landed, by the channel that carried it.
    pub dealt: Vec<(ChannelId, i32)>,
    /// The statuses a blow put on its target for the first time, in the order they took hold.
    pub left: Vec<StatusId>,
}

#[derive(Clone, Debug)]
pub struct Beat<'a> {
    /// Its index in `Reading::beats`.
    pub id: u32,
    /// Index of the event that opened the beat; a storylet's anchor.
    pub root: usize,
    /// Index of the event the beat is named for.
    pub lead: usize,
    /// The phrase key that tells it: an event kind, or a storylet's `present` key.
    pub key: &'a str,
    pub features: Features,
    /// Every event the beat accounts for, ascending.
    pub evidence: Vec<EventId>,
    pub span: (u32, u32),
    /// 0..=1000.
    pub significance: i32,
    /// Events inside the beat heavy enough to deserve a sentence of their own.
    pub followups: Vec<usize>,
    /// The storylet that recognized it, when it is an interpretation rather than a moment.
    pub storylet: Option<u16>,
    /// For a blow that is one of several struck by a single action (a sweep through a rank,
    /// a technique that strikes twice), the first of them: together they are one move.
    pub sweep: Option<u32>,
}

/// What the narrator tracks about each combatant while reading.
#[derive(Clone, Debug)]
struct Holding {
    actor: ActorId,
    weapon: Option<(EquipmentId, u32, Option<PartId>)>,
    vitality: i32,
    vitality_max: i32,
}

pub struct Reading<'a> {
    pub source: Source<'a>,
    /// The moments of the fight in log order, then the beats storylets recognized.
    pub beats: Vec<Beat<'a>>,
    /// Beat ids in the order they are told: each moment, then what storylets made of it.
    pub order: Vec<u32>,
    /// For each event (by position in the log), the beat that accounts for it.
    pub owner: Vec<Option<u32>>,
    pub duel: bool,
    pub hits: u32,
}

impl<'a> Source<'a> {
    pub fn index_of(&self, id: EventId) -> Option<usize> { self.log.events.binary_search_by_key(&id, |event| event.id).ok() }
    /// A combatant as it entered the fight, whether it stood there at the start or was
    /// actually brought in by the fight's script.
    pub fn entrant(&self, actor: ActorId) -> Option<&'a CombatantSetup> { self.entrants().find(|combatant| combatant.id == actor) }
    /// Everyone actually in the fight: initial entrants and recorded arrivals. An
    /// unfired spawn remains a plan, even though its definition is retained in the setup.
    pub fn entrants(&self) -> impl Iterator<Item = &'a CombatantSetup> + 'a {
        let setup = self.setup;
        let log=self.log;
        setup.combatants.iter().chain(setup.script.iter().filter_map(move |step| match &step.action {
            ScriptAction::Spawn(combatant) if log.events.iter().any(|event|matches!(event.kind,EventKind::Summoned {actor,..} if actor==combatant.id)) => Some(&**combatant),
            _ => None,
        }))
    }
    /// The fight as it would open with everyone who is ever in it already there. The
    /// engine's opening state supplies what the log cannot: gauge maxima and what each
    /// entrant carries.
    pub fn opening(&self) -> Battle<'a> {
        let mut all = self.setup.clone();
        all.combatants = self.entrants().cloned().collect();
        all.script.clear();
        Battle::new(self.pack, &all, Recorder::Off)
    }
    pub fn species(&self, actor: ActorId) -> Option<SpeciesId> { self.entrant(actor).map(|combatant| combatant.species) }
    pub fn body(&self, actor: ActorId) -> Option<&'a a2_battle::pack::BodyPlanDef> { self.entrant(actor).map(|combatant| &self.pack.bodies[combatant.body.index()]) }
    pub fn side(&self, actor: ActorId) -> Option<SideId> { self.entrant(actor).map(|combatant| combatant.side) }

    /// Whether `viewpoint` knows the ability by name by `event`.
    pub fn knows(&self, viewpoint: Viewpoint, ability: AbilityId, upto: usize) -> bool {
        let Viewpoint::Participant(viewer) = viewpoint else { return true; };
        // Anyone knows the name of what they themself do.
        if self.log.events.iter().any(|event| matches!(event.kind, EventKind::ActionStarted { actor, ability: used, .. } if actor == viewer && used == ability)) { return true; }
        // Techniques with no telegraph have no signature to learn: everyone can name them.
        if self.pack.abilities[ability.index()].telegraph.is_empty() { return true; }
        let Some(signature) = self.pack.core.signature else { return true; };
        let subject = Subject::Ability(ability);
        let briefed = self.setup.combatants.iter().find(|combatant| combatant.id == viewer).is_some_and(|combatant| {
            combatant.knowledge.iter().any(|fact| fact.key == signature && fact.subject == subject && fact.confidence >= self.pack.rules.known_confidence)
        });
        briefed || self.log.events[..upto.min(self.log.events.len())].iter().any(|event| matches!(event.kind, EventKind::FactLearned { actor, fact, subject: learned, .. } if actor == viewer && fact == signature && learned == subject))
    }
}

fn weapon_family(pack: &BattlePack, equipment: EquipmentId) -> Option<FamilyId> {
    match &pack.equipment[equipment.index()].kind { EquipKind::Weapon(weapon) => Some(weapon.family), EquipKind::Armor(_) => None }
}

/// Ticks after a moment began beyond which what it set going is a moment of its own: a death from
/// bleeding is told when it happens, not beside the blow that opened the wound.
const LINGER: u32 = 12;

/// Event kinds that open a beat of their own rather than joining the beat that caused them.
fn opens(kind: &EventKind) -> bool {
    matches!(kind, EventKind::DefeatReported {..} | EventKind::ActionLaunched {..} | EventKind::AnatomyChanged {..} | EventKind::AnatomyObserved {..} | EventKind::BossDefeated {..} | EventKind::PhaseEntered {..} | EventKind::PartDestroyed {..} | EventKind::WeaponDrawn {..} | EventKind::NerveTest {..} | EventKind::Switched {..} | EventKind::Covered {..} | EventKind::Opening {..} | EventKind::SecondWind {..} | EventKind::Deed {..} | EventKind::BattleStarted | EventKind::ActionStarted { .. } | EventKind::ActionResolved { .. } | EventKind::AttackResolved { .. } | EventKind::ScriptEvent { .. }
        | EventKind::BattleEnded { .. } | EventKind::SideResolved { .. } | EventKind::ObjectiveMet { .. })
}

impl<'a> Reading<'a> {
    pub fn new(source: Source<'a>) -> Reading<'a> {
        let pack = source.pack;
        let events = &source.log.events;
        let opening = source.opening();
        let mut holdings: Vec<Holding> = opening.state().actors.iter().map(|fighter| {
            let weapon = fighter.gear.iter().find(|gear| gear.usable && gear.grips != 0 && !gear.lost && !pack.equipment[gear.def.index()].natural && weapon_family(pack, gear.def).is_some()).map(|gear| (gear.def, gear.provenance, gear.part));
            let vitality = fighter.gauges[pack.core.vitality.index()];
            Holding { actor: fighter.id, weapon, vitality: vitality.cur, vitality_max: vitality.max.max(1) }
        }).collect();
        // Ability slots and carried gear slots are stable throughout the encounter.
        let source_weapons: Vec<(ActorId, AbilityInstanceId, EquipmentId, u32)> = opening.state().actors.iter().flat_map(|fighter| {
            fighter.abilities.iter().enumerate().filter_map(move |(instance, known)| known.via.and_then(|via| fighter.gear.get(usize::from(via))).filter(|gear| weapon_family(pack, gear.def).is_some()).map(|gear| (fighter.id, AbilityInstanceId(instance as u32), gear.def, gear.provenance)))
        }).collect();
        let vitals: Vec<(ActorId, i32, i32)> = opening.state().actors.iter().map(|fighter| { let vitality = fighter.gauges[pack.core.vitality.index()]; (fighter.id, vitality.cur, vitality.max) }).collect();
        // What each part has come to so far, for telling a blow to a place already hurt.
        // Parts that are made ones, as each combatant's entry into the fight declared them.
        let mut made: Vec<(ActorId, PartId)> = Vec::new();
        let mut worn: Vec<(ActorId, PartId, Condition)> = opening.state().actors.iter().flat_map(|fighter| {
            fighter.parts.iter().enumerate().filter(|(_, part)| part.condition != Condition::Sound).map(|(index, part)| (fighter.id, PartId(index as u8), part.condition))
        }).collect();
        let root = events.first().map(|event| event.id);
        let renewed = renewals(source);
        let mut owner: Vec<Option<u32>> = vec![None; events.len()];
        let mut beats: Vec<Beat<'a>> = Vec::new();
        let mut hits = 0;
        // Who is holding a stance (a dodge, a guard) as the log is read, for telling what a blow met.
        let stance_tag = pack.tag("stance");
        let is_stance = |status: StatusId| stance_tag.is_some_and(|tag| pack.statuses[status.index()].tags.contains(&tag));
        let mut stances: Vec<(ActorId, StatusId)> = Vec::new();
        // Count catches per runner so later attempts can be worded as repeats.
        let mut failed_flees: Vec<(ActorId, u32)> = Vec::new();
        // What the loop asks of the log before an event (the last change of someone's anatomy, whether an opening came) is found by
        // position in these tables and not by reading the log back from the event, which would read most of it again for each.
        let mut anatomy_changed: hashbrown::HashMap<ActorId, Vec<(usize, (u8, u8, u8, u8, bool))>> = hashbrown::HashMap::new();
        let mut anatomy_shared: hashbrown::HashMap<ActorId, usize> = hashbrown::HashMap::new();
        let mut anatomy_seen: hashbrown::HashMap<(ActorId, ActorId), Vec<(usize, ObservedAnatomy)>> = hashbrown::HashMap::new();
        let mut first_opening = None;
        for (at, event) in events.iter().enumerate() {
            match event.kind {
                EventKind::AnatomyChanged { actor, live_heads, working_heads, live_eyes, working_eyes, sight } => anatomy_changed.entry(actor).or_default().push((at, (live_heads, working_heads, live_eyes, working_eyes, sight))),
                EventKind::AnatomyObserved { audience: ObservationAudience::Set(_), actor, .. } => { anatomy_shared.entry(actor).or_insert(at); }
                EventKind::AnatomyObserved { audience: ObservationAudience::One(observer), actor, live_heads, working_heads, live_eyes, working_eyes, sight } => anatomy_seen.entry((actor, observer)).or_default().push((at, (live_heads, working_heads, live_eyes, working_eyes, sight))),
                EventKind::Opening { .. } => { first_opening.get_or_insert(at); }
                _ => {}
            }
        }
        let tides = crate::tempo::tides_before(source);
        let sides: Vec<(ActorId, SideId)> = source.entrants().map(|combatant| (combatant.id, combatant.side)).collect();
        for (index, event) in events.iter().enumerate() {
            let parent = event.cause.filter(|cause| Some(*cause) != root).and_then(|cause| source.index_of(cause)).and_then(|at| owner[at]);
            // Everything one combatant brought into the fight from before it is one moment, however many hurts it was.
            let carried = match event.kind { EventKind::EnteredHurt { actor, .. } => beats.iter().find(|beat| beat.key == "entered-hurt" && beat.features.actor == Some(actor)).map(|beat| beat.id), _ => None };
            let beat = match (carried, parent) {
                (Some(beat), _) => beat,
                (None, Some(beat)) if !opens(&event.kind) && event.tick.saturating_sub(beats[beat as usize].span.0) <= LINGER &&!matches!(event.kind,EventKind::DamageApplied {target,..} if beats[beat as usize].features.target.is_some_and(|known|known!=target)) => beat,
                _ => {
                    beats.push(Beat { id: beats.len() as u32, root: index, lead: index, key: event.kind.key(), features: Features::default(), evidence: Vec::new(), span: (event.tick, event.tick), significance: 0, followups: Vec::new(), storylet: None, sweep: None });
                    beats.len() as u32 - 1
                }
            };
            owner[index] = Some(beat);
            let beat = &mut beats[beat as usize];
            beat.evidence.push(event.id);
            beat.span.1 = event.tick;
            // What a blow did is what happened as it landed: a wound or a venom working later is told when it does.
            let landing = event.tick == beat.span.0;
            let features = &mut beat.features;
            let hold = |actor: ActorId| holdings.iter().position(|holding| holding.actor == actor);
            match event.kind {
                EventKind::AttackResolved { attacker, target, ability, location, degree, .. } => {
                    if degree >= Degree::Graze { hits += 1; }
                    features.actor = Some(attacker);
                    features.target = Some(target);
                    features.ability = Some(ability);
                    features.degree = Some(degree);
                    features.part = location;
                    features.stance = stances.iter().find(|(holder, _)| *holder == target).map(|(_, status)| *status);
                    features.part_of = Some(target);
                    features.part_was = location.map(|part| worn.iter().find(|(owner, known, _)| *owner == target && *known == part).map_or(Condition::Sound, |entry| entry.2));
                    features.source = event.cause.and_then(|cause| source.log.get(cause)).and_then(|parent| match parent.kind { EventKind::ActionResolved { source, .. } | EventKind::ActionLaunched { source, .. } | EventKind::Reacted { source, .. } => Some(SourceDetail::Exact(source)), _ => None });
                    features.source_owner = features.source.map(|_| attacker);
                    if let Some(action_source) = features.source.and_then(SourceDetail::exact) {
                        if let Some((_, _, equipment, provenance)) = source_weapons.iter().find(|(owner, instance, _, _)| *owner == attacker && *instance == action_source.instance) {
                            features.weapon = Some(*equipment); features.weapon_provenance = *provenance;
                            features.family = weapon_family(pack, *equipment);
                            if let EquipKind::Weapon(weapon) = &pack.equipment[equipment.index()].kind { features.channel = Some(weapon.channel); }
                        }
                    }
                    if let (Some(part), Some(at)) = (location, hold(target)) && let Some((equipment, _, Some(mount))) = holdings[at].weapon && mount == part { features.part_holds = weapon_family(pack, equipment); }
                    if let Some(at) = hold(target) { features.desperate = holdings[at].vitality * i32::from(pack.rules.health_bands.max(1)) <= holdings[at].vitality_max; }
                    // A blow that never reaches the body was stopped; later events correct this.
                    features.stopped = degree != Degree::Miss;
                }
                EventKind::GuardResolved { defender, attacker, kind, held, .. } => {
                    features.guard = Some(kind);
                    features.held = Some(held);
                    if features.actor.is_none() { features.actor = Some(defender); features.target = Some(attacker); }
                }
                EventKind::ArmorDamaged { equipment, .. } => features.armor = Some(equipment),
                EventKind::DamageApplied { target, by, part, channel, amount, vitality } => {
                    if amount > 0 || vitality > 0 { features.stopped = false; }
                    features.channel = Some(channel);
                    if features.target.is_none() { features.actor = by; features.target = Some(target); features.part = part; features.part_of = Some(target); }
                    if let Some(at) = hold(target) {
                        // A blow that asked for more than its target had left took what was left.
                        let took = vitality.clamp(0, holdings[at].vitality);
                        if took > 0 && landing && features.target == Some(target) { match features.dealt.iter_mut().find(|(known, _)| *known == channel) { Some(entry) => entry.1 += took, None => features.dealt.push((channel, took)) } }
                        holdings[at].vitality -= took;
                    }
                }
                EventKind::WoundCreated { target, part, kind, severity } => {
                    wear(&mut worn, target, part, Condition::Wounded);
                    if severity >= features.severity { features.severity = severity; features.wound = Some(kind); }
                    if features.target.is_none() { features.target = Some(target); features.part = Some(part); features.part_of = Some(target); }
                }
                EventKind::PartConditionChanged { actor, part, to, .. } => {
                    wear(&mut worn, actor, part, to);
                    // A made part stands for everything below it, so a blow to any of that is a blow to it.
                    let body = source.body(actor);
                    let mut at = Some(part);
                    while let Some(here) = at {
                        if made.contains(&(actor, here)) { features.made = true; }
                        at = body.and_then(|body| body.parts.get(here.index())).and_then(|def| def.parent);
                    }
                    if features.condition.is_none_or(|known| to > known) { features.condition = Some(to); }
                    if features.actor.is_none() { features.actor = Some(actor); features.part = Some(part); features.part_of = Some(actor); }
                }
                EventKind::PartSevered { actor, part, by } => {
                    if features.actor.is_none() { features.actor = by; }
                    features.severed = true;
                    if features.target.is_none() { features.target = Some(actor); features.part = Some(part); features.part_of = Some(actor); }
                }
                EventKind::ItemDropped { actor, equipment, .. } => {
                    features.item = Some(equipment);
                    features.dropped = true;
                    if let Some(at) = hold(actor) && let Some((held, provenance, _)) = holdings[at].weapon && held == equipment { features.item_provenance = provenance; holdings[at].weapon = None; }
                    if features.actor.is_none() { features.actor = Some(actor); }
                }
                EventKind::ItemRecovered { actor, equipment, part } | EventKind::WeaponDrawn {actor,equipment,part} => {
                    features.item = Some(equipment);
                    features.part = Some(part);
                    features.part_of = Some(actor);
                    if let Some(at) = hold(actor) {
                        let provenance = source.setup.combatants.iter().find(|combatant| combatant.id == actor).and_then(|combatant| combatant.equipment.iter().find(|equipped| equipped.equipment == equipment)).map_or(0, |equipped| equipped.provenance);
                        holdings[at].weapon = Some((equipment, provenance, Some(part)));
                        features.item_provenance = provenance;
                    }
                    features.actor = Some(actor);
                }
                EventKind::EnteredHurt { actor, part, wound, prosthetic } => {
                    features.count = features.count.checked_add(1).expect("carried injury count fits the u32 event-identity envelope");
                    if prosthetic.is_some() { made.push((actor, part)); }
                    // The gravest of them is the one told by name: a part gone before a wound.
                    if features.actor.is_none() || (wound.is_none() && !features.severed && !features.made) {
                        features.part = Some(part);
                        features.part_of = Some(actor);
                        features.wound = wound;
                        features.severed = source.entrant(actor).is_some_and(|combatant|combatant.injuries.iter().any(|injury|injury.part==part&&injury.detached))&&prosthetic.is_none();
                        features.made = prosthetic.is_some();
                        features.prosthetic = prosthetic;
                    }
                    features.actor = Some(actor);
                }
                EventKind::WeaponWorn { actor, equipment } => { features.item = Some(equipment); if features.actor.is_none() { features.actor = Some(actor); } }
                EventKind::StatusApplied { actor, status, by, .. } => {
                    if is_stance(status) && !stances.contains(&(actor, status)) { stances.push((actor, status)); }
                    if features.status.is_none() { features.status = Some(status); }
                    if features.actor.is_none() { features.actor = Some(actor); features.target = by; }
                    // Going down and losing a weapon are told as the fall and the drop they are, not as states a blow left someone in.
                    let core = &pack.core;
                    let own_telling = [core.downed, core.disarmed, core.stabilized].contains(&Some(status));
                    if features.degree.is_some() && landing && features.target == Some(actor) && !renewed[index] && !own_telling && !features.left.contains(&status) { features.left.push(status); }
                }
                EventKind::StatusExpired { actor, status, .. } => {
                    stances.retain(|held| *held != (actor, status));
                    if features.actor.is_none() { features.actor = Some(actor); features.status = Some(status); }
                }
                EventKind::GaugeChanged { actor, gauge, to, .. } => {
                    features.gauge = Some(gauge);
                    if gauge == pack.core.vitality && let Some(at) = hold(actor) { holdings[at].vitality = to.max(0); }
                    if features.actor.is_none() { features.actor = Some(actor); }
                }
                EventKind::Downed { actor, by } => { features.finisher = true; if features.actor.is_none() { features.actor = Some(actor); features.target = by; } }
                EventKind::Died { actor, by } => {
                    features.finisher = true;
                    features.killed = true;
                    // Someone already down who dies was finished or faded, not struck dead on their feet.
                    if features.actor.is_none() { features.actor = Some(actor); features.target = by; features.desperate = hold(actor).is_some_and(|at| holdings[at].vitality == 0); }
                }
                EventKind::ActionStarted { actor, ability, target, source: action_source, .. } => { features.actor = Some(actor); features.target = target; features.ability = Some(ability); features.source = Some(SourceDetail::Exact(action_source)); features.source_owner = Some(actor); features.source_action = Some(event.id); }
                EventKind::ActionIntentObserved { cue, .. } => { if features.cue.is_none() { features.cue = Some(cue); } }
                EventKind::ActionResolved { actor, ability, source: action_source } | EventKind::ActionLaunched { actor, ability, source: action_source, .. } => { features.actor = Some(actor); features.ability = Some(ability); features.source = Some(SourceDetail::Exact(action_source)); features.source_owner = Some(actor); features.source_action = event.cause; }
                EventKind::ActionInterrupted { actor, ability, by, source: action_source, started, reason, .. } => { if features.actor.is_none() { features.actor = Some(actor); features.target = by; features.ability = Some(ability); features.source = Some(SourceDetail::Exact(action_source)); features.source_owner = Some(actor); features.source_action = Some(started); features.interruption = Some(reason); } }
                EventKind::Intercepted { protector, protected, attacker } => { features.other = Some(attacker); if features.actor.is_none() { features.actor = Some(protector); features.target = Some(protected); } }
                EventKind::Fled { actor } | EventKind::Routed { actor } | EventKind::Surrendered { actor } | EventKind::Left { actor, how: Leave::Flee | Leave::Surrender }
                | EventKind::TriggerCapped { actor } | EventKind::IntentRejected { actor, .. } => { if features.actor.is_none() { features.actor = Some(actor); } }
                // A witness reacting to a blow is not the fighter who struck it.
                EventKind::MoraleStateChanged { actor, state } => {
                    match state {
                        MoraleState::Heartened | MoraleState::Exultant => if !features.uplifted.contains(&actor) { features.uplifted.push(actor); },
                        MoraleState::Shaken | MoraleState::Broken => if !features.unnerved.contains(&actor) { features.unnerved.push(actor); },
                        MoraleState::Steady => {}
                    }
                    if features.actor.is_none() { features.actor = Some(actor); }
                }
                EventKind::Moved { actor, .. } => { features.actor = Some(actor); }
                EventKind::Stabilized { actor, by } | EventKind::Treated { actor, by, .. } | EventKind::TempoGranted { actor, by } | EventKind::SurrenderRefused { actor, by } => {
                    if features.actor.is_none() || matches!(event.kind, EventKind::SurrenderRefused { .. }) { features.actor = Some(actor); features.target = Some(by); }
                }
                EventKind::Caught { actor, by } => {
                    let count = match failed_flees.iter_mut().find(|(known, _)| *known == actor) {
                        Some((_, count)) => { *count = count.checked_add(1).expect("failed escape count fits the u32 event-identity envelope"); *count },
                        None => { failed_flees.push((actor, 1)); 1 },
                    };
                    features.actor = Some(actor);
                    features.target = Some(by);
                    features.count = count;
                }
                EventKind::SpeechAct { actor, ability, target } => { features.actor = Some(actor); features.target = target; features.ability = Some(ability); }
                EventKind::Reacted { actor, ability, against, source: action_source } => { if features.actor.is_none() { features.actor = Some(actor); features.target = Some(against); features.ability = Some(ability); features.source = Some(SourceDetail::Exact(action_source)); features.source_owner = Some(actor); } }
                EventKind::Engaged { actor, with } => { if features.actor.is_none() { features.actor = Some(actor); features.target = Some(with); } }
                EventKind::Disengaged { actor, from } => { if features.actor.is_none() { features.actor = Some(actor); features.target = Some(from); } }
                EventKind::Summoned { actor, by } => { if features.actor.is_none() { features.actor = Some(actor); features.target = by; } }
                EventKind::FactLearned { actor, fact, subject, .. } => {
                    features.fact = Some(fact);
                    if let Subject::Ability(ability) = subject { features.ability = Some(ability); }
                    if features.actor.is_none() { features.actor = Some(actor); }
                }
                EventKind::MercyShown { actor, to } => { features.actor = Some(actor); features.target = Some(to); }
                EventKind::ScriptEvent { actor, .. } => features.actor = actor,
                EventKind::SideResolved { side, result } => {
                    features.side = Some(side);
                    features.ending = Some(match result { SideResult::Fled => Ending::Routed, SideResult::Surrendered => Ending::Yielded, SideResult::Stalemate => Ending::Stalemate, SideResult::Won | SideResult::Lost => Ending::Killed });
                }
                EventKind::ObjectiveMet { side } => features.side = Some(side),
                EventKind::ItemUsed { actor, item } => { features.actor = Some(actor); features.consumable = Some(item); }
                EventKind::Switched {actor,partner,enemy,timely,..} => {features.actor=Some(actor);features.target=Some(partner);features.other=Some(enemy);features.timely=Some(timely);}
                EventKind::Covered {actor,target,..} => {features.actor=Some(actor);features.target=Some(target);}
                EventKind::NerveTest {actor,held,entry,level,..} => {
                    features.actor=Some(actor);features.nerve_held=Some(held);
                    features.nerve_break=if held {Some(crate::pack::NerveBreak::Hold)} else {source.entrant(actor).and_then(|entrant|entrant.nerve.as_ref()).and_then(|nerve|nerve.levels.iter().find(|row|row.level==level)).and_then(|level|level.entries.iter().find(|row|row.entry==entry)).map(|row|match row.effect {a2_battle::setup::NerveEffect::Hold=>crate::pack::NerveBreak::Hold,a2_battle::setup::NerveEffect::Freeze {..}=>crate::pack::NerveBreak::Freeze,a2_battle::setup::NerveEffect::Run=>crate::pack::NerveBreak::Run,a2_battle::setup::NerveEffect::Berserk {..}=>crate::pack::NerveBreak::Berserk,a2_battle::setup::NerveEffect::Drop=>crate::pack::NerveBreak::Drop})};
                }
                EventKind::Deed {actor,target,kind} => {features.actor=Some(actor);features.target=Some(target);features.deed=Some(kind);}
                EventKind::SecondWind {actor,..} | EventKind::FirstMove {actor,..} => features.actor=Some(actor),
                EventKind::BossDefeated {actor,by,..} => {features.actor=Some(actor);features.target=by;}
                EventKind::DefeatReported {actor,defeated,defeat,..}=>{
                    let receipt=source.log.get(defeat).expect("a defeat report must retain its death receipt");
                    assert!(receipt.id<event.id&&receipt.tick<=event.tick&&matches!(receipt.kind,EventKind::Died {actor,..} if actor==defeated),"a defeat report must name an earlier death of its subject");
                    features.actor=Some(actor);features.target=Some(defeated);
                }
                EventKind::PhaseEntered {actor,..}=>features.actor=Some(actor),
                EventKind::PartDestroyed {actor,part,by}=>{features.destroyed=true;features.actor=by;features.target=Some(actor);features.part=Some(part);features.part_of=Some(actor);}
                EventKind::TideChanged {by,..} => features.actor=by,
                EventKind::Opening {kind,..} => {
                    // The side that saw the other first, when one did.
                    features.side = match kind { a2_battle::tempo::Meeting::Drop(side) | a2_battle::tempo::Meeting::Ambush(side) => Some(SideId(side)), _ => None };
                    features.opening = Some(match kind {a2_battle::tempo::Meeting::Meeting=>crate::pack::OpeningKind::Meeting,a2_battle::tempo::Meeting::Drop(_)=>crate::pack::OpeningKind::Drop,a2_battle::tempo::Meeting::Ambush(_)=>crate::pack::OpeningKind::Ambush,a2_battle::tempo::Meeting::Blunder=>crate::pack::OpeningKind::Blunder});
                }
                EventKind::AnatomyChanged { actor, live_heads, working_heads, live_eyes, working_eyes, sight } => {
                    features.anatomy_change = latest_before(anatomy_changed.get(&actor), index)
                        .is_some_and(|before| anatomy_matters(before, (live_heads, working_heads, live_eyes, working_eyes, sight)))
                        // Heads that stop working in the first instant of an ambush are the surprise, which the opening tells.
                        && !(event.tick == 0 && first_opening.is_some_and(|opening| opening < index));
                    features.actor = Some(actor); features.anatomy_of = Some(actor);
                    features.live_heads = Some(live_heads); features.working_heads = Some(working_heads);
                    features.live_eyes = Some(live_eyes); features.working_eyes = Some(working_eyes); features.sight = Some(sight);
                }
                EventKind::AnatomyObserved { audience, actor, live_heads, working_heads, live_eyes, working_eyes, sight } => {
                    // Cohort membership can change while a subject remains unchanged.
                    // Keep later public facts available; each participant compares their own history.
                    features.anatomy_change = match audience {
                        ObservationAudience::Set(_) => anatomy_shared.get(&actor).is_some_and(|first| *first < index),
                        ObservationAudience::One(observer) => latest_before(anatomy_seen.get(&(actor, observer)), index)
                            .is_some_and(|before| live_heads.is_some() && before.0 != live_heads || working_heads.is_some() && before.1 != working_heads || live_eyes.is_some() && before.2 != live_eyes || working_eyes.is_some() && before.3 != working_eyes || sight.is_some() && before.4 != sight),
                    };
                    features.actor = Some(actor); features.anatomy_of = Some(actor);
                    features.live_heads = live_heads; features.working_heads = working_heads;
                    features.live_eyes = live_eyes; features.working_eyes = working_eyes; features.sight = sight;
                }
                EventKind::BattleStarted | EventKind::BattleEnded { .. } | EventKind::ZoneChanged { .. } => {}
            }
        }
        for beat in &mut beats {
            if beat.features.source_action.is_none() {
                beat.features.source_action = events[beat.root].cause.and_then(|cause| source.log.get(cause)).and_then(|parent| match parent.kind {
                    EventKind::ActionStarted {..} => Some(parent.id), EventKind::ActionResolved {..} | EventKind::ActionLaunched {..} => parent.cause, _ => None,
                });
            }
            if beat.features.source.is_none() && let Some((actor, action_source)) = events[beat.root].cause.and_then(|cause| source.log.get(cause)).and_then(|parent| match parent.kind {
                EventKind::ActionResolved { actor, source, .. } | EventKind::ActionStarted { actor, source, .. } | EventKind::ActionLaunched { actor, source, .. } | EventKind::Reacted { actor, source, .. } => Some((actor, source)), _ => None,
            }) {
                beat.features.source = Some(SourceDetail::Exact(action_source)); beat.features.source_owner = Some(actor);
            }
            if beat.features.anatomy_of.is_none() { beat.features.anatomy_of = beat.features.part_of.or(beat.features.actor); }
            if beat.features.live_heads.is_none() && let Some(actor) = beat.features.anatomy_of {
                if let Some((heads, working_heads, eyes, working_eyes, sight)) = latest_before(anatomy_changed.get(&actor), beat.lead + 1) {
                    beat.features.live_heads = Some(heads); beat.features.working_heads = Some(working_heads);
                    beat.features.live_eyes = Some(eyes); beat.features.working_eyes = Some(working_eyes); beat.features.sight = Some(sight);
                }
            }
            beat.features.source_part = beat.features.source.and_then(SourceDetail::part);
            beat.features.source_clock = beat.features.source.map(SourceDetail::clock);
            // Those who watched a deed are not the one who did it.
            if let Some(doer) = beat.features.actor.filter(|_| beat.features.deed.is_some()) { beat.features.uplifted.retain(|witness| *witness != doer); beat.features.unnerved.retain(|witness| *witness != doer); }
            beat.features.tide = Some(crate::tempo::band_of(source, tides[beat.root.min(events.len())], beat.features.actor.and_then(|actor| sides.iter().find(|(known, _)| *known == actor)).map(|(_, side)| *side)));
            beat.features.turn = beat.evidence.iter().filter_map(|id| source.log.get(*id)).any(|event| crate::tempo::turned(source, event));
        }
        // A deed owns its witnesses, but the blow that caused its turn also gets room.
        for event in events.iter().filter(|event|crate::tempo::turned(source,event)) {
            let mut cause=event.cause;
            for _ in 0..12 {
                let Some(index)=cause.and_then(|id|source.index_of(id)) else {break;};
                if matches!(events[index].kind,EventKind::AttackResolved {..}) {
                    if let Some(beat)=owner[index] {beats[beat as usize].features.turn=true;}
                    break;
                }
                cause=events[index].cause;
            }
        }
        // Blows struck by one action are one move, however many it reached.
        let mut moves: hashbrown::HashMap<(EventId,Option<ActorId>,Option<AbilityId>), Vec<u32>> = hashbrown::HashMap::new();
        for beat in &beats {
            let Some(action) = events[beat.root].cause.and_then(|cause| source.log.get(cause)) else { continue; };
            if matches!(events[beat.root].kind, EventKind::AttackResolved { .. }) && matches!(action.kind, EventKind::ActionResolved { .. } | EventKind::ActionLaunched {..}) { moves.entry((action.id,beat.features.actor,beat.features.ability)).or_default().push(beat.id); }
        }
        // Each action owns disjoint beats; only its chronicle-ordered blows fix their sweep.
        for blows in moves.values().filter(|blows| blows.len() > 1) { for id in blows { beats[*id as usize].sweep = Some(blows[0]); } }
        let mut reading = Reading { source, beats, order: Vec::new(), owner, duel: source.setup.combatants.len() == 2, hits };
        // Moments are weighed by what happened in them; what storylets add carries its authored weight.
        reading.weigh();
        reading.recognize(&vitals);
        reading
    }

    /// The blows of the move that begins with beat `first`, in the order they were struck.
    pub fn sweep(&self, first: u32) -> impl Iterator<Item = &Beat<'a>> { self.beats.iter().filter(move |beat| beat.sweep == Some(first)) }

    /// Adds a beat for every story shape the pack's storylets find in the log, and fixes
    /// the order of telling: an interpretation follows the moment its anchor belongs to.
    fn recognize(&mut self, vitals: &[(ActorId, i32, i32)]) {
        let source = self.source;
        let text: &'a NarrationPack = source.text;
        let moments = self.beats.len();
        let mut after: Vec<Vec<u32>> = vec![Vec::new(); moments];
        if !text.storylets.is_empty() {
            for found in Matcher::new(source, vitals).matches() {
                let storylet = &text.storylets[usize::from(found.storylet)];
                let Some(home) = self.owner[found.anchor] else { continue; };
                // The words can draw on the moment the shape was found in: its place, weapon and wound.
                let mut features = self.beats[home as usize].features.clone();
                match source.log.events[found.anchor].kind {
                    EventKind::WoundCreated { target, part, kind, severity } => { features.part = Some(part); features.part_of = Some(target); features.wound = Some(kind); features.severity = severity; }
                    EventKind::PartSevered { actor, part, .. } | EventKind::PartConditionChanged { actor, part, .. } => { features.part = Some(part); features.part_of = Some(actor); }
                    EventKind::ItemDropped { equipment, .. } => features.item = Some(equipment),
                    EventKind::ActionInterrupted { actor, ability, source: action_source, started, reason, .. } => {
                        features.ability = Some(ability); features.source = Some(SourceDetail::Exact(action_source)); features.source_owner = Some(actor); features.weapon = None; features.weapon_provenance = 0; features.family = None;
                        features.source_action = Some(started); features.source_part = action_source.part; features.source_clock = Some(action_source.clock); features.interruption = Some(reason);
                    }
                    EventKind::StatusApplied { status, .. } => features.status = Some(status),
                    _ => {}
                }
                let role = |index: usize| found.cast.get(index).copied();
                (features.actor, features.target, features.other, features.fourth) = (role(0), role(1), role(2), role(3));
                let id = self.beats.len() as u32;
                after[home as usize].push(id);
                self.beats.push(Beat { id, root: found.anchor, lead: found.anchor, key: text.keys[usize::from(storylet.present.0)].as_str(), features, evidence: found.evidence, span: found.span, significance: storylet.weight, followups: Vec::new(), storylet: Some(found.storylet), sweep: None });
            }
        }
        self.order = (0..moments as u32).flat_map(|id| std::iter::once(id).chain(after[id as usize].iter().copied())).collect();
    }

    /// Projects source identity and anatomical function from the observer's records only.
    /// An authoritative causal parent cannot fill a participant's missing observation.
    pub fn projected_features(&self, features: &Features, viewpoint: Viewpoint, upto: usize) -> Features {
        let mut projected = features.clone();
        let Viewpoint::Participant(viewer) = viewpoint else { return projected; };
        let events = &self.source.log.events[..upto.saturating_add(1).min(self.source.log.events.len())];
        if features.source_owner != Some(viewer) {
            projected.source = events.iter().rev().find_map(|event| match event.kind {
                EventKind::ActionIntentObserved { observer, source, detail, started, .. } if observer == viewer && Some(source) == features.source_owner && Some(started) == features.source_action => detail.map(SourceDetail::Observed),
                _ => None,
            });
        }
        projected.source_part = projected.source.and_then(SourceDetail::part);
        projected.source_clock = projected.source.map(SourceDetail::clock);
        if features.source_owner != Some(viewer) {
            projected.weapon = None; projected.weapon_provenance = 0; projected.family = None;
        }
        if let Some(actor) = features.anatomy_of {
            projected.live_heads = None; projected.working_heads = None;
            projected.live_eyes = None; projected.working_eyes = None; projected.sight = None;
            if let Some((live_heads, working_heads, live_eyes, working_eyes, sight)) = events.iter().rev().find_map(|event| match event.kind {
                EventKind::AnatomyChanged { actor: known, live_heads, working_heads, live_eyes, working_eyes, sight } if known == actor && viewer == actor => Some((Some(live_heads), Some(working_heads), Some(live_eyes), Some(working_eyes), Some(sight))),
                EventKind::AnatomyObserved { audience, actor: known, live_heads, working_heads, live_eyes, working_eyes, sight } if known == actor && self.source.log.observes(audience,viewer) && (actor!=viewer||audience==ObservationAudience::One(viewer)) => Some((live_heads, working_heads, live_eyes, working_eyes, sight)), _ => None,
            }) {
                projected.live_heads = live_heads; projected.working_heads = working_heads;
                projected.live_eyes = live_eyes; projected.working_eyes = working_eyes; projected.sight = sight;
            }
        }
        if let Some(Event {kind:EventKind::AnatomyObserved {audience,actor,live_heads,working_heads,live_eyes,working_eyes,sight},..})=self.source.log.events.get(upto) {
            let previous=self.source.log.events[..upto].iter().rev().find_map(|event|match event.kind {
                EventKind::AnatomyObserved {audience:known,actor:subject,live_heads:heads,working_heads:working,live_eyes:eyes,working_eyes:seeing,sight:sees} if subject==*actor&&self.source.log.observes(known,viewer)&&(viewer!=subject||known==ObservationAudience::One(viewer))=>Some((heads,working,eyes,seeing,sees)),_=>None,
            });
            projected.anatomy_change=self.source.log.observes(*audience,viewer)&&previous.is_some_and(|before|live_heads.is_some()&&before.0!=*live_heads||working_heads.is_some()&&before.1!=*working_heads||live_eyes.is_some()&&before.2!=*live_eyes||working_eyes.is_some()&&before.3!=*working_eyes||sight.is_some()&&before.4!=*sight);
        }
        projected
    }

    /// The heads and eyes a viewpoint last knew a body to have before the event at `before`.
    pub fn anatomy_before(&self, viewpoint: Viewpoint, subject: ActorId, before: usize) -> Option<(Option<u8>, Option<u8>)> {
        self.source.log.events[..before.min(self.source.log.events.len())].iter().rev().find_map(|event| match (viewpoint, &event.kind) {
            (Viewpoint::Omniscient, EventKind::AnatomyChanged { actor, live_heads, live_eyes, .. }) if *actor == subject => Some((Some(*live_heads), Some(*live_eyes))),
            (Viewpoint::Participant(viewer), EventKind::AnatomyChanged { actor, live_heads, live_eyes, .. }) if *actor == subject && viewer == subject => Some((Some(*live_heads), Some(*live_eyes))),
            (Viewpoint::Participant(viewer), EventKind::AnatomyObserved { audience, actor, live_heads, live_eyes, .. }) if *actor == subject && self.source.log.observes(*audience, viewer) && (subject != viewer || *audience == ObservationAudience::One(viewer)) => Some((*live_heads, *live_eyes)),
            _ => None,
        })
    }

    /// Names each beat for its heaviest event and weighs it.
    fn weigh(&mut self) {
        let source = self.source;
        let events = &source.log.events;
        let renewed = renewals(source);
        let anatomy_weight = source.text.weight(a2_battle::record::EVENT_KEYS.iter().position(|key| *key == "anatomy-changed").expect("anatomy event kind"));
        // Vitality coming back is a recovery; any other gauge moving is for the ledger beside the prose.
        let recovery_weight = source.text.weight(a2_battle::record::EVENT_KEYS.iter().position(|key| *key == "second-wind").expect("second-wind event kind"));
        // Whether a deed settled something between the sides, as distinct from a blow the others merely saw land: a
        // word that rallied someone who had lost heart or shook someone, a turn nobody had foretold, and the fall of the side's leader.
        // The first blood, a part broken, a telling blow, a blow turned aside, a wind-up broken and a rescue are told by
        // the blow or the rescue itself.
        let decides = |index: usize, kind: a2_battle::tempo::Deed, actor: Option<ActorId>, target: Option<ActorId>| {
            use a2_battle::tempo::Deed;
            // The last thing the log says of someone's nerve before this moment.
            let shaken = |who: Option<ActorId>| who.is_some_and(|who| events[..index].iter().rev().find_map(|event| match event.kind { EventKind::MoraleStateChanged { actor, state } if actor == who => Some(matches!(state, MoraleState::Shaken | MoraleState::Broken)), _ => None }).unwrap_or(false));
            match kind {
                // Heart put back into someone who had lost it.
                Deed::Rallied => shaken(target),
                // Caught unprepared by a turn nobody foretold is news the first time it happens to someone, not each time.
                Deed::UnknownPhase => !events[..index].iter().any(|earlier| matches!(earlier.kind, EventKind::Deed { kind: Deed::UnknownPhase, actor: caught, .. } if Some(caught) == actor)),
                Deed::Taunted | Deed::Switched | Deed::Held | Deed::Abandoned => true,
                Deed::FoeFelled => target.is_some_and(|felled| source.setup.combatants.iter().find(|combatant| combatant.id == felled).is_some_and(|combatant| combatant.leader || source.pack.species[combatant.species.index()].commander)),
                Deed::FirstBlood | Deed::TellingBlow | Deed::PartBroken | Deed::TurnedAside | Deed::Interrupted | Deed::Rescued | Deed::ExpectedPhase => false,
            }
        };
        // A rout of someone who then ran is told by the flight: their nerve broke and they went, one telling.
        let quiet_rout: Vec<bool> = events.iter().enumerate().map(|(index, event)| match event.kind {
            EventKind::Routed { actor } => events[index..].iter().any(|later| matches!(later.kind, EventKind::Fled { actor: ran } | EventKind::Left { actor: ran, how: a2_battle::pack::Leave::Flee } if ran == actor)),
            _ => false,
        }).collect();
        let flickers = sight_flickers(source);
        // Of one person's rescues of another, the first and the last are told (the last says how many there were); those between are the count.
        let middle_rescue: Vec<bool> = events.iter().enumerate().map(|(index, event)| match event.kind {
            EventKind::Stabilized { actor, by } => {
                let same = |other: &Event| matches!(other.kind, EventKind::Stabilized { actor: patient, by: rescuer } if (patient, rescuer) == (actor, by));
                events[..index].iter().any(same) && events[index + 1..].iter().any(same)
            }
            _ => false,
        }).collect();
        let stance_tag = source.pack.tag("stance");
        let is_stance = |status: StatusId| stance_tag.is_some_and(|tag| source.pack.statuses[status.index()].tags.contains(&tag));
        for beat in &mut self.beats {
            let positions: Vec<usize> = beat.evidence.iter().filter_map(|id| source.index_of(*id)).collect();
            let quiet_deed = beat.features.deed.is_some_and(|kind| !decides(beat.lead, kind, beat.features.actor, beat.features.target));
            let core = &source.pack.core;
            let weight = |index: usize| -> i32 {
                let event: &Event = &events[index];
                let base = source.text.weight(event.kind.index());
                match event.kind {
                    EventKind::AnatomyChanged {..} | EventKind::AnatomyObserved {..} if !beat.features.anatomy_change => 0,
                    // A lapse of sight too brief to matter is the stun that caused it, which the blow already told.
                    EventKind::AnatomyChanged {..} if flickers[index] => anatomy_weight / 4,
                    // A head or an eye lost with sight to spare was told as the part destroyed or severed; the count adds nothing to it.
                    EventKind::AnatomyObserved { actor, .. } => {
                        // What was seen of a body's change belongs to the authoritative change it follows.
                        let change = events[..index].iter().rposition(|earlier| earlier.tick == event.tick && matches!(earlier.kind, EventKind::AnatomyChanged { actor: owner, .. } if owner == actor));
                        if change.is_some_and(|change| flickers[change]) { anatomy_weight / 4 } else { anatomy_weight }
                    }
                    // Courage rising or failing in witnesses is the news of the blow that moved them, and the ledger beside it
                    // carries the figures; it is a moment of its own only where something was decided.
                    EventKind::Deed { kind, actor, target } if !decides(index, kind, Some(actor), Some(target)) => base / 2,
                    EventKind::Routed { .. } if quiet_rout[index] => 0,
                    EventKind::Stabilized { .. } if middle_rescue[index] => base / 4,
                    // Two sides meeting with neither a step ahead of the other is what the fight's first sentence already says.
                    EventKind::Opening { kind: a2_battle::tempo::Meeting::Meeting, .. } => base / 4,
                    // The first form a creature takes is how it came, not a turn; and a turn the fight's script tells in its own words needs no second telling.
                    EventKind::PhaseEntered { .. } if !events[..index].iter().any(|earlier| matches!(earlier.kind, EventKind::AttackResolved { .. })) || events.iter().any(|other| other.tick == event.tick && matches!(other.kind, EventKind::ScriptEvent { .. })) => base / 4,
                    EventKind::MoraleStateChanged { .. } if quiet_deed => 0,
                    EventKind::StatusApplied { status, .. } | EventKind::StatusExpired { status, .. } if quiet_deed && [core.heartened, core.exultant, core.shaken, core.broken].contains(&Some(status)) => 0,
                    // Taking up a stance is not news; what the stance met is told by the blow.
                    EventKind::StatusApplied { status, .. } if renewed[index] || is_stance(status) => 0,
                    // The status a boss's phase lays on it is the turn the fight takes there, however light a status weighs.
                    EventKind::StatusApplied { status, .. } if source.pack.bridge.as_ref().is_some_and(|bridge| bridge.bosses.iter().any(|boss| boss.phases.iter().any(|phase| phase.status == Some(status)))) => base.max(source.text.line_threshold),
                    EventKind::GaugeChanged { gauge, from, to, .. } if gauge == source.pack.core.vitality && to > from => recovery_weight,
                    // A wound weighs by how grave it is; a ladder step by how far down it went.
                    EventKind::WoundCreated { severity, .. } => base * i32::from(severity.clamp(1, 3)) / 2,
                    EventKind::PartConditionChanged { to, .. } => match to { Condition::Wounded => base / 3, Condition::Crippled => base, Condition::Gone => base * 5 / 4, Condition::Sound => 0 },
                    EventKind::AttackResolved { degree: Degree::Miss, .. } => base / 2,
                    _ => base,
                }
            };
            let line = source.text.line_threshold;
            // A deed that decided nothing, or harm no blow dealt (a venom's tick), gives way to what its moment did tell (a rout it set off, a fall).
            // So does a blow that only broke someone's action off and left nothing else behind it: the interruption is the news.
            let breaks_off = matches!(events[beat.lead].kind, EventKind::AttackResolved { .. }) && weight(beat.lead) < line
                && positions.iter().any(|&index| matches!(events[index].kind, EventKind::ActionInterrupted { .. }))
                && !positions.iter().any(|&index| matches!(events[index].kind, EventKind::WoundCreated { .. } | EventKind::PartConditionChanged { .. } | EventKind::PartSevered { .. } | EventKind::PartDestroyed { .. } | EventKind::Died { .. } | EventKind::Downed { .. } | EventKind::ItemDropped { .. } | EventKind::StatusApplied { .. } | EventKind::Routed { .. } | EventKind::Fled { .. } | EventKind::Stabilized { .. }));
            let lead_is_action = matches!(events[beat.lead].kind, EventKind::ActionStarted { .. } | EventKind::ActionResolved { .. } | EventKind::ScriptEvent { .. })
                || (matches!(events[beat.lead].kind, EventKind::Deed { .. } | EventKind::DamageApplied { .. }) && weight(beat.lead) < line) || breaks_off;
            // A plain action is named for what it did (fled, recovered a weapon, raised a guard),
            // and so is a turn the fight was scripted to take (who arrived, what came over whom).
            if lead_is_action && let Some(&best) = positions.iter().skip(1).max_by_key(|&&index| (weight(index), std::cmp::Reverse(index))) && weight(best) > weight(beat.lead) {
                beat.lead = best;
                beat.key = events[best].kind.key();
            }
            let heaviest = positions.iter().map(|&index| weight(index)).max().unwrap_or(0);
            let rest: i32 = positions.iter().map(|&index| weight(index)).sum::<i32>() - heaviest;
            beat.significance = (heaviest + rest / 8).clamp(0, 1000);
            // A rout is told as the rout: not also as the state that names it, nor as the wavering that led there in the same breath.
            let routs = |actor: ActorId| positions.iter().any(|&index| matches!(events[index].kind, EventKind::Routed { actor: routed } if routed == actor));
            let redundant = |kind: &EventKind| matches!(kind, EventKind::StatusApplied { actor, status, .. } if Some(*status) == core.downed || Some(*status) == core.disarmed || Some(*status) == core.stabilized
                || ((Some(*status) == core.broken || Some(*status) == core.shaken) && routs(*actor)));
            beat.followups = positions.iter().copied().filter(|&index| index != beat.lead && weight(index) >= line && followup(&events[index].kind) && !redundant(&events[index].kind)).collect();
        }
    }
}

/// Whether a change in a body's heads and eyes (live heads, working heads, live eyes, working eyes,
/// sight) is news. A head or an eye lost is, and sight lost or come back is; whether the one head or
/// the two eyes of a body still work, with sight unchanged, is not, since the body is what it was.
/// What an observer was told of someone's anatomy: heads, working heads, eyes, working eyes, sight.
type ObservedAnatomy = (Option<u8>, Option<u8>, Option<u8>, Option<u8>, Option<bool>);

/// The latest entry of a history kept in log order that lies before `position`.
fn latest_before<T: Copy>(history: Option<&Vec<(usize, T)>>, position: usize) -> Option<T> {
    let history = history?;
    history.partition_point(|(at, _)| *at < position).checked_sub(1).map(|last| history[last].1)
}

fn anatomy_matters(before: (u8, u8, u8, u8, bool), now: (u8, u8, u8, u8, bool)) -> bool {
    before.0 != now.0 || before.2 != now.2 || before.4 != now.4
}

/// Ticks within which sight lost and found again is a flicker, not an event: the head that stopped
/// working a moment is the stun that caused it.
const SIGHT_FLICKER: u32 = 60;

/// For each event of the log, whether it is one end of a lapse of sight shorter than `SIGHT_FLICKER`
/// in a body that lost no head or eye while it lasted.
fn sight_flickers(source: Source<'_>) -> Vec<bool> {
    let events = &source.log.events;
    let mut flickers = vec![false; events.len()];
    // For each body, the event where sight was lost and the counts it had then.
    let mut blind: Vec<(ActorId, usize, (u8, u8))> = Vec::new();
    // Bodies whose lapse of sight has been told once: a body that goes dark and clears again and again is not told each time.
    let mut told: Vec<ActorId> = Vec::new();
    for (index, event) in events.iter().enumerate() {
        let EventKind::AnatomyChanged { actor, live_heads, live_eyes, sight, .. } = event.kind else { continue; };
        let now = (live_heads, live_eyes);
        if !sight {
            if !blind.iter().any(|(known, ..)| *known == actor) { blind.push((actor, index, now)); }
        } else if let Some(at) = blind.iter().position(|(known, ..)| *known == actor) {
            let (_, lost, held) = blind.remove(at);
            let brief = held == now && event.tick.saturating_sub(events[lost].tick) < SIGHT_FLICKER;
            if brief || told.contains(&actor) { flickers[lost] = true; flickers[index] = true; } else { told.push(actor); }
        }
    }
    flickers
}

/// For each event of the log, whether it lays a status again on someone still under it.
/// That changes nothing a reader would see; and one that works on its bearer a little at
/// a time (a venom, a fire) is news the first time it takes hold, not each time it is
/// renewed after lapsing.
fn renewals(source: Source<'_>) -> Vec<bool> {
    let mut carrying: Vec<(ActorId, a2_battle::StatusId, a2_battle::state::ControlScope)> = Vec::new();
    source.log.events.iter().map(|event| match event.kind {
        EventKind::StatusApplied { actor, status, scope, .. } => { let known = carrying.contains(&(actor, status, scope)); if !known { carrying.push((actor, status, scope)); } known }
        EventKind::StatusExpired { actor, status, scope } => { if source.pack.statuses[status.index()].periodic.is_empty() { carrying.retain(|entry| *entry != (actor, status, scope)); } false }
        _ => false,
    }).collect()
}

/// Records that a part has come to at least `condition`.
fn wear(worn: &mut Vec<(ActorId, PartId, Condition)>, actor: ActorId, part: PartId, condition: Condition) {
    match worn.iter_mut().find(|(owner, known, _)| *owner == actor && *known == part) {
        Some(entry) => entry.2 = entry.2.max(condition),
        None => worn.push((actor, part, condition)),
    }
}

/// Consequences that read as their own sentence after the blow that caused them.
fn followup(kind: &EventKind) -> bool {
    matches!(kind, EventKind::PartSevered { .. } | EventKind::ItemDropped { .. } | EventKind::Downed { .. } | EventKind::Died { .. } | EventKind::ActionInterrupted { .. }
        | EventKind::StatusApplied { .. } | EventKind::PartConditionChanged { to: Condition::Crippled, .. } | EventKind::Fled { .. } | EventKind::Surrendered { .. }
        | EventKind::Caught { .. } | EventKind::SurrenderRefused { .. } | EventKind::Stabilized { .. } | EventKind::Intercepted { .. } | EventKind::Routed { .. } | EventKind::MercyShown { .. })
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_battle::record::MoraleState;
    use a2_battle::setup::{Arena, Limits};

    fn empty_setup() -> Setup {
        Setup { seed: 1, limits: Limits { max_events: 100, max_ticks: 100 }, arena: Arena::default(), sides: Vec::new(), combatants: Vec::new(), script: Vec::new(), opening: None }
    }

    fn action_source(part: Option<PartId>) -> ActionSource {
        ActionSource { instance: AbilityInstanceId(3), generation: SourceGeneration(0), clock: 1, part, hands: 2 }
    }

    #[test]
    fn participant_sources_require_an_observation_of_the_exact_action() {
        let pack = BattlePack::default();
        let text = NarrationPack { weights: vec![400; a2_battle::record::EVENT_KINDS], ..NarrationPack::default() };
        let setup = empty_setup();
        let dossier = Dossier::default();
        let source = action_source(Some(PartId(4)));
        let redacted = action_source(None);
        let log = Log { audiences:Vec::new(), events: vec![
            Event { id: EventId(0), tick: 0, cause: None, kind: EventKind::BattleStarted },
            Event { id: EventId(1), tick: 1, cause: Some(EventId(0)), kind: EventKind::ActionStarted { actor: ActorId(1), ability: AbilityId(0), target: None, aim: None, source } },
            Event { id: EventId(2), tick: 2, cause: Some(EventId(1)), kind: EventKind::ActionIntentObserved { observer: ActorId(0), source: ActorId(1), cue: CueId(0), specificity: 3, ability: Some(AbilityId(0)), eta: Some(4), detail: Some(redacted.observed()), started: EventId(1) } },
            Event { id: EventId(3), tick: 3, cause: Some(EventId(0)), kind: EventKind::PartDestroyed { actor: ActorId(1), part: PartId(4), by: None } },
            Event { id: EventId(4), tick: 3, cause: Some(EventId(3)), kind: EventKind::ActionInterrupted { actor: ActorId(1), ability: AbilityId(0), by: None, refund: true, source, started: EventId(1), reason: a2_battle::record::InterruptionReason::SourceLost } },
            Event { id: EventId(5), tick: 5, cause: Some(EventId(0)), kind: EventKind::ActionStarted { actor: ActorId(1), ability: AbilityId(0), target: None, aim: None, source } },
            Event { id: EventId(6), tick: 6, cause: Some(EventId(5)), kind: EventKind::ActionResolved { actor: ActorId(1), ability: AbilityId(0), source } },
        ] };
        let reading = Reading::new(Source { pack: &pack, text: &text, setup: &setup, dossier: &dossier, log: &log, trace: None });
        let interrupted = Features { actor: Some(ActorId(1)), source_owner: Some(ActorId(1)), source: Some(SourceDetail::Exact(source)), source_action: Some(EventId(1)),weapon:Some(EquipmentId(1)),weapon_provenance:9,family:Some(FamilyId(0)), ..Features::default() };
        let participant = reading.projected_features(&interrupted, Viewpoint::Participant(ActorId(0)), 4);
        assert_eq!(participant.source,Some(SourceDetail::Observed(redacted.observed())));
        assert_eq!(participant.source.and_then(SourceDetail::exact),None,"an observed gesture has no private ability slot");
        assert_eq!((participant.weapon,participant.weapon_provenance,participant.family),(None,0,None),"physical source detail does not identify private granting gear");
        assert_eq!(participant.source_clock, Some(1));
        assert_eq!(participant.source_part, None, "a causal parent cannot reveal an unobserved part");
        let unseen = Features { source_action: Some(EventId(5)), ..interrupted.clone() };
        assert_eq!(reading.projected_features(&unseen, Viewpoint::Participant(ActorId(0)), 6).source, None, "an earlier action's cue does not reveal this action's source");
        assert_eq!(reading.projected_features(&interrupted, Viewpoint::Participant(ActorId(1)), 4).source, Some(SourceDetail::Exact(source)));
        assert_eq!(reading.projected_features(&interrupted, Viewpoint::Omniscient, 4).source, Some(SourceDetail::Exact(source)));
        let recast = Features { actor: Some(ActorId(0)), source_action: Some(EventId(5)), ..interrupted };
        assert_eq!(reading.projected_features(&recast, Viewpoint::Participant(ActorId(0)), 6).source, None, "a storylet's first actor does not own the action source");
    }

    #[test]
    fn a_launched_impact_retains_its_observed_startup_identity() {
        let pack=BattlePack::default();
        let text=NarrationPack {weights:vec![400;a2_battle::record::EVENT_KINDS],..NarrationPack::default()};
        let setup=empty_setup();let dossier=Dossier::default();let source=action_source(None);
        let log=Log {audiences:Vec::new(),events:vec![
            Event {id:EventId(0),tick:0,cause:None,kind:EventKind::ActionStarted {actor:ActorId(1),ability:AbilityId(0),target:Some(ActorId(0)),aim:None,source}},
            Event {id:EventId(1),tick:1,cause:Some(EventId(0)),kind:EventKind::ActionIntentObserved {observer:ActorId(0),source:ActorId(1),cue:CueId(0),specificity:3,ability:Some(AbilityId(0)),eta:Some(5),detail:Some(source.observed()),started:EventId(0)}},
            Event {id:EventId(2),tick:2,cause:Some(EventId(0)),kind:EventKind::ActionLaunched {actor:ActorId(1),ability:AbilityId(0),source,impact_at:5}},
            Event {id:EventId(3),tick:5,cause:Some(EventId(2)),kind:EventKind::AttackResolved {attacker:ActorId(1),target:ActorId(0),ability:AbilityId(0),location:None,margin:0,degree:Degree::Miss}},
        ]};
        let reading=Reading::new(Source {pack:&pack,text:&text,setup:&setup,dossier:&dossier,log:&log,trace:None});
        let features=&reading.beats[reading.owner[3].unwrap() as usize].features;
        assert_eq!(features.source_action,Some(EventId(0)));
        assert_eq!(reading.projected_features(features,Viewpoint::Participant(ActorId(0)),3).source,Some(SourceDetail::Observed(source.observed())));
    }

    #[test]
    fn event_only_anatomy_distinguishes_observed_structure_from_known_function() {
        let pack = BattlePack::default();
        let text = NarrationPack { weights: vec![400; a2_battle::record::EVENT_KINDS], ..NarrationPack::default() };
        let setup = empty_setup();
        let dossier = Dossier::default();
        let log = Log { audiences:Vec::new(), events: vec![
            Event { id: EventId(0), tick: 0, cause: None, kind: EventKind::BattleStarted },
            Event { id: EventId(1), tick: 1, cause: Some(EventId(0)), kind: EventKind::AnatomyChanged { actor: ActorId(1), live_heads: 2, working_heads: 1, live_eyes: 4, working_eyes: 2, sight: true } },
            Event { id: EventId(2), tick: 1, cause: Some(EventId(1)), kind: EventKind::AnatomyObserved { audience:ObservationAudience::One(ActorId(0)), actor: ActorId(1), live_heads: Some(2), working_heads: None, live_eyes: Some(4), working_eyes: None, sight: None } },
            Event { id: EventId(3), tick: 2, cause: Some(EventId(0)), kind: EventKind::AnatomyChanged { actor: ActorId(1), live_heads: 1, working_heads: 0, live_eyes: 2, working_eyes: 0, sight: false } },
        ] };
        let trace = Trace { records: vec![a2_battle::record::TraceRecord { event: EventId(3), detail: a2_battle::record::Detail::Threshold { part: PartId(0), share: 1000, threshold: 900 } }] };
        let source = Source { pack: &pack, text: &text, setup: &setup, dossier: &dossier, log: &log, trace: None };
        let reading = Reading::new(source);
        let full = Reading::new(Source { trace: Some(&trace), ..source });
        assert_eq!(reading.beats.iter().map(|beat| &beat.features).collect::<Vec<_>>(), full.beats.iter().map(|beat| &beat.features).collect::<Vec<_>>());
        let features = &reading.beats[reading.owner[3].unwrap() as usize].features;
        assert_eq!((features.live_heads, features.working_heads, features.live_eyes, features.working_eyes, features.sight), (Some(1), Some(0), Some(2), Some(0), Some(false)));
        let remote = reading.projected_features(features, Viewpoint::Participant(ActorId(0)), 3);
        assert_eq!((remote.live_heads, remote.working_heads, remote.live_eyes, remote.working_eyes, remote.sight), (Some(2), None, Some(4), None, None));
        let owner = reading.projected_features(features, Viewpoint::Participant(ActorId(1)), 3);
        assert_eq!(owner.sight, Some(false));
        assert_eq!(owner.working_heads, Some(0));
        let unknown = reading.projected_features(features, Viewpoint::Participant(ActorId(2)), 3);
        assert_eq!((unknown.live_heads, unknown.live_eyes, unknown.sight), (None, None, None));
    }

    #[test]
    fn shared_audiences_compare_each_viewers_history_and_preserve_private_own_function() {
        let pack=BattlePack::default();let text=NarrationPack {weights:vec![400;a2_battle::record::EVENT_KINDS],..NarrationPack::default()};
        let setup=empty_setup();let dossier=Dossier::default();
        let changed=|eyes|EventKind::AnatomyChanged {actor:ActorId(2),live_heads:2,working_heads:2,live_eyes:eyes,working_eyes:eyes,sight:true};
        let public=|audience,eyes|EventKind::AnatomyObserved {audience:ObservationAudience::Set(ObservationAudienceId(audience)),actor:ActorId(2),live_heads:Some(2),working_heads:None,live_eyes:Some(eyes),working_eyes:None,sight:None};
        let private=|eyes|EventKind::AnatomyObserved {audience:ObservationAudience::One(ActorId(2)),actor:ActorId(2),live_heads:Some(2),working_heads:Some(2),live_eyes:Some(eyes),working_eyes:Some(eyes),sight:Some(true)};
        let kinds=vec![changed(2),public(0,2),private(2),changed(1),public(1,1),private(1),public(0,1),private(1)];
        let log=Log {audiences:vec![vec![ActorId(0),ActorId(1),ActorId(2)],vec![ActorId(1),ActorId(2)]],events:kinds.into_iter().enumerate().map(|(id,kind)|Event {id:EventId(id as u32),tick:id as u32,cause:None,kind}).collect()};
        let reading=Reading::new(Source {pack:&pack,text:&text,setup:&setup,dossier:&dossier,log:&log,trace:None});
        let features=&reading.beats[reading.owner[6].unwrap() as usize].features;
        let regained=reading.projected_features(features,Viewpoint::Participant(ActorId(0)),6);
        assert!(regained.anatomy_change,"the returning viewer's prior observation still had two eyes");
        assert_eq!((regained.live_eyes,regained.working_eyes,regained.sight),(Some(1),None,None));
        assert!(!reading.projected_features(features,Viewpoint::Participant(ActorId(1)),6).anatomy_change,"the continuing viewer already observed the loss");
        let private=reading.projected_features(features,Viewpoint::Participant(ActorId(2)),6);
        assert_eq!((private.working_heads,private.working_eyes,private.sight),(Some(2),Some(1),Some(true)),"the cohort's partial tuple does not erase the owner's exact function");
        let masked=reading.projected_features(&reading.beats[reading.owner[4].unwrap() as usize].features,Viewpoint::Participant(ActorId(0)),4);
        assert_eq!(masked.live_eyes,Some(2),"a cohort that excluded the viewer cannot disclose the new eye count");
        assert!(log.observes(ObservationAudience::Set(ObservationAudienceId(0)),ActorId(2)),"the immutable cohort includes its subject");
    }

    #[test]
    fn a_witness_reaction_preserves_the_blow_and_deed_participants() {
        let pack=BattlePack::default();
        let text=NarrationPack {weights:vec![400;a2_battle::record::EVENT_KINDS],..NarrationPack::default()};
        let setup=Setup {seed:1,limits:Limits {max_events:100,max_ticks:100},arena:Arena::default(),sides:Vec::new(),combatants:Vec::new(),script:Vec::new(),opening:None};
        let dossier=Dossier::default();
        let log=Log {audiences:Vec::new(),events:vec![
            Event {id:EventId(0),tick:0,cause:None,kind:EventKind::BattleStarted},
            Event {id:EventId(1),tick:1,cause:Some(EventId(0)),kind:EventKind::AttackResolved {attacker:ActorId(0),target:ActorId(1),ability:AbilityId(0),location:None,margin:0,degree:Degree::Hit}},
            Event {id:EventId(2),tick:1,cause:Some(EventId(1)),kind:EventKind::MoraleStateChanged {actor:ActorId(1),state:MoraleState::Shaken}},
            Event {id:EventId(3),tick:1,cause:Some(EventId(1)),kind:EventKind::Deed {actor:ActorId(0),target:ActorId(1),kind:a2_battle::tempo::Deed::FirstBlood}},
            Event {id:EventId(4),tick:1,cause:Some(EventId(3)),kind:EventKind::MoraleStateChanged {actor:ActorId(1),state:MoraleState::Steady}},
        ]};
        let reading=Reading::new(Source {pack:&pack,text:&text,setup:&setup,dossier:&dossier,log:&log,trace:None});
        for event in [EventId(1),EventId(3)] {
            let beat=&reading.beats[reading.owner[event.0 as usize].unwrap() as usize];
            assert_eq!(beat.features.actor,Some(ActorId(0)),"{}",beat.key);
            assert_eq!(beat.features.target,Some(ActorId(1)),"{}",beat.key);
        }
    }
}
