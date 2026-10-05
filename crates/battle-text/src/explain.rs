//! Explanation: an event and everything it caused, with the recorded calculation
//! behind each step. Nothing is recomputed here; every number comes from the Trace.
//! Combatants and equipment are named as the prose names them, and each name is a
//! mention a renderer may turn into a link.

use a2_battle::ids::*;
use a2_battle::record::{Degree, Detail, Event, EventKind, StatPart};

use crate::mention::{self, Links, Marked, Span, marked};
use crate::naming;
use crate::reading::Source;

/// One line of an explanation: the stage it belongs to and what was recorded.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Line {
    pub event: EventId,
    /// `event`, or the stage of the calculation: `stat`, `margin`, `location`, `guard`,
    /// `armor`, `barrier`, `damage`, `wound`, `threshold`, `capacity`, `timing`, `choice`.
    pub stage: &'static str,
    pub text: String,
    /// What stretches of `text` refer to, in order.
    pub spans: Vec<Span>,
}

impl Line {
    fn new(event: EventId, stage: &'static str, said: Marked) -> Line {
        let (text, spans) = said.into_parts();
        Line { event, stage, text, spans }
    }

    /// The line as HTML, each mention rendered by `links`.
    pub fn html(&self, links: &dyn Links) -> String { mention::render(&self.text, &self.spans, links) }
}

/// A combatant as the prose names them, so a calculation reads about the same people.
fn name(source: Source<'_>, actor: ActorId) -> Marked { naming::combatant(source, actor) }

/// A piece of equipment as the prose names it. `owners` are those it may belong to, most
/// likely first; the world knows a carried piece by the key the setup gave it.
fn equipment(source: Source<'_>, equipment: EquipmentId, owners: &[ActorId]) -> Marked {
    let provenance = owners.iter().map(|owner| naming::provenance(source, *owner, equipment)).find(|provenance| *provenance != 0).unwrap_or(0);
    naming::equipment(source, equipment, provenance)
}

fn part_name(source: Source<'_>, owner: ActorId, part: PartId) -> String {
    source.body(owner).map_or_else(|| format!("part {}", part.0), |body| body.parts[part.index()].name.clone())
}

/// A terse, literal description of an event: what happened, in the engine's terms.
pub fn describe(source: Source<'_>, event: &Event) -> Marked {
    let pack = source.pack;
    let who = |actor: ActorId| name(source, actor);
    let ability = |ability: AbilityId| pack.abilities[ability.index()].name.clone();
    let piece = |actor: ActorId, used: EquipmentId| equipment(source, used, &[actor]);
    match event.kind {
        EventKind::AttackResolved { attacker, target, ability: used, location, margin, degree } => marked!(who(attacker), " → ", who(target), format!(" with {}: {} (margin {margin}){}", ability(used),
            match degree { Degree::Miss => "miss", Degree::Graze => "graze", Degree::Hit => "hit", Degree::Precise => "precise hit" }, location.map_or(String::new(), |part| format!(" at {}", part_name(source, target, part))))),
        EventKind::GuardResolved { defender, kind, held, absorbed, .. } => marked!(who(defender), format!(" {:?} {}: absorbed {absorbed}", kind, if held { "held" } else { "failed" }).to_lowercase()),
        EventKind::ArmorDamaged { actor, equipment, amount, broken, .. } => marked!(who(actor), "'s ", piece(actor, equipment), format!(" lost {amount} integrity{}", if broken { " and broke" } else { "" })),
        EventKind::DamageApplied { target, part, channel, amount, vitality, .. } => marked!(who(target), format!(" took {amount} {} damage{}, vitality −{vitality}", pack.channels[channel.index()].name, part.map_or(String::new(), |part| format!(" to {}", part_name(source, target, part))))),
        EventKind::WoundCreated { target, part, kind, severity } => marked!(who(target), format!(" wounded: {} on {} (severity {severity})", pack.wounds[kind.index()].name, part_name(source, target, part))),
        EventKind::PartConditionChanged { actor, part, from, to } => marked!(who(actor), format!("'s {}: {from:?} → {to:?}", part_name(source, actor, part)).to_lowercase()),
        EventKind::PartSevered { actor, part, .. } => marked!(who(actor), format!("'s {} severed", part_name(source, actor, part))),
        EventKind::ItemDropped { actor, equipment, .. } => marked!(who(actor), " dropped ", piece(actor, equipment)),
        EventKind::ItemRecovered { actor, equipment, part } => marked!(who(actor), " took ", piece(actor, equipment), format!(" back up in {}", part_name(source, actor, part))),
        EventKind::EnteredHurt { actor, part, wound, prosthetic } => match (wound, prosthetic) {
            (Some(wound), _) => marked!(who(actor), format!(" entered with an old {} on {}", pack.wounds[wound.index()].name, part_name(source, actor, part))),
            (None, Some(prosthetic)) => marked!(who(actor), format!(" entered with {} for {}", pack.prosthetics[prosthetic.index()].name, part_name(source, actor, part))),
            (None, None) => marked!(who(actor), format!(" entered without {}", part_name(source, actor, part))),
        },
        EventKind::WeaponWorn { actor, equipment } => marked!(who(actor), "'s ", piece(actor, equipment), " is worn out"),
        EventKind::StatusApplied { actor, status, stacks, .. } => marked!(who(actor), format!(" gained {} ×{stacks}", pack.statuses[status.index()].name)),
        EventKind::StatusExpired { actor, status } => marked!(who(actor), format!(" lost {}", pack.statuses[status.index()].name)),
        EventKind::ActionStarted { actor, ability: used, target, aim } => marked!(who(actor), format!(" began {}", ability(used)), target.map_or(Marked::default(), |target| marked!(" at ", who(target))), aim.map_or(String::new(), |aim| format!(", aiming for {}", pack.tags[aim.index()]))),
        EventKind::ActionResolved { actor, ability: used } => marked!(who(actor), format!("'s {} resolved", ability(used))),
        EventKind::ActionInterrupted { actor, ability: used, refund, .. } => marked!(who(actor), format!("'s {} was interrupted{}", ability(used), if refund { " (refunded)" } else { "" })),
        EventKind::ActionIntentObserved { observer, source: watched, cue, specificity, ability: named, eta } => marked!(who(observer), format!(" read {} from ", pack.cues[cue.index()].name), who(watched), format!(" at specificity {specificity}{}{}",
            named.map_or(String::new(), |named| format!(", naming {}", ability(named))), eta.map_or(String::new(), |eta| format!(", landing at tick {eta}")))),
        EventKind::Downed { actor, .. } => marked!(who(actor), " went down"),
        EventKind::Died { actor, .. } => marked!(who(actor), " died"),
        EventKind::GaugeChanged { actor, gauge, from, to } => marked!(who(actor), format!("'s {}: {from} → {to}", pack.gauges[gauge.index()].name)),
        _ => format!("{}: {:?}", event.kind.key(), event.kind).into(),
    }
}

fn stat_parts(source: Source<'_>, owner: ActorId, parts: &[StatPart]) -> Marked {
    let pack = source.pack;
    let mut said = Marked::default();
    for (index, part) in parts.iter().enumerate() {
        if index > 0 { said.push(", "); }
        said.push(match *part {
            StatPart::Base(value) => format!("base {value}").into(),
            StatPart::Attribute(attribute, value) => format!("{} {value:+}", pack.attributes[attribute.index()]).into(),
            StatPart::Stat(stat, value) => format!("{} {value:+}", pack.stats[stat.index()].name).into(),
            StatPart::Capacity(capacity, share) => format!("× {} {share}‰", pack.capacities[capacity.index()]).into(),
            StatPart::Status(status, value) => format!("{} {value:+}", pack.statuses[status.index()].name).into(),
            StatPart::Equipment(worn, value) => marked!(equipment(source, worn, &[owner]), format!(" {value:+}")),
            StatPart::Stance(stance, value) => format!("{} {value:+}", pack.stances[stance.index()].name).into(),
            StatPart::Wound(value) => format!("wounds {value:+}").into(),
            StatPart::Stages(stages, step) => format!("{stages:+} stages of {step}‰").into(),
            StatPart::Clamp(value) => format!("clamped to {value}").into(),
        });
    }
    said
}

fn detail(source: Source<'_>, event: &Event, detail: &Detail) -> (&'static str, Marked) {
    let pack = source.pack;
    match detail {
        Detail::Reading { watcher, shift } => ("reading", if *shift > 0 { marked!(name(source, *watcher), format!(" had the blow timed: evasion {shift:+}")) } else { marked!(name(source, *watcher), format!(" had it timed for another moment: evasion {shift:+}")) }),
        Detail::Stat { actor, stat, value, parts } => ("stat", marked!(name(source, *actor), format!("'s {} = {value} (", pack.stats[stat.index()].name), stat_parts(source, *actor, parts), ")")),
        Detail::Margin { attack, defense, posture, aim, perturbation, stream, margin, graze_band, precise_at, helpless } => ("margin", format!(
            "attack {attack}{} − defense {defense}{} + perturbation {perturbation:+} [stream {}/actor {}/counter {}] = {margin}; miss below {}, graze below 0, precise from {precise_at}",
            if *aim != 0 { format!(" (after −{aim} for the called shot)") } else { String::new() },
            if *helpless { " (helpless: no avoidance)".to_owned() } else { format!(" (evasion at {posture}‰ posture)") }, stream.0, stream.1, stream.2, -graze_band).into()),
        Detail::Location { roll, total, part, aimed } => {
            let owner = match event.kind { EventKind::AttackResolved { target, .. } => Some(target), _ => None };
            ("location", format!("roll {roll} of {total} → {}{}", owner.map_or_else(|| format!("part {}", part.0), |owner| part_name(source, owner, *part)), aimed.map_or(String::new(), |aim| format!(" (aimed at {})", pack.tags[aim.index()]))).into())
        }
        Detail::Guard { kind, guard, attack, absorbed, stamina, poise } => ("guard", format!("{kind:?}: guard {guard} against attack {attack}; absorbed {absorbed}, cost {stamina} stamina and {poise} poise").to_lowercase().into()),
        Detail::Armor { equipment: worn, coverage, roll, covered, protection, absorbed, through, ablated } => {
            // Armor is met by whoever the blow struck.
            let struck: Vec<ActorId> = match event.kind { EventKind::DamageApplied { target, .. } | EventKind::ArmorDamaged { actor: target, .. } => vec![target], _ => Vec::new() };
            let worn = equipment(source, *worn, &struck);
            ("armor", if *covered {
                marked!(worn, format!(": coverage {coverage}‰, roll {roll} → covered; protection {protection}, absorbed {absorbed}, {through} through, piece −{ablated}"))
            } else { marked!(worn, format!(": coverage {coverage}‰, roll {roll} → found the gap; {through} through")) })
        }
        Detail::Barrier { absorbed } => ("barrier", format!("absorbed {absorbed}").into()),
        Detail::Penetration { power, delivered, part_damage, vitality, transfer } => ("damage", format!("force {power} → {delivered} delivered ({part_damage} to the part, {transfer} carried through armor), vitality −{vitality}").into()),
        Detail::Wound { depth, candidates, roll } => ("wound", format!("depth {depth}‰ of the part; {candidates} eligible kind{}{}", if *candidates == 1 { "" } else { "s" }, roll.map_or(String::new(), |roll| format!(", variant roll {roll}"))).into()),
        Detail::Threshold { part, share, threshold } => {
            let owner = match event.kind { EventKind::DamageApplied { target, .. } => Some(target), _ => None };
            ("threshold", format!("{} at {share}‰ of its integrity, past {threshold}‰", owner.map_or_else(|| format!("part {}", part.0), |owner| part_name(source, owner, *part))).into())
        }
        Detail::Capacity { capacity, from, to } => ("capacity", format!("{} {from} → {to}", pack.capacities[capacity.index()]).into()),
        Detail::Timing { base, rate, debt, ticks } => ("timing", format!("{base} ticks{} at rate {rate}‰ → {ticks}", if *debt > 0 { format!(" + {debt} of stamina debt") } else { String::new() }).into()),
        Detail::Choice { rule, score, candidates } => ("choice", format!("{}{candidates} candidates", rule.map_or_else(|| format!("utility {score}; "), |rule| format!("rule {rule}; "))).into()),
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
    let mut lines = vec![Line::new(event, "event", marked!(format!("#{} tick {} ", event.0, events[start].tick), describe(source, &events[start])))];
    if let Some(trace) = source.trace {
        let mut details: Vec<(usize, EventId, &'static str, Marked)> = Vec::new();
        for caused in events.iter().enumerate().filter(|(index, _)| included[*index]).map(|(_, event)| event) {
            for recorded in trace.for_event(caused.id) {
                let (stage, said) = detail(source, caused, recorded);
                details.push((STAGES.iter().position(|known| *known == stage).unwrap_or(STAGES.len()), caused.id, stage, said));
            }
        }
        details.sort_by_key(|(order, id, _, _)| (*order, *id));
        for (_, id, stage, said) in details { lines.push(Line::new(id, stage, said)); }
    }
    for (index, caused) in events.iter().enumerate().filter(|(index, _)| included[*index] && *index != start) {
        let _ = index;
        lines.push(Line::new(caused.id, "event", marked!(format!("#{} tick {} ", caused.id.0, caused.tick), describe(source, caused))));
    }
    lines
}

pub fn text(lines: &[Line]) -> String {
    lines.iter().enumerate().map(|(index, line)| if line.stage != "event" { format!("    {:<9} {}  (#{})\n", line.stage, line.text, line.event.0) } else if index == 0 { format!("{}\n", line.text) } else { format!("  → {}\n", line.text) }).collect()
}
