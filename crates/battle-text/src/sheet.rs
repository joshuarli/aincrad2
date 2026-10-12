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

pub use crate::sheet_templates::{BUILT_IN_TEMPLATES, Templates, built_in, escape_into, html_environment};
use crate::sheet_templates::html;

use a2_battle::ids::*;
use a2_battle::record::EventKind;

use crate::explain::{self, Line};
use crate::mention::{self, Concept, Links, Mention};
use crate::naming;
use crate::narrate::{Narration, Sentence, Tier, narrate};
use crate::pack::TermKind;
use crate::reading::{Reading, Source, Viewpoint};

mod moves;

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
    escape_into(&mut out, text).expect("string write");
    out
}

/// One of the sheet's own words for a notion of the rules.
fn word(links: &dyn Links, concept: Concept, label: &str) -> String { links.link(Mention::Concept(concept), label) }

/// The recorded calculation of one blow: its stages in the pipeline's order, then what it caused, with the
/// movement of each combatant's gauges said in one line.
fn calc(lines: &[Line], source: Source<'_>, accounts: &Accounts, links: &dyn Links, templates: &dyn Templates) -> String {
    // The changes to one combatant's gauges after a blow are one line for them, not one for each change.
    let folded = explain::fold_gauge_moves(source, lines.to_vec(), source.pack.core.vitality);
    let lines = folded.as_slice();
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
/// blow; the same figure quoted again by the telling is only shown.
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

/// What a telling leaves to be said beside it: the damage that fell in the moments of each
/// sentence that no sentence tells, and how the fight's figures are spread.
struct Accounts {
    /// For each sentence, the damage that rides in its ledger.
    unsaid: Vec<Vec<Between>>,
    delivered: HashMap<EventId, i32>,
    damage_values: Vec<i32>,
    healing_values: Vec<i32>,
    /// Sizes of the gauge changes a viewpoint can see, sorted: a change is weighed against the fight's others.
    gauge_values: Vec<i32>,
}

/// Damage a telling does not say, to one combatant in one channel, over as many blows as fell in
/// the sentence's moments.
#[derive(Clone, Copy)]
struct Between {
    target: ActorId,
    channel: ChannelId,
    amount: i32,
    hits: u32,
    emphasis: DamageEmphasis,
}

/// A sentence tells the damage it gives a figure for: what its blows took, from whoever the figure
/// is about. Everything else that fell (every ordinary blow, a venom ticking, a bleed) rides in the
/// ledger of the sentence whose moments it fell in, one entry for each target and channel with the
/// number of blows it came to.
fn accounts(reading: &Reading<'_>, narration: &Narration, opening: &a2_battle::Battle<'_>, viewpoint: Viewpoint) -> Accounts {
    let source = reading.source;
    let delivered = vitality_delivered(source, opening);
    let mut told = HashSet::new();
    let mut amounts: Vec<i32> = Vec::new();
    for sentence in &narration.sentences {
        let about: Vec<ActorId> = sentence.spans.iter().filter_map(|span| match span.mention { Mention::Damage { target, amount } => { amounts.push(amount); Some(target) }, _ => None }).collect();
        if about.is_empty() { continue; }
        let beat = &reading.beats[sentence.beat as usize];
        let landed = beat.span.0;
        // Blows folded in from other moments ride in a sentence's evidence, but its figure is only for its own.
        // A move that struck several is one sentence over the beats of each blow.
        let own = |id: &EventId| beat.evidence.contains(id) || (beat.sweep.is_some() && source.index_of(*id).and_then(|index| reading.owner[index]).is_some_and(|owner| reading.beats[owner as usize].sweep == beat.sweep));
        for event in sentence.evidence.iter().filter(|id| own(id)).filter_map(|id| source.log.get(*id)) {
            if matches!(event.kind, EventKind::DamageApplied { target, .. } if event.tick == landed && about.contains(&target)) { told.insert(event.id); }
        }
    }
    // Where the ledger of a sentence is shown: sentences that only move a gauge are not shown, so their
    // ledgers ride with the nearest shown sentence before them, or after them when none comes first.
    let shown: Vec<bool> = narration.sentences.iter().map(|sentence| !only_gauges(source, sentence)).collect();
    let host = |index: usize| shown[..=index].iter().rposition(|shown| *shown).or_else(|| shown.iter().position(|shown| *shown));
    let mut tells: HashMap<EventId, usize> = HashMap::new();
    for (index, sentence) in narration.sentences.iter().enumerate() {
        for id in &sentence.evidence { tells.entry(*id).or_insert(index); }
    }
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
    let mut unsaid: Vec<Vec<Between>> = (0..narration.sentences.len()).map(|_| Vec::new()).collect();
    for event in &source.log.events {
        let EventKind::DamageApplied { target, channel, .. } = event.kind else { continue; };
        let amount = delivered[&event.id];
        if amount == 0 || told.contains(&event.id) || unsaid.is_empty() { continue; }
        // The sentence that tells the blow, or the one that tells what caused it (a venom's tick rides with the
        // sentence that put the venom on); failing both, the last sentence whose moments ended before it fell.
        let mut cause = Some(event.id);
        let mut told_by = None;
        for _ in 0..12 {
            let Some(id) = cause else { break; };
            if let Some(index) = tells.get(&id) { told_by = Some(*index); break; }
            cause = source.log.get(id).and_then(|event| event.cause);
        }
        let after = told_by.unwrap_or_else(|| ended.partition_point(|(tick, _)| *tick <= event.tick).checked_sub(1).map_or(0, |index| ended[index].1));
        let Some(after) = host(after) else { continue; };
        match unsaid[after].iter_mut().find(|known| (known.target, known.channel) == (target, channel)) {
            Some(entry) => { entry.amount += amount; entry.hits += 1; }
            None => unsaid[after].push(Between { target, channel, amount, hits: 1, emphasis: DamageEmphasis::Usual }),
        }
    }
    amounts.extend(unsaid.iter().flatten().map(|entry| entry.amount));
    amounts.sort_unstable();
    for entry in unsaid.iter_mut().flatten() { entry.emphasis = damage_emphasis(&amounts, entry.amount); }
    let mut healing_values: Vec<i32> = source.log.events.iter().filter_map(|event| match event.kind {
        EventKind::GaugeChanged { gauge, from, to, .. } if gauge == source.pack.core.vitality && to > from => Some(to - from),
        _ => None,
    }).collect();
    healing_values.sort_unstable();
    let mut gauge_values: Vec<i32> = source.log.events.iter().filter_map(|event| match event.kind {
        EventKind::GaugeChanged { actor, gauge, from, to } if gauge != source.pack.core.vitality && !matches!(viewpoint, Viewpoint::Participant(who) if who != actor) => Some((to - from).abs()),
        _ => None,
    }).collect();
    gauge_values.sort_unstable();
    Accounts { unsaid, delivered, damage_values: amounts, healing_values, gauge_values }
}

/// A combatant as the narration names them ("Ren", "the second kobold"), as markup, for a page that
/// speaks of the same combatants beside the telling.
pub fn combatant_name(reading: &Reading<'_>, actor: ActorId, links: &dyn Links) -> String { name_of(reading.source, actor, links) }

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

/// Whether a change to a gauge reads as good, bad, or neither. Stress and shock are pain taken,
/// and rage is harm, so each of those reads bad whichever way it moves; heat and moisture are
/// neither good nor bad; patience is always good. Everything else is good when it rises and bad when it falls.
/// TEMPORARY: the gauges are named here because the battle pack does not yet record tone. Remove
/// this list when gauge tone is read from the pack.
fn gauge_tone(source: Source<'_>, gauge: GaugeId, from: i32, to: i32) -> &'static str {
    let core = &source.pack.core;
    match source.pack.gauges[gauge.index()].name.as_str() {
        "rage" => "bad",
        "heat" | "moisture" => "neutral",
        "patience" => "good",
        _ if Some(gauge) == core.stress || Some(gauge) == core.shock => if to > from {"bad"} else {"good"},
        _ => if to > from {"good"} else {"bad"},
    }
}

/// One gauge's net change for one entity in a sentence.
#[derive(Serialize)]
struct GaugeChip {
    stress: bool,
    cause: String,
    gauge: Value,
    change: String,
    emphasis: &'static str,
    tone: &'static str,
}

/// The entities whose gauges all moved the same way in a sentence, shown once with what moved.
/// A raid's whole party made to feel the same thing is one group, not a chip for each member.
#[derive(Serialize)]
struct GaugeGroup {
    actors: Vec<Value>,
    /// How many more entities moved the same way than are named.
    more: usize,
    /// Vitality lost in the sentence's moments, a chip for each channel it fell in.
    damage: Vec<DamageChip>,
    chips: Vec<GaugeChip>,
}

/// Entities named in a group before the rest are counted.
const GROUP_NAMES: usize = 3;

#[derive(Serialize)]
struct DamageChip {
    channel: Value,
    amount: i32,
    /// How many blows the amount came to.
    hits: u32,
    emphasis: &'static str,
}

/// The tide before and after the change, each as the side ahead and how far: "Even", or
/// "Party pressing" and the like. The label says whether the lead changed hands.
#[derive(Serialize)]
struct TideChip {
    label: &'static str,
    from: String,
    to: String,
}


/// A sentence's gauge changes, grouped by entity: one entity's changes to one gauge are
/// their net change, and entities that moved the same gauges the same amounts share a group.
fn chips(reading: &Reading<'_>, sentence: &Sentence, damage: &[Between], accounts: &Accounts, viewpoint: Viewpoint, links: &dyn Links, templates: &dyn Templates) -> String {
    let source = reading.source;
    // Net change per (entity, gauge), in the order the entity first moved; the cause is the first move's.
    let mut nets: Vec<(ActorId, GaugeId, i32, i32, String)> = Vec::new();
    for event in sentence.evidence.iter().filter_map(|id| source.log.get(*id)) {
        let EventKind::GaugeChanged {actor,gauge,from,to} = event.kind else { continue; };
        if gauge == source.pack.core.vitality || matches!(viewpoint,Viewpoint::Participant(who) if who != actor) { continue; }
        match nets.iter_mut().find(|net| net.0 == actor && net.1 == gauge) {
            Some(net) => net.3 = to,
            None => nets.push((actor, gauge, from, to, event.cause.map_or(String::new(), |id| id.0.to_string()))),
        }
    }
    nets.retain(|net| net.2 != net.3);
    // Whoever lost vitality or moved a gauge: the biggest loser first, then the biggest mover; ties go to the lowest entity, then gauge.
    let lost = |actor: &ActorId| damage.iter().filter(|entry| entry.target == *actor).map(|entry| entry.amount).sum::<i32>();
    let mut actors: Vec<ActorId> = Vec::new();
    for entry in damage { if !actors.contains(&entry.target) { actors.push(entry.target); } }
    for net in &nets { if !actors.contains(&net.0) { actors.push(net.0); } }
    let biggest = |actor: &ActorId| nets.iter().filter(|net| net.0 == *actor).map(|net| (net.3 - net.2).abs()).max().unwrap_or(0);
    actors.sort_by_key(|actor| (std::cmp::Reverse(lost(actor)), std::cmp::Reverse(biggest(actor)), *actor));
    type Net = (ActorId, GaugeId, i32, i32, String);
    let moved = |actor: ActorId| {
        let mut mine: Vec<&Net> = nets.iter().filter(|net| net.0 == actor).collect();
        mine.sort_by_key(|net| (std::cmp::Reverse((net.3 - net.2).abs()), net.1));
        let mut hurt: Vec<&Between> = damage.iter().filter(|entry| entry.target == actor).collect();
        hurt.sort_by_key(|entry| (std::cmp::Reverse(entry.amount), entry.channel));
        (hurt, mine)
    };
    let mut groups: Vec<(Vec<ActorId>, Vec<&Between>, Vec<&Net>)> = Vec::new();
    for actor in actors {
        let (hurt, mine) = moved(actor);
        let same = |other_hurt: &Vec<&Between>, other: &Vec<&Net>| other.len() == mine.len() && other.iter().zip(&mine).all(|(a, b)| a.1 == b.1 && a.3 - a.2 == b.3 - b.2)
            // What each lost is their own to show, so no one who lost vitality is grouped with another.
            && other_hurt.is_empty() && hurt.is_empty();
        match groups.iter_mut().find(|(_, other_hurt, other)| same(other_hurt, other)) {
            Some((who, ..)) => who.push(actor),
            None => groups.push((vec![actor], hurt, mine)),
        }
    }
    let gauges: Vec<GaugeGroup> = groups.iter().map(|(who, hurt, held)| GaugeGroup {
        actors: who.iter().take(GROUP_NAMES).map(|actor| html(name_of(source, *actor, links))).collect(),
        more: who.len().saturating_sub(GROUP_NAMES),
        damage: hurt.iter().map(|entry| {
            let channel = naming::term(source, TermKind::Channel, u16::from(entry.channel.0), &source.pack.channels[entry.channel.index()].name);
            DamageChip { channel: html(links.link(Mention::Channel(entry.channel), &channel)), amount: entry.amount, hits: entry.hits, emphasis: entry.emphasis.name() }
        }).collect(),
        chips: held.iter().map(|(_, gauge, from, to, cause)| {
            let name = naming::term(source, TermKind::Gauge, u16::from(gauge.0), &source.pack.gauges[gauge.index()].name);
            GaugeChip {
                stress: Some(*gauge) == source.pack.core.stress,
                tone: gauge_tone(source, *gauge, *from, *to),
                cause: cause.clone(),
                gauge: html(links.link(Mention::Gauge(*gauge), &name)),
                change: format!("{:+}", to-from),
                emphasis: damage_emphasis(&accounts.gauge_values, (to-from).abs()).name(),
            }
        }).collect(),
    }).collect();
    // The tide is worth a chip only when it leaves one band for another; movement within a band reads as no change.
    let band = |tide| a2_battle::tempo::TideBand::read(tide, &source.pack.rules);
    let party = source.setup.combatants.first().map_or(0, |combatant| combatant.side.index());
    let leader = |value: i32| if (value > 0) == (party == 0) { "Party" } else { "Enemies" };
    let state = |value: i32| if band(value.abs()) == a2_battle::tempo::TideBand::Even { "Even".to_owned() } else { format!("{} {}", leader(value), band(value.abs()).words()) };
    let tide = sentence.evidence.iter().filter_map(|id| source.log.get(*id)).find_map(|event| match event.kind {
        EventKind::TideChanged {from,to,..} if band(from) != band(to) => Some(TideChip {
            label: if from*to < 0 { "Tide turns" } else { "Tide" },
            from: state(from), to: state(to),
        }), _ => None,
    });
    templates.render("battle/chips.html", context! {gauges => Value::from(minijinja::value::Serde(&gauges)), tide => Value::from(minijinja::value::Serde(&tide))})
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

/// A sentence as a step: the sentence, then the calculation behind it when it has one. A sentence
/// that tells several blows, whether one move reaching several targets or a series of attacks,
/// shows each calculation under whoever that blow targeted.
fn step(reading: &Reading<'_>, sentence: &Sentence, index: usize, accounts: &Accounts, tick_gap: u32, viewpoint: Viewpoint, links: &dyn Links, calc_links: &dyn Links, templates: &dyn Templates) -> String {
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
    let beside = chips(reading, sentence, &accounts.unsaid[index], accounts, viewpoint, links, templates);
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
        beat => sentence.beat, tick => beat.span.0, blows => Value::from(minijinja::value::Serde(&blows)),
        sentence => html(sentence_html), chips => html(beside),
    })
}

/// Tick gaps add visible breathing room without letting long pauses create huge blanks.
fn tick_spacing(ticks: u32) -> u32 { ticks.min(8) * 4 }

/// The fragment: a non-repeating headline and one
/// continuous timeline whose strikes carry their calculation under them.
pub fn sheet(reading: &Reading<'_>, viewpoint: Viewpoint, links: &dyn Links) -> String {
    sheet_with_templates(reading, viewpoint, links, built_in())
}

/// The same sheet using the caller's complete presentation asset set.
pub fn sheet_with_templates(reading: &Reading<'_>, viewpoint: Viewpoint, links: &dyn Links, templates: &dyn Templates) -> String {
    render_sheet(reading, viewpoint, links, links, templates)
}

/// The same fight sheet, leaving world references in calculations keyed until the page builds the
/// sheet. The page's reader replaces those markers with the ordinary links.
pub fn sheet_deferred(reading: &Reading<'_>, viewpoint: Viewpoint, links: &dyn DeferredLinks) -> String {
    sheet_deferred_with_templates(reading, viewpoint, links, built_in())
}

/// Deferred calculations using the caller's complete presentation asset set.
pub fn sheet_deferred_with_templates(reading: &Reading<'_>, viewpoint: Viewpoint, links: &dyn DeferredLinks, templates: &dyn Templates) -> String {
    let deferred = Deferred { links, templates };
    render_sheet(reading, viewpoint, links, &deferred, templates)
}

/// The round a tick falls in, counted from one: the unit the rounds of a fight's log are cut by.
pub fn round_of(tick: u32) -> u32 { moves::round_of(tick) }

/// The fight as rounds of moves, one to a line, for a page that draws its own headline and fighters.
pub fn rounds_with_templates(reading: &Reading<'_>, viewpoint: Viewpoint, links: &dyn Links, templates: &dyn Templates) -> String {
    moves::rounds(reading, viewpoint, links, links, templates)
}

/// The same rounds, leaving world references in calculations keyed until the page builds the sheet.
pub fn rounds_deferred_with_templates(reading: &Reading<'_>, viewpoint: Viewpoint, links: &dyn DeferredLinks, templates: &dyn Templates) -> String {
    let deferred = Deferred { links, templates };
    moves::rounds(reading, viewpoint, links, &deferred, templates)
}

/// A fighter's morale over the fight: where it entered, where it ended, and the most it
/// can hold. The caller draws it the same way it draws vitality.
pub struct NerveBar {
    pub actor: ActorId,
    pub start: i32,
    pub end: i32,
    pub max: i32,
}

/// The first recorded change supplies the entering gauge, which may precede the engine's
/// opening value. Every later change contributes to the ending value.
struct GaugeCourse {
    start: i32,
    end: i32,
}

/// Each fighter's morale at entry and exit, for the fight summary to draw beside vitality.
/// Empty when the pack tracks no morale; a participant sees only their own.
pub fn nerve_bars(reading:&Reading<'_>,viewpoint:Viewpoint)->Vec<NerveBar> {reading.source.pack.core.morale.map_or_else(Vec::new,|gauge|gauge_bars(reading,viewpoint,gauge))}

/// Stress is private to its owner; summaries derive entry/exit values from recorded changes.
pub fn stress_bars(reading:&Reading<'_>,viewpoint:Viewpoint)->Vec<NerveBar> {reading.source.pack.core.stress.map_or_else(Vec::new,|gauge|gauge_bars(reading,viewpoint,gauge))}

fn gauge_bars(reading:&Reading<'_>,viewpoint:Viewpoint,morale:GaugeId)->Vec<NerveBar> {
    let source=reading.source;
    let opening = source.opening();
    let mut courses: HashMap<ActorId, GaugeCourse> = HashMap::new();
    for event in &source.log.events {
        if let EventKind::GaugeChanged { actor, gauge, from, to } = event.kind {
            if gauge != morale { continue; }
            courses.entry(actor).or_insert(GaugeCourse { start: from, end: from }).end = to;
        }
    }
    opening.state().actors.iter()
        .filter(|fighter| fighter.gauges[morale.index()].present && !matches!(viewpoint, Viewpoint::Participant(who) if who != fighter.id))
        .map(|fighter| {
            let course = courses.get(&fighter.id);
            let start = course.map_or(fighter.gauges[morale.index()].cur, |course| course.start);
            NerveBar { actor: fighter.id, start, end: course.map_or(start, |course| course.end), max: fighter.gauges[morale.index()].max }
        }).collect()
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
    templates.render("battle/orders.html", context! {commands => Value::from(minijinja::value::Serde(&commands))})
}


/// The one-line headline of a fight, from the viewpoint, with its figures and names as the
/// caller's links make them. The page shows it above everything else it says of the fight.
pub fn headline_with_templates(reading: &Reading<'_>, viewpoint: Viewpoint, links: &dyn Links, templates: &dyn Templates) -> String {
    let headline = narrate(reading, Tier::Headline, viewpoint);
    let full = narrate(reading, Tier::Full, viewpoint);
    let opened = reading.source.opening();
    let accounts = accounts(reading, &full, &opened, viewpoint);
    let quoted = Figures { links, amounts: &accounts.damage_values, counted: false, templates };
    headline.html(&quoted)
}

/// How much a sheet of this fight shows: sentences of prose, and entries of damage that ride in their
/// ledgers (one for each target and channel in a sentence's moments).
pub fn row_counts(reading: &Reading<'_>, viewpoint: Viewpoint) -> (usize, usize) {
    let full = narrate(reading, Tier::Full, viewpoint);
    let accounts = accounts(reading, &full, &reading.source.opening(), viewpoint);
    let prose = full.sentences.iter().filter(|sentence| !only_gauges(reading.source, sentence)).count();
    (prose, accounts.unsaid.iter().map(Vec::len).sum())
}

fn render_sheet(reading: &Reading<'_>, viewpoint: Viewpoint, links: &dyn Links, calc_links: &dyn Links, templates: &dyn Templates) -> String {
    let full = narrate(reading, Tier::Full, viewpoint);
    let opened = reading.source.opening();
    let accounts = accounts(reading, &full, &opened, viewpoint);
    let orders_html = orders(reading.source, viewpoint, links, templates);
    let mut steps = Vec::new();
    let mut last_tick: Option<u32> = None;
    for (index, sentence) in full.sentences.iter().enumerate() {
        if only_gauges(reading.source, sentence) { continue; }
        let span = reading.beats[sentence.beat as usize].span;
        let tick_gap = last_tick.map_or(0, |last| span.0.saturating_sub(last));
        last_tick = Some(last_tick.map_or(span.1, |last| last.max(span.1)));
        steps.push(html(step(reading, sentence, index, &accounts, tick_gap, viewpoint, links, calc_links, templates)));
    }
    let stress:Vec<Value>=stress_bars(reading,viewpoint).into_iter().map(|bar|context! {actor=>html(name_of(reading.source,bar.actor,links)),start=>bar.start,end=>bar.end}).collect();
    let headline=headline_with_templates(reading,viewpoint,links,templates);
    templates.render("battle/sheet.html", context! {
        headline=>html(headline),stress,
        orders => html(orders_html),
        steps,
    })
}
