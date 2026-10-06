//! What the water would have a person do now, and what an angler knows of where to
//! fish, whom to sell to and when the great fish of a water is within reach. All of it
//! is read from what the person sees, holds and believes.

use a2_base::fixed::mul_div;
use a2_base::ids::*;
use a2_content::runtime::{CareerName, FactName, SkillName, VerbName};
use a2_content::{CatchDef, Content, ItemKind, ItemRarity, LocationKind, ToolKind, WaterDef};
use a2_protocol::{Act, Action, Bundle, Good, Proposal};
use super::Candidate;
use crate::agent::{belief, knows_location, leads_company, group_follower, risk, route, uncommitted_col, window, Deliberation};
use crate::life::water::{bites_at, graded_worth, has_a_secret, wants_a_rod};

/// The most kinds of fish offered or sold at one time.
const MAX_LOTS: usize = 4;

fn skill(view: &Deliberation, content: &Content, name: SkillName) -> Option<i32> {
    let id = content.runtime.skill(name)?;
    view.me.skills.iter().find(|held| held.skill == id).map(|held| i32::from(held.proficiency.get()))
}
/// Fishing proficiency as the person has it: nothing, without the skill in a slot.
fn proficiency(view: &Deliberation, content: &Content) -> i32 { skill(view, content, SkillName::Fishing).unwrap_or(0) }
fn is_angler(view: &Deliberation, content: &Content) -> bool { view.mind.career.is_some() && view.mind.career == content.runtime.career(CareerName::Angler) }
fn is_fish(content: &Content, kind: ItemKindId) -> bool { content.fish.iter().any(|fish| fish.item == kind) }
/// How many of a kind the person has by them, in the pantry or carried loose.
fn held(view: &Deliberation, kind: ItemKindId) -> u32 {
    view.me.larder.pantry.iter().filter(|entry| entry.kind == kind).map(|entry| u32::from(entry.qty)).sum::<u32>()
        + view.me.inventory.iter().filter(|entry| entry.kind == kind).map(|entry| u32::from(entry.qty)).sum::<u32>()
}
fn has_rod(view: &Deliberation, content: &Content) -> bool {
    content.tools.iter().any(|tool| tool.kind == ToolKind::Rod && view.me.inventory.iter().any(|entry| entry.kind == tool.item))
}
fn rod_holds(view: &Deliberation, content: &Content, fish: ItemKindId) -> bool {
    !wants_a_rod(content, fish) || content.tools.iter().any(|tool| tool.kind == ToolKind::Rod && tool.opens.contains(&fish) && view.me.inventory.iter().any(|entry| entry.kind == tool.item))
}
/// The longest a line is worked at one go, in hours.
fn bout_hours(content: &Content) -> u8 {
    let longest = content.runtime.verb(VerbName::Fish).map_or(content.tuning.max_episode_minutes, |verb| content.verbs[verb.index()].max_minutes.min(content.tuning.max_episode_minutes));
    u8::try_from(mul_div(i64::from(longest), 1, 60).clamp(1, i64::from(u8::MAX))).expect("a bout fits")
}

/// Whether the person could go and fish a water: a plain one at a place they know of,
/// or a hidden one they hold to be there.
fn knows_water(view: &Deliberation, content: &Content, water: &WaterDef) -> bool {
    knows_location(view, content, water.location)
        && (!water.hidden || belief(view, content, FactName::HiddenWater, u32::from(water.id.0), 0).is_some_and(|held| held.value != 0))
}
/// Whether the person knows how a line of a water's table bites. What asks nothing of
/// the hour, the sky or the hook is plain; the great fish of a water is the talk of its
/// bank; the rest is learned by catching the fish or by being told.
fn knows_line(view: &Deliberation, content: &Content, water: &WaterDef, line: &CatchDef) -> bool {
    !has_a_secret(line) || water.named_fish == Some(line.fish)
        || belief(view, content, FactName::FishRises, u32::from(water.id.0), u32::from(line.fish.0)).is_some_and(|held| held.value != 0)
}
/// Whether this person could take a line's fish at `hour` under today's sky.
fn within_reach(view: &Deliberation, content: &Content, line: &CatchDef, hour: u32) -> bool {
    proficiency(view, content) >= i32::from(line.min_proficiency) && bites_at(line, hour)
        && line.weather.is_none_or(|wanted| wanted == view.here.life.weather)
        && line.bait.is_none_or(|bait| held(view, bait) > 0) && rod_holds(view, content, line.fish)
}
/// What an hour at a water is worth to this person now: what each line they know of and
/// could take sells for, by its share of the table.
fn hour_worth(view: &Deliberation, content: &Content, water: &WaterDef) -> i64 {
    let hour = view.time.minute_of_day / 60;
    water.catches.iter().filter(|line| knows_line(view, content, water, line) && within_reach(view, content, line, hour))
        .map(|line| i64::from(line.weight) * i64::from(content.items[line.fish.index()].sell_price)).sum()
}
/// Whether the great fish of a water could take this person's hook in the bout that
/// begins now: they are good enough, the sky is right, the hook is baited, the line can
/// hold it, and its hours come within the bout.
fn named_within_reach(view: &Deliberation, content: &Content, water: &WaterDef) -> bool {
    let Some(line) = water.named_fish.and_then(|named| water.catches.iter().find(|line| line.fish == named)) else { return false; };
    let hour = view.time.minute_of_day / 60;
    (0..=u32::from(bout_hours(content))).any(|ahead| within_reach(view, content, line, (hour + ahead) % 24))
}
/// The water most worth going to now, counting the walk there against the bout. With
/// `named` it is the nearest water whose great fish is within reach.
pub(in crate::agent) fn fishing_water<'c>(view: &Deliberation, content: &'c Content, named: bool) -> Option<&'c WaterDef> {
    let bout = i64::from(bout_hours(content)) * 60;
    content.waters.iter().filter(|water| knows_water(view, content, water) && risk(view, content, water.location) <= 0)
        .filter_map(|water| {
            let walk = i64::from(route(view, content, water.location)?.1);
            let worth = if named { i64::from(named_within_reach(view, content, water)) } else { hour_worth(view, content, water) };
            (worth > 0).then(|| (mul_div(worth, bout, bout + walk), std::cmp::Reverse(walk), std::cmp::Reverse(water.id), water))
        }).max_by_key(|(rate, walk, id, _)| (*rate, *walk, *id)).map(|(_, _, _, water)| water)
}
/// A bout at the best water of this place that still has fish in it today.
pub(in crate::agent) fn fish_here(view: &Deliberation, content: &Content, named: bool) -> Option<Action> {
    view.here.life.waters.iter().filter(|seen| seen.stock > 0).map(|seen| &content.waters[seen.water.index()])
        .filter(|water| !named || named_within_reach(view, content, water))
        .max_by_key(|water| (hour_worth(view, content, water), std::cmp::Reverse(water.id)))
        .map(|water| Action::Fish { water: water.id, hours: bout_hours(content) })
}
/// The nearest place outside the towns that the person knows of, has not searched and
/// would dare to: where a water nobody has found might be.
pub(in crate::agent) fn unsearched_place(view: &Deliberation, content: &Content) -> Option<LocationId> {
    if !content.waters.iter().any(|water| water.hidden) { return None; }
    content.locations.iter().filter(|place| !place.safe && matches!(place.kind, LocationKind::Field | LocationKind::Labyrinth) && !content.is_retired(place.id))
        .filter(|place| knows_location(view, content, place.id) && !view.me.explored_locations.contains(&place.id) && risk(view, content, place.id) <= 0)
        .filter_map(|place| route(view, content, place.id).map(|(_, walk)| (walk, place.id))).min().map(|(_, place)| place)
}

/// Whether the person holds someone to be a cook: by what they are said to practise, or
/// by the trade they are said to follow.
fn cooks(view: &Deliberation, content: &Content, player: PlayerId) -> bool {
    let Some(cooking) = content.runtime.skill(SkillName::Cooking) else { return false; };
    belief(view, content, FactName::PlayerSkill, player.0, u32::from(cooking.0)).is_some_and(|held| held.value > 0)
        || belief(view, content, FactName::PlayerOccupation, player.0, 0).is_some_and(|held| usize::try_from(held.value).ok().and_then(|career| content.careers.get(career)).is_some_and(|career| career.slot == Some(cooking)))
}
/// A cook who is here to be sold to, the one most trusted first.
pub(in crate::agent) fn catch_buyer(view: &Deliberation, content: &Content) -> Option<PlayerId> {
    view.here.players.iter().map(|seen| seen.player).filter(|player| *player != view.me.id && cooks(view, content, *player))
        .min_by_key(|player| (std::cmp::Reverse(view.relationships.iter().find(|edge| edge.player == *player).map_or(0, |edge| edge.trust)), *player))
}
/// Where the nearest cook the person knows of is held to be.
pub(in crate::agent) fn catch_buyer_location(view: &Deliberation, content: &Content) -> Option<LocationId> {
    if catch_buyer(view, content).is_some() { return Some(view.me.location); }
    let (skill, occupation, place) = (content.runtime.fact(FactName::PlayerSkill), content.runtime.fact(FactName::PlayerOccupation), content.runtime.fact(FactName::PlayerLocation)?);
    view.beliefs.iter().filter(|held| Some(held.fact.kind) == skill || Some(held.fact.kind) == occupation).map(|held| PlayerId(held.fact.a))
        .filter(|player| *player != view.me.id && cooks(view, content, *player))
        .filter_map(|player| view.beliefs.iter().find(|held| held.fact.kind == place && held.fact.a == player.0).and_then(|held| u16::try_from(held.value).ok()).map(LocationId))
        .filter(|at| at.index() < content.locations.len())
        .filter_map(|at| route(view, content, at).map(|(_, walk)| (walk, at))).min().map(|(_, at)| at)
}
/// The fish in the pantry, the dearest lots first.
fn catch(view: &Deliberation, content: &Content) -> Vec<(a2_protocol::Graded, u32)> {
    let mut lots: Vec<_> = view.me.larder.pantry.iter().filter(|entry| is_fish(content, entry.kind))
        .map(|entry| (entry.clone(), graded_worth(content, entry.kind, entry.grade) * u32::from(entry.qty))).collect();
    lots.sort_by_key(|(entry, worth)| (std::cmp::Reverse(*worth), entry.kind, entry.grade));
    lots
}
/// What the fish the person would offer a cook come to, in col at a vendor's prices.
pub(in crate::agent) fn catch_for_buyer(view: &Deliberation, content: &Content) -> i64 {
    catch(view, content).iter().take(MAX_LOTS).map(|(_, worth)| i64::from(*worth)).sum()
}
/// The dearest of the catch for what an angler asks of a cook.
pub(in crate::agent) fn catch_offer(view: &Deliberation, content: &Content) -> Option<Proposal> {
    let lots: Vec<_> = catch(view, content).into_iter().take(MAX_LOTS).collect();
    let worth: i64 = lots.iter().map(|(_, worth)| i64::from(*worth)).sum();
    let asked = u32::try_from(mul_div(worth, i64::from(content.angling.ask_premium), 1000)).ok().filter(|asked| *asked > 0)?;
    let give = Bundle { goods: lots.into_iter().map(|(entry, _)| Good::Graded { kind: entry.kind, grade: entry.grade, qty: entry.qty }).collect() };
    Some(Proposal::Exchange { give, want: Bundle { goods: vec![Good::Col { amount: asked }] }, at: view.me.location, window: window(view, content) })
}
/// What graded things are worth to the person: what a vendor pays for them, and more
/// for an ingredient coming to someone who cooks.
pub(in crate::agent) fn graded_value(view: &Deliberation, content: &Content, kind: ItemKindId, grade: u8, qty: u16, incoming: bool) -> i64 {
    let worth = i64::from(graded_worth(content, kind, grade)) * i64::from(qty);
    if incoming && content.items[kind.index()].kind == ItemKind::Ingredient && skill(view, content, SkillName::Cooking).is_some() { mul_div(worth, i64::from(content.angling.cook_premium), 1000) } else { worth }
}

/// An angler sells the catch where there is a vendor, keeping the better fish back
/// for a cook when they know of one; keeps bait by them for the waters they fish; and
/// anyone by a water with a rod, or the skill, takes an hour with a line when their
/// nerves want it. A sale matters as much as the col it brings, bait as much as it
/// costs, and an hour's fishing as much as the stress it would ease.
pub(super) fn candidates(view: &Deliberation, content: &Content) -> Vec<Candidate> {
    let mut offered = Vec::new();
    if content.waters.is_empty() { return offered; }
    if is_angler(view, content) {
        if let Some(vendor) = view.here.vendors.first() {
            let keeps_best = catch_buyer_location(view, content).is_some();
            let mut sold: Vec<(ItemKindId, u32, u32)> = Vec::new();
            for entry in view.me.larder.pantry.iter().filter(|entry| is_fish(content, entry.kind)) {
                if keeps_best && content.items[entry.kind.index()].rarity >= ItemRarity::Uncommon { continue; }
                // What is carried loose of a kind is what a sale of that kind would take.
                if view.me.inventory.iter().any(|loose| loose.kind == entry.kind) { continue; }
                let worth = graded_worth(content, entry.kind, entry.grade) * u32::from(entry.qty);
                match sold.last_mut() { Some(lot) if lot.0 == entry.kind => { lot.1 += u32::from(entry.qty); lot.2 += worth; }, _ => sold.push((entry.kind, u32::from(entry.qty), worth)) }
            }
            sold.sort_by_key(|(kind, _, worth)| (std::cmp::Reverse(*worth), *kind));
            sold.truncate(MAX_LOTS);
            let col: u32 = sold.iter().map(|(_, _, worth)| *worth).sum();
            if col > 0 {
                let acts = sold.into_iter().map(|(item, qty, _)| Act::Sell { vendor: vendor.vendor, item, qty: u16::try_from(qty).expect("a pantry's count of one kind fits") }).collect();
                offered.push(Candidate { score: i32::try_from(col).unwrap_or(i32::MAX), acts, action: None });
            }
        }
        // Bait for a line the angler could work, where it is on a shelf here.
        let wanted = u32::from(content.angling.bait_stock);
        let skill = proficiency(view, content);
        let bait = view.here.vendors.iter().flat_map(|vendor| vendor.stock.iter().map(move |stock| (vendor.vendor, stock)))
            .filter(|(_, stock)| held(view, stock.kind) < wanted && content.waters.iter().any(|water| knows_water(view, content, water)
                && water.catches.iter().any(|line| line.bait == Some(stock.kind) && skill >= i32::from(line.min_proficiency))))
            .min_by_key(|(vendor, stock)| (stock.buy_price, stock.kind, *vendor));
        if let Some((vendor, stock)) = bait {
            let qty = wanted - held(view, stock.kind);
            let cost = stock.buy_price.saturating_mul(qty);
            if cost <= uncommitted_col(view) {
                offered.push(Candidate { score: i32::try_from(cost).unwrap_or(i32::MAX), acts: vec![Act::Buy { vendor, item: stock.kind, qty: u16::try_from(qty).expect("a bait stock fits") }], action: None });
            }
        }
    } else if view.me.stress >= content.angling.casual_stress && content.angling.casual_stress > 0 && !leads_company(view) && !group_follower(view)
        && view.me.fatigue < content.tuning.fatigue_penalty_at && (has_rod(view, content) || skill(view, content, SkillName::Fishing).is_some())
        && let Some(seen) = view.here.life.waters.iter().filter(|seen| seen.stock > 0).min_by_key(|seen| seen.water) {
        offered.push(Candidate { score: i32::from(view.me.stress), acts: Vec::new(), action: Some(Action::Fish { water: seen.water, hours: 1 }) });
    }
    offered
}
