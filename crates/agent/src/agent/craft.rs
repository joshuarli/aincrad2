//! What a person can tell about making from what they see of themself and know of the
//! pack: what they hold toward a recipe, which recipe is worth their hour, where a
//! station for it stands, and what their work is worth to someone else.

use a2_base::{Part, Station, Stock};
use a2_content::making::Output;
use a2_content::{IngredientNeed, ItemRarity, Made, RecipeDef};
use super::*;
pub(crate) use a2_model::craft::{carried, craft_proficiency, own_craft, can_follow, next_tempering, craft_recipes};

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

/// The units of each stock the person lacks for a recipe.
fn fuel_short(view: &AgentView<'_>, recipe: &RecipeDef) -> [u32; 5] {
    // Two lines of one stock are owed together.
    let mut asked = [0u32; 5];
    for &(stock, amount) in &recipe.fuel { asked[stock.index()] += u32::from(amount); }
    std::array::from_fn(|stock| asked[stock].saturating_sub(u32::from(view.me.making.stocks[stock])))
}

pub(crate) fn shortfall(view: &AgentView<'_>, content: &Content, recipe: &RecipeDef) -> Shortfall {
    let mut short = Shortfall { fuel: fuel_short(view, recipe), other: 0 };
    for part in Part::ALL {
        let asked = recipe.parts.iter().filter(|(needed, _)| needed == part).map(|(_, qty)| u32::from(*qty)).sum::<u32>() + u32::from(*part == Part::Cask && recipe.brings_cask());
        short.other += asked.saturating_sub(u32::from(view.me.making.parts[part.index()]));
    }
    short.other += bill_short(view, content, &recipe.keys).iter().map(|(_, missing)| u32::from(*missing)).sum::<u32>();
    if content.asks_tempering_key(recipe) && tempering_key(view, content).is_none() { short.other += 1; }
    if !recipe.ingredients.is_empty() && (wants_an_ingredient(view, content, recipe) || a2_model::reckon::ingredients_from(content, &view.me.larder.pantry, &|kind| u16::try_from(carried(view, kind)).unwrap_or(u16::MAX), recipe).is_err()) {
        // Which line is short does not matter to a decision: the dish cannot be made yet.
        short.other += 1;
    }
    short
}

/// Whether some line of a recipe cannot be filled whatever the others take: the plain
/// case, told without sharing out what is held between the lines.
fn wants_an_ingredient(view: &AgentView<'_>, content: &Content, recipe: &RecipeDef) -> bool {
    recipe.ingredients.iter().any(|&(need, qty)| {
        let fits = |kind: ItemKindId| match need {
            IngredientNeed::Item(asked) => kind == asked,
            IngredientNeed::AnyOf(group) => content.food_group(kind) == Some(group) && content.sound_in(recipe.id, kind),
        };
        let held = view.me.larder.pantry.iter().map(|held| (held.kind, held.qty)).chain(view.me.inventory.stack_counts());
        held.filter(|(kind, _)| fits(*kind)).map(|(_, count)| u32::from(count)).sum::<u32>() < u32::from(qty)
    })
}

/// What a customer hands a maker for a recipe to be worked from the customer's own
/// holdings: its fuel out of their stocks, and the parts and keys it names.
pub fn materials_for(view: &AgentView<'_>, content: &Content, recipe: &RecipeDef) -> Option<Bundle> {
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
pub fn kept_for(view: &AgentView<'_>, content: &Content, recipe: &RecipeDef, kind: ItemKindId) -> u32 {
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

/// Whether the person could pay for the hours a recipe takes at the station for it where
/// they stand, and for the cask a brewhouse would let for what stands there when they
/// carry none, out of what their purse has to spare beyond the days of bed and board they
/// keep back, and `advance`: what an order for the work pays, which its customer advances
/// toward the station when the maker is short. Work is not paid for with tomorrow's bed.
/// Where no such station stands there is nothing yet to weigh.
pub(crate) fn affords_station(view: &Deliberation, content: &Content, recipe: &RecipeDef, advance: u32) -> bool {
    station_here(view, recipe.station).is_none_or(|fee| u64::from(fee) * u64::from(recipe.minutes.div_ceil(60)) + cask_hire(view, content, recipe) <= u64::from(super::life::means(view, content).spare()) + u64::from(advance))
}
/// What a brewhouse would ask to let a cask for what a recipe lays down to stand, for
/// someone who carries no cask of their own: nothing for anything else.
pub(crate) fn cask_hire(view: &AgentView<'_>, content: &Content, recipe: &RecipeDef) -> u64 {
    if !recipe.needs_cask || recipe.brings_cask() || view.me.making.parts[Part::Cask.index()] > 0 { return 0; }
    u64::from(content.brewing.cask_hire) * u64::from(recipe.batch_days)
}

/// The nearest place the person knows that has a station anyone may use: here if here
/// has one for them, and otherwise a town the pack's rules give one.
pub(crate) fn station_town(view: &Deliberation, content: &Content, station: Station) -> Option<LocationId> {
    if station_here(view, station).is_some() { return Some(view.me.location); }
    view.known_locations(content).iter().map(|id| &content.locations[id.index()]).filter(|location| location.safe && content.public_station(location.id, station).is_some())
        .filter_map(|location| route(view, content, location.id).map(|(_, minutes)| (minutes, location.id))).min().map(|(_, location)| location)
}

/// What a shop asks for a thing of a kind, if any shop prices it: its price on a shelf, or
/// what a tavern asks for a dish.
fn shop_price(content: &Content, kind: ItemKindId) -> Option<u32> {
    let item = &content.items[kind.index()];
    if item.buy_price > 0 { return Some(u32::from(item.buy_price)); }
    content.dishes.iter().find(|dish| dish.item == kind).and_then(|dish| dish.price).map(u32::from).or_else(|| (item.sell_price > 0).then(|| u32::try_from(mul_div(i64::from(item.sell_price), i64::from(content.world_physics.fallback_retail_share), 1000)).expect("fallback retail price fits")))
}

/// What a thing of a kind is worth where a shop's price is the measure: the shop's price
/// for it, and for what no shop prices, what goes into one by the cheapest recipe that
/// makes it and a shop's margin over that. The margin is the one a maker gives away on
/// what shops do sell, so a maker who asks the whole worth of such a thing earns as much
/// over its makings as they forgo elsewhere.
pub(crate) fn shop_worth(content: &Content, kind: ItemKindId) -> u32 {
    if let Some(price) = shop_price(content, kind) { return price; }
    let makings = content.recipes.iter().filter(|recipe| recipe.makes == Made::Item(kind) && recipe.quantity > 0)
        .map(|recipe| a2_base::fixed::ceil_div(makings_cost(content, recipe), i64::from(recipe.quantity) * i64::from(recipe.servings.unwrap_or(1).max(1)))).min().unwrap_or(0);
    u32::try_from(mul_div(makings, 1000, i64::from(content.crafting.maker_discount.max(1)))).expect("a worth fits")
}

/// What a maker asks for a thing they made: under the shop by the pack's discount where
/// a shop sells its like, and the whole of its worth where none does.
pub(crate) fn asking_price(content: &Content, kind: ItemKindId, qty: u32) -> u32 {
    let worth = i64::from(shop_worth(content, kind)) * i64::from(qty);
    let asked = if shop_price(content, kind).is_some() { mul_div(worth, i64::from(content.crafting.maker_discount), 1000) } else { worth };
    u32::try_from(asked.max(1)).expect("a price fits")
}

/// A made piece the person holds that they neither wear nor wield: something to sell.
pub(crate) fn wares<'v>(view: &'v AgentView<'_>, content: &'v Content) -> impl Iterator<Item = InventoryEntry> + 'v {
    view.me.inventory.iter().filter(move |entry| entry.grade > 0 && entry.item.is_some()
        && !view.me.weapon.as_ref().is_some_and(|held|Some(held.item)==entry.item) && !entry.item.is_some_and(|item|view.me.armor.contains(item))
        && matches!(content.items[entry.kind.index()].kind, ItemKind::Weapon | ItemKind::Armor | ItemKind::Tool | ItemKind::Furnishing))
}

/// Whether a maker would make more of what a recipe makes: a maker does not pile up
/// what they have not sold or used. No more of one sort of thing than a stall holds,
/// counted by the piece, the serving or the part, and no second batch of what is
/// already standing.
fn worth_making(view:&AgentView<'_>,content:&Content,recipe:&RecipeDef)->bool {stock_room_refusal(view,content,recipe).is_none()}
fn stock_room_refusal(view:&AgentView<'_>,content:&Content,recipe:&RecipeDef)->Option<crate::instrumentation::Reason> {
    use crate::instrumentation::Reason as R;
    let stall=content.crafting.stock_pieces;
    match content.output(recipe) {
        Some(Output::Unique(kind))=>if wares(view,content).filter(|ware|content.items[ware.kind.index()].kind==content.items[kind.index()].kind).count()>=usize::from(stall) {return Some(R::StockLimit);},
        Some(Output::Graded(kind))=>{
            // A brewer holds stock: what one cask gives before laying down another of it.
            let room=if recipe.needs_cask&&recipe.batch_days>0 {u32::from(content.brewing.cask_cups)*u32::from(recipe.quantity)} else {u32::from(stall)};
            if view.me.larder.pantry.iter().filter(|held|held.kind==kind).map(|held|u32::from(held.qty)).sum::<u32>()>=room {return Some(R::StockLimit);}
            if view.me.making.batches.iter().any(|batch|batch.recipe==recipe.id) {return Some(R::BatchLimit);}
        }
        Some(Output::Part(part))=>if view.me.making.parts[part.index()]>=stall {return Some(R::StockLimit);},
        Some(Output::Tempering {..})|None=>return Some(R::NoNeed),
    }
    (recipe.batch_days>0&&view.me.making.batches.len()>=a2_model::reckon::MAX_BATCHES).then_some(R::BatchLimit)
}

/// The recipe most worth the person's hour, among those of their career's craft that
/// they may follow and hold everything for. With `here` only what a station where they
/// stand can make counts. What sells for most is made first: a recipe that is not past
/// them, then rare work, then the dearest, then the hardest, then the lowest id. Only with nothing they know to make does a maker try what nobody taught
/// them, and then only what they happen to hold everything for.
#[cfg(test)]
fn choose_recipe<'a>(view:&AgentView<'_>,content:&'a Content,here:bool)->Option<&'a RecipeDef> {choose_recipe_counted(&Deliberation::new(view,content),content,here,None)}
pub(crate) fn choose_recipe_in<'a>(view:&Deliberation,content:&'a Content,here:bool)->Option<&'a RecipeDef> {view.binding_option(choose_recipe_counted(view,content,here,view.diagnostics),crate::instrumentation::Reason::NoFeasibleRecipe)}

fn choose_recipe_counted<'a>(view: &Deliberation, content: &'a Content, here: bool,diagnostics:Option<&crate::instrumentation::DecisionTallies>) -> Option<&'a RecipeDef> {
    use crate::instrumentation::{Stage,Reason as R};
    let note=|stage,result|if let Some(counts)=diagnostics {counts.note(stage,None,result);};
    let Some(craft)=own_craft(view,content) else {note(Stage::MakingPractitioner,Err(R::MissingSkill));return None;};
    let Some(proficiency)=craft_proficiency(view,craft) else {note(Stage::MakingPractitioner,Err(R::MissingSkill));return None;};
    note(Stage::MakingPractitioner,Ok(()));
    let best = |able: &mut dyn Iterator<Item = &'a RecipeDef>| able
        .filter(|recipe| {let refusal=stock_room_refusal(view,content,recipe);note(Stage::MakingStockRoom,refusal.map_or(Ok(()),Err));refusal.is_none()})
        .filter(|recipe| {
            let refusal=if here&&station_here(view,recipe.station).is_none() {Some(R::StationUnavailable)}else if !affords_station(view,content,recipe,0) {Some(R::InsufficientCol)}else{None};
            note(Stage::MakingStationCandidate,refusal.map_or(Ok(()),Err));refusal.is_none()
        })
        .filter(|recipe| {let short=shortfall(view,content,recipe);let allowed=short.total()==0;note(Stage::MakingMaterials,if allowed {Ok(())}else{Err(if short.fuel.iter().any(|amount|*amount>0) {R::MissingFuel}else{R::MissingKeys})});allowed})
        .max_by_key(|recipe| {
            let within = i32::from(recipe.difficulty) <= i32::from(proficiency) + i32::from(content.crafting.grade_step);
            let worth = match recipe.makes { Made::Item(kind) => shop_worth(content, kind), Made::Part(_) | Made::Tempering { .. } => 0 };
            (within, recipe.tier >= ItemRarity::Rare, worth, recipe.difficulty, std::cmp::Reverse(recipe.id))
        });
    let mut followed=0u32;
    let selected=best(&mut craft_recipes(view,content).inspect(|_|followed+=1));
    let others=u32::try_from(content.runtime.taught_recipes_by_difficulty(craft).len()+content.runtime.trade_recipes_for_skill(craft).iter().filter(|id|!content.bespoke(&content.recipes[id.index()])).count()).expect("recipe count fits")-followed;
    let mut worked_out=(0,0);
    let selected=selected.or_else(||{let (able,past)=a2_model::craft::recipes_to_work_out(view,content);worked_out=(u32::try_from(able.len()).expect("recipe count fits"),past);best(&mut able.into_iter())});
    if let Some(counts)=diagnostics {
        counts.note_amount(Stage::MakingRecipe,None,Ok(()),followed);counts.note_amount(Stage::MakingRecipe,None,Err(R::UnknownRecipe),others);
        counts.note_amount(Stage::MakingExperiment,None,Ok(()),worked_out.0);counts.note_amount(Stage::MakingExperiment,None,Err(R::MissingSkill),worked_out.1);
    }
    selected
}

/// What a unit of a stock ordinarily costs: what the first town that deals in bulk
/// charges in an ordinary week. A pack without such a town prices a unit by the cheapest
/// thing a shop sells that feeds the stock, and at nothing if no shop sells one.
pub(crate) fn stock_price(content: &Content, stock: Stock) -> i64 {
    if let Some(market) = content.stock_markets.first() { return i64::from(market.prices[stock.index()]); }
    content.materials.iter().filter(|def| def.stock == stock && def.worth > 0 && content.items[def.item.index()].buy_price > 0)
        .map(|def| ceil_units(i64::from(content.items[def.item.index()].buy_price), i64::from(def.worth))).min().unwrap_or(0)
}
fn ceil_units(total: i64, each: i64) -> i64 { a2_base::fixed::ceil_div(total, each) }

/// What one of a key is worth: its price where it has one, and never less than what an
/// order for one offers, since no shop sells most keys.
pub(crate) fn key_worth(content: &Content, key: ItemKindId) -> i64 {
    let item = &content.items[key.index()];
    mul_div(i64::from(item.buy_price.max(item.sell_price)), i64::from(content.materials_rules.order_markup), 1000).max(i64::from(content.materials_rules.order_offer))
}

/// What a recipe's fuel and keys cost where they are bought.
pub fn recipe_cost(content: &Content, recipe: &RecipeDef) -> i64 {
    recipe.fuel.iter().map(|&(stock, amount)| stock_price(content, stock) * i64::from(amount)).sum::<i64>()
        + recipe.keys.iter().map(|&(key, qty)| i64::from(content.items[key.index()].buy_price) * i64::from(qty)).sum::<i64>()
}

/// Everything that goes into one making by a recipe, at what each thing is worth: its
/// fuel, its parts, its keys at what an order for one offers, and its ingredients at
/// what a shop asks for them or else its packed fallback retail markup.
pub(crate) fn makings_cost(content: &Content, recipe: &RecipeDef) -> i64 {
    let priced = |kind: ItemKindId| { let item = &content.items[kind.index()]; if item.buy_price > 0 { i64::from(item.buy_price) } else { mul_div(i64::from(item.sell_price), i64::from(content.world_physics.fallback_retail_share), 1000).min(i64::from(u32::MAX)) } };
    recipe.fuel.iter().map(|&(stock, amount)| stock_price(content, stock) * i64::from(amount)).sum::<i64>()
        + recipe.parts.iter().map(|&(part, qty)| part_worth(content, part) * i64::from(qty)).sum::<i64>()
        + recipe.keys.iter().map(|&(key, qty)| key_worth(content, key) * i64::from(qty)).sum::<i64>()
        + recipe.ingredients.iter().map(|&(need, qty)| i64::from(qty) * match need {
            IngredientNeed::Item(kind) if content.items[kind.index()].kind == ItemKind::Key => key_worth(content, kind),
            IngredientNeed::Item(kind) => priced(kind),
            IngredientNeed::AnyOf(group) => content.ingredients.iter().filter(|def| def.group == Some(group)).map(|def| priced(def.item)).filter(|price| *price > 0).min().unwrap_or(0),
        }).sum::<i64>()
}

/// A thing to go and get for a recipe the person is short for: the lowest kind that
/// feeds the first stock they lack, or the first key it names that they do not carry.
pub fn missing_material(view: &AgentView<'_>, content: &Content, recipe: &RecipeDef) -> Option<ItemKindId> {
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
    craft_recipes(view, content).map(|recipe| recipe.parts.iter().filter(|(asked, _)| *asked == part).map(|(_, qty)| u32::from(*qty)).sum::<u32>() + u32::from(part == Part::Cask && recipe.brings_cask())).max().unwrap_or(0)
}

/// Whether anything the pack's recipes of a craft make asks for a part.
fn craft_uses(content: &Content, craft: SkillId, part: Part) -> bool {
    content.recipes.iter().any(|recipe| recipe.craft == craft && (recipe.parts.iter().any(|(asked, _)| *asked == part) || (part == Part::Cask && recipe.brings_cask())))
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
    let follows = occupation_of(view, buyer.player).and_then(|career| content.careers[career.index()].slot);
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
    // A furnishing goes to someone known to hold a home to stand it in.
    if householder(view, content, buyer.player)
        && let Some(ware) = wares(view, content).filter(|ware| content.items[ware.kind.index()].kind == ItemKind::Furnishing).min_by_key(|ware| ware.item) {
        return one(Good::Item { item: ware.item? }, ware.kind, 1);
    }
    let craft = own_craft(view, content)?;
    if Some(craft) == content.runtime.skill(SkillName::Mixing)
        && let Some(held) = view.me.larder.pantry.iter().find(|held| content.remedy(held.kind).is_some() && held.qty > content.per_place(held.kind)) {
        return one(Good::Graded { kind: held.kind, grade: held.grade, qty: 1 }, held.kind, 1);
    }
    if Some(craft) == content.runtime.skill(SkillName::Mixing) || Some(craft) == content.runtime.skill(SkillName::Cooking) {
        let fare = |kind: ItemKind| view.me.larder.pantry.iter().filter(move |held| content.items[held.kind.index()].kind == kind);
        for kind in [ItemKind::Food, ItemKind::Drink] {
            let carried=fare(kind).map(|held| u32::from(held.qty)).sum::<u32>();
            if carried==0 || carried<u32::from(content.agent_scoring.maker_spare_stock) { continue; }
            // The plainest goes first; the best is kept for the maker's own table.
            if let Some(held) = fare(kind).min_by_key(|held| (held.grade, held.kind)) { return one(Good::Graded { kind: held.kind, grade: held.grade, qty: 1 }, held.kind, 1); }
        }
    }
    None
}

/// Whether someone is believed to hold a home: the town says so of whoever holds a named place.
fn householder(view: &AgentView<'_>, content: &Content, player: PlayerId) -> bool {
    fact_kind(content, FactName::DwellingHolder).is_some_and(|kind| view.beliefs.outlines_of_kind(kind).any(|held| u32::try_from(held.value).ok() == Some(player.0) && held.confidence.get() >= content.tuning.assumption_confidence))
}

/// What one of a part is worth: what the cheapest way of making one costs.
pub(crate) fn part_worth(content: &Content, part: Part) -> i64 {
    content.recipes.iter().filter(|recipe| recipe.makes == Made::Part(part) && recipe.quantity > 0)
        .map(|recipe| a2_base::fixed::ceil_div(recipe_cost(content, recipe), i64::from(recipe.quantity))).min().unwrap_or(0)
}

/// Whether the person holds anything a maker sells: a piece, which for a furnishing
/// counts only while somebody here is known to hold a home to stand it in, parts to
/// spare, and for whoever cooks or mixes, servings or draughts beyond their own.
pub(crate) fn has_wares(view: &AgentView<'_>, content: &Content) -> bool {
    let Some(craft) = own_craft(view, content) else { return false; };
    let housed = || view.here.players.iter().any(|seen| seen.player != view.me.id && householder(view, content, seen.player));
    if wares(view, content).any(|ware| content.items[ware.kind.index()].kind != ItemKind::Furnishing || housed()) { return true; }
    if Part::ALL.iter().any(|&part| u32::from(view.me.making.parts[part.index()]) > parts_needed(view, content, part)) { return true; }
    let mixes = Some(craft) == content.runtime.skill(SkillName::Mixing);
    if mixes && view.me.larder.pantry.iter().any(|held| content.remedy(held.kind).is_some() && held.qty > content.per_place(held.kind)) { return true; }
    (mixes || Some(craft) == content.runtime.skill(SkillName::Cooking)) && [ItemKind::Food, ItemKind::Drink].into_iter()
        .any(|kind| {let carried=view.me.larder.pantry.iter().filter(|held| content.items[held.kind.index()].kind == kind).map(|held| u32::from(held.qty)).sum::<u32>();carried>0&&carried>=u32::from(content.agent_scoring.maker_spare_stock)})
}

/// Something a recipe is short of that a shop might sell, and how much of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Lack { Fuel(Stock, u32), Ingredient(IngredientNeed, u32) }

/// The first thing a recipe is short of that could be bought: fuel by stock, then an
/// ingredient by line. A line is counted against everything that would do for it, so one
/// thing wanted by two lines may be found short only when the dish is tried.
fn first_lack(view: &AgentView<'_>, content: &Content, recipe: &RecipeDef) -> Option<Lack> {
    // Where towns deal in bulk by the unit it is bought there, in passing, and never by the piece off a shelf.
    if let Some((stock, short)) = shortfall(view, content, recipe).stock() { return content.stock_markets.is_empty().then_some(Lack::Fuel(stock, short)); }
    recipe.ingredients.iter().find_map(|&(need, qty)| {
        if matches!(need, IngredientNeed::Item(kind) if content.items[kind.index()].kind == ItemKind::Key) { return None; }
        let fits = |kind: ItemKindId| match need { IngredientNeed::Item(asked) => kind == asked, IngredientNeed::AnyOf(group) => content.food_group(kind) == Some(group) && content.sound_in(recipe.id, kind) } && (!content.made_to_swallow(recipe.id) || !super::life::larder::knows_harm(view, content, kind));
        let held = view.me.larder.pantry.iter().filter(|held| fits(held.kind)).map(|held| u32::from(held.qty)).sum::<u32>()
            + view.me.inventory.iter().filter(|entry| entry.item.is_none() && fits(entry.kind)).map(|entry| u32::from(entry.qty)).sum::<u32>();
        (held < u32::from(qty)).then(|| Lack::Ingredient(need, u32::from(qty) - held))
    })
}

/// What a maker would buy for the next thing worth making, where, and how many. Of the
/// recipes they follow that lack nothing a shop does not sell, the one nearest to hand
/// whose first lack some shop here or known by its price sells: that thing, from the
/// cheapest such shop and then the nearest, as many as it takes and they can pay for out
/// of what their purse has to spare beyond the days of bed and board they keep back: a
/// maker who spends their keep on makings has nothing to eat or sleep on when the work
/// does not sell. Parts and keys are not bought at a shop.
pub(crate) fn supply_run(view: &Deliberation, content: &Content) -> Option<(LocationId, ItemKindId, u16)> {
    let funds = super::life::means(view, content).spare();
    let prices = fact_kind(content, FactName::VendorPrice);
    let source = |lack: Lack| {
        // What would fill the lack, and how many units of it one piece is.
        let fills = |kind: ItemKindId| -> Option<u32> {
            match lack {
                Lack::Fuel(stock, _) => content.material(kind).filter(|def| def.stock == stock && def.worth > 0).map(|def| u32::from(def.worth)),
                Lack::Ingredient(IngredientNeed::Item(asked), _) => (kind == asked).then_some(1),
                Lack::Ingredient(IngredientNeed::AnyOf(group), _) => (content.ingredients.iter().any(|def| def.item == kind && def.group == Some(group))).then_some(1),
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
        let known = prices.into_iter().flat_map(|kind| view.beliefs.outlines_of_kind(kind)).filter(|held| held.confidence.get() >= content.tuning.assumption_confidence).filter_map(|held| {
            let location = LocationId(u16::try_from(held.fact.a).ok()?);
            if location == view.me.location { return None; }
            candidate(location, ItemKindId(u16::try_from(held.fact.b).ok()?), u32::try_from(held.value).ok()?)
        });
        here.chain(known).min().map(|(_, _, location, kind, qty)| (location, kind, qty))
    };
    // Whether a station can be come by, asked once for each kind of station.
    let stations = std::cell::RefCell::new(Vec::<(Station, bool)>::new());
    let mut wanted: Vec<_> = craft_recipes(view, content).filter(|recipe| worth_making(view, content, recipe))
        .filter(|recipe| {
            if let Some((_, found)) = stations.borrow().iter().find(|(station, _)| *station == recipe.station) { return *found; }
            let found = station_town(view, content, recipe.station).is_some();
            stations.borrow_mut().push((recipe.station, found));
            found
        })
        .filter_map(|recipe| {
            let parts = Part::ALL.iter().any(|&part| u32::from(view.me.making.parts[part.index()]) < recipe.parts.iter().filter(|(asked, _)| *asked == part).map(|(_, qty)| u32::from(*qty)).sum::<u32>() + u32::from(part == Part::Cask && recipe.brings_cask()));
            let keys = recipe.keys.iter().any(|&(key, qty)| carried(view, key) < u32::from(qty));
            if parts || keys { return None; }
            let lack = first_lack(view, content, recipe)?;
            Some(((shortfall(view, content, recipe).total(), recipe.id), lack))
        }).collect();
    wanted.sort_by_key(|(order, _)| *order);
    wanted.into_iter().find_map(|(_, lack)| source(lack))
}

/// The piece a maker would lay fuel in for: of the recipes they follow for their
/// career's craft that are worth making and lack nothing but fuel, the one nearest to hand.
pub(crate) fn fuel_wanted<'a>(view: &AgentView<'_>, content: &'a Content) -> Option<&'a RecipeDef> {
    craft_recipes(view, content).filter(|recipe| fuel_short(view, recipe) != [0; 5] && worth_making(view, content, recipe))
        .filter_map(|recipe| { let short = shortfall(view, content, recipe); (short.other == 0 && short.total() > 0).then_some((short.total(), recipe)) })
        .min_by_key(|(short, recipe)| (*short, recipe.id)).map(|(_, recipe)| recipe)
}

/// The keys a maker's craft would have them hold: for each key a recipe they follow for
/// their career's craft names, among those worth making, the most any one of them asks.
/// A key that goes into a dish as its main ingredient is one of them.
pub(crate) fn craft_keys(view: &AgentView<'_>, content: &Content) -> Vec<(ItemKindId, u16)> {
    let mut keys = Vec::<(ItemKindId, u16)>::new();
    for recipe in craft_recipes(view, content).filter(|recipe| worth_making(view, content, recipe)) {
        let cooked = recipe.ingredients.iter().filter_map(|&(need, qty)| match need { IngredientNeed::Item(kind) if content.items[kind.index()].kind == ItemKind::Key => Some((kind, qty)), _ => None });
        for (key, qty) in recipe.keys.iter().copied().chain(cooked) {
            match keys.iter_mut().find(|(known, _)| *known == key) { Some((_, most)) => *most = (*most).max(qty), None => keys.push((key, qty)) }
        }
    }
    keys.sort();
    keys
}

/// The things a maker would go out for, most wanted first: what feeds the stock the next
/// piece worth making is short of, and then each key their craft asks for that they do
/// not hold.
pub(crate) fn wanted_materials(view: &crate::agent::Deliberation, content: &Content) -> Vec<ItemKindId> {
    view.fuel_wanted().and_then(|recipe| missing_material(view, content, recipe)).into_iter()
        .chain(view.craft_keys().iter().filter(|(key, qty)| carried(view, *key) < u32::from(*qty)).map(|(key, _)| *key)).collect()
}

/// Whether a carried kind is what the person's craft is made from: bulk that feeds a
/// stock, a key, or an ingredient that some recipe they follow for their career's craft
/// asks for.
pub(crate) fn craft_keeps(view: &AgentView<'_>, content: &Content, kind: ItemKindId) -> bool {
    let stock = content.material(kind).map(|def| def.stock);
    let group = content.food_group(kind);
    craft_recipes(view, content).any(|recipe| recipe.keys.iter().any(|(key, _)| *key == kind) || stock.is_some_and(|stock| recipe.fuel.iter().any(|(asked, _)| *asked == stock))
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
        content.items.push(ItemKindDef { id: HIDE, name: "hide".into(), kind: ItemKind::Material, rarity: ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 20, sell_price: 5, weapon_type: None, armor_slot: None });
        for (id, name, attack, price) in [(PLAIN, "plain blade", 20, 100), (GOOD, "good blade", 30, 900)] {
            content.items.push(ItemKindDef { id, name: name.into(), kind: ItemKind::Weapon, rarity: ItemRarity::Common, attack, defense: 0, per_plus: 4, max_plus: 6, durability: 100, heal: 0, buy_price: price, sell_price: price / 4, weapon_type: None, armor_slot: None });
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
        PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,group:None, asked_turnback:false,nerve_band:0, hurt: Default::default(), player: PlayerId(player), level: 3, weapon: Some(EquipmentStatus { item: ItemId(90 + player), kind, plus: 0, durability: 100, grade: 0 }), party: None, raid: None, missing_parts: Vec::new() }
    }

    #[test]
    fn packed_retail_fallback_changes_shop_and_recipe_valuations() {
        let (mut content, _, id) = smithy();
        content.items[GOOD.index()].buy_price=0;content.items[GOOD.index()].sell_price=25;
        content.recipes[id.index()].fuel.clear();
        content.recipes[id.index()].ingredients=vec![(IngredientNeed::Item(GOOD),1)];
        assert_eq!(shop_worth(&content,GOOD),50);
        assert_eq!(makings_cost(&content,&content.recipes[id.index()]),50);
        content.world_physics.fallback_retail_share=1500;
        assert_eq!(shop_worth(&content,GOOD),37);
        assert_eq!(makings_cost(&content,&content.recipes[id.index()]),37);
        content.world_physics.fallback_retail_share=2000;
        content.items[GOOD.index()].sell_price=40_000;
        assert_eq!(shop_worth(&content,GOOD),80_000);
        assert_eq!(makings_cost(&content,&content.recipes[id.index()]),80_000);
        content.items[GOOD.index()].sell_price=3_000_000_000;
        assert_eq!(makings_cost(&content,&content.recipes[id.index()]),i64::from(u32::MAX));
    }

    #[test]
    fn packed_maker_stock_changes_serving_offers_and_empty_stock_stays_empty() {
        let (mut content, mut actor, _) = smithy();
        content.skills[1].name="cooking".into();content.items[GOOD.index()].kind=ItemKind::Food;
        actor.me.larder.pantry=vec![Graded {kind:GOOD,grade:2,qty:1}];
        let held=subjective(&actor,&mut content);
        assert!(!has_wares(&held,&content));assert!(offer_for(&held,&content,&armed(4,PLAIN)).is_none());
        content.agent_scoring.maker_spare_stock=1;
        let held=subjective(&actor,&mut content);
        assert!(has_wares(&held,&content));assert!(offer_for(&held,&content,&armed(4,PLAIN)).is_some());
        content.agent_scoring.maker_spare_stock=0;actor.me.larder.pantry.clear();
        let held=subjective(&actor,&mut content);
        assert!(!has_wares(&held,&content));assert!(offer_for(&held,&content,&armed(4,PLAIN)).is_none());
    }

    fn scan_recipe_ids(view:&AgentView<'_>,content:&Content)->Vec<RecipeId> {
        let craft=view.mind.career.and_then(|career|content.careers[career.index()].slot);
        let proficiency=craft.and_then(|craft|craft_proficiency(view,craft));
        content.recipes.iter().filter(|recipe|proficiency.is_some()&&Some(recipe.craft)==craft&&!content.bespoke(recipe))
            .filter(|recipe|view.me.making.recipes.binary_search(&recipe.id).is_ok()||content.trade_recipe(recipe)).map(|recipe|recipe.id).collect()
    }

    #[test]
    fn skill_group_material_reductions_match_the_raw_recipe_scan() {
        let (mut content,mut actor,blade)=smithy();
        content.recipes[blade.index()].fuel=vec![(Stock::Hide,2),(Stock::Hide,3)];
        content.recipes[blade.index()].parts=vec![(Part::Grip,2),(Part::Grip,3),(Part::Cask,2)];content.recipes[blade.index()].needs_cask=true;
        let key=ItemKindId(u16::try_from(content.items.len()).unwrap());
        content.items.push(ItemKindDef {id:key,name:"craft key".into(),kind:ItemKind::Key,rarity:ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:20,sell_price:5,weapon_type:None,armor_slot:None});
        content.keys.push(KeyDef {item:key,from:Origin::Shop(None),harvest:None,chance:Permille::ONE});
        content.recipes[blade.index()].keys=vec![(key,2),(key,3)];content.recipes[blade.index()].ingredients=vec![(IngredientNeed::Item(key),4)];
        let other=recipe(&mut content,Made::Part(Part::Grip),0);content.recipes[other.index()].parts=vec![(Part::Grip,4)];content.recipes[other.index()].keys=vec![(key,1)];
        recipe(&mut content,Made::Part(Part::Fittings),3);
        actor.me.making.parts[Part::Grip.index()]=10;
        for stock_pieces in [0,1,3] {
            content.crafting.stock_pieces=stock_pieces;
            for knows in [false,true] {
                actor.me.making.recipes=if knows {vec![blade,other]}else {Vec::new()};
                let held=subjective(&actor,&mut content);let ids=scan_recipe_ids(&held,&content);
                for &part in Part::ALL {
                    let expected=ids.iter().map(|id|{let recipe=&content.recipes[id.index()];recipe.parts.iter().filter(|(asked,_)|*asked==part).map(|(_,qty)|u32::from(*qty)).sum::<u32>()+u32::from(part==Part::Cask&&recipe.needs_cask)}).max().unwrap_or(0);
                    assert_eq!(parts_needed(&held,&content,part),expected);
                }
                let mut keys:Vec<(ItemKindId,u16)>=Vec::new();
                for id in &ids {
                    let recipe=&content.recipes[id.index()];if !worth_making(&held,&content,recipe) {continue;}
                    let cooked=recipe.ingredients.iter().filter_map(|&(need,qty)|match need {IngredientNeed::Item(kind) if content.items[kind.index()].kind==ItemKind::Key=>Some((kind,qty)),_=>None});
                    for (key,qty) in recipe.keys.iter().copied().chain(cooked) {match keys.iter_mut().find(|(known,_)|*known==key) {Some((_,most))=>*most=(*most).max(qty),None=>keys.push((key,qty))}}
                }
                keys.sort();assert_eq!(craft_keys(&held,&content),keys);
                let fuel=ids.iter().map(|id|&content.recipes[id.index()]).filter(|recipe|worth_making(&held,&content,recipe)).filter_map(|recipe|{let short=shortfall(&held,&content,recipe);(short.other==0&&short.total()>0).then_some((short.total(),recipe.id))}).min().map(|(_,id)|id);
                assert_eq!(fuel_wanted(&held,&content).map(|recipe|recipe.id),fuel);
                let expected_materials=fuel.and_then(|id|missing_material(&held,&content,&content.recipes[id.index()])).into_iter().chain(keys.into_iter().filter(|(key,qty)|carried(&held,*key)<u32::from(*qty)).map(|(key,_)|key)).collect::<Vec<_>>();
                assert_eq!(wanted_materials(&crate::agent::Deliberation::new(&held,&content),&content),expected_materials);
            }
        }
    }

    #[test]
    fn skill_group_counted_choices_preserve_candidates_and_all_diagnostic_counts() {
        use crate::instrumentation::{DecisionTallies,Tallies};
        let (content,actor,blade)=smithy();
        for case in 0..13 {
            let mut content=content.clone();let mut actor=actor.clone();actor.me.making.stocks[Stock::Hide.index()]=2;
            let foreign=recipe(&mut content,Made::Part(Part::Fittings),0);content.recipes[foreign.index()].craft=SkillId(2);
            if case==7||case==12 {
                let book=ItemKindId(u16::try_from(content.items.len()).unwrap());
                content.items.push(ItemKindDef {id:book,name:"unknown-work book".into(),kind:ItemKind::Book,rarity:ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:10,sell_price:1,weapon_type:None,armor_slot:None});
                content.books.push(BookDef {item:book,craft:Some(SkillId(1)),teaches:vec![blade],facts:Vec::new(),min_proficiency:0,from:Origin::Shop(None),copies:None,price:Some(10)});
            }
            match case {
                1=>actor.me.skills.retain(|skill|skill.skill!=SkillId(1)),
                2=>actor.here.life.stations.clear(),
                3=>{actor.here.life.stations[0].fee=1000;actor.me.col=0;},
                4=>actor.me.making.stocks[Stock::Hide.index()]=0,
                5=>actor.me.inventory=vec![made(7,GOOD),made(8,GOOD)],
                6=>content.crafting.stock_pieces=0,
                7=>{content.crafting.work_out_margin=100;content.recipes[blade.index()].difficulty=300;actor.me.skills[1].proficiency=Permille::new(399);},
                8=>{content.crafting.grade_step=0;content.recipes[blade.index()].difficulty=301;},
                9=>actor.mind.career=None,
                10=>{let tie=recipe(&mut content,Made::Item(GOOD),2);actor.me.making.recipes=vec![blade,tie];},
                11=>content.recipes[blade.index()].keys=vec![(HIDE,1)],
                12=>{content.crafting.work_out_margin=100;content.recipes[blade.index()].difficulty=300;actor.me.skills[1].proficiency=Permille::new(400);},
                _=>{},
            }
            let held=subjective(&actor,&mut content);
            for here in [false,true] {
                let mut actual=DecisionTallies::default();let mut reference=DecisionTallies::default();
                let chosen=choose_recipe_counted(&Deliberation::new(&held,&content),&content,here,Some(&actual)).map(|recipe|recipe.id);
                let scanned=scan_choose_recipe_counted(&held,&content,here,Some(&reference)).map(|recipe|recipe.id);
                assert_eq!(chosen,scanned,"choice case {case}, here {here}");
                let mut a=Tallies::new(0);a.merge(&mut actual);let mut b=Tallies::new(0);b.merge(&mut reference);
                assert_eq!(a,b,"diagnostics case {case}, here {here}");
            }
        }
    }

fn scan_choose_recipe_counted<'a>(view: &AgentView<'_>, content: &'a Content, here: bool,diagnostics:Option<&crate::instrumentation::DecisionTallies>) -> Option<&'a RecipeDef> {
    use crate::instrumentation::{Stage,Reason as R};
    let note=|stage,result|if let Some(counts)=diagnostics {counts.note(stage,None,result);};
    let Some(craft)=own_craft(view,content) else {note(Stage::MakingPractitioner,Err(R::MissingSkill));return None;};
    let Some(proficiency)=craft_proficiency(view,craft) else {note(Stage::MakingPractitioner,Err(R::MissingSkill));return None;};
    note(Stage::MakingPractitioner,Ok(()));
    let knowledge:[std::cell::Cell<u32>;4]=[const {std::cell::Cell::new(0)};4];
    let best = |untaught: bool| content.recipes.iter().filter(|recipe|Some(recipe.craft)==Some(craft)&&!content.bespoke(recipe))
        .filter(|recipe| {
            let follows=view.me.making.recipes.binary_search(&recipe.id).is_ok()||content.trade_recipe(recipe);
            if untaught&&follows {return false;}
            let allowed=if untaught {i32::from(proficiency)>=i32::from(recipe.difficulty)+i32::from(content.crafting.work_out_margin)}else{follows};
            if diagnostics.is_some() {let cell=&knowledge[usize::from(untaught)*2+usize::from(!allowed)];cell.set(cell.get().checked_add(1).expect("recipe knowledge count overflow"));}allowed
        })
        .filter(|recipe| {let refusal=stock_room_refusal(view,content,recipe);note(Stage::MakingStockRoom,refusal.map_or(Ok(()),Err));refusal.is_none()})
        .filter(|recipe| {
            let refusal=if here&&station_here(view,recipe.station).is_none() {Some(R::StationUnavailable)}else if !affords_station(&Deliberation::new(view,content),content,recipe,0) {Some(R::InsufficientCol)}else{None};
            note(Stage::MakingStationCandidate,refusal.map_or(Ok(()),Err));refusal.is_none()
        })
        .filter(|recipe| {let short=shortfall(view,content,recipe);let allowed=short.total()==0;note(Stage::MakingMaterials,if allowed {Ok(())}else{Err(if short.fuel.iter().any(|amount|*amount>0) {R::MissingFuel}else{R::MissingKeys})});allowed})
        .max_by_key(|recipe| {
            let within = i32::from(recipe.difficulty) <= i32::from(proficiency) + i32::from(content.crafting.grade_step);
            let worth = match recipe.makes { Made::Item(kind) => shop_worth(content, kind), Made::Part(_) | Made::Tempering { .. } => 0 };
            (within, recipe.tier >= ItemRarity::Rare, worth, recipe.difficulty, std::cmp::Reverse(recipe.id))
        });
    let selected=best(false).or_else(||best(true));
    if let Some(counts)=diagnostics {
        counts.note_amount(Stage::MakingRecipe,None,Ok(()),knowledge[0].get());counts.note_amount(Stage::MakingRecipe,None,Err(R::UnknownRecipe),knowledge[1].get());
        counts.note_amount(Stage::MakingExperiment,None,Ok(()),knowledge[2].get());counts.note_amount(Stage::MakingExperiment,None,Err(R::MissingSkill),knowledge[3].get());
    }
    selected
}


    #[test]
    fn career_recipes_and_stock_needs_require_the_craft_to_be_slotted() {
        let (mut content,mut actor,blade)=smithy();
        assert_eq!(craft_recipes(&subjective(&actor,&mut content),&content).map(|recipe|recipe.id).collect::<Vec<_>>(),[blade]);
        assert_eq!(a2_model::craft::craft_stocks(&subjective(&actor,&mut content),&content)[Stock::Hide.index()],4);
        actor.me.skills.retain(|skill|skill.skill!=SkillId(1));
        for career in [Some(CareerId(1)),Some(CareerId(0)),None] {
            actor.mind.career=career;
            let view=subjective(&actor,&mut content);assert_eq!((craft_recipes(&view,&content).count(),a2_model::craft::recipes_to_work_out(&view,&content)),(0,(Vec::new(),0)));
            assert_eq!(a2_model::craft::craft_stocks(&subjective(&actor,&mut content),&content),[0;5]);
        }
    }

    #[test]
    fn a_maker_makes_what_they_hold_everything_for_until_the_stall_is_full() {
        let (mut content, mut actor, blade) = smithy();
        assert_eq!(choose_recipe(&subjective(&actor, &mut content), &content, true).map(|recipe| recipe.id), None, "nothing to make it from");
        actor.me.making.stocks[Stock::Hide.index()] = 1;
        assert_eq!(choose_recipe(&subjective(&actor, &mut content), &content, true).map(|recipe| recipe.id), None, "one hide is not two");
        actor.me.making.stocks[Stock::Hide.index()] = 2;
        assert_eq!(choose_recipe(&subjective(&actor, &mut content), &content, true).map(|recipe| recipe.id), Some(blade), "bulk is counted by the unit held");
        actor.here.life.stations.clear();
        assert_eq!((choose_recipe(&subjective(&actor, &mut content), &content, true).map(|recipe| recipe.id), choose_recipe(&subjective(&actor, &mut content), &content, false).map(|recipe| recipe.id)), (None, Some(blade)), "no forge here, but one to go to");
        actor.me.inventory.extend([made(7, GOOD), made(8, GOOD)]);
        assert_eq!(choose_recipe(&subjective(&actor, &mut content), &content, false).map(|recipe| recipe.id), None, "two unsold blades are a full stall");
        // Someone of another calling makes nothing for a stall.
        actor.me.inventory.clear();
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
    fn a_furnishing_is_offered_to_someone_known_to_hold_a_home_and_a_thing_no_shop_prices_goes_for_its_makings() {
        let (mut content, mut actor, _) = smithy();
        // A lamp no shop sells, made from four of hide: a town charges twenty for a unit of it.
        let lamp = ItemKindId(3);
        content.items.push(ItemKindDef { id: lamp, name: "lamp".into(), kind: ItemKind::Furnishing, rarity: ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 0, sell_price: 0, weapon_type: None, armor_slot: None });
        recipe(&mut content, Made::Item(lamp), 4);
        content.stock_markets.push(StockMarketDef { location: LocationId(0), prices: [20; 5] });
        content.facts.push(FactKindDef { id: FactKindId(u16::try_from(content.facts.len()).unwrap()), name: "dwelling-holder".into(), args: vec![], value: FactType::Player, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 16, price: 0, lie_allowed: false, truth: None, track: false });
        let holder = content.facts.last().unwrap().id;
        assert_eq!((shop_worth(&content, lamp), asking_price(&content, lamp, 1)), (100, 100), "eighty of makings and a shop's margin over them, and nothing to undercut");
        assert_eq!((shop_worth(&content, GOOD), asking_price(&content, GOOD, 1)), (900, 720), "what a shop sells is priced by the shop");
        actor.me.inventory.push(made(7, lamp));
        actor.here.players.push(armed(4, PLAIN));
        let seen = subjective(&actor, &mut content);
        assert!(!has_wares(&seen, &content) && offer_for(&seen, &content, &armed(4, PLAIN)).is_none(), "nobody here is known to have a home to stand it in");
        let mut held = crate::agent::fixtures::zone_belief(0, 4);
        held.fact.kind = holder;
        actor.beliefs.push(held);
        let seen = subjective(&actor, &mut content);
        assert!(has_wares(&seen, &content));
        assert_eq!(offer_for(&seen, &content, &armed(4, PLAIN)), Some((Bundle { goods: vec![Good::Item { item: ItemId(7) }] }, 100)));
        assert_eq!(offer_for(&seen, &content, &armed(5, PLAIN)), None, "the one beside them holds no home");
    }

    #[test]
    fn a_maker_lays_in_no_makings_with_the_bed_and_board_they_keep_back() {
        let (mut content, mut actor, _) = smithy();
        // Two nights at a bunk of 15 are kept back; what is beyond them is the maker's to spend.
        content.locations[0].inn_price = 15;
        content.leisure.day.keep_days = 2;
        actor.here.vendors.push(VendorStatus { vendor: VendorId(0), stock: vec![VendorStock { kind: HIDE, buy_price: 20, sell_price: 5 }], buyback: vec![], services: vec![] });
        actor.me.col = 70;
        let seen = subjective(&actor, &mut content);
        assert_eq!(supply_run(&Deliberation::new(&seen, &content), &content), Some((actor.me.location, HIDE, 2)), "forty to spare buys both");
        actor.me.col = 50;
        let seen = subjective(&actor, &mut content);
        assert_eq!(supply_run(&Deliberation::new(&seen, &content), &content), Some((actor.me.location, HIDE, 1)), "twenty to spare buys one");
        actor.me.col = 45;
        let seen = subjective(&actor, &mut content);
        assert_eq!(supply_run(&Deliberation::new(&seen, &content), &content), None, "the purse holds a hide's price, but only by spending the nights kept back");
    }

    #[test]
    fn a_drink_laid_down_to_stand_asks_its_brewer_for_no_cask_and_its_stock_is_a_cask() {
        let (mut content, mut actor, blade) = smithy();
        content.brewing.cask_cups = 12;
        content.brewing.cask_hire = 2;
        content.recipes[blade.index()].fuel.clear();
        content.recipes[blade.index()].needs_cask = true;
        content.recipes[blade.index()].batch_days = 4;
        let seen = subjective(&actor, &mut content);
        assert_eq!(shortfall(&seen, &content, &content.recipes[blade.index()]).total(), 0, "what stands can stand in a cellar's cask");
        assert_eq!(cask_hire(&seen, &content, &content.recipes[blade.index()]), 8, "a let cask for the four days it stands");
        actor.me.making.parts[Part::Cask.index()] = 1;
        let seen = subjective(&actor, &mut content);
        assert_eq!(cask_hire(&seen, &content, &content.recipes[blade.index()]), 0, "one carried is used first");
        actor.me.making.parts[Part::Cask.index()] = 0;
        content.recipes[blade.index()].batch_days = 0;
        let seen = subjective(&actor, &mut content);
        assert_eq!(shortfall(&seen, &content, &content.recipes[blade.index()]).total(), 1, "what is made at once needs a cask brought to it");
        // A brewer holds what one cask gives before laying down another of it; anyone else no more than a stall holds.
        let ale = ItemKindId(u16::try_from(content.items.len()).unwrap());
        content.items.push(ItemKindDef { id: ale, name: "ale".into(), kind: ItemKind::Drink, rarity: ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 12, sell_price: 3, weapon_type: None, armor_slot: None });
        content.recipes[blade.index()].batch_days = 4;
        content.recipes[blade.index()].makes = Made::Item(ale);
        actor.me.larder.pantry = vec![Graded { kind: ale, grade: 3, qty: 5 }];
        let seen = subjective(&actor, &mut content);
        assert_eq!(stock_room_refusal(&seen, &content, &content.recipes[blade.index()]), None, "five cups is less than a cask, though more than a stall holds");
        actor.me.larder.pantry = vec![Graded { kind: ale, grade: 3, qty: 12 }];
        let seen = subjective(&actor, &mut content);
        assert_eq!(stock_room_refusal(&seen, &content, &content.recipes[blade.index()]), Some(crate::instrumentation::Reason::StockLimit));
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
    #[test]
    fn making_diagnostics_explain_fuel_station_cash_and_unsold_stock_without_changing_recipe_choice() {
        use crate::instrumentation::{DecisionTallies,Tallies,Stage,Reason as R};
        let (mut content,mut actor,blade)=smithy();
        let cases=[(0,0,0,Some(R::MissingFuel)),(2,0,0,Some(R::StationUnavailable)),(2,500,0,Some(R::InsufficientCol)),(2,0,2,Some(R::StockLimit)),(2,0,0,None)];
        for (fuel,fee,wares,expected) in cases {
            actor.me.making.stocks[0]=fuel;actor.me.inventory=(0..wares).map(|item|made(item,GOOD)).collect();
            actor.here.life.stations=if expected==Some(R::StationUnavailable) {Vec::new()}else{vec![StationQuote {station:Station::Forge,fee,shift:0}]};
            let view=subjective(&actor,&mut content);let mut local=DecisionTallies::default();
            let selected=choose_recipe_in(&Deliberation::counted(&view,&content,Some(&local)),&content,true).map(|recipe|recipe.id);
            assert_eq!(selected,choose_recipe(&view,&content,true).map(|recipe|recipe.id));
            let mut tallies=Tallies::new(0);tallies.merge(&mut local);
            if let Some(reason)=expected {let stage=match reason {R::MissingFuel=>Stage::MakingMaterials,R::StockLimit=>Stage::MakingStockRoom,_=>Stage::MakingStationCandidate};assert_eq!(tallies.count(stage).refused(reason),1,"{reason:?}");assert_ne!(selected,Some(blade));}
            else {assert_eq!(selected,Some(blade));assert!(tallies.count(Stage::MakingMaterials).passed>0);}
        }
    }

    #[test]
    fn a_line_nobody_could_fill_is_told_without_sharing_out_and_never_wrongly() {
        use a2_content::{FoodGroup, IngredientDef, IngredientNeed, Origin};
        use a2_protocol::Graded;
        let (mut content, mut actor, dish) = smithy();
        content.recipes[dish.index()].fuel.clear();
        let kinds: Vec<_> = ["leek", "nettle", "salt"].into_iter().map(|name| {
            let id = ItemKindId(u16::try_from(content.items.len()).unwrap());
            let mut def = content.items[0].clone(); def.id = id; def.name = name.into(); def.kind = ItemKind::Ingredient;
            content.items.push(def);
            content.ingredients.push(IngredientDef { item: id, group: (name != "salt").then_some(FoodGroup::Greens), from: Origin::Shop(None) });
            id
        }).collect();
        content.recipes[dish.index()].ingredients = vec![(IngredientNeed::Item(kinds[0]), 1), (IngredientNeed::AnyOf(FoodGroup::Greens), 2), (IngredientNeed::Item(kinds[2]), 1)];
        let (mut told, mut left) = (0, 0);
        for case in 0u16..4 * 3 * 3 * 2 {
            let (leeks, nettles, salt, carried_leeks) = (case % 4, case / 4 % 3, case / 12 % 3, case / 36);
            actor.me.larder.pantry = [(kinds[0], leeks), (kinds[1], nettles), (kinds[2], salt)].into_iter().filter(|(_, qty)| *qty > 0).map(|(kind, qty)| Graded { kind, grade: 1, qty }).collect();
            actor.me.inventory.retain(|entry| entry.kind != kinds[0]);
            if carried_leeks > 0 { actor.me.inventory.push(a2_protocol::InventoryEntry { item: None, kind: kinds[0], qty: carried_leeks, plus: 0, durability: 0, grade: 0 }); }
            let seen = subjective(&actor, &mut content);
            let recipe = &content.recipes[dish.index()];
            let wanting = a2_model::reckon::ingredients_from(&content, &seen.me.larder.pantry, &|kind| u16::try_from(carried(&seen, kind)).unwrap(), recipe).is_err();
            let plain = wants_an_ingredient(&seen, &content, recipe);
            assert!(wanting || !plain, "case {case} can be made");
            assert_eq!(shortfall(&seen, &content, recipe).other, u32::from(wanting), "case {case}");
            told += u32::from(plain); left += u32::from(wanting && !plain);
        }
        assert!(told > 0 && left > 0, "some lines are plainly empty ({told}) and some only once shared out ({left})");
    }
}
