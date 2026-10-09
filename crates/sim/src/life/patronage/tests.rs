//! A house's dealings beyond its menu, at the resolver, on the shipped pack.
use a2_base::ids::*;
use a2_base::SimTime;
use a2_protocol::{Bundle, Failure, Good, Proposal, Window};
use crate::life::larder::provisions::{give, held, kind, world, P, Q};
use crate::state::{BreakReason, OStatus};
use crate::World;

fn told(world: &World, name: &str) -> Vec<(Vec<PlayerId>, i32, Option<i32>)> {
    world.chronicle.iter().filter(|event| world.content.chronicle_kinds[event.kind.index()].name == name).map(|event| (event.actors.clone(), event.value, event.second)).collect()
}
/// An order from P of `qty` of `name` at `grade` or better, for `price`, brought to where both
/// stand from two days on.
fn order(world: &World, name: &str, grade: u8, qty: u16, price: u32) -> (Proposal, SimTime) {
    let start = world.time.plus_minutes(2 * a2_base::time::MINUTES_PER_DAY);
    let proposal = Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount: price }] }, want: Bundle { goods: vec![Good::Graded { kind: kind(&world.content, name), grade, qty }] },
        at: world.players[P.index()].body.location, window: Window { start, end: start.plus_minutes(360) } };
    (proposal, start)
}
/// P asks Q, and Q agrees: says which agreement it is.
fn agreed(world: &mut World, proposal: Proposal) -> CommitmentId {
    world.propose(P, Q, proposal, None).unwrap();
    let id = world.standing.commitments.last().unwrap().id;
    let message = *world.players[Q.index()].standing.inbox.last().unwrap();
    world.reply(Q, message, true).unwrap();
    id
}

#[test]
fn an_order_for_a_fish_not_yet_caught_is_met_by_a_better_one_paid_for_and_told() {
    let mut world = world();
    assert_eq!(world.players[P.index()].body.location, world.players[Q.index()].body.location, "both begin in the town");
    assert!(held(&world, Q, "Silver Sardine").is_empty(), "Q has caught nothing yet");
    let (proposal, start) = order(&world, "Silver Sardine", 1, 2, 30);
    let id = agreed(&mut world, proposal);
    // Q goes and catches two, better than plain; the day comes.
    give(&mut world, Q, "Silver Sardine", 3, 2);
    let wallets = (world.players[P.index()].wallet, world.players[Q.index()].wallet);
    world.time = start;
    world.open_commitment(id);
    assert!(held(&world, Q, "Silver Sardine").is_empty());
    assert_eq!(held(&world, P, "Silver Sardine"), [(3, 2)], "what was asked or better");
    assert_eq!((world.players[P.index()].wallet, world.players[Q.index()].wallet), (wallets.0 - 30, wallets.1 + 30));
    assert!(world.standing.commitments[id.index()].obligations.iter().all(|duty| duty.status == OStatus::Met));
    let sardine = kind(&world.content, "Silver Sardine");
    assert_eq!(told(&world, "ingredient-brought"), [(vec![Q, P], i32::from(sardine.0), Some(30))]);
    world.validate_invariants().unwrap();
}

#[test]
fn what_a_shop_sells_is_never_awaited_and_a_worse_catch_does_not_meet_an_order() {
    let mut world = world();
    // Salt is bought, not gathered: asked of someone without it, it is simply not theirs to give.
    let (salt, _) = order(&world, "Salt", 1, 1, 5);
    assert_eq!(world.propose(P, Q, salt, None), Err(Failure::MissingItems));
    // Asked for a good sardine, Q brings only a plain one: nothing changes hands, and when the
    // day is out Q's promise is broken for want of the goods, not for want of trying.
    let (proposal, start) = order(&world, "Silver Sardine", 3, 1, 30);
    let id = agreed(&mut world, proposal);
    give(&mut world, Q, "Silver Sardine", 2, 1);
    world.time = start;
    world.open_commitment(id);
    assert_eq!(held(&world, Q, "Silver Sardine"), [(2, 1)]);
    world.time = start.plus_minutes(360);
    world.deadline(id);
    let owed = world.standing.commitments[id.index()].obligations.iter().find(|duty| duty.who == Q && matches!(duty.duty, crate::state::Duty::Give(_))).unwrap();
    assert_eq!(owed.status, OStatus::Broken(BreakReason::GoodsUnavailable));
    assert!(told(&world, "ingredient-brought").is_empty());
    world.validate_invariants().unwrap();
}
