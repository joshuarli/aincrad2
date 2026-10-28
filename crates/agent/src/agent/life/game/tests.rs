use super::*;
use crate::agent::fixtures::{decide, pack, prepared, view};
use crate::view::AgentView;
use a2_base::Permille;
use a2_content::*;
use a2_protocol::*;

const FIELD: LocationId = LocationId(1);
const WOOD: LocationId = LocationId(2);
const STALKING: SkillId = SkillId(3);
const COOKING: SkillId = SkillId(4);
const STALKER: CareerId = CareerId(2);
const HARE: ItemKindId = ItemKindId(0);
const VENISON: ItemKindId = ItemKindId(1);
const SMOKED: ItemKindId = ItemKindId(2);
const BOW: ItemKindId = ItemKindId(3);
const HARES: GameId = GameId(0);
const DEER: GameId = GameId(1);

/// Hares at the nearer field all year, and deer that want a bow at the farther, gone in
/// spring. Smoked game is made over a field fire. The year turns on the shipped calendar,
/// spring from its 104th day and winter from its 340th to the next spring, so a stalker's
/// clock, at ten in the morning of day 1, stands in winter, and day 121 is in spring.
fn fields() -> Content {
    let mut content = pack();
    for (name, kind, sell) in [("hare", ItemKind::Ingredient, 10), ("venison", ItemKind::Ingredient, 30), ("smoked game", ItemKind::Food, 12), ("bow", ItemKind::Tool, 40)] {
        content.items.push(ItemKindDef { id: ItemKindId(u16::try_from(content.items.len()).unwrap()), name: name.into(), kind, rarity: ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: sell * 2, sell_price: sell, weapon_type: None, armor_slot: None });
    }
    content.ingredients.push(IngredientDef { item: HARE, group: Some(FoodGroup::Game), from: Origin::Game(HARES) });
    content.ingredients.push(IngredientDef { item: VENISON, group: Some(FoodGroup::Game), from: Origin::Game(DEER) });
    content.dishes.push(DishDef { item: SMOKED, savour: FoodGroup::RedMeat, price: None, home_food: None, genuine: false, keeps: true });
    content.recipes.push(RecipeDef { id: RecipeId(0), name: "smoked-game".into(), craft: COOKING, station: a2_base::Station::Campfire, tier: ItemRarity::Common, makes: Made::Item(SMOKED), quantity: 1, difficulty: 0, minutes: 90,
        fuel: Vec::new(), parts: Vec::new(), keys: Vec::new(), ingredients: vec![(IngredientNeed::AnyOf(FoodGroup::Game), 2)], servings: Some(3), batch_days: 0, ages: false, needs_cask: false });
    content.tools.push(ToolDef { fuel: None, burn_minutes: 0, item: BOW, kind: ToolKind::Game, grade_shift: 1, opens: vec![VENISON] });
    let game = |id: GameId, name: &str, location, meat, stock, seasons: Vec<Season>| GameDef { id, name: name.into(), location, meat, stock, regrow: 2, wariness: 100, hide: 1, bone: 0, hours: None, weather: None, seasons };
    content.game.push(game(HARES, "hares", FIELD, HARE, 10, Vec::new()));
    content.game.push(game(DEER, "deer", WOOD, VENISON, 10, vec![Season::Winter, Season::Summer, Season::Autumn]));
    content.stalking = StalkingDef { find_at_novice: 200, find_at_master: 600, notice_step: 0, spoiled_below: 2, tool_pull: 100, notice_pull: 0, contest_even: 400, skill_gain: 12, encounters: 330, hunted_out: 250, bag: 6 };
    content.angling.worth_by_grade = [700, 1000, 1300, 1700, 2500];
    content.tuning.fatigue_penalty_at = 700;
    for name in ["stalking", "cooking"] { content.skills.push(SkillDef { id: SkillId(u16::try_from(content.skills.len()).unwrap()), name: name.into() }); }
    content.verbs.push(VerbDef { id: VerbId(2), name: "stalk".into(), kind: VerbKind::Action, resolver: "stalk".into(), describe: "Stalk".into(), min_minutes: 60, max_minutes: 240, fatigue_per_hour: 50, learns: vec![], chronicles: vec![] });
    content.goals.push(GoalDef { id: GoalKindId(1), name: "work-the-land".into(), complete: "ongoing".into(), abandon_after_failures: 3, abandon_if: Vec::new(), methods: vec![MethodId(1)] });
    let step = |verb, selector: &str| StepDef { operator: StepOperator::Verb(VerbId(verb)), selector: Some(selector.into()), argument: None, until: None };
    content.methods.push(MethodDef { says: String::new(), id: MethodId(1), name: "stalk-the-best-ground".into(), goal: GoalKindId(1), min_minutes: 60, considerations: vec![],
        steps: vec![step(0, "stalking-ground"), StepDef { until: Some("game-bag-full".into()), ..step(2, "stalking-ground") }, step(0, "nearest-safe-town")] });
    content.careers.push(CareerDef { id: STALKER, name: "stalker".into(), slot: Some(STALKING), goals: vec![(GoalKindId(1), 900)], considerations: vec![] ,settled:None});
    content.leisure.day = a2_content::DayDef { wake: 360, night_from: 1380, late_per_level: 0, night_urge: 3000, work_urge: 3000, keep_days: 3, meals_a_day: 2 };
    content.leisure.evening_from = 1080;
    content.locations[0].inn_price = 10;
    content.garden.seasons = vec![(104, Season::Spring), (196, Season::Summer), (270, Season::Autumn), (340, Season::Winter)];
    content
}
fn stalker(proficiency: i32) -> Observation {
    let mut actor = view();
    actor.mind.career = Some(STALKER);
    actor.me.skills.push(SkillStatus { slot: 1, skill: STALKING, proficiency: Permille::new(proficiency) });
    actor.time.day = 1; actor.time.minute_of_day = 600;
    actor
}
fn at(mut actor: Observation, place: LocationId, head: u16) -> Observation {
    actor.me.location = place; actor.here.location = place; actor.here.inn = None;
    actor.here.routes = vec![RouteStatus { fee: 0, to: LocationId(0), minutes: 20 }];
    actor.here.life.game = vec![GameHere { game: if place == FIELD { HARES } else { DEER }, head }];
    actor
}
fn asked<R>(actor: &Observation, content: &Content, ask: impl FnOnce(&Deliberation, &Content) -> R) -> R {
    let content = prepared(content);
    ask(&Deliberation::new(&AgentView::from_observation(actor), &content), &content)
}
fn worth(actor: &Observation, content: &Content, place: LocationId) -> i64 { asked(actor, content, |view, content| hour_worth(view, content, place)) }

#[test]
fn a_ground_is_worth_what_its_game_brings_by_the_head_left_and_the_season() {
    let content = fields();
    let actor = at(stalker(500), FIELD, 10);
    let full = worth(&actor, &content, FIELD);
    assert!(full > 0, "a full field of hares pays");
    assert_eq!(worth(&at(stalker(500), FIELD, 5), &content, FIELD) * 2, full, "half the head left, half the worth");
    assert_eq!(worth(&at(stalker(500), FIELD, 0), &content, FIELD), 0, "a field hunted out pays nothing");
    assert!(worth(&at(stalker(1000), FIELD, 10), &content, FIELD) > full, "a master's hour is worth more");
    // The deer of the wood want a bow, and are gone in spring.
    assert_eq!(worth(&actor, &content, WOOD), 0, "no deer without a bow");
    let mut armed = actor.clone(); armed.me.inventory.push(InventoryEntry { item: None, kind: BOW, qty: 1, plus: 0, durability: 0, grade: 0 });
    assert!(worth(&armed, &content, WOOD) > 0, "a remote ground is reckoned at the head it holds at most");
    armed.time.day = 121;
    assert_eq!(worth(&armed, &content, WOOD), 0, "not in spring");
}

#[test]
fn a_stalker_walks_to_the_ground_stalks_until_the_bag_is_full_and_sells_the_take_in_town() {
    let content = fields();
    let mut actor = stalker(300);
    actor.mind = crate::agent::fixtures::review(&actor, &content);
    assert_eq!(decide(&actor, &content).action, Action::Travel { to: FIELD });
    let mut there = at(actor.clone(), FIELD, 10);
    there.mind = crate::agent::fixtures::review(&there, &content);
    assert_eq!(decide(&there, &content).action, Action::Stalk { hours: 4 });
    assert!(!asked(&there, &content, bag_full));
    there.me.larder.pantry = vec![Graded { kind: HARE, grade: 2, qty: 6 }];
    assert!(asked(&there, &content, bag_full), "six kills is a full bag");
    there.me.larder.pantry.clear(); there.here.life.game[0].head = 0;
    assert!(asked(&there, &content, bag_full), "a hunted-out field is left");
    // In town with meat, smoked game and hide, the stalker sells them all.
    actor.me.larder.pantry = vec![Graded { kind: HARE, grade: 2, qty: 3 }, Graded { kind: SMOKED, grade: 3, qty: 2 }];
    actor.me.making.stocks[a2_base::Stock::Hide.index()] = 4;
    actor.here.vendors.push(VendorStatus { vendor: VendorId(0), stock: vec![], buyback: vec![], services: vec![] });
    actor.here.life.market = Some(StockQuotes { buy: [5; 5], sell: [3; 5] });
    let acts = decide(&actor, &content).acts;
    assert!(acts.contains(&Act::Sell { vendor: VendorId(0), item: HARE, qty: 3 }) && acts.contains(&Act::Sell { vendor: VendorId(0), item: SMOKED, qty: 2 }), "{acts:?}");
    assert!(acts.contains(&Act::SellStock { vendor: VendorId(0), stock: a2_base::Stock::Hide, amount: 4 }), "{acts:?}");
    // Someone who cooks keeps game for the pot, and a stalker who works hide keeps the hide.
    actor.me.skills.push(SkillStatus { slot: 2, skill: COOKING, proficiency: Permille::new(100) });
    actor.mind.career = Some(CareerId(0));
    assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Sell { .. } | Act::SellStock { .. })));
}

#[test]
fn someone_hard_up_who_cannot_fight_stalks_for_their_keep_and_takes_the_skill_up() {
    let content = fields();
    let mut actor = at(view(), FIELD, 10);
    actor.time.day = 1; actor.time.minute_of_day = 600; actor.me.col = 0;
    let candidates = asked(&actor, &content, |view, content| for_their_keep(view, content));
    let candidate = candidates.expect("a hard-up person with a field of hares and no plan stalks");
    assert_eq!(candidate.action, Some(Action::Stalk { hours: 4 }));
    assert_eq!(candidate.acts, vec![Act::SetSkillSlot { slot: 1, skill: STALKING }], "stalking is taken up in a free slot");
    actor.time.minute_of_day = 1100;
    assert!(asked(&actor, &content, |view, content| for_their_keep(view, content)).is_none(), "not in the evening");
}

#[test]
fn a_stalker_buys_the_bow_the_deer_want_out_of_what_they_have_to_spare() {
    let content = fields();
    let mut actor = stalker(300);
    actor.me.col = 500;
    actor.here.vendors.push(VendorStatus { vendor: VendorId(0), stock: vec![VendorStock { kind: BOW, buy_price: 40, sell_price: 20 }], buyback: vec![], services: vec![] });
    let bought = asked(&actor, &content, |view, content| tool_to_buy(view, content)).expect("a stalker with col to spare buys a bow");
    assert_eq!(bought.acts, vec![Act::Buy { vendor: VendorId(0), item: BOW, qty: 1 }]);
    actor.me.inventory.push(InventoryEntry { item: None, kind: BOW, qty: 1, plus: 0, durability: 0, grade: 0 });
    assert!(asked(&actor, &content, |view, content| tool_to_buy(view, content)).is_none(), "one bow is enough");
    actor.me.inventory.clear(); actor.me.col = 0;
    assert!(asked(&actor, &content, |view, content| tool_to_buy(view, content)).is_none(), "not out of the money for the next bed");
    actor.me.col = 500; actor.mind.career = Some(CareerId(0));
    assert!(asked(&actor, &content, |view, content| tool_to_buy(view, content)).is_none(), "only a stalker buys tools of game");
}
