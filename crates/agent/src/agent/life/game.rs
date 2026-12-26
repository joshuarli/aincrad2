//! What game would have a person do now: where to stalk, when the bag is full, what to
//! smoke of the take, and what to sell of meat, cured game and hide. All of it is read from
//! what the person sees, holds and believes: authored game, the head of the place they
//! stand in, their own tools and skill.

use a2_base::fixed::mul_div;
use a2_base::ids::*;
use a2_base::Stock;
use a2_content::runtime::{CareerName, SkillName, VerbName};
use a2_content::{Content, FoodGroup, GameDef, IngredientNeed, LocationKind, Origin, ToolKind};
use a2_content::stats::Stat;
use a2_model::reckon::{game_about, graded_worth, stalk_contest, stalk_find, wants_a_game_tool};
use a2_protocol::{Act, Action};
use super::{hours, means, outweighs, Candidate, Hours};
use crate::agent::{knows_location, leads_company, group_follower, risk, route, Deliberation};

fn skill(view: &Deliberation, content: &Content, name: SkillName) -> Option<i32> {
    let id = content.runtime.skill(name)?;
    view.me.skills.iter().find(|held| held.skill == id).map(|held| i32::from(held.proficiency.get()))
}
/// Stalking reach as the person has it: nothing, without the skill in a slot.
fn reach(view: &Deliberation, content: &Content) -> u16 {
    let raw = skill(view, content, SkillName::Stalking).unwrap_or(0);
    let rate = content.runtime.skill(SkillName::Stalking).map_or(1000, |skill| view.stat(content, Stat::Reach(skill), 1000).max(0));
    u16::try_from(mul_div(i64::from(raw), i64::from(rate), 1000).clamp(0, 1000)).expect("stalking reach fits")
}
fn is_stalker(view: &Deliberation, content: &Content) -> bool { view.mind.career.is_some() && view.mind.career == content.runtime.career(CareerName::Stalker) }
fn tools_held<'c>(view: &Deliberation, content: &'c Content) -> impl Iterator<Item = &'c a2_content::ToolDef> {
    let held: Vec<ItemKindId> = view.me.inventory.iter().map(|entry| entry.kind).collect();
    content.tools.iter().filter(move |tool| tool.kind == ToolKind::Game && held.contains(&tool.item))
}
fn tool_takes(view: &Deliberation, content: &Content, meat: ItemKindId) -> bool {
    !wants_a_game_tool(content, meat) || tools_held(view, content).any(|tool| tool.opens.contains(&meat))
}
/// Whether a thing in the pantry is game meat.
fn is_game_meat(content: &Content, kind: ItemKindId) -> bool { content.ingredients.iter().any(|def| def.item == kind && matches!(def.from, Origin::Game(_))) }
/// Whether a thing is game cured to keep: a dish that keeps, made of game.
fn is_cured_game(content: &Content, kind: ItemKindId) -> bool {
    content.nonperishable(kind) && content.recipes.iter().any(|recipe| recipe.makes == a2_content::Made::Item(kind) && recipe.ingredients.iter().any(|(need, _)| matches!(need, IngredientNeed::AnyOf(FoodGroup::Game)) || matches!(need, IngredientNeed::Item(item) if is_game_meat(content, *item))))
}
/// The longest a stalk is kept up at one go, in hours.
fn bout_hours(content: &Content) -> u8 {
    let longest = content.runtime.verb(VerbName::Stalk).map_or(content.tuning.max_episode_minutes, |verb| content.verbs[verb.index()].max_minutes.min(content.tuning.max_episode_minutes));
    u8::try_from(mul_div(i64::from(longest), 1, 60).clamp(1, 6)).expect("a stalk fits")
}
/// A stalk of a day's work: as long as one is kept up, and no longer than the working day has left.
fn work_bout(view: &Deliberation, content: &Content) -> u8 {
    let left = super::work_left(view, content);
    if left == 0 { bout_hours(content) } else { bout_hours(content).min(u8::try_from(left.div_ceil(60)).unwrap_or(u8::MAX)).max(1) }
}
/// The head a person reckons a game has: what they see of it where they stand, and
/// elsewhere what its place holds at most, since they cannot see how it has been hunted.
fn head(view: &Deliberation, game: &GameDef) -> u16 {
    if game.location == view.me.location { view.here.life.game.iter().find(|seen| seen.game == game.id).map_or(0, |seen| seen.head) } else { game.stock }
}
/// What a unit of a stock fetches at the dearest of the towns the pack names, the most a
/// stalker could hope for it, or what the shops here pay where they trade in bulk.
fn stock_worth(view: &Deliberation, content: &Content, stock: Stock) -> i64 {
    view.here.life.market.as_ref().map_or_else(|| content.stock_markets.iter().map(|market| i64::from(market.prices[stock.index()])).min().unwrap_or(0), |market| i64::from(market.sell[stock.index()]))
}
/// Expected col an hour, in thousandths, of stalking at a place now: each game about that
/// the person could take, by how likely they are to come on it and what a kill of it is
/// worth at the grade their reach, tools and eye would bring it to. A kill whose meat
/// would likely spoil is worth only its hide and bone.
pub(in crate::agent) fn hour_worth(view: &Deliberation, content: &Content, location: LocationId) -> i64 {
    let (day, hour, weather) = (view.time.day, view.time.minute_of_day / 60, view.here.life.weather);
    let (reached, notice) = (reach(view, content), view.stat(content, Stat::Notice, 0));
    let shift = tools_held(view, content).map(|tool| tool.grade_shift).max().unwrap_or(0);
    let about: Vec<(&GameDef, ItemKindId, i64)> = content.game.iter().filter(|game| game.location == location && game_about(content, game, day, hour, weather))
        .filter_map(|game| { let head = i64::from(head(view, game)); (head > 0 && tool_takes(view, content, game.meat)).then_some((game, game.meat, head)) }).collect();
    let (held, stock): (i64, i64) = about.iter().fold((0, 0), |(held, stock), (game, _, head)| (held + head, stock + i64::from(game.stock)));
    if held == 0 { return 0; }
    let find = mul_div(stalk_find(content, reached, notice), held, stock.max(1));
    let mut worth = 0i64;
    for (game, meat, head) in &about {
        let contest = i64::from(stalk_contest(content, reached, shift, notice, game.wariness));
        let grade = u8::try_from((1 + mul_div(contest, 4, 1000)).clamp(1, 5)).expect("a grade fits");
        let meat_worth = if grade >= content.stalking.spoiled_below { i64::from(graded_worth(content, *meat, grade)) } else { 0 };
        let kill = meat_worth + i64::from(game.hide) * stock_worth(view, content, Stock::Hide) + i64::from(game.bone) * stock_worth(view, content, Stock::Bone);
        worth += kill * 1000 * head;
    }
    mul_div(mul_div(worth, 1, held), find, 1000).max(0)
}
/// The field most worth going to now to stalk, counting the walk there against the bout:
/// one the person knows of, dares and has a route to.
pub(in crate::agent) fn stalking_ground(view: &Deliberation, content: &Content) -> Option<LocationId> {
    let bout = i64::from(bout_hours(content)) * 60;
    stalking_grounds(view, content).map(|(place, walk, worth)| (mul_div(worth, bout, bout + walk), std::cmp::Reverse(walk), std::cmp::Reverse(place))).max().map(|(_, _, place)| place.0)
}
/// Whether there is any such field: asked by everyone who weighs stalking, where only who goes needs the best.
pub(in crate::agent) fn has_stalking_ground(view: &Deliberation, content: &Content) -> bool { view.any_stalking_ground(|| stalking_grounds(view, content).next().is_some()) }
/// The fields the person knows of, dares, has a route to and would earn at, with the walk there and what an hour there is worth.
fn stalking_grounds<'a>(view: &'a Deliberation, content: &'a Content) -> impl Iterator<Item = (LocationId, i64, i64)> + 'a {
    // Few fields of a hundred floors are known to anyone, so what they know is gone over rather than all that holds game.
    view.known_locations(content).iter().copied().filter(|place| content.locations.get(place.index()).is_some_and(|location| location.kind == LocationKind::Field)
            && content.game.iter().any(|game| game.location == *place) && risk(view, content, *place) <= 0)
        .filter_map(|place| {
            let walk = if place == view.me.location { 0 } else { i64::from(route(view, content, place)?.1) };
            let worth = hour_worth(view, content, place);
            (worth > 0).then_some((place, walk, worth))
        })
}
/// The ground a day's work would be done at now, while the working day lasts.
pub(in crate::agent) fn working_ground(view: &Deliberation, content: &Content) -> Option<LocationId> {
    if hours(view, content) != Hours::Work { return None; }
    stalking_ground(view, content)
}
/// A stalk where the person stands, while the working day lasts, if there is game about here worth it.
pub(in crate::agent) fn stalk_here(view: &Deliberation, content: &Content) -> Option<Action> {
    if hours(view, content) != Hours::Work || content.locations[view.me.location.index()].safe { return None; }
    (hour_worth(view, content, view.me.location) > 0).then(|| Action::Stalk { hours: work_bout(view, content) })
}
/// How many kills' meat the person carries, raw or cured.
fn bag(view: &Deliberation, content: &Content) -> u32 {
    view.me.larder.pantry.iter().filter(|entry| is_game_meat(content, entry.kind) || is_cured_game(content, entry.kind)).map(|entry| u32::from(entry.qty)).sum()
}
/// Whether the person has stalked enough for now: the bag holds what a stalker carries to
/// be sold, the pantry has no room for another kind, nothing here is worth the stalking,
/// or the working day is over.
pub(in crate::agent) fn bag_full(view: &Deliberation, content: &Content) -> bool {
    bag(view, content) >= u32::from(content.stalking.bag) || view.me.larder.pantry.len() >= a2_model::reckon::MAX_PANTRY
        || hour_worth(view, content, view.me.location) == 0 || hours(view, content) != Hours::Work
}
/// Smoking the take over a fire where it was taken: a stalker in the field with raw game
/// enough for a batch, and a fire here, smokes it so that it keeps. It is done before the
/// walk to town once the bag is full, as much as stocking up matters.
fn smoke_the_take(view: &Deliberation, content: &Content) -> Option<Candidate> {
    if !is_stalker(view, content) || content.locations[view.me.location.index()].safe || group_follower(view) { return None; }
    let raw: u32 = view.me.larder.pantry.iter().filter(|entry| is_game_meat(content, entry.kind)).map(|entry| u32::from(entry.qty)).sum();
    if raw == 0 || !bag_full(view, content) { return None; }
    let cure = super::making::cookings(view, content, 0, &|recipe| super::making::makes_dish(content, recipe, true)
        && recipe.ingredients.iter().any(|(need, _)| matches!(need, IngredientNeed::AnyOf(FoodGroup::Game))) && recipe.ingredients.iter().all(|(need, _)| matches!(need, IngredientNeed::AnyOf(FoodGroup::Game))))
        .into_iter().min_by_key(|cooking| (cooking.cost, std::cmp::Reverse(cooking.servings)))?;
    let score = content.fare.as_ref().map_or(0, |fare| i32::from(fare.cup_score));
    (score > 0 && cure.acts.is_empty() && outweighs(view, content, score, &cure.action)).then_some(Candidate { score, acts: Vec::new(), action: Some(cure.action) })
}
/// Someone hard up whose plan earns nothing stalks for their keep while the working day
/// lasts, where it would bring more than a line at the best water they know: at a field
/// where they stand, or the one most worth walking to. Whoever has a skill slot to spare
/// takes stalking up in it. A person who cannot fight can live this way.
fn for_their_keep(view: &Deliberation, content: &Content) -> Option<Candidate> {
    let score = i32::from(content.leisure.day.work_urge);
    if score == 0 || !means(view, content).hard_up() || hours(view, content) != Hours::Work || leads_company(view) || group_follower(view) || super::water::plan_earns(view, content)
        || view.me.fatigue >= content.tuning.fatigue_penalty_at || bag(view, content) >= u32::from(content.stalking.bag) { return None; }
    let ground = stalking_ground(view, content)?;
    let worth = hour_worth(view, content, ground);
    if super::water::fishing_water(view, content, false).is_some_and(|water| super::water::hour_worth(view, content, water) >= worth) { return None; }
    let action = if ground == view.me.location { stalk_here(view, content)? } else { Action::Travel { to: route(view, content, ground)?.0 } };
    if !outweighs(view, content, score, &action) { return None; }
    let stalking = content.runtime.skill(SkillName::Stalking).filter(|_| skill(view, content, SkillName::Stalking).is_none() && matches!(action, Action::Stalk { .. }));
    let slot = (0..2u8).find(|slot| !view.me.skills.iter().any(|held| held.slot == *slot));
    let acts = stalking.zip(slot).map(|(skill, slot)| Act::SetSkillSlot { slot, skill }).into_iter().collect();
    Some(Candidate { score, acts, action: Some(action) })
}
/// A stalker buys a tool of game they lack where a shop here sells one, out of what they have
/// to spare: one that takes game of a place they know which they could not take without it,
/// or, holding none better, one that brings a kill to a better grade. The cheapest first.
fn tool_to_buy(view: &Deliberation, content: &Content) -> Option<Candidate> {
    if !is_stalker(view, content) { return None; }
    let best = tools_held(view, content).map(|tool| tool.grade_shift).max();
    let wanted = |tool: &a2_content::ToolDef| tool.kind == ToolKind::Game && !view.me.inventory.iter().any(|entry| entry.kind == tool.item)
        && (tool.opens.iter().any(|meat| !tool_takes(view, content, *meat) && content.game.iter().any(|game| game.meat == *meat && knows_location(view, content, game.location)))
            || best.is_none_or(|shift| tool.grade_shift > shift));
    let (vendor, item, price) = view.here.vendors.iter().flat_map(|vendor| vendor.stock.iter().map(move |quote| (vendor.vendor, quote.kind, quote.buy_price)))
        .filter(|(_, item, _)| content.tools.iter().any(|tool| tool.item == *item && wanted(tool)))
        .min_by_key(|(vendor, item, price)| (*price, *item, *vendor))?;
    (price <= means(view, content).spare()).then(|| Candidate { score: content.agent_scoring.buy_fishing_bait_priority, acts: vec![Act::Buy { vendor, item, qty: 1 }], action: None })
}
/// Whoever carries game sells it where there is a vendor, raw and cured, unless they cook;
/// a stalker who works no hide or bone sells the hide and bone they dressed where the town
/// trades in bulk; a stalker buys the tools of game they lack; a stalker smokes the take in the field; and someone hard up stalks for
/// their keep. A sale is seen to in passing, mattering as little as any errand at a counter.
pub(super) fn candidates(view: &Deliberation, content: &Content) -> Vec<Candidate> {
    let mut offered = Vec::new();
    if content.game.is_empty() { return offered; }
    let stalker = is_stalker(view, content);
    if (stalker || skill(view, content, SkillName::Cooking).is_none()) && let Some(vendor) = view.here.vendors.first() {
        let mut sold: Vec<(ItemKindId, u32)> = Vec::new();
        for entry in view.me.larder.pantry.iter().filter(|entry| is_game_meat(content, entry.kind) || is_cured_game(content, entry.kind)) {
            if view.me.inventory.iter().any(|loose| loose.kind == entry.kind) { continue; }
            // What was promised to someone is kept for them.
            if super::wants::promised(view, entry.kind) > 0 { continue; }
            match sold.last_mut() { Some(lot) if lot.0 == entry.kind => lot.1 += u32::from(entry.qty), _ => sold.push((entry.kind, u32::from(entry.qty))) }
        }
        sold.truncate(usize::from(content.agent_scoring.fish_sale_lots));
        if !sold.is_empty() {
            let acts = sold.into_iter().map(|(item, qty)| Act::Sell { vendor: vendor.vendor, item, qty: u16::try_from(qty).expect("a pantry's count of one kind fits") }).collect();
            offered.push(Candidate { score: content.agent_scoring.sell_catch_priority, acts, action: None });
        }
    }
    let works = |name: SkillName| skill(view, content, name).is_some();
    if stalker && let (Some(market), Some(vendor)) = (&view.here.life.market, view.here.vendors.first()) {
        let acts: Vec<Act> = [(Stock::Hide, works(SkillName::Tailoring)), (Stock::Bone, works(SkillName::Smithing))].into_iter()
            .filter(|(stock, used)| !used && market.sell[stock.index()] > 0 && view.me.making.stocks[stock.index()] > 0)
            .map(|(stock, _)| Act::SellStock { vendor: vendor.vendor, stock, amount: view.me.making.stocks[stock.index()] }).collect();
        if !acts.is_empty() { offered.push(Candidate { score: content.agent_scoring.sell_catch_priority, acts, action: None }); }
    }
    offered.extend(tool_to_buy(view, content));
    offered.extend(smoke_the_take(view, content));
    offered.extend(for_their_keep(view, content));
    offered
}

#[cfg(test)]
mod tests;
