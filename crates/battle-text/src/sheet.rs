//! The battle sheet: a fight rendered as an HTML fragment (the body of a sheet) in the report's
//! own class vocabulary. Every string from the dossier or the pack is escaped, and the
//! calculation view is the recorded Trace, never a recomputation. Whatever the telling
//! names, in the prose and in the calculations alike, is rendered by the caller's
//! [`Links`], so a page can make each mention a link without this crate knowing the world.
//! The sheet's own labels for the rules' notions (a stage of the calculation, how a blow
//! came out) go through the same resolver, so a page can explain them too.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use a2_battle::ids::*;
use a2_battle::record::{Degree, EventKind};

use crate::dossier::Pronouns;
use crate::explain::{self, Line};
use crate::mention::{self, Concept, Links, Mention};
use crate::naming;
use crate::narrate::{Narration, Sentence, Tier, narrate};
use crate::pack::TermKind;
use crate::reading::{self, Reading, Source, Viewpoint};

pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c { '&' => out.push_str("&amp;"), '<' => out.push_str("&lt;"), '>' => out.push_str("&gt;"), '"' => out.push_str("&quot;"), '\'' => out.push_str("&#39;"), other => out.push(other) }
    }
    out
}

/// One of the sheet's own words for a notion of the rules.
fn word(links: &dyn Links, concept: Concept, label: &str) -> String { links.link(Mention::Concept(concept), label) }

fn calc(lines: &[Line], source: Source<'_>, delivered: &BTreeMap<EventId, i32>, damage_values: &[i32], healing_values: &[i32], links: &dyn Links) -> String {
    let mut out = String::from("<div class=\"calc\"><ol>");
    for line in lines.iter().filter(|line| line.stage != "event") {
        let label = explain::stage_concept(line.stage).map_or_else(|| escape(line.stage), |concept| word(links, concept, line.stage));
        write!(out, "<li data-event=\"{}\"><span class=\"stage\" data-stage=\"{}\">{label}</span> {}</li>", line.event.0, line.stage, calc_line(line, source, delivered, damage_values, healing_values, links)).expect("string write");
    }
    out.push_str("</ol><ul class=\"caused\">");
    for line in lines.iter().filter(|line| line.stage == "event") {
        write!(out, "<li data-event=\"{}\">{}</li>", line.event.0, calc_line(line, source, delivered, damage_values, healing_values, links)).expect("string write");
    }
    out.push_str("</ul></div>");
    out
}

/// Calculation traces carry the actual vitality loss and recovery too, so they use the same
/// colors and fight-relative emphasis as the telling and tally.
fn calc_line(line: &Line, source: Source<'_>, delivered: &BTreeMap<EventId, i32>, damage_values: &[i32], healing_values: &[i32], links: &dyn Links) -> String {
    let mut html = line.html(links);
    match source.log.get(line.event).map(|event| event.kind) {
        Some(EventKind::DamageApplied { .. }) => {
            let amount = delivered.get(&line.event).copied().unwrap_or(0);
            if amount > 0 {
                let needle = format!("−{amount}");
                if let Some(at) = html.rfind(&needle) {
                    let tier = damage_emphasis(damage_values, amount).name();
                    html.replace_range(at..at + needle.len(), &format!("<span class=\"damage-value\" data-emphasis=\"{tier}\">{needle}</span>"));
                }
            }
        }
        Some(EventKind::GaugeChanged { gauge, from, to, .. }) if gauge == source.pack.core.vitality && to > from => {
            let amount = to - from;
            let tier = damage_emphasis(healing_values, amount).name();
            write!(html, " <span class=\"healing-value\" data-healing=\"{amount}\" data-emphasis=\"{tier}\">+{amount} recovered</span>").expect("string write");
        }
        _ => {}
    }
    html
}

/// The terms of the rules a sentence tells of without a word that names them: the
/// techniques used, the statuses that took hold and the wounds left in the events it
/// accounts for, in the order they happened. A sentence that counts a whole run of
/// exchanges would name everything in it, so only the first few are given. A status the
/// sentence's outcome already names is not named twice.
fn unnamed(reading: &Reading<'_>, sentence: &Sentence, shown: &[StatusId]) -> Vec<Mention> {
    const MOST: usize = 4;
    let mut found: Vec<Mention> = Vec::new();
    for event in sentence.evidence.iter().filter_map(|id| reading.source.log.get(*id)) {
        let mention = match event.kind {
            EventKind::AttackResolved { ability, .. } | EventKind::ActionInterrupted { ability, .. } | EventKind::Reacted { ability, .. } => Mention::Ability(ability),
            EventKind::StatusApplied { status, .. } if !shown.contains(&status) => Mention::Status(status),
            EventKind::WoundCreated { kind, .. } => Mention::Wound(kind),
            _ => continue,
        };
        if found.len() < MOST && !found.contains(&mention) && !sentence.spans.iter().any(|span| span.mention == mention) { found.push(mention); }
    }
    found
}

/// What the events a sentence accounts for did: the vitality they delivered, by the damage
/// channel that carried it, and the statuses they laid on someone for the first time.
#[derive(Default)]
struct Dealt {
    damage: Vec<(ChannelId, i32)>,
    statuses: Vec<Put>,
    /// Whoever the sentence's one blow was against, when it accounts for exactly one.
    blow: Option<ActorId>,
    /// Whoever the sentence tells one landed blow against, when it tells exactly that and
    /// nothing else: no miss, no fall, no part lost, no one else harmed.
    struck: Option<ActorId>,
    emphasis:DamageEmphasis,
}

#[derive(Clone,Copy,Default,PartialEq,Eq,Debug)]
enum DamageEmphasis {
    #[default]
    Usual,
    High,
    Extreme,
}

impl DamageEmphasis {
    fn name(self)->&'static str {match self {Self::Usual=>"usual",Self::High=>"high",Self::Extreme=>"extreme"}}
}

fn damage_emphasis(sorted:&[i32],amount:i32)->DamageEmphasis {
    if sorted.is_empty()||amount<=sorted[(sorted.len()-1)/2] {return DamageEmphasis::Usual;}
    if sorted.len()>=5&&amount>=sorted[sorted.len()-sorted.len()/10-1] {DamageEmphasis::Extreme} else {DamageEmphasis::High}
}

/// A status laid on someone, and by whom when the log says.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Put {
    bearer: ActorId,
    status: StatusId,
    by: Option<ActorId>,
}

impl Dealt {
    fn total(&self) -> i32 { self.damage.iter().map(|(_, amount)| amount).sum() }
}

/// The vitality each damage event took, as the summary of a fight counts it: a blow that
/// asked for more than its target had left counts for what was left, and an announced
/// change of vitality moves what is left.
fn vitality_delivered(source: Source<'_>) -> BTreeMap<EventId, i32> {
    let vitality = source.pack.core.vitality;
    let mut left: BTreeMap<ActorId, i32> = source.opening().state().actors.iter().map(|fighter| (fighter.id, fighter.gauges[vitality.index()].cur)).collect();
    let mut delivered = BTreeMap::new();
    for event in &source.log.events {
        match event.kind {
            EventKind::DamageApplied { target, vitality: asked, .. } => {
                let remaining = left.entry(target).or_default();
                let took = asked.clamp(0, *remaining);
                *remaining -= took;
                delivered.insert(event.id, took);
            }
            EventKind::GaugeChanged { actor, gauge, to, .. } if gauge == vitality => { left.insert(actor, to); }
            _ => {}
        }
    }
    delivered
}

/// What a telling's sentences dealt, one entry each, and the damage that fell after each one
/// that no sentence accounts for.
struct Accounts {
    dealt: Vec<Dealt>,
    between: Vec<Vec<Between>>,
    delivered: BTreeMap<EventId, i32>,
    damage_values: Vec<i32>,
    healing_values: Vec<i32>,
}

/// Damage a telling does not say, to one combatant in one channel.
#[derive(Clone, Copy)]
struct Between {
    target: ActorId,
    channel: ChannelId,
    amount: i32,
    emphasis:DamageEmphasis,
}

/// What each sentence of a telling dealt, from the events it covers and no others: an
/// event is counted by the first sentence that covers it, except that a sentence which
/// covers one event and nothing else owns it over the longer sentence it also belongs
/// to. Interpretations of several moments account for nothing of their own.
fn dealt(reading: &Reading<'_>, narration: &Narration) -> Accounts {
    let source = reading.source;
    let (delivered, renewed) = (vitality_delivered(source), reading::renewals(source));
    let alone: BTreeSet<EventId> = narration.sentences.iter().filter(|sentence| sentence.storylet.is_none() && sentence.evidence.len() == 1).map(|sentence| sentence.evidence[0]).collect();
    let mut claimed = BTreeSet::new();
    let mut dealt: Vec<Dealt> = narration.sentences.iter().map(|sentence| {
        let mut dealt = Dealt::default();
        if sentence.storylet.is_some() { return dealt; }
        let sole = sentence.evidence.len() == 1;
        let mine: Vec<_> = sentence.evidence.iter().filter(|id| (sole || !alone.contains(id)) && claimed.insert(**id)).filter_map(|id| source.log.get(*id)).collect();
        for event in &mine {
            match event.kind {
                EventKind::DamageApplied { channel, .. } => {
                    let amount = delivered[&event.id];
                    match dealt.damage.iter_mut().find(|(known, _)| *known == channel) { Some(entry) => entry.1 += amount, None => dealt.damage.push((channel, amount)) }
                }
                // Someone going down is told as the fall it is, not as a state a blow left them in.
                EventKind::StatusApplied { status, .. } if Some(status) == source.pack.core.downed => {}
                EventKind::StatusApplied { actor, status, by, .. } if !source.index_of(event.id).is_some_and(|at| renewed[at]) && !dealt.statuses.iter().any(|put| (put.bearer, put.status) == (actor, status)) => dealt.statuses.push(Put { bearer: actor, status, by }),
                _ => {}
            }
        }
        let blows: Vec<_> = mine.iter().filter_map(|event| match event.kind { EventKind::AttackResolved { target, degree, .. } => Some((target, degree)), _ => None }).collect();
        let ends = mine.iter().any(|event| matches!(event.kind, EventKind::Died { .. } | EventKind::Downed { .. } | EventKind::PartSevered { .. } | EventKind::ItemDropped { .. })
            || matches!(event.kind, EventKind::StatusApplied { status, .. } if Some(status) == source.pack.core.downed));
        if let [(target, degree)] = blows[..] {
            dealt.blow = Some(target);
            if degree != Degree::Miss && !ends
                && mine.iter().all(|event| !matches!(event.kind, EventKind::DamageApplied { target: harmed, .. } if harmed != target))
                && dealt.statuses.iter().all(|put| put.bearer == target) { dealt.struck = Some(target); }
        }
        dealt
    }).collect();
    // Damage no sentence accounts for (a venom ticking, a bleed) is said between the blows it fell among.
    let mut between: Vec<Vec<Between>> = (0..narration.sentences.len()).map(|_| Vec::new()).collect();
    for event in &source.log.events {
        let EventKind::DamageApplied { target, channel, .. } = event.kind else { continue; };
        let amount = delivered[&event.id];
        if amount == 0 || claimed.contains(&event.id) || between.is_empty() { continue; }
        let after = narration.sentences.iter().rposition(|sentence| reading.beats[sentence.beat as usize].span.1 <= event.tick).unwrap_or(0);
        match between[after].iter_mut().find(|known| (known.target, known.channel) == (target, channel)) { Some(entry) => entry.amount += amount, None => between[after].push(Between { target, channel, amount, emphasis:DamageEmphasis::Usual }) }
    }
    let mut amounts:Vec<i32>=dealt.iter().map(Dealt::total).chain(between.iter().flatten().map(|entry|entry.amount)).filter(|amount|*amount>0).collect();
    amounts.sort_unstable();
    for entry in &mut dealt {entry.emphasis=damage_emphasis(&amounts,entry.total());}
    for entry in between.iter_mut().flatten() {entry.emphasis=damage_emphasis(&amounts,entry.amount);}
    let mut healing_values: Vec<i32> = source.log.events.iter().filter_map(|event| match event.kind {
        EventKind::GaugeChanged { gauge, from, to, .. } if gauge == source.pack.core.vitality && to > from => Some(to - from),
        _ => None,
    }).collect();
    healing_values.sort_unstable();
    Accounts { dealt, between, delivered, damage_values: amounts, healing_values }
}

/// What a telling does not say of the damage that fell between its sentences.
fn between_blows(source: Source<'_>, unsaid: &Between, links: &dyn Links) -> String {
    let Between { target, channel, amount, emphasis } = *unsaid;
    let channel = links.link(Mention::Channel(channel), &naming::term(source, TermKind::Channel, u16::from(channel.0), &source.pack.channels[channel.index()].name));
    format!("<li><div class=\"beat\" data-kind=\"between\"><span class=\"line\">{} took <span class=\"outcome between\" data-damage=\"{amount}\"><span class=\"damage-value\" data-emphasis=\"{}\">{amount}</span> {channel}</span> damage between blows.</span></div></li>", name_of(source, target, links),emphasis.name())
}

/// The words for a status in a sentence, and whether they are the pack's own telling of
/// the state someone is in ("off balance", "tangled in a net"), which read after "leaving
/// them"; a status with no authored telling is only called by its name.
fn status_words(source: Source<'_>, status: StatusId) -> (String, bool) {
    let told = source.text.term(TermKind::Status, status.0).is_some();
    (naming::term(source, TermKind::Status, status.0, &source.pack.statuses[status.index()].name), told)
}

/// "6 slash" or "6 slash and 2 fire", each channel a mention of itself.
fn damage_words(source: Source<'_>, dealt: &Dealt, links: &dyn Links) -> String {
    let parts: Vec<String> = dealt.damage.iter().filter(|(_, amount)| *amount > 0).map(|(channel, amount)| {
        format!("<span class=\"damage-value\" data-emphasis=\"{}\">{amount}</span> {}",dealt.emphasis.name(),links.link(Mention::Channel(*channel), &naming::term(source, TermKind::Channel, u16::from(channel.0), &source.pack.channels[channel.index()].name)))
    }).collect();
    parts.join(" and ")
}

/// A combatant as the narration names them, as markup.
fn name_of(source: Source<'_>, actor: ActorId, links: &dyn Links) -> String {
    let (text, spans) = naming::combatant(source, actor).into_parts();
    mention::render(&text, &spans, links)
}

/// The sentence with its outcome. Where it tells one landed blow and ends on whatever was
/// struck, the blow's damage and what it left its target in continue the sentence ("...
/// clouted the Kobold Lord's left arm for 6 blunt damage, leaving it off balance."); any
/// other sentence, which may be a miss, a fall or a run of exchanges, stays as the
/// narrator wrote it and its outcome follows as a muted tally, naming whoever bore a
/// status when the blow was against someone else, and whoever laid it when the sentence
/// does not. Returns the markup and the statuses it has told.
fn told(reading: &Reading<'_>, sentence: &Sentence, dealt: &Dealt, links: &dyn Links) -> (String, Vec<StatusId>) {
    let source = reading.source;
    let named = |actor: ActorId| sentence.spans.iter().any(|span| span.mention == Mention::Combatant(actor));
    let puts: Vec<&Put> = dealt.statuses.iter().filter(|put| !sentence.spans.iter().any(|span| span.mention == Mention::Status(put.status))).collect();
    let shown: Vec<StatusId> = puts.iter().map(|put| put.status).collect();
    let damage = damage_words(source, dealt, links);
    let outcome = |class: &str| format!(" class=\"{class}\" data-damage=\"{}\" data-emphasis=\"{}\"", dealt.total(),dealt.emphasis.name());
    let words = |put: &Put| { let (words, told) = status_words(source, put.status); (told, links.link(Mention::Status(put.status), &words)) };
    if let Some(target) = dealt.struck && !damage.is_empty()
        && let Some(last) = sentence.spans.last() && sentence.text.ends_with('.') && last.range.end == sentence.text.len() - 1
        && (matches!(last.mention, Mention::Part { .. }) || last.mention == Mention::Combatant(target)) {
        let (states, others): (Vec<_>, Vec<_>) = puts.iter().map(|put| words(put)).partition(|(told, _)| *told);
        let them = source.dossier.person(target).map_or(Pronouns::It, |card| card.pronouns).them();
        let mut clause = format!(" for {damage} damage");
        if !states.is_empty() { write!(clause, ", leaving {them} {}", join_and(states.into_iter().map(|(_, words)| words).collect())).expect("string write"); }
        for (_, words) in others { write!(clause, "; {words}").expect("string write"); }
        return (format!("{}<span{}>{clause}</span>.", mention::render(&sentence.text[..sentence.text.len() - 1], &sentence.spans, links), outcome("outcome clause")), shown);
    }
    let mut tally: Vec<String> = Vec::new();
    if !damage.is_empty() { tally.push(damage); }
    tally.extend(puts.iter().map(|put| {
        let (_, status) = words(put);
        match (dealt.blow, put.by) {
            (Some(target), _) if put.bearer != target => format!("{} {status}", name_of(source, put.bearer, links)),
            (None, Some(by)) if by != put.bearer && !named(by) => format!("{status} by {}", name_of(source, by, links)),
            _ => status,
        }
    }));
    if tally.is_empty() { return (sentence.html(links), shown); }
    (format!("{} <span{}>{}</span>", sentence.html(links), outcome("outcome"), tally.join(" · ")), shown)
}

fn join_and(mut parts: Vec<String>) -> String {
    match parts.pop() { Some(last) if parts.is_empty() => last, Some(last) => format!("{} and {last}", parts.join(", ")), None => String::new() }
}

#[cfg(test)]
mod damage_tier_tests {
    use super::*;

    #[test]
    fn damage_emphasis_uses_the_fight_distribution() {
        let sorted=[1,2,3,4,5,6,7,8,9,30];
        assert_eq!(damage_emphasis(&sorted,4),DamageEmphasis::Usual);
        assert_eq!(damage_emphasis(&sorted,6),DamageEmphasis::High);
        assert_eq!(damage_emphasis(&sorted,30),DamageEmphasis::Extreme);
        assert_eq!(damage_emphasis(&[4,12],12),DamageEmphasis::High,"two blows still distinguish a larger-than-usual hit");
        assert_eq!(damage_emphasis(&[12],12),DamageEmphasis::Usual,"a lone hit is usual for its fight");
    }
}

/// A sentence as a step: expandable in place when it has a calculation behind it.
fn step(reading: &Reading<'_>, narration: &Narration, index: usize, dealt: &Dealt, delivered: &BTreeMap<EventId, i32>, damage_values: &[i32], healing_values: &[i32], links: &dyn Links) -> String {
    let source = reading.source;
    let sentence = &narration.sentences[index];
    // An interpretation is a turn in the telling, never a strike with a calculation of its own.
    let lead = sentence.evidence.first().filter(|_| sentence.storylet.is_none()).and_then(|id| source.log.get(*id));
    let (kind, tag) = match lead.map(|event| event.kind) {
        Some(EventKind::AttackResolved { degree, .. }) => ("strike", match degree { Degree::Precise => Some(("precise", Concept::Precise)), Degree::Graze => Some(("graze", Concept::Graze)), Degree::Miss => Some(("miss", Concept::Miss)), Degree::Hit => None }),
        Some(EventKind::Died { .. }) => ("fall", Some(("death", Concept::Death))),
        Some(EventKind::Downed { .. }) => ("fall", None),
        Some(EventKind::PartSevered { .. }) => ("maim", Some(("severed", Concept::Severed))),
        Some(EventKind::ItemDropped { .. }) => ("drop", None),
        Some(EventKind::BattleStarted) | Some(EventKind::BattleEnded { .. }) => ("frame", None),
        _ => ("turn", None),
    };
    let tag = tag.map_or(String::new(), |(tag, concept)| format!("<span class=\"tag\">{}</span>", word(links, concept, tag)));
    let (told, shown) = told(reading, sentence, dealt, links);
    let asides: String = unnamed(reading, sentence, &shown).into_iter().map(|mention| links.aside(mention)).collect();
    let line = format!("<span class=\"line\">{told}{tag}{asides}</span>");
    let lines = match (source.trace, sentence.evidence.first()) { (Some(_), Some(first)) if kind == "strike" => explain::explain(source, *first), _ => Vec::new() };
    if lines.is_empty() { format!("<li><div class=\"beat\" data-kind=\"{kind}\" data-beat=\"{}\">{line}</div></li>", sentence.beat) }
    else { format!("<li><details class=\"hit\" data-kind=\"{kind}\" data-beat=\"{}\"><summary>{line}</summary>{}</details></li>", sentence.beat, calc(&lines, source, delivered, damage_values, healing_values, links)) }
}

/// The fragment: a headline, the three tiers behind a switch, and the play-by-play in
/// rounds whose strikes open onto their calculation.
pub fn sheet(reading: &Reading<'_>, viewpoint: Viewpoint, links: &dyn Links) -> String {
    let headline = narrate(reading, Tier::Headline, viewpoint);
    let summary = narrate(reading, Tier::Summary, viewpoint);
    let full = narrate(reading, Tier::Full, viewpoint);
    let mut out = String::from("<article class=\"battle-sheet\" data-battle-sheet>");
    write!(out, "<h3 class=\"headline\" data-tier-text=\"headline\">{}</h3>", headline.html(links)).expect("string write");
    out.push_str("<div class=\"tiers\" role=\"tablist\"><button type=\"button\" data-tier=\"summary\" aria-selected=\"true\">Summary</button><button type=\"button\" data-tier=\"full\" aria-selected=\"false\">Blow by blow</button></div>");
    write!(out, "<section class=\"tier\" data-tier-panel=\"summary\"><p>{}</p></section>", summary.html(links)).expect("string write");
    out.push_str("<section class=\"tier\" data-tier-panel=\"full\" hidden>");
    // A new round begins whenever the fight pauses: a gap of more than a few ticks.
    let mut round = 0;
    let mut last_tick: Option<u32> = None;
    let Accounts { dealt, between, delivered, damage_values, healing_values } = dealt(reading, &full);
    for index in 0..full.sentences.len() {
        let tick = reading.beats[full.sentences[index].beat as usize].span.0;
        if last_tick.is_none_or(|last| tick > last + 6) {
            if round > 0 { out.push_str("</ol></section>"); }
            round += 1;
            write!(out, "<section class=\"round\"><h4>{} {round}</h4><ol class=\"steps\">", word(links, Concept::Exchange, "Exchange")).expect("string write");
        }
        last_tick = Some(reading.beats[full.sentences[index].beat as usize].span.1);
        out.push_str(&step(reading, &full, index, &dealt[index], &delivered, &damage_values, &healing_values, links));
        for unsaid in &between[index] { out.push_str(&between_blows(reading.source, unsaid, links)); }
    }
    if round > 0 { out.push_str("</ol></section>"); }
    out.push_str("</section></article>");
    out
}
