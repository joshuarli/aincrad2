//! Realization and composition: beats become sentences at a chosen tier and viewpoint.
//!
//! Phrase choice is specificity-ranked (the template that requires the most of the
//! moment wins) and rotates among equals from a keyed stream of its own, so narrating
//! a fight can never shift the fight, and narrating it twice gives the same words.

use std::collections::BTreeMap;

use a2_battle::ids::*;
use a2_battle::pack::EquipKind;
use a2_battle::record::{Condition, Degree, EventKind};
use a2_battle::setup::SideResult;

use crate::dossier::Pronouns;
use crate::pack::*;
use crate::reading::{Beat, Features, Reading, Viewpoint};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tier {
    Headline,
    Summary,
    Full,
}

#[derive(Clone, Debug)]
pub struct Sentence {
    pub text: String,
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

#[derive(Clone, Debug)]
pub struct Narration {
    pub tier: Tier,
    pub sentences: Vec<Sentence>,
}

impl Narration {
    pub fn text(&self) -> String { self.sentences.iter().map(|sentence| sentence.text.as_str()).collect::<Vec<_>>().join(" ") }
    pub fn covers(&self, event: EventId) -> bool { self.sentences.iter().any(|sentence| sentence.evidence.contains(&event)) }
}

/// Narration draws from its own key space, never the engine's.
const TEXT_STREAM: u64 = 0x7E87_0000;

/// A sentence is said once in one narration. When every wording for a moment is used up,
/// the moment is told again in used words only if it must be told at all.
const REPEAT_LIMIT: u8 = 1;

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
    said: BTreeMap<String, u8>,
    /// The beat being worded and the choices made for it so far.
    beat: u32,
    counter: u32,
}

const NUMBERS: [&str; 13] = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];

fn plain(key: &str) -> String { key.replace('-', " ") }

fn capitalize(text: &mut String) {
    if let Some((at, first)) = text.char_indices().find(|(_, c)| c.is_alphabetic()) && first.is_lowercase() {
        let upper: String = first.to_uppercase().collect();
        text.replace_range(at..at + first.len_utf8(), &upper);
    }
}

impl<'r, 'a> Narrator<'r, 'a> {
    pub fn new(reading: &'r Reading<'a>, viewpoint: Viewpoint) -> Narrator<'r, 'a> {
        Narrator { reading, viewpoint, seed: reading.source.setup.seed, recent: Vec::new(), recent_verbs: Vec::new(), said: BTreeMap::new(), beat: 0, counter: 0 }
    }

    fn term(&self, kind: TermKind, id: u16, fallback: &str) -> String {
        self.reading.source.text.term(kind, id).map_or_else(|| plain(fallback), |term| term.text.clone())
    }

    fn species_term(&self, species: SpeciesId, plural: bool) -> String {
        let source = self.reading.source;
        let name = &source.pack.species[species.index()].name;
        match source.text.term(TermKind::Species, species.0) {
            Some(term) if plural => term.plural.clone().unwrap_or_else(|| format!("{}s", term.text)),
            Some(term) => term.text.clone(),
            None if plural => format!("{}s", plain(name)),
            None => plain(name),
        }
    }

    /// Whether the combatant has a proper name in the dossier.
    fn named(&self, actor: ActorId) -> bool { self.reading.source.dossier.person(actor).is_some_and(|card| !card.name.is_empty()) }

    fn pronouns(&self, actor: ActorId) -> Pronouns {
        match self.reading.source.dossier.person(actor) { Some(card) => card.pronouns, None => Pronouns::It }
    }

    /// A name, or "the <kind>"; several unnamed of one kind are told apart by order.
    fn name(&self, actor: ActorId) -> String {
        let source = self.reading.source;
        if let Some(card) = source.dossier.person(actor) && !card.name.is_empty() { return card.name.clone(); }
        let Some(species) = source.species(actor) else { return "someone".to_owned(); };
        let alike: Vec<ActorId> = source.setup.combatants.iter().filter(|combatant| combatant.species == species && !self.named(combatant.id)).map(|combatant| combatant.id).collect();
        let term = self.species_term(species, false);
        if alike.len() <= 1 { return format!("the {term}"); }
        const ORDINALS: [&str; 8] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth"];
        let mut ordered = alike;
        ordered.sort();
        let place = ordered.iter().position(|id| *id == actor).unwrap_or(0);
        match ORDINALS.get(place) { Some(ordinal) => format!("the {ordinal} {term}"), None => format!("another {term}") }
    }

    fn list(&self, actors: &[ActorId]) -> String {
        let source = self.reading.source;
        // Named people one by one; the unnamed counted by kind.
        let mut parts: Vec<String> = actors.iter().filter(|actor| self.named(**actor)).map(|actor| self.name(*actor)).collect();
        let mut kinds: Vec<(SpeciesId, usize)> = Vec::new();
        for actor in actors.iter().filter(|actor| !self.named(**actor)) {
            let Some(species) = source.species(*actor) else { continue; };
            match kinds.iter_mut().find(|(known, _)| *known == species) { Some(entry) => entry.1 += 1, None => kinds.push((species, 1)) }
        }
        for (species, count) in kinds {
            parts.push(if count == 1 { format!("the {}", self.species_term(species, false)) } else { format!("{} {}", NUMBERS.get(count).map_or_else(|| count.to_string(), |word| (*word).to_owned()), self.species_term(species, true)) });
        }
        match parts.len() {
            0 => "no one".to_owned(),
            1 => parts.remove(0),
            _ => { let last = parts.pop().expect("at least two"); format!("{} and {last}", parts.join(", ")) }
        }
    }

    fn side_members(&self, side: SideId) -> Vec<ActorId> {
        self.reading.source.setup.combatants.iter().filter(|combatant| combatant.side == side).map(|combatant| combatant.id).collect()
    }

    fn results(&self) -> Vec<(SideId, SideResult)> {
        self.reading.source.log.events.iter().filter_map(|event| match event.kind { EventKind::SideResolved { side, result } => Some((side, result)), _ => None }).collect()
    }

    fn item_name(&self, equipment: EquipmentId, provenance: u32) -> String {
        let source = self.reading.source;
        if let Some(card) = source.dossier.item(provenance) && let Some(name) = &card.name { return name.clone(); }
        self.term(TermKind::Equipment, equipment.0, &source.pack.equipment[equipment.index()].name)
    }

    fn holds(&self, cond: &Cond, features: &Features, lead: usize) -> bool {
        let source = self.reading.source;
        let pack = source.pack;
        match *cond {
            Cond::Channel(channel) => features.channel == Some(channel),
            Cond::Family(family) => features.family == Some(family),
            Cond::AbilityTag(tag) => features.ability.is_some_and(|ability| pack.abilities[ability.index()].tags.contains(&tag)),
            Cond::Ability(ability) => features.ability == Some(ability),
            Cond::PartTag(tag) => match (features.part, features.part_of.and_then(|owner| source.body(owner))) { (Some(part), Some(body)) => body.parts[part.index()].tags.contains(&tag), _ => false },
            Cond::Degree(degree) => features.degree == Some(degree),
            Cond::Severity(severity) => features.severity == severity,
            Cond::Wound(wound) => features.wound == Some(wound),
            Cond::Status(status) => features.status == Some(status),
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
            Cond::CountAtLeast(count) => features.count >= count,
            Cond::Duel(duel) => self.reading.duel == duel,
            Cond::Species(species) => features.actor.and_then(|actor| source.species(actor)) == Some(species),
            Cond::Desperate(desperate) => features.desperate == desperate,
            Cond::Killed(killed) => features.killed == killed,
            Cond::Dropped(dropped) => features.dropped == dropped,
            Cond::Ending(ending) => features.ending == Some(ending),
            Cond::PartWas(condition) => features.part_was == Some(condition),
        }
    }

    /// Fills one hole, or says the moment has nothing for it. `finishing` says the phrase
    /// itself tells that the blow ended its target.
    fn fill(&mut self, hole: Hole, features: &Features, lead: usize, finishing: bool, verb: &mut Option<String>) -> Option<String> {
        let source = self.reading.source;
        let pack = source.pack;
        Some(match hole {
            Hole::Person(role, form) => {
                let actor = match role { Role::Actor => features.actor, Role::Target => features.target, Role::Other => features.other, Role::Fourth => features.fourth }?;
                let pronouns = self.pronouns(actor);
                match form {
                    Form::Name => self.name(actor),
                    Form::Possessive => format!("{}'s", self.name(actor)),
                    Form::They => pronouns.they().to_owned(),
                    Form::Them => pronouns.them().to_owned(),
                    Form::Their => pronouns.their().to_owned(),
                    Form::Theirs => pronouns.theirs().to_owned(),
                    Form::Themself => pronouns.themself().to_owned(),
                }
            }
            Hole::Part => {
                let (part, owner) = (features.part?, features.part_of?);
                // A hand is named for what it does: the hand holding the sword is the sword hand.
                if let Some(family) = features.part_holds { format!("{} hand", self.term(TermKind::Family, u16::from(family.0), &pack.families[family.index()].name)) } else {
                    let body = source.body(owner)?;
                    let def = &body.parts[part.index()];
                    source.text.term(TermKind::Part, def.name_tag.0).map_or_else(|| plain(&def.name), |term| term.text.clone())
                }
            }
            Hole::Weapon => self.item_name(features.weapon?, features.weapon_provenance),
            Hole::Item => self.item_name(features.item?, features.item_provenance),
            Hole::Armor => { let armor = features.armor?; self.term(TermKind::Equipment, armor.0, &pack.equipment[armor.index()].name) }
            Hole::Ability => {
                let ability = features.ability?;
                let name = &pack.abilities[ability.index()].name;
                match source.text.term(TermKind::Ability, ability.0) {
                    // The proper name of a technique belongs to those who know it.
                    Some(term) => match (&term.known, source.knows(self.viewpoint, ability, lead)) { (Some(known), true) => known.clone(), _ => term.text.clone() },
                    None => plain(name),
                }
            }
            Hole::Status => { let status = features.status?; self.term(TermKind::Status, status.0, &pack.statuses[status.index()].name) }
            Hole::Wound => { let wound = features.wound?; self.term(TermKind::Wound, u16::from(wound.0), &pack.wounds[wound.index()].name) }
            Hole::Cue => { let cue = features.cue?; self.term(TermKind::Cue, cue.0, &pack.cues[cue.index()].name) }
            Hole::Gauge => { let gauge = features.gauge?; self.term(TermKind::Gauge, u16::from(gauge.0), &pack.gauges[gauge.index()].name) }
            Hole::Fact => { let fact = features.fact?; self.term(TermKind::Fact, fact.0, &pack.facts[fact.index()].name) }
            Hole::Maker => source.dossier.item(features.weapon_provenance)?.maker.clone()?,
            Hole::Mender => source.dossier.item(features.weapon_provenance)?.repairs.last()?.clone(),
            Hole::Count => NUMBERS.get(usize::from(features.count)).map_or_else(|| features.count.to_string(), |word| (*word).to_owned()),
            Hole::Parties => {
                let mut sides: Vec<SideId> = source.setup.sides.iter().map(|side| side.id).collect();
                sides.sort();
                let lists: Vec<String> = sides.iter().map(|side| self.list(&self.side_members(*side))).collect();
                if self.reading.duel { lists.join(" and ") } else { lists.join(" against ") }
            }
            Hole::Winners | Hole::Losers => {
                let winners = hole == Hole::Winners;
                let members: Vec<ActorId> = self.results().iter().filter(|(_, result)| (*result == SideResult::Won) == winners).flat_map(|(side, _)| self.side_members(*side)).collect();
                if members.is_empty() { return None; }
                self.list(&members)
            }
            Hole::Verb => {
                let chosen = self.verb(features, finishing)?;
                *verb = Some(chosen.clone());
                chosen
            }
        })
    }

    /// The verb for a blow: by technique, then weapon family, then channel; by how much it did.
    /// Finishing verbs take the person as their object ("cut down Ren"), so only a phrase
    /// that tells the finish may draw on them; any other names the part that was struck.
    fn verb(&mut self, features: &Features, finishing: bool) -> Option<String> {
        let text = self.reading.source.text;
        let table = text.verbs.iter().find(|table| features.ability.is_some_and(|ability| table.abilities.contains(&ability)))
            .or_else(|| text.verbs.iter().find(|table| features.family.is_some_and(|family| table.families.contains(&family))))
            .or_else(|| text.verbs.iter().find(|table| features.channel.is_some_and(|channel| table.channels.contains(&channel))))
            .or_else(|| text.verbs.iter().find(|table| table.families.is_empty() && table.channels.is_empty() && table.abilities.is_empty()))?;
        let tier = if features.degree == Some(Degree::Graze) { 0 } else { usize::from(features.severity.clamp(1, 3)) };
        let options: &[String] = if finishing && features.finisher && !table.finishers.is_empty() { &table.finishers } else {
            // An empty tier borrows from the nearest one below it.
            (0..=tier).rev().map(|tier| table.tiers[tier].as_slice()).find(|verbs| !verbs.is_empty()).or_else(|| table.tiers.iter().map(Vec::as_slice).find(|verbs| !verbs.is_empty()))?
        };
        let start = self.draw(options.len());
        let chosen = (0..options.len()).map(|step| &options[(start + step) % options.len()]).find(|verb| !self.recent_verbs.contains(verb)).unwrap_or(&options[start]).clone();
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

    fn render(&mut self, template: &Template, features: &Features, lead: usize, finishing: bool) -> Option<(String, Option<String>)> {
        let mut out = String::new();
        let mut verb = None;
        let verbs_before = self.recent_verbs.len();
        for piece in &template.pieces {
            match piece {
                Piece::Text(text) => out.push_str(text),
                Piece::Hole(hole) => match self.fill(*hole, features, lead, finishing, &mut verb) {
                    Some(text) => out.push_str(&text),
                    None => { self.recent_verbs.truncate(verbs_before); return None; }
                },
            }
        }
        // Capitalize the start of every sentence the template holds.
        let mut finished = String::with_capacity(out.len());
        for (index, sentence) in out.split_inclusive(". ").enumerate() {
            let mut sentence = sentence.to_owned();
            if index > 0 || !sentence.is_empty() { capitalize(&mut sentence); }
            finished.push_str(&sentence);
        }
        Some((finished, verb))
    }

    /// Chooses and renders a phrase for `key`. The most specific templates whose every
    /// condition holds are tried first, rotating among equals and avoiding what was just
    /// said; a template that cannot fill its holes, or would say a sentence a third
    /// time, yields to the next.
    ///
    /// When every wording has been used up, an `essential` sentence is repeated rather
    /// than lost; anything else is left unsaid.
    pub fn realize(&mut self, key: &str, features: &Features, lead: usize, saying: Saying) -> Option<(Sentence, Vec<Cond>)> {
        let Saying { beat, evidence, storylet, essential } = saying;
        let text = self.reading.source.text;
        let key_id = text.key(key)?;
        let mut matching: Vec<(usize, u32)> = text.phrases.iter().enumerate().filter(|(_, phrase)| phrase.key == key_id && phrase.when.iter().all(|cond| self.holds(cond, features, lead))).map(|(index, phrase)| (phrase.when.len(), index as u32)).collect();
        matching.sort_by_key(|&(specificity, index)| (std::cmp::Reverse(specificity), index));
        let mut fallback: Option<(Sentence, Vec<Cond>)> = None;
        let mut at = 0;
        while at < matching.len() {
            let specificity = matching[at].0;
            let group: Vec<(u32, u16)> = matching[at..].iter().take_while(|(level, _)| *level == specificity).flat_map(|&(_, phrase)| (0..text.phrases[phrase as usize].texts.len()).map(move |variant| (phrase, variant as u16))).collect();
            at += matching[at..].iter().take_while(|(level, _)| *level == specificity).count();
            if group.is_empty() { continue; }
            let start = self.draw(group.len());
            // Two passes: fresh templates first, then the recently used ones.
            for pass in 0..2 {
                for step in 0..group.len() {
                    let (phrase, variant) = group[(start + step) % group.len()];
                    if (pass == 0) == self.recent.contains(&(phrase, variant)) { continue; }
                    let template = &text.phrases[phrase as usize].texts[usize::from(variant)];
                    let finishing = text.phrases[phrase as usize].when.contains(&Cond::Finisher(true));
                    let Some((rendered, verb)) = self.render(template, features, lead, finishing) else { continue; };
                    let sentence = Sentence { text: rendered, beat, evidence: evidence.clone(), phrase, variant, key: key_id, storylet, verb, cites: None };
                    let conds = text.phrases[phrase as usize].when.clone();
                    if self.said.get(&sentence.text).copied().unwrap_or(0) >= REPEAT_LIMIT { if fallback.is_none() { fallback = Some((sentence, conds)); } continue; }
                    return Some(self.accept(sentence, conds));
                }
            }
        }
        // Every fresh wording is used up: what must be told is repeated, the rest goes unsaid.
        fallback.filter(|_| essential).map(|(sentence, conds)| self.accept(sentence, conds))
    }

    fn accept(&mut self, sentence: Sentence, conds: Vec<Cond>) -> (Sentence, Vec<Cond>) {
        *self.said.entry(sentence.text.clone()).or_default() += 1;
        self.recent.push((sentence.phrase, sentence.variant));
        if self.recent.len() > 6 { self.recent.remove(0); }
        (sentence, conds)
    }

    /// The features of one event inside a beat, for a sentence of its own.
    fn focus(&self, beat: &Beat, index: usize) -> Features {
        let event = &self.reading.source.log.events[index];
        let mut features = beat.features.clone();
        let blow = (beat.features.actor, beat.features.target);
        match event.kind {
            EventKind::Died { actor, by } | EventKind::Downed { actor, by } => { features.actor = Some(actor); features.target = by.or(if blow.1 == Some(actor) { blow.0 } else { None }); }
            EventKind::PartSevered { actor, part, by } => { features.actor = by.or(blow.0); features.target = Some(actor); features.part = Some(part); features.part_of = Some(actor); }
            EventKind::PartConditionChanged { actor, part, to, .. } => { features.actor = Some(actor); features.target = if blow.1 == Some(actor) { blow.0 } else { None }; features.part = Some(part); features.part_of = Some(actor); features.condition = Some(to); if beat.features.part != Some(part) { features.part_holds = None; features.part_was = None; } }
            EventKind::ItemDropped { actor, .. } => { features.actor = Some(actor); features.target = if blow.1 == Some(actor) { blow.0 } else { None }; }
            EventKind::StatusApplied { actor, status, by, .. } => { features.actor = Some(actor); features.target = by.filter(|by| *by != actor); features.status = Some(status); }
            EventKind::ActionInterrupted { actor, ability, by, .. } => { features.actor = Some(actor); features.target = by; features.ability = Some(ability); }
            EventKind::Fled { actor } | EventKind::Surrendered { actor } | EventKind::Routed { actor } => { features.actor = Some(actor); features.target = None; }
            EventKind::Caught { actor, by } | EventKind::SurrenderRefused { actor, by } | EventKind::Stabilized { actor, by } => { features.actor = Some(actor); features.target = Some(by); }
            EventKind::Intercepted { protector, protected, attacker } => { features.actor = Some(protector); features.target = Some(protected); features.other = Some(attacker); }
            EventKind::MercyShown { actor, to } => { features.actor = Some(actor); features.target = Some(to); }
            _ => {}
        }
        features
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
        let must = |kind: &EventKind| matches!(kind, EventKind::WoundCreated { .. } | EventKind::PartSevered { .. } | EventKind::Died { .. } | EventKind::Downed { .. } | EventKind::Routed { .. } | EventKind::Stabilized { .. } | EventKind::BattleEnded { .. } | EventKind::Fled { .. } | EventKind::Surrendered { .. });
        let essential = beat.evidence.iter().filter_map(|id| source.log.get(*id)).any(|event| must(&event.kind));
        let Some((sentence, told)) = self.realize(beat.key, &features, beat.lead, Saying { beat: beat.id, evidence: beat.evidence.clone(), storylet: beat.storylet, essential }) else { return; };
        out.push(sentence);
        let told = |test: fn(&Cond) -> bool| told.iter().any(test);
        for &index in &beat.followups {
            let event = &source.log.events[index];
            let covered = match event.kind {
                EventKind::PartSevered { .. } => told(|cond| matches!(cond, Cond::Severed(true))),
                EventKind::Died { .. } => told(|cond| matches!(cond, Cond::Killed(true))),
                EventKind::Downed { .. } => told(|cond| matches!(cond, Cond::Finisher(true) | Cond::Killed(false))),
                EventKind::ItemDropped { .. } => told(|cond| matches!(cond, Cond::Dropped(true))),
                EventKind::StatusApplied { status, .. } => told(|cond| matches!(cond, Cond::Status(_))) && beat.features.status == Some(status),
                // A part that came off has already been said to be past using.
                EventKind::PartConditionChanged { .. } => told(|cond| matches!(cond, Cond::Condition(Condition::Crippled) | Cond::Severed(true))) || beat.features.severed,
                _ => false,
            };
            // What became of a limb or a stance hardly matters of someone the same moment killed.
            let dead = |actor: ActorId| beat.evidence.iter().filter_map(|id| source.log.get(*id)).any(|other| matches!(other.kind, EventKind::Died { actor: fallen, .. } if fallen == actor));
            let moot = !matches!(event.kind, EventKind::Died { .. } | EventKind::PartSevered { .. }) && crate::storylet::participants(source, index).on.is_some_and(dead);
            if covered || moot || source.text.weight(event.kind.index()) < floor { continue; }
            let features = self.focus(beat, index);
            if let Some((sentence, _)) = self.realize(event.kind.key(), &features, index, Saying { beat: beat.id, evidence: vec![event.id], storylet: None, essential: must(&event.kind) }) { out.push(sentence); }
        }
    }

    fn ending(&self) -> Ending {
        let source = self.reading.source;
        let results = self.results();
        if results.iter().all(|(_, result)| *result == SideResult::Stalemate) { return Ending::Stalemate; }
        let losers: Vec<ActorId> = results.iter().filter(|(_, result)| *result != SideResult::Won).flat_map(|(side, _)| self.side_members(*side)).collect();
        let died = |actor: &ActorId| source.log.events.iter().any(|event| matches!(event.kind, EventKind::Died { actor: dead, .. } if dead == *actor));
        // "Killed" is said only of a side that died to the last; survivors who ran, ran.
        if !losers.is_empty() && losers.iter().all(died) { Ending::Killed }
        else if results.iter().any(|(_, result)| *result == SideResult::Surrendered) { Ending::Yielded }
        else if results.iter().any(|(_, result)| *result == SideResult::Fled) || losers.iter().any(died) { Ending::Routed }
        else { Ending::Spared }
    }

    /// Says a run of exchanges nobody needs blow by blow.
    fn flush_run(&mut self, run: &mut Vec<u32>, out: &mut Vec<Sentence>) {
        if run.is_empty() { return; }
        // One exchange is not a run: it is told as the moment it was.
        if let [only] = run[..] {
            run.clear();
            return self.beat_sentences(&self.reading.beats[only as usize], self.reading.source.text.line_threshold, out);
        }
        let beats: Vec<&Beat> = run.iter().map(|id| &self.reading.beats[*id as usize]).collect();
        let evidence: Vec<EventId> = beats.iter().flat_map(|beat| beat.evidence.iter().copied()).collect();
        let mut features = beats[0].features.clone();
        features.count = beats.len() as u16;
        let (lead, id) = (beats[0].lead, beats[0].id);
        // Runs draw from their own half of the beat's key space.
        (self.beat, self.counter) = (id, 1 << 16);
        let essential = evidence.iter().filter_map(|id| self.reading.source.log.get(*id)).any(|event| matches!(event.kind, EventKind::WoundCreated { .. }));
        if let Some((sentence, _)) = self.realize("exchange-run", &features, lead, Saying { beat: id, evidence, storylet: None, essential }) { out.push(sentence); }
        run.clear();
    }

    pub fn narrate(&mut self, tier: Tier) -> Narration {
        let reading = self.reading;
        let text = reading.source.text;
        let mut sentences = Vec::new();
        match tier {
            Tier::Headline => {
                if let Some(beat) = reading.beats.iter().find(|beat| beat.key == "battle-ended") { self.beat_sentences(beat, i32::MAX, &mut sentences); sentences.truncate(1); }
            }
            Tier::Full => {
                let mut run: Vec<u32> = Vec::new();
                for beat in reading.order.iter().map(|id| &reading.beats[*id as usize]) {
                    if beat.significance >= text.line_threshold {
                        self.flush_run(&mut run, &mut sentences);
                        if beat.key == "battle-ended" { self.recall(beat, false, &mut sentences); }
                        self.beat_sentences(beat, text.line_threshold, &mut sentences);
                    } else if beat.key == "attack-resolved" || beat.key == "guard-resolved" {
                        // Misses and plain parries are told together when several pass in a row.
                        run.push(beat.id);
                    }
                }
                self.flush_run(&mut run, &mut sentences);
            }
            Tier::Summary => {
                let full = Narrator::new(reading, self.viewpoint).narrate(Tier::Full).sentences.len();
                // A summary is at most two fifths of the play-by-play, and never longer than its limit.
                let budget = (full * 2 / 5).clamp(1, usize::from(text.summary_limit.max(1)));
                // What no summary may leave out: every death, severing, rout and rescue.
                let grave = |beat: &Beat| beat.storylet.is_none() && beat.evidence.iter().filter_map(|id| reading.source.log.get(*id)).any(|event| matches!(event.kind, EventKind::Died { .. } | EventKind::PartSevered { .. } | EventKind::Routed { .. } | EventKind::Stabilized { .. }));
                let ending = reading.beats.iter().find(|beat| beat.key == "battle-ended").map(|beat| beat.id);
                let mut mandatory: Vec<&Beat> = reading.beats.iter().filter(|beat| grave(beat) || Some(beat.id) == ending).collect();
                let mut optional: Vec<&Beat> = reading.beats.iter().filter(|beat| beat.significance >= text.beat_threshold && !grave(beat) && Some(beat.id) != ending).collect();
                optional.sort_by_key(|beat| (std::cmp::Reverse(beat.significance), beat.id));
                mandatory.sort_by_key(|beat| (std::cmp::Reverse(beat.significance), beat.id));
                let fresh = |narrator: &Self| Narrator { recent: Vec::new(), recent_verbs: Vec::new(), said: BTreeMap::new(), beat: 0, counter: 0, ..*narrator };
                let mut keep = optional.len();
                let passed = |keep: usize| -> Vec<u32> { optional[keep..].iter().map(|beat| beat.id).collect() };
                loop {
                    let mut ids: Vec<u32> = mandatory.iter().chain(&optional[..keep]).map(|beat| beat.id).collect();
                    ids.sort();
                    let attempt = fresh(self).summary(&ids, &[], &passed(keep), keep == optional.len() && ids.len() * 2 < budget);
                    if attempt.len() <= budget || keep == 0 { sentences = attempt; break; }
                    keep -= 1;
                }
                // Too much happened to tell each grave thing on its own: the least of them are counted together.
                let mut told = mandatory.len();
                while sentences.len() > budget && told > 1 {
                    told -= 1;
                    let mut ids: Vec<u32> = mandatory[..told].iter().map(|beat| beat.id).collect();
                    ids.sort();
                    let rest: Vec<u32> = mandatory[told..].iter().map(|beat| beat.id).collect();
                    sentences = fresh(self).summary(&ids, &rest, &passed(keep), false);
                }
            }
        }
        Narration { tier, sentences }
    }

    /// Counts, in one sentence, the blows among `passed` and names whoever took most of them.
    fn meanwhile(&mut self, ending: &Beat, passed: &[u32], out: &mut Vec<Sentence>) {
        let reading = self.reading;
        let blows: Vec<&Beat> = reading.beats.iter().filter(|beat| passed.contains(&beat.id) && beat.storylet.is_none() && beat.key == "attack-resolved").collect();
        if blows.is_empty() { return; }
        let mut struck: Vec<ActorId> = blows.iter().filter_map(|blow| blow.features.target).collect();
        struck.sort();
        // Ties go to the lowest id.
        let worst = struck.chunk_by(|a, b| a == b).max_by_key(|group| (group.len(), std::cmp::Reverse(group[0]))).map(|group| group[0]);
        let features = Features { count: blows.len() as u16, target: worst, ..Features::default() };
        // Its own stretch of the ending beat's key space, clear of the toll's.
        (self.beat, self.counter) = (ending.id, 1 << 18);
        let evidence: Vec<EventId> = blows.iter().flat_map(|blow| blow.evidence.iter().copied()).collect();
        if let Some((sentence, _)) = self.realize("meanwhile", &features, ending.lead, Saying { beat: ending.id, evidence, storylet: None, essential: true }) { out.push(sentence); }
    }

    /// Counts, in one sentence, the escapes among `passed` that were run down, and names
    /// whoever tried most often: someone kept from leaving again and again is one thing to tell.
    fn held(&mut self, ending: &Beat, passed: &[u32], out: &mut Vec<Sentence>) {
        let reading = self.reading;
        let caught: Vec<&Beat> = reading.beats.iter().filter(|beat| passed.contains(&beat.id) && beat.storylet.is_none() && beat.key == "caught").collect();
        if caught.is_empty() { return; }
        let mut tried: Vec<ActorId> = caught.iter().filter_map(|beat| beat.features.actor).collect();
        tried.sort();
        // Ties go to the lowest id.
        let Some(most) = tried.chunk_by(|a, b| a == b).max_by_key(|group| (group.len(), std::cmp::Reverse(group[0]))).map(|group| group[0]) else { return; };
        let features = Features { count: caught.len() as u16, actor: Some(most), ..Features::default() };
        // Its own stretch of the ending beat's key space, clear of the toll's and the blows'.
        (self.beat, self.counter) = (ending.id, 1 << 19);
        let evidence: Vec<EventId> = caught.iter().flat_map(|beat| beat.evidence.iter().copied()).collect();
        if let Some((sentence, _)) = self.realize("held", &features, ending.lead, Saying { beat: ending.id, evidence, storylet: None, essential: true }) { out.push(sentence); }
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
        let piece = |wanted: fn(&crate::dossier::ItemCard) -> bool| entered.equipment.iter().find(|equipped| weapon_family(source.pack, equipped.equipment).is_some() && source.dossier.item(equipped.provenance).is_some_and(wanted)).map(|equipped| (equipped.equipment, equipped.provenance));
        let known = |what: History| source.dossier.person(who).is_some_and(|card| card.history.contains(&what));
        let mut tries: Vec<(&str, Features, Citation)> = Vec::new();
        if let Some(other) = beside(Relation::SavedBy) { tries.push(("recall-saved-by", Features { target: Some(other), ..about.clone() }, Citation::Relation(who, other, Relation::SavedBy))); }
        if let Some(other) = beside(Relation::Friend) { tries.push(("recall-friend", Features { target: Some(other), ..about.clone() }, Citation::Relation(who, other, Relation::Friend))); }
        if let Some((weapon, provenance)) = piece(|card| card.maker.is_some()) { tries.push(("recall-maker", Features { weapon: Some(weapon), weapon_provenance: provenance, ..about.clone() }, Citation::Maker(provenance))); }
        if let Some((weapon, provenance)) = piece(|card| !card.repairs.is_empty()) { tries.push(("recall-mender", Features { weapon: Some(weapon), weapon_provenance: provenance, ..about.clone() }, Citation::Mender(provenance))); }
        if wounds && known(History::Scarred) { tries.push(("recall-scarred", about.clone(), Citation::History(who, History::Scarred))); }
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

    /// Tells the chosen beats in order. Beats in `tolled` are not told one by one: a single
    /// sentence counts them, placed just before the ending. Blows among `passed` (weighty
    /// beats there was no room for) are likewise counted in one sentence, so a summary
    /// never pretends the moments it tells were the only ones that mattered.
    fn summary(&mut self, ids: &[u32], tolled: &[u32], passed: &[u32], with_runs: bool) -> Vec<Sentence> {
        let reading = self.reading;
        let text = reading.source.text;
        let mut sentences = Vec::new();
        let mut run: Vec<u32> = Vec::new();
        for beat in reading.order.iter().map(|id| &reading.beats[*id as usize]) {
            if ids.contains(&beat.id) {
                if with_runs && run.len() >= 2 { self.flush_run(&mut run, &mut sentences); } else { run.clear(); }
                if beat.key == "battle-ended" && !tolled.is_empty() {
                    let evidence: Vec<EventId> = reading.beats.iter().filter(|other| tolled.contains(&other.id)).flat_map(|other| other.evidence.iter().copied()).collect();
                    let features = Features { count: tolled.len() as u16, ..Features::default() };
                    (self.beat, self.counter) = (beat.id, 1 << 17);
                    if let Some((sentence, _)) = self.realize("toll", &features, beat.lead, Saying { beat: beat.id, evidence, storylet: None, essential: true }) { sentences.push(sentence); }
                }
                if beat.key == "battle-ended" { self.meanwhile(beat, passed, &mut sentences); self.held(beat, passed, &mut sentences); self.recall(beat, true, &mut sentences); }
                // Inside a summary only the gravest consequences of a beat get their own sentence.
                self.beat_sentences(beat, text.beat_threshold, &mut sentences);
            } else if beat.key == "attack-resolved" && beat.features.degree.is_some_and(|degree| degree != Degree::Miss) {
                run.push(beat.id);
            }
        }
        sentences
    }
}

impl<'a> Clone for Narrator<'_, 'a> {
    fn clone(&self) -> Self { Narrator { reading: self.reading, viewpoint: self.viewpoint, seed: self.seed, recent: self.recent.clone(), recent_verbs: self.recent_verbs.clone(), said: self.said.clone(), beat: self.beat, counter: self.counter } }
}

/// Narrates a battle at one tier from one viewpoint.
pub fn narrate(reading: &Reading<'_>, tier: Tier, viewpoint: Viewpoint) -> Narration {
    Narrator::new(reading, viewpoint).narrate(tier)
}

/// Equipment an actor's weapon family is read from, for callers building dossiers.
pub fn weapon_family(pack: &a2_battle::BattlePack, equipment: EquipmentId) -> Option<FamilyId> {
    match &pack.equipment[equipment.index()].kind { EquipKind::Weapon(weapon) => Some(weapon.family), EquipKind::Armor(_) => None }
}
