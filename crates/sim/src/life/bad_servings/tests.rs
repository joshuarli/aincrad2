//! Bad servings and bad meals, in the shipped pack: the mark goes with the serving and is lost
//! with the sitting, a bad meal at a counter costs its keeper the diner and their name, and two
//! worlds that differ only in one bad meal send the diner to different houses.

use super::*;
use crate::life::larder::provisions::{world, P, Q};
use crate::life::served::tests::{cooked, here_together, holds, host, hungry_diner, keep_stall, orders_at, porridge, told, two_stalls, D, R};
use a2_content::runtime::{FactName, MemoryName};
use a2_protocol::{Act, Action, Failure, Gift, MenuLine, Turn};

fn sickness(world: &World) -> ConditionId { world.content.conditions.iter().find(|row| row.name == "violent-sickness").expect("the pack has a sickness").id }
fn bad_held(world: &World, id: PlayerId) -> u16 { world.players[id.index()].larder.bad.iter().map(|bad| bad.qty).sum() }
/// A turn of acts and a moment's wait, from someone with nothing already on their hands.
fn turn(world: &mut World, id: PlayerId, acts: Vec<Act>) -> Result<(), Failure> {
    world.players[id.index()].activity = None;
    let report = world.apply(id, Turn { acts, action: Action::Wait { minutes: 1 } });
    world.players[id.index()].activity = None;
    report.act_failures.into_iter().next().map_or(Ok(()), |(_, failure)| Err(failure))
}

#[test]
fn a_bad_servings_mark_goes_with_it_across_a_table_and_as_a_gift_and_is_lost_with_the_sitting() {
    let mut world = world();
    here_together(&mut world, &[Q, R]);
    let (dish, ill) = (porridge(&world), sickness(&world));
    // Good enough to be praised, had they done no harm.
    let grade = world.content.counters.signature_grade;
    cooked(&mut world, P, dish, grade, 3);
    world.mark_bad(P, dish, grade, 2, ill);
    world.validate_invariants().unwrap();
    // A gift hands over a bad one first, and it is as bad in the taker's hands.
    turn(&mut world, P, vec![Act::GiveGift { gift: Gift::Food { kind: dish, grade }, to: Q }]).unwrap();
    assert_eq!((bad_held(&world, P), bad_held(&world, Q)), (1, 1));
    assert_eq!(world.players[Q.index()].larder.bad[0].server, P, "the one who handed it over served it");
    world.validate_invariants().unwrap();
    turn(&mut world, Q, vec![Act::Consume { kind: dish, grade }]).unwrap();
    assert!(world.holds(Q, ill) && world.players[Q.index()].larder.tally.sickened == 1, "whoever eats one is made ill");
    assert_eq!(bad_held(&world, Q), 0);
    // A meal at the table hands over the other bad one, and the guest is made ill by it.
    host(&mut world, P, R, dish);
    assert!(world.holds(R, ill));
    assert_eq!(told(&world, "bad-meal"), [vec![P, R]]);
    assert!(world.players[P.index()].larder.praise.is_empty(), "a meal that made someone ill is nobody's praise");
    assert_eq!(bad_held(&world, P), 0, "the sound serving is the one left");
    // Bad servings nobody eats go with the sitting, like any.
    cooked(&mut world, P, dish, 1, 2);
    world.mark_bad(P, dish, 1, 2, ill);
    world.day_larder();
    assert_eq!((world.cooked_held(P), bad_held(&world, P)), (0, 0));
    world.validate_invariants().unwrap();
}

#[test]
fn a_bad_meal_at_a_counter_costs_its_keeper_the_diner_and_their_name() {
    let mut world = world();
    here_together(&mut world, &[Q, R]);
    let (dish, ill) = (porridge(&world), sickness(&world));
    // Two plain servings at a stall, one of them bad.
    cooked(&mut world, P, dish, 1, 2);
    world.mark_bad(P, dish, 1, 1, ill);
    keep_stall(&mut world, P, vec![MenuLine { kind: dish, price: 4 }]);
    turn(&mut world, Q, vec![Act::Order { keeper: P, kind: dish, grade: 1 }]).unwrap();
    assert!(world.holds(Q, ill), "the diner is made ill");
    assert_eq!(told(&world, "bad-meal"), [vec![P, Q]]);
    assert!(world.players[Q.index()].larder.houses.iter().any(|house| house.keeper == P && house.left), "and leaves the house");
    let deed = u32::try_from(world.content.deeds.iter().position(|deed| deed.name == "served-bad-meal").expect("the pack has the deed")).unwrap();
    assert!(holds(&world, Q, FactName::Deed, P.0, deed).is_some_and(|count| count >= 1), "and holds it of the keeper, to tell");
    let bad = world.content.runtime.memory(MemoryName::BadMeal).unwrap();
    let tie = world.players[Q.index()].relations.iter().find(|tie| tie.to == P).expect("the diner knows the keeper now");
    assert!(tie.memories.iter().any(|memory| memory.kind == bad) && tie.trust.get() < 0, "remembering it, and trusting the keeper the less");
    // The sound serving after it harms nobody and tells nothing.
    turn(&mut world, R, vec![Act::Order { keeper: P, kind: dish, grade: 1 }]).unwrap();
    assert!(!world.holds(R, ill));
    assert_eq!(told(&world, "bad-meal").len(), 1);
    world.validate_invariants().unwrap();
}

#[test]
fn a_diner_made_ill_at_one_house_goes_to_its_rival() {
    // Two worlds alike in every way but one serving: in one, the meal D had at R's stall was bad.
    let (mut ill, mut sound) = (world(), world());
    let dish = porridge(&ill);
    for world in [&mut ill, &mut sound] { here_together(world, &[Q, R, D]); two_stalls(world, dish); }
    let sickness = sickness(&ill);
    ill.mark_bad(R, dish, 1, 1, sickness);
    for world in [&mut ill, &mut sound] {
        turn(world, D, vec![Act::Order { keeper: R, kind: dish, grade: 1 }]).unwrap();
        // R's stall holds as much again as Q's in both worlds, and D is hungry once more.
        cooked(world, R, dish, 1, 1);
        hungry_diner(world);
        world.validate_invariants().unwrap();
    }
    assert!(told(&ill, "bad-meal").len() == 1 && told(&sound, "bad-meal").is_empty());
    // The later choice: the diner made ill goes to the rival; the one who ate well goes back.
    assert_eq!(orders_at(&ill, D), [Q], "left the house that made them ill, for its rival");
    assert_eq!(orders_at(&sound, D), [R], "back to the house they know");
}
