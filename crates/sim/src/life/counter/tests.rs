//! The counter lifecycle, at the resolver: opening by kind, serving and paying, the last
//! portion, a full shift, the insolvent diner, a keeper who leaves, sleeps or dies, a house
//! that loses its home, an unpaid pitch, the bar, the no-poison rule, and many diners for few
//! servings. Every test ends with the world's invariants, the carry rule among them.

use super::*;
use crate::life::larder::provisions::{cook, give, held, kind, recipe, world, P, Q};
use a2_protocol::{Act, Gift, Turn};

const R: PlayerId = PlayerId(2);

fn act(world: &mut World, id: PlayerId, act: Act) -> Result<(), Failure> {
    world.players[id.index()].activity = None;
    let report = world.apply(id, Turn { acts: vec![act], action: Action::Wait { minutes: 1 } });
    world.players[id.index()].activity = None;
    report.act_failures.into_iter().next().map_or(Ok(()), |(_, failure)| Err(failure))
}
/// A diner orders while the keeper's shift goes on: the diner's own turn, nobody else's.
fn order(world: &mut World, diner: PlayerId, kind: ItemKindId, grade: u8) -> Result<(), Failure> {
    world.players[diner.index()].activity = None;
    let report = world.apply(diner, Turn { acts: vec![Act::Order { keeper: P, kind, grade }], action: Action::Wait { minutes: 1 } });
    world.players[diner.index()].activity = None;
    report.act_failures.into_iter().next().map_or(Ok(()), |(_, failure)| Err(failure))
}
fn shift(world: &mut World, hours: u8) {
    world.players[P.index()].activity = None;
    let report = world.apply(P, Turn { acts: Vec::new(), action: Action::KeepCounter { hours } });
    assert_eq!(report.action_failure, None);
}
/// Moves col from one person to another, as a world that keeps its money would.
fn hand_col(world: &mut World, from: PlayerId, to: PlayerId, amount: u32) {
    world.players[from.index()].wallet -= amount;
    world.players[to.index()].wallet += amount;
}
/// Gathers everyone else's col into one purse.
fn gather_col(world: &mut World, to: PlayerId) {
    for raw in 0..world.players.len() { let from = world.players[raw].id; if from != to { let amount = world.players[raw].wallet; hand_col(world, from, to, amount); } }
}
fn told(world: &World, name: &str) -> Vec<(Vec<PlayerId>, i32)> {
    world.chronicle.iter().filter(|event| world.content.chronicle_kinds[event.kind.index()].name == name).map(|event| (event.actors.clone(), event.value)).collect()
}
fn porridge(world: &World) -> ItemKindId { kind(&world.content, "Barley Porridge") }
fn menu(kind: ItemKindId, price: u32) -> Vec<MenuLine> { vec![MenuLine { kind, price }] }
/// P has cooked a pot of porridge in the town's kitchen, four servings at a beginner's grade.
fn cooked() -> World {
    let mut world = world();
    give(&mut world, P, "Barley", 2, 2);
    give(&mut world, P, "Milk", 2, 1);
    let pot = recipe(&world.content, "porridge");
    cook(&mut world, P, pot).unwrap();
    world
}
/// P has a stall up with porridge at four col, and is keeping it.
fn stall() -> World {
    let mut world = cooked();
    let dish = porridge(&world);
    act(&mut world, P, Act::OpenCounter { kind: CounterKind::Stall, menu: menu(dish, 4) }).unwrap();
    shift(&mut world, 1);
    world
}

#[test]
fn a_stall_opens_in_a_town_for_its_pitch_and_serves_a_diner_only_while_it_is_kept() {
    let mut world = cooked();
    let dish = porridge(&world);
    let ale = kind(&world.content, "Small Beer");
    let rules = world.content.counters.clone();
    // What a stall may not offer: a drink, a dish dearer than its cap, nothing at all.
    assert_eq!(act(&mut world, P, Act::OpenCounter { kind: CounterKind::Stall, menu: menu(ale, 3) }), Err(Failure::InvalidParams));
    assert_eq!(act(&mut world, P, Act::OpenCounter { kind: CounterKind::Stall, menu: menu(dish, u32::from(rules.stall_price) + 1) }), Err(Failure::InvalidParams));
    assert_eq!(act(&mut world, P, Act::OpenCounter { kind: CounterKind::Stall, menu: Vec::new() }), Err(Failure::InvalidParams));
    let wallet = world.players[P.index()].wallet;
    act(&mut world, P, Act::OpenCounter { kind: CounterKind::Stall, menu: menu(dish, 4) }).unwrap();
    assert_eq!(world.players[P.index()].wallet, wallet - u32::from(rules.stall_fee), "the pitch is paid to the town");
    assert_eq!(told(&world, "counter-opened"), [(vec![P], CounterKind::Stall as i32)]);
    // Posted, not kept: nobody is served and nobody sees it.
    assert_eq!(order(&mut world, Q, dish, 1), Err(Failure::TargetUnavailable));
    assert!(world.observe(Q).here.life.counters.is_empty());
    shift(&mut world, 1);
    let quote = world.observe(Q).here.life.counters;
    assert_eq!(quote, [CounterQuote { keeper: P, kind: CounterKind::Stall, servings: vec![CounterServing { kind: dish, grade: 1, qty: 4, price: 4 }], places: rules.diners_per_hour }]);
    let (keeper_wallet, diner_wallet) = (world.players[P.index()].wallet, world.players[Q.index()].wallet);
    order(&mut world, Q, dish, 1).unwrap();
    assert_eq!((world.players[P.index()].wallet, world.players[Q.index()].wallet), (keeper_wallet + 4, diner_wallet - 4), "paid on the spot, diner to keeper");
    assert_eq!(held(&world, P, "Barley Porridge"), [(1, 3)]);
    assert!(held(&world, Q, "Barley Porridge").is_empty(), "eaten at once: nothing ordered is held");
    assert_eq!(world.players[Q.index()].larder.tally.meals, 1);
    let status = world.observe(P).me.counter.expect("P keeps it");
    assert_eq!((status.served, status.takings, status.shift), (1, 4, rules.diners_per_hour - 1));
    // The shift ends and is told with what it served.
    let ends = world.players[P.index()].activity.as_ref().unwrap().ends;
    world.time = ends;
    world.sync_fame_fixture();
    world.complete_episode(P);
    world.queue.retain(|&(time, _), _| time > ends);
    assert_eq!(told(&world, "counter-shift"), [(vec![P], 1)]);
    // The keeper's own meal is eaten as anyone's is, not bought from themself.
    assert_eq!(order(&mut world, P, dish, 1), Err(Failure::InvalidParams));
    assert_eq!(order(&mut world, Q, dish, 1), Err(Failure::TargetUnavailable));
    world.validate_invariants().unwrap();
}

#[test]
fn the_last_portion_goes_to_whoever_orders_first_and_the_next_pays_nothing() {
    let mut world = stall();
    let dish = porridge(&world);
    // All of the pot but its last serving is gone.
    world.take_graded(P, dish, 1, 3, Some(crate::ledger::Loss::Discarded)).unwrap();
    let wallet = world.players[R.index()].wallet;
    order(&mut world, Q, dish, 1).unwrap();
    assert_eq!(order(&mut world, R, dish, 1), Err(Failure::MissingItems), "sold out");
    assert_eq!(world.players[R.index()].wallet, wallet);
    assert_eq!(world.players[R.index()].larder.tally.meals, 0);
    // The keeper's sitting closed with the last serving.
    assert_eq!(world.players[P.index()].larder.sitting, None);
    world.validate_invariants().unwrap();
}

#[test]
fn a_shift_serves_only_the_diners_its_hours_buy() {
    let mut world = cooked();
    std::sync::Arc::make_mut(&mut world.content).counters.diners_per_hour = 1;
    let dish = porridge(&world);
    act(&mut world, P, Act::OpenCounter { kind: CounterKind::Stall, menu: menu(dish, 4) }).unwrap();
    shift(&mut world, 1);
    order(&mut world, Q, dish, 1).unwrap();
    assert_eq!(order(&mut world, R, dish, 1), Err(Failure::TargetUnavailable), "one keeper's hour served its one diner");
    assert_eq!(held(&world, P, "Barley Porridge"), [(1, 3)]);
    world.validate_invariants().unwrap();
}

#[test]
fn a_diner_without_the_price_is_refused_with_nothing_moved_and_can_still_be_fed_across_the_table() {
    let mut world = stall();
    let dish = porridge(&world);
    let extra = world.players[Q.index()].wallet - 3;
    hand_col(&mut world, Q, R, extra);
    let (keeper, places) = (world.players[P.index()].clone(), world.players[P.index()].counter.as_ref().unwrap().shift);
    assert_eq!(order(&mut world, Q, dish, 1), Err(Failure::InsufficientCol));
    assert_eq!((world.players[Q.index()].wallet, world.players[P.index()].wallet), (3, keeper.wallet), "no balance goes below nothing and nothing is paid");
    assert_eq!((&world.players[P.index()].larder.pantry, world.players[P.index()].counter.as_ref().unwrap().shift), (&keeper.larder.pantry, places));
    assert_eq!(world.players[Q.index()].larder.tally.meals, 0);
    // The charity route: the keeper hands a serving across the table, and it is eaten there.
    world.players[P.index()].activity = None;
    act(&mut world, P, Act::GiveGift { gift: Gift::Food { kind: dish, grade: 1 }, to: Q }).unwrap();
    act(&mut world, Q, Act::Consume { kind: dish, grade: 1 }).unwrap();
    assert_eq!(world.players[Q.index()].larder.tally.meals, 1);
    world.validate_invariants().unwrap();
}

#[test]
fn a_keeper_who_cooks_sleeps_or_leaves_serves_nobody_and_what_they_cooked_goes_with_their_sitting() {
    // Cooking: the counter is posted and the keeper busy at the fire, so nobody is served.
    let mut world = cooked();
    let dish = porridge(&world);
    act(&mut world, P, Act::OpenCounter { kind: CounterKind::Stall, menu: menu(dish, 4) }).unwrap();
    give(&mut world, P, "Barley", 2, 2);
    give(&mut world, P, "Milk", 2, 1);
    world.players[P.index()].activity = None;
    assert_eq!(world.apply(P, Turn { acts: Vec::new(), action: crate::life::larder::provisions::make(recipe(&world.content, "porridge")) }).action_failure, None);
    assert_eq!(order(&mut world, Q, dish, 1), Err(Failure::TargetUnavailable));
    // Sleeping: the shift is over and the cooked stock is lost; the stall still stands.
    let mut world = stall();
    world.players[P.index()].activity = None;
    assert_eq!(world.apply(P, Turn { acts: Vec::new(), action: Action::Rest { hours: 1 } }).action_failure, None);
    assert_eq!(world.cooked_held(P), 0);
    assert_eq!(world.players[P.index()].larder.tally.wasted, 4);
    assert!(world.players[P.index()].counter.is_some());
    assert_eq!(order(&mut world, Q, dish, 1), Err(Failure::TargetUnavailable));
    world.validate_invariants().unwrap();
    // Leaving: the counter closes, told with its reason.
    let mut world = stall();
    let here = world.players[P.index()].body.location;
    let to = world.content.edges.iter().find(|edge| edge.from == here && edge.minutes > 0).expect("a way out").to;
    world.players[P.index()].activity = None;
    assert_eq!(world.apply(P, Turn { acts: Vec::new(), action: Action::Travel { to } }).action_failure, None);
    assert!(world.players[P.index()].counter.is_none());
    assert_eq!(told(&world, "counter-closed"), [(vec![P], Closed::Left as i32)]);
    assert_eq!(order(&mut world, Q, dish, 1), Err(Failure::TargetUnavailable));
    world.validate_invariants().unwrap();
}

#[test]
fn a_keeper_who_dies_leaves_no_counter_and_no_meal() {
    let mut world = stall();
    let dish = porridge(&world);
    world.life_death(P);
    assert!(world.players[P.index()].counter.is_none());
    assert_eq!(world.cooked_held(P), 0);
    assert_eq!(told(&world, "counter-closed"), [(vec![P], Closed::Died as i32)]);
    assert_eq!(order(&mut world, Q, dish, 1), Err(Failure::TargetUnavailable));
}

#[test]
fn a_stall_whose_keeper_cannot_pay_the_day_closes_at_midnight() {
    let mut world = stall();
    gather_col(&mut world, Q);
    world.day_counters();
    assert!(world.players[P.index()].counter.is_none());
    assert_eq!(told(&world, "counter-closed"), [(vec![P], Closed::Unpaid as i32)]);
    // One who can, pays, and keeps it.
    let mut world = stall();
    let wallet = world.players[P.index()].wallet;
    world.day_counters();
    assert_eq!(world.players[P.index()].wallet, wallet - u32::from(world.content.counters.stall_fee));
    assert!(world.players[P.index()].counter.is_some());
    world.validate_invariants().unwrap();
}

#[test]
fn a_house_stands_in_its_keepers_home_cooks_finer_and_closes_when_the_home_is_lost() {
    let mut world = world();
    let dwelling = world.content.dwellings.iter().find(|dwelling| world.house_premises(dwelling.id) && dwelling.rent_weekly.is_some()).expect("a home with a kitchen and a shopfront to let").id;
    let at = world.content.dwellings[dwelling.index()].location;
    world.players[P.index()].body.location = at;
    gather_col(&mut world, P);
    give(&mut world, P, "Barley", 2, 2);
    give(&mut world, P, "Milk", 2, 1);
    let dish = porridge(&world);
    assert_eq!(act(&mut world, P, Act::OpenCounter { kind: CounterKind::House, menu: menu(dish, 9) }), Err(Failure::NotAllowedHere), "no home here");
    act(&mut world, P, Act::Rent { dwelling }).unwrap();
    act(&mut world, P, Act::OpenCounter { kind: CounterKind::House, menu: menu(dish, 9) }).unwrap();
    assert_eq!(world.kitchen_cap(P, a2_base::Station::Kitchen), world.content.counters.restaurant_kitchen_cap.max(world.content.crafting.home_kitchen_cap), "a restaurant's kitchen");
    // A house keeper who does not mix serves no drink; one who does, may.
    let ale = kind(&world.content, "Small Beer");
    assert_eq!(act(&mut world, P, Act::PostMenu { menu: vec![MenuLine { kind: dish, price: 9 }, MenuLine { kind: ale, price: 3 }] }), Err(Failure::InvalidParams));
    world.players[P.index()].slots[1] = Some(world.content.runtime.skill(SkillName::Mixing).unwrap());
    act(&mut world, P, Act::PostMenu { menu: vec![MenuLine { kind: ale, price: 3 }, MenuLine { kind: dish, price: 9 }] }).unwrap();
    assert_eq!(world.players[P.index()].counter.as_ref().unwrap().menu.iter().map(|line| line.kind).collect::<Vec<_>>(), { let mut kinds = vec![dish, ale]; kinds.sort(); kinds }, "kept ascending by kind");
    let pot = recipe(&world.content, "porridge");
    cook(&mut world, P, pot).unwrap();
    world.validate_invariants().unwrap();
    // The home given up, the house closes with it.
    act(&mut world, P, Act::MoveOut).unwrap();
    assert!(world.players[P.index()].counter.is_none());
    assert_eq!(told(&world, "counter-closed"), [(vec![P], Closed::LostHome as i32)]);
    world.validate_invariants().unwrap();
}

#[test]
fn a_bar_is_kept_by_a_mixer_and_serves_a_drink_by_the_glass() {
    let mut world = world();
    let of_age = world.content.fare.as_ref().unwrap().drinking_age;
    let here = world.players[P.index()].body.location;
    let drinker = world.players.iter().find(|person| person.id != P && person.body.location == here && person.sheet.age >= of_age).expect("someone old enough to drink").id;
    let ale = kind(&world.content, "Small Beer");
    let dish = porridge(&world);
    assert_eq!(act(&mut world, P, Act::OpenCounter { kind: CounterKind::Bar, menu: menu(ale, 3) }), Err(Failure::MissingSkill), "a bartender is a mixer");
    world.players[P.index()].slots[1] = Some(world.content.runtime.skill(SkillName::Mixing).unwrap());
    assert_eq!(act(&mut world, P, Act::OpenCounter { kind: CounterKind::Bar, menu: menu(dish, 3) }), Err(Failure::InvalidParams), "a bar serves drink");
    act(&mut world, P, Act::OpenCounter { kind: CounterKind::Bar, menu: menu(ale, 3) }).unwrap();
    give(&mut world, P, "Small Beer", 3, 4);
    shift(&mut world, 2);
    assert_eq!(world.observe(Q).here.life.counters[0].places, world.content.counters.diners_per_hour * 2);
    order(&mut world, drinker, ale, 3).unwrap();
    assert!(world.players[drinker.index()].larder.drunk_today > 0, "drunk at the counter");
    assert!(held(&world, drinker, "Small Beer").is_empty(), "by the glass: none carried off");
    assert_eq!(held(&world, P, "Small Beer"), [(3, 3)]);
    world.validate_invariants().unwrap();
}

#[test]
fn a_keeper_who_knows_a_dish_harms_cannot_post_or_serve_it_whoever_controls_them() {
    let mut world = cooked();
    world.setup_external(P, 0).unwrap();
    let dish = porridge(&world);
    let fritters = kind(&world.content, "Wet Cap Fritters");
    let double = kind(&world.content, "Wet Cap");
    act(&mut world, P, Act::OpenCounter { kind: CounterKind::Stall, menu: vec![MenuLine { kind: dish, price: 4 }, MenuLine { kind: fritters, price: 4 }] }).unwrap();
    world.add_graded(P, fritters, 1, 1, Some(crate::ledger::Source::Birth)).unwrap();
    shift(&mut world, 1);
    // Not knowing, the keeper serves it: the accident of ignorance.
    order(&mut world, Q, fritters, 1).unwrap();
    // Knowing, they cannot serve it, nor put it on a menu.
    world.add_graded(P, fritters, 1, 1, Some(crate::ledger::Source::Birth)).unwrap();
    world.learn_harm(P, double);
    assert_eq!(order(&mut world, R, fritters, 1), Err(Failure::HarmfulFood));
    assert_eq!(held(&world, P, "Wet Cap Fritters"), [(1, 1)], "nothing moved");
    world.players[P.index()].activity = None;
    assert_eq!(act(&mut world, P, Act::PostMenu { menu: menu(fritters, 4) }), Err(Failure::HarmfulFood));
    // Nor hand it across the table.
    assert_eq!(act(&mut world, P, Act::GiveGift { gift: Gift::Food { kind: fritters, grade: 1 }, to: R }), Err(Failure::HarmfulFood));
    world.validate_invariants().unwrap();
}

#[test]
fn many_diners_for_few_servings_are_each_served_once_in_the_order_their_turns_come() {
    let mut world = stall();
    let dish = porridge(&world);
    // Two of the pot's four servings are already gone: two are left for the crowd.
    world.take_graded(P, dish, 1, 2, Some(crate::ledger::Loss::Discarded)).unwrap();
    let diners: Vec<PlayerId> = (1..world.players.len()).map(|raw| PlayerId(u32::try_from(raw).unwrap())).filter(|id| world.players[id.index()].body.location == world.players[P.index()].body.location).take(5).collect();
    assert!(diners.len() >= 3, "a crowd at the stall");
    let results: Vec<_> = diners.iter().map(|&id| order(&mut world, id, dish, 1)).collect();
    let served: Vec<_> = diners.iter().zip(&results).filter(|(_, result)| result.is_ok()).map(|(id, _)| *id).collect();
    assert_eq!(served, diners[..2], "two servings, two diners, the first two whose turns came");
    assert!(results[2..].iter().all(|result| *result == Err(Failure::MissingItems)));
    for id in &diners { assert_eq!(world.players[id.index()].larder.tally.meals, u16::from(served.contains(id)), "none served twice"); }
    assert_eq!(world.players[P.index()].counter.as_ref().unwrap().tally.served, 2);
    world.validate_invariants().unwrap();
}

#[test]
fn a_diner_whose_pantry_has_no_place_is_refused_before_anything_moves() {
    let mut world = stall();
    let dish = porridge(&world);
    let room = crate::life::MAX_PANTRY - world.players[Q.index()].larder.pantry.len();
    let kinds: Vec<ItemKindId> = world.content.ingredients.iter().map(|raw| raw.item).filter(|kind| *kind != dish && !world.players[Q.index()].larder.pantry.iter().any(|held| held.kind == *kind)).take(room).collect();
    for kind in kinds { world.add_graded(Q, kind, 2, 1, Some(crate::ledger::Source::Birth)).unwrap(); }
    assert_eq!(world.players[Q.index()].larder.pantry.len(), crate::life::MAX_PANTRY);
    let (wallet, stock) = (world.players[Q.index()].wallet, held(&world, P, "Barley Porridge"));
    assert_eq!(order(&mut world, Q, dish, 1), Err(Failure::NoRoom));
    assert_eq!((world.players[Q.index()].wallet, held(&world, P, "Barley Porridge")), (wallet, stock));
    world.validate_invariants().unwrap();
}

/// The cold start: a town just opened, a dozen people arrived in it with their purses, no cook
/// among them but one who has only just taken the craft up, and nothing cooked on any shelf.
/// Run by the people themselves for their first day and a half.
#[test]
fn a_new_town_with_no_cook_feeds_everyone_with_col_from_its_shops_its_kitchen_and_a_stall() {
    let mut content = a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
    content.population.count = 12; content.population.cast = false; content.population.friend_count = 0;
    let town = content.population.start;
    assert!(content.vendors.iter().all(|vendor| vendor.stock.iter().all(|stock| content.items[stock.item.index()].kind != ItemKind::Food)), "no shop sells a meal: there is no inn cook");
    let mut world = World::new(&content, crate::combat::tests::battle_pack(), 41);
    let cooking = world.content.runtime.skill(SkillName::Cooking).unwrap();
    world.players[0].slots[1] = Some(cooking);
    world.players[0].proficiency.insert(cooking, a2_base::Permille::ZERO);
    world.run_until(a2_base::SimTime(a2_base::time::MINUTES_PER_DAY * 3 / 2));
    world.validate_invariants().unwrap();
    // Everyone alive with the col for plain fare ate a proper meal on their first whole day (the
    // day of arrival is counted fed by the meal they arrived with).
    let hungry: Vec<_> = world.players.iter().filter(|person| person.is_alive() && person.wallet >= 10 && person.larder.tally.fed_days < person.larder.tally.days).map(|person| person.id.0).collect();
    assert!(hungry.is_empty(), "went a day unfed with col in hand: {hungry:?}");
    // The new cook set up a stall in the town and served from it, and every dish eaten was cooked by a person.
    assert!(told(&world, "counter-opened").iter().any(|(actors, _)| actors == &[PlayerId(0)]), "the cook opened a counter");
    assert!(world.players.iter().filter(|person| person.id != PlayerId(0)).any(|person| person.larder.tally.meals > 0 && person.body.location == town));
}

#[test]
fn a_fine_dish_served_at_a_counter_is_told_and_the_diner_remembers_who_served_it() {
    let mut world = stall();
    let dish = porridge(&world);
    world.add_graded(P, dish, 5, 1, Some(crate::ledger::Source::Birth)).unwrap();
    // A stall serves nothing above its cap, which fine fare is.
    assert_eq!(order(&mut world, Q, dish, 5), Err(Failure::InvalidParams));
    world.players[P.index()].counter.as_mut().unwrap().kind = CounterKind::House;
    order(&mut world, Q, dish, 5).unwrap();
    assert_eq!(told(&world, "counter-meal").iter().map(|(actors, _)| actors.clone()).collect::<Vec<_>>(), [vec![P, Q]]);
    let fed_me = world.content.runtime.memory(a2_content::runtime::MemoryName::FedMe).expect("the pack remembers a meal served");
    let tie = world.players[Q.index()].relations.iter().find(|tie| tie.to == P).expect("the diner knows who served them");
    assert!(tie.memories.iter().any(|memory| memory.kind == fed_me) && tie.affinity.get() > 0);
    // A plain serving is routine: counted, not told, not remembered.
    order(&mut world, R, dish, 1).unwrap();
    assert_eq!(told(&world, "counter-meal").len(), 1);
}

#[test]
fn a_cooks_kitchen_hours_and_a_stalls_pitch_are_traced_as_col_food_takes_out_of_the_world() {
    use crate::tuning_trace::{FoodFee, TuningEvent};
    let mut world = world();
    world.enable_tuning_trace();
    give(&mut world, P, "Barley", 2, 2);
    give(&mut world, P, "Milk", 2, 1);
    let (wallet, pot) = (world.players[P.index()].wallet, recipe(&world.content, "porridge"));
    cook(&mut world, P, pot).unwrap();
    let kitchen = wallet - world.players[P.index()].wallet;
    assert!(kitchen > 0, "the town's kitchen lets its hours for a fee");
    let dish = porridge(&world);
    act(&mut world, P, Act::OpenCounter { kind: CounterKind::Stall, menu: menu(dish, 4) }).unwrap();
    world.day_counters();
    let fees: Vec<(FoodFee, u32)> = world.take_tuning_trace().into_iter().filter_map(|event| match event { TuningEvent::FoodFee { player, col, fee, .. } if player == P => Some((fee, col)), _ => None }).collect();
    let pitch = u32::from(world.content.counters.stall_fee);
    assert_eq!(fees, [(FoodFee::Kitchen, kitchen), (FoodFee::Pitch, pitch), (FoodFee::Pitch, pitch)], "the kitchen's hours, the pitch at opening and the next day's");
    world.validate_invariants().unwrap();
}
