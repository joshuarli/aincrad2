//! The battle compile targets: `content` → [`BattlePack`], and scenario files →
//! [`ScenarioPack`]. Both reuse the shared source reading, dense ids and lock handling;
//! their locks live inside their own directories so they never collide with a world lock.

#[cfg(test)]
use std::collections::BTreeMap;
use hashbrown::HashMap;
use std::path::Path;

use a2_battle::expr::{Moment, Op, Predicate, Quantity, Selector};
use a2_battle::ids::*;
use a2_battle::pack::*;
use a2_battle::scenario::*;
use a2_battle::setup::{Build, Injury, KnowledgeFact, Limits, Objective, Order, Placement, Provenance, Subject, ZoneDef};
use crate::error::{Error, Result};
use crate::kdl::Node;

use crate::source::*;

pub mod lint;
pub mod text;

const CATEGORIES: &[&str] = &["attribute", "capacity", "stat", "channel", "gauge", "body-plan", "wound", "prosthetic", "slot", "family", "equipment", "item", "ability", "status", "stance", "cue", "fact", "doctrine", "species", "spec", "zone-state", "work-bout"];
/// Declarations that carry no id of their own. A `boss` at the top level is a bridge
/// entry that lives beside the boss it is about instead of inside the bridge block.
const SINGLETONS: &[&str] = &["rules", "core", "reaction", "bridge", "boss"];

/// A node being read, with the top-level declaration it belongs to for error locations.
#[derive(Clone, Copy)]
pub(crate) struct At<'a> {
    pub source: &'a SourceNode,
    pub node: &'a Node,
}

impl<'a> At<'a> {
    pub fn top(source: &'a SourceNode) -> At<'a> { At { source, node: &source.node } }
    pub fn error(&self, message: impl std::fmt::Display) -> Error {
        let inner = if std::ptr::eq(self.node, &self.source.node) { String::new() } else { format!(" (in `{}`)", self.node.name()) };
        self.source.error(format!("{message}{inner}"))
    }
    pub fn kids(&self) -> impl Iterator<Item = At<'a>> + 'a { let source = self.source; children(self.node).iter().map(move |node| At { source, node }) }
    pub fn named(&self, name: &'a str) -> impl Iterator<Item = At<'a>> + 'a { self.kids().filter(move |kid| kid.node.name() == name) }
    pub fn kid(&self, name: &'a str) -> Result<Option<At<'a>>> {
        let mut found = self.named(name);
        let first = found.next();
        if found.next().is_some() { return Err(self.error(format!("duplicate field {name}"))); }
        Ok(first)
    }
    pub fn arg_str(&self, index: usize) -> Result<&'a str> { string(self.node, index).ok_or_else(|| self.error(format!("expected a string as argument {}", index + 1))) }
    pub fn arg_int<T: TryFrom<i64>>(&self, index: usize) -> Result<T> {
        let value=self.node.arg(index).ok_or_else(||self.error(format!("expected an integer as argument {}",index+1)))?;
        let number=value.as_integer().ok_or_else(||self.error(if matches!(value,crate::kdl::Value::UnsignedInteger(_)) {"integer argument out of range"} else {"expected an integer argument"}))?;
        T::try_from(number).map_err(|_| self.error("integer argument out of range"))
    }
    pub fn arg_unsigned(&self,index:usize)->Result<u64> {
        self.node.arg(index).and_then(crate::kdl::Value::as_unsigned_integer).ok_or_else(||self.error(format!("argument {} must be a nonnegative integer in range",index+1)))
    }
    pub fn args_str(&self) -> Result<Vec<&'a str>> {
        self.node.entries().iter().filter(|entry| entry.name().is_none()).map(|entry| entry.value().as_string().ok_or_else(|| self.error("expected string arguments"))).collect()
    }
    pub fn args_int<T: TryFrom<i64>>(&self) -> Result<Vec<T>> {
        self.node.entries().iter().filter(|entry| entry.name().is_none()).map(|entry| entry.value().as_integer().and_then(|value| T::try_from(value).ok()).ok_or_else(|| self.error("expected integer arguments in range"))).collect()
    }
    pub fn prop_str(&self, name: &str) -> Option<&'a str> { self.node.prop(name).and_then(|value| value.as_string()) }
    pub fn need_str(&self, name: &str) -> Result<&'a str> { self.prop_str(name).ok_or_else(|| self.error(format!("missing string property {name}"))) }
    pub fn prop_int<T: TryFrom<i64>>(&self, name: &str) -> Result<Option<T>> {
        match self.node.prop(name) {
            None => Ok(None),
            Some(value) => value.as_integer().and_then(|value| T::try_from(value).ok()).map(Some).ok_or_else(|| self.error(format!("property {name} must be an integer in range"))),
        }
    }
    pub fn int_or<T: TryFrom<i64>>(&self, name: &str, default: T) -> Result<T> { Ok(self.prop_int(name)?.unwrap_or(default)) }
    pub fn need_int<T: TryFrom<i64>>(&self, name: &str) -> Result<T> { self.prop_int(name)?.ok_or_else(|| self.error(format!("missing integer property {name}"))) }
    pub fn prop_bool(&self, name: &str) -> Result<bool> {
        match self.node.prop(name) { None => Ok(false), Some(value) => value.as_bool().ok_or_else(|| self.error(format!("property {name} must be #true or #false"))) }
    }
    /// A child holding one integer (`duration 60`), or the default.
    pub fn field_int<T: TryFrom<i64>>(&self, name: &'a str, default: T) -> Result<T> { match self.kid(name)? { Some(kid) => kid.arg_int(0), None => Ok(default) } }
    pub fn need_field_int<T: TryFrom<i64>>(&self, name: &'a str) -> Result<T> { self.kid(name)?.ok_or_else(|| self.error(format!("missing field {name}")))?.arg_int(0) }
    /// A flag child: present with no argument, or with an explicit boolean.
    pub fn flag(&self, name: &'a str) -> Result<bool> {
        match self.kid(name)? { None => Ok(false), Some(kid) => match kid.node.arg(0) { None => Ok(true), Some(value) => value.as_bool().ok_or_else(|| kid.error("expected #true or #false")) } }
    }
    pub fn allow(&self, properties: &[&str], kids: &[&str]) -> Result<()> { check_fields(self.source, self.node, kids, properties) }
}

/// Function-call syntax shared by quantities, predicates and selectors: `name(arg, ...)`.
#[derive(Debug)]
pub(crate) struct Call {
    pub name: String,
    pub args: Vec<Call>,
}

pub(crate) fn parse_call(at: At<'_>, text: &str) -> Result<Call> {
    fn call(at: At<'_>, bytes: &[u8], pos: &mut usize) -> Result<Call> {
        while bytes.get(*pos).is_some_and(|byte| byte.is_ascii_whitespace()) { *pos += 1; }
        let start = *pos;
        while bytes.get(*pos).is_some_and(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b':' | b'.')) { *pos += 1; }
        if start == *pos { return Err(at.error("expected a name or number in expression")); }
        let name = String::from_utf8_lossy(&bytes[start..*pos]).into_owned();
        let mut args = Vec::new();
        while bytes.get(*pos).is_some_and(|byte| byte.is_ascii_whitespace()) { *pos += 1; }
        if bytes.get(*pos) == Some(&b'(') {
            *pos += 1;
            loop {
                while bytes.get(*pos).is_some_and(|byte| byte.is_ascii_whitespace()) { *pos += 1; }
                if bytes.get(*pos) == Some(&b')') { *pos += 1; break; }
                args.push(call(at, bytes, pos)?);
                while bytes.get(*pos).is_some_and(|byte| byte.is_ascii_whitespace()) { *pos += 1; }
                match bytes.get(*pos) { Some(b',') => *pos += 1, Some(b')') => { *pos += 1; break; } _ => return Err(at.error("expected `,` or `)` in expression")) }
            }
        }
        Ok(Call { name, args })
    }
    let mut pos = 0;
    let parsed = call(at, text.as_bytes(), &mut pos)?;
    if text[pos..].trim().is_empty() { Ok(parsed) } else { Err(at.error(format!("unexpected text after expression: {}", &text[pos..]))) }
}

/// Name resolution for one pack being compiled.
pub(crate) struct Names {
    pub ids: Ids,
    pub tags: Vec<String>,
    requires_stress:bool,
    requires_defeat:bool,
}

impl Names {
    pub fn get(&self, at: At<'_>, category: &str, name: &str) -> Result<u16> {
        self.ids.values.get(&(category.to_owned(), name.to_owned())).copied().ok_or_else(|| at.error(format!("unknown {category} {name}")))
    }
    pub fn tag(&mut self, name: &str) -> TagId {
        let index = self.tags.iter().position(|tag| tag == name).unwrap_or_else(|| { self.tags.push(name.to_owned()); self.tags.len() - 1 });
        TagId(index as u16)
    }
    pub fn tag_list(&mut self, text: Option<&str>) -> Vec<TagId> {
        let mut tags: Vec<TagId> = text.unwrap_or("").split_whitespace().map(|tag| self.tag(tag)).collect();
        tags.sort();
        tags.dedup();
        tags
    }
    fn gauge(&self, at: At<'_>, name: &str) -> Result<GaugeId> { Ok(GaugeId(self.get(at, "gauge", name)? as u8)) }
    fn stat(&self, at: At<'_>, name: &str) -> Result<StatId> { Ok(StatId(self.get(at, "stat", name)? as u8)) }
    fn status(&self, at: At<'_>, name: &str) -> Result<StatusId> { Ok(StatusId(self.get(at, "status", name)?)) }
    fn ability(&self, at: At<'_>, name: &str) -> Result<AbilityId> { Ok(AbilityId(self.get(at, "ability", name)?)) }
    fn channel(&self, at: At<'_>, name: &str) -> Result<ChannelId> { Ok(ChannelId(self.get(at, "channel", name)? as u8)) }

    pub fn quantity(&mut self, at: At<'_>, call: &Call) -> Result<Quantity> {
        let arg = |index: usize| call.args.get(index).map(|arg| arg.name.as_str()).ok_or_else(|| at.error(format!("{} needs an argument", call.name)));
        Ok(match call.name.as_str() {
            "const" => Quantity::Const(arg(0)?.parse().map_err(|_| at.error("const needs an integer"))?),
            "stat" => Quantity::Stat(self.stat(at, arg(0)?)?),
            "gauge" => Quantity::Gauge(self.gauge(at, arg(0)?)?),
            "gauge-share" => Quantity::GaugeShare(self.gauge(at, arg(0)?)?),
            "status-stacks" => Quantity::StatusStacks(self.status(at, arg(0)?)?),
            "part-condition" => Quantity::PartCondition(self.tag(arg(0)?)),
            "part-integrity-share" => Quantity::PartIntegrityShare(self.tag(arg(0)?)),
            "capacity" => Quantity::Capacity(CapacityId(self.get(at, "capacity", arg(0)?)? as u8)),
            "count" => Quantity::Count(Box::new(self.selector(at, call.args.first().ok_or_else(|| at.error("count needs a selector"))?)?)),
            "ticks-since" => Quantity::TicksSince(match arg(0)? {
                "hit-taken" => Moment::HitTaken, "hit-dealt" => Moment::HitDealt, "missed" => Moment::Missed, "guarded" => Moment::Guarded,
                "acted" => Moment::Acted, "wounded" => Moment::Wounded, "ally-fell" => Moment::AllyFell, "battle-start" => Moment::BattleStart,
                other => return Err(at.error(format!("unknown moment {other}"))),
            }),
            "known-confidence" => Quantity::KnownConfidence(FactKey(self.get(at, "fact", arg(0)?)?)),
            "threat-eta" => Quantity::ThreatEta,
            "threat-read" => Quantity::ThreatRead,
            "watched-read" => Quantity::WatchedRead,
            "proficiency" => Quantity::Proficiency,
            "tide" => Quantity::Tide,
            "retreat-threshold" => Quantity::RetreatThreshold,
            "potion-threshold" => Quantity::PotionThreshold,
            "threat" => Quantity::Threat,
            "distance" => Quantity::Distance,
            "of-actor" => Quantity::OfActor(Box::new(self.quantity(at, call.args.first().ok_or_else(|| at.error("of-actor needs a quantity"))?)?)),
            other => match other.parse::<i32>() { Ok(value) if call.args.is_empty() => Quantity::Const(value), _ => return Err(at.error(format!("unknown quantity {other}"))) },
        })
    }

    pub fn predicate(&mut self, at: At<'_>, call: &Call) -> Result<Predicate> {
        let arg = |index: usize| call.args.get(index).map(|arg| arg.name.as_str()).ok_or_else(|| at.error(format!("{} needs an argument", call.name)));
        Ok(match call.name.as_str() {
            "true" | "always" => Predicate::True,
            "cmp" => {
                if call.args.len() != 3 { return Err(at.error("cmp needs (quantity, op, quantity)")); }
                let op = match call.args[1].name.as_str() { "lt" => Op::Lt, "le" => Op::Le, "eq" => Op::Eq, "ge" => Op::Ge, "gt" => Op::Gt, other => return Err(at.error(format!("unknown comparison {other}"))) };
                Predicate::Cmp(self.quantity(at, &call.args[0])?, op, self.quantity(at, &call.args[2])?)
            }
            "has-tag" => Predicate::HasTag(self.tag(arg(0)?)),
            "not" => Predicate::Not(Box::new(self.predicate(at, call.args.first().ok_or_else(|| at.error("not needs a predicate"))?)?)),
            "and" => Predicate::And(call.args.iter().map(|inner| self.predicate(at, inner)).collect::<Result<_>>()?),
            "or" => Predicate::Or(call.args.iter().map(|inner| self.predicate(at, inner)).collect::<Result<_>>()?),
            "known" => Predicate::Known(FactKey(self.get(at, "fact", arg(0)?)?)),
            // What is believed is a number, or a channel by name.
            "believes" => {
                let value = arg(1)?;
                let value = match (value.parse::<i32>(), self.ids.values.get(&("channel".to_owned(), value.to_owned()))) { (Ok(number), _) => number, (_, Some(channel)) => *channel as i32, _ => i32::from(self.tag(value).0) };
                Predicate::Believes(FactKey(self.get(at, "fact", arg(0)?)?), value)
            }
            "expects" => Predicate::Expects(self.tag(arg(0)?)),
            "leads" => Predicate::Leads,
            "ally-shaken" => Predicate::AllyShaken,
            "awaiting-switch" => Predicate::AwaitingSwitch,
            "switch-opening" => Predicate::SwitchOpening,
            "exposed" => Predicate::Exposed(match arg(0)? { "any" => None, tag => Some(self.tag(tag)) }),
            "in-range" => Predicate::InRange(band(at, arg(0)?)?),
            "ability-ready" => Predicate::AbilityReady(self.ability(at, arg(0)?)?),
            "opening" => Predicate::Opening(match call.args.first() { Some(range) => band(at, &range.name)?, None => 0 }),
            other => return Err(at.error(format!("unknown predicate {other}"))),
        })
    }

    pub fn selector(&mut self, at: At<'_>, call: &Call) -> Result<Selector> {
        let arg = |index: usize| call.args.get(index).map(|arg| arg.name.as_str()).ok_or_else(|| at.error(format!("{} needs an argument", call.name)));
        let number = |index: usize| -> Result<u8> { arg(index)?.parse().map_err(|_| at.error(format!("{} needs a small integer", call.name))) };
        Ok(match call.name.as_str() {
            "self" => Selector::Own,
            "ally" => Selector::Ally,
            "enemy" => Selector::Enemy,
            "allies" => Selector::Allies,
            "enemies" => Selector::Enemies,
            "lowest" => Selector::Lowest(self.quantity(at, call.args.first().ok_or_else(|| at.error("lowest needs a quantity"))?)?),
            "highest" => Selector::Highest(self.quantity(at, call.args.first().ok_or_else(|| at.error("highest needs a quantity"))?)?),
            "nearest" => Selector::Nearest,
            "part" => Selector::Part(match arg(0)? { "exposed" | "any" => None, tag => Some(self.tag(tag)) }),
            "row" => Selector::Row(match arg(0)? { "front" => 0, "support" => 1, "rear" => 2, _ => number(0)? }),
            "lane" => Selector::Lane(number(0)?),
            "cone" => Selector::Cone(number(0)?),
            "line" => Selector::Line,
            "chain" => Selector::Chain(number(0)?),
            "zone" => Selector::Zone(ZoneId(number(0)?)),
            other => return Err(at.error(format!("unknown selector {other}"))),
        })
    }

    fn pred(&mut self, at: At<'_>, text: Option<&str>) -> Result<Predicate> {
        match text { None => Ok(Predicate::True), Some(text) => { let call = parse_call(at, text)?; self.predicate(at, &call) } }
    }

    fn modifier(&mut self, at: At<'_>) -> Result<Modifier> {
        at.allow(&["stat", "kind", "amount", "category", "per-stack"], &[])?;
        let kind = match at.prop_str("kind").unwrap_or("flat") { "flat" => ModKind::Flat, "stage" => ModKind::Stage, "permille" => ModKind::Permille, other => return Err(at.error(format!("unknown modifier kind {other}"))) };
        // Categories share the tag table; 0 means "stacks with everything", so offset by one.
        let category = at.prop_str("category").map_or(0, |category| self.tag(&format!("category:{category}")).0 + 1);
        Ok(Modifier { stat: self.stat(at, at.need_str("stat")?)?, kind, amount: at.need_int("amount")?, category, per_stack: at.prop_bool("per-stack")? })
    }

    fn effects(&mut self, at: At<'_>) -> Result<Vec<Effect>> { at.named("effect").map(|effect| self.effect(effect)).collect() }

    fn effect(&mut self, at: At<'_>) -> Result<Effect> {
        let who = |at: At<'_>| -> Result<Who> { Ok(match at.prop_str("who").unwrap_or("target") { "target" => Who::Target, "actor" | "self" => Who::Actor, other => return Err(at.error(format!("unknown who {other}"))) }) };
        let kind = at.arg_str(0)?;
        Ok(match kind {
            "damage" => {
                at.allow(&["channel", "scale", "power", "accuracy", "penetration", "unavoidable", "local-tags", "local-tissues", "guard-damage"], &["on-hit", "on-contact", "on-guard"])?;
                let on_hit = match at.kid("on-hit")? { Some(block) => { block.allow(&[], &["effect"])?; self.effects(block)? } None => Vec::new() };
                Effect::Damage(DamageSpec {guard_damage:at.int_or("guard-damage",0)?.max(0),
                    local_tags: self.tag_list(at.prop_str("local-tags")),
                    local_tissues:self.tag_list(at.prop_str("local-tissues")),
                    on_contact: match at.kid("on-contact")? {Some(block)=>self.effects(block)?,None=>Vec::new()},
                    on_guard: match at.kid("on-guard")? {Some(block)=>self.effects(block)?,None=>Vec::new()},
                    power: match at.prop_int::<i32>("power")? { Some(power) => Power::Fixed(power), None => Power::Weapon },
                    scale: at.int_or("scale", 1000)?,
                    channel: at.prop_str("channel").map(|channel| self.channel(at, channel)).transpose()?,
                    accuracy: at.int_or("accuracy", 0)?, penetration: at.int_or("penetration", 0)?, unavoidable: at.prop_bool("unavoidable")?, on_hit,
                })
            }
            "heal" | "restore" | "drain" => {
                at.allow(&["gauge", "amount", "share", "quantity", "who"], &[])?;
                let gauge = match (kind, at.prop_str("gauge")) { (_, Some(gauge)) => self.gauge(at, gauge)?, ("heal", None) => self.gauge(at, "vitality")?, _ => return Err(at.error("missing gauge")) };
                let sign = if kind == "drain" { -1 } else { 1 };
                let (amount, share) = match (at.prop_int::<i32>("amount")?, at.prop_int::<i32>("share")?, at.prop_str("quantity")) {
                    (Some(amount), None, None) => (Quantity::Const(sign * amount), false),
                    (None, Some(share), None) => (Quantity::Const(sign * share), true),
                    (None, None, Some(text)) if sign == 1 => { let call = parse_call(at, text)?; (self.quantity(at, &call)?, false) }
                    _ => return Err(at.error("give exactly one of amount, share or quantity")),
                };
                Effect::Gauge { gauge, amount, share, who: who(at)? }
            }
            "strain" | "ease" => {
                self.requires_stress=true;
                at.allow(&["amount","who"],&[])?;
                let _=self.gauge(at,"stress")?;
                let amount=at.need_int("amount")?;
                if amount<0 {return Err(at.error("strain and ease need a nonnegative amount"));}
                if kind=="strain" {Effect::Strain {amount,who:who(at)?}} else {Effect::Ease {amount,who:who(at)?}}
            }
            "visor" => {at.allow(&["open"],&[])?;Effect::Visor {open:at.prop_bool("open")?}},
            "draw"=>{at.allow(&["equipment"],&[])?;Effect::Draw {equipment:EquipmentId(self.get(at,"equipment",at.need_str("equipment")?)?)}},
            "switch" => {at.allow(&[],&[])?;Effect::Switch}
            "cover" => {at.allow(&["ticks"],&[])?;let ticks=at.need_int("ticks")?;if ticks==0 {return Err(at.error("cover needs positive ticks"));}Effect::Cover {ticks}}
            "treat" => { at.allow(&["class", "who"], &[])?; Effect::Treat { class: self.tag(&format!("treat:{}", at.need_str("class")?)), who: who(at)? } }
            "apply-status" => {
                at.allow(&["ticks", "stacks", "who", "scope"], &[])?;
                let scope=match at.prop_str("scope").unwrap_or("body") {"body"=>StatusScope::Body,"contact"=>StatusScope::Contact,other=>return Err(at.error(format!("unknown status scope {other}; expected body or contact")))};
                Effect::ApplyStatus { status:self.status(at,at.arg_str(1)?)?,ticks:at.int_or("ticks",0)?,stacks:at.int_or("stacks",1)?,who:who(at)?,scope }
            }
            "remove-status" => { at.allow(&["tag", "who"], &[])?; Effect::RemoveStatus { tag: self.tag(at.need_str("tag")?), who: who(at)? } }
            "wound" => { at.allow(&["wound", "part"], &[])?; Effect::Wound { wound: WoundId(self.get(at, "wound", at.need_str("wound")?)? as u8), part: self.tag(at.need_str("part")?) } }
            "sever" => { at.allow(&["part"], &[])?; Effect::Sever { part: self.tag(at.need_str("part")?) } }
            "shift-time" => { at.allow(&["ticks", "who"], &[])?; Effect::ShiftTime { ticks: at.need_int("ticks")?, who: who(at)? } }
            "move" => { at.allow(&["dir", "bands", "careful"], &[])?; Effect::Move { dir: match at.need_str("dir")? { "toward" => MoveDir::Toward, "away" => MoveDir::Away, other => return Err(at.error(format!("unknown direction {other}"))) }, bands: at.int_or("bands", 1)?, careful: at.prop_bool("careful")? } }
            "rouse" => { at.allow(&["vitality"], &[])?; Effect::Rouse { vitality: at.need_int("vitality")? } }
            "push" => { at.allow(&["bands"], &[])?; Effect::Push { bands: at.int_or("bands", 1)? } }
            "pull" => { at.allow(&["bands"], &[])?; Effect::Pull { bands: at.int_or("bands", 1)? } }
            "summon" => { at.allow(&["species", "count"], &[])?; Effect::Summon { species: SpeciesId(self.get(at, "species", at.need_str("species")?)?), count: at.int_or("count", 1)? } }
            "reveal" => { at.allow(&["fact", "value"], &[])?; Effect::Reveal { fact: FactKey(self.get(at, "fact", at.need_str("fact")?)?), value: at.int_or("value", 1)? } }
            "report-defeat" => {
                at.allow(&["share"],&[])?;self.requires_defeat=true;
                let share=at.int_or("share",1000)?;
                if !(0..=1000).contains(&share) {return Err(at.error("report confidence share must be between 0 and 1000"));}
                Effect::ReportDefeat {share}
            }
            "trigger" => { at.allow(&["ability"], &[])?; Effect::Trigger { ability: self.ability(at, at.need_str("ability")?)? } }
            "if" => {
                at.allow(&["when"], &["then", "else"])?;
                let block = |names: &mut Names, name: &'static str| -> Result<Vec<Effect>> { match at.kid(name)? { Some(block) => { block.allow(&[], &["effect"])?; names.effects(block) } None => Ok(Vec::new()) } };
                Effect::If { when: self.pred(at, Some(at.need_str("when")?))?, then: block(self, "then")?, otherwise: block(self, "else")? }
            }
            "repeat" => { at.allow(&["times"], &["effect"])?; Effect::Repeat { times: at.need_int("times")?, effects: self.effects(at)? } }
            "flee" => { at.allow(&[], &[])?; Effect::Leave(Leave::Flee) }
            "surrender" => { at.allow(&[], &[])?; Effect::Leave(Leave::Surrender) }
            "stabilize" => { at.allow(&[], &[])?; Effect::Stabilize }
            "protect" => { at.allow(&["status", "ticks"], &[])?; Effect::Protect { status: self.status(at, at.need_str("status")?)?, ticks: at.need_int("ticks")? } }
            "tempo" => { at.allow(&[], &[])?; Effect::Tempo }
            "rearm" => { at.allow(&[], &[])?; Effect::Rearm }
            "swap" => { at.allow(&[], &[])?; Effect::Swap }
            "warn" => { at.allow(&[], &[])?; Effect::Warn }
            "tell" => {
                at.allow(&["share"], &[])?;
                let share: i32 = at.need_int("share")?;
                if !(1..=1000).contains(&share) { return Err(at.error("tell share is a permille of the speaker's confidence, 1 to 1000")); }
                Effect::Tell { share }
            }
            "order" => { at.allow(&["part"], &[])?; Effect::Order { part: at.prop_str("part").map(|part| self.tag(part)) } }
            "zone" => {
                at.allow(&["state", "clear"], &[])?;
                let name = at.need_str("state")?;
                Effect::Zone { state: self.get(at, "zone-state", name)? as u8, present: !at.prop_bool("clear")? }
            }
            "regrow" | "replace-source" | "regenerate-source" => return Err(at.error("source regrowth and replacement are unsupported: source instances cannot be reused")),
            other => return Err(at.error(format!("unknown effect {other}"))),
        })
    }
}

fn band(at: At<'_>, name: &str) -> Result<u8> {
    Ok(match name { "engaged" => 0, "close" => 1, "far" => 2, other => other.parse().map_err(|_| at.error(format!("unknown range band {other}")))? })
}

fn intent_kind(at: At<'_>, name: &str) -> Result<Option<IntentKind>> {
    Ok(Some(match name {
        "damage" => IntentKind::Damage, "control" => IntentKind::Control, "defense" | "safety" => IntentKind::Defense, "heal" => IntentKind::Heal,
        "treat" => IntentKind::Treat, "mobility" => IntentKind::Mobility, "escape" => IntentKind::Escape, "support" => IntentKind::Support,
        "speech" => IntentKind::Speech, "work" => IntentKind::Work, "idle" => IntentKind::Idle,
        // Shape words describe the selector and carry no weight of their own.
        "single" | "area" | "self" => return Ok(None),
        other => return Err(at.error(format!("unknown intent {other}"))),
    }))
}

fn trigger_kind(at: At<'_>, name: &str) -> Result<TriggerKind> {
    Ok(match name {
        "attacked" => TriggerKind::Attacked, "ally-attacked" => TriggerKind::AllyAttacked, "leaves-reach" => TriggerKind::LeavesReach,
        "action-begun" => TriggerKind::ActionBegun, "hit-taken" => TriggerKind::HitTaken, "hit-dealt" => TriggerKind::HitDealt,
        "part-lost" => TriggerKind::PartLost, "kill" => TriggerKind::Kill, "ally-down" => TriggerKind::AllyDown, "applied" => TriggerKind::Applied,
        "expired" => TriggerKind::Expired, "parried" => TriggerKind::Parried,
        other => return Err(at.error(format!("unknown trigger {other}"))),
    })
}

/// `(relative path, blake3)` of each source file of a pack.
pub(crate) type SourceHashes = Vec<(String, [u8; 32])>;

/// Reads one facet of a pack directory into located top-level nodes.
pub(crate) fn read_pack(dir: &Path, facet: Facet, categories: &[&str], singletons: &[&str]) -> Result<(Vec<SourceNode>, SourceHashes)> {
    let mut nodes: Vec<SourceNode> = Vec::new();
    let mut sources = Vec::new();
    for file in read_facet(dir, facet)? {
        sources.push((file.path, file.blake3));
        for source in file.nodes {
            if !categories.contains(&source.category()) && !singletons.contains(&source.category()) { return Err(source.error(format!("unknown category {}", source.category()))); }
            if categories.contains(&source.category()) && nodes.iter().any(|existing| existing.category() == source.category() && existing.name().ok() == source.name().ok()) { return Err(source.error("duplicate entity")); }
            nodes.push(source);
        }
    }
    Ok((nodes, sources))
}

/// Compiles a battle rules pack, writing `<dir>/ids.lock` only after validation succeeds.
pub fn compile_battle(dir: &Path) -> Result<BattlePack> { compile_battle_layers(&[dir]) }

/// Compiles several directories as one pack: later layers add to earlier ones. Ids are
/// dense in layer order, so everything in the first layer keeps the id it has when that
/// layer is compiled alone, and each layer's lock lists the pack up to and including it.
/// Only the last layer's lock is written.
pub fn compile_battle_layers(dirs: &[&Path]) -> Result<BattlePack> {
    compile_battle_layers_with_calibration(dirs,&a2_base::calibration::CALIBRATION)
}

/// Compile layers with the same calibration used by the world compiler.
pub fn compile_battle_layers_with_calibration(dirs: &[&Path], calibration:&a2_base::calibration::Calibration) -> Result<BattlePack> {
    let (pack, lock) = compile_layers_unlocked_with_calibration(dirs,calibration)?;
    write_lock(&lock_path(dirs.last().expect("at least one layer"), Facet::Battle)?, &lock)?;
    Ok(pack)
}

/// Compiles and lints without touching the lock, for fixtures that are meant to fail.
pub fn compile_battle_unlocked(dir: &Path) -> Result<(BattlePack, String)> { compile_layers_unlocked(&[dir]) }

/// A named effective declaration for read-only semantic review. Identity remains
/// authored names, so unrelated source-order ID changes do not invalidate a review.
pub struct SemanticDeclaration {
    pub category:String,
    pub name:String,
    pub path:String,
    pub definition:Node,
}

pub fn semantic_declarations(dir:&Path)->Result<Vec<SemanticDeclaration>> {
    let (mut nodes,_)=read_pack(dir,Facet::Battle,CATEGORIES,SINGLETONS)?;
    let calibrator=crate::calibrate::Calibrator::new(&a2_base::calibration::CALIBRATION);
    calibrator.validate()?;
    let classes=if calibrator.needs_boss_classes() {crate::calibrate::read_boss_classes(dir)?}else{std::collections::BTreeMap::new()};
    calibrator.battle(&mut nodes,&classes)?;
    Ok(nodes.into_iter().map(|source|SemanticDeclaration {
        category:source.category().to_owned(),
        name:source.name().unwrap_or("").to_owned(),
        path:source.path,
        definition:source.node,
    }).collect())
}

pub fn compile_layers_unlocked(dirs: &[&Path]) -> Result<(BattlePack, String)> {
    compile_layers_unlocked_with_calibration(dirs,&a2_base::calibration::CALIBRATION)
}

/// Compile and validate effective battle values without writing an ID lock.
pub fn compile_layers_unlocked_with_calibration(dirs: &[&Path], calibration:&a2_base::calibration::Calibration) -> Result<(BattlePack, String)> {
    compile_layers_unlocked_using_classes(dirs,calibration,None)
}

/// Compile a battle beside an effective world pack, including its resolved boss kinds.
pub fn compile_battle_for_world(dir:&Path,world:&a2_content::Content)->Result<BattlePack> {
    compile_battle_for_world_with_calibration(dir,world,&a2_base::calibration::CALIBRATION)
}

/// Compile both rule domains with one explicit profile and an authoritative world classification.
pub fn compile_battle_for_world_with_calibration(dir:&Path,world:&a2_content::Content,calibration:&a2_base::calibration::Calibration)->Result<BattlePack> {
    let (pack,lock)=compile_layers_unlocked_for_world_with_calibration(&[dir],world,calibration)?;
    write_lock(&lock_path(dir,Facet::Battle)?,&lock)?;
    Ok(pack)
}

/// Compile layers without locks using the already compiled world's boss classifications.
pub fn compile_layers_unlocked_for_world_with_calibration(dirs:&[&Path],world:&a2_content::Content,calibration:&a2_base::calibration::Calibration)->Result<(BattlePack,String)> {
    let classes:std::collections::BTreeMap<_,_>=world.bosses.iter().map(|boss|(boss.name.clone(),boss.field)).collect();
    let compiler=crate::calibrate::Calibrator::new(calibration);
    compiler.validate()?;
    let stamp=world.meta.sources.iter().find(|source|source.path==crate::calibrate::SOURCE_PATH).map(|source|source.blake3);
    if stamp!=Some(compiler.stamp(&classes)) {return Err(Error::new("effective world pack does not match the requested calibration"));}
    let result=compile_layers_unlocked_using_classes(dirs,calibration,Some(&classes))?;
    check_bridge(world,&result.0)?;
    Ok(result)
}

fn compile_layers_unlocked_using_classes(dirs:&[&Path],calibration:&a2_base::calibration::Calibration,world_classes:Option<&std::collections::BTreeMap<String,bool>>)->Result<(BattlePack,String)> {
    let dir = *dirs.first().ok_or_else(|| Error::new("a battle pack needs at least one directory"))?;
    if *calibration!=a2_base::calibration::Calibration::default() { compile_layers_unlocked_with_calibration(dirs,&a2_base::calibration::Calibration::default())?; }
    let (mut nodes, mut sources) = read_pack(dir, Facet::Battle, CATEGORIES, SINGLETONS)?;
    for layer in &dirs[1..] {
        let (more, hashes) = read_pack(layer, Facet::Battle, CATEGORIES, SINGLETONS)?;
        for source in more {
            if nodes.iter().any(|existing| existing.category() == source.category() && CATEGORIES.contains(&source.category()) && existing.name().ok() == source.name().ok()) { return Err(source.error("duplicate entity: a layer may add to the pack below it, not redefine it")); }
            if matches!(source.category(), "rules" | "core" | "bridge" | "boss") { return Err(source.error("rules, core, bridge and bosses belong to the base layer")); }
            nodes.push(source);
        }
        let prefix = layer.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        sources.extend(hashes.into_iter().map(|(path, hash)| (format!("{prefix}/{path}"), hash)));
    }
    let calibrator=crate::calibrate::Calibrator::new(calibration);
    calibrator.validate()?;
    let classes=if let Some(classes)=world_classes {classes.clone()}else if calibrator.needs_boss_classes() {crate::calibrate::read_boss_classes(dir)?}else{std::collections::BTreeMap::new()};
    calibrator.battle(&mut nodes,&classes)?;
    sources.push((crate::calibrate::SOURCE_PATH.to_owned(),calibrator.stamp(&classes)));
    let (ids, mut lock) = assign_dense_ids(&nodes, CATEGORIES)?;
    // Tags are numbered as they are first met while compiling. Seeding them from the pack
    // below keeps every tag of a lower layer at the number it has there.
    let below = if dirs.len() > 1 { compile_layers_unlocked_using_classes(&dirs[..dirs.len() - 1],calibration,world_classes)?.0.tags } else { Vec::new() };
    let mut names = Names { ids, tags: below, requires_stress:false,requires_defeat:false };
    let mut pack = BattlePack { name: pack_name(dir)?, sources, doctrine_scoring:calibration.doctrine_scoring,battle_physics:calibration.battle_physics, ..BattlePack::default() };
    let of = |category: &'static str| nodes.iter().filter(move |source| source.category() == category);
    let one = |category: &str| -> Result<&SourceNode> {
        let mut found = nodes.iter().filter(|source| source.category() == category);
        let first = found.next().ok_or_else(|| Error::new(format!("{}: exactly one `{category}` block is required", dir.display())))?;
        if let Some(second) = found.next() { return Err(second.error(format!("duplicate {category} block"))); }
        Ok(first)
    };

    pack.attributes = of("attribute").map(|source| source.name().map(str::to_owned)).collect::<Result<_>>()?;
    pack.capacities = of("capacity").map(|source| source.name().map(str::to_owned)).collect::<Result<_>>()?;
    pack.slots = of("slot").map(|source| source.name().map(str::to_owned)).collect::<Result<_>>()?;
    for category in ["attribute", "capacity", "slot", "cue"] { for source in of(category) { At::top(source).allow(&[], &[])?; } }
    pack.cues = of("cue").map(|source| Ok(CueDef { name: source.name()?.to_owned() })).collect::<Result<_>>()?;
    for source in of("fact") { let at = At::top(source); at.allow(&["salience", "contradicts"], &[])?; pack.facts.push(FactDef { name: source.name()?.to_owned(), salience: at.int_or("salience", 10)?, contradicts: None }); }
    for (index, source) in of("fact").enumerate() {
        let at = At::top(source);
        let Some(other) = at.prop_str("contradicts") else { continue; };
        let found = pack.facts.iter().position(|def| def.name == other).ok_or_else(|| at.error(format!("unknown fact {other}")))?;
        if found == index { return Err(at.error("a fact cannot contradict itself: two values of one fact about one subject already exclude each other")); }
        pack.facts[index].contradicts = Some(FactKey(found as u16));
    }

    for source in of("stat") {
        let at = At::top(source);
        at.allow(&[], &["base", "add", "scale-by", "clamp", "stage"])?;
        let mut def = StatDef { name: source.name()?.to_owned(), base: at.field_int("base", 0)?, min: i32::MIN / 4, max: i32::MAX / 4, ..StatDef::default() };
        for term in at.named("add") {
            term.allow(&["attribute", "stat", "permille"], &[])?;
            let source = match (term.prop_str("attribute"), term.prop_str("stat")) {
                (Some(attribute), None) => StatSource::Attribute(AttributeId(names.get(term, "attribute", attribute)? as u8)),
                (None, Some(stat)) => StatSource::Stat(names.stat(term, stat)?),
                _ => return Err(term.error("add needs exactly one of attribute or stat")),
            };
            def.terms.push(StatTerm { source, permille: term.int_or("permille", 1000)? });
        }
        if let Some(scale) = at.kid("scale-by")? { for capacity in scale.args_str()? { def.scale_by.push(CapacityId(names.get(scale, "capacity", capacity)? as u8)); } }
        if let Some(clamp) = at.kid("clamp")? { def.min = clamp.arg_int(0)?; def.max = clamp.arg_int(1)?; if def.min > def.max { return Err(clamp.error("clamp minimum exceeds maximum")); } }
        if let Some(stage) = at.kid("stage")? { stage.allow(&["step", "cap"], &[])?; def.stage_step = stage.need_int("step")?; def.stage_cap = stage.need_int("cap")?; }
        pack.stats.push(def);
    }
    pack.stat_order = stat_order(&pack.stats, &nodes)?;

    for source in of("channel") {
        let at = At::top(source);
        at.allow(&["ablation", "transfer", "poise", "sever-at", "shock", "elemental"], &[])?;
        pack.channels.push(ChannelDef { name: source.name()?.to_owned(), ablation: at.int_or("ablation", 0)?, transfer: at.int_or("transfer", 0)?, poise: at.int_or("poise", 0)?, sever_at: at.int_or("sever-at", 1000)?, shock: at.int_or("shock", 0)?, elemental: at.prop_bool("elemental")? });
    }

    for source in of("gauge") {
        let at = At::top(source);
        at.allow(&[], &["max", "start", "regen", "visibility", "persistent", "threshold"])?;
        let mut def = GaugeDef { name: source.name()?.to_owned(), start: at.field_int("start", 1000)?, persistent: at.flag("persistent")?, rest: 1000, ..GaugeDef::default() };
        if let Some(max) = at.kid("max")? { max.allow(&["base", "stat"], &[])?; def.max_base = max.int_or("base", 0)?; def.max_stat = max.prop_str("stat").map(|stat| names.stat(max, stat)).transpose()?; }
        if let Some(regen) = at.kid("regen")? { regen.allow(&["rest", "stat"], &[])?; def.regen = regen.arg_int(0)?; def.rest = regen.int_or("rest", 1000)?; def.regen_stat = regen.prop_str("stat").map(|stat| names.stat(regen, stat)).transpose()?; }
        if let Some(visibility) = at.kid("visibility")? { def.visibility = match visibility.arg_str(0)? { "banded" => Visibility::Banded, "hidden" => Visibility::Hidden, other => return Err(visibility.error(format!("unknown visibility {other}"))) }; }
        for threshold in at.named("threshold") {
            threshold.allow(&["below", "at-least", "status"], &[])?;
            let (share, below) = match (threshold.prop_int::<i32>("below")?, threshold.prop_int::<i32>("at-least")?) { (Some(share), None) => (share, true), (None, Some(share)) => (share, false), _ => return Err(threshold.error("threshold needs exactly one of below or at-least")) };
            def.thresholds.push(GaugeThreshold { share, below, status: names.status(threshold, threshold.need_str("status")?)? });
        }
        pack.gauges.push(def);
    }

    for source in of("body-plan") {
        let at = At::top(source);
        at.allow(&["engage", "stump-bleed", "stump-treat"], &["part", "threshold"])?;
        let mut def = BodyPlanDef { name: source.name()?.to_owned(), engage: at.int_or("engage", 3)?, wounded_at: 300, crippled_at: 600, capacity_full: vec![0; pack.capacities.len()], stump_bleed: at.int_or("stump-bleed", 0)?, ..BodyPlanDef::default() };
        if def.stump_bleed < 0 { return Err(at.error("stump-bleed is blood lost at each upkeep, and is not negative")); }
        if let Some(class) = at.prop_str("stump-treat") { def.stump_treat = Some(names.tag(&format!("treat:{class}"))); }
        if (def.stump_bleed > 0) != def.stump_treat.is_some() { return Err(at.error("a body whose stumps bleed says what binds them, and only such a body does: stump-bleed and stump-treat go together")); }
        let part_names: Vec<&str> = at.named("part").map(|part| part.arg_str(0)).collect::<Result<_>>()?;
        for part in at.named("part") {
            part.allow(&["parent", "weight", "integrity", "tags", "severable", "vital-share", "side", "source", "tissues", "survival", "height", "inherit-protection"], &["capacity", "slot"])?;
            let name = part.arg_str(0)?;
            let parent = match part.prop_str("parent").unwrap_or("") {
                "" => None,
                parent => {
                    let index = part_names.iter().position(|known| *known == parent).ok_or_else(|| part.error(format!("unknown parent part {parent}")))?;
                    Some(PartId(index as u8))
                }
            };
            let mut tags = names.tag_list(part.prop_str("tags"));
            // Every part answers to its own name, so a called shot can name it exactly.
            let own = names.tag(name);
            if !tags.contains(&own) { tags.push(own); tags.sort(); }
            let mut capacities = Vec::new();
            for capacity in part.named("capacity") {
                let id = CapacityId(names.get(capacity, "capacity", capacity.arg_str(0)?)? as u8);
                let amount: i32 = capacity.arg_int(1)?;
                if amount<0 {return Err(capacity.error("part capacity contribution must not be negative"));}
                def.capacity_full[id.index()] = def.capacity_full[id.index()].checked_add(amount).ok_or_else(||capacity.error("body capacity contributions exceed the supported integer range"))?;
                capacities.push((id, amount));
            }
            let slots = part.named("slot").map(|slot| Ok(EquipSlot(names.get(slot, "slot", slot.arg_str(0)?)? as u8))).collect::<Result<_>>()?;
            def.parts.push(PartDef {
                inherit_protection:part.prop_bool("inherit-protection")?,tissues: names.tag_list(part.prop_str("tissues")), survival: part.prop_str("survival").map(|group|names.tag(&format!("survival:{group}"))), height: part.int_or("height",1)?,
                name: name.to_owned(), name_tag: own, parent, weight: part.need_int("weight")?, integrity: part.need_int("integrity")?, tags,
                severable: part.prop_bool("severable")?, vital_share: part.int_or("vital-share", 1000)?, capacities, slots,
                side: match part.prop_str("side").unwrap_or("center") { "center" => BodySide::Center, "left" => BodySide::Left, "right" => BodySide::Right, other => return Err(part.error(format!("unknown side {other}"))) },
                source: part.prop_int("source")?,
            });
            if def.parts.last().is_some_and(|part| part.integrity <= 0) { return Err(part.error("part integrity must be positive")); }
        }
        if def.parts.is_empty() || def.parts.len() > 64 { return Err(at.error("a body plan needs 1..=64 parts")); }
        for threshold in at.named("threshold") {
            threshold.allow(&["share"], &[])?;
            match threshold.arg_str(0)? { "wounded" => def.wounded_at = threshold.need_int("share")?, "crippled" => def.crippled_at = threshold.need_int("share")?, other => return Err(threshold.error(format!("unknown body threshold {other}; severing is authored per channel"))) }
        }
        if part_names.iter().enumerate().any(|(i,name)|part_names[..i].contains(name)) {return Err(at.error("duplicate anatomical instance name"));}
        for start in 0..def.parts.len() {
            let mut visited=vec![false;def.parts.len()];let mut next=Some(PartId(start as u8));
            while let Some(part)=next {if visited[part.index()] {return Err(at.error("cyclic anatomy attachment"));}visited[part.index()]=true;next=def.parts[part.index()].parent;}
        }

        pack.bodies.push(def);
    }

    for source in of("wound") {
        let at = At::top(source);
        at.allow(&[], &["channels", "depth", "part-tags", "severity", "bleed", "clots", "penalty", "shock", "permanent", "heal-days", "needs-treatment", "treat", "weight", "cripples", "tissues", "impairs", "destroys"])?;
        let depth = at.kid("depth")?.ok_or_else(|| at.error("missing field depth"))?;
        let mut def = WoundDef {
            name: source.name()?.to_owned(), depth_min: depth.arg_int(0)?, depth_max: depth.arg_int(1)?, severity: at.field_int("severity", 1)?, bleed: at.field_int("bleed", 0)?, clots: at.field_int("clots", 0)?,
            penalty: at.field_int("penalty", 0)?, shock: at.field_int("shock", 0)?, permanent: at.flag("permanent")?, heal_days: at.field_int("heal-days", 0)?,
            needs_treatment: at.flag("needs-treatment")?, weight: at.field_int("weight", 1)?, cripples: at.flag("cripples")?, ..WoundDef::default()
        };
        if let Some(channels) = at.kid("channels")? { for channel in channels.args_str()? { def.channels.push(names.channel(channels, channel)?); } }
        if let Some(tags) = at.kid("part-tags")? { for tag in tags.args_str()? { def.part_tags.push(names.tag(tag)); } }
        if let Some(treat) = at.kid("treat")? { for class in treat.args_str()? { def.treat_tags.push(names.tag(&format!("treat:{class}"))); } }
        if let Some(tissues)=at.kid("tissues")? {for tag in tissues.args_str()? {def.tissues.push(names.tag(tag));}}
        if let Some(impairs)=at.kid("impairs")? {for capacity in impairs.args_str()? {def.impairs.push(CapacityId(names.get(impairs,"capacity",capacity)? as u8));}}
        def.destroys=at.flag("destroys")?;
        if def.treat_tags.len()>64 {return Err(at.error("a wound supports at most 64 treatment dimensions"));}
        pack.wounds.push(def);
    }

    for source in of("prosthetic") {
        let at = At::top(source);
        at.allow(&["mirrors-item"], &["part-tags", "capacity", "integrity"])?;
        let mut def = ProstheticDef { name: source.name()?.to_owned(), integrity: at.field_int("integrity", 1000)?, mirrors: at.prop_str("mirrors-item").map(str::to_owned), ..ProstheticDef::default() };
        let tags = at.kid("part-tags")?.ok_or_else(|| at.error("a prosthetic says which part it replaces: `part-tags \"hand\"`"))?;
        for tag in tags.args_str()? { def.part_tags.push(names.tag(tag)); }
        for capacity in at.named("capacity") {
            let share: i32 = capacity.arg_int(1)?;
            if !(0..=1000).contains(&share) { return Err(capacity.error("a made part restores between 0 and 1000 permille of what the natural one gave")); }
            def.capacities.push((CapacityId(names.get(capacity, "capacity", capacity.arg_str(0)?)? as u8), share));
        }
        if def.integrity <= 0 { return Err(at.error("integrity is a positive permille of the natural part's")); }
        // It must be wearable by something: a part of some body carries every tag it asks for.
        if !pack.bodies.iter().any(|body| body.parts.iter().any(|part| def.part_tags.iter().all(|tag| part.tags.contains(tag)))) { return Err(at.error("no part of any body plan carries all of these tags")); }
        pack.prosthetics.push(def);
    }

    for source in of("family") {
        let at = At::top(source);
        at.allow(&[], &["ability"])?;
        pack.families.push(FamilyDef { name: source.name()?.to_owned(), abilities: at.named("ability").map(|ability| names.ability(ability, ability.arg_str(0)?)).collect::<Result<_>>()? });
    }

    for source in of("equipment") {
        let at = At::top(source);
        at.allow(&["slot", "integrity", "encumbrance", "natural", "tags", "mirrors-item"], &["weapon", "armor", "grants", "modifier"])?;
        let kind = match (at.kid("weapon")?, at.kid("armor")?) {
            (Some(weapon), None) => {
                weapon.allow(&["family", "power", "channel", "penetration", "reach", "hands", "block"], &[])?;
                EquipKind::Weapon(WeaponDef {
                    family: FamilyId(names.get(weapon, "family", weapon.need_str("family")?)? as u8), power: weapon.need_int("power")?, channel: names.channel(weapon, weapon.need_str("channel")?)?,
                    penetration: weapon.int_or("penetration", 0)?, reach: weapon.int_or("reach", 0)?, hands: weapon.int_or("hands", 1)?, block: weapon.int_or("block", 0)?,
                })
            }
            (None, Some(armor)) => {
                armor.allow(&["layer"], &["covers", "protection", "occludes"])?;
                let mut def = ArmorDef {occludes:match armor.kid("occludes")? {Some(tags)=>tags.args_str()?.into_iter().map(|tag|names.tag(tag)).collect(),None=>Vec::new()}, layer: armor.int_or("layer", 1)?, ..ArmorDef::default() };
                for covers in armor.named("covers") { let coverage: i32 = covers.arg_int(1)?; if !(0..=1000).contains(&coverage) { return Err(covers.error("coverage is permille")); } def.covers.push((names.tag(covers.arg_str(0)?), coverage)); }
                for protection in armor.named("protection") { def.protection.push((names.channel(protection, protection.arg_str(0)?)?, protection.arg_int(1)?)); }
                EquipKind::Armor(def)
            }
            _ => return Err(at.error("equipment is exactly one of weapon or armor")),
        };
        let mut abilities = Vec::new();
        for grants in at.named("grants") { for ability in grants.args_str()? { abilities.push(names.ability(grants, ability)?); } }
        pack.equipment.push(EquipmentDef {
            name: source.name()?.to_owned(), slot: EquipSlot(names.get(at, "slot", at.need_str("slot")?)? as u8), kind, integrity: at.int_or("integrity", 100)?,
            encumbrance: at.int_or("encumbrance", 0)?, abilities, modifiers: at.named("modifier").map(|modifier| names.modifier(modifier)).collect::<Result<_>>()?,
            tags: names.tag_list(at.prop_str("tags")), natural: at.prop_bool("natural")?, mirrors: at.prop_str("mirrors-item").map(str::to_owned),
        });
    }

    for source in of("item") {
        let at = At::top(source);
        at.allow(&["ability", "mirrors-item"], &[])?;
        pack.items.push(ItemDef { name: source.name()?.to_owned(), ability: names.ability(at, at.need_str("ability")?)?, mirrors: at.prop_str("mirrors-item").map(str::to_owned) });
    }

    for source in of("stance") {
        let at = At::top(source);
        at.allow(&[], &["modifier"])?;
        pack.stances.push(StanceDef { name: source.name()?.to_owned(), modifiers: at.named("modifier").map(|modifier| names.modifier(modifier)).collect::<Result<_>>()? });
    }

    for source in of("ability") {
        let at = At::top(source);
        at.allow(&["tags"], &["intent", "phases", "cost", "overdraw", "selector", "effect", "telegraph", "interrupt", "cooldown", "charges", "hands", "proficiency", "aimable", "requires", "target-requires", "reaction", "stance", "restricted", "height", "delivery"])?;
        let mut def = AbilityDef { name: source.name()?.to_owned(), tags: names.tag_list(at.prop_str("tags")), ..AbilityDef::default() };
        if let Some(delivery)=at.kid("delivery")? {
            def.delivery=match delivery.arg_str(0)? {
                "contact"=>{delivery.allow(&[],&[])?;Delivery::Contact},
                "projectile"=>{delivery.allow(&["travel-ticks"],&[])?;Delivery::Projectile {travel_ticks:delivery.need_int("travel-ticks")?}},
                "sustained"=>{delivery.allow(&["interval-ticks"],&[])?;Delivery::Sustained {interval_ticks:delivery.need_int("interval-ticks")?}},
                "regrow" | "replacement"=>return Err(delivery.error("source regrowth and replacement delivery are unsupported")),
                other=>return Err(delivery.error(format!("unknown delivery {other}; expected contact, projectile or sustained"))),
            };
        }
        if let Some(intent) = at.kid("intent")? { for word in intent.args_str()? { if let Some(kind) = intent_kind(intent, word)? && !def.intents.contains(&kind) { def.intents.push(kind); } } }
        if let Some(phases) = at.kid("phases")? {
            phases.allow(&["startup", "resolve", "recovery", "active"], &[])?;
            // `resolve` is the length of the striking motion itself and is part of the startup an observer sees.
            def.startup = phases.int_or::<u32>("startup", 0)?.checked_add(phases.int_or::<u32>("resolve", 0)?).ok_or_else(||phases.error("startup and resolve exceed the supported tick range"))?;
            def.active = phases.int_or("active", 0)?;
            def.recovery = phases.int_or("recovery", 0)?;
        }
        for cost in at.named("cost") {
            for entry in cost.node.entries() {
                let name = entry.name().ok_or_else(|| cost.error("cost takes gauge=amount properties"))?;
                let amount = entry.value().as_integer().and_then(|value| i32::try_from(value).ok()).filter(|value| *value >= 0).ok_or_else(|| cost.error("cost amounts are non-negative integers"))?;
                def.costs.push((names.gauge(cost, name)?, amount));
            }
        }
        if def.costs.len() > a2_battle::state::MAX_COSTS { return Err(at.error(format!("an ability draws on at most {} gauges", a2_battle::state::MAX_COSTS))); }
        def.overdraw = at.flag("overdraw")?;
        if let Some(selector) = at.kid("selector")? {
            selector.allow(&["range", "shape"], &[])?;
            let call = parse_call(selector, selector.arg_str(0)?)?;
            let chosen = names.selector(selector, &call)?;
            def.target = match chosen { Selector::Own => TargetKind::Own, Selector::Ally | Selector::Allies => TargetKind::Ally, Selector::Zone(_) => TargetKind::Zone, _ => TargetKind::Enemy };
            // Area shapes spread from a primary target; `allies`/`enemies` need none.
            def.shape = match selector.prop_str("shape") { Some(shape) => { let call = parse_call(selector, shape)?; names.selector(selector, &call)? } None => chosen };
            if matches!(def.shape, Selector::Allies | Selector::Enemies) { def.target = TargetKind::Own; }
            def.reach = match selector.prop_str("range") { None | Some("weapon") => None, Some(range) => Some(band(selector, range)?) };
        } else { def.target = TargetKind::Own; def.shape = Selector::Own; }
        def.effects = names.effects(at)?;
        for telegraph in at.named("telegraph") {
            telegraph.allow(&["at", "cue", "specificity"], &[])?;
            def.telegraph.push(Telegraph { at: telegraph.int_or("at", 0)?, cue: CueId(names.get(telegraph, "cue", telegraph.need_str("cue")?)?), specificity: telegraph.int_or("specificity", 1)? });
        }
        if def.telegraph.len() > 8 { return Err(at.error("an ability has at most 8 telegraph cues")); }
        if let Some(interrupt) = at.kid("interrupt")? {
            interrupt.allow(&["refund", "by"], &[])?;
            let by = interrupt.prop_str("by").unwrap_or("stagger");
            def.interrupt = Interrupt { by_stagger: by.split_whitespace().any(|word| word == "stagger"), by_damage: by.split_whitespace().any(|word| word == "damage"), refund: interrupt.prop_bool("refund")? };
        }
        def.cooldown = at.field_int("cooldown", 0)?;
        def.charges = at.field_int("charges", 0)?;
        def.hands = at.field_int("hands", 0)?;
        def.proficiency = at.field_int("proficiency", 0)?;
        def.aimable = at.flag("aimable")?;
        def.restricted=at.kid("restricted")?.map(|part|part.arg_str(0).map(|tag|names.tag(tag))).transpose()?;
        def.height=at.kid("height")?.map(|height|height.arg_int::<u8>(0)).transpose()?;
        if def.height.is_some_and(|height|height>2) {return Err(at.error("attack height is 0, 1 or 2"));}
        def.requires = names.pred(at, at.kid("requires")?.map(|requires| requires.arg_str(0)).transpose()?)?;
        def.target_requires = names.pred(at, at.kid("target-requires")?.map(|requires| requires.arg_str(0)).transpose()?)?;
        if let Some(reaction) = at.kid("reaction")? {
            reaction.allow(&["on", "delay", "tag"], &[])?;
            def.reaction = Some(Reaction { on: trigger_kind(reaction, reaction.need_str("on")?)?, tag: reaction.prop_str("tag").map(|tag| names.tag(tag)), delay: reaction.int_or("delay", 0)? });
        }
        def.stance = at.kid("stance")?.map(|stance| Ok::<_, Error>(StanceId(names.get(stance, "stance", stance.arg_str(0)?)? as u8))).transpose()?;
        pack.abilities.push(def);
    }

    for source in of("status") {
        let at = At::top(source);
        at.allow(&["tags", "mirrors-condition"], &["stacking", "duration", "modifier", "helpless", "no-act", "no-move", "seals", "defend", "every", "on", "control", "bias", "treat", "open", "lasting", "impairs"])?;
        let mut def = StatusDef { name: source.name()?.to_owned(), tags: names.tag_list(at.prop_str("tags")), mirrors: at.prop_str("mirrors-condition").map(str::to_owned), max_stacks: 1, duration: at.field_int("duration", 0)?, helpless: at.flag("helpless")?, no_act: at.flag("no-act")?, no_move: at.flag("no-move")?, open: at.flag("open")?, lasting: at.flag("lasting")?, ..StatusDef::default() };
        for impairs in at.named("impairs") {
            impairs.allow(&["share"],&[])?;
            let capacity=CapacityId(names.get(impairs,"capacity",impairs.arg_str(0)?)? as u8);let share=impairs.need_int("share")?;
            if !(1..=1000).contains(&share) {return Err(impairs.error("status impairment share must be within 1..=1000"));}
            if def.impairs.iter().any(|(known,_)|*known==capacity) {return Err(impairs.error("duplicate status capacity impairment"));}
            def.impairs.push((capacity,share));
        }
        if let Some(stacking) = at.kid("stacking")? {
            stacking.allow(&["max"], &[])?;
            def.stacking = match stacking.arg_str(0)? { "refresh" => Stacking::Refresh, "add" => Stacking::Add, "replace" => Stacking::Replace, other => return Err(stacking.error(format!("unknown stacking rule {other}"))) };
            def.max_stacks = stacking.int_or("max", 1)?;
        }
        def.modifiers = at.named("modifier").map(|modifier| names.modifier(modifier)).collect::<Result<_>>()?;
        if let Some(seals) = at.kid("seals")? { def.seals = seals.args_str()?.into_iter().map(|tag| names.tag(tag)).collect(); }
        if let Some(defend) = at.kid("defend")? {
            defend.allow(&["bonus", "stamina", "poise"], &[])?;
            def.defend = Some(Defend { kind: match defend.arg_str(0)? { "block" => GuardKind::Block, "parry" => GuardKind::Parry, other => return Err(defend.error(format!("unknown guard {other}"))) }, bonus: defend.int_or("bonus", 0)?, stamina: defend.int_or("stamina", 0)?, poise: defend.int_or("poise", 0)? });
        }
        if let Some(every) = at.kid("every")? { every.allow(&[], &["effect"])?; def.interval = every.arg_int(0)?; if def.interval == 0 { return Err(every.error("a periodic interval must be positive")); } def.periodic = names.effects(every)?; }
        for on in at.named("on") { on.allow(&[], &["effect"])?; def.triggers.push((trigger_kind(on, on.arg_str(0)?)?, names.effects(on)?)); }
        if let Some(control) = at.kid("control")? { control.allow(&["immunity"], &[])?; def.control = true; def.immunity = control.int_or("immunity", 0)?; }
        for bias in at.named("bias") {
            def.bias.push(match bias.arg_str(0)? {
                "compel" => Bias::Compel(intent_kind(bias, bias.arg_str(1)?)?.ok_or_else(|| bias.error("compel needs an intent kind"))?),
                "forbid" => Bias::Forbid(intent_kind(bias, bias.arg_str(1)?)?.ok_or_else(|| bias.error("forbid needs an intent kind"))?),
                "fixate" => Bias::Fixate,
                "confuse" => Bias::Confuse,
                other => return Err(bias.error(format!("unknown bias {other}"))),
            });
        }
        if let Some(treat) = at.kid("treat")? { def.treat_tags = treat.args_str()?.into_iter().map(|class| names.tag(&format!("treat:{class}"))).collect(); }
        pack.statuses.push(def);
    }

    for source in of("doctrine") {
        let at = At::top(source);
        at.allow(&[], &["rule", "utility", "retreat-below", "potion-below", "boldness", "mercy", "focus"])?;
        let mut def = DoctrineDef { name: source.name()?.to_owned(), retreat_below: at.field_int("retreat-below", 0)?, potion_below: at.field_int("potion-below", 0)?, boldness: at.field_int("boldness", 500)?, mercy: at.flag("mercy")?, focus: at.flag("focus")?, ..DoctrineDef::default() };
        for rule in at.named("rule") {
            rule.allow(&["do", "when", "target", "aim"], &[])?;
            let action = rule.need_str("do")?;
            let ability = match action.strip_prefix("tag:") { Some(tag) => AbilityRef::Tag(names.tag(tag)), None => AbilityRef::Id(names.ability(rule, action)?) };
            let target = match rule.prop_str("target") { Some(target) => { let call = parse_call(rule, target)?; names.selector(rule, &call)? } None => Selector::Enemy };
            def.rules.push(Rule { when: names.pred(rule, rule.prop_str("when"))?, ability, target, aim: rule.prop_str("aim").map(|aim| names.tag(aim)) });
        }
        if let Some(utility) = at.kid("utility")? {
            for entry in utility.node.entries() {
                let name = entry.name().ok_or_else(|| utility.error("utility takes intent=weight properties"))?;
                let weight = entry.value().as_integer().and_then(|value| i32::try_from(value).ok()).ok_or_else(|| utility.error("utility weights are integers"))?;
                def.utility.push((intent_kind(utility, name)?.ok_or_else(|| utility.error(format!("{name} is not an intent kind")))?, weight));
            }
        }
        pack.doctrines.push(def);
    }

    for source in of("species") {
        let at = At::top(source);
        at.allow(&["body", "doctrine", "downed", "tags", "bulk", "mirrors-monster", "nerve", "watch", "stealth", "damage-scale", "decisive", "commander"], &["attribute", "gauges", "natural", "carries", "ability", "source", "scale", "modifier"])?;
        let mut def = SpeciesDef {
            decisive: at.prop_bool("decisive")?, commander: at.prop_bool("commander")?,
            name: source.name()?.to_owned(), body: BodyPlanId(names.get(at, "body-plan", at.need_str("body")?)?), attributes: vec![0; pack.attributes.len()],
            watch:at.int_or("watch",0)?, stealth:at.int_or("stealth",0)?, nerve: match at.prop_str("nerve").unwrap_or("ordinary") {"ordinary"=>a2_battle::tempo::NerveProfile::Ordinary,"undaunted"=>a2_battle::tempo::NerveProfile::Undaunted,"enraged-by-parts"=>a2_battle::tempo::NerveProfile::EnragedByParts,"sentinel"=>a2_battle::tempo::NerveProfile::Sentinel,other=>return Err(at.error(format!("unknown nerve profile {other}")))},
            doctrine: DoctrineId(names.get(at, "doctrine", at.need_str("doctrine")?)?), tags: names.tag_list(at.prop_str("tags")), downed: at.prop_bool("downed")?, bulk: at.int_or("bulk", 1000)?, mirrors: at.prop_str("mirrors-monster").map(str::to_owned), ..SpeciesDef::default()
        };
        for attribute in at.named("attribute") { def.attributes[usize::from(names.get(attribute, "attribute", attribute.arg_str(0)?)?)] = attribute.arg_int(1)?; }
        if let Some(gauges) = at.kid("gauges")? { for gauge in gauges.args_str()? { def.gauges.push(names.gauge(gauges, gauge)?); } }
        for natural in at.named("natural") { def.equipment.push(EquipmentId(names.get(natural, "equipment", natural.arg_str(0)?)?)); }
        for carried in at.named("carries") { def.loadout.push(EquipmentId(names.get(carried, "equipment", carried.arg_str(0)?)?)); }
        for ability in at.named("ability") { def.abilities.push(names.ability(ability, ability.arg_str(0)?)?); }
        for clock in at.named("source") { def.sources.push(clock.arg_str(0)?.to_owned()); }
        if def.sources.len()>256 || def.sources.iter().enumerate().any(|(i,name)|def.sources[..i].contains(name)) {return Err(at.error("a species supports at most 256 distinct source clocks"));}
        for scale in at.named("scale") {
            let amount: i32 = scale.arg_int(1)?;
            if amount <= 0 { return Err(scale.error("a gauge is scaled by a positive permille")); }
            def.scales.push((names.gauge(scale, scale.arg_str(0)?)?, amount));
        }
        def.modifiers=at.named("modifier").map(|modifier|names.modifier(modifier)).collect::<Result<_>>()?;
        def.damage_scale=at.int_or("damage-scale",1000)?;
        if def.damage_scale<0 {return Err(at.error("damage-scale must be nonnegative"));}
        pack.species.push(def);
    }

    for source in of("spec") {
        let at = At::top(source);
        at.allow(&["family", "levels"], &["ability", "modifier", "tune"])?;
        let levels: u8 = at.int_or("levels", 1)?;
        if levels == 0 { return Err(at.error("a spec node has at least one level")); }
        // One `tune` line names a tag and any of the numbers it changes; each number is one entry.
        let mut tunes = Vec::new();
        for tune in at.named("tune") {
            tune.allow(&["accuracy", "power", "guard", "evasion", "toll", "startup", "care", "when", "per-level"], &[])?;
            let (tag, when, per_level) = (names.tag(tune.arg_str(0)?), names.pred(tune, tune.prop_str("when"))?, tune.prop_bool("per-level")?);
            let before = tunes.len();
            for (key, what) in [("accuracy", Tuned::Accuracy), ("power", Tuned::Power), ("guard", Tuned::Guard), ("evasion", Tuned::Evasion), ("toll", Tuned::Toll), ("startup", Tuned::Startup), ("care", Tuned::Care)] {
                if let Some(amount) = tune.prop_int::<i32>(key)? { tunes.push(Tune { tag, when: when.clone(), what, amount, per_level }); }
            }
            if tunes.len() == before { return Err(tune.error("a tune changes at least one of accuracy, power, guard, evasion, toll, startup")); }
        }
        pack.spec_nodes.push(SpecNodeDef {
            name: source.name()?.to_owned(), abilities: at.named("ability").map(|ability| names.ability(ability, ability.arg_str(0)?)).collect::<Result<_>>()?,
            modifiers: at.named("modifier").map(|modifier| names.modifier(modifier)).collect::<Result<_>>()?, tunes,
            requires_family: at.prop_str("family").map(|family| Ok::<_, Error>(FamilyId(names.get(at, "family", family)? as u8))).transpose()?, levels,
        });
    }

    for source in of("zone-state") {
        let at = At::top(source);
        at.allow(&["status"], &[])?;
        pack.zone_tags.push(ZoneTagDef { name: source.name()?.to_owned(), status: at.prop_str("status").map(|status| names.status(at, status)).transpose()? });
    }
    for source in nodes.iter().filter(|source| source.category() == "reaction") {
        let at = At::top(source);
        at.allow(&["state", "channel", "becomes"], &["effect"])?;
        let state = |name: &str| names.ids.values.get(&("zone-state".to_owned(), name.to_owned())).map(|id| *id as u8).ok_or_else(|| at.error(format!("unknown zone-state {name}")));
        let (from, becomes) = (state(at.need_str("state")?)?, at.prop_str("becomes").map(state).transpose()?);
        pack.reactions.push(EnvReactionDef { state: from, channel: names.channel(at, at.need_str("channel")?)?, becomes, effects: names.effects(at)? });
    }

    let mut bridges = nodes.iter().filter(|source| source.category() == "bridge");
    if let Some(source) = bridges.next() {
        let at = At::top(source);
        at.allow(&[], &["player", "attribute", "proficiency", "use-gain", "searching", "flee-share", "fatigue-stamina", "wear", "stress-fade", "untreated-heal", "convalesce", "stress-shaken", "repair", "loot-claim", "retained-fights", "retain", "boss"])?;
        let player = at.kid("player")?.ok_or_else(|| at.error("missing field player"))?;
        player.allow(&["species", "doctrine"], &[])?;
        let searching = match at.kid("searching")? {
            Some(searching) => { searching.allow(&["attribute", "points"], &[])?; Some((AttributeId(names.get(searching, "attribute", searching.need_str("attribute")?)? as u8), searching.need_int("points")?)) }
            None => None,
        };
        let retain = at.kid("retain")?.ok_or_else(|| at.error("missing field retain"))?;
        retain.allow(&["death", "maimed", "raid", "social"], &[])?;
        let convalesce = at.kid("convalesce")?.ok_or_else(|| at.error("missing field convalesce"))?;
        convalesce.allow(&["mending", "stress"], &[])?;
        let shaken = at.kid("stress-shaken")?.ok_or_else(|| at.error("missing field stress-shaken"))?;
        shaken.allow(&["retreat"], &[])?;
        let repair = at.kid("repair")?.ok_or_else(|| at.error("missing field repair"))?;
        repair.allow(&["base", "skill", "npc"], &[])?;
        let quality = |name: &str| -> Result<i32> { let value: i32 = repair.need_int(name)?; if (0..=1000).contains(&value) { Ok(value) } else { Err(repair.error(format!("{name} is a permille of full durability"))) } };
        let mut def = BridgeDef {
            player_species: SpeciesId(names.get(player, "species", player.need_str("species")?)?), player_doctrine: DoctrineId(names.get(player, "doctrine", player.need_str("doctrine")?)?),
            attributes: Vec::new(), proficiency: at.field_int("proficiency", 1000)?, use_gain: at.field_int("use-gain", 0)?, searching, flee_share: at.field_int("flee-share", 1000)?, fatigue_stamina: at.field_int("fatigue-stamina", 0)?,
            wear: at.field_int("wear", 1000)?, stress_fade: at.field_int("stress-fade", 0)?, untreated_heal: at.field_int("untreated-heal", 1000)?,
            convalesce: convalesce.need_int("mending")?, convalesce_stress: convalesce.need_int("stress")?,
            stress_shaken: shaken.arg_int(0)?, shaken_retreat: shaken.need_int("retreat")?,
            repair_base: quality("base")?, repair_skill: quality("skill")?, repair_npc: quality("npc")?,
            loot_claim: at.need_field_int("loot-claim")?,
            retained_fights: at.need_field_int("retained-fights")?,
            retain: RetainWeights { death: retain.int_or("death", 0)?, maimed: retain.int_or("maimed", 0)?, raid: retain.int_or("raid", 0)?, social: retain.int_or("social", 0)? },
            bosses: Vec::new(),
        };
        // A boss's entry may sit in the bridge block or stand at the top level beside the
        // boss it is about; both read the same.
        for boss in at.named("boss").chain(nodes.iter().filter(|source| source.category() == "boss").map(At::top)) {
            boss.allow(&["mirrors-boss", "species", "sentinel"], &["phase", "pattern", "drop"])?;
            let mut mapped = BossBridge { mirrors: boss.need_str("mirrors-boss")?.to_owned(), species: SpeciesId(names.get(boss, "species", boss.need_str("species")?)?),
                sentinel: boss.prop_str("sentinel").map(|species| names.get(boss, "species", species).map(SpeciesId)).transpose()?, ..BossBridge::default() };
            for phase in boss.named("phase") {
                phase.allow(&["below", "doctrine", "adds", "per", "status", "draw"], &[])?;
                let below: i32 = phase.need_int("below")?;
                if !(1..=1000).contains(&below) || mapped.phases.last().is_some_and(|earlier| earlier.below <= below) { return Err(phase.error("phases begin at falling shares of vitality, the first at 1000")); }
                if mapped.phases.is_empty() && below != 1000 { return Err(phase.error("the first phase is the one the fight opens in: below=1000")); }
                let adds: u16 = phase.int_or("adds", 0)?;
                let adds_per: u16 = phase.int_or("per", 0)?;
                if adds == 0 && adds_per > 0 { return Err(phase.error("`per` scales the company a phase brings, and this phase brings none")); }
                if adds > 0 && mapped.sentinel.is_none() { return Err(phase.error("a phase that brings company needs the boss to name its `sentinel`")); }
                mapped.phases.push(BossPhase {draw:phase.prop_str("draw").map(|equipment|names.get(phase,"equipment",equipment).map(EquipmentId)).transpose()?,
                    below, doctrine: DoctrineId(names.get(phase, "doctrine", phase.need_str("doctrine")?)?), adds, adds_per,
                    status: phase.prop_str("status").map(|status| names.get(phase, "status", status).map(StatusId)).transpose()?,
                });
            }
            if mapped.phases.is_empty() { return Err(boss.error("a boss fights in at least one phase")); }
            for phase in &mapped.phases {if let Some(equipment)=phase.draw {if !pack.species[mapped.species.index()].loadout.contains(&equipment)||!matches!(pack.equipment[equipment.index()].kind,EquipKind::Weapon(_)) {return Err(boss.error("a phase must draw a carried weapon from its species loadout"));}}}
            for pattern in boss.named("pattern") { pattern.allow(&["tag"], &[])?; mapped.patterns.push((pattern.arg_str(0)?.to_owned(), names.tag(pattern.need_str("tag")?))); }
            for drop in boss.named("drop") { drop.allow(&["part", "item"], &[])?; mapped.drops.push((names.tag(drop.need_str("part")?), drop.need_str("item")?.to_owned())); }
            def.bosses.push(mapped);
        }
        for attribute in at.named("attribute") {
            attribute.allow(&["base", "per-level"], &[])?;
            def.attributes.push((AttributeId(names.get(attribute, "attribute", attribute.arg_str(0)?)? as u8), attribute.need_int("base")?, attribute.int_or("per-level", 0)?));
        }
        pack.bridge = Some(def);
    }
    if let Some(second) = bridges.next() { return Err(second.error("duplicate bridge block")); }
    if pack.bridge.is_none() && let Some(orphan) = nodes.iter().find(|source| source.category() == "boss") { return Err(orphan.error("a boss entry needs the bridge block it belongs to")); }
    for source in of("work-bout") {
        let at=At::top(source);
        at.allow(&["kind","title","worker","challenge","quality","finish-ticks","read-attribute","read-base","read-skill","trained-at","fish","default"], &["phase","recipes","game","grades"])?;
        let kind=match at.need_str("kind")? {"cooking"=>a2_battle::work::Kind::Cooking,"line"=>a2_battle::work::Kind::Line,"stalk"=>a2_battle::work::Kind::Stalk,_=>return Err(at.error("work kind must be cooking, line or stalk"))};
        let phases=at.named("phase").map(|phase| {
            phase.allow(&["ability","response","cue","mishap"], &[])?;
            Ok(a2_battle::work::Phase {name:phase.arg_str(0)?.into(),ability:names.ability(phase,phase.need_str("ability")?)?,response:names.ability(phase,phase.need_str("response")?)?,cue:CueId(names.get(phase,"cue",phase.need_str("cue")?)?),mishap:names.status(phase,phase.need_str("mishap")?)?})
        }).collect::<Result<Vec<_>>>()?;
        if phases.len()!=3 {return Err(at.error("a work bout has exactly three phases"));}
        let grades=at.kid("grades")?.ok_or_else(||at.error("work bout needs grades"))?.args_int::<i32>()?;
        if grades.len()!=4||grades.windows(2).any(|p|p[0]>=p[1])||grades[0]<0 {return Err(at.error("four ascending nonnegative grade thresholds required"));}
        let profile=a2_battle::work::Profile {name:source.name()?.into(),title:at.need_str("title")?.into(),kind,worker:SpeciesId(names.get(at,"species",at.need_str("worker")?)?),challenge:SpeciesId(names.get(at,"species",at.need_str("challenge")?)?),quality:names.gauge(at,at.need_str("quality")?)?,finish_ticks:at.need_int("finish-ticks")?,read_attribute:AttributeId(names.get(at,"attribute",at.need_str("read-attribute")?)? as u8),read_base:at.need_int("read-base")?,read_skill:at.need_int("read-skill")?,trained_at:at.need_int("trained-at")?,recipes:at.kid("recipes")?.map(|r|r.args_str().map(|names|names.into_iter().map(str::to_owned).collect())).transpose()?.unwrap_or_default(),fish:at.prop_str("fish").map(str::to_owned),default:at.prop_bool("default")?,game:at.kid("game")?.map(|r|r.args_str().map(|names|names.into_iter().map(str::to_owned).collect())).transpose()?.unwrap_or_default(),phases,grades};
        if profile.finish_ticks==0||profile.trained_at>1000 {return Err(at.error("work timing and training threshold out of range"));}
        pack.work.push(profile);
    }
    pack.rules = rules(At::top(one("rules")?))?;
    pack.core = core(At::top(one("core")?), &mut names)?;
    if names.requires_stress&&pack.core.stress.is_none() {return Err(one("core")?.error("strain and ease require a core stress binding"));}
    if names.requires_defeat&&pack.core.defeat.is_none() {return Err(one("core")?.error("defeat reports require a core defeat fact binding"));}
    pack.tags = names.tags;
    for (index, tag) in pack.tags.iter().enumerate() { lock.push_str(&format!("tag {tag:?} {index}\n")); }
    lint::check(&pack, &nodes)?;
    Ok((pack, lock))
}

/// Dependency order of derived stats; a cycle is a compile error naming a stat on it.
fn stat_order(stats: &[StatDef], nodes: &[SourceNode]) -> Result<Vec<StatId>> {
    let mut order = Vec::with_capacity(stats.len());
    let mut state = vec![0u8; stats.len()];
    fn visit(index: usize, stats: &[StatDef], state: &mut [u8], order: &mut Vec<StatId>) -> std::result::Result<(), usize> {
        match state[index] { 2 => return Ok(()), 1 => return Err(index), _ => {} }
        state[index] = 1;
        for term in &stats[index].terms { if let StatSource::Stat(other) = term.source { visit(other.index(), stats, state, order)?; } }
        state[index] = 2;
        order.push(StatId(index as u8));
        Ok(())
    }
    for index in 0..stats.len() {
        if let Err(on_cycle) = visit(index, stats, &mut state, &mut order) {
            let source = nodes.iter().filter(|source| source.category() == "stat").nth(on_cycle).expect("stat node");
            return Err(source.error(format!("derived stat {} depends on itself through other stats", stats[on_cycle].name)));
        }
    }
    Ok(order)
}

fn rules(at: At<'_>) -> Result<Rules> {
    at.allow(&[], &["guild-scouts-watch","guild-cover-share","guild-rescue-upkeeps","guild-discipline-strain-share","guild-abandon-strain","tempo-bond-share","tempo-switch-delay","tempo-switch-history-ticks","tempo-switch-history-cap","nerve-ticks-per-minute","nerve-freeze-ticks","nerve-berserk-ticks","nerve-deed-ease","nerve-held-ease","nerve-pressed-strain","nerve-routed-strain","nerve-terrible-strain","nerve-win-ease-share","nerve-comeback-ease-share","nerve-dreadful-strain","nerve-dreadful-unknown-share","upkeep-ticks", "rate-band", "recovery-floor", "margin-spread", "graze-band", "crit-margin", "graze-damage", "crit-coverage", "open-crit-shift", "evasion-startup", "evasion-recovery",
        "aim-focus", "aim-penalty", "capacity-wounded", "capacity-crippled", "debt-ticks", "health-bands", "poise-reset", "downed-upkeeps", "read-thresholds", "flee-edge", "known-confidence",
        "tempo-heartened-retreat-share", "tempo-first-ticks", "tempo-experience-delay", "tempo-open-distance", "tempo-wooded-distance", "tempo-close-distance", "tempo-tide-pressing", "tempo-tide-surging", "tempo-fallen-leader-share", "tempo-fatigue-watch", "tempo-stress-watch", "tempo-surprise-stress", "tempo-heartened-stress", "tempo-winded-share", "tempo-hunting-watch", "tempo-arrayed-watch", "tempo-occupied-watch", "tempo-roused-watch", "tempo-waiting-stealth", "tempo-party-noise", "tempo-ground-obscurity", "tempo-soft-toll", "tempo-broken-flee", "tempo-high-guard", "tempo-notice-drop", "tempo-notice-ambush", "tempo-notice-blunder", "tempo-notice-spread", "tempo-surprise-ticks", "tempo-surprise-morale", "tempo-first-blood-personal-share", "tempo-first-blood", "tempo-telling-deed", "tempo-fell-deed", "tempo-part-deed", "tempo-guard-deed", "tempo-rescue-deed", "tempo-telling-share", "tempo-tide-step", "tempo-tide-bound", "tempo-tide-settle", "tempo-tide-drift", "tempo-heartened-share", "tempo-exultant-share", "tempo-second-wind-share", "tempo-cornered-share", "tempo-leader-deed-share", "tempo-underdog-deed-share", "tempo-favourite-deed-share", "tempo-witness-watch", "tempo-company-deed-share", "tempo-company-deed-cap", "tempo-company-momentum", "tempo-first-quickness", "tempo-first-weight", "tempo-surprise-knowledge-share", "opening-ticks", "morale-ally-fell", "morale-leader-fell", "morale-ally-fled", "morale-hurt", "momentum-gain", "momentum-loss", "rage-hurt", "rage-ally-fell", "stress-hurt", "stress-ally-fell", "precise-depth",
        "signature-gain", "signature-read", "unread-eta", "collision-poise", "threat-step", "threshold-slack", "weapon-wear", "worn-power", "pattern-read", "pattern-cap", "pattern-habit", "read-evasion", "misread-evasion", "read-slack", "read-lead", "resist-share", "resist-gain", "tempo-credits"])?;
    let band = at.kid("rate-band")?.ok_or_else(|| at.error("missing field rate-band"))?;
    let rules = Rules {
        guild_scouts_watch:at.field_int("guild-scouts-watch",0)?,
        guild_cover_share:at.field_int("guild-cover-share",1000)?,
        guild_rescue_upkeeps:at.field_int("guild-rescue-upkeeps",0)?,
        guild_discipline_strain_share:at.field_int("guild-discipline-strain-share",1000)?,
        guild_abandon_strain:at.field_int("guild-abandon-strain",0)?,
        tempo_bond_share: at.field_int("tempo-bond-share",0)?,
        tempo_switch_delay: at.field_int("tempo-switch-delay",0)?,
        tempo_switch_history_ticks: at.field_int("tempo-switch-history-ticks",0)?,
        tempo_switch_history_cap: at.field_int("tempo-switch-history-cap",0)?,
        nerve_ticks_per_minute: at.field_int("nerve-ticks-per-minute",0)?,
        nerve_freeze_ticks: at.field_int("nerve-freeze-ticks",0)?,
        nerve_berserk_ticks: at.field_int("nerve-berserk-ticks",0)?,
        nerve_deed_ease: at.field_int("nerve-deed-ease",0)?,
        nerve_held_ease: at.field_int("nerve-held-ease",0)?,
        nerve_pressed_strain: at.field_int("nerve-pressed-strain",0)?,
        nerve_routed_strain: at.field_int("nerve-routed-strain",0)?,
        nerve_terrible_strain: at.field_int("nerve-terrible-strain",0)?,
        nerve_win_ease_share: at.field_int("nerve-win-ease-share",0)?,
        nerve_comeback_ease_share: at.field_int("nerve-comeback-ease-share",0)?,
        nerve_dreadful_strain: at.field_int("nerve-dreadful-strain",0)?,
        nerve_dreadful_unknown_share: at.field_int("nerve-dreadful-unknown-share",0)?,

        upkeep_ticks: at.need_field_int("upkeep-ticks")?, rate_min: band.arg_int(0)?, rate_max: band.arg_int(1)?, recovery_floor: at.need_field_int("recovery-floor")?,
        weapon_wear: at.field_int("weapon-wear", 0)?, worn_power: at.field_int("worn-power", 1000)?,
        read_evasion: at.field_int("read-evasion", 0)?, misread_evasion: at.field_int("misread-evasion", 0)?, read_slack: at.field_int("read-slack", 0)?, read_lead: at.field_int("read-lead", 0)?,
        pattern_read: at.field_int("pattern-read", 0)?, pattern_cap: at.field_int("pattern-cap", 0)?, pattern_habit: at.field_int("pattern-habit", 3)?,
        resist_share: at.field_int("resist-share", 1000)?, resist_gain: at.field_int("resist-gain", 0)?, tempo_credits: at.kid("tempo-credits")?.is_some_and(|flag| flag.node.entries().first().and_then(|entry| entry.value().as_bool()).unwrap_or(true)),
        margin_spread: at.need_field_int("margin-spread")?, graze_band: at.need_field_int("graze-band")?, crit_margin: at.need_field_int("crit-margin")?, graze_damage: at.need_field_int("graze-damage")?,
        crit_coverage: at.field_int("crit-coverage", 1000)?, open_crit_shift: at.field_int("open-crit-shift", 0)?, evasion_startup: at.field_int("evasion-startup", 1000)?, evasion_recovery: at.field_int("evasion-recovery", 1000)?,
        aim_focus: at.field_int("aim-focus", 1000)?, aim_penalty: at.field_int("aim-penalty", 0)?, capacity_wounded: at.field_int("capacity-wounded", 1000)?, capacity_crippled: at.field_int("capacity-crippled", 1000)?,
        debt_ticks: at.field_int("debt-ticks", 0)?, health_bands: at.field_int("health-bands", 4)?, shock_per_damage: 0, poise_reset: at.field_int("poise-reset", 1000)?, downed_upkeeps: at.field_int("downed-upkeeps", 0)?,
        read_thresholds: match at.kid("read-thresholds")? { Some(thresholds) => thresholds.args_int()?, None => Vec::new() },
        flee_edge: at.field_int("flee-edge", 0)?, known_confidence: at.field_int("known-confidence", 128)?, opening_ticks: at.field_int("opening-ticks", 0)?,
        tempo_heartened_retreat_share:at.field_int("tempo-heartened-retreat-share",0)?,
        tempo_first_ticks:at.field_int("tempo-first-ticks",0)?,
        tempo_experience_delay:at.field_int("tempo-experience-delay",0)?,
        tempo_open_distance:at.field_int("tempo-open-distance",0)?,
        tempo_wooded_distance:at.field_int("tempo-wooded-distance",0)?,
        tempo_close_distance:at.field_int("tempo-close-distance",0)?,
        tempo_tide_pressing:at.field_int("tempo-tide-pressing",0)?,
        tempo_tide_surging:at.field_int("tempo-tide-surging",0)?,
        tempo_fallen_leader_share:at.field_int("tempo-fallen-leader-share",0)?,
        tempo_fatigue_watch:at.field_int("tempo-fatigue-watch",0)?,
        tempo_stress_watch:at.field_int("tempo-stress-watch",0)?,
        tempo_surprise_stress:at.field_int("tempo-surprise-stress",0)?,
        tempo_heartened_stress:at.field_int("tempo-heartened-stress",0)?,
        tempo_winded_share:at.field_int("tempo-winded-share",0)?,
        tempo_hunting_watch: at.field_int("tempo-hunting-watch", 0)?,
        tempo_arrayed_watch: at.field_int("tempo-arrayed-watch", 0)?,
        tempo_occupied_watch: at.field_int("tempo-occupied-watch", 0)?,
        tempo_roused_watch: at.field_int("tempo-roused-watch", 0)?,
        tempo_waiting_stealth: at.field_int("tempo-waiting-stealth", 0)?,
        tempo_party_noise: at.field_int("tempo-party-noise", 0)?,
        tempo_ground_obscurity: at.field_int("tempo-ground-obscurity", 0)?,
        tempo_soft_toll: at.field_int("tempo-soft-toll", 0)?,
        tempo_broken_flee: at.field_int("tempo-broken-flee", 0)?,
        tempo_high_guard: at.field_int("tempo-high-guard", 0)?,
        tempo_notice_drop: at.field_int("tempo-notice-drop", 0)?,
        tempo_notice_ambush: at.field_int("tempo-notice-ambush", 0)?,
        tempo_notice_blunder: at.field_int("tempo-notice-blunder", 0)?,
        tempo_notice_spread: at.field_int("tempo-notice-spread", 0)?,
        tempo_surprise_ticks: at.field_int("tempo-surprise-ticks", 0)?,
        tempo_surprise_morale: at.field_int("tempo-surprise-morale", 0)?,
        tempo_first_blood_personal_share: at.field_int("tempo-first-blood-personal-share", 0)?,
        tempo_first_blood: at.field_int("tempo-first-blood", 0)?,
        tempo_telling_deed: at.field_int("tempo-telling-deed", 0)?,
        tempo_fell_deed: at.field_int("tempo-fell-deed", 0)?,
        tempo_part_deed: at.field_int("tempo-part-deed", 0)?,
        tempo_guard_deed: at.field_int("tempo-guard-deed", 0)?,
        tempo_rescue_deed: at.field_int("tempo-rescue-deed", 0)?,
        tempo_telling_share: at.field_int("tempo-telling-share", 0)?,
        tempo_tide_step: at.field_int("tempo-tide-step", 0)?,
        tempo_tide_bound: at.field_int("tempo-tide-bound", 0)?,
        tempo_tide_settle: at.field_int("tempo-tide-settle", 0)?,
        tempo_tide_drift: at.field_int("tempo-tide-drift", 0)?,
        tempo_heartened_share: at.field_int("tempo-heartened-share", 0)?,
        tempo_exultant_share: at.field_int("tempo-exultant-share", 0)?,
        tempo_second_wind_share: at.field_int("tempo-second-wind-share", 0)?,
        tempo_cornered_share: at.field_int("tempo-cornered-share", 0)?,
        tempo_leader_deed_share: at.field_int("tempo-leader-deed-share", 0)?,
        tempo_underdog_deed_share: at.field_int("tempo-underdog-deed-share", 0)?,
        tempo_favourite_deed_share: at.field_int("tempo-favourite-deed-share", 0)?,
        tempo_witness_watch: at.field_int("tempo-witness-watch", 0)?,
        tempo_company_deed_share: at.field_int("tempo-company-deed-share", 0)?,
        tempo_company_deed_cap: at.field_int("tempo-company-deed-cap", 0)?,
        tempo_company_momentum: at.field_int("tempo-company-momentum", 0)?,
        tempo_first_quickness: at.field_int("tempo-first-quickness", 0)?,
        tempo_first_weight: at.field_int("tempo-first-weight", 0)?,
        tempo_surprise_knowledge_share: at.field_int("tempo-surprise-knowledge-share", 0)?,
        morale_ally_fell: at.field_int("morale-ally-fell", 0)?, morale_leader_fell: at.field_int("morale-leader-fell", 0)?, morale_ally_fled: at.field_int("morale-ally-fled", 0)?, morale_hurt: at.field_int("morale-hurt", 0)?,
        momentum_gain: at.field_int("momentum-gain", 0)?, momentum_loss: at.field_int("momentum-loss", 0)?, rage_hurt: at.field_int("rage-hurt", 0)?, rage_ally_fell: at.field_int("rage-ally-fell", 0)?, stress_hurt: at.field_int("stress-hurt", 0)?, stress_ally_fell: at.field_int("stress-ally-fell", 0)?,
        precise_depth: at.field_int("precise-depth", 1000)?, signature_gain: at.field_int("signature-gain", 0)?, signature_read: at.field_int("signature-read", 0)?, unread_eta: at.field_int("unread-eta", 0)?, collision_poise: at.field_int("collision-poise", 0)?, threat_step: at.field_int("threat-step", 10)?, threshold_slack: at.field_int("threshold-slack", 0)?,
    };
    if !(0..=1000).contains(&rules.tempo_bond_share)||!(0..=1000).contains(&rules.nerve_win_ease_share)||!(0..=1000).contains(&rules.nerve_comeback_ease_share)||rules.nerve_win_ease_share+rules.nerve_comeback_ease_share>1000 {return Err(at.error("bond and winning ease shares stay within 0..=1000"));}
    if [rules.nerve_deed_ease,rules.nerve_held_ease,rules.nerve_pressed_strain,rules.nerve_routed_strain,rules.nerve_terrible_strain,rules.nerve_dreadful_strain,rules.nerve_dreadful_unknown_share].iter().any(|value|*value<0) {return Err(at.error("nerve strain and ease values are nonnegative"));}
    if rules.tempo_switch_history_cap.checked_mul(rules.tempo_switch_history_ticks).is_none() {return Err(at.error("switch history timing fits ticks"));}
    if rules.guild_scouts_watch<0||rules.guild_cover_share<1000||rules.guild_discipline_strain_share<1000||rules.guild_abandon_strain<0||rules.tempo_switch_history_cap>u32::from(u16::MAX) {return Err(at.error("guild timings, strain and relief stay within their bounds"));}
    if rules.upkeep_ticks == 0 { return Err(at.error("upkeep-ticks must be positive")); }
    if rules.rate_min <= 0 || rules.rate_min > rules.rate_max { return Err(at.error("rate-band needs 0 < min <= max")); }
    if rules.recovery_floor == 0 { return Err(at.error("recovery-floor must be positive so time always advances")); }
    if rules.health_bands == 0 { return Err(at.error("health-bands must be positive")); }
    if !(0..=1000).contains(&rules.tempo_company_deed_share)||!(0..=1000).contains(&rules.tempo_company_deed_cap) {return Err(at.error("company deed share and cap stay within 0..=1000"));}
    if !(0..=rules.momentum_gain).contains(&rules.tempo_company_momentum) {return Err(at.error("company momentum stays within 0..=momentum-gain"));}
    if rules.tempo_tide_bound>0 {
        if !(0<rules.tempo_notice_drop&&rules.tempo_notice_drop<rules.tempo_notice_ambush&&rules.tempo_notice_spread>=0) {return Err(at.error("notice has positive ordered drop/ambush thresholds and a nonnegative spread"));}
        if !(0<rules.tempo_tide_pressing&&rules.tempo_tide_pressing<rules.tempo_tide_surging&&rules.tempo_tide_surging<=rules.tempo_tide_bound&&rules.tempo_tide_settle>=0) {return Err(at.error("tide bands are ordered within its bound, and settling is nonnegative"));}
        if !(0<rules.tempo_heartened_share&&rules.tempo_heartened_share<rules.tempo_exultant_share&&rules.tempo_exultant_share<=1000) {return Err(at.error("heartened and exultant are ordered shares within 1..=1000"));}
        for share in [rules.tempo_cornered_share,rules.tempo_second_wind_share,rules.tempo_heartened_retreat_share,rules.tempo_heartened_stress,rules.tempo_winded_share] {if !(0..=1000).contains(&share) {return Err(at.error("nerve, recovery and retreat shares stay within 0..=1000"));}}
        if rules.tempo_cornered_share+rules.threshold_slack>1000 {return Err(at.error("cornered nerve leaves room for threshold hysteresis"));}
        for distance in [rules.tempo_open_distance,rules.tempo_wooded_distance,rules.tempo_close_distance] {if !(0..=253).contains(&distance) {return Err(at.error("world distances leave room for one chosen band"));}}
    }

    Ok(rules)
}

fn core(at: At<'_>, names: &mut Names) -> Result<Core> {
    const GAUGES: &[&str] = &["vitality", "blood", "stamina", "shock", "poise", "morale", "momentum", "barrier", "control", "rage", "stress"];
    const STATS: &[&str] = &["rate", "accuracy", "evasion", "guard", "power", "perception", "resolve", "leadership", "frame", "fleet"];
    const ABILITIES: &[&str] = &["wait", "flee", "surrender"];
    const STATUSES: &[&str] = &["inspired-resolve", "staggered", "downed", "shaken", "broken", "surprised", "heartened", "exultant", "cornered", "disarmed", "stabilized"];
    const TAGS: &[&str] = &["dreadful", "tag-vital", "tag-limb", "tag-head", "tag-bleeding"];
    const CAPACITIES: &[&str] = &["grip", "mobility"];
    let all: Vec<&str> = [GAUGES, STATS, ABILITIES, STATUSES, TAGS, CAPACITIES, &["signature", "defeat", "resists", "ground", "experience", "guild-standards"]].concat();
    at.allow(&[], &all)?;
    let bound = |name: &'static str| -> Result<Option<(At<'_>, &str)>> { match at.kid(name)? { Some(kid) => Ok(Some((kid, kid.arg_str(0)?))), None => Ok(None) } };
    let gauge = |name: &'static str| -> Result<Option<GaugeId>> { bound(name)?.map(|(kid, value)| names.gauge(kid, value)).transpose() };
    let stat = |name: &'static str| -> Result<Option<StatId>> { bound(name)?.map(|(kid, value)| names.stat(kid, value)).transpose() };
    let ability = |name: &'static str| -> Result<Option<AbilityId>> { bound(name)?.map(|(kid, value)| names.ability(kid, value)).transpose() };
    let status = |name: &'static str| -> Result<Option<StatusId>> { bound(name)?.map(|(kid, value)| names.status(kid, value)).transpose() };
    let capacity = |name: &'static str| -> Result<Option<CapacityId>> { bound(name)?.map(|(kid, value)| Ok(CapacityId(names.get(kid, "capacity", value)? as u8))).transpose() };
    let need = |name: &str| at.error(format!("core must bind {name}"));
    let ground=if let Some(ground)=at.kid("ground")? {
        let args=ground.args_str()?;if args.len()!=5 {return Err(ground.error("ground binds narrow, soft, broken, dim, and high states, in that order"));}
        let mut ids=[None;5];for (index,value) in args.iter().enumerate() {ids[index]=Some(names.get(ground,"zone-state",value)? as u8);}ids
    } else {[None;5]};
    let mut core = Core { experience:bound("experience")?.map(|(at,name)|names.get(at,"attribute",name).map(|id|AttributeId(id as u8))).transpose()?, ground,
        vitality: gauge("vitality")?.ok_or_else(|| need("vitality"))?, blood: gauge("blood")?, stamina: gauge("stamina")?, shock: gauge("shock")?, poise: gauge("poise")?, morale: gauge("morale")?,
        momentum: gauge("momentum")?, barrier: gauge("barrier")?, control: gauge("control")?, rage: gauge("rage")?, stress: gauge("stress")?,
        rate: stat("rate")?.ok_or_else(|| need("rate"))?, accuracy: stat("accuracy")?, evasion: stat("evasion")?, guard: stat("guard")?, power: stat("power")?, perception: stat("perception")?,
        resolve: stat("resolve")?, leadership: stat("leadership")?, frame: stat("frame")?, fleet: stat("fleet")?,
        wait: ability("wait")?.ok_or_else(|| need("wait"))?, flee: ability("flee")?, surrender: ability("surrender")?,
        inspired_resolve:status("inspired-resolve")?, heartened:status("heartened")?, exultant:status("exultant")?, cornered:status("cornered")?, surprised: status("surprised")?, staggered: status("staggered")?, downed: status("downed")?, shaken: status("shaken")?, broken: status("broken")?, disarmed: status("disarmed")?, stabilized: status("stabilized")?,
        grip: capacity("grip")?, mobility: capacity("mobility")?,
        signature: bound("signature")?.map(|(kid, value)| Ok::<_, Error>(FactKey(names.get(kid, "fact", value)?))).transpose()?,
        defeat: bound("defeat")?.map(|(kid, value)| Ok::<_, Error>(FactKey(names.get(kid, "fact", value)?))).transpose()?,
        resists: bound("resists")?.map(|(kid, value)| Ok::<_, Error>(FactKey(names.get(kid, "fact", value)?))).transpose()?,
        ..Core::default()
    };
    let tag = |names: &mut Names, name: &'static str| -> Result<Option<TagId>> { Ok(bound(name)?.map(|(_, value)| names.tag(value))) };
    core.dreadful=tag(names,"dreadful")?;
    if let Some(standards)=at.kid("guild-standards")? {
        let tags=standards.args_str()?;if tags.len()!=8 {return Err(standards.error("guild-standards binds eight standard tags in rule order"));}
        for (index,name) in tags.into_iter().enumerate() {core.guild_standards[index]=Some(names.tag(name));}
    }
    core.tag_vital = tag(names, "tag-vital")?;
    core.tag_limb = tag(names, "tag-limb")?;
    core.tag_head = tag(names, "tag-head")?;
    core.tag_bleeding = tag(names, "tag-bleeding")?;
    Ok(core)
}

// ── scenarios ─────────────────────────────────────────────────────────────────────

/// Looks names up in a compiled pack, for sources that reference it from outside.
pub(crate) struct PackNames<'p> {
    pub pack: &'p BattlePack,
}

impl PackNames<'_> {
    fn find<T>(&self, at: At<'_>, what: &str, name: &str, list: &[T], key: impl Fn(&T) -> &str) -> Result<u16> {
        list.iter().position(|item| key(item) == name).map(|index| index as u16).ok_or_else(|| at.error(format!("unknown {what} {name}")))
    }
    pub fn species(&self, at: At<'_>, name: &str) -> Result<SpeciesId> { Ok(SpeciesId(self.find(at, "species", name, &self.pack.species, |def| &def.name)?)) }
    pub fn doctrine(&self, at: At<'_>, name: &str) -> Result<DoctrineId> { Ok(DoctrineId(self.find(at, "doctrine", name, &self.pack.doctrines, |def| &def.name)?)) }
    pub fn equipment(&self, at: At<'_>, name: &str) -> Result<EquipmentId> { Ok(EquipmentId(self.find(at, "equipment", name, &self.pack.equipment, |def| &def.name)?)) }
    pub fn item(&self, at: At<'_>, name: &str) -> Result<ItemRef> { Ok(ItemRef(self.find(at, "item", name, &self.pack.items, |def| &def.name)?)) }
    pub fn attribute(&self, at: At<'_>, name: &str) -> Result<AttributeId> { Ok(AttributeId(self.find(at, "attribute", name, &self.pack.attributes, |name| name)? as u8)) }
    pub fn gauge(&self, at: At<'_>, name: &str) -> Result<GaugeId> { Ok(GaugeId(self.find(at, "gauge", name, &self.pack.gauges, |def| &def.name)? as u8)) }
    pub fn fact(&self, at: At<'_>, name: &str) -> Result<FactKey> { Ok(FactKey(self.find(at, "fact", name, &self.pack.facts, |def| &def.name)?)) }
    pub fn ability(&self, at: At<'_>, name: &str) -> Result<AbilityId> { Ok(AbilityId(self.find(at, "ability", name, &self.pack.abilities, |def| &def.name)?)) }
    pub fn wound(&self, at: At<'_>, name: &str) -> Result<WoundId> { Ok(WoundId(self.find(at, "wound", name, &self.pack.wounds, |def| &def.name)? as u8)) }
    pub fn family(&self, at: At<'_>, name: &str) -> Result<FamilyId> { Ok(FamilyId(self.find(at, "family", name, &self.pack.families, |def| &def.name)? as u8)) }
    pub fn tag(&self, at: At<'_>, name: &str) -> Result<TagId> { self.pack.tag(name).ok_or_else(|| at.error(format!("unknown tag {name}"))) }

    /// `knows "fact" about="species:wolf" value=1 confidence=200 from="briefed"`.
    fn knowledge(&self, at: At<'_>) -> Result<KnowledgeFact> {
        at.allow(&["about", "value", "confidence", "from"], &[])?;
        let subject = match at.prop_str("about") {
            None => Subject::None,
            Some(about) => match about.split_once(':') {
                Some(("species", name)) => Subject::Species(self.species(at, name)?),
                Some(("ability", name)) => Subject::Ability(self.ability(at, name)?),
                _ => return Err(at.error("about is species:<name> or ability:<name>")),
            },
        };
        let value = match at.node.prop("value") {
            None => 1,
            Some(value) => match (value.as_integer(), value.as_string()) {
                (Some(value), _) => i32::try_from(value).map_err(|_| at.error("value out of range"))?,
                // A named value is a channel, or failing that a tag, so content can say what a weakness is.
                (_, Some(name)) => match self.pack.channels.iter().position(|channel| channel.name == name) { Some(channel) => channel as i32, None => i32::from(self.tag(at, name)?.0) },
                _ => return Err(at.error("value is an integer or a tag name")),
            },
        };
        let provenance = match at.prop_str("from").unwrap_or("briefed") { "observed" => Provenance::Observed, "trained" => Provenance::Trained, "briefed" => Provenance::Briefed, "rumor" => Provenance::Rumor, other => return Err(at.error(format!("unknown provenance {other}"))) };
        Ok(KnowledgeFact { key: self.fact(at, at.arg_str(0)?)?, subject, value, confidence: at.int_or("confidence", 255)?, provenance, last_confirmed: 0 })
    }
}

fn objective(at: At<'_>, text: &str, names: &PackNames<'_>, body_of: &dyn Fn(&str) -> Option<BodyPlanId>) -> Result<ScenarioObjective> {
    let call = parse_call(at, text)?;
    let arg = |index: usize| call.args.get(index).map(|arg| arg.name.as_str()).ok_or_else(|| at.error(format!("objective {} needs an argument", call.name)));
    Ok(match call.name.as_str() {
        "kill" => ScenarioObjective::Plain(Objective::Kill),
        "incapacitate" => ScenarioObjective::Plain(Objective::Incapacitate),
        "rout" => ScenarioObjective::Plain(Objective::Rout),
        "escape" => ScenarioObjective::Plain(Objective::Escape),
        "capture" => ScenarioObjective::Plain(Objective::Capture),
        "stall" => ScenarioObjective::Plain(Objective::Stall),
        "survive" => ScenarioObjective::Plain(Objective::Survive(arg(0)?.parse().map_err(|_| at.error("survive needs a tick count"))?)),
        "seize" => ScenarioObjective::Plain(Objective::Seize(ZoneId(arg(0)?.parse().map_err(|_| at.error("seize needs a zone id"))?))),
        "protect" => ScenarioObjective::Protect(arg(0)?.to_owned()),
        "break-part" => {
            let (who, part) = (arg(0)?, arg(1)?);
            let body = body_of(who).ok_or_else(|| at.error(format!("unknown combatant {who}")))?;
            let index = names.pack.bodies[body.index()].parts.iter().position(|def| def.name == part).ok_or_else(|| at.error(format!("unknown part {part}")))?;
            ScenarioObjective::BreakPart(who.to_owned(), PartId(index as u8))
        }
        other => return Err(at.error(format!("unknown objective {other}"))),
    })
}

/// Compiles every scenario file in `dir` against an already compiled battle pack.
pub fn compile_scenarios(dir: &Path, pack: &BattlePack) -> Result<ScenarioPack> {
    let (nodes, _) = read_pack(dir, Facet::Battle, &["scenario"], &[])?;
    let names = PackNames { pack };
    let mut scenarios = Vec::new();
    for source in &nodes {
        let at = At::top(source);
        at.allow(&["determinism"], &["seeds", "swap-sides", "vary", "matrix", "kit", "briefing", "limits", "arena", "opening", "zone", "side", "script", "expect", "metric"])?;
        let seeds = match at.kid("seeds")? { Some(seeds) => (seeds.arg_unsigned(0)?, seeds.arg_unsigned(1)?), None => (1, 2000) };
        if seeds.0 > seeds.1 { return Err(at.error("seed range is empty")); }
        let vary = match at.kid("vary")? { Some(vary) => { let values: Vec<i32> = vary.node.entries().iter().skip(1).map(|entry| entry.value().as_integer().and_then(|value| i32::try_from(value).ok()).ok_or_else(|| vary.error("vary values are integers"))).collect::<Result<_>>()?; if values.is_empty() { return Err(vary.error("vary needs at least one value")); } Some(Vary { name: vary.arg_str(0)?.to_owned(), values }) } None => None };
        let limits = match at.kid("limits")? { Some(limits) => { limits.allow(&["ticks", "events"], &[])?; Limits { max_ticks: limits.int_or("ticks", 6000)?, max_events: limits.int_or("events", 20_000)? } } None => Limits { max_ticks: 6000, max_events: 20_000 } };
        let bands = match at.kid("arena")? { Some(arena) => { arena.allow(&["bands"], &[])?; arena.need_int("bands")? } None => 1 };
        let opening=at.kid("opening")?.map(|o| -> Result<_> {
            o.allow(&["left", "right", "left-watch", "right-watch", "left-stealth", "right-stealth", "obscurity", "distance", "ground", "escape", "left-shift", "right-shift"],&[])?;
            let approach=|name:&str| -> Result<_> {Ok(match name {"hunting"=>a2_battle::tempo::Approach::Hunting,"travelling"=>a2_battle::tempo::Approach::Travelling,"occupied"=>a2_battle::tempo::Approach::Occupied,"lying-in-wait"=>a2_battle::tempo::Approach::LyingInWait,"arrayed"=>a2_battle::tempo::Approach::Arrayed,"roused"=>a2_battle::tempo::Approach::Roused,other=>return Err(o.error(format!("unknown approach {other}")))})};
            let ground:Vec<a2_battle::tempo::Ground>=o.prop_str("ground").unwrap_or("").split_whitespace().map(|name|Ok(match name {"narrow"=>a2_battle::tempo::Ground::Narrow,"soft"=>a2_battle::tempo::Ground::Soft,"broken"=>a2_battle::tempo::Ground::Broken,"dim"=>a2_battle::tempo::Ground::Dim,"high-left"=>a2_battle::tempo::Ground::High(0),"high-right"=>a2_battle::tempo::Ground::High(1),other=>return Err(o.error(format!("unknown ground {other}")))})).collect::<Result<_>>()?;
            Ok(a2_battle::tempo::Opening {escape:if o.node.prop("escape").is_some() {o.prop_bool("escape")?} else {true},ground,approaches:[approach(o.need_str("left")?)?,approach(o.need_str("right")?)?],watch:[o.int_or("left-watch",0)?,o.int_or("right-watch",0)?],stealth:[o.int_or("left-stealth",0)?,o.int_or("right-stealth",0)?],obscurity:o.int_or("obscurity",0)?,distance:o.int_or("distance",1)?,distance_shift:[o.int_or("left-shift",0)?,o.int_or("right-shift",0)?],warned:Vec::new()})
        }).transpose()?;
        let mut zones = Vec::new();
        for zone in at.named("zone") {
            zone.allow(&["from", "to", "features", "states"], &[])?;
            let states = zone.prop_str("states").unwrap_or("").split_whitespace().map(|state| pack.zone_tags.iter().position(|def| def.name == state).map(|index| index as u8).ok_or_else(|| zone.error(format!("unknown zone-state {state}")))).collect::<Result<_>>()?;
            let features = zone.prop_str("features").unwrap_or("").split_whitespace().map(|feature| names.tag(zone, feature)).collect::<Result<_>>()?;
            zones.push(ZoneDef { id: ZoneId(zones.len() as u8), from: zone.int_or("from", 0)?, to: zone.int_or("to", 0)?, features, states });
        }
        let mut kits: HashMap<&str, Vec<EquipmentId>> = HashMap::new();
        for kit in at.named("kit") {
            let pieces = kit.node.entries().iter().skip(1).map(|entry| names.equipment(kit, entry.value().as_string().ok_or_else(|| kit.error("kit pieces are equipment names"))?)).collect::<Result<_>>()?;
            if kits.insert(kit.arg_str(0)?, pieces).is_some() { return Err(kit.error("duplicate kit")); }
        }
        // A briefing is a named set of things someone was told before the fight, true or not.
        let mut briefings: HashMap<&str, Vec<KnowledgeFact>> = HashMap::new();
        for briefing in at.named("briefing") {
            briefing.allow(&[], &["knows"])?;
            let facts = briefing.named("knows").map(|knows| names.knowledge(knows)).collect::<Result<_>>()?;
            if briefings.insert(briefing.arg_str(0)?, facts).is_some() { return Err(briefing.error("duplicate briefing")); }
        }
        let mut sides = Vec::new();
        let mut species_of: Vec<(String, SpeciesId)> = Vec::new();
        for side in at.named("side") {
            side.allow(&["objective"], &["combatant", "order"])?;
            let mut combatants = Vec::new();
            for combatant in side.named("combatant") {
                combatant.allow(&["species", "doctrine", "leader", "band", "slot", "count", "retreat-below", "potion-below", "level", "boss", "company"], &["bond", "equip", "equip-ladder", "attribute", "carry", "knows", "injury", "gauge", "bind", "proficiency", "ability"])?;
                let species = names.species(combatant, combatant.need_str("species")?)?;
                let body = &pack.bodies[pack.species[species.index()].body.index()];
                let mut def = ScenarioCombatant {
                    company:combatant.prop_int::<u32>("company")?.map(CompanyId),
                    bonds:Vec::new(),
                    name: combatant.arg_str(0)?.to_owned(), species,
                    doctrine: match combatant.prop_str("doctrine") { Some(doctrine) => names.doctrine(combatant, doctrine)?, None => pack.species[species.index()].doctrine },
                    attributes: Vec::new(), equipment: Vec::new(), consumables: Vec::new(), qualities: Vec::new(), knowledge: Vec::new(), injuries: Vec::new(), start_gauges: Vec::new(), build: Build::default(),
                    placement: Placement { band: combatant.int_or("band", 0)?, slot: combatant.int_or("slot", 0)?, zone: None }, leader: combatant.prop_bool("leader")?,
                    retreat_below: combatant.int_or("retreat-below", 0)?, potion_below: combatant.int_or("potion-below", 0)?, count: combatant.int_or("count", 1)?, bindings: Vec::new(),
                    level: combatant.prop_int("level")?,
                    boss: combatant.prop_str("boss").map(|name| pack.bridge.as_ref().and_then(|bridge| bridge.bosses.iter().position(|boss| boss.mirrors == name)).map(|index| index as u16).ok_or_else(|| combatant.error(format!("the bridge maps no boss called {name}")))).transpose()?,
                };
                if def.level.is_some() && pack.bridge.is_none() { return Err(combatant.error("level needs the battle pack to declare a bridge block")); }
                if def.placement.band >= bands { return Err(combatant.error("band lies outside the arena")); }
                for equip in combatant.named("equip") {
                    // Any property names a piece; the property name only says what it is for the reader.
                    for entry in equip.node.entries() { def.equipment.push(names.equipment(equip, entry.value().as_string().ok_or_else(|| equip.error("equip takes equipment names"))?)?); }
                }
                for ladder in combatant.named("equip-ladder") {
                    if vary.as_ref().is_none_or(|vary| vary.name != ladder.arg_str(0).unwrap_or("")) { return Err(ladder.error("equip-ladder names the scenario's vary")); }
                    let pieces = ladder.node.entries().iter().skip(1).map(|entry| names.equipment(ladder, entry.value().as_string().ok_or_else(|| ladder.error("ladder pieces are equipment names"))?)).collect::<Result<_>>()?;
                    def.bindings.push(Binding::Ladder(pieces));
                }
                for attribute in combatant.named("attribute") { def.attributes.push((names.attribute(attribute, attribute.arg_str(0)?)?, attribute.arg_int(1)?)); }
                for carry in combatant.named("carry") {
                    let item = names.item(carry, carry.arg_str(0)?)?;
                    def.consumables.push((item, carry.int_or("count", 1)?));
                    if carry.node.prop("quality").is_some() { def.qualities.push((item, carry.int_or("quality", 1000)?)); }
                }
                for bond in combatant.named("bond") {
                    bond.allow(&["strength","fights"],&[])?;
                    let strength=bond.int_or("strength",0)?;
                    if !(0..=1000).contains(&strength) {return Err(bond.error("bond strength stays within 0..=1000"));}
                    def.bonds.push((bond.arg_str(0)?.to_owned(),strength,bond.int_or("fights",0)?));
                }
                for knows in combatant.named("knows") { def.knowledge.push(names.knowledge(knows)?); }
                for gauge in combatant.named("gauge") { def.start_gauges.push((names.gauge(gauge, gauge.arg_str(0)?)?, gauge.arg_int(1)?)); }
                for proficiency in combatant.named("proficiency") { def.build.proficiency.push((names.family(proficiency, proficiency.arg_str(0)?)?, proficiency.arg_int(1)?)); }
                for ability in combatant.named("ability") { def.build.abilities.push(names.ability(ability, ability.arg_str(0)?)?); }
                for injury in combatant.named("injury") {
                    injury.allow(&["part", "wound", "treated", "prosthetic"], &[])?;
                    let part = body.parts.iter().position(|def| def.name == injury.need_str("part").unwrap_or("")).ok_or_else(|| injury.error("unknown part"))?;
                    let wound = injury.prop_str("wound").map(|wound| names.wound(injury, wound)).transpose()?;
                    let prosthetic = injury.prop_str("prosthetic").map(|name| {
                        let found = pack.prosthetics.iter().position(|def| def.name == name).ok_or_else(|| injury.error(format!("unknown prosthetic {name}")))?;
                        if wound.is_some() { return Err(injury.error("a prosthetic replaces a part that is gone: leave out `wound`")); }
                        if !pack.prosthetics[found].part_tags.iter().all(|tag| body.parts[part].tags.contains(tag)) { return Err(injury.error(format!("{name} does not fit the {}", body.parts[part].name))); }
                        Ok(ProstheticId(found as u8))
                    }).transpose()?;
                    def.injuries.push(Injury {id:InjuryInstanceId(def.injuries.len() as u32),origin:None,origin_event:None,bled:0,condition:a2_battle::record::Condition::Sound,damage:0,detached:false,care:0, part: PartId(part as u8), wound, severity: wound.map_or(3, |wound| pack.wounds[wound.index()].severity), permanent: wound.is_none_or(|wound| pack.wounds[wound.index()].permanent), treated: injury.prop_bool("treated")?, prosthetic });
                }
                for bind in combatant.named("bind") {
                    bind.allow(&["attribute", "gauge", "count", "present", "confidence", "about", "level"], &[])?;
                    if vary.is_none() { return Err(bind.error("bind needs the scenario to declare a vary")); }
                    def.bindings.push(if let Some(attribute) = bind.prop_str("attribute") { Binding::Attribute(names.attribute(bind, attribute)?) }
                        else if let Some(gauge) = bind.prop_str("gauge") { Binding::Gauge(names.gauge(bind, gauge)?) }
                        else if bind.prop_bool("count")? { Binding::Count }
                        else if bind.prop_bool("present")? { Binding::Present }
                        else if bind.prop_bool("level")? { Binding::Level }
                        else if let Some(fact) = bind.prop_str("confidence") {
                            let subject = match bind.prop_str("about").and_then(|about| about.split_once(':')) { Some(("ability", name)) => Subject::Ability(names.ability(bind, name)?), Some(("species", name)) => Subject::Species(names.species(bind, name)?), _ => Subject::None };
                            Binding::Confidence(KnowledgeFact { key: names.fact(bind, fact)?, subject, value: 1, confidence: 0, provenance: Provenance::Trained, last_confirmed: 0 })
                        } else { return Err(bind.error("bind needs attribute, gauge, count, present or confidence")); });
                }
                species_of.push((def.name.clone(), species));
                combatants.push(def);
            }
            if combatants.is_empty() { return Err(side.error("a side needs at least one combatant")); }
            let mut orders = Vec::new();
            for order in side.named("order") {
                orders.push(match order.arg_str(0)? {
                    "focus-part" => Order::FocusPart(names.tag(order, order.arg_str(1)?)?),
                    "retreat-at" => Order::RetreatAt(order.arg_int(1)?),
                    "hold-rear" => Order::HoldRear,
                    other => return Err(order.error(format!("unknown order {other}"))),
                });
            }
            sides.push((side, ScenarioSide { name: side.arg_str(0)?.to_owned(), objective: ScenarioObjective::Plain(Objective::Kill), orders, combatants }));
        }
        if sides.len() < 2 && !at.named("side").any(|_| false) && sides.is_empty() { return Err(at.error("a scenario needs at least one side")); }
        let body_of = |name: &str| species_of.iter().find(|(known, _)| known == name).map(|(_, species)| pack.species[species.index()].body);
        let mut built = Vec::new();
        for (side, mut def) in sides {
            def.objective = objective(side, side.prop_str("objective").unwrap_or("kill"), &names, &body_of)?;
            built.push(def);
        }
        let mut names_seen: Vec<&str> = Vec::new();
        for name in built.iter().flat_map(|side| side.combatants.iter().map(|combatant| combatant.name.as_str())) { if names_seen.contains(&name) { return Err(at.error(format!("duplicate combatant name {name}"))); } names_seen.push(name); }
        let mut matrices = Vec::new();
        for matrix in at.named("matrix") {
            let key = matrix.arg_str(0)?;
            let (target, field) = key.split_once('.').ok_or_else(|| matrix.error("matrix key is <side-or-combatant>.<field>"))?;
            if !built.iter().any(|side| side.name == target || side.combatants.iter().any(|combatant| combatant.name == target)) { return Err(matrix.error(format!("unknown side or combatant {target}"))); }
            let mut options = Vec::new();
            for entry in matrix.node.entries().iter().skip(1) {
                let option = entry.value().as_string().ok_or_else(|| matrix.error("matrix options are names"))?;
                let value = match (field, option) {
                    (_, "none") => MatrixOption::Nothing,
                    (field,name) if field.starts_with("fights-with:")=>{
                        let other=field.strip_prefix("fights-with:").expect("prefix");
                        if !built.iter().any(|side|side.combatants.iter().any(|combatant|combatant.name==other)) {return Err(matrix.error("fights-with names an existing companion"));}
                        MatrixOption::BondFights {other:other.to_owned(),fights:name.parse().map_err(|_|matrix.error("fights-with options are counts within 0..=65535"))?}
                    }
                    ("weapon" | "equip", name) => MatrixOption::Equip(vec![names.equipment(matrix, name)?]),
                    ("armor" | "kit", name) => MatrixOption::Equip(kits.get(name).cloned().ok_or_else(|| matrix.error(format!("unknown kit {name}")))?),
                    ("doctrine", name) => MatrixOption::Doctrine(names.doctrine(matrix, name)?),
                    ("briefing", name) => MatrixOption::Knowledge(briefings.get(name).cloned().ok_or_else(|| matrix.error(format!("unknown briefing {name}")))?),
                    _ => return Err(matrix.error(format!("unknown matrix field {field}"))),
                };
                options.push((option.to_owned(), value));
            }
            if options.is_empty() { return Err(matrix.error("a matrix needs options")); }
            matrices.push(Matrix { target: target.to_owned(), options });
        }
        for side in &built {
            for combatant in &side.combatants {
                let mut companions:Vec<&str>=combatant.bonds.iter().map(|(name,_,_)|name.as_str()).collect();
                for matrix in &matrices {if matrix.target==combatant.name||matrix.target==side.name {for (_,option) in &matrix.options {if let MatrixOption::BondFights {other,..}=option {companions.push(other);}}}}
                for name in companions {
                    let Some(other)=side.combatants.iter().find(|other|other.name==name&&other.name!=combatant.name) else {return Err(at.error("a bond names another combatant on the same side"));};
                    for person in [combatant,other] {if person.count!=1||person.bindings.iter().any(|binding|matches!(binding,Binding::Count|Binding::Present)) {return Err(at.error("bonds require single combatants present in every cell"));}}
                }
            }
        }
        let mut script = Vec::new();
        for step in at.named("script") {
            step.allow(&["at", "remove", "bind"], &[])?;
            if step.prop_bool("bind")? && vary.is_none() { return Err(step.error("a bound script step needs the scenario to declare a vary")); }
            let who = step.need_str("remove")?;
            if !names_seen.contains(&who) { return Err(step.error(format!("unknown combatant {who}"))); }
            script.push(ScenarioScript { at: step.need_int("at")?, action: ScenarioAction::Remove(who.to_owned()), bound: step.prop_bool("bind")? });
        }
        let timeouts_below = match at.kid("expect")? { Some(expect) => { expect.allow(&["timeouts-below"], &[])?; expect.int_or("timeouts-below", 10)? } None => 10 };
        let metrics = at.named("metric").map(|metric| { metric.allow(&["per"], &[])?; Ok(metric.arg_str(0)?.to_owned()) }).collect::<Result<_>>()?;
        scenarios.push(Scenario {
            name: source.name()?.to_owned(), determinism: at.prop_bool("determinism")?, seeds, swap_sides: at.flag("swap-sides")?, vary, matrices, limits, bands, zones, opening,
            sides: built, script, timeouts_below, metrics,
        });
    }
    scenarios.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(ScenarioPack { battle: pack.fingerprint(), scenarios })
}

/// Every world monster, weapon, armor and battle-usable consumable must have exactly one
/// counterpart in the battle pack, declared by `mirrors-monster` / `mirrors-item`. A
/// person's condition needs one only when it says it matters in a fight and moves
/// nothing a fight reads: then a status declares it with `mirrors-condition`.
pub fn check_bridge(world: &a2_content::Content, pack: &BattlePack) -> Result<()> {
    crate::calibrate::check_stamps(world,pack)?;
    if pack.bridge.is_none() { return Err(Error::new("the battle pack has no `bridge` block: it cannot stand beside a world pack")); }
    let mut problems = Vec::new();
    if world.countryside.tastes.iter().any(|taste|taste.hated_response==a2_content::CreatureResponse::Enraged)&&!pack.statuses.iter().any(|status|status.name=="berserk") {problems.push("enraging a creature requires the authored berserk status".into());}
    if !pack.work.is_empty() {
        for fish in world.fish.iter().filter(|fish|fish.named) {
            let name=&world.items[fish.item.index()].name;
            if pack.work.iter().filter(|profile|profile.kind==a2_battle::work::Kind::Line&&profile.fish.as_ref()==Some(name)).count()!=1 {problems.push(format!("named fish {name} requires exactly one line bout"));}
        }
        if pack.work.iter().filter(|profile|profile.kind==a2_battle::work::Kind::Cooking&&profile.default).count()!=1 {problems.push("cooking requires exactly one default work profile".into());}
        // A game is taken in one bout of stalking. The bouts name the game of every floor, so a pack
        // built from fewer floors has bouts that name game it does not hold; only the game it holds
        // must be taken.
        for game in &world.game {
            if pack.work.iter().filter(|profile|profile.kind==a2_battle::work::Kind::Stalk&&profile.game.contains(&game.name)).count()!=1 {problems.push(format!("game {} requires exactly one stalking bout",game.name));}
        }
    }
    // A trap's wound is an ordinary one: a part of a person's body and a wound, by the names the battle rules give them.
    if let Some(bridge) = &pack.bridge {
        let person = &pack.bodies[pack.species[bridge.player_species.index()].body.index()];
        for kind in &world.trap_kinds {
            let Some((part, wound)) = &kind.wound else { continue; };
            if !person.parts.iter().any(|def| def.name == *part) { problems.push(format!("trap-kind \"{}\" wounds the {part}, which is no part of a person", kind.kind.name())); }
            if !pack.wounds.iter().any(|def| def.name == *wound) { problems.push(format!("trap-kind \"{}\" leaves a {wound}, which is no wound of the battle rules", kind.kind.name())); }
        }
    }
    let mut tally = |what: &str, name: &str, count: usize| match count { 1 => {} 0 => problems.push(format!("{what} \"{name}\" has no battle counterpart")), many => problems.push(format!("{what} \"{name}\" has {many} battle counterparts")) };
    for monster in world.monsters.iter().filter(|monster| !world.is_retired(monster.id)) {
        tally("monster", &monster.name, pack.species.iter().filter(|species| species.mirrors.as_deref() == Some(monster.name.as_str())).count());
    }
    for item in world.items.iter().filter(|item| !world.is_retired(item.id)) {
        match item.kind {
            a2_content::ItemKind::Weapon | a2_content::ItemKind::Armor => tally(if item.kind == a2_content::ItemKind::Weapon { "weapon" } else { "armor" }, &item.name, pack.equipment.iter().filter(|equipment| equipment.mirrors.as_deref() == Some(item.name.as_str())).count()),
            a2_content::ItemKind::Consumable if world.remedy_kind(item.id).is_some_and(|kind| kind.fought_with()) => tally("consumable", &item.name, pack.items.iter().filter(|consumable| consumable.mirrors.as_deref() == Some(item.name.as_str())).count()),
            a2_content::ItemKind::Prosthetic => tally("prosthetic", &item.name, pack.prosthetics.iter().filter(|prosthetic| prosthetic.mirrors.as_deref() == Some(item.name.as_str())).count()),
            _ => {}
        }
    }
    // Things of one kind on the shelf are one thing in a fight, however good each is: a
    // belt holds one of a kind, so two that did different things there could never both be used.
    for &kind in a2_content::RemedyKind::ALL {
        let mut done: Vec<(&str, AbilityId)> = Vec::new();
        for remedy in world.remedies.iter().filter(|remedy| remedy.kind == kind && !world.is_retired(remedy.item)) {
            let name = world.items[remedy.item.index()].name.as_str();
            let mirrored = pack.items.iter().find(|consumable| consumable.mirrors.as_deref() == Some(name));
            if !kind.fought_with() { if mirrored.is_some() { problems.push(format!("remedy \"{name}\" is a {} and is not used in a fight, yet a battle item mirrors it", kind.name())); } continue; }
            if let Some(consumable) = mirrored { done.push((name, consumable.ability)); }
        }
        if let Some((name, _)) = done.iter().find(|(_, ability)| *ability != done[0].1) { problems.push(format!("remedies \"{}\" and \"{name}\" are both a {} and do different things in a fight", done[0].0, kind.name())); }
    }
    // Armor uses the same body slot in the world and the fight; shields use the off hand.
    for item in world.items.iter().filter(|item| item.kind==a2_content::ItemKind::Armor&&!world.is_retired(item.id)) {
        let Some(slot)=item.armor_slot else {problems.push(format!("armor \"{}\" has no world armor slot",item.name));continue;};
        let battle_slot=if slot==a2_base::ArmorSlot::Shield {"off-hand"}else{slot.name()};
        for equipment in pack.equipment.iter().filter(|equipment|equipment.mirrors.as_deref()==Some(item.name.as_str())) {
            if !matches!(equipment.kind,EquipKind::Armor(_))||pack.slots[equipment.slot.index()]!=battle_slot {problems.push(format!("armor \"{}\" occupies {} in the world and {} in a fight",item.name,slot.name(),pack.slots[equipment.slot.index()]));}
        }
    }
    // A weapon is one type of weapon in the world and one family of weapon in a fight, and they are the same one.
    for item in world.items.iter().filter(|item| !world.is_retired(item.id)) {
        let Some(kind) = item.weapon_type else { continue; };
        let kind = &world.weapon_types[kind.index()].name;
        for equipment in pack.equipment.iter().filter(|equipment| equipment.mirrors.as_deref() == Some(item.name.as_str())) {
            let family = match &equipment.kind { EquipKind::Weapon(weapon) => Some(pack.families[weapon.family.index()].name.as_str()), EquipKind::Armor(_) => None };
            if family != Some(kind.as_str()) { problems.push(format!("weapon \"{}\" is a {kind} in the world and {} in a fight", item.name, family.map_or_else(|| "no weapon".to_owned(), |family| format!("of the {family} family"))) ); }
        }
    }
    for (what, name) in pack.species.iter().filter_map(|species| species.mirrors.as_deref().map(|name| ("species", name)))
        .chain(pack.equipment.iter().filter_map(|equipment| equipment.mirrors.as_deref().map(|name| ("equipment", name)))).chain(pack.items.iter().filter_map(|item| item.mirrors.as_deref().map(|name| ("item", name))))
        .chain(pack.prosthetics.iter().filter_map(|prosthetic| prosthetic.mirrors.as_deref().map(|name| ("prosthetic", name)))) {
        let known = world.monsters.iter().any(|monster| monster.name == name) || world.items.iter().any(|item| item.name == name);
        if !known { problems.push(format!("battle {what} mirrors \"{name}\", which the world pack does not define")); }
    }
    for status in &pack.statuses {
        if let Some(name) = status.mirrors.as_deref() && !world.conditions.iter().any(|condition| condition.name == name) { problems.push(format!("battle status `{}` mirrors condition \"{name}\", which the world pack does not define", status.name)); }
    }
    for condition in world.conditions.iter().filter(|condition| !world.is_retired(condition.id)) {
        let mirrored = pack.statuses.iter().filter(|status| status.mirrors.as_deref() == Some(condition.name.as_str())).count();
        if mirrored > 1 { problems.push(format!("condition \"{}\" has {mirrored} battle counterparts", condition.name)); }
        // What a fight reads of a person's state: their attributes, and the nerve they retreat on.
        let felt = condition.modifiers.iter().any(|modifier| matches!(modifier.stat, a2_content::stats::Stat::Fight(_) | a2_content::stats::Stat::ShakenAt));
        // A fight attribute a condition moves is the battle pack's attribute of that name.
        for modifier in &condition.modifiers {
            if let a2_content::stats::Stat::Fight(attribute) = modifier.stat && !pack.attributes.iter().any(|name| name == attribute.name()) { problems.push(format!("condition \"{}\" moves {}, which is no attribute of the battle pack", condition.name, attribute.name())); }
        }
        if condition.in_a_fight.is_some() && !felt && mirrored == 0 { problems.push(format!("condition \"{}\" says what it does in a fight and does nothing there: give it a modifier on a fight attribute or on shaken-at, or a battle status with mirrors-condition", condition.name)); }
    }
    // Who a person is in a fight is said in the world pack in the battle pack's names: a
    // knack's build node, the creature tags a fear is of, the doctrine a style fights by.
    for def in world.traits.iter().filter(|def| !world.is_retired(def.id)) {
        match &def.about {
            a2_content::TraitAbout::Knack(node) => match pack.spec_nodes.iter().find(|spec| spec.name == *node) {
                None => problems.push(format!("knack \"{}\" names the build node `{node}`, which the battle pack does not define", def.name)),
                Some(spec) if spec.levels < 5 => problems.push(format!("knack \"{}\" is held at up to five levels and its build node `{node}` has {}", def.name, spec.levels)),
                Some(_) => {}
            },
            a2_content::TraitAbout::Feared(feared) => for tag in &feared.creatures {
                if !pack.species.iter().any(|species| species.tags.iter().any(|id| pack.tags[id.index()] == *tag)) { problems.push(format!("fear \"{}\" is of creatures tagged `{tag}`, a tag no species of the battle pack carries", def.name)); }
            },
            _ => {}
        }
    }
    for style in &world.styles {
        if !pack.doctrines.iter().any(|doctrine| doctrine.name == style.fights_as) { problems.push(format!("fighting-style \"{}\" fights as `{}`, which is no doctrine of the battle pack", style.name, style.fights_as)); }
    }
    // Being afraid is taken on for the fight it begins with, so it has to be something in that fight, at every level a fear has.
    if let Some(afraid) = world.fighting.afraid {
        let name = &world.conditions[afraid.index()].name;
        match pack.statuses.iter().find(|status| status.mirrors.as_deref() == Some(name.as_str())) {
            None => problems.push(format!("condition \"{name}\" is what someone afraid takes on and no battle status mirrors it")),
            Some(status) if status.max_stacks < 5 => problems.push(format!("condition \"{name}\" is held at up to five levels and battle status `{}` stacks to {}", status.name, status.max_stacks)),
            Some(_) => {}
        }
    }
    // Every world boss fights as exactly one mapped species, phase for phase at the world's
    // own thresholds, with the world's sentinel for company and the world's names for
    // what its patterns and broken parts are.
    let bridge = pack.bridge.as_ref().expect("checked above");
    for boss in world.bosses.iter().filter(|boss| !world.is_retired(boss.id)) {
        let mapped: Vec<_> = bridge.bosses.iter().filter(|mapped| mapped.mirrors == boss.name).collect();
        let [mapped] = mapped[..] else { problems.push(format!("boss \"{}\" has {} battle counterparts", boss.name, mapped.len())); continue; };
        let thresholds: Vec<i32> = boss.phases.iter().map(|phase| i32::from(phase.below_hp.get())).collect();
        if mapped.phases.iter().map(|phase| phase.below).collect::<Vec<_>>() != thresholds { problems.push(format!("boss \"{}\": the battle pack's phases do not begin at the world's thresholds {thresholds:?}", boss.name)); }
        let sentinel = &world.monsters[boss.sentinel.index()].name;
        if mapped.sentinel.is_some_and(|species| pack.species[species.index()].mirrors.as_deref() != Some(sentinel.as_str())) { problems.push(format!("boss \"{}\": its company in the battle pack is not the world's sentinel \"{sentinel}\"", boss.name)); }
        for phase in &boss.phases {
            let pattern = &world.patterns[phase.pattern.index()].name;
            if !mapped.patterns.iter().any(|(name, _)| name == pattern) { problems.push(format!("boss \"{}\": pattern \"{pattern}\" is knowledge of nothing in the battle pack", boss.name)); }
        }
        for (name, _) in &mapped.patterns { if !world.patterns.iter().any(|pattern| pattern.name == *name) { problems.push(format!("boss \"{}\": the battle pack names a pattern \"{name}\" the world does not have", boss.name)); } }
        for (_, item) in &mapped.drops {
            match world.items.iter().find(|kind| kind.name == *item) {
                None => problems.push(format!("boss \"{}\": a broken part yields \"{item}\", which the world pack does not define", boss.name)),
                Some(kind) if kind.kind == a2_content::ItemKind::Food => problems.push(format!("boss \"{}\": a broken part yields \"{item}\", a cooked dish; only a cook makes one", boss.name)),
                Some(_) => {}
            }
        }
        if !pack.species[mapped.species.index()].tags.iter().any(|tag| pack.tags[tag.index()] == "boss") { problems.push(format!("boss \"{}\": species `{}` is not tagged boss", boss.name, pack.species[mapped.species.index()].name)); }
    }
    for mapped in &bridge.bosses { if !world.bosses.iter().any(|boss| boss.name == mapped.mirrors) { problems.push(format!("the battle pack maps a boss \"{}\" the world pack does not define", mapped.mirrors)); } }
    if problems.is_empty() { Ok(()) } else { Err(Error::new(format!("the battle pack does not cover the world pack:\n  {}", problems.join("\n  ")))) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn unsigned_seeds_and_signed_field_conversions_have_distinct_domains() {
        let node=crate::kdl::parse("seeds 9223372036854775808 18446744073709551615").unwrap().remove(0);
        let source=SourceNode {line:1,path:"seeds.kdl".into(),node};
        let at=At::top(&source);
        assert_eq!(at.arg_unsigned(0).unwrap(),1u64<<63);
        assert_eq!(at.arg_unsigned(1).unwrap(),u64::MAX);
        assert!(at.arg_int::<i64>(0).unwrap_err().to_string().contains("out of range"));
        for text in ["row low=-2147483648 high=2147483647 count=4294967295","row low=-2147483649 high=2147483648 count=4294967296"] {
            let node=crate::kdl::parse(text).unwrap().remove(0);
            let source=SourceNode {line:1,path:"conversion.kdl".into(),node};
            let at=At::top(&source);
            if text.contains("count=4294967295") {
                assert_eq!(at.need_int::<i32>("low").unwrap(),i32::MIN);
                assert_eq!(at.need_int::<i32>("high").unwrap(),i32::MAX);
                assert_eq!(at.need_int::<u32>("count").unwrap(),u32::MAX);
            } else {
                assert!(at.need_int::<i32>("low").is_err());
                assert!(at.need_int::<i32>("high").is_err());
                assert!(at.need_int::<u32>("count").is_err());
            }
        }
        let node=crate::kdl::parse("row optional=9223372036854775808 { duration 9223372036854775808; }").unwrap().remove(0);
        let source=SourceNode {line:1,path:"optional.kdl".into(),node};
        let at=At::top(&source);
        assert!(at.int_or::<i32>("optional",5).is_err());
        assert!(at.field_int::<u32>("duration",5).is_err());
        let node=crate::kdl::parse("seeds -1").unwrap().remove(0);
        let source=SourceNode {line:1,path:"seeds.kdl".into(),node};
        assert!(At::top(&source).arg_unsigned(0).is_err());
    }

    #[test]
    fn scenario_seed_ranges_preserve_unsigned_endpoints() {
        let dir=std::env::temp_dir().join(format!("a2-scenario-seed-limits-{}",std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let pack=BattlePack {bodies:vec![BodyPlanDef::default()],species:vec![SpeciesDef {name:"seed-test".into(),..SpeciesDef::default()}],..BattlePack::default()};
        for (from,to) in [(0,u64::MAX),(1u64<<63,u64::MAX),(u64::MAX,u64::MAX)] {
            std::fs::write(dir.join("scenario.kdl"),format!("scenario \"seeds\" {{ seeds {from} {to}; side \"left\" {{ combatant \"seed-test\" species=\"seed-test\"; }}; }}")).unwrap();
            let scenarios=compile_scenarios(&dir,&pack).unwrap();
            assert_eq!(scenarios.scenarios[0].seeds,(from,to));
        }
        for range in ["-1 2","18446744073709551616 18446744073709551616","18446744073709551615 9223372036854775808"] {
            std::fs::write(dir.join("scenario.kdl"),format!("scenario \"seeds\" {{ seeds {range}; side \"left\" {{ combatant \"seed-test\" species=\"seed-test\"; }}; }}")).unwrap();
            assert!(compile_scenarios(&dir,&pack).is_err(),"{range}");
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).parent().and_then(Path::parent).expect("workspace root").to_path_buf() }

    /// A scratch copy of the shipped battle pack that a test may break.
    struct Fixture { dir: PathBuf }
    impl Fixture {
        fn new(name: &str) -> Fixture {
            let dir = std::env::temp_dir().join(format!("a2-battle-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            export_facet(&root().join("content"), "battle", &dir).unwrap();
            Fixture { dir }
        }
        fn append(&self, text: &str) { std::fs::write(self.dir.join("zz-extra.kdl"), text).unwrap(); }
        fn error(&self) -> String { compile_battle_unlocked(&self.dir).expect_err("the fixture must be rejected").to_string() }
    }
    impl Drop for Fixture { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.dir); } }

    #[test]
    fn the_shipped_battle_pack_compiles_roundtrips_and_matches_its_committed_lock() {
        let dir = root().join("content");
        let (pack, lock) = compile_battle_unlocked(&dir).unwrap();
        assert_eq!(BattlePack::from_bytes(&pack.to_bytes()).unwrap(), pack);
        assert!(lock == std::fs::read_to_string(dir.join("battle.ids.lock")).unwrap().replace("\r\n", "\n"), "content/battle.ids.lock is stale: rebuild the pack and commit it");
        assert_eq!(pack.stat_order.len(), pack.stats.len());
        // Scenarios are fought with what tests add on top of the rules: they compile against both.
        let (layered, _) = compile_layers_unlocked(&[&dir, &root().join("tests/battle/content")]).unwrap();
        let scenarios = compile_scenarios(&root().join("tests/battle/scenarios"), &layered).unwrap();
        assert_eq!(ScenarioPack::from_bytes(&scenarios.to_bytes()).unwrap(), scenarios);
        assert_eq!(scenarios.battle, layered.fingerprint());
    }

    #[test]
    fn shipped_species_can_grip_their_carried_weapons() {
        let (pack, _) = compile_battle_unlocked(&root().join("content")).unwrap();
        let grip = pack.core.grip.expect("the shipped battle pack names its grip capacity");
        let mut problems = Vec::new();
        for species in &pack.species {
            let body = &pack.bodies[species.body.index()];
            let grips = |part: &PartDef| part.capacities.iter().any(|(capacity, amount)| *capacity == grip && *amount > 0);
            let hands = body.parts.iter().filter(|part| grips(part)).count();
            for &carried in &species.loadout {
                let equipment = &pack.equipment[carried.index()];
                let EquipKind::Weapon(weapon) = &equipment.kind else { continue; };
                if equipment.natural { continue; }
                let mount = body.parts.iter().find(|part| part.slots.contains(&equipment.slot));
                // A belt carries a stowed blade; drawing it needs a separate gripping
                // holding mount. The belt itself must not pretend to supply a hand.
                let stowed = pack.slots[equipment.slot.index()] == "belt";
                let holding = body.parts.iter().any(|part| grips(part) && part.slots.iter().any(|slot| matches!(pack.slots[slot.index()].as_str(), "main-hand" | "off-hand")));
                if !mount.is_some_and(|part| grips(part) || stowed && holding) {
                    problems.push(format!("species {:?} carries weapon {:?}, but body {:?} has no gripping mount for slot {:?}", species.name, equipment.name, body.name, pack.slots[equipment.slot.index()]));
                }
                if hands < usize::from(weapon.hands) {
                    problems.push(format!("species {:?} carries weapon {:?}, which needs {} hands, but body {:?} has {hands}", species.name, equipment.name, weapon.hands, body.name));
                }
            }
        }
        assert!(problems.is_empty(), "carried weapons need a gripping mount or a stowed mount with a gripping holding mount:\n  {}", problems.join("\n  "));
    }

    #[test]
    fn company_rules_reject_negative_or_unbounded_support() {
        for (index,from,to,message) in [
            (0,"tempo-company-deed-share 100","tempo-company-deed-share -1","company deed share and cap"),
            (1,"tempo-company-deed-share 100","tempo-company-deed-share 1001","company deed share and cap"),
            (2,"tempo-company-deed-cap 300","tempo-company-deed-cap -1","company deed share and cap"),
            (3,"tempo-company-deed-cap 300","tempo-company-deed-cap 1001","company deed share and cap"),
            (4,"tempo-company-momentum 3","tempo-company-momentum -1","company momentum"),
            (5,"tempo-company-momentum 3","tempo-company-momentum 13","company momentum"),
        ] {
            let fixture=Fixture::new(&format!("company-rules-{index}"));
            let path=fixture.dir.join("rules/battle/rules.kdl");
            let source=std::fs::read_to_string(&path).unwrap();assert!(source.contains(from));
            std::fs::write(&path,source.replacen(from,to,1)).unwrap();
            let error=fixture.error();assert!(error.contains(message),"{error}");assert!(error.contains("rules.kdl:"),"{error}");
        }
    }

    /// A floor that is built is one somebody has finished: no two monsters are the same
    /// body fighting the same way with different numbers, and no two pieces of armor a
    /// person can own on the first floor cover the same places at the same depth.
    ///
    /// Two monsters are one thing twice when they share a body plan and a doctrine and
    /// either stand on the same floor or on floors next to each other, where the same
    /// people meet both, or fight with the same techniques and natural weapons wherever
    /// they stand. A castle of many floors has more creatures than it has pairs of body
    /// and doctrine, and a frame and a temper met again five floors up with other moves is
    /// another creature.
    ///
    /// Armor is asked this of the first floor alone, whose pieces are written by hand. A
    /// floor that comes from cards has a shop's cap and a made cap of the same leather
    /// because it was asked for both, and a card says where a piece lies only by its slot
    /// and its class: two such pieces are a lesser and a better one, which is what they are
    /// meant to be.
    #[test]
    fn no_two_monsters_of_the_built_floors_and_no_two_armors_of_the_first_are_one_thing_twice() {
        let (pack, _) = compile_battle_unlocked(&root().join("content")).unwrap();
        let world = crate::compile(&root().join("content")).unwrap();
        let first = world.floors.iter().find(|floor| floor.number == 1).expect("the first floor is built");
        let of_first: Vec<&str> = first.items.iter().map(|item| world.items[item.index()].name.as_str()).collect();
        let floor_of = |name: &str| world.floors.iter().find(|floor| floor.monsters.iter().any(|id| world.monsters[id.index()].name == name)).map(|floor| floor.number);
        let mut monsters: BTreeMap<_, Vec<(String, Option<u8>, (Vec<_>, Vec<_>))>> = BTreeMap::new();
        let mut counted = 0;
        for species in &pack.species {
            let Some(name) = &species.mirrors else { continue };
            counted += 1;
            // What it fights with is its natural weapons and the gear it carries in.
            let (mut moves, mut weapons) = (species.abilities.clone(), species.equipment.iter().chain(&species.loadout).copied().collect::<Vec<_>>());
            moves.sort();
            weapons.sort();
            let (floor, fights_with) = (floor_of(name), (moves, weapons));
            let alike = monsters.entry((species.body, species.doctrine)).or_default();
            for (other, stands, with) in alike.iter() {
                let near = match (floor, *stands) { (Some(a), Some(b)) => a.abs_diff(b) <= 1, _ => true };
                assert!(!near || *with != fights_with, "{name} and {other} share a body plan, a doctrine and every granted or carried technique on adjacent floors: give one a distinct mechanical role");
                assert!(*with != fights_with, "{name} and {other} share a body plan, a doctrine and every technique: they are one creature twice");
            }
            alike.push((name.clone(), floor, fights_with));
        }
        assert_eq!(counted, world.monsters.len(), "every monster of the built floors is here");
        let mut armors = BTreeMap::new();
        for equipment in &pack.equipment {
            let (Some(world), EquipKind::Armor(armor)) = (&equipment.mirrors, &equipment.kind) else { continue };
            if !of_first.contains(&world.as_str()) { continue; }
            let mut covered: Vec<TagId> = armor.covers.iter().map(|(tag, _)| *tag).collect();
            covered.sort();
            if let Some(other) = armors.insert((armor.layer, covered), world.clone()) {
                panic!("{world} and {other} cover the same places at the same depth: they differ only in numbers");
            }
        }
        assert_eq!(armors.len(), first.items.iter().filter(|item| world.items[item.index()].kind == a2_content::ItemKind::Armor).count(), "the first floor's armor is all here");
    }

    #[test]
    fn the_battle_lock_lives_inside_its_pack_and_never_touches_the_world_lock() {
        let fixture = Fixture::new("lock");
        let world_lock = std::fs::read(root().join("content/ids.lock")).unwrap();
        compile_battle(&fixture.dir).unwrap();
        assert!(fixture.dir.join("ids.lock").exists());
        assert!(!fixture.dir.parent().unwrap().join("ids.lock").exists() || fixture.dir.parent().unwrap() != root().join("content"));
        assert_eq!(std::fs::read(root().join("content/ids.lock")).unwrap(), world_lock);
    }

    #[test]
    fn a_derived_stat_cycle_is_rejected_with_its_source_line() {
        let fixture = Fixture::new("stat-cycle");
        fixture.append("stat \"alpha\" {\n    add stat=\"beta\"\n}\nstat \"beta\" {\n    add stat=\"alpha\"\n}\n");
        let error = fixture.error();
        assert!(error.contains("depends on itself") && error.contains("zz-extra.kdl:"), "{error}");
    }

    #[test]
    fn unknown_references_fields_and_expressions_name_their_source() {
        for (extra, expected) in [
            ("ability \"bad\" {\n    intent \"damage\"\n    effect \"damage\" channel=\"plasma\"\n}\n", "unknown channel plasma"),
            ("ability \"bad\" {\n    intent \"damage\"\n    frobnicate 1\n}\n", "unknown field frobnicate"),
            ("doctrine \"bad\" {\n    rule do=\"wait\" when=\"cmp(gauge-share(vitality), near, const(1))\"\n}\n", "unknown comparison near"),
            ("doctrine \"bad\" {\n    rule do=\"wait\" when=\"sometimes(1)\"\n}\n", "unknown predicate sometimes"),
            ("ability \"bad\" {\n    phases startup=1\n}\n", "declares no intent"),
            ("species \"bad\" body=\"humanoid\" doctrine=\"missing\"\n", "unknown doctrine missing"),
            ("ability \"bad\" tags=\"speech\" {\n    intent \"speech\"\n    effect \"tell\" share=0\n}\n", "tell share is a permille"),
            ("ability \"bad\" tags=\"speech\" {\n    intent \"speech\"\n    effect \"tell\" share=1200\n}\n", "tell share is a permille"),
            ("ability \"bad\" tags=\"speech\" {\n    intent \"speech\"\n    effect \"warn\" loudly=#true\n}\n", "unknown property loudly"),
            ("ability \"bad\" tags=\"speech\" {\n    intent \"speech\"\n    effect \"order\" target=\"nearest\"\n}\n", "unknown property target"),
        ] {
            let fixture = Fixture::new("reference");
            fixture.append(extra);
            let error = fixture.error();
            assert!(error.contains(expected) && error.contains("zz-extra.kdl:"), "wanted `{expected}` in {error}");
        }
    }

    #[test]
    fn the_linter_rejects_rules_nobody_could_use_or_stop_with_their_source_line() {
        for (extra, expected) in [
            // Two abilities that trigger each other.
            ("ability \"ping\" {\n    intent \"damage\"\n    effect \"trigger\" ability=\"pong\"\n}\nability \"pong\" {\n    intent \"damage\"\n    effect \"trigger\" ability=\"ping\"\n}\nfamily \"loop\" {\n    ability \"ping\"\n}\n", "trigger cycle"),
            // A status that reapplies itself when it ends.
            ("status \"echo\" {\n    duration 10\n    on \"expired\" {\n        effect \"apply-status\" \"echo\" ticks=10\n    }\n}\nability \"start-echo\" {\n    intent \"support\"\n    effect \"apply-status\" \"echo\" ticks=10 who=\"actor\"\n}\nfamily \"echoing\" {\n    ability \"start-echo\"\n}\n", "trigger cycle"),
            // A cost no gauge can hold.
            ("ability \"cataclysm\" {\n    intent \"damage\"\n    cost focus=5000\n}\nfamily \"doom\" {\n    ability \"cataclysm\"\n}\n", "nobody can ever afford it"),
            // A status with no duration and nothing that lifts it.
            ("status \"cursed\" tags=\"curse\"\nability \"curse\" {\n    intent \"control\"\n    selector \"enemy\"\n    effect \"apply-status\" \"cursed\"\n}\nfamily \"hex\" {\n    ability \"curse\"\n}\n", "can never be removed"),
            ("status \"orphan\" {\n    duration 10\n}\n", "nothing ever applies this status"),
            ("ability \"unreached\" {\n    intent \"damage\"\n}\n", "nothing grants this ability"),
            // A cue shown only as the blow lands.
            ("ability \"sudden\" {\n    intent \"damage\"\n    phases startup=4 recovery=4\n    telegraph at=4 cue=\"weapon-raised\" specificity=1\n}\nfamily \"quick\" {\n    ability \"sudden\"\n}\n", "no observer could respond"),
            ("ability \"cryptic\" {\n    intent \"damage\"\n    phases startup=8 recovery=4\n    telegraph at=0 cue=\"weapon-raised\" specificity=9\n}\nfamily \"veiled\" {\n    ability \"cryptic\"\n}\n", "can never be read"),
            ("status \"frozen\" {\n    duration 30\n    no-act\n    control\n}\nability \"freeze\" {\n    intent \"control\"\n    selector \"enemy\"\n    effect \"apply-status\" \"frozen\"\n}\nfamily \"ice\" {\n    ability \"freeze\"\n}\n", "needs an immunity window"),
            // A build node of bare numbers, and one strictly worse than another.
            ("spec \"plus-two\" {\n    modifier stat=\"accuracy\" kind=\"flat\" amount=2\n}\n", "must grant an ability"),
            ("spec \"lesser\" {\n    ability \"guard\"\n}\nspec \"greater\" {\n    ability \"guard\"\n    ability \"dodge\"\n}\n", "dominated on every axis by spec node greater"),
            // A node tuned to a technique nobody has, one that tunes nothing, one with no level to hold it at, and one outdone tune for tune.
            ("spec \"knack-juggling\" {\n    tune \"juggling\" accuracy=2\n}\n", "tunes the tag juggling, which no technique carries"),
            ("spec \"knack-nothing\" {\n    tune \"basic\"\n}\n", "a tune changes at least one of"),
            ("spec \"knack-never\" levels=0 {\n    tune \"basic\" accuracy=2\n}\n", "at least one level"),
            ("spec \"keen\" {\n    tune \"basic\" accuracy=2\n}\nspec \"keener\" {\n    tune \"basic\" accuracy=2\n    tune \"basic\" power=50\n}\n", "dominated on every axis by spec node keener"),
            // A boss that cannot be staggered because it has nothing to stagger, and one that shrugs control off.
            ("species \"unmoved\" body=\"humanoid\" doctrine=\"adventurer\" tags=\"boss\" {\n    gauges \"blood\" \"stamina\" \"shock\"\n    natural \"fists\"\n}\n", "a boss cannot be immune by lacking the poise gauge"),
            ("ability \"shrug\" tags=\"defensive\" {\n    intent \"defense\"\n    phases startup=2 active=2 recovery=2\n    effect \"remove-status\" tag=\"control\" who=\"actor\"\n}\nspecies \"unheld\" body=\"humanoid\" doctrine=\"adventurer\" tags=\"boss\" {\n    gauges \"blood\" \"stamina\" \"shock\" \"poise\"\n    natural \"fists\"\n    ability \"shrug\"\n}\n", "a boss cannot shake off control at will"),
            // A rule that aims, and an unaimable technique always ahead of the one it was written for.
            ("ability \"shove\" tags=\"melee swat\" {\n    intent \"damage\"\n    selector \"enemy\"\n    effect \"damage\" scale=1000\n}\nability \"placed-shove\" tags=\"melee swat\" {\n    intent \"damage\"\n    selector \"enemy\"\n    effect \"damage\" scale=1000\n    aimable\n}\nfamily \"swatting\" {\n    ability \"shove\"\n    ability \"placed-shove\"\n}\nequipment \"paddle\" slot=\"main-hand\" integrity=10 {\n    weapon family=\"swatting\" power=1 channel=\"blunt\" hands=1 block=1\n}\ndoctrine \"swatter\" {\n    rule do=\"tag:swat\" aim=\"limb\"\n}\nspecies \"swatting-kobold\" body=\"humanoid\" doctrine=\"swatter\" {\n    gauges \"blood\" \"stamina\" \"shock\" \"poise\"\n    natural \"fists\"\n    carries \"paddle\"\n}\n", "placed-shove,"),
        ] {
            let fixture = Fixture::new("lint");
            fixture.append(extra);
            let error = fixture.error();
            assert!(error.contains(expected) && error.contains("zz-extra.kdl:"), "wanted `{expected}` in {error}");
        }
    }

    #[test]
    fn a_layer_adds_to_the_pack_below_it_without_renumbering_it() {
        let base = root().join("content");
        let layer = root().join("tests/battle/content");
        let (alone, _) = compile_battle_unlocked(&base).unwrap();
        let (layered, lock) = compile_layers_unlocked(&[&base, &layer]).unwrap();
        assert!(lock == std::fs::read_to_string(layer.join("ids.lock")).unwrap().replace("\r\n", "\n"), "tests/battle/content/ids.lock is stale: rebuild and commit it");
        // Everything the base defines keeps its id and its definition under the layer.
        assert_eq!(layered.abilities[..alone.abilities.len()], alone.abilities[..]);
        assert_eq!(layered.statuses[..alone.statuses.len()], alone.statuses[..]);
        assert_eq!(layered.species[..alone.species.len()], alone.species[..]);
        assert_eq!(layered.tags[..alone.tags.len()], alone.tags[..]);
        assert!(layered.abilities.len() > alone.abilities.len() && layered.abilities.iter().any(|ability| ability.name == "firebolt"));
        assert!(alone.abilities.iter().all(|ability| ability.name != "firebolt"), "the rules pack the world uses ships no spells");
        // A layer may not redefine what is below it.
        let fixture = Fixture::new("layer");
        let clash = std::env::temp_dir().join(format!("a2-battle-clash-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&clash);
        std::fs::create_dir_all(&clash).unwrap();
        std::fs::write(clash.join("clash.kdl"), "ability \"slash\" {\n    intent \"damage\"\n}\n").unwrap();
        let error = compile_layers_unlocked(&[&fixture.dir, &clash]).unwrap_err().to_string();
        assert!(error.contains("not redefine it"), "{error}");
        let _ = std::fs::remove_dir_all(clash);
    }

    #[test]
    fn words_parse_into_effects_and_into_what_a_rule_can_ask_about_them() {
        let fixture = Fixture::new("speech");
        fixture.append("ability \"shout\" tags=\"speech\" {\n    intent \"speech\"\n    selector \"allies\" range=\"close\"\n    effect \"warn\"\n    effect \"tell\" share=650\n}\nability \"point\" tags=\"speech\" {\n    intent \"speech\"\n    selector \"enemy\" range=\"far\"\n    requires \"leads\"\n    effect \"order\"\n    effect \"order\" part=\"limb\"\n}\ndoctrine \"crier\" {\n    rule do=\"shout\" target=\"self\" when=\"and(cmp(watched-read, ge, const(2)), not(leads))\"\n    rule do=\"point\" when=\"leads\"\n    rule do=\"wait\"\n}\nspecies \"crier\" body=\"humanoid\" doctrine=\"crier\" {\n    gauges \"blood\"\n    ability \"shout\"\n    ability \"point\"\n}\n");
        let (pack, _) = compile_battle_unlocked(&fixture.dir).unwrap();
        let ability = |name: &str| pack.abilities.iter().find(|ability| ability.name == name).unwrap();
        assert_eq!(ability("shout").effects, [Effect::Warn, Effect::Tell { share: 650 }]);
        assert_eq!(ability("point").effects, [Effect::Order { part: None }, Effect::Order { part: pack.tag("limb") }]);
        assert_eq!(ability("point").requires, Predicate::Leads);
        let doctrine = pack.doctrines.iter().find(|doctrine| doctrine.name == "crier").unwrap();
        let Predicate::And(parts) = &doctrine.rules[0].when else { panic!("an and") };
        assert!(matches!(parts[0], Predicate::Cmp(Quantity::WatchedRead, Op::Ge, Quantity::Const(2))));
        assert!(matches!(&parts[1], Predicate::Not(inner) if **inner == Predicate::Leads));
        assert_eq!(BattlePack::from_bytes(&pack.to_bytes()).unwrap(), pack);
    }

    #[test]
    fn expressions_parse_into_the_closed_vocabulary() {
        let fixture = Fixture::new("expr");
        fixture.append("doctrine \"probe\" {\n    rule do=\"wait\" when=\"and(cmp(gauge-share(vitality), lt, const(400)), not(in-range(engaged)), or(exposed(any), has-tag(basic)))\" target=\"lowest(gauge-share(vitality))\"\n}\n");
        let (pack, _) = compile_battle_unlocked(&fixture.dir).unwrap();
        let doctrine = pack.doctrines.iter().find(|doctrine| doctrine.name == "probe").unwrap();
        let Predicate::And(parts) = &doctrine.rules[0].when else { panic!("an and") };
        assert!(matches!(parts[0], Predicate::Cmp(Quantity::GaugeShare(_), Op::Lt, Quantity::Const(400))));
        assert!(matches!(&parts[1], Predicate::Not(inner) if matches!(**inner, Predicate::InRange(0))));
        assert!(matches!(doctrine.rules[0].target, Selector::Lowest(Quantity::GaugeShare(_))));
    }
    #[test]
    fn the_bridge_check_ties_every_world_monster_weapon_armor_and_draught_to_one_battle_counterpart() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().and_then(Path::parent).expect("workspace root").to_path_buf();
        let world = crate::compile(&root.join("content")).unwrap();
        let (pack, _) = compile_battle_unlocked(&root.join("content")).unwrap();
        check_bridge(&world, &pack).unwrap();
        let refused = |pack: &BattlePack| check_bridge(&world, pack).unwrap_err().to_string();
        let mut missing = pack.clone();
        missing.species.iter_mut().find(|species| species.mirrors.as_deref() == Some("Dire Wolf")).unwrap().mirrors = None;
        assert!(refused(&missing).contains("monster \"Dire Wolf\" has no battle counterpart"));
        let mut doubled = pack.clone();
        let twin = doubled.equipment.iter().find(|equipment| equipment.mirrors.as_deref() == Some("Anneal Blade")).unwrap().clone();
        doubled.equipment.push(twin);
        assert!(refused(&doubled).contains("weapon \"Anneal Blade\" has 2 battle counterparts"));
        let mut unarmored = pack.clone();
        unarmored.equipment.iter_mut().find(|equipment| equipment.mirrors.as_deref() == Some("Coat of Midnight")).unwrap().mirrors = None;
        assert!(refused(&unarmored).contains("armor \"Coat of Midnight\" has no battle counterpart"));
        let mut stray = pack.clone();
        stray.items.iter_mut().find(|item| item.mirrors.as_deref() == Some("Herbal Draught")).unwrap().mirrors = Some("Elixir of Nothing".into());
        let error = refused(&stray);
        assert!(error.contains("consumable \"Herbal Draught\" has no battle counterpart") && error.contains("mirrors \"Elixir of Nothing\", which the world pack does not define"), "{error}");
        let mut bare = pack.clone();
        bare.bridge = None;
        assert!(refused(&bare).contains("no `bridge` block"));
    }
    #[test]
    fn the_bridge_check_holds_a_weapon_to_the_family_of_its_type() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().and_then(Path::parent).expect("workspace root").to_path_buf();
        let mut world = crate::compile(&root.join("content")).unwrap();
        let (pack, _) = compile_battle_unlocked(&root.join("content")).unwrap();
        check_bridge(&world, &pack).unwrap();
        let spear = world.weapon_types.iter().find(|kind| kind.name == "spear").unwrap().id;
        world.items.iter_mut().find(|item| item.name == "Anneal Blade").unwrap().weapon_type = Some(spear);
        assert!(check_bridge(&world, &pack).unwrap_err().to_string().contains("weapon \"Anneal Blade\" is a spear in the world and of the sword family in a fight"));
    }
    #[test]
    fn the_bridge_check_holds_armor_to_the_same_slot() {
        let mut world=crate::compile(&root().join("content")).unwrap();
        let (pack,_)=compile_battle_unlocked(&root().join("content")).unwrap();
        check_bridge(&world,&pack).unwrap();
        world.items.iter_mut().find(|item|item.name=="Coat of Midnight").unwrap().armor_slot=Some(a2_base::ArmorSlot::Arms);
        assert!(check_bridge(&world,&pack).unwrap_err().to_string().contains("armor \"Coat of Midnight\" occupies arms in the world and torso in a fight"));
    }
    #[test]
    fn the_bridge_check_holds_knacks_fears_and_styles_to_the_battle_packs_names() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().and_then(Path::parent).expect("workspace root").to_path_buf();
        let world = crate::compile(&root.join("content")).unwrap();
        let (pack, _) = compile_battle_unlocked(&root.join("content")).unwrap();
        check_bridge(&world, &pack).unwrap();
        // Shipped: every knack has its node, some fear is of a creature, people fight in more ways than one, and being afraid is a status.
        assert!(world.traits.iter().filter(|def| def.family == a2_content::TraitFamily::Knack).all(|def| matches!(&def.about, a2_content::TraitAbout::Knack(node) if pack.spec_nodes.iter().any(|spec| spec.name == *node))));
        assert!(world.traits.iter().any(|def| matches!(&def.about, a2_content::TraitAbout::Feared(feared) if !feared.creatures.is_empty())));
        assert!(world.styles.len() > 1 && world.fighting.afraid.is_some());
        let refused = |world: &a2_content::Content, pack: &BattlePack| check_bridge(world, pack).unwrap_err().to_string();
        let mut nodeless = pack.clone();
        nodeless.spec_nodes.iter_mut().find(|spec| spec.name == "knack-parry").unwrap().name = "knack-of-parrying".into();
        assert!(refused(&world, &nodeless).contains("knack \"knack-parry\" names the build node `knack-parry`, which the battle pack does not define"));
        let mut shallow = pack.clone();
        shallow.spec_nodes.iter_mut().find(|spec| spec.name == "knack-parry").unwrap().levels = 3;
        assert!(refused(&world, &shallow).contains("its build node `knack-parry` has 3"));
        let mut untagged = world.clone();
        for def in &mut untagged.traits { if let a2_content::TraitAbout::Feared(feared) = &mut def.about && !feared.creatures.is_empty() { feared.creatures = vec!["arachnid".into()]; } }
        assert!(refused(&untagged, &pack).contains("is of creatures tagged `arachnid`, a tag no species of the battle pack carries"));
        let mut styled = world.clone();
        styled.styles[0].fights_as = "berserker".into();
        assert!(refused(&styled, &pack).contains(&format!("fighting-style \"{}\" fights as `berserker`, which is no doctrine of the battle pack", world.styles[0].name)));
        let afraid = world.conditions[world.fighting.afraid.unwrap().index()].name.clone();
        let at = pack.statuses.iter().position(|status| status.mirrors.as_deref() == Some(afraid.as_str())).unwrap();
        let mut flat = pack.clone();
        flat.statuses[at].max_stacks = 1;
        assert!(refused(&world, &flat).contains("is held at up to five levels and battle status"));
        let mut fearless = pack.clone();
        fearless.statuses[at].mirrors = None;
        assert!(refused(&world, &fearless).contains("is what someone afraid takes on and no battle status mirrors it"));
    }
    #[test]
    fn the_bridge_check_ties_a_condition_that_matters_in_a_fight_to_something_a_fight_reads() {
        use a2_content::stats::{FightAttribute, ModifierDef, ModifierKind, Stat};
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().and_then(Path::parent).expect("workspace root").to_path_buf();
        let world = crate::compile(&root.join("content")).unwrap();
        let (pack, _) = compile_battle_unlocked(&root.join("content")).unwrap();
        check_bridge(&world, &pack).unwrap();
        let mirror = |pack: &BattlePack, name: &str| pack.statuses.iter().position(|status| status.mirrors.as_deref() == Some(name)).unwrap_or_else(|| panic!("a status mirrors {name}"));
        // Shipped: the conditions that speak of a fight and touch nothing a fight reads each have their status.
        for name in ["hungry", "grieving", "slept-rough"] {
            let condition = world.conditions.iter().find(|condition| condition.name == name).unwrap();
            assert!(condition.in_a_fight.is_some() && !condition.modifiers.iter().any(|modifier| matches!(modifier.stat, Stat::Fight(_) | Stat::ShakenAt)), "{name}");
            assert!(!pack.statuses[mirror(&pack, name)].modifiers.is_empty(), "{name}");
        }
        let unmirrored = |name: &str| { let mut pack = pack.clone(); let at = mirror(&pack, name); pack.statuses[at].mirrors = None; pack };
        let silent = check_bridge(&world, &unmirrored("hungry")).unwrap_err().to_string();
        assert!(silent.contains("condition \"hungry\" says what it does in a fight and does nothing there"), "{silent}");
        // A modifier on a fight attribute, or on the nerve a retreat is judged by, is something a fight reads.
        for stat in [Stat::Fight(FightAttribute::Endurance), Stat::ShakenAt] {
            let mut felt = world.clone();
            felt.conditions.iter_mut().find(|condition| condition.name == "hungry").unwrap().modifiers.push(ModifierDef { stat, kind: ModifierKind::Flat, amount: -1, per_level: false });
            check_bridge(&felt, &unmirrored("hungry")).unwrap();
        }
        // A condition that says nothing about fights needs nothing.
        let mut quiet = world.clone();
        quiet.conditions.iter_mut().find(|condition| condition.name == "hungry").unwrap().in_a_fight = None;
        check_bridge(&quiet, &unmirrored("hungry")).unwrap();
        let mut nerveless = pack.clone();
        nerveless.attributes.iter_mut().find(|name| *name == "will").unwrap().push_str("power");
        assert!(check_bridge(&world, &nerveless).unwrap_err().to_string().contains("moves will, which is no attribute of the battle pack"));
        let mut doubled = pack.clone();
        let twin = doubled.statuses[mirror(&pack, "grieving")].clone();
        doubled.statuses.push(twin);
        assert!(check_bridge(&world, &doubled).unwrap_err().to_string().contains("condition \"grieving\" has 2 battle counterparts"));
        let mut stray = pack.clone();
        let at = mirror(&pack, "slept-rough");
        stray.statuses[at].mirrors = Some("slept-on-clouds".into());
        let error = check_bridge(&world, &stray).unwrap_err().to_string();
        assert!(error.contains("battle status `slept-rough` mirrors condition \"slept-on-clouds\", which the world pack does not define") && error.contains("condition \"slept-rough\" says what it does in a fight"), "{error}");
    }
}
