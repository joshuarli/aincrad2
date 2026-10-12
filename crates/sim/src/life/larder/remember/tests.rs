use a2_base::{Permille, Signed, SimTime};
use a2_base::ids::*;
use a2_protocol::{LossStatus, MealMemory};
use crate::life::larder::provisions::{cook, give, kind, open_ground, recipe, world, P, Q};
use crate::state::Relationship;
use crate::World;

fn befriend(world: &mut World) {
    for (from, to) in [(P, Q), (Q, P)] {
        world.players[from.index()].relations.push(Relationship { reliability: Default::default(), routine_kept: 0, routine_broken: 0,presumed:Vec::new(),answers:Default::default(), fights: 0, to, familiarity: Permille::ONE, trust: Signed::new(700), affinity: Signed::new(700), respect: Permille::ONE, friend: true, last_contact: 0, memories: Vec::new(), seen: None, dead: false, occupation: None });
    }
}
fn told(world: &World, name: &str) -> Vec<(Vec<PlayerId>, i32, Option<i32>, Vec<a2_protocol::Reason>)> {
    world.chronicle.iter().filter(|event| world.content.chronicle_kinds[event.kind.index()].name == name).map(|event| (event.actors.clone(), event.value, event.second, event.reasons.clone())).collect()
}
/// Cooks a pot of porridge from bought makings where the person stands and eats a bowl of it.
fn porridge(world: &mut World, id: PlayerId) {
    give(world, id, "Barley", 2, 2);
    give(world, id, "Milk", 2, 1);
    let pot = recipe(&world.content, "porridge");
    cook(world, id, pot).unwrap();
    eat(world, id, "Barley Porridge");
}
fn eat(world: &mut World, id: PlayerId, name: &str) {
    let dish = kind(&world.content, name);
    let grade = world.players[id.index()].larder.pantry.iter().find(|held| held.kind == dish).expect("a serving to eat").grade;
    world.eat_or_drink(id, dish, grade).unwrap();
}
fn remembered(world: &World, id: PlayerId) -> Vec<(ItemKindId, MealMemory, bool)> {
    world.players[id.index()].larder.remembered.iter().flatten().map(|meal| (meal.dish, meal.memory, meal.recalled)).collect()
}
fn away(world: &mut World, id: PlayerId) { let field = open_ground(&world.content); world.players[id.index()].body.location = field; }

#[test]
fn a_meal_cooked_with_a_friend_at_the_table_is_remembered_and_told_once_and_one_cooked_alone_is_not() {
    let mut world = world();
    let dish = kind(&world.content, "Barley Porridge");
    befriend(&mut world);
    away(&mut world, Q);
    porridge(&mut world, P);
    assert!(remembered(&world, P).is_empty() && told(&world, "meal-shared").is_empty(), "alone it is a meal like any other");
    world.players[Q.index()].body.location = world.players[P.index()].body.location;
    porridge(&mut world, P);
    assert_eq!(remembered(&world, P), [(dish, MealMemory::WithLoved { loved: Q }, false)]);
    let shared = told(&world, "meal-shared");
    assert_eq!(shared.iter().map(|(actors, value, ..)| (actors.clone(), *value)).collect::<Vec<_>>(), [(vec![P, Q], i32::from(dish.0))]);
    // The same dish with the same friend is remembered once, however often it is cooked.
    porridge(&mut world, P);
    assert_eq!((remembered(&world, P).len(), told(&world, "meal-shared").len()), (1, 1));
    world.validate_invariants().unwrap();
}

#[test]
fn the_first_meal_cooked_after_a_boss_fell_is_remembered_and_the_next_is_not() {
    let mut world = world();
    let dish = kind(&world.content, "Barley Porridge");
    away(&mut world, Q);
    world.boss_fell_for(P, BossId(0));
    porridge(&mut world, P);
    assert_eq!(remembered(&world, P), [(dish, MealMemory::AfterBoss { boss: BossId(0) }, false)]);
    assert_eq!(told(&world, "victory-meal").iter().map(|(actors, value, second, _)| (actors.clone(), *value, *second)).collect::<Vec<_>>(), [(vec![P], i32::from(dish.0), Some(0))]);
    assert_eq!(world.players[P.index()].larder.after_boss, None, "that was the first meal after it");
    give(&mut world, P, "Eggs", 2, 2);
    let eggs = recipe(&world.content, "boiled-eggs");
    cook(&mut world, P, eggs).unwrap();
    eat(&mut world, P, "Boiled Eggs");
    assert_eq!((remembered(&world, P).len(), told(&world, "victory-meal").len()), (1, 1), "the second is only a meal");
}

#[test]
fn no_more_than_three_meals_are_remembered_and_the_newest_push_out_the_oldest() {
    let mut world = world();
    away(&mut world, Q);
    for boss in 0..4 {
        world.boss_fell_for(P, BossId(boss));
        porridge(&mut world, P);
    }
    let bosses: Vec<_> = remembered(&world, P).into_iter().map(|(_, memory, _)| memory).collect();
    assert_eq!(bosses, [3, 2, 1].map(|boss| MealMemory::AfterBoss { boss: BossId(boss) }));
    assert_eq!(told(&world, "victory-meal").len(), 4, "each was told when it was made; only three are kept");
    world.validate_invariants().unwrap();
}

#[test]
fn a_dish_cooked_with_someone_now_mourned_eases_and_is_told_once_and_is_only_a_meal_before_the_loss() {
    let mut world = world();
    befriend(&mut world);
    world.players[Q.index()].body.location = world.players[P.index()].body.location;
    porridge(&mut world, P);
    let memory = told(&world, "meal-shared");
    let shared = world.chronicle.iter().rev().find(|event| world.content.chronicle_kinds[event.kind.index()].name == "meal-shared").unwrap().id;
    assert_eq!(memory.len(), 1);
    away(&mut world, Q);
    // Before any loss it is a meal like any other.
    world.players[P.index()].nerve.stress = 30;
    porridge(&mut world, P);
    assert!(told(&world, "meal-recalled").is_empty());
    assert_eq!(world.players[P.index()].nerve.stress, 30);
    // Mourning the friend it was cooked with, it eases as the food of home does, and is told the first time.
    let learned = world.time;
    world.players[P.index()].nerve.course.losses.push(LossStatus { deceased: Q, learned, event: shared, bond: 700, acute_until: world.time.day() + 7, supported: None });
    porridge(&mut world, P);
    let eases = world.content.nerve.camp_eases;
    assert_eq!(world.players[P.index()].nerve.stress, 30 - eases);
    let recalled = told(&world, "meal-recalled");
    assert_eq!(recalled.len(), 1);
    assert!(recalled[0].3.iter().any(|reason| reason.reference == a2_protocol::ReasonRef::Event(shared)), "caused by the meal it remembers");
    assert!(remembered(&world, P)[0].2);
    porridge(&mut world, P);
    assert_eq!((told(&world, "meal-recalled").len(), world.players[P.index()].nerve.stress), (1, 30 - 2 * eases), "it eases each time and is told once");
    let _ = SimTime::ZERO;
}
