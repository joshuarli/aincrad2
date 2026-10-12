//! The houses a person eats at. Every serving ordered at a counter is a visit to its keeper,
//! and a diner who comes back often enough is that house's regular: the two come to know each
//! other, and the keeper learns what would taste of home to them. A regular served that dish by
//! their keeper has been served the usual.

use a2_base::ids::{ItemKindId, PlayerId};
use a2_base::Permille;
use a2_content::runtime::{FactName, RelRuleName};
use a2_content::Made;
use crate::receipt::Receipt;
use crate::state::{Belief, FactKey, Source};
use crate::World;

pub use a2_protocol::HouseVisits;

/// The most counters a person keeps count of. Another counter served at takes the place of the
/// least visited they have not left, then the one longest unvisited.
pub const MAX_HOUSES: usize = 4;

impl World {
    /// `diner` has just been served at `keeper`'s counter: one more visit to that house. The
    /// visit that brings it to the pack's count makes them its regular, unless the serving made
    /// them ill. Says whether they were the keeper's regular before this visit.
    pub(crate) fn visit_house(&mut self, diner: PlayerId, keeper: PlayerId, harmed: bool) -> bool {
        let needed = self.content.counters.regular_visits;
        if needed == 0 || diner == keeper { return false; }
        let today = self.time.day();
        let at = self.house_entry(diner, keeper);
        let house = &mut self.players[diner.index()].larder.houses[at];
        let before = house.visits;
        house.visits = house.visits.saturating_add(1);
        house.last_day = today;
        let (left, now) = (house.left, house.visits);
        if !harmed && !left && before < needed && now >= needed { self.became_regular(diner, keeper); }
        !left && before >= needed
    }

    /// Where in `diner`'s houses `keeper`'s counter is counted, made room for if it was not.
    pub(crate) fn house_entry(&mut self, diner: PlayerId, keeper: PlayerId) -> usize {
        let today = self.time.day();
        let houses = &mut self.players[diner.index()].larder.houses;
        if let Ok(at) = houses.binary_search_by_key(&keeper, |house| house.keeper) { return at; }
        if houses.len() >= MAX_HOUSES {
            let forgotten = houses.iter().enumerate().min_by_key(|(_, house)| (house.left, house.visits, house.last_day, house.keeper)).map(|(at, _)| at).expect("a full list has a house in it");
            houses.remove(forgotten);
        }
        let at = houses.binary_search_by_key(&keeper, |house| house.keeper).expect_err("the house was not counted before");
        houses.insert(at, HouseVisits { keeper, visits: 0, last_day: today, left: false });
        at
    }

    /// Whether `diner` is `keeper`'s regular: served there the pack's count of times, and not
    /// gone from it after a meal that made them ill.
    pub fn is_regular(&self, diner: PlayerId, keeper: PlayerId) -> bool {
        let needed = self.content.counters.regular_visits;
        let houses = &self.players[diner.index()].larder.houses;
        needed > 0 && houses.binary_search_by_key(&keeper, |house| house.keeper).is_ok_and(|at| !houses[at].left && houses[at].visits >= needed)
    }

    /// `diner` has become `keeper`'s regular: told, the two warmed toward each other and
    /// remembering it, and the keeper learns what would taste of home to them, where the pack
    /// cooks anything near it.
    fn became_regular(&mut self, diner: PlayerId, keeper: PlayerId) {
        let at = self.players[keeper.index()].body.location;
        let event = self.record(Receipt::BecameRegular { diner, keeper }, at);
        if self.content.runtime.rel_rule(RelRuleName::Regular).is_some() {
            for (from, to) in [(diner, keeper), (keeper, diner)] { self.relation_effect(from, to, RelRuleName::Regular, event, None); }
        }
        let (Some(kind), Some(dish)) = (self.content.runtime.fact(FactName::HomeDish), self.home_dish_of(diner)) else { return; };
        self.learn(keeper, Belief { learned_event: None, origin: None, evidence: Default::default(), key: FactKey { kind, a: diner.0, b: 0 }, value: i32::from(dish.0), confidence: Permille::ONE, source: Source::Observed, hops: 0, learned: self.time, contested: false });
    }

    /// The dish of the pack nearest the food of home on someone's sheet: a cooked dish that is
    /// an attempt at it and that a recipe makes (the lowest, where there are several). None
    /// where the pack cooks nothing like it.
    pub fn home_dish_of(&self, id: PlayerId) -> Option<ItemKindId> {
        let comfort = self.players[id.index()].sheet.comfort_food;
        self.content.dishes.iter().filter(|dish| !dish.genuine && !dish.keeps && dish.home_food == Some(comfort))
            .filter(|dish| self.content.recipes.iter().any(|recipe| recipe.makes == Made::Item(dish.item))).map(|dish| dish.item).min()
    }

    /// The dish `keeper` holds to be the one that would taste of home to `diner`, if they hold one.
    pub(crate) fn known_home_dish(&self, keeper: PlayerId, diner: PlayerId) -> Option<ItemKindId> {
        let kind = self.content.runtime.fact(FactName::HomeDish)?;
        let beliefs = &self.players[keeper.index()].beliefs;
        let at = beliefs.binary_search_by_key(&FactKey { kind, a: diner.0, b: 0 }, |belief| belief.key).ok()?;
        u16::try_from(beliefs[at].value).ok().map(ItemKindId)
    }

    /// `keeper` has just served `diner`, a regular of theirs, `dish`, and it did them no harm:
    /// where it is the dish the keeper learned would taste of home to them, the usual was served.
    pub(crate) fn served_the_usual(&mut self, keeper: PlayerId, diner: PlayerId, dish: ItemKindId) {
        if self.known_home_dish(keeper, diner) != Some(dish) { return; }
        let at = self.players[keeper.index()].body.location;
        self.record(Receipt::UsualServed { keeper, diner, dish_kind: dish }, at);
    }

    /// A person counts at most [`MAX_HOUSES`] counters, ascending by keeper, each of someone in
    /// the world, each visited or left.
    pub(crate) fn validate_houses(&self) -> Result<(), String> {
        for player in &self.players {
            let houses = &player.larder.houses;
            if houses.len() > MAX_HOUSES || houses.windows(2).any(|pair| pair[0].keeper >= pair[1].keeper) { return Err(format!("player {} counts houses out of order or beyond their bound", player.id.0)); }
            if houses.iter().any(|house| house.keeper.index() >= self.players.len() || house.keeper == player.id || house.visits == 0 && !house.left) { return Err(format!("player {} counts a house that is nobody's or never visited", player.id.0)); }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
