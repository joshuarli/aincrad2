//! What a counter would have a person do now. A cook in a town opens one (a house in a home
//! with a kitchen and a shopfront, otherwise a street stall) with the dish they can cook here
//! most cheaply a serving, priced at what its makings and kitchen hours cost a serving and the
//! pack's markup for the work; a mixer holding drink opens the town's bar in the evening. A
//! keeper cooks for the counter while its stock is short of an hour's diners and keeps it
//! while there is something to serve, in the working day (a bar's in the evening), weighing
//! the time against what they meant to do like any work. The price follows the cost. A keeper
//! whose craft has left its slot closes. All of it is read from the person's own view: what
//! they hold, what the shops here sell and what they know of their own counter.

use a2_content::runtime::SkillName;
use a2_base::ids::ItemKindId;
use a2_content::{Content, ItemKind};
use a2_protocol::{Act, Action, CounterKind, CounterStatus, MenuLine};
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

/// What a bar's keeper pours: each drink they hold, at what the shops here ask for it, or for a
/// drink no shop here sells, a share of a round's budget. At most the menu's lines.
fn bar_menu(view: &AgentView<'_>, content: &Content) -> Vec<MenuLine> {
    let mut menu: Vec<MenuLine> = Vec::new();
    for held in view.me.larder.pantry.iter().filter(|held| content.items[held.kind.index()].kind == ItemKind::Drink) {
        if menu.iter().any(|line| line.kind == held.kind) { continue; }
        let shop = view.here.vendors.iter().flat_map(|vendor| &vendor.stock).filter(|stock| stock.kind == held.kind).map(|stock| stock.buy_price).min();
        let price = shop.unwrap_or_else(|| u32::from(content.items[held.kind.index()].buy_price)).max(1);
        menu.push(MenuLine { kind: held.kind, price });
    }
    menu.sort_by_key(|line| line.kind);
    menu.truncate(usize::from(content.counters.menu_lines));
    menu
}

/// How many servings on the counter's menu the keeper has to serve.
fn stock(view: &AgentView<'_>, content: &Content, counter: &CounterStatus) -> u32 {
    view.me.larder.pantry.iter().filter(|held| counter.menu.iter().any(|line| line.kind == held.kind) && (counter.kind != CounterKind::Stall || held.grade <= content.counters.stall_grade))
        .map(|held| u32::from(held.qty)).sum()
}

/// The part of the day a counter of `kind` is kept in: a bar's evening, anyone else's working day.
fn open_hours(view: &AgentView<'_>, content: &Content, kind: CounterKind) -> bool {
    hours(view, content) == if kind == CounterKind::Bar { Hours::Evening } else { Hours::Work }
}

/// Opening a counter where the person stands, in passing: a cook in a town with a working day
/// ahead of them, or a mixer with drink in a town's evening.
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
    }
    if !slotted(view, content, SkillName::Cooking) || work_left(view, content) < 180 { return None; }
    let house = view.me.home.as_ref().is_some_and(|home| { let def = &content.dwellings[home.dwelling.index()]; def.location == at && [a2_content::DwellingFeature::Kitchen, a2_content::DwellingFeature::Shopfront].iter().all(|feature| def.features.contains(feature)) });
    let kind = if house { CounterKind::House } else { CounterKind::Stall };
    // A stall's pitch comes from what is spare; the makings of the first pot from what is free.
    if kind == CounterKind::Stall && purse.spare() < u32::from(content.counters.stall_fee) { return None; }
    let (cooking, price) = dish(view, content, kind, purse.free)?;
    Some(Candidate { score, acts: vec![Act::OpenCounter { kind, menu: vec![MenuLine { kind: cooking.dish, price }] }], action: None })
}

/// What keeping a counter asks now: closing it when its craft has left the slot; a new price
/// or menu when the cost of the dish has moved, or a rival here sells it for less; and, in its
/// hours, cooking while the stock is short of an hour's diners, or keeping the counter while
/// there is something to serve.
fn keep(view: &Deliberation, content: &Content, counter: &CounterStatus) -> Vec<Candidate> {
    let craft = if counter.kind == CounterKind::Bar { SkillName::Mixing } else { SkillName::Cooking };
    if !slotted(view, content, craft) { return vec![Candidate { score: 0, acts: vec![Act::CloseCounter], action: None }]; }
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
    if !open_hours(view, content, counter.kind) || tired { return offered; }
    let want = u32::from(content.counters.diners_per_hour);
    if held < want && let Some((cooking, _)) = cooking.filter(|(cooking, _)| counter.menu.iter().any(|line| line.kind == cooking.dish)) {
        if outweighs(view, content, score, &cooking.action) { offered.push(Candidate { score, acts: cooking.acts, action: Some(cooking.action) }); }
        return offered;
    }
    if held > 0 {
        let left = if counter.kind == CounterKind::Bar { 120 } else { work_left(view, content) };
        let hours = u8::try_from((left / 60).clamp(1, 2)).expect("a shift is an hour or two");
        let action = Action::KeepCounter { hours };
        if outweighs(view, content, score, &action) { offered.push(Candidate { score, acts: Vec::new(), action: Some(action) }); }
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
