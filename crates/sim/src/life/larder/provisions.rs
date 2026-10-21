//! The shipped pack's way of feeding people, held to what it promises: anyone can cook plain
//! fare, a kitchen caps what is made in it, and what is eaten raw, what keeps and what was
//! cooked to be eaten at once feed in that order.

use a2_base::ids::*;
use a2_base::Permille;
use a2_content::runtime::SkillName;
use a2_content::{Content, ItemKind, LocationKind};
use a2_protocol::{Action, Failure, Turn};
use crate::World;

pub(crate) const P: PlayerId = PlayerId(0);
pub(crate) const Q: PlayerId = PlayerId(1);

pub(crate) fn kind(content: &Content, name: &str) -> ItemKindId { content.items.iter().find(|item| item.name == name).unwrap_or_else(|| panic!("no item {name}")).id }
pub(crate) fn recipe(content: &Content, name: &str) -> RecipeId { content.recipes.iter().find(|recipe| recipe.name == name).unwrap_or_else(|| panic!("no recipe {name}")).id }
pub(crate) fn cooking(content: &Content) -> SkillId { content.runtime.skill(SkillName::Cooking).expect("the pack cooks") }

/// The shipped world with nobody deciding anything, and nobody holding a craft.
pub(crate) fn world() -> World {
    let mut world = World::new(crate::tests::shipped_pack(), &a2_battle::BattlePack::default(), 3);
    world.queue.clear();
    for player in &mut world.players { player.slots.fill(None); player.proficiency.clear(); player.conditions.clear(); }
    world
}
/// Somewhere with no town in it, where the only fire is a campfire.
pub(crate) fn open_ground(content: &Content) -> LocationId {
    content.locations.iter().find(|place| place.kind == LocationKind::Field && content.town(place.id).is_none()).expect("a field outside every town").id
}
pub(crate) fn give(world: &mut World, id: PlayerId, name: &str, grade: u8, qty: u16) {
    let kind = kind(&world.content, name);
    world.add_graded(id, kind, grade, qty, Some(crate::ledger::Source::Bought)).unwrap();
}
pub(crate) fn make(recipe: RecipeId) -> Action { Action::Make { recipe, item: None, patient: None, commission: None } }
/// Begins a piece of work and sees it through, or says why it could not be begun.
pub(crate) fn cook(world: &mut World, id: PlayerId, recipe: RecipeId) -> Result<(), Failure> {
    let report = world.apply(id, Turn { acts: Vec::new(), action: make(recipe) });
    if let Some(failure) = report.action_failure { return Err(failure); }
    let ends = world.players[id.index()].activity.as_ref().expect("the work began").ends;
    world.time = ends;
    world.sync_fame_fixture();
    world.complete_episode(id);
    world.queue.retain(|&(time, _), _| time > ends);
    Ok(())
}
pub(crate) fn held(world: &World, id: PlayerId, name: &str) -> Vec<(u8, u16)> {
    let kind = kind(&world.content, name);
    world.players[id.index()].larder.pantry.iter().filter(|held| held.kind == kind).map(|held| (held.grade, held.qty)).collect()
}

#[test]
fn anyone_with_the_ingredients_and_a_fire_cooks_plain_fare_without_the_craft_and_learns_nothing_from_it() {
    let mut world = world();
    let content = world.content.clone();
    let porridge = recipe(&content, "porridge");
    assert!(content.plain_fare(&content.recipes[porridge.index()]));
    let (here, wallet) = (world.players[P.index()].body.location, world.players[P.index()].wallet);
    assert!(content.town(here).is_some(), "people begin in a town, where the public kitchen is");
    give(&mut world, P, "Barley", 2, 2);
    give(&mut world, P, "Milk", 2, 1);
    cook(&mut world, P, porridge).unwrap();
    assert_eq!(held(&world, P, "Barley Porridge"), [(1, 4)], "a pot of plain fare feeds a table: four servings, at a beginner's grade");
    assert!(held(&world, P, "Barley").is_empty() && held(&world, P, "Milk").is_empty(), "what went in is gone");
    assert!(world.players[P.index()].wallet < wallet, "the town's kitchen is paid for by the hour");
    assert_eq!(world.skill(P, SkillName::Cooking), 0, "a craft that is not slotted learns nothing");
    assert!(!world.players[P.index()].proficiency.contains_key(&cooking(&content)));
    // At a campfire in the open it is free.
    let field = open_ground(&content);
    world.players[Q.index()].body.location = field;
    give(&mut world, Q, "Eggs", 2, 2);
    let wallet = world.players[Q.index()].wallet;
    cook(&mut world, Q, recipe(&content, "boiled-eggs")).unwrap();
    assert_eq!(held(&world, Q, "Boiled Eggs"), [(1, 4)]);
    assert_eq!(world.players[Q.index()].wallet, wallet);
    world.validate_invariants().unwrap();
}

#[test]
fn a_finer_dish_still_asks_for_the_craft() {
    let mut world = world();
    let content = world.content.clone();
    for (name, stocked) in [("black-bread", &[("Flour", 2), ("Leaven", 1), ("Salt", 1)][..]), ("plain-stew", &[("Salt", 1), ("Black Pepper", 1)][..])] {
        let finer = recipe(&content, name);
        assert!(!content.plain_fare(&content.recipes[finer.index()]), "{name} is in a book");
        for &(item, qty) in stocked { give(&mut world, P, item, 2, qty); }
        assert_eq!(cook(&mut world, P, finer), Err(Failure::MissingSkill), "{name} without the craft slotted");
    }
    // The same pot at a slotted hand is made, and teaches.
    let porridge = recipe(&content, "porridge");
    world.players[Q.index()].slots[1] = Some(cooking(&content));
    world.players[Q.index()].proficiency.insert(cooking(&content), Permille::new(100));
    give(&mut world, Q, "Barley", 2, 2);
    give(&mut world, Q, "Milk", 2, 1);
    cook(&mut world, Q, porridge).unwrap();
    assert!(world.skill(Q, SkillName::Cooking) > 100, "someone who follows the craft learns from it");
}

#[test]
fn a_kitchen_caps_what_is_made_in_it_however_good_the_cook() {
    let mut world = world();
    let content = world.content.clone();
    let cook_id = cooking(&content);
    for id in [P, Q] {
        world.players[id.index()].slots[1] = Some(cook_id);
        world.players[id.index()].proficiency.insert(cook_id, Permille::ONE);
        world.learn_recipe(id, recipe(&content, "porridge"));
    }
    let rules = &content.crafting;
    assert!(rules.campfire_cap < rules.public_kitchen_cap && rules.public_kitchen_cap < rules.home_kitchen_cap, "the ladder rises");
    world.players[Q.index()].body.location = open_ground(&content);
    let porridge = recipe(&content, "porridge");
    for (id, cap) in [(Q, rules.campfire_cap), (P, rules.public_kitchen_cap)] {
        give(&mut world, id, "Barley", 5, 2);
        give(&mut world, id, "Milk", 5, 1);
        cook(&mut world, id, porridge).unwrap();
        let grades: Vec<u8> = held(&world, id, "Barley Porridge").iter().map(|&(grade, _)| grade).collect();
        assert_eq!(grades, [cap], "the best cook with the best ingredients in {:?}", world.players[id.index()].body.location);
    }
}

/// What one serving did for the eater: how many minutes it left them fed, at what grade, and
/// the grade of the savour it gave beside.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Feeding { minutes: u32, grade: u8, savour: u8 }
fn feeding(world: &World, kind: ItemKindId, grade: u8) -> Feeding {
    let mut world = world.clone();
    let (content, fare) = (world.content.clone(), world.content.fare.clone().expect("the pack feeds people"));
    world.players[P.index()].conditions.clear();
    world.players[P.index()].sheet.traits.clear();
    world.add_graded(P, kind, grade, 1, Some(crate::ledger::Source::Birth)).unwrap();
    world.eat_or_drink(P, kind, grade).unwrap();
    let slot = |held: &&crate::state::ActiveCondition| content.conditions[held.kind.index()].slot == Some(a2_content::stats::ConditionSlot::Meal);
    let meal = *world.players[P.index()].conditions.iter().find(slot).expect("something was eaten");
    assert!(meal.kind == fare.fed || meal.kind == fare.raw, "a safe thing eaten feeds, and does not sicken: {}", content.items[kind.index()].name);
    let savour = content.dish(kind).and_then(|dish| fare.savour(dish.savour)).and_then(|savour| world.players[P.index()].conditions.iter().find(|held| held.kind == savour)).map_or(0, |held| held.grade);
    Feeding { minutes: meal.until.0 - world.time.0, grade: meal.grade, savour }
}
/// The authored items of each tier: ingredients safe to eat raw, dishes that keep, and dishes cooked to be eaten at once.
fn tiers(content: &Content) -> [Vec<ItemKindId>; 3] {
    let raw = content.ingredients.iter().filter(|raw| content.hazard(raw.item).is_none() && content.items[raw.item.index()].kind == ItemKind::Ingredient && content.small_rule(raw.item).is_none()
        && !content.countryside.finds.iter().filter_map(|find| find.lookalike.as_ref()).any(|double| double.item == raw.item)).map(|raw| raw.item).collect();
    let keeps = content.dishes.iter().filter(|dish| dish.keeps && content.small_rule(dish.item).is_none()).map(|dish| dish.item).collect();
    let cooked = content.dishes.iter().filter(|dish| content.cooked_dish(dish.item) && content.small_rule(dish.item).is_none()
        && !content.countryside.finds.iter().filter_map(|find| find.lookalike.as_ref()).any(|double| double.cooked_dish() == Some(dish.item))).map(|dish| dish.item).collect();
    [raw, keeps, cooked]
}

#[test]
fn raw_then_what_keeps_then_a_meal_cooked_to_be_eaten_at_once_feed_in_that_order() {
    let world = world();
    let content = world.content.clone();
    let [raw, keeps, cooked] = tiers(&content);
    assert!(!raw.is_empty() && !keeps.is_empty() && !cooked.is_empty(), "the pack authors every tier");
    // Under the same conditions: one serving of each at a plain grade, and at the best grade there is.
    let at = |items: &[ItemKindId], grade: u8| -> Vec<Feeding> { items.iter().map(|&item| feeding(&world, item, grade)).collect() };
    let (plain, best) = (a2_content::making::PLAIN, 5);
    let (raw_plain, keeps_plain, cooked_plain) = (at(&raw, plain), at(&keeps, plain), at(&cooked, plain));
    let longest = |meals: &[Feeding]| meals.iter().map(|meal| meal.minutes).max().unwrap();
    let shortest = |meals: &[Feeding]| meals.iter().map(|meal| meal.minutes).min().unwrap();
    assert!(longest(&raw_plain) < shortest(&keeps_plain) && longest(&keeps_plain) < shortest(&cooked_plain), "how long it feeds");
    let ceiling = |items: &[ItemKindId]| at(items, best).iter().map(|meal| meal.grade).max().unwrap();
    assert!(ceiling(&raw) < ceiling(&keeps) && ceiling(&keeps) < ceiling(&cooked), "the best grade a tier reaches");
    let benefit = |meals: &[Feeding]| (meals.iter().map(|meal| meal.savour).max().unwrap(), meals.iter().map(|meal| meal.savour).min().unwrap());
    assert!(benefit(&raw_plain).0 < benefit(&keeps_plain).1 && benefit(&keeps_plain).0 < benefit(&cooked_plain).1, "what it does besides filling: {:?} {:?} {:?}", benefit(&raw_plain), benefit(&keeps_plain), benefit(&cooked_plain));
}

#[test]
fn something_that_keeps_is_eaten_for_a_share_of_a_meal_at_no_better_than_the_pack_allows() {
    let world = world();
    let content = world.content.clone();
    let fare = content.fare.clone().unwrap();
    let hardtack = kind(&content, "Hardtack");
    let griddle = kind(&content, "Griddle Bread");
    let meal = i64::from(content.conditions[fare.fed.index()].lasts_minutes);
    let ration = feeding(&world, hardtack, 5);
    let fresh = feeding(&world, griddle, 5);
    assert_eq!((fresh.minutes, fresh.grade), (u32::try_from(meal).unwrap(), 5), "a meal cooked to be eaten at once feeds in full");
    assert_eq!((i64::from(ration.minutes), ration.grade), (meal * i64::from(fare.ration_fed) / 1000, fare.ration_grade));
    assert!(ration.savour < fresh.savour);
}
