//! A person takes something dangerous for something harmless, holds it so, acts on that, is made
//! ill, learns the truth, and from then on does otherwise; and nobody who knows a thing harms can
//! be made to hand it on by any ordinary act. The shipped pack's own wood, its own twins and its
//! own native decisions: two worlds that differ only in what the person lived through.

use super::*;
use crate::life::larder::provisions::{give, kind, recipe, world, P, Q};
use a2_protocol::{Act, Action, Bundle, Good, Gift, Proposal, Turn, Window};

struct Wood {world: World, twin: ItemKindId, double: ItemKindId, at: LocationId}

/// The first floor's wood, where the dry cap grows beside the wet cap: the finder cannot tell
/// them apart and takes whichever turns up for the harmless one.
fn wood() -> Wood {
    let mut world = world();
    let content = std::sync::Arc::make_mut(&mut world.content);
    let twin = content.items.iter().find(|item| item.name == "Dry Cap").unwrap().id;
    let find = content.countryside.finds.iter_mut().find(|find| find.item == twin).unwrap();
    let (at, double) = (find.location, find.lookalike.as_ref().unwrap().item);
    {
        let lookalike = find.lookalike.as_mut().unwrap();
        lookalike.difficulty = 1000;
        lookalike.chance = 1000;
    }
    content.ingredients.retain(|raw| raw.item == twin || raw.item == double);
    content.locations[at.index()].encounters_per_hour = 0;
    content.medicine.forage_per_hour = 1000;
    for player in &mut world.players { player.wallet = 0; player.conditions.clear(); }
    world.players[P.index()].body.location = at;
    world.players[Q.index()].body.location = at;
    Wood { world, twin, double, at }
}
fn hungry(world: &mut World, id: PlayerId) {
    let floor = world.content.fare.as_ref().unwrap().floor;
    world.players[id.index()].conditions.clear();
    world.apply_condition(id, floor, 1);
}
fn forage(world: &mut World, id: PlayerId, episode: u32) { world.complete_forage(id, 60, EpisodeId(episode), &world.group_members(id)); }
/// A turn of acts and a moment's wait, from someone with nothing already on their hands.
fn turn(world: &mut World, id: PlayerId, acts: Vec<Act>) -> a2_protocol::TurnReport { world.players[id.index()].activity = None; world.apply(id, Turn { acts, action: Action::Wait { minutes: 1 } }) }
fn pantry(world: &World, id: PlayerId, kind: ItemKindId) -> u16 { world.players[id.index()].larder.pantry.iter().filter(|held| held.kind == kind).map(|held| held.qty).sum() }
/// What the person would do about the hunger they are in, by their own native decision.
fn would_eat(world: &World, id: PlayerId, kind: ItemKindId) -> bool {
    let turn = a2_agent::decide(&world.observe(id), &world.content);
    turn.acts.iter().any(|act| matches!(act, Act::Consume { kind: eaten, .. } if *eaten == kind))
}
fn belief(world: &World, id: PlayerId, double: ItemKindId) -> Option<(i32, bool)> { world.harm_belief(id, double).map(|held| (held.value, held.contested)) }

#[test]
fn a_dangerous_find_taken_for_a_harmless_one_is_held_so_acted_on_and_corrected() {
    let Wood { mut world, twin, double, .. } = wood();
    // The finder gathers the twin and is handed the double; the pantry holds what it is, and they
    // hold that it is the harmless thing.
    forage(&mut world, P, 0);
    assert_eq!((pantry(&world, P, double) > 0, pantry(&world, P, twin)), (true, 0), "the double came up in the twin's place");
    assert_eq!(world.players[P.index()].larder.countryside.tally.mistakes, 1);
    assert_eq!(belief(&world, P, double), Some((0, false)), "taken for the harmless thing, and held so");
    assert!(!world.knows_harm(P, double));
    // Hungry, with nothing else, they eat it: the belief is what they act on.
    hungry(&mut world, P);
    assert!(would_eat(&world, P, double), "a person who takes it for harmless eats it when hungry");
    let grade = world.players[P.index()].larder.pantry.iter().find(|held| held.kind == double).unwrap().grade;
    let report = turn(&mut world, P, vec![Act::Consume { kind: double, grade }]);
    assert!(report.act_failures.is_empty(), "{report:?}");
    let harm = world.content.countryside.finds.iter().find_map(|find| find.lookalike.as_ref().filter(|row| row.item == double)).unwrap().harm.unwrap();
    assert!(world.holds(P, harm), "they fall ill");
    assert_eq!(world.players[P.index()].larder.countryside.tally.harmed, 1);
    // They know now, and the belief that was false is a belief that is true.
    assert_eq!(belief(&world, P, double), Some((1, true)), "corrected by what they lived through");
    assert!(world.knows_harm(P, double));
    assert_eq!(world.truth(&FactKey { kind: world.content.runtime.fact(FactName::IngredientHarm).unwrap(), a: u32::from(double.0), b: 0 }), Some(1));
}

#[test]
fn what_a_person_lived_through_changes_what_they_do_next_and_the_one_who_did_not_does_the_same_again() {
    // Two worlds alike in every way until one of the two takes the double for the harmless thing and eats it.
    let (mut lived, mut spared) = (wood(), wood());
    for scene in [&mut lived, &mut spared] { forage(&mut scene.world, P, 0); }
    let (double, twin) = (lived.double, lived.twin);
    hungry(&mut lived.world, P);
    let grade = lived.world.players[P.index()].larder.pantry.iter().find(|held| held.kind == double).unwrap().grade;
    turn(&mut lived.world, P, vec![Act::Consume { kind: double, grade }]);
    assert!(lived.world.knows_harm(P, double) && !spared.world.knows_harm(P, double));
    assert_eq!(pantry(&lived.world, P, double), 0, "what they had they ate");
    // Both are in the wood again, with the same hunger and the same double to hand.
    for scene in [&mut lived, &mut spared] {
        scene.world.players[P.index()].larder.pantry.clear();
        give(&mut scene.world, P, "Wet Cap", 2, 1);
        hungry(&mut scene.world, P);
    }
    // They choose differently at the table...
    assert!(would_eat(&spared.world, P, double), "one who was never harmed eats it again");
    assert!(!would_eat(&lived.world, P, double), "one who was harmed does not");
    // ...in the wood: the same gathering, the same eye, and the one who knows is not fooled...
    for scene in [&mut lived, &mut spared] { scene.world.players[P.index()].larder.pantry.clear(); forage(&mut scene.world, P, 1); }
    assert_eq!((pantry(&lived.world, P, double), pantry(&lived.world, P, twin)), (0, 1), "the one who knows picks the harmless thing");
    assert_eq!((pantry(&spared.world, P, double), pantry(&spared.world, P, twin)), (1, 0), "the one who does not is fooled again");
    assert_eq!(lived.world.players[P.index()].larder.countryside.tally.doubles_spotted, 1);
    // ...and in what they will put in another's hands.
    for scene in [&mut lived, &mut spared] { give(&mut scene.world, P, "Wet Cap", 2, 1); }
    let gift = |scene: &mut Wood| turn(&mut scene.world, P, vec![Act::GiveGift { gift: Gift::Food { kind: double, grade: 2 }, to: Q }]).act_failures;
    assert_eq!(gift(&mut lived), vec![(0, Failure::HarmfulFood)]);
    assert!(gift(&mut spared).is_empty(), "the same gift from one who does not know goes ahead, as the accident it is");
}

/// Someone who has been told what the double is, and has not eaten it.
fn knowing() -> Wood {
    let mut scene = wood();
    scene.world.learn_harm(P, scene.double);
    give(&mut scene.world, P, "Wet Cap", 2, 2);
    scene
}

#[test]
fn a_controller_that_knows_a_thing_harms_cannot_hand_it_on_by_any_ordinary_act() {
    let Wood { mut world, double, at, .. } = knowing();
    world.setup_external(P, 0).unwrap();
    let fritters = kind(&world.content, "Wet Cap Fritters");
    let report = |world: &mut World, acts: Vec<Act>| turn(world, P, acts);
    // Give it away.
    assert_eq!(report(&mut world, vec![Act::GiveGift { gift: Gift::Food { kind: double, grade: 2 }, to: Q }]).act_failures, vec![(0, Failure::HarmfulFood)]);
    // Sell it: an exchange of the thing for col.
    let window = Window { start: world.time, end: a2_base::SimTime(world.time.0 + 120) };
    let sale = Proposal::Exchange { give: Bundle { goods: vec![Good::Graded { kind: double, grade: 2, qty: 1 }] }, want: Bundle { goods: vec![Good::Col { amount: 0 }] }, at, window };
    assert_eq!(report(&mut world, vec![Act::Propose { to: Q, proposal: sale, via: None }]).act_failures, vec![(0, Failure::HarmfulFood)]);
    // Cook it: the dish that is made of it by name is never begun, and a dish of any mushroom does not take it.
    let cooking = world.content.runtime.skill(a2_content::runtime::SkillName::Cooking).unwrap();
    world.players[P.index()].slots[1] = Some(cooking);
    world.players[P.index()].proficiency.insert(cooking, a2_base::Permille::ONE);
    let fritter_recipe = recipe(&world.content, "wet-cap-fritters");
    world.learn_recipe(P, fritter_recipe);
    give(&mut world, P, "Flour", 2, 1);
    // At a town's kitchen, free to use, so that nothing but the harm stands in the way.
    let town = world.content.population.start;
    std::sync::Arc::make_mut(&mut world.content).towns.iter_mut().find(|place| place.location == town).expect("people begin in a town").kitchen_fee = 0;
    world.players[P.index()].body.location = town;
    world.players[P.index()].activity = None;
    let cook = world.apply(P, Turn { acts: Vec::new(), action: Action::Make { recipe: fritter_recipe, item: None, patient: None, commission: None } });
    assert_eq!(cook.action_failure, Some(Failure::HarmfulFood));
    assert_eq!(pantry(&world, P, double), 2, "nothing was spent");
    world.players[P.index()].body.location = at;
    // Hand over the dish of it, if there were one.
    world.add_graded(P, fritters, 2, 1, Some(crate::ledger::Source::Birth)).unwrap();
    assert_eq!(report(&mut world, vec![Act::GiveGift { gift: Gift::Food { kind: fritters, grade: 2 }, to: Q }]).act_failures, vec![(0, Failure::HarmfulFood)]);
    // Or seat someone at their table to it.
    let meal = Proposal::Meal { dish: fritters, at, window: Window { start: world.time, end: a2_base::SimTime(world.time.0 + 120) } };
    assert_eq!(report(&mut world, vec![Act::Propose { to: Q, proposal: meal, via: None }]).act_failures, vec![(0, Failure::HarmfulFood)]);
}

#[test]
fn the_same_acts_by_someone_who_does_not_know_go_ahead_and_are_the_accident_they_are() {
    let Wood { mut world, double, at, .. } = wood();
    give(&mut world, P, "Wet Cap", 2, 2);
    world.setup_external(P, 0).unwrap();
    let sale = Proposal::Exchange { give: Bundle { goods: vec![Good::Graded { kind: double, grade: 2, qty: 1 }] }, want: Bundle { goods: vec![Good::Col { amount: 0 }] }, at, window: Window { start: world.time, end: a2_base::SimTime(world.time.0 + 120) } };
    let report = world.apply(P, Turn { acts: vec![Act::Propose { to: Q, proposal: sale, via: None }], action: Action::Wait { minutes: 1 } });
    assert!(report.act_failures.is_empty(), "{report:?}");
    // And the one who is handed it is made ill by it, and so learns.
    turn(&mut world, P, vec![Act::GiveGift { gift: Gift::Food { kind: double, grade: 2 }, to: Q }]);
    world.eat_or_drink(Q, double, 2).unwrap();
    assert!(world.knows_harm(Q, double));
}

#[test]
fn a_cook_who_knows_leaves_the_double_out_of_a_dish_of_any_mushroom() {
    let mut knowing = knowing();
    let mut ignorant = wood();
    let mushroom = a2_content::FoodGroup::Mushroom;
    for scene in [&mut knowing, &mut ignorant] {
        // A dish of any one mushroom, whatever else.
        let cooks = scene.world.content.runtime.skill(a2_content::runtime::SkillName::Cooking).unwrap();
        let content = std::sync::Arc::make_mut(&mut scene.world.content);
        let any = content.recipes.iter().position(|row| row.craft == cooks && row.ingredients.iter().any(|(need, _)| matches!(need, a2_content::IngredientNeed::AnyOf(_)))).unwrap();
        let row = &mut content.recipes[any];
        row.ingredients = vec![(a2_content::IngredientNeed::AnyOf(mushroom), 1)];
        row.keys.clear(); row.parts.clear(); row.fuel.clear(); row.difficulty = 0; row.station = a2_base::Station::Campfire;
        let id = row.id;
        scene.world.players[P.index()].slots[1] = Some(cooks);
        scene.world.players[P.index()].proficiency.insert(cooks, a2_base::Permille::ONE);
        scene.world.learn_recipe(P, id);
        scene.world.players[P.index()].larder.pantry.clear();
        give(&mut scene.world, P, "Wet Cap", 2, 1);
    }
    let any = knowing.world.content.recipes.iter().find(|row| row.ingredients == vec![(a2_content::IngredientNeed::AnyOf(mushroom), 1)]).unwrap().id;
    let plan = |scene: &Wood| scene.world.begin_make(P, any, None, None, None);
    assert_eq!(plan(&knowing), Err(Failure::MissingItems), "with nothing else to cook, they cook nothing");
    assert!(plan(&ignorant).is_ok(), "one who does not know cooks it and is the one it harms");
}

#[test]
fn a_word_of_warning_from_one_who_knows_is_enough_for_another_to_leave_it_alone() {
    let Wood { mut world, double, .. } = knowing();
    // Q took it for the harmless thing too, and holds it so; P, who was made ill by it, says what it is.
    forage(&mut world, Q, 0);
    assert_eq!(belief(&world, Q, double), Some((0, false)));
    // What a person saw for themself the same day is not undone by hearsay that day, so the word comes a day later.
    world.time.0 += 1440;
    let told = Belief { learned_event: None, origin: None, evidence: Default::default(), key: FactKey { kind: world.content.runtime.fact(FactName::IngredientHarm).unwrap(), a: u32::from(double.0), b: 0 }, value: 1, confidence: a2_base::Permille::ONE, source: Source::Observed, hops: 0, learned: world.time, contested: false };
    world.tell_fact(P, Q, told);
    assert!(world.knows_harm(Q, double), "told by one they have no reason to doubt, they hold it");
    hungry(&mut world, Q);
    assert!(!would_eat(&world, Q, double));
    // The one who tells them what is not so is refused: nobody may say a harmful thing is harmless.
    let fact = world.content.runtime.fact(FactName::IngredientHarm).unwrap();
    assert!(!world.content.facts[fact.index()].lie_allowed);
}

#[test]
fn nobody_who_knows_it_harms_lays_it_on_the_companys_table() {
    let Wood { mut world, double, .. } = knowing();
    crate::guilds::tests::accept(&mut world, P, Q);
    let stow = Bundle { goods: vec![Good::Graded { kind: double, grade: 2, qty: 1 }] };
    assert_eq!(world.group_stow(P, &stow), Err(Failure::HarmfulFood));
    assert_eq!(pantry(&world, P, double), 2, "nothing left their hands");
    // One who does not know it harms does not refuse, and the table has room for it.
    give(&mut world, Q, "Wet Cap", 2, 1);
    assert_eq!(world.group_stow(Q, &stow), Ok(()));
    assert_eq!(pantry(&world, Q, double), 0);
}

#[test]
fn nobody_who_knows_it_harms_puts_it_in_the_households_store() {
    let Wood { mut world, double, .. } = knowing();
    let dwelling = world.content.dwellings.iter().map(|def| def.id).find(|dwelling| world.store_places(*dwelling) > 0).expect("a dwelling with a store");
    let place = world.content.dwellings[dwelling.index()].location;
    for id in [P, Q] { world.players[id.index()].body.location = place; world.players[id.index()].home.dwelling = Some(dwelling); }
    world.dwellings[dwelling.index()].tenants = vec![P, Q];
    let stow = Bundle { goods: vec![Good::Graded { kind: double, grade: 2, qty: 1 }] };
    assert_eq!(world.stow(P, &stow), Err(Failure::HarmfulFood), "a housemate would take it from the store for the harmless thing");
    assert_eq!(pantry(&world, P, double), 2, "nothing left their hands");
    give(&mut world, Q, "Wet Cap", 2, 1);
    assert_eq!(world.stow(Q, &stow), Ok(()), "one who does not know puts it by like anything else");
    assert_eq!(pantry(&world, Q, double), 0);
}

#[test]
fn a_double_whose_harm_sours_the_table_is_not_eaten_knowingly_in_company() {
    // The wood's double made one whose harm falls on the eater's whole company where they stand.
    let mut scenes = [knowing(), wood()];
    for scene in &mut scenes {
        let worn = scene.world.content.conditions.iter().find(|condition| condition.name == "worn-down").expect("the table-souring harm").id;
        let double = scene.double;
        let content = std::sync::Arc::make_mut(&mut scene.world.content);
        content.countryside.finds.iter_mut().filter_map(|find| find.lookalike.as_mut()).find(|row| row.item == double).unwrap().harm = Some(worn);
        give(&mut scene.world, P, "Wet Cap", 2, 1);
        scene.world.join_party(P, Q).unwrap();
    }
    let [mut knower, mut ignorant] = scenes;
    let worn = knower.world.content.conditions.iter().find(|condition| condition.name == "worn-down").unwrap().id;
    let double = knower.double;
    assert_eq!(knower.world.eat_or_drink(P, double, 2), Err(Failure::HarmfulFood), "someone who knows does not eat it at their company's side");
    assert!(!knower.world.holds(Q, worn));
    // The same mouthful by one who took it for the harmless thing is the accident it is, and the company shares it.
    ignorant.world.eat_or_drink(P, double, 2).unwrap();
    assert!(ignorant.world.holds(P, worn) && ignorant.world.holds(Q, worn));
    // Alone, what the one who knows eats is their own affair.
    knower.world.leave_party(Q);
    assert_eq!(knower.world.eat_or_drink(P, double, 2), Ok(()));
    assert!(knower.world.holds(P, worn) && !knower.world.holds(Q, worn));
}

#[test]
fn a_dish_of_what_the_person_knows_harms_is_not_their_supper() {
    let (mut knower, mut ignorant) = (knowing(), wood());
    for scene in [&mut knower, &mut ignorant] {
        let fritters = kind(&scene.world.content, "Wet Cap Fritters");
        scene.world.players[P.index()].larder.pantry.clear();
        scene.world.add_graded(P, fritters, 2, 1, Some(crate::ledger::Source::Birth)).unwrap();
        hungry(&mut scene.world, P);
    }
    let fritters = kind(&knower.world.content, "Wet Cap Fritters");
    assert!(would_eat(&ignorant.world, P, fritters), "one who does not know eats the dish cooked of it");
    assert!(!would_eat(&knower.world, P, fritters), "one who knows leaves it, however hungry");
}
