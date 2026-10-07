//! Explanation: an event and everything it caused, with the recorded calculation
//! behind each step. Nothing is recomputed here; every number comes from the Trace.
//! Combatants and equipment are named as the prose names them, and each name is a
//! mention a renderer may turn into a link. So is each term of the rules a line uses:
//! a status, a part, a gauge, the word for how a blow came out.

use a2_battle::ids::*;
use a2_battle::pack::{GuardKind, Tuned};
use a2_battle::record::{Condition, Degree, Detail, Event, EventKind, StatPart};

use crate::mention::{self, Concept, Links, Marked, Mention, Span, marked};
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

/// A part by its key in the body plan of whoever it belongs to.
fn part_name(source: Source<'_>, owner: ActorId, part: PartId) -> Marked {
    match source.entrant(owner) {
        Some(entrant) => Marked::mention(&source.pack.bodies[entrant.body.index()].parts[part.index()].name, Mention::Part { body: entrant.body, part }),
        None => format!("part {}", part.0).into(),
    }
}

fn degree_word(degree: Degree) -> Marked {
    match degree {
        Degree::Miss => Marked::concept("miss", Concept::Miss),
        Degree::Graze => Marked::concept("graze", Concept::Graze),
        Degree::Hit => Marked::concept("hit", Concept::Hit),
        Degree::Precise => Marked::concept("precise hit", Concept::Precise),
    }
}

fn guard_word(kind: GuardKind) -> Marked {
    match kind { GuardKind::Block => Marked::concept("block", Concept::Block), GuardKind::Parry => Marked::concept("parry", Concept::Parry) }
}

fn condition_word(condition: Condition) -> Marked {
    match condition {
        Condition::Sound => Marked::concept("sound", Concept::Sound),
        Condition::Wounded => Marked::concept("wounded", Concept::Wounded),
        Condition::Crippled => Marked::concept("crippled", Concept::Crippled),
        Condition::Gone => Marked::concept("gone", Concept::Gone),
    }
}

/// A word that names one of the gauges or stats the engine itself reads, where the pack has it.
fn gauge_word(word: &str, gauge: Option<GaugeId>) -> Marked { Marked::maybe(word, gauge.map(Mention::Gauge)) }
fn stat_word(word: &str, stat: Option<StatId>) -> Marked { Marked::maybe(word, stat.map(Mention::Stat)) }

/// A terse, literal description of an event: what happened, in the engine's terms. Each
/// term of the rules it uses is a mention of that term.
pub fn describe(source: Source<'_>, event: &Event) -> Marked {
    let pack = source.pack;
    let who = |actor: ActorId| name(source, actor);
    let ability = |ability: AbilityId| Marked::mention(&pack.abilities[ability.index()].name, Mention::Ability(ability));
    let piece = |actor: ActorId, used: EquipmentId| equipment(source, used, &[actor]);
    let part = |owner: ActorId, part: PartId| part_name(source, owner, part);
    let status = |status: StatusId| Marked::mention(&pack.statuses[status.index()].name, Mention::Status(status));
    let wound = |wound: WoundId| Marked::mention(&pack.wounds[wound.index()].name, Mention::Wound(wound));
    let vitality = || gauge_word("vitality", Some(pack.core.vitality));
    match event.kind {
        EventKind::AttackResolved { attacker, target, ability: used, location, margin, degree } => marked!(who(attacker), " → ", who(target), " with ", ability(used), ": ", degree_word(degree), " (", Marked::concept("margin", Concept::Margin), format!(" {margin})"),
            location.map_or(Marked::default(), |struck| marked!(" at ", part(target, struck)))),
        EventKind::GuardResolved { defender, kind, held, absorbed, .. } => marked!(who(defender), " ", guard_word(kind), format!(" {}: absorbed {absorbed}", if held { "held" } else { "failed" })),
        EventKind::ArmorDamaged { actor, equipment, amount, broken, .. } => marked!(who(actor), "'s ", piece(actor, equipment), format!(" lost {amount} "), Marked::concept("integrity", Concept::Integrity), if broken { " and broke" } else { "" }),
        EventKind::DamageApplied { target, part: struck, channel, amount, vitality: lost, .. } => marked!(who(target), format!(" took {amount} "), Marked::mention(&pack.channels[channel.index()].name, Mention::Channel(channel)), " damage",
            struck.map_or(Marked::default(), |struck| marked!(" to ", part(target, struck))), ", ", vitality(), format!(" −{lost}")),
        EventKind::WoundCreated { target, part: struck, kind, severity } => marked!(who(target), " wounded: ", wound(kind), " on ", part(target, struck), " (", Marked::concept("severity", Concept::Severity), format!(" {severity})")),
        EventKind::PartConditionChanged { actor, part: changed, from, to } => marked!(who(actor), "'s ", part(actor, changed), ": ", condition_word(from), " → ", condition_word(to)),
        EventKind::PartSevered { actor, part: lost, .. } => marked!(who(actor), "'s ", part(actor, lost), " ", Marked::concept("severed", Concept::Severed)),
        EventKind::ItemDropped { actor, equipment, .. } => marked!(who(actor), " dropped ", piece(actor, equipment)),
        EventKind::ItemRecovered { actor, equipment, part: hand } => marked!(who(actor), " took ", piece(actor, equipment), " back up in ", part(actor, hand)),
        EventKind::EnteredHurt { actor, part: hurt, wound: old, prosthetic } => match (old, prosthetic) {
            (Some(old), _) => marked!(who(actor), " entered with an old ", wound(old), " on ", part(actor, hurt)),
            (None, Some(prosthetic)) => marked!(who(actor), " entered with ", Marked::mention(&pack.prosthetics[prosthetic.index()].name, Mention::Prosthetic(prosthetic)), " for ", part(actor, hurt)),
            (None, None) => marked!(who(actor), " entered without ", part(actor, hurt)),
        },
        EventKind::WeaponWorn { actor, equipment } => marked!(who(actor), "'s ", piece(actor, equipment), " is worn out"),
        EventKind::StatusApplied { actor, status: gained, stacks, .. } => marked!(who(actor), " gained ", status(gained), format!(" ×{stacks}")),
        EventKind::StatusExpired { actor, status: lost } => marked!(who(actor), " lost ", status(lost)),
        EventKind::ActionStarted { actor, ability: used, target, aim } => marked!(who(actor), " began ", ability(used), target.map_or(Marked::default(), |target| marked!(" at ", who(target))), aim.map_or(String::new(), |aim| format!(", aiming for {}", pack.tags[aim.index()]))),
        EventKind::ActionResolved { actor, ability: used } => marked!(who(actor), "'s ", ability(used), " resolved"),
        EventKind::ActionInterrupted { actor, ability: used, refund, .. } => marked!(who(actor), "'s ", ability(used), " was interrupted", if refund { " (refunded)" } else { "" }),
        EventKind::ActionIntentObserved { observer, source: watched, cue, specificity, ability: named, eta } => marked!(who(observer), " read ", Marked::mention(&pack.cues[cue.index()].name, Mention::Cue(cue)), " from ", who(watched), " at ", Marked::concept("specificity", Concept::Specificity), format!(" {specificity}"),
            named.map_or(Marked::default(), |named| marked!(", naming ", ability(named))), eta.map_or(Marked::default(), |eta| marked!(", landing at ", Marked::concept("tick", Concept::Tick), format!(" {eta}")))),
        EventKind::Downed { actor, .. } => marked!(who(actor), " ", Marked::maybe("went down", pack.core.downed.map(Mention::Status))),
        EventKind::Died { actor, .. } => marked!(who(actor), " ", Marked::concept("died", Concept::Death)),
        EventKind::GaugeChanged { actor, gauge, from, to } => marked!(who(actor), "'s ", Marked::mention(&pack.gauges[gauge.index()].name, Mention::Gauge(gauge)), format!(": {from} → {to}")),
        EventKind::Opening { kind, distance, approaches, .. } => format!("{}: {} against {}, {distance} bands apart", kind.words(), approaches[0].words(), approaches[1].words()).into(),
        EventKind::FirstMove { actor, at, .. } => marked!(who(actor), format!(" could first act at moment {at}")),
        EventKind::Deed { actor, target, kind } => if actor == target { marked!(who(actor), " ", deed_done(kind)) } else { marked!(who(actor), " ", deed_done(kind), " ", who(target)) },
        EventKind::TideChanged { from, to, by } => marked!(format!("the run of play went from {} to {}", a2_battle::tempo::TideBand::read(from, &pack.rules).words(), a2_battle::tempo::TideBand::read(to, &pack.rules).words()),
            by.map_or(Marked::default(), |by| marked!(", by ", who(by)))),
        EventKind::SecondWind { actor, amount } => marked!(who(actor), format!(" found a second wind (+{amount})")),
        EventKind::NerveTest {actor,level,held,..} => marked!(who(actor),format!(" {} at stress level {level}",if held {"held"} else {"broke"})),
        EventKind::Switched {actor,partner,enemy,until,timely} => marked!(who(actor)," switched with ",who(partner)," against ",who(enemy),format!("; opening until {until}, {}",if timely {"in time"} else {"late"})),
        EventKind::Covered {actor,target,until} => marked!(who(actor)," covered ",who(target),format!(" until {until}")),
        // Whatever has no words of its own here is named by its kind, never shown as the engine stores it.
        _ => event.kind.key().replace('-', " ").into(),
    }
}

/// A deed of the fight as a verb its doer takes: "drew first blood on", "rallied".
fn deed_done(deed: a2_battle::tempo::Deed) -> &'static str {
    use a2_battle::tempo::Deed;
    match deed {
        Deed::FirstBlood => "drew first blood on", Deed::TellingBlow => "landed a telling blow on", Deed::FoeFelled => "felled", Deed::PartBroken => "crippled a part of",
        Deed::TurnedAside => "turned aside a blow from", Deed::Interrupted => "interrupted", Deed::Rescued => "rescued", Deed::Abandoned => "abandoned",
        Deed::ExpectedPhase => "was ready for the change in", Deed::UnknownPhase => "was caught out by the change in", Deed::Rallied => "rallied", Deed::Taunted => "taunted", Deed::Switched => "struck through a switch into", Deed::Held => "held under strain beside",
    }
}
/// The same deed as the thing witnessed: "first blood", "a rally".
fn deed_seen(deed: a2_battle::tempo::Deed) -> &'static str {
    use a2_battle::tempo::Deed;
    match deed {
        Deed::FirstBlood => "first blood", Deed::TellingBlow => "a telling blow", Deed::FoeFelled => "a foe felled", Deed::PartBroken => "a part crippled",
        Deed::TurnedAside => "a blow turned aside", Deed::Interrupted => "a move interrupted", Deed::Rescued => "a rescue", Deed::Abandoned => "an abandonment",
        Deed::ExpectedPhase => "a change they were ready for", Deed::UnknownPhase => "a change that caught them out", Deed::Rallied => "a rally", Deed::Taunted => "a taunt", Deed::Switched => "a switch landed", Deed::Held => "nerve held under strain",
    }
}

fn stat_parts(source: Source<'_>, owner: ActorId, parts: &[StatPart]) -> Marked {
    let pack = source.pack;
    let mut said = Marked::default();
    for (index, part) in parts.iter().enumerate() {
        if index > 0 { said.push(", "); }
        said.push(match *part {
            StatPart::Base(value) => format!("base {value}").into(),
            StatPart::Attribute(attribute, value) => marked!(Marked::mention(&pack.attributes[attribute.index()], Mention::Attribute(attribute)), format!(" {value:+}")),
            StatPart::Stat(stat, value) => marked!(Marked::mention(&pack.stats[stat.index()].name, Mention::Stat(stat)), format!(" {value:+}")),
            StatPart::Capacity(capacity, share) => marked!("× ", Marked::mention(&pack.capacities[capacity.index()], Mention::Capacity(capacity)), format!(" {share}‰")),
            StatPart::Status(status, value) => marked!(Marked::mention(&pack.statuses[status.index()].name, Mention::Status(status)), format!(" {value:+}")),
            StatPart::Equipment(worn, value) => marked!(equipment(source, worn, &[owner]), format!(" {value:+}")),
            StatPart::Stance(stance, value) => marked!(Marked::mention(&pack.stances[stance.index()].name, Mention::Stance(stance)), format!(" {value:+}")),
            StatPart::Node(node, value) => format!("{} {value:+}", pack.spec_nodes[node.index()].name).into(),
            StatPart::Wound(value) => format!("wounds {value:+}").into(),
            StatPart::Stages(stages, step) => marked!(format!("{stages:+} "), Marked::concept("stages", Concept::Stage), format!(" of {step}‰")),
            StatPart::Clamp(value) => format!("clamped to {value}").into(),
        });
    }
    said
}

fn detail(source: Source<'_>, event: &Event, detail: &Detail) -> (&'static str, Marked) {
    let pack = source.pack;
    let evasion = || stat_word("evasion", pack.core.evasion);
    match detail {
        Detail::Nerve {actor,deed,weight,run_scale,leader_scale,feeling_scale,company_scale,bond_scale,delta} => ("nerve",marked!(name(source,*actor),format!(": {}, weight {weight};",deed_seen(*deed))+&format!(" run of play {run_scale}‰, leader {leader_scale}‰, personal stake {feeling_scale}‰, company {company_scale}‰, bond {bond_scale}‰ → {delta:+}"))),
        Detail::Reading { watcher, shift } => ("reading", marked!(name(source, *watcher), if *shift > 0 { " had the blow timed: " } else { " had it timed for another moment: " }, evasion(), format!(" {shift:+}"))),
        Detail::Stat { actor, stat, value, parts } => ("stat", marked!(name(source, *actor), "'s ", Marked::mention(&pack.stats[stat.index()].name, Mention::Stat(*stat)), format!(" = {value} ("), stat_parts(source, *actor, parts), ")")),
        Detail::Margin { attack, defense, posture, aim, perturbation, stream, margin, graze_band, precise_at, helpless } => ("margin", marked!(
            format!("attack {attack}"),
            if *aim != 0 { marked!(format!(" (after −{aim} for the "), Marked::concept("called shot", Concept::CalledShot), ")") } else { Marked::default() },
            format!(" − defense {defense}"),
            if *helpless { marked!(" (", Marked::concept("helpless", Concept::Helpless), ": no avoidance)") } else { marked!(" (", evasion(), format!(" at {posture}‰ "), Marked::concept("posture", Concept::Posture), ")") },
            " + ", Marked::concept("perturbation", Concept::Perturbation), format!(" {perturbation:+} [stream {}/actor {}/counter {}] = {margin}; ", stream.0, stream.1, stream.2),
            Marked::concept("miss", Concept::Miss), format!(" below {}, ", -graze_band), Marked::concept("graze", Concept::Graze), " below 0, ", Marked::concept("precise", Concept::Precise), format!(" from {precise_at}"))),
        Detail::Location { roll, total, part, aimed } => {
            let owner = match event.kind { EventKind::AttackResolved { target, .. } => Some(target), _ => None };
            ("location", marked!(format!("roll {roll} of {total} → "), owner.map_or_else(|| format!("part {}", part.0).into(), |owner| part_name(source, owner, *part)), aimed.map_or(String::new(), |aim| format!(" (aimed at {})", pack.tags[aim.index()]))))
        }
        Detail::Guard { kind, guard, attack, absorbed, stamina, poise } => ("guard", marked!(guard_word(*kind), format!(": guard {guard} against attack {attack}; absorbed {absorbed}, cost {stamina} "), gauge_word("stamina", pack.core.stamina), format!(" and {poise} "), gauge_word("poise", pack.core.poise))),
        Detail::Armor { equipment: worn, coverage, roll, covered, protection, absorbed, through, ablated } => {
            // Armor is met by whoever the blow struck.
            let struck: Vec<ActorId> = match event.kind { EventKind::DamageApplied { target, .. } | EventKind::ArmorDamaged { actor: target, .. } => vec![target], _ => Vec::new() };
            let worn = equipment(source, *worn, &struck);
            let met = marked!(worn, ": ", Marked::concept("coverage", Concept::Coverage), format!(" {coverage}‰, roll {roll} → "));
            ("armor", if *covered {
                marked!(met, "covered; ", Marked::concept("protection", Concept::Protection), format!(" {protection}, absorbed {absorbed}, {through} through, piece −{ablated}"))
            } else { marked!(met, format!("found the gap; {through} through")) })
        }
        Detail::Barrier { absorbed } => ("barrier", format!("absorbed {absorbed}").into()),
        Detail::Penetration { power, delivered, part_damage, vitality, transfer } => ("damage", marked!(format!("force {power} → {delivered} delivered ({part_damage} to the part, {transfer} carried through armor), "), gauge_word("vitality", Some(pack.core.vitality)), format!(" −{vitality}"))),
        Detail::Wound { depth, candidates, roll } => ("wound", marked!(Marked::concept("depth", Concept::Depth), format!(" {depth}‰ of the part; {candidates} eligible kind{}{}", if *candidates == 1 { "" } else { "s" }, roll.map_or(String::new(), |roll| format!(", variant roll {roll}"))))),
        Detail::Threshold { part, share, threshold } => {
            let owner = match event.kind { EventKind::DamageApplied { target, .. } => Some(target), _ => None };
            ("threshold", marked!(owner.map_or_else(|| format!("part {}", part.0).into(), |owner| part_name(source, owner, *part)), format!(" at {share}‰ of its "), Marked::concept("integrity", Concept::Integrity), format!(", past {threshold}‰")))
        }
        Detail::Capacity { capacity, from, to } => ("capacity", marked!(Marked::mention(&pack.capacities[capacity.index()], Mention::Capacity(*capacity)), format!(" {from} → {to}"))),
        Detail::Timing { base, rate, debt, ticks } => ("timing", marked!(format!("{base} "), Marked::concept("ticks", Concept::Tick), if *debt > 0 { marked!(format!(" + {debt} of "), gauge_word("stamina", pack.core.stamina), " debt") } else { Marked::default() }, " at ", stat_word("rate", Some(pack.core.rate)), format!(" {rate}‰ → {ticks}"))),
        Detail::Tuned { actor, node, what, amount } => ("node", marked!(name(source, *actor), format!("'s {}: {} {amount:+}", pack.spec_nodes[node.index()].name, match what {
            Tuned::Accuracy => "accuracy", Tuned::Power => "share of power, ‰", Tuned::Guard => "guard", Tuned::Evasion => "evasion", Tuned::Toll => "price of the guard, ‰", Tuned::Startup => "startup, ‰", Tuned::Care => "care, ‰",
        }))),
        Detail::Choice { rule, score, candidates } => ("choice", format!("{}{candidates} candidates", rule.map_or_else(|| format!("utility {score}; "), |rule| format!("rule {rule}; "))).into()),
    }
}

/// The notion a stage of the calculation stands for, for whoever labels the stage.
pub fn stage_concept(stage: &str) -> Option<Concept> {
    Some(match stage {
        "timing" => Concept::Timing, "choice" => Concept::Choice, "stat" => Concept::Stat, "reading" => Concept::Reading, "margin" => Concept::Margin,
        "location" => Concept::Location, "guard" => Concept::Guard, "armor" => Concept::Armor, "barrier" => Concept::Barrier, "damage" => Concept::Damage,
        "wound" => Concept::Wound, "threshold" => Concept::Threshold, "capacity" => Concept::Capacity,
        _ => return None,
    })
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
