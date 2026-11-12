//! A keeper's want for a gathered ingredient, the gatherer who takes it and goes after it.
use super::*;
use a2_base::{Permille, SimTime};
use a2_content::*;
use a2_protocol::*;
use crate::agent::fixtures::{pack, subjective, view, zone_belief};
use crate::agent::life::fixtures::fixture;

const COOKING: SkillId = SkillId(3);
const FISHING: SkillId = SkillId(4);
const KEEPER: PlayerId = PlayerId(0);
const ANGLER: PlayerId = PlayerId(1);
const BROOK: LocationId = LocationId(1);

/// A town (place 0) with a kitchen and a grocer selling salt, a brook in the field next to it
/// (place 1) where trout bite for anyone, and a supper of trout and salt any cook can make at
/// a kitchen: the finest thing the town's cooks could serve, if someone brought the trout.
struct Brook { content: Content, trout: ItemKindId, salt: ItemKindId, supper: ItemKindId, angler: CareerId }
fn brook() -> Brook {
    let mut content = pack();
    fixture::lay(&mut content);
    content.skills.push(SkillDef { id: COOKING, name: "cooking".into() });
    content.skills.push(SkillDef { id: FISHING, name: "fishing".into() });
    let add = |content: &mut Content, name: &str, kind: ItemKind, rarity: ItemRarity, sell: u32| {
        let id = ItemKindId(u16::try_from(content.items.len()).unwrap());
        content.items.push(ItemKindDef { id, name: name.into(), kind, rarity, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: sell, sell_price: sell, weapon_type: None, armor_slot: None });
        id
    };
    let trout = add(&mut content, "Brook Trout", ItemKind::Ingredient, ItemRarity::Uncommon, 10);
    let salt = add(&mut content, "Salt", ItemKind::Ingredient, ItemRarity::Common, 1);
    let supper = add(&mut content, "Trout Supper", ItemKind::Food, ItemRarity::Uncommon, 0);
    content.fish.push(FishDef { item: trout, named: false, strength: None, lore: None });
    content.ingredients.push(IngredientDef { item: salt, group: Some(FoodGroup::Spice), from: Origin::Shop(None) });
    content.dishes.push(DishDef { item: supper, savour: FoodGroup::Fish, price: None, home_food: None, genuine: false, keeps: false });
    content.waters.push(WaterDef { id: WaterId(0), name: "The Brook".into(), location: BROOK, hidden: false, describe: String::new(), stock_per_day: 100, named_fish: None,
        catches: vec![CatchDef { fish: trout, weight: 1000, min_proficiency: 0, hours: None, weather: None, bait: None }] });
    content.recipes.push(RecipeDef { id: RecipeId(u16::try_from(content.recipes.len()).unwrap()), name: "trout-supper".into(), craft: COOKING, station: Station::Kitchen, tier: ItemRarity::Uncommon, makes: Made::Item(supper), quantity: 1,
        difficulty: 0, minutes: 60, fuel: Vec::new(), parts: Vec::new(), keys: Vec::new(), ingredients: vec![(IngredientNeed::Item(trout), 2), (IngredientNeed::Item(salt), 1)], servings: Some(4), batch_days: 0, ages: false, needs_cask: false });
    let angler = CareerId(u16::try_from(content.careers.len()).unwrap());
    content.careers.push(CareerDef { id: angler, name: "angler".into(), slot: Some(FISHING), goals: Vec::new(), considerations: Vec::new() ,settled:None});
    content.verbs.push(VerbDef { id: VerbId(u16::try_from(content.verbs.len()).unwrap()), name: "fish".into(), kind: VerbKind::Action, resolver: "fish".into(), describe: String::new(), min_minutes: 60, max_minutes: 240, fatigue_per_hour: 0, learns: Vec::new(), chronicles: Vec::new() });
    content.angling.worth_by_grade = [700, 1000, 1300, 1700, 2500];
    content.patronage = PatronageDef { want_days: 2, want_markup: 1500, alms_below: 10, alms_wait: 180, out_of_season: 1500, ..Default::default() };
    content.counters = CounterDef { diners_per_hour: 6, menu_lines: 6, stall_grade: 2, stall_price: 7, stall_fee: 2, restaurant_kitchen_cap: 5, markup: 500, signature_grade: 3, signature_praise: 6, regular_visits: 3 };
    content.resolve_runtime().unwrap();
    Brook { content, trout, salt, supper, angler }
}

fn seen(player: PlayerId) -> PerceivedPlayer {
    PerceivedPlayer {joining_party:None, mark: Default::default(), rank: None, spouse: None, gender: a2_base::Gender::Woman, age: 30, group: None, asked_turnback: false, nerve_band: 0, player, level: 3, weapon: None, party: None, raid: None, missing_parts: Vec::new(), hurt: Default::default() }
}
fn known(player: PlayerId, occupation: Option<CareerId>) -> RelationshipStatus {
    RelationshipStatus { reliability: Default::default(), routine_kept: 0, routine_broken: 0,presumed:Vec::new(),answers:Default::default(), fights: 0, player, affinity: 0, trust: 0, respect: 0, familiarity: Permille::ZERO, friend: false, memories: Vec::new(), seen: None, dead: false, occupation }
}
fn grocer(world: &Brook) -> VendorStatus {
    VendorStatus { vendor: VendorId(9), stock: vec![VendorStock { kind: world.salt, buy_price: 1, sell_price: 0 }], buyback: Vec::new(), services: Vec::new() }
}
fn offered(actor: &Observation, content: &Content) -> Vec<Candidate> {
    let mut content = content.clone();
    let subject = subjective(actor, &mut content);
    candidates(&Deliberation::new(&subject, &content), &content)
}

/// The keeper of a stall in the town, at it, with a kitchen to hand and an angler beside them.
fn keeper(world: &Brook) -> Observation {
    let mut actor = view();
    actor.me.id = KEEPER;
    actor.me.skills.push(SkillStatus { slot: 1, skill: COOKING, proficiency: Permille::new(300) });
    actor.me.counter = Some(CounterStatus { at: LocationId(0), kind: CounterKind::Stall, menu: vec![MenuLine { kind: world.supper, price: 7 }], shift: 0, served: 0, takings: 0, rumours: Vec::new() });
    actor.here.life.stations = vec![StationQuote { station: a2_base::Station::Kitchen, fee: 0, shift: 0 }];
    actor.here.vendors = vec![grocer(world)];
    actor.here.players = vec![seen(ANGLER)];
    actor.relationships = vec![known(ANGLER, Some(world.angler))];
    actor
}

#[test]
fn a_keeper_asks_an_angler_here_for_the_fish_a_finer_dish_needs_and_nobody_for_what_a_shop_sells() {
    let world = brook();
    let actor = keeper(&world);
    let asked = offered(&actor, &world.content);
    let start = SimTime(now(&crate::view::AgentView::from_observation(&actor)).0 + 2 * a2_base::time::MINUTES_PER_DAY);
    // Two trout at fifteen col each: what a shop pays at the plain grade, and half as much again.
    let order = Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount: 30 }] }, want: Bundle { goods: vec![Good::Graded { kind: world.trout, grade: 1, qty: 2 }] },
        at: LocationId(0), window: Window { start, end: start.plus_minutes(360) } };
    assert_eq!(asked, [Candidate { score: world.content.agent_scoring.place_ingredient_order_priority, acts: vec![Act::Propose { to: ANGLER, proposal: order.clone(), via: None }], action: None }]);
    // Trout on a shelf here is bought, not asked for.
    let mut stocked = actor.clone();
    stocked.here.vendors[0].stock.push(VendorStock { kind: world.trout, buy_price: 12, sell_price: 0 });
    assert!(offered(&stocked, &world.content).is_empty());
    // Nobody here is held to fish: nobody is asked.
    let mut alone = actor.clone();
    alone.relationships = vec![known(ANGLER, None)];
    assert!(offered(&alone, &world.content).is_empty());
    // One want out at a time.
    let mut waiting = actor.clone();
    waiting.commitments = vec![CommitmentStatus { id: CommitmentId(0), proposer: KEEPER, recipient: ANGLER, proposal: order.clone(), state: CommitmentState::Proposed, obligations: Vec::new(), offered_items: Vec::new(), window: Some(Window { start, end: start.plus_minutes(360) }), location: Some(LocationId(0)) }];
    assert!(offered(&waiting, &world.content).is_empty());
    // Nor does anyone who keeps no counter, or is away from theirs, or cannot spare the price.
    let mut no_counter = actor.clone();
    no_counter.me.counter = None;
    assert!(offered(&no_counter, &world.content).is_empty());
    let mut poor = actor;
    poor.me.col = 29;
    assert!(offered(&poor, &world.content).is_empty());
}

/// An angler in the town, with the keeper's order of two trout in their inbox.
fn asked_angler(world: &Brook) -> Observation {
    let mut actor = view();
    actor.me.id = ANGLER;
    actor.me.skills.push(SkillStatus { slot: 1, skill: FISHING, proficiency: Permille::new(200) });
    actor.mind.career = Some(world.angler);
    actor.beliefs = vec![zone_belief(1, 1), zone_belief(2, 8)];
    let start = SimTime(now(&crate::view::AgentView::from_observation(&actor)).0 + 2 * a2_base::time::MINUTES_PER_DAY);
    let order = Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount: 30 }] }, want: Bundle { goods: vec![Good::Graded { kind: world.trout, grade: 1, qty: 2 }] },
        at: LocationId(0), window: Window { start, end: start.plus_minutes(360) } };
    actor.inbox = vec![InboxMessage { id: MessageId(0), from: KEEPER, time: SimTime::ZERO, content: MessageContent::Proposal(order), via: None, appeal: 0 }];
    actor.here.players = vec![seen(KEEPER)];
    actor
}
fn answer(actor: &Observation, content: &Content) -> Option<bool> {
    crate::agent::fixtures::decide(actor, content).acts.into_iter().find_map(|act| match act { Act::Reply { message: MessageId(0), accept } => Some(accept), _ => None })
}

#[test]
fn an_angler_takes_an_order_for_a_fish_only_knowing_a_water_where_it_bites() {
    let world = brook();
    let actor = asked_angler(&world);
    assert_eq!(answer(&actor, &world.content), Some(true), "the brook next to the town has trout");
    // Knowing of no water that yields it, they have no way to bring it, and say so.
    let mut lost = actor.clone();
    lost.here.routes.retain(|route| route.to != BROOK);
    lost.beliefs = vec![zone_belief(2, 8)];
    assert_eq!(answer(&lost, &world.content), Some(false));
    // Nor someone who has not the hand for it.
    let mut unskilled = world.content.clone();
    unskilled.waters[0].catches[0].min_proficiency = 900;
    assert_eq!(answer(&actor, &unskilled), Some(false));
}

/// The angler's own promise, taken: two trout to the keeper's counter in two days.
fn promise(actor: &Observation) -> CommitmentStatus {
    let Some(MessageContent::Proposal(order)) = actor.inbox.first().map(|message| message.content.clone()) else { unreachable!("the angler was asked") };
    let Proposal::Exchange { give, want, at, window } = order.clone() else { unreachable!("an order is an exchange") };
    CommitmentStatus { id: CommitmentId(3), proposer: KEEPER, recipient: ANGLER, proposal: order, state: CommitmentState::Active,
        obligations: vec![ObligationStatus { player: KEEPER, duty: ObligationDuty::Give { goods: give }, state: ObligationState::Pending },
            ObligationStatus { player: ANGLER, duty: ObligationDuty::Give { goods: want }, state: ObligationState::Pending }],
        offered_items: Vec::new(), window: Some(window), location: Some(at) }
}

/// The paired case: two anglers alike in all but the order one of them took. The one who took
/// it walks out to the brook its trout are in and fishes there; the other does their own work.
#[test]
fn an_angler_who_took_an_order_goes_where_its_fish_bites_and_one_who_did_not_does_not() {
    let world = brook();
    let mut free = asked_angler(&world);
    free.inbox.clear();
    let mut bound = free.clone();
    bound.commitments = vec![promise(&asked_angler(&world))];
    assert!(offered(&free, &world.content).is_empty(), "nothing promised, nothing gone after");
    assert_eq!(offered(&bound, &world.content), [Candidate { score: world.content.agent_scoring.fill_ingredient_order_priority, acts: Vec::new(), action: Some(Action::Travel { to: BROOK }) }]);
    // At the brook they fish for it.
    for actor in [&mut free, &mut bound] { actor.me.location = BROOK; actor.here.location = BROOK; actor.here.routes = vec![RouteStatus { fee: 0, to: LocationId(0), minutes: 20 }]; }
    assert!(offered(&free, &world.content).is_empty());
    assert!(matches!(offered(&bound, &world.content)[..], [Candidate { action: Some(Action::Fish { water: WaterId(0), .. }), .. }]));
    // With the trout in hand at the grade asked or better, there is nothing more to go after.
    bound.me.larder.pantry = vec![Graded { kind: world.trout, grade: 3, qty: 2 }];
    assert!(offered(&bound, &world.content).is_empty());
    // And what is promised is not sold to a shop.
    bound.me.location = LocationId(0);
    bound.here.location = LocationId(0);
    bound.here.vendors = vec![VendorStatus { vendor: VendorId(9), stock: Vec::new(), buyback: vec![BuybackQuote { kind: world.trout, unit_price: 10 }], services: Vec::new() }];
    let mut content = world.content.clone();
    let subject = subjective(&bound, &mut content);
    let water = super::super::water::candidates(&Deliberation::new(&subject, &content), &content);
    assert!(!water.iter().flat_map(|candidate| &candidate.acts).any(|act| matches!(act, Act::Sell { item, .. } if *item == world.trout)), "{water:?}");
}

#[test]
fn a_promise_there_is_no_longer_time_to_keep_is_given_back_before_its_day() {
    let world = brook();
    let mut actor = asked_angler(&world);
    let mut taken = promise(&actor);
    actor.inbox.clear();
    // The window opens in half an hour: no time to walk to the brook, fish and come back.
    let soon = now(&crate::view::AgentView::from_observation(&actor)).plus_minutes(30);
    taken.window = Some(Window { start: soon, end: soon.plus_minutes(360) });
    actor.commitments = vec![taken];
    assert_eq!(offered(&actor, &world.content), [Candidate { score: world.content.agent_scoring.withdraw_materials_priority, acts: vec![Act::Withdraw { commitment: CommitmentId(3) }], action: None }]);
}

/// Standing at the water with no way back to where the fish are owed known is late without any
/// time being worked out: the promise is given back while its day is still ahead.
#[test]
fn a_promise_owed_where_no_way_back_is_known_is_given_back_before_its_day() {
    let world = brook();
    let mut actor = asked_angler(&world);
    let taken = promise(&actor);
    actor.inbox.clear();
    actor.commitments = vec![taken];
    actor.me.location = BROOK;
    actor.here.location = BROOK;
    actor.here.routes = Vec::new();
    // Past the first minute, where adding an unreachable time would not yet overflow the clock.
    actor.time = Clock { day: 1, minute_of_day: 600 };
    assert_eq!(offered(&actor, &world.content), [Candidate { score: world.content.agent_scoring.withdraw_materials_priority, acts: vec![Act::Withdraw { commitment: CommitmentId(3) }], action: None }]);
}
