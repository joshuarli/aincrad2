//! What making would have a person do now: the small things, done in passing or in
//! an hour that is not spoken for. What a maker does for a living is a career's work. Each half says what it would have done: what
//! the world is made of and what is known about making it, and the making itself.
//!
//! Anyone who is hungry, or setting out without food for the road, may cook for themself
//! from what they hold and what the shops where they stand sell: plain fare needs no craft
//! and a fire is found in every town and in the open.

use a2_base::ids::ItemKindId;
use a2_content::making::Output;
use a2_content::{Content, IngredientNeed, ItemKind, RecipeDef};
use a2_protocol::{Act, Action};
use super::Candidate;
use crate::agent::craft::{can_follow, station_here};
use crate::agent::Deliberation;
use crate::view::AgentView;

mod materials;
mod apprenticeship;
pub(in crate::agent) use materials::{book_worth, could_hunt, lesson_value, loan_value};
pub(in crate::agent) use apprenticeship::{apprenticeship_value, slot_for};

pub(super) fn candidates(view: &Deliberation, content: &Content) -> Vec<Candidate> {
    let mut offered = materials::candidates(view, content);
    apprenticeship::candidates(view, content, &mut offered);
    // A batch that is ready where the person stands is taken in passing.
    if let Some(ready) = view.me.making.batches.iter().find(|batch| batch.at == view.me.location && batch.ready <= crate::agent::now(view)) {
        offered.push(Candidate { score: i32::from(content.crafting.collect_urgency), acts: vec![Act::Collect { batch: ready.batch }], action: None });
    }
    offered
}

/// A way to cook that this person can follow from here: what to buy first, the cooking
/// itself, what it all costs in col, how many servings it makes and how long it takes.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(in crate::agent) struct Cooking { pub acts: Vec<Act>, pub action: Action, pub dish: ItemKindId, pub cost: u32, pub servings: u32, pub minutes: u32 }

/// Every recipe `wanted` that the person can follow, has a fire for where they stand, can pay
/// for within `within` col, and can lay in the makings for from what they hold and what the
/// shops here sell.
pub(in crate::agent) fn cookings(view: &AgentView<'_>, content: &Content, within: u32, wanted: &dyn Fn(&RecipeDef) -> bool) -> Vec<Cooking> {
    if matches!(content.locations[view.me.location.index()].kind, a2_content::LocationKind::Labyrinth | a2_content::LocationKind::Boss) { return Vec::new(); }
    let Some(cooking) = content.runtime.skill(a2_content::runtime::SkillName::Cooking) else { return Vec::new(); };
    content.runtime.recipes_for_skill(cooking).iter().map(|id| &content.recipes[id.index()]).filter(|recipe| recipe.batch_days == 0 && wanted(recipe) && can_follow(view, content, recipe))
        .filter_map(|recipe| {
            let fee = u64::from(station_here(view, recipe.station)?);
            let speed = i64::from(view.stat(content, a2_content::stats::Stat::Speed(recipe.craft), 1000).max(1));
            let minutes = a2_base::fixed::ceil_div(i64::from(recipe.minutes) * 1000, speed).max(1);
            let hours = a2_base::fixed::ceil_div(minutes, 60);
            let mut cost = fee.checked_mul(u64::try_from(hours).ok()?)?;
            let mut acts = Vec::new();
            // What each line of the recipe still wants after what is held, bought at the cheapest shelf here.
            let mut spoken_for: Vec<(ItemKindId, u32)> = Vec::new();
            for &(need, qty) in &recipe.ingredients {
                let held = |kind: ItemKindId| {
                    let free = view.me.larder.pantry.iter().filter(|stack| stack.kind == kind).map(|stack| u32::from(stack.qty)).sum::<u32>() + a2_model::craft::carried(view, kind);
                    free.saturating_sub(spoken_for.iter().filter(|(spoken, _)| *spoken == kind).map(|(_, count)| *count).sum::<u32>())
                };
                let fits = |kind: ItemKindId| match need { IngredientNeed::Item(asked) => kind == asked, IngredientNeed::AnyOf(group) => content.food_group(kind) == Some(group) && content.sound_in(recipe.id, kind) } && !super::larder::knows_harm(view, content, kind);
                // The kind taken for the line: the one held most of, or failing that the cheapest on a shelf here.
                let in_hand = view.me.larder.pantry.iter().map(|stack| stack.kind).filter(|kind| fits(*kind)).max_by_key(|kind| (held(*kind), std::cmp::Reverse(*kind)));
                let mut missing = u32::from(qty);
                if let Some(kind) = in_hand {
                    let taken = held(kind).min(missing);
                    spoken_for.push((kind, taken));
                    missing -= taken;
                }
                if missing > 0 {
                    let (vendor, stock) = view.here.vendors.iter().flat_map(|vendor| vendor.stock.iter().map(move |stock| (vendor.vendor, stock))).filter(|(_, stock)| fits(stock.kind) && stock.buy_price > 0)
                        .min_by_key(|(vendor, stock)| (stock.buy_price, stock.kind, *vendor))?;
                    cost += u64::from(stock.buy_price) * u64::from(missing);
                    spoken_for.push((stock.kind, missing));
                    acts.push(Act::Buy { vendor, item: stock.kind, qty: u16::try_from(missing).ok()? });
                }
            }
            let cost = u32::try_from(cost).ok().filter(|cost| *cost <= within)?;
            let servings = u32::from(recipe.quantity) * u32::from(recipe.servings.unwrap_or(1));
            let a2_content::Made::Item(dish) = recipe.makes else { return None; };
            Some(Cooking { acts, action: Action::Make { recipe: recipe.id, item: None, patient: None, commission: None }, dish, cost, servings, minutes: u32::try_from(minutes).ok()? })
        }).collect()
}

/// A recipe that makes a dish of the kind asked for: cooked to be eaten at once, or that keeps.
pub(in crate::agent) fn makes_dish(content: &Content, recipe: &RecipeDef, keeps: bool) -> bool {
    matches!(content.output(recipe), Some(Output::Graded(kind)) if content.items[kind.index()].kind == ItemKind::Food && !content.dish(kind).is_none_or(|dish| dish.genuine) && content.nonperishable(kind) == keeps)
}

/// What a plain meal costs a person who cooks it, a serving's share of the cheapest plain fare
/// made of things a shop sells by name at their listed prices and the cheapest public kitchen:
/// the price of eating when nobody sells a meal. Nothing if no plain fare can be made so.
pub(in crate::agent) fn plain_cooking_cost(content: &Content) -> Option<u32> {
    let kitchen = content.towns.iter().map(|town| u32::from(town.kitchen_fee)).min().unwrap_or(0);
    let cooking = content.runtime.skill(a2_content::runtime::SkillName::Cooking)?;
    content.runtime.recipes_for_skill(cooking).iter().map(|id| &content.recipes[id.index()]).filter(|recipe| makes_dish(content, recipe, false) && content.plain_fare(recipe)).filter_map(|recipe| {
        let makings = recipe.ingredients.iter().map(|&(need, qty)| match need {
            IngredientNeed::Item(kind) => u32::from(content.items[kind.index()].buy_price).checked_mul(u32::from(qty)).filter(|price| *price > 0),
            IngredientNeed::AnyOf(_) => None,
        }).sum::<Option<u32>>()?;
        let servings = (u32::from(recipe.quantity) * u32::from(recipe.servings.unwrap_or(1))).max(1);
        Some((makings + kitchen * u32::from(recipe.minutes).div_ceil(60)).div_ceil(servings))
    }).min()
}
