//! The apothecary's shelf, the pack and the belt: what a remedy or a field tool is, how
//! much a person carries, and how they choose what to take somewhere.

use a2_base::ids::{ConditionId, HabitId, ItemKindId};
use serde::{Deserialize, Serialize};
use crate::{Content, ItemKind};

spelled!(
    /// What a thing on the shelf is for. Things of one kind are the same thing in a fight,
    /// however good each is; a belt holds one place of a kind.
    RemedyKind { QuickDraught => "quick-draught", SlowDraught => "slow-draught", Bandage => "bandage", Antidote => "antidote", Tonic => "tonic", NerveDraught => "nerve-draught",
        Salve => "salve", Poultice => "poultice", SleepingDraught => "sleeping-draught",
        SmokePot => "smoke-pot", Net => "net", FireFlask => "fire-flask", VenomPhial => "venom-phial",
        Arrow => "arrow", SlingStone => "sling-stone",
        // A kit of dressings: in a fight it binds as a bandage does, and outside one it is what a wound is dressed with.
        Medkit => "medkit" }
);
/// How many kinds of thing the shelf has: the length of every count kept by kind.
pub const REMEDY_KINDS: usize = RemedyKind::ALL.len();
/// The most places any belt has: a bound on what one person keeps of it.
pub const MAX_BELT: usize = 6;
impl RemedyKind {
    pub const fn index(self) -> usize { self as usize }
    /// A field tool: made, carried and used as a remedy is, and nobody heals with it.
    pub const fn tool(self) -> bool { matches!(self, RemedyKind::SmokePot | RemedyKind::Net | RemedyKind::FireFlask | RemedyKind::VenomPhial) }
    /// Whether it is used in a fight at all. What is not is only ever a condition taken
    /// on outside one, and has no place on a belt.
    pub const fn fought_with(self) -> bool { !matches!(self, RemedyKind::Salve | RemedyKind::Poultice | RemedyKind::SleepingDraught) }
    /// Whether drinking it leaves the body busy with it: the draughts that give strength back.
    pub const fn sickens(self) -> bool { matches!(self, RemedyKind::QuickDraught) }
}

/// One thing on the shelf, by its item.
///
/// `potency` is the share of what a plain thing of its kind does that a plain one of
/// this does, permille: the named remedies that ask for a key are more of the same.
/// Outside a fight, using one gives back `heals` hit points and takes `eases` off what
/// is on the nerves, each scaled by how good this one is, and puts `condition` on at its
/// grade. A poultice also does for one wound nobody has set what a healer would.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct RemedyDef { pub item: ItemKindId, pub kind: RemedyKind, pub potency: u16, pub heals: u16, pub eases: u16, pub condition: Option<ConditionId> }

/// The numbers the shelf, the pack and the belt run on. All zero in a pack that has none
/// of them, where nobody's load is bounded.
///
/// A pack has `pack_places` places for everything carried and not worn, and
/// `pack_per_carry` more or fewer for each point of carry; a place holds what a place of
/// a home's store holds. The belt is `belt_places` of them, one kind of thing to a
/// place. A quick draught leaves `draught_sick` on whoever drank it, and while that
/// lasts another gives `sick_share` permille of its good. A sleeping draught feeds
/// `sleep_habit`. Each grade a remedy was made above or below plain is worth
/// `per_grade` permille of what a plain one does, in a fight and out of one.
///
/// Packing: for a place believed no more dangerous than the person is strong, they hang
/// `kit_places` things on the belt and `kit_units` of each, and one place and
/// `units_per_danger` of each more for every level the place is believed to be above
/// them, as far as the belt goes; somewhere more than `far_minutes` of road away, one
/// more of each, and going alone one more thing. Setting out, they want `loot_room`
/// places free for what they bring back. `spend_share` is the permille of what they have to
/// spare that may go on the shelf before one trip. `carries` is what someone of no
/// particular fighting style reaches for, in order; `against_venom` goes before the
/// rest for a place said to hold something that poisons. Outside a fight a draught is
/// drunk below `drink_below` permille of health. Someone who makes remedies keeps
/// `shelf_stock` of each they can make. `saved_below` is the permille of health below
/// which a remedy that worked is told as having saved its user.
///
/// First aid: someone with the skill slotted fights with the build node `aid_node` of
/// the battle pack, at one level and one more for every `aid_step` permille of
/// proficiency. Out of a fight, each level makes a remedy they put on someone do
/// `aid_care` permille more, a wound they set mend `aid_mends` permille sooner and the
/// setting of it take `aid_speed` permille less time. Each treatment teaches `aid_gain`.
/// Someone who goes out in company and stands at `aid_devotion` levels or more toward
/// loyalty's far end gives a free slot to it, as someone with the aptitude does; at 0
/// nobody does for that reason.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct ApothecaryDef {
    pub pack_places: u16, pub pack_per_carry: u16, pub belt_places: u8,
    pub draught_sick: Option<ConditionId>, pub sick_share: u16, pub sleep_habit: Option<HabitId>, pub per_grade: u16,
    pub kit_places: u8, pub kit_units: u8, pub units_per_danger: u8, pub far_minutes: u16, pub loot_room: u8, pub spend_share: u16,
    pub carries: Vec<RemedyKind>, pub against_venom: Vec<RemedyKind>,
    pub drink_below: u16, pub shelf_stock: u16, pub saved_below: u16,
    pub aid_node: Option<String>, pub aid_step: u16, pub aid_care: u16, pub aid_mends: u16, pub aid_speed: u16, pub aid_gain: u16, pub aid_devotion: u8,
}

impl Content {
    #[inline]
    pub fn remedy(&self, item: ItemKindId) -> Option<&RemedyDef> { self.remedies.iter().find(|def| def.item == item) }
    /// What kind of thing on the shelf an item is, if it is one.
    #[inline]
    pub fn remedy_kind(&self, item: ItemKindId) -> Option<RemedyKind> { self.remedy(item).map(|def| def.kind) }
    /// How many of an item go to one place of a pack or a store: a remedy or a field tool
    /// by the shelf's measure, anything else that is counted by the stack's.
    pub fn per_place(&self, item: ItemKindId) -> u16 {
        let places = &self.household.places;
        if self.items.get(item.index()).is_some_and(|def| def.kind == ItemKind::Consumable) && places.remedy > 0 { u16::from(places.remedy) } else { places.stack }
    }
    /// The places `qty` of an item take; none where the pack says nothing of places.
    pub fn item_places(&self, item: ItemKindId, qty: u32) -> u32 {
        if let Some(rule)=self.small_rule(item).filter(|rule|rule.kind==crate::SmallRuleKind::FillsMore) {return qty.checked_mul(u32::from(rule.amount)).expect("food places fit");}
        match u32::from(self.per_place(item)) {0=>0,per=>qty.div_ceil(per)}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ItemKindDef, ItemRarity, PlacesDef};

    #[test]
    fn every_kind_has_one_spelling_and_knows_what_it_is_for() {
        for &kind in RemedyKind::ALL { assert_eq!(RemedyKind::parse(kind.name()), Some(kind)); assert_eq!(RemedyKind::ALL[kind.index()], kind); }
        assert_eq!(RemedyKind::parse("elixir"), None);
        assert_eq!(RemedyKind::ALL.iter().filter(|kind| kind.tool()).count(), 4);
        assert_eq!(RemedyKind::ALL.iter().filter(|kind| !kind.fought_with()).map(|kind| kind.name()).collect::<Vec<_>>(), ["salve", "poultice", "sleeping-draught"]);
        assert!(RemedyKind::ALL.iter().all(|kind| !kind.tool() || kind.fought_with()), "every field tool is for a fight");
        assert!(RemedyKind::QuickDraught.sickens() && !RemedyKind::SlowDraught.sickens());
    }

    #[test]
    fn a_remedy_takes_a_place_by_the_shelfs_measure_and_anything_else_by_the_stacks() {
        let mut content = Content::empty("places");
        for (id, kind) in [(0, ItemKind::Consumable), (1, ItemKind::Food)] {
            content.items.push(ItemKindDef { id: ItemKindId(id), name: format!("item-{id}"), kind, rarity: ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 0, sell_price: 0, weapon_type: None , armor_slot:if kind==crate::ItemKind::Armor {Some(a2_base::ArmorSlot::Torso)}else{None}});
        }
        assert_eq!((content.item_places(ItemKindId(0), 7), content.item_places(ItemKindId(1), 7)), (0, 0), "a pack with no measure counts no places");
        content.household.places = PlacesDef { stack: 10, stock: 20, parts: 5, remedy: 3 };
        assert_eq!([0, 1, 3, 4, 7].map(|qty| content.item_places(ItemKindId(0), qty)), [0, 1, 1, 2, 3]);
        assert_eq!([0, 1, 10, 11].map(|qty| content.item_places(ItemKindId(1), qty)), [0, 1, 1, 2]);
        content.household.places.remedy = 0;
        assert_eq!(content.item_places(ItemKindId(0), 7), 1, "with no measure of its own a remedy stacks as anything does");
    }
}
