//! What passes between a house and the people about it besides the meals it sells: the
//! ingredients it asks gatherers to bring, what it gives away, and the seasons the
//! ingredients it cooks with follow.

use a2_base::ids::{DeedKindId, ItemKindId};
use serde::{Deserialize, Serialize};
use crate::{Content, Origin, Season};

/// What a house's dealings beyond its menu run by. A keeper asks a gatherer to bring an
/// ingredient that no shop sells by `want_days` days on, offering `want_markup` permille of
/// what a shop would pay for it at the plain grade. All zero, nobody asks, and no order
/// awaits a gathered ingredient. A soup kitchen feeds those outside its guild who hold less
/// than `alms_below` col; someone hard up holds off buying or cooking a meal in the
/// `alms_wait` minutes before a soup kitchen's meal where one is kept. A shop asks
/// `out_of_season` permille of its price for an ingredient out of its seasons. A meal had at
/// a counter may be reviewed for `review_days` days, and a review stands on a town's notice
/// board for `review_stands` days; one of `praise_stars` or more is the keeper's `praise_deed`,
/// one of `pan_stars` or fewer their `pan_deed`. The curious, at `critic_curiosity` or more,
/// review what they eat.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct PatronageDef { pub want_days: u8, pub want_markup: u16, pub alms_below: u16, pub alms_wait: u16, pub out_of_season: u16,
    pub review_days: u8, pub review_stands: u16, pub praise_stars: u8, pub pan_stars: u8, pub praise_deed: Option<DeedKindId>, pub pan_deed: Option<DeedKindId>, pub critic_curiosity: u16 }

/// The seasons an ingredient is in, ascending; out of them a shop asks more for it and the
/// countryside does not yield it. An ingredient with no row is in season all year.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SeasonalDef { pub item: ItemKindId, pub seasons: Vec<Season> }

impl Content {
    /// Whether an ingredient is gathered rather than bought: a fish, something foraged or
    /// found in the countryside, game, or something grown. Only what is gathered can be asked
    /// of a gatherer before it exists, since only a gatherer can go and get it.
    pub fn gathered(&self, item: ItemKindId) -> bool { self.runtime.gathered(item, self.items.len()).unwrap_or_else(|| self.gathered_by_rows(item)) }
    pub(crate) fn gathered_by_rows(&self, item: ItemKindId) -> bool {
        self.fish.iter().any(|fish| fish.item == item)
            || self.ingredients.iter().any(|raw| raw.item == item && matches!(raw.from, Origin::Forage(_) | Origin::Find(_) | Origin::Game(_) | Origin::Garden))
            || self.countryside.finds.iter().any(|find| find.item == item)
    }
    /// Whether an ingredient is in season on a day of the run, by the garden calendar: one with
    /// no seasons of its own always is, and so is everything in a pack with no calendar.
    pub fn in_season(&self, item: ItemKindId, day: u32) -> bool {
        let Ok(at) = self.in_season.binary_search_by_key(&item, |row| row.item) else { return true; };
        self.season(day).is_none_or(|season| self.in_season[at].seasons.contains(&season))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ingredient_is_in_season_by_the_garden_calendar_and_one_with_no_seasons_always_is() {
        let mut content = Content::empty("seasons");
        let (eggs, salt) = (ItemKindId(0), ItemKindId(1));
        content.in_season.push(SeasonalDef { item: eggs, seasons: vec![Season::Spring, Season::Summer] });
        // With no calendar, nothing is out of season.
        assert!(content.in_season(eggs, 0));
        content.garden.seasons = vec![(104, Season::Spring), (196, Season::Summer), (270, Season::Autumn), (340, Season::Winter)];
        // Day 0 of the year is winter; spring begins on day 104, autumn on 270; the year turns at 365.
        assert_eq!([0, 103, 104, 269, 270, 365 + 110].map(|day| content.in_season(eggs, day)), [false, false, true, true, false, true]);
        assert!(content.in_season(salt, 0) && content.in_season(salt, 300));
    }
}
