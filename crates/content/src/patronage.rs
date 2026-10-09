//! What passes between a house and the people about it besides the meals it sells: the
//! ingredients it asks gatherers to bring.

use a2_base::ids::ItemKindId;
use serde::{Deserialize, Serialize};
use crate::{Content, Origin};

/// What a house's dealings beyond its menu run by. A keeper asks a gatherer to bring an
/// ingredient that no shop sells by `want_days` days on, offering `want_markup` permille of
/// what a shop would pay for it at the plain grade. All zero, nobody asks, and no order
/// awaits a gathered ingredient. A soup kitchen feeds those outside its guild who hold less
/// than `alms_below` col; someone hard up holds off buying or cooking a meal in the
/// `alms_wait` minutes before a soup kitchen's meal where one is kept.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct PatronageDef { pub want_days: u8, pub want_markup: u16, pub alms_below: u16, pub alms_wait: u16 }

impl Content {
    /// Whether an ingredient is gathered rather than bought: a fish, something foraged or
    /// found in the countryside, game, or something grown. Only what is gathered can be asked
    /// of a gatherer before it exists, since only a gatherer can go and get it.
    pub fn gathered(&self, item: ItemKindId) -> bool {
        self.fish.iter().any(|fish| fish.item == item)
            || self.ingredients.iter().any(|raw| raw.item == item && matches!(raw.from, Origin::Forage(_) | Origin::Find(_) | Origin::Game(_) | Origin::Garden))
            || self.countryside.finds.iter().any(|find| find.item == item)
    }
}
