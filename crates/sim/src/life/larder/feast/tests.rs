use a2_base::SimTime;
use a2_base::ids::*;
use a2_base::time::{MINUTES_PER_DAY, T0_MINUTE_OF_DAY};
use a2_protocol::{Failure, MealMemory};
use crate::life::larder::provisions::{cook, give, kind, open_ground, recipe, P, Q};
use super::{CookOff, Entry};
use crate::World;

const R: PlayerId = PlayerId(2);

/// The shipped world with its battle rules, whose cooking bouts judge a cook-off, nobody deciding
/// anything and nobody holding a craft.
fn world() -> World {
    let mut world = World::new(crate::tests::shipped_pack(), crate::combat::tests::battle_pack(), 3);
    world.queue.clear();
    for player in &mut world.players { player.slots.fill(None); player.proficiency.clear(); player.conditions.clear(); }
    world
}

/// The midwinter feast, the morning of it.
fn midwinter(world: &World) -> (u32, FeastDayId) {
    let feast = world.content.feast_days.iter().find(|feast| feast.name == "midwinter").expect("the shipped year keeps midwinter");
    assert!(feast.cook_off.is_some(), "and holds a cook-off");
    (u32::from(feast.day_of_year), feast.id)
}
/// Everyone but the first three is out of town, so the feast's table is theirs.
fn three_in_town(world: &mut World) -> LocationId {
    let (town, field) = (world.players[P.index()].body.location, open_ground(&world.content));
    for person in world.players.iter_mut().skip(3) { person.body.location = field; }
    for id in [Q, R] { world.players[id.index()].body.location = town; }
    town
}
fn porridge(world: &mut World, id: PlayerId) -> (ItemKindId, u8) {
    give(world, id, "Barley", 2, 2);
    give(world, id, "Milk", 2, 1);
    let pot = recipe(&world.content, "porridge");
    cook(world, id, pot).unwrap();
    let dish = kind(&world.content, "Barley Porridge");
    (dish, world.players[id.index()].larder.pantry.iter().find(|held| held.kind == dish).unwrap().grade)
}
fn told(world: &World, name: &str) -> Vec<(Vec<PlayerId>, i32, Option<i32>)> {
    world.chronicle.iter().filter(|event| world.content.chronicle_kinds[event.kind.index()].name == name).map(|event| (event.actors.clone(), event.value, event.second)).collect()
}
/// The minute of the day on a day, on the clock that counts from the evening of day 0.
fn at(day: u32, minute: u32) -> SimTime { SimTime(day * MINUTES_PER_DAY + minute - T0_MINUTE_OF_DAY) }

#[test]
fn a_cooked_serving_is_entered_once_in_a_town_on_the_feast_day_before_the_judging_and_put_to_the_bout() {
    let mut world = world();
    let (day, _) = midwinter(&world);
    three_in_town(&mut world);
    world.time = at(day - 1, 600);
    let (dish, grade) = porridge(&mut world, P);
    assert_eq!(world.enter_cook_off(P, dish, grade), Err(Failure::NotAllowedHere), "no feast, no cook-off");
    world.time = at(day, 600);
    let (dish, grade) = porridge(&mut world, P);
    assert_eq!(world.enter_cook_off(Q, dish, grade), Err(Failure::MissingItems), "a serving not held is not presented");
    let bouts = world.work.cooking;
    world.enter_cook_off(P, dish, grade).unwrap();
    assert_eq!(world.work.cooking, bouts + 1, "the entry is judged on the cooking bout");
    let entry = world.cook_offs[0].entries[0];
    assert_eq!((entry.cook, entry.dish, entry.grade), (P, dish, grade));
    assert!((1..=5).contains(&entry.judged));
    assert!(world.players[P.index()].larder.pantry.iter().any(|held| held.kind == dish), "the serving stays the cook's, for the feast");
    assert_eq!(world.enter_cook_off(P, dish, grade), Err(Failure::NotAllowedHere), "once a day");
    world.validate_invariants().unwrap();
    // Out of town, or after the judging, there is no cook-off to enter.
    world.players[Q.index()].body.location = open_ground(&world.content);
    let (dish, grade) = porridge(&mut world, Q);
    assert_eq!(world.enter_cook_off(Q, dish, grade), Err(Failure::NotAllowedHere));
    let judged = u32::from(world.content.feast_days.iter().find(|feast| feast.day_of_year as u32 == day).unwrap().cook_off.unwrap());
    world.players[Q.index()].body.location = world.players[P.index()].body.location;
    world.time = at(day, judged);
    assert_eq!(world.enter_cook_off(Q, dish, grade), Err(Failure::NotAllowedHere));
}

#[test]
fn the_best_entry_by_the_bout_wins_ties_go_to_the_better_dish_then_the_earlier_and_one_entrant_wins_nothing() {
    let mut world = world();
    let (day, feast) = midwinter(&world);
    let town = three_in_town(&mut world);
    world.time = at(day, 1080);
    let porridge = recipe(&world.content, "porridge");
    let dish = kind(&world.content, "Barley Porridge");
    let entry = |cook, grade, judged| Entry { cook, dish, recipe: porridge, grade, judged };
    let judge = |world: &mut World, entries: Vec<Entry>| {
        world.cook_offs = vec![CookOff { at: town, day, entries }].into();
        world.judge_cook_offs(day);
        assert!(world.cook_offs.is_empty(), "judged, it is gone");
        told(world, "cook-off-won").last().cloned()
    };
    assert_eq!(judge(&mut world, vec![entry(P, 3, 3), entry(Q, 2, 4)]).map(|(actors, ..)| actors), Some(vec![Q, P]), "the bout decides first");
    assert_eq!(judge(&mut world, vec![entry(P, 2, 4), entry(Q, 3, 4)]).map(|(actors, ..)| actors), Some(vec![Q, P]), "then the dish presented");
    assert_eq!(judge(&mut world, vec![entry(Q, 3, 4), entry(P, 3, 4), entry(R, 1, 1)]), Some((vec![Q, P, R], i32::from(dish.0), Some(3))), "then the earlier entry");
    assert!(world.players[Q.index()].larder.remembered.iter().flatten().any(|meal| meal.dish == dish && meal.memory == MealMemory::CookOffWon { feast }), "the winner remembers the dish");
    let won = told(&world, "cook-off-won").len();
    judge(&mut world, vec![entry(P, 5, 5)]);
    assert_eq!(told(&world, "cook-off-won").len(), won, "one entrant is no contest");
}

#[test]
fn at_the_judging_the_entrants_deal_their_spare_servings_to_the_town_and_each_keeps_one() {
    let mut world = world();
    let (day, feast) = midwinter(&world);
    three_in_town(&mut world);
    world.time = at(day, 600);
    let (dish, grade) = porridge(&mut world, P);
    let held = |world: &World, id: PlayerId| world.cooked_held(id);
    let made = held(&world, P);
    assert!(made >= 2, "a pot of porridge is more than one bowl");
    world.enter_cook_off(P, dish, grade).unwrap();
    let (eggs, egg_grade) = { give(&mut world, Q, "Eggs", 2, 2); let pot = recipe(&world.content, "boiled-eggs"); cook(&mut world, Q, pot).unwrap(); let eggs = kind(&world.content, "Boiled Eggs"); (eggs, world.players[Q.index()].larder.pantry.iter().find(|held| held.kind == eggs).unwrap().grade) };
    world.enter_cook_off(Q, eggs, egg_grade).unwrap();
    assert_eq!(held(&world, R), 0);
    world.judge_cook_offs(day);
    assert_eq!(held(&world, R), 1, "the one at the table with nothing is served");
    assert!(held(&world, P) >= 1 && held(&world, Q) >= 1, "each cook keeps one");
    let shared = told(&world, "feast-shared");
    assert_eq!(shared, [(vec![P], i32::from(feast.0), Some(1))], "dealt in entry order, told once for the town");
    world.validate_invariants().unwrap();
}

#[test]
fn a_winner_who_presents_the_winning_dish_again_recalls_it_once() {
    let mut world = world();
    let (day, feast) = midwinter(&world);
    three_in_town(&mut world);
    world.time = at(day, 600);
    let (dish, grade) = porridge(&mut world, P);
    let won = world.record(crate::receipt::Receipt::FirstDrunk { drinker: P }, world.players[P.index()].body.location);
    world.keep_memory(P, a2_protocol::RememberedMeal { dish, memory: MealMemory::CookOffWon { feast }, event: won, recalled: false });
    world.enter_cook_off(P, dish, grade).unwrap();
    let recalled = told(&world, "meal-recalled");
    assert_eq!(recalled.iter().map(|(actors, value, _)| (actors.clone(), *value)).collect::<Vec<_>>(), [(vec![P], i32::from(dish.0))]);
    assert!(world.players[P.index()].larder.remembered[0].as_ref().unwrap().recalled);
}
