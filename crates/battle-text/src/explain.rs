//! Explanation: an event and everything it caused, with the recorded calculation
//! behind each step. Nothing is recomputed here; every number comes from the Trace.
//! Combatants and equipment are named as the prose names them, and each name is a
//! mention a renderer may turn into a link. So is each term of the rules a line uses:
//! a status, a part, a gauge, the word for how a blow came out.

use a2_battle::ids::*;
use a2_battle::pack::{GuardKind, Tuned};
use a2_battle::record::{Condition, Degree, Detail, Event, EventKind, StatPart};

use crate::mention::{self, Concept, Links, Marked, Mention, Span};
use crate::explanation_templates::{self as templates, said};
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
        None => said!("text", "part", {id => part.0}),
    }
}

fn concept(word: &str, concept: Concept) -> Marked { Marked::concept(templates::word(word), concept) }

fn degree_word(degree: Degree) -> Marked {
    match degree {
        Degree::Miss => concept("miss", Concept::Miss),
        Degree::Graze => concept("graze", Concept::Graze),
        Degree::Hit => concept("hit", Concept::Hit),
        Degree::Precise => concept("precise_hit", Concept::Precise),
    }
}

fn guard_word(kind: GuardKind) -> Marked {
    match kind { GuardKind::Block => concept("block", Concept::Block), GuardKind::Parry => concept("parry", Concept::Parry) }
}

fn condition_word(condition: Condition) -> Marked {
    match condition {
        Condition::Sound => concept("sound", Concept::Sound),
        Condition::Wounded => concept("wounded", Concept::Wounded),
        Condition::Crippled => concept("crippled", Concept::Crippled),
        Condition::Gone => concept("gone", Concept::Gone),
    }
}

/// A word that names one of the gauges or stats the engine itself reads, where the pack has it.
fn gauge_word(word: &str, gauge: Option<GaugeId>) -> Marked { Marked::maybe(templates::word(word), gauge.map(Mention::Gauge)) }
fn stat_word(word: &str, stat: Option<StatId>) -> Marked { Marked::maybe(templates::word(word), stat.map(Mention::Stat)) }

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
    match event.kind {
        EventKind::AttackResolved { attacker, target, ability: used, location, margin, degree } => said!("event", "attack_resolved", {margin, has_location => location.is_some()},
            attacker => who(attacker), target => who(target), ability => ability(used), degree => degree_word(degree), margin_word => concept("margin", Concept::Margin), location => location.map_or(Marked::default(), |struck| part(target, struck))),
        EventKind::GuardResolved { defender, kind, held, absorbed, .. } => said!("event", "guard_resolved", {held, absorbed}, defender => who(defender), guard => guard_word(kind)),
        EventKind::ArmorDamaged { actor, equipment, amount, broken, .. } => said!("event", "armor_damaged", {amount, broken}, actor => who(actor), equipment => piece(actor, equipment), integrity => concept("integrity", Concept::Integrity)),
        EventKind::DamageApplied { target, part: struck, channel, amount, vitality, .. } => said!("event", "damage_applied", {amount, vitality, has_part => struck.is_some()},
            target => who(target), channel => Marked::mention(&pack.channels[channel.index()].name, Mention::Channel(channel)), part => struck.map_or(Marked::default(), |struck| part(target, struck)), vitality_word => gauge_word("vitality", Some(pack.core.vitality))),
        EventKind::WoundCreated { target, part: struck, kind, severity } => said!("event", "wound_created", {severity}, target => who(target), wound => wound(kind), part => part(target, struck), severity_word => concept("severity", Concept::Severity)),
        EventKind::PartConditionChanged { actor, part: changed, from, to } => said!("event", "part_condition_changed", {}, actor => who(actor), part => part(actor, changed), from => condition_word(from), to => condition_word(to)),
        EventKind::PartSevered { actor, part: lost, .. } => said!("event", "part_severed", {}, actor => who(actor), part => part(actor, lost), severed => concept("severed", Concept::Severed)),
        EventKind::ItemDropped { actor, equipment, .. } => said!("event", "item_dropped", {}, actor => who(actor), equipment => piece(actor, equipment)),
        EventKind::ItemRecovered { actor, equipment, part: hand } => said!("event", "item_recovered", {}, actor => who(actor), equipment => piece(actor, equipment), part => part(actor, hand)),
        EventKind::EnteredHurt { actor, part: hurt, wound: old, prosthetic } => match (old, prosthetic) {
            (Some(old), _) => said!("event", "entered_wounded", {}, actor => who(actor), wound => wound(old), part => part(actor, hurt)),
            (None, Some(prosthetic)) => said!("event", "entered_prosthetic", {}, actor => who(actor), prosthetic => Marked::mention(&pack.prosthetics[prosthetic.index()].name, Mention::Prosthetic(prosthetic)), part => part(actor, hurt)),
            (None, None) => said!("event", "entered_missing", {}, actor => who(actor), part => part(actor, hurt)),
        },
        EventKind::WeaponWorn { actor, equipment } => said!("event", "weapon_worn", {}, actor => who(actor), equipment => piece(actor, equipment)),
        EventKind::StatusApplied { actor, status: gained, stacks, .. } => said!("event", "status_applied", {stacks}, actor => who(actor), status => status(gained)),
        EventKind::StatusExpired { actor, status: lost, .. } => said!("event", "status_expired", {}, actor => who(actor), status => status(lost)),
        EventKind::ActionStarted { actor, ability: used, target, aim, .. } => said!("event", "action_started", {has_target => target.is_some(), has_aim => aim.is_some()}, actor => who(actor), ability => ability(used), target => target.map_or(Marked::default(), who), aim => aim.map_or(Marked::default(), |aim| pack.tags[aim.index()].clone().into())),
        EventKind::ActionResolved { actor, ability: used, .. } => said!("event", "action_resolved", {}, actor => who(actor), ability => ability(used)),
        EventKind::ActionInterrupted { actor, ability: used, refund, .. } => said!("event", "action_interrupted", {refund}, actor => who(actor), ability => ability(used)),
        EventKind::ActionIntentObserved { observer, source: watched, cue, specificity, ability: named, eta, .. } => said!("event", "action_intent_observed", {specificity, eta, has_ability => named.is_some()}, observer => who(observer), cue => Marked::mention(&pack.cues[cue.index()].name, Mention::Cue(cue)), source => who(watched), specificity_word => concept("specificity", Concept::Specificity), ability => named.map_or(Marked::default(), ability), tick => concept("tick", Concept::Tick)),
        EventKind::Downed { actor, .. } => said!("event", "downed", {}, actor => who(actor), downed => Marked::maybe(templates::word("downed"), pack.core.downed.map(Mention::Status))),
        EventKind::Died { actor, .. } => said!("event", "died", {}, actor => who(actor), died => concept("died", Concept::Death)),
        EventKind::GaugeChanged { actor, gauge, from, to } => said!("event", "gauge_changed", {from, to}, actor => who(actor), gauge => Marked::mention(&pack.gauges[gauge.index()].name, Mention::Gauge(gauge))),
        EventKind::Opening { kind, distance, approaches, .. } => said!("event", "opening", {distance, meeting => meeting_word(kind), first => approach_word(approaches[0]), second => approach_word(approaches[1])}),
        EventKind::FirstMove { actor, at, .. } => said!("event", "first_move", {at}, actor => who(actor)),
        EventKind::Deed { actor, target, kind } => said!("event", "deed", {deed => deed_word(kind, false), has_target => actor != target}, actor => who(actor), target => if actor == target { Marked::default() } else { who(target) }),
        EventKind::TideChanged { from, to, by } => said!("event", "tide_changed", {from => tide_word(a2_battle::tempo::TideBand::read(from, &pack.rules)), to => tide_word(a2_battle::tempo::TideBand::read(to, &pack.rules)), has_by => by.is_some()}, by => by.map_or(Marked::default(), who)),
        EventKind::SecondWind { actor, amount } => said!("event", "second_wind", {amount}, actor => who(actor)),
        EventKind::NerveTest { actor, level, held, .. } => said!("event", "nerve_test", {level, held}, actor => who(actor)),
        EventKind::Switched { actor, partner, enemy, until, timely } => said!("event", "switched", {until, timely}, actor => who(actor), partner => who(partner), enemy => who(enemy)),
        EventKind::Covered { actor, target, until } => said!("event", "covered", {until}, actor => who(actor), target => who(target)),
        // Whatever has no words of its own here is named by its kind, never shown as the engine stores it.
        _ => said!("event", "unnamed", {key => event.kind.key()}),
    }
}

pub(crate) fn deed_word(deed: a2_battle::tempo::Deed, witnessed: bool) -> &'static str {
    use a2_battle::tempo::Deed;
    let (done, seen) = match deed {
        Deed::FirstBlood => ("done_first_blood", "seen_first_blood"), Deed::TellingBlow => ("done_telling_blow", "seen_telling_blow"),
        Deed::FoeFelled => ("done_foe_felled", "seen_foe_felled"), Deed::PartBroken => ("done_part_broken", "seen_part_broken"),
        Deed::TurnedAside => ("done_turned_aside", "seen_turned_aside"), Deed::Interrupted => ("done_interrupted", "seen_interrupted"),
        Deed::Rescued => ("done_rescued", "seen_rescued"), Deed::Abandoned => ("done_abandoned", "seen_abandoned"),
        Deed::ExpectedPhase => ("done_expected_phase", "seen_expected_phase"), Deed::UnknownPhase => ("done_unknown_phase", "seen_unknown_phase"),
        Deed::Rallied => ("done_rallied", "seen_rallied"), Deed::Taunted => ("done_taunted", "seen_taunted"),
        Deed::Switched => ("done_switched", "seen_switched"), Deed::Held => ("done_held", "seen_held"),
    };
    templates::word(if witnessed { seen } else { done })
}

fn meeting_word(meeting: a2_battle::tempo::Meeting) -> &'static str {
    use a2_battle::tempo::Meeting;
    templates::word(match meeting { Meeting::Meeting => "meeting", Meeting::Drop(_) => "drop", Meeting::Ambush(_) => "ambush", Meeting::Blunder => "blunder" })
}
fn approach_word(approach: a2_battle::tempo::Approach) -> &'static str {
    use a2_battle::tempo::Approach;
    templates::word(match approach { Approach::Hunting => "hunting", Approach::Travelling => "travelling", Approach::Occupied => "occupied", Approach::LyingInWait => "lying_in_wait", Approach::Arrayed => "arrayed", Approach::Roused => "roused" })
}
fn tide_word(tide: a2_battle::tempo::TideBand) -> &'static str {
    use a2_battle::tempo::TideBand;
    templates::word(match tide { TideBand::Routed => "routed", TideBand::BackFoot => "back_foot", TideBand::Even => "even", TideBand::Pressing => "pressing", TideBand::Surging => "surging" })
}

fn stat_parts(source: Source<'_>, owner: ActorId, parts: &[StatPart]) -> Marked {
    let pack = source.pack;
    let fragments: Vec<(&str, Marked)> = parts.iter().map(|part| ("part", match *part {
        StatPart::Base(value) => said!("stat", "base", {value}),
        StatPart::Attribute(attribute, value) => said!("stat", "named", {value => format!("{value:+}")}, name => Marked::mention(&pack.attributes[attribute.index()], Mention::Attribute(attribute))),
        StatPart::Stat(stat, value) => said!("stat", "named", {value => format!("{value:+}")}, name => Marked::mention(&pack.stats[stat.index()].name, Mention::Stat(stat))),
        StatPart::Capacity(capacity, share) => said!("stat", "capacity", {share}, capacity => Marked::mention(&pack.capacities[capacity.index()], Mention::Capacity(capacity))),
        StatPart::Status(status, value) => said!("stat", "named", {value => format!("{value:+}")}, name => Marked::mention(&pack.statuses[status.index()].name, Mention::Status(status))),
        StatPart::Equipment(worn, value) => said!("stat", "named", {value => format!("{value:+}")}, name => equipment(source, worn, &[owner])),
        StatPart::Stance(stance, value) => said!("stat", "named", {value => format!("{value:+}")}, name => Marked::mention(&pack.stances[stance.index()].name, Mention::Stance(stance))),
        StatPart::Node(node, value) => said!("stat", "named", {value => format!("{value:+}"), }, name => pack.spec_nodes[node.index()].name.clone()),
        StatPart::Wound(value) => said!("stat", "wound", {value => format!("{value:+}")}),
        StatPart::Stages(stages, step) => said!("stat", "stages", {stages => format!("{stages:+}"), step}, stages_word => concept("stages", Concept::Stage)),
        StatPart::Clamp(value) => said!("stat", "clamp", {value}),
        StatPart::Species(species, value) => said!("stat", "named", {value => format!("{value:+}")}, name => Marked::mention(&pack.species[species.index()].name, Mention::Species(species))),
    })).collect();
    // Each list element keeps its own identity even though all came from the same kind of field.
    let tokens: Vec<String> = (0..fragments.len()).map(templates::fragment_token).collect();
    templates::render("stat", "joined", minijinja::context! {parts => tokens}, &fragments)
}

fn detail(source: Source<'_>, event: &Event, detail: &Detail) -> (&'static str, Marked) {
    let pack = source.pack;
    let evasion = || stat_word("evasion", pack.core.evasion);
    match detail {
        Detail::Nerve { actor, deed, weight, run_scale, leader_scale, feeling_scale, company_scale, bond_scale, delta } => ("nerve", said!("detail", "nerve", {deed => deed_word(*deed, true), weight, run_scale, leader_scale, feeling_scale, company_scale, bond_scale, delta => format!("{delta:+}")}, actor => name(source, *actor))),
        Detail::Reading { watcher, shift } => ("reading", said!("detail", "reading", {timed => *shift > 0, shift => format!("{shift:+}")}, watcher => name(source, *watcher), evasion => evasion())),
        Detail::Stat { actor, stat, value, parts } => ("stat", said!("detail", "stat", {value}, actor => name(source, *actor), stat => Marked::mention(&pack.stats[stat.index()].name, Mention::Stat(*stat)), parts => stat_parts(source, *actor, parts))),
        Detail::Margin { attack, defense, posture, aim, perturbation, stream, margin, graze_band, precise_at, helpless } => ("margin", said!("detail", "margin", {
            attack, defense, posture, aim, perturbation => format!("{perturbation:+}"), stream => stream.0, actor => stream.1, counter => stream.2, margin, miss_below => -graze_band, precise_at, helpless},
            called_shot => concept("called_shot", Concept::CalledShot), helpless_word => concept("helpless", Concept::Helpless), evasion => evasion(), posture_word => concept("posture", Concept::Posture), perturbation_word => concept("perturbation", Concept::Perturbation), miss => concept("miss", Concept::Miss), graze => concept("graze", Concept::Graze), precise => concept("precise", Concept::Precise))),
        Detail::Location { roll, total, part, aimed } => {
            let owner = match event.kind { EventKind::AttackResolved { target, .. } => Some(target), _ => None };
            ("location", said!("detail", "location", {roll, total, has_aimed => aimed.is_some()}, part => owner.map_or_else(|| said!("text", "part", {id => part.0}), |owner| part_name(source, owner, *part)), aimed => aimed.map_or(Marked::default(), |aim| pack.tags[aim.index()].clone().into())))
        }
        Detail::Guard { kind, guard, attack, absorbed, stamina, poise } => ("guard", said!("detail", "guard", {guard, attack, absorbed, stamina, poise}, kind => guard_word(*kind), stamina_word => gauge_word("stamina", pack.core.stamina), poise_word => gauge_word("poise", pack.core.poise))),
        Detail::Armor { equipment: worn, coverage, roll, covered, protection, absorbed, through, ablated } => {
            // Armor is met by whoever the blow struck.
            let struck: Vec<ActorId> = match event.kind { EventKind::DamageApplied { target, .. } | EventKind::ArmorDamaged { actor: target, .. } => vec![target], _ => Vec::new() };
            ("armor", said!("detail", "armor", {coverage, roll, covered, protection, absorbed, through, ablated}, equipment => equipment(source, *worn, &struck), coverage_word => concept("coverage", Concept::Coverage), protection_word => concept("protection", Concept::Protection)))
        }
        Detail::Barrier { absorbed } => ("barrier", said!("detail", "barrier", {absorbed})),
        Detail::Penetration { power, delivered, part_damage, vitality, transfer } => ("damage", said!("detail", "penetration", {power, delivered, part_damage, vitality, transfer}, vitality_word => gauge_word("vitality", Some(pack.core.vitality)))),
        Detail::Wound { depth, candidates, roll } => ("wound", said!("detail", "wound", {depth, candidates, roll}, depth_word => concept("depth", Concept::Depth))),
        Detail::Threshold { part, share, threshold } => {
            let owner = match event.kind { EventKind::DamageApplied { target, .. } => Some(target), _ => None };
            ("threshold", said!("detail", "threshold", {share, threshold}, part => owner.map_or_else(|| said!("text", "part", {id => part.0}), |owner| part_name(source, owner, *part)), integrity => concept("integrity", Concept::Integrity)))
        }
        Detail::Capacity { capacity, from, to } => ("capacity", said!("detail", "capacity", {from, to}, capacity => Marked::mention(&pack.capacities[capacity.index()], Mention::Capacity(*capacity)))),
        Detail::Timing { base, rate, debt, ticks } => ("timing", said!("detail", "timing", {base, rate, debt, ticks}, ticks_word => concept("ticks", Concept::Tick), stamina => gauge_word("stamina", pack.core.stamina), rate_word => stat_word("rate", Some(pack.core.rate)))),
        Detail::Tuned { actor, node, what, amount } => ("node", said!("detail", "tuned", {what => templates::word(match what {
            Tuned::Accuracy => "accuracy", Tuned::Power => "power", Tuned::Guard => "guard", Tuned::Evasion => "evasion", Tuned::Toll => "toll", Tuned::Startup => "startup", Tuned::Care => "care",
        }), amount => format!("{amount:+}")}, actor => name(source, *actor), node => pack.spec_nodes[node.index()].name.clone())),
        Detail::Choice { rule, score, candidates } => ("choice", said!("detail", "choice", {rule, score, candidates})),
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
    let mut lines = vec![Line::new(event, "event", said!("text", "event", {id => event.0, tick => events[start].tick}, description => describe(source, &events[start])))];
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
        lines.push(Line::new(caused.id, "event", said!("text", "event", {id => caused.id.0, tick => caused.tick}, description => describe(source, caused))));
    }
    lines
}

/// How many changes to a combatant's gauges a calculation lists line by line before it says them as one line for the combatant.
pub const GAUGE_MOVES: usize = 2;

/// The lines of a calculation with the changes to one combatant's gauges folded into one line for them: where a blow sets
/// morale, shock, rage and poise moving, and a bleed moves blood every few ticks to the end of the fight, the combatant's line
/// says each gauge once, from where it began to where it ended, in place of the first of its changes. The `spared` gauge is never
/// folded, for its changes are the damage and healing the sheet accounts for.
pub fn fold_gauge_moves(source: Source<'_>, lines: Vec<Line>, spared: GaugeId) -> Vec<Line> {
    let change = |line: &Line| match source.log.get(line.event).map(|event| event.kind) {
        Some(EventKind::GaugeChanged { actor, gauge, from, to }) if line.stage == "event" && gauge != spared => Some((actor, gauge, from, to)),
        _ => None,
    };
    // For each combatant, in the order they first move: where each of their gauges began and ended, how often it moved, and the lines that said so.
    struct Moves { actor: ActorId, gauges: Vec<(GaugeId, i32, i32, usize)>, at: Vec<usize> }
    let mut moved: Vec<Moves> = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let Some((actor, gauge, from, to)) = change(line) else { continue; };
        let moves = match moved.iter().position(|moves| moves.actor == actor) {
            Some(known) => &mut moved[known],
            None => { moved.push(Moves { actor, gauges: Vec::new(), at: Vec::new() }); moved.last_mut().expect("just pushed") }
        };
        moves.at.push(index);
        match moves.gauges.iter_mut().find(|(known, ..)| *known == gauge) {
            Some((_, _, end, count)) => { *end = to; *count += 1; }
            None => moves.gauges.push((gauge, from, to, 1)),
        }
    }
    let mut lines: Vec<Option<Line>> = lines.into_iter().map(Some).collect();
    for moves in moved.into_iter().filter(|moves| moves.at.len() >= GAUGE_MOVES) {
        let (first, last) = (lines[moves.at[0]].as_ref().expect("a combatant's lines are not yet taken").event, lines[moves.at[moves.at.len() - 1]].as_ref().expect("a combatant's lines are not yet taken").event);
        let (begun, ended) = (source.log.get(first).expect("a combatant's events are in the log").tick, source.log.get(last).expect("a combatant's events are in the log").tick);
        let mut gauges = Marked::default();
        for (position, (gauge, from, to, count)) in moves.gauges.iter().enumerate() {
            if position > 0 { gauges.push(", "); }
            gauges.push(said!("text", "gauge_move", {from, to, count}, gauge => Marked::mention(&source.pack.gauges[gauge.index()].name, Mention::Gauge(*gauge))));
        }
        let said = said!("text", "gauges_moved", {first => first.0, last => last.0, begun, ended}, actor => name(source, moves.actor), gauges => gauges);
        lines[moves.at[0]] = Some(Line::new(first, "event", said));
        for index in &moves.at[1..] { lines[*index] = None; }
    }
    lines.into_iter().flatten().collect()
}

pub fn text(lines: &[Line]) -> String {
    lines.iter().enumerate().map(|(index, line)| said!("text", "line", {stage => line.stage, padded_stage => format!("{:<9}", line.stage), id => line.event.0, first => index == 0}, text => line.text.clone()).as_str().to_owned()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_battle::pack::*;
    use a2_battle::record::Log;
    use a2_battle::setup::{Arena, Limits, Setup};
    use a2_battle::tempo::{Approach, Deed, Meeting, NoticeParts};
    use crate::dossier::{Dossier, PersonCard};
    use crate::pack::NarrationPack;

    #[test]
    fn authored_explanations_preserve_all_event_and_calculation_text_and_mentions() {
        let mut pack = BattlePack::default();
        pack.abilities.push(AbilityDef { name: "slash".into(), ..AbilityDef::default() });
        pack.channels.push(ChannelDef { name: "cut".into(), ..ChannelDef::default() });
        pack.gauges.push(GaugeDef { name: "vitality".into(), ..GaugeDef::default() });
        pack.stats.push(StatDef { name: "accuracy".into(), ..StatDef::default() });
        pack.statuses.push(StatusDef { name: "stunned".into(), ..StatusDef::default() });
        pack.wounds.push(WoundDef { name: "gash".into(), ..WoundDef::default() });
        pack.prosthetics.push(ProstheticDef { name: "peg".into(), ..ProstheticDef::default() });
        pack.cues.push(CueDef { name: "swing".into() });
        pack.stances.push(StanceDef { name: "guarded".into(), ..StanceDef::default() });
        pack.spec_nodes.push(SpecNodeDef { name: "careful \u{1f}0\u{1e}".into(), ..SpecNodeDef::default() });
        pack.equipment.push(EquipmentDef { name: "iron-sword".into(), slot: EquipSlot(0), kind: EquipKind::Armor(ArmorDef::default()), integrity: 10, encumbrance: 0, abilities: Vec::new(), modifiers: Vec::new(), tags: Vec::new(), natural: false, mirrors: None });
        pack.tags.push("arm \u{1f}0\u{1e}".into());
        pack.attributes.push("might".into());
        pack.capacities.push("grip".into());
        pack.core.stamina = Some(GaugeId(0));
        pack.core.poise = Some(GaugeId(0));
        pack.core.downed = Some(StatusId(0));
        pack.core.evasion = Some(StatId(0));
        let text = NarrationPack::default();
        let setup = Setup { seed: 1, limits: Limits { max_events: 100, max_ticks: 100 }, arena: Arena::default(), sides: Vec::new(), combatants: Vec::new(), script: Vec::new(), opening: None };
        let dossier = Dossier { people: vec![PersonCard { actor: ActorId(0), name: "ŉ <name> \u{1f}0\u{1e}".into(), ..PersonCard::default() }, PersonCard { actor: ActorId(1), name: "狼".into(), ..PersonCard::default() }], ..Dossier::default() };
        let log = Log::default();
        let source = Source { pack: &pack, text: &text, setup: &setup, dossier: &dossier, log: &log, trace: None };
        let a = ActorId(0);
        let b = ActorId(1);
        let mut events = vec![
            EventKind::BattleStarted,
            EventKind::AttackResolved { attacker: a, target: b, ability: AbilityId(0), location: None, margin: -3, degree: Degree::Miss },
            EventKind::AttackResolved { attacker: a, target: b, ability: AbilityId(0), location: Some(PartId(0)), margin: 0, degree: Degree::Graze },
            EventKind::AttackResolved { attacker: a, target: b, ability: AbilityId(0), location: Some(PartId(0)), margin: 2, degree: Degree::Hit },
            EventKind::AttackResolved { attacker: a, target: b, ability: AbilityId(0), location: Some(PartId(0)), margin: 5, degree: Degree::Precise },
            EventKind::PartConditionChanged { actor: a, part: PartId(0), from: Condition::Sound, to: Condition::Wounded },
            EventKind::PartConditionChanged { actor: a, part: PartId(0), from: Condition::Crippled, to: Condition::Gone },
            EventKind::PartSevered { actor: a, part: PartId(0), by: None },
            EventKind::ItemDropped { actor: a, equipment: EquipmentId(0), slot: EquipSlot(0) },
            EventKind::ItemRecovered { actor: a, equipment: EquipmentId(0), part: PartId(0) },
            EventKind::EnteredHurt { actor: a, part: PartId(0), wound: Some(WoundId(0)), prosthetic: Some(ProstheticId(0)) },
            EventKind::EnteredHurt { actor: a, part: PartId(0), wound: None, prosthetic: Some(ProstheticId(0)) },
            EventKind::EnteredHurt { actor: a, part: PartId(0), wound: None, prosthetic: None },
            EventKind::WeaponWorn { actor: a, equipment: EquipmentId(0) },
            EventKind::WoundCreated { target: b, part: PartId(0), kind: WoundId(0), severity: 2 },
            EventKind::StatusApplied { actor: a, status: StatusId(0), stacks: 3, by: None, scope: a2_battle::state::ControlScope::Body, until: 0 },
            EventKind::StatusExpired { actor: a, status: StatusId(0), scope: a2_battle::state::ControlScope::Body },
            EventKind::ActionResolved { actor: a, ability: AbilityId(0), source: a2_battle::record::ActionSource { instance: a2_battle::AbilityInstanceId(0), generation: a2_battle::SourceGeneration(0), clock: 0, part: None, hands: 0 } },
            EventKind::Downed { actor: a, by: None },
            EventKind::Died { actor: a, by: None },
            EventKind::GaugeChanged { actor: a, gauge: GaugeId(0), from: 10, to: 4 },
            EventKind::FirstMove { actor: a, approach: Approach::Hunting, quickness: 1, in_hand: 1, surprise: 0, at: 5 },
            EventKind::SecondWind { actor: a, amount: 4 },
            EventKind::Covered { actor: a, target: b, until: 7 },
        ];
        for flag in [false, true] {
            events.extend([
                EventKind::GuardResolved { defender: a, attacker: b, kind: if flag { GuardKind::Parry } else { GuardKind::Block }, held: flag, absorbed: 4 },
                EventKind::ArmorDamaged { actor: a, piece: EquipSlot(0), equipment: EquipmentId(0), amount: 3, broken: flag },
                EventKind::DamageApplied { target: b, by: Some(a), part: flag.then_some(PartId(0)), channel: ChannelId(0), amount: 5, vitality: 4 },
                EventKind::ActionStarted { actor: a, ability: AbilityId(0), target: flag.then_some(b), aim: flag.then_some(TagId(0)), source: a2_battle::record::ActionSource { instance: a2_battle::AbilityInstanceId(0), generation: a2_battle::SourceGeneration(0), clock: 0, part: None, hands: 0 } },
                EventKind::ActionInterrupted { actor: a, ability: AbilityId(0), by: None, refund: flag, source: a2_battle::record::ActionSource { instance: a2_battle::AbilityInstanceId(0), generation: a2_battle::SourceGeneration(0), clock: 0, part: None, hands: 0 }, started: EventId(0), reason: a2_battle::record::InterruptionReason::Interrupted },
                EventKind::ActionIntentObserved { observer: a, source: b, cue: CueId(0), specificity: 3, ability: flag.then_some(AbilityId(0)), eta: flag.then_some(0), detail: None, started: EventId(0) },
                EventKind::TideChanged { from: -3, to: 4, by: flag.then_some(a) },
                EventKind::NerveTest { actor: a, level: 2, entry: 1, mark: 2, held: flag },
                EventKind::Switched { actor: a, partner: b, enemy: b, until: 8, timely: flag },
            ]);
        }
        for (kind, approaches) in [
            (Meeting::Meeting, [Approach::Hunting, Approach::Travelling]),
            (Meeting::Drop(0), [Approach::Occupied, Approach::LyingInWait]),
            (Meeting::Ambush(1), [Approach::Arrayed, Approach::Roused]),
            (Meeting::Blunder, [Approach::Hunting, Approach::Arrayed]),
        ] { events.push(EventKind::Opening { kind, distance: 3, notice: [0, 0], parts: [NoticeParts { watch: 0, stealth: 0, approach: 0, hidden: 0, ground: 0, perturbation: 0, margin: 0 }; 2], approaches }); }
        let deeds = [Deed::FirstBlood, Deed::TellingBlow, Deed::FoeFelled, Deed::PartBroken, Deed::TurnedAside, Deed::Interrupted, Deed::Rescued, Deed::Abandoned, Deed::ExpectedPhase, Deed::UnknownPhase, Deed::Rallied, Deed::Taunted, Deed::Switched, Deed::Held];
        for kind in deeds { for target in [a, b] { events.push(EventKind::Deed { actor: a, target, kind }); } }
        let parts = vec![StatPart::Base(4), StatPart::Attribute(AttributeId(0), 2), StatPart::Stat(StatId(0), -1), StatPart::Capacity(CapacityId(0), 700), StatPart::Status(StatusId(0), -3), StatPart::Equipment(EquipmentId(0), 1), StatPart::Stance(StanceId(0), 0), StatPart::Node(SpecNodeId(0), 3), StatPart::Wound(-2), StatPart::Stages(2, 100), StatPart::Clamp(5)];
        let mut details = vec![
            Detail::Stat { actor: a, stat: StatId(0), value: 5, parts },
            Detail::Stat { actor: a, stat: StatId(0), value: 0, parts: Vec::new() },
            Detail::Guard { kind: GuardKind::Block, guard: 4, attack: 3, absorbed: 2, stamina: 1, poise: 0 },
            Detail::Barrier { absorbed: 4 },
            Detail::Penetration { power: 10, delivered: 8, part_damage: 5, vitality: 3, transfer: 2 },
            Detail::Threshold { part: PartId(0), share: 400, threshold: 500 },
            Detail::Capacity { capacity: CapacityId(0), from: 1000, to: 700 },
        ];
        for flag in [false, true] {
            details.extend([
                Detail::Reading { watcher: a, shift: if flag { 2 } else { -2 } },
                Detail::Margin { attack: 10, defense: 5, posture: 800, aim: if flag { 2 } else { 0 }, perturbation: -1, stream: (2, 3, 4), margin: 2, graze_band: 1, precise_at: 5, helpless: flag },
                Detail::Location { roll: 1, total: 3, part: PartId(0), aimed: flag.then_some(TagId(0)) },
                Detail::Armor { equipment: EquipmentId(0), coverage: 700, roll: 900, covered: flag, protection: 5, absorbed: 4, through: 2, ablated: 1 },
                Detail::Wound { depth: 500, candidates: if flag { 1 } else { 2 }, roll: flag.then_some(0) },
                Detail::Timing { base: 4, rate: 900, debt: if flag { 2 } else { 0 }, ticks: 5 },
                Detail::Choice { rule: flag.then_some(0), score: -3, candidates: 4 },
            ]);
        }
        for what in [Tuned::Accuracy, Tuned::Power, Tuned::Guard, Tuned::Evasion, Tuned::Toll, Tuned::Startup, Tuned::Care] { details.push(Detail::Tuned { actor: a, node: SpecNodeId(0), what, amount: 2 }); }
        for deed in deeds { details.push(Detail::Nerve { actor: a, deed, weight: 3, run_scale: 1000, leader_scale: 900, feeling_scale: 800, company_scale: 700, bond_scale: 600, delta: -2 }); }
        let mut snapshot = String::new();
        for kind in events {
            let event = Event { id: EventId(7), tick: 3, cause: None, kind };
            let (text, spans) = describe(source, &event).into_parts();
            snapshot.push_str(&format!("{}: {text:?} {spans:?}\n", event.kind.key()));
        }
        let event = Event { id: EventId(7), tick: 3, cause: None, kind: EventKind::BattleStarted };
        for recorded in details {
            let (stage, marked) = detail(source, &event, &recorded);
            let (text, spans) = marked.into_parts();
            snapshot.push_str(&format!("{stage}: {text:?} {spans:?}\n"));
        }
        let lines = vec![Line::new(EventId(7), "event", describe(source, &event)), Line::new(EventId(8), "margin", "attack 4".into()), Line::new(EventId(9), "event", describe(source, &event))];
        snapshot.push_str(&format!("plain: {:?}\n", super::text(&lines)));
        assert_eq!(snapshot, include_str!("../tests/explanation.txt"));
    }
}
