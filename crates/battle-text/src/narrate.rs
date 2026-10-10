//! Realization and composition: beats become sentences at a chosen tier and viewpoint.
//!
//! Phrase choice is specificity-ranked (the template that requires the most of the
//! moment wins) and rotates among equals from a keyed stream of its own, so narrating
//! a fight can never shift the fight, and narrating it twice gives the same words.

use hashbrown::{HashMap, HashSet};

use a2_battle::ids::*;
use a2_battle::pack::{EquipKind, GuardKind};
use a2_battle::record::{Condition, Degree, Event, EventKind, MoraleState};
use a2_battle::setup::SideResult;

use crate::dossier::Pronouns;
use crate::mention::{self, Concept, Links, Marked, Mention, Span, marked};
use crate::naming::{self, plain};
use crate::pack::*;
use crate::reading::{Beat, Features, Reading, SourceDetail, Viewpoint};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tier {
    Headline,
    Full,
}

#[derive(Clone, Debug)]
pub struct Sentence {
    pub text: String,
    /// What stretches of `text` refer to, in order.
    pub spans: Vec<Span>,
    pub beat: u32,
    pub evidence: Vec<EventId>,
    /// The phrase and variant that produced it.
    pub phrase: u32,
    pub variant: u16,
    pub key: KeyId,
    pub storylet: Option<u16>,
    /// The verb the sentence used, when it had one.
    pub verb: Option<String>,
    /// What the sentence drew from the dossier, when it recalls something from before the fight.
    pub cites: Option<crate::dossier::Citation>,
}

impl Sentence {
    /// The sentence as HTML, each mention rendered by `links`.
    pub fn html(&self, links: &dyn Links) -> String { mention::render(&self.text, &self.spans, links) }
}

#[derive(Clone, Debug)]
pub struct Narration {
    pub tier: Tier,
    pub sentences: Vec<Sentence>,
}

impl Narration {
    pub fn text(&self) -> String { self.sentences.iter().map(|sentence| sentence.text.as_str()).collect::<Vec<_>>().join(" ") }
    /// The same text as HTML, each mention rendered by `links`.
    pub fn html(&self, links: &dyn Links) -> String { self.sentences.iter().map(|sentence| sentence.html(links)).collect::<Vec<_>>().join(" ") }
    pub fn covers(&self, event: EventId) -> bool { self.sentences.iter().any(|sentence| sentence.evidence.contains(&event)) }
}

/// Narration draws from its own key space, never the engine's.
const TEXT_STREAM: u64 = 0x7E87_0000;

/// A sentence is said once in one narration. When every wording for a moment is used up,
/// the moment is told again in used words only if it must be told at all.
const REPEAT_LIMIT: u8 = 1;

/// How many of the last wordings and sentence shapes a new sentence is chosen against.
const RECENT_WORDINGS: usize = 6;
const RECENT_SHAPES: usize = 8;

/// A sentence with its names, figures and verb masked: how it is built.
fn shape_of(sentence: &Sentence) -> String {
    let shape = crate::lint::skeleton(sentence);
    match &sentence.verb { Some(verb) => shape.replace(verb.as_str(), "V"), None => shape }
}

/// What a sentence is being said for: the beat, the events it accounts for, the storylet
/// that recognized it (if any), and whether it may be repeated rather than lost.
pub struct Saying {
    pub beat: u32,
    pub evidence: Vec<EventId>,
    pub storylet: Option<u16>,
    pub essential: bool,
}

pub struct Narrator<'r, 'a> {
    reading: &'r Reading<'a>,
    viewpoint: Viewpoint,
    seed: u64,
    recent: Vec<(u32, u16)>,
    recent_verbs: Vec<String>,
    /// The clause wordings used last, so that a list of clauses does not say each the same way.
    recent_clauses: Vec<(u32, u16)>,
    said: HashMap<String, u8>,
    /// The same memories, kept for sentences that only some viewpoints tell.
    said_private: HashMap<String, u8>,
    recent_private: Vec<(u32, u16)>,
    /// The shapes of the last sentences told, so that two in a row are not built alike.
    recent_shapes: Vec<String>,
    recent_shapes_private: Vec<String>,
    /// Distinct rescue receipts admitted by this viewpoint, grouped by patient and rescuer.
    stabilizations: HashMap<(ActorId,ActorId),HashSet<EventId>>,
    /// The beat being worded and the choices made for it so far.
    beat: u32,
    counter: u32,
    /// While a move that struck several at once is worded: what it did to each one it
    /// reached, and who it did not reach.
    reached: Option<Marked>,
    missed: Option<Marked>,
    /// The statuses the wording just rendered told by name, as what its blow left someone in.
    stated: Vec<StatusId>,
    /// Whether the last group named was more than one: what follows it agrees in number.
    plural: std::cell::Cell<bool>,
    /// The people the wording being rendered names: a pronoun is only ambiguous among them.
    named_roles: std::cell::RefCell<Vec<Role>>,
    /// Calls already told: a call of the same kind, from the same side, to the same one, adds nothing.
    called: Vec<(AbilityId, Option<SideId>, Option<ActorId>)>,
    /// While a move that struck several is worded: no pronoun can stand for one of them.
    crowd: bool,
    /// How many sentences the telling had when the last stretch of fighting was told.
    last_run: Option<usize>,
}

/// One wording, filled.
struct Rendered {
    said: Marked,
    /// The verb it used, when it had one.
    verb: Option<String>,
    /// The same words with each technique under the pack's own name for it: what the
    /// sentence is counted as said by, so that a name learned halfway through a fight
    /// cannot make the same sentence new again.
    wording: String,
}

/// What a wording is filled for: the event its holes are read at, and what the phrase it
/// belongs to already tells, so that nothing is told twice in one sentence.
#[derive(Clone, Copy)]
struct Frame {
    lead: usize,
    /// The phrase tells that the blow ended its target.
    finishing: bool,
    /// The phrase names the technique, so its verb is only a verb. Otherwise the verb is
    /// the one word the sentence has for the technique, and mentions it.
    names: bool,
    /// The phrase says how the blow came out, or names the guard it met.
    degree: bool,
    guard: bool,
}

impl Frame {
    fn of(template: &Template, lead: usize, finishing: bool) -> Frame {
        let has = |hole: Hole| template.pieces.contains(&Piece::Hole(hole));
        Frame { lead, finishing, names: has(Hole::Ability), degree: has(Hole::Degree), guard: has(Hole::Ward) }
    }
}

/// What is told even when every wording for it has been used: nobody's wound, fall or flight goes unsaid.
fn must(kind: &EventKind) -> bool {
    matches!(kind, EventKind::WoundCreated { .. } | EventKind::PartSevered { .. } | EventKind::Died { .. } | EventKind::Downed { .. } | EventKind::Routed { .. } | EventKind::Stabilized { .. } | EventKind::BattleEnded { .. } | EventKind::Fled { .. } | EventKind::Surrendered { .. })
}

/// Where a clause can be set into a sentence: at its first semicolon or colon, or failing
/// those its last full stop, and never inside a name.
fn pause(said: &Marked) -> Option<usize> {
    let (text, spans) = said.clone().into_parts();
    let free = |at: &usize| !spans.iter().any(|span| span.range.contains(at));
    text.char_indices().filter(|(_, c)| matches!(c, ';' | ':')).map(|(at, _)| at).find(free).or_else(|| text.rfind('.').filter(free))
}

/// Several clauses as one: commas between them, or semicolons once any of three or more
/// holds a comma of its own. Two that hold commas are parted by a comma before the "and".
fn join(mut parts: Vec<Marked>) -> Marked {
    let heavy = parts.iter().any(|part| part.as_str().contains(','));
    let Some(last) = parts.pop() else { return Marked::default(); };
    if parts.is_empty() { return last; }
    let (between, before_last) = match (heavy, parts.len()) { (false, _) => (", ", " and "), (true, 1) => (", ", ", and "), (true, _) => ("; ", "; and ") };
    let mut said = Marked::default();
    for (index, part) in parts.into_iter().enumerate() { if index > 0 { said.push(between); } said.push(part); }
    marked!(said, before_last, last)
}

/// Gives the words of a sentence that tell something without naming it to that thing:
/// "reeled" is the word for being off balance in a sentence that says only that someone
/// reeled. The words are what follows the name of whoever it is about, up to the next
/// pause or name; or, where the sentence ends on the name, what leads up to it.
fn tells(text: &str, spans: &mut Vec<Span>, about: ActorId, mention: Mention) {
    let Some(at) = spans.iter().position(|span| span.mention == Mention::Combatant(about)) else { return; };
    let pause = |c: char| matches!(c, ',' | ';' | ':' | '.');
    let trimmed = |from: usize, to: usize| { let words = &text[from..to]; let lead = words.len() - words.trim_start().len(); (from + lead, from + lead + words.trim().len()) };
    let mut start = spans[at].range.end;
    if text[start..].starts_with("'s") { start += 2; }
    let limit = spans.get(at + 1).map_or(text.len(), |next| next.range.start);
    let (from, to) = trimmed(start, start + text[start..limit].find(pause).unwrap_or(limit - start));
    if from < to { spans.insert(at + 1, Span { range: from..to, mention }); return; }
    let floor = if at == 0 { 0 } else { spans[at - 1].range.end };
    let before = &text[floor..spans[at].range.start];
    let (from, to) = trimmed(floor + before.rfind(pause).map_or(0, |pause| pause + 1), spans[at].range.start);
    if from < to { spans.insert(at, Span { range: from..to, mention }); }
}

/// Ticks between two minor exchanges beyond which they are not one stretch of fighting, and the
/// most of them one sentence will gather.
const RUN_GAP: u32 = 40;
const RUN_LENGTH: usize = 40;
/// Fewest exchanges that are told as a stretch of fighting.
const RUN_WORTH: usize = 5;
/// Sentences told between one stretch of fighting and the next: a fight that is all blows traded is not a list of them.
const RUN_SPACING: usize = 6;

/// Attempts to get away, by one person, from which they are told as one thing: that they were not let go.
const HELD_WORTH: usize = 3;

/// Most people of a group named one by one; past that the rest are counted.
const GROUP_NAMES: usize = 4;

/// A leading "was", "is", "has" or "does" made to agree with a group as its subject.
fn agree_plural(text: &str) -> String {
    for (singular, plural) in [(" wasn't", " weren't"), (" isn't", " aren't"), (" hasn't", " haven't"), (" doesn't", " don't"), (" was", " were"), (" is", " are"), (" has", " have"), (" does", " do")] {
        if let Some(rest) = text.strip_prefix(singular) && rest.chars().next().is_none_or(|next| !next.is_alphanumeric() && next != '\'') { return format!("{plural}{rest}"); }
    }
    text.to_owned()
}

const NUMBERS: [&str; 13] = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];

impl<'r, 'a> Narrator<'r, 'a> {
    pub fn new(reading: &'r Reading<'a>, viewpoint: Viewpoint) -> Narrator<'r, 'a> {
        Narrator { reading, viewpoint, seed: reading.source.setup.seed, recent: Vec::new(), recent_verbs: Vec::new(), recent_clauses: Vec::new(), said: HashMap::new(), stabilizations: HashMap::new(), said_private: HashMap::new(), recent_private: Vec::new(), recent_shapes: Vec::new(), recent_shapes_private: Vec::new(), beat: 0, counter: 0, reached: None, missed: None, stated: Vec::new(), called: Vec::new(), crowd: false, last_run: None, plural: std::cell::Cell::new(false), named_roles: std::cell::RefCell::new(Vec::new()) }
    }

    /// Whether a technique has a name a telling owes it: anything that stands above a basic blow.
    fn named_technique(&self, features: &Features) -> bool {
        let source = self.reading.source;
        features.ability.is_some_and(|ability| source.text.standing(source.pack, ability) > Standing::Basic)
    }

    /// Whether a wording says everything there is to say of the moment and nothing there
    /// is not: a blow that took something says what it took, a technique with a name is
    /// named, and a clause tells exactly what its sentence has left to tell.
    fn fits(&self, key: &str, template: &Template, features: &Features, frame: Frame) -> bool {
        let has = |hole: Hole| template.pieces.contains(&Piece::Hole(hole));
        // A wording that counts no heads or eyes says only what changed, and fits whatever is known.
        let counts_none = |template: &Template| ![Hole::LiveHeads, Hole::WorkingHeads, Hole::LiveEyes, Hole::WorkingEyes].into_iter().any(|hole| template.pieces.contains(&Piece::Hole(hole)));
        match key {
            "attack-resolved" => has(Hole::Damage) != features.dealt.is_empty() && has(Hole::Ability) == self.named_technique(features),
            "sweep-struck" => has(Hole::Damage) != features.dealt.is_empty(),
            "sweep" => has(Hole::Reached) == self.reached.is_some() && has(Hole::Missed) == self.missed.is_some(),
            "dealt" => has(Hole::Degree) == (!frame.degree && matches!(features.degree, Some(Degree::Graze | Degree::Precise))) && has(Hole::Ward) == (!frame.guard && features.guard.is_some() && features.held == Some(true)),
            "left" => has(Hole::Wound) == features.wound.is_some() && has(Hole::States) != features.left.is_empty(),
            "spent" => has(Hole::Degree),
            "outcome" => has(Hole::Fallen) == self.reading.source.log.events.iter().any(|event| matches!(event.kind, EventKind::Died { .. })),
            "deed" => has(Hole::Count) == (features.count > 1),
            "stabilized" => !has(Hole::Count) || features.count > 1,
            // Short count variants are for concealed inventories; omitting a known
            // count could replace the changed eyes with an unchanged head count.
            "anatomy-observed" if features.sight!=Some(false) => counts_none(template)||has(Hole::LiveHeads)==features.live_heads.is_some()&&has(Hole::LiveEyes)==features.live_eyes.is_some(),
            "anatomy-changed" if features.sight!=Some(false) => counts_none(template)||has(Hole::LiveHeads)==features.live_heads.is_some()&&has(Hole::WorkingHeads)==features.working_heads.is_some()&&has(Hole::LiveEyes)==features.live_eyes.is_some()&&has(Hole::WorkingEyes)==features.working_eyes.is_some(),
            _ => true,
        }
    }

    fn term(&self, kind: TermKind, id: u16, fallback: &str) -> String { naming::term(self.reading.source, kind, id, fallback) }

    /// Names a body part within the entrant's body plan, so lists keep the same anatomy
    /// mentions as single-part sentences.
    fn part(&self, owner: ActorId, part: PartId, holding: Option<FamilyId>) -> Option<Marked> {
        let source = self.reading.source;
        let body = source.entrant(owner)?.body;
        let def = &source.pack.bodies[body.index()].parts[part.index()];
        let name = holding.map_or_else(
            || source.text.term(TermKind::Part, def.name_tag.0).map_or_else(|| plain(&def.name), |term| term.text.clone()),
            |family| format!("{} hand", self.term(TermKind::Family, u16::from(family.0), &source.pack.families[family.index()].name)),
        );
        Some(Marked::mention(&name, Mention::Part { body, part }))
    }

    fn species_term(&self, species: SpeciesId, plural: bool) -> String { naming::species_term(self.reading.source, species, plural) }

    /// Whether the combatant has a proper name in the dossier.
    fn named(&self, actor: ActorId) -> bool { naming::named(self.reading.source, actor) }

    fn pronouns(&self, actor: ActorId) -> Pronouns {
        match self.reading.source.dossier.person(actor) { Some(card) => card.pronouns, None => Pronouns::It }
    }

    /// Named people one by one; the unnamed counted by kind.
    fn list(&self, actors: &[ActorId]) -> Marked {
        let source = self.reading.source;
        self.plural.set(actors.len() > 1);
        let mut parts: Vec<Marked> = actors.iter().filter(|actor| self.named(**actor)).map(|actor| naming::combatant(source, *actor)).collect();
        let mut kinds: Vec<(SpeciesId, usize, ActorId)> = Vec::new();
        for actor in actors.iter().filter(|actor| !self.named(**actor)) {
            let Some(species) = source.species(*actor) else { continue; };
            match kinds.iter_mut().find(|(known, _, _)| *known == species) { Some(entry) => entry.1 += 1, None => kinds.push((species, 1, *actor)) }
        }
        for (species, count, first) in kinds {
            parts.push(if count == 1 { naming::combatant(source, first) } else {
                marked!(NUMBERS.get(count).map_or_else(|| count.to_string(), |word| (*word).to_owned()), " ", Marked::mention(&self.species_term(species, true), Mention::Species(species)))
            });
        }
        match parts.len() {
            0 => "no one".into(),
            1 => parts.remove(0),
            _ => { let last = parts.pop().expect("at least two"); let mut said = Marked::default(); for (index, part) in parts.into_iter().enumerate() { if index > 0 { said.push(", "); } said.push(part); } marked!(said, " and ", last) }
        }
    }

    /// A group the same thing befell: its first few named as `list` names them, then the rest counted.
    fn group(&self, first: ActorId, rest: &[ActorId]) -> Marked {
        let all: Vec<ActorId> = std::iter::once(first).chain(rest.iter().copied()).collect();
        if all.len() <= GROUP_NAMES { return self.list(&all); }
        let others = all.len() - GROUP_NAMES + 1;
        marked!(self.list(&all[..GROUP_NAMES - 1]), format!(" and {} others", NUMBERS.get(others).map_or_else(|| others.to_string(), |word| (*word).to_owned())))
    }

    /// The beats of one thing happening to several people in the same moment, each group
    /// as the one beat that tells it (standing where its first member does) and the beats
    /// it absorbs. Only effects that spread to a party or a crowd are gathered; a blow, a
    /// fall or a wound is always its own person's.
    fn choruses(&self) -> (HashMap<u32, Beat<'a>>, HashSet<u32>) {
        const SPREAD: [&str; 6] = ["deed", "action-started", "status-applied", "morale-state-changed", "second-wind", "speech-act"];
        let reading = self.reading;
        let mut slots: HashMap<String, usize> = HashMap::new();
        let mut groups: Vec<Vec<&Beat<'a>>> = Vec::new();
        for id in &reading.order {
            let beat = &reading.beats[*id as usize];
            let told_alone = beat.storylet.is_some() || beat.sweep.is_some() || !beat.features.dealt.is_empty() || beat.features.actor.is_none()
                || beat.evidence.iter().filter_map(|id| reading.source.log.get(*id)).any(|event| must(&event.kind));
            if told_alone || !SPREAD.contains(&beat.key) { continue; }
            let f = &beat.features;
            // A shared witnessed deed remains one moment even when witnesses cross different morale thresholds.
            let status=if beat.key=="deed" {None} else {f.status};
            let condition=if beat.key=="deed" {None} else {f.condition};
            let signature = format!("{}|{}|{:?}|{:?}|{:?}|{:?}|{:?}", beat.key, beat.span.0, f.deed, status, f.ability, f.target, condition);
            let slot = *slots.entry(signature).or_insert_with(|| { groups.push(Vec::new()); groups.len() - 1 });
            groups[slot].push(beat);
        }
        let (mut merged, mut absorbed) = (HashMap::new(), HashSet::new());
        for group in groups {
            let mut actors: Vec<ActorId> = Vec::new();
            for beat in &group { let actor = beat.features.actor.expect("only beats with an actor are gathered"); if !actors.contains(&actor) { actors.push(actor); } }
            if group.len() < 2 { continue; }
            let mut lead = group[0].clone();
            lead.features.chorus = actors[1..].to_vec();
            for beat in &group[1..] {
                if lead.features.status!=beat.features.status {lead.features.status=None;}
                if lead.features.condition!=beat.features.condition {lead.features.condition=None;}
                for witness in &beat.features.uplifted { if !lead.features.uplifted.contains(witness) { lead.features.uplifted.push(*witness); } }
                for witness in &beat.features.unnerved { if !lead.features.unnerved.contains(witness) { lead.features.unnerved.push(*witness); } }
                lead.evidence.extend_from_slice(&beat.evidence);
                lead.followups.extend_from_slice(&beat.followups);
                lead.significance = lead.significance.max(beat.significance);
                absorbed.insert(beat.id);
            }
            lead.evidence.sort_unstable();
            lead.evidence.dedup();
            lead.followups.sort_unstable();
            lead.followups.dedup();
            merged.insert(lead.id, lead);
        }
        (merged, absorbed)
    }

    fn side_members(&self, side: SideId) -> Vec<ActorId> {
        self.reading.source.entrants().filter(|combatant| combatant.side == side).map(|combatant| combatant.id).collect()
    }

    fn results(&self) -> Vec<(SideId, SideResult)> {
        self.reading.source.log.events.iter().filter_map(|event| match event.kind { EventKind::SideResolved { side, result } => Some((side, result)), _ => None }).collect()
    }

    fn holds(&self, cond: &Cond, features: &Features, lead: usize) -> bool {
        let source = self.reading.source;
        let pack = source.pack;
        match *cond {
            Cond::Tide(band) => features.tide == Some(band),
            Cond::Turn(turn) => features.turn == turn,
            Cond::Shape(shape) => crate::tempo::shape(source) == shape,
            Cond::NerveBreak(effect) => features.nerve_break == Some(effect),
            Cond::Opening(kind) => features.opening == Some(kind),
            Cond::NerveHeld(held) => features.nerve_held == Some(held),
            Cond::Timely(timely) => features.timely == Some(timely),
            Cond::Deed(deed) => features.deed==Some(deed),
            Cond::Channel(channel) => features.channel == Some(channel),
            Cond::Family(family) => features.family == Some(family),
            Cond::AbilityTag(tag) => features.ability.is_some_and(|ability| pack.abilities[ability.index()].tags.contains(&tag)),
            Cond::Ability(ability) => features.ability == Some(ability),
            Cond::PartTag(tag) => match (features.part, features.part_of.and_then(|owner| source.body(owner))) { (Some(part), Some(body)) => body.parts[part.index()].tags.contains(&tag), _ => false },
            Cond::Degree(degree) => features.degree == Some(degree),
            Cond::Severity(severity) => features.severity == severity,
            Cond::Wound(wound) => features.wound == Some(wound),
            Cond::Status(status) => features.status == Some(status),
            Cond::Stance(status) => features.stance == Some(status),
            Cond::Mutual(mutual) => features.mutual == mutual,
            Cond::Blow(blow) => features.degree.is_some() == blow,
            Cond::Casualties(casualties) => source.log.events.iter().any(|event| matches!(event.kind, EventKind::Died { .. })) == casualties,
            Cond::Bleeding(bleeding) => (features.wounds > 0) == bleeding,
            Cond::Ahead(ahead) => features.ahead == ahead,
            Cond::Heartening(heartening) => !features.uplifted.is_empty() == heartening,
            Cond::Unnerving(unnerving) => !features.unnerved.is_empty() == unnerving,
            Cond::Condition(condition) => features.condition == Some(condition),
            Cond::Guard(kind) => features.guard == Some(kind),
            Cond::Held(held) => features.held == Some(held),
            Cond::Stopped(stopped) => features.stopped == stopped && features.degree.is_some_and(|degree| degree != Degree::Miss),
            Cond::Finisher(finisher) => features.finisher == finisher,
            Cond::Severed(severed) => features.severed == severed,
            Cond::Made(made) => features.made == made,
            Cond::Knows(knows) => features.ability.is_some_and(|ability| source.knows(self.viewpoint, ability, lead)) == knows,
            Cond::Person(person) => features.actor.is_some_and(|actor| self.named(actor)) == person,
            Cond::Participant(inside) => matches!(self.viewpoint, Viewpoint::Participant(_)) == inside,
            Cond::CountAtLeast(count) => features.count >= u32::from(count),
            Cond::Duel(duel) => self.reading.duel == duel,
            Cond::Species(species) => features.actor.and_then(|actor| source.species(actor)) == Some(species),
            Cond::Desperate(desperate) => features.desperate == desperate,
            Cond::Killed(killed) => features.killed == killed,
            Cond::Dropped(dropped) => features.dropped == dropped,
            Cond::Ending(ending) => features.ending == Some(ending),
            Cond::PartWas(condition) => features.part_was == Some(condition),
            Cond::Destroyed(destroyed) => features.destroyed == destroyed,
            Cond::Sight(sight) => features.sight == Some(sight),
            Cond::SourceHandsAtLeast(hands) => features.source.is_some_and(|source| source.hands() >= hands),
            Cond::SourceKnown(known) => features.source.is_some() == known,
            Cond::AnatomyChange(changed) => features.anatomy_change == changed,
            Cond::Interruption(reason) => features.interruption == Some(reason),
            Cond::ItemWeapon(weapon) => features.item.is_some_and(|item| !source.pack.equipment[item.index()].natural && matches!(source.pack.equipment[item.index()].kind, a2_battle::pack::EquipKind::Weapon(_))) == weapon,
        }
    }

    /// Fills one hole, or says the moment has nothing for it. `finishing` says the phrase
    /// itself tells that the blow ended its target. A hole that names someone or something
    /// carries that as a mention; the grammar around the name (a possessive) stays outside it.
    fn fill(&mut self, hole: Hole, features: &Features, frame: Frame, verb: &mut Option<String>) -> Option<Marked> {
        let source = self.reading.source;
        Some(match hole {
            Hole::Person(role, form) => {
                let actor = match role { Role::Actor => features.actor, Role::Target => features.target, Role::Other => features.other, Role::Fourth => features.fourth }?;
                let pronouns = self.pronouns(actor);
                // A pronoun that someone else in the moment answers to as well says nothing about
                // which of them it means: the name is said instead, so no reader has to guess.
                let crowded = self.crowd || [(Role::Actor, features.actor), (Role::Target, features.target), (Role::Other, features.other), (Role::Fourth, features.fourth)].into_iter().filter(|(named, _)| self.named_roles.borrow().contains(named)).filter_map(|(_, other)| other).any(|other| other != actor && self.pronouns(other) == pronouns && !(role == Role::Actor && features.chorus.contains(&other)));
                if role == Role::Actor && !features.chorus.is_empty() {
                    let crowded = [features.target, features.other, features.fourth].into_iter().flatten().any(|other| other != actor && !features.chorus.contains(&other) && self.pronouns(other) == Pronouns::They);
                    return match form {
                        Form::Name => Some(self.group(actor, &features.chorus)),
                        Form::They | Form::Them if crowded => Some(self.group(actor, &features.chorus)),
                        Form::They => Some("they".into()),
                        Form::Them => Some("them".into()),
                        // A group has no single owner to possess; the wording yields to another.
                        Form::Their | Form::Theirs if crowded => None,
                        Form::Their => Some("their".into()),
                        Form::Theirs => Some("theirs".into()),
                        Form::Themself => Some("themselves".into()),
                        Form::Possessive => None,
                    };
                }
                match form {
                    Form::Name => naming::combatant(source, actor),
                    Form::They | Form::Them if crowded => naming::combatant(source, actor),
                    Form::Their | Form::Theirs if crowded => marked!(naming::combatant(source, actor), "'s"),
                    Form::Possessive => marked!(naming::combatant(source, actor), "'s"),
                    Form::They => pronouns.they().into(),
                    Form::Them => pronouns.them().into(),
                    Form::Their => pronouns.their().into(),
                    Form::Theirs => pronouns.theirs().into(),
                    Form::Themself => pronouns.themself().into(),
                }
            }
            Hole::Weapon => naming::equipment(source, features.weapon?, features.weapon_provenance),
            Hole::Item => naming::equipment(source, features.item?, features.item_provenance),
            Hole::Armor => {
                let armor = features.armor?;
                // Whoever wears it: the one struck, or failing that the one the moment is about.
                let wearer = [features.target, features.part_of, features.actor].into_iter().flatten().find(|owner| naming::provenance(source, *owner, armor) != 0);
                naming::equipment(source, armor, wearer.map_or(0, |owner| naming::provenance(source, owner, armor)))
            }
            Hole::Maker => { let maker = source.dossier.item(features.weapon_provenance)?.maker.as_ref()?; Marked::mention(&maker.name, Mention::Outsider(maker.key)) }
            Hole::Mender => { let mender = source.dossier.item(features.weapon_provenance)?.repairs.last()?; Marked::mention(&mender.name, Mention::Outsider(mender.key)) }
            Hole::Parties => {
                let mut sides: Vec<SideId> = source.setup.sides.iter().map(|side| side.id).collect();
                sides.sort();
                let separator = if self.reading.duel { " and " } else { " against " };
                let mut said = Marked::default();
                for (index, side) in sides.iter().enumerate() { if index > 0 { said.push(separator); } said.push(self.list(&self.side_members(*side))); }
                said
            }
            Hole::LeadingSide | Hole::OtherSide => {
                let ahead = features.side?;
                let members: Vec<ActorId> = source.entrants().filter(|combatant| (combatant.side == ahead) == (hole == Hole::LeadingSide)).map(|combatant| combatant.id).collect();
                if members.is_empty() { return None; }
                self.list(&members)
            }
            Hole::Outcome => self.clause("outcome", features, frame)?.0,
            Hole::FirstSide | Hole::SecondSide => {
                let mut sides: Vec<SideId> = source.setup.sides.iter().map(|side| side.id).collect();
                sides.sort();
                let members: Vec<ActorId> = if hole == Hole::FirstSide { sides.first().map_or_else(Vec::new, |side| self.side_members(*side)) } else { sides.iter().skip(1).flat_map(|side| self.side_members(*side)).collect() };
                if members.is_empty() { return None; }
                self.list(&members)
            }
            Hole::Fallen => {
                let fallen: Vec<ActorId> = source.log.events.iter().filter_map(|event| match event.kind { EventKind::Died { actor, .. } => Some(actor), _ => None }).collect();
                if fallen.is_empty() { return None; }
                self.list(&fallen)
            }
            Hole::Winners | Hole::Losers => {
                let winners = hole == Hole::Winners;
                let died = |actor: &ActorId| source.log.events.iter().any(|event| matches!(event.kind, EventKind::Died { actor: dead, .. } if dead == *actor));
                // The winners are those of the winning side still standing. The losers are all of theirs when the fight
                // ended with every one of them dead; otherwise those who lived to run, yield or be let go, since the
                // fallen are told by their own clause and "broke and ran" is not said of the dead.
                // Someone who ran did not hold the field, even for the side that won it; unless winning was getting away, when those who ran are the winners.
                let ran = |actor: &ActorId| source.log.events.iter().any(|event| matches!(event.kind, EventKind::Fled { actor: gone } | EventKind::Surrendered { actor: gone } | EventKind::Left { actor: gone, how: a2_battle::pack::Leave::Flee } if gone == *actor));
                let members: Vec<ActorId> = self.results().iter().filter(|(_, result)| (*result == SideResult::Won) == winners).flat_map(|(side, _)| self.side_members(*side)).filter(|actor| if winners { !died(actor) && (!ran(actor) || features.ending == Some(Ending::Escaped)) } else { features.ending == Some(Ending::Killed) || !died(actor) }).collect();
                if members.is_empty() { return None; }
                self.list(&members)
            }
            Hole::Damage => {
                if features.dealt.is_empty() { return None; }
                let dealt = self.clause("dealt", features, frame)?.0;
                // What a blow left someone in hardly matters of someone it felled.
                if features.finisher || (features.wound.is_none() && features.left.is_empty()) { return Some(dealt); }
                let left = self.clause("left", features, frame)?.0;
                self.stated = features.left.clone();
                marked!(dealt, left)
            }
            // When every blow of the run opened a wound, "five of the five blows drew blood" is said as "all".
            Hole::Wounds if u32::from(features.wounds) == features.count => "all".into(),
            Hole::Wounds => NUMBERS.get(usize::from(features.wounds)).map_or_else(|| features.wounds.to_string(), |word| (*word).to_owned()).into(),
            Hole::Rivals => self.group(*features.rivals.first()?, &features.rivals[1..]),
            Hole::Heartened => self.group(*features.uplifted.first()?, &features.uplifted[1..]),
            Hole::Unnerved => self.group(*features.unnerved.first()?, &features.unnerved[1..]),
            Hole::Reached => self.reached.clone()?,
            Hole::Missed => self.missed.clone()?,
            other => self.fill_words(other, features, frame, verb)?,
        })
    }

    /// Fills a hole that names no one: a part, a technique, a number, a verb. A word for
    /// something the rules define (a part, a technique, a status, a wound) is a mention of it.
    fn fill_words(&mut self, hole: Hole, features: &Features, frame: Frame, verb: &mut Option<String>) -> Option<Marked> {
        let source = self.reading.source;
        let pack = source.pack;
        Some(match hole {
            Hole::SourcePart => self.part(features.source_owner?, features.source_part?, None)?,
            Hole::SourceClock => features.source_clock?.to_string().into(),
            Hole::LiveHeads | Hole::WorkingHeads | Hole::LiveEyes | Hole::WorkingEyes => {
                let (count, tag) = match hole {
                    Hole::LiveHeads => (features.live_heads?, "head"), Hole::WorkingHeads => (features.working_heads?, "head"),
                    Hole::LiveEyes => (features.live_eyes?, "eye"), Hole::WorkingEyes => (features.working_eyes?, "eye"), _ => unreachable!(),
                };
                let tag = pack.tag(tag)?;
                let term = source.text.term(TermKind::Part, tag.0);
                let name = self.term(TermKind::Part, tag.0, &pack.tags[tag.index()]);
                let noun = if count == 1 { name } else { term.and_then(|term| term.plural.clone()).unwrap_or_else(|| format!("{name}s")) };
                format!("{} {noun}", NUMBERS.get(usize::from(count)).map_or_else(|| count.to_string(), |number| (*number).to_owned())).into()
            }
            Hole::Part => {
                let part = self.part(features.part_of?, features.part?, features.part_holds)?;
                // A part named in the plural ("roots", "spinnerets") takes a plural verb after it.
                let name = part.as_str();
                if name.ends_with('s') && !name.ends_with("ss") && !name.ends_with("us") { self.plural.set(true); }
                part
            }
            Hole::Ability => {
                let ability = features.ability?;
                let name = &pack.abilities[ability.index()].name;
                let name = match source.text.term(TermKind::Ability, ability.0) {
                    // The proper name of a technique belongs to those who know it.
                    Some(term) => match (&term.known, source.knows(self.viewpoint, ability, frame.lead)) { (Some(known), true) => known.clone(), _ => term.text.clone() },
                    None => plain(name),
                };
                Marked::mention(&name, Mention::Ability(ability))
            }
            Hole::Status => { let status = features.status?; Marked::mention(&self.term(TermKind::Status, status.0, &pack.statuses[status.index()].name), Mention::Status(status)) }
            Hole::Wound => { let wound = features.wound?; Marked::mention(&self.term(TermKind::Wound, u16::from(wound.0), &pack.wounds[wound.index()].name), Mention::Wound(wound)) }
            Hole::Cue => { let cue = features.cue?; Marked::mention(&self.term(TermKind::Cue, cue.0, &pack.cues[cue.index()].name), Mention::Cue(cue)) }
            Hole::Gauge => { let gauge = features.gauge?; Marked::mention(&self.term(TermKind::Gauge, u16::from(gauge.0), &pack.gauges[gauge.index()].name), Mention::Gauge(gauge)) }
            Hole::GaugeFrom | Hole::GaugeTo => {
                let EventKind::GaugeChanged { from, to, .. } = source.log.events.get(frame.lead)?.kind else { return None; };
                match hole { Hole::GaugeFrom => from.to_string(), Hole::GaugeTo => to.to_string(), _ => unreachable!() }.into()
            }
            Hole::BandFrom | Hole::BandTo => {
                let EventKind::Moved { from, to, .. } = source.log.events.get(frame.lead)?.kind else { return None; };
                match hole { Hole::BandFrom => from + 1, Hole::BandTo => to + 1, _ => unreachable!() }.to_string().into()
            }
            Hole::Morale => {
                let EventKind::MoraleStateChanged { state, .. } = source.log.events.get(frame.lead)?.kind else { return None; };
                match state { MoraleState::Steady => "steady", MoraleState::Shaken => "shaken", MoraleState::Broken => "broken", MoraleState::Heartened => "heartened", MoraleState::Exultant => "exultant" }.into()
            }
            Hole::Consumable => {
                let item = features.consumable?;
                Marked::mention(&self.term(TermKind::Item, item.0, &pack.items[item.index()].name), Mention::Consumable(item))
            }
            Hole::HurtParts => {
                let actor = features.actor?;
                let mut parts = Vec::new();
                for event in &source.log.events {
                    if let EventKind::EnteredHurt { actor: hurt, part, .. } = event.kind && hurt == actor && !parts.iter().any(|(known, _): &(PartId, Marked)| *known == part) {
                        parts.push((part, marked!("the ", self.part(actor, part, None)?)));
                    }
                }
                // A long list of old hurts is counted past the third: the sentence says there are many, not which each is.
                const LISTED: usize = 3;
                let rest = parts.len().saturating_sub(LISTED);
                let listed: Vec<Marked> = parts.into_iter().take(LISTED).map(|(_, part)| part).collect();
                if rest == 0 { join(listed) } else {
                    let mut said = Marked::default();
                    for (index, part) in listed.into_iter().enumerate() { if index > 0 { said.push(", "); } said.push(part); }
                    said.push(format!(" and {} more", NUMBERS.get(rest).map_or_else(|| rest.to_string(), |word| (*word).to_owned())));
                    said
                }
            }
            Hole::Prosthetic => {
                let prosthetic = features.prosthetic?;
                Marked::mention(&pack.prosthetics[prosthetic.index()].name, Mention::Prosthetic(prosthetic))
            }
            Hole::Fact => { let fact = features.fact?; Marked::mention(&self.term(TermKind::Fact, fact.0, &pack.facts[fact.index()].name), Mention::Fact(fact)) }
            Hole::Count => match features.count {0..=12=>NUMBERS[features.count as usize].to_owned(),count=>count.to_string()}.into(),
            Hole::Verb => {
                let chosen = self.verb(features, frame.finishing)?;
                *verb = Some(chosen.clone());
                match features.ability { Some(ability) if !frame.names => Marked::mention(&chosen, Mention::Ability(ability)), _ => chosen.into() }
            }
            Hole::Amount => {
                let amount: i32 = features.dealt.iter().map(|(_, amount)| amount).sum();
                Marked::mention(&amount.to_string(), Mention::Damage { target: features.target?, amount })
            }
            Hole::Channel => {
                if features.dealt.is_empty() { return None; }
                let mut said = Marked::default();
                for (index, (channel, _)) in features.dealt.iter().enumerate() {
                    if index > 0 { said.push(" and "); }
                    said.push(Marked::mention(&self.term(TermKind::Channel, u16::from(channel.0), &pack.channels[channel.index()].name), Mention::Channel(*channel)));
                }
                said
            }
            Hole::Shape => Marked::from(crate::tempo::shape(source).words()),
            Hole::Degree => {
                let degree = features.degree?;
                let (word, concept) = match degree { Degree::Miss => ("miss", Concept::Miss), Degree::Graze => ("graze", Concept::Graze), Degree::Hit => ("hit", Concept::Hit), Degree::Precise => ("precise hit", Concept::Precise) };
                // A degree may be worded several ways, separated by `|` in its term; one is drawn for the beat.
                let words = self.term(TermKind::Degree, degree as u16, word);
                let options: Vec<&str> = words.split('|').collect();
                let chosen = options[self.draw(options.len())].to_owned();
                Marked::concept(&chosen, concept)
            }
            Hole::Ward => {
                let kind = features.guard?;
                let (word, concept) = match kind { GuardKind::Block => ("guard", Concept::Block), GuardKind::Parry => ("parry", Concept::Parry) };
                Marked::concept(&self.term(TermKind::Guard, kind as u16, word), concept)
            }
            Hole::States => {
                if features.left.is_empty() { return None; }
                join(features.left.iter().map(|status| Marked::mention(&self.term(TermKind::Status, status.0, &pack.statuses[status.index()].name), Mention::Status(*status))).collect())
            }
            Hole::Person(..) | Hole::Weapon | Hole::Item | Hole::Armor | Hole::Maker | Hole::Mender | Hole::Parties | Hole::Winners | Hole::Losers | Hole::Damage | Hole::Reached | Hole::Missed | Hole::Heartened | Hole::Unnerved | Hole::Rivals | Hole::Wounds | Hole::FirstSide | Hole::SecondSide | Hole::Fallen | Hole::Outcome | Hole::LeadingSide | Hole::OtherSide => unreachable!("holes that name someone or are worded by a clause are filled by `fill`"),
        })
    }

    /// The verb for a blow: by technique, then weapon family, then channel; by how much it did.
    /// Finishing verbs take the person as their object ("cut down Ren"), so only a phrase
    /// that tells the finish may draw on them; any other names the part that was struck.
    fn verb(&mut self, features: &Features, finishing: bool) -> Option<String> {
        let text = self.reading.source.text;
        let table = text.verbs.iter().find(|table| features.ability.is_some_and(|ability| table.abilities.contains(&ability)))
            .or_else(|| text.verbs.iter().find(|table| features.family.is_some_and(|family| table.families.contains(&family))))
            .or_else(|| text.verbs.iter().find(|table| table.families.is_empty() && table.abilities.is_empty() && features.channel.is_some_and(|channel| table.channels.contains(&channel))))
            .or_else(|| text.verbs.iter().find(|table| table.families.is_empty() && table.channels.is_empty() && table.abilities.is_empty()))?;
        let tier = if features.degree == Some(Degree::Graze) { 0 } else { usize::from(features.severity.clamp(1, 3)) };
        let options: &[String] = if finishing && features.finisher && !table.finishers.is_empty() { &table.finishers } else {
            // An empty tier borrows from the nearest one below it.
            (0..=tier).rev().map(|tier| table.tiers[tier].as_slice()).find(|verbs| !verbs.is_empty()).or_else(|| table.tiers.iter().map(Vec::as_slice).find(|verbs| !verbs.is_empty()))?
        };
        let start = self.draw(options.len());
        // The wound a blow leaves is named right after its damage, so a verb that is the same
        // word ("gashed ..., a gash") is passed over while another will do.
        let source = self.reading.source;
        let wound = features.wound.filter(|_| !features.dealt.is_empty() && !features.finisher).map(|wound| self.term(TermKind::Wound, u16::from(wound.0), &source.pack.wounds[wound.index()].name));
        let echoes = |verb: &String| wound.as_deref().is_some_and(|wound| { let first = verb.split(' ').next().unwrap_or(verb); wound.split(' ').any(|word| first.starts_with(word) || word.starts_with(first)) || verb.split(' ').any(|said| said.len() >= 4 && wound.split(' ').any(|word| word == said)) });
        let turn = || (0..options.len()).map(|step| &options[(start + step) % options.len()]);
        let chosen = turn().find(|verb| !self.recent_verbs.contains(verb) && !echoes(verb)).or_else(|| turn().find(|verb| !echoes(verb))).unwrap_or(&options[start]).clone();
        self.recent_verbs.push(chosen.clone());
        if self.recent_verbs.len() > 5 { self.recent_verbs.remove(0); }
        Some(chosen)
    }

    /// A choice among equals, keyed by the beat and how many choices that beat has made:
    /// wording one beat differently never reshuffles the beats after it.
    fn draw(&mut self, count: usize) -> usize {
        self.counter += 1;
        if count <= 1 { return 0; }
        a2_base::rng::stream(self.seed, TEXT_STREAM, u64::from(self.beat), u64::from(self.counter)).range(0, count as u32) as usize
    }

    fn render(&mut self, template: &Template, features: &Features, frame: Frame) -> Option<Rendered> {
        let mut out = Marked::default();
        let mut wording = String::new();
        let mut verb = None;
        let verbs_before = self.recent_verbs.len();
        self.stated.clear();
        // The wording names these people; a clause told inside it adds its own.
        let outer = self.named_roles.borrow().clone();
        {
            let mut named = self.named_roles.borrow_mut();
            for piece in &template.pieces { if let Piece::Hole(Hole::Person(role, _)) = piece && !named.contains(role) { named.push(*role); } }
        }
        let rendered = self.render_pieces(template, features, frame, &mut out, &mut wording, &mut verb, verbs_before);
        *self.named_roles.borrow_mut() = outer;
        rendered?;
        Some(Rendered { said: out, verb, wording })
    }

    fn render_pieces(&mut self, template: &Template, features: &Features, frame: Frame, out: &mut Marked, wording: &mut String, verb: &mut Option<String>, verbs_before: usize) -> Option<()> {
        // Whether the piece just filled named more than one: what follows it agrees in number.
        let mut after_plural = false;
        for piece in &template.pieces {
            let was_plural = std::mem::take(&mut after_plural);
            match piece {
                Piece::Text(text) => {
                    let mut agreed = if was_plural { agree_plural(text) } else { text.clone() };
                    // "two great wolves'", not "two great wolves's".
                    if was_plural && agreed.starts_with("'s") && out.as_str().ends_with('s') { agreed = format!("'{}", &agreed[2..]); }
                    out.push(agreed.as_str());
                    wording.push_str(&agreed);
                }
                Piece::Hole(hole) => match { self.plural.set(false); self.fill(*hole, features, frame, verb) } {
                    Some(filled) => {
                        after_plural = self.plural.get() || (!features.chorus.is_empty() && matches!(hole, Hole::Person(Role::Actor, _)));
                        // What a technique is called depends on who is telling; which sentence it is does not.
                        match (hole, features.ability) { (Hole::Ability, Some(ability)) => wording.push_str(&self.reading.source.pack.abilities[ability.index()].name), _ => wording.push_str(filled.as_str()) }
                        out.push(filled);
                    }
                    None => { self.recent_verbs.truncate(verbs_before); return None; }
                },
            }
        }
        Some(())
    }

    /// The wordings for `key` whose every condition holds of the moment, the most specific
    /// first, each rank a pool of (phrase, variant) to rotate through.
    fn pools(&self, key: KeyId, features: &Features, lead: usize) -> Vec<Vec<(u32, u16)>> {
        let text = self.reading.source.text;
        let mut matching: Vec<(usize, u32)> = text.phrases.iter().enumerate().filter(|(_, phrase)| phrase.key == key && phrase.when.iter().all(|cond| self.holds(cond, features, lead))).map(|(index, phrase)| (phrase.when.len(), index as u32)).collect();
        matching.sort_by_key(|&(specificity, index)| (std::cmp::Reverse(specificity), index));
        matching.chunk_by(|a, b| a.0 == b.0).map(|rank| rank.iter().flat_map(|&(_, phrase)| (0..text.phrases[phrase as usize].texts.len()).map(move |variant| (phrase, variant as u16))).collect()).collect()
    }

    /// Words part of a sentence: the most specific wording for `key` that fits, rotating
    /// among equals. A clause is never a sentence, so it is neither capitalized nor counted
    /// as said. Returns the words and the conditions the wording asked.
    fn clause(&mut self, key: &str, features: &Features, frame: Frame) -> Option<(Marked, Vec<Cond>)> {
        let projected = self.reading.projected_features(features, self.viewpoint, frame.lead);
        let features = &projected;
        let text = self.reading.source.text;
        let key_id = text.key(key)?;
        for pool in self.pools(key_id, features, frame.lead) {
            let pool: Vec<(u32, u16)> = pool.into_iter().filter(|&(phrase, variant)| self.fits(key, &text.phrases[phrase as usize].texts[usize::from(variant)], features, frame)).collect();
            if pool.is_empty() { continue; }
            let start = self.draw(pool.len());
            // Two passes, as for a sentence: a wording not just used first.
            for pass in 0..2 {
                for step in 0..pool.len() {
                    let chosen = pool[(start + step) % pool.len()];
                    if (pass == 0) == self.recent_clauses.contains(&chosen) { continue; }
                    let phrase = &text.phrases[chosen.0 as usize];
                    let template = &phrase.texts[usize::from(chosen.1)];
                    let has = |hole: Hole| template.pieces.contains(&Piece::Hole(hole));
                    // What the clause says of the blow itself, the clauses inside it need not say again.
                    let inner = Frame { finishing: phrase.when.contains(&Cond::Finisher(true)), degree: frame.degree || has(Hole::Degree), guard: frame.guard || has(Hole::Ward), ..frame };
                    let Some(rendered) = self.render(template, features, inner) else { continue; };
                    self.recent_clauses.push(chosen);
                    if self.recent_clauses.len() > 6 { self.recent_clauses.remove(0); }
                    return Some((rendered.said, phrase.when.clone()));
                }
            }
        }
        None
    }

    /// Chooses and renders a phrase for `key`. The most specific templates whose every
    /// condition holds are tried first, rotating among equals and avoiding what was just
    /// said; a template that cannot fill its holes, or would say a sentence a third
    /// time, yields to the next.
    ///
    /// When every wording has been used up, an `essential` sentence is repeated rather
    /// than lost; anything else is left unsaid.
    pub fn realize(&mut self, key: &str, features: &Features, lead: usize, saying: Saying) -> Option<(Sentence, Vec<Cond>)> {
        if matches!(self.viewpoint,Viewpoint::Participant(viewer) if self.reading.source.log.events.get(lead).is_some_and(|event|matches!(event.kind,EventKind::DefeatReported {audience,..} if !self.reading.source.log.observes(audience,viewer)))) {return None;}
        // A public outcome does not reveal which cue another person read or which
        // private belief changed. A participant story needs their own evidence.
        if matches!(self.viewpoint,Viewpoint::Participant(viewer) if saying.storylet.is_some()&&saying.evidence.iter().any(|id|self.reading.source.log.get(*id).is_some_and(|event|matches!(event.kind,EventKind::ActionIntentObserved {observer,..} if observer!=viewer)||matches!(event.kind,EventKind::FactLearned {actor,..} if actor!=viewer)))) {return None;}
        if matches!(self.viewpoint,Viewpoint::Participant(viewer) if key=="entered-hurt"&&(features.actor!=Some(viewer)||self.reading.source.log.events.get(lead).is_some_and(|event|matches!(event.kind,EventKind::EnteredHurt {actor,..} if actor!=viewer)))) {return None;}
        if matches!(self.viewpoint,Viewpoint::Participant(who) if self.reading.source.log.events.get(lead).is_some_and(|event|matches!(event.kind,EventKind::GaugeChanged {actor,..} if actor!=who))) {return None;}
        if matches!(self.viewpoint,Viewpoint::Participant(who) if self.reading.source.log.events.get(lead).is_some_and(|event|matches!(event.kind,EventKind::FactLearned {actor,..} if actor!=who))) {return None;}
        if matches!(self.viewpoint, Viewpoint::Participant(viewer) if self.reading.source.log.events.get(lead).is_some_and(|event| match event.kind { EventKind::AnatomyObserved { audience,actor,.. } => actor==viewer||!self.reading.source.log.observes(audience,viewer), EventKind::AnatomyChanged { actor, .. } => actor != viewer, _ => false })) { return None; }
        let mut projected = self.reading.projected_features(features, self.viewpoint, lead);
        if key=="stabilized"&&saying.storylet.is_none()
            && let Some(Event {id,kind:EventKind::Stabilized {actor,by},..})=self.reading.source.log.events.get(lead) {
            assert_eq!((features.actor,features.target),(Some(*actor),Some(*by)),"stabilization wording roles must match its receipt");
            let receipts=self.stabilizations.entry((*actor,*by)).or_default();
            receipts.insert(*id);
            projected.count=u32::try_from(receipts.len()).expect("distinct stabilization receipts fit the u32 event-identity envelope");
        }
        if self.reading.source.log.events.get(lead).is_some_and(|event| matches!(event.kind, EventKind::AnatomyChanged {..} | EventKind::AnatomyObserved {..})) && projected.anatomy_change {
            // A head or an eye lost says what is left of the one that was lost, and only that: what stayed as it was is not news.
            let before = projected.anatomy_of.and_then(|subject| self.reading.anatomy_before(self.viewpoint, subject, lead));
            let fewer = |was: Option<u8>, now: Option<u8>| matches!((was, now), (Some(was), Some(now)) if now < was);
            let (heads, eyes) = before.map_or((false, false), |(was_heads, was_eyes)| (fewer(was_heads, projected.live_heads), fewer(was_eyes, projected.live_eyes)));
            if heads || eyes {
                projected.destroyed = true;
                if !heads { projected.live_heads = None; }
                if !eyes { projected.live_eyes = None; }
                projected.working_heads = None;
                projected.working_eyes = None;
            }
        }
        let features = &projected;
        if self.reading.source.log.events.get(lead).is_some_and(|event| matches!(event.kind, EventKind::AnatomyChanged {..} | EventKind::AnatomyObserved {..})) {
            if !features.anatomy_change { return None; }
            if features.anatomy_of.is_some_and(|actor| { let at = self.reading.source.log.events.get(lead).map_or(u32::MAX, |event| event.tick); self.reading.source.log.events.iter().any(|event| event.tick <= at && matches!(event.kind, EventKind::Died { actor: dead, .. } if dead == actor)) }) { return None; }
            if matches!(self.viewpoint, Viewpoint::Omniscient) && self.reading.source.log.events.get(lead).is_some_and(|event| matches!(event.kind, EventKind::AnatomyObserved {..})) { return None; }
        }
        let Saying { beat, mut evidence, storylet, essential } = saying;
        // The receipt proves the report. A listener's private knowledge and morale
        // consequences are not evidence visible to everyone who heard it.
        if let Some(Event {id,kind:EventKind::DefeatReported {defeat,..},..})=self.reading.source.log.events.get(lead) {evidence=vec![*defeat,*id];}
        let text = self.reading.source.text;
        let key_id = text.key(key)?;
        let mut fallback: Option<(Sentence, Vec<Cond>, Vec<StatusId>, String)> = None;
        // What a viewpoint cannot see must not change how the rest is worded: only sentences every
        // viewpoint tells feed the memory that wordings are chosen against.
        // A storylet is recognized from what a viewpoint was able to see, so whether it is told at all can differ.
        let shared = !matches!(key, "gauge-changed" | "fact-learned" | "entered-hurt" | "anatomy-changed" | "anatomy-observed" | "defeat-reported") && storylet.is_none();
        for group in self.pools(key_id, features, lead) {
            let start = self.draw(group.len());
            // Three passes: a fresh wording of a shape not just used, a fresh wording, then any.
            for pass in 0..3 {
                for step in 0..group.len() {
                    let (phrase, variant) = group[(start + step) % group.len()];
                    if BARE_KEYS.contains(&key) && text.phrases[phrase as usize].when.is_empty() { continue; }
                    let used = if shared { self.recent.contains(&(phrase, variant)) } else { self.recent.contains(&(phrase, variant)) || self.recent_private.contains(&(phrase, variant)) };
                    if pass < 2 && used { continue; }
                    let template = &text.phrases[phrase as usize].texts[usize::from(variant)];
                    let frame = Frame::of(template, lead, text.phrases[phrase as usize].when.contains(&Cond::Finisher(true)));
                    if !self.fits(key, template, features, frame) { continue; }
                    let saved = (self.recent_verbs.clone(), self.recent_clauses.clone(), self.counter, self.stated.clone());
                    let Some(Rendered { mut said, verb, mut wording }) = self.render(template, features, frame) else { continue; };
                    // A graze or a precise blow that took nothing has no damage to be told beside: its
                    // sentence says how it came out before its first pause, unless its own words already do.
                    let spent = key == "attack-resolved" && features.dealt.is_empty() && !frame.degree && !features.finisher && matches!(features.degree, Some(Degree::Graze | Degree::Precise));
                    if spent && let Some(at) = pause(&said) && let Some((clause, _)) = self.clause("spent", features, frame) { wording.push_str(clause.as_str()); said = said.spliced(at, clause); }
                    // Capitalize the start of every sentence the template holds.
                    let (said, mut spans) = said.capitalized().into_parts();
                    // A status told in other words is still told: the words that tell it are its mention.
                    if key == "status-applied" && let (Some(status), Some(bearer)) = (features.status, features.actor) && !spans.iter().any(|span| span.mention == Mention::Status(status)) { tells(&said, &mut spans, bearer, Mention::Status(status)); }
                    let sentence = Sentence { text: said, spans, beat, evidence: evidence.clone(), phrase, variant, key: key_id, storylet, verb, cites: None };
                    // The shape of a sentence is its skeleton with the verb taken out: a wording is only
                    // a new way of saying a moment if it is built differently from the last few.
                    let shape = shape_of(&sentence);
                    let seen = if shared { self.recent_shapes.contains(&shape) } else { self.recent_shapes.contains(&shape) || self.recent_shapes_private.contains(&shape) };
                    if pass == 0 && seen {
                        (self.recent_verbs, self.recent_clauses, self.counter, self.stated) = saved;
                        continue;
                    }
                    let conds = text.phrases[phrase as usize].when.clone();
                    let told = if shared { self.said.get(&wording) } else { self.said.get(&wording).or_else(|| self.said_private.get(&wording)) };
                    if told.copied().unwrap_or(0) >= REPEAT_LIMIT { if fallback.is_none() { fallback = Some((sentence, conds, self.stated.clone(), wording)); } continue; }
                    // What only some viewpoints tell leaves the verbs and clauses the rest are chosen against as they were.
                    if !shared { (self.recent_verbs, self.recent_clauses) = (saved.0, saved.1); }
                    return Some(self.accept(sentence, conds, wording, shape, shared));
                }
            }
        }
        // Every fresh wording is used up: what must be told is repeated, the rest goes unsaid.
        let (sentence, conds, stated, wording) = fallback.filter(|_| essential)?;
        self.stated = stated;
        let shape = shape_of(&sentence);
        Some(self.accept(sentence, conds, wording, shape, shared))
    }

    fn accept(&mut self, sentence: Sentence, conds: Vec<Cond>, wording: String, shape: String, shared: bool) -> (Sentence, Vec<Cond>) {
        let (said, recent, shapes) = if shared { (&mut self.said, &mut self.recent, &mut self.recent_shapes) } else { (&mut self.said_private, &mut self.recent_private, &mut self.recent_shapes_private) };
        *said.entry(wording).or_default() += 1;
        recent.push((sentence.phrase, sentence.variant));
        if recent.len() > RECENT_WORDINGS { recent.remove(0); }
        shapes.push(shape);
        if shapes.len() > RECENT_SHAPES { shapes.remove(0); }
        (sentence, conds)
    }

    /// The features of one event inside a beat, for a sentence of its own.
    fn focus(&self, beat: &Beat, index: usize) -> Features {
        let event = &self.reading.source.log.events[index];
        let mut features = beat.features.clone();
        let blow = (beat.features.actor, beat.features.target);
        match event.kind {
            EventKind::Died { actor, by } | EventKind::Downed { actor, by } => { features.actor = Some(actor); features.target = by.or(if blow.1 == Some(actor) { blow.0 } else { None }); }
            EventKind::PartDestroyed {actor,part,by} | EventKind::PartSevered { actor, part, by } => { features.actor = by.or(blow.0); features.target = Some(actor); features.part = Some(part); features.part_of = Some(actor); }
            EventKind::PartConditionChanged { actor, part, to, .. } => { features.actor = Some(actor); features.target = if blow.1 == Some(actor) { blow.0 } else { None }; features.part = Some(part); features.part_of = Some(actor); features.condition = Some(to); if beat.features.part != Some(part) { features.part_holds = None; features.part_was = None; } }
            EventKind::ItemDropped { actor, .. } => { features.actor = Some(actor); features.target = if blow.1 == Some(actor) { blow.0 } else { None }; }
            EventKind::StatusApplied { actor, status, by, .. } => { features.actor = Some(actor); features.target = by.filter(|by| *by != actor); features.status = Some(status); }
            EventKind::ActionInterrupted { actor, ability, by, source: action_source, started, reason, .. } => { features.actor = Some(actor); features.target = by; features.ability = Some(ability); features.source = Some(SourceDetail::Exact(action_source)); features.source_owner = Some(actor); features.weapon = None; features.weapon_provenance = 0; features.family = None; features.source_part = action_source.part; features.source_clock = Some(action_source.clock); features.source_action = Some(started); features.interruption = Some(reason); }
            EventKind::Fled { actor } | EventKind::Surrendered { actor } | EventKind::Routed { actor } => { features.actor = Some(actor); features.target = None; }
            EventKind::Caught { actor, by } | EventKind::SurrenderRefused { actor, by } | EventKind::Stabilized { actor, by } => { features.actor = Some(actor); features.target = Some(by); }
            EventKind::Intercepted { protector, protected, attacker } => { features.actor = Some(protector); features.target = Some(protected); features.other = Some(attacker); }
            EventKind::MercyShown { actor, to } => { features.actor = Some(actor); features.target = Some(to); }
            EventKind::Deed {actor,target,kind}=>{features.actor=Some(actor);features.target=Some(target);features.deed=Some(kind);}
            EventKind::GaugeChanged {actor,gauge,..}=>{features.actor=Some(actor);features.gauge=Some(gauge);}
            EventKind::MoraleStateChanged {actor,..}|EventKind::SecondWind {actor,..}=>features.actor=Some(actor),
            _ => {}
        }
        features
    }

    // Live inventory changes are lasting anatomy facts. Function can instead return
    // after a stun; exhausting its wording must not suppress a distinct inventory loss.
    fn live_inventory_changed(&self, beat: &Beat) -> bool {
        if !beat.features.anatomy_change || !matches!(beat.key,"anatomy-changed"|"anatomy-observed") {return false;}
        let features=self.reading.projected_features(&beat.features,self.viewpoint,beat.lead);
        let Some(subject)=features.anatomy_of else {return false;};
        let (mut heads,mut eyes)=(None,None);
        for event in self.reading.source.log.events[..beat.lead].iter().rev() {
            let counts=match (self.viewpoint,&event.kind) {
                (Viewpoint::Omniscient,EventKind::AnatomyChanged {actor,live_heads,live_eyes,..}) if *actor==subject => Some((Some(*live_heads),Some(*live_eyes))),
                (Viewpoint::Participant(viewer),EventKind::AnatomyChanged {actor,live_heads,live_eyes,..}) if *actor==subject&&viewer==subject => Some((Some(*live_heads),Some(*live_eyes))),
                (Viewpoint::Participant(viewer),EventKind::AnatomyObserved {actor,audience,live_heads,live_eyes,..}) if *actor==subject&&viewer!=subject&&self.reading.source.log.observes(*audience,viewer) => Some((*live_heads,*live_eyes)),
                _=>None,
            };
            if let Some((prior_heads,prior_eyes))=counts {heads=heads.or(prior_heads);eyes=eyes.or(prior_eyes);}
            if heads.is_some()&&eyes.is_some() {break;}
        }
        matches!((heads,features.live_heads),(Some(before),Some(after)) if before!=after)
            || matches!((eyes,features.live_eyes),(Some(before),Some(after)) if before!=after)
    }

    /// The sentences of one beat: its own, then one for each consequence the chosen
    /// wording did not already tell.
    fn beat_sentences(&mut self, beat: &Beat, floor: i32, out: &mut Vec<Sentence>) {
        let source = self.reading.source;
        (self.beat, self.counter) = (beat.id, 0);
        // An interpretation is worth saying once in fresh words or not at all: the moments
        // it reads are told for themselves.
        if beat.storylet.is_some() {
            if let Some((sentence, _)) = self.realize(beat.key, &beat.features, beat.lead, Saying { beat: beat.id, evidence: beat.evidence.clone(), storylet: beat.storylet, essential: false }) { out.push(sentence); }
            return;
        }
        // A beat named for a consequence is told about whoever that consequence befell.
        let mut features = if beat.lead == beat.root { beat.features.clone() } else { self.focus(beat, beat.lead) };
        if beat.key == "battle-ended" { features.ending = Some(self.ending()); }
        // Damage, wounds, falls and live inventory changes must be told. Temporary changes such as
        // repeated stun and recovery use the ordinary fresh-wording policy.
        let essential = !beat.features.dealt.is_empty() || self.live_inventory_changed(beat) || beat.evidence.iter().filter_map(|id| source.log.get(*id)).any(|event| must(&event.kind));
        let Some((mut sentence, told)) = self.realize(beat.key, &features, beat.lead, Saying { beat: beat.id, evidence: beat.evidence.clone(), storylet: beat.storylet, essential }) else { return; };
        if beat.key=="entered-hurt" && let Some(actor)=features.actor
            && let Some(injury)=source.entrant(actor).and_then(|entrant|entrant.injuries.iter().find(|injury|Some(injury.part)==features.part)) {
            sentence.cites=Some(crate::dossier::Citation::CarriedWound(actor,injury.part));
        }
        out.push(sentence);
        let stated = std::mem::take(&mut self.stated);
        let wound_named = out.last().is_some_and(|sentence| sentence.spans.iter().any(|span| matches!(span.mention, Mention::Wound(_))));
        self.followups(beat, beat.id, &told, &stated, wound_named, floor, out);
    }

    /// One sentence for each consequence of a blow or an action that the wording chosen for
    /// it did not already tell. `stated` are the statuses that wording named as what the
    /// blow left its target in.
    fn followups(&mut self, beat: &Beat, at: u32, told: &[Cond], stated: &[StatusId], wound_named: bool, floor: i32, out: &mut Vec<Sentence>) {
        let source = self.reading.source;
        let told = |test: fn(&Cond) -> bool| told.iter().any(test);
        let mut told_now: Vec<(usize, Features)> = Vec::new();
        for &index in &beat.followups {
            let event = &source.log.events[index];
            // The morale a deed moved is named by the deed's own sentence.
            let moved_by_deed = |actor: ActorId, status: StatusId| beat.key == "deed" && [source.pack.core.heartened, source.pack.core.exultant, source.pack.core.shaken, source.pack.core.broken].contains(&Some(status)) && (beat.features.uplifted.contains(&actor) || beat.features.unnerved.contains(&actor));
            let covered = match event.kind {
                EventKind::PartSevered { .. } => told(|cond| matches!(cond, Cond::Severed(true))),
                EventKind::Died { .. } => told(|cond| matches!(cond, Cond::Killed(true))),
                EventKind::Downed { .. } => told(|cond| matches!(cond, Cond::Finisher(true) | Cond::Killed(false))),
                EventKind::ItemDropped { .. } => told(|cond| matches!(cond, Cond::Dropped(true))),
                EventKind::StatusApplied { actor, status, .. } => moved_by_deed(actor, status) || (told(|cond| matches!(cond, Cond::Status(_))) && beat.features.status == Some(status)) || (beat.features.target == Some(actor) && stated.contains(&status)),
                // A head or an eye taken in the same moment has been told as the part destroyed or severed; losing sight with it is still news.
                EventKind::AnatomyChanged { actor, sight: true, .. } => beat.evidence.iter().filter_map(|id| source.log.get(*id)).any(|other| matches!(other.kind, EventKind::PartDestroyed { actor: owner, .. } | EventKind::PartSevered { actor: owner, .. } if owner == actor)),
                // A part that came off has already been said to be past using.
                // The wound a blow names on the part it struck says the part is spoiled; a part gone is still news.
                EventKind::PartConditionChanged { actor, part, to, .. } => told(|cond| matches!(cond, Cond::Condition(Condition::Crippled) | Cond::Severed(true))) || beat.features.severed
                    || (wound_named && to == Condition::Crippled && beat.features.part_of == Some(actor) && beat.features.part == Some(part)),
                _ => false,
            };
            // What became of a limb or a stance hardly matters of someone the same moment killed.
            let dead = |actor: ActorId| beat.evidence.iter().filter_map(|id| source.log.get(*id)).any(|other| matches!(other.kind, EventKind::Died { actor: fallen, .. } if fallen == actor));
            let moot = !matches!(event.kind, EventKind::Died { .. } | EventKind::PartSevered { .. }) && crate::storylet::participants(source, index).on.is_some_and(dead);
            // Sight lost by someone the same moment killed is not news.
            let blinded_dead = matches!(event.kind, EventKind::AnatomyChanged { actor, .. } | EventKind::AnatomyObserved { actor, .. } if dead(actor));
            if covered || moot || blinded_dead || source.text.weight(event.kind.index()) < floor { continue; }
            told_now.push((index, self.focus(beat, index)));
        }
        let told_now = self.gravest(told_now);
        // The same state falling on several people at once is told once, of all of them.
        let mut at_once: Vec<(usize, Features, Vec<EventId>)> = Vec::new();
        for (index, features) in told_now {
            let event = &source.log.events[index];
            let spreads = matches!(event.kind, EventKind::StatusApplied { .. }) && features.dealt.is_empty();
            match at_once.iter_mut().find(|(first, held, _)| spreads && matches!(source.log.events[*first].kind, EventKind::StatusApplied { .. }) && held.status == features.status && held.target == features.target && held.actor != features.actor && held.actor.is_some()) {
                Some((_, held, evidence)) => { if let Some(actor) = features.actor && !held.chorus.contains(&actor) { held.chorus.push(actor); } evidence.push(event.id); }
                None => at_once.push((index, features, vec![event.id])),
            }
        }
        for (index, features, evidence) in at_once {
            let essential = must(&source.log.events[index].kind);
            if let Some((sentence, _)) = self.realize(source.log.events[index].kind.key(), &features, index, Saying { beat: at, evidence, storylet: None, essential }) { out.push(sentence); }
        }
    }

    /// Of what one moment did to one person, the gravest is said. Someone who fell is told fallen, which
    /// covers the pain and the failing limb that brought it about; a hand gone dead is the same news as
    /// the weapon it let go of; and of anything else only the heaviest is a sentence.
    fn gravest(&self, told_now: Vec<(usize, Features)>) -> Vec<(usize, Features)> {
        let source = self.reading.source;
        let events = &source.log.events;
        let fell = |actor: Option<ActorId>| told_now.iter().any(|(index, features)| features.actor == actor && matches!(events[*index].kind, EventKind::Died { .. } | EventKind::Downed { .. }));
        let mut kept: Vec<(usize, Features)> = Vec::new();
        for (index, features) in &told_now {
            let kind = &events[*index].kind;
            if !must(kind) && fell(features.actor) { continue; }
            kept.push((*index, features.clone()));
        }
        // A hand that went dead and the weapon it dropped.
        let lost: Vec<(ActorId, PartId)> = kept.iter().filter(|(index, _)| matches!(events[*index].kind, EventKind::ItemDropped { .. })).filter_map(|(_, features)| features.actor.map(|actor| (actor, PartId(0)))).collect();
        for (actor, _) in lost {
            let crippled = kept.iter().position(|(index, features)| features.actor == Some(actor) && matches!(events[*index].kind, EventKind::PartConditionChanged { to: Condition::Crippled, .. }));
            let dropped = kept.iter().position(|(index, features)| features.actor == Some(actor) && matches!(events[*index].kind, EventKind::ItemDropped { .. }));
            if let (Some(crippled), Some(dropped)) = (crippled, dropped) {
                let (_, hurt) = kept[crippled].clone();
                kept[dropped].1.condition = hurt.condition;
                kept[dropped].1.part = hurt.part;
                kept[dropped].1.part_of = hurt.part_of;
                kept.remove(crippled);
            }
        }
        let heaviest = |actor: Option<ActorId>| kept.iter().filter(|(index, features)| features.actor == actor && !must(&events[*index].kind)).map(|(index, _)| (source.text.weight(events[*index].kind.index()), std::cmp::Reverse(*index))).max();
        let mut said: Vec<(usize, Features)> = Vec::new();
        for (index, features) in &kept {
            let weight = (source.text.weight(events[*index].kind.index()), std::cmp::Reverse(*index));
            if !must(&events[*index].kind) && heaviest(features.actor) != Some(weight) { continue; }
            said.push((*index, features.clone()));
        }
        said
    }

    /// Tells a move that struck several times at once as the one move it was: the technique
    /// named once, what it did to each one it reached, and who it did not reach. Then
    /// whatever each of its blows caused that its wording did not tell.
    fn sweep_sentences(&mut self, first: &Beat, floor: i32, out: &mut Vec<Sentence>) {
        let reading = self.reading;
        let blows: Vec<&Beat> = reading.sweep(first.id).collect();
        (self.beat, self.counter) = (first.id, 0);
        let landed = |blow: &Beat| blow.features.degree != Some(Degree::Miss);
        self.crowd = blows.len() > 1;
        let mut struck: Vec<Marked> = Vec::new();
        let mut told: Vec<(Vec<Cond>, Vec<StatusId>)> = Vec::new();
        for blow in &blows {
            // The move's own sentence names the technique; what it did to each is said by plain verbs.
            let frame = Frame { lead: blow.lead, finishing: false, names: true, degree: false, guard: false };
            match if landed(blow) { self.clause("sweep-struck", &blow.features, frame) } else { None } {
                Some((mut clause, conds)) => {
                    let stated = std::mem::take(&mut self.stated);
                    // As for a blow told alone: one that took nothing still says how it came out.
                    let features = &blow.features;
                    let said = clause.clone().into_parts().1.iter().any(|span| matches!(span.mention, Mention::Concept(Concept::Graze | Concept::Precise)));
                    if features.dealt.is_empty() && !said && !features.finisher && matches!(features.degree, Some(Degree::Graze | Degree::Precise)) && let Some((more, _)) = self.clause("spent", features, frame) { clause.push(more); }
                    struck.push(clause);
                    told.push((conds, stated));
                }
                None => told.push((Vec::new(), Vec::new())),
            }
        }
        let reached: Vec<ActorId> = blows.iter().filter(|blow| landed(blow)).filter_map(|blow| blow.features.target).collect();
        let mut spared: Vec<ActorId> = Vec::new();
        for target in blows.iter().filter(|blow| !landed(blow)).filter_map(|blow| blow.features.target) { if !reached.contains(&target) && !spared.contains(&target) { spared.push(target); } }
        self.reached = (!struck.is_empty()).then(|| join(struck));
        self.missed = (!spared.is_empty()).then(|| self.list(&spared));
        let lead = &first.features;
        let features = Features { actor: lead.actor, ability: lead.ability, weapon: lead.weapon, weapon_provenance: lead.weapon_provenance, family: lead.family, channel: lead.channel, source:lead.source,source_owner:lead.source_owner,source_action:lead.source_action,source_part:lead.source_part,source_clock:lead.source_clock,count: u32::try_from(blows.len()).expect("sweep blow count fits the u32 event-identity envelope"), ..Features::default() };
        let evidence: Vec<EventId> = blows.iter().flat_map(|blow| blow.evidence.iter().copied()).collect();
        let sentence = self.realize("sweep", &features, first.lead, Saying { beat: first.id, evidence, storylet: None, essential: true });
        (self.reached, self.missed) = (None, None);
        self.crowd = false;
        let Some((sentence, _)) = sentence else { return; };
        out.push(sentence);
        for (blow, (conds, stated)) in blows.iter().zip(&told) { self.followups(blow, blow.id, conds, stated, false, floor, out); }
    }

    fn ending(&self) -> Ending {
        let source = self.reading.source;
        let results = self.results();
        if results.iter().all(|(_, result)| *result == SideResult::Stalemate) { return Ending::Stalemate; }
        let losers: Vec<ActorId> = results.iter().filter(|(_, result)| *result != SideResult::Won).flat_map(|(side, _)| self.side_members(*side)).collect();
        let died = |actor: &ActorId| source.log.events.iter().any(|event| matches!(event.kind, EventKind::Died { actor: dead, .. } if dead == *actor));
        // A side that won by getting away left a fight it did not finish.
        let winners: Vec<ActorId> = results.iter().filter(|(_, result)| *result == SideResult::Won).flat_map(|(side, _)| self.side_members(*side)).collect();
        let got_away = winners.iter().any(|actor| source.log.events.iter().any(|event| matches!(event.kind, EventKind::Left { actor: left, how: a2_battle::pack::Leave::Flee } if left == *actor)));
        // "Killed" is said only of a side that died to the last; survivors who ran, ran.
        if !losers.is_empty() && losers.iter().all(died) { Ending::Killed }
        else if got_away && !losers.iter().any(died) { Ending::Escaped }
        else if results.iter().any(|(_, result)| *result == SideResult::Surrendered) { Ending::Yielded }
        else if results.iter().any(|(_, result)| *result == SideResult::Fled) || losers.iter().any(died) { Ending::Routed }
        else { Ending::Spared }
    }

    /// Says a run of exchanges nobody needs blow by blow.
    fn flush_run(&mut self, run: &mut Vec<u32>, carry: &mut Vec<EventId>, out: &mut Vec<Sentence>) {
        if run.is_empty() { return; }
        let reading = self.reading;
        let source = reading.source;
        let beats: Vec<&Beat> = run.iter().map(|id| &reading.beats[*id as usize]).collect();
        run.clear();
        let landed = |beat: &Beat| beat.features.degree.is_some_and(|degree| degree != Degree::Miss);
        let evidence: Vec<EventId> = beats.iter().flat_map(|beat| beat.evidence.iter().copied()).collect();
        let wounds = evidence.iter().filter_map(|id| source.log.get(*id)).filter(|event| matches!(event.kind, EventKind::WoundCreated { .. })).count();
        // A couple of exchanges are not a stretch of fighting worth a sentence, and blows that opened nothing are all the ledger beside the next sentence has to say of them: they ride with it.
        if beats.len() < RUN_WORTH || wounds == 0 || self.last_run.is_some_and(|told| out.len() < told + RUN_SPACING) {
            carry.extend(evidence);
            return;
        }
        let mut features = beats[0].features.clone();
        features.count = u32::try_from(beats.len()).expect("exchange count fits the u32 event-identity envelope");
        features.landed = beats.iter().filter(|beat| landed(beat)).count() as u16;
        features.wounds = wounds as u16;
        features.degree = Some(if features.landed == 0 { Degree::Miss } else { Degree::Hit });
        // The fight in the run is between two sides: the first striker's, with whoever of it took
        // part, and the other, with whoever of it did.
        let first = features.actor.and_then(|actor| source.side(actor));
        let mut ours: Vec<ActorId> = Vec::new();
        let mut theirs: Vec<ActorId> = Vec::new();
        for beat in &beats {
            for actor in [beat.features.actor, beat.features.target].into_iter().flatten() {
                let list = if source.side(actor) == first { &mut ours } else { &mut theirs };
                if !list.contains(&actor) { list.push(actor); }
            }
        }
        features.chorus = ours.iter().copied().filter(|actor| Some(*actor) != features.actor).collect();
        features.rivals = theirs;
        let (ours_landed, theirs_landed) = beats.iter().filter(|beat| landed(beat)).fold((0, 0), |(ours, theirs), beat| if beat.features.actor.and_then(|actor| source.side(actor)) == first { (ours + 1, theirs) } else { (ours, theirs + 1) });
        features.mutual = ours_landed > 0 && theirs_landed > 0;
        features.ahead = ours_landed > theirs_landed;
        let (lead, id) = (beats[0].lead, beats[0].id);
        // Runs draw from their own half of the beat's key space.
        (self.beat, self.counter) = (id, 1 << 16);
        let essential = evidence.iter().filter_map(|id| source.log.get(*id)).any(|event| matches!(event.kind, EventKind::WoundCreated { .. }));
        let before = out.len();
        if let Some((sentence, _)) = self.realize("exchange-run", &features, lead, Saying { beat: id, evidence, storylet: None, essential }) { out.push(sentence); self.last_run = Some(out.len()); }
        // A run that could not be worded still counts: what it holds rides with the next sentence.
        if out.len() == before { carry.extend(beats.iter().flat_map(|beat| beat.evidence.iter().copied())); }
    }

    /// Whether a moment is one of the many minor exchanges of blows, which are told together.
    fn minor(&self, beat: &Beat) -> bool {
        beat.storylet.is_none() && matches!(beat.key, "attack-resolved" | "guard-resolved") && beat.significance < self.reading.source.text.line_threshold && !beat.features.finisher
    }

    pub fn narrate(&mut self, tier: Tier) -> Narration {
        let reading = self.reading;
        let text = reading.source.text;
        let mut sentences = Vec::new();
        match tier {
            Tier::Headline => {
                if let Some(beat) = reading.beats.iter().find(|beat| beat.key == "battle-ended") {
                    let features = Features { ending: Some(self.ending()), ..beat.features.clone() };
                    if let Some((sentence, _)) = self.realize("fight-shape", &features, beat.lead, Saying { beat: beat.id, evidence: beat.evidence.clone(), storylet: None, essential: true }) { sentences.push(sentence); }
                }
            }
            Tier::Full => {
                let mut run: Vec<u32> = Vec::new();
                // Blows folded into no sentence of their own, which ride with the next sentence told.
                let mut carry: Vec<EventId> = Vec::new();
                // Who took heart or lost it in the deed told last, when the sentence just before was a deed.
                let mut last_morale: Option<(&[ActorId], &[ActorId])> = None;
                // What a telling folds away rides in the evidence of what follows only for the one who sees it all; a participant is shown no event they could not have seen.
                let omniscient = matches!(self.viewpoint, Viewpoint::Omniscient);
                let mut minor_stories = Vec::new();
                let mut broken_off: Vec<(ActorId, AbilityId)> = Vec::new();
                let (chorus, absorbed) = self.choruses();
                for beat in reading.order.iter().filter(|id| !absorbed.contains(*id)).map(|id| chorus.get(id).unwrap_or(&reading.beats[*id as usize])) {
                    let before = sentences.len();
                    // A rescue not told is still counted, so the one that is told later says how many there were.
                    if beat.key == "stabilized" && beat.storylet.is_none() && let Some(Event { id, kind: EventKind::Stabilized { actor, by }, .. }) = reading.source.log.events.get(beat.lead) {
                        self.stabilizations.entry((*actor, *by)).or_default().insert(*id);
                        if beat.significance < text.line_threshold { if omniscient { carry.extend(beat.evidence.iter().copied()); } continue; }
                    }
                    // A minor story (a habit read, a blow seen coming) is told once about each person it is first about; the same thing again adds nothing.
                    let cast = beat.storylet.filter(|_| beat.significance < text.promote_threshold).map(|story| (story, beat.features.actor));
                    if cast.is_some_and(|cast| minor_stories.contains(&cast)) { if omniscient { carry.extend(beat.evidence.iter().copied()); } continue; }
                    // Someone run down again and again is told as the one thing it was, where the first attempt stands; and the same action broken off again and again is told once.
                    if beat.storylet.is_none() && beat.key == "caught" && let Some(actor) = beat.features.actor {
                        let attempts: Vec<EventId> = reading.source.log.events.iter().filter(|event| matches!(event.kind, EventKind::Caught { actor: held, .. } if held == actor)).map(|event| event.id).collect();
                        if attempts.len() >= HELD_WORTH {
                            if beat.evidence.contains(&attempts[0]) {
                                (self.beat, self.counter) = (beat.id, 0);
                                let features = Features { count: u32::try_from(attempts.len()).expect("attempt count fits the u32 event-identity envelope"), ..beat.features.clone() };
                                if let Some((sentence, _)) = self.realize("held", &features, beat.lead, Saying { beat: beat.id, evidence: attempts, storylet: None, essential: false }) { sentences.push(sentence); }
                            } else if omniscient { carry.extend(beat.evidence.iter().copied()); }
                            continue;
                        }
                    }
                    let interrupted = (beat.storylet.is_none() && beat.key == "action-interrupted").then(|| if beat.lead == beat.root { beat.features.clone() } else { self.focus(beat, beat.lead) });
                    if let Some(interrupted) = interrupted && let (Some(actor), Some(ability)) = (interrupted.actor, interrupted.ability) {
                        if broken_off.contains(&(actor, ability)) { if omniscient { carry.extend(beat.evidence.iter().copied()); } continue; }
                        broken_off.push((actor, ability));
                    }
                    // A part destroyed in the very blow that killed its owner is the manner of the fall, which the fall tells.
                    if beat.storylet.is_none() && beat.key == "part-destroyed" && let Some(Event { tick, kind: EventKind::PartDestroyed { actor, .. }, .. }) = reading.source.log.events.get(beat.lead)
                        && reading.source.log.events.iter().any(|event| event.tick == *tick && matches!(event.kind, EventKind::Died { actor: dead, .. } if dead == *actor)) {
                        if omniscient { carry.extend(beat.evidence.iter().copied()); }
                        continue;
                    }
                    // A word to the line, or an order for it, from someone with no one in the line beside them, is said to no one.
                    if beat.key == "speech-act" && beat.storylet.is_none() && let (Some(actor), Some(ability)) = (beat.features.actor, beat.features.ability)
                        && reading.source.side(actor).map_or(0, |side| self.side_members(side).len()) < 2 {
                        let said_to_the_line = match reading.source.pack.abilities[ability.index()].name.as_str() {
                            "order" => true,
                            "call-out" | "warning" | "rally" => beat.features.target.is_none_or(|target| target == actor),
                            _ => false,
                        };
                        if said_to_the_line {
                            if omniscient { carry.extend(beat.evidence.iter().copied()); }
                            continue;
                        }
                    }
                    if beat.key == "speech-act" && beat.storylet.is_none() && let (Some(actor), Some(ability)) = (beat.features.actor, beat.features.ability) {
                        let call = (ability, reading.source.side(actor), beat.features.target);
                        if self.called.contains(&call) { if omniscient { carry.extend(beat.evidence.iter().copied()); } continue; }
                        self.called.push(call);
                    }
                    // The same people moved the same way by the next deed is one change of heart, not two.
                    let morale = (beat.key == "deed" && beat.storylet.is_none() && (!beat.features.uplifted.is_empty() || !beat.features.unnerved.is_empty())).then_some((&beat.features.uplifted[..], &beat.features.unnerved[..]));
                    if morale.is_some() && morale == last_morale { if omniscient { carry.extend(beat.evidence.iter().copied()); } continue; }
                    // A move of several blows is told whole, where its first blow stands.
                    if let Some(first) = beat.sweep {
                        if first == beat.id { self.flush_run(&mut run, &mut carry, &mut sentences); self.sweep_sentences(beat, text.line_threshold, &mut sentences); }
                    } else if self.minor(beat) {
                        // Exchanges that decided nothing are told together while the same stretch of fighting goes on.
                        if run.last().is_some_and(|last| beat.span.0.saturating_sub(reading.beats[*last as usize].span.1) > RUN_GAP || run.len() >= RUN_LENGTH) { self.flush_run(&mut run, &mut carry, &mut sentences); }
                        run.push(beat.id);
                    } else if beat.significance >= text.line_threshold {
                        self.flush_run(&mut run, &mut carry, &mut sentences);
                        if beat.key == "battle-ended" { self.recall(beat, false, &mut sentences); }
                        // A closing line that only says the dead are dead says nothing new where nothing but creatures held the
                        // field, and where the side that died was one combatant, whose fall has a sentence of its own.
                        let restates_the_dead = beat.key == "battle-ended" && self.ending() == Ending::Killed && {
                            let results = self.results();
                            let alone = results.iter().filter(|(_, result)| *result != SideResult::Won).map(|(side, _)| self.side_members(*side).len()).sum::<usize>() == 1;
                            alone || results.iter().filter(|(_, result)| *result == SideResult::Won).flat_map(|(side, _)| self.side_members(*side)).all(|actor| !self.named(actor))
                        };
                        if restates_the_dead { if omniscient { carry.extend(beat.evidence.iter().copied()); } } else { self.beat_sentences(beat, text.line_threshold, &mut sentences); }
                    }
                    if sentences.len() > before { last_morale = morale; minor_stories.extend(cast); }
                    // A moment with weight that no wording told (the morale a rally moved, when the rally has its own line) rides with what follows.
                    else if omniscient && beat.sweep.is_none() && beat.significance >= text.line_threshold && run.is_empty() { carry.extend(beat.evidence.iter().copied()); }
                    // A deed that decided nothing is the news of the blow it came with, so it rides with what is told next.
                    else if omniscient && beat.key == "deed" && beat.storylet.is_none() && beat.significance < text.line_threshold { carry.extend(beat.evidence.iter().copied()); }
                    // What was folded rides with the first sentence told after it.
                    if sentences.len() > before && !carry.is_empty() { let first = &mut sentences[before]; first.evidence.append(&mut carry); }
                }
                self.flush_run(&mut run, &mut carry, &mut sentences);
                if !carry.is_empty() && let Some(last) = sentences.last_mut() { last.evidence.append(&mut carry); }
                // An interruption or a dropped weapon that a storylet tells (it was read coming, recognized, or a disarming) is told once, as that.
                let interrupted = [text.key("action-interrupted"), text.key("item-dropped")];
                let mut at = 0;
                while at < sentences.len() {
                    let lead = sentences[at].evidence.first().copied();
                    let told_as_story = sentences[at].storylet.is_none() && interrupted.contains(&Some(sentences[at].key)) && lead.is_some_and(|lead| sentences.iter().any(|other| other.storylet.is_some() && other.evidence.contains(&lead)));
                    if told_as_story {
                        let plain = sentences.remove(at);
                        if let Some(story) = sentences.iter_mut().find(|other| other.storylet.is_some() && plain.evidence.first().is_some_and(|lead| other.evidence.contains(lead))) { story.evidence.extend(plain.evidence); }
                    } else { at += 1; }
                }
                // Two moments that come out as the very same words (a loss of sight seen by several) are told once.
                // Distinct lasting losses of heads or eyes each keep a sentence of their own, even when only one wording is left.
                let anatomy = |sentence: &Sentence| matches!(text.keys.get(usize::from(sentence.key.0)).map(String::as_str), Some("anatomy-changed" | "anatomy-observed"));
                let mut at = 1;
                while at < sentences.len() {
                    if sentences[at].text == sentences[at - 1].text && !anatomy(&sentences[at]) { let repeat = sentences.remove(at); sentences[at - 1].evidence.extend(repeat.evidence); } else { at += 1; }
                }
            }
        }
        Narration { tier, sentences }
    }

    /// The person a fight is most about: a named combatant who died in it, else one who lost
    /// or ruined a part, else one who went down, else the first named. Ties go to the lowest id.
    fn principal(&self) -> Option<ActorId> {
        let source = self.reading.source;
        let named = |actor: ActorId| source.dossier.person(actor).is_some_and(|card| !card.name.is_empty());
        let mut ranked: Vec<(u8, ActorId)> = source.setup.combatants.iter().filter(|combatant| named(combatant.id)).map(|combatant| (3, combatant.id)).collect();
        for event in &source.log.events {
            let (rank, actor) = match event.kind {
                EventKind::Died { actor, .. } => (0, actor),
                EventKind::PartSevered { actor, .. } | EventKind::PartConditionChanged { actor, to: a2_battle::Condition::Crippled | a2_battle::Condition::Gone, .. } => (1, actor),
                EventKind::Downed { actor, .. } => (2, actor),
                _ => continue,
            };
            if let Some(entry) = ranked.iter_mut().find(|(_, known)| *known == actor) { entry.0 = entry.0.min(rank); }
        }
        ranked.into_iter().min().map(|(_, actor)| actor)
    }

    /// One sentence, before the ending, of what was known of the fight's principal from
    /// before it: who stood beside them, whose work was in their hand, what they carried
    /// in. The first that applies is told; each names what it cites, so a narration can be
    /// checked against the dossier. `wounds` is off where the telling has already said what
    /// each combatant carried in.
    fn recall(&mut self, ending: &Beat, wounds: bool, out: &mut Vec<Sentence>) {
        use crate::dossier::{Citation, History, Relation};
        let source = self.reading.source;
        let Some(who) = self.principal() else { return; };
        let Some(entered) = source.setup.combatants.iter().find(|combatant| combatant.id == who) else { return; };
        let about = Features { actor: Some(who), ..Features::default() };
        let beside = |how: Relation| source.dossier.relations.iter().filter(|(from, to, kind)| *from == who && *kind == how && source.dossier.person(*to).is_some_and(|card| !card.name.is_empty())).map(|(_, to, _)| *to).min();
        let piece = |wanted: &dyn Fn(&crate::dossier::ItemCard) -> bool| entered.equipment.iter().find(|equipped| weapon_family(source.pack, equipped.equipment).is_some() && source.dossier.item(equipped.provenance).is_some_and(|card| wanted(card))).map(|equipped| (equipped.equipment, equipped.provenance));
        let known = |what: History| source.dossier.person(who).is_some_and(|card| card.history.contains(&what));
        let mut tries: Vec<(&str, Features, Citation)> = Vec::new();
        if let Some(other) = beside(Relation::SavedBy) { tries.push(("recall-saved-by", Features { target: Some(other), ..about.clone() }, Citation::Relation(who, other, Relation::SavedBy))); }
        if let Some(other) = beside(Relation::Friend) { tries.push(("recall-friend", Features { target: Some(other), ..about.clone() }, Citation::Relation(who, other, Relation::Friend))); }
        // A piece the wielder made or mended themself is not a thing to recall of someone else's hands.
        let own = |name: &str| source.dossier.person(who).is_some_and(|card| card.name == name);
        if let Some((weapon, provenance)) = piece(&|card| card.maker.as_ref().is_some_and(|maker| !own(&maker.name))) { tries.push(("recall-maker", Features { weapon: Some(weapon), weapon_provenance: provenance, ..about.clone() }, Citation::Maker(provenance))); }
        if let Some((weapon, provenance)) = piece(&|card| card.repairs.last().is_some_and(|mender| !own(&mender.name))) { tries.push(("recall-mender", Features { weapon: Some(weapon), weapon_provenance: provenance, ..about.clone() }, Citation::Mender(provenance))); }
        if known(History::Scarred) { tries.push(("recall-scarred", about.clone(), Citation::History(who, History::Scarred))); }
        // The gravest of what was carried in; ties go to the lowest part.
        if wounds && let Some(injury) = entered.injuries.iter().filter(|injury| injury.wound.is_some()).max_by_key(|injury| (injury.severity, std::cmp::Reverse(injury.part))) {
            tries.push(("recall-wound", Features { part: Some(injury.part), part_of: Some(who), wound: injury.wound, ..about.clone() }, Citation::CarriedWound(who, injury.part)));
        }
        if known(History::Survivor) { tries.push(("recall-survivor", about.clone(), Citation::History(who, History::Survivor))); }
        // Its own stretch of the ending beat's key space, clear of the counts told there.
        (self.beat, self.counter) = (ending.id, 1 << 20);
        for (key, features, citation) in tries {
            if let Some((mut sentence, _)) = self.realize(key, &features, ending.lead, Saying { beat: ending.id, evidence: Vec::new(), storylet: None, essential: false }) {
                sentence.cites = Some(citation);
                out.push(sentence);
                return;
            }
        }
    }
}

impl<'a> Clone for Narrator<'_, 'a> {
    fn clone(&self) -> Self { Narrator { reading: self.reading, viewpoint: self.viewpoint, seed: self.seed, recent: self.recent.clone(), recent_verbs: self.recent_verbs.clone(), recent_clauses: self.recent_clauses.clone(), said: self.said.clone(), stabilizations: self.stabilizations.clone(), said_private: self.said_private.clone(), recent_private: self.recent_private.clone(), recent_shapes: self.recent_shapes.clone(), recent_shapes_private: self.recent_shapes_private.clone(), beat: self.beat, counter: self.counter, reached: self.reached.clone(), missed: self.missed.clone(), stated: self.stated.clone(), called: self.called.clone(), crowd: self.crowd, last_run: self.last_run, plural: self.plural.clone(), named_roles: self.named_roles.clone() } }
}

/// Narrates a battle at one tier from one viewpoint.
pub fn narrate(reading: &Reading<'_>, tier: Tier, viewpoint: Viewpoint) -> Narration {
    Narrator::new(reading, viewpoint).narrate(tier)
}

/// Equipment an actor's weapon family is read from, for callers building dossiers.
pub fn weapon_family(pack: &a2_battle::BattlePack, equipment: EquipmentId) -> Option<FamilyId> {
    match &pack.equipment[equipment.index()].kind { EquipKind::Weapon(weapon) => Some(weapon.family), EquipKind::Armor(_) => None }
}


#[cfg(test)]
mod source_wording_tests {
    use super::*;
    use crate::pack::{NarrationPack, VerbTable};
    use crate::reading::Source;
    use a2_battle::{BattlePack, Setup};
    use a2_battle::record::Log;
    use a2_battle::setup::{Arena, Limits};

    #[test]
    fn defeat_reports_use_the_exact_receipt_and_only_reach_the_recorded_audience() {
        use a2_battle::record::ObservationAudience;
        let pack=BattlePack::default();
        let text=NarrationPack {keys:vec!["defeat-reported".into()],weights:vec![400;a2_battle::record::EVENT_KINDS],phrases:vec![Phrase {key:KeyId(0),when:Vec::new(),claims:Vec::new(),texts:vec![Template {pieces:vec![Piece::Hole(Hole::Person(Role::Actor,Form::Name)),Piece::Text(" reported the fall of ".into()),Piece::Hole(Hole::Person(Role::Target,Form::Name)),Piece::Text(".".into())]}]}],..NarrationPack::default()};
        let setup=Setup {seed:1,limits:Limits {max_events:100,max_ticks:100},arena:Arena::default(),sides:Vec::new(),combatants:Vec::new(),script:Vec::new(),opening:None};
        let dossier=crate::Dossier {people:["Scout","Listener","Foe","Outsider"].into_iter().enumerate().map(|(id,name)|crate::PersonCard {actor:ActorId(id as u16),name:name.into(),pronouns:Pronouns::They,traits:Vec::new(),history:Vec::new()}).collect(),..crate::Dossier::default()};
        let log=Log {audiences:vec![vec![ActorId(0),ActorId(1)]],events:vec![
            Event {id:EventId(0),tick:0,cause:None,kind:EventKind::BattleStarted},
            Event {id:EventId(1),tick:1,cause:None,kind:EventKind::Died {actor:ActorId(2),by:Some(ActorId(0))}},
            Event {id:EventId(2),tick:2,cause:Some(EventId(1)),kind:EventKind::DefeatReported {actor:ActorId(0),defeated:ActorId(2),defeat:EventId(1),audience:ObservationAudience::Set(ObservationAudienceId(0)),confidence:200}},
            Event {id:EventId(3),tick:2,cause:Some(EventId(2)),kind:EventKind::FactLearned {actor:ActorId(1),fact:FactKey(0),subject:a2_battle::Subject::Actor(ActorId(2)),value:1,overturned:None}},
            Event {id:EventId(4),tick:2,cause:Some(EventId(2)),kind:EventKind::GaugeChanged {actor:ActorId(1),gauge:GaugeId(1),from:500,to:550}},
        ]};
        let reading=Reading::new(Source {pack:&pack,text:&text,setup:&setup,dossier:&dossier,log:&log,trace:None});
        let beat=&reading.beats[reading.owner[2].unwrap() as usize];
        assert_eq!(beat.key,"defeat-reported");assert_eq!((beat.features.actor,beat.features.target),(Some(ActorId(0)),Some(ActorId(2))));
        assert!(beat.followups.is_empty(),"reporting a death does not repeat the old death beat");
        for (viewpoint,told) in [(Viewpoint::Omniscient,true),(Viewpoint::Participant(ActorId(0)),true),(Viewpoint::Participant(ActorId(1)),true),(Viewpoint::Participant(ActorId(3)),false)] {
            let mut narrator=Narrator::new(&reading,viewpoint);
            let said=narrator.realize("defeat-reported",&beat.features,2,Saying {beat:beat.id,evidence:beat.evidence.clone(),storylet:None,essential:true});
            assert_eq!(said.is_some(),told);
            if let Some((sentence,_))=said {assert_eq!(sentence.text,"Scout reported the fall of Foe.");assert_eq!(sentence.evidence,vec![EventId(1),EventId(2)]);}
        }
        for invalid in [EventId(0),EventId(99)] {
            let mut bad=log.clone();if let EventKind::DefeatReported {defeat,..}=&mut bad.events[2].kind {*defeat=invalid;}
            assert!(std::panic::catch_unwind(||Reading::new(Source {log:&bad,..reading.source})).is_err(),"unproved reports fail loudly");
        }
        let mut bad=log.clone();bad.events[1].kind=EventKind::Died {actor:ActorId(3),by:None};
        assert!(std::panic::catch_unwind(||Reading::new(Source {log:&bad,..reading.source})).is_err(),"another actor's death cannot support this report");
    }

    #[test]
    fn a_learned_fact_is_private_to_its_learner() {
        let pack=BattlePack::default();let setup=Setup {seed:1,limits:Limits {max_events:100,max_ticks:100},arena:Arena::default(),sides:Vec::new(),combatants:Vec::new(),script:Vec::new(),opening:None};
        let text=NarrationPack {keys:vec!["fact-learned".into()],weights:vec![400;a2_battle::record::EVENT_KINDS],phrases:vec![Phrase {key:KeyId(0),when:Vec::new(),claims:Vec::new(),texts:vec![Template {pieces:vec![Piece::Hole(Hole::Person(Role::Actor,Form::Name)),Piece::Text(" learned something.".into())]}]}],..NarrationPack::default()};
        let log=Log {audiences:Vec::new(),events:vec![Event {id:EventId(0),tick:0,cause:None,kind:EventKind::BattleStarted},Event {id:EventId(1),tick:1,cause:None,kind:EventKind::FactLearned {actor:ActorId(1),fact:FactKey(0),subject:a2_battle::Subject::Actor(ActorId(2)),value:1,overturned:None}}]};
        let dossier=crate::Dossier::default();let reading=Reading::new(Source {pack:&pack,text:&text,setup:&setup,dossier:&dossier,log:&log,trace:None});let beat=&reading.beats[reading.owner[1].unwrap() as usize];
        for (viewpoint,told) in [(Viewpoint::Omniscient,true),(Viewpoint::Participant(ActorId(1)),true),(Viewpoint::Participant(ActorId(0)),false)] {
            let mut narrator=Narrator::new(&reading,viewpoint);
            assert_eq!(narrator.realize("fact-learned",&beat.features,1,Saying {beat:beat.id,evidence:beat.evidence.clone(),storylet:None,essential:true}).is_some(),told);
        }
    }

    #[test]
    fn unknown_source_does_not_borrow_a_weapon_familys_words_from_its_channel() {
        let pack = BattlePack::default();
        let table = |name: &str, families, channels, word: &str| VerbTable { name: name.into(), families, channels, abilities: Vec::new(), tiers: std::array::from_fn(|_| vec![word.into()]), finishers: Vec::new(), claims: Vec::new() };
        let text = NarrationPack { verbs: vec![table("knife", vec![FamilyId(0)], vec![ChannelId(0)], "drove the knife into"), table("plain", Vec::new(), Vec::new(), "struck")], ..NarrationPack::default() };
        let setup = Setup { seed: 1, limits: Limits { max_events: 100, max_ticks: 100 }, arena: Arena::default(), sides: Vec::new(), combatants: Vec::new(), script: Vec::new(), opening: None };
        let dossier = crate::dossier::Dossier::default();
        let log = Log::default();
        let reading = Reading::new(Source { pack: &pack, text: &text, setup: &setup, dossier: &dossier, log: &log, trace: None });
        let mut narrator = Narrator::new(&reading, Viewpoint::Participant(ActorId(0)));
        let hidden = Features { channel: Some(ChannelId(0)), ..Features::default() };
        assert_eq!(narrator.verb(&hidden, false).as_deref(), Some("struck"));
        let observed = Features { family: Some(FamilyId(0)), ..hidden };
        assert_eq!(narrator.verb(&observed, false).as_deref(), Some("drove the knife into"));
    }

    #[test]
    fn repeated_temporary_anatomy_changes_do_not_repeat_exhausted_wordings() {
        let mut pack=BattlePack::default();pack.tags=vec!["head".into(),"eye".into()];
        let text=NarrationPack {keys:vec!["anatomy-changed".into()],weights:vec![400;a2_battle::record::EVENT_KINDS],phrases:vec![
            Phrase {key:KeyId(0),when:vec![Cond::Sight(false)],texts:vec![Template {pieces:vec![Piece::Text("could not see.".into())]}],claims:vec![MechanicalClaim::Blinded]},
            Phrase {key:KeyId(0),when:vec![Cond::Sight(true)],texts:vec![Template {pieces:vec![Piece::Text("had ".into()),Piece::Hole(Hole::LiveHeads),Piece::Text(" and ".into()),Piece::Hole(Hole::LiveEyes),Piece::Text("; ".into()),Piece::Hole(Hole::WorkingHeads),Piece::Text(" and ".into()),Piece::Hole(Hole::WorkingEyes),Piece::Text(" worked again.".into())]}],claims:Vec::new()},
        ],..NarrationPack::default()};
        let setup=Setup {seed:1,limits:Limits {max_events:100,max_ticks:100},arena:Arena::default(),sides:Vec::new(),combatants:Vec::new(),script:Vec::new(),opening:None};
        let dossier=crate::Dossier::default();
        let log=Log {audiences:Vec::new(),events:[true,false,true,false,true].into_iter().enumerate().map(|(id,sight)|Event {id:EventId(id as u32),tick:id as u32,cause:None,kind:EventKind::AnatomyChanged {actor:ActorId(1),live_heads:1,working_heads:u8::from(sight),live_eyes:2,working_eyes:if sight {2} else {0},sight}}).collect()};
        let reading=Reading::new(Source {pack:&pack,text:&text,setup:&setup,dossier:&dossier,log:&log,trace:None});
        for viewpoint in [Viewpoint::Omniscient,Viewpoint::Participant(ActorId(1))] {
            let told=narrate(&reading,Tier::Full,viewpoint);
            assert_eq!(told.sentences.iter().map(|sentence|sentence.text.as_str()).collect::<Vec<_>>(),vec!["Could not see.","Had one head and two eyes; one head and two eyes worked again."]);
            assert!(told.covers(EventId(1))&&told.covers(EventId(2)),"both temporary conditions are told when their wording is fresh");
        }
    }

    #[test]
    fn distinct_losses_of_live_heads_are_each_told() {
        let mut pack=BattlePack::default();pack.tags=vec!["head".into()];
        let text=NarrationPack {keys:vec!["anatomy-changed".into()],weights:vec![400;a2_battle::record::EVENT_KINDS],phrases:vec![Phrase {key:KeyId(0),when:Vec::new(),texts:vec![Template {pieces:vec![Piece::Text("had ".into()),Piece::Hole(Hole::LiveHeads),Piece::Text(" left.".into())]}],claims:Vec::new()}],..NarrationPack::default()};
        let setup=Setup {seed:1,limits:Limits {max_events:100,max_ticks:100},arena:Arena::default(),sides:Vec::new(),combatants:Vec::new(),script:Vec::new(),opening:None};
        let dossier=crate::Dossier::default();
        let log=Log {audiences:Vec::new(),events:[3,2,1,0].into_iter().enumerate().map(|(id,heads)|Event {id:EventId(id as u32),tick:id as u32,cause:None,kind:EventKind::AnatomyChanged {actor:ActorId(1),live_heads:heads,working_heads:heads,live_eyes:0,working_eyes:0,sight:false}}).collect()};
        let reading=Reading::new(Source {pack:&pack,text:&text,setup:&setup,dossier:&dossier,log:&log,trace:None});
        for viewpoint in [Viewpoint::Omniscient,Viewpoint::Participant(ActorId(1))] {
            let told=narrate(&reading,Tier::Full,viewpoint);
            assert_eq!(told.sentences.iter().map(|sentence|sentence.text.as_str()).collect::<Vec<_>>(),vec!["Had two heads left.","Had one head left.","Had no heads left."]);
            for loss in 1..=3 {assert!(told.covers(EventId(loss)),"each distinct inventory loss keeps its receipt");}
        }
    }

    #[test]
    fn live_inventory_losses_keep_receipts_when_the_blindness_wording_is_exhausted() {
        use a2_battle::record::ObservationAudience;
        let pack=BattlePack::default();
        let phrase=|key|Phrase {key:KeyId(key),when:vec![Cond::Sight(false)],texts:vec![Template {pieces:vec![Piece::Text("could not see.".into())]}],claims:vec![MechanicalClaim::Blinded]};
        let text=NarrationPack {keys:vec!["anatomy-changed".into(),"anatomy-observed".into()],weights:vec![400;a2_battle::record::EVENT_KINDS],phrases:vec![phrase(0),phrase(1)],..NarrationPack::default()};
        let setup=Setup {seed:1,limits:Limits {max_events:100,max_ticks:100},arena:Arena::default(),sides:Vec::new(),combatants:Vec::new(),script:Vec::new(),opening:None};
        let dossier=crate::Dossier::default();
        let mut log=Log::default();
        for (tick,heads) in [3,2,1].into_iter().enumerate() {
            let id=log.events.len() as u32;
            log.events.push(Event {id:EventId(id),tick:tick as u32,cause:None,kind:EventKind::AnatomyChanged {actor:ActorId(2),live_heads:heads,working_heads:0,live_eyes:0,working_eyes:0,sight:false}});
            log.events.push(Event {id:EventId(id+1),tick:tick as u32,cause:Some(EventId(id)),kind:EventKind::AnatomyObserved {audience:ObservationAudience::One(ActorId(0)),actor:ActorId(2),live_heads:Some(heads),working_heads:None,live_eyes:Some(0),working_eyes:None,sight:Some(false)}});
        }
        let reading=Reading::new(Source {pack:&pack,text:&text,setup:&setup,dossier:&dossier,log:&log,trace:None});
        for viewpoint in [Viewpoint::Omniscient,Viewpoint::Participant(ActorId(2)),Viewpoint::Participant(ActorId(0))] {
            let told=narrate(&reading,Tier::Full,viewpoint);
            assert_eq!(told.sentences.len(),2,"each lasting loss is told even without fresh wording");
            let offset=u32::from(viewpoint==Viewpoint::Participant(ActorId(0)));
            assert!(told.covers(EventId(2+offset))&&told.covers(EventId(4+offset)),"both lasting inventory changes retain the viewpoint's receipts");
        }
    }

    #[test]
    fn stabilizations_count_distinct_visible_receipts_per_patient_and_rescuer() {
        let pack=BattlePack::default();
        let who=|role|Piece::Hole(Hole::Person(role,Form::Name));
        let text=NarrationPack {keys:vec!["stabilized".into()],weights:vec![400;a2_battle::record::EVENT_KINDS],phrases:vec![
            Phrase {key:KeyId(0),when:Vec::new(),texts:vec![Template {pieces:vec![who(Role::Target),Piece::Text(" reached ".into()),who(Role::Actor),Piece::Text(" in time.".into())]}],claims:Vec::new()},
            Phrase {key:KeyId(0),when:vec![Cond::CountAtLeast(2)],texts:vec![Template {pieces:vec![who(Role::Target),Piece::Text(" had reached ".into()),who(Role::Actor),Piece::Text(" in time ".into()),Piece::Hole(Hole::Count),Piece::Text(" times now.".into())]}],claims:Vec::new()},
        ],..NarrationPack::default()};
        let setup=Setup {seed:1,limits:Limits {max_events:100,max_ticks:100},arena:Arena::default(),sides:Vec::new(),combatants:Vec::new(),script:Vec::new(),opening:None};
        let dossier=crate::Dossier {people:["Asha","Bren","Cyn","Dara"].into_iter().enumerate().map(|(id,name)|crate::PersonCard {actor:ActorId(id as u16),name:name.into(),..crate::PersonCard::default()}).collect(),..crate::Dossier::default()};
        let log=Log {audiences:Vec::new(),events:[(2,0),(2,0),(2,1),(2,0),(3,0),(2,0)].into_iter().enumerate().map(|(id,(actor,by))|Event {id:EventId(id as u32),tick:(id*100) as u32,cause:None,kind:EventKind::Stabilized {actor:ActorId(actor),by:ActorId(by)}}).collect()};
        let reading=Reading::new(Source {pack:&pack,text:&text,setup:&setup,dossier:&dossier,log:&log,trace:None});
        for viewpoint in [Viewpoint::Omniscient,Viewpoint::Participant(ActorId(0))] {
            let told=narrate(&reading,Tier::Full,viewpoint);
            assert_eq!(told.sentences.iter().map(|sentence|sentence.text.as_str()).collect::<Vec<_>>(),vec!["Asha reached Cyn in time.","Asha had reached Cyn in time two times now.","Bren reached Cyn in time.","Asha had reached Cyn in time three times now.","Asha reached Dara in time.","Asha had reached Cyn in time four times now."]);
            for id in 0..6 {assert!(told.covers(EventId(id)),"every rescue keeps its receipt");}
        }
        // A participant's selected receipt stream need not include all authoritative
        // rescues. An omitted earlier receipt must not leak through the count.
        let mut narrator=Narrator::new(&reading,Viewpoint::Participant(ActorId(0)));
        for (index,count) in [(0,None),(3,Some("two")),(5,Some("three")),(5,Some("three"))] {
            let beat=&reading.beats[reading.owner[index].unwrap() as usize];
            let sentence=narrator.realize("stabilized",&beat.features,index,Saying {beat:beat.id,evidence:beat.evidence.clone(),storylet:None,essential:true}).unwrap().0;
            match count {Some(count)=>assert!(sentence.text.contains(&format!("{count} times now"))),None=>assert_eq!(sentence.text,"Asha reached Cyn in time.")}
        }
    }

    #[test]
    fn counted_stabilization_semantics_require_matching_pack_formats() {
        use crate::pack::{NARRATION_FORMAT,NARRATION_MAGIC};
        use a2_battle::pack::{LoadError,frame,unframe};
        let text=NarrationPack::default();
        let old=frame(NARRATION_MAGIC,15,&text);
        assert!(matches!(NarrationPack::from_bytes(&old),Err(LoadError::Format {found:15,expected:NARRATION_FORMAT})));
        assert!(matches!(unframe::<NarrationPack>(NARRATION_MAGIC,15,&text.to_bytes()),Err(LoadError::Format {found:NARRATION_FORMAT,expected:15})));
        assert_eq!(NarrationPack::from_bytes(&text.to_bytes()).unwrap(),text);
    }

    #[test]
    fn counts_larger_than_an_authored_threshold_are_rendered_without_narrowing() {
        let pack=BattlePack::default();let text=NarrationPack::default();let dossier=crate::Dossier::default();let log=Log::default();
        let setup=Setup {seed:1,limits:Limits {max_events:100,max_ticks:100},arena:Arena::default(),sides:Vec::new(),combatants:Vec::new(),script:Vec::new(),opening:None};
        let reading=Reading::new(Source {pack:&pack,text:&text,setup:&setup,dossier:&dossier,log:&log,trace:None});
        let mut narrator=Narrator::new(&reading,Viewpoint::Omniscient);
        let frame=Frame {lead:0,finishing:false,names:false,degree:false,guard:false};
        for count in [u32::from(u16::MAX),u32::from(u16::MAX)+1,u32::MAX] {
            let features=Features {count,..Features::default()};
            assert!(narrator.holds(&Cond::CountAtLeast(u16::MAX),&features,0));
            assert_eq!(narrator.fill_words(Hole::Count,&features,frame,&mut None).unwrap().as_str(),count.to_string());
        }
    }

    /// A pack whose anatomy wordings are the real pack's in shape: what was lost is said, and only that.
    fn anatomy_pack() -> (BattlePack, NarrationPack) {
        let mut pack = BattlePack::default();
        pack.tags = vec!["head".into(), "eye".into()];
        let text = |pieces: Vec<Piece>| Template { pieces };
        let words = |words: &str| Piece::Text(words.into());
        let phrases = vec![
            Phrase { key: KeyId(0), when: vec![Cond::Destroyed(true), Cond::Sight(true)], texts: vec![
                text(vec![words("had "), Piece::Hole(Hole::LiveEyes), words(" left.")]),
                text(vec![words("had "), Piece::Hole(Hole::LiveHeads), words(" left.")]),
            ], claims: Vec::new() },
            Phrase { key: KeyId(0), when: vec![Cond::Destroyed(false), Cond::Sight(true)], texts: vec![text(vec![words("could see again.")])], claims: Vec::new() },
            Phrase { key: KeyId(0), when: vec![Cond::Sight(false)], texts: vec![text(vec![words("could not see.")])], claims: vec![MechanicalClaim::Blinded] },
        ];
        (pack, NarrationPack { keys: vec!["anatomy-changed".into()], weights: vec![400; a2_battle::record::EVENT_KINDS], line_threshold: 200, phrases, ..NarrationPack::default() })
    }

    fn anatomy_log(states: &[(u32, u8, u8, bool)]) -> Log {
        Log { audiences: Vec::new(), events: states.iter().enumerate().map(|(id, &(tick, live_eyes, working_eyes, sight))| Event { id: EventId(id as u32), tick, cause: None, kind: EventKind::AnatomyChanged { actor: ActorId(1), live_heads: 1, working_heads: u8::from(sight), live_eyes, working_eyes, sight } }).collect() }
    }

    fn anatomy_told(states: &[(u32, u8, u8, bool)]) -> Vec<String> {
        let (pack, text) = anatomy_pack();
        let setup = Setup { seed: 1, limits: Limits { max_events: 100, max_ticks: 100 }, arena: Arena::default(), sides: Vec::new(), combatants: Vec::new(), script: Vec::new(), opening: None };
        let dossier = crate::Dossier::default();
        let log = anatomy_log(states);
        let reading = Reading::new(Source { pack: &pack, text: &text, setup: &setup, dossier: &dossier, log: &log, trace: None });
        narrate(&reading, Tier::Full, Viewpoint::Omniscient).sentences.into_iter().map(|sentence| sentence.text).collect()
    }

    #[test]
    fn a_body_is_told_only_for_what_it_lost_or_regained() {
        // One eye of two lost, sight kept: only the eyes are said, and not the head that stayed as it was.
        assert_eq!(anatomy_told(&[(0, 2, 2, true), (50, 1, 1, true)]), vec!["Had one eye left."]);
        // The same body again with nothing lost or regained is not told at all.
        assert!(anatomy_told(&[(0, 2, 2, true), (50, 2, 2, true)]).is_empty());
    }

    #[test]
    fn a_brief_lapse_of_sight_is_not_told_and_a_lasting_one_is() {
        // Sight lost and found again within moments is the stun that caused it.
        assert!(anatomy_told(&[(0, 2, 2, true), (100, 2, 0, false), (110, 2, 2, true)]).is_empty());
        assert_eq!(anatomy_told(&[(0, 2, 2, true), (100, 2, 0, false), (400, 2, 2, true)]), vec!["Could not see.", "Could see again."]);
        assert_eq!(anatomy_told(&[(0, 2, 2, true), (100, 2, 0, false)]), vec!["Could not see."]);
    }

    #[test]
    fn sight_loss_is_told_for_the_living_and_suppressed_after_recorded_death() {
        let pack=BattlePack::default();
        let text=NarrationPack {keys:vec!["anatomy-changed".into()],weights:vec![400;a2_battle::record::EVENT_KINDS],phrases:vec![Phrase {key:KeyId(0),when:vec![Cond::Sight(false)],texts:vec![Template {pieces:vec![Piece::Text("could not see.".into())]}],claims:vec![MechanicalClaim::Blinded]}],..NarrationPack::default()};
        let setup=Setup {seed:1,limits:Limits {max_events:100,max_ticks:100},arena:Arena::default(),sides:Vec::new(),combatants:Vec::new(),script:Vec::new(),opening:None};
        let dossier=crate::dossier::Dossier::default();
        for dead in [false,true] {
            let mut events=vec![a2_battle::record::Event {id:EventId(0),tick:0,cause:None,kind:EventKind::AnatomyChanged {actor:ActorId(1),live_heads:2,working_heads:2,live_eyes:2,working_eyes:2,sight:true}}];
            if dead {events.push(a2_battle::record::Event {id:EventId(1),tick:1,cause:None,kind:EventKind::Died {actor:ActorId(1),by:None}});}
            let lead=events.len();
            events.push(a2_battle::record::Event {id:EventId(lead as u32),tick:1,cause:None,kind:EventKind::AnatomyChanged {actor:ActorId(1),live_heads:2,working_heads:0,live_eyes:2,working_eyes:0,sight:false}});
            let log=Log {audiences:Vec::new(),events};
            let reading=Reading::new(Source {pack:&pack,text:&text,setup:&setup,dossier:&dossier,log:&log,trace:None});
            let beat=&reading.beats[reading.owner[lead].unwrap() as usize];
            for viewpoint in [Viewpoint::Omniscient,Viewpoint::Participant(ActorId(1))] {
                let mut narrator=Narrator::new(&reading,viewpoint);
                let saying=Saying {beat:beat.id,evidence:beat.evidence.clone(),storylet:None,essential:true};
                assert_eq!(narrator.realize("anatomy-changed",&beat.features,lead,saying).is_some(),!dead);
            }
        }
    }
}
