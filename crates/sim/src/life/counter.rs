//! Counters: a house, a street stall or a bar, where a keeper serves whoever walks in from a
//! posted menu, paid on the spot. One serving operation for food and drink, for every kind of
//! counter and every kind of controller.
//!
//! A counter is a standing arrangement of its keeper's, at one place. It serves only while the
//! keeper keeps it (the `keep-counter` episode, whose hours are the labour that buys its
//! places), and only what the keeper holds: dishes they cooked, which the carry rule binds to
//! their own sitting at the place, and drinks. A serving ordered is paid for, handed across
//! and eaten or drunk in the one act, so nothing ordered is ever held, refunded or carried.
//! When the keeper leaves, sleeps or the day turns, the cooked stock is lost with their
//! sitting; when they travel away, die, lose the house or cannot pay a stall's day, the
//! counter closes.

use a2_base::fixed::ceil_div;
use a2_base::ids::{ItemKindId, LocationId, PlayerId};
use a2_content::runtime::SkillName;
use a2_content::{DwellingFeature, ItemKind, LocationKind};
use a2_protocol::{Action, CounterKind, CounterQuote, CounterServing, CounterStatus, Failure, FactRef, MenuLine, RumourLine};
use serde::{Deserialize, Serialize};
use crate::receipt::Receipt;
use crate::state::{FactKey, Player};
use crate::World;

/// What a counter has served, and taken in col, since it opened.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct CounterTally { pub served: u32, pub takings: u32 }

/// The counter a person keeps, at `at`. `menu` ascends by kind with no kind twice. `shift` is
/// the places left in the shift under way; it serves only while the keeper keeps the counter.
/// `rumours` are what a bar sells over its counter besides drink, ascending by fact with no
/// fact twice, at most the pack's lines; every other counter has none.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Counter { pub at: LocationId, pub kind: CounterKind, pub menu: Vec<MenuLine>, pub shift: u16, pub opened: u32, pub tally: CounterTally, pub rumours: Vec<RumourLine> }
impl Counter {
    pub(crate) fn backing(&self) -> u64 { crate::memory::vec_backing(&self.menu) + crate::memory::vec_backing(&self.rumours) }
}

/// Why a counter closed, as the value its chronicle entry carries.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Closed { Keeper = 0, Left = 1, Died = 2, LostHome = 3, Unpaid = 4 }

impl World {
    /// Whether the pack has counters at all.
    fn counters_on(&self) -> bool { self.content.counters.diners_per_hour > 0 && self.content.fare.is_some() }
    /// Whether a dwelling has what a house needs: a kitchen to cook in and a shopfront whose
    /// front room is the dining room.
    pub fn house_premises(&self, dwelling: a2_base::ids::DwellingId) -> bool {
        let features = &self.content.dwellings[dwelling.index()].features;
        features.contains(&DwellingFeature::Kitchen) && features.contains(&DwellingFeature::Shopfront)
    }
    /// Whether `id` keeps a house in the home they live in where they stand.
    pub(crate) fn keeps_house_here(&self, id: PlayerId) -> bool {
        let player = &self.players[id.index()];
        player.counter.as_ref().is_some_and(|counter| counter.kind == CounterKind::House && counter.at == player.body.location)
    }
    /// Whether a keeper is serving at their counter now: alive, standing at it, keeping it,
    /// and with a place left in the shift.
    pub fn serving_now(&self, keeper: PlayerId) -> bool {
        let player = &self.players[keeper.index()];
        player.is_alive() && player.counter.as_ref().is_some_and(|counter| counter.at == player.body.location && counter.shift > 0)
            && matches!(player.activity.as_ref().map(|activity| &activity.action), Some(Action::KeepCounter { .. }))
    }
    /// The places a shift of `minutes` gives: the pack's diners an hour, for every hour or part of one.
    fn shift_places(&self, minutes: u32) -> u16 {
        u16::try_from(ceil_div(i64::from(minutes) * i64::from(self.content.counters.diners_per_hour), 60)).unwrap_or(u16::MAX)
    }

    /// Checks a menu for a counter of `kind` kept by `id`, and gives it back ascending by kind.
    /// Dishes are cooked meals and are served at a house or a stall; drinks at a bar, or at a
    /// house whose keeper mixes. A stall's dishes are cheap. Nothing the keeper knows to harm
    /// goes on a menu.
    fn checked_menu(&self, id: PlayerId, kind: CounterKind, menu: &[MenuLine]) -> Result<Vec<MenuLine>, Failure> {
        let rules = &self.content.counters;
        if menu.is_empty() || menu.len() > usize::from(rules.menu_lines) { return Err(Failure::InvalidParams); }
        let mut sorted = menu.to_vec();
        sorted.sort_by_key(|line| line.kind);
        if sorted.windows(2).any(|pair| pair[0].kind == pair[1].kind) { return Err(Failure::InvalidParams); }
        let mixes = self.has_skill(id, SkillName::Mixing);
        for line in &sorted {
            let item = self.content.items.get(line.kind.index()).ok_or(Failure::InvalidParams)?;
            let allowed = match item.kind {
                ItemKind::Food => self.content.cooked_dish(line.kind) && kind != CounterKind::Bar && (kind != CounterKind::Stall || line.price <= u32::from(rules.stall_price)),
                ItemKind::Drink => kind == CounterKind::Bar || kind == CounterKind::House && mixes,
                _ => false,
            };
            if !allowed { return Err(Failure::InvalidParams); }
            self.refuse_harmful_food(id, line.kind)?;
        }
        Ok(sorted)
    }

    /// Opens a counter of `kind` where the actor stands, in place of any they kept: a house in
    /// their own home with a kitchen and a shopfront, a stall in a town for the day's pitch, or
    /// a town's bar for someone who mixes.
    pub(crate) fn open_counter(&mut self, id: PlayerId, kind: CounterKind, menu: &[MenuLine]) -> Result<(), Failure> {
        if !self.counters_on() { return Err(Failure::NotAllowedHere); }
        let at = self.players[id.index()].body.location;
        let place = &self.content.locations[at.index()];
        if !place.safe || !matches!(place.kind, LocationKind::Town | LocationKind::Village) || !self.content.seat_at(at) { return Err(Failure::NotAllowedHere); }
        match kind {
            CounterKind::House => {
                let home = self.players[id.index()].home.dwelling.filter(|dwelling| self.content.dwellings[dwelling.index()].location == at);
                if !home.is_some_and(|dwelling| self.house_premises(dwelling)) { return Err(Failure::NotAllowedHere); }
            }
            CounterKind::Stall => if self.content.town(at).is_none() { return Err(Failure::NotAllowedHere); },
            CounterKind::Bar => {
                if self.content.town(at).is_none() { return Err(Failure::NotAllowedHere); }
                if !self.has_skill(id, SkillName::Mixing) { return Err(Failure::MissingSkill); }
            }
        }
        let menu = self.checked_menu(id, kind, menu)?;
        if self.players[id.index()].counter.as_ref().is_some_and(|counter| counter.at == at && counter.kind == kind) { return Err(Failure::InvalidParams); }
        let fee = if kind == CounterKind::Stall { u32::from(self.content.counters.stall_fee) } else { 0 };
        if self.players[id.index()].wallet < fee { return Err(Failure::InsufficientCol); }
        self.close_counter(id, Closed::Keeper);
        self.pay_sink(id, fee, crate::ledger::MoneySink::Service).expect("the pitch was checked");
        self.tuning_pitch(id, fee);
        self.players[id.index()].counter = Some(Counter { at, kind, menu, shift: 0, opened: self.time.day(), tally: CounterTally::default(), rumours: Vec::new() });
        self.kept_counter(id, true);
        self.record(Receipt::CounterOpened { keeper: id, counter: kind as i32 }, at);
        self.menu_posted(id);
        Ok(())
    }
    /// Posts a new menu at the counter the actor keeps, where they stand.
    pub(crate) fn post_menu(&mut self, id: PlayerId, menu: &[MenuLine]) -> Result<(), Failure> {
        let Some(counter) = self.players[id.index()].counter.as_ref() else { return Err(Failure::InvalidParams); };
        if counter.at != self.players[id.index()].body.location { return Err(Failure::NotAtLocation); }
        let menu = self.checked_menu(id, counter.kind, menu)?;
        let changed = counter.menu != menu;
        self.players[id.index()].counter.as_mut().expect("checked above").menu = menu;
        if changed { self.menu_posted(id); }
        Ok(())
    }
    /// The actor closes the counter they keep.
    pub(crate) fn close_own_counter(&mut self, id: PlayerId) -> Result<(), Failure> {
        if self.players[id.index()].counter.is_none() { return Err(Failure::InvalidParams); }
        self.close_counter(id, Closed::Keeper);
        Ok(())
    }
    /// Closes whatever counter someone keeps, for `reason`, and tells it. A counter's stock is
    /// its keeper's own and goes nowhere: what is cooked is lost with their sitting by its own rule.
    pub(crate) fn close_counter(&mut self, id: PlayerId, reason: Closed) {
        let Some(counter) = self.players[id.index()].counter.take() else { return; };
        self.kept_counter(id, false);
        self.record(Receipt::CounterClosed { keeper: id, reason: reason as i32 }, counter.at);
    }

    /// Checks that `id` can keep their counter where they stand for `hours`, and says for how many minutes.
    pub(crate) fn start_keep_counter(&self, id: PlayerId, hours: u8) -> Result<u32, Failure> {
        let player = &self.players[id.index()];
        let Some(counter) = player.counter.as_ref() else { return Err(Failure::InvalidParams); };
        if counter.at != player.body.location { return Err(Failure::NotAtLocation); }
        if hours == 0 || hours > 6 { return Err(Failure::InvalidParams); }
        Ok(u32::from(hours) * 60)
    }
    /// A shift begins as the keeper's episode does: its places are the labour of its minutes.
    /// Any other episode leaves no shift under way.
    pub(crate) fn begin_shift(&mut self, id: PlayerId, action: &Action, minutes: u32) {
        let places = if matches!(action, Action::KeepCounter { .. }) { self.shift_places(minutes) } else { 0 };
        if let Some(counter) = self.players[id.index()].counter.as_mut() { counter.shift = places; }
    }
    /// The shift is over: told with how many it served.
    pub(crate) fn end_shift(&mut self, id: PlayerId, minutes: u32) {
        let places = self.shift_places(minutes);
        let Some(counter) = self.players[id.index()].counter.as_mut() else { return; };
        let served = places.saturating_sub(std::mem::take(&mut counter.shift));
        let at = counter.at;
        self.record(Receipt::CounterShift { keeper: id, served: i32::from(served) }, at);
    }

    /// Whether `diner` could eat or drink a serving of `kind` now: what `consume` would refuse,
    /// checked before anything changes hands.
    fn eat_refusal(&self, diner: PlayerId, kind: ItemKindId) -> Result<(), Failure> {
        let fare = self.content.fare.as_ref().ok_or(Failure::NotAllowedHere)?;
        self.refuse_harm_to_company(diner, kind)?;
        let player = &self.players[diner.index()];
        match self.content.items[kind.index()].kind {
            ItemKind::Food => if self.time.day() < player.nerve.course.unfed_until || !self.content.dishes.iter().any(|dish| dish.item == kind) { return Err(Failure::NotAllowedHere); },
            ItemKind::Drink => {
                let drink = self.content.drinks.iter().find(|drink| drink.item == kind).ok_or(Failure::InvalidParams)?;
                if drink.strength > 0 && player.sheet.age < fare.drinking_age { return Err(Failure::NotAllowedHere); }
            }
            _ => return Err(Failure::InvalidParams),
        }
        Ok(())
    }

    /// Whether a counter of `kind` kept by `keeper` pours drink: a bar does, and a house does
    /// where its keeper mixes.
    fn pours(&self, keeper: PlayerId, kind: CounterKind) -> bool { kind == CounterKind::Bar || kind == CounterKind::House && self.has_skill(keeper, SkillName::Mixing) }
    /// The places of a shift a drink mixed to order by `recipe` takes: its minutes of the
    /// keeper's hour, at the pack's diners an hour, and never less than one.
    fn mix_places(&self, recipe: a2_base::ids::RecipeId) -> u16 {
        let minutes = self.content.recipes[recipe.index()].minutes;
        u16::try_from(ceil_div(i64::from(minutes) * i64::from(self.content.counters.diners_per_hour), 60).max(1)).unwrap_or(u16::MAX)
    }

    /// `diner` buys a serving of `kind` at `grade` at the counter `keeper` is keeping where the
    /// diner stands, pays its price to the keeper, and eats or drinks it at once. A drink the
    /// keeper does not hold at that grade, and mixes to order, is mixed for them there from the
    /// keeper's makings, in the places of the shift its minutes take. Refused whole, with
    /// nothing moved, if any of it cannot be done. Between two diners for the last serving,
    /// whichever's turn is applied first has it: the world applies turns in one order.
    pub(crate) fn order(&mut self, diner: PlayerId, keeper: PlayerId, kind: ItemKindId, grade: u8) -> Result<(), Failure> {
        if diner == keeper || keeper.index() >= self.players.len() { return Err(Failure::InvalidParams); }
        let Some(counter) = self.players[keeper.index()].counter.as_ref() else { return Err(Failure::TargetUnavailable); };
        let (at, counter_kind, shift) = (counter.at, counter.kind, counter.shift);
        if at != self.players[diner.index()].body.location { return Err(Failure::NotAtLocation); }
        if !self.serving_now(keeper) { return Err(Failure::TargetUnavailable); }
        let price = counter.menu.iter().find(|line| line.kind == kind).ok_or(Failure::InvalidParams)?.price;
        if counter_kind == CounterKind::Stall && grade > self.content.counters.stall_grade { return Err(Failure::InvalidParams); }
        let stocked = self.players[keeper.index()].larder.pantry.iter().any(|held| (held.kind, held.grade) == (kind, grade));
        // What is not stocked at that grade is mixed to order, where the counter pours and the drink is one that is mixed.
        let mixed = match (stocked, self.content.mixed_to_order(kind).map(|recipe| recipe.id)) {
            (true, _) => None,
            (false, Some(recipe)) if self.pours(keeper, counter_kind) => {
                if self.mix_grade(keeper, recipe)? != grade { return Err(Failure::MissingItems); }
                Some(recipe)
            }
            (false, _) => return Err(Failure::MissingItems),
        };
        let places = mixed.map_or(1, |recipe| self.mix_places(recipe));
        if shift < places { return Err(Failure::TargetUnavailable); }
        self.refuse_harmful_food(keeper, kind)?;
        self.eat_refusal(diner, kind)?;
        if self.players[diner.index()].wallet < price { return Err(Failure::InsufficientCol); }
        // The serving passes through the diner's pantry on its way to being eaten, so it needs a place there.
        let pantry = &self.players[diner.index()].larder.pantry;
        let held = pantry.iter().find(|held| (held.kind, held.grade) == (kind, grade)).map(|held| held.qty);
        if held.is_none() && pantry.len() >= crate::life::MAX_PANTRY || held == Some(u16::MAX) { return Err(Failure::NoRoom); }
        self.players[keeper.index()].wallet.checked_add(price).ok_or(Failure::InvalidParams)?;
        if let Some(recipe) = mixed { self.mix_to_order(keeper, recipe)?; }
        // Across the counter: the serving, what is known of who cooked it, and the col.
        let (cut, bad) = (self.lots_cut(keeper, kind, grade, 1), self.bad_cut(keeper, kind, grade, 1));
        self.tuning_transfer_begin(keeper);
        self.take_graded(keeper, kind, grade, 1, None).expect("the serving was checked");
        self.add_graded(diner, kind, grade, 1, None).expect("a counter stands where there is a seat");
        self.pass_lots(keeper, diner, &cut, None);
        self.pass_bad(keeper, diner, &bad);
        self.tuning_served_received(keeper, diner, kind, grade);
        let drink = self.content.items[kind.index()].kind == ItemKind::Drink;
        let diner_tally = &mut self.players[diner.index()].larder.tally;
        let spent = if drink { &mut diner_tally.spent_drink } else { &mut diner_tally.spent_food };
        *spent = spent.saturating_add(price);
        self.players[diner.index()].wallet -= price;
        self.players[keeper.index()].wallet += price;
        let item_kind = self.content.items[kind.index()].kind;
        self.note_spent(diner, item_kind, price);
        self.note_earned(keeper, item_kind, price);
        let counter = self.players[keeper.index()].counter.as_mut().expect("checked above");
        counter.shift -= places;
        counter.tally.served = counter.tally.served.saturating_add(1);
        counter.tally.takings = counter.tally.takings.saturating_add(price);
        if self.tuning_trace.is_some() { self.tuning_event(crate::tuning_trace::TuningEvent::Served { time: self.time, keeper, diner, location: at, item: kind, grade, price, counter: counter_kind, mixed: mixed.is_some() }); }
        let doubles = self.doubles_suffered(diner);
        self.eat_or_drink(diner, kind, grade).expect("what could be eaten was checked");
        let harmed = !bad.is_empty() || self.doubles_suffered(diner) > doubles;
        // A visit to the keeper's house, whatever was served; and what a meal served leaves behind.
        let regular = self.visit_house(diner, keeper, harmed);
        if !drink {
            self.served_meal_eaten(keeper, diner, kind, grade, harmed);
            if regular && !harmed { self.served_the_usual(keeper, diner, kind); }
        }
        // A dish the keeper asks nothing for is a meal given away: what the counter had left.
        if !drink && price == 0 { self.meal_given(keeper, diner, kind, false, at); }
        // A dish had at a counter is the diner's to review for a few days.
        if !drink { self.note_visit(diner, keeper, kind, grade); }
        let fine = self.content.fare.as_ref().map_or(u8::MAX, |fare| fare.fine_grade);
        // A fine dish is a meal remembered, and the one who served it with it; not one that made its diner ill.
        if !drink && grade >= fine && !harmed {
            let event = self.record(Receipt::CounterMeal { keeper, diner, dish_kind: kind }, at);
            if let Some(rule) = self.content.runtime.rel_rule(a2_content::runtime::RelRuleName::FedMe) { self.relation_effect_id(diner, keeper, rule, event, None); }
        }
        if counter_kind == CounterKind::Bar { self.bar_talk(diner, keeper, at); }
        Ok(())
    }

    /// A drink ordered at a bar is a word with the bartender. They talk (the `conversation`
    /// rule both ways and what each knows of people), once a day for a pair. A regular, someone
    /// who knows the keeper as well as the bar's rules say a regular does, may let slip one thing
    /// their own share policy keeps to themself: likelier drunk than sober, one draw a drink. And
    /// the bartender passes on what they hear: they tell the drinker the first of what they hold,
    /// in the tavern's order of what is worth saying, that their own share policy lets them say,
    /// that they did not hear from this drinker, do not sell over the counter and do not take the drinker to hold already. With the talk
    /// of taverns turned off, nothing is passed either way.
    fn bar_talk(&mut self, drinker: PlayerId, keeper: PlayerId, at: LocationId) {
        let rules = self.content.bar.clone();
        let today = self.time.day();
        if !self.players[drinker.index()].relations.iter().any(|edge| edge.to == keeper && edge.last_contact == today) {
            let event = self.record(Receipt::Conversation { speaker: drinker, partner: keeper }, at);
            self.relation_effect(drinker, keeper, a2_content::runtime::RelRuleName::Conversation, event, None);
            self.relation_effect(keeper, drinker, a2_content::runtime::RelRuleName::Conversation, event, None);
            self.exchange_news(drinker, keeper);
        }
        if self.content.tuning.gossip_facts == 0 { return; }
        let regular = self.players[drinker.index()].relations.iter().find(|edge| edge.to == keeper).is_some_and(|edge| edge.familiarity.get() >= rules.regular_familiarity);
        if regular {
            let drunk = self.content.fare.as_ref().is_some_and(|fare| self.players[drinker.index()].conditions.iter().any(|held| held.kind == fare.drunk));
            let chance = if drunk { rules.confide_drunk } else { rules.confide_sober };
            // Keyed by the bar, the drinker, the minute and the drinks the bar has served, so each drink has its own draw.
            let served = self.players[keeper.index()].counter.as_ref().map_or(0, |counter| counter.tally.served);
            let mut rng = self.chance_stream(crate::rng::RngTag::Fare, 0xBA00_0000_0000_0000 | u64::from(keeper.0) << 32 | u64::from(drinker.0), u64::from(self.time.0) << 32 | u64::from(served));
            if rng.range(self, a2_content::DrawKind::SecretSlip, drinker, 0, 1000) < u32::from(chance) {
                let player = &self.players[drinker.index()];
                let kept: Vec<crate::state::Belief> = player.beliefs.iter().filter(|fact| crate::life::larder::withheld(&self.content, &player.policy.share, fact) && self.can_tell_crime_fact(drinker, fact.key)).cloned().collect();
                if !kept.is_empty() {
                    let slipped = kept[rng.range(self, a2_content::DrawKind::SlippedSecret, drinker, 0, u32::try_from(kept.len()).expect("beliefs fit")) as usize].clone();
                    let event = self.record(Receipt::HeardAtTheBar { patron: drinker, keeper, what: slipped.key }, at);
                    let (key, value) = (slipped.key, slipped.value);
                    self.tell_fact_with_cause(drinker, keeper, slipped, Some(event));
                    self.presume_told_fact(drinker, keeper, key, value);
                }
            }
        }
        if rules.bar_talk == 0 { return; }
        let sold: Vec<FactKey> = self.players[keeper.index()].counter.as_ref().map_or_else(Vec::new, |counter| counter.rumours.iter().map(|line| FactKey::from(&line.fact)).collect());
        let share = self.players[keeper.index()].policy.share.clone();
        let mut sayable: Vec<crate::state::Belief> = self.gossip_knowledge(keeper).into_iter()
            .filter(|fact| !crate::life::larder::withheld(&self.content, &share, fact) && fact.source != crate::state::Source::Told(drinker) && !sold.contains(&fact.key)
                && !self.presumes(keeper, drinker, &a2_protocol::PresumedWhat::Fact { fact: a2_protocol::FactRef::from(fact.key), value: fact.value })).collect();
        let context = crate::topics::TopicContext::of_player(&self.players[keeper.index()], self.time);
        let scorer = crate::topics::TopicScorer::new(&self.content, &context);
        sayable.sort_by_cached_key(|fact| (std::cmp::Reverse(scorer.score(&fact.key.into(), fact.value, fact.evidence.observed_at.unwrap_or(fact.learned))), fact.key));
        for fact in sayable.into_iter().take(usize::from(rules.bar_talk)) {
            let (key, value) = (fact.key, fact.value);
            self.tell_fact(keeper, drinker, fact);
            self.presume_told_fact(keeper, drinker, key, value);
        }
    }

    /// Whether `keeper` holds `key` surely enough to sell it and may tell it: their map shows
    /// it or they believe it at the confidence a plan would rest on, and no one has paid them to
    /// keep quiet about it. What they hold, as it would be told.
    fn sellable(&self, keeper: PlayerId, key: &FactKey) -> Option<crate::state::Belief> {
        let held = self.knowledge_of(keeper, key)?;
        (held.confidence.get() >= self.content.tuning.assumption_confidence && self.can_tell_crime_fact(keeper, *key)).then_some(held)
    }
    /// The keeper of a bar where they stand posts the rumours it sells, in place of those it
    /// sold: facts they hold surely enough to sell and may tell, of kinds that have a price,
    /// each at a price of at least one col, at most the pack's lines. None clears them.
    pub(crate) fn post_rumours(&mut self, id: PlayerId, rumours: &[RumourLine]) -> Result<(), Failure> {
        let Some(counter) = self.players[id.index()].counter.as_ref() else { return Err(Failure::InvalidParams); };
        if counter.kind != CounterKind::Bar || rumours.len() > usize::from(self.content.bar.rumour_lines) { return Err(Failure::InvalidParams); }
        if counter.at != self.players[id.index()].body.location { return Err(Failure::NotAtLocation); }
        let mut sorted = rumours.to_vec();
        sorted.sort_by_key(|line| FactKey::from(&line.fact));
        if sorted.windows(2).any(|pair| pair[0].fact == pair[1].fact) { return Err(Failure::InvalidParams); }
        for line in &sorted {
            if !self.valid_world_fact(&line.fact) || self.content.facts[line.fact.kind.index()].price == 0 || line.price == 0 || line.price > i32::MAX as u32 { return Err(Failure::InvalidParams); }
            self.sellable(id, &FactKey::from(&line.fact)).ok_or(Failure::InvalidParams)?;
        }
        self.players[id.index()].counter.as_mut().expect("checked above").rumours = sorted;
        Ok(())
    }
    /// `buyer` buys a rumour posted at the bar `keeper` is keeping where the buyer stands: paid
    /// on the spot, buyer to keeper, and then told what it says as any telling is told, so its
    /// value is learned only now. It takes a place of the shift, and is one of the keeper's sales
    /// of knowledge this week. Refused whole, with nothing moved, if any of it cannot be done.
    pub(crate) fn buy_rumour(&mut self, buyer: PlayerId, keeper: PlayerId, fact: &FactRef) -> Result<(), Failure> {
        if buyer == keeper || keeper.index() >= self.players.len() { return Err(Failure::InvalidParams); }
        let Some(counter) = self.players[keeper.index()].counter.as_ref() else { return Err(Failure::TargetUnavailable); };
        if counter.at != self.players[buyer.index()].body.location { return Err(Failure::NotAtLocation); }
        if counter.kind != CounterKind::Bar || !self.serving_now(keeper) { return Err(Failure::TargetUnavailable); }
        let price = counter.rumours.iter().find(|line| line.fact == *fact).ok_or(Failure::TargetUnavailable)?.price;
        let key = FactKey::from(fact);
        let told = self.sellable(keeper, &key).ok_or(Failure::TargetUnavailable)?;
        if self.players[buyer.index()].wallet < price { return Err(Failure::InsufficientCol); }
        self.players[keeper.index()].wallet.checked_add(price).ok_or(Failure::InvalidParams)?;
        self.players[buyer.index()].wallet -= price;
        self.players[keeper.index()].wallet += price;
        let counter = self.players[keeper.index()].counter.as_mut().expect("checked above");
        counter.shift -= 1;
        counter.tally.takings = counter.tally.takings.saturating_add(price);
        let at = counter.at;
        self.note_knowledge_sale(keeper);
        let event = self.record(Receipt::RumourSold { keeper, buyer, what: key, price: i32::try_from(price).expect("a posted price fits") }, at);
        let value = told.value;
        self.tell_fact_with_cause(keeper, buyer, told, Some(event));
        self.presume_told_fact(keeper, buyer, key, value);
        Ok(())
    }

    /// The keepers who travel go from their counters, which close.
    pub(crate) fn counters_left(&mut self, travellers: &[PlayerId]) {
        for &id in travellers { self.close_counter(id, Closed::Left); }
    }
    /// A house's keeper no longer lives in its home: it closes.
    pub(crate) fn counter_home_lost(&mut self, id: PlayerId) {
        if self.players[id.index()].counter.as_ref().is_some_and(|counter| counter.kind == CounterKind::House) { self.close_counter(id, Closed::LostHome); }
    }
    /// Midnight. A stall's keeper pays the town for the day ahead or the stall closes, and a
    /// counter whose keeper is not at it any more closes.
    pub(crate) fn day_counters(&mut self) {
        let fee = u32::from(self.content.counters.stall_fee);
        for raw in 0..self.players.len() {
            let Some(counter) = self.players[raw].counter.as_ref() else { continue; };
            let (id, kind, at) = (self.players[raw].id, counter.kind, counter.at);
            if !self.players[raw].is_alive() { self.close_counter(id, Closed::Died); continue; }
            if self.players[raw].body.location != at { self.close_counter(id, Closed::Left); continue; }
            if kind == CounterKind::Stall {
                if self.pay_sink(id, fee, crate::ledger::MoneySink::Service).is_err() { self.close_counter(id, Closed::Unpaid); } else { self.tuning_pitch(id, fee); }
            }
        }
    }
    /// Measurement only: a stall's pitch is col that leaves the world for the means of food.
    fn tuning_pitch(&mut self, id: PlayerId, fee: u32) {
        if fee > 0 && self.tuning_trace.is_some() { self.tuning_event(crate::tuning_trace::TuningEvent::FoodFee { time: self.time, player: id, col: fee, fee: crate::tuning_trace::FoodFee::Pitch }); }
    }

    /// The counters being kept where a person stands, with what each has to serve, ascending by keeper.
    /// A drink on a menu that the counter mixes to order is quoted at the grade the keeper would
    /// mix it at, as many as their makings make at that grade and the shift has places for; a
    /// stock of it at that grade is quoted with them.
    pub(crate) fn observe_counters_here(&self, player: &Player) -> Vec<CounterQuote> {
        if !self.counters_on() || !player.is_alive() { return Vec::new(); }
        let at = player.body.location;
        let stall_grade = self.content.counters.stall_grade;
        let keepers = self.counter_keepers();
        keepers.iter().map(|id| &self.players[id.index()]).filter(|keeper| keeper.id != player.id && keeper.body.location == at && keeper.counter.as_ref().is_some_and(|counter| counter.at == at) && self.serving_now(keeper.id)).map(|keeper| {
            let counter = keeper.counter.as_ref().expect("filtered");
            let mut servings: Vec<CounterServing> = counter.menu.iter().flat_map(|line| keeper.larder.pantry.iter().filter(move |held| held.kind == line.kind && (counter.kind != CounterKind::Stall || held.grade <= stall_grade))
                .map(move |held| CounterServing { kind: held.kind, grade: held.grade, qty: held.qty, price: line.price, mixed: false })).collect();
            if self.pours(keeper.id, counter.kind) {
                for line in &counter.menu {
                    let Some(recipe) = self.content.mixed_to_order(line.kind).map(|def| def.id) else { continue; };
                    let Some((_, grade, count)) = self.mixable(keeper.id, line.kind, counter.shift / self.mix_places(recipe)) else { continue; };
                    match servings.iter_mut().find(|serving| (serving.kind, serving.grade) == (line.kind, grade)) {
                        Some(stocked) => stocked.qty = stocked.qty.saturating_add(count),
                        None => servings.push(CounterServing { kind: line.kind, grade, qty: count, price: line.price, mixed: true }),
                    }
                }
            }
            // A rumour the keeper no longer holds surely enough, or may no longer tell, is not offered.
            let rumours = counter.rumours.iter().filter(|line| self.sellable(keeper.id, &FactKey::from(&line.fact)).is_some()).cloned().collect();
            CounterQuote { keeper: keeper.id, kind: counter.kind, servings, places: counter.shift, rumours }
        }).collect()
    }
    /// The counter a person keeps, as they know it.
    pub(crate) fn observe_counter(&self, player: &Player) -> Option<CounterStatus> {
        player.counter.as_ref().map(|counter| CounterStatus { at: counter.at, kind: counter.kind, menu: counter.menu.clone(), shift: counter.shift, served: counter.tally.served, takings: counter.tally.takings, rumours: counter.rumours.clone() })
    }
    /// Every counter is kept by someone alive at a safe place with a seat; a menu is within the
    /// pack's lines, ascending by kind, of cooked dishes and drinks, a stall's within its price;
    /// and a house stands in its keeper's home with a kitchen and a shopfront.
    pub(crate) fn validate_counters(&self) -> Result<(), String> {
        let rules = &self.content.counters;
        for player in &self.players {
            let Some(counter) = player.counter.as_ref() else { continue; };
            let broken = |what: &str| Err(format!("player {} keeps a counter that {what}", player.id.0));
            if !player.is_alive() { return broken("outlived its keeper"); }
            if counter.at.index() >= self.content.locations.len() || !self.content.locations[counter.at.index()].safe || !self.content.seat_at(counter.at) { return broken("stands where nobody may sit"); }
            if counter.menu.is_empty() || counter.menu.len() > usize::from(rules.menu_lines) || counter.menu.windows(2).any(|pair| pair[0].kind >= pair[1].kind) { return broken("has a malformed menu"); }
            if counter.menu.iter().any(|line| line.kind.index() >= self.content.items.len() || !(self.content.cooked_dish(line.kind) || self.content.items[line.kind.index()].kind == ItemKind::Drink)) { return broken("offers what is no meal or drink"); }
            if counter.kind == CounterKind::Stall && counter.menu.iter().any(|line| self.content.items[line.kind.index()].kind != ItemKind::Food || line.price > u32::from(rules.stall_price)) { return broken("is a stall above its means"); }
            if counter.kind == CounterKind::House && !player.home.dwelling.is_some_and(|dwelling| self.content.dwellings[dwelling.index()].location == counter.at && self.house_premises(dwelling)) { return broken("is a house without its premises"); }
            if (counter.kind != CounterKind::Bar && !counter.rumours.is_empty()) || counter.rumours.len() > usize::from(self.content.bar.rumour_lines)
                || counter.rumours.windows(2).any(|pair| FactKey::from(&pair[0].fact) >= FactKey::from(&pair[1].fact)) || counter.rumours.iter().any(|line| !self.valid_world_fact(&line.fact) || line.price == 0) { return broken("posts rumours it may not sell"); }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
