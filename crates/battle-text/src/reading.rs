//! Reading a battle: the Log reduced into beats. A beat is the unit of narration: one
//! action's resolution with everything it caused, cast into roles and weighed, or a
//! story shape a storylet recognized across several such moments.

use a2_battle::ids::*;
use a2_battle::pack::{BattlePack, EquipKind, GuardKind, Leave};
use a2_battle::record::{Condition, Degree, Event, EventKind, Log, Trace};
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

/// What can be said of a beat, for template conditions and holes.
#[derive(Clone, Debug, Default)]
pub struct Features {
    pub deed: Option<a2_battle::tempo::Deed>,
    pub tide: Option<a2_battle::tempo::TideBand>,
    pub turn: bool,
    pub reaction: Option<crate::pack::Reaction>,
    pub lifted: Option<bool>,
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
    pub count: u16,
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
    naturals: Vec<EquipmentId>,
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
    /// brought in by the fight's script.
    pub fn entrant(&self, actor: ActorId) -> Option<&'a CombatantSetup> { self.entrants().find(|combatant| combatant.id == actor) }
    /// Everyone who is ever in the fight: those there at the start, then those who arrive.
    pub fn entrants(&self) -> impl Iterator<Item = &'a CombatantSetup> + 'a {
        let setup = self.setup;
        setup.combatants.iter().chain(setup.script.iter().filter_map(|step| match &step.action { ScriptAction::Spawn(combatant) => Some(&**combatant), _ => None }))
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

/// Event kinds that open a beat of their own rather than joining the beat that caused them.
fn opens(kind: &EventKind) -> bool {
    matches!(kind, EventKind::BossDefeated {..} | EventKind::PhaseEntered {..} | EventKind::PartDestroyed {..} | EventKind::WeaponDrawn {..} | EventKind::NerveTest {..} | EventKind::Switched {..} | EventKind::Covered {..} | EventKind::Opening {..} | EventKind::SecondWind {..} | EventKind::Deed {..} | EventKind::BattleStarted | EventKind::ActionStarted { .. } | EventKind::ActionResolved { .. } | EventKind::AttackResolved { .. } | EventKind::ScriptEvent { .. }
        | EventKind::BattleEnded { .. } | EventKind::SideResolved { .. } | EventKind::ObjectiveMet { .. })
}

impl<'a> Reading<'a> {
    pub fn new(source: Source<'a>) -> Reading<'a> {
        let pack = source.pack;
        let events = &source.log.events;
        let opening = source.opening();
        let mut holdings: Vec<Holding> = opening.state().actors.iter().map(|fighter| {
            let weapon = fighter.gear.iter().find(|gear| !gear.lost && !pack.equipment[gear.def.index()].natural && weapon_family(pack, gear.def).is_some()).map(|gear| (gear.def, gear.provenance, gear.part));
            let naturals = fighter.gear.iter().filter(|gear| pack.equipment[gear.def.index()].natural && weapon_family(pack, gear.def).is_some()).map(|gear| gear.def).collect();
            let vitality = fighter.gauges[pack.core.vitality.index()];
            Holding { actor: fighter.id, weapon, naturals, vitality: vitality.cur, vitality_max: vitality.max.max(1) }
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
        // Count catches per runner so later attempts can be worded as repeats.
        let mut failed_flees: Vec<(ActorId, u16)> = Vec::new();
        for (index, event) in events.iter().enumerate() {
            let parent = event.cause.filter(|cause| Some(*cause) != root).and_then(|cause| source.index_of(cause)).and_then(|at| owner[at]);
            // Everything one combatant brought into the fight from before it is one moment, however many hurts it was.
            let carried = match event.kind { EventKind::EnteredHurt { actor, .. } => beats.iter().find(|beat| beat.key == "entered-hurt" && beat.features.actor == Some(actor)).map(|beat| beat.id), _ => None };
            let beat = match (carried, parent) {
                (Some(beat), _) => beat,
                (None, Some(beat)) if !opens(&event.kind)&&!matches!(event.kind,EventKind::DamageApplied {target,..} if beats[beat as usize].features.target.is_some_and(|known|known!=target)) => beat,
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
                    features.part_of = Some(target);
                    features.part_was = location.map(|part| worn.iter().find(|(owner, known, _)| *owner == target && *known == part).map_or(Condition::Sound, |entry| entry.2));
                    if let Some(at) = hold(attacker) {
                        // The weapon is the one the technique belongs to: a creature with an axe in its hand still sweeps with its tail.
                        let grants = |equipment: EquipmentId| weapon_family(pack, equipment).is_some_and(|family| pack.families[family.index()].abilities.contains(&ability));
                        let held = holdings[at].weapon.map(|(equipment, provenance, _)| (equipment, provenance));
                        let natural = |wanted: &dyn Fn(EquipmentId) -> bool| holdings[at].naturals.iter().copied().find(|equipment| wanted(*equipment)).map(|equipment| (equipment, 0));
                        let wielded = held.filter(|(equipment, _)| grants(*equipment)).or_else(|| natural(&grants)).or(held).or_else(|| natural(&|_| true));
                        if let Some((equipment, provenance)) = wielded {
                            features.weapon = Some(equipment);
                            features.weapon_provenance = provenance;
                            features.family = weapon_family(pack, equipment);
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
                    features.count += 1;
                    if prosthetic.is_some() { made.push((actor, part)); }
                    // The gravest of them is the one told by name: a part gone before a wound.
                    if features.actor.is_none() || (wound.is_none() && !features.severed && !features.made) {
                        features.part = Some(part);
                        features.part_of = Some(actor);
                        features.wound = wound;
                        features.severed = source.setup.combatants.iter().find(|combatant|combatant.id==actor).is_some_and(|combatant|combatant.injuries.iter().any(|injury|injury.part==part&&injury.detached))&&prosthetic.is_none();
                        features.made = prosthetic.is_some();
                        features.prosthetic = prosthetic;
                    }
                    features.actor = Some(actor);
                }
                EventKind::WeaponWorn { actor, equipment } => { features.item = Some(equipment); if features.actor.is_none() { features.actor = Some(actor); } }
                EventKind::StatusApplied { actor, status, by, .. } => {
                    if features.status.is_none() { features.status = Some(status); }
                    if features.actor.is_none() { features.actor = Some(actor); features.target = by; }
                    // Going down and losing a weapon are told as the fall and the drop they are, not as states a blow left someone in.
                    let core = &pack.core;
                    let own_telling = [core.downed, core.disarmed, core.stabilized].contains(&Some(status));
                    if features.degree.is_some() && landing && features.target == Some(actor) && !renewed[index] && !own_telling && !features.left.contains(&status) { features.left.push(status); }
                }
                EventKind::StatusExpired { actor, status } => { if features.actor.is_none() { features.actor = Some(actor); features.status = Some(status); } }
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
                EventKind::ActionStarted { actor, ability, target, .. } => { features.actor = Some(actor); features.target = target; features.ability = Some(ability); }
                EventKind::ActionIntentObserved { cue, .. } => { if features.cue.is_none() { features.cue = Some(cue); } }
                EventKind::ActionResolved { actor, ability } => { features.actor = Some(actor); features.ability = Some(ability); }
                EventKind::ActionInterrupted { actor, ability, by, .. } => { if features.actor.is_none() { features.actor = Some(actor); features.target = by; features.ability = Some(ability); } }
                EventKind::Intercepted { protector, protected, attacker } => { features.other = Some(attacker); if features.actor.is_none() { features.actor = Some(protector); features.target = Some(protected); } }
                EventKind::Fled { actor } | EventKind::Routed { actor } | EventKind::Surrendered { actor } | EventKind::Left { actor, how: Leave::Flee | Leave::Surrender }
                | EventKind::TriggerCapped { actor } | EventKind::IntentRejected { actor, .. } => { if features.actor.is_none() { features.actor = Some(actor); } }
                // A witness reacting to a blow is not the fighter who struck it.
                EventKind::MoraleStateChanged { actor, .. } => { if features.actor.is_none() { features.actor = Some(actor); } }
                EventKind::Moved { actor, .. } => { features.actor = Some(actor); }
                EventKind::Stabilized { actor, by } | EventKind::Treated { actor, by, .. } | EventKind::TempoGranted { actor, by } | EventKind::SurrenderRefused { actor, by } => {
                    if features.actor.is_none() || matches!(event.kind, EventKind::SurrenderRefused { .. }) { features.actor = Some(actor); features.target = Some(by); }
                }
                EventKind::Caught { actor, by } => {
                    let count = match failed_flees.iter_mut().find(|(known, _)| *known == actor) {
                        Some((_, count)) => { *count += 1; *count },
                        None => { failed_flees.push((actor, 1)); 1 },
                    };
                    features.actor = Some(actor);
                    features.target = Some(by);
                    features.count = count;
                }
                EventKind::SpeechAct { actor, ability, target } => { features.actor = Some(actor); features.target = target; features.ability = Some(ability); }
                EventKind::Reacted { actor, ability, against } => { if features.actor.is_none() { features.actor = Some(actor); features.target = Some(against); features.ability = Some(ability); } }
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
                EventKind::PhaseEntered {actor,..}=>features.actor=Some(actor),
                EventKind::PartDestroyed {actor,part,by}=>{features.actor=by;features.target=Some(actor);features.part=Some(part);features.part_of=Some(actor);}
                EventKind::TideChanged {by,..} => features.actor=by,
                EventKind::Opening {kind,..} => features.opening=Some(match kind {a2_battle::tempo::Meeting::Meeting=>crate::pack::OpeningKind::Meeting,a2_battle::tempo::Meeting::Drop(_)=>crate::pack::OpeningKind::Drop,a2_battle::tempo::Meeting::Ambush(_)=>crate::pack::OpeningKind::Ambush,a2_battle::tempo::Meeting::Blunder=>crate::pack::OpeningKind::Blunder}),
                EventKind::BattleStarted | EventKind::BattleEnded { .. } | EventKind::ZoneChanged { .. } => {}
            }
        }
        for beat in &mut beats {
            beat.features.tide = Some(crate::tempo::band(source, beat.features.actor, beat.root));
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
            if matches!(events[beat.root].kind, EventKind::AttackResolved { .. }) && matches!(action.kind, EventKind::ActionResolved { .. }) { moves.entry((action.id,beat.features.actor,beat.features.ability)).or_default().push(beat.id); }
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
                    EventKind::ActionInterrupted { ability, .. } => features.ability = Some(ability),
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

    /// Names each beat for its heaviest event and weighs it.
    fn weigh(&mut self) {
        let source = self.source;
        let events = &source.log.events;
        let renewed = renewals(source);
        for beat in &mut self.beats {
            let positions: Vec<usize> = beat.evidence.iter().filter_map(|id| source.index_of(*id)).collect();
            let weight = |index: usize| -> i32 {
                let event: &Event = &events[index];
                let base = source.text.weight(event.kind.index());
                match event.kind {
                    EventKind::StatusApplied { .. } if renewed[index] => 0,
                    // A wound weighs by how grave it is; a ladder step by how far down it went.
                    EventKind::WoundCreated { severity, .. } => base * i32::from(severity.clamp(1, 3)) / 2,
                    EventKind::PartConditionChanged { to, .. } => match to { Condition::Wounded => base / 3, Condition::Crippled => base, Condition::Gone => base * 5 / 4, Condition::Sound => 0 },
                    EventKind::AttackResolved { degree: Degree::Miss, .. } => base / 2,
                    _ => base,
                }
            };
            let lead_is_action = matches!(events[beat.lead].kind, EventKind::ActionResolved { .. } | EventKind::ScriptEvent { .. });
            // A plain action is named for what it did (fled, recovered a weapon, raised a guard),
            // and so is a turn the fight was scripted to take (who arrived, what came over whom).
            if lead_is_action && let Some(&best) = positions.iter().skip(1).max_by_key(|&&index| (weight(index), std::cmp::Reverse(index))) && weight(best) > weight(beat.lead) {
                beat.lead = best;
                beat.key = events[best].kind.key();
            }
            let heaviest = positions.iter().map(|&index| weight(index)).max().unwrap_or(0);
            let rest: i32 = positions.iter().map(|&index| weight(index)).sum::<i32>() - heaviest;
            beat.significance = (heaviest + rest / 8).clamp(0, 1000);
            let line = source.text.line_threshold;
            // A rout is told as the rout: not also as the state that names it, nor as the wavering that led there in the same breath.
            let routs = |actor: ActorId| positions.iter().any(|&index| matches!(events[index].kind, EventKind::Routed { actor: routed } if routed == actor));
            let core = &source.pack.core;
            let redundant = |kind: &EventKind| matches!(kind, EventKind::StatusApplied { actor, status, .. } if Some(*status) == core.downed || Some(*status) == core.disarmed || Some(*status) == core.stabilized
                || ((Some(*status) == core.broken || Some(*status) == core.shaken) && routs(*actor)));
            beat.followups = positions.iter().copied().filter(|&index| index != beat.lead && weight(index) >= line && followup(&events[index].kind) && !redundant(&events[index].kind)).collect();
        }
    }
}

/// For each event of the log, whether it lays a status again on someone still under it.
/// That changes nothing a reader would see; and one that works on its bearer a little at
/// a time (a venom, a fire) is news the first time it takes hold, not each time it is
/// renewed after lapsing.
fn renewals(source: Source<'_>) -> Vec<bool> {
    let mut carrying: Vec<(ActorId, a2_battle::StatusId)> = Vec::new();
    source.log.events.iter().map(|event| match event.kind {
        EventKind::StatusApplied { actor, status, .. } => { let known = carrying.contains(&(actor, status)); if !known { carrying.push((actor, status)); } known }
        EventKind::StatusExpired { actor, status } => { if source.pack.statuses[status.index()].periodic.is_empty() { carrying.retain(|entry| *entry != (actor, status)); } false }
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

    #[test]
    fn a_witness_reaction_preserves_the_blow_and_deed_participants() {
        let pack=BattlePack::default();
        let text=NarrationPack {weights:vec![400;a2_battle::record::EVENT_KINDS],..NarrationPack::default()};
        let setup=Setup {seed:1,limits:Limits {max_events:100,max_ticks:100},arena:Arena::default(),sides:Vec::new(),combatants:Vec::new(),script:Vec::new(),opening:None};
        let dossier=Dossier::default();
        let log=Log {events:vec![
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
