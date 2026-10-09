//! A house's dealings beyond the meals it sells.
//!
//! **Wants.** A keeper asks a gatherer for an ingredient no shop sells by an *order*: an
//! exchange agreed before the thing exists, which may await a gathered ingredient (a fish, a
//! find, game, produce) the gatherer does not hold yet, and is met when it settles by that
//! kind at the grade asked or better (`World::order_goods`). Nothing here keeps state of its
//! own for it: the commitment is the want, and it is told `ingredient-brought` when it is
//! brought and paid for.
//!
//! **Charity.** An uneaten cooked serving is lost or given away, never carried. A keeper gives
//! what their counter has left by posting it at no price; whoever orders it free eats it
//! there (`World::order`), and it is told `meal-given`. A guild's soup kitchen lays places at
//! the guild meal for those outside the guild who are in want, from a member's pot at the
//! hall and then the common store, served by a member who is there. Every meal given carries
//! the giver's `fed-the-hungry` deed, which a member's guild shares.
//!
//! **Seasons.** An ingredient follows the garden calendar: out of its seasons a shop asks
//! more for it (`World::shelf_price`) and the countryside does not yield it, so a keeper's
//! cheapest dish, and with it the menu and its price, changes as the year turns; each menu
//! posted is told `menu-posted`. On a cold day (frost weather) a soup kitchen feeds anyone who
//! comes in wanting a meal.

use a2_base::ids::{GroupId, ItemKindId, LocationId, PlayerId};
use a2_protocol::GuildWork;
use crate::receipt::Receipt;
use crate::state::Player;
use crate::World;

impl World {
    /// The guilds that keep a lit soup kitchen where a person stands, ascending.
    pub(crate) fn observe_soup_kitchens(&self, player: &Player) -> Vec<GroupId> {
        let at = player.body.location;
        let mut kept: Vec<GroupId> = self.groups.iter().filter(|group| group.dissolved.is_none() && group.guild.level > 0
            && group.guild.works.iter().any(|work| work.kind == GuildWork::SoupKitchen && work.lit && self.content.dwellings[work.hall.index()].location == at))
            .map(|group| group.id).collect();
        kept.sort_unstable();
        kept
    }

    /// Whether someone outside a guild is to be fed at its soup kitchen at `at`: alive and
    /// there, not refusing food, with no meal in them today or their last worn off, and in want,
    /// or anyone at all on a cold day.
    fn fed_at_kitchen(&self, person: &Player, group: GroupId, at: LocationId) -> bool {
        let fed = self.content.fare.as_ref().map(|fare| fare.fed);
        person.is_alive() && person.body.location == at && !person.group.is_some_and(|member| member.group == group)
            && self.time.day() >= person.nerve.course.unfed_until
            && (!person.larder.ate_today || fed.is_some_and(|fed| !person.conditions.iter().any(|held| held.kind == fed)))
            && (person.wallet < u32::from(self.content.patronage.alms_below) || self.cold_day())
    }
    /// Whether today is cold: its weather is one of the frosts of the garden rules.
    pub fn cold_day(&self) -> bool { self.content.garden.frost.contains(&self.weather) }

    /// What a shop asks for a thing it stocks at `listed` col today: an ingredient out of its
    /// season is dear by the pack's out-of-season share.
    pub(crate) fn shelf_price(&self, item: ItemKindId, listed: u32) -> u32 {
        let dear = u32::from(self.content.patronage.out_of_season);
        if dear == 0 || self.content.in_season(item, self.time.day()) { return listed; }
        u32::try_from(a2_base::fixed::mul_div(i64::from(listed), i64::from(dear), 1000)).expect("a price fits")
    }

    /// The menu a keeper has posted at their counter, told by its first line.
    pub(crate) fn menu_posted(&mut self, keeper: PlayerId) {
        let Some(counter) = self.players[keeper.index()].counter.as_ref() else { return; };
        let (Some(line), at) = (counter.menu.first().copied(), counter.at) else { return; };
        self.record(Receipt::MenuPosted { keeper, dish_kind: line.kind, price: i32::try_from(line.price).unwrap_or(i32::MAX) }, at);
    }

    /// The guild meal at each lit soup kitchen: those outside the guild who are in want and
    /// want a meal are fed there, the poorest first, as many as the kitchen lays places for,
    /// from a member's pot at the hall and then the common store. Somebody of the guild must be
    /// there to serve: with nobody, nothing is laid. Each meal given is told.
    pub(crate) fn soup_kitchens(&mut self) {
        if self.content.fare.is_none() { return; }
        let places = self.content.guilds.works.get(GuildWork::SoupKitchen as usize).map_or(0, |def| usize::try_from(def.effect.max(0)).expect("places fit"));
        let mut kitchens: Vec<(GroupId, LocationId)> = self.groups.iter().filter(|group| group.dissolved.is_none() && group.guild.level > 0)
            .flat_map(|group| group.guild.works.iter().filter(|work| work.kind == GuildWork::SoupKitchen && work.lit).map(move |work| (group.id, work.hall)))
            .map(|(group, hall)| (group, self.content.dwellings[hall.index()].location)).collect();
        kitchens.sort_unstable();
        kitchens.dedup();
        for (group, at) in kitchens {
            let Some(server) = self.groups[group.index()].members.iter().copied().filter(|member| self.players[member.index()].is_alive() && self.players[member.index()].body.location == at).min() else { continue; };
            let mut wanting: Vec<(u32, PlayerId)> = self.players.iter().filter(|person| self.fed_at_kitchen(person, group, at)).map(|person| (person.wallet, person.id)).collect();
            wanting.sort_unstable();
            for (_, diner) in wanting.into_iter().take(places) {
                let served = self.serve_from_hall_pot(diner, group).or_else(|| self.serve_from_store(diner, group, server).map(|dish| (server, dish)));
                let Some((giver, dish)) = served else { break; };
                self.meal_given(giver, diner, dish, true, at);
            }
        }
    }

    /// A meal given for nothing, told, with the giver's deed for it.
    pub(crate) fn meal_given(&mut self, giver: PlayerId, diner: PlayerId, dish: ItemKindId, kitchen: bool, at: LocationId) {
        self.record(Receipt::MealGiven { giver, diner, dish_kind: dish, kitchen: i32::from(kitchen) }, at);
    }
}

#[cfg(test)]
mod tests;
