//! A house's dealings beyond its menu, as the people in it decide them: leftovers given away,
//! what is given taken by those in want, and a soup kitchen waited for.
use a2_base::ids::*;
use a2_base::Permille;
use a2_content::*;
use a2_protocol::*;
use super::Candidate;
use crate::agent::fixtures::{pack, subjective, view};
use crate::agent::life::fixtures::fixture::{self, Table};
use crate::agent::Deliberation;

const COOKING: SkillId = SkillId(3);
const GREED: TraitId = TraitId(3);
const KEEPER: PlayerId = PlayerId(1);

/// The cognition pack with a table laid in the town (a tavern selling bread at four col), a
/// cook's craft, counters, a day with its evening and night, three days of bed and board kept
/// back, and a bunk at ten col.
fn laid() -> (Content, Table) {
    let mut content = pack();
    let table = fixture::lay(&mut content);
    content.skills.push(SkillDef { id: COOKING, name: "cooking".into() });
    content.counters = CounterDef { diners_per_hour: 6, menu_lines: 6, stall_grade: 2, stall_price: 7, stall_fee: 2, restaurant_kitchen_cap: 5, markup: 500, signature_grade: 3, signature_praise: 6, regular_visits: 3 };
    content.leisure.evening_from = 1080;
    content.leisure.day = DayDef { wake: 360, night_from: 1380, late_per_level: 0, night_urge: 3000, work_urge: 3000, keep_days: 3, meals_a_day: 2 };
    content.locations[0].inn_price = 10;
    content.materials_rules.leaning = 600;
    content.guilds.mess_minute = 1080;
    content.patronage = PatronageDef { want_days: 2, want_markup: 1500, alms_below: 10, alms_wait: 180, out_of_season: 1500, ..Default::default() };
    (content, table)
}
fn decided<F: Fn(&Deliberation, &Content) -> Vec<Candidate>>(actor: &Observation, content: &Content, by: F) -> Vec<Candidate> {
    let mut content = content.clone();
    let subject = subjective(actor, &mut content);
    by(&Deliberation::new(&subject, &content), &content)
}
/// Sets the minute of the day on the run's first whole day: a run begins in the evening of day
/// zero, so earlier minutes of that day never come.
fn at(actor: &mut Observation, minute: u32) { actor.time = Clock { day: 1, minute_of_day: minute }; }

/// A keeper of a stall in the town in the evening, with two servings of bread left on it.
fn keeping(table: &Table, greed: i32) -> Observation {
    let mut actor = view();
    actor.me.skills.push(SkillStatus { slot: 1, skill: COOKING, proficiency: Permille::new(200) });
    actor.me.counter = Some(CounterStatus { at: LocationId(0), kind: CounterKind::Stall, menu: vec![MenuLine { kind: table.bread, price: 4 }], shift: 0, served: 0, takings: 0, rumours: Vec::new() });
    actor.me.larder.pantry = vec![Graded { kind: table.bread, grade: 2, qty: 2 }];
    actor.me.conditions = vec![ConditionStatus { kind: table.fed, grade: 2, until: a2_base::SimTime(100_000) }];
    actor.mind.traits.push(TraitStatus { kind: GREED, value: Permille::new(greed) });
    at(&mut actor, 1100);
    actor
}

#[test]
fn an_open_handed_keeper_gives_the_evenings_leftovers_and_a_grasping_one_lets_them_go() {
    let (content, table) = laid();
    let open_handed = keeping(&table, 300);
    let offers = decided(&open_handed, &content, super::counter::candidates);
    assert_eq!(offers, [
        Candidate { score: 0, acts: vec![Act::PostMenu { menu: vec![MenuLine { kind: table.bread, price: 0 }] }], action: None },
        Candidate { score: 3000, acts: Vec::new(), action: Some(Action::KeepCounter { hours: 1 }) },
    ]);
    // Already posted free, they keep it an hour more and post nothing new.
    let mut posted = open_handed.clone();
    posted.me.counter.as_mut().unwrap().menu[0].price = 0;
    assert_eq!(decided(&posted, &content, super::counter::candidates), [Candidate { score: 3000, acts: Vec::new(), action: Some(Action::KeepCounter { hours: 1 }) }]);
    // A grasping keeper lets it go to waste, and nothing is left to give once it is gone.
    assert!(decided(&keeping(&table, 800), &content, super::counter::candidates).is_empty());
    let mut empty = open_handed;
    empty.me.larder.pantry.clear();
    assert!(!decided(&empty, &content, super::counter::candidates).iter().any(|offer| offer.action == Some(Action::KeepCounter { hours: 1 })));
}

/// Someone hungry in the town with `col` to their name, where a counter is giving away bread.
fn at_a_free_counter(table: &Table, col: u32) -> Observation {
    let mut actor = view();
    actor.me.col = col;
    actor.me.conditions = vec![ConditionStatus { kind: table.hungry, grade: 1, until: a2_base::SimTime(100_000) }];
    actor.here.life.counters = vec![CounterQuote { keeper: KEEPER, kind: CounterKind::Stall, servings: vec![CounterServing { kind: table.bread, grade: 2, qty: 3, price: 0, mixed: false }], places: 6, rumours: Vec::new() }];
    actor
}

#[test]
fn a_free_serving_is_taken_by_the_hard_up_and_left_by_anyone_who_can_pay() {
    let (content, table) = laid();
    let free = Act::Order { keeper: KEEPER, kind: table.bread, grade: 2 };
    // Twenty col does not cover three days of two plain meals and a bunk: they are in want.
    let poor = at_a_free_counter(&table, 20);
    assert!(decided(&poor, &content, super::larder::candidates).iter().any(|offer| offer.acts.contains(&free)));
    // Someone with their keep in hand leaves what is given to those who need it.
    let comfortable = at_a_free_counter(&table, 1000);
    assert!(!decided(&comfortable, &content, super::larder::candidates).iter().any(|offer| offer.acts.contains(&free)));
}

/// Someone hard up whose meal has worn off, in the town where the tavern sells bread.
fn hard_up_at_the_tavern(content: &Content, table: &Table) -> Observation {
    let mut actor = view();
    actor.me.col = 20;
    let shop = &content.vendors[table.tavern.index()];
    actor.here.vendors = vec![VendorStatus { vendor: shop.id, stock: shop.stock.iter().map(|stock| VendorStock { kind: stock.item, buy_price: u32::from(stock.price), sell_price: 0 }).collect(), buyback: Vec::new(), services: Vec::new() }];
    actor
}

#[test]
fn someone_hard_up_holds_off_buying_supper_when_a_soup_kitchen_lays_its_places_soon() {
    let (content, table) = laid();
    let bought = |offers: &[Candidate]| offers.iter().flat_map(|offer| &offer.acts).any(|act| matches!(act, Act::Buy { item, .. } if *item == table.bread));
    let mut actor = hard_up_at_the_tavern(&content, &table);
    at(&mut actor, 1000);
    assert!(bought(&decided(&actor, &content, super::larder::candidates)), "with no soup kitchen here, supper is bought");
    actor.here.life.soup_kitchens = vec![GroupId(0)];
    assert!(!bought(&decided(&actor, &content, super::larder::candidates)), "eighty minutes before the kitchen's meal, they wait for it");
    // Too long before it, or once already hungry, they eat as they would.
    at(&mut actor, 700);
    assert!(bought(&decided(&actor, &content, super::larder::candidates)));
    at(&mut actor, 1000);
    actor.me.conditions = vec![ConditionStatus { kind: table.hungry, grade: 1, until: a2_base::SimTime(100_000) }];
    assert!(bought(&decided(&actor, &content, super::larder::candidates)));
}

#[test]
fn on_a_cold_day_anyone_waits_for_the_soup_kitchen_and_on_a_mild_one_only_the_hard_up() {
    let (mut content, table) = laid();
    content.garden.frost = vec![a2_base::Weather::Snow];
    // Someone with col to spare may sup on better than bread: any supper bought at the tavern counts.
    let bought = |offers: &[Candidate]| offers.iter().flat_map(|offer| &offer.acts).any(|act| matches!(act, Act::Buy { vendor, .. } if *vendor == table.tavern));
    let mut actor = hard_up_at_the_tavern(&content, &table);
    actor.me.col = 1000;
    actor.here.life.soup_kitchens = vec![GroupId(0)];
    at(&mut actor, 1000);
    assert!(bought(&decided(&actor, &content, super::larder::candidates)), "someone with their keep buys their supper on a mild day");
    actor.here.life.weather = a2_base::Weather::Snow;
    assert!(!bought(&decided(&actor, &content, super::larder::candidates)), "and on a day of snow comes in to the kitchen");
}

/// Two plain suppers a cook can make at the town's kitchen: barley gruel, of barley, and a
/// milk sop, of milk. Says the gruel, the sop and the barley and milk they are made of.
fn two_suppers(content: &mut Content) -> [ItemKindId; 4] {
    let add = |content: &mut Content, name: &str, kind: ItemKind| {
        let id = ItemKindId(u16::try_from(content.items.len()).unwrap());
        content.items.push(ItemKindDef { id, name: name.into(), kind, rarity: ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 4, sell_price: 1, weapon_type: None, armor_slot: None });
        id
    };
    let (gruel, sop, barley, milk) = (add(content, "Barley Gruel", ItemKind::Food), add(content, "Milk Sop", ItemKind::Food), add(content, "Barley", ItemKind::Ingredient), add(content, "Milk", ItemKind::Ingredient));
    for dish in [gruel, sop] { content.dishes.push(DishDef { item: dish, savour: FoodGroup::Grain, price: None, home_food: None, genuine: false, keeps: false }); }
    content.ingredients.push(IngredientDef { item: barley, group: Some(FoodGroup::Grain), from: Origin::Shop(None) });
    content.ingredients.push(IngredientDef { item: milk, group: Some(FoodGroup::Dairy), from: Origin::Shop(None) });
    for (name, makes, makings) in [("gruel", gruel, barley), ("sop", sop, milk)] {
        let id = RecipeId(u16::try_from(content.recipes.len()).unwrap());
        content.recipes.push(RecipeDef { id, name: name.into(), craft: COOKING, station: Station::Kitchen, tier: ItemRarity::Common, makes: Made::Item(makes), quantity: 1, difficulty: 0, minutes: 60,
            fuel: Vec::new(), parts: Vec::new(), keys: Vec::new(), ingredients: vec![(IngredientNeed::Item(makings), 2)], servings: Some(4), batch_days: 0, ages: false, needs_cask: false });
    }
    [gruel, sop, barley, milk]
}

/// The paired case of seasonal menus: one keeper, the same kitchen and the same grocer, whose
/// milk is dear in winter and plain-priced in spring, as the shops quote it. With nothing left
/// to serve, the keeper posts the supper they can cook most cheaply a serving: the gruel in
/// winter, the sop in spring, each at its cost and markup.
#[test]
fn the_same_keeper_at_the_same_shelves_posts_another_menu_as_the_seasons_turn() {
    let (mut content, _) = laid();
    let [gruel, sop, barley, milk] = two_suppers(&mut content);
    let mut keeper = view();
    keeper.me.skills.push(SkillStatus { slot: 1, skill: COOKING, proficiency: Permille::new(200) });
    keeper.me.counter = Some(CounterStatus { at: LocationId(0), kind: CounterKind::Stall, menu: vec![MenuLine { kind: gruel, price: 9 }], shift: 0, served: 0, takings: 0, rumours: Vec::new() });
    keeper.here.life.stations = vec![StationQuote { station: a2_base::Station::Kitchen, fee: 0, shift: 0 }];
    at(&mut keeper, 600);
    let shelves = |milk_price: u32| VendorStatus { vendor: VendorId(9), stock: vec![VendorStock { kind: barley, buy_price: 4, sell_price: 0 }, VendorStock { kind: milk, buy_price: milk_price, sell_price: 0 }], buyback: Vec::new(), services: Vec::new() };
    let posted = |keeper: &Observation| decided(keeper, &content, super::counter::candidates).into_iter().find_map(|offer| offer.acts.into_iter().find_map(|act| match act { Act::PostMenu { menu } => Some(menu), _ => None }));
    // Winter: the grocer's milk is dear, so the gruel is the cheaper supper.
    let mut winter = keeper.clone();
    winter.here.vendors = vec![shelves(9)];
    winter.me.counter.as_mut().unwrap().menu = vec![MenuLine { kind: sop, price: 1 }];
    assert_eq!(posted(&winter), Some(vec![MenuLine { kind: gruel, price: 3 }]), "two barley at four for four servings, and half again for the work");
    // Spring: milk is plentiful and cheap, so the sop is.
    let mut spring = keeper;
    spring.here.vendors = vec![shelves(2)];
    assert_eq!(posted(&spring), Some(vec![MenuLine { kind: sop, price: 2 }]));
}

const PRAISED: DeedKindId = DeedKindId(0);
const PANNED: DeedKindId = DeedKindId(1);
const BOARD: LocationId = LocationId(0);
/// The laid pack with the deeds a review praises and pans by, and the deed fact a review is
/// learned as.
fn reviewing() -> (Content, Table, FactKindId) {
    let (mut content, table) = laid();
    for (id, name, regard) in [(PRAISED, "well-reviewed", 600), (PANNED, "ill-reviewed", -400)] {
        content.deeds.push(DeedDef { id, name: name.into(), describe: String::new(), witness: DeedWitness::AllPresent, unit: DeedUnit::Event, every: 1, weight: 150, regard, news: Permille::new(700), decay_per_day: 2 });
    }
    let deed = FactKindId(u16::try_from(content.facts.len()).unwrap());
    content.facts.push(FactKindDef { id: deed, name: "deed".into(), args: vec![FactType::Player, FactType::Deed], value: FactType::Yield, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 24, price: 0, lie_allowed: false, truth: None, track: false });
    content.patronage.review_days = 3;
    content.patronage.review_stands = 30;
    content.patronage.praise_stars = 4;
    content.patronage.pan_stars = 1;
    content.patronage.praise_deed = Some(PRAISED);
    content.patronage.pan_deed = Some(PANNED);
    content.patronage.critic_curiosity = 800;
    (content, table, deed)
}

/// The paired case of a critic's review: two stalls in the town serve the same bread at the same
/// grade, the first at five col and the second at four. A diner who has heard nothing eats at the
/// cheaper; one who read the praise of the first keeper on the notice board eats there, paying
/// more; one who read a pan of the cheaper keeper passes it by.
#[test]
fn a_diner_who_has_read_a_house_praised_eats_there_and_one_who_has_not_eats_at_the_cheaper() {
    let (content, table, deed) = reviewing();
    let (dearer, cheaper) = (PlayerId(1), PlayerId(2));
    let mut diner = view();
    diner.me.col = 1000;
    diner.me.conditions = vec![ConditionStatus { kind: table.hungry, grade: 1, until: a2_base::SimTime(100_000) }];
    diner.here.life.counters = [(dearer, 5), (cheaper, 4)].into_iter().map(|(keeper, price)| CounterQuote { keeper, kind: CounterKind::Stall, servings: vec![CounterServing { kind: table.bread, grade: 2, qty: 3, price, mixed: false }], places: 6, rumours: Vec::new() }).collect();
    let ordered_from = |diner: &Observation| decided(diner, &content, super::larder::candidates).into_iter().flat_map(|offer| offer.acts).find_map(|act| match act { Act::Order { keeper, .. } => Some(keeper), _ => None });
    assert_eq!(ordered_from(&diner), Some(cheaper), "nothing heard: the cheaper");
    let read = |about: PlayerId, said: DeedKindId| BeliefStatus { retained_confidence: Permille::new(500), evidence: Default::default(), fact: FactRef { kind: deed, a: about.0, b: u32::from(said.0) }, value: 1, confidence: Permille::new(500), source: BeliefSource::Registry { location: BOARD }, learned: a2_base::SimTime::ZERO, last_confirmed: a2_base::SimTime::ZERO, hops: 1 };
    let mut praised = diner.clone();
    praised.beliefs = vec![read(dearer, PRAISED)];
    assert_eq!(ordered_from(&praised), Some(dearer), "the praised house, at a col more");
    let mut panned = diner.clone();
    panned.beliefs = vec![read(cheaper, PANNED)];
    assert_eq!(ordered_from(&panned), Some(dearer), "the panned house passed by");
}

/// Someone in the town with a meal at a counter of the day before, which they may review.
fn fresh_from_a_counter(curiosity: i32) -> Observation {
    let mut actor = view();
    actor.time.day = 1;
    actor.mind.traits.push(TraitStatus { kind: TraitId(2), value: Permille::new(curiosity) });
    actor.me.larder.last_counter = Some(CounterVisit { keeper: KEEPER, kind: ItemKindId(0), grade: 4, day: 0 });
    actor
}

#[test]
fn the_curious_review_what_they_ate_at_a_counter_once_and_nobody_else_does() {
    let (content, _, _) = reviewing();
    let review = [Candidate { score: content.agent_scoring.critic_review_priority, acts: vec![Act::Review { keeper: KEEPER }], action: None }];
    let critic = fresh_from_a_counter(900);
    assert_eq!(decided(&critic, &content, super::critics::candidates), review);
    // Someone not given to it does not; nor anyone whose review of that house is already up.
    assert!(decided(&fresh_from_a_counter(300), &content, super::critics::candidates).is_empty());
    let mut posted = critic.clone();
    posted.me.registry = Some(RegistryStatus { day: 0, names: Vec::new(), guilds:Default::default(), reviews: vec![ReviewPosting { keeper: KEEPER, critic: posted.me.id, stars: 4, day: 0 }] });
    assert!(decided(&posted, &content, super::critics::candidates).is_empty());
    // A meal too long ago is not reviewed, nor anywhere but a town.
    let mut stale = critic.clone();
    stale.time.day = 9;
    assert!(decided(&stale, &content, super::critics::candidates).is_empty());
    let mut afield = critic;
    afield.me.location = LocationId(1);
    afield.here.location = LocationId(1);
    assert!(decided(&afield, &content, super::critics::candidates).is_empty());
}
