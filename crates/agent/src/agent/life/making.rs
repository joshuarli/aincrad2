//! What making would have a person do now: the small things, done in passing or in
//! an hour that is not spoken for. What a maker does for a living is a career's work. Each half says what it would have done: what
//! the world is made of and what is known about making it, and the making itself.
//!
//! Anyone who is hungry, or setting out without food for the road, may cook for themself
//! from what they hold and what the shops where they stand sell: plain fare needs no craft
//! and a fire is found in every town and in the open.

use a2_base::ids::{ItemKindId, SkillId};
use a2_content::{Content, IngredientNeed, ItemKind, RecipeDef};
use a2_protocol::{Act, Action};
use super::Candidate;
use crate::agent::craft::{can_follow, craft_proficiency, station_here};
use crate::agent::Deliberation;
use crate::view::AgentView;

mod materials;
mod apprenticeship;
mod family;
pub(in crate::agent) use materials::{book_worth, could_hunt, lesson_value, loan_value};
pub(in crate::agent) use apprenticeship::{apprenticeship_value, could_take_apprenticeship, slot_for};

pub(super) fn candidates(view: &Deliberation, content: &Content) -> Vec<Candidate> {
    let mut offered = materials::candidates(view, content);
    apprenticeship::candidates(view, content, &mut offered);
    // A home recipe is handed down to family in passing.
    offered.extend(family::hand_down(view, content));
    // A batch that is ready where the person stands is taken in passing, unless it is
    // still getting better: what ages is left in its cask until age has done all it can.
    if let Some(ready) = view.me.making.batches.iter().find(|batch| batch.at == view.me.location && batch.ready <= crate::agent::now(view) && !still_ageing(content, batch)) {
        offered.push(Candidate { score: i32::from(content.crafting.collect_urgency), acts: vec![Act::Collect { batch: ready.batch }], action: None });
    }
    if let Some(sale) = drink_sale(view, content) { offered.push(sale); }
    if let Some(offer) = makings_for_a_brewer(view, content) {
        offered.push(Candidate { score: content.agent_scoring.sell_makings_priority, acts: vec![offer], action: None });
    }
    offered
}

/// Whether the person holds someone to brew for a living: by the trade they are said to
/// follow, or by being said to practise mixing.
fn brews(view: &Deliberation, content: &Content, player: a2_base::ids::PlayerId, mixing: a2_base::ids::SkillId) -> bool {
    crate::agent::occupation_of(view, player).is_some_and(|career| content.careers[career.index()].slot == Some(mixing))
        || crate::agent::belief(view, content, a2_content::runtime::FactName::PlayerSkill, player.0, u32::from(mixing.0)).is_some_and(|held| held.value > 0)
}

/// What someone who does not brew for a living does with the makings of a brew they
/// gathered (a forage find a drink that stands asks for, by name or by its kind) that no
/// shelf where they stand sells: they offer the stack to someone here they hold to be a
/// brewer, for what a shop would pay for it and the share more an angler asks of a cook.
/// One offer to a person stands at a time.
fn makings_for_a_brewer(view: &Deliberation, content: &Content) -> Option<Act> {
    use a2_protocol::{Bundle, CommitmentState, Good, Proposal};
    let mixing = content.runtime.skill(a2_content::runtime::SkillName::Mixing)?;
    if crate::agent::craft::own_craft(view, content) == Some(mixing) { return None; }
    let on_a_shelf = |kind: ItemKindId| view.here.vendors.iter().any(|vendor| vendor.stock.iter().any(|stock| stock.kind == kind));
    let gathered = |kind: ItemKindId| content.ingredients.iter().any(|raw| raw.item == kind && matches!(raw.from, a2_content::Origin::Forage(_)));
    let brewed = |kind: ItemKindId| content.recipes.iter().any(|recipe| recipe.craft == mixing && recipe.batch_days > 0 && recipe.ingredients.iter().any(|(need, _)| match need {
        IngredientNeed::Item(asked) => *asked == kind, IngredientNeed::AnyOf(group) => content.food_group(kind) == Some(*group) && content.sound_in(recipe.id, kind) }));
    let worth = |entry: &a2_protocol::Graded| i64::from(a2_model::reckon::graded_worth(content, entry.kind, entry.grade)) * i64::from(entry.qty);
    let makings = view.me.larder.pantry.iter().filter(|entry| gathered(entry.kind) && brewed(entry.kind) && !on_a_shelf(entry.kind) && !super::larder::knows_harm(view, content, entry.kind) && super::wants::promised(view, entry.kind) == 0)
        .max_by_key(|entry| (worth(entry), std::cmp::Reverse(entry.kind), std::cmp::Reverse(entry.grade)))?;
    let asked = |to: a2_base::ids::PlayerId| view.commitments.iter().any(|plan| plan.proposer == view.me.id && plan.recipient == to && matches!(plan.proposal, Proposal::Exchange { .. }) && matches!(plan.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active));
    let buyer = view.here.players.iter().map(|seen| seen.player).filter(|player| *player != view.me.id && !asked(*player) && brews(view, content, *player, mixing)).min()?;
    let price = u32::try_from(a2_base::fixed::mul_div(i64::from(worth(makings)), i64::from(content.angling.ask_premium), 1000)).ok().filter(|price| *price > 0)?;
    let proposal = Proposal::Exchange { give: Bundle { goods: vec![Good::Graded { kind: makings.kind, grade: makings.grade, qty: makings.qty }] }, want: Bundle { goods: vec![Good::Col { amount: price }] }, at: view.me.location, window: crate::agent::window(view, content) };
    crate::agent::social::can_propose(view, content, buyer, &proposal).then_some(Act::Propose { to: buyer, proposal, via: None })
}

/// Whether a ready batch is one age is still making better: its recipe ages and it has not
/// come to the grade age stops at.
pub(in crate::agent) fn still_ageing(content: &Content, batch: &a2_protocol::BatchStatus) -> bool {
    content.recipes[batch.recipe.index()].ages && batch.grade < content.crafting.age_cap
}

/// What a brewer sells over a counter where they stand: of each drink their craft lays
/// down, all but what a maker keeps to sell by hand, the dearest first. A brewer holds
/// stock, but not past the next cask: what does not sell by hand goes to a shop.
fn drink_sale(view: &Deliberation, content: &Content) -> Option<Candidate> {
    let mixing = content.runtime.skill(a2_content::runtime::SkillName::Mixing)?;
    if crate::agent::craft::own_craft(view, content) != Some(mixing) { return None; }
    let vendor = view.here.vendors.iter().map(|vendor| vendor.vendor).min()?;
    let brewed = |kind: ItemKindId| content.recipes.iter().any(|recipe| recipe.craft == mixing && recipe.batch_days > 0 && recipe.makes == a2_content::Made::Item(kind));
    let keep = u32::from(content.crafting.stock_pieces);
    let mut kinds: Vec<(ItemKindId, u32, i64)> = Vec::new();
    for held in view.me.larder.pantry.iter().filter(|held| content.items[held.kind.index()].kind == ItemKind::Drink && brewed(held.kind)) {
        let worth = i64::from(a2_model::reckon::graded_worth(content, held.kind, held.grade)) * i64::from(held.qty);
        match kinds.iter_mut().find(|(kind, _, _)| *kind == held.kind) { Some(entry) => { entry.1 += u32::from(held.qty); entry.2 += worth; }, None => kinds.push((held.kind, u32::from(held.qty), worth)) }
    }
    kinds.sort_by_key(|(kind, _, worth)| (std::cmp::Reverse(*worth), *kind));
    let acts: Vec<Act> = kinds.into_iter().filter(|(_, qty, worth)| *qty > keep && *worth > 0)
        .map(|(item, qty, _)| Act::Sell { vendor, item, qty: u16::try_from(qty - keep).expect("a pantry's count of one kind fits") }).collect();
    (!acts.is_empty()).then(|| Candidate { score: content.agent_scoring.sell_drink_priority, acts, action: None })
}

#[cfg(test)]
mod brewing_tests {
    use super::*;
    use crate::agent::fixtures::{pack, subjective, view};
    use a2_base::ids::*;
    use a2_base::{SimTime, Station};
    use a2_content::*;
    use a2_protocol::{BatchStatus, Graded, VendorStatus};

    /// A brewer by career who follows one recipe: an ale that stands four days in a cask
    /// and ages, and a vendor where they stand.
    fn brewer() -> (Content, a2_protocol::Observation, ItemKindId, RecipeId) {
        let mut content = pack();
        let mixing = SkillId(u16::try_from(content.skills.len()).unwrap());
        content.skills.push(SkillDef { id: mixing, name: "mixing".into() });
        let career = CareerId(u16::try_from(content.careers.len()).unwrap());
        content.careers.push(CareerDef { id: career, name: "brewer".into(), slot: Some(mixing), goals: vec![(GoalKindId(0), 600)], considerations: Vec::new() ,settled:None});
        let ale = ItemKindId(u16::try_from(content.items.len()).unwrap());
        content.items.push(ItemKindDef { id: ale, name: "ale".into(), kind: ItemKind::Drink, rarity: ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 12, sell_price: 3, weapon_type: None, armor_slot: None });
        let recipe = RecipeId(u16::try_from(content.recipes.len()).unwrap());
        content.recipes.push(RecipeDef { id: recipe, name: "ale".into(), craft: mixing, station: Station::Cellar, tier: ItemRarity::Common, makes: Made::Item(ale), quantity: 1, difficulty: 0, minutes: 60,
            fuel: Vec::new(), parts: Vec::new(), keys: Vec::new(), ingredients: Vec::new(), servings: None, batch_days: 4, ages: true, needs_cask: true });
        content.crafting.stock_pieces = 3;
        content.crafting.age_cap = 4;
        content.angling.worth_by_grade = [700, 1000, 1300, 1700, 2500];
        let mut actor = view();
        actor.mind.career = Some(career);
        actor.me.skills.push(a2_protocol::SkillStatus { slot: 1, skill: mixing, proficiency: a2_base::Permille::new(300) });
        actor.here.vendors.push(VendorStatus { vendor: VendorId(0), stock: Vec::new(), buyback: Vec::new(), services: Vec::new() });
        (content, actor, ale, recipe)
    }

    #[test]
    fn a_gatherer_offers_a_brewer_here_the_makings_of_a_brew_no_shelf_sells() {
        let (mut content, brewer_view, _, recipe) = brewer();
        let brewer_career = brewer_view.mind.career.unwrap();
        let berries = ItemKindId(u16::try_from(content.items.len()).unwrap());
        content.items.push(ItemKindDef { id: berries, name: "berries".into(), kind: ItemKind::Ingredient, rarity: ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 0, sell_price: 2, weapon_type: None, armor_slot: None });
        content.ingredients.push(IngredientDef { item: berries, group: Some(FoodGroup::Fruit), from: Origin::Forage(LocationId(1)) });
        content.recipes[recipe.index()].ingredients = vec![(IngredientNeed::AnyOf(FoodGroup::Fruit), 6)];
        content.angling.ask_premium = 1200;
        content.angling.cook_premium = 1500;
        // A forager with berries in their pantry, and someone here they hold to brew for a living.
        let mut forager = view();
        forager.me.larder.pantry = vec![Graded { kind: berries, grade: 2, qty: 10 }];
        forager.here.players.push(a2_protocol::PerceivedPlayer { mark: Default::default(), rank: None, spouse: None, gender: a2_base::Gender::Man, age: 20, group: None, asked_turnback: false, nerve_band: 0, hurt: Default::default(), player: PlayerId(7), level: 2, weapon: None, missing_parts: Vec::new(), party: None, raid: None });
        let offer = |actor: &a2_protocol::Observation, content: &mut Content| { let seen = subjective(actor, content); makings_for_a_brewer(&Deliberation::new(&seen, content), content) };
        assert_eq!(offer(&forager, &mut content), None, "nobody here is known to brew");
        forager.relationships.push(a2_protocol::RelationshipStatus { reliability: Default::default(), routine_kept: 0, routine_broken: 0,presumed:Vec::new(),answers:Default::default(), fights: 0, player: PlayerId(7), affinity: 0, trust: 0, respect: 0, familiarity: a2_base::Permille::ONE, friend: false, memories: Vec::new(), seen: None, dead: false, occupation: Some(brewer_career) });
        let Some(Act::Propose { to: PlayerId(7), proposal: a2_protocol::Proposal::Exchange { give, want, .. }, via: None }) = offer(&forager, &mut content) else { panic!("an offer to the brewer") };
        assert_eq!((give.goods, want.goods), (vec![a2_protocol::Good::Graded { kind: berries, grade: 2, qty: 10 }], vec![a2_protocol::Good::Col { amount: 24 }]), "the stack, at a fifth over what a shop would pay for it");
        // Not by someone who brews themself.
        let mut brewing = forager.clone();
        brewing.mind.career = Some(brewer_career);
        assert_eq!(offer(&brewing, &mut content), None);
    }

    #[test]
    fn a_vintage_is_left_in_its_cask_until_age_has_done_all_it_can() {
        let (content, actor, _, recipe) = brewer();
        let batch = |grade: u8| BatchStatus { batch: 0, recipe, at: actor.me.location, grade, ready: SimTime::ZERO };
        assert!(still_ageing(&content, &batch(3)));
        assert!(!still_ageing(&content, &batch(4)), "at the grade age stops at it is taken");
        assert!(!still_ageing(&content, &batch(5)), "one laid down better than age makes anything is not left for nothing");
        let mut flat = content.clone();
        flat.recipes[recipe.index()].ages = false;
        assert!(!still_ageing(&flat, &batch(2)), "what does not age is taken when it is ready");
    }

    #[test]
    fn a_brewer_sells_over_the_counter_what_a_cask_gave_beyond_what_they_keep() {
        let (mut content, mut actor, ale, _) = brewer();
        actor.me.larder.pantry = vec![Graded { kind: ale, grade: 4, qty: 12 }];
        let seen = subjective(&actor, &mut content);
        let sale = drink_sale(&Deliberation::new(&seen, &content), &content).expect("a cask's worth is more than a maker keeps");
        assert_eq!((sale.acts, sale.score), (vec![Act::Sell { vendor: VendorId(0), item: ale, qty: 9 }], content.agent_scoring.sell_drink_priority));
        actor.me.larder.pantry = vec![Graded { kind: ale, grade: 4, qty: 3 }];
        let seen = subjective(&actor, &mut content);
        assert!(drink_sale(&Deliberation::new(&seen, &content), &content).is_none(), "what a maker keeps to sell by hand is kept");
        actor.me.larder.pantry = vec![Graded { kind: ale, grade: 4, qty: 12 }];
        actor.mind.career = None;
        let seen = subjective(&actor, &mut content);
        assert!(drink_sale(&Deliberation::new(&seen, &content), &content).is_none(), "someone who does not brew for a living drinks what they hold");
    }
}

/// A way to cook that this person can follow from here: what to buy first, the cooking
/// itself, what it all costs in col, how many servings it makes and how long it takes.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(in crate::agent) struct Cooking { pub acts: Vec<Act>, pub action: Action, pub dish: ItemKindId, pub cost: u32, pub servings: u32, pub minutes: u32 }

/// A kind of food that a cook here could put to a recipe: how many are held, or on a shelf the price of one.
struct Makable { kind: ItemKindId, group: Option<a2_content::FoodGroup>, held: u32 }

/// What a cook has to choose from where they stand, gone over once for every recipe and line of it: the kinds in their
/// larder with all they hold of each, and the kinds on the shelves here at the cheapest vendor of each. What they know to
/// be harmful is in neither.
pub(in crate::agent) struct Makings { larder: Vec<Makable>, shelf: Vec<(Makable, a2_base::ids::VendorId)>, by_kind: Vec<(ItemKindId, u32)> }
impl Makings {
    fn of(view: &AgentView<'_>, content: &Content) -> Self {
        let sound = |kind: ItemKindId| !super::larder::knows_harm(view, content, kind);
        let mut kinds: Vec<_> = view.me.larder.pantry.iter().map(|stack| stack.kind).collect();
        kinds.sort_unstable(); kinds.dedup();
        let larder = kinds.into_iter().filter(|kind| sound(*kind)).map(|kind| Makable { kind, group: content.food_group(kind),
            held: view.me.larder.pantry.iter().filter(|stack| stack.kind == kind).map(|stack| u32::from(stack.qty)).sum::<u32>() + a2_model::craft::carried(view, kind) }).collect();
        let mut sold: Vec<_> = view.here.vendors.iter().flat_map(|vendor| vendor.stock.iter().filter(|stock| stock.buy_price > 0).map(|stock| (stock.kind, stock.buy_price, vendor.vendor))).collect();
        sold.sort_unstable(); sold.dedup_by_key(|(kind, _, _)| *kind);
        let mut shelf: Vec<_> = sold.into_iter().filter(|(kind, _, _)| sound(*kind)).map(|(kind, price, vendor)| (Makable { kind, group: content.food_group(kind), held: price }, vendor)).collect();
        shelf.sort_unstable_by_key(|(food, _)| (food.held, food.kind));
        let mut by_kind: Vec<_> = shelf.iter().enumerate().map(|(at, (food, _))| (food.kind, u32::try_from(at).expect("shelves fit"))).collect();
        by_kind.sort_unstable();
        Self { larder, shelf, by_kind }
    }
    /// The cheapest thing on a shelf here for a line, the lowest kind among equals.
    fn cheapest(&self, need: IngredientNeed, fits: impl Fn(&Makable) -> bool) -> Option<(&Makable, a2_base::ids::VendorId)> {
        match need {
            IngredientNeed::Item(asked) => self.by_kind.binary_search_by_key(&asked, |(kind, _)| *kind).ok().map(|at| &self.shelf[self.by_kind[at].1 as usize]),
            IngredientNeed::AnyOf(_) => self.shelf.iter().find(|(food, _)| fits(food)),
        }.map(|(food, vendor)| (food, *vendor))
    }
}

/// Every recipe `wanted` that the person can follow, has a fire for where they stand, can pay
/// for within `within` col, and can lay in the makings for from what they hold and what the
/// shops here sell.
pub(in crate::agent) fn cookings(view: &Deliberation, content: &Content, within: u32, wanted: &dyn Fn(&RecipeDef) -> bool) -> Vec<Cooking> {
    if matches!(content.locations[view.me.location.index()].kind, a2_content::LocationKind::Labyrinth | a2_content::LocationKind::Boss) { return Vec::new(); }
    let Some(cooking) = content.runtime.skill(a2_content::runtime::SkillName::Cooking) else { return Vec::new(); };
    let makings = view.cache().makings.get_or_init(|| Makings::of(view, content));
    // How fast the person works at a craft is one answer for every recipe of it.
    let speeds = std::cell::RefCell::new(a2_base::FixedVec::<(SkillId, i64), 4>::new());
    let speed_at = |craft: SkillId| {
        if let Some((_, speed)) = speeds.borrow().iter().find(|(held, _)| *held == craft) { return *speed; }
        let speed = i64::from(view.stat(content, a2_content::stats::Stat::Speed(craft), 1000).max(1));
        let _ = speeds.borrow_mut().try_push((craft, speed));
        speed
    };
    let without_craft = craft_proficiency(view, cooking).is_none()
        && !view.me.making.handed_down.iter().any(|handed| content.recipes.get(handed.recipe.index()).is_some_and(|recipe| recipe.craft == cooking));
    let plain = without_craft.then(|| content.runtime.plain_fare_recipes().iter().map(|id| &content.recipes[id.index()])).into_iter().flatten();
    plain.chain((!without_craft).then(|| a2_model::craft::followed_recipes(view, content, cooking)).into_iter().flatten()).filter(|recipe| recipe.batch_days == 0 && wanted(recipe) && can_follow(view, content, recipe))
        .filter_map(|recipe| {
            let fee = u64::from(station_here(view, recipe.station)?);
            let speed = speed_at(recipe.craft);
            let minutes = a2_base::fixed::ceil_div(i64::from(recipe.minutes) * 1000, speed).max(1);
            let hours = a2_base::fixed::ceil_div(minutes, 60);
            let mut cost = fee.checked_mul(u64::try_from(hours).ok()?)?;
            let mut acts = Vec::new();
            // What each line of the recipe still wants after what is held, bought at the cheapest shelf here.
            let mut spoken_for: Vec<(ItemKindId, u32)> = Vec::new();
            for &(need, qty) in &recipe.ingredients {
                let left = |food: &Makable| food.held.saturating_sub(spoken_for.iter().filter(|(spoken, _)| *spoken == food.kind).map(|(_, count)| *count).sum::<u32>());
                let fits = |food: &Makable| match need { IngredientNeed::Item(asked) => food.kind == asked, IngredientNeed::AnyOf(group) => food.group == Some(group) && content.sound_in(recipe.id, food.kind) };
                // The kind taken for the line: the one held most of, or failing that the cheapest on a shelf here.
                let in_hand = makings.larder.iter().filter(|food| fits(food)).max_by_key(|food| (left(food), std::cmp::Reverse(food.kind)));
                let mut missing = u32::from(qty);
                if let Some(food) = in_hand {
                    let taken = left(food).min(missing);
                    spoken_for.push((food.kind, taken));
                    missing -= taken;
                }
                if missing > 0 {
                    let (sold, vendor) = makings.cheapest(need, fits)?;
                    cost += u64::from(sold.held) * u64::from(missing);
                    spoken_for.push((sold.kind, missing));
                    acts.push(Act::Buy { vendor, item: sold.kind, qty: u16::try_from(missing).ok()? });
                }
            }
            let cost = u32::try_from(cost).ok().filter(|cost| *cost <= within)?;
            let servings = u32::from(recipe.quantity) * u32::from(recipe.servings.unwrap_or(1));
            let a2_content::Made::Item(dish) = recipe.makes else { return None; };
            Some(Cooking { acts, action: Action::Make { recipe: recipe.id, item: None, patient: None, commission: None }, dish, cost, servings, minutes: u32::try_from(minutes).ok()? })
        }).collect()
}

/// The ways to cook a dish here that cost no more than `within`: to be eaten at once, or with `keeps`
/// food that keeps. A hungry cook, a table, a contest and a counter all ask this in one decision, and
/// their purses alone tell their answers apart, so the kitchen is looked over once.
pub(in crate::agent) fn dishes<'v>(view: &'v Deliberation, content: &Content, within: u32, keeps: bool) -> impl Iterator<Item = &'v Cooking> {
    view.cache().kitchen[usize::from(keeps)].get_or_init(|| cookings(view, content, u32::MAX, &|recipe| makes_dish(content, recipe, keeps)))
        .iter().filter(move |cooking| cooking.cost <= within)
}

/// A recipe that makes a dish of the kind asked for: cooked to be eaten at once, or that keeps.
pub(in crate::agent) fn makes_dish(content: &Content, recipe: &RecipeDef, keeps: bool) -> bool {
    content.makes_dish(recipe, keeps)
}

/// What a plain meal costs a person who cooks it, a serving's share of the cheapest plain fare
/// made of things a shop sells by name at their listed prices and the cheapest public kitchen:
/// the price of eating when nobody sells a meal. Nothing if no plain fare can be made so.
pub(in crate::agent) fn plain_cooking_cost(content: &Content) -> Option<u32> {
    let kitchen = content.towns.iter().map(|town| u32::from(town.kitchen_fee)).min().unwrap_or(0);
    content.runtime.plain_cooking_recipes().iter().map(|id| &content.recipes[id.index()]).filter_map(|recipe| {
        let makings = recipe.ingredients.iter().map(|&(need, qty)| match need {
            IngredientNeed::Item(kind) => u32::from(content.items[kind.index()].buy_price).checked_mul(u32::from(qty)).filter(|price| *price > 0),
            IngredientNeed::AnyOf(_) => None,
        }).sum::<Option<u32>>()?;
        let servings = (u32::from(recipe.quantity) * u32::from(recipe.servings.unwrap_or(1))).max(1);
        Some((makings + kitchen * u32::from(recipe.minutes).div_ceil(60)).div_ceil(servings))
    }).min()
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::{Permille, Station};
    use a2_base::ids::{RecipeId, SkillId};
    use a2_content::{ItemRarity, Made, RecipeDef, SkillDef};
    use a2_protocol::{Observation, SkillStatus, StationQuote};
    use crate::agent::fixtures::{pack, subjective, view};
    use crate::agent::life::fixtures::fixture;

    fn cooking_pack() -> (Content, fixture::Table, SkillId) {
        let mut content = pack();
        let table = fixture::lay(&mut content);
        let cooking = SkillId(u16::try_from(content.skills.len()).unwrap());
        content.skills.push(SkillDef { id: cooking, name: "cooking".into() });
        let recipe = |id: u16, name: &str, makes: ItemKindId, tier: ItemRarity, difficulty: u16| RecipeDef {
            id: RecipeId(id), name: name.into(), craft: cooking, station: Station::Kitchen, tier, makes: Made::Item(makes), quantity: 1, difficulty, minutes: 30,
            fuel: Vec::new(), parts: Vec::new(), keys: Vec::new(), ingredients: Vec::new(), servings: Some(1), batch_days: 0, ages: false, needs_cask: false,
        };
        content.recipes.push(recipe(0, "bread", table.bread, ItemRarity::Common, 0));
        content.recipes.push(recipe(1, "chowder", table.chowder, ItemRarity::Uncommon, 50));
        (content, table, cooking)
    }

    fn dishes_here(actor: &Observation, content: &mut Content) -> Vec<ItemKindId> {
        let seen = subjective(actor, content);
        cookings(&Deliberation::new(&seen, content), content, 1000, &|recipe| content.makes_dish(recipe, false)).into_iter().map(|cooking| cooking.dish).collect()
    }

    #[test]
    fn only_plain_fare_is_offered_to_someone_without_the_cooking_craft() {
        let (mut content, table, cooking) = cooking_pack();
        let mut actor = view();
        actor.here.life.stations.push(StationQuote { station: Station::Kitchen, fee: 0, shift: 0 });
        assert_eq!(dishes_here(&actor, &mut content), [table.bread], "a recipe of the craft needs the craft in a slot");
        let all_cooking: Vec<_> = content.runtime.recipes_for_skill(cooking).to_vec();
        let plain: Vec<_> = all_cooking.iter().copied().filter(|id| content.plain_fare(&content.recipes[id.index()])).collect();
        assert_eq!(content.runtime.plain_fare_recipes(), plain, "the precomputed plain fare is every cooking recipe plain fare names, in order");
        actor.me.skills = vec![SkillStatus { slot: 0, skill: cooking, proficiency: Permille::new(500) }];
        assert_eq!(dishes_here(&actor, &mut content), [table.bread, table.chowder], "a cook is offered every recipe of the craft");
    }
}
