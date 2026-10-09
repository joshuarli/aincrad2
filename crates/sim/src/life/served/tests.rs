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
fn a_diner_who_heard_of_a_cooks_named_dish_seeks_it_out_over_a_like_counter() {
    // Two worlds alike in every way but one meal and one word: in one, P ate R's named dish at R's
    // table and told D of it.
    let (mut told_of, mut never) = (world(), world());
    for world in [&mut told_of, &mut never] {
        here_together(world, &[Q, R, D]);
        let dish = porridge(world);
        let needed = world.content.counters.signature_praise;
        world.players[R.index()].larder.praise = vec![Praise { dish, count: needed }];
        world.players[R.index()].larder.signature = Some(dish);
    }
    let dish = porridge(&told_of);
    let least = told_of.content.counters.signature_grade;
    cooked(&mut told_of, R, dish, least, 1);
    host(&mut told_of, R, P, dish);
    let kind = told_of.content.runtime.fact(FactName::SignatureDish).unwrap();
    let word = told_of.players[P.index()].beliefs.iter().find(|held| held.key == FactKey { kind, a: R.0, b: 0 }).cloned().expect("the guest knows the dish by its cook");
    told_of.tell_fact(P, D, word);
    assert_eq!(holds(&told_of, D, FactName::SignatureDish, R.0, 0), Some(i32::from(dish.0)), "and the word reached D");
    for world in [&mut told_of, &mut never] { two_stalls(world, dish); hungry_diner(world); world.validate_invariants().unwrap(); }
    // The later choice: the diner who knows the dish by its cook goes to that cook's stall; the
    // one who does not takes the first of two like stalls.
    assert_eq!(orders_at(&told_of, D), [R], "sought out the named dish");
    assert_eq!(orders_at(&never, D), [Q], "two like stalls, and nothing to choose between them");
}

fn tie(world: &World, from: PlayerId, to: PlayerId) -> Option<crate::state::Relationship> { world.players[from.index()].relations.iter().find(|tie| tie.to == to).cloned() }

#[test]
fn a_meal_at_someones_table_warms_the_guest_more_than_the_host_and_a_meal_owed_is_told_returned() {
    use a2_content::runtime::MemoryName;
    let mut world = world();
    here_together(&mut world, &[Q]);
    let dish = porridge(&world);
    let (fed_them, fed_me) = (world.content.runtime.memory(MemoryName::HostedMeal).unwrap(), world.content.runtime.memory(MemoryName::HostedMe).unwrap());
    let respect = |world: &World, from, to| tie(world, from, to).map_or(0, |tie| tie.respect.get());
    let before = (respect(&world, P, Q), respect(&world, Q, P));
    cooked(&mut world, P, dish, 1, 1);
    host(&mut world, P, Q, dish);
    let (host_side, guest_side) = (tie(&world, P, Q).unwrap(), tie(&world, Q, P).unwrap());
    assert!(host_side.memories.iter().any(|memory| memory.kind == fed_them) && !host_side.memories.iter().any(|memory| memory.kind == fed_me), "the host remembers feeding the guest");
    assert!(guest_side.memories.iter().any(|memory| memory.kind == fed_me) && !guest_side.memories.iter().any(|memory| memory.kind == fed_them), "the guest remembers being fed");
    assert!(respect(&world, Q, P) > before.1 && respect(&world, P, Q) == before.0, "the guest thinks the better of the host for it");
    assert_eq!(told(&world, "hosted-meal"), [vec![P, Q]]);
    // Q owes P a meal and gives it back: a meal returned, and now P owes one.
    assert!(world.owes_a_meal(Q, P) && !world.owes_a_meal(P, Q));
    cooked(&mut world, Q, dish, 1, 2);
    host(&mut world, Q, P, dish);
    assert_eq!(told(&world, "meal-returned"), [vec![Q, P]]);
    assert!(!world.owes_a_meal(Q, P) && world.owes_a_meal(P, Q));
    // Another meal at Q's table is a meal given, not returned; every one is counted as hosted.
    host(&mut world, Q, P, dish);
    assert_eq!((told(&world, "meal-returned").len(), told(&world, "hosted-meal").len()), (1, 2));
    assert_eq!((world.players[P.index()].larder.tally.hosted, world.players[Q.index()].larder.tally.hosted), (1, 2));
    world.validate_invariants().unwrap();
}

#[test]
fn a_guest_who_was_hosted_offers_their_host_the_first_meal_at_their_own_table() {
    // Two worlds alike in every way but one meal: in one, P sat Q down to a meal at P's table.
    let (mut fed, mut never) = (world(), world());
    let dish = porridge(&fed);
    for world in [&mut fed, &mut never] {
        here_together(world, &[Q, R]);
        // Q is fond of R, and knows P a little.
        for (to, affinity) in [(R, 1000), (P, 20)] {
            let at = world.ensure_relationship(Q, to).unwrap();
            world.players[Q.index()].relations[at].affinity = a2_base::Signed::new(affinity);
        }
    }
    cooked(&mut fed, P, dish, 1, 1);
    host(&mut fed, P, Q, dish);
    // Later, fed, Q holds a pot of their own at the table with a serving to spare, and the rest of
    // the town is out, so that the three of them are all Q has an eye for.
    for world in [&mut fed, &mut never] {
        let (here, out) = (world.players[Q.index()].body.location, crate::life::larder::provisions::open_ground(&world.content));
        for person in world.players.iter_mut().filter(|person| ![P, Q, R].contains(&person.id) && person.body.location == here) { person.body.location = out; }
        let fed_condition = world.content.fare.as_ref().unwrap().fed;
        world.players[Q.index()].conditions.clear();
        world.apply_condition(Q, fed_condition, 2);
        cooked(world, Q, dish, 1, 1);
    }
    let first_offer = |world: &World| a2_agent::decide(&world.observe(Q), &world.content).acts.iter().find_map(|act| match act { Act::Propose { to, proposal: Proposal::Meal { .. }, .. } => Some(*to), _ => None });
    assert_eq!(first_offer(&fed), Some(P), "the meal owed is the first given");
    assert!(first_offer(&never).is_some_and(|to| to != P), "owing nobody, the warmest tie at the table is asked");
    // P sits down to it: a meal returned.
    let at = fed.players[Q.index()].body.location;
    let window = Window { start: fed.time, end: fed.time.plus_minutes(60) };
    fed.propose(Q, P, Proposal::Meal { dish, at, window }, None).unwrap();
    let message = *fed.players[P.index()].standing.inbox.last().unwrap();
    fed.reply(P, message, true).unwrap();
    assert_eq!(told(&fed, "meal-returned"), [vec![Q, P]]);
    fed.validate_invariants().unwrap();
}
