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
/// Moves the clock to `time` with the test standing in for the scheduler: what it would have done
/// before then (waking whoever was spoken to, opening the window) the test does by hand.
fn clock_to(world: &mut World, time: SimTime) {
    world.queue.retain(|&(when, _), _| when >= time);
    world.move_clock(time);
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
    clock_to(&mut world, start);
    world.open_commitment(id);
    assert!(held(&world, Q, "Silver Sardine").is_empty());
    assert_eq!(held(&world, P, "Silver Sardine"), [(3, 2)], "what was asked or better");
    assert_eq!((world.players[P.index()].wallet, world.players[Q.index()].wallet), (wallets.0 - 30, wallets.1 + 30));
    assert!(world.standing.commitments.get(id.index()).expect("commitment ID is valid").obligations.iter().all(|duty| duty.status == OStatus::Met));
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
    clock_to(&mut world, start);
    world.open_commitment(id);
    assert_eq!(held(&world, Q, "Silver Sardine"), [(2, 1)]);
    clock_to(&mut world, start.plus_minutes(360));
    world.deadline(id);
    let commitment=world.standing.commitments.get(id.index()).expect("commitment ID is valid");
    let owed = commitment.obligations.iter().find(|duty| duty.who == Q && matches!(duty.duty, crate::state::Duty::Give(_))).unwrap();
    assert_eq!(owed.status, OStatus::Broken(BreakReason::GoodsUnavailable));
    assert!(told(&world, "ingredient-brought").is_empty());
    world.validate_invariants().unwrap();
}

/// A stall of P's in the town with three servings of porridge left at the day's end, kept for an
/// hour at no price.
fn leftovers() -> (World, ItemKindId) {
    let mut world = world();
    let dish = kind(&world.content, "Barley Porridge");
    world.add_graded(P, dish, 1, 3, Some(crate::ledger::Source::Birth)).unwrap();
    world.players[P.index()].activity = None;
    let opened = a2_protocol::Act::OpenCounter { kind: a2_protocol::CounterKind::Stall, menu: vec![a2_protocol::MenuLine { kind: dish, price: 0 }] };
    let report = world.apply(P, a2_protocol::Turn { acts: vec![opened], action: a2_protocol::Action::KeepCounter { hours: 1 } });
    assert_eq!((report.act_failures, report.action_failure), (Vec::new(), None));
    (world, dish)
}
fn order_free(world: &mut World, diner: PlayerId, dish: ItemKindId) -> Result<(), Failure> {
    world.players[diner.index()].activity = None;
    let report = world.apply(diner, a2_protocol::Turn { acts: vec![a2_protocol::Act::Order { keeper: P, kind: dish, grade: 1 }], action: a2_protocol::Action::Wait { minutes: 1 } });
    world.players[diner.index()].activity = None;
    report.act_failures.into_iter().next().map_or(Ok(()), |(_, failure)| Err(failure))
}

#[test]
fn what_a_counter_has_left_is_eaten_free_by_whoever_orders_it_told_and_remembered_of_the_keeper() {
    let (mut world, dish) = leftovers();
    let here = world.players[P.index()].body.location;
    let diners: Vec<PlayerId> = (1..world.players.len()).map(|raw| PlayerId(u32::try_from(raw).unwrap())).filter(|id| world.players[id.index()].body.location == here).take(3).collect();
    assert_eq!(diners.len(), 3, "three people in the town to give it to");
    // A diner with nothing at all is fed: the charity route for the insolvent. Col moves as a
    // world that keeps its money moves it.
    let poorest = diners[0];
    let all = world.players[poorest.index()].wallet;
    world.players[poorest.index()].wallet = 0;
    world.players[P.index()].wallet += all;
    let wallets: Vec<u32> = diners.iter().map(|id| world.players[id.index()].wallet).collect();
    for &diner in &diners { order_free(&mut world, diner, dish).unwrap(); }
    assert_eq!(diners.iter().map(|id| world.players[id.index()].wallet).collect::<Vec<_>>(), wallets, "nothing paid");
    assert!(diners.iter().all(|id| world.players[id.index()].larder.tally.meals == 1), "each ate there");
    assert!(held(&world, P, "Barley Porridge").is_empty() && diners.iter().all(|id| held(&world, *id, "Barley Porridge").is_empty()), "nothing left over, nothing carried");
    assert_eq!(told(&world, "meal-given"), diners.iter().map(|id| (vec![P, *id], i32::from(dish.0), Some(0))).collect::<Vec<_>>());
    // Three meals given are a deed, and those who saw it know it of the keeper.
    let deed_fact = world.content.runtime.fact(a2_content::runtime::FactName::Deed).unwrap();
    let fed = world.content.deeds.iter().find(|deed| deed.name == "fed-the-hungry").expect("the pack has the deed").id;
    let key = crate::state::FactKey { kind: deed_fact, a: P.0, b: u32::from(fed.0) };
    assert!(world.knowledge_of(diners[2], &key).is_some_and(|belief| belief.value >= 1));
    world.validate_invariants().unwrap();
}

/// A guild of two at a hall in place 0 with a mess and a soup kitchen of `places`, and three
/// outsiders there: two in want and one who is not. The members have eaten.
struct Kitchen { world: World, table: crate::life::larder::fixture::Table, poor: PlayerId, poorer: PlayerId, comfortable: PlayerId }
const LEADER: PlayerId = PlayerId(0);
const MEMBER: PlayerId = PlayerId(1);
fn kitchen(places: i16) -> Kitchen {
    use a2_content::guilds::{GuildLevel, GuildStandardDef, GuildWorkDef};
    let base = crate::guilds::tests::world();
    let mut content = base.content.as_ref().clone();
    content.population.count = 5;
    content.names = (0..5).map(|id| format!("Person {id}")).collect();
    let table = crate::life::larder::fixture::lay(&mut content);
    content.dishes.iter_mut().find(|dish| dish.item == table.bread).unwrap().keeps = true;
    content.guilds.levels = (0..6).map(|_| GuildLevel { members: 48, officers: 6, standards: 5, works: 10, ..Default::default() }).collect();
    content.guilds.works = (0..16).map(|_| GuildWorkDef { cost: 20, upkeep: 5, effect: 2, ..Default::default() }).collect();
    content.guilds.works[a2_protocol::GuildWork::SoupKitchen as usize].effect = places;
    content.guilds.standards = (0..12).map(|_| GuildStandardDef { cost: 10, cooldown_days: 7, ..Default::default() }).collect();
    content.dwellings.push(a2_content::DwellingDef { id: DwellingId(0), name: "Hall".into(), location: LocationId(0), rung: a2_content::DwellingRung::Lease, rent_weekly: Some(5), price: None, beds: 6, comfort: 2, features: Vec::new(), furnish_slots: 10, describe: String::new(), drawback: String::new() });
    for name in ["guild-work-built", "meal-given"] {
        content.chronicle_kinds.push(a2_content::ChronicleKindDef { id: ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()), name: name.into(), significance: 60, schema: crate::tests::shipped_schema(name), consequences: Vec::new(), magnitude_curve: None });
    }
    content.patronage.alms_below = 10;
    content.resolve_runtime().unwrap();
    let mut world = World::new(&content, &a2_battle::BattlePack::default(), 7);
    crate::guilds::tests::accept(&mut world, LEADER, MEMBER);
    // A guild above the first level is always under some rule; its purse is the leader's col given.
    world.groups[0].guild.level = 3; world.charter(GroupId(0)); world.groups[0].guild.rule = Some(a2_protocol::GuildRule::Founder); world.groups[0].guild.halls.push(DwellingId(0));
    world.give_purse(LEADER, 100).unwrap();
    for work in [a2_protocol::GuildWork::Mess, a2_protocol::GuildWork::SoupKitchen] { world.build_work(LEADER, work, DwellingId(0)).unwrap(); }
    // Two loaves that keep in the common store.
    world.add_graded(LEADER, table.bread, 2, 2, Some(crate::ledger::Source::Birth)).unwrap();
    world.group_stow(LEADER, &Bundle { goods: vec![Good::Graded { kind: table.bread, grade: 2, qty: 2 }] }).unwrap();
    let (poor, poorer, comfortable) = (PlayerId(2), PlayerId(3), PlayerId(4));
    // Col moves between people, as a world that keeps its money moves it: the poor keep a little.
    for (who, keep) in [(poor, 6), (poorer, 2)] {
        let spare = world.players[who.index()].wallet - keep;
        world.players[who.index()].wallet = keep;
        world.players[comfortable.index()].wallet += spare;
    }
    for person in &mut world.players { person.body.location = LocationId(0); person.larder.ate_today = false; }
    for member in [LEADER, MEMBER] { world.players[member.index()].larder.ate_today = true; world.apply_condition(member, table.fed, 2); }
    for outsider in [poor, poorer, comfortable] { world.apply_condition(outsider, table.hungry, 1); }
    Kitchen { world, table, poor, poorer, comfortable }
}
fn ate(world: &World, who: PlayerId) -> bool { world.players[who.index()].larder.ate_today }

#[test]
fn a_soup_kitchen_feeds_those_in_want_the_poorest_first_from_the_pot_then_the_store_as_far_as_its_places() {
    let Kitchen { mut world, table, poor, poorer, comfortable } = kitchen(8);
    // The leader holds one serving of a pot cooked for the hall.
    world.add_graded(LEADER, table.chowder, 3, 1, Some(crate::ledger::Source::Birth)).unwrap();
    world.daily_guild_halls();
    assert!(ate(&world, poorer) && ate(&world, poor), "both in want are fed");
    assert!(!ate(&world, comfortable), "nobody is fed for nothing who could buy their supper");
    assert_eq!(told(&world, "meal-given"), [(vec![LEADER, poorer], i32::from(table.chowder.0), Some(1)), (vec![LEADER, poor], i32::from(table.bread.0), Some(1))],
        "the poorest from the pot, the next from the store, served by the member who is there");
    assert_eq!(world.groups[0].store.iter().map(|lot| lot.good.clone()).collect::<Vec<_>>(), [Good::Graded { kind: table.bread, grade: 2, qty: 1 }]);
    world.validate_invariants().unwrap();
}

#[test]
fn a_soup_kitchen_lays_no_more_places_than_it_has_and_none_with_nobody_of_the_guild_there() {
    let Kitchen { mut world, poor, poorer, .. } = kitchen(1);
    world.daily_guild_halls();
    assert!(ate(&world, poorer) && !ate(&world, poor), "one place: the poorest");
    let Kitchen { mut world, poor, poorer, .. } = kitchen(8);
    for member in [LEADER, MEMBER] { world.players[member.index()].body.location = LocationId(1); }
    world.daily_guild_halls();
    assert!(!ate(&world, poorer) && !ate(&world, poor), "nobody to serve, nothing laid");
    assert!(told(&world, "meal-given").is_empty());
}

/// The paired case of the cold snap: the same kitchen, the same people, the same supper, and
/// only the sky differs. On a mild day it feeds those in want; on a day of frost it feeds
/// whoever comes in wanting a meal.
#[test]
fn a_soup_kitchen_feeds_whoever_comes_in_on_a_cold_day_and_only_those_in_want_on_a_mild_one() {
    for (weather, comfortable_fed) in [(a2_base::Weather::Clear, false), (a2_base::Weather::Snow, true)] {
        let Kitchen { mut world, table, comfortable, poor, poorer } = kitchen(8);
        std::sync::Arc::make_mut(&mut world.content).garden.frost = vec![a2_base::Weather::Snow];
        world.weather = weather;
        // Enough in the store for everyone.
        world.add_graded(LEADER, table.bread, 2, 2, Some(crate::ledger::Source::Birth)).unwrap();
        world.group_stow(LEADER, &Bundle { goods: vec![Good::Graded { kind: table.bread, grade: 2, qty: 2 }] }).unwrap();
        assert_eq!(world.cold_day(), comfortable_fed);
        world.daily_guild_halls();
        assert!(ate(&world, poorer) && ate(&world, poor));
        assert_eq!(ate(&world, comfortable), comfortable_fed, "weather {weather:?}");
    }
}

/// The grocer in the town where the shipped world begins, and the price it lists eggs at.
fn grocer(world: &World) -> (VendorId, u32) {
    let eggs = kind(&world.content, "Eggs");
    let here = world.players[P.index()].body.location;
    world.content.vendors.iter().filter(|vendor| vendor.location == here).find_map(|vendor| vendor.stock.iter().find(|stock| stock.item == eggs).map(|stock| (vendor.id, u32::from(stock.price)))).expect("the town's grocer sells eggs")
}

#[test]
fn a_shop_asks_more_for_eggs_out_of_their_season_at_the_quote_and_at_the_counter() {
    let mut world = world();
    let eggs = kind(&world.content, "Eggs");
    let (grocer, listed) = grocer(&world);
    let quoted = |world: &World| world.observe(P).here.vendors.iter().find(|vendor| vendor.vendor == grocer).and_then(|vendor| vendor.stock.iter().find(|stock| stock.kind == eggs)).unwrap().buy_price;
    // A run begins in winter, when hens lay little.
    assert!(!world.content.in_season(eggs, world.time.day()));
    let dear = world.shelf_price(eggs, listed);
    assert_eq!(dear, listed * u32::from(world.content.patronage.out_of_season) / 1000);
    assert!(dear > listed);
    assert_eq!(quoted(&world), world.vendor_charge(P, dear));
    let wallet = world.players[P.index()].wallet;
    world.players[P.index()].activity = None;
    let report = world.apply(P, a2_protocol::Turn { acts: vec![a2_protocol::Act::Buy { vendor: grocer, item: eggs, qty: 1 }], action: a2_protocol::Action::Wait { minutes: 1 } });
    assert!(report.act_failures.is_empty());
    assert_eq!(world.players[P.index()].wallet, wallet - world.vendor_charge(P, dear), "charged what was quoted");
    // In spring they are at their listed price again; salt never had a season.
    world.time = SimTime(110 * a2_base::time::MINUTES_PER_DAY);
    assert_eq!(world.shelf_price(eggs, listed), listed);
    assert_eq!(quoted(&world), world.vendor_charge(P, listed));
    let salt = kind(&world.content, "Salt");
    world.time = SimTime::ZERO;
    assert_eq!(world.shelf_price(salt, 3), 3);
}

#[test]
fn the_countryside_yields_nothing_out_of_its_season() {
    let mut world = world();
    let mushroom = kind(&world.content, "Brown Cap Mushroom");
    let at = world.content.ingredients.iter().find(|raw| raw.item == mushroom).and_then(|raw| match raw.from { a2_content::Origin::Forage(at) => Some(at), _ => None }).expect("foraged");
    assert!(!world.countryside_forageable(at).contains(&mushroom), "no mushrooms in winter");
    world.time = SimTime(250 * a2_base::time::MINUTES_PER_DAY);
    assert_eq!(world.content.season(world.time.day()), Some(a2_content::Season::Summer));
    assert!(world.countryside_forageable(at).contains(&mushroom), "and plenty in summer");
}

#[test]
fn a_menu_posted_is_told_by_its_first_line_and_one_unchanged_is_not() {
    let (mut world, dish) = leftovers();
    assert_eq!(told(&world, "menu-posted"), [(vec![P], i32::from(dish.0), Some(0))], "the menu it opened with");
    let post = |world: &mut World, price: u32| {
        world.players[P.index()].activity = None;
        let report = world.apply(P, a2_protocol::Turn { acts: vec![a2_protocol::Act::PostMenu { menu: vec![a2_protocol::MenuLine { kind: dish, price }] }], action: a2_protocol::Action::Wait { minutes: 1 } });
        assert!(report.act_failures.is_empty());
    };
    post(&mut world, 5);
    post(&mut world, 5);
    assert_eq!(told(&world, "menu-posted"), [(vec![P], i32::from(dish.0), Some(0)), (vec![P], i32::from(dish.0), Some(5))]);
}

fn act(world: &mut World, id: PlayerId, act: a2_protocol::Act) -> Result<(), Failure> {
    world.players[id.index()].activity = None;
    let report = world.apply(id, a2_protocol::Turn { acts: vec![act], action: a2_protocol::Action::Wait { minutes: 1 } });
    world.players[id.index()].activity = None;
    report.act_failures.into_iter().next().map_or(Ok(()), |(_, failure)| Err(failure))
}
/// P keeps a counter in the town, here one allowed to serve fine porridge (grade 4), with three
/// on it at no price; the others in the town, ascending.
fn a_fine_house() -> (World, ItemKindId, Vec<PlayerId>) {
    let (mut world, dish) = leftovers();
    std::sync::Arc::make_mut(&mut world.content).counters.stall_grade = 5;
    world.add_graded(P, dish, 4, 3, Some(crate::ledger::Source::Birth)).unwrap();
    let here = world.players[P.index()].body.location;
    let others = (1..world.players.len()).map(|raw| PlayerId(u32::try_from(raw).unwrap())).filter(|id| world.players[id.index()].body.location == here).collect();
    (world, dish, others)
}
fn praise_of(world: &World, keeper: PlayerId) -> crate::state::FactKey {
    let deed = world.content.patronage.praise_deed.expect("the pack praises by a deed");
    crate::state::FactKey { kind: world.content.runtime.fact(a2_content::runtime::FactName::Deed).unwrap(), a: keeper.0, b: u32::from(deed.0) }
}

#[test]
fn a_meal_at_a_counter_is_reviewed_once_on_the_towns_board_and_its_praise_is_learned_by_those_there_and_by_readers() {
    let (mut world, dish, others) = a_fine_house();
    let (critic, witness, reader) = (others[0], others[1], others[2]);
    let here = world.players[P.index()].body.location;
    assert_eq!(world.content.locations[here.index()].kind, a2_content::LocationKind::Town);
    // Without a meal there is nothing to review.
    assert_eq!(act(&mut world, critic, a2_protocol::Act::Review { keeper: P }), Err(Failure::InvalidParams));
    act(&mut world, critic, a2_protocol::Act::Order { keeper: P, kind: dish, grade: 4 }).unwrap();
    assert_eq!(world.observe(critic).me.larder.last_counter, Some(a2_protocol::CounterVisit { keeper: P, kind: dish, grade: 4, day: world.time.day() }));
    // The reader is out of the town while the review goes up.
    let away = world.content.edges.iter().find(|edge| edge.from == here && edge.minutes > 0).expect("a way out").to;
    world.players[reader.index()].body.location = away;
    act(&mut world, critic, a2_protocol::Act::Review { keeper: P }).unwrap();
    assert_eq!(told(&world, "counter-reviewed"), [(vec![critic, P], 4, None)]);
    assert_eq!(world.observe(witness).me.registry.expect("the board is seen in the town").reviews, [a2_protocol::ReviewPosting { keeper: P, critic, stars: 4, day: world.time.day() }]);
    // Four stars praise the house: everyone at the board saw it said.
    let praise = praise_of(&world, P);
    assert!(world.knowledge_of(witness, &praise).is_some_and(|held| held.value >= 1));
    assert!(world.knowledge_of(reader, &praise).is_none());
    // One meal is reviewed once.
    assert_eq!(act(&mut world, critic, a2_protocol::Act::Review { keeper: P }), Err(Failure::InvalidParams));
    // Back in the town, the reader reads the board and learns it at the board's word.
    world.players[reader.index()].body.location = here;
    world.read_registry(reader);
    let read = world.knowledge_of(reader, &praise).expect("read on the board");
    assert_eq!((read.value, read.confidence.get(), read.source.clone()), (1, world.content.renown.board_confidence, crate::state::Source::Registry(here)));
    world.validate_invariants().unwrap();
}

#[test]
fn a_review_is_posted_only_in_a_town_and_comes_down_when_it_has_stood_its_time() {
    let (mut world, dish, others) = a_fine_house();
    let diner = others[0];
    act(&mut world, diner, a2_protocol::Act::Order { keeper: P, kind: dish, grade: 4 }).unwrap();
    let here = world.players[P.index()].body.location;
    let field = crate::life::larder::provisions::open_ground(&world.content);
    world.players[diner.index()].body.location = field;
    assert_eq!(act(&mut world, diner, a2_protocol::Act::Review { keeper: P }), Err(Failure::NotAllowedHere));
    world.players[diner.index()].body.location = here;
    act(&mut world, diner, a2_protocol::Act::Review { keeper: P }).unwrap();
    assert_eq!(world.patronage.reviews.len(), 1);
    // A meal too long ago is forgotten; a review that has stood its time comes down.
    let stands = u32::from(world.content.patronage.review_stands);
    world.time = SimTime((world.time.day() + stands) * a2_base::time::MINUTES_PER_DAY);
    world.day_patronage();
    assert!(world.patronage.reviews.is_empty() && world.patronage.visits.is_empty());
}
