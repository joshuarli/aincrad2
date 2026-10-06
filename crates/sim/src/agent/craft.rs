//! What a person can tell about making from what they see of themself and know of the
//! pack: what they hold toward a recipe, which recipe is worth their hour, where a
//! station for it stands, and what their work is worth to someone else.

use a2_base::{Part, Station, Stock};
use a2_content::making::Output;
use a2_content::{IngredientNeed, ItemRarity, Made, RecipeDef};
use super::*;

/// How many of a kind the person carries as a stack.
pub(crate) fn carried(view: &AgentView<'_>, kind: ItemKindId) -> u32 {
    view.me.inventory.iter().filter(|entry| entry.item.is_none() && entry.kind == kind).map(|entry| u32::from(entry.qty)).sum()
}

/// How much of a stock the person could pay out: what they hold of it, and the bulk they
/// still carry as the thing it dropped as, at what each is worth.
pub(crate) fn stock_on_hand(view: &AgentView<'_>, content: &Content, stock: Stock) -> u32 {
    u32::from(view.me.making.stocks[stock.index()]) + content.materials.iter().filter(|def| def.stock == stock).map(|def| carried(view, def.item) * u32::from(def.worth)).sum::<u32>()
}

/// The proficiency of a craft the person has slotted.
pub(crate) fn craft_proficiency(view: &AgentView<'_>, craft: SkillId) -> Option<u16> {
    view.me.skills.iter().find(|slotted| slotted.skill == craft).map(|slotted| slotted.proficiency.get())
}

/// The craft of the person's career, if it is one with a craft.
pub(crate) fn own_craft(view: &AgentView<'_>, content: &Content) -> Option<SkillId> {
    let craft = content.careers[view.mind.career?.index()].slot?;
    content.recipes.iter().any(|recipe| recipe.craft == craft).then_some(craft)
}

/// Whether the person may follow a recipe: its craft is slotted, and they know it or it
/// is the craft's own trade.
pub(crate) fn can_follow(view: &AgentView<'_>, content: &Content, recipe: &RecipeDef) -> bool {
    craft_proficiency(view, recipe.craft).is_some() && (content.trade_recipe(recipe) || view.me.making.recipes.binary_search(&recipe.id).is_ok())
}

/// The first tempering key the person carries.
fn tempering_key(view: &AgentView<'_>, content: &Content) -> Option<ItemKindId> { content.tempering_keys().into_iter().find(|key| carried(view, *key) > 0) }

/// What the person is short of for a recipe, in units of whatever it is counted in:
/// fuel by stock, and together the parts, keys and ingredients it names.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) struct Shortfall { pub fuel: [u32; 5], pub other: u32 }
impl Shortfall {
    pub(crate) fn total(&self) -> u32 { self.fuel.iter().sum::<u32>() + self.other }
    pub(crate) fn stock(&self) -> Option<(Stock, u32)> { Stock::ALL.iter().map(|stock| (*stock, self.fuel[stock.index()])).find(|(_, short)| *short > 0) }
}

pub(crate) fn shortfall(view: &AgentView<'_>, content: &Content, recipe: &RecipeDef) -> Shortfall {
    let mut short = Shortfall::default();
    for &(stock, amount) in &recipe.fuel { short.fuel[stock.index()] += u32::from(amount).saturating_sub(stock_on_hand(view, content, stock)); }
    for part in Part::ALL {
        let asked = recipe.parts.iter().filter(|(needed, _)| needed == part).map(|(_, qty)| u32::from(*qty)).sum::<u32>() + u32::from(*part == Part::Cask && recipe.needs_cask);
        short.other += asked.saturating_sub(u32::from(view.me.making.parts[part.index()]));
    }
    for &(key, qty) in &recipe.keys { short.other += u32::from(qty).saturating_sub(carried(view, key)); }
    if content.asks_tempering_key(recipe) && tempering_key(view, content).is_none() { short.other += 1; }
    if !recipe.ingredients.is_empty() && crate::life::crafting::ingredients_from(content, &view.me.larder.pantry, &|kind| u16::try_from(carried(view, kind)).unwrap_or(u16::MAX), recipe).is_err() {
        // Which line is short does not matter to a decision: the dish cannot be made yet.
        short.other += 1;
    }
    short
}

/// The recipe that would temper the weapon in hand once more, if it can take more.
/// Someone whose hand is empty plans for the first tempering: the weapon they take up
/// next will want it.
pub(crate) fn next_tempering<'a>(view: &AgentView<'_>, content: &'a Content) -> Option<&'a RecipeDef> {
    let Some(weapon) = view.me.weapon.as_ref() else { return content.tempering(1); };
    let plus = weapon.plus.checked_add(1)?;
    if u16::from(plus) > content.max_plus(weapon.kind, weapon.grade) { return None; }
    content.tempering(plus)
}

/// What a customer hands a maker for a recipe to be worked from the customer's own
/// holdings: its fuel out of their stocks, and the parts and keys it names.
pub(crate) fn materials_for(view: &AgentView<'_>, content: &Content, recipe: &RecipeDef) -> Option<Bundle> {
    if shortfall(view, content, recipe).total() > 0 || !recipe.ingredients.is_empty() { return None; }
    let mut goods: Vec<Good> = recipe.fuel.iter().map(|&(stock, amount)| Good::Stock { stock, amount }).collect();
    for &(part, qty) in &recipe.parts { goods.push(Good::Parts { part, qty: u8::try_from(qty).ok()? }); }
    for &(kind, qty) in &recipe.keys { goods.push(Good::Items { kind, qty }); }
    if content.asks_tempering_key(recipe) { goods.push(Good::Items { kind: tempering_key(view, content)?, qty: 1 }); }
    Some(Bundle { goods })
}

/// How many of a carried kind a recipe the person means to follow holds back: what it
/// asks of the stock that kind feeds beyond what they already hold of it, in whole
/// pieces, and any key it asks for by name.
pub(crate) fn kept_for(view: &AgentView<'_>, content: &Content, recipe: &RecipeDef, kind: ItemKindId) -> u32 {
    let keys = recipe.keys.iter().filter(|(key, _)| *key == kind).map(|(_, qty)| u32::from(*qty)).sum::<u32>()
        + u32::from(content.asks_tempering_key(recipe) && tempering_key(view, content) == Some(kind));
    let Some(material) = content.material(kind).filter(|def| def.worth > 0) else { return keys; };
    let asked = recipe.fuel.iter().filter(|(stock, _)| *stock == material.stock).map(|(_, amount)| u32::from(*amount)).sum::<u32>();
    keys + asked.saturating_sub(u32::from(view.me.making.stocks[material.stock.index()])).div_ceil(u32::from(material.worth))
}

/// What an hour at a station costs the person where they stand, if there is one for them.
pub(crate) fn station_here(view: &AgentView<'_>, station: Station) -> Option<u32> {
    let quoted = |wanted: Station| view.here.life.stations.iter().find(|quote| quote.station == wanted).map(|quote| quote.fee);
    quoted(station).or_else(|| if station == Station::Campfire { quoted(Station::Kitchen) } else { None })
}

/// The nearest place the person knows that has a station anyone may use: here if here
/// has one for them, and otherwise a town the pack's rules give one.
pub(crate) fn station_town(view: &Deliberation, content: &Content, station: Station) -> Option<LocationId> {
    if station_here(view, station).is_some() { return Some(view.me.location); }
    content.locations.iter().filter(|location| location.safe && content.public_station(location.id, station).is_some() && knows_location(view, content, location.id))
        .filter_map(|location| route(view, content, location.id).map(|(_, minutes)| (minutes, location.id))).min().map(|(_, location)| location)
}

/// What a thing of a kind is worth where a shop's price is the measure: the shop's price
/// for it, or what a tavern asks for a dish.
pub(crate) fn shop_worth(content: &Content, kind: ItemKindId) -> u32 {
    let item = &content.items[kind.index()];
    if item.buy_price > 0 { return u32::from(item.buy_price); }
    content.dishes.iter().find(|dish| dish.item == kind).and_then(|dish| dish.price).map_or(u32::from(item.sell_price) * 2, u32::from)
}

/// What a maker asks for a thing they made: under the shop, by the pack's discount.
pub(crate) fn asking_price(content: &Content, kind: ItemKindId, qty: u32) -> u32 {
    u32::try_from(mul_div(i64::from(shop_worth(content, kind)) * i64::from(qty), i64::from(content.crafting.maker_discount), 1000).max(1)).expect("a price fits")
}

/// A made piece the person holds that they neither wear nor wield: something to sell.
pub(crate) fn wares<'v>(view: &'v AgentView<'_>, content: &Content) -> impl Iterator<Item = InventoryEntry> + 'v {
    let worn = [view.me.weapon.as_ref().map(|held| held.item), view.me.armor.as_ref().map(|held| held.item)];
    let gear: Vec<bool> = content.items.iter().map(|item| matches!(item.kind, ItemKind::Weapon | ItemKind::Armor | ItemKind::Tool | ItemKind::Furnishing)).collect();
    view.me.inventory.iter().filter(move |entry| entry.grade > 0 && entry.item.is_some() && !worn.contains(&entry.item) && gear[entry.kind.index()])
}

/// Whether a maker would make more of what a recipe makes: a maker does not pile up
/// what they have not sold or used. No more of one sort of thing than a stall holds,
/// counted by the piece, the serving or the part, and no second batch of what is
/// already standing.
fn worth_making(view: &AgentView<'_>, content: &Content, recipe: &RecipeDef) -> bool {
    let stall = content.crafting.stock_pieces;
    (match content.output(recipe) {
        // A stall holds so many of each sort of thing: unsold furniture does not keep a smith from making a sword.
        Some(Output::Unique(kind)) => wares(view, content).filter(|ware| content.items[ware.kind.index()].kind == content.items[kind.index()].kind).count() < usize::from(stall),
        Some(Output::Graded(kind)) => view.me.larder.pantry.iter().filter(|held| held.kind == kind).map(|held| u32::from(held.qty)).sum::<u32>() < u32::from(stall) && !view.me.making.batches.iter().any(|batch| batch.recipe == recipe.id),
        Some(Output::Stack(kind)) => carried(view, kind) < u32::from(stall) + u32::from(content.population.potion_count),
        Some(Output::Part(part)) => view.me.making.parts[part.index()] < stall,
        Some(Output::Tempering { .. }) | None => false,
    }) && (recipe.batch_days == 0 || view.me.making.batches.len() < crate::life::crafting::MAX_BATCHES)
}

/// The recipes of the person's career's craft that they could follow for practice or for
/// the stall: the ones they know, and with `untaught` the ones nobody taught them that
/// their hand is far enough over to work out.
fn craft_recipes<'a, 'v>(view: &'v AgentView<'_>, content: &'a Content, untaught: bool) -> impl Iterator<Item = &'a RecipeDef> + use<'a, 'v> {
    let craft = own_craft(view, content);
    let proficiency = craft.and_then(|craft| craft_proficiency(view, craft));
    let known = &view.me.making.recipes;
    content.recipes.iter().filter(move |recipe| Some(recipe.craft) == craft && proficiency.is_some() && !content.bespoke(recipe))
        .filter(move |recipe| {
            let follows = known.binary_search(&recipe.id).is_ok() || content.trade_recipe(recipe);
            if untaught { !follows && i32::from(proficiency.unwrap_or(0)) >= i32::from(recipe.difficulty) + i32::from(content.crafting.work_out_margin) } else { follows }
        })
}

/// The recipe most worth the person's hour, among those of their career's craft that
/// they may follow and hold everything for. With `here` only what a station where they
/// stand can make counts. What sells for most is made first: a recipe that is not past
/// them, then rare work, then the dearest, then the hardest, then the lowest id. Only with nothing they know to make does a maker try what nobody taught
/// them, and then only what they happen to hold everything for.
pub(crate) fn choose_recipe<'a>(view: &AgentView<'_>, content: &'a Content, here: bool) -> Option<&'a RecipeDef> {
    let proficiency = craft_proficiency(view, own_craft(view, content)?)?;
    let best = |untaught: bool| craft_recipes(view, content, untaught)
        .filter(|recipe| worth_making(view, content, recipe))
        .filter(|recipe| !here || station_here(view, recipe.station).is_some())
        .filter(|recipe| shortfall(view, content, recipe).total() == 0)
        .max_by_key(|recipe| {
            let within = i32::from(recipe.difficulty) <= i32::from(proficiency) + i32::from(content.crafting.grade_step);
            let worth = match recipe.makes { Made::Item(kind) => shop_worth(content, kind), Made::Part(_) | Made::Tempering { .. } => 0 };
            (within, recipe.tier >= ItemRarity::Rare, worth, recipe.difficulty, std::cmp::Reverse(recipe.id))
        });
    best(false).or_else(|| best(true))
}

/// What a unit of a stock costs where bulk is bought: the cheapest thing that feeds it,
/// by what it is worth. Nothing, if nothing the pack sells feeds it.
pub(crate) fn stock_price(content: &Content, stock: Stock) -> i64 {
    content.materials.iter().filter(|def| def.stock == stock && def.worth > 0)
        .map(|def| ceil_units(i64::from(content.items[def.item.index()].buy_price), i64::from(def.worth))).min().unwrap_or(0)
}
fn ceil_units(total: i64, each: i64) -> i64 { a2_base::fixed::ceil_div(total, each) }

/// What a recipe's fuel and keys cost where they are bought.
pub(crate) fn recipe_cost(content: &Content, recipe: &RecipeDef) -> i64 {
    recipe.fuel.iter().map(|&(stock, amount)| stock_price(content, stock) * i64::from(amount)).sum::<i64>()
        + recipe.keys.iter().map(|&(key, qty)| i64::from(content.items[key.index()].buy_price) * i64::from(qty)).sum::<i64>()
}

/// A thing to go and get for a recipe the person is short for: the lowest kind that
/// feeds the first stock they lack, or the first key it names that they do not carry.
pub(crate) fn missing_material(view: &AgentView<'_>, content: &Content, recipe: &RecipeDef) -> Option<ItemKindId> {
    if let Some((stock, _)) = shortfall(view, content, recipe).stock() { return content.materials.iter().filter(|def| def.stock == stock && def.worth > 0).map(|def| def.item).min(); }
    recipe.keys.iter().find(|(key, qty)| carried(view, *key) < u32::from(*qty)).map(|(key, _)| *key)
        .or_else(|| if content.asks_tempering_key(recipe) && tempering_key(view, content).is_none() { content.tempering_keys().into_iter().next() } else { None })
}

/// The skill a person's practice is of: the craft of their career, and smithing for
/// anyone whose career has none.
pub(crate) fn practised_skill(view: &AgentView<'_>, content: &Content) -> Option<SkillId> {
    view.mind.career.and_then(|career| content.careers[career.index()].slot).filter(|skill| content.recipes.iter().any(|recipe| recipe.craft == *skill))
        .or_else(|| skill_id(content, SkillName::Smithing))
}

/// How many of a part the person's own craft would have them hold: the most any recipe
/// they know for it asks for at once.
pub(crate) fn parts_needed(view: &AgentView<'_>, content: &Content, part: Part) -> u32 {
    craft_recipes(view, content, false).map(|recipe| recipe.parts.iter().filter(|(asked, _)| *asked == part).map(|(_, qty)| u32::from(*qty)).sum::<u32>() + u32::from(part == Part::Cask && recipe.needs_cask)).max().unwrap_or(0)
}

/// Whether anything the pack's recipes of a craft make asks for a part.
fn craft_uses(content: &Content, craft: SkillId, part: Part) -> bool {
    content.recipes.iter().any(|recipe| recipe.craft == craft && (recipe.parts.iter().any(|(asked, _)| *asked == part) || (part == Part::Cask && recipe.needs_cask)))
}

/// What a maker offers someone they can see, and what they ask for it, or nothing if
/// they have nothing that person plainly has a use for. A weapon of the kind in that
/// person's hand that is better than it, the best there is; else parts to spare for
/// someone believed to follow a craft that uses them; else a made piece of armor or a
/// tool; else, from whoever mixes, draughts beyond their own; else, from whoever cooks or
/// mixes, a serving beyond their own next one.
pub(crate) fn offer_for(view: &AgentView<'_>, content: &Content, buyer: &PerceivedPlayer) -> Option<(Bundle, u32)> {
    let one = |good: Good, kind: ItemKindId, qty: u32| Some((Bundle { goods: vec![good] }, asking_price(content, kind, qty)));
    let held = buyer.weapon.as_ref();
    let attack = |kind: ItemKindId, plus: u8| u32::from(content.items[kind.index()].attack) + u32::from(content.items[kind.index()].per_plus) * u32::from(plus);
    let blade = wares(view, content).filter(|ware| content.items[ware.kind.index()].kind == ItemKind::Weapon)
        .filter(|ware| held.is_some_and(|held| content.items[held.kind.index()].weapon_type == content.items[ware.kind.index()].weapon_type && attack(ware.kind, ware.plus) > attack(held.kind, held.plus)))
        .max_by_key(|ware| (attack(ware.kind, ware.plus), ware.grade, std::cmp::Reverse(ware.item)));
    if let Some(ware) = blade { return one(Good::Item { item: ware.item? }, ware.kind, 1); }
    // Parts go to a maker of another craft, who is known for what they do.
    let follows = belief(view, content, FactName::PlayerOccupation, buyer.player.0, 0).filter(|held| held.confidence.get() >= content.tuning.assumption_confidence)
        .and_then(|held| usize::try_from(held.value).ok()).and_then(|career| content.careers.get(career)).and_then(|career| career.slot);
    if let Some(craft) = follows.filter(|craft| Some(*craft) != own_craft(view, content)) {
        for &part in Part::ALL {
            let spare = u32::from(view.me.making.parts[part.index()]).saturating_sub(parts_needed(view, content, part));
            if spare == 0 || !craft_uses(content, craft, part) { continue; }
            let worth = part_worth(content, part);
            if worth == 0 { continue; }
            return Some((Bundle { goods: vec![Good::Parts { part, qty: 1 }] }, u32::try_from(mul_div(worth, i64::from(content.crafting.maker_discount), 1000).max(1)).expect("a price fits")));
        }
    }
    if let Some(ware) = wares(view, content).filter(|ware| matches!(content.items[ware.kind.index()].kind, ItemKind::Armor | ItemKind::Tool)).min_by_key(|ware| ware.item) {
        return one(Good::Item { item: ware.item? }, ware.kind, 1);
    }
    let craft = own_craft(view, content)?;
    if Some(craft) == content.runtime.skill(SkillName::Mixing)
        && let Some(entry) = view.me.inventory.iter().find(|entry| entry.item.is_none() && content.is_draught(entry.kind) && entry.qty > content.population.potion_count) {
        return one(Good::Items { kind: entry.kind, qty: 1 }, entry.kind, 1);
    }
    if Some(craft) == content.runtime.skill(SkillName::Mixing) || Some(craft) == content.runtime.skill(SkillName::Cooking) {
        let fare = |kind: ItemKind| view.me.larder.pantry.iter().filter(move |held| content.items[held.kind.index()].kind == kind);
        for kind in [ItemKind::Food, ItemKind::Drink] {
            if fare(kind).map(|held| u32::from(held.qty)).sum::<u32>() < 2 { continue; }
            // The plainest goes first; the best is kept for the maker's own table.
            if let Some(held) = fare(kind).min_by_key(|held| (held.grade, held.kind)) { return one(Good::Graded { kind: held.kind, grade: held.grade, qty: 1 }, held.kind, 1); }
        }
    }
    None
}

/// What one of a part is worth: what the cheapest way of making one costs.
pub(crate) fn part_worth(content: &Content, part: Part) -> i64 {
    content.recipes.iter().filter(|recipe| recipe.makes == Made::Part(part) && recipe.quantity > 0)
        .map(|recipe| a2_base::fixed::ceil_div(recipe_cost(content, recipe), i64::from(recipe.quantity))).min().unwrap_or(0)
}

/// Whether the person holds anything a maker sells: a piece that is not a furnishing,
/// parts to spare, and for whoever cooks or mixes, servings or draughts beyond their own.
pub(crate) fn has_wares(view: &AgentView<'_>, content: &Content) -> bool {
    let Some(craft) = own_craft(view, content) else { return false; };
    if wares(view, content).any(|ware| content.items[ware.kind.index()].kind != ItemKind::Furnishing) { return true; }
    if Part::ALL.iter().any(|&part| u32::from(view.me.making.parts[part.index()]) > parts_needed(view, content, part)) { return true; }
    let mixes = Some(craft) == content.runtime.skill(SkillName::Mixing);
    if mixes && view.me.inventory.iter().any(|entry| entry.item.is_none() && content.is_draught(entry.kind) && entry.qty > content.population.potion_count) { return true; }
    (mixes || Some(craft) == content.runtime.skill(SkillName::Cooking)) && [ItemKind::Food, ItemKind::Drink].into_iter()
        .any(|kind| view.me.larder.pantry.iter().filter(|held| content.items[held.kind.index()].kind == kind).map(|held| u32::from(held.qty)).sum::<u32>() >= 2)
}

/// Something a recipe is short of that a shop might sell, and how much of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Lack { Fuel(Stock, u32), Ingredient(IngredientNeed, u32) }

/// The first thing a recipe is short of that could be bought: fuel by stock, then an
/// ingredient by line. A line is counted against everything that would do for it, so one
/// thing wanted by two lines may be found short only when the dish is tried.
fn first_lack(view: &AgentView<'_>, content: &Content, recipe: &RecipeDef) -> Option<Lack> {
    if let Some((stock, short)) = shortfall(view, content, recipe).stock() { return Some(Lack::Fuel(stock, short)); }
    recipe.ingredients.iter().find_map(|&(need, qty)| {
        if matches!(need, IngredientNeed::Item(kind) if content.items[kind.index()].kind == ItemKind::Key) { return None; }
        let fits = |kind: ItemKindId| match need { IngredientNeed::Item(asked) => kind == asked, IngredientNeed::AnyOf(group) => content.food_group(kind) == Some(group) };
        let held = view.me.larder.pantry.iter().filter(|held| fits(held.kind)).map(|held| u32::from(held.qty)).sum::<u32>()
            + view.me.inventory.iter().filter(|entry| entry.item.is_none() && fits(entry.kind)).map(|entry| u32::from(entry.qty)).sum::<u32>();
        (held < u32::from(qty)).then(|| Lack::Ingredient(need, u32::from(qty) - held))
    })
}

/// What a maker would buy for the next thing worth making, where, and how many. Of the
/// recipes they follow that lack nothing a shop does not sell, the one nearest to hand
/// whose first lack some shop here or known by its price sells: that thing, from the
/// cheapest such shop and then the nearest, as many as it takes and they can pay for.
/// Parts and keys are not bought at a shop.
pub(crate) fn supply_run(view: &Deliberation, content: &Content) -> Option<(LocationId, ItemKindId, u16)> {
    let funds = uncommitted_col(view);
    let prices = fact_kind(content, FactName::VendorPrice);
    let source = |lack: Lack| {
        // What would fill the lack, and how many units of it one piece is.
        let fills = |kind: ItemKindId| -> Option<u32> {
            match lack {
                Lack::Fuel(stock, _) => content.material(kind).filter(|def| def.stock == stock && def.worth > 0).map(|def| u32::from(def.worth)),
                Lack::Ingredient(IngredientNeed::Item(asked), _) => (kind == asked).then_some(1),
                Lack::Ingredient(IngredientNeed::AnyOf(group), _) => (content.ingredients.iter().any(|def| def.item == kind && def.group == group)).then_some(1),
            }
        };
        let units = match lack { Lack::Fuel(_, short) | Lack::Ingredient(_, short) => short };
        let candidate = |location: LocationId, kind: ItemKindId, price: u32| {
            if location.index() >= content.locations.len() || kind.index() >= content.items.len() || content.is_retired(location) || content.is_retired(kind) || price == 0 || price > funds { return None; }
            let each = fills(kind)?;
            let wanted = units.div_ceil(each).min(funds / price).max(1);
            let minutes = if location == view.me.location { 0 } else { route(view, content, location)?.1 };
            Some((mul_div(i64::from(price), 1000, i64::from(each)), minutes, location, kind, u16::try_from(wanted).unwrap_or(u16::MAX)))
        };
        let here = view.here.vendors.iter().flat_map(|vendor| &vendor.stock).filter_map(|quote| candidate(view.me.location, quote.kind, quote.buy_price));
        let known = view.beliefs.iter().filter(|held| Some(held.fact.kind) == prices && held.confidence.get() >= content.tuning.assumption_confidence).filter_map(|held| {
            let location = LocationId(u16::try_from(held.fact.a).ok()?);
            if location == view.me.location { return None; }
            candidate(location, ItemKindId(u16::try_from(held.fact.b).ok()?), u32::try_from(held.value).ok()?)
        });
        here.chain(known).min().map(|(_, _, location, kind, qty)| (location, kind, qty))
    };
    let mut wanted: Vec<_> = craft_recipes(view, content, false).filter(|recipe| worth_making(view, content, recipe))
        .filter(|recipe| station_town(view, content, recipe.station).is_some())
        .filter_map(|recipe| {
            let short = shortfall(view, content, recipe);
            let parts = Part::ALL.iter().any(|&part| u32::from(view.me.making.parts[part.index()]) < recipe.parts.iter().filter(|(asked, _)| *asked == part).map(|(_, qty)| u32::from(*qty)).sum::<u32>() + u32::from(part == Part::Cask && recipe.needs_cask));
            let keys = recipe.keys.iter().any(|&(key, qty)| carried(view, key) < u32::from(qty));
            if parts || keys { return None; }
            first_lack(view, content, recipe).map(|lack| ((short.total(), recipe.id), lack))
        }).collect();
    wanted.sort_by_key(|(order, _)| *order);
    wanted.into_iter().find_map(|(_, lack)| source(lack))
}

/// The carried thing a maker would go out for: what feeds the stock the next piece
/// worth making is short of. Only a recipe they know for their career's craft counts,
/// and only one that lacks nothing but fuel; the one nearest to hand first.
pub(crate) fn wanted_material(view: &AgentView<'_>, content: &Content) -> Option<ItemKindId> {
    craft_recipes(view, content, false).filter(|recipe| worth_making(view, content, recipe))
        .filter_map(|recipe| { let short = shortfall(view, content, recipe); (short.other == 0 && short.total() > 0).then_some((short.total(), recipe)) })
        .min_by_key(|(short, recipe)| (*short, recipe.id)).and_then(|(_, recipe)| missing_material(view, content, recipe))
}

/// Whether a carried kind is what the person's craft is made from: bulk that feeds a
/// stock, a key, or an ingredient that some recipe they follow for their career's craft
/// asks for.
pub(crate) fn craft_keeps(view: &AgentView<'_>, content: &Content, kind: ItemKindId) -> bool {
    let stock = content.material(kind).map(|def| def.stock);
    let group = content.food_group(kind);
    craft_recipes(view, content, false).any(|recipe| recipe.keys.iter().any(|(key, _)| *key == kind) || stock.is_some_and(|stock| recipe.fuel.iter().any(|(asked, _)| *asked == stock))
        || recipe.ingredients.iter().any(|(need, _)| match need { IngredientNeed::Item(asked) => *asked == kind, IngredientNeed::AnyOf(asked) => group == Some(*asked) }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::fixtures::{forge, pack, recipe, subjective, tempering, view};
    use a2_content::*;

    const HIDE: ItemKindId = ItemKindId(0);
    const PLAIN: ItemKindId = ItemKindId(1);
    const GOOD: ItemKindId = ItemKindId(2);

    /// A smith by career with the forge at hand, who follows one recipe: a good blade from two hides.
    fn smithy() -> (Content, Observation, RecipeId) {
        let mut content = pack();
        content.items.push(ItemKindDef { id: HIDE, name: "hide".into(), kind: ItemKind::Material, rarity: ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 20, sell_price: 5, weapon_type: None });
        for (id, name, attack, price) in [(PLAIN, "plain blade", 20, 100), (GOOD, "good blade", 30, 900)] {
            content.items.push(ItemKindDef { id, name: name.into(), kind: ItemKind::Weapon, rarity: ItemRarity::Common, attack, defense: 0, per_plus: 4, max_plus: 6, durability: 100, heal: 0, buy_price: price, sell_price: price / 4, weapon_type: None });
        }
        tempering(&mut content, 1, 0);
        content.crafting.maker_discount = 800;
        content.crafting.stock_pieces = 2;
        let blade = recipe(&mut content, Made::Item(GOOD), 2);
        let mut actor = view();
        actor.me.skills.push(SkillStatus { slot: 1, skill: SkillId(1), proficiency: Permille::new(300) });
        actor.mind.career = Some(CareerId(1));
        actor.here.life.stations = vec![forge()];
        (content, actor, blade)
    }
    fn made(item: u32, kind: ItemKindId) -> InventoryEntry { InventoryEntry { item: Some(ItemId(item)), kind, qty: 1, plus: 0, durability: 100, grade: 3 } }
    fn armed(player: u32, kind: ItemKindId) -> PerceivedPlayer {
        PerceivedPlayer { player: PlayerId(player), level: 3, weapon: Some(EquipmentStatus { item: ItemId(90 + player), kind, plus: 0, durability: 100, grade: 0 }), party: None, raid: None, missing_parts: Vec::new() }
    }

    #[test]
    fn a_maker_makes_what_they_hold_everything_for_until_the_stall_is_full() {
        let (mut content, mut actor, blade) = smithy();
        assert_eq!(choose_recipe(&subjective(&actor, &mut content), &content, true).map(|recipe| recipe.id), None, "nothing to make it from");
        actor.me.making.stocks[Stock::Hide.index()] = 1;
        actor.me.inventory.push(InventoryEntry { item: None, kind: HIDE, qty: 1, plus: 0, durability: 0, grade: 0 });
        assert_eq!(choose_recipe(&subjective(&actor, &mut content), &content, true).map(|recipe| recipe.id), Some(blade), "a hide held and a hide carried are two");
        actor.here.life.stations.clear();
        assert_eq!((choose_recipe(&subjective(&actor, &mut content), &content, true).map(|recipe| recipe.id), choose_recipe(&subjective(&actor, &mut content), &content, false).map(|recipe| recipe.id)), (None, Some(blade)), "no forge here, but one to go to");
        actor.me.inventory.extend([made(7, GOOD), made(8, GOOD)]);
        assert_eq!(choose_recipe(&subjective(&actor, &mut content), &content, false).map(|recipe| recipe.id), None, "two unsold blades are a full stall");
        // Someone of another calling makes nothing for a stall.
        actor.me.inventory.truncate(1);
        actor.mind.career = Some(CareerId(0));
        assert_eq!(choose_recipe(&subjective(&actor, &mut content), &content, false).map(|recipe| recipe.id), None);
    }

    #[test]
    fn a_made_weapon_is_offered_under_the_shops_price_to_someone_it_would_better() {
        let (mut content, mut actor, _) = smithy();
        assert!(!has_wares(&subjective(&actor, &mut content), &content));
        actor.me.inventory.push(made(7, GOOD));
        let seen = subjective(&actor, &mut content);
        assert!(has_wares(&seen, &content));
        assert_eq!(offer_for(&seen, &content, &armed(4, PLAIN)), Some((Bundle { goods: vec![Good::Item { item: ItemId(7) }] }, 720)), "four fifths of what the shop asks");
        assert_eq!(offer_for(&seen, &content, &armed(5, GOOD)), None, "it is no better than what they hold");
        // What is in the maker's own hand is not on the stall.
        actor.me.weapon = Some(EquipmentStatus { item: ItemId(7), kind: GOOD, plus: 0, durability: 100, grade: 3 });
        assert!(!has_wares(&subjective(&actor, &mut content), &content));
    }

    #[test]
    fn a_maker_short_of_fuel_buys_it_from_a_shop_that_sells_it() {
        let (mut content, mut actor, _) = smithy();
        actor.me.col = 50;
        actor.here.vendors.push(VendorStatus { vendor: VendorId(0), stock: vec![VendorStock { kind: HIDE, buy_price: 20, sell_price: 5 }, VendorStock { kind: PLAIN, buy_price: 100, sell_price: 25 }], buyback: vec![], services: vec![] });
        let seen = subjective(&actor, &mut content);
        assert_eq!(supply_run(&Deliberation::new(&seen, &content), &content), Some((actor.me.location, HIDE, 2)), "both hides, from the shop in front of them");
        actor.me.col = 30;
        let seen = subjective(&actor, &mut content);
        assert_eq!(supply_run(&Deliberation::new(&seen, &content), &content), Some((actor.me.location, HIDE, 1)), "as many as the purse runs to");
        actor.me.col = 10;
        let seen = subjective(&actor, &mut content);
        assert_eq!(supply_run(&Deliberation::new(&seen, &content), &content), None);
    }
}
