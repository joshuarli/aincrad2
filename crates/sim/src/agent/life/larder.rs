//! What the larder would have a person do now: eat when the meal has worn off, keep a
//! little by for the road, take a cup in the morning and drink of an evening. All of it
//! is read from what the person holds and from what the shops where they stand sell.

use std::cmp::Reverse;
use a2_base::fixed::mul_div;
use a2_base::ids::*;
use a2_content::runtime::TraitName;
use a2_content::stats::{ConditionSlot, Stat};
use a2_content::{Content, DrinkKind, FareDef, FoodGroup, ItemKind};
use a2_protocol::{Act, Action, BoundStep, Reason, ReasonRef};
use super::Candidate;
use crate::agent::Deliberation;
use crate::life::larder::{drunk_at, sold_grade};
use crate::view::AgentView;

/// The most servings of drink a person buys for themself at one sitting.
const MAX_ROUND: u16 = 8;

/// Something to eat or drink that is in the pantry, where it costs nothing more, or for
/// sale where the person stands; and how many of it there are to be had.
#[derive(Clone, Copy)]
struct Serving { kind: ItemKindId, grade: u8, price: u32, vendor: Option<VendorId>, qty: u16 }
impl Serving {
    /// Buys `qty` of it if it is a shop's, and eats or drinks every one of them now.
    fn take(self, qty: u16, acts: &mut Vec<Act>) {
        if let Some(vendor) = self.vendor { acts.push(Act::Buy { vendor, item: self.kind, qty }); }
        acts.extend((0..qty).map(|_| Act::Consume { kind: self.kind, grade: self.grade }));
    }
    /// Later in this order is preferred between equals, so the lowest ids win a tie.
    fn tie(&self) -> (Reverse<ItemKindId>, Reverse<u8>, Reverse<Option<VendorId>>) { (Reverse(self.kind), Reverse(self.grade), Reverse(self.vendor)) }
}

/// Everything `wanted` in the pantry and on the shelves here.
fn servings(view: &AgentView<'_>, content: &Content, fare: &FareDef, wanted: &dyn Fn(ItemKindId) -> bool) -> Vec<Serving> {
    let held = view.me.larder.pantry.iter().filter(|held| wanted(held.kind)).map(|held| Serving { kind: held.kind, grade: held.grade, price: 0, vendor: None, qty: held.qty });
    let sold = view.here.vendors.iter().flat_map(|vendor| vendor.stock.iter().filter(|stock| wanted(stock.kind))
        .map(|stock| Serving { kind: stock.kind, grade: sold_grade(content, fare, view.here.location, stock.kind), price: stock.buy_price, vendor: Some(vendor.vendor), qty: u16::MAX }));
    held.chain(sold).collect()
}

/// The best of `offered` that costs no more than `allowance`: the highest `rank`, then
/// the dearer. Failing that, for someone who `must` have one, the cheapest they can pay
/// for at all.
fn best<R: Ord>(offered: &[Serving], rank: impl Fn(&Serving) -> R, allowance: u32, free: u32, must: bool) -> Option<Serving> {
    offered.iter().filter(|serving| serving.price <= allowance).max_by_key(|serving| (rank(serving), serving.price, serving.tie()))
        .or_else(|| offered.iter().filter(|serving| must && serving.price <= free).max_by_key(|serving| (Reverse(serving.price), serving.tie()))).copied()
}

fn share(free: u32, permille: u16) -> u32 { u32::try_from(mul_div(i64::from(free), i64::from(permille), 1000)).expect("a share of a wallet fits") }
fn holds(view: &AgentView<'_>, condition: ConditionId) -> bool { view.me.conditions.iter().any(|held| held.kind == condition) }
fn in_slot(view: &AgentView<'_>, content: &Content, slot: ConditionSlot) -> Option<ConditionId> { view.me.conditions.iter().find(|held| content.conditions[held.kind.index()].slot == Some(slot)).map(|held| held.kind) }
fn habit_level(view: &AgentView<'_>, habit: HabitId) -> u16 { view.me.habits.iter().find(|known| known.kind == habit).map_or(0, |known| known.level) }
fn is_dish(content: &Content, kind: ItemKindId) -> bool { content.items[kind.index()].kind == ItemKind::Food }

/// Whether the person is with others to fight, or the next thing they mean to do may
/// come to one.
fn fight_ahead(view: &AgentView<'_>) -> bool {
    view.me.party.is_some() || view.me.raid.is_some() || view.mind.intention.as_ref().and_then(|intention| intention.steps.get(usize::from(intention.step)))
        .is_some_and(|step| matches!(step, BoundStep::Action(action) | BoundStep::Repeat { action, .. } if matches!(action, Action::Hunt { .. } | Action::FightBoss | Action::Explore)))
}

/// What to eat now, if the meal has worn off or will before a fight is over. A dish that
/// is home comes first for the homesick, then one not eaten lately, then the better. With
/// no dish to be had, someone hungry eats something raw that carries no risk.
fn meal(view: &AgentView<'_>, content: &Content, fare: &FareDef, free: u32) -> Option<Serving> {
    let now = super::super::now(view);
    let held = view.me.conditions.iter().find(|held| content.conditions[held.kind.index()].slot == Some(ConditionSlot::Meal));
    let left = held.filter(|held| held.kind == fare.fed).map_or(0, |held| held.until.0.saturating_sub(now.0));
    if left > 0 && !(fight_ahead(view) && left <= u32::from(fare.fed_margin)) { return None; }
    let dishes = servings(view, content, fare, &|kind| is_dish(content, kind));
    let homesick = holds(view, fare.homesick);
    let recent = &view.me.larder.last_meals[..view.me.larder.last_meals.len().min(usize::from(fare.last_meals))];
    let home = |serving: &Serving| homesick && serving.grade >= fare.comfort_grade
        && content.dishes.iter().find(|dish| dish.item == serving.kind).and_then(|dish| dish.home_food) == Some(view.me.sheet.comfort_food());
    let chosen = best(&dishes, |serving| (home(serving), !recent.contains(&serving.kind), serving.grade), share(free, fare.meal_budget), free, left == 0);
    chosen.or_else(|| {
        if held.map(|held| held.kind) != Some(fare.floor) { return None; }
        let safe = |kind: ItemKindId| content.items[kind.index()].kind == ItemKind::Ingredient
            && content.ingredients.iter().any(|raw| raw.item == kind && raw.raw_risk.is_none() && (raw.group.is_savour() || raw.group == FoodGroup::Fruit));
        view.me.larder.pantry.iter().find(|held| safe(held.kind)).map(|held| Serving { kind: held.kind, grade: held.grade, price: 0, vendor: None, qty: held.qty })
    })
}

/// The cheapest dish for sale here and how many to buy, when fewer servings are kept by
/// than a person keeps for the road. `eaten` is a serving of the pantry's that is about
/// to be eaten.
fn provisions(view: &AgentView<'_>, content: &Content, fare: &FareDef, free: u32, eaten: u16) -> Option<(Serving, u16)> {
    if view.here.vendors.is_empty() { return None; }
    let kept = view.me.larder.pantry.iter().filter(|held| is_dish(content, held.kind)).map(|held| u32::from(held.qty)).sum::<u32>().saturating_sub(u32::from(eaten));
    let short = u32::from(fare.reserve_meals).saturating_sub(kept);
    if short == 0 { return None; }
    let allowance = share(free, fare.meal_budget);
    let cheapest = view.here.vendors.iter().flat_map(|vendor| vendor.stock.iter().map(move |stock| (stock, vendor.vendor)))
        .filter(|(stock, _)| is_dish(content, stock.kind) && stock.buy_price > 0 && stock.buy_price <= allowance).min_by_key(|(stock, vendor)| (stock.buy_price, stock.kind, *vendor))?;
    let qty = u16::try_from(short.min(free / cheapest.0.buy_price)).expect("a reserve is a few servings");
    (qty > 0).then(|| (Serving { kind: cheapest.0.kind, grade: sold_grade(content, fare, view.here.location, cheapest.0.kind), price: cheapest.0.buy_price, vendor: Some(cheapest.1), qty: u16::MAX }, qty))
}

/// A cup, for someone not already alert: whoever is in want of one at any hour, and in
/// the morning the regular and the ambitious. Only those with the habit pay more than
/// they think a cup is worth.
fn cup(view: &AgentView<'_>, content: &Content, fare: &FareDef, free: u32) -> Option<Serving> {
    let held = in_slot(view, content, ConditionSlot::Stimulant);
    if held == Some(fare.alert) || held == Some(fare.jittery) { return None; }
    let wanting = held == Some(content.habits[fare.caffeine.index()].without);
    let regular = habit_level(view, fare.caffeine) >= fare.cup_habit;
    let morning = (u32::from(fare.cup_from)..u32::from(fare.cup_until)).contains(&view.time.minute_of_day);
    if !(wanting || morning && (regular || super::super::trait_value(view, content, TraitName::Ambition) >= i32::from(fare.cup_ambition))) { return None; }
    let cups = servings(view, content, fare, &|kind| content.items[kind.index()].kind == ItemKind::Drink && content.drinks.iter().any(|drink| drink.item == kind && drink.kind == DrinkKind::Stimulant));
    best(&cups, |serving| serving.grade, share(free, fare.cup_budget), free, wanting || regular)
}

/// An evening's drinking: the drinks and the session they are drunk at, for someone of
/// age who is where a tavern's evening session can be joined now. The strained drink to
/// be drunk; the sociable, and those the habit has hold of, until they are tipsy. Only
/// someone in want of it pays more than they think an evening is worth.
fn evening(view: &AgentView<'_>, content: &Content, fare: &FareDef, free: u32, acts: &mut Vec<Act>) -> Option<Action> {
    if view.me.sheet.age() < fare.drinking_age || super::super::group_follower(view) || holds(view, fare.drunk) { return None; }
    let (slot, action) = super::super::tavern_attendance(view, content)?;
    if !matches!(action, Action::HangOut { .. }) || content.locations[view.me.location.index()].tavern_sessions[usize::from(slot)].0 < fare.evening_from { return None; }
    let habit = &content.habits[fare.alcohol.index()];
    let level = habit_level(view, fare.alcohol);
    let wanting = holds(view, habit.without);
    let own = drunk_at(content, fare, view.stat(content, Stat::AlcoholTolerance, i32::from(fare.tolerance)), level);
    let target = if i32::from(view.me.stress) >= i32::from(fare.drink_stress) { own }
        else if wanting || level >= habit.tolerance_at || super::super::trait_value(view, content, TraitName::Sociability) >= i32::from(fare.drink_sociability) { fare.tipsy_at(own).max(1) }
        else { return None; };
    let need = target - i64::from(view.me.larder.drunk_today);
    if need <= 0 { return None; }
    let strength = |kind: ItemKindId| content.drinks.iter().find(|drink| drink.item == kind).map_or(0, |drink| i64::from(drink.strength));
    // Each as the round it would take of it, priced as a round.
    let rounds: Vec<Serving> = servings(view, content, fare, &|kind| content.items[kind.index()].kind == ItemKind::Drink && strength(kind) > 0).into_iter().filter_map(|serving| {
        let qty = u16::try_from(a2_base::fixed::ceil_div(need, strength(serving.kind)).min(i64::from(MAX_ROUND.min(serving.qty)))).expect("a round is a few drinks");
        Some(Serving { qty, price: serving.price.checked_mul(u32::from(qty))?, ..serving })
    }).collect();
    let round = best(&rounds, |serving| serving.grade, share(free, fare.drink_budget), free, wanting)?;
    round.take(round.qty, acts);
    Some(action)
}

/// What the larder offers a decision: what is eaten and drunk in passing, and with it an
/// evening at the tavern when there is one to be had.
pub(super) fn candidates(view: &Deliberation, content: &Content) -> Vec<Candidate> {
    let Some(fare) = content.fare.as_ref() else { return Vec::new(); };
    let mut free = super::super::uncommitted_col(view);
    let (mut acts, mut score) = (Vec::new(), 0);
    let eaten = meal(view, content, fare, free);
    if let Some(dish) = eaten { dish.take(1, &mut acts); free -= dish.price; score = i32::from(fare.eat_score); }
    if let Some((dish, qty)) = provisions(view, content, fare, free, u16::from(eaten.is_some_and(|dish| dish.vendor.is_none() && is_dish(content, dish.kind)))) {
        acts.push(Act::Buy { vendor: dish.vendor.expect("provisions are bought"), item: dish.kind, qty });
        free -= dish.price * u32::from(qty);
        score = score.max(i32::from(fare.cup_score));
    }
    if let Some(drink) = cup(view, content, fare, free) { drink.take(1, &mut acts); free -= drink.price; score = score.max(i32::from(fare.cup_score)); }
    let mut found = Vec::new();
    let mut round = acts.clone();
    if let Some(action) = evening(view, content, fare, free, &mut round) { found.push(Candidate { score: score.max(i32::from(fare.drink_score)), acts: round, action: Some(action) }); }
    if !acts.is_empty() { found.push(Candidate { score, acts, action: None }); }
    found
}

/// What being drunk adds to how readily a proposal is agreed to.
pub(in crate::agent) fn loosened(view: &AgentView<'_>, content: &Content) -> Option<Reason> {
    let fare = content.fare.as_ref()?;
    holds(view, fare.drunk).then(|| Reason { reference: ReasonRef::Condition(fare.drunk), weight: i32::from(fare.loose_proposals) })
}
