//! The battle sheet: a fight rendered as an HTML fragment (the body of a sheet) in the report's
//! own class vocabulary. Every string from the dossier or the pack is escaped, and the
//! calculation view is the recorded Trace, never a recomputation. Whatever the telling
//! names, in the prose and in the calculations alike, is rendered by the caller's
//! [`Links`], so a page can make each mention a link without this crate knowing the world.
//! The sheet's own labels for the rules' notions (a stage of the calculation) go through
//! the same resolver, so a page can explain them too. A step is its sentence and nothing
//! after it: the narrator's sentence already names the technique, how the blow came out,
//! what it took and what it left its target in.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use a2_battle::ids::*;
use a2_battle::record::EventKind;

use crate::explain::{self, Line};
use crate::mention::{self, Concept, Links, Mention};
use crate::naming;
use crate::narrate::{Narration, Sentence, Tier, narrate};
use crate::pack::TermKind;
use crate::reading::{Reading, Source, Viewpoint};

/// Links that can be represented by a key until a reader opens a calculation.
pub trait DeferredLinks: Links {
    fn deferred_reference(&self, mention: Mention) -> Option<String>;
}

struct Deferred<'a>(&'a dyn DeferredLinks);

impl Links for Deferred<'_> {
    fn link(&self, mention: Mention, label: &str) -> String {
        match self.0.deferred_reference(mention) {
            Some(key) => format!("<m data-deferred-ref=\"{}\">{}</m>", escape(&key), escape(label)),
            None => self.0.link(mention, label),
        }
    }
}

pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c { '&' => out.push_str("&amp;"), '<' => out.push_str("&lt;"), '>' => out.push_str("&gt;"), '"' => out.push_str("&quot;"), '\'' => out.push_str("&#39;"), other => out.push(other) }
    }
    out
}

/// One of the sheet's own words for a notion of the rules.
fn word(links: &dyn Links, concept: Concept, label: &str) -> String { links.link(Mention::Concept(concept), label) }

/// The recorded calculation of one blow: its stages in the pipeline's order, then what it caused.
fn calc(lines: &[Line], source: Source<'_>, accounts: &Accounts, links: &dyn Links) -> String {
    let mut out = String::from("<ol>");
    for line in lines.iter().filter(|line| line.stage != "event") {
        let label = explain::stage_concept(line.stage).map_or_else(|| escape(line.stage), |concept| word(links, concept, line.stage));
        write!(out, "<li><span class=\"stage\" data-stage=\"{}\">{label}</span> {}</li>", line.stage, calc_line(line, source, accounts, links)).expect("string write");
    }
    out.push_str("</ol><ul class=\"caused\">");
    for line in lines.iter().filter(|line| line.stage == "event") {
        write!(out, "<li>{}</li>", calc_line(line, source, accounts, links)).expect("string write");
    }
    out.push_str("</ul>");
    out
}

/// Calculation traces carry the actual vitality loss and recovery too, so they use the same
/// colors and fight-relative emphasis as the telling and tally.
fn calc_line(line: &Line, source: Source<'_>, accounts: &Accounts, links: &dyn Links) -> String {
    let mut html = line.html(links);
    match source.log.get(line.event).map(|event| event.kind) {
        Some(EventKind::DamageApplied { .. }) => {
            let amount = accounts.delivered.get(&line.event).copied().unwrap_or(0);
            if amount > 0 {
                let needle = format!("−{amount}");
                if let Some(at) = html.rfind(&needle) {
                    let tier = damage_emphasis(&accounts.damage_values, amount).name();
                    html.replace_range(at..at + needle.len(), &format!("<span class=\"damage-value\" data-emphasis=\"{tier}\">{needle}</span>"));
                }
            }
        }
        Some(EventKind::GaugeChanged { gauge, from, to, .. }) if gauge == source.pack.core.vitality && to > from => {
            let amount = to - from;
            let tier = damage_emphasis(&accounts.healing_values, amount).name();
            write!(html, " <span class=\"healing-value\" data-healing=\"{amount}\" data-emphasis=\"{tier}\">+{amount} recovered</span>").expect("string write");
        }
        _ => {}
    }
    html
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

/// The caller's links, with each damage figure a sentence tells set off by how large it is
/// among the fight's. A figure is `counted` where it stands for its blow in the blow by
/// blow; the same figure quoted again by the summary is only shown.
struct Figures<'a> {
    links: &'a dyn Links,
    amounts: &'a [i32],
    counted: bool,
}

impl Links for Figures<'_> {
    fn link(&self, mention: Mention, label: &str) -> String {
        let Mention::Damage { amount, .. } = mention else { return self.links.link(mention, label); };
        let counted = if self.counted { format!(" data-damage=\"{amount}\"") } else { String::new() };
        format!("<span class=\"damage-value\"{counted} data-emphasis=\"{}\">{}</span>", damage_emphasis(self.amounts, amount).name(), escape(label))
    }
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

/// What a telling leaves to be said beside it: the damage that fell after each of its
/// sentences that no sentence tells, and how the fight's figures are spread.
struct Accounts {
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
    first_tick: u32,
    last_tick: u32,
}

/// A sentence tells the damage it gives a figure for: what its blows took, as they landed,
/// from whoever the figure is about. Everything else that fell (a venom ticking, a bleed)
/// is said between the blows it fell among.
fn accounts(reading: &Reading<'_>, narration: &Narration) -> Accounts {
    let source = reading.source;
    let delivered = vitality_delivered(source);
    let mut told = BTreeSet::new();
    let mut amounts: Vec<i32> = Vec::new();
    for sentence in &narration.sentences {
        let about: Vec<ActorId> = sentence.spans.iter().filter_map(|span| match span.mention { Mention::Damage { target, amount } => { amounts.push(amount); Some(target) }, _ => None }).collect();
        if about.is_empty() { continue; }
        let landed = reading.beats[sentence.beat as usize].span.0;
        for event in sentence.evidence.iter().filter_map(|id| source.log.get(*id)) {
            if matches!(event.kind, EventKind::DamageApplied { target, .. } if event.tick == landed && about.contains(&target)) { told.insert(event.id); }
        }
    }
    let mut between: Vec<Vec<Between>> = (0..narration.sentences.len()).map(|_| Vec::new()).collect();
    for event in &source.log.events {
        let EventKind::DamageApplied { target, channel, .. } = event.kind else { continue; };
        let amount = delivered[&event.id];
        if amount == 0 || told.contains(&event.id) || between.is_empty() { continue; }
        let after = narration.sentences.iter().rposition(|sentence| reading.beats[sentence.beat as usize].span.1 <= event.tick).unwrap_or(0);
        match between[after].iter_mut().find(|known| (known.target, known.channel) == (target, channel)) {
            Some(entry) => { entry.amount += amount; entry.last_tick = event.tick; }
            None => between[after].push(Between { target, channel, amount, emphasis:DamageEmphasis::Usual, first_tick:event.tick, last_tick:event.tick }),
        }
    }
    amounts.extend(between.iter().flatten().map(|entry| entry.amount));
    amounts.sort_unstable();
    for entry in between.iter_mut().flatten() {entry.emphasis=damage_emphasis(&amounts,entry.amount);}
    let mut healing_values: Vec<i32> = source.log.events.iter().filter_map(|event| match event.kind {
        EventKind::GaugeChanged { gauge, from, to, .. } if gauge == source.pack.core.vitality && to > from => Some(to - from),
        _ => None,
    }).collect();
    healing_values.sort_unstable();
    Accounts { between, delivered, damage_values: amounts, healing_values }
}

/// What a telling does not say of the damage that fell between its sentences.
fn between_blows(source: Source<'_>, unsaid: &Between, tick_gap: u32, links: &dyn Links) -> String {
    let Between { target, channel, amount, emphasis, first_tick, last_tick } = *unsaid;
    let channel = links.link(Mention::Channel(channel), &naming::term(source, TermKind::Channel, u16::from(channel.0), &source.pack.channels[channel.index()].name));
    let spacing = tick_spacing_attribute(tick_gap);
    format!("<li{spacing}><div class=\"beat\" data-kind=\"between\" data-tick=\"{first_tick}\" data-tick-end=\"{last_tick}\"><span class=\"line\">{} took <span class=\"damage-value\" data-damage=\"{amount}\" data-emphasis=\"{}\">{amount}</span> {channel} damage between blows.</span></div></li>", name_of(source, target, links),emphasis.name())
}

/// A combatant as the narration names them, as markup.
fn name_of(source: Source<'_>, actor: ActorId, links: &dyn Links) -> String {
    let (text, spans) = naming::combatant(source, actor).into_parts();
    mention::render(&text, &spans, links)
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

/// A sentence as a step: the sentence and nothing after it, expandable in place when it
/// has a calculation behind it. A sentence that tells several blows, whether one move
/// reaching several targets or a series of attacks, opens each calculation under whoever
/// that blow targeted.
fn step(reading: &Reading<'_>, sentence: &Sentence, accounts: &Accounts, tick_gap: u32, links: &dyn Links, calc_links: &dyn Links) -> String {
    let source = reading.source;
    let tick = reading.beats[sentence.beat as usize].span.0;
    let spacing = tick_spacing_attribute(tick_gap);
    // An interpretation is a turn in the telling, never a strike with a calculation of its own.
    let lead = sentence.evidence.first().filter(|_| sentence.storylet.is_none()).and_then(|id| source.log.get(*id));
    let kind = match lead.map(|event| event.kind) {
        Some(EventKind::AttackResolved { .. }) => "strike",
        Some(EventKind::Died { .. } | EventKind::Downed { .. }) => "fall",
        Some(EventKind::PartSevered { .. }) => "maim",
        Some(EventKind::ItemDropped { .. }) => "drop",
        Some(EventKind::BattleStarted | EventKind::BattleEnded { .. }) => "frame",
        _ => "turn",
    };
    let line = format!("<span class=\"line\">{}</span>", sentence.html(&Figures { links, amounts: &accounts.damage_values, counted: true }));
    let blows: Vec<(ActorId, Vec<Line>)> = if kind == "strike" && source.trace.is_some() {
        sentence.evidence.iter().filter_map(|id| source.log.get(*id)).filter_map(|event| match event.kind { EventKind::AttackResolved { target, .. } => Some((target, explain::explain(source, event.id))), _ => None }).collect()
    } else { Vec::new() };
    let calculation: String = match &blows[..] {
        [] => return format!("<li{spacing}><div class=\"beat\" data-kind=\"{kind}\" data-beat=\"{}\" data-tick=\"{tick}\">{line}</div></li>", sentence.beat),
        [(_, lines)] => calc(lines, source, accounts, calc_links),
        several => several.iter().map(|(target, lines)| format!("<section class=\"blow\" data-target=\"{}\"><h5>{}</h5>{}</section>", target.0, name_of(source, *target, calc_links), calc(lines, source, accounts, calc_links))).collect(),
    };
    format!("<li{spacing}><details class=\"hit\" data-kind=\"{kind}\" data-beat=\"{}\" data-tick=\"{tick}\" data-blows=\"{}\"><summary>{line}</summary><div class=\"calc\">{calculation}</div></details></li>", sentence.beat, blows.len())
}

/// Tick gaps add visible breathing room without letting long pauses create huge blanks.
fn tick_spacing_attribute(ticks: u32) -> String {
    let pixels = ticks.min(8) * 4;
    if pixels == 0 { String::new() } else { format!(" style=\"--tick-space: {pixels}px\"") }
}

/// The fragment: a non-repeating headline, selectable summary and full tiers, and one
/// continuous timeline whose strikes open onto their calculation.
pub fn sheet(reading: &Reading<'_>, viewpoint: Viewpoint, links: &dyn Links) -> String {
    render_sheet(reading, viewpoint, links, links)
}

/// The same fight sheet, leaving world references in expandable calculations keyed until
/// their hit opens. The page's reader replaces those markers with the ordinary links.
pub fn sheet_deferred(reading: &Reading<'_>, viewpoint: Viewpoint, links: &dyn DeferredLinks) -> String {
    let deferred = Deferred(links);
    render_sheet(reading, viewpoint, links, &deferred)
}

fn render_sheet(reading: &Reading<'_>, viewpoint: Viewpoint, links: &dyn Links, calc_links: &dyn Links) -> String {
    let headline = narrate(reading, Tier::Headline, viewpoint);
    let summary = narrate(reading, Tier::Summary, viewpoint);
    let full = narrate(reading, Tier::Full, viewpoint);
    let accounts = accounts(reading, &full);
    let quoted = Figures { links, amounts: &accounts.damage_values, counted: false };
    let mut out = String::from("<article class=\"battle-sheet\" data-battle-sheet>");
    let headline_repeats = headline.sentences.iter().any(|headline| {
        summary.sentences.iter().chain(full.sentences.iter()).any(|sentence| sentence.text == headline.text)
    });
    if !headline_repeats {
        write!(out, "<h3 class=\"headline\" data-tier-text=\"headline\">{}</h3>", headline.html(&quoted)).expect("string write");
    }
    out.push_str("<div class=\"tiers\" role=\"tablist\"><button type=\"button\" data-tier=\"summary\" aria-selected=\"false\">Summary</button><button type=\"button\" data-tier=\"full\" aria-selected=\"true\">Blow by blow</button></div>");
    write!(out, "<section class=\"tier\" data-tier-panel=\"summary\" hidden><p>{}</p></section>", summary.html(&quoted)).expect("string write");
    out.push_str("<section class=\"tier\" data-tier-panel=\"full\">");
    out.push_str("<ol class=\"steps\">");
    let mut last_tick: Option<u32> = None;
    for (index, sentence) in full.sentences.iter().enumerate() {
        let span = reading.beats[sentence.beat as usize].span;
        let tick = span.0;
        let tick_gap = last_tick.map_or(0, |last| tick.saturating_sub(last));
        last_tick = Some(last_tick.map_or(span.1, |last| last.max(span.1)));
        out.push_str(&step(reading, sentence, &accounts, tick_gap, links, calc_links));
        for unsaid in &accounts.between[index] {
            let tick_gap = last_tick.map_or(0, |last| unsaid.first_tick.saturating_sub(last));
            out.push_str(&between_blows(reading.source, unsaid, tick_gap, links));
            last_tick = Some(last_tick.map_or(unsaid.last_tick, |last| last.max(unsaid.last_tick)));
        }
    }
    out.push_str("</ol>");
    out.push_str("</section></article>");
    out
}
