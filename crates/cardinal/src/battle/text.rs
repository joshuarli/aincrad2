//! The battle-text compile target: phrasebook, battle storylets, verb tables, display
//! terms and weights, checked against the battle pack they describe.

use std::path::Path;

use a2_battle::pack::{BattlePack, GuardKind};
use a2_battle::record::{Condition, Degree, EVENT_KEYS};
use a2_battle_text::pack::*;
use a2_battle_text::storylet::{CastRole, MAX_ROLES, Pattern, Qualifier, Relation, Require, RoleSource, Storylet, StoryletKind, Temporal, anchor_slots};
use crate::error::{Error, Result};

use super::{At, PackNames, read_pack};
use crate::source::{SourceNode, write_lock};

#[path = "text_claims.rs"]
mod claims;

const CATEGORIES: &[&str] = &["verbs", "storylet"];
const SINGLETONS: &[&str] = &["settings", "weight", "term", "phrase"];
/// Phrase keys that are not event kinds: moments the composer itself recognizes.
const COMPOSED_KEYS: &[&str] = &["fight-shape", "exchange-run", "toll", "meanwhile", "held", "recall-saved-by", "recall-friend", "recall-maker", "recall-mender", "recall-scarred", "recall-wound", "recall-survivor"];

fn truth(at: At<'_>, value: &str) -> Result<bool> {
    match value { "true" | "yes" => Ok(true), "false" | "no" => Ok(false), other => Err(at.error(format!("expected true or false, found {other}"))) }
}

fn degree(at: At<'_>, value: &str) -> Result<Degree> {
    match value { "miss" => Ok(Degree::Miss), "graze" => Ok(Degree::Graze), "hit" => Ok(Degree::Hit), "precise" => Ok(Degree::Precise), other => Err(at.error(format!("unknown degree {other}"))) }
}

fn condition(at: At<'_>, value: &str) -> Result<Condition> {
    match value { "sound" => Ok(Condition::Sound), "wounded" => Ok(Condition::Wounded), "crippled" => Ok(Condition::Crippled), "gone" => Ok(Condition::Gone), other => Err(at.error(format!("unknown condition {other}"))) }
}

fn conditions(at: At<'_>, names: &PackNames<'_>, text: &str) -> Result<Vec<Cond>> {
    let mut conds = Vec::new();
    for pair in text.split_whitespace() {
        let (key, value) = pair.split_once('=').ok_or_else(|| at.error(format!("condition `{pair}` is not key=value")))?;
        conds.push(match key {
            "tide" => Cond::Tide(match value { "routed" => a2_battle::tempo::TideBand::Routed, "back-foot" => a2_battle::tempo::TideBand::BackFoot, "even" => a2_battle::tempo::TideBand::Even, "pressing" => a2_battle::tempo::TideBand::Pressing, "surging" => a2_battle::tempo::TideBand::Surging, other => return Err(at.error(format!("unknown tide band {other}"))) }),
            "turn" => Cond::Turn(truth(at,value)?),
            "nerve-break" => Cond::NerveBreak(match value {"hold"=>NerveBreak::Hold,"freeze"=>NerveBreak::Freeze,"run"=>NerveBreak::Run,"berserk"=>NerveBreak::Berserk,"drop"=>NerveBreak::Drop,other=>return Err(at.error(format!("unknown fight break {other}")))}),
            "opening" => Cond::Opening(match value {"meeting"=>OpeningKind::Meeting,"drop"=>OpeningKind::Drop,"ambush"=>OpeningKind::Ambush,"blunder"=>OpeningKind::Blunder,other=>return Err(at.error(format!("unknown opening {other}")))}),
            "nerve-held" => Cond::NerveHeld(truth(at,value)?),
            "timely" => Cond::Timely(truth(at,value)?),
            "shape" => Cond::Shape(match value { "wire-to-wire" => a2_battle_text::tempo::Shape::WireToWire, "comeback" => a2_battle_text::tempo::Shape::Comeback, "collapse" => a2_battle_text::tempo::Shape::Collapse, "see-saw" => a2_battle_text::tempo::Shape::SeeSaw, "grind" => a2_battle_text::tempo::Shape::Grind, "rout" => a2_battle_text::tempo::Shape::Rout, "ambush" => a2_battle_text::tempo::Shape::Ambush, other => return Err(at.error(format!("unknown fight shape {other}"))) }),
            "deed" => Cond::Deed(match value {"first-blood"=>a2_battle::tempo::Deed::FirstBlood,"telling-blow"=>a2_battle::tempo::Deed::TellingBlow,"foe-felled"=>a2_battle::tempo::Deed::FoeFelled,"part-broken"=>a2_battle::tempo::Deed::PartBroken,"turned-aside"=>a2_battle::tempo::Deed::TurnedAside,"interrupted"=>a2_battle::tempo::Deed::Interrupted,"rescued"=>a2_battle::tempo::Deed::Rescued,"abandoned"=>a2_battle::tempo::Deed::Abandoned,"expected-phase"=>a2_battle::tempo::Deed::ExpectedPhase,"unknown-phase"=>a2_battle::tempo::Deed::UnknownPhase,"rallied"=>a2_battle::tempo::Deed::Rallied,"taunted"=>a2_battle::tempo::Deed::Taunted,"switched"=>a2_battle::tempo::Deed::Switched,"held"=>a2_battle::tempo::Deed::Held,other=>return Err(at.error(format!("unknown deed {other}")))}),
            "channel" => Cond::Channel(a2_battle::ChannelId(names.pack.channels.iter().position(|channel| channel.name == value).ok_or_else(|| at.error(format!("unknown channel {value}")))? as u8)),
            "family" => Cond::Family(names.family(at, value)?),
            "ability-tag" => Cond::AbilityTag(names.tag(at, value)?),
            "ability" => Cond::Ability(names.ability(at, value)?),
            "part-tag" => Cond::PartTag(names.tag(at, value)?),
            "degree" => Cond::Degree(degree(at, value)?),
            "severity" => Cond::Severity(match value { "none" => 0, "light" => 1, "serious" | "deep" => 2, "grave" => 3, other => return Err(at.error(format!("unknown severity {other}"))) }),
            "wound" => Cond::Wound(names.wound(at, value)?),
            "status" => Cond::Status(a2_battle::StatusId(names.pack.statuses.iter().position(|status| status.name == value).ok_or_else(|| at.error(format!("unknown status {value}")))? as u16)),
            "stance" => Cond::Stance(a2_battle::StatusId(names.pack.statuses.iter().position(|status| status.name == value).ok_or_else(|| at.error(format!("unknown status {value}")))? as u16)),
            "heartening" => Cond::Heartening(truth(at, value)?),
            "unnerving" => Cond::Unnerving(truth(at, value)?),
            "mutual" => Cond::Mutual(truth(at, value)?),
            "bleeding" => Cond::Bleeding(truth(at, value)?),
            "blow" => Cond::Blow(truth(at, value)?),
            "casualties" => Cond::Casualties(truth(at, value)?),
            "ahead" => Cond::Ahead(truth(at, value)?),
            "condition" => Cond::Condition(match value { "wounded" => Condition::Wounded, "crippled" => Condition::Crippled, "gone" => Condition::Gone, other => return Err(at.error(format!("unknown condition {other}"))) }),
            "guard" => Cond::Guard(match value { "block" => GuardKind::Block, "parry" => GuardKind::Parry, other => return Err(at.error(format!("unknown guard {other}"))) }),
            "held" => Cond::Held(truth(at, value)?),
            "stopped" => Cond::Stopped(truth(at, value)?),
            "finisher" => Cond::Finisher(truth(at, value)?),
            "severed" => Cond::Severed(truth(at, value)?),
            "made" => Cond::Made(truth(at, value)?),
            "knows" => Cond::Knows(truth(at, value)?),
            "person" => Cond::Person(truth(at, value)?),
            "participant" => Cond::Participant(truth(at, value)?),
            "count-at-least" => Cond::CountAtLeast(value.parse().map_err(|_| at.error("count-at-least needs a number"))?),
            "duel" => Cond::Duel(truth(at, value)?),
            "species" => Cond::Species(names.species(at, value)?),
            "desperate" => Cond::Desperate(truth(at, value)?),
            "killed" => Cond::Killed(truth(at, value)?),
            "dropped" => Cond::Dropped(truth(at, value)?),
            "part-was" => Cond::PartWas(condition(at, value)?),
            "interruption" => Cond::Interruption(match value {
                "source-lost" => a2_battle::record::InterruptionReason::SourceLost,
                "target-lost" => a2_battle::record::InterruptionReason::TargetLost,
                "control-body" => a2_battle::record::InterruptionReason::Control(a2_battle::state::ControlScope::Body),
                "interrupted" => a2_battle::record::InterruptionReason::Interrupted,
                other => return Err(at.error(format!("unknown interruption reason {other}"))),
            }),
            "anatomy-change" => Cond::AnatomyChange(truth(at, value)?),
            "source-known" => Cond::SourceKnown(truth(at, value)?),
            "item-weapon" => Cond::ItemWeapon(truth(at, value)?),
            "destroyed" => Cond::Destroyed(truth(at, value)?),
            "sight" => Cond::Sight(truth(at, value)?),
            "source-hands-at-least" => Cond::SourceHandsAtLeast(value.parse().map_err(|_| at.error("source-hands-at-least needs a number"))?),
            "ending" => Cond::Ending(match value { "killed" => Ending::Killed, "routed" => Ending::Routed, "yielded" => Ending::Yielded, "spared" => Ending::Spared, "escaped" => Ending::Escaped, "stalemate" => Ending::Stalemate, other => return Err(at.error(format!("unknown ending {other}"))) }),
            other => return Err(at.error(format!("unknown condition {other}"))),
        });
    }
    Ok(conds)
}

/// Names a template can never use for a person, because they are holes of their own.
const HOLES: &[&str] = &["source-part", "source-clock", "live-heads", "working-heads", "live-eyes", "working-eyes", "part", "weapon", "item", "consumable", "prosthetic", "armor", "ability", "status", "wound", "verb", "cue", "count", "parties", "winners", "losers", "gauge", "fact", "maker", "mender", "damage", "amount", "channel", "degree", "ward", "states", "reached", "missed", "hurt-parts", "morale", "from", "to", "shape", "took-heart", "lost-heart", "rivals", "wounds", "first-side", "second-side", "the-fallen", "outcome", "leading-side", "other-side"];

/// Compiles one template. `people` are the person holes the key offers: an event kind's
/// role table, or the roles of the storylets a `present` key realizes.
fn template(at: At<'_>, key: &str, people: &[(&str, Role)], text: &str) -> Result<Template> {
    let mut pieces = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        if open > 0 { pieces.push(Piece::Text(rest[..open].to_owned())); }
        let close = rest[open..].find('}').ok_or_else(|| at.error(format!("unclosed hole in `{text}`")))? + open;
        let inner = &rest[open + 1..close];
        let (name, form) = inner.split_once('.').map_or((inner, None), |(name, form)| (name, Some(form)));
        let hole = match people.iter().find(|(alias, _)| *alias == name) {
            Some((_, role)) => Hole::Person(*role, match form {
                None => Form::Name,
                Some("they") => Form::They, Some("them") => Form::Them, Some("their") => Form::Their, Some("theirs") => Form::Theirs, Some("themself") => Form::Themself, Some("possessive") => Form::Possessive,
                Some(other) => return Err(at.error(format!("unknown form .{other} in `{text}`"))),
            }),
            None => {
                if form.is_some() { return Err(at.error(format!("`{{{inner}}}`: only people take a form, and `{name}` is not a role of {key}"))); }
                match name {
                    "source-part" => Hole::SourcePart, "source-clock" => Hole::SourceClock,
                    "live-heads" => Hole::LiveHeads, "working-heads" => Hole::WorkingHeads,
                    "live-eyes" => Hole::LiveEyes, "working-eyes" => Hole::WorkingEyes,
                    "shape" => Hole::Shape, "part" => Hole::Part, "weapon" => Hole::Weapon, "item" => Hole::Item, "consumable" => Hole::Consumable, "prosthetic" => Hole::Prosthetic, "armor" => Hole::Armor, "ability" => Hole::Ability, "status" => Hole::Status, "wound" => Hole::Wound,
                    "verb" => Hole::Verb, "cue" => Hole::Cue, "count" => Hole::Count, "parties" => Hole::Parties, "winners" => Hole::Winners, "losers" => Hole::Losers, "gauge" => Hole::Gauge, "fact" => Hole::Fact, "maker" => Hole::Maker, "mender" => Hole::Mender,
                    "damage" => Hole::Damage, "amount" => Hole::Amount, "channel" => Hole::Channel, "degree" => Hole::Degree, "ward" => Hole::Ward, "states" => Hole::States, "reached" => Hole::Reached, "missed" => Hole::Missed, "hurt-parts" => Hole::HurtParts, "morale" => Hole::Morale, "took-heart" => Hole::Heartened, "lost-heart" => Hole::Unnerved, "rivals" => Hole::Rivals, "wounds" => Hole::Wounds, "first-side" => Hole::FirstSide, "second-side" => Hole::SecondSide, "the-fallen" => Hole::Fallen, "outcome" => Hole::Outcome, "leading-side" => Hole::LeadingSide, "other-side" => Hole::OtherSide,
                    "from" => match key { "gauge-changed" => Hole::GaugeFrom, "moved" => Hole::BandFrom, _ => return Err(at.error(format!("`{{{inner}}}` has no meaning for {key}"))) },
                    "to" => match key { "gauge-changed" => Hole::GaugeTo, "moved" => Hole::BandTo, _ => return Err(at.error(format!("`{{{inner}}}` has no meaning for {key}"))) },
                    other => return Err(at.error(format!("unknown hole {{{other}}} for {key}; roles here: {}", people.iter().map(|(alias, _)| *alias).collect::<Vec<_>>().join(", ")))),
                }
            }
        };
        if !offered(key, hole) { return Err(at.error(format!("`{{{inner}}}` has nothing to say in a phrase for {key}"))); }
        pieces.push(Piece::Hole(hole));
        rest = &rest[close + 1..];
    }
    if rest.contains('}') { return Err(at.error(format!("stray `}}` in `{text}`"))); }
    if !rest.is_empty() { pieces.push(Piece::Text(rest.to_owned())); }
    if pieces.is_empty() { return Err(at.error("empty template")); }
    Ok(Template { pieces })
}

/// An event kind key, as an index into the kinds.
fn event_kind(at: At<'_>, key: &str) -> Result<u8> {
    EVENT_KEYS.iter().position(|known| *known == key).map(|index| index as u8).ok_or_else(|| at.error(format!("unknown event kind {key}")))
}

/// `on="<event kind>"` (or `kind=`) with an optional `where="<qualifier>"` that kind
/// supports and an optional `tagged="<ability tag>"` the event's technique must carry.
fn pattern(at: At<'_>, names: &PackNames<'_>, property: &str) -> Result<Pattern> {
    let key = at.need_str(property)?;
    let turned = key == "tide-turned";
    let key = if turned { "tide-changed" } else { key };
    let kind = event_kind(at, key)?;
    let qualifier = at.prop_str("where").map(|name| {
        let (_, qualifier) = Qualifier::NAMES.iter().find(|(known, _)| *known == name).ok_or_else(|| at.error(format!("unknown qualifier {name}; known: {}", Qualifier::NAMES.map(|(known, _)| known).join(", "))))?;
        if qualifier.kind() != key { return Err(at.error(format!("qualifier {name} applies to {} events, not {key}", qualifier.kind()))); }
        Ok(*qualifier)
    }).transpose()?.or(turned.then_some(Qualifier::Turned));
    let tagged = at.prop_str("tagged").map(|tag| names.tag(at, tag)).transpose()?;
    Ok(Pattern { kind, qualifier, tagged })
}

/// A storylet read from source, before its `present` key is known to have a phrase.
struct Draft<'a> {
    at: At<'a>,
    storylet: Storylet,
    present: &'a str,
    /// Names of the storylets this one replaces, resolved once every storylet is read.
    supersedes: Vec<&'a str>,
}

/// Reads one `storylet` node and checks everything that can be checked without the phrasebook.
fn storylet<'a>(source: &'a SourceNode, names: &PackNames<'_>) -> Result<Draft<'a>> {
    let at = At::top(source);
    at.allow(&["kind"], &["anchor", "role", "require", "before", "after", "within", "never", "weight", "present", "supersedes"])?;
    let name = source.name()?;
    match at.prop_str("kind") {
        Some("observe") => {}
        Some(later @ ("offer" | "event")) => return Err(at.error(format!("storylet kind `{later}` is not accepted yet: a battle narration pack compiles only `observe` storylets"))),
        Some(other) => return Err(at.error(format!("unknown storylet kind {other}; use observe"))),
        None => return Err(at.error("a storylet needs kind=\"observe\"")),
    }
    let anchor_at = at.kid("anchor")?.ok_or_else(|| at.error("a storylet needs an `anchor on=\"<event kind>\"`"))?;
    anchor_at.allow(&["on", "where", "tagged"], &[])?;
    let anchor = pattern(anchor_at, names, "on")?;
    let anchor_key = EVENT_KEYS[usize::from(anchor.kind)];

    let mut roles: Vec<CastRole> = Vec::new();
    for role in at.named("role") {
        role.allow(&["from", "of"], &[])?;
        let name = role.arg_str(0)?;
        if roles.len() == MAX_ROLES { return Err(role.error(format!("a storylet casts at most {MAX_ROLES} roles; `{name}` is one too many"))); }
        if name.is_empty() || name.contains('.') || HOLES.contains(&name) { return Err(role.error(format!("`{name}` cannot name a role: it is empty, holds a `.`, or is a hole of its own"))); }
        if roles.iter().any(|known| known.name == name) { return Err(role.error(format!("duplicate role {name}"))); }
        let unreachable = |why: String| role.error(format!("role `{name}` is not reachable from the anchor: {why}"));
        let earlier = || -> Result<u8> {
            let of = role.prop_str("of").ok_or_else(|| unreachable("it needs of=\"<a role declared before it>\"".to_owned()))?;
            roles.iter().position(|known| known.name == of).map(|index| index as u8).ok_or_else(|| unreachable(format!("`{of}` is not a role declared before it")))
        };
        let slots = anchor_slots(anchor_key);
        let from = match role.need_str("from")? {
            "event-actor" if slots[0] => RoleSource::EventActor,
            "event-target" if slots[1] => RoleSource::EventTarget,
            "event-other" if slots[2] => RoleSource::EventOther,
            source @ ("event-actor" | "event-target" | "event-other") => return Err(unreachable(format!("{anchor_key} events have no {source}"))),
            "ally-of" => RoleSource::AllyOf(earlier()?),
            "enemy-of" => RoleSource::EnemyOf(earlier()?),
            "side-with-drop" => RoleSource::OpeningAdvantage,
            side @ ("member-of-winning-side" | "member-of-losing-side") => {
                // Two roles each drawn from a whole side would pair everyone with everyone.
                if roles.iter().any(|known| matches!(known.from, RoleSource::WinningSide | RoleSource::LosingSide)) { return Err(unreachable("a second role cast from a whole side would be a cross product; cast it as ally-of or enemy-of an earlier role".to_owned())); }
                if side == "member-of-winning-side" { RoleSource::WinningSide } else { RoleSource::LosingSide }
            }
            other => return Err(role.error(format!("unknown role source {other}; known: event-actor, event-target, event-other, ally-of, enemy-of, member-of-winning-side, member-of-losing-side, side-with-drop"))),
        };
        if role.prop_str("of").is_some() && !matches!(from, RoleSource::AllyOf(_) | RoleSource::EnemyOf(_)) { return Err(role.error("only ally-of and enemy-of take of=")); }
        roles.push(CastRole { name: name.to_owned(), from });
    }
    let role_named = |at: At<'_>, property: &str| -> Result<u8> {
        let name = at.need_str(property)?;
        roles.iter().position(|known| known.name == name).map(|index| index as u8).ok_or_else(|| at.error(format!("unknown role {name}; this storylet casts: {}", roles.iter().map(|known| known.name.as_str()).collect::<Vec<_>>().join(", "))))
    };

    let mut requires = Vec::new();
    for require in at.named("require") {
        let predicate = require.arg_str(0)?;
        let of = |build: fn(u8) -> Require| -> Result<Require> { require.allow(&["of"], &[])?; Ok(build(role_named(require, "of")?)) };
        let pair = |build: fn(u8, u8) -> Require| -> Result<Require> { require.allow(&["a", "b"], &[])?; Ok(build(role_named(require, "a")?, role_named(require, "b")?)) };
        requires.push(match predicate {
            "shape" => {
                require.allow(&["is"], &[])?;
                let parsed=conditions(require,names,&format!("shape={}",require.need_str("is")?))?;
                let Cond::Shape(shape)=parsed[0] else {unreachable!("shape parser")}; Require::Shape(shape)
            }
            "first-of-kind" => { require.allow(&[], &[])?; Require::FirstOfKind }
            "same-side" => pair(Require::SameSide)?,
            "different-side" => pair(Require::DifferentSide)?,
            "distinct" => pair(Require::Distinct)?,
            "trailed" => {
                require.allow(&["a", "b", "bands"], &[])?;
                let bands: u8 = require.need_int("bands")?;
                if bands == 0 { return Err(require.error("trailed needs bands= of at least 1")); }
                Require::Trailed(role_named(require, "a")?, role_named(require, "b")?, bands)
            }
            "surprised" => of(Require::Surprised)?,
            "had-drop" => of(Require::HadDrop)?,
            "never-recovered" => of(Require::NeverRecovered)?,
            "first-strike" => of(Require::FirstStrike)?,
            "sustained-turn" => of(Require::SustainedTurn)?,
            "largest-lift" => pair(Require::LargestLift)?,
            "heartened-blow" => of(Require::HeartenedBlow)?,
            "was-exultant" => of(Require::WasExultant)?,
            "cornered-returned" => of(Require::CorneredReturned)?,
            "covered-to-end" => pair(Require::CoveredToEnd)?,
            "switch-finish" => { require.allow(&["timely"], &[])?; Require::SwitchFinish(require.prop_bool("timely")?) }
            "nerve-first" => of(Require::NerveFirst)?,
            "turns-at-least" => { require.allow(&["count"], &[])?; let count:u16=require.need_int("count")?; if count==0 {return Err(require.error("turn count must be positive"));} Require::TurnsAtLeast(count) }
            "desperate" => of(Require::Desperate)?,
            "last-standing" => of(Require::LastStanding)?,
            "outnumbered" => of(Require::Outnumbered)?,
            "out-of-fight" => of(Require::OutOfFight)?,
            "side-won" => of(Require::SideWon)?,
            "side-lost" => of(Require::SideLost)?,
            "was-endangered" => of(Require::WasEndangered)?,
            "survived" => of(Require::Survived)?,
            "fell" => of(Require::Fell)?,
            "knew" => of(Require::Knew)?,
            "tagged" => {
                require.allow(&["of", "tag"], &[])?;
                Require::Tagged(role_named(require, "of")?, names.tag(require, require.need_str("tag")?)?)
            }
            "degree" => {
                require.allow(&["is", "at-least"], &[])?;
                if anchor_key != "attack-resolved" { return Err(require.error(format!("degree is asked of a blow; this storylet is anchored on {anchor_key}"))); }
                match (require.prop_str("is"), require.prop_str("at-least")) {
                    (Some(is), None) => { let is = degree(require, is)?; Require::Degree(is, is) }
                    (None, Some(least)) => Require::Degree(degree(require, least)?, Degree::Precise),
                    _ => return Err(require.error("degree needs exactly one of is= and at-least=")),
                }
            }
            other => return Err(require.error(format!("unknown predicate {other}; known: first-of-kind, same-side, different-side, distinct, trailed, desperate, last-standing, outnumbered, out-of-fight, side-won, side-lost, was-endangered, survived, fell, knew, tagged, degree, surprised, had-drop, never-recovered, first-strike, sustained-turn, largest-lift, heartened-blow, was-exultant, cornered-returned, covered-to-end, switch-finish, nerve-first, turns-at-least, shape"))),
        });
    }

    let mut temporal = Vec::new();
    for (name, relation) in [("before", Relation::Before), ("after", Relation::After), ("within", Relation::Within), ("never", Relation::Never)] {
        for line in at.named(name) {
            line.allow(&["ticks", "kind", "where", "tagged", "on", "by", "count", "same-technique"], &[])?;
            let ticks: Option<u32> = line.prop_int("ticks")?;
            let count: Option<u16> = line.prop_int("count")?;
            match relation {
                Relation::Within if ticks.is_none() => return Err(line.error("within needs ticks=")),
                Relation::Never if ticks.is_some() || count.is_some() => return Err(line.error("never means nowhere in the fight: it takes neither ticks= nor count=")),
                _ => {}
            }
            if count == Some(0) { return Err(line.error("count is at least 1")); }
            temporal.push(Temporal {
                relation, ticks, pattern: pattern(line, names, "kind")?,
                on: line.prop_str("on").map(|_| role_named(line, "on")).transpose()?,
                by: line.prop_str("by").map(|_| role_named(line, "by")).transpose()?,
                count: count.unwrap_or(1),
                same_technique: line.prop_bool("same-technique")?,
            });
        }
    }

    let weight_at = at.kid("weight")?.ok_or_else(|| at.error("a storylet needs a `weight`"))?;
    let weight: i32 = weight_at.arg_int(0)?;
    if !(0..=1000).contains(&weight) { return Err(weight_at.error(format!("weight {weight} is out of range: weights are on the 0..=1000 significance scale"))); }
    let present = at.kid("present")?.ok_or_else(|| at.error("a storylet needs a `present \"<phrase key>\"`"))?.arg_str(0)?;
    if EVENT_KEYS.contains(&present) || COMPOSED_KEYS.contains(&present) || CLAUSE_KEYS.contains(&present) { return Err(at.error(format!("present key `{present}` is the key of an event kind; a storylet needs a phrase key of its own"))); }
    let supersedes = at.named("supersedes").map(|line| { line.allow(&[], &[])?; line.arg_str(0) }).collect::<Result<Vec<_>>>()?;
    Ok(Draft { at, storylet: Storylet { name: name.to_owned(), kind: StoryletKind::Observe, anchor, roles, requires, temporal, weight, present: KeyId(0), supersedes: Vec::new() }, present, supersedes })
}

/// Compiles a narration directory against the battle pack it describes, writing
/// `<dir>/ids.lock` only after validation succeeds.
pub fn compile_text(dir: &Path, pack: &BattlePack) -> Result<NarrationPack> {
    let (text, lock) = compile_text_unlocked(dir, pack)?;
    write_lock(&crate::source::lock_path(dir, crate::source::Facet::Text)?, &lock)?;
    Ok(text)
}

pub fn compile_text_unlocked(dir: &Path, pack: &BattlePack) -> Result<(NarrationPack, String)> {
    let (nodes, sources) = read_pack(dir, crate::source::Facet::Text, CATEGORIES, SINGLETONS)?;
    let names = PackNames { pack };
    let mut text = NarrationPack { name: crate::source::pack_name(dir)?, sources, battle: pack.fingerprint(), line_threshold: 100, promote_threshold: 600, weights: vec![-1; KINDS], ..NarrationPack::default() };
    // A technique's standing is read from these tags of the battle pack, where it uses them.
    let rank = |name: &str| pack.tags.iter().position(|tag| tag == name).map(|index| a2_battle::TagId(index as u16));
    text.ranks = Ranks { basic: rank("basic"), skill: rank("skill"), heavy: rank("heavy"), ultimate: rank("ultimate") };
    let of = |category: &'static str| nodes.iter().filter(move |source| source.category() == category);
    let located = |category: &str| -> Error { nodes.iter().find(|source| source.category() == category).map_or_else(|| Error::new(format!("{}: narration pack", dir.display())), |source| source.error("in this pack")) };

    let mut settings = of("settings");
    if let Some(source) = settings.next() {
        let at = At::top(source);
        at.allow(&["line-threshold", "promote-threshold"], &[])?;
        text.line_threshold = at.int_or("line-threshold", 100)?;
        text.promote_threshold = at.int_or("promote-threshold", 600)?;
        if !(0..=1000).contains(&text.promote_threshold) { return Err(at.error("promote-threshold is on the 0..=1000 significance scale")); }
        if !(0..=1000).contains(&text.line_threshold) { return Err(at.error("thresholds are on the 0..=1000 significance scale")); }
    }
    if let Some(second) = settings.next() { return Err(second.error("duplicate settings")); }

    for source in of("weight") {
        let at = At::top(source);
        at.allow(&[], &[])?;
        let key = at.arg_str(0)?;
        let index = EVENT_KEYS.iter().position(|known| *known == key).ok_or_else(|| at.error(format!("unknown event kind {key}")))?;
        if text.weights[index] >= 0 { return Err(at.error(format!("duplicate weight for {key}"))); }
        let weight: i32 = at.arg_int(1)?;
        if !(0..=1000).contains(&weight) { return Err(at.error("weights are on the 0..=1000 significance scale")); }
        text.weights[index] = weight;
    }
    if let Some(missing) = text.weights.iter().position(|weight| *weight < 0) { return Err(Error::new(format!("{:?}: every event kind needs a significance weight; `{}` has none", located("weight"), EVENT_KEYS[missing]))); }

    for source in of("term") {
        let at = At::top(source);
        at.allow(&["known", "plural", "note", "claims"], &[])?;
        let (kind, name) = (at.arg_str(0)?, at.arg_str(1)?);
        let find = |what: &str, position: Option<usize>| position.map(|index| index as u16).ok_or_else(|| at.error(format!("unknown {what} {name}")));
        let (kind, id) = match kind {
            "part" => (TermKind::Part, names.tag(at, name)?.0),
            "equipment" => (TermKind::Equipment, names.equipment(at, name)?.0),
            "ability" => (TermKind::Ability, names.ability(at, name)?.0),
            "species" => (TermKind::Species, names.species(at, name)?.0),
            "status" => (TermKind::Status, find("status", pack.statuses.iter().position(|def| def.name == name))?),
            "wound" => (TermKind::Wound, u16::from(names.wound(at, name)?.0)),
            "channel" => (TermKind::Channel, find("channel", pack.channels.iter().position(|def| def.name == name))?),
            "cue" => (TermKind::Cue, find("cue", pack.cues.iter().position(|def| def.name == name))?),
            "family" => (TermKind::Family, u16::from(names.family(at, name)?.0)),
            "gauge" => (TermKind::Gauge, u16::from(names.gauge(at, name)?.0)),
            "fact" => (TermKind::Fact, names.fact(at, name)?.0),
            "item" => (TermKind::Item, names.item(at, name)?.0),
            "degree" => (TermKind::Degree, degree(at, name)? as u16),
            "guard" => (TermKind::Guard, match name { "block" => GuardKind::Block, "parry" => GuardKind::Parry, other => return Err(at.error(format!("unknown guard {other}"))) } as u16),
            other => return Err(at.error(format!("unknown term kind {other}"))),
        };
        if text.terms.iter().any(|term| term.kind == kind && term.id == id) { return Err(at.error("duplicate term")); }
        text.terms.push(Term { claims: claims::declared(at)?, note:at.prop_str("note").map(str::to_owned), kind, id, text: at.arg_str(2)?.to_owned(), known: at.prop_str("known").map(str::to_owned), plural: at.prop_str("plural").map(str::to_owned) });
    }

    let mut lock = String::from("// generated by cardinal; dense IDs follow source order\n");
    for source in of("verbs") {
        let at = At::top(source);
        at.allow(&["family", "channel", "ability", "claims"], &["tier", "finisher"])?;
        let split = |name: &str| at.prop_str(name).unwrap_or("").split_whitespace().map(str::to_owned).collect::<Vec<_>>();
        let mut table = VerbTable { name: source.name()?.to_owned(), families: Vec::new(), channels: Vec::new(), abilities: Vec::new(), tiers: Default::default(), finishers: Vec::new(), claims: claims::declared(at)? };
        for family in split("family") { table.families.push(names.family(at, &family)?); }
        for channel in split("channel") { table.channels.push(a2_battle::ChannelId(pack.channels.iter().position(|def| def.name == channel).ok_or_else(|| at.error(format!("unknown channel {channel}")))? as u8)); }
        for ability in split("ability") { table.abilities.push(names.ability(at, &ability)?); }
        for tier in at.named("tier") {
            let index: usize = tier.arg_int(0)?;
            if index > 3 { return Err(tier.error("tiers run 0 (graze) to 3 (grave)")); }
            table.tiers[index] = tier.node.entries().iter().skip(1).map(|entry| entry.value().as_string().map(str::to_owned).ok_or_else(|| tier.error("tier verbs are strings"))).collect::<Result<_>>()?;
        }
        if let Some(finisher) = at.kid("finisher")? { table.finishers = finisher.args_str()?.into_iter().map(str::to_owned).collect(); }
        if table.tiers.iter().all(Vec::is_empty) { return Err(at.error("a verb table needs at least one tier")); }
        lock.push_str(&format!("verbs {:?} {}\n", table.name, text.verbs.len()));
        text.verbs.push(table);
    }
    claims::definitions(&text, pack, &nodes)?;
    if text.verbs.is_empty() { return Err(Error::new(format!("{}: at least one verbs table is required", dir.display()))); }

    // Storylets come first: their roles are the people a `present` phrase may name.
    let drafts = of("storylet").map(|source| storylet(source, &names)).collect::<Result<Vec<_>>>()?;
    for (index, draft) in drafts.iter().enumerate() {
        let names = |draft: &Draft<'_>| draft.storylet.roles.iter().map(|role| role.name.clone()).collect::<Vec<_>>();
        if let Some(first) = drafts[..index].iter().find(|other| other.present == draft.present) && names(first) != names(draft) {
            return Err(draft.at.error(format!("storylets presenting `{}` must cast the same roles in the same order: `{}` casts [{}]", draft.present, first.storylet.name, names(first).join(", "))));
        }
    }

    let key_of = |text: &mut NarrationPack, key: &str| -> KeyId {
        let index = text.keys.iter().position(|known| known == key).unwrap_or_else(|| { text.keys.push(key.to_owned()); text.keys.len() - 1 });
        KeyId(index as u16)
    };
    for source in of("phrase") {
        let at = At::top(source);
        at.allow(&["when", "claims"], &["text"])?;
        let key = at.arg_str(0)?;
        let presented = drafts.iter().find(|draft| draft.present == key);
        if !EVENT_KEYS.contains(&key) && !COMPOSED_KEYS.contains(&key) && !CLAUSE_KEYS.contains(&key) && presented.is_none() { return Err(at.error(format!("unknown phrase key {key}: it is neither an event kind nor the `present` key of a storylet"))); }
        let people: Vec<(&str, Role)> = match presented {
            Some(draft) => draft.storylet.roles.iter().zip(Role::SLOTS).map(|(role, slot)| (role.name.as_str(), slot)).collect(),
            None => roles(key).to_vec(),
        };
        let when = conditions(at, &names, at.prop_str("when").unwrap_or(""))?;
        let texts = at.named("text").map(|line| template(line, key, &people, line.arg_str(0)?)).collect::<Result<Vec<_>>>()?;
        if texts.is_empty() { return Err(at.error("a phrase needs at least one text")); }
        let asserted = claims::declared(at)?;
        claims::phrase(at, &names, key, &when, &texts, &asserted, presented.map(|draft| &draft.storylet))?;
        let key = key_of(&mut text, key);
        text.phrases.push(Phrase { key, when, texts, claims: asserted });
    }
    for (index, key) in text.keys.iter().enumerate() { lock.push_str(&format!("key {key:?} {index}\n")); }
    let replaced = drafts.iter().enumerate().map(|(index, draft)| draft.supersedes.iter().map(|name| {
        let other = drafts.iter().position(|known| known.storylet.name == *name).ok_or_else(|| draft.at.error(format!("unknown storylet {name} in supersedes")))?;
        if other == index { return Err(draft.at.error("a storylet cannot supersede itself")); }
        // Only two readings of one event can coincide.
        if drafts[other].storylet.anchor.kind != draft.storylet.anchor.kind { return Err(draft.at.error(format!("`{name}` is anchored on a different event kind, so the two can never read the same moment"))); }
        Ok(other as u16)
    }).collect::<Result<Vec<u16>>>()).collect::<Result<Vec<_>>>()?;
    for (draft, supersedes) in drafts.into_iter().zip(replaced) {
        let present = text.key(draft.present).ok_or_else(|| draft.at.error(format!("present key `{}` has no phrase: add a `phrase \"{}\"`", draft.present, draft.present)))?;
        lock.push_str(&format!("storylet {:?} {}\n", draft.storylet.name, text.storylets.len()));
        text.storylets.push(Storylet { present, supersedes, ..draft.storylet });
    }
    check(&text, &nodes, dir)?;
    Ok((text, lock))
}

/// No event may ever be silent: every kind needs a template that asks nothing of the
/// moment and uses only holes that moment always fills. A storylet's beat is held to the
/// same: its `present` key needs a template that names nothing but its cast.
fn check(text: &NarrationPack, nodes: &[SourceNode], dir: &Path) -> Result<()> {
    for storylet in &text.storylets {
        let cast = |role: Role| Role::SLOTS.iter().position(|slot| *slot == role).is_some_and(|slot| slot < storylet.roles.len());
        let has_fallback = text.phrases.iter().any(|phrase| phrase.key == storylet.present && phrase.when.is_empty() && phrase.texts.iter().any(|template| {
            template.pieces.iter().all(|piece| match piece { Piece::Text(_) | Piece::Hole(Hole::Parties) => true, Piece::Hole(Hole::Person(role, _)) => cast(*role), Piece::Hole(_) => false })
        }));
        if !has_fallback {
            let key = &text.keys[usize::from(storylet.present.0)];
            let located = nodes.iter().find(|source| source.category() == "storylet" && source.name().ok() == Some(storylet.name.as_str()));
            let message = format!("storylet `{}` can be left with nothing to say: `{key}` needs a `phrase \"{key}\"` with no `when` whose text names only its roles", storylet.name);
            return Err(located.map_or_else(|| Error::new(format!("{}: {message}", dir.display())), |source| source.error(&message)));
        }
    }
    for key in EVENT_KEYS.iter().chain(COMPOSED_KEYS) {
        let id = text.key(key);
        let has_fallback = id.is_some_and(|id| text.phrases.iter().any(|phrase| phrase.key == id && phrase.when.is_empty() && phrase.texts.iter().any(|template| {
            template.pieces.iter().all(|piece| match piece { Piece::Text(_) => true, Piece::Hole(hole) => guaranteed(key, *hole) })
        })));
        if !has_fallback { return Err(Error::new(format!("{}: `{key}` has no fallback template: add a `phrase \"{key}\"` with no `when` whose text uses only holes every such moment can fill", dir.display()))); }
    }
    // A strike and the clauses it is assembled from say exactly what there is to say, so
    // each needs an unconditional wording for every combination of what there can be.
    for key in ["attack-resolved"].into_iter().chain(CLAUSE_KEYS) {
        let owed = owed(key);
        let id = text.key(key);
        for chosen in 0..1usize << owed.len() {
            let wanted: Vec<Hole> = owed.iter().enumerate().filter(|(bit, _)| chosen & (1 << bit) != 0).map(|(_, hole)| *hole).collect();
            // A move reached someone or missed someone, and the other clauses are said only when there is something for them to say.
            if wanted.is_empty() && matches!(key, "sweep" | "left" | "spent") { continue; }
            let says = |template: &Template| template.pieces.iter().all(|piece| match piece { Piece::Text(_) => true, Piece::Hole(hole) => wanted.contains(hole) || (!owed.contains(hole) && guaranteed(key, *hole)) }) && wanted.iter().all(|hole| template.pieces.contains(&Piece::Hole(*hole)));
            if !id.is_some_and(|id| text.phrases.iter().any(|phrase| phrase.key == id && phrase.when.is_empty() && phrase.texts.iter().any(says))) {
                let holes = if wanted.is_empty() { "none of them".to_owned() } else { wanted.iter().map(|hole| format!("{hole:?}").to_lowercase()).collect::<Vec<_>>().join(" and ") };
                return Err(Error::new(format!("{}: `{key}` cannot always be said: add a `phrase \"{key}\"` with no `when` whose text has {holes} among its holes for {} and otherwise only holes every such moment can fill", dir.display(), owed.iter().map(|hole| format!("{hole:?}").to_lowercase()).collect::<Vec<_>>().join(", "))));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).parent().and_then(Path::parent).expect("workspace root").to_path_buf() }
    /// The shipped battle rules, compiled once for every test of the process.
    fn battle() -> BattlePack {
        static SHIPPED: std::sync::OnceLock<BattlePack> = std::sync::OnceLock::new();
        SHIPPED.get_or_init(|| super::super::compile_battle_unlocked(&root().join("content")).unwrap().0).clone()
    }

    /// A scratch copy of the shipped narration with one more file.
    fn with_extra(name: &str, extra: &str, drop: Option<&str>) -> (PathBuf, String) {
        // Tests, and the cases of one test, run side by side, so a name alone is not a directory of one's own.
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!("a2-battle-text-{name}-{}-{}", std::process::id(), NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        crate::source::export_facet(&root().join("content"), "text", &dir).unwrap();
        if let Some(drop) = drop {
            for path in crate::source::source_files(&dir).unwrap() {
                let text = std::fs::read_to_string(&path).unwrap();
                std::fs::write(&path, text.lines().filter(|line| !line.contains(drop)).collect::<Vec<_>>().join("\n")).unwrap();
            }
        }
        std::fs::write(dir.join("zz-extra.kdl"), extra).unwrap();
        let result = compile_text_unlocked(&dir, &battle());
        let message = match result { Ok(_) => String::new(), Err(error) => error.to_string() };
        (dir, message)
    }

    #[test]
    fn the_shipped_narration_compiles_roundtrips_and_matches_its_committed_lock() {
        let dir = root().join("content");
        let pack = battle();
        let (text, lock) = compile_text_unlocked(&dir, &pack).unwrap();
        assert_eq!(NarrationPack::from_bytes(&text.to_bytes()).unwrap(), text);
        assert_eq!(text.battle, pack.fingerprint());
        assert_eq!(lock, std::fs::read_to_string(dir.join("text.ids.lock")).unwrap().replace("\r\n", "\n"), "content/text.ids.lock is stale: rebuild the pack and commit it");
        assert_eq!(text.weights.len(), KINDS);
    }

    #[test]
    fn a_narration_pack_must_weigh_and_be_able_to_say_every_event_kind() {
        let (dir, error) = with_extra("weight", "", Some("weight \"died\""));
        assert!(error.contains("`died` has none"), "{error}");
        let _ = std::fs::remove_dir_all(dir);
        // Without its unconditional phrase, a kind could be left with nothing to say.
        let (mut text, _) = compile_text_unlocked(&root().join("content"), &battle()).unwrap();
        let fled = text.key("fled").unwrap();
        text.phrases.retain(|phrase| phrase.key != fled || !phrase.when.is_empty());
        let error = check(&text, &[], Path::new("content")).unwrap_err().to_string();
        assert!(error.contains("`fled` has no fallback template"), "{error}");
    }

    #[test]
    fn observer_count_holes_are_not_unconditional_fallbacks() {
        let (mut text,_)=compile_text_unlocked(&root().join("content"),&battle()).unwrap();
        let observed=text.key("anatomy-observed").unwrap();
        text.phrases.retain(|phrase|phrase.key!=observed||!phrase.when.is_empty());
        text.phrases.push(Phrase {key:observed,when:Vec::new(),texts:vec![Template {pieces:vec![Piece::Hole(Hole::Person(Role::Actor,Form::Name)),Piece::Text(" had ".into()),Piece::Hole(Hole::LiveEyes)]}],claims:Vec::new()});
        let error=check(&text,&[],Path::new("content")).unwrap_err().to_string();
        assert!(error.contains("`anatomy-observed` has no fallback template"),"a concealed inventory remains optional: {error}");
    }

    #[test]
    fn a_strike_and_its_clauses_need_an_unconditional_wording_for_everything_there_can_be_to_say() {
        let pack = battle();
        let (shipped, _) = compile_text_unlocked(&root().join("content"), &pack).unwrap();
        let has = |template: &Template, hole: Hole| template.pieces.contains(&Piece::Hole(hole));
        // Each of these is one combination a blow can come to: without its last unconditional wording the pack is refused.
        for (key, with, without, named) in [
            ("attack-resolved", vec![Hole::Damage, Hole::Ability], vec![], "damage and ability"),
            ("attack-resolved", vec![Hole::Ability], vec![Hole::Damage], "ability"),
            ("attack-resolved", vec![], vec![Hole::Damage, Hole::Ability], "none of them"),
            ("dealt", vec![Hole::Degree], vec![Hole::Ward], "degree"),
            ("left", vec![Hole::Wound, Hole::States], vec![], "wound and states"),
            ("sweep", vec![Hole::Missed], vec![Hole::Reached], "missed"),
            ("spent", vec![Hole::Degree], vec![], "degree"),
            ("sweep-struck", vec![Hole::Damage], vec![], "damage"),
        ] {
            let mut text = shipped.clone();
            let id = text.key(key).unwrap();
            for phrase in text.phrases.iter_mut().filter(|phrase| phrase.key == id && phrase.when.is_empty()) {
                phrase.texts.retain(|template| !(with.iter().all(|hole| has(template, *hole)) && without.iter().all(|hole| !has(template, *hole))));
            }
            text.phrases.retain(|phrase| !phrase.texts.is_empty());
            let error = check(&text, &[], Path::new("content")).unwrap_err().to_string();
            assert!(error.contains(&format!("`{key}` cannot always be said")) && error.contains(&format!("has {named} among its holes")), "{key} without {named}: {error}");
        }
        // A hole that words a blow's outcome means nothing where no blow is told.
        for (extra, expected) in [
            ("phrase \"died\" {\n    text \"{actor} died of {damage}.\"\n}\n", "`{damage}` has nothing to say in a phrase for died"),
            ("phrase \"attack-resolved\" {\n    text \"{attacker} did {amount} to {victim}.\"\n}\n", "`{amount}` has nothing to say in a phrase for attack-resolved"),
            ("phrase \"dealt\" {\n    text \"{reached}\"\n}\n", "`{reached}` has nothing to say in a phrase for dealt"),
        ] {
            let (dir, error) = with_extra("offered", extra, None);
            assert!(error.contains(expected), "wanted `{expected}` in {error}");
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn functional_wording_requires_typed_claims_and_specific_event_evidence() {
        // Each case compiles a narration pack of its own, so the cases of a table run side by side.
        crate::tests::each_in_parallel(&[("severed", "severed"), ("decapitating", "severed"), ("beheaded", "severed"), ("shattered", "destroyed"), ("destroying", "destroyed"), ("blinded", "blinded"), ("could no longer see", "blinded"), ("disarmed", "disarmed"), ("used both hands", "two-handed")], |&(wording, claim)| {
            let extra = format!("phrase \"action-started\" {{\n text \"{{actor}} {wording}.\"\n}}\n");
            let error = rejection(&format!("claim-missing-{claim}"), &extra);
            assert!(error.contains(&format!("asserts {claim}")), "{error}");
            let extra = format!("phrase \"action-started\" claims=\"{claim}\" {{\n text \"{{actor}} {wording}.\"\n}}\n");
            let error = rejection(&format!("claim-unproven-{claim}"), &extra);
            assert!(error.contains("unsupported by action-started"), "{error}");
        });
        crate::tests::each_in_parallel(&[
            "phrase \"part-severed\" claims=\"severed\" { text \"{victim}'s {part} was severed.\" }\n",
            "phrase \"attack-resolved\" when=\"severed=true\" claims=\"severed\" { text \"{victim}'s {part} was severed.\" }\n",
            "phrase \"part-destroyed\" claims=\"destroyed\" { text \"{victim}'s {part} was shattered.\" }\n",
            "phrase \"anatomy-observed\" when=\"sight=false\" claims=\"blinded\" { text \"{actor} was blinded.\" }\n",
            "phrase \"item-dropped\" when=\"item-weapon=true\" claims=\"disarmed\" { text \"{actor} was disarmed.\" }\n",
            "phrase \"action-started\" when=\"source-hands-at-least=2\" claims=\"two-handed\" { text \"{actor} began the two-handed action.\" }\n",
        ], |extra| {
            assert!(rejection("claim-positive", extra).is_empty(), "{extra}");
        });
        crate::tests::each_in_parallel(&[
            ("phrase \"item-dropped\" claims=\"disarmed\" { text \"{actor} was disarmed.\" }\n", "unsupported by item-dropped"),
            ("phrase \"attack-resolved\" when=\"severity=grave part-tag=head\" claims=\"blinded\" { text \"{victim} was blinded.\" }\n", "unsupported by attack-resolved"),
            ("verbs \"claim-probe\" ability=\"slash\" { tier 3 \"shattered\" }\n", "asserts destroyed"),
            ("verbs \"claim-probe\" ability=\"slash\" claims=\"destroyed\" { tier 3 \"shattered\" }\n", "unsupported by verb tiers"),
            ("verbs \"claim-probe\" ability=\"slash\" { tier 1 \"struck\"; finisher \"shattered\"; }\n", "asserts destroyed"),
            ("phrase \"died\" claims=\"unknown\" { text \"{actor} died.\" }\n", "unknown mechanical claim"),
        ], |&(extra, expected)| {
            let error = rejection("claim-negative", extra);
            assert!(error.contains(expected), "wanted {expected}: {error}");
        });
    }

    #[test]
    fn term_variants_and_notes_require_definition_evidence_for_functional_wording() {
        for variant in ["known=\"Blinding Slash\"", "plural=\"blinded fighters\"", "note=\"This leaves its target blinded.\""] {
            let extra = format!("term \"ability\" \"slash\" \"cut\" {variant}\n");
            let (dir, error) = with_extra("claim-term-missing", &extra, Some("term \"ability\" \"slash\""));
            assert!(error.contains("asserts blinded"), "{error}");
            let _ = std::fs::remove_dir_all(dir);
        }
        let (dir, error) = with_extra("claim-term-invalid", "term \"ability\" \"slash\" \"blinding cut\" claims=\"blinded\"\n", Some("term \"ability\" \"slash\""));
        assert!(error.contains("unsupported by this Ability term"), "{error}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_technique_stands_where_its_tags_its_uses_and_its_price_put_it() {
        let pack = battle();
        let (text, _) = compile_text_unlocked(&root().join("content"), &pack).unwrap();
        assert!(text.ranks.basic.is_some() && text.ranks.skill.is_some() && text.ranks.heavy.is_some() && text.ranks.ultimate.is_some(), "the shipped pack tags its basic blows, its skills, its heavy blows and its ultimates");
        let standing = |name: &str| text.standing(&pack, a2_battle::AbilityId(pack.abilities.iter().position(|def| def.name == name).unwrap_or_else(|| panic!("no ability {name}")) as u16));
        // A plain cut, an aimed one and an answering one are basic; a sword skill is a skill; a creature's heavy blow is its signature.
        for name in ["slash", "aimed-cut", "riposte", "guard", "cleave"] { assert_eq!(standing(name), Standing::Basic, "{name}"); }
        for name in ["slant", "vertical", "horizontal", "feint", "tail-sweep"] { assert_eq!(standing(name), Standing::Skill, "{name}"); }
        for name in ["skull-splitter", "body-crush", "ukifune"] { assert_eq!(standing(name), Standing::Signature, "{name}"); }
        for name in ["vorpal-strike", "flashing-penetrator", "whirlwind", "tsumujiguruma"] { assert_eq!(standing(name), Standing::Ultimate, "{name}"); }
        // Every weapon a person can be handed has exactly one, and nothing else carries the mark.
        let ultimates = |family: &a2_battle::pack::FamilyDef| family.abilities.iter().filter(|ability| text.standing(&pack, **ability) == Standing::Ultimate).count();
        for family in pack.families.iter().filter(|family| family.abilities.iter().any(|ability| pack.abilities[ability.index()].proficiency > 0)) { assert_eq!(ultimates(family), 1, "{} has {} ultimates", family.name, ultimates(family)); }
        // Nothing but what the pack says of a technique decides it: the same blow moves up as it is rationed.
        let slash = pack.abilities.iter().position(|def| def.name == "slash").unwrap();
        let moved = |change: &dyn Fn(&mut a2_battle::pack::AbilityDef)| { let mut pack = pack.clone(); change(&mut pack.abilities[slash]); text.standing(&pack, a2_battle::AbilityId(slash as u16)) };
        assert_eq!(moved(&|def| def.tags.clear()), Standing::Basic);
        assert_eq!(moved(&|def| { def.tags.clear(); def.cooldown = 40; }), Standing::Skill);
        assert_eq!(moved(&|def| { def.tags.clear(); def.proficiency = 300; }), Standing::Skill);
        assert_eq!(moved(&|def| def.cooldown = 40), Standing::Basic, "a blow tagged basic is basic whatever else it carries");
        assert_eq!(moved(&|def| def.charges = 1), Standing::Signature);
        if let Some(momentum) = pack.core.momentum { assert_eq!(moved(&|def| def.costs.push((momentum, 300))), Standing::Signature); }
        let ultimate = a2_battle::TagId(u16::MAX);
        let marked = NarrationPack { ranks: Ranks { ultimate: Some(ultimate), ..text.ranks }, ..text.clone() };
        let mut tagged = pack.clone();
        tagged.abilities[slash].tags.push(ultimate);
        assert_eq!(marked.standing(&tagged, a2_battle::AbilityId(slash as u16)), Standing::Ultimate, "the ultimate tag outranks everything, the basic tag included");
    }

    #[test]
    fn holes_conditions_and_keys_are_checked_against_the_rules_pack() {
        for (extra, expected) in [
            ("phrase \"died\" {\n    text \"{victim.thee} is gone.\"\n}\n", "unknown form .thee"),
            ("phrase \"died\" {\n    text \"{bystander} wept.\"\n}\n", "unknown hole {bystander}"),
            ("phrase \"died\" when=\"channel=plasma\" {\n    text \"{actor} burned.\"\n}\n", "unknown channel plasma"),
            ("phrase \"sneezed\" {\n    text \"{actor} sneezed.\"\n}\n", "unknown phrase key sneezed"),
            ("phrase \"died\" when=\"mood=grim\" {\n    text \"{actor} died.\"\n}\n", "unknown condition mood"),
            ("term \"equipment\" \"vorpal-blade\" \"vorpal blade\"\n", "unknown equipment vorpal-blade"),
            ("phrase \"died\" {\n    text \"{actor} fell {part.\"\n}\n", "unclosed hole"),
        ] {
            let (dir, error) = with_extra("checks", extra, None);
            assert!(error.contains(expected) && error.contains("zz-extra.kdl:"), "wanted `{expected}` in {error}");
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    /// The error of compiling the shipped narration plus `extra`, on one line: the
    /// rendered report wraps, and a wrapped message cannot be searched for a phrase.
    fn rejection(name: &str, extra: &str) -> String {
        let (dir, _) = with_extra(name, extra, None);
        let message = compile_text_unlocked(&dir, &battle()).err().map(|error| error.to_string()).unwrap_or_default();
        let _ = std::fs::remove_dir_all(dir);
        message
    }

    /// A storylet that is sound apart from `body`, with a phrase for it to present.
    fn storylet_source(kind: &str, body: &str, phrase: &str) -> String {
        format!("storylet \"probe\" kind=\"{kind}\" {{\n{body}\n}}\n{phrase}\n")
    }

    const SOUND: &str = "    anchor on=\"died\"\n    role \"fallen\" from=\"event-actor\"\n    role \"killer\" from=\"event-target\"\n    weight 500\n    present \"probe-told\"";
    const TOLD: &str = "phrase \"probe-told\" {\n    text \"{killer} outlived {fallen}.\"\n}";

    #[test]
    fn a_sound_storylet_compiles_with_its_roles_as_holes_and_a_dense_id_in_the_lock() {
        let dir = root().join("content");
        let (shipped, _) = compile_text_unlocked(&dir, &battle()).unwrap();
        let (scratch, error) = with_extra("storylet-ok", &storylet_source("observe", SOUND, TOLD), None);
        assert!(error.is_empty(), "{error}");
        let (text, lock) = compile_text_unlocked(&scratch, &battle()).unwrap();
        let probe = text.storylets.last().unwrap();
        assert_eq!((probe.name.as_str(), text.storylets.len()), ("probe", shipped.storylets.len() + 1));
        assert!(lock.contains(&format!("storylet \"probe\" {}\n", shipped.storylets.len())), "ids are dense and follow source order");
        assert_eq!(probe.anchor.kind as usize, EVENT_KEYS.iter().position(|key| *key == "died").unwrap());
        // The second role fills the second person slot of the beat, whatever it is called.
        let phrase = text.phrases.iter().find(|phrase| phrase.key == probe.present).unwrap();
        assert_eq!(phrase.texts[0].pieces[0], Piece::Hole(Hole::Person(Role::Target, Form::Name)));
        assert_eq!(NarrationPack::from_bytes(&text.to_bytes()).unwrap(), text);
        let _ = std::fs::remove_dir_all(scratch);
    }

    #[test]
    fn the_shipped_storylets_are_the_first_ten_shapes_each_with_three_ways_to_say_it() {
        let (text, _) = compile_text_unlocked(&root().join("content"), &battle()).unwrap();
        for shape in ["first-blood", "rescue", "last-stand", "disarm", "comeback", "telegraph-punished", "friendly-fire", "rout-cascade", "ironic-reversal", "near-miss-spoil"] {
            let found: Vec<&Storylet> = text.storylets.iter().filter(|storylet| storylet.name.starts_with(shape)).collect();
            assert!(!found.is_empty(), "no storylet for {shape}");
            for storylet in found {
                assert!(storylet.roles.len() <= MAX_ROLES && (0..=1000).contains(&storylet.weight));
                let variants: usize = text.phrases.iter().filter(|phrase| phrase.key == storylet.present).map(|phrase| phrase.texts.len()).sum();
                assert!(variants >= 3, "{} can be said only {variants} ways", storylet.name);
            }
        }
    }

    #[test]
    fn storylets_are_checked_before_any_fight_is_read() {
        let role = |name: &str, from: &str| format!("    role \"{name}\" from=\"{from}\"\n");
        let with = |line: &str| format!("{SOUND}\n    {line}");
        let five_roles = format!("    anchor on=\"died\"\n{}{}    role \"c\" from=\"ally-of\" of=\"a\"\n    role \"d\" from=\"ally-of\" of=\"a\"\n    role \"e\" from=\"ally-of\" of=\"a\"\n    weight 500\n    present \"probe-told\"", role("a", "event-actor"), role("b", "event-target"));
        let cases: Vec<(String, String, &str, &str)> = vec![
            // (kind, body, phrase, expected)
            ("offer".into(), SOUND.into(), TOLD, "storylet kind `offer` is not accepted yet"),
            ("event".into(), SOUND.into(), TOLD, "storylet kind `event` is not accepted yet"),
            ("observe".into(), SOUND.replace("on=\"died\"", "on=\"perished\""), TOLD, "unknown event kind perished"),
            ("observe".into(), with("before kind=\"perished\" on=\"fallen\""), TOLD, "unknown event kind perished"),
            ("observe".into(), with("require \"is-tall\" of=\"fallen\""), TOLD, "unknown predicate is-tall"),
            ("observe".into(), with("require \"desperate\" of=\"bystander\""), TOLD, "unknown role bystander"),
            ("observe".into(), with("within ticks=20 kind=\"downed\" on=\"bystander\""), TOLD, "unknown role bystander"),
            ("observe".into(), five_roles, TOLD, "at most 4 roles"),
            ("observe".into(), SOUND.replace("from=\"event-target\"", "from=\"event-other\""), TOLD, "role `killer` is not reachable from the anchor: died events have no event-other"),
            ("observe".into(), SOUND.replace("role \"killer\" from=\"event-target\"", "role \"killer\" from=\"ally-of\" of=\"friend\"\n    role \"friend\" from=\"event-target\""), "phrase \"probe-told\" {\n    text \"{killer} outlived {fallen}.\"\n}", "role `killer` is not reachable from the anchor: `friend` is not a role declared before it"),
            ("observe".into(), SOUND.replace("role \"killer\" from=\"event-target\"", "role \"killer\" from=\"member-of-winning-side\"\n    role \"other\" from=\"member-of-losing-side\""), TOLD, "would be a cross product"),
            ("observe".into(), SOUND.into(), "", "present key `probe-told` has no phrase"),
            ("observe".into(), SOUND.into(), "phrase \"probe-told\" {\n    text \"{bystander} watched {fallen} die.\"\n}", "unknown hole {bystander} for probe-told; roles here: fallen, killer"),
            ("observe".into(), SOUND.replace("weight 500", "weight 1001"), TOLD, "weight 1001 is out of range"),
            ("observe".into(), SOUND.into(), "phrase \"probe-told\" when=\"person=true\" {\n    text \"{killer} outlived {fallen}.\"\n}", "can be left with nothing to say"),
            ("observe".into(), SOUND.into(), "phrase \"probe-told\" {\n    text \"{killer} took {fallen}'s {item}.\"\n}", "can be left with nothing to say"),
            ("observe".into(), with("require \"degree\" is=\"miss\""), TOLD, "degree is asked of a blow"),
            ("observe".into(), SOUND.replace("on=\"died\"", "on=\"died\" where=\"landed\""), TOLD, "qualifier landed applies to attack-resolved events, not died"),
            ("observe".into(), SOUND.replace("present \"probe-told\"", "present \"died\""), "", "is the key of an event kind"),
            ("observe".into(), with("never ticks=10 kind=\"fled\" on=\"fallen\""), TOLD, "never means nowhere in the fight"),
            ("observe".into(), SOUND.replace("on=\"died\"", "on=\"died\" where=\"timed\""), TOLD, "qualifier timed applies to action-intent-observed events, not died"),
            ("observe".into(), SOUND.replace("on=\"died\"", "on=\"died\" where=\"overturning\""), TOLD, "qualifier overturning applies to fact-learned events, not died"),
            ("observe".into(), SOUND.replace("on=\"died\"", "on=\"died\" tagged=\"sorcery\""), TOLD, "unknown tag sorcery"),
            ("observe".into(), with("before kind=\"action-started\" by=\"killer\" tagged=\"sorcery\""), TOLD, "unknown tag sorcery"),
            ("observe".into(), with("supersedes \"nobody\""), TOLD, "unknown storylet nobody in supersedes"),
            ("observe".into(), with("supersedes \"probe\""), TOLD, "a storylet cannot supersede itself"),
            ("observe".into(), with("supersedes \"first-blood\""), TOLD, "`first-blood` is anchored on a different event kind"),
        ];
        crate::tests::each_in_parallel(&cases, |(kind, body, phrase, expected)| {
            let error = rejection("storylet-checks", &storylet_source(kind, body, phrase));
            assert!(error.contains(expected) && error.contains("zz-extra.kdl:"), "wanted `{expected}` with a file and line in {error}");
        });
        // Two storylets may share their words only if they cast the same people in the same order.
        let second = "storylet \"probe-two\" kind=\"observe\" {\n    anchor on=\"died\"\n    role \"killer\" from=\"event-target\"\n    role \"fallen\" from=\"event-actor\"\n    weight 500\n    present \"probe-told\"\n}\n";
        let error = rejection("storylet-shared", &format!("{}{second}", storylet_source("observe", SOUND, TOLD)));
        assert!(error.contains("must cast the same roles in the same order") && error.contains("zz-extra.kdl:"), "{error}");
    }

    #[test]
    fn a_storylet_can_ask_about_techniques_by_tag_and_by_sameness_and_replace_a_plainer_reading() {
        let body = "    anchor on=\"status-applied\" tagged=\"feint\"\n    role \"fooled\" from=\"event-actor\"\n    role \"feinter\" from=\"event-target\"\n    require \"knew\" of=\"fooled\"\n    before kind=\"action-started\" tagged=\"skill\" by=\"feinter\" count=2\n    before kind=\"action-started\" by=\"feinter\" same-technique=#true\n    supersedes \"conditioned-counter\"\n    weight 500\n    present \"probe-told\"";
        let (scratch, error) = with_extra("storylet-techniques", &storylet_source("observe", body, "phrase \"probe-told\" {\n    text \"{feinter} fooled {fooled}.\"\n}"), None);
        assert!(error.is_empty(), "{error}");
        let pack = battle();
        let (text, _) = compile_text_unlocked(&scratch, &pack).unwrap();
        let probe = text.storylets.last().unwrap();
        assert_eq!(probe.anchor.tagged, pack.tag("feint"));
        assert_eq!(probe.requires, [Require::Knew(0)]);
        assert_eq!((probe.temporal[0].pattern.tagged, probe.temporal[0].count, probe.temporal[0].same_technique), (pack.tag("skill"), 2, false));
        assert_eq!((probe.temporal[1].pattern.tagged, probe.temporal[1].same_technique), (None, true));
        assert_eq!(probe.supersedes, [text.storylets.iter().position(|storylet| storylet.name == "conditioned-counter").unwrap() as u16]);
        let _ = std::fs::remove_dir_all(scratch);
    }

    #[test]
    fn the_knowledge_shapes_ship_with_the_plainer_readings_they_replace() {
        let (text, _) = compile_text_unlocked(&root().join("content"), &battle()).unwrap();
        let id = |name: &str| text.storylets.iter().position(|storylet| storylet.name == name).unwrap_or_else(|| panic!("no storylet {name}")) as u16;
        for shape in ["tell-recognized", "wrong-briefing", "wrong-briefing-disaster", "pattern-exploited", "conditioned-counter"] {
            let variants: usize = text.phrases.iter().filter(|phrase| phrase.key == text.storylets[usize::from(id(shape))].present).map(|phrase| phrase.texts.len()).sum();
            assert!(variants >= 3, "{shape} can be said only {variants} ways");
        }
        assert_eq!(text.storylets[usize::from(id("tell-recognized"))].supersedes, [id("telegraph-punished")]);
        assert_eq!(text.storylets[usize::from(id("wrong-briefing-disaster"))].supersedes, [id("wrong-briefing")]);
    }
}
