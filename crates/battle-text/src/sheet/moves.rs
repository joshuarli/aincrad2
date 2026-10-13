//! The fight as rounds of moves, one move to a line.
//!
//! A strike is told from what the log recorded of it in the instant it fell (who struck,
//! what it struck with, how it came out, what it took, what it left behind) in one fixed
//! sentence shape, so that a long fight reads down the page at a glance. What a narrator
//! tells beyond the strikes (a turn of the fight, someone's nerve, a fall) stays in the
//! narrator's words, except where a strike's line already says it.

use hashbrown::{HashMap, HashSet};
use minijinja::{context, Value};

use a2_battle::ids::*;
use a2_battle::record::{Condition, Degree, EventKind};
use a2_battle::tempo::{Deed, TideBand};

use crate::dossier::Pronouns;
use crate::explain;
use crate::mention::{self, Links, Marked, Mention, marked};
use crate::naming::{self, plain};
use crate::narrate::{Tier, narrate};
use crate::pack::TermKind;
use crate::reading::{Reading, Source, Viewpoint};
use crate::sheet_templates::Templates;

use super::{Accounts, Figures, accounts, damage_emphasis, html, only_gauges};

/// The engine counts no rounds; a log of hundreds of strikes needs a unit to be read by.
/// A round is a stretch of this many ticks, long enough for a few exchanges.
const ROUND_TICKS: u32 = 30;

pub(super) fn round_of(tick: u32) -> u32 { tick / ROUND_TICKS + 1 }

/// For each event, the strike it came of in the same instant, as an index into the log.
/// What a strike sets going later (a venom's ticks, a bleed) is not part of the strike.
fn strike_roots(source: Source<'_>) -> Vec<Option<usize>> {
    let events = &source.log.events;
    let mut roots: Vec<Option<usize>> = vec![None; events.len()];
    for (index, event) in events.iter().enumerate() {
        roots[index] = match event.kind {
            EventKind::AttackResolved { .. } => Some(index),
            _ => event.cause.and_then(|cause| source.index_of(cause)).and_then(|cause| roots[cause]).filter(|root| events[*root].tick == event.tick),
        };
    }
    roots
}

/// The statuses that began to hold on someone, as against a stack added to one they already bore.
fn beginnings(source: Source<'_>) -> HashSet<EventId> {
    let mut held: HashSet<(ActorId, StatusId)> = HashSet::new();
    let mut began = HashSet::new();
    for event in &source.log.events {
        match event.kind {
            EventKind::StatusApplied { actor, status, .. } => { if held.insert((actor, status)) { began.insert(event.id); } }
            EventKind::StatusExpired { actor, status, .. } => { held.remove(&(actor, status)); }
            _ => {}
        }
    }
    began
}

/// A strike's recorded instant: the events it caused, in log order.
struct Strike {
    /// Index of the `AttackResolved` event.
    attack: usize,
    moment: Vec<usize>,
}

/// What one move says, besides its words.
struct Told {
    said: String,
    /// Someone went down or fell in it.
    felled: bool,
}

struct Composer<'a, 'r> {
    reading: &'r Reading<'a>,
    links: &'r dyn Links,
    templates: &'r dyn Templates,
    began: &'r HashSet<EventId>,
    /// The harm already told of each person: a venom put on again after it wore off is not told again.
    harmed: std::cell::RefCell<HashSet<(ActorId, StatusId)>>,
    delivered: &'r HashMap<EventId, i32>,
    /// What strikes took, sorted, for how large a figure is among them.
    figures: &'r [i32],
    /// Fighters who struck with one technique all fight: their card names it, so their lines need not.
    one_technique: &'r HashSet<ActorId>,
}

fn said(links: &dyn Links, told: Marked) -> String {
    let (text, spans) = told.into_parts();
    mention::render(&text, &spans, links)
}

/// A part of someone's body as the telling names it.
fn part_of(source: Source<'_>, owner: ActorId, part: PartId) -> Marked {
    let Some(entrant) = source.entrant(owner) else { return "a part".into(); };
    let def = &source.pack.bodies[entrant.body.index()].parts[part.index()];
    let name = source.text.term(TermKind::Part, def.name_tag.0).map_or_else(|| plain(&def.name), |term| term.text.clone());
    Marked::mention(&name, Mention::Part { body: entrant.body, part })
}

fn article(word: &str) -> &'static str {
    if word.chars().next().is_some_and(|first| "aeiouAEIOU".contains(first)) { "an" } else { "a" }
}

/// Words joined as prose lists them: "a", "a and b", "a, b and c".
fn list(mut items: Vec<String>) -> String {
    let Some(last) = items.pop() else { return String::new(); };
    if items.is_empty() { last } else { format!("{} and {last}", items.join(", ")) }
}

fn capital(text: String) -> String {
    let mut chars = text.chars();
    match chars.next() { Some(first) => first.to_uppercase().chain(chars).collect(), None => text }
}

impl Composer<'_, '_> {
    fn source(&self) -> Source<'_> { self.reading.source }

    fn word(&self, class: &str, severity: Option<u8>, said: &str) -> String {
        self.templates.render("battle/word.html", context! {class, severity, said => html(said)})
    }

    fn pronouns(&self, actor: ActorId) -> Pronouns {
        self.source().dossier.person(actor).map_or(Pronouns::It, |card| card.pronouns)
    }

    fn name(&self, actor: ActorId) -> Marked { naming::combatant(self.source(), actor) }

    fn part(&self, owner: ActorId, part: PartId) -> Marked { part_of(self.source(), owner, part) }

    fn figure(&self, amount: i32) -> String {
        if amount == 0 { return "no damage".to_owned(); }
        let emphasis = damage_emphasis(self.figures, amount).name();
        let figure = self.templates.render("battle/figure.html", context! {amount, emphasis});
        format!("{figure} damage")
    }

    /// The vitality a strike took from its target.
    fn dealt(&self, strike: &Strike, target: ActorId) -> i32 {
        let events = &self.source().log.events;
        strike.moment.iter().filter_map(|index| match events[*index].kind {
            EventKind::DamageApplied { target: hurt, .. } if hurt == target => self.delivered.get(&events[*index].id).copied(),
            _ => None,
        }).sum()
    }

    /// One strike as a sentence or several: what was done, then only what is true of it.
    fn tell(&self, strike: &Strike) -> Told {
        let source = self.source();
        let events = &source.log.events;
        let EventKind::AttackResolved { attacker, target, ability, location, degree, .. } = events[strike.attack].kind else { unreachable!("a strike begins at an attack") };
        let mut felled = false;
        let verb = match degree {
            Degree::Miss => self.word("miss", None, "missed"),
            Degree::Graze => self.word("graze", None, "grazed"),
            _ => "hit".to_owned(),
        };
        let struck = match (degree, location) {
            (Degree::Miss, _) | (_, None) => self.name(target),
            (_, Some(part)) => marked!(self.name(target), "'s ", self.part(target, part)),
        };
        // A technique is said by the pack's own name for it, as the fighters' cards give it; a fighter who struck with
        // only one is not told by it on every line.
        let mut line = format!("{} {verb} {}", said(self.links, self.name(attacker).capitalized()), said(self.links, struck));
        if !self.one_technique.contains(&attacker) {
            let ability_name = plain(&source.pack.abilities[ability.index()].name);
            let with = marked!(article(&ability_name), " ", Marked::mention(&ability_name, Mention::Ability(ability)));
            line.push_str(&format!(" with {}", said(self.links, with)));
        }
        if degree != Degree::Miss {
            line.push_str(&format!(": {}", self.figure(self.dealt(strike, target))));
            let wounds: Vec<String> = strike.moment.iter().filter_map(|index| match events[*index].kind {
                EventKind::WoundCreated { target: hurt, kind, severity, .. } if hurt == target => {
                    let name = naming::term(source, TermKind::Wound, u16::from(kind.0), &source.pack.wounds[kind.index()].name);
                    let words = said(self.links, marked!(article(&name), " ", Marked::mention(&name, Mention::Wound(kind))));
                    Some(self.word("wound", Some(severity), &words))
                }
                _ => None,
            }).collect();
            if !wounds.is_empty() { line.push_str(&format!(", {}", list(wounds))); }
        }
        line.push('.');
        let mut sentences = vec![line];
        let mut told_parts: Vec<PartId> = Vec::new();
        let mut helped: Vec<(StatusId, Vec<ActorId>)> = Vec::new();
        let mut harmed: Vec<StatusId> = Vec::new();
        let mut elsewhere: Vec<(ActorId, StatusId)> = Vec::new();
        let target_pronouns = self.pronouns(target);
        let attacker_side = source.side(attacker);
        let mut downed = false;
        let mut ending: Vec<String> = Vec::new();
        let mut fled = false;
        for index in &strike.moment {
            let event = &events[*index];
            match event.kind {
                EventKind::Deed { kind: Deed::FirstBlood, .. } => sentences.push(self.word("mark", None, "First blood.")),
                EventKind::PartSevered { actor, part, .. } if actor == target && !told_parts.contains(&part) => {
                    told_parts.push(part);
                    sentences.push(format!("{} {}.", capital(format!("the {}", said(self.links, self.part(target, part)))), self.word("wound", Some(3), "was severed")));
                }
                EventKind::PartDestroyed { actor, part, .. } if actor == target && !told_parts.contains(&part) => {
                    told_parts.push(part);
                    sentences.push(format!("{} {}.", capital(format!("the {}", said(self.links, self.part(target, part)))), self.word("wound", Some(3), "was destroyed")));
                }
                EventKind::PartConditionChanged { actor, part, to, .. } if actor == target && matches!(to, Condition::Crippled) && !told_parts.contains(&part) => {
                    told_parts.push(part);
                    sentences.push(format!("{} was {}.", capital(format!("the {}", said(self.links, self.part(target, part)))), self.word("wound", Some(3), "crippled")));
                }
                EventKind::ItemDropped { actor, equipment, .. } => {
                    let item = naming::equipment(source, equipment, naming::provenance(source, actor, equipment));
                    sentences.push(format!("{} dropped {} {}.", capital(self.pronoun_or_name(actor, target, target_pronouns)), self.pronouns(actor).their(), said(self.links, item)));
                }
                // What going down put on someone is said by the going down.
                EventKind::StatusApplied { .. } if event.cause.is_some_and(|cause| strike.moment.iter().any(|index| events[*index].id == cause && matches!(events[*index].kind, EventKind::Downed { .. }))) => {}
                EventKind::StatusApplied { actor, status, .. } if self.began.contains(&event.id) => {
                    if actor == target { if self.harmed.borrow_mut().insert((actor, status)) { harmed.push(status); } }
                    // What a swing leaves its own striker in (off balance, flowing) is not news of the blow.
                    else if actor == attacker {}
                    else if source.side(actor).is_some() && source.side(actor) == attacker_side {
                        match helped.iter_mut().find(|(known, _)| *known == status) { Some((_, who)) => who.push(actor), None => helped.push((status, vec![actor])) }
                    } else { elsewhere.push((actor, status)); }
                }
                EventKind::Downed { actor, .. } if actor == target => {
                    downed = true;
                    felled = true;
                    let went = format!("went {}", self.word("status down", None, "down"));
                    ending.push(format!("{} {went}.", capital(self.pronoun_or_name(actor, target, target_pronouns))));
                }
                EventKind::Fled { actor } if actor == target => fled = true,
                _ => {}
            }
        }
        // A fall after a going-down is the narrator's to tell: it came later and by another way.
        if !downed {
            for index in &strike.moment {
                if let EventKind::Died { actor, .. } = events[*index].kind {
                    felled = true;
                    let name = said(self.links, self.name(actor).capitalized());
                    ending.push(format!("{name} {}.", self.word("kill", None, "fell")));
                }
            }
        }
        // A creature that fell in the blow did not also break and run.
        if fled && !felled { ending.push(format!("{} broke and fled.", capital(self.pronoun_or_name(target, target, target_pronouns)))); }
        if !harmed.is_empty() {
            let subject = capital(self.pronoun_or_name(target, target, target_pronouns));
            let were = if target_pronouns == Pronouns::They { "were" } else { "was" };
            let words: Vec<String> = harmed.into_iter().map(|status| {
                let name = naming::term(source, TermKind::Status, status.0, &source.pack.statuses[status.index()].name);
                self.word("status down", None, &said(self.links, Marked::mention(&name, Mention::Status(status))))
            }).collect();
            sentences.push(format!("{subject} {were} left {}.", list(words)));
        }
        for (status, who) in helped {
            let name = naming::term(source, TermKind::Status, status.0, &source.pack.statuses[status.index()].name);
            let names: Vec<String> = who.iter().map(|actor| said(self.links, self.name(*actor))).collect();
            let were = if names.len() > 1 { "were" } else { "was" };
            let word = self.word("status up", None, &said(self.links, Marked::mention(&name, Mention::Status(status))));
            sentences.push(format!("{} {were} {word}.", capital(list(names))));
        }
        for (actor, status) in elsewhere {
            let name = naming::term(source, TermKind::Status, status.0, &source.pack.statuses[status.index()].name);
            let word = self.word("status down", None, &said(self.links, Marked::mention(&name, Mention::Status(status))));
            sentences.push(format!("{} was left {word}.", said(self.links, self.name(actor).capitalized())));
        }
        sentences.extend(ending);
        Told { said: sentences.join(" "), felled }
    }

    /// Whoever it was done to, by the pronoun the sentence before it leaves clear, else by name.
    fn pronoun_or_name(&self, actor: ActorId, target: ActorId, pronouns: Pronouns) -> String {
        if actor == target { pronouns.they().to_owned() } else { said(self.links, self.name(actor)) }
    }

    /// The working of one strike, as labelled rows.
    fn working(&self, strike: &Strike, calc_links: &dyn Links) -> Vec<Value> {
        let source = self.source();
        let lines = explain::explain(source, source.log.events[strike.attack].id);
        let mut stats = 0;
        let mut rows: Vec<Value> = Vec::new();
        // Lasting effects come as several lines of one kind: one row says them all.
        let mut lasting: Vec<String> = Vec::new();
        for line in lines.iter().filter(|line| line.stage != "event") {
            let label = match line.stage {
                "stat" => { stats += 1; match stats { 1 => "Attack", 2 => "Defense", _ => "Stat" } }
                "margin" => "Margin",
                "location" => "Where it landed",
                "guard" => "Guard",
                "armor" => "Armor",
                "barrier" => "Barrier",
                "damage" => "Damage",
                "wound" => "Wound",
                "threshold" => "Threshold",
                "capacity" => { lasting.push(tidied(line).html(calc_links)); continue; }
                _ => continue,
            };
            // The label names a notion of the rules where it stands for one, so it opens its explanation.
            let label = explain::stage_concept(line.stage).map_or_else(|| super::escape(label), |concept| calc_links.link(Mention::Concept(concept), label));
            rows.push(context! {label => html(label), said => html(tidied(line).html(calc_links))});
        }
        if !lasting.is_empty() { rows.push(context! {label => "Lasting effect", said => html(lasting.join(" · "))}); }
        // What the deeds of the moment did to nerve: who moved by how much, for each deed.
        if let Some(trace) = source.trace {
            let mut deeds: Vec<(&'static str, Vec<String>)> = Vec::new();
            for index in &strike.moment {
                for detail in trace.for_event(source.log.events[*index].id) {
                    let a2_battle::record::Detail::Nerve { actor, deed, delta, .. } = detail else { continue; };
                    let word = explain::deed_word(*deed, true);
                    let who = format!("{} {delta:+}", said(calc_links, naming::combatant(source, *actor)));
                    match deeds.iter_mut().find(|(known, _)| *known == word) { Some((_, moved)) => moved.push(who), None => deeds.push((word, vec![who])) }
                }
            }
            if !deeds.is_empty() {
                let said = deeds.into_iter().map(|(word, moved)| format!("{word}: {}", moved.join(", "))).collect::<Vec<_>>().join(" · ");
                rows.push(context! {label => "Nerve", said => html(said)});
            }
        }
        // What it did to anyone's gauges, said once for each of them.
        let events = &source.log.events;
        let vitality = source.pack.core.vitality;
        let mut moved: Vec<(ActorId, Vec<(GaugeId, i32)>)> = Vec::new();
        for index in &strike.moment {
            let EventKind::GaugeChanged { actor, gauge, from, to } = events[*index].kind else { continue; };
            if gauge == vitality || Some(gauge) == source.pack.core.morale { continue; }
            let who = match moved.iter().position(|(known, _)| *known == actor) { Some(at) => at, None => { moved.push((actor, Vec::new())); moved.len() - 1 } };
            match moved[who].1.iter_mut().find(|(known, _)| *known == gauge) { Some(net) => net.1 += to - from, None => moved[who].1.push((gauge, to - from)) }
        }
        let effects: Vec<String> = moved.into_iter().filter_map(|(actor, changes)| {
            let changes: Vec<String> = changes.into_iter().filter(|(_, change)| *change != 0).map(|(gauge, change)| {
                let name = naming::term(source, TermKind::Gauge, u16::from(gauge.0), &source.pack.gauges[gauge.index()].name);
                format!("{} {change:+}", calc_links.link(Mention::Gauge(gauge), &name))
            }).collect();
            (!changes.is_empty()).then(|| format!("{}: {}", said(calc_links, naming::combatant(source, actor)), changes.join(", ")))
        }).collect();
        if !effects.is_empty() { rows.push(context! {label => "Effects", said => html(effects.join(" · "))}); }
        rows
    }
}

/// Takes `cut` out of a line's text, keeping every mention on its words; nothing is done where a
/// mention lies inside the cut.
fn remove(line: &mut explain::Line, at: usize, end: usize) {
    if line.spans.iter().any(|span| span.range.start < end && span.range.end > at) { return; }
    line.text.replace_range(at..end, "");
    for span in &mut line.spans {
        if span.range.start >= end { span.range = span.range.start - (end - at)..span.range.end - (end - at); }
    }
}

/// A calculation's line without what is only for whoever replays the fight: the random stream a
/// perturbation was drawn from, and the empty list of what made up a stat.
fn tidied(line: &explain::Line) -> explain::Line {
    let mut line = line.clone();
    if let Some(at) = line.text.find(" ()") { remove(&mut line, at, at + 3); }
    if let Some(at) = line.text.find(" [stream ") && let Some(close) = line.text[at..].find(']') { remove(&mut line, at, at + close + 1); }
    line
}

/// One move as the fight's overview draws it, numbered as the log numbers its lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoveMark {
    pub number: u32,
    pub round: u32,
    /// The party struck it (the side the fight is told from), and not its opponents.
    pub party: bool,
    /// What the blow took from its target; nothing for a miss.
    pub damage: i32,
    pub missed: bool,
    /// Someone went down or fell in it.
    pub fell: bool,
}

/// Which side had the tide, and how far: `strength` is 0 for even, 1 for pressing, 2 for surging.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tide {
    pub party: bool,
    pub strength: u8,
}

/// The fight in one view: each move, and who held the tide after it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Overview {
    pub moves: Vec<MoveMark>,
    /// The tide after each move, in the order of `moves`.
    pub tide: Vec<Tide>,
    /// What the party fought, said in the plural as the telling says it, when every opponent is of one kind.
    pub foes: Option<String>,
}

/// The injuries a fighter went into the fight with, for the page that gives each fighter a card.
pub struct Carried {
    pub actor: ActorId,
    pub count: usize,
    /// The count as the telling says it ("nine").
    pub count_word: String,
    /// The first parts by name, then how many more: "the right leg, the torso, the left leg and six more".
    pub said: String,
}

/// A number said as the telling says it: in words up to twelve.
pub fn count_word(count: usize) -> String {
    crate::narrate::NUMBERS.get(count).map_or_else(|| count.to_string(), |word| (*word).to_owned())
}

/// What each fighter who went in hurt carried: the parts already injured, in the order the fight recorded them,
/// so the card can say it once and the log need not open on it.
pub(super) fn carried(reading: &Reading<'_>, links: &dyn Links) -> Vec<Carried> {
    let source = reading.source;
    let mut held: Vec<(ActorId, Vec<PartId>)> = Vec::new();
    for event in &source.log.events {
        let EventKind::EnteredHurt { actor, part, .. } = event.kind else { continue; };
        match held.iter_mut().find(|(known, _)| *known == actor) {
            Some((_, parts)) => if !parts.contains(&part) { parts.push(part); },
            None => held.push((actor, vec![part])),
        }
    }
    // A long list of old hurts is counted past the third: the card says there are many, not which each is.
    const LISTED: usize = 3;
    held.into_iter().map(|(actor, parts)| {
        let named: Vec<String> = parts.iter().take(LISTED).map(|part| said(links, marked!("the ", part_of(source, actor, *part)))).collect();
        let rest = parts.len().saturating_sub(LISTED);
        let said = if rest == 0 { list(named) } else { format!("{} and {} more", named.join(", "), count_word(rest)) };
        Carried { actor, count: parts.len(), count_word: count_word(parts.len()), said }
    }).collect()
}

/// A fight told as rounds of moves, and the same moves drawn as a whole.
pub struct Telling {
    pub rounds: String,
    pub overview: Overview,
}

/// The rounds of a fight, each of its moves one line.
pub(super) fn rounds(reading: &Reading<'_>, viewpoint: Viewpoint, links: &dyn Links, calc_links: &dyn Links, templates: &dyn Templates) -> Telling {
    let source = reading.source;
    let full = narrate(reading, Tier::Full, viewpoint);
    let opened = source.opening();
    let accounts: Accounts = accounts(reading, &full, &opened, viewpoint);
    let roots = strike_roots(source);
    let began = beginnings(source);
    let events = &source.log.events;
    // The strikes the narration covers, a sentence at a time, then any it left out.
    let mut strikes: HashMap<usize, Strike> = HashMap::new();
    for (index, root) in roots.iter().enumerate() {
        let Some(root) = root else { continue; };
        strikes.entry(*root).or_insert_with(|| Strike { attack: *root, moment: Vec::new() }).moment.push(index);
    }
    // What a strike's line tells, so a narrator's sentence that only repeats it is left out.
    let mut told = vec![false; events.len()];
    for strike in strikes.values() { for index in &strike.moment { told[*index] = true; } }
    let mut sums: Vec<i32> = strikes.values().map(|strike| strike.moment.iter().filter_map(|index| match events[*index].kind {
        EventKind::DamageApplied { .. } => accounts.delivered.get(&events[*index].id).copied(),
        _ => None,
    }).sum::<i32>()).filter(|sum| *sum > 0).collect();
    sums.sort_unstable();
    // The techniques each fighter struck with over the whole fight.
    let mut struck_with: HashMap<ActorId, HashSet<AbilityId>> = HashMap::new();
    for event in events.iter() {
        if let EventKind::AttackResolved { attacker, ability, .. } = event.kind { struck_with.entry(attacker).or_default().insert(ability); }
    }
    let one_technique: HashSet<ActorId> = struck_with.into_iter().filter(|(_, techniques)| techniques.len() == 1).map(|(actor, _)| actor).collect();
    let composer = Composer { reading, links, templates, began: &began, harmed: Default::default(), delivered: &accounts.delivered, figures: &sums, one_technique: &one_technique };

    enum Item<'a> { Move { strike: &'a Strike, told: Told }, Beat { html: String } }
    // (round of the line, the line's place in the log, what it is)
    let mut items: Vec<(u32, usize, Item<'_>)> = Vec::new();
    let mut covered: HashSet<usize> = HashSet::new();
    let in_round = round_of;
    // The first moments of a fight are the lede's: who saw whom first and who moved first.
    let frame = |lead: Option<usize>| lead.is_some_and(|lead| matches!(events[lead].kind, EventKind::BattleStarted | EventKind::BattleEnded { .. } | EventKind::Opening { .. } | EventKind::FirstMove { .. }));
    // What the frame covers (who saw whom first): an interpretation of it is the lede's too.
    let mut said_plain: HashSet<usize> = HashSet::new();
    for sentence in full.sentences.iter().filter(|sentence| sentence.storylet.is_none() && !only_gauges(source, sentence)) {
        let lead = sentence.evidence.first().and_then(|id| source.index_of(*id));
        let has_attack = sentence.evidence.iter().filter_map(|id| source.index_of(*id)).any(|index| matches!(events[index].kind, EventKind::AttackResolved { .. }));
        // Only the frame's own events are covered: a plain beat is not a reason to drop what the lord's coming means.
        if has_attack || !frame(lead) { continue; }
        said_plain.extend(sentence.evidence.iter().filter_map(|id| source.index_of(*id)));
    }
    for sentence in &full.sentences {
        if only_gauges(source, sentence) { continue; }
        let lead = sentence.evidence.first().and_then(|id| source.index_of(*id));
        let beat = &reading.beats[sentence.beat as usize];
        let attacks: Vec<usize> = if sentence.storylet.is_none() { sentence.evidence.iter().filter_map(|id| source.index_of(*id)).filter(|index| matches!(events[*index].kind, EventKind::AttackResolved { .. })).collect() } else { Vec::new() };
        if !attacks.is_empty() {
            for attack in attacks {
                if !covered.insert(attack) { continue; }
                let strike = &strikes[&attack];
                items.push((in_round(events[attack].tick), attack, Item::Move { strike, told: composer.tell(strike) }));
            }
            continue;
        }
        // What someone carried into the fight is the fighter's card's to say, not a line of the log.
        if lead.is_some_and(|lead| matches!(events[lead].kind, EventKind::EnteredHurt { .. })) { continue; }
        // The frame of the fight is the lede's; a sentence about what a strike's line already said is an echo.
        let carries_fall = sentence.evidence.iter().filter_map(|id| source.index_of(*id)).any(|index| matches!(events[index].kind, EventKind::Died { .. } | EventKind::Downed { .. }));
        let echo = if sentence.storylet.is_none() {
            frame(lead) || lead.is_some_and(|lead| told[lead])
        } else {
            // An interpretation keeps what it alone says: who struck the last blow. The rest repeats a line.
            !carries_fall && sentence.evidence.iter().filter_map(|id| source.index_of(*id)).any(|index| told[index] || said_plain.contains(&index))
        };
        if echo { continue; }
        // A fall is told as the strikes tell one, in the one word, whatever phrase the narrator found for it.
        if sentence.storylet.is_none() && let Some(EventKind::Died { actor, .. }) = lead.map(|lead| events[lead].kind) {
            let name = said(links, composer.name(actor).capitalized());
            items.push((in_round(beat.span.0), lead.unwrap_or(beat.root), Item::Beat { html: format!("{name} {}.", composer.word("kill", None, "fell")) }));
            continue;
        }
        let text = sentence.html(&Figures { links, amounts: &composer.figures_for_prose(&accounts), counted: false, templates });
        items.push((in_round(beat.span.0), lead.unwrap_or(beat.root), Item::Beat { html: text }));
    }
    // A strike the narration folded into a summary still has its line, where it fell.
    let mut left_out: Vec<usize> = strikes.keys().copied().filter(|attack| !covered.contains(attack)).collect();
    left_out.sort_unstable();
    for attack in left_out {
        let strike = &strikes[&attack];
        let at = items.iter().position(|(_, place, _)| *place > attack).unwrap_or(items.len());
        items.insert(at, (in_round(events[attack].tick), attack, Item::Move { strike, told: composer.tell(strike) }));
    }
    // The calculation of the blow that brought the last one down is the one left open.
    let felling = items.iter().rposition(|(_, _, item)| matches!(item, Item::Move { told, .. } if told.felled));
    let party = source.setup.combatants.first().map(|combatant| combatant.side);
    let tides = crate::tempo::tides_before(source);
    let mut number = 0;
    let mut marks: Vec<MoveMark> = Vec::new();
    let mut tide: Vec<Tide> = Vec::new();
    let mut sections: Vec<(String, Vec<Value>)> = Vec::new();
    let mut round = 0;
    let mut begun = false;
    for (position, (at, _, item)) in items.iter().enumerate() {
        // A line never goes back to an earlier round; what comes before the first strike is the opening.
        round = round.max(*at);
        let line = match item {
            Item::Beat { html: said } => context! {number => Value::from(()), said => html(said.clone()), side => Value::from(()), last => false, blows => Vec::<Value>::new(), open => false},
            Item::Move { strike, told } => {
                number += 1;
                let EventKind::AttackResolved { attacker, target, degree, .. } = events[strike.attack].kind else { unreachable!("a strike begins at an attack") };
                let ours = source.side(attacker) == party;
                let missed = degree == Degree::Miss;
                marks.push(MoveMark { number, round, party: ours, damage: if missed { 0 } else { composer.dealt(strike, target) }, missed, fell: told.felled });
                // The tide a move leaves is the one the next move finds: what its aftermath changed counts to it.
                let next = items[position + 1..].iter().find_map(|(_, _, item)| match item { Item::Move { strike, .. } => Some(strike.attack), Item::Beat { .. } => None });
                let held = tides[next.unwrap_or(events.len()).min(events.len())];
                let band = TideBand::read(held.abs(), &source.pack.rules);
                tide.push(Tide { party: (held > 0) == party.is_none_or(|side| side.index() == 0), strength: match band { TideBand::Even => 0, TideBand::Pressing => 1, _ => 2 } });
                let blows: Vec<Value> = if source.trace.is_some() { vec![context! {rows => composer.working(strike, calc_links)}] } else { Vec::new() };
                context! {number, said => html(told.said.clone()), side => if ours { "us" } else { "them" }, last => felling == Some(position), blows, open => felling == Some(position)}
            }
        };
        if matches!(item, Item::Move { .. }) { begun = true; }
        let title = if begun { format!("Round {round}") } else { "Opening".to_owned() };
        match sections.last_mut() {
            Some((last, lines)) if *last == title => lines.push(line),
            _ => sections.push((title, vec![line])),
        }
    }
    let rounds: Vec<Value> = sections.into_iter().map(|(title, lines)| context! {title, lines}).collect();
    let rounds = templates.render("battle/rounds.html", context! {rounds});
    Telling { rounds, overview: Overview { moves: marks, tide, foes: foes(source, party) } }
}

/// What the party met, in the plural, when every opponent is of one kind and has no name of its own.
fn foes(source: Source<'_>, party: Option<SideId>) -> Option<String> {
    let mut kinds = source.setup.combatants.iter().filter(|combatant| Some(combatant.side) != party).map(|combatant| (combatant.species, naming::named(source, combatant.id)));
    let (species, named) = kinds.next()?;
    (!named && kinds.all(|(other, named)| other == species && !named)).then(|| naming::species_term(source, species, true).to_lowercase())
}

impl Composer<'_, '_> {
    /// The sizes narrated figures are weighed against: the same fight-wide spread the strikes' own figures use.
    fn figures_for_prose(&self, accounts: &Accounts) -> Vec<i32> {
        if self.figures.is_empty() { accounts.damage_values.clone() } else { self.figures.to_vec() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mention::Span;

    #[test]
    fn a_working_line_loses_the_replay_noise_and_keeps_every_mention_on_its_words() {
        let text = "the wolf's accuracy = 107 () and a margin [stream 2/actor 4/counter 9] of 25";
        let at = text.find("wolf").unwrap();
        let margin = text.find("margin").unwrap();
        let line = explain::Line {
            event: EventId(1), stage: "stat", text: text.to_owned(),
            spans: vec![
                Span { range: at..at + 4, mention: Mention::Combatant(ActorId(0)) },
                Span { range: margin..margin + 6, mention: Mention::Concept(crate::mention::Concept::Margin) },
            ],
        };
        let tidy = tidied(&line);
        assert_eq!(tidy.text, "the wolf's accuracy = 107 and a margin of 25");
        let words: Vec<&str> = tidy.spans.iter().map(|span| &tidy.text[span.range.clone()]).collect();
        assert_eq!(words, ["wolf", "margin"]);
    }

    #[test]
    fn rounds_count_from_one_and_hold_a_stretch_of_ticks() {
        assert_eq!((round_of(0), round_of(ROUND_TICKS - 1), round_of(ROUND_TICKS)), (1, 1, 2));
    }
}
