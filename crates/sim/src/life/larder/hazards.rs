//! What a raw thing or a badly prepared one does to whoever eats or cooks it, held to the
//! shipped pack: each hazard has its own condition and chance, a fish has one like any
//! ingredient, and a step of preparation fails less often for a cook whose craft reaches further.

use a2_base::ids::*;
use a2_base::Permille;
use a2_content::ItemKind;
use super::provisions::{cook, cooking, give, held, kind, recipe, world, P};
use crate::World;

fn condition(world: &World, name: &str) -> ConditionId { world.content.conditions.iter().find(|row| row.name == name).unwrap_or_else(|| panic!("no condition {name}")).id }
/// The chance a hazard strikes with, for the test to hold to one end or the other.
fn set_chance(world: &mut World, name: &str, chance: u16) {
    let item = kind(&world.content, name);
    std::sync::Arc::make_mut(&mut world.content).hazards.iter_mut().find(|hazard| hazard.item == item).unwrap_or_else(|| panic!("{name} has no hazard")).chance = Some(chance);
}
fn eat(world: &mut World, name: &str) {
    give(world, P, name, 2, 1);
    let item = kind(&world.content, name);
    world.eat_or_drink(P, item, 2).unwrap();
}

#[test]
fn a_raw_thing_brings_its_own_condition_at_its_own_chance_and_a_fish_is_no_exception() {
    for (name, brings) in [("Boar Loin", "violent-sickness"), ("River Eel", "violent-sickness"), ("Mutton", "food-poisoned"), ("Long Barbel", "food-poisoned")] {
        let mut world = world();
        assert_eq!(world.content.items[kind(&world.content, name).index()].kind, ItemKind::Ingredient);
        set_chance(&mut world, name, 1000);
        eat(&mut world, name);
        assert!(world.holds(P, condition(&world, brings)), "{name} struck");
        let mut world = self::world();
        set_chance(&mut world, name, 0);
        eat(&mut world, name);
        let peckish = world.content.fare.as_ref().unwrap().raw;
        assert!(world.holds(P, peckish) && !world.holds(P, condition(&world, brings)), "{name} spared");
    }
    // What carries no hazard only stops the hunger.
    let mut world = world();
    eat(&mut world, "Barley");
    assert!(world.holds(P, world.content.fare.as_ref().unwrap().raw));
}

#[test]
fn the_worst_of_them_poison_rather_than_sicken() {
    let world = world();
    let chance = |name: &str| { let hazard = world.content.hazard(kind(&world.content, name)).unwrap(); (world.content.conditions[hazard.condition.index()].name.as_str(), world.content.hazard_chance(hazard)) };
    assert_eq!(chance("Bitter Cassava"), ("poisoning", 500));
    assert_eq!(chance("Boar Loin"), ("violent-sickness", 400));
    assert_eq!(chance("Mutton"), ("food-poisoned", world.content.fare.as_ref().unwrap().raw_risk));
    let lasts = |name: &str| world.content.conditions[condition(&world, name).index()].lasts_minutes;
    assert!(lasts("food-poisoned") < lasts("violent-sickness") && lasts("violent-sickness") < lasts("poisoning"));
}

/// Cassava, salt, and a cook at a kitchen who knows the bake, at the given proficiency.
fn cassava_cook(proficiency: Permille) -> World {
    let mut world = world();
    let cooking = cooking(&world.content);
    world.players[P.index()].slots[1] = Some(cooking);
    world.players[P.index()].proficiency.insert(cooking, proficiency);
    let bake = recipe(&world.content, "cassava-bake");
    world.learn_recipe(P, bake);
    give(&mut world, P, "Bitter Cassava", 2, 1);
    give(&mut world, P, "Salt", 2, 1);
    world
}

#[test]
fn a_step_of_preparation_that_goes_wrong_leaves_a_pot_that_looks_sound_and_sickens_whoever_eats_it() {
    // Someone whose craft reaches nowhere is as likely to fail the step as the thing is to harm: here, every time.
    let mut world = cassava_cook(Permille::ZERO);
    set_chance(&mut world, "Bitter Cassava", 1000);
    let bake = recipe(&world.content, "cassava-bake");
    cook(&mut world, P, bake).unwrap();
    let made = held(&world, P, "Cassava Bake");
    assert_eq!(made.iter().map(|(_, qty)| u32::from(*qty)).sum::<u32>(), 2, "the bake is made, and looks like any other");
    assert!(held(&world, P, "Bitter Cassava").is_empty() && held(&world, P, "Salt").is_empty(), "the makings are spent");
    assert!(!world.holds(P, condition(&world, "poisoning")), "the cook does not know, and is not ill");
    assert_eq!(world.players[P.index()].larder.countryside.tally.slipped, 1);
    assert_eq!(world.players[P.index()].larder.bad.iter().map(|bad| bad.qty).sum::<u16>(), 2, "every serving of it is bad");
    world.validate_invariants().unwrap();
    // Whoever eats a serving of it is poisoned, the cook as much as anyone.
    world.eat_or_drink(P, kind(&world.content, "Cassava Bake"), made[0].0).unwrap();
    assert!(world.holds(P, condition(&world, "poisoning")));
    world.validate_invariants().unwrap();
}

#[test]
fn a_master_of_the_craft_never_fails_the_step() {
    let mut world = cassava_cook(Permille::ONE);
    set_chance(&mut world, "Bitter Cassava", 1000);
    let bake = recipe(&world.content, "cassava-bake");
    cook(&mut world, P, bake).unwrap();
    assert_eq!(held(&world, P, "Cassava Bake").iter().map(|(_, qty)| u32::from(*qty)).sum::<u32>(), 2, "the bake is made");
    assert!(!world.holds(P, condition(&world, "poisoning")));
    assert_eq!(world.players[P.index()].larder.countryside.tally.slipped, 0);
}

#[test]
fn the_longer_a_craft_reaches_the_less_often_a_step_fails() {
    let slips = |proficiency: u16| {
        let mut slipped = 0;
        for seed in 0..40u32 {
            let mut world = cassava_cook(Permille::new(i32::from(proficiency)));
            world.time = a2_base::SimTime(world.time.0 + seed * 7);
            let bake = recipe(&world.content, "cassava-bake");
            if cook(&mut world, P, bake).is_ok() { slipped += world.players[P.index()].larder.countryside.tally.slipped; }
        }
        slipped
    };
    let (novice, adept, master) = (slips(200), slips(600), slips(1000));
    assert!(novice > adept && adept > master && master == 0, "{novice} {adept} {master}");
}

#[test]
fn a_thing_that_has_to_be_prepared_is_left_out_of_a_dish_that_does_not_prepare_it() {
    let world = world();
    let content = &world.content;
    let (crozier, nettle) = (kind(content, "Fern Crozier"), kind(content, "Rain Nettle"));
    assert!(content.hazard(crozier).is_some_and(|hazard| hazard.prepare == Some(a2_content::Preparation::Boil)));
    // A recipe that takes any greens and does not boil them.
    let greens = a2_content::FoodGroup::Greens;
    let plain = content.recipes.iter().find(|recipe| recipe.ingredients.iter().any(|(need, _)| *need == a2_content::IngredientNeed::AnyOf(greens)) && !content.performs(recipe.id, a2_content::Preparation::Boil) && content.made_to_swallow(recipe.id)).expect("a dish of any greens");
    assert!(!content.sound_in(plain.id, crozier) && content.sound_in(plain.id, nettle));
    let graded = |kind, qty| a2_protocol::Graded { kind, grade: 2, qty };
    let mut asked = plain.clone();
    asked.ingredients = vec![(a2_content::IngredientNeed::AnyOf(greens), 1)];
    let taken = a2_model::reckon::ingredients_from(content, &[graded(crozier, 3)], &|_| 0, &asked);
    assert_eq!(taken, Err(a2_protocol::Failure::MissingItems), "only a thing that must be boiled is held");
    let taken = a2_model::reckon::ingredients_from(content, &[graded(crozier, 3), graded(nettle, 1)], &|_| 0, &asked).unwrap();
    assert_eq!(taken.0, vec![graded(nettle, 1)]);
    // A recipe that boils it takes it.
    let boiling = content.recipes.iter().find(|recipe| content.performs(recipe.id, a2_content::Preparation::Boil) && recipe.ingredients.iter().any(|(need, _)| *need == a2_content::IngredientNeed::Item(crozier))).expect("a dish that boils croziers");
    assert!(content.sound_in(boiling.id, crozier));
}

#[test]
fn a_poisonous_lookalike_is_left_out_of_every_swallowed_group_recipe() {
    let mut world = world();
    let content = std::sync::Arc::make_mut(&mut world.content);
    let poisonous = kind(content, "Wet Cap");
    let find = content.countryside.finds.iter_mut().find(|find|find.lookalike.as_ref().is_some_and(|double|double.item==poisonous)).unwrap();
    find.lookalike.as_mut().unwrap().outcome = a2_content::LookAlikeOutcome::Poisonous;
    content.resolve_runtime().unwrap();
    let group = content.food_group(poisonous).unwrap();
    let recipe = content.recipes.iter().find(|recipe| content.made_to_swallow(recipe.id)).expect("a swallowed recipe");
    assert!(!content.sound_in(recipe.id, poisonous));
    let mut asked = recipe.clone();
    asked.ingredients = vec![(a2_content::IngredientNeed::AnyOf(group), 1)];
    let held = a2_protocol::Graded {kind:poisonous,grade:2,qty:1};
    assert_eq!(a2_model::reckon::ingredients_from(content,&[held],&|_|0,&asked),Err(a2_protocol::Failure::MissingItems));
}

/// The judgement of every ingredient and fish of the pack, kept beside the docs: whether it is
/// safe raw, poisonous, or dangerous unless prepared, and why.
const JUDGEMENT: &str = include_str!("../../../../../docs/ingredient-judgement.tsv");

fn rows_of_built_floors<'a>(judgement: &'a str, built: &[u8]) -> Vec<Vec<&'a str>> {
    judgement.lines().skip(1).map(|line| line.split('\t').collect::<Vec<_>>()).filter(|row| {
        let floors = row.get(2).copied().unwrap_or_else(|| panic!("a row names its floors: {row:?}"));
        floors == "all" || floors.split(',').map(|floor| floor.parse::<u8>().unwrap_or_else(|_| panic!("{}: {floors:?} is not a floor number, a list of them, or all", row[0]))).any(|floor| built.contains(&floor))
    }).collect()
}

fn assert_judged_exactly(rows: &[Vec<&str>], mut held: Vec<&str>) {
    let mut judged: Vec<&str> = rows.iter().map(|row| row[0]).collect();
    judged.sort_unstable();
    assert!(judged.windows(2).all(|pair| pair[0] != pair[1]), "each is judged once");
    held.sort_unstable();
    assert_eq!(judged, held, "every ingredient and every fish of the pack, and nothing else");
}

const FIXTURE: &str = "name\tgroup\tfloors\tverdict\tcondition\tchance\tpreparation\treason\nOak\tnut\t1\ts\t\t\t\tr\nFir\tnut\t11\ts\t\t\t\tr\nYew\tnut\t1,11\ts\t\t\t\tr\nSalt\tspice\tall\ts\t\t\t\tr\n";

#[test]
fn a_row_of_an_unbuilt_floor_is_ignored_and_a_row_of_a_built_floor_the_pack_lacks_still_fails() {
    let rows = rows_of_built_floors(FIXTURE, &[1, 2]);
    assert_eq!(rows.iter().map(|row| row[0]).collect::<Vec<_>>(), ["Oak", "Yew", "Salt"]);
    assert_judged_exactly(&rows, vec!["Salt", "Oak", "Yew"]);
    let missing = std::panic::catch_unwind(|| assert_judged_exactly(&rows, vec!["Salt", "Oak"]));
    assert!(missing.is_err(), "a built-floor row the pack lacks is no excuse");
}

#[test]
#[should_panic(expected = "is not a floor number")]
fn a_row_whose_floors_are_no_floor_number_fails_loudly() {
    rows_of_built_floors("name\tgroup\tfloors\nOak\tnut\teight\n", &[1]);
}

#[test]
fn every_ingredient_and_fish_is_judged_and_the_content_agrees_with_the_judgement() {
    let world = world();
    let content = &world.content;
    let built: Vec<u8> = content.floors.iter().map(|floor| floor.number).collect();
    let rows = rows_of_built_floors(JUDGEMENT, &built);
    assert!(rows.iter().all(|row| row.len() == 8 && !row[7].trim().is_empty()), "each row says its verdict and gives a reason");
    let held: Vec<&str> = content.ingredients.iter().map(|raw| raw.item).chain(content.fish.iter().map(|fish| fish.item)).map(|item| content.items[item.index()].name.as_str()).collect();
    assert_judged_exactly(&rows, held);
    // The words the codex says each non-safe one in: the reason is there.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let mut said = String::new();
    for entry in ["larder/codex.kdl", "garden/codex.kdl"].iter().map(|path| root.join(path)).chain(built.iter().flat_map(|floor| ["codex.kdl", "whimsy-codex.kdl"].map(|file| root.join(format!("floors/{floor}/{file}"))))) {
        said.push_str(&std::fs::read_to_string(entry).unwrap_or_default());
    }
    let doubles: Vec<_> = content.countryside.finds.iter().filter_map(|find| find.lookalike.as_ref()).collect();
    for row in &rows {
        let item = kind(content, row[0]);
        let hazard = content.hazard(item);
        let double = doubles.iter().find(|double| double.item == item);
        let name = |condition: ConditionId| content.conditions[condition.index()].name.as_str();
        match row[3] {
            "safe-raw" => assert!(hazard.is_none(), "{} is judged safe raw and carries a hazard", row[0]),
            "poisonous-raw" if row[6] == "none" => {
                let harm = double.map(|double| double.harm).unwrap_or_else(|| panic!("{} is judged poisonous even cooked, and is no double that harms", row[0]));
                assert_eq!(name(harm), row[4], "{}", row[0]);
                assert!(hazard.is_none(), "{} harms as a double, not as a raw hazard", row[0]);
            }
            "poisonous-raw" | "dangerous-unless-prepared" => {
                let hazard = hazard.unwrap_or_else(|| panic!("{} is judged to harm raw and carries no hazard", row[0]));
                assert_eq!(name(hazard.condition), row[4], "{}", row[0]);
                assert_eq!(hazard.chance.map_or(String::new(), |chance| chance.to_string()), row[5], "{}", row[0]);
                assert_eq!(hazard.prepare.map_or("cook-through", |step| step.name()), row[6], "{}", row[0]);
            }
            other => panic!("{}: unknown verdict {other}", row[0]),
        }
        if row[3] != "safe-raw" { assert!(said.contains(row[7]), "the codex gives the reason for {}: {}", row[0], row[7]); }
    }
    // Everything the pack makes someone ill with raw is judged so, and the safe are the great majority.
    assert!(content.hazards.iter().all(|hazard| rows.iter().any(|row| row[0] == content.items[hazard.item.index()].name && row[3] != "safe-raw")));
    let safe = rows.iter().filter(|row| row[3] == "safe-raw").count();
    assert!(safe * 4 > rows.len() * 3, "most ingredients are safe raw: {safe} of {}", rows.len());
}
