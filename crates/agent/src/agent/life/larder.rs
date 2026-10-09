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
use a2_protocol::{Act, Action, BoundStep, Failure, Reason, ReasonRef};
use super::{ease_urge, means, outweighs, Candidate};
use crate::agent::Deliberation;
use a2_model::reckon::{drunk_at, sold_grade};
use crate::view::AgentView;

mod feast;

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
/// An ingredient that is safe to eat as it is: nothing it carries turns on the eater, and it is
/// no seasoning or bait.
fn safe_raw(view: &AgentView<'_>, content: &Content, kind: ItemKindId) -> bool {
    content.items[kind.index()].kind == ItemKind::Ingredient && content.hazard(kind).is_none() && !knows_harm(view, content, kind)
        && content.ingredients.iter().any(|raw| raw.item == kind && !matches!(raw.group, FoodGroup::Spice | FoodGroup::Bait))
}
/// Whether the person holds that eating a thing harms: it is a double of something harmless, or a
/// dish cooked of one, and they have been made ill by it or told so, and are sure enough to act on it.
/// Having taken it for the harmless thing is not knowing otherwise.
pub(in crate::agent) fn knows_harm(view: &AgentView<'_>, content: &Content, kind: ItemKindId) -> bool {
    let Some(double) = content.countryside.finds.iter().filter_map(|find| find.lookalike.as_ref()).find(|double| double.item == kind || double.cooked_as == kind) else { return false; };
    super::super::belief(view, content, a2_content::runtime::FactName::IngredientHarm, u32::from(double.item.0), 0)
        .is_some_and(|held| held.value == 1 && held.confidence.get() >= content.tuning.assumption_confidence)
}
/// How many servings of food that travels a person has by them: dishes that keep, and
/// ingredients that are safe eaten raw. A meal cooked to be eaten at once is not among them.
pub(in crate::agent) fn carried_food(view: &AgentView<'_>, content: &Content) -> u32 {
    view.me.larder.pantry.iter().filter(|held| content.nonperishable(held.kind) || safe_raw(view, content, held.kind)).map(|held| u32::from(held.qty)).sum()
}
/// Whether eating a dish where the person stands would soothe a passing response they hold: it is
/// a comfort for one of their marks, and this is a town's table.
pub(in crate::agent) fn soothes_me(view: &AgentView<'_>, content: &Content, dish: ItemKindId) -> bool {
    content.comfort_table(view.me.location) && content.soothes(dish).any(|row| view.me.nerve.marks.iter().any(|mark| mark.kind == row.mark))
}
/// Whether the person remembers a dish for something that is live for them now: it was cooked with
/// someone they mourn, or it was the first meal after a boss fell and they are in a raid again.
pub(in crate::agent) fn remembers(view: &AgentView<'_>, dish: ItemKindId) -> bool {
    let cook_off = view.here.life.leisure.cook_off.as_ref().is_some_and(|open| !open.entered);
    view.me.larder.remembered.iter().any(|meal| meal.dish == dish && a2_model::reckon::memory_live(&meal.memory, &view.me.nerve.losses, view.me.raid.is_some(), cook_off))
}
/// Whether the recipe was handed down to the person by family who stand with them now: cooking it
/// is cooking for them.
fn for_the_one_who_taught_it(view: &AgentView<'_>, recipe: RecipeId) -> bool {
    view.me.making.handed_down.iter().any(|handed| handed.recipe == recipe && view.here.players.iter().any(|player| player.player == handed.from))
}
/// Whether the person is about to leave a safe place for the wild: the next step of their plan,
/// or of their company's, goes out of it.
pub(in crate::agent) fn departing(view: &AgentView<'_>, content: &Content) -> bool {
    if !content.locations[view.me.location.index()].safe { return false; }
    let out = |action: &Action| matches!(action, Action::Travel { to } if !content.locations[to.index()].safe);
    view.mind.intention.as_ref().and_then(|intention| intention.steps.get(usize::from(intention.step))).is_some_and(|step| matches!(step, BoundStep::Action(action) | BoundStep::Repeat { action, .. } if out(action)))
        || view.me.party.as_ref().and_then(|party| party.next_action.as_ref()).is_some_and(out)
        || view.me.raid.as_ref().and_then(|raid| raid.next_action.as_ref()).is_some_and(out)
}

/// Whether the person is with others to fight, or the next thing they mean to do may
/// come to one.
fn fight_ahead(view: &AgentView<'_>) -> bool {
    view.me.party.is_some() || view.me.raid.is_some() || view.mind.intention.as_ref().and_then(|intention| intention.steps.get(usize::from(intention.step)))
        .is_some_and(|step| matches!(step, BoundStep::Action(action) | BoundStep::Repeat { action, .. } if matches!(action, Action::Hunt { .. } | Action::FightBoss | Action::Explore)))
}

/// How much of the last meal is left, in minutes; whether it has worn off, or will before a
/// fight is over; and whether the person is about to set out and a meal that cannot go with
/// them would not otherwise be wasted.
fn want_a_meal(view: &AgentView<'_>, content: &Content, fare: &FareDef) -> (u32, bool, bool) {
    let now = super::super::now(view);
    let held = view.me.conditions.iter().find(|held| content.conditions[held.kind.index()].slot == Some(ConditionSlot::Meal));
    let left = held.filter(|held| held.kind == fare.fed).map_or(0, |held| held.until.0.saturating_sub(now.0));
    let worn = left == 0 || fight_ahead(view) && left <= u32::from(fare.fed_margin);
    (left, worn, !worn && left <= u32::from(fare.departure_margin) && departing(view, content))
}

/// What to eat now, if the meal has worn off or will before a fight is over, or if the person is
/// about to set out and a meal cooked to be eaten at once would not otherwise be wasted. A meal
/// cooked to be eaten at once comes before one that keeps; a dish that soothes a mark the person
/// holds comes first at a town's table, then a remembered dish whose memory is live, then a dish
/// that is home for the homesick, then one not eaten lately, then the better, among those a share of what is
/// `spare` covers; someone with nothing in them eats the cheapest all they have `free` will
/// buy. With no dish to be had, someone hungry eats something raw that carries no risk. Nothing
/// the person holds to harm is eaten, raw or cooked.
fn meal(view: &AgentView<'_>, content: &Content, fare: &FareDef, free: u32, spare: u32, cooking: bool) -> Option<Serving> {
    let held = view.me.conditions.iter().find(|held| content.conditions[held.kind.index()].slot == Some(ConditionSlot::Meal));
    let (left, worn, top_up) = want_a_meal(view, content, fare);
    if !worn && !top_up { return None; }
    // Someone who is going to cook keeps what keeps for the road; food that keeps is also what is eaten when setting out is the only time that remains.
    // A dish of something they know harms is nobody's meal, whatever it cost them to cook.
    let dishes = servings(view, content, fare, &|kind| is_dish(content, kind) && !knows_harm(view, content, kind) && (!(top_up || cooking) || content.cooked_dish(kind)));
    let homesick = holds(view, fare.homesick);
    let recent = &view.me.larder.last_meals[..view.me.larder.last_meals.len().min(usize::from(fare.last_meals))];
    let home = |serving: &Serving| homesick && serving.grade >= fare.comfort_grade
        && content.dishes.iter().find(|dish| dish.item == serving.kind).and_then(|dish| dish.home_food) == Some(view.me.sheet.comfort_food());
    let chosen = best(&dishes, |serving| (content.cooked_dish(serving.kind), soothes_me(view, content, serving.kind), remembers(view, serving.kind), home(serving), !recent.contains(&serving.kind), serving.grade), share(spare, fare.meal_budget), free, left == 0);
    chosen.or_else(|| {
        if held.map(|held| held.kind) != Some(fare.floor) { return None; }
        // Seasoning and bait are nobody's supper, however hungry.
        view.me.larder.pantry.iter().find(|held| safe_raw(view, content, held.kind)).map(|held| Serving { kind: held.kind, grade: held.grade, price: 0, vendor: None, qty: held.qty })
    })
}

/// Whether the last turn failed in a way that cooking, or buying what it needs, may have: a person
/// does not try again at once what they could not do.
fn cooking_failed(view: &AgentView<'_>) -> bool {
    view.failures.iter().any(|failure| matches!(failure, Failure::MissingItems | Failure::InsufficientCol | Failure::NoRoom | Failure::NotAllowedHere | Failure::MissingSkill | Failure::InvalidParams | Failure::NotAtLocation))
}

/// For a person whose last meal has worn off and who can be sold none, but could cook one: the
/// cooking, to be done before anything that is not an emergency, rest included, since a person
/// who is hungry does not rest or wait on their feet. Its purchases are added to `acts`.
pub(in crate::agent) fn cook_first(view: &Deliberation, content: &Content, acts: &mut Vec<Act>) -> Option<Action> {
    let fare = content.fare.as_ref()?;
    if view.me.nerve.unfed_until.is_some() || cooking_failed(view) { return None; }
    let purse = means(view, content);
    let (free, spare) = (purse.free, purse.spare());
    if !want_a_meal(view, content, fare).1 { return None; }
    let (cook, ..) = cook_a_meal(view, content, fare, free, spare)?;
    if meal(view, content, fare, free, spare, true).is_some() || acts.len() + cook.acts.len() > a2_protocol::MAX_ACTS_PER_TURN { return None; }
    acts.extend(cook.acts);
    Some(cook.action)
}

/// The cheapest meal cooked to be eaten at once that this person can lay in the makings for and
/// cook where they stand, for a hungry person with none to be had (one that soothes a mark they hold
/// before any other, then a remembered dish whose memory is live, then one family handed down to
/// them when that one is here to eat it, and one not eaten lately before the cheapest), with how
/// much it matters: as
/// much as a meal, or as little as stocking up when they only mean to eat before setting out.
fn cook_a_meal(view: &AgentView<'_>, content: &Content, fare: &FareDef, free: u32, spare: u32) -> Option<(super::making::Cooking, i32, bool)> {
    let (_, worn, top_up) = want_a_meal(view, content, fare);
    if !worn && !top_up { return None; }
    let allowance = if worn { free } else { share(spare, fare.meal_budget) };
    let cook = super::making::cookings(view, content, allowance, &|recipe| super::making::makes_dish(content, recipe, false)).into_iter()
        .min_by_key(|cooking| (!soothes_me(view, content, cooking.dish), !remembers(view, cooking.dish), !matches!(cooking.action, Action::Make { recipe, .. } if for_the_one_who_taught_it(view, recipe)), view.me.larder.last_meals.iter().take(usize::from(fare.last_meals)).any(|meal| *meal == cooking.dish), cooking.cost, std::cmp::Reverse(cooking.servings)))?;
    Some((cook, i32::from(if worn { fare.eat_score } else { fare.cup_score }), worn))
}
/// Food that keeps, cooked to be taken: for someone setting out with fewer servings of food that
/// travels than they keep for the road, the cheapest by the serving that they can make here out of
/// what they have to spare.
fn pack_rations(view: &AgentView<'_>, content: &Content, fare: &FareDef, spare: u32) -> Option<super::making::Cooking> {
    if !departing(view, content) || carried_food(view, content) >= u32::from(fare.reserve_meals) { return None; }
    super::making::cookings(view, content, spare, &|recipe| super::making::makes_dish(content, recipe, true)).into_iter()
        .min_by_key(|cooking| (cooking.cost.div_ceil(cooking.servings.max(1)), std::cmp::Reverse(cooking.servings), cooking.cost))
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
    // Someone with a meal to eat and none to be had cooks one, if they can lay in the makings and have a fire.
    // A meal that has worn off is not put off for a plan, whatever the plan is worth, though a promise is kept
    // unless the person is already hungry: someone who has gone without that long does not wait on a promise to eat.
    // If the cooking cannot be done now, what keeps is eaten instead.
    let cooking = if cooking_failed(view) { None } else { cook_a_meal(view, content, fare, free, spare) }.filter(|(cook, score, worn)| {
        if *worn { holds(view, fare.floor) || super::may_interrupt(view, content, &cook.action) } else { outweighs(view, content, *score, &cook.action) }
    });
    let eaten = meal(view, content, fare, free, spare, cooking.is_some());
    if let Some(dish) = eaten { dish.take(1, &mut acts); spend(dish.price, &mut free, &mut spare); score = i32::from(fare.eat_score); }
    if let Some(drink) = cup(view, content, fare, free, spare) { drink.take(1, &mut acts); spend(drink.price, &mut free, &mut spare); score = score.max(i32::from(fare.cup_score)); }
    let mut found = Vec::new();
    if !acts.is_empty() { found.push(Candidate { score, acts, action: None }); }
    if eaten.is_none() && let Some((cook, score, _)) = cooking {
        let action = cook.action.clone();
        found.push(Candidate { score, acts: cook.acts, action: Some(action) });
    }
    // Setting out short of food that keeps, someone cooks some to take.
    if !cooking_failed(view) && let Some(cook) = pack_rations(view, content, fare, spare) {
        let (score, action) = (i32::from(fare.eat_score), cook.action.clone());
        if outweighs(view, content, score, &action) { found.push(Candidate { score, acts: cook.acts, action: Some(action) }); }
    }
    // A feast day's cook-off is entered, or cooked for, while it is open.
    found.extend(feast::candidates(view, content, spare, cooking_failed(view)));
    found.extend(evening(view, content, fare, free, spare));
    found
}

/// How many more servings of a thing to eat or drink the person would keep by them if
/// they were to be had: food that keeps and ingredients safe to eat raw up to what is kept
/// for the road, and one cup for someone who takes a cup of a morning and has none by. A meal
/// cooked to be eaten at once is not kept by anyone, and nothing else is bought to be kept.
pub(in crate::agent) fn would_keep(view: &AgentView<'_>, content: &Content, kind: ItemKindId) -> u32 {
    let Some(fare) = content.fare.as_ref() else { return 0; };
    let kept = |class: ItemKind| view.me.larder.pantry.iter().filter(|held| content.items[held.kind.index()].kind == class).map(|held| u32::from(held.qty)).sum::<u32>();
    match content.items[kind.index()].kind {
        ItemKind::Food if content.nonperishable(kind) => u32::from(fare.reserve_meals).saturating_sub(carried_food(view, content)),
        ItemKind::Ingredient if safe_raw(view, content, kind) => u32::from(fare.reserve_meals).saturating_sub(carried_food(view, content)),
        ItemKind::Drink if content.drinks.iter().any(|drink| drink.item == kind && drink.kind == DrinkKind::Stimulant) => {
            let takes = habit_level(view, fare.caffeine) >= fare.cup_habit || super::super::trait_value(view, content, TraitName::Ambition) >= i32::from(fare.cup_ambition);
            u32::from(takes && kept(ItemKind::Drink) == 0)
        }
        _ => 0,
    }
}

/// What dishes served to the person by someone else are worth to them: what a shop would
/// charge for as many of a dish that good as they would eat, and nothing for the rest. A meal
/// cooked to be eaten at once is one serving at the table it was served at; food that keeps is
/// as many as they would put by and eat. A cook's dish is chosen over the shop's when it is
/// asked less for.
pub(in crate::agent) fn served_value(view: &AgentView<'_>, content: &Content, kind: ItemKindId, grade: u8, qty: u16) -> i64 {
    let Some(fare) = content.fare.as_ref() else { return 0; };
    let wanted = if content.cooked_dish(kind) { u32::from(qty).min(1) } else {
        let kept: u32 = view.me.larder.pantry.iter().filter(|held| content.nonperishable(held.kind) && held.grade >= grade).map(|held| u32::from(held.qty)).sum();
        (u32::from(fare.reserve_meals) + 1).saturating_sub(kept).min(u32::from(qty))
    };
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
    fn whoever_has_nothing_in_them_eats_the_best_they_can_sensibly_afford_and_buys_nothing_to_keep() {
        let (content, table) = laid();
        // A twentieth of a hundred col buys the bread, and a meal cooked to be eaten at once is not kept by.
        let poor = at_the_table(&content, &table);
        assert_eq!(offered(&poor, &content), [Candidate { score: 600, acts: vec![buy(&table, table.bread, 1), eat(table.bread, 2)], action: None }]);
        // With a thousand the house's chowder is within reach; nothing is bought to put by.
        let mut rich = at_the_table(&content, &table);
        rich.me.col = 1000;
        assert_eq!(offered(&rich, &content)[0].acts, [buy(&table, table.chowder, 1), eat(table.chowder, 3)]);
        // Eaten at the last meal, it gives way to something else, unless it is the dish of home to someone homesick.
        rich.me.larder.last_meals = vec![table.chowder];
        assert_eq!(offered(&rich, &content)[0].acts, [buy(&table, table.bread, 1), eat(table.bread, 2)]);
        rich.me.conditions = vec![holding(table.homesick, 300)];
        assert_eq!(offered(&rich, &content)[0].acts[..2], [buy(&table, table.chowder, 1), eat(table.chowder, 3)]);
        // Nothing is paid for that an agreement already made needs.
        rich.me.conditions.clear();
        rich.me.larder.last_meals.clear();
        rich.commitments = vec![CommitmentStatus { id: CommitmentId(0), proposer: PlayerId(1), recipient: rich.me.id, proposal: Proposal::Friend, state: CommitmentState::Accepted,
            obligations: vec![ObligationStatus { player: rich.me.id, duty: ObligationDuty::Give { goods: Bundle { goods: vec![Good::Col { amount: 900 }] } }, state: ObligationState::Pending }], offered_items: Vec::new(), window: None, location: None }];
        assert_eq!(offered(&rich, &content)[0].acts, [buy(&table, table.bread, 1), eat(table.bread, 2)], "a hundred col are free");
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
        assert_eq!(offered(&careful, &kept)[0].acts, [buy(&table, table.chowder, 1), eat(table.chowder, 3)], "a thousand to spare");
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
        // A meal that cannot be taken away is not bought to be kept by: someone fed, at a shop, buys nothing.
        let mut fed = at_the_table(&content, &table);
        fed.me.conditions = vec![holding(table.fed, 500)];
        assert_eq!(offered(&fed, &content), []);
    }

    /// Where nobody sells a meal: a grocer's flour, a fire with no fee, a plain recipe for bread and a
    /// ration that keeps, and the town's tavern with nothing cooked on its shelves.
    fn with_a_fire(content: &Content, table: &Table) -> (Content, Observation, ItemKindId, [RecipeId; 2]) {
        use a2_content::{DishDef, FoodGroup, IngredientDef, IngredientNeed, Made, Origin, RecipeDef, Station};
        let mut content = content.clone();
        let add = |content: &mut Content, name: &str, kind: ItemKind| {
            let id = ItemKindId(u16::try_from(content.items.len()).unwrap());
            content.items.push(a2_content::ItemKindDef { id, name: name.into(), kind, rarity: a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 4, sell_price: 1, weapon_type: None, armor_slot: None });
            id
        };
        let flour = add(&mut content, "Flour", ItemKind::Ingredient);
        content.ingredients.push(IngredientDef { item: flour, group: FoodGroup::Grain, from: Origin::Shop(None) });
        content.hazards.push(a2_content::HazardDef { item: flour, condition: table.hungry, chance: None, prepare: None });
        let rusk = add(&mut content, "Rusk", ItemKind::Food);
        content.dishes.push(DishDef { item: rusk, savour: FoodGroup::Grain, price: None, home_food: None, genuine: false, keeps: true });
        content.skills.push(a2_content::SkillDef { id: SkillId(3), name: "cooking".into() });
        let mut recipes = [RecipeId(0); 2];
        for (at, (name, makes, minutes)) in [("bannock", table.bread, 30), ("rusks", rusk, 60)].into_iter().enumerate() {
            recipes[at] = RecipeId(u16::try_from(content.recipes.len()).unwrap());
            content.recipes.push(RecipeDef { id: recipes[at], name: name.into(), craft: SkillId(3), station: Station::Campfire, tier: a2_content::ItemRarity::Common, makes: Made::Item(makes), quantity: 1, difficulty: 0, minutes, fuel: Vec::new(), parts: Vec::new(), keys: Vec::new(),
                ingredients: vec![(IngredientNeed::Item(flour), 2)], servings: Some(3), batch_days: 0, ages: false, needs_cask: false });
        }
        content.vendors[table.tavern.index()].stock.retain(|stock| stock.item != table.bread && stock.item != table.chowder);
        let mut actor = view();
        let grocer = VendorId(u16::try_from(content.vendors.len()).unwrap());
        actor.here.vendors = vec![VendorStatus { vendor: grocer, stock: vec![VendorStock { kind: flour, buy_price: 4, sell_price: 1 }], buyback: Vec::new(), services: Vec::new() }];
        actor.here.life.stations = vec![StationQuote { station: a2_base::Station::Campfire, fee: 0, shift: 0 }];
        (content, actor, flour, recipes)
    }
    fn make(recipe: RecipeId) -> Option<Action> { Some(Action::Make { recipe, item: None, patient: None, commission: None }) }
    /// A plan whose next step is a walk to somewhere out of the town's safety.
    fn setting_out(content: &mut Content, actor: &mut Observation) {
        content.locations[1].safe = false;
        content.fare.as_mut().unwrap().eat_score = 5000;
        actor.mind.intention = Some(IntentionStatus { goal: 0, method: MethodId(0), step: 0, steps: [BoundStep::Action(Action::Travel { to: LocationId(1) })].into(), last_step_at: SimTime::ZERO, assumptions: [].into(), utility: 2000, started: SimTime::ZERO, protected_until: SimTime::ZERO, failures: 0, reasons: [].into() });
    }

    #[test]
    fn a_hungry_person_with_no_meal_to_be_had_buys_the_makings_and_cooks_plain_fare_whoever_they_are() {
        let (content, table) = laid();
        let (content, actor, flour, [bannock, _]) = with_a_fire(&content, &table);
        let grocer = actor.here.vendors[0].vendor;
        assert_eq!(offered(&actor, &content), [Candidate { score: 600, acts: vec![Act::Buy { vendor: grocer, item: flour, qty: 2 }], action: make(bannock) }], "buy the flour and cook the bannock, craft or no");
        // What they hold is not bought again, and what they cannot pay for is not tried.
        let mut stocked = actor.clone();
        stocked.me.larder.pantry = vec![kept(flour, 2, 1)];
        assert_eq!(offered(&stocked, &content)[0].acts, [Act::Buy { vendor: grocer, item: flour, qty: 1 }]);
        stocked.me.larder.pantry = vec![kept(flour, 2, 2)];
        assert_eq!(offered(&stocked, &content)[0].acts, []);
        let mut broke = actor.clone();
        broke.me.col = 7;
        assert_eq!(offered(&broke, &content), [], "eight col of flour to a person with seven");
        // Having eaten, they do not; and where the fire is not theirs to use there is nothing to cook at.
        let mut fed = actor.clone();
        fed.me.conditions = vec![holding(table.fed, 500)];
        assert_eq!(offered(&fed, &content), []);
        let mut cold = actor.clone();
        cold.here.life.stations.clear();
        assert_eq!(offered(&cold, &content), []);
        // After a failure they do not try the same thing again.
        let mut failed = actor.clone();
        failed.failures = vec![Failure::MissingItems];
        assert_eq!(offered(&failed, &content), []);
    }

    #[test]
    fn two_alike_but_for_a_passing_mark_cook_and_eat_differently_and_only_the_marked_take_the_comfort() {
        use a2_content::{DishDef, FoodGroup, IngredientNeed, Made, RecipeDef, SoothingDef, Station};
        let (content, table) = laid();
        let (mut content, actor, flour, [bannock, _]) = with_a_fire(&content, &table);
        let toast = ItemKindId(u16::try_from(content.items.len()).unwrap());
        content.items.push(a2_content::ItemKindDef { id: toast, name: "Sweet Toast".into(), kind: ItemKind::Food, rarity: a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 6, sell_price: 1, weapon_type: None, armor_slot: None });
        content.dishes.push(DishDef { item: toast, savour: FoodGroup::Sweet, price: None, home_food: None, genuine: false, keeps: false });
        let toasting = RecipeId(u16::try_from(content.recipes.len()).unwrap());
        content.recipes.push(RecipeDef { id: toasting, name: "toast".into(), craft: SkillId(3), station: Station::Campfire, tier: a2_content::ItemRarity::Common, makes: Made::Item(toast), quantity: 1, difficulty: 0, minutes: 30, fuel: Vec::new(), parts: Vec::new(), keys: Vec::new(),
            ingredients: vec![(IngredientNeed::Item(flour), 3)], servings: Some(2), batch_days: 0, ages: false, needs_cask: false });
        let temper = TraitId(0);
        content.soothing.push(SoothingDef { dish: toast, mark: temper, eases: 6 });
        let grocer = actor.here.vendors[0].vendor;
        // Alike in all but the mark a bad spell left: the one without it cooks the cheapest, the one with it the dish that soothes it.
        assert_eq!(offered(&actor, &content), [Candidate { score: 600, acts: vec![Act::Buy { vendor: grocer, item: flour, qty: 2 }], action: make(bannock) }]);
        let mut marked = actor.clone();
        marked.me.nerve.marks = vec![SheetTrait { kind: temper, level: 1 }];
        assert_eq!(offered(&marked, &content), [Candidate { score: 600, acts: vec![Act::Buy { vendor: grocer, item: flour, qty: 3 }], action: make(toasting) }]);
        // Out of a town it is no comfort: the cheapest again.
        content.towns.clear();
        assert_eq!(offered(&marked, &content)[0].action, make(bannock));
        content.towns = laid().0.towns;
        // With both in the pantry, the marked one eats the comfort and the other the plainer dish.
        let mut held = marked.clone();
        held.here.vendors.clear();
        held.me.larder.pantry = vec![kept(table.bread, 2, 1), kept(toast, 2, 1)];
        assert_eq!(offered(&held, &content)[0].acts, [eat(toast, 2)]);
        held.me.nerve.marks.clear();
        assert_eq!(offered(&held, &content)[0].acts, [eat(table.bread, 2)]);
    }

    /// The fire of `with_a_fire` and a dearer dish beside the bannock: toast, of three flour.
    fn with_toast(content: &Content, table: &Table) -> (Content, Observation, ItemKindId, RecipeId, ItemKindId, RecipeId) {
        use a2_content::{DishDef, FoodGroup, IngredientNeed, Made, RecipeDef, Station};
        let (mut content, actor, flour, [bannock, _]) = with_a_fire(content, table);
        let toast = ItemKindId(u16::try_from(content.items.len()).unwrap());
        content.items.push(a2_content::ItemKindDef { id: toast, name: "Toast".into(), kind: ItemKind::Food, rarity: a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 6, sell_price: 1, weapon_type: None, armor_slot: None });
        content.dishes.push(DishDef { item: toast, savour: FoodGroup::Sweet, price: None, home_food: None, genuine: false, keeps: false });
        let toasting = RecipeId(u16::try_from(content.recipes.len()).unwrap());
        content.recipes.push(RecipeDef { id: toasting, name: "toast".into(), craft: SkillId(3), station: Station::Campfire, tier: a2_content::ItemRarity::Common, makes: Made::Item(toast), quantity: 1, difficulty: 0, minutes: 30, fuel: Vec::new(), parts: Vec::new(), keys: Vec::new(),
            ingredients: vec![(IngredientNeed::Item(flour), 3)], servings: Some(2), batch_days: 0, ages: false, needs_cask: false });
        (content, actor, flour, bannock, toast, toasting)
    }

    #[test]
    fn two_mourners_alike_but_for_a_meal_once_cooked_with_the_dead_cook_differently() {
        let (content, table) = laid();
        let (content, actor, flour, bannock, toast, toasting) = with_toast(&content, &table);
        let grocer = actor.here.vendors[0].vendor;
        let dead = PlayerId(9);
        let loss = LossStatus { deceased: dead, learned: SimTime::ZERO, event: EventId(4), bond: 700, acute_until: 7, supported: None };
        let memory = RememberedMeal { dish: toast, memory: MealMemory::WithLoved { loved: dead }, event: EventId(2), recalled: false };
        // Both mourn the same friend; only one once cooked toast with them at the table, and only that one cooks it now.
        let mut without = actor.clone();
        without.me.nerve.losses = vec![loss.clone()];
        assert_eq!(offered(&without, &content)[0].action, make(bannock));
        let mut with = without.clone();
        with.me.larder.remembered = vec![memory.clone()];
        assert_eq!(offered(&with, &content), [Candidate { score: 600, acts: vec![Act::Buy { vendor: grocer, item: flour, qty: 3 }], action: make(toasting) }]);
        // Remembered while the friend is alive, it is only a meal.
        let mut alive = with.clone();
        alive.me.nerve.losses.clear();
        assert_eq!(offered(&alive, &content)[0].action, make(bannock));
        // The first meal after a boss fell is cooked again by someone in a raid, and not otherwise.
        let mut raider = actor.clone();
        raider.me.larder.remembered = vec![RememberedMeal { memory: MealMemory::AfterBoss { boss: BossId(0) }, ..memory }];
        assert_eq!(offered(&raider, &content)[0].action, make(bannock));
        raider.me.raid = Some(RaidStatus { id: RaidId(0), boss: BossId(1), leader: PlayerId(3), members: vec![PlayerId(3), raider.me.id], next_action: None });
        assert_eq!(offered(&raider, &content)[0].action, make(toasting));
    }

    fn standing_here(actor: &mut Observation, player: PlayerId) {
        actor.here.players.push(PerceivedPlayer { mark: Default::default(), rank: None, spouse: None, gender: a2_base::Gender::Man, age: 30, asked_turnback: false, nerve_band: 0, group: None, hurt: Default::default(), player, level: 3, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
    }

    #[test]
    fn two_alike_but_for_a_dish_family_handed_down_cook_differently_and_cook_it_for_the_one_who_taught_it() {
        let (content, table) = laid();
        let (mut content, actor, flour, bannock, _, toasting) = with_toast(&content, &table);
        // Toast that takes a cook's hand is no plain fare: a home recipe, followed without the craft only when family handed it down.
        content.recipes[toasting.index()].difficulty = 30;
        assert!(content.home_recipe(&content.recipes[toasting.index()]) && !content.plain_fare(&content.recipes[toasting.index()]));
        let grocer = actor.here.vendors[0].vendor;
        let partner = PlayerId(5);
        let mut never_taught = actor.clone();
        standing_here(&mut never_taught, partner);
        assert_eq!(offered(&never_taught, &content)[0].action, make(bannock), "the craft unslotted and nobody taught them: the bannock");
        // Handed down by the partner standing here, the toast is cooked for them, dearer as it is.
        let mut taught = never_taught.clone();
        taught.me.making.recipes = vec![toasting];
        taught.me.making.handed_down = vec![HandedDown { recipe: toasting, from: partner, event: EventId(3), hands: 1, cooked: false }];
        assert_eq!(offered(&taught, &content), [Candidate { score: 600, acts: vec![Act::Buy { vendor: grocer, item: flour, qty: 3 }], action: make(toasting) }]);
        // With the one who taught it away, the cheapest again: it is cooked for them.
        let mut alone = taught.clone();
        alone.here.players.clear();
        assert_eq!(offered(&alone, &content)[0].action, make(bannock));
    }

    #[test]
    fn a_cook_offers_family_standing_with_them_a_home_recipe_for_nothing_and_a_stranger_nothing() {
        let (content, table) = laid();
        let (mut content, mut actor, _, _, _, toasting) = with_toast(&content, &table);
        content.recipes[toasting.index()].difficulty = 30;
        actor.me.skills.push(SkillStatus { slot: 1, skill: SkillId(3), proficiency: Permille::new(300) });
        let (partner, stranger) = (PlayerId(5), PlayerId(6));
        standing_here(&mut actor, stranger);
        let lessons = |actor: &Observation, content: &Content| {
            let mut content = content.clone();
            let subject = subjective(actor, &mut content);
            super::super::making::candidates(&Deliberation::new(&subject, &content), &content).into_iter().flat_map(|candidate| candidate.acts)
                .filter_map(|act| match act { Act::Propose { to, proposal: Proposal::Lesson { recipe, fee, .. }, .. } => Some((to, recipe, fee)), _ => None }).collect::<Vec<_>>()
        };
        assert_eq!(lessons(&actor, &content), [], "a stranger is not family");
        standing_here(&mut actor, partner);
        actor.me.romance.courtships = vec![CourtshipStatus { partner, dates: 2, last_date: SimTime::ZERO, last_intimacy: None }];
        assert_eq!(lessons(&actor, &content), [(partner, toasting, 0)], "the toast is handed down to the one being courted, for nothing");
        // What the partner handed down to this one does not go back to them.
        actor.me.making.handed_down = vec![HandedDown { recipe: toasting, from: partner, event: EventId(3), hands: 1, cooked: true }];
        actor.me.making.recipes = vec![toasting];
        assert_eq!(lessons(&actor, &content), []);
    }

    #[test]
    fn at_an_open_cook_off_a_serving_held_is_entered_and_a_cook_with_none_cooks_the_finest_or_the_dish_that_won_before() {
        let (content, table) = laid();
        let (mut content, mut actor, flour, bannock, toast, toasting) = with_toast(&content, &table);
        content.recipes[toasting.index()].difficulty = 30;
        let grocer = actor.here.vendors[0].vendor;
        actor.me.conditions = vec![holding(table.fed, 500)];
        actor.here.life.leisure.cook_off = Some(CookOffStatus { judged_at: SimTime(1080), entrants: 2, entered: false });
        let entered = |actor: &Observation, content: &Content| offered(actor, content).into_iter().flat_map(|candidate| candidate.acts).filter(|act| matches!(act, Act::EnterCookOff { .. })).collect::<Vec<_>>();
        // Holding servings, the better is entered; once entered, nothing more.
        let mut holder = actor.clone();
        holder.me.larder.pantry = vec![kept(table.bread, 2, 1), kept(toast, 3, 1)];
        assert_eq!(entered(&holder, &content), [Act::EnterCookOff { kind: toast, grade: 3 }]);
        holder.here.life.leisure.cook_off.as_mut().unwrap().entered = true;
        assert_eq!(entered(&holder, &content), []);
        // A cook holding none cooks the finest dish they can follow for it; someone who does not cook does not.
        assert!(offered(&actor, &content).iter().all(|candidate| candidate.action.is_none()), "fed, and no cook: nothing to cook");
        let mut cook = actor.clone();
        cook.me.skills.push(SkillStatus { slot: 1, skill: SkillId(3), proficiency: Permille::new(300) });
        let score = content.agent_scoring.enter_cook_off_priority;
        assert_eq!(offered(&cook, &content), [Candidate { score, acts: vec![Act::Buy { vendor: grocer, item: flour, qty: 3 }], action: make(toasting) }]);
        // Two cooks alike, but one won a cook-off with the bannock: that one cooks it again.
        let mut winner = cook.clone();
        winner.me.larder.remembered = vec![RememberedMeal { dish: table.bread, memory: MealMemory::CookOffWon { feast: FeastDayId(0) }, event: EventId(8), recalled: false }];
        assert_eq!(offered(&winner, &content)[0].action, make(bannock));
        // With no cook-off open, neither cooks for one.
        winner.here.life.leisure.cook_off = None;
        assert!(offered(&winner, &content).iter().all(|candidate| candidate.action.is_none()));
    }

    #[test]
    fn nobody_cooks_what_a_shop_would_sell_them_for_less_trouble() {
        let (content, table) = laid();
        let (content, mut actor, ..) = with_a_fire(&content, &table);
        let mut shop = content.clone();
        shop.vendors[table.tavern.index()].stock.push(a2_content::VendorStockDef { item: table.bread, price: 4 });
        let tavern = at_the_table(&shop, &table);
        actor.here.vendors.extend(tavern.here.vendors);
        let candidates = offered(&actor, &shop);
        assert!(candidates.iter().all(|candidate| candidate.action.is_none()), "{candidates:?}");
        assert_eq!(candidates[0].acts, [buy(&table, table.bread, 1), eat(table.bread, 2)]);
    }

    #[test]
    fn setting_out_a_meal_that_cannot_go_along_is_eaten_first_and_food_that_keeps_is_packed() {
        let (content, table) = laid();
        let (mut content, mut actor, flour, [_, rusks]) = with_a_fire(&content, &table);
        setting_out(&mut content, &mut actor);
        let grocer = actor.here.vendors[0].vendor;
        actor.me.conditions = vec![holding(table.fed, 300)];
        // Fed for five hours and short of food for the road: the rusks are cooked first.
        assert_eq!(offered(&actor, &content), [Candidate { score: 5000, acts: vec![Act::Buy { vendor: grocer, item: flour, qty: 2 }], action: make(rusks) }]);
        // With two servings that keep, there is nothing to cook; the meal held is eaten, and not the ration.
        let rusk = ItemKindId(u16::try_from(content.items.len()).unwrap() - 1);
        actor.me.larder.pantry = vec![kept(table.bread, 2, 2), kept(rusk, 2, 2)];
        assert_eq!(offered(&actor, &content), [Candidate { score: 5000, acts: vec![eat(table.bread, 2)], action: None }]);
        // More than eight hours of the last meal left, they set out on it.
        actor.me.conditions = vec![holding(table.fed, 500)];
        assert_eq!(offered(&actor, &content), []);
        // And a plan that goes nowhere does not call for either.
        let mut staying = actor.clone();
        staying.mind.intention = None;
        staying.me.conditions = vec![holding(table.fed, 300)];
        assert_eq!(offered(&staying, &content), []);
    }

    #[test]
    fn a_hungry_person_cooks_before_they_rest_and_not_when_a_meal_can_be_bought() {
        let (content, table) = laid();
        let (content, actor, flour, [bannock, _]) = with_a_fire(&content, &table);
        let grocer = actor.here.vendors[0].vendor;
        let first = |actor: &Observation| { let mut content = content.clone(); let subject = subjective(actor, &mut content); let mut acts = Vec::new(); let action = cook_first(&Deliberation::new(&subject, &content), &content, &mut acts); (action, acts) };
        assert_eq!(first(&actor), (make(bannock), vec![Act::Buy { vendor: grocer, item: flour, qty: 2 }]), "the meal first and the bed after");
        let mut fed = actor.clone();
        fed.me.conditions = vec![holding(table.fed, 500)];
        assert_eq!(first(&fed), (None, Vec::new()));
        let mut failed = actor.clone();
        failed.failures = vec![Failure::MissingItems];
        assert_eq!(first(&failed), (None, Vec::new()), "not again at once");
        // A failure that has nothing to do with a meal does not keep a person hungry.
        let mut refused = actor.clone();
        refused.failures = vec![Failure::PartyFull];
        assert_eq!(first(&refused).0, make(bannock));
        // A meal at the shop is bought, not cooked.
        let mut shop = actor.clone();
        let mut sells = content.clone();
        sells.vendors[table.tavern.index()].stock.push(a2_content::VendorStockDef { item: table.bread, price: 4 });
        shop.here.vendors.extend(at_the_table(&sells, &table).here.vendors);
        let subject = subjective(&shop, &mut sells);
        assert_eq!(cook_first(&Deliberation::new(&subject, &sells), &sells, &mut Vec::new()), None);
    }

    #[test]
    fn a_plan_is_not_put_off_for_cooking_unless_the_person_is_hungry_and_what_keeps_is_eaten_meanwhile() {
        let (content, table) = laid();
        let (content, mut actor, flour, [bannock, _]) = with_a_fire(&content, &table);
        let grocer = actor.here.vendors[0].vendor;
        let step = BoundStep::Act(Act::Consume { kind: table.bread, grade: 2 });
        actor.mind.intention = Some(IntentionStatus { goal: 0, method: MethodId(0), step: 0, steps: [step].into(), last_step_at: SimTime::ZERO, assumptions: [].into(), utility: 2000, started: SimTime::ZERO, protected_until: SimTime::ZERO, failures: 0, reasons: [].into() });
        // The plan's step is for this instant: someone whose meal has only worn off lets the cooking wait.
        assert_eq!(offered(&actor, &content), []);
        // Someone who has gone hungry does not.
        let mut hungry = actor.clone();
        hungry.me.conditions = vec![holding(table.hungry, 100)];
        assert_eq!(offered(&hungry, &content), [Candidate { score: 600, acts: vec![Act::Buy { vendor: grocer, item: flour, qty: 2 }], action: make(bannock) }]);
        // With food that keeps in the pantry and the cooking put off, that is eaten rather than nothing.
        let rusk = ItemKindId(u16::try_from(content.items.len()).unwrap() - 1);
        actor.me.larder.pantry = vec![kept(rusk, 2, 1)];
        assert_eq!(offered(&actor, &content), [Candidate { score: 600, acts: vec![eat(rusk, 2)], action: None }]);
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
        assert_eq!(worth(&actor, 2, 5), 20, "one is eaten at the table; the rest are nothing to them, since a meal is not taken away");
        // Bread in the pack does not stand in for a good stew eaten at the table.
        actor.me.larder.pantry = vec![kept(table.bread, 2, 3)];
        assert_eq!((worth(&actor, 2, 1), worth(&actor, 3, 1)), (20, 26));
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
