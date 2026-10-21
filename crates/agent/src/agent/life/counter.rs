//! What a counter would have a person do now. A cook in a town opens one (a house in a home
//! with a kitchen and a shopfront, otherwise a street stall) with the dish they can cook here
//! most cheaply a serving, priced at what its makings and kitchen hours cost a serving and the
//! pack's markup for the work; a mixer holding drink opens the town's bar in the evening. A
//! keeper cooks for the counter while its stock is short of an hour's diners and keeps it
//! while there is something to serve, in the working day (a bar's in the evening), weighing
//! the time against what they meant to do like any work. The price follows the cost. What is
//! left of the day's cooking by evening a keeper who is not grasping gives away, at no price.
//! A keeper whose craft has left its slot closes. Someone hard up whose plan earns nothing may pitch a
//! street stall of plain fare for their keep, cook or not, and closes it once it has kept them.
//! A bartender also mixes to order what they do not stock: their menu offers what their makings
//! make, and a bar run dry lays in the makings of an hour's rounds. All of it is read from the
//! person's own view: what they hold, what the shops here sell and what they know of their own counter.

use a2_base::ids::ItemKindId;
use a2_content::runtime::{SkillName, TraitName};
use a2_content::{Content, IngredientNeed, ItemKind, RecipeDef};
use a2_protocol::{Act, Action, CounterKind, CounterStatus, Graded, MenuLine};
use super::{hours, means, outweighs, work_left, Candidate, Hours};
use super::making::{cookings, makes_dish, Cooking};
use crate::agent::Deliberation;
use crate::view::AgentView;

fn slotted(view: &AgentView<'_>, content: &Content, name: SkillName) -> bool { content.runtime.skill(name).is_some_and(|skill| view.me.skills.iter().any(|held| held.skill == skill)) }

/// What a serving should be asked: its share of what the cooking costs, and the pack's markup
/// for the work, never nothing; a stall asks no more than its cap, and cannot sell what costs more.
fn price(content: &Content, kind: CounterKind, cooking: &Cooking) -> Option<u32> {
    let rules = &content.counters;
    let each = cooking.cost.div_ceil(cooking.servings.max(1));
    let asked = u32::try_from(a2_base::fixed::ceil_div(i64::from(each) * (1000 + i64::from(rules.markup)), 1000)).ok()?.max(1);
    if kind == CounterKind::Stall { (each <= u32::from(rules.stall_price)).then_some(asked.min(u32::from(rules.stall_price))) } else { Some(asked) }
}

/// Whether the keeper would rather cook `dish` than the cheapest they could: the dish their own
/// name is on, or the dish they have learned would taste of home to a regular of theirs who is
/// here (the usual).
fn preferred(view: &AgentView<'_>, content: &Content, dish: ItemKindId) -> bool {
    view.me.larder.signature == Some(dish) || view.here.players.iter().any(|seen| seen.player != view.me.id
        && crate::agent::belief(view, content, a2_content::runtime::FactName::HomeDish, seen.player.0, 0).is_some_and(|held| held.confidence.get() > 0 && held.value == i32::from(dish.0)))
}

/// The least another counter being kept here asks for a serving of `dish`: a rival's price.
fn rival_price(view: &AgentView<'_>, dish: ItemKindId) -> Option<u32> {
    view.here.life.counters.iter().filter(|quote| quote.keeper != view.me.id).flat_map(|quote| &quote.servings).filter(|serving| serving.kind == dish).map(|serving| serving.price).min()
}
/// What a serving of a cooking costs to make here: its share of the makings and the hours.
fn floor(cooking: &Cooking) -> u32 { cooking.cost.div_ceil(cooking.servings.max(1)).max(1) }

/// The dish this person would serve at a counter of `kind` here: one they would rather cook (see
/// [`preferred`]) if they can cook it here, otherwise the cooked meal they can lay in the makings
/// for and cook here most cheaply a serving, within what they have `free`. A dish a rival here
/// sells for less is asked the rival's price where that still covers what a serving costs to make,
/// and is cooked only when no dish a rival does not undersell can be.
fn dish(view: &AgentView<'_>, content: &Content, kind: CounterKind, free: u32) -> Option<(Cooking, u32)> {
    cookings(view, content, free, &|recipe| makes_dish(content, recipe, false)).into_iter()
        .filter_map(|cooking| price(content, kind, &cooking).map(|asked| {
            let (price, undersold) = match rival_price(view, cooking.dish) {
                Some(rival) if rival < asked && rival >= floor(&cooking) => (rival, false),
                Some(rival) if rival < asked => (asked, true),
                _ => (asked, false),
            };
            (cooking, price, undersold)
        }))
        .min_by_key(|(cooking, price, undersold)| (!preferred(view, content, cooking.dish), *undersold, *price, std::cmp::Reverse(cooking.servings), cooking.dish))
        .map(|(cooking, price, _)| (cooking, price))
}
/// The keeper's menu with each dish a rival here sells for less brought down to the rival's
/// price, where that still covers what a serving of it costs to make here; nothing when no line
/// changes. A keeper does this with stock in hand: the custom would otherwise go to the rival.
fn matched(view: &AgentView<'_>, content: &Content, counter: &CounterStatus, free: u32) -> Option<Vec<MenuLine>> {
    let costs = cookings(view, content, free, &|recipe| makes_dish(content, recipe, false));
    let mut changed = false;
    let menu = counter.menu.iter().map(|line| {
        let least = costs.iter().filter(|cooking| cooking.dish == line.kind).map(floor).min();
        match (rival_price(view, line.kind), least) {
            (Some(rival), Some(least)) if rival < line.price && rival >= least => { changed = true; MenuLine { kind: line.kind, price: rival } }
            _ => *line,
        }
    }).collect();
    changed.then_some(menu)
}

/// What the cheapest shelf where the person stands asks for something that fits.
fn shelf_price(view: &AgentView<'_>, fits: &dyn Fn(ItemKindId) -> bool) -> Option<u32> {
    view.here.vendors.iter().flat_map(|vendor| &vendor.stock).filter(|stock| fits(stock.kind) && stock.buy_price > 0).map(|stock| stock.buy_price).min()
}
/// Whether a line of a recipe takes a thing of this kind.
fn fits(content: &Content, recipe: &RecipeDef, need: IngredientNeed, kind: ItemKindId) -> bool {
    match need { IngredientNeed::Item(asked) => kind == asked, IngredientNeed::AnyOf(group) => content.food_group(kind) == Some(group) && content.sound_in(recipe.id, kind) }
}
/// Whether the person could mix by this recipe across a counter now: it is of a craft they
/// have slotted and know, and they are not too drunk to do skilled work.
fn could_mix(view: &AgentView<'_>, content: &Content, recipe: &RecipeDef) -> bool {
    let drunk = content.fare.as_ref().is_some_and(|fare| view.me.conditions.iter().any(|held| held.kind == fare.drunk));
    !drunk && a2_model::craft::craft_proficiency(view, recipe.craft).is_some() && a2_model::craft::can_follow(view, content, recipe)
}
/// How many drinks by `recipe` the person could mix one after another from the makings they
/// hold, up to `most`; nothing they know to harm goes in.
fn mixes_held(view: &AgentView<'_>, content: &Content, recipe: &RecipeDef, most: u32) -> u32 {
    let mut pantry: Vec<Graded> = view.me.larder.pantry.iter().filter(|held| !super::larder::knows_harm(view, content, held.kind)).cloned().collect();
    let mut carried: Vec<(ItemKindId, u16)> = view.me.inventory.iter().filter(|entry| entry.item.is_none()).map(|entry| (entry.kind, entry.qty)).collect();
    let mut count = 0;
    while count < most {
        let left = |kind: ItemKindId| carried.iter().filter(|(held, _)| *held == kind).map(|(_, qty)| *qty).sum::<u16>();
        let Ok((taken, stacks, _)) = a2_model::reckon::ingredients_from(content, &pantry, &left, recipe) else { break; };
        for gone in &taken { if let Some(held) = pantry.iter_mut().find(|held| (held.kind, held.grade) == (gone.kind, gone.grade)) { held.qty -= gone.qty; } }
        pantry.retain(|held| held.qty > 0);
        for (kind, mut qty) in stacks { for held in carried.iter_mut().filter(|(held, _)| *held == kind) { let taken = qty.min(held.1); held.1 -= taken; qty -= taken; } }
        count += 1;
    }
    count
}
/// What a drink mixed to order is asked at: what its makings cost at the shelves here (or at
/// their listed prices where no shelf here has them), and the pack's markup for the work; never
/// less than a shop here asks for the drink itself.
fn mix_price(view: &AgentView<'_>, content: &Content, recipe: &RecipeDef) -> u32 {
    let cost: u32 = recipe.ingredients.iter().map(|&(need, qty)| {
        let listed = match need {
            IngredientNeed::Item(kind) => u32::from(content.items[kind.index()].buy_price),
            IngredientNeed::AnyOf(group) => content.ingredients.iter().filter(|raw| raw.group == Some(group)).map(|raw| u32::from(content.items[raw.item.index()].buy_price)).filter(|price| *price > 0).min().unwrap_or(0),
        };
        shelf_price(view, &|kind| fits(content, recipe, need, kind)).unwrap_or(listed) * u32::from(qty)
    }).sum();
    let asked = u32::try_from(a2_base::fixed::ceil_div(i64::from(cost) * (1000 + i64::from(content.counters.markup)), 1000)).unwrap_or(u32::MAX).max(1);
    let a2_content::Made::Item(drink) = recipe.makes else { return asked; };
    asked.max(shelf_price(view, &|kind| kind == drink).unwrap_or(0))
}
/// The drinks mixed to order whose recipes the person could mix by now.
fn mixed_drinks<'a>(view: &'a AgentView<'_>, content: &'a Content) -> impl Iterator<Item = &'a RecipeDef> + 'a {
    content.drinks.iter().filter_map(|drink| content.mixed_to_order(drink.item)).filter(move |recipe| could_mix(view, content, recipe))
}

/// What a bar's keeper pours: each drink they hold, at what the shops here ask for it, or for a
/// drink no shop here sells, a share of a round's budget; and each drink they could mix to
/// order from the makings they hold, at what the makings cost and the markup. At most the
/// menu's lines.
fn bar_menu(view: &AgentView<'_>, content: &Content) -> Vec<MenuLine> {
    let mut menu: Vec<MenuLine> = Vec::new();
    for held in view.me.larder.pantry.iter().filter(|held| content.items[held.kind.index()].kind == ItemKind::Drink) {
        if menu.iter().any(|line| line.kind == held.kind) { continue; }
        let shop = view.here.vendors.iter().flat_map(|vendor| &vendor.stock).filter(|stock| stock.kind == held.kind).map(|stock| stock.buy_price).min();
        let price = shop.unwrap_or_else(|| u32::from(content.items[held.kind.index()].buy_price)).max(1);
        menu.push(MenuLine { kind: held.kind, price });
    }
    for recipe in mixed_drinks(view, content).filter(|recipe| mixes_held(view, content, recipe, 1) > 0) {
        let a2_content::Made::Item(drink) = recipe.makes else { continue; };
        if !menu.iter().any(|line| line.kind == drink) { menu.push(MenuLine { kind: drink, price: mix_price(view, content, recipe) }); }
    }
    menu.sort_by_key(|line| line.kind);
    menu.truncate(usize::from(content.counters.menu_lines));
    menu
}

/// The makings of an hour's rounds of the cheapest drink the person could mix to order from
/// what the shelves here sell, bought out of `free`: the purchases, and the menu line it is
/// poured at. As many rounds as the counter serves in an hour, or as `free` pays for.
fn mix_makings(view: &AgentView<'_>, content: &Content, free: u32) -> Option<(Vec<Act>, MenuLine)> {
    let (recipe, lines, each) = mixed_drinks(view, content).filter_map(|recipe| {
        let lines: Vec<(a2_base::ids::VendorId, ItemKindId, u32, u16)> = recipe.ingredients.iter().map(|&(need, qty)| {
            view.here.vendors.iter().flat_map(|vendor| vendor.stock.iter().map(move |stock| (vendor.vendor, stock)))
                .filter(|(_, stock)| stock.buy_price > 0 && fits(content, recipe, need, stock.kind) && !super::larder::knows_harm(view, content, stock.kind))
                .min_by_key(|(vendor, stock)| (stock.buy_price, stock.kind, *vendor)).map(|(vendor, stock)| (vendor, stock.kind, stock.buy_price, qty))
        }).collect::<Option<_>>()?;
        let each = lines.iter().try_fold(0u32, |sum, (_, _, price, qty)| price.checked_mul(u32::from(*qty)).and_then(|part| sum.checked_add(part)))?;
        (each > 0).then_some((recipe, lines, each))
    }).min_by_key(|(recipe, _, each)| (*each, recipe.id))?;
    let rounds = (free / each).min(u32::from(content.counters.diners_per_hour));
    if rounds == 0 { return None; }
    let mut acts: Vec<Act> = Vec::new();
    for (vendor, item, _, qty) in lines {
        let more = u16::try_from(u32::from(qty) * rounds).ok()?;
        match acts.iter_mut().find(|act| matches!(act, Act::Buy { vendor: v, item: i, .. } if *v == vendor && *i == item)) {
            Some(Act::Buy { qty: bought, .. }) => *bought = bought.checked_add(more)?,
            _ => acts.push(Act::Buy { vendor, item, qty: more }),
        }
    }
    let a2_content::Made::Item(drink) = recipe.makes else { return None; };
    Some((acts, MenuLine { kind: drink, price: mix_price(view, content, recipe) }))
}

/// How many servings on the counter's menu the keeper has to serve: what they hold, and at a
/// counter that pours, the drinks on it they could mix to order from their makings.
fn stock(view: &AgentView<'_>, content: &Content, counter: &CounterStatus) -> u32 {
    let held: u32 = view.me.larder.pantry.iter().filter(|held| counter.menu.iter().any(|line| line.kind == held.kind) && (counter.kind != CounterKind::Stall || held.grade <= content.counters.stall_grade))
        .map(|held| u32::from(held.qty)).sum();
    let pours = counter.kind == CounterKind::Bar || counter.kind == CounterKind::House && slotted(view, content, SkillName::Mixing);
    if !pours { return held; }
    let want = u32::from(content.counters.diners_per_hour);
    held + mixed_drinks(view, content).filter(|recipe| counter.menu.iter().any(|line| recipe.makes == a2_content::Made::Item(line.kind))).map(|recipe| mixes_held(view, content, recipe, want)).sum::<u32>()
}

/// The part of the day a counter of `kind` is kept in: a bar's evening, anyone else's working day.
fn open_hours(view: &AgentView<'_>, content: &Content, kind: CounterKind) -> bool {
    hours(view, content) == if kind == CounterKind::Bar { Hours::Evening } else { Hours::Work }
}

/// Opening a counter where the person stands, in passing: a cook in a town with a working day
/// ahead of them, or a mixer with drink in a town's evening. Someone else may pitch a stall
/// for their keep.
fn open(view: &Deliberation, content: &Content) -> Option<Candidate> {
    let at = view.me.location;
    if content.town(at).is_none() || !content.locations[at.index()].safe { return None; }
    let purse = means(view, content);
    let score = i32::from(content.leisure.day.work_urge);
    // Opened only by someone who would keep it now, not by one about to go off on their plan.
    if !outweighs(view, content, score, &Action::KeepCounter { hours: 2 }) { return None; }
    if slotted(view, content, SkillName::Mixing) && hours(view, content) == Hours::Evening {
        let menu = bar_menu(view, content);
        if !menu.is_empty() { return Some(Candidate { score, acts: vec![Act::OpenCounter { kind: CounterKind::Bar, menu }], action: None }); }
        // Nothing to pour: the makings of an hour's rounds of something to mix, and the bar opened to mix it.
        if let Some((mut acts, line)) = mix_makings(view, content, purse.spare()) {
            acts.push(Act::OpenCounter { kind: CounterKind::Bar, menu: vec![line] });
            return Some(Candidate { score, acts, action: None });
        }
    }
    if !slotted(view, content, SkillName::Cooking) { return stall_for_their_keep(view, content, purse.free, score); }
    if work_left(view, content) < 180 { return None; }
    let house = view.me.home.as_ref().is_some_and(|home| { let def = &content.dwellings[home.dwelling.index()]; def.location == at && [a2_content::DwellingFeature::Kitchen, a2_content::DwellingFeature::Shopfront].iter().all(|feature| def.features.contains(feature)) });
    let kind = if house { CounterKind::House } else { CounterKind::Stall };
    // A stall's pitch comes from what is spare; the makings of the first pot from what is free.
    if kind == CounterKind::Stall && purse.spare() < u32::from(content.counters.stall_fee) { return None; }
    let (cooking, price) = dish(view, content, kind, purse.free)?;
    Some(Candidate { score, acts: vec![Act::OpenCounter { kind, menu: vec![MenuLine { kind: cooking.dish, price }] }], action: None })
}

/// A street stall for one's keep, by someone who does not cook for a living: hard up, with a
/// plan that earns nothing, three hours of the working day ahead and not too tired to work,
/// they pitch a stall with the plain fare they can cook here most cheaply a serving (plain fare
/// needs no craft slotted), the pitch and the first pot's makings coming out of what is `free`.
/// The pitch comes with the first pot, as one choice that takes their time: weighed against what
/// they meant to do like any work, and behind a line or a stalk for their keep, which daily
/// life asks first, so nobody pays a pitch to walk away from it.
fn stall_for_their_keep(view: &Deliberation, content: &Content, free: u32, score: i32) -> Option<Candidate> {
    let tired = content.tuning.fatigue_penalty_at > 0 && view.me.fatigue >= content.tuning.fatigue_penalty_at;
    if score == 0 || tired || !means(view, content).hard_up() || work_left(view, content) < 180 || super::water::plan_earns(view, content) { return None; }
    let (cooking, price) = dish(view, content, CounterKind::Stall, free.checked_sub(u32::from(content.counters.stall_fee))?)?;
    if !outweighs(view, content, score, &cooking.action) { return None; }
    let mut acts = vec![Act::OpenCounter { kind: CounterKind::Stall, menu: vec![MenuLine { kind: cooking.dish, price }] }];
    acts.extend(cooking.acts);
    Some(Candidate { score, acts, action: Some(cooking.action) })
}

/// What keeping a counter asks now: closing it when its craft has left the slot; a new price
/// or menu when the cost of the dish has moved, or a rival here sells it for less; and, in its
/// hours, cooking while the stock is short of an hour's diners, or keeping the counter while
/// there is something to serve. A street
/// stall's plain fare needs no craft, so someone without cooking slotted keeps one while it
/// keeps them, and closes it once their purse covers their keep again.
fn keep(view: &Deliberation, content: &Content, counter: &CounterStatus) -> Vec<Candidate> {
    let craft = match counter.kind {
        CounterKind::Bar => Some(SkillName::Mixing),
        CounterKind::House => Some(SkillName::Cooking),
        CounterKind::Stall => (!means(view, content).hard_up()).then_some(SkillName::Cooking),
    };
    if craft.is_some_and(|craft| !slotted(view, content, craft)) { return vec![Candidate { score: 0, acts: vec![Act::CloseCounter], action: None }]; }
    if counter.at != view.me.location { return Vec::new(); }
    let score = i32::from(content.leisure.day.work_urge);
    let mut offered = Vec::new();
    let held = stock(view, content, counter);
    let cooking = if counter.kind == CounterKind::Bar { None } else { dish(view, content, counter.kind, means(view, content).free) };
    let menu = if counter.kind == CounterKind::Bar { bar_menu(view, content) } else { cooking.as_ref().map(|(cooking, price)| vec![MenuLine { kind: cooking.dish, price: *price }]).unwrap_or_default() };
    // A bar's menu follows what there is to pour. A dish's price follows what it costs, set again
    // when the stock is out and the makings are to be bought afresh, so what is held for the next
    // pot does not cheapen the one being sold.
    let repost = if counter.kind == CounterKind::Bar { held == 0 || counter.menu.iter().all(|line| menu.iter().any(|new| new.kind == line.kind)) } else { held == 0 };
    if !menu.is_empty() && menu != counter.menu && repost {
        offered.push(Candidate { score: 0, acts: vec![Act::PostMenu { menu }], action: None });
    } else if counter.kind != CounterKind::Bar && held > 0 && let Some(menu) = matched(view, content, counter, means(view, content).free) {
        offered.push(Candidate { score: 0, acts: vec![Act::PostMenu { menu }], action: None });
    }
    let tired = content.tuning.fatigue_penalty_at > 0 && view.me.fatigue >= content.tuning.fatigue_penalty_at;
    // What the day's cooking has left by evening is given away rather than lost, by a keeper who
    // is not grasping: the dishes still held are posted at no price, and the counter is kept an
    // hour more for whoever is in want of them.
    if counter.kind != CounterKind::Bar && hours(view, content) == Hours::Evening && held > 0 && !tired
        && crate::agent::trait_value(view, content, TraitName::Greed) < i32::from(content.materials_rules.leaning) {
        let free: Vec<MenuLine> = counter.menu.iter().map(|line| MenuLine { kind: line.kind, price: if content.cooked_dish(line.kind) { 0 } else { line.price } }).collect();
        if free != counter.menu { offered.push(Candidate { score: 0, acts: vec![Act::PostMenu { menu: free }], action: None }); }
        let action = Action::KeepCounter { hours: 1 };
        if outweighs(view, content, score, &action) { offered.push(Candidate { score, acts: Vec::new(), action: Some(action) }); }
        return offered;
    }
    if !open_hours(view, content, counter.kind) || tired { return offered; }
    let want = u32::from(content.counters.diners_per_hour);
    if held < want && let Some((cooking, _)) = cooking.filter(|(cooking, _)| counter.menu.iter().any(|line| line.kind == cooking.dish)) {
        if outweighs(view, content, score, &cooking.action) { offered.push(Candidate { score, acts: cooking.acts, action: Some(cooking.action) }); }
        return offered;
    }
    let left = if counter.kind == CounterKind::Bar { 120 } else { work_left(view, content) };
    let action = Action::KeepCounter { hours: u8::try_from((left / 60).clamp(1, 2)).expect("a shift is an hour or two") };
    if held > 0 {
        if outweighs(view, content, score, &action) { offered.push(Candidate { score, acts: Vec::new(), action: Some(action) }); }
    } else if counter.kind == CounterKind::Bar && let Some((mut acts, line)) = mix_makings(view, content, means(view, content).spare()) {
        // A bar run dry lays in the makings of an hour's rounds and keeps on, mixing them: what
        // it posted is all gone, so the menu is what it will mix now.
        if counter.menu != [line] { acts.push(Act::PostMenu { menu: vec![line] }); }
        if outweighs(view, content, score, &action) { offered.push(Candidate { score, acts, action: Some(action) }); }
    }
    offered
}

/// What a counter offers a decision: opening one, or keeping the one the person keeps.
pub(super) fn candidates(view: &Deliberation, content: &Content) -> Vec<Candidate> {
    if content.counters.diners_per_hour == 0 || content.fare.is_none() || crate::agent::group_follower(view) || crate::agent::leads_company(view) { return Vec::new(); }
    match view.me.counter.as_deref() {
        Some(counter) => keep(view, content, counter),
        None => open(view, content).into_iter().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::{RecipeId, SkillId, VendorId};
    use a2_base::Permille;
    use a2_content::{CounterDef, DrinkDef, DrinkKind, FoodGroup, IngredientDef, ItemKindDef, ItemRarity, Made, Origin, SkillDef, Station};
    use a2_protocol::{Observation, SkillStatus, VendorStatus, VendorStock};
    use crate::agent::fixtures::{pack, subjective, view};
    use crate::agent::life::fixtures::fixture;

    /// An evening in the fixture's town, a grocer here selling apples and a cider, and someone
    /// who mixes and has the col for it. A punch is mixed to order from a cider and two apples.
    fn mixer() -> (Content, Observation, [ItemKindId; 3]) {
        let mut content = pack();
        let table = fixture::lay(&mut content);
        content.counters = CounterDef { diners_per_hour: 6, menu_lines: 6, stall_grade: 2, stall_price: 7, stall_fee: 2, restaurant_kitchen_cap: 5, markup: 500, signature_grade: 3, signature_praise: 6, regular_visits: 3 };
        content.leisure.evening_from = 1080;
        let mixing = SkillId(u16::try_from(content.skills.len()).unwrap());
        content.skills.push(SkillDef { id: mixing, name: "mixing".into() });
        let mut add = |name: &str, kind: ItemKind, price: u32| {
            let id = ItemKindId(u16::try_from(content.items.len()).unwrap());
            content.items.push(ItemKindDef { id, name: name.into(), kind, rarity: ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: price, sell_price: 1, weapon_type: None, armor_slot: None });
            id
        };
        let (apple, punch) = (add("Apple", ItemKind::Ingredient, 2), add("Punch", ItemKind::Drink, 10));
        content.ingredients.push(IngredientDef { item: apple, group: Some(FoodGroup::Fruit), from: Origin::Shop(None) });
        content.drinks.push(DrinkDef { item: punch, kind: DrinkKind::Cider, strength: 200, heals: None });
        content.recipes.push(RecipeDef { id: RecipeId(u16::try_from(content.recipes.len()).unwrap()), name: "punch".into(), craft: mixing, station: Station::Kitchen, tier: ItemRarity::Common, makes: Made::Item(punch), quantity: 1, difficulty: 0, minutes: 10,
            fuel: Vec::new(), parts: Vec::new(), keys: Vec::new(), ingredients: vec![(IngredientNeed::Item(table.cider), 1), (IngredientNeed::AnyOf(FoodGroup::Fruit), 2)], servings: None, batch_days: 0, ages: false, needs_cask: false });
        let mut actor = view();
        actor.time.minute_of_day = 1140;
        actor.me.col = 2000;
        actor.me.skills = vec![SkillStatus { slot: 1, skill: mixing, proficiency: Permille::new(300) }];
        actor.here.vendors = vec![VendorStatus { vendor: VendorId(9), stock: vec![VendorStock { kind: apple, buy_price: 2, sell_price: 0 }, VendorStock { kind: table.cider, buy_price: 6, sell_price: 0 }], buyback: Vec::new(), services: Vec::new() }];
        (content, actor, [apple, table.cider, punch])
    }
    fn offers(actor: &Observation, content: &Content) -> Vec<Candidate> {
        let mut content = content.clone();
        let subject = subjective(actor, &mut content);
        candidates(&Deliberation::new(&subject, &content), &content)
    }

    #[test]
    fn a_bartender_offers_what_they_can_mix_and_lays_in_the_makings_for_an_hours_rounds() {
        let (content, mut actor, [apple, cider, punch]) = mixer();
        // Nothing to pour, and the shelves sell what a punch is made of: an hour's six rounds of
        // makings bought, and the bar opened to mix them, the punch at its makings' ten col and half again.
        let punch_line = MenuLine { kind: punch, price: 15 };
        let opened = offers(&actor, &content);
        assert_eq!(opened.len(), 1, "{opened:?}");
        assert_eq!(opened[0].acts, [Act::Buy { vendor: VendorId(9), item: cider, qty: 6 }, Act::Buy { vendor: VendorId(9), item: apple, qty: 12 }, Act::OpenCounter { kind: CounterKind::Bar, menu: vec![punch_line] }]);
        // With makings for one in hand the punch is on the menu beside what is held to pour.
        actor.me.larder.pantry = vec![Graded { kind: cider, grade: 2, qty: 1 }, Graded { kind: apple, grade: 2, qty: 2 }];
        let Some(Act::OpenCounter { menu, .. }) = offers(&actor, &content)[0].acts.first().cloned() else { panic!("the bar opens") };
        assert!(menu.contains(&punch_line), "{menu:?}");
        // Kept with the punch posted, what the makings make is stock enough to keep the bar.
        actor.me.counter = Some(CounterStatus { at: actor.me.location, kind: CounterKind::Bar, menu: vec![punch_line], shift: 0, served: 0, takings: 0, rumours: Vec::new() });
        assert!(offers(&actor, &content).iter().any(|offer| matches!(offer.action, Some(Action::KeepCounter { .. }))));
        // Run dry, the makings are laid in again and the bar kept on.
        actor.me.larder.pantry.clear();
        assert!(offers(&actor, &content).iter().any(|offer| matches!(offer.action, Some(Action::KeepCounter { .. })) && offer.acts.contains(&Act::Buy { vendor: VendorId(9), item: cider, qty: 6 })));
        // Too drunk to mix, nothing is laid in to be mixed.
        let drunk = content.fare.as_ref().unwrap().drunk;
        actor.me.counter = None;
        actor.me.conditions = vec![a2_protocol::ConditionStatus { kind: drunk, grade: 1, until: a2_base::SimTime(100_000) }];
        assert!(offers(&actor, &content).is_empty());
        // Nor by someone who does not mix.
        actor.me.conditions.clear();
        actor.me.skills.clear();
        assert!(offers(&actor, &content).is_empty());
    }
}
