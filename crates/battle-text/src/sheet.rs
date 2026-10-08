//! The battle sheet: a fight rendered as an HTML fragment (the body of a sheet) in the report's
//! own class vocabulary. Every string from the dossier or the pack is escaped, and the
//! calculation view is the recorded Trace, never a recomputation. Whatever the telling
//! names, in the prose and in the calculations alike, is rendered by the caller's
//! [`Links`], so a page can make each mention a link without this crate knowing the world.
//! The sheet's own labels for the rules' notions (a stage of the calculation) go through
//! the same resolver, so a page can explain them too. A step is its sentence and nothing
//! after it: the narrator's sentence already names the technique, how the blow came out,
//! what it took and what it left its target in.

use hashbrown::{HashMap, HashSet};
use minijinja::{context, Value};
use serde::Serialize;

pub use crate::sheet_templates::{BUILT_IN_TEMPLATES, Templates};
use crate::sheet_templates::{built_in, html};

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

struct Deferred<'a> { links: &'a dyn DeferredLinks, templates: &'a dyn Templates }

impl Links for Deferred<'_> {
    fn link(&self, mention: Mention, label: &str) -> String {
        match self.links.deferred_reference(mention) {
            Some(key) => self.templates.render("battle/deferred.html", context! {key, label}),
            None => self.links.link(mention, label),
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
fn calc(lines: &[Line], source: Source<'_>, accounts: &Accounts, links: &dyn Links, templates: &dyn Templates) -> String {
    let stages: Vec<Value> = lines.iter().filter(|line| line.stage != "event").map(|line| {
        let label = explain::stage_concept(line.stage).map_or_else(|| escape(line.stage), |concept| word(links, concept, line.stage));
        context! {stage => line.stage, label => html(label), body => html(calc_line(line, source, accounts, links, templates))}
    }).collect();
    let caused: Vec<Value> = lines.iter().filter(|line| line.stage == "event")
        .map(|line| html(calc_line(line, source, accounts, links, templates))).collect();
    templates.render("battle/calc.html", context! {stages, caused})
}

/// Calculation traces carry the actual vitality loss and recovery too, so they use the same
/// colors and fight-relative emphasis as the telling and tally.
fn calc_line(line: &Line, source: Source<'_>, accounts: &Accounts, links: &dyn Links, templates: &dyn Templates) -> String {
    let mut html = line.html(links);
    match source.log.get(line.event).map(|event| event.kind) {
        Some(EventKind::DamageApplied { .. }) => {
            let amount = accounts.delivered.get(&line.event).copied().unwrap_or(0);
            if amount > 0 {
                let needle = format!("−{amount}");
                if let Some(at) = html.rfind(&needle) {
                    let tier = damage_emphasis(&accounts.damage_values, amount).name();
                    html.replace_range(at..at + needle.len(), &templates.render("battle/damage.html", context! {amount, counted => false, emphasis => tier, label => needle}));
                }
            }
        }
        Some(EventKind::GaugeChanged { gauge, from, to, .. }) if gauge == source.pack.core.vitality && to > from => {
            let amount = to - from;
            let tier = damage_emphasis(&accounts.healing_values, amount).name();
            html.push_str(&templates.render("battle/healing.html", context! {amount, emphasis => tier}));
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
    templates: &'a dyn Templates,
}

impl Links for Figures<'_> {
    fn link(&self, mention: Mention, label: &str) -> String {
        let Mention::Damage { amount, .. } = mention else { return self.links.link(mention, label); };
        self.templates.render("battle/damage.html", context! {amount, counted => self.counted, emphasis => damage_emphasis(self.amounts, amount).name(), label})
    }
}

/// The vitality each damage event took, as the summary of a fight counts it: a blow that
/// asked for more than its target had left counts for what was left, and an announced
/// change of vitality moves what is left.
fn vitality_delivered(source: Source<'_>, opening: &a2_battle::Battle<'_>) -> HashMap<EventId, i32> {
    let vitality = source.pack.core.vitality;
    let mut left: HashMap<ActorId, i32> = opening.state().actors.iter().map(|fighter| (fighter.id, fighter.gauges[vitality.index()].cur)).collect();
    let mut delivered = HashMap::new();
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
    delivered: HashMap<EventId, i32>,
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
fn accounts(reading: &Reading<'_>, narration: &Narration, opening: &a2_battle::Battle<'_>) -> Accounts {
    let source = reading.source;
    let delivered = vitality_delivered(source, opening);
    let mut told = HashSet::new();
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
    // Interpretations can appear out of tick order. Prefix maxima retain the last sentence
    // whose beat ended by the damage tick without searching every sentence for every event.
    let mut ended: Vec<(u32, usize)> = narration.sentences.iter().enumerate()
        .map(|(index, sentence)| (reading.beats[sentence.beat as usize].span.1, index)).collect();
    ended.sort_unstable();
    let mut last_sentence = 0;
    for (_, index) in &mut ended {
        last_sentence = last_sentence.max(*index);
        *index = last_sentence;
    }
    for event in &source.log.events {
        let EventKind::DamageApplied { target, channel, .. } = event.kind else { continue; };
        let amount = delivered[&event.id];
        if amount == 0 || told.contains(&event.id) || between.is_empty() { continue; }
        let after = ended.partition_point(|(tick, _)| *tick <= event.tick).checked_sub(1)
            .map_or(0, |index| ended[index].1);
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
fn between_blows(source: Source<'_>, unsaid: &Between, tick_gap: u32, links: &dyn Links, templates: &dyn Templates) -> String {
    let Between { target, channel, amount, emphasis, first_tick, last_tick } = *unsaid;
    let channel = links.link(Mention::Channel(channel), &naming::term(source, TermKind::Channel, u16::from(channel.0), &source.pack.channels[channel.index()].name));
    templates.render("battle/between.html", context! {
        pixels => tick_spacing(tick_gap), first_tick, last_tick,
        actor => html(name_of(source, target, links)), amount,
        emphasis => emphasis.name(), channel => html(channel),
    })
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

#[derive(Serialize)]
struct GaugeChip {
    stress: bool,
    cause: String,
    actor: Value,
    gauge: Value,
    change: String,
}

#[derive(Serialize)]
struct TideChip {
    label: &'static str,
    from: &'static str,
    to: &'static str,
}

/// Only the largest three changes accompany a sentence; the rest are counted, not listed.
fn chips(reading: &Reading<'_>, sentence: &Sentence, viewpoint: Viewpoint, links: &dyn Links, templates: &dyn Templates) -> String {
    let source = reading.source;
    let mut changes: Vec<_> = sentence.evidence.iter().filter_map(|id| source.log.get(*id)).filter_map(|event| match event.kind {
        EventKind::GaugeChanged {actor,gauge,from,to} if gauge != source.pack.core.vitality && !matches!(viewpoint,Viewpoint::Participant(who) if who != actor) => Some((event,actor,gauge,from,to)),
        _ => None,
    }).collect();
    changes.sort_by_key(|(event,actor,gauge,from,to)| (std::cmp::Reverse((to-from).abs()),*actor,*gauge,event.id));
    let gauges: Vec<GaugeChip> = changes.iter().take(3).map(|(event,actor,gauge,from,to)| {
        let name = naming::term(source, TermKind::Gauge, u16::from(gauge.0), &source.pack.gauges[gauge.index()].name);
        GaugeChip {
            stress: Some(*gauge) == source.pack.core.stress,
            cause: event.cause.map_or(String::new(), |id| id.0.to_string()),
            actor: html(name_of(source, *actor, links)),
            gauge: html(links.link(Mention::Gauge(*gauge), &name)),
            change: format!("{:+}", to-from),
        }
    }).collect();
    // The tide is worth a chip only when it leaves one band for another; movement within a band reads as no change.
    let band = |tide| a2_battle::tempo::TideBand::read(tide, &source.pack.rules);
    let tide = sentence.evidence.iter().filter_map(|id| source.log.get(*id)).find_map(|event| match event.kind {
        EventKind::TideChanged {from,to,..} if band(from) != band(to) => Some(TideChip {
            label: if from*to < 0 { "◆" } else { "Tide" }, from: band(from).words(), to: band(to).words(),
        }), _ => None,
    });
    templates.render("battle/chips.html", context! {gauges, more => changes.len().saturating_sub(3), tide})
}

/// A sentence that says only that a gauge moved is bookkeeping, and the sheet leaves it untold.
pub fn only_gauges(source: Source<'_>, sentence: &Sentence) -> bool {
    // An interpretation is a turn in the telling even when gauge changes are all its evidence.
    sentence.storylet.is_none()
        && sentence.evidence.first().and_then(|id| source.log.get(*id)).is_some_and(|event| matches!(event.kind, EventKind::GaugeChanged { .. }))
        && sentence.evidence.iter().filter_map(|id| source.log.get(*id)).all(|event| matches!(event.kind, EventKind::GaugeChanged { .. }))
}

#[derive(Serialize)]
struct Blow {
    target: u16,
    name: Value,
    calculation: Value,
}

/// A sentence as a step: the sentence and nothing after it, expandable in place when it
/// has a calculation behind it. A sentence that tells several blows, whether one move
/// reaching several targets or a series of attacks, opens each calculation under whoever
/// that blow targeted.
fn step(reading: &Reading<'_>, sentence: &Sentence, accounts: &Accounts, tick_gap: u32, viewpoint: Viewpoint, links: &dyn Links, calc_links: &dyn Links, templates: &dyn Templates) -> String {
    let source = reading.source;
    let beat = &reading.beats[sentence.beat as usize];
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
    let beside = chips(reading, sentence, viewpoint, links, templates);
    let sentence_html = sentence.html(&Figures { links, amounts: &accounts.damage_values, counted: true, templates });
    let explained: Vec<(ActorId, Vec<Line>)> = if kind == "strike" && source.trace.is_some() {
        sentence.evidence.iter().filter_map(|id| source.log.get(*id)).filter_map(|event| match event.kind {
            EventKind::AttackResolved { target, .. } => Some((target, explain::explain(source, event.id))), _ => None,
        }).collect()
    } else { Vec::new() };
    let blows: Vec<Blow> = explained.iter().map(|(target, lines)| Blow {
        target: target.0,
        name: html(if explained.len() > 1 { name_of(source, *target, calc_links) } else { String::new() }),
        calculation: html(calc(lines, source, accounts, calc_links, templates)),
    }).collect();
    templates.render("battle/step.html", context! {
        pixels => tick_spacing(tick_gap), turn => beat.features.turn, kind,
        beat => sentence.beat, tick => beat.span.0, blows,
        sentence => html(sentence_html), chips => html(beside),
    })
}

/// Tick gaps add visible breathing room without letting long pauses create huge blanks.
fn tick_spacing(ticks: u32) -> u32 { ticks.min(8) * 4 }

/// The fragment: a non-repeating headline, selectable summary and full tiers, and one
/// continuous timeline whose strikes open onto their calculation.
pub fn sheet(reading: &Reading<'_>, viewpoint: Viewpoint, links: &dyn Links) -> String {
    sheet_with_templates(reading, viewpoint, links, built_in())
}

/// The same sheet using the caller's complete presentation asset set.
pub fn sheet_with_templates(reading: &Reading<'_>, viewpoint: Viewpoint, links: &dyn Links, templates: &dyn Templates) -> String {
    render_sheet(reading, viewpoint, links, links, templates)
}

/// The same fight sheet, leaving world references in expandable calculations keyed until
/// their hit opens. The page's reader replaces those markers with the ordinary links.
pub fn sheet_deferred(reading: &Reading<'_>, viewpoint: Viewpoint, links: &dyn DeferredLinks) -> String {
    sheet_deferred_with_templates(reading, viewpoint, links, built_in())
}

/// Deferred calculations using the caller's complete presentation asset set.
pub fn sheet_deferred_with_templates(reading: &Reading<'_>, viewpoint: Viewpoint, links: &dyn DeferredLinks, templates: &dyn Templates) -> String {
    let deferred = Deferred { links, templates };
    render_sheet(reading, viewpoint, links, &deferred, templates)
}

#[derive(Serialize)]
struct NervePip {
    label: &'static str,
    active: bool,
}

#[derive(Serialize)]
struct NerveCourse {
    name: Value,
    start: i32,
    lowest: i32,
    end: i32,
    stress_start: i32,
    stress_end: i32,
    stress_change: String,
    pips: Vec<NervePip>,
    entering: Value,
    after: Value,
}

/// The first recorded change supplies the entering gauge, which may precede the engine's
/// opening value. Every later change contributes to the ending value and low point.
struct GaugeCourse {
    start: i32,
    lowest: i32,
    end: i32,
}

/// How each fighter's nerve ran and the stress the fight put on them.
fn ledger(reading: &Reading<'_>, opening: &a2_battle::Battle<'_>, viewpoint: Viewpoint, links: &dyn Links, templates: &dyn Templates) -> String {
    let source = reading.source;
    let mut courses: HashMap<(ActorId, GaugeId), GaugeCourse> = HashMap::new();
    for event in &source.log.events {
        if let EventKind::GaugeChanged { actor, gauge, from, to } = event.kind {
            if Some(gauge) != source.pack.core.morale && Some(gauge) != source.pack.core.stress { continue; }
            let course = courses.entry((actor, gauge)).or_insert(GaugeCourse { start: from, lowest: from, end: from });
            course.end = to;
            course.lowest = course.lowest.min(to);
        }
    }
    let mut fighters = Vec::new();
    if let Some(morale) = source.pack.core.morale {
        for fighter in &opening.state().actors {
            if !fighter.gauges[morale.index()].present || matches!(viewpoint, Viewpoint::Participant(who) if who != fighter.id) { continue; }
            let course = courses.get(&(fighter.id, morale));
            let start = course.map_or(fighter.gauges[morale.index()].cur, |course| course.start);
            let last = course.map_or(start, |course| course.end);
            let lowest = course.map_or(start, |course| course.lowest);
            let stress = source.pack.core.stress;
            let stress_course = stress.and_then(|gauge| courses.get(&(fighter.id, gauge)));
            let stress_start = stress_course.map_or_else(|| stress.map_or(0, |gauge| fighter.gauges[gauge.index()].cur), |course| course.start);
            let stress_end = stress_course.map_or(stress_start, |course| course.end);
            let share = a2_battle::num::share(last, fighter.gauges[morale.index()].max);
            let threshold = |status: Option<StatusId>| source.pack.gauges[morale.index()].thresholds.iter().find(|t| Some(t.status) == status).map_or(0, |t| t.share);
            let rung = if share < threshold(source.pack.core.broken) { 0 } else if share < threshold(source.pack.core.shaken) { 1 } else if share < source.pack.rules.tempo_heartened_share { 2 } else if share < source.pack.rules.tempo_exultant_share { 3 } else { 4 };
            fighters.push(NerveCourse {
                name: html(name_of(source, fighter.id, links)), start, lowest, end: last,
                stress_start, stress_end, stress_change: format!("{:+}", stress_end-stress_start),
                pips: ["broken", "shaken", "steady", "heartened", "exultant"].into_iter().enumerate().map(|(index, label)| NervePip { label, active: index == rung }).collect(),
                entering: html(stress_bar(source, fighter.id, stress_start, "entering", templates)),
                after: html(stress_bar(source, fighter.id, stress_end, "after", templates)),
            });
        }
    }
    templates.render("battle/ledger.html", context! {morale => source.pack.core.morale.is_some(), fighters})
}

#[derive(Serialize)]
struct StressSegment {
    x: i32,
    fill: i32,
    grey: i32,
}

/// The same five outlined segments show stress on entering and leaving a fight.
fn stress_bar(source: Source<'_>, actor: ActorId, value: i32, moment: &str, templates: &dyn Templates) -> String {
    let levels = source.entrant(actor).and_then(|combatant| combatant.nerve.as_ref()).map(|nerve| nerve.levels.as_slice()).unwrap_or(&[]);
    let level = levels.iter().filter(|level| value >= level.threshold).map(|level| level.level).max().unwrap_or(0);
    let share = value.clamp(0, 100);
    let segments: Vec<StressSegment> = (0..5).map(|index| StressSegment { x: index*20, fill: (share-index*20).clamp(0,20), grey: 200-index*50 }).collect();
    templates.render("battle/stress.html", context! {level, moment, value, segments})
}

#[derive(Serialize)]
struct Noticed {
    side: usize,
    watch: i32,
    approach: i32,
    stealth: i32,
    hidden: i32,
    ground: i32,
    perturbation: i32,
    margin: i32,
}

#[derive(Serialize)]
struct FirstMove {
    name: Value,
    at: u32,
    visible: bool,
    quickness: i32,
    in_hand: i32,
    surprise: u32,
}

fn opening(source: Source<'_>, viewpoint: Viewpoint, links: &dyn Links, templates: &dyn Templates) -> String {
    let Some((kind, distance, parts, approaches)) = source.log.events.iter().find_map(|event| match event.kind {
        EventKind::Opening {kind,distance,parts,approaches,..} => Some((kind,distance,parts,approaches)), _ => None,
    }) else { return String::new(); };
    let participant_side = match viewpoint { Viewpoint::Participant(who) => Some(source.side(who).expect("participant exists").index()), _ => None };
    let parts: Vec<Noticed> = parts.iter().enumerate().filter(|(side, _)| participant_side.is_none_or(|known| known == *side)).map(|(side, part)| Noticed {
        side: side+1, watch: part.watch, approach: part.approach, stealth: part.stealth,
        hidden: part.hidden, ground: part.ground, perturbation: part.perturbation, margin: part.margin,
    }).collect();
    let mut first: Vec<_> = source.log.events.iter().filter_map(|event| match event.kind {
        EventKind::FirstMove {actor,quickness,in_hand,surprise,at,..} => Some((at,actor,quickness,in_hand,surprise)), _ => None,
    }).collect();
    first.sort_by_key(|(at,actor,..)| (*at,*actor));
    let moves: Vec<FirstMove> = first.into_iter().map(|(at,actor,quickness,in_hand,surprise)| FirstMove {
        name: html(name_of(source, actor, links)), at,
        visible: !matches!(viewpoint, Viewpoint::Participant(who) if who != actor),
        quickness, in_hand, surprise,
    }).collect();
    templates.render("battle/opening.html", context! {kind => kind.words(), distance, first_approach => approaches[0].words(), second_approach => approaches[1].words(), parts, moves})
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
enum CommandOrder {
    Target { target: Value },
    Part { part: String },
    Retreat { share: i32 },
    Rear,
}

#[derive(Serialize)]
struct Command {
    by: Value,
    actor: Value,
    authority: i32,
    #[serde(flatten)]
    order: CommandOrder,
}

fn orders(source: Source<'_>, viewpoint: Viewpoint, links: &dyn Links, templates: &dyn Templates) -> String {
    if !source.setup.combatants.iter().any(|actor| !actor.orders.is_empty()) { return String::new(); }
    let commands: Vec<Command> = source.setup.combatants.iter().filter(|actor| !matches!(viewpoint, Viewpoint::Participant(who) if who != actor.id)).flat_map(|actor| {
        actor.orders.iter().map(move |command| Command {
            by: html(name_of(source, command.by, links)), actor: html(name_of(source, actor.id, links)),
            authority: command.authority,
            order: match command.order {
                a2_battle::Order::FocusTarget(target) => CommandOrder::Target { target: html(name_of(source, target, links)) },
                a2_battle::Order::FocusPart(tag) => CommandOrder::Part { part: source.pack.tags[tag.index()].clone() },
                a2_battle::Order::RetreatAt(share) => CommandOrder::Retreat { share },
                a2_battle::Order::HoldRear => CommandOrder::Rear,
            },
        })
    }).collect();
    templates.render("battle/orders.html", context! {commands})
}

#[derive(Serialize)]
struct TidePoint {
    x: i64,
    y: i64,
    tick: u32,
    turn: bool,
    from: &'static str,
    to: &'static str,
}

fn tide(source: Source<'_>, templates: &dyn Templates) -> String {
    let until = source.log.events.last().map_or(1, |event| event.tick.max(1));
    let bound = source.pack.rules.tempo_tide_bound.max(1);
    let points: Vec<TidePoint> = source.log.events.iter().filter_map(|event| match event.kind {
        EventKind::TideChanged {from,to,..} => Some(TidePoint {
            x: 20+a2_base::fixed::mul_div(i64::from(event.tick),320,i64::from(until)),
            y: 42-a2_base::fixed::mul_div(i64::from(to),32,i64::from(bound)),
            tick: event.tick, turn: from*to < 0,
            from: a2_battle::tempo::TideBand::read(from, &source.pack.rules).words(),
            to: a2_battle::tempo::TideBand::read(to, &source.pack.rules).words(),
        }), _ => None,
    }).collect();
    templates.render("battle/tide.html", context! {points, until})
}

fn render_sheet(reading: &Reading<'_>, viewpoint: Viewpoint, links: &dyn Links, calc_links: &dyn Links, templates: &dyn Templates) -> String {
    let headline = narrate(reading, Tier::Headline, viewpoint);
    let summary = narrate(reading, Tier::Summary, viewpoint);
    let full = narrate(reading, Tier::Full, viewpoint);
    // Share the engine's opening projection between vitality accounting and the nerve ledger.
    let opened = reading.source.opening();
    let accounts = accounts(reading, &full, &opened);
    let quoted = Figures { links, amounts: &accounts.damage_values, counted: false, templates };
    let headline_repeats = headline.sentences.iter().any(|headline| {
        summary.sentences.iter().chain(full.sentences.iter()).any(|sentence| sentence.text == headline.text)
    });
    let headline_html = if headline_repeats { String::new() } else { headline.html(&quoted) };
    let opening_html = opening(reading.source, viewpoint, links, templates);
    let orders_html = orders(reading.source, viewpoint, links, templates);
    let tide_html = tide(reading.source, templates);
    let summary_html = summary.html(&quoted);
    let mut steps = Vec::new();
    let mut last_tick: Option<u32> = None;
    for (index, sentence) in full.sentences.iter().enumerate() {
        if !only_gauges(reading.source, sentence) {
            let span = reading.beats[sentence.beat as usize].span;
            let tick_gap = last_tick.map_or(0, |last| span.0.saturating_sub(last));
            last_tick = Some(last_tick.map_or(span.1, |last| last.max(span.1)));
            steps.push(html(step(reading, sentence, &accounts, tick_gap, viewpoint, links, calc_links, templates)));
        }
        for unsaid in &accounts.between[index] {
            let tick_gap = last_tick.map_or(0, |last| unsaid.first_tick.saturating_sub(last));
            steps.push(html(between_blows(reading.source, unsaid, tick_gap, links, templates)));
            last_tick = Some(last_tick.map_or(unsaid.last_tick, |last| last.max(unsaid.last_tick)));
        }
    }
    templates.render("battle/sheet.html", context! {
        show_headline => !headline_repeats, headline => html(headline_html),
        opening => html(opening_html), orders => html(orders_html), tide => html(tide_html),
        summary => html(summary_html), steps,
        ledger => html(ledger(reading, &opened, viewpoint, links, templates)),
    })
}
