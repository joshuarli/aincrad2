//! What a meal served to another leaves behind. An order at a counter, a meal at a host's
//! table and a hall's pot all end here once the diner has eaten: the dish is praised to
//! whoever served it, a cook's dish praised by enough diners comes to be called by the cook's
//! name, and those who eat it from the cook remember it and speak of it.

use a2_base::ids::{ItemKindId, PlayerId};
use a2_base::Permille;
use a2_content::runtime::FactName;
use serde::{Deserialize, Serialize};
use crate::receipt::Receipt;
use crate::state::{Belief, FactKey, Source};
use crate::World;

/// How often a dish a person served others has been praised: eaten by someone else at a good
/// enough grade, and doing them no harm.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Praise { pub dish: ItemKindId, pub count: u16 }

/// The most dishes a cook's praise is kept for. Another dish praised takes the place of the
/// least praised that is not the one their name is on.
pub const MAX_PRAISED: usize = 4;

impl World {
    /// How many times a look-alike double someone ate has made them ill. Compared before and after
    /// a meal served them, it says whether the dish was one; whether the serving handed over was a
    /// bad one is known from its mark.
    pub(crate) fn doubles_suffered(&self, id: PlayerId) -> u32 {
        self.players[id.index()].larder.countryside.tally.harmed
    }

    /// A meal `server` served `diner` (ordered at their counter, eaten at their table, or from
    /// their pot at a hall) has just been eaten at `grade`; `harmed` says it made the diner ill.
    /// A dish of the server's that did the diner good is praised, the dish praised enough is
    /// called by the cook's name, and a diner served the named dish by its cook remembers whose
    /// it is. Nothing is praised of what harmed, of food that keeps, or of one's own cooking.
    pub(crate) fn served_meal_eaten(&mut self, server: PlayerId, diner: PlayerId, dish: ItemKindId, grade: u8, harmed: bool) {
        if server == diner || !self.content.cooked_dish(dish) { return; }
        if harmed { self.bad_meal(server, diner, dish); return; }
        let (needed, least) = (self.content.counters.signature_praise, self.content.counters.signature_grade);
        if needed == 0 || grade < least { return; }
        self.praise(server, dish, needed);
        if self.players[server.index()].larder.signature == Some(dish) { self.signature_meal(server, diner, dish); }
    }

    /// A meal `server` served `diner` made them ill: told, with the deed both now hold of the
    /// server, the diner's tie to the server soured and remembering it, and the diner gone from
    /// the server's house for good. Nobody meant it: whoever knew a dish harmed could not have
    /// served it.
    fn bad_meal(&mut self, server: PlayerId, diner: PlayerId, dish: ItemKindId) {
        let at = self.players[diner.index()].body.location;
        let event = self.record(Receipt::BadMeal { server, diner, dish_kind: dish }, at);
        self.relation_effect(diner, server, a2_content::runtime::RelRuleName::BadMeal, event, None);
        let house = self.house_entry(diner, server);
        self.players[diner.index()].larder.houses[house].left = true;
    }

    /// One more praise of `dish` to `cook`. The dish praised `needed` times, and more than the
    /// one their name is on now, is the one their name is on from now: told once.
    fn praise(&mut self, cook: PlayerId, dish: ItemKindId, needed: u16) {
        let larder = &mut self.players[cook.index()].larder;
        let count = match larder.praise.binary_search_by_key(&dish, |praised| praised.dish) {
            Ok(at) => { larder.praise[at].count = larder.praise[at].count.saturating_add(1); larder.praise[at].count }
            Err(_) => {
                if larder.praise.len() >= MAX_PRAISED {
                    let named = larder.signature;
                    let Some(least) = larder.praise.iter().enumerate().filter(|(_, praised)| Some(praised.dish) != named).min_by_key(|(_, praised)| (praised.count, praised.dish)).map(|(at, _)| at) else { return; };
                    larder.praise.remove(least);
                }
                let at = larder.praise.binary_search_by_key(&dish, |praised| praised.dish).expect_err("the dish was not praised before");
                larder.praise.insert(at, Praise { dish, count: 1 });
                1
            }
        };
        let named = larder.signature.and_then(|named| larder.praise.iter().find(|praised| praised.dish == named)).map_or(0, |praised| praised.count);
        if count < needed || larder.signature == Some(dish) || count <= named { return; }
        larder.signature = Some(dish);
        let at = self.players[cook.index()].body.location;
        self.record(Receipt::SignatureDish { cook, dish_kind: dish }, at);
    }

    /// `cook` served `diner` the dish their name is on, and it was eaten: told with its deed,
    /// and the diner knows from now on whose dish it is, and can say so.
    fn signature_meal(&mut self, cook: PlayerId, diner: PlayerId, dish: ItemKindId) {
        let at = self.players[diner.index()].body.location;
        self.record(Receipt::SignatureMeal { cook, diner, dish_kind: dish }, at);
        let Some(kind) = self.content.runtime.fact(FactName::SignatureDish) else { return; };
        self.learn(diner, Belief { learned_event: None, origin: None, evidence: Default::default(), key: FactKey { kind, a: cook.0, b: 0 }, value: i32::from(dish.0), confidence: Permille::ONE, source: Source::Observed, hops: 0, learned: self.time, contested: false });
    }

    /// Praise is kept for at most [`MAX_PRAISED`] cooked dishes, ascending, each praised at
    /// least once; the dish a cook's name is on is one of them, praised at least as often as
    /// the pack asks.
    pub(crate) fn validate_served(&self) -> Result<(), String> {
        let needed = self.content.counters.signature_praise;
        for player in &self.players {
            let larder = &player.larder;
            let broken = |what: &str| Err(format!("player {} {what}", player.id.0));
            if larder.praise.len() > MAX_PRAISED || larder.praise.windows(2).any(|pair| pair[0].dish >= pair[1].dish) { return broken("keeps praise out of order or beyond its bound"); }
            if larder.praise.iter().any(|praised| praised.count == 0 || praised.dish.index() >= self.content.items.len() || !self.content.cooked_dish(praised.dish)) { return broken("has praise of what is no cooked dish"); }
            if let Some(named) = larder.signature && !larder.praise.iter().any(|praised| praised.dish == named && praised.count >= needed) { return broken("has a name on a dish not praised enough"); }
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests;
