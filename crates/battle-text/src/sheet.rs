//! The battle sheet: a fight rendered as an HTML fragment (the body of a sheet) in the report's
//! own class vocabulary. Every string from the dossier or the pack is escaped, and the
//! calculation view is the recorded Trace, never a recomputation. Whatever the telling
//! names, in the prose and in the calculations alike, is rendered by the caller's
//! [`Links`], so a page can make each mention a link without this crate knowing the world.
//! The sheet's own labels for the rules' notions (a stage of the calculation, how a blow
//! came out) go through the same resolver, so a page can explain them too.

use std::fmt::Write;

use a2_battle::record::{Degree, EventKind};

use crate::explain::{self, Line};
use crate::mention::{Concept, Links, Mention};
use crate::narrate::{Narration, Sentence, Tier, narrate};
use crate::reading::{Reading, Viewpoint};

pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c { '&' => out.push_str("&amp;"), '<' => out.push_str("&lt;"), '>' => out.push_str("&gt;"), '"' => out.push_str("&quot;"), '\'' => out.push_str("&#39;"), other => out.push(other) }
    }
    out
}

/// One of the sheet's own words for a notion of the rules.
fn word(links: &dyn Links, concept: Concept, label: &str) -> String { links.link(Mention::Concept(concept), label) }

fn calc(lines: &[Line], links: &dyn Links) -> String {
    let mut out = String::from("<div class=\"calc\"><ol>");
    for line in lines.iter().filter(|line| line.stage != "event") {
        let label = explain::stage_concept(line.stage).map_or_else(|| escape(line.stage), |concept| word(links, concept, line.stage));
        write!(out, "<li data-event=\"{}\"><span class=\"stage\" data-stage=\"{}\">{label}</span> {}</li>", line.event.0, line.stage, line.html(links)).expect("string write");
    }
    out.push_str("</ol><ul class=\"caused\">");
    for line in lines.iter().filter(|line| line.stage == "event") {
        write!(out, "<li data-event=\"{}\">{}</li>", line.event.0, line.html(links)).expect("string write");
    }
    out.push_str("</ul></div>");
    out
}

/// The terms of the rules a sentence tells of without a word that names them: the
/// techniques used, the statuses that took hold and the wounds left in the events it
/// accounts for, in the order they happened. A sentence that counts a whole run of
/// exchanges would name everything in it, so only the first few are given.
fn unnamed(reading: &Reading<'_>, sentence: &Sentence) -> Vec<Mention> {
    const MOST: usize = 4;
    let mut found: Vec<Mention> = Vec::new();
    for event in sentence.evidence.iter().filter_map(|id| reading.source.log.get(*id)) {
        let mention = match event.kind {
            EventKind::AttackResolved { ability, .. } | EventKind::ActionInterrupted { ability, .. } | EventKind::Reacted { ability, .. } => Mention::Ability(ability),
            EventKind::StatusApplied { status, .. } => Mention::Status(status),
            EventKind::WoundCreated { kind, .. } => Mention::Wound(kind),
            _ => continue,
        };
        if found.len() < MOST && !found.contains(&mention) && !sentence.spans.iter().any(|span| span.mention == mention) { found.push(mention); }
    }
    found
}

/// A sentence as a step: expandable in place when it has a calculation behind it.
fn step(reading: &Reading<'_>, narration: &Narration, index: usize, links: &dyn Links) -> String {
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
    let asides: String = unnamed(reading, sentence).into_iter().map(|mention| links.aside(mention)).collect();
    let line = format!("<span class=\"line\">{}{tag}{asides}</span>", sentence.html(links));
    let lines = match (source.trace, sentence.evidence.first()) { (Some(_), Some(first)) if kind == "strike" => explain::explain(source, *first), _ => Vec::new() };
    if lines.is_empty() { format!("<li><div class=\"beat\" data-kind=\"{kind}\" data-beat=\"{}\">{line}</div></li>", sentence.beat) }
    else { format!("<li><details class=\"hit\" data-kind=\"{kind}\" data-beat=\"{}\"><summary>{line}</summary>{}</details></li>", sentence.beat, calc(&lines, links)) }
}

/// The fragment: a headline, the three tiers behind a switch, and the play-by-play in
/// rounds whose strikes open onto their calculation.
pub fn sheet(reading: &Reading<'_>, viewpoint: Viewpoint, links: &dyn Links) -> String {
    let source = reading.source;
    let headline = narrate(reading, Tier::Headline, viewpoint);
    let summary = narrate(reading, Tier::Summary, viewpoint);
    let full = narrate(reading, Tier::Full, viewpoint);
    let mut out = String::from("<article class=\"battle-sheet\" data-battle-sheet>");
    write!(out, "<h3 class=\"headline\" data-tier-text=\"headline\">{}</h3>", headline.html(links)).expect("string write");
    let duration = source.log.events.last().map_or(0, |event| event.tick);
    write!(out, "<dl class=\"facts compact\"><div><dt>Combatants</dt><dd>{}</dd></div><div><dt>Length</dt><dd>{duration} {}</dd></div><div><dt>Blows landed</dt><dd>{}</dd></div><div><dt>Events</dt><dd>{}</dd></div></dl>",
        source.setup.combatants.len(), word(links, Concept::Tick, "ticks"), reading.hits, source.log.events.len()).expect("string write");
    out.push_str("<div class=\"tiers\" role=\"tablist\"><button type=\"button\" data-tier=\"summary\" aria-selected=\"true\">Summary</button><button type=\"button\" data-tier=\"full\" aria-selected=\"false\">Blow by blow</button></div>");
    write!(out, "<section class=\"tier\" data-tier-panel=\"summary\"><p>{}</p></section>", summary.html(links)).expect("string write");
    out.push_str("<section class=\"tier\" data-tier-panel=\"full\" hidden>");
    // A new round begins whenever the fight pauses: a gap of more than a few ticks.
    let mut round = 0;
    let mut last_tick: Option<u32> = None;
    for index in 0..full.sentences.len() {
        let tick = reading.beats[full.sentences[index].beat as usize].span.0;
        if last_tick.is_none_or(|last| tick > last + 6) {
            if round > 0 { out.push_str("</ol></section>"); }
            round += 1;
            write!(out, "<section class=\"round\"><h4>{} {round}</h4><ol class=\"steps\">", word(links, Concept::Exchange, "Exchange")).expect("string write");
        }
        last_tick = Some(reading.beats[full.sentences[index].beat as usize].span.1);
        out.push_str(&step(reading, &full, index, links));
    }
    if round > 0 { out.push_str("</ol></section>"); }
    out.push_str("</section></article>");
    out
}
