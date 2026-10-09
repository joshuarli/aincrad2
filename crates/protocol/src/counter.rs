//! Counters: a restaurant, a street stall or a bar, where a keeper serves whoever walks in
//! from a posted menu, paid on the spot. One definition for food and drink.

use a2_base::ids::{ItemKindId, LocationId, PlayerId};
use serde::{Deserialize, Serialize};

macro_rules! contract {
    ($($item:item)*) => {$(
        #[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
        #[serde(deny_unknown_fields)]
        $item
    )*};
}

contract! {
    /// What kind of counter a keeper stands at. A house is a home with a kitchen and a
    /// shopfront, whose front room is the dining room; a stall is a stand in a town that
    /// serves cheap plain cooked food; a bar is the town's tavern counter, kept by a mixer.
    #[derive(Copy, PartialOrd, Ord)]
    #[serde(rename_all = "kebab-case")]
    pub enum CounterKind { House, Stall, Bar }

    /// One line of a posted menu: a kind of dish or drink and what a serving of it costs.
    #[derive(Copy)]
    pub struct MenuLine { pub kind: ItemKindId, pub price: u32 }

    /// A serving to be had at a counter now: the kind, its grade, how many the keeper has
    /// and the price.
    #[derive(Copy)]
    pub struct CounterServing { pub kind: ItemKindId, pub grade: u8, pub qty: u16, pub price: u32 }

    /// A counter where the person stands whose keeper is serving now, with the servings on
    /// its menu that the keeper has and the places left in the shift.
    pub struct CounterQuote { pub keeper: PlayerId, pub kind: CounterKind, pub servings: Vec<CounterServing>, pub places: u16 }

    /// The counter a person keeps: where, what kind, the posted menu, the places left in the
    /// shift under way (none when they are not keeping it), and what it has served and taken
    /// since it opened.
    pub struct CounterStatus { pub at: LocationId, pub kind: CounterKind, pub menu: Vec<MenuLine>, pub shift: u16, pub served: u32, pub takings: u32 }

    /// A counter the person has been served at: whose, how many servings they have ordered
    /// there, the day of the last, and whether they left it after a meal there made them ill.
    #[derive(Copy)]
    pub struct HouseVisits { pub keeper: PlayerId, pub visits: u16, pub last_day: u32, pub left: bool }
}

impl CounterKind {
    pub const ALL: &'static [Self] = &[Self::House, Self::Stall, Self::Bar];
    pub fn name(self) -> &'static str { match self { Self::House => "house", Self::Stall => "stall", Self::Bar => "bar" } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Act, Action, Failure, Turn};

    #[test]
    fn counter_acts_and_quotes_are_kebab_case_on_the_wire() {
        let menu = vec![MenuLine { kind: ItemKindId(4), price: 6 }];
        for (act, value) in [
            (Act::OpenCounter { kind: CounterKind::Stall, menu: menu.clone() }, serde_json::json!({"open-counter":{"kind":"stall","menu":[{"kind":4,"price":6}]}})),
            (Act::PostMenu { menu: menu.clone() }, serde_json::json!({"post-menu":{"menu":[{"kind":4,"price":6}]}})),
            (Act::CloseCounter, serde_json::json!("close-counter")),
            (Act::Order { keeper: PlayerId(3), kind: ItemKindId(4), grade: 2 }, serde_json::json!({"order":{"keeper":3,"kind":4,"grade":2}})),
        ] { assert_eq!(serde_json::to_value(&act).unwrap(), value); assert_eq!(serde_json::from_value::<Act>(value).unwrap(), act); }
        let action = Action::KeepCounter { hours: 2 };
        assert_eq!(serde_json::to_value(&action).unwrap(), serde_json::json!({"keep-counter":{"hours":2}}));
        assert_eq!(serde_json::to_value(Failure::HarmfulFood).unwrap(), serde_json::json!("harmful-food"));
        for &kind in CounterKind::ALL { assert_eq!(serde_json::to_value(kind).unwrap(), serde_json::json!(kind.name())); }
        let quote = CounterQuote { keeper: PlayerId(3), kind: CounterKind::Bar, servings: vec![CounterServing { kind: ItemKindId(9), grade: 3, qty: 2, price: 5 }], places: 4 };
        assert_eq!(serde_json::to_value(&quote).unwrap(), serde_json::json!({"keeper":3,"kind":"bar","servings":[{"kind":9,"grade":3,"qty":2,"price":5}],"places":4}));
        assert!(serde_json::from_value::<Act>(serde_json::json!({"order":{"keeper":3,"kind":4}})).is_err(), "a serving is ordered by its grade");
    }

    #[test]
    fn the_houses_a_person_eats_at_and_the_dish_they_are_known_by_are_in_their_larder() {
        let value: serde_json::Value = serde_json::from_str(include_str!("../../../tests/conformance/larder.json")).unwrap();
        let larder: crate::LarderStatus = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(larder.signature, Some(ItemKindId(12)));
        assert_eq!(larder.houses, [HouseVisits { keeper: PlayerId(5), visits: 3, last_day: 14, left: false }, HouseVisits { keeper: PlayerId(9), visits: 1, last_day: 15, left: true }]);
        assert_eq!(serde_json::to_value(&larder).unwrap(), value);
        // A larder from before either is read with neither.
        let older: crate::LarderStatus = serde_json::from_value(serde_json::json!({"pantry": [], "last_meals": [], "drunk_today": 0})).unwrap();
        assert_eq!((older.signature, older.houses.len()), (None, 0));
        assert!(serde_json::from_value::<HouseVisits>(serde_json::json!({"keeper": 5, "visits": 3, "last_day": 14, "left": false, "usual": 4})).is_err(), "nothing more is said of a house than this");
    }

    #[test]
    fn the_shared_counter_fixture_roundtrips() {
        let value: serde_json::Value = serde_json::from_str(include_str!("../../../tests/conformance/counter.json")).unwrap();
        let turn: Turn = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(turn).unwrap(), value);
    }
}
