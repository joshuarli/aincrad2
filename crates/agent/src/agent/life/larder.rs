//! What the larder would have a person do now: eat when the meal has worn off, keep a
//! little by for the road, take a cup in the morning and drink of an evening. All of it
//! is read from what the person holds and from what the shops where they stand sell.
//! Food comes before a bed, and both before comfort: a meal is bought from all a person
//! has, and a better dish, a cup, provisions and a round from what is beyond their keep.

use std::cmp::Reverse;
use a2_base::fixed::mul_div;
use a2_base::ids::*;
use a2_content::runtime::TraitName;
use a2_content::stats::{ConditionSlot, Stat};
use a2_content::{Content, DrinkKind, FareDef, FoodGroup, ItemKind};
use a2_protocol::{Act, Action, BoundStep, Reason, ReasonRef};
use super::{ease_urge, means, outweighs, Candidate};
use crate::agent::Deliberation;
use a2_model::reckon::{drunk_at, sold_grade};
use crate::view::AgentView;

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
    /// Later in this order is preferred between equals: what it takes fewer of, then the lowest ids.
    fn tie(&self) -> (Reverse<u16>, Reverse<ItemKindId>, Reverse<u8>, Reverse<Option<VendorId>>) { (Reverse(self.qty), Reverse(self.kind), Reverse(self.grade), Reverse(self.vendor)) }
}

/// Everything `wanted` in the pantry and on the shelves here.
fn servings(view: &AgentView<'_>, content: &Content, fare: &FareDef, wanted: &dyn Fn(ItemKindId) -> bool) -> Vec<Serving> {
    let held = view.me.larder.pantry.iter().filter(|held| wanted(held.kind)).map(|held| Serving { kind: held.kind, grade: held.grade, price: 0, vendor: None, qty: held.qty });
    let sold = view.here.vendors.iter().flat_map(|vendor| vendor.stock.iter().filter(|stock| wanted(stock.kind))
        .map(|stock| Serving { kind: stock.kind, grade: sold_grade(content, fare, view.here.location, stock.kind), price: stock.buy_price, vendor: Some(vendor.vendor), qty: u16::MAX }));
    held.chain(sold).collect()
}

/// The best of `offered` that costs no more than `allowance`: the highest `rank`, then
/// the cheaper, so that what is already in the pantry is taken before its like is bought.
/// Failing that, for someone who `must` have one, the cheapest they can pay for at all.
fn best<R: Ord>(offered: &[Serving], rank: impl Fn(&Serving) -> R, allowance: u32, free: u32, must: bool) -> Option<Serving> {
    offered.iter().filter(|serving| serving.price <= allowance).max_by_key(|serving| (rank(serving), Reverse(serving.price), serving.tie()))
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
/// is home comes first for the homesick, then one not eaten lately, then the better,
/// among those a share of what is `spare` covers; someone with nothing in them eats the
/// cheapest all they have `free` will buy. With no dish to be had, someone hungry eats
/// something raw that carries no risk.
fn meal(view: &AgentView<'_>, content: &Content, fare: &FareDef, free: u32, spare: u32) -> Option<Serving> {
    let now = super::super::now(view);
    let held = view.me.conditions.iter().find(|held| content.conditions[held.kind.index()].slot == Some(ConditionSlot::Meal));
    let left = held.filter(|held| held.kind == fare.fed).map_or(0, |held| held.until.0.saturating_sub(now.0));
    if left > 0 && !(fight_ahead(view) && left <= u32::from(fare.fed_margin)) { return None; }
    let dishes = servings(view, content, fare, &|kind| is_dish(content, kind));
    let homesick = holds(view, fare.homesick);
    let recent = &view.me.larder.last_meals[..view.me.larder.last_meals.len().min(usize::from(fare.last_meals))];
    let home = |serving: &Serving| homesick && serving.grade >= fare.comfort_grade
        && content.dishes.iter().find(|dish| dish.item == serving.kind).and_then(|dish| dish.home_food) == Some(view.me.sheet.comfort_food());
    let chosen = best(&dishes, |serving| (home(serving), !recent.contains(&serving.kind), serving.grade), share(spare, fare.meal_budget), free, left == 0);
    chosen.or_else(|| {
        if held.map(|held| held.kind) != Some(fare.floor) { return None; }
        // Seasoning and bait are nobody's supper, however hungry.
        let safe = |kind: ItemKindId| content.items[kind.index()].kind == ItemKind::Ingredient
            && content.ingredients.iter().any(|raw| raw.item == kind && raw.raw_risk.is_none() && !matches!(raw.group, FoodGroup::Spice | FoodGroup::Bait));
        view.me.larder.pantry.iter().find(|held| safe(held.kind)).map(|held| Serving { kind: held.kind, grade: held.grade, price: 0, vendor: None, qty: held.qty })
    })
}

/// The cheapest dish for sale here and how many to buy, when fewer servings are kept by
/// than a person keeps for the road, out of what they have to `spare`. `eaten` is a
/// serving of the pantry's that is about to be eaten.
fn provisions(view: &AgentView<'_>, content: &Content, fare: &FareDef, spare: u32, eaten: u16) -> Option<(Serving, u16)> {
    if view.here.vendors.is_empty() { return None; }
    let kept = view.me.larder.pantry.iter().filter(|held| is_dish(content, held.kind)).map(|held| u32::from(held.qty)).sum::<u32>().saturating_sub(u32::from(eaten));
    let short = u32::from(fare.reserve_meals).saturating_sub(kept);
    if short == 0 { return None; }
    let allowance = share(spare, fare.meal_budget);
    let cheapest = view.here.vendors.iter().flat_map(|vendor| vendor.stock.iter().map(move |stock| (stock, vendor.vendor)))
        .filter(|(stock, _)| is_dish(content, stock.kind) && stock.buy_price > 0 && stock.buy_price <= allowance).min_by_key(|(stock, vendor)| (stock.buy_price, stock.kind, *vendor))?;
    let qty = u16::try_from(short.min(spare / cheapest.0.buy_price)).expect("a reserve is a few servings");
    (qty > 0).then(|| (Serving { kind: cheapest.0.kind, grade: sold_grade(content, fare, view.here.location, cheapest.0.kind), price: cheapest.0.buy_price, vendor: Some(cheapest.1), qty: u16::MAX }, qty))
}

/// A cup, for someone not already alert: whoever is in want of one at any hour, and in
/// the morning the regular and the ambitious. Only those with the habit pay more than
/// they think a cup is worth: the regular whatever is `spare`, and whoever is in want of
/// one whatever they have `free`.
fn cup(view: &AgentView<'_>, content: &Content, fare: &FareDef, free: u32, spare: u32) -> Option<Serving> {
    let held = in_slot(view, content, ConditionSlot::Stimulant);
    if held == Some(fare.alert) || held == Some(fare.jittery) { return None; }
    let wanting = held == Some(content.habits[fare.caffeine.index()].without);
    let regular = habit_level(view, fare.caffeine) >= fare.cup_habit;
    let morning = (u32::from(fare.cup_from)..u32::from(fare.cup_until)).contains(&view.time.minute_of_day);
    if !(wanting || morning && (regular || super::super::trait_value(view, content, TraitName::Ambition) >= i32::from(fare.cup_ambition))) { return None; }
    let cups = servings(view, content, fare, &|kind| content.items[kind.index()].kind == ItemKind::Drink && content.drinks.iter().any(|drink| drink.item == kind && drink.kind == DrinkKind::Stimulant));
    best(&cups, |serving| serving.grade, share(spare, fare.cup_budget), if wanting { free } else { spare }, wanting || regular)
}

/// An evening's drinking, for someone of age who is where a tavern's evening session can
/// be joined now: the round, and for those who sit down to it the session. The strained
/// drink to be drunk and whoever is in want of it until they are tipsy, and these sit
/// down if that matters more than what they had in hand: to the strained as much as any
/// ease does, to one in want of it what the pack says. The sociable, and those the habit
/// has hold of, drink until they are tipsy in passing, when the tavern is where the
/// evening was taking them anyway. A round is paid for out of what is `spare`: a share
/// of it by those who drink for the company, whatever it takes by the strained; only
/// someone in want of it spends what they have `free` beyond that.
fn evening(view: &Deliberation, content: &Content, fare: &FareDef, free: u32, spare: u32) -> Option<Candidate> {
    if view.me.sheet.age() < fare.drinking_age || super::super::group_follower(view) || holds(view, fare.drunk) { return None; }
    let (slot, action) = super::super::tavern_attendance(view, content)?;
    if !matches!(action, Action::HangOut { .. }) || content.locations[view.me.location.index()].tavern_sessions[usize::from(slot)].0 < fare.evening_from { return None; }
    let habit = &content.habits[fare.alcohol.index()];
    let level = habit_level(view, fare.alcohol);
    let wanting = holds(view, habit.without);
    let own = drunk_at(content, fare, view.stat(content, Stat::AlcoholTolerance, i32::from(fare.tolerance)), level);
    let strained = i32::from(view.me.stress) >= i32::from(fare.drink_stress);
    let step = view.mind.intention.as_ref().map(|intention| intention.steps.get(usize::from(intention.step)));
    let bound_there = matches!(step, None | Some(Some(BoundStep::Action(Action::HangOut { .. }) | BoundStep::Repeat { action: Action::HangOut { .. }, .. })));
    let target = if strained { own }
        else if wanting || bound_there && (level >= habit.tolerance_at || super::super::trait_value(view, content, TraitName::Sociability) >= i32::from(fare.drink_sociability)) { fare.tipsy_at(own).max(1) }
        else { return None; };
    let need = target - i64::from(view.me.larder.drunk_today);
    if need <= 0 { return None; }
    let strength = |kind: ItemKindId| content.drinks.iter().find(|drink| drink.item == kind).map_or(0, |drink| i64::from(drink.strength));
    // Each as the round it would take of it, priced as a round. A drink too weak to get
    // there in one sitting is taken only when nothing stronger is to be had.
    let rounds: Vec<Serving> = servings(view, content, fare, &|kind| content.items[kind.index()].kind == ItemKind::Drink && strength(kind) > 0).into_iter().filter_map(|serving| {
        let qty = u16::try_from(a2_base::fixed::ceil_div(need, strength(serving.kind)).min(i64::from(content.agent_scoring.evening_drink_servings.min(serving.qty)))).expect("a round is a few drinks");
        Some(Serving { qty, price: serving.price.checked_mul(u32::from(qty))?, ..serving })
    }).collect();
    // Whoever drinks for the company takes the better drink; whoever drinks to be drunk, the cheapest that will do it.
    let round = best(&rounds, |serving| (strength(serving.kind) * i64::from(serving.qty) >= need, if strained { 0 } else { serving.grade }), if strained { spare } else { share(spare, fare.drink_budget) }, if wanting { free } else { spare }, wanting || strained)?;
    let mut acts = Vec::new();
    round.take(round.qty, &mut acts);
    if !(strained || wanting) { return Some(Candidate { score: i32::from(fare.cup_score), acts, action: None }); }
    let ease = ease_urge(view, content, false);
    let score = if wanting { ease.max(i32::from(fare.drink_score)) } else { ease };
    outweighs(view, content, score, &action).then_some(Candidate { score, acts, action: Some(action) })
}

/// What the larder offers a decision: what is eaten and drunk in passing, and beside it
/// an evening's drink at the tavern when there is one to be had.
pub(super) fn candidates(view: &Deliberation, content: &Content) -> Vec<Candidate> {
    if view.me.nerve.unfed_until.is_some() {return Vec::new();}
    let Some(fare) = content.fare.as_ref() else { return Vec::new(); };
    let purse = means(view, content);
    let (mut free, mut spare) = (purse.free, purse.spare());
    let spend = |price: u32, free: &mut u32, spare: &mut u32| { *free = free.saturating_sub(price); *spare = spare.saturating_sub(price); };
    let (mut acts, mut score) = (Vec::new(), 0);
    let eaten = meal(view, content, fare, free, spare);
    if let Some(dish) = eaten { dish.take(1, &mut acts); spend(dish.price, &mut free, &mut spare); score = i32::from(fare.eat_score); }
    if let Some((dish, qty)) = provisions(view, content, fare, spare, u16::from(eaten.is_some_and(|dish| dish.vendor.is_none() && is_dish(content, dish.kind)))) {
        // More of what is being bought to eat now is one purchase.
        match acts.first_mut() {
            Some(Act::Buy { vendor, item, qty: bought }) if Some(*vendor) == dish.vendor && *item == dish.kind => *bought += qty,
            _ => acts.push(Act::Buy { vendor: dish.vendor.expect("provisions are bought"), item: dish.kind, qty }),
        }
        spend(dish.price * u32::from(qty), &mut free, &mut spare);
        // Stocking up is done in passing, and matters as little as a cup does.
        score = score.max(i32::from(fare.cup_score));
    }
    if let Some(drink) = cup(view, content, fare, free, spare) { drink.take(1, &mut acts); spend(drink.price, &mut free, &mut spare); score = score.max(i32::from(fare.cup_score)); }
    let mut found = Vec::new();
    if !acts.is_empty() { found.push(Candidate { score, acts, action: None }); }
    found.extend(evening(view, content, fare, free, spare));
    found
}

/// How many more servings of a thing to eat or drink the person would keep by them if
/// they were to be had: dishes up to what is kept for the road, and one cup for someone
/// who takes a cup of a morning and has none by. Nothing else is bought to be kept.
pub(in crate::agent) fn would_keep(view: &AgentView<'_>, content: &Content, kind: ItemKindId) -> u32 {
    let Some(fare) = content.fare.as_ref() else { return 0; };
    let kept = |class: ItemKind| view.me.larder.pantry.iter().filter(|held| content.items[held.kind.index()].kind == class).map(|held| u32::from(held.qty)).sum::<u32>();
    match content.items[kind.index()].kind {
        ItemKind::Food => u32::from(fare.reserve_meals).saturating_sub(kept(ItemKind::Food)),
        ItemKind::Drink if content.drinks.iter().any(|drink| drink.item == kind && drink.kind == DrinkKind::Stimulant) => {
            let takes = habit_level(view, fare.caffeine) >= fare.cup_habit || super::super::trait_value(view, content, TraitName::Ambition) >= i32::from(fare.cup_ambition);
            u32::from(takes && kept(ItemKind::Drink) == 0)
        }
        _ => 0,
    }
}

/// What dishes served to the person by someone else are worth to them: what a shop would
/// charge for as many of a dish that good as they would put by and eat, and nothing for
/// the rest or to someone who already keeps that many as good. A cook's dish is chosen
/// over the shop's when it is asked less for.
pub(in crate::agent) fn served_value(view: &AgentView<'_>, content: &Content, kind: ItemKindId, grade: u8, qty: u16) -> i64 {
    let Some(fare) = content.fare.as_ref() else { return 0; };
    let kept: u32 = view.me.larder.pantry.iter().filter(|held| is_dish(content, held.kind) && held.grade >= grade).map(|held| u32::from(held.qty)).sum();
    let wanted = (u32::from(fare.reserve_meals) + 1).saturating_sub(kept).min(u32::from(qty));
    let share = content.angling.worth_by_grade[usize::from(grade.clamp(1, 5)) - 1];
    mul_div(i64::from(content.items[kind.index()].buy_price) * i64::from(wanted), i64::from(share), 1000)
}

/// What being drunk adds to how readily a proposal is agreed to.
pub(in crate::agent) fn loosened(view: &AgentView<'_>, content: &Content) -> Option<Reason> {
    let fare = content.fare.as_ref()?;
    holds(view, fare.drunk).then(|| Reason { reference: ReasonRef::Condition(fare.drunk), weight: i32::from(fare.loose_proposals) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::{Permille, SimTime};
    use a2_content::{VerbDef, VerbKind};
    use a2_protocol::*;
    use crate::agent::fixtures::{pack, subjective, trace, view};
    use crate::agent::life::fixtures::fixture::{self, Table};

    fn laid() -> (Content, Table) { let mut content = pack(); let table = fixture::lay(&mut content); (content, table) }
    /// Someone standing in the tavern, seeing what it sells, with nothing eaten and nothing kept.
    fn at_the_table(content: &Content, table: &Table) -> Observation {
        let mut actor = view();
        let shop = &content.vendors[table.tavern.index()];
        actor.here.vendors = vec![VendorStatus { vendor: shop.id, stock: shop.stock.iter().map(|stock| VendorStock { kind: stock.item, buy_price: u32::from(stock.price), sell_price: 0 }).collect(), buyback: Vec::new(), services: Vec::new() }];
        actor
    }
    fn offered(actor: &Observation, content: &Content) -> Vec<Candidate> {
        let mut content = content.clone();
        let subject = subjective(actor, &mut content);
        candidates(&Deliberation::new(&subject, &content), &content)
    }
    fn holding(kind: ConditionId, minutes: u32) -> ConditionStatus { ConditionStatus { kind, grade: 2, until: SimTime(minutes) } }
    fn kept(kind: ItemKindId, grade: u8, qty: u16) -> Graded { Graded { kind, grade, qty } }
    fn buy(table: &Table, item: ItemKindId, qty: u16) -> Act { Act::Buy { vendor: table.tavern, item, qty } }
    fn eat(kind: ItemKindId, grade: u8) -> Act { Act::Consume { kind, grade } }
    /// Fed for hours yet and provisioned, so that only the cup and the evening are in question.
    fn provided(content: &Content, table: &Table) -> Observation {
        let mut actor = at_the_table(content, table);
        actor.me.conditions = vec![holding(table.fed, 500)];
        actor.me.larder.pantry = vec![kept(table.bread, 2, 2)];
        actor
    }

    #[test]
    fn recovery_and_mandatory_nerve_responses_include_passing_meals_once() {
        use crate::agent::fixtures::{decide, infirmary, hurt};
        let mut content = infirmary();
        let table = fixture::lay(&mut content);
        let mut actor = view();
        actor.me.hp = 10;
        actor.me.fatigue = content.tuning.emergency_fatigue;
        actor.me.injuries = vec![hurt(2, Some("deep-cut"), false, true)];
        actor.me.larder.pantry = vec![kept(table.bread, 2, 3)];
        let turn = decide(&actor, &content);
        assert_eq!(turn.action, Action::RestToHeal { hours: 6 });
        assert_eq!(turn.acts.iter().filter(|act| matches!(act, Act::Consume { kind, .. } if *kind == table.bread)).count(), 1);
        actor.me.nerve.collapse_until = Some(actor.time.day + 7);
        let turn = decide(&actor, &content);
        assert_eq!(turn.action, Action::Rest { hours: 6 });
        assert_eq!(turn.acts.iter().filter(|act| matches!(act, Act::Consume { kind, .. } if *kind == table.bread)).count(), 1);
        actor.me.nerve.collapse_until = None;
        actor.me.hp = actor.me.hp_max;
        actor.me.fatigue = 0;
        actor.me.injuries = vec![hurt(2, Some("fracture"), true, false)];
        content.medicine.quality_step = 1;
        let turn = decide(&actor, &content);
        assert!(matches!(turn.action, Action::Treat { .. }));
        assert_eq!(turn.acts.iter().filter(|act| matches!(act, Act::Consume { kind, .. } if *kind == table.bread)).count(), 1);
    }

    #[test]
    fn whoever_has_nothing_in_them_eats_the_best_they_can_sensibly_afford_and_buys_for_the_road() {
        let (content, table) = laid();
        // A twentieth of a hundred col buys the bread, and two more of it are kept by.
        let poor = at_the_table(&content, &table);
        assert_eq!(offered(&poor, &content), [Candidate { score: 600, acts: vec![buy(&table, table.bread, 3), eat(table.bread, 2)], action: None }]);
        // With a thousand the house's chowder is within reach; bread is still what goes in the pack.
        let mut rich = at_the_table(&content, &table);
        rich.me.col = 1000;
        assert_eq!(offered(&rich, &content)[0].acts, [buy(&table, table.chowder, 1), eat(table.chowder, 3), buy(&table, table.bread, 2)]);
        // Eaten at the last meal, it gives way to something else, unless it is the dish of home to someone homesick.
        rich.me.larder.last_meals = vec![table.chowder];
        assert_eq!(offered(&rich, &content)[0].acts, [buy(&table, table.bread, 3), eat(table.bread, 2)]);
        rich.me.conditions = vec![holding(table.homesick, 300)];
        assert_eq!(offered(&rich, &content)[0].acts[..2], [buy(&table, table.chowder, 1), eat(table.chowder, 3)]);
        // Nothing is paid for that an agreement already made needs.
        rich.me.conditions.clear();
        rich.me.larder.last_meals.clear();
        rich.commitments = vec![CommitmentStatus { id: CommitmentId(0), proposer: PlayerId(1), recipient: rich.me.id, proposal: Proposal::Friend, state: CommitmentState::Accepted,
            obligations: vec![ObligationStatus { player: rich.me.id, duty: ObligationDuty::Give { goods: Bundle { goods: vec![Good::Col { amount: 900 }] } }, state: ObligationState::Pending }], offered_items: Vec::new(), window: None, location: None }];
        assert_eq!(offered(&rich, &content)[0].acts, [buy(&table, table.bread, 3), eat(table.bread, 2)], "a hundred col are free");
        rich.me.col = 902;
        assert_eq!(offered(&rich, &content), [], "and with two free there is nothing to be had");
        // Supper comes before a bed: all that is free buys it, whatever a night here costs.
        rich.me.col = 904;
        rich.here.inn = Some(InnQuote { fee: 97, minutes: 360 });
        assert_eq!(offered(&rich, &content)[0].acts, [buy(&table, table.bread, 1), eat(table.bread, 2)], "four free: supper, and nothing put by");
        // Bed and board for the days a person keeps back come before anything better than
        // plain fare, and before provisions: three days of two loaves and a bunk at thirty.
        let mut kept = content.clone();
        kept.leisure.day = a2_content::DayDef { keep_days: 3, meals_a_day: 2, ..Default::default() };
        kept.locations[0].inn_price = 30;
        let mut careful = at_the_table(&content, &table);
        careful.me.col = 114;
        assert_eq!(offered(&careful, &kept)[0].acts, [buy(&table, table.bread, 1), eat(table.bread, 2)], "nothing to spare: plain fare, and nothing put by");
        careful.me.col = 1114;
        assert_eq!(offered(&careful, &kept)[0].acts, [buy(&table, table.chowder, 1), eat(table.chowder, 3), buy(&table, table.bread, 2)], "a thousand to spare");
    }

    #[test]
    fn what_is_in_the_pantry_is_eaten_before_its_like_is_bought() {
        let (content, table) = laid();
        let mut actor = at_the_table(&content, &table);
        actor.me.larder.pantry = vec![kept(table.bread, 2, 3)];
        assert_eq!(offered(&actor, &content), [Candidate { score: 600, acts: vec![eat(table.bread, 2)], action: None }], "and two are still kept by");
        // Away from any shop the pantry is all there is.
        actor.here.vendors.clear();
        actor.me.larder.pantry = vec![kept(table.bread, 1, 1), kept(table.chowder, 4, 1)];
        assert_eq!(offered(&actor, &content)[0].acts, [eat(table.chowder, 4)]);
        actor.me.larder.pantry.clear();
        assert_eq!(offered(&actor, &content), []);
    }

    #[test]
    fn someone_fed_eats_again_only_when_a_fight_would_outlast_the_meal() {
        let (content, table) = laid();
        let mut actor = provided(&content, &table);
        assert_eq!(offered(&actor, &content), []);
        actor.me.conditions = vec![holding(table.fed, 100)];
        assert_eq!(offered(&actor, &content), [], "an hour and a half of it left, and nothing planned");
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: actor.me.id, members: vec![actor.me.id, PlayerId(1)], next_action: None });
        assert_eq!(offered(&actor, &content)[0].acts[..1], [eat(table.bread, 2)]);
        actor.me.conditions = vec![holding(table.fed, 121)];
        assert_eq!(offered(&actor, &content), [], "more than the margin left");
        // Short of provisions at a shop, someone fed only stocks up.
        let mut fed = at_the_table(&content, &table);
        fed.me.conditions = vec![holding(table.fed, 500)];
        assert_eq!(offered(&fed, &content), [Candidate { score: 300, acts: vec![buy(&table, table.bread, 2)], action: None }]);
    }

    #[test]
    fn only_the_hungry_eat_something_raw_and_never_what_might_turn_on_them() {
        let (content, table) = laid();
        let mut actor = view();
        actor.me.larder.pantry = vec![kept(table.loin, 2, 1), kept(table.cress, 2, 1)];
        actor.me.conditions = vec![holding(table.peckish, 100)];
        assert_eq!(offered(&actor, &content), []);
        actor.me.conditions = vec![holding(table.hungry, 100)];
        assert_eq!(offered(&actor, &content), [Candidate { score: 600, acts: vec![eat(table.cress, 2)], action: None }]);
        actor.me.larder.pantry.remove(1);
        assert_eq!(offered(&actor, &content), []);
    }

    #[test]
    fn a_morning_cup_is_for_the_regular_and_whoever_is_in_want_of_one_takes_it_at_any_hour() {
        let (content, table) = laid();
        let cup = [Candidate { score: 300, acts: vec![buy(&table, table.coffee, 1), eat(table.coffee, 2)], action: None }];
        let mut actor = provided(&content, &table);
        actor.time = Clock { day: 1, minute_of_day: 400 };
        actor.me.conditions = vec![holding(table.fed, 5000)];
        assert_eq!(offered(&actor, &content), [], "no habit and no ambition");
        actor.me.habits = vec![HabitStatus { kind: table.caffeine, level: 300 }];
        assert_eq!(offered(&actor, &content), cup, "a regular pays what it costs");
        actor.me.conditions.push(holding(table.alert, 5000));
        assert_eq!(offered(&actor, &content), [], "never a second while the first lasts");
        actor.me.conditions.pop();
        actor.time.minute_of_day = 800;
        assert_eq!(offered(&actor, &content), [], "the morning is over");
        actor.me.conditions.push(holding(table.withdrawal, 5000));
        assert_eq!(offered(&actor, &content), cup);
        // A cup already in the pantry is the one drunk.
        actor.me.larder.pantry.push(kept(table.coffee, 4, 1));
        assert_eq!(offered(&actor, &content)[0].acts, [eat(table.coffee, 4)]);
    }

    /// Provided for, of age, with a thousand col, at the table as its evening session
    /// begins, where an evening's ease matters 3,000 and each point of stress 60.
    fn evening_at_the_table() -> (Content, Table, Observation) {
        let (mut content, table) = laid();
        content.locations[0].tavern_sessions = vec![(1140, 1260)];
        content.leisure.evening_from = 1080;
        content.leisure.evening_urge = 3000;
        content.leisure.urge_per_stress = 60;
        let id = VerbId(u16::try_from(content.verbs.len()).unwrap());
        content.verbs.push(VerbDef { id, name: "hang-out".into(), kind: VerbKind::Action, resolver: "hang-out".into(), describe: "Hang out".into(), min_minutes: 1, max_minutes: 240, fatigue_per_hour: 0, learns: Vec::new(), chronicles: Vec::new() });
        let mut actor = provided(&content, &table);
        actor.time.minute_of_day = 1150;
        actor.me.conditions = vec![holding(table.fed, 5000)];
        actor.me.col = 1000;
        (content, table, actor)
    }
    fn round(table: &Table, kind: ItemKindId, grade: u8, qty: u16) -> Vec<Act> { std::iter::once(buy(table, kind, qty)).chain((0..qty).map(|_| eat(kind, grade))).collect() }

    #[test]
    fn packed_evening_serving_limit_changes_the_consumed_round() {
        let (mut content, table, mut actor) = evening_at_the_table();
        actor.me.stress = 40;
        actor.me.col = 40;
        let baseline = offered(&actor, &content);
        assert_eq!(baseline[0].acts, round(&table, table.beer, 2, 8));
        content.agent_scoring.evening_drink_servings = 1;
        let limited = offered(&actor, &content);
        assert_eq!(limited[0].acts.iter().filter(|act| matches!(act, Act::Consume { .. })).count(), 1);
        assert!(matches!(limited[0].acts.first(), Some(Act::Buy { qty: 1, .. })));
        assert_eq!(limited[0].action, Some(Action::HangOut { slot: 0 }));
        assert!(limited[0].acts.len() + 1 <= MAX_ACTS_PER_TURN);
    }

    #[test]
    fn the_strained_drink_to_be_drunk_the_sociable_until_tipsy_and_the_rest_not_at_all() {
        let (content, table, mut actor) = evening_at_the_table();
        assert_eq!(offered(&actor, &content), [], "at ease, and no more sociable than most");
        actor.me.stress = 40;
        assert_eq!(offered(&actor, &content), [Candidate { score: 5400, acts: round(&table, table.ale, 2, 4), action: Some(Action::HangOut { slot: 0 }) }], "four ales: the cheapest round that will do it, and it matters as any ease does to someone that strained of an evening");
        actor.me.larder.drunk_today = 700;
        assert_eq!(offered(&actor, &content)[0].acts, round(&table, table.beer, 2, 3), "three small beers more do it");
        actor.me.larder.drunk_today = 0;
        actor.me.stress = 0;
        actor.mind.traits[1].value = Permille::new(600);
        assert_eq!(offered(&actor, &content), [Candidate { score: 300, acts: round(&table, table.cider, 3, 1), action: None }], "for the company, one of the house's cider, the better drink, in passing: the evening goes on as it would have");
        // Where no drink is the house's own, one ale is taken before three small beers at the same price.
        let mut plain = content.clone();
        plain.towns.clear();
        assert_eq!(offered(&actor, &plain)[0].acts, round(&table, table.ale, 2, 1));
        // The habit past its tolerance drinks without being sociable, and it takes more.
        actor.mind.traits[1].value = Permille::new(500);
        actor.me.habits = vec![HabitStatus { kind: table.alcohol, level: 400 }];
        assert_eq!(offered(&actor, &content)[0].acts, round(&table, table.cider, 3, 2), "tipsy is at a quarter of fifteen hundred");
        // For the company an evening's drink is worth a tenth of what is spare and no more.
        actor.me.col = 160;
        assert_eq!(offered(&actor, &content)[0].acts, round(&table, table.beer, 2, 4), "sixteen col: four small beers");
        actor.me.col = 150;
        assert_eq!(offered(&actor, &content), [], "and fifteen buy no round that would do");
        // The strained pay what it takes of what is spare.
        actor.me.habits.clear();
        actor.me.stress = 40;
        actor.me.col = 48;
        assert_eq!(offered(&actor, &content)[0].acts, round(&table, table.ale, 2, 4));
        actor.me.col = 40;
        assert_eq!(offered(&actor, &content)[0].acts, round(&table, table.beer, 2, 8), "small beer all evening, which will not quite do it, when forty col buy nothing that would");
        actor.me.col = 30;
        assert_eq!(offered(&actor, &content), [], "and at thirty, nothing");
        // Whoever is in want of it sits down for a round though at ease, and drinks until tipsy.
        actor.me.stress = 0;
        actor.me.col = 200;
        actor.me.conditions.push(holding(table.craving, 5000));
        assert_eq!(offered(&actor, &content), [Candidate { score: 3000, acts: round(&table, table.cider, 3, 1), action: Some(Action::HangOut { slot: 0 }) }]);
        // What is in the pantry is drunk first when it will do.
        actor.me.conditions.pop();
        actor.me.stress = 40;
        actor.me.col = 400;
        actor.me.larder.pantry.push(kept(table.ale, 2, 8));
        assert_eq!(offered(&actor, &content)[0].acts, vec![eat(table.ale, 2); 4], "four ales do it and cost nothing more");
    }

    #[test]
    fn only_the_strained_and_those_in_want_leave_what_they_had_in_hand_to_drink_and_only_for_what_matters_less() {
        let (content, table, mut actor) = evening_at_the_table();
        let plan = |step: BoundStep, utility: i32| Some(IntentionStatus { goal: 0, method: MethodId(0), step: 1, steps: [BoundStep::Action(Action::Wait { minutes: 1 }), step].into(), last_step_at: SimTime::ZERO, assumptions: [].into(), utility, started: SimTime::ZERO, protected_until: SimTime::ZERO, failures: 0, reasons: [].into() });
        actor.mind.traits[1].value = Permille::new(900);
        actor.mind.intention = plan(BoundStep::Action(Action::Hunt { hours: 2 }), 2000);
        assert_eq!(offered(&actor, &content), [], "however sociable, with a hunt next");
        actor.mind.intention = plan(BoundStep::Action(Action::HangOut { slot: 0 }), 2000);
        assert_eq!(offered(&actor, &content), [Candidate { score: 300, acts: round(&table, table.cider, 3, 1), action: None }], "bound for the session, a drink at it");
        actor.mind.intention = plan(BoundStep::Action(Action::Hunt { hours: 2 }), 5400);
        actor.me.stress = 40;
        assert_eq!(offered(&actor, &content)[0].action, Some(Action::HangOut { slot: 0 }));
        actor.mind.intention = plan(BoundStep::Action(Action::Hunt { hours: 2 }), 5401);
        assert_eq!(offered(&actor, &content), [], "a hunt that matters more than the evening's ease is not left for it");
        actor.me.stress = 0;
        actor.me.conditions.push(holding(table.craving, 5000));
        actor.mind.intention = plan(BoundStep::Action(Action::Hunt { hours: 2 }), 3000);
        assert_eq!(offered(&actor, &content), [Candidate { score: 3000, acts: round(&table, table.cider, 3, 1), action: Some(Action::HangOut { slot: 0 }) }]);
        // An errand that only wants handing in is handed in first.
        actor.me.quests = vec![QuestStatus { quest: QuestId(0), description: String::new(), location: LocationId(0), needs: ItemRequirement { kind: table.bread, qty: 1 }, reward: table.chowder, accepted: true, completed: false }];
        actor.me.inventory = vec![InventoryEntry { item: None, kind: table.bread, qty: 1, plus: 0, durability: 0, grade: 0 }];
        assert_eq!(offered(&actor, &content), []);
    }

    #[test]
    fn nobody_under_age_already_drunk_following_another_or_away_from_an_evening_session_drinks() {
        let (content, table, mut actor) = evening_at_the_table();
        actor.me.stress = 90;
        assert!(!offered(&actor, &content).is_empty());
        let refused = |change: &dyn Fn(&mut Observation)| { let mut other = actor.clone(); change(&mut other); offered(&other, &content) };
        assert_eq!(refused(&|actor| actor.me.sheet.age = 19), []);
        assert_eq!(refused(&|actor| actor.me.conditions.push(holding(table.drunk, 5000))), []);
        assert_eq!(refused(&|actor| actor.me.larder.drunk_today = 1000), []);
        assert_eq!(refused(&|actor| actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: PlayerId(1), members: vec![actor.me.id, PlayerId(1)], next_action: None })), []);
        assert_eq!(refused(&|actor| actor.time.minute_of_day = 1100), [], "the session has not begun");
        let mut noon = content.clone();
        noon.locations[0].tavern_sessions = vec![(720, 780)];
        actor.time = Clock { day: 1, minute_of_day: 730 };
        assert_eq!(offered(&actor, &noon), [], "a midday session is no evening");
    }

    #[test]
    fn a_meal_and_an_evening_are_one_turn_and_daily_life_takes_both() {
        let (content, table, mut actor) = evening_at_the_table();
        actor.me.stress = 40;
        actor.me.conditions.clear();
        let supper = vec![buy(&table, table.chowder, 1), eat(table.chowder, 3)];
        let drinks = round(&table, table.ale, 2, 4);
        assert_eq!(offered(&actor, &content), [Candidate { score: 600, acts: supper.clone(), action: None }, Candidate { score: 5400, acts: drinks.clone(), action: Some(Action::HangOut { slot: 0 }) }]);
        let mut content = content;
        let mut acts = Vec::new();
        let subject = subjective(&actor, &mut content);
        assert_eq!(super::super::upkeep(&Deliberation::new(&subject, &content), &content, &mut acts, true), Some(Action::HangOut { slot: 0 }));
        assert_eq!(acts, [drinks, supper.clone()].concat());
        // Someone who follows another eats, and leaves the evening to whoever leads.
        let mut acts = Vec::new();
        assert_eq!(super::super::upkeep(&Deliberation::new(&subject, &content), &content, &mut acts, false), None);
        assert_eq!(acts, supper);
    }

    #[test]
    fn a_dish_served_by_someone_is_worth_what_a_shop_would_charge_for_one_as_good() {
        let (mut content, table) = laid();
        content.items[table.chowder.index()].buy_price = 20;
        content.angling.worth_by_grade = [700, 1000, 1300, 1700, 2500];
        let worth = |actor: &Observation, grade: u8, qty: u16| { let mut content = content.clone(); served_value(&subjective(actor, &mut content), &content, table.chowder, grade, qty) };
        let mut actor = view();
        assert_eq!((worth(&actor, 2, 1), worth(&actor, 4, 1)), (20, 34), "the shop's price, by how good it is");
        assert_eq!(worth(&actor, 2, 5), 60, "three are eaten and put by; the rest are nothing to them");
        // Someone who keeps as good by them wants none; plain bread in the pack does not stand in for a good stew.
        actor.me.larder.pantry = vec![kept(table.bread, 2, 3)];
        assert_eq!((worth(&actor, 2, 1), worth(&actor, 3, 1)), (0, 26));
        // An exchange that asks less than the shop does is one the eater gains by.
        let offer = |price: u32| Proposal::Exchange { give: Bundle { goods: vec![Good::Graded { kind: table.chowder, grade: 3, qty: 1 }] }, want: Bundle { goods: vec![Good::Col { amount: price }] }, at: LocationId(0), window: Window { start: SimTime::ZERO, end: SimTime(60) } };
        let gain = |price: u32| { let mut content = content.clone(); crate::agent::proposal_value(&subjective(&actor, &mut content), &content, &offer(price)) };
        assert!(gain(20) > 0 && gain(26) == 0 && gain(30) < 0);
    }

    #[test]
    fn someone_drunk_agrees_to_what_they_would_have_refused_and_the_reasons_say_why() {
        let (mut content, table) = laid();
        content.tuning.proposal_threshold = 600;
        let mut actor = view();
        actor.inbox.push(InboxMessage { id: MessageId(0), from: PlayerId(1), time: SimTime::ZERO, content: MessageContent::Proposal(Proposal::PartyInvite), via: None, appeal: 0 });
        let sober = trace(&actor, &content).proposals.remove(0);
        assert!(!sober.accept && sober.terms.is_empty());
        actor.me.conditions = vec![holding(table.tipsy, 5000)];
        assert!(!trace(&actor, &content).proposals[0].accept, "tipsy is not drunk");
        actor.me.conditions = vec![holding(table.drunk, 5000)];
        let drunk = trace(&actor, &content).proposals.remove(0);
        assert!(drunk.accept);
        assert_eq!(drunk.terms, [Reason { reference: ReasonRef::Condition(table.drunk), weight: 200 }]);
        assert_eq!(drunk.utility, sober.utility + 200);
    }
}
