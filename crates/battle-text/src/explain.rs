//! Explanation: an event and everything it caused, with the recorded calculation
//! behind each step. Nothing is recomputed here; every number comes from the Trace.

use a2_battle::ids::*;
use a2_battle::record::{Degree, Detail, Event, EventKind, StatPart};

use crate::reading::Source;

/// One line of an explanation: the stage it belongs to and what was recorded.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Line {
    pub event: EventId,
    /// `event`, or the stage of the calculation: `stat`, `margin`, `location`, `guard`,
    /// `armor`, `barrier`, `damage`, `wound`, `threshold`, `capacity`, `timing`, `choice`.
    pub stage: &'static str,
    pub text: String,
}

fn name(source: Source<'_>, actor: ActorId) -> String {
    match source.dossier.person(actor) {
        Some(card) if !card.name.is_empty() => card.name.clone(),
        _ => source.species(actor).map_or_else(|| format!("actor {}", actor.0), |species| format!("{} {}", source.pack.species[species.index()].name, actor.0)),
    }
}

fn part_name(source: Source<'_>, owner: ActorId, part: PartId) -> String {
    source.body(owner).map_or_else(|| format!("part {}", part.0), |body| body.parts[part.index()].name.clone())
}

/// A terse, literal description of an event: what happened, in the engine's terms.
pub fn describe(source: Source<'_>, event: &Event) -> String {
    let pack = source.pack;
    let who = |actor: ActorId| name(source, actor);
    let ability = |ability: AbilityId| pack.abilities[ability.index()].name.clone();
    match event.kind {
        EventKind::AttackResolved { attacker, target, ability: used, location, margin, degree } => format!("{} → {} with {}: {} (margin {margin}){}", who(attacker), who(target), ability(used),
            match degree { Degree::Miss => "miss", Degree::Graze => "graze", Degree::Hit => "hit", Degree::Precise => "precise hit" }, location.map_or(String::new(), |part| format!(" at {}", part_name(source, target, part)))),
        EventKind::GuardResolved { defender, kind, held, absorbed, .. } => format!("{} {:?} {}: absorbed {absorbed}", who(defender), kind, if held { "held" } else { "failed" }).to_lowercase(),
        EventKind::ArmorDamaged { actor, equipment, amount, broken, .. } => format!("{}'s {} lost {amount} integrity{}", who(actor), pack.equipment[equipment.index()].name, if broken { " and broke" } else { "" }),
        EventKind::DamageApplied { target, part, channel, amount, vitality, .. } => format!("{} took {amount} {} damage{}, vitality −{vitality}", who(target), pack.channels[channel.index()].name, part.map_or(String::new(), |part| format!(" to {}", part_name(source, target, part)))),
        EventKind::WoundCreated { target, part, kind, severity } => format!("{} wounded: {} on {} (severity {severity})", who(target), pack.wounds[kind.index()].name, part_name(source, target, part)),
        EventKind::PartConditionChanged { actor, part, from, to } => format!("{}'s {}: {from:?} → {to:?}", who(actor), part_name(source, actor, part)).to_lowercase(),
        EventKind::PartSevered { actor, part, .. } => format!("{}'s {} severed", who(actor), part_name(source, actor, part)),
        EventKind::ItemDropped { actor, equipment, .. } => format!("{} dropped {}", who(actor), pack.equipment[equipment.index()].name),
        EventKind::ItemRecovered { actor, equipment, part } => format!("{} took {} back up in {}", who(actor), pack.equipment[equipment.index()].name, part_name(source, actor, part)),
        EventKind::EnteredHurt { actor, part, wound, prosthetic } => match (wound, prosthetic) {
            (Some(wound), _) => format!("{} entered with an old {} on {}", who(actor), pack.wounds[wound.index()].name, part_name(source, actor, part)),
            (None, Some(prosthetic)) => format!("{} entered with {} for {}", who(actor), pack.prosthetics[prosthetic.index()].name, part_name(source, actor, part)),
            (None, None) => format!("{} entered without {}", who(actor), part_name(source, actor, part)),
        },
        EventKind::WeaponWorn { actor, equipment } => format!("{}'s {} is worn out", who(actor), pack.equipment[equipment.index()].name),
        EventKind::StatusApplied { actor, status, stacks, .. } => format!("{} gained {} ×{stacks}", who(actor), pack.statuses[status.index()].name),
        EventKind::StatusExpired { actor, status } => format!("{} lost {}", who(actor), pack.statuses[status.index()].name),
        EventKind::ActionStarted { actor, ability: used, target, aim } => format!("{} began {}{}{}", who(actor), ability(used), target.map_or(String::new(), |target| format!(" at {}", who(target))), aim.map_or(String::new(), |aim| format!(", aiming for {}", pack.tags[aim.index()]))),
        EventKind::ActionResolved { actor, ability: used } => format!("{}'s {} resolved", who(actor), ability(used)),
        EventKind::ActionInterrupted { actor, ability: used, refund, .. } => format!("{}'s {} was interrupted{}", who(actor), ability(used), if refund { " (refunded)" } else { "" }),
        EventKind::ActionIntentObserved { observer, source: watched, cue, specificity, ability: named, eta } => format!("{} read {} from {} at specificity {specificity}{}{}", who(observer), pack.cues[cue.index()].name, who(watched),
            named.map_or(String::new(), |named| format!(", naming {}", ability(named))), eta.map_or(String::new(), |eta| format!(", landing at tick {eta}"))),
        EventKind::Downed { actor, .. } => format!("{} went down", who(actor)),
        EventKind::Died { actor, .. } => format!("{} died", who(actor)),
        EventKind::GaugeChanged { actor, gauge, from, to } => format!("{}'s {}: {from} → {to}", who(actor), pack.gauges[gauge.index()].name),
        _ => format!("{}: {:?}", event.kind.key(), event.kind),
    }
}

fn stat_parts(source: Source<'_>, parts: &[StatPart]) -> String {
    let pack = source.pack;
    parts.iter().map(|part| match *part {
        StatPart::Base(value) => format!("base {value}"),
        StatPart::Attribute(attribute, value) => format!("{} {value:+}", pack.attributes[attribute.index()]),
        StatPart::Stat(stat, value) => format!("{} {value:+}", pack.stats[stat.index()].name),
        StatPart::Capacity(capacity, share) => format!("× {} {share}‰", pack.capacities[capacity.index()]),
        StatPart::Status(status, value) => format!("{} {value:+}", pack.statuses[status.index()].name),
        StatPart::Equipment(equipment, value) => format!("{} {value:+}", pack.equipment[equipment.index()].name),
        StatPart::Stance(stance, value) => format!("{} {value:+}", pack.stances[stance.index()].name),
        StatPart::Wound(value) => format!("wounds {value:+}"),
        StatPart::Stages(stages, step) => format!("{stages:+} stages of {step}‰"),
        StatPart::Clamp(value) => format!("clamped to {value}"),
    }).collect::<Vec<_>>().join(", ")
}

fn detail(source: Source<'_>, event: &Event, detail: &Detail) -> (&'static str, String) {
    let pack = source.pack;
    match detail {
        Detail::Reading { watcher, shift } => ("reading", if *shift > 0 { format!("{} had the blow timed: evasion {shift:+}", name(source, *watcher)) } else { format!("{} had it timed for another moment: evasion {shift:+}", name(source, *watcher)) }),
        Detail::Stat { actor, stat, value, parts } => ("stat", format!("{}'s {} = {value} ({})", name(source, *actor), pack.stats[stat.index()].name, stat_parts(source, parts))),
        Detail::Margin { attack, defense, posture, aim, perturbation, stream, margin, graze_band, precise_at, helpless } => ("margin", format!(
            "attack {attack}{} − defense {defense}{} + perturbation {perturbation:+} [stream {}/actor {}/counter {}] = {margin}; miss below {}, graze below 0, precise from {precise_at}",
            if *aim != 0 { format!(" (after −{aim} for the called shot)") } else { String::new() },
            if *helpless { " (helpless: no avoidance)".to_owned() } else { format!(" (evasion at {posture}‰ posture)") }, stream.0, stream.1, stream.2, -graze_band)),
        Detail::Location { roll, total, part, aimed } => {
            let owner = match event.kind { EventKind::AttackResolved { target, .. } => Some(target), _ => None };
            ("location", format!("roll {roll} of {total} → {}{}", owner.map_or_else(|| format!("part {}", part.0), |owner| part_name(source, owner, *part)), aimed.map_or(String::new(), |aim| format!(" (aimed at {})", pack.tags[aim.index()]))))
        }
        Detail::Guard { kind, guard, attack, absorbed, stamina, poise } => ("guard", format!("{kind:?}: guard {guard} against attack {attack}; absorbed {absorbed}, cost {stamina} stamina and {poise} poise").to_lowercase()),
        Detail::Armor { equipment, coverage, roll, covered, protection, absorbed, through, ablated } => ("armor", if *covered {
            format!("{}: coverage {coverage}‰, roll {roll} → covered; protection {protection}, absorbed {absorbed}, {through} through, piece −{ablated}", pack.equipment[equipment.index()].name)
        } else { format!("{}: coverage {coverage}‰, roll {roll} → found the gap; {through} through", pack.equipment[equipment.index()].name) }),
        Detail::Barrier { absorbed } => ("barrier", format!("absorbed {absorbed}")),
        Detail::Penetration { power, delivered, part_damage, vitality, transfer } => ("damage", format!("force {power} → {delivered} delivered ({part_damage} to the part, {transfer} carried through armor), vitality −{vitality}")),
        Detail::Wound { depth, candidates, roll } => ("wound", format!("depth {depth}‰ of the part; {candidates} eligible kind{}{}", if *candidates == 1 { "" } else { "s" }, roll.map_or(String::new(), |roll| format!(", variant roll {roll}")))),
        Detail::Threshold { part, share, threshold } => {
            let owner = match event.kind { EventKind::DamageApplied { target, .. } => Some(target), _ => None };
            ("threshold", format!("{} at {share}‰ of its integrity, past {threshold}‰", owner.map_or_else(|| format!("part {}", part.0), |owner| part_name(source, owner, *part))))
        }
        Detail::Capacity { capacity, from, to } => ("capacity", format!("{} {from} → {to}", pack.capacities[capacity.index()])),
        Detail::Timing { base, rate, debt, ticks } => ("timing", format!("{base} ticks{} at rate {rate}‰ → {ticks}", if *debt > 0 { format!(" + {debt} of stamina debt") } else { String::new() })),
        Detail::Choice { rule, score, candidates } => ("choice", format!("{}{candidates} candidates", rule.map_or_else(|| format!("utility {score}; "), |rule| format!("rule {rule}; ")))),
    }
}

/// Order in which the stages of a blow are told: the pipeline's own order.
const STAGES: [&str; 12] = ["timing", "choice", "stat", "margin", "location", "guard", "armor", "barrier", "damage", "wound", "threshold", "capacity"];

/// Explains `event` and every event it caused, each with its recorded calculation.
/// Returns nothing when the event is not in the log.
pub fn explain(source: Source<'_>, event: EventId) -> Vec<Line> {
    let events = &source.log.events;
    let Some(start) = source.index_of(event) else { return Vec::new(); };
    let mut included = vec![false; events.len()];
    included[start] = true;
    // Causes precede effects, so one forward pass finds every descendant.
    for index in start + 1..events.len() {
        if let Some(cause) = events[index].cause.and_then(|cause| source.index_of(cause)) && included[cause] { included[index] = true; }
    }
    // The event itself, then the calculation in the pipeline's own order across everything
    // it caused, then the consequences as events.
    let mut lines = vec![Line { event, stage: "event", text: format!("#{} tick {} {}", event.0, events[start].tick, describe(source, &events[start])) }];
    if let Some(trace) = source.trace {
        let mut details: Vec<(usize, EventId, &'static str, String)> = Vec::new();
        for caused in events.iter().enumerate().filter(|(index, _)| included[*index]).map(|(_, event)| event) {
            for recorded in trace.for_event(caused.id) {
                let (stage, text) = detail(source, caused, recorded);
                details.push((STAGES.iter().position(|known| *known == stage).unwrap_or(STAGES.len()), caused.id, stage, text));
            }
        }
        details.sort_by_key(|(order, id, _, _)| (*order, *id));
        for (_, id, stage, text) in details { lines.push(Line { event: id, stage, text }); }
    }
    for (index, caused) in events.iter().enumerate().filter(|(index, _)| included[*index] && *index != start) {
        let _ = index;
        lines.push(Line { event: caused.id, stage: "event", text: format!("#{} tick {} {}", caused.id.0, caused.tick, describe(source, caused)) });
    }
    lines
}

pub fn text(lines: &[Line]) -> String {
    lines.iter().enumerate().map(|(index, line)| if line.stage != "event" { format!("    {:<9} {}  (#{})\n", line.stage, line.text, line.event.0) } else if index == 0 { format!("{}\n", line.text) } else { format!("  → {}\n", line.text) }).collect()
}
