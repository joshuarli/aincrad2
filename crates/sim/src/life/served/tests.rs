//! What a served meal leaves behind, in the shipped pack: praise and a cook's name on a dish,
//! the diners who remember it, and two worlds that differ only in a meal eaten earlier.

use super::*;
use crate::life::larder::provisions::{kind, world, P, Q};
use a2_protocol::{Act, Action, CounterKind, MenuLine, Proposal, Turn, Window};

pub(crate) const R: PlayerId = PlayerId(2);
pub(crate) const D: PlayerId = PlayerId(3);

pub(crate) fn porridge(world: &World) -> ItemKindId { kind(&world.content, "Barley Porridge") }
/// Puts cooked servings in someone's pantry at the table where they stand, as a pot cooked there would.
pub(crate) fn cooked(world: &mut World, id: PlayerId, dish: ItemKindId, grade: u8, qty: u16) { world.add_graded(id, dish, grade, qty, Some(crate::ledger::Source::Birth)).unwrap(); }
/// `host` offers `guest` a serving of `dish` at their table, and the guest sits down to it.
pub(crate) fn host(world: &mut World, host: PlayerId, guest: PlayerId, dish: ItemKindId) {
    let at = world.players[host.index()].body.location;
    let window = Window { start: world.time, end: world.time.plus_minutes(60) };
    world.propose(host, guest, Proposal::Meal { dish, at, window }, None).unwrap();
    let message = *world.players[guest.index()].standing.inbox.last().expect("the offer arrived");
    world.reply(guest, message, true).unwrap();
}
pub(crate) fn told(world: &World, name: &str) -> Vec<Vec<PlayerId>> {
    world.chronicle.iter().filter(|event| world.content.chronicle_kinds[event.kind.index()].name == name).map(|event| event.actors.clone()).collect()
}
/// What `holder` holds of a fact of the kind `name` about `a` (and `b`), if anything.
pub(crate) fn holds(world: &World, holder: PlayerId, name: FactName, a: u32, b: u32) -> Option<i32> {
    let kind = world.content.runtime.fact(name)?;
    world.players[holder.index()].beliefs.iter().find(|held| held.key == FactKey { kind, a, b }).map(|held| held.value)
}
fn praise_of(world: &World, cook: PlayerId, dish: ItemKindId) -> u16 {
    world.players[cook.index()].larder.praise.iter().find(|praised| praised.dish == dish).map_or(0, |praised| praised.count)
}
pub(crate) fn here_together(world: &mut World, people: &[PlayerId]) {
    let at = world.players[P.index()].body.location;
    for &id in people { world.players[id.index()].body.location = at; }
}

#[test]
fn a_cooks_best_dish_takes_their_name_once_enough_diners_praise_it() {
    let mut world = world();
    here_together(&mut world, &[Q, R]);
    let dish = porridge(&world);
    let (needed, least) = (world.content.counters.signature_praise, world.content.counters.signature_grade);
    assert!(needed > 1 && (2..=5).contains(&least), "the pack asks for more than one praise, of a dish better than plain");
    // Below the grade, harmful, or one's own: no praise.
    world.served_meal_eaten(P, Q, dish, least - 1, false);
    world.served_meal_eaten(P, Q, dish, least, true);
    world.served_meal_eaten(P, P, dish, least, false);
    assert_eq!(praise_of(&world, P, dish), 0);
    // Served at the cook's table to two guests by turns, one short of the name.
    cooked(&mut world, P, dish, least, needed + 1);
    for meal in 0..needed - 1 { host(&mut world, P, if meal % 2 == 0 { Q } else { R }, dish); }
    assert_eq!(praise_of(&world, P, dish), needed - 1);
    assert_eq!((world.players[P.index()].larder.signature, told(&world, "signature-dish").len()), (None, 0), "not yet");
    // The meal that brings it to the pack's count names it, once.
    host(&mut world, P, Q, dish);
    assert_eq!(world.players[P.index()].larder.signature, Some(dish));
    assert_eq!(told(&world, "signature-dish"), [vec![P]]);
    assert_eq!(world.observe(P).me.larder.signature, Some(dish), "the cook knows what their name is on");
    host(&mut world, P, R, dish);
    assert_eq!(told(&world, "signature-dish").len(), 1, "told when it is named, not at every meal after");
    world.validate_invariants().unwrap();
}

#[test]
fn a_dish_praised_more_than_the_named_one_takes_the_name_and_a_little_praised_one_is_forgotten() {
    let mut world = world();
    let content = world.content.clone();
    let needed = content.counters.signature_praise;
    let least = content.counters.signature_grade;
    let dishes: Vec<ItemKindId> = content.dishes.iter().filter(|dish| content.cooked_dish(dish.item)).map(|dish| dish.item).take(MAX_PRAISED + 1).collect();
    assert_eq!(dishes.len(), MAX_PRAISED + 1, "the pack cooks enough dishes");
    for _ in 0..needed { world.served_meal_eaten(P, Q, dishes[0], least, false); }
    assert_eq!(world.players[P.index()].larder.signature, Some(dishes[0]));
    // As often again is not more: the name stays where it is.
    for _ in 0..needed { world.served_meal_eaten(P, Q, dishes[1], least, false); }
    assert_eq!(world.players[P.index()].larder.signature, Some(dishes[0]));
    world.served_meal_eaten(P, Q, dishes[1], least, false);
    assert_eq!(world.players[P.index()].larder.signature, Some(dishes[1]), "praised more than the named dish, it takes the name");
    // A full list makes room by the least praised that is not named.
    for dish in &dishes[2..] { world.served_meal_eaten(P, Q, *dish, least, false); }
    let kept: Vec<ItemKindId> = world.players[P.index()].larder.praise.iter().map(|praised| praised.dish).collect();
    assert_eq!(kept.len(), MAX_PRAISED);
    assert!(kept.contains(&dishes[0]) && kept.contains(&dishes[1]) && kept.contains(&dishes[MAX_PRAISED]), "{kept:?}");
    world.validate_invariants().unwrap();
}

#[test]
fn a_named_dish_served_is_remembered_by_the_diner_and_spoken_of() {
    let mut world = world();
    here_together(&mut world, &[Q, R]);
    let dish = porridge(&world);
    let (needed, least) = (world.content.counters.signature_praise, world.content.counters.signature_grade);
    for _ in 0..needed { world.served_meal_eaten(P, Q, dish, least, false); }
    // Served the named dish at the cook's table, the guest knows whose it is, and holds the deed.
    cooked(&mut world, P, dish, least, 1);
    host(&mut world, P, R, dish);
    assert_eq!(told(&world, "signature-meal").last(), Some(&vec![P, R]));
    assert_eq!(holds(&world, R, FactName::SignatureDish, P.0, 0), Some(i32::from(dish.0)), "the diner knows the dish by its cook");
    let deed = u32::try_from(world.content.deeds.iter().position(|deed| deed.name == "named-dish").expect("the pack has the deed")).unwrap();
    assert!(holds(&world, R, FactName::Deed, P.0, deed).is_some_and(|count| count >= 1), "and holds it as a deed of the cook's");
    // The cook's other dishes, and a plain serving of the named one, are not the named dish served.
    let meals = told(&world, "signature-meal").len();
    world.served_meal_eaten(P, R, dish, least - 1, false);
    assert_eq!(told(&world, "signature-meal").len(), meals);
    world.validate_invariants().unwrap();
}

/// `keeper` opens a stall here with `menu` and keeps it for two hours.
pub(crate) fn keep_stall(world: &mut World, keeper: PlayerId, menu: Vec<MenuLine>) {
    world.players[keeper.index()].activity = None;
    let report = world.apply(keeper, Turn { acts: vec![Act::OpenCounter { kind: CounterKind::Stall, menu }], action: Action::KeepCounter { hours: 2 } });
    assert!(report.act_failures.is_empty() && report.action_failure.is_none(), "{report:?}");
}
/// Two like stalls side by side, kept by Q and R, each with two plain servings of porridge at
/// four col.
pub(crate) fn two_stalls(world: &mut World, dish: ItemKindId) {
    for keeper in [Q, R] {
        cooked(world, keeper, dish, 1, 2);
        keep_stall(world, keeper, vec![MenuLine { kind: dish, price: 4 }]);
    }
}
/// The diner D is hungry, and can spare what a meal out costs: the col of everyone not at the
/// stalls is theirs.
pub(crate) fn hungry_diner(world: &mut World) {
    let floor = world.content.fare.as_ref().unwrap().floor;
    world.players[D.index()].conditions.clear();
    world.apply_condition(D, floor, 1);
    for raw in 4..world.players.len() {
        let amount = std::mem::take(&mut world.players[raw].wallet);
        world.players[D.index()].wallet += amount;
    }
}
/// Whose counter the diner orders at, by their own native decision.
pub(crate) fn orders_at(world: &World, diner: PlayerId) -> Vec<PlayerId> {
    let turn = a2_agent::decide(&world.observe(diner), &world.content);
    turn.acts.iter().filter_map(|act| match act { Act::Order { keeper, .. } => Some(*keeper), _ => None }).collect()
}

#[test]
fn a_diner_who_ate_a_cooks_named_dish_seeks_it_out_over_a_like_counter() {
    // Two worlds alike in every way but one meal: in one, D ate R's named dish at R's table.
    let (mut fed, mut never) = (world(), world());
    for world in [&mut fed, &mut never] {
        here_together(world, &[Q, R, D]);
        let dish = porridge(world);
        let needed = world.content.counters.signature_praise;
        world.players[R.index()].larder.praise = vec![Praise { dish, count: needed }];
        world.players[R.index()].larder.signature = Some(dish);
    }
    let dish = porridge(&fed);
    let least = fed.content.counters.signature_grade;
    cooked(&mut fed, R, dish, least, 1);
    host(&mut fed, R, D, dish);
    assert_eq!(holds(&fed, D, FactName::SignatureDish, R.0, 0), Some(i32::from(dish.0)));
    for world in [&mut fed, &mut never] { two_stalls(world, dish); hungry_diner(world); world.validate_invariants().unwrap(); }
    // The later choice: the diner who knows the dish by its cook goes to that cook's stall; the
    // one who does not takes the first of two like stalls.
    assert_eq!(orders_at(&fed, D), [R], "sought out the named dish");
    assert_eq!(orders_at(&never, D), [Q], "two like stalls, and nothing to choose between them");
}
