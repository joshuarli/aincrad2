//! How much memory a compiled battle pack and a fight's setup hold. A world carries its
//! battle pack and the setups of the fights it keeps, so both count toward the world's
//! memory budget and must be measured, not guessed.

use std::mem::size_of;

use crate::expr::{Predicate, Quantity, Selector};
use crate::pack::*;

/// Heap bytes a value owns beyond its own inline size.
trait Heap {
    fn heap(&self) -> u64;
}

macro_rules! inline_only {
    ($($ty:ty),* $(,)?) => { $(impl Heap for $ty { fn heap(&self) -> u64 { 0 } })* };
}
inline_only!(u8, u16, u32, i8, i16, i32, bool, [u8; 32], crate::ids::ActorId, crate::ids::AbilityInstanceId, crate::ids::SourceGeneration, crate::ids::InjuryInstanceId, crate::ids::DamageOriginId, crate::ids::AbilityId, crate::ids::StatusId, crate::ids::TagId, crate::ids::GaugeId, crate::ids::StatId, crate::ids::ChannelId,
    crate::ids::CapacityId, crate::ids::EquipSlot, crate::ids::EquipmentId, crate::ids::AttributeId, crate::ids::SpecNodeId,
    crate::ids::FamilyId, crate::ids::ItemRef, crate::setup::HeldNode, crate::setup::Equipped, crate::setup::Injury, crate::setup::KnowledgeFact, crate::setup::Order,
    crate::setup::Bond, crate::setup::NerveEntry, crate::setup::ScopedOrder, Modifier, GaugeThreshold, Telegraph, StatTerm, IntentKind, Bias, TriggerKind);

impl Heap for String { fn heap(&self) -> u64 { self.capacity() as u64 } }
impl<T: Heap> Heap for Vec<T> { fn heap(&self) -> u64 { (self.capacity() * size_of::<T>()) as u64 + self.iter().map(Heap::heap).sum::<u64>() } }
impl<T: Heap> Heap for Option<T> { fn heap(&self) -> u64 { self.as_ref().map_or(0, Heap::heap) } }
impl<T: Heap> Heap for Box<T> { fn heap(&self) -> u64 { size_of::<T>() as u64 + (**self).heap() } }
impl<A: Heap, B: Heap> Heap for (A, B) { fn heap(&self) -> u64 { self.0.heap() + self.1.heap() } }
impl<A: Heap, B: Heap, C: Heap> Heap for (A, B, C) { fn heap(&self) -> u64 { self.0.heap() + self.1.heap() + self.2.heap() } }

impl Heap for Quantity {
    fn heap(&self) -> u64 { match self { Quantity::Count(selector) => selector.heap(), Quantity::OfActor(inner) => inner.heap(), _ => 0 } }
}
impl Heap for Selector {
    fn heap(&self) -> u64 { match self { Selector::Lowest(quantity) | Selector::Highest(quantity) => quantity.heap(), _ => 0 } }
}
impl Heap for Predicate {
    fn heap(&self) -> u64 {
        match self {
            Predicate::Cmp(a, _, b) => a.heap() + b.heap(),
            Predicate::Not(inner) => inner.heap(),
            Predicate::And(all) | Predicate::Or(all) => all.heap(),
            _ => 0,
        }
    }
}
impl Heap for Effect {
    fn heap(&self) -> u64 {
        match self {
            Effect::Damage(spec) => spec.on_hit.heap()+spec.on_contact.heap()+spec.on_guard.heap()+spec.on_miss.heap()+spec.local_tags.heap()+spec.local_tissues.heap(),
            Effect::Gauge { amount, .. } => amount.heap(),
            Effect::If { when, then, otherwise } => when.heap() + then.heap() + otherwise.heap(),
            Effect::Repeat { effects, .. } => effects.heap(),
            _ => 0,
        }
    }
}

/// Lists the fields of a definition that own heap memory.
macro_rules! owns {
    ($ty:ty { $($field:ident),* $(,)? }) => { impl Heap for $ty { fn heap(&self) -> u64 { 0 $(+ self.$field.heap())* } } };
}
owns!(StatDef { name, terms, scale_by });
owns!(ChannelDef { name });
owns!(GaugeDef { name, thresholds });
owns!(BodyPlanDef { name, parts, capacity_full });
owns!(PartDef { tissues, name, tags, capacities, slots });
owns!(WoundDef { tissues, impairs, name, channels, part_tags, treat_tags });
owns!(FamilyDef { name, abilities });
owns!(ItemDef { name, mirrors });
owns!(AbilityDef { name, tags, intents, costs, ammo, requires, target_requires, shape, effects, telegraph });
owns!(StatusDef { impairs,name, tags, modifiers, seals, periodic, triggers, bias, treat_tags, mirrors });
owns!(StanceDef { name, modifiers });
owns!(CueDef { name });
owns!(FactDef { name });
owns!(DoctrineDef { name, rules, utility });
owns!(Rule { when, target });
owns!(SpeciesDef { name, attributes, gauges, equipment, abilities, tags, sources, mirrors, loadout, modifiers });
owns!(VariantDef { name, prefix, attribute_scales, gauge_scales });
owns!(SpecNodeDef { name, abilities, modifiers, tunes });
owns!(Tune { when });
owns!(ZoneTagDef { name });
owns!(EnvReactionDef { effects });
owns!(BridgeDef { attributes });
impl Heap for EquipmentDef {
    fn heap(&self) -> u64 {
        self.name.heap() + self.abilities.heap() + self.modifiers.heap() + self.tags.heap() + self.mirrors.heap()
            + match &self.kind { EquipKind::Armor(armor) => armor.covers.heap() + armor.protection.heap()+armor.occludes.heap(), EquipKind::Weapon(_) => 0 }
    }
}

owns!(crate::work::Phase { name });
owns!(crate::work::Profile { name, title, phases, grades, recipes, fish, game });

impl BattlePack {
    /// Bytes of memory the pack occupies: its own size plus everything its tables own,
    /// counting spare capacity. Allocator overhead is outside this bound.
    pub fn memory_bytes(&self) -> u64 {
        size_of::<BattlePack>() as u64 + self.name.heap() + self.sources.heap() + self.rules.read_thresholds.heap() + self.tags.heap() + self.attributes.heap() + self.capacities.heap()
            + self.stats.heap() + self.stat_order.heap() + self.channels.heap() + self.gauges.heap() + self.bodies.heap() + self.wounds.heap() + self.slots.heap() + self.families.heap()
            + self.equipment.heap() + self.items.heap() + self.abilities.heap() + self.statuses.heap() + self.stances.heap() + self.cues.heap() + self.facts.heap() + self.doctrines.heap()
            + self.work.heap() + self.species.heap() + self.variants.heap() + self.spec_nodes.heap() + self.zone_tags.heap() + self.reactions.heap() + self.bridge.heap()
    }
}

owns!(crate::setup::ZoneDef { features, states });
owns!(crate::setup::SideSetup { orders });
owns!(crate::setup::Build { nodes, abilities, proficiency });
owns!(crate::setup::CombatantSetup {origins, orders, attributes, build, equipment, consumables, qualities, injuries, start_shares, start_gauges, start_statuses, knowledge, bonds, nerve });
owns!(crate::setup::NerveSetup { levels });
owns!(crate::setup::NerveLevel { entries });
impl Heap for crate::setup::ScriptStep {
    fn heap(&self) -> u64 {
        use crate::setup::{ScriptAction, ScriptWhen};
        (match &self.when { ScriptWhen::Once(_, predicate) => predicate.heap(), ScriptWhen::At(_) => 0 })
            + match &self.action { ScriptAction::Spawn(combatant) => combatant.heap(), ScriptAction::Effect(_, effect) => effect.heap(), ScriptAction::Remove(_) | ScriptAction::Doctrine(..) => 0 }
    }
}

impl crate::setup::Setup {
    /// Heap bytes the setup owns beyond its own inline size.
    pub fn heap_bytes(&self) -> u64 { self.arena.zones.heap() + self.sides.heap() + self.combatants.heap() + self.script.heap() + self.opening.as_ref().map_or(0,|o|(o.warned.capacity()*size_of::<crate::ids::ActorId>()+o.ground.capacity()*size_of::<crate::tempo::Ground>()) as u64) }
}

impl crate::setup::CombatantSetup {
    pub fn heap_bytes(&self)->u64 {self.heap()}
}
