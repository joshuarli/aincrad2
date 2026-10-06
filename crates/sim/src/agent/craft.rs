//! What a person can tell about making from what they see of themself and know of the
//! pack: what they hold toward a recipe, which recipe is worth their hour, where a
//! station for it stands, and what their work is worth to someone else.

use a2_base::{Part, Station, Stock};
use a2_content::making::Output;
use a2_content::{ItemRarity, Made, RecipeDef};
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
    view.me.skills.iter().find(|slotted| slotted.skill == craft).map(|slotted| u16::try_from(slotted.proficiency.get()).expect("a proficiency is not negative"))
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

/// The recipe most worth the person's hour, among those of their career's craft that
/// they may follow and hold everything for. With `here` only what a station where they
/// stand can make counts. A maker does not pile up what they have not sold: no more gear
/// than a stall holds, and no dish they still have servings of. A recipe at the edge of
/// the hand teaches and sells best: one that is not past them, then the hardest, then
/// the dearest, then the lowest id.
pub(crate) fn choose_recipe<'a>(view: &AgentView<'_>, content: &'a Content, here: bool) -> Option<&'a RecipeDef> {
    let craft = own_craft(view, content)?;
    let proficiency = craft_proficiency(view, craft)?;
    let stall_full = wares(view, content).count() >= usize::from(content.crafting.stock_pieces);
    view.me.making.recipes.iter().map(|id| &content.recipes[id.index()]).filter(|recipe| recipe.craft == craft && !content.trade_recipe(recipe))
        .filter(|recipe| match content.output(recipe) {
            Some(Output::Unique(_)) => !stall_full,
            Some(Output::Graded(kind)) => !view.me.larder.pantry.iter().any(|held| held.kind == kind),
            Some(Output::Stack(kind)) => carried(view, kind) < u32::from(content.crafting.stock_pieces),
            Some(Output::Part(part)) => view.me.making.parts[part.index()] < content.crafting.stock_pieces,
            Some(Output::Tempering { .. }) | None => false,
        })
        .filter(|recipe| recipe.batch_days == 0 || view.me.making.batches.len() < crate::life::crafting::MAX_BATCHES)
        .filter(|recipe| !here || station_here(view, recipe.station).is_some())
        .filter(|recipe| shortfall(view, content, recipe).total() == 0)
        .max_by_key(|recipe| {
            let within = i32::from(recipe.difficulty) <= i32::from(proficiency) + i32::from(content.crafting.grade_step);
            let worth = match recipe.makes { Made::Item(kind) => shop_worth(content, kind), Made::Part(_) | Made::Tempering { .. } => 0 };
            (within, recipe.tier >= ItemRarity::Rare, if within { recipe.difficulty } else { 0 }, worth, std::cmp::Reverse(recipe.id))
        })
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

/// The ware the person would offer someone they can see: a weapon of the kind of weapon
/// in that person's hand that is plainly better than it, the best there is, and
/// otherwise the first thing on the stall that is not a weapon.
pub(crate) fn ware_for(view: &AgentView<'_>, content: &Content, buyer: &PerceivedPlayer) -> Option<InventoryEntry> {
    let held = buyer.weapon.as_ref();
    let attack = |kind: ItemKindId, plus: u8| u32::from(content.items[kind.index()].attack) + u32::from(content.items[kind.index()].per_plus) * u32::from(plus);
    let blade = wares(view, content).filter(|ware| content.items[ware.kind.index()].kind == ItemKind::Weapon)
        .filter(|ware| held.is_some_and(|held| content.items[held.kind.index()].weapon_type == content.items[ware.kind.index()].weapon_type && attack(ware.kind, ware.plus) > attack(held.kind, held.plus)))
        .max_by_key(|ware| (attack(ware.kind, ware.plus), ware.grade, std::cmp::Reverse(ware.item)));
    blade.or_else(|| wares(view, content).filter(|ware| content.items[ware.kind.index()].kind != ItemKind::Weapon).min_by_key(|ware| ware.item))
}

/// The carried thing a maker would go out for: what feeds the stock the next piece
/// worth making is short of. Only a recipe they know for their career's craft counts,
/// and only one that lacks nothing but fuel; the one nearest to hand first.
pub(crate) fn wanted_material(view: &AgentView<'_>, content: &Content) -> Option<ItemKindId> {
    let craft = own_craft(view, content)?;
    craft_proficiency(view, craft)?;
    view.me.making.recipes.iter().map(|id| &content.recipes[id.index()]).filter(|recipe| recipe.craft == craft && !content.trade_recipe(recipe))
        .filter_map(|recipe| { let short = shortfall(view, content, recipe); (short.other == 0 && short.total() > 0).then_some((short.total(), recipe)) })
        .min_by_key(|(short, recipe)| (*short, recipe.id)).and_then(|(_, recipe)| missing_material(view, content, recipe))
}

/// Whether a carried kind is what the person's craft is made from: bulk that feeds a
/// stock, or a key, that some recipe they know for their career's craft asks for.
pub(crate) fn craft_keeps(view: &AgentView<'_>, content: &Content, kind: ItemKindId) -> bool {
    let Some(craft) = own_craft(view, content) else { return false; };
    let stock = content.material(kind).map(|def| def.stock);
    view.me.making.recipes.iter().map(|id| &content.recipes[id.index()]).filter(|recipe| recipe.craft == craft)
        .any(|recipe| recipe.keys.iter().any(|(key, _)| *key == kind) || stock.is_some_and(|stock| recipe.fuel.iter().any(|(asked, _)| *asked == stock)))
}
