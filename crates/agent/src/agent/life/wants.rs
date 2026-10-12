//! Ingredients asked for and promised. A keeper who could cook a finer dish at their counter
//! but for one gathered ingredient that no shop here sells asks someone here who gathers that
//! kind to bring it: an order, an exchange agreed before the thing exists, paid when it is
//! brought to the counter. Whoever has promised such an ingredient goes where it is to be had
//! and gathers it, and gives the promise back while they still can once there is no longer
//! time to bring it. All of it is read from the person's own view: their counter, pantry,
//! recipes and purse, the shops here, what they hold others to do, and the waters, fields and
//! places they know.

use std::cmp::Reverse;
use a2_base::fixed::mul_div;
use a2_base::ids::*;
use a2_base::SimTime;
use a2_content::runtime::{FactName, SkillName, VerbName};
use a2_content::{Content, IngredientNeed, LocationKind, Made, Origin, ToolKind};
use a2_protocol::{Act, Action, Bundle, CommitmentState, CommitmentStatus, CounterKind, Good, ObligationDuty, ObligationState, Proposal, Window};
use a2_model::reckon::{game_in_season, graded_worth, wants_a_game_tool, wants_a_rod};
use super::Candidate;
use crate::agent::craft::{can_follow, station_here};
use crate::agent::social::can_propose;
use crate::agent::{belief, knows_location, now, occupation_of, risk, route, Deliberation};
use crate::view::AgentView;

fn open(commitment: &CommitmentStatus) -> bool { matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active) }
fn skill_of(view: &AgentView<'_>, content: &Content, name: SkillName) -> Option<u16> {
    let id = content.runtime.skill(name)?;
    view.me.skills.iter().find(|held| held.skill == id).map(|held| held.proficiency.get())
}
fn is_fish(content: &Content, kind: ItemKindId) -> bool { content.fish.iter().any(|fish| fish.item == kind) }
fn is_game(content: &Content, kind: ItemKindId) -> bool { content.ingredients.iter().any(|raw| raw.item == kind && matches!(raw.from, Origin::Game(_))) }
fn is_grown(content: &Content, kind: ItemKindId) -> bool { content.garden.crops.iter().any(|crop| crop.item == kind) }
/// How many of a kind the person has in the pantry at `grade` or better.
fn reaching(view: &AgentView<'_>, kind: ItemKindId, grade: u8) -> u32 {
    view.me.larder.pantry.iter().filter(|held| held.kind == kind && held.grade >= grade).map(|held| u32::from(held.qty)).sum()
}

/// How many of a graded thing the person has promised to hand over and has not handed over
/// yet, whatever the grade: what they keep back from a sale or a pot.
pub(in crate::agent) fn promised(view: &AgentView<'_>, kind: ItemKindId) -> u32 {
    view.commitments.iter().filter(|commitment| open(commitment)).flat_map(|commitment| &commitment.obligations)
        .filter(|duty| duty.player == view.me.id && duty.state == ObligationState::Pending)
        .filter_map(|duty| if let ObligationDuty::Give { goods } = &duty.duty { Some(goods) } else { None })
        .flat_map(|bundle| &bundle.goods).filter_map(|good| match good { Good::Graded { kind: owed, qty, .. } if *owed == kind => Some(u32::from(*qty)), _ => None }).sum()
}

/// Where a gathered ingredient is to be had by this person, nearest first, and what they
/// would do there to get it: a line at a water they know that yields the fish and that they
/// are skilled and fitted out enough to work; a stalk in a field they know whose game gives
/// the meat, in season, that their tools can take; or a search of a place they know it is
/// found in. Only somewhere they would dare and know the way to.
pub(in crate::agent) fn source(view: &Deliberation, content: &Content, kind: ItemKindId) -> Option<(LocationId, Action)> {
    let hours = |verb: VerbName| {
        let longest = content.runtime.verb(verb).map_or(content.tuning.max_episode_minutes, |verb| content.verbs[verb.index()].max_minutes.min(content.tuning.max_episode_minutes));
        u8::try_from(mul_div(i64::from(longest), 1, 60).clamp(1, 6)).expect("a bout fits")
    };
    let mut found: Vec<(u32, LocationId, Action)> = Vec::new();
    let mut consider = |at: LocationId, action: Action| {
        if !knows_location(view, content, at) || risk(view, content, at) > 0 { return; }
        let walk = if at == view.me.location { 0 } else { match route(view, content, at) { Some((_, walk)) => walk, None => return } };
        found.push((walk, at, action));
    };
    if is_fish(content, kind) {
        let fishing = i32::from(skill_of(view, content, SkillName::Fishing).unwrap_or(0));
        let rod = !wants_a_rod(content, kind) || content.tools.iter().any(|tool| tool.kind == ToolKind::Rod && tool.opens.contains(&kind) && view.me.inventory.iter().any(|entry| entry.kind == tool.item));
        let bait = |wanted: Option<ItemKindId>| wanted.is_none_or(|bait| view.me.larder.pantry.iter().any(|held| held.kind == bait) || view.me.inventory.iter().any(|held| held.kind == bait));
        for water in content.waters.iter().filter(|water| !water.hidden || belief(view, content, FactName::HiddenWater, u32::from(water.id.0), 0).is_some_and(|held| held.value != 0)) {
            if rod && water.catches.iter().any(|line| line.fish == kind && fishing >= i32::from(line.min_proficiency) && bait(line.bait)) {
                consider(water.location, Action::Fish { water: water.id, hours: hours(VerbName::Fish) });
            }
        }
    } else if is_game(content, kind) {
        let takes = !wants_a_game_tool(content, kind) || content.tools.iter().any(|tool| tool.kind == ToolKind::Game && tool.opens.contains(&kind) && view.me.inventory.iter().any(|entry| entry.kind == tool.item));
        for game in content.game.iter().filter(|game| game.meat == kind && takes && game_in_season(content, game, view.time.day) && content.locations[game.location.index()].kind == LocationKind::Field) {
            consider(game.location, Action::Stalk { hours: hours(VerbName::Stalk) });
        }
    } else {
        let places = content.ingredients.iter().filter(|raw| raw.item == kind).filter_map(|raw| match raw.from { Origin::Forage(at) | Origin::Find(at) => Some(at), _ => None })
            .chain(content.countryside.finds.iter().filter(|find| find.item == kind).map(|find| find.location)).collect::<Vec<_>>();
        for at in places.into_iter().filter(|at| !content.locations[at.index()].safe) { consider(at, Action::Forage { hours: hours(VerbName::Forage) }); }
    }
    found.into_iter().min_by_key(|(walk, at, _)| (*walk, *at)).map(|(_, at, action)| (at, action))
}

/// Whether the person could get a gathered ingredient: somewhere they know it is to be had
/// and would go, or a crop of it standing in a plot of theirs.
pub(in crate::agent) fn could_gather(view: &Deliberation, content: &Content, kind: ItemKindId) -> bool {
    source(view, content, kind).is_some()
        || view.me.making.plots.iter().filter_map(|plot| plot.crop.as_ref()).any(|crop| crop.owner == view.me.id && content.garden.crops.get(crop.crop.index()).is_some_and(|def| def.item == kind))
}

/// Whether the person holds someone to gather a kind of ingredient: by the trade they are said
/// to follow, or by being said to practise the craft it is gathered by.
fn gathers(view: &AgentView<'_>, content: &Content, player: PlayerId, kind: ItemKindId) -> bool {
    let craft = if is_fish(content, kind) { SkillName::Fishing } else if is_game(content, kind) { SkillName::Stalking } else if is_grown(content, kind) { SkillName::Gardening } else { SkillName::Foraging };
    let Some(skill) = content.runtime.skill(craft) else { return false; };
    belief(view, content, FactName::PlayerSkill, player.0, u32::from(skill.0)).is_some_and(|held| held.value > 0)
        || occupation_of(view, player).is_some_and(|career| content.careers[career.index()].slot == Some(skill))
}

/// What the keeper of a counter here would ask a gatherer for: among the cooked meals they can
/// follow and have a fire for here, one whose every line they hold or a shop here sells but
/// one, and that one a gathered ingredient no shop here sells. The finest dish of those wins:
/// the rarest, then the hardest to make, then the lowest recipe id. Says the ingredient and
/// how many more of it the pot needs.
fn wanted(view: &AgentView<'_>, content: &Content) -> Option<(ItemKindId, u16)> {
    let cooking = content.runtime.skill(SkillName::Cooking)?;
    let on_shelf = |kind: ItemKindId| view.here.vendors.iter().any(|vendor| vendor.stock.iter().any(|stock| stock.kind == kind && stock.buy_price > 0));
    let held = |kind: ItemKindId| view.me.larder.pantry.iter().filter(|held| held.kind == kind).map(|held| u32::from(held.qty)).sum::<u32>();
    content.runtime.recipes_for_skill(cooking).iter().map(|id| &content.recipes[id.index()])
        .filter(|recipe| recipe.batch_days == 0 && matches!(recipe.makes, Made::Item(dish) if content.cooked_dish(dish)) && can_follow(view, content, recipe) && station_here(view, recipe.station).is_some())
        .filter_map(|recipe| {
            let mut short = None;
            for &(need, qty) in &recipe.ingredients {
                match need {
                    IngredientNeed::Item(kind) => {
                        if held(kind) >= u32::from(qty) || on_shelf(kind) { continue; }
                        if short.is_some() || !content.gathered(kind) || super::larder::knows_harm(view, content, kind) { return None; }
                        short = Some((kind, u16::try_from(u32::from(qty) - held(kind)).expect("fewer than the line asks")));
                    }
                    IngredientNeed::AnyOf(group) => {
                        let fits = |kind: ItemKindId| content.food_group(kind) == Some(group) && content.sound_in(recipe.id, kind);
                        let in_hand = view.me.larder.pantry.iter().filter(|held| fits(held.kind)).map(|held| u32::from(held.qty)).sum::<u32>();
                        if in_hand < u32::from(qty) && !view.here.vendors.iter().any(|vendor| vendor.stock.iter().any(|stock| fits(stock.kind) && stock.buy_price > 0)) { return None; }
                    }
                }
            }
            short.map(|(kind, qty)| ((recipe.tier, recipe.difficulty, Reverse(recipe.id)), kind, qty))
        }).max_by_key(|(rank, ..)| *rank).map(|(_, kind, qty)| (kind, qty))
}

/// A keeper keeping a house or a stall, standing at it in a town, with no want out, asks the
/// gatherer here they trust most, of those they hold to gather the kind, for what a finer dish
/// needs: to be brought by the day after the pack's `want-days`, at what a shop pays for it at
/// the plain grade and the pack's markup, out of what is spare. It is asked at the lowest grade,
/// since an order is met by what was asked or better.
fn ask(view: &Deliberation, content: &Content) -> Option<Candidate> {
    let rules = &content.patronage;
    if rules.want_days == 0 { return None; }
    let counter = view.me.counter.as_deref().filter(|counter| counter.kind != CounterKind::Bar && counter.at == view.me.location)?;
    if content.town(counter.at).is_none() || !content.locations[counter.at.index()].safe { return None; }
    let asking = |commitment: &CommitmentStatus| commitment.proposer == view.me.id && open(commitment)
        && matches!(&commitment.proposal, Proposal::Exchange { want, .. } if want.goods.iter().any(|good| matches!(good, Good::Graded { kind, .. } if content.gathered(*kind))));
    if view.commitments.iter().any(asking) { return None; }
    let (kind, qty) = wanted(view, content)?;
    let each = mul_div(i64::from(graded_worth(content, kind, a2_content::making::PLAIN)), i64::from(rules.want_markup), 1000).max(1);
    let price = u32::try_from(each * i64::from(qty)).ok()?;
    if price > super::means(view, content).spare() { return None; }
    let refused = |player: PlayerId| view.relationships.with(player).is_some_and(|edge| edge.memories.iter().any(|memory| memory.class.refused_my_proposal));
    let start = SimTime(now(view).0 + u32::from(rules.want_days) * a2_base::time::MINUTES_PER_DAY);
    let proposal = Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount: price }] }, want: Bundle { goods: vec![Good::Graded { kind, grade: 1, qty }] },
        at: counter.at, window: Window { start, end: start.plus_minutes(u32::from(content.tuning.max_episode_minutes)) } };
    let to = view.here.players.iter().map(|seen| seen.player).filter(|player| *player != view.me.id && !refused(*player) && gathers(view, content, *player, kind))
        .filter(|player| can_propose(view, content, *player, &proposal))
        .min_by_key(|player| (Reverse(view.relationships.with(*player).map_or(0, |edge| edge.trust)), *player))?;
    Some(Candidate { score: content.agent_scoring.place_ingredient_order_priority, acts: vec![Act::Propose { to, proposal, via: None }], action: None })
}

/// An ingredient promised and not yet in hand at the grade asked or better is gone for where
/// it is to be had, while there is still time to gather it and bring it to where it is owed
/// before its day; once there is not, the promise is given back before that day comes.
fn gather(view: &Deliberation, content: &Content) -> Option<Candidate> {
    for commitment in view.commitments.iter().filter(|commitment| matches!(commitment.state, CommitmentState::Accepted | CommitmentState::Active)) {
        let (Some(window), Some(at)) = (&commitment.window, commitment.location) else { continue; };
        let owed = commitment.obligations.iter().filter(|duty| duty.player == view.me.id && duty.state == ObligationState::Pending)
            .filter_map(|duty| if let ObligationDuty::Give { goods } = &duty.duty { Some(goods) } else { None }).flat_map(|bundle| &bundle.goods)
            .find_map(|good| match good { Good::Graded { kind, grade, qty } if content.gathered(*kind) && reaching(view, *kind, *grade) < u32::from(*qty) => Some(*kind), _ => None });
        let Some(kind) = owed else { continue; };
        let back = if at == view.me.location { Some(0) } else { route(view, content, at).map(|(_, minutes)| minutes) };
        let there = source(view, content, kind);
        let work = there.as_ref().map_or(0, |(_, action)| crate::agent::action_minutes(view, content, action));
        // With no known way back there is no time left to speak of, so the promise is late without a time being computed.
        let late = back.is_none_or(|back| now(view).plus_minutes(back + work) >= window.start);
        if late || there.is_none() {
            if now(view) < window.start { return Some(Candidate { score: content.agent_scoring.withdraw_materials_priority, acts: vec![Act::Withdraw { commitment: commitment.id }], action: None }); }
            continue;
        }
        let (from, action) = there.expect("checked");
        let action = if from == view.me.location { action } else { Action::Travel { to: route(view, content, from)?.0 } };
        if !super::may_interrupt(view, content, &action) { return None; }
        return Some(Candidate { score: content.agent_scoring.fill_ingredient_order_priority, acts: Vec::new(), action: Some(action) });
    }
    None
}

/// What wants and orders would have a person do now: go after an ingredient they promised, or
/// ask a gatherer for one their counter's finer dish needs.
pub(super) fn candidates(view: &Deliberation, content: &Content) -> Vec<Candidate> {
    if content.fare.is_none() || crate::agent::group_follower(view) { return Vec::new(); }
    gather(view, content).into_iter().chain(ask(view, content)).collect()
}

#[cfg(test)]
mod tests;
