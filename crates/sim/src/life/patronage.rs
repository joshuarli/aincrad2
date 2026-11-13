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
//!
//! **Critics.** The world keeps each person's last meal at a counter while it may be reviewed.
//! A reviewer in a town posts a rating of it on the town's notice board (`review`): the stars
//! of that meal, told `counter-reviewed`. A praise or a pan is the keeper's deed, taught to
//! those at the posting and to whoever reads the board, so a house's name travels and diners
//! weigh it.

use a2_base::ids::{EventId, GroupId, ItemKindId, LocationId, PlayerId};
use a2_base::Permille;
use a2_protocol::{CounterVisit, Failure, GuildWork, ReviewPosting};
use serde::{Deserialize, Serialize};
use crate::receipt::Receipt;
use crate::state::{Belief, FactKey, Player, Source};
use crate::World;

/// A person's last meal at a counter: whose, the dish, its grade and the day.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Visit { pub diner: PlayerId, pub keeper: PlayerId, pub kind: ItemKindId, pub grade: u8, pub day: u32 }

/// A review standing on a town's notice board: whose counter, who rated it, the stars, the
/// day it was posted and the event that tells it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Review { pub town: LocationId, pub keeper: PlayerId, pub critic: PlayerId, pub stars: u8, pub day: u32, pub event: EventId }

/// What the world keeps of its houses' critics: each person's last meal at a counter while it
/// may still be reviewed, ascending by diner, one a person; and the reviews standing on the
/// towns' notice boards, ascending by town and then keeper, one a keeper on each board.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Patronage { pub visits: Vec<Visit>, pub reviews: Vec<Review> }
impl Patronage {
    pub(crate) fn backing(&self) -> u64 { crate::memory::vec_backing(&self.visits) + crate::memory::vec_backing(&self.reviews) }
}

impl World {
    /// The guilds that keep a lit soup kitchen where a person stands, ascending.
    pub(crate) fn observe_soup_kitchens(&self, player: &Player) -> Vec<GroupId> {
        let at = player.body.location;
        let mut kept: Vec<GroupId> = self.chartered_groups().filter(|group| group.guild.works.iter().any(|work| work.kind == GuildWork::SoupKitchen && work.lit && self.content.dwellings[work.hall.index()].location == at))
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
        let mut kitchens: Vec<(GroupId, LocationId)> = self.chartered_groups()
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

    /// A dish had at a counter, kept as the diner's last meal there while it may be reviewed.
    pub(crate) fn note_visit(&mut self, diner: PlayerId, keeper: PlayerId, kind: ItemKindId, grade: u8) {
        if self.content.patronage.review_days == 0 { return; }
        let visit = Visit { diner, keeper, kind, grade, day: self.time.day() };
        let visits = &mut self.patronage.visits;
        match visits.binary_search_by_key(&diner, |held| held.diner) { Ok(at) => visits[at] = visit, Err(at) => visits.insert(at, visit) }
    }

    /// The deed a review of `stars` is of its keeper: a praise, a pan, or none for a middling one.
    fn review_deed(&self, stars: u8) -> Option<a2_base::ids::DeedKindId> {
        let rules = &self.content.patronage;
        if stars >= rules.praise_stars { rules.praise_deed } else if stars <= rules.pan_stars { rules.pan_deed } else { None }
    }

    /// `critic`, standing in a town, posts on its notice board a rating of `keeper`'s counter by
    /// the meal they last had at it, which is used up by it: one meal is reviewed once. The
    /// stars are that meal's grade. A town's board keeps one review a keeper, the latest. Refused
    /// outside a town or with a crime mark (the Registry serves neither), and without a meal of
    /// that keeper's in the last `review-days`.
    pub(crate) fn review(&mut self, critic: PlayerId, keeper: PlayerId) -> Result<(), Failure> {
        let rules = self.content.patronage.clone();
        if rules.review_days == 0 { return Err(Failure::NotAllowedHere); }
        let town = self.players[critic.index()].body.location;
        if self.criminal_mark(critic) != a2_protocol::Mark::Clear || self.content.locations[town.index()].kind != a2_content::LocationKind::Town { return Err(Failure::NotAllowedHere); }
        let at = self.patronage.visits.binary_search_by_key(&critic, |held| held.diner).map_err(|_| Failure::InvalidParams)?;
        let visit = self.patronage.visits[at];
        if visit.keeper != keeper || self.time.day() > visit.day + u32::from(rules.review_days) { return Err(Failure::InvalidParams); }
        self.patronage.visits.remove(at);
        let stars = visit.grade.clamp(1, 5);
        let event = self.record(Receipt::CounterReviewed { critic, keeper, stars: i32::from(stars) }, town);
        let review = Review { town, keeper, critic, stars, day: self.time.day(), event };
        let reviews = &mut self.patronage.reviews;
        match reviews.binary_search_by_key(&(town, keeper), |held| (held.town, held.keeper)) { Ok(at) => reviews[at] = review, Err(at) => reviews.insert(at, review) }
        // What the review says of the house is seen by everyone at the board.
        if let Some(deed) = self.review_deed(stars) { self.witness_deed(event, keeper, deed); }
        Ok(())
    }

    /// The day turns: a meal too old to review is forgotten, and a review that has stood its
    /// time on a board comes down.
    pub(crate) fn day_patronage(&mut self) {
        let today = self.time.day();
        let (keep, stands) = (u32::from(self.content.patronage.review_days), u32::from(self.content.patronage.review_stands));
        self.patronage.visits.retain(|visit| today <= visit.day + keep);
        self.patronage.reviews.retain(|review| today < review.day + stands);
    }

    /// A person reads the notice board of the town they stand in: what each praise and pan on it
    /// says of a keeper is learned at the board's confidence, with the board as its source, and
    /// a claim already held as surely is not learned again.
    pub(crate) fn read_reviews(&mut self, person: PlayerId) {
        let Some(kind) = self.content.runtime.fact(a2_content::runtime::FactName::Deed) else { return; };
        let town = self.players[person.index()].body.location;
        let confidence = Permille::new(i32::from(self.content.renown.board_confidence));
        let said: Vec<(PlayerId, a2_base::ids::DeedKindId)> = self.patronage.reviews.iter().filter(|review| review.town == town)
            .filter_map(|review| self.review_deed(review.stars).map(|deed| (review.keeper, deed))).collect();
        for (keeper, deed) in said {
            let key = FactKey { kind, a: keeper.0, b: u32::from(deed.0) };
            if self.knowledge_of(person, &key).is_some_and(|held| held.value >= 1 && held.confidence >= confidence) { continue; }
            self.learn(person, Belief { learned_event: None, origin: None, evidence: Default::default(), key, value: 1, confidence, source: Source::Registry(town), hops: 1, learned: self.time, contested: false });
        }
    }

    /// What a person sees of the Registry of the town they stand in: the week's names when they
    /// have been posted, the guilds, and the reviews on its notice board, whenever there are
    /// names or reviews to see.
    pub(crate) fn observe_registry(&self, location: LocationId) -> Option<a2_protocol::RegistryStatus> {
        let board = self.posted_registry(location);
        let reviews: Vec<ReviewPosting> = self.patronage.reviews.iter().filter(|review| review.town == location)
            .map(|review| ReviewPosting { keeper: review.keeper, critic: review.critic, stars: review.stars, day: review.day }).collect();
        if board.is_none() && reviews.is_empty() { return None; }
        Some(a2_protocol::RegistryStatus { day: board.map_or(0, |board| board.day),
            names: board.map_or_else(Vec::new, |board| board.names.iter().map(|name| a2_protocol::RegistryEntry { person: name.person, deed: name.deed, count: name.count }).collect()),
            guilds: self.guild_registry(location), reviews })
    }
    /// A person's own last meal at a counter, while it may be reviewed.
    pub(crate) fn observe_visit(&self, player: &Player) -> Option<CounterVisit> {
        let at = self.patronage.visits.binary_search_by_key(&player.id, |held| held.diner).ok()?;
        let visit = self.patronage.visits[at];
        Some(CounterVisit { keeper: visit.keeper, kind: visit.kind, grade: visit.grade, day: visit.day })
    }

    /// The kept meals ascend by diner, one a person, of people the world has, at no later day
    /// than today; the reviews ascend by town and keeper, one a keeper on a board, at towns,
    /// with stars of 1 to 5 and an event that tells them.
    pub(crate) fn validate_patronage(&self) -> Result<(), String> {self.validate_patronage_with_len(self.chronicle.len())}
    pub(crate) fn validate_patronage_with_len(&self,chronicle_len:usize)-> Result<(), String> {
        let state = &self.patronage;
        let today = self.time.day();
        if state.visits.windows(2).any(|pair| pair[0].diner >= pair[1].diner) || state.visits.iter().any(|visit| visit.diner.index() >= self.players.len() || visit.keeper.index() >= self.players.len() || visit.day > today || visit.kind.index() >= self.content.items.len()) {
            return Err("a kept counter meal is out of order or names what the world has not".into());
        }
        if state.reviews.windows(2).any(|pair| (pair[0].town, pair[0].keeper) >= (pair[1].town, pair[1].keeper)) || state.reviews.iter().any(|review| review.keeper.index() >= self.players.len() || review.critic.index() >= self.players.len()
            || !(1..=5).contains(&review.stars) || review.day > today || review.event.index() >= chronicle_len || self.content.locations.get(review.town.index()).is_none_or(|place| place.kind != a2_content::LocationKind::Town)) {
            return Err("a review on a notice board is out of order or names what the world has not".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
