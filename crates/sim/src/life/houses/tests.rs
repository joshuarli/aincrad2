//! The houses a diner goes back to, in the shipped pack: a regular and their keeper, the dish of
//! home the keeper learns and serves them, and two worlds that differ only in an earlier visit.

use super::*;
use crate::life::larder::provisions::{world, P, Q};
use crate::life::served::tests::{cooked, here_together, hungry_diner, keep_stall, orders_at, porridge, told, two_stalls, D, R};
use a2_base::ids::ComfortFoodId;
use a2_content::runtime::MemoryName;
use a2_protocol::{Act, Action, Failure, MenuLine, Turn};

/// `diner` orders a serving of `kind` at `grade` at `keeper`'s counter here, in their own turn.
fn order_at(world: &mut World, diner: PlayerId, keeper: PlayerId, kind: ItemKindId, grade: u8) -> Result<(), Failure> {
    world.players[diner.index()].activity = None;
    let report = world.apply(diner, Turn { acts: vec![Act::Order { keeper, kind, grade }], action: Action::Wait { minutes: 1 } });
    world.players[diner.index()].activity = None;
    report.act_failures.into_iter().next().map_or(Ok(()), |(_, failure)| Err(failure))
}
/// A dish of the pack that a recipe cooks and that is an attempt at someone's food of home, and
/// the food of home it is an attempt at.
fn a_dish_of_home(world: &World) -> (ItemKindId, ComfortFoodId) {
    let content = &world.content;
    content.dishes.iter().filter(|dish| !dish.genuine && !dish.keeps).find_map(|dish| dish.home_food.filter(|_| content.recipes.iter().any(|recipe| recipe.makes == Made::Item(dish.item))).map(|home| (dish.item, home)))
        .expect("the pack cooks something near a food of home")
}

#[test]
fn a_diner_who_keeps_coming_back_becomes_a_regular_and_the_keeper_learns_their_home_dish() {
    let mut world = world();
    here_together(&mut world, &[Q]);
    let dish = porridge(&world);
    let (home, comfort) = a_dish_of_home(&world);
    world.players[Q.index()].sheet.comfort_food = comfort;
    assert_eq!(world.home_dish_of(Q), Some(home));
    cooked(&mut world, P, dish, 1, 6);
    keep_stall(&mut world, P, vec![MenuLine { kind: dish, price: 4 }]);
    let needed = world.content.counters.regular_visits;
    assert!(needed > 1, "one meal does not make a regular");
    for _ in 1..needed { order_at(&mut world, Q, P, dish, 1).unwrap(); }
    assert_eq!(world.players[Q.index()].larder.houses, [HouseVisits { keeper: P, visits: needed - 1, last_day: world.time.day(), left: false }]);
    assert!(!world.is_regular(Q, P) && told(&world, "became-regular").is_empty());
    assert_eq!(world.known_home_dish(P, Q), None);
    // The visit that brings it to the pack's count makes a regular of them, once.
    order_at(&mut world, Q, P, dish, 1).unwrap();
    assert!(world.is_regular(Q, P));
    assert_eq!(told(&world, "became-regular"), [vec![Q, P]]);
    let regular = world.content.runtime.memory(MemoryName::Regular).expect("the pack remembers a regular");
    for (from, to) in [(Q, P), (P, Q)] {
        let tie = world.players[from.index()].relations.iter().find(|tie| tie.to == to).expect("they know each other");
        assert!(tie.memories.iter().any(|memory| memory.kind == regular) && tie.affinity.get() > 0, "{from:?} remembers {to:?}");
    }
    assert_eq!(world.known_home_dish(P, Q), Some(home), "the keeper knows what would taste of home to them");
    order_at(&mut world, Q, P, dish, 1).unwrap();
    assert_eq!(told(&world, "became-regular").len(), 1);
    assert_eq!(world.observe(Q).me.larder.houses, world.players[Q.index()].larder.houses, "the diner sees what they count");
    world.validate_invariants().unwrap();
}

#[test]
fn a_diner_counts_four_houses_and_forgets_the_least_visited() {
    let mut world = world();
    let keepers: Vec<PlayerId> = (4..9).map(PlayerId).collect();
    world.visit_house(D, keepers[0], false);
    for &keeper in &keepers { world.visit_house(D, keeper, false); }
    let counted: Vec<PlayerId> = world.players[D.index()].larder.houses.iter().map(|house| house.keeper).collect();
    assert_eq!(counted, [keepers[0], keepers[2], keepers[3], keepers[4]], "the least visited, and of those the lowest, made room");
    // A visit that made the diner ill counts, and makes no regular.
    let needed = world.content.counters.regular_visits;
    for _ in 0..needed { world.visit_house(D, keepers[4], true); }
    assert!(told(&world, "became-regular").iter().all(|actors| actors != &vec![D, keepers[4]]));
    world.validate_invariants().unwrap();
}

#[test]
fn a_keeper_who_serves_a_regular_their_home_dish_has_served_the_usual() {
    let mut world = world();
    here_together(&mut world, &[Q, R]);
    let dish = porridge(&world);
    let (home, comfort) = a_dish_of_home(&world);
    for id in [Q, R] { world.players[id.index()].sheet.comfort_food = comfort; }
    cooked(&mut world, P, dish, 1, 6);
    cooked(&mut world, P, home, 1, 4);
    keep_stall(&mut world, P, vec![MenuLine { kind: dish, price: 4 }, MenuLine { kind: home, price: 4 }]);
    for _ in 0..world.content.counters.regular_visits { order_at(&mut world, Q, P, dish, 1).unwrap(); }
    assert_eq!(world.known_home_dish(P, Q), Some(home));
    order_at(&mut world, Q, P, home, 1).unwrap();
    assert_eq!(told(&world, "usual-served"), [vec![P, Q]], "the usual, served to a regular");
    // The same dish for someone the keeper knows nothing of is a meal like another.
    order_at(&mut world, R, P, home, 1).unwrap();
    assert_eq!(told(&world, "usual-served").len(), 1);
    world.validate_invariants().unwrap();
}

#[test]
fn of_two_like_counters_a_diner_goes_back_to_the_one_they_know() {
    // Two worlds alike in every way but one: in one, D has eaten once at R's stall.
    let (mut known, mut stranger) = (world(), world());
    let dish = porridge(&known);
    for world in [&mut known, &mut stranger] { here_together(world, &[Q, R, D]); two_stalls(world, dish); }
    order_at(&mut known, D, R, dish, 1).unwrap();
    // The two stalls hold as much again as each other in both worlds.
    cooked(&mut known, R, dish, 1, 1);
    for world in [&mut known, &mut stranger] { hungry_diner(world); world.validate_invariants().unwrap(); }
    assert_eq!(orders_at(&known, D), [R], "back to the counter they know");
    assert_eq!(orders_at(&stranger, D), [Q], "nothing to choose between two they do not know");
}
