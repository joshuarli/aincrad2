//! Where daily life enters a decision. Making, the larder, the water, a home, leisure and
//! the shelf each say what they would have the person do now.
//!
//! **One scale.** Every score is in the points a plan's utility is in: most plans come
//! to between 1,500 and 4,500, and a promise weighs the pack's `obligation-base`.
//!
//! - Something done **in passing** (no action) takes none of the person's time, so it is
//!   never weighed against the plan: everything offered is done, the most pressing first,
//!   as far as the turn has room and the purse has col. Its score only orders it among
//!   the rest: a meal comes before anything else that is paid for.
//! - Something that takes **time** (an action) displaces the plan, and one is done at
//!   most. Whoever offers it weighs it first with [`outweighs`]: it is offered only when
//!   its score is at least the utility of what the person meant to do, or when that
//!   leaves the time free, and never when doing it would break a promise. What a need is worth: a night's sleep the pack's `night-urge`
//!   and more by tiredness, an evening's ease its `evening-urge`, each point of stress
//!   `urge-per-stress`, earning one's keep `work-urge`.
//!
//! **One day.** [`hours`] says which part of the day a person is in, by the clock and
//! their own temperament: the working day, the evening, the night. The plan is the work;
//! the table is laid when the last meal has worn off; the evening is for ease; the night
//! is for sleep. Every part of daily life that asks for a person's time reads the hour
//! from here.
//!
//! **One purse.** [`means`] says what a person can spend: bed and board for a few days
//! are kept back before anything goes on comfort, and someone whose purse does not cover
//! them is hard up, which every part reads the same way: plain fare, the cheapest bed or
//! none, nothing that has a fee, and work for their keep.

use a2_base::ids::ItemKindId;
use a2_content::runtime::{ScaleName, TraitName};
use a2_content::{Content, ItemKind, TemperamentEnd};
use a2_protocol::{Care,Act, Action, BoundStep, CommitmentState, ObligationState, Proposal, MAX_ACTS_PER_TURN};
use super::{action_minutes, now, obligation_score, quest_ready, tavern_attendance, uncommitted_col, Deliberation};
use crate::view::AgentView;

pub(in crate::agent) mod making;
pub(super) use making::{apprenticeship_value, book_worth, could_hunt, could_take_apprenticeship, lesson_value, loan_value, slot_for};
pub(super) mod larder;
pub(in crate::agent) use larder::cook_first;
pub(in crate::agent) mod water;
pub(in crate::agent) mod game;
mod home;
mod tavern;
mod leisure;
mod apothecary;
mod medicine;
mod garden;
mod counter;
mod bar;
pub(in crate::agent) mod wants;
mod critics;
pub(super) use apothecary::{pack, wanted_remedy};
pub(super) use medicine::urgent as tend_urgently;
pub(super) use home::{lodging, tenancy_value};

/// Something daily life would have a person do now and how much it matters to them. With
/// no action it is done in passing, and the plan goes on.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Candidate { pub score: i32, pub acts: Vec<Act>, pub action: Option<Action> }

/// The part of the day a person is in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::agent) enum Hours { Work, Evening, Night }

/// How many minutes later than most this person's evening and bedtime come: later for
/// each level they lean toward the driven end of ambition, earlier toward the easygoing.
fn lateness(view: &AgentView<'_>, content: &Content) -> i32 {
    let step = i32::from(content.leisure.day.late_per_level);
    if step == 0 || content.runtime.scale(ScaleName::TemperamentLevel).is_none() { return 0; }
    let Some(ambition) = content.runtime.trait_kind(TraitName::Ambition).and_then(|axis| view.mind.traits.iter().find(|held| held.kind == axis)) else { return 0; };
    let (end, level) = content.temperament_level(ambition.value);
    if end == TemperamentEnd::High { i32::from(level) * step } else { -i32::from(level) * step }
}
/// The minute of the day at which this person's evening begins, and those at which their
/// night begins and ends. A pack that names no evening has none, and one that names no
/// night has none: with neither, every hour is the working day.
fn bounds(view: &AgentView<'_>, content: &Content) -> (u32, Option<(u32, u32)>) {
    let (rules, late) = (&content.leisure, lateness(view, content));
    let shifted = |minute: u16| u32::try_from((i32::from(minute) + late).clamp(0, 1439)).expect("clamped to a day");
    let night = (rules.day.night_from > 0).then(|| (shifted(rules.day.night_from), u32::from(rules.day.wake)));
    let evening = if rules.evening_from > 0 { shifted(rules.evening_from) } else { u32::MAX };
    (evening.min(night.map_or(u32::MAX, |(from, _)| from)), night)
}
/// The part of the day it is for this person.
pub(in crate::agent) fn hours(view: &AgentView<'_>, content: &Content) -> Hours {
    let (minute, (evening, night)) = (view.time.minute_of_day, bounds(view, content));
    if night.is_some_and(|(from, wake)| minute >= from || minute < wake) { Hours::Night } else if minute >= evening { Hours::Evening } else { Hours::Work }
}
/// How long this person's working day has left, in minutes; nothing outside it.
pub(in crate::agent) fn work_left(view: &AgentView<'_>, content: &Content) -> u32 {
    if hours(view, content) != Hours::Work { return 0; }
    bounds(view, content).0.saturating_sub(view.time.minute_of_day)
}
/// How long it is until this person's night ends; nothing outside it.
pub(in crate::agent) fn until_morning(view: &AgentView<'_>, content: &Content) -> u32 {
    let (minute, Some((from, wake))) = (view.time.minute_of_day, bounds(view, content).1) else { return 0; };
    if minute < wake { wake - minute } else if minute >= from { 1440 - minute + wake } else { 0 }
}

/// What a person's purse allows: `free` is the col they have that is promised to nobody,
/// `board` what a day's plain meals cost them and `bed` a night, and `keep` both for the
/// days the pack has people keep back.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::agent) struct Means { pub free: u32, pub keep: u32, pub board: u32, pub bed: u32 }
impl Means {
    /// What may go on comfort: a fee, a cup, a better dish, a round.
    pub(in crate::agent) fn spare(&self) -> u32 { self.free.saturating_sub(self.keep) }
    /// Whether the purse does not cover the days of bed and board a person keeps back.
    pub(in crate::agent) fn hard_up(&self) -> bool { self.free < self.keep }
}
/// The cheapest proper meal a person knows the price of: on a shelf or at a counter where
/// they stand, or failing that the cheapest any shop of the pack sells, which is common knowledge.
fn plain_meal(view: &AgentView<'_>, content: &Content) -> u32 {
    let is_dish = |kind: ItemKindId| content.items[kind.index()].kind == ItemKind::Food;
    view.here.vendors.iter().flat_map(|vendor| &vendor.stock).filter(|stock| is_dish(stock.kind) && stock.buy_price > 0).map(|stock| stock.buy_price)
        .chain(view.here.life.counters.iter().flat_map(|counter| &counter.servings).filter(|serving| is_dish(serving.kind) && serving.price > 0).map(|serving| serving.price)).min()
        .or_else(|| content.runtime.cheapest_pack_meal())
        // Where nobody sells a meal, it is what cooking one costs.
        .or_else(|| making::plain_cooking_cost(content)).unwrap_or(0)
}
/// What a night costs this person: a seventh of their week's rent if they have a home,
/// otherwise a bunk where they stand, or the cheapest inn of the pack when they stand
/// where there is none. A stay already paid for is still counted at its price: the purse
/// has to cover the nights after it.
fn plain_bed(view: &AgentView<'_>, content: &Content) -> u32 {
    if let Some(home) = &view.me.home { return home.share.div_ceil(7); }
    if content.locations[view.me.location.index()].safe { return content.bunk_price(view.me.location); }
    content.runtime.cheapest_safe_bunk()
}
/// What this person's purse allows them. Someone with a home keeps the whole of the
/// week's rent to come back, and whatever they are behind with: it falls due at once.
pub(in crate::agent) fn means(view: &Deliberation, content: &Content) -> Means {
    // The purse, the place and the pack are fixed for one deliberation, so one answer serves it.
    view.same_pack(content);
    *view.cache().means.get_or_init(|| reckon_means(view, content))
}
fn reckon_means(view: &AgentView<'_>, content: &Content) -> Means {
    let day = &content.leisure.day;
    let (board, bed) = (plain_meal(view, content) * u32::from(day.meals_a_day), plain_bed(view, content));
    let roof = view.me.home.as_ref().map_or(bed * u32::from(day.keep_days), |home| home.share.saturating_add(home.owed));
    Means { free: uncommitted_col(view), keep: board * u32::from(day.keep_days) + roof, board, bed }
}

/// Whether what the person means to do leaves them the next `minutes` free: they mean to
/// do nothing, or their plan waits on an answer, or on the tavern's next talk, or on a
/// meeting they are already at the place of that does not begin before then. Nobody is
/// free while the tavern's talk is on or about to be, which is where someone with
/// nothing to do goes.
pub(in crate::agent) fn free_for(view: &Deliberation, content: &Content, minutes: u32) -> bool {
    match tavern_attendance(view, content) {
        None => {},
        Some((_, Action::Wait { minutes: until })) if u32::from(until) >= minutes => {},
        Some(_) => return false,
    }
    let Some(intention) = &view.mind.intention else { return true; };
    match intention.steps.get(usize::from(intention.step)) {
        Some(BoundStep::Pending { .. }) => true,
        // The talk this plan has come to is neither on nor about to be, or the tavern would have said so above.
        Some(BoundStep::Action(Action::HangOut { .. }) | BoundStep::Repeat { action: Action::HangOut { .. }, .. }) => true,
        Some(BoundStep::Attend { commitment }) => view.commitments.iter().find(|plan| plan.id == *commitment).is_some_and(|plan| {
            matches!(plan.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active) && plan.location.is_none_or(|at| at == view.me.location)
                && plan.window.as_ref().is_some_and(|window| now(view).plus_minutes(minutes) <= window.start)
        }),
        _ => false,
    }
}
/// Whether doing `action` now would break a promise the person means to keep: to be
/// somewhere that it would keep them from reaching in time, or take them away from, or
/// at a muster they would have to be standing ready for. Whoever is where they promised
/// to be stays there by sleeping or taking their ease there; whoever is mustered for a
/// raid is counted only if they are waiting.
fn breaks_a_promise(view: &Deliberation, content: &Content, action: &Action) -> bool {
    let alternative = view.mind.intention.as_ref().map_or(0, |intention| intention.utility);
    let (minutes, leaves) = (action_minutes(view, content, action), matches!(action, Action::Travel { .. }));
    view.commitments.iter().filter(|plan| matches!(plan.state, CommitmentState::Accepted | CommitmentState::Active))
        .filter(|plan| plan.obligations.iter().any(|duty| duty.player == view.me.id && duty.state == ObligationState::Pending)).any(|plan| {
            let (Some(window), Some(at)) = (&plan.window, plan.location) else { return false; };
            if now(view) > window.end { return false; }
            let begun_by = |later: u32| window.start <= now(view).plus_minutes(later);
            let due = if at != view.me.location { super::route(view, content, at).is_some_and(|(_, walk)| begun_by(minutes.saturating_add(walk))) }
                else { begun_by(minutes) && (leaves || matches!(plan.proposal, Proposal::RaidSignup { .. })) };
            due && obligation_score(view, content, plan, alternative).keep >= alternative
        })
}
/// Whether something that matters `score` is worth leaving what the person meant to do
/// for, to do `action` now. Something the plan would do this instant is done first, and
/// so is an errand that only wants handing in: nothing outweighs either, since both are
/// over in a moment. Nor does anything outweigh a promise it would break.
pub(in crate::agent) fn outweighs(view: &Deliberation, content: &Content, score: i32, action: &Action) -> bool {
    may_interrupt(view, content, action) && (free_for(view, content, action_minutes(view, content, action)) || view.mind.intention.as_ref().is_none_or(|intention| intention.utility <= score))
}
/// Whether `action` may be done now without leaving undone what is about to be: the plan's
/// step is not something to do this instant, no errand is waiting only to be handed in, and
/// nothing promised would be broken. What must be done whatever the plan is worth, a meal
/// when it is long overdue, asks no more than this.
pub(in crate::agent) fn may_interrupt(view: &Deliberation, content: &Content, action: &Action) -> bool {
    let step = view.mind.intention.as_ref().and_then(|intention| intention.steps.get(usize::from(intention.step)));
    !(matches!(step, Some(BoundStep::Act(_))) || view.me.quests.iter().any(|quest| quest.accepted && !quest.completed && quest_ready(view, content, quest)) || breaks_a_promise(view, content, action))
}
/// What ease matters to this person now: each point of stress, and the evening's own
/// pull once their working day is done or while their time is `free`.
pub(in crate::agent) fn ease_urge(view: &AgentView<'_>, content: &Content, free: bool) -> i32 {
    let rules = &content.leisure;
    i32::from(view.me.stress) * i32::from(rules.urge_per_stress) + if free || hours(view, content) == Hours::Evening { i32::from(rules.evening_urge) } else { 0 }
}

/// What an act would take from the purse at the prices seen where the person stands.
pub(super) fn cost(view: &AgentView<'_>, act: &Act) -> u64 {
    match act {
        Act::GivePurse {amount} => u64::from(*amount),
        Act::Order { keeper, kind, grade } => view.here.life.counters.iter().find(|quote| quote.keeper == *keeper)
            .and_then(|quote| quote.servings.iter().find(|serving| serving.kind == *kind && serving.grade == *grade)).map(|serving| u64::from(serving.price))
            .expect("queued order requires its observed counter"),
        Act::BuyRumour { keeper, fact } => view.here.life.counters.iter().find(|quote| quote.keeper == *keeper)
            .and_then(|quote| quote.rumours.iter().find(|line| line.fact == *fact)).map(|line| u64::from(line.price))
            .expect("queued rumour requires its observed counter"),
        Act::Buy { vendor, item, qty } => {
            let shelf = view.here.vendors.iter().find(|quote| quote.vendor == *vendor).and_then(|quote| quote.stock.iter().find(|stock| stock.kind == *item)).map(|stock| stock.buy_price);
            let estate = || view.here.life.housing.estate.iter().filter(|lot| lot.vendor == *vendor && lot.kind == *item).map(|lot| lot.price).min();
            u64::from(shelf.or_else(estate).expect("queued purchase requires its observed quote")) * u64::from(*qty)
        },
        Act::BuyStock { stock, amount, .. } => view.here.life.market.as_ref().map(|market|u64::from(market.buy[stock.index()])*u64::from(*amount)).expect("queued bulk purchase requires its observed market"),
        Act::Rent { dwelling } => view.here.life.housing.dwellings.iter().find(|quote|quote.dwelling==*dwelling).map(|quote|u64::from(quote.due)).expect("queued rental entry requires its observed quote"),
        Act::KeepTavern => view.here.life.tavern.as_ref().map(|tavern| u64::from(tavern.rent)).expect("taking on a tavern requires its observed rent"),
        Act::NpcService {vendor,service,item} => view.here.vendors.iter().find(|quote|quote.vendor==*vendor).and_then(|vendor|vendor.services.iter().find_map(|quote|match (service,quote) {
            (a2_protocol::NpcService::Repair,a2_protocol::NpcServiceQuote::Repair {item:quoted,fee}) if item==quoted=>Some(u64::from(*fee)),
            (a2_protocol::NpcService::Upgrade {plus},a2_protocol::NpcServiceQuote::Upgrade {item:quoted,plus:quoted_plus,fee,..}) if item==quoted&&plus==quoted_plus=>Some(u64::from(*fee)),_=>None,
        })).expect("queued NPC service requires its observed quote"),
        _ => 0,
    }
}

/// Optional purchases share what remains after bed, meals and already queued charges.
/// A proposed sale is not cash until the resolver has accepted it.
pub(in crate::agent) fn discretionary_col(view:&Deliberation,content:&Content,acts:&[Act])->u32 {
    u32::try_from(u64::from(means(view,content).spare()).saturating_sub(acts.iter().map(|act|cost(view,act)).sum())).expect("remaining discretionary col fits")
}

/// Book and material investments keep the configured bed and board reserve, including
/// cash pledged by this turn. Later ordinary fees cannot consume that reserve.
fn investment_keep<'a>(view:&Deliberation,content:&Content,acts:impl Iterator<Item=&'a Act>)->u64 {
    let (mut invests,mut collateral)=(false,0u64);
    for act in acts {
        let pledged=super::actions::outgoing_goods(act).into_iter().filter_map(|good|match good {a2_protocol::Good::Col {amount}=>Some(u64::from(*amount)),_=>None}).sum::<u64>();
        invests|=matches!(act,Act::BuyStock {..})||matches!(act,Act::Buy {item,..} if content.items[item.index()].kind==ItemKind::Book)
            ||matches!(act,Act::Propose {proposal:Proposal::Exchange {..},..} if pledged>0);
        collateral=collateral.checked_add(pledged).expect("turn collateral fits");
    }
    if invests {u64::from(means(view,content).keep).checked_add(collateral).expect("living reserve and collateral fit")} else {0}
}

/// Fees for timed life choices are reserved together with their instant purchases.
/// Entering a home before resting makes that rest free; a prepaid bed quote also costs zero.
pub(super) fn action_cost(view:&Deliberation,content:&Content,action:&Action,acts:&[Act])->u64 {
    quoted_action_cost(view,content,action,acts).expect("selected episode requires its observed quote")
}

fn action_cost_slices(view:&Deliberation,content:&Content,action:&Action,slices:&[&[Act]])->u64 {
    quoted_action_cost_slices(view,content,action,slices).expect("selected episode requires its observed quote")
}

// A held work or travel step can outlive its local offer. Optional purchases cannot
// spend against an unknown fee; the selected step still goes through the resolver.
pub(super) fn quoted_action_cost(view:&Deliberation,content:&Content,action:&Action,acts:&[Act])->Option<u64> {
    quoted_action_cost_slices(view,content,action,&[acts])
}

fn quoted_action_cost_slices(view:&Deliberation,content:&Content,action:&Action,slices:&[&[Act]])->Option<u64> {
    let fee=match action {
        Action::Relationship {commitment}=>u64::from(super::romance::cost(content,&view.commitments.iter().find(|promise|promise.id==*commitment)
            ?.proposal)),
        Action::Wait {..}=>slices.iter().flat_map(|s|s.iter()).filter_map(|act|match act {Act::Propose {proposal,..} if super::romance::shared(proposal)=>Some(u64::from(super::romance::cost(content,proposal))),_=>None}).sum(),
        Action::Relax {pastime,..}=>u64::from(view.here.life.leisure.pastimes.iter().find(|offer|offer.pastime==*pastime)?.fee),
        Action::Rest {..}|Action::RestToHeal {..}=>{
            if view.me.home.as_deref().is_some_and(|home|content.dwellings[home.dwelling.index()].location==view.me.location)||slices.iter().flat_map(|s|s.iter()).any(|act|matches!(act,Act::Rent {dwelling} if content.dwellings[dwelling.index()].location==view.me.location)) {return Some(0);}
            let bed=slices.iter().rev().flat_map(|s|s.iter().rev()).find_map(|act|match act {Act::SetPolicy {policy}=>Some(policy.lodging),_=>None}).unwrap_or_else(||home::lodging(view,content));
            view.here.life.housing.beds.iter().find(|quote|quote.bed==bed).map(|quote|u64::from(quote.fee)).or_else(||view.here.inn.as_ref().map(|quote|u64::from(quote.fee))).unwrap_or(0)
        },
        Action::Make {recipe,..}=>{
            let def=&content.recipes[recipe.index()];
            let speed=i64::from(view.stat(content,a2_content::stats::Stat::Speed(def.craft),1000).max(1));
            let known=view.me.making.recipes.contains(recipe)||content.trade_recipe(def);
            let slowed=if matches!(action,Action::Make {item:None,..})&&!known {i64::from(content.crafting.work_out_minutes.max(1000))} else {1000};
            let minutes=a2_base::fixed::ceil_div(i64::from(def.minutes)*slowed,speed).max(1);
            u64::from(crate::agent::craft::station_here(view,def.station)?)*u64::try_from(a2_base::fixed::ceil_div(minutes,60)).expect("recipe hours fit")
        },
        Action::Treat {patient,care}=>{
            if *patient!=view.me.id&&!view.here.players.iter().any(|person|person.player==*patient) {return None;}
            match care {
                Care::Own=>{},
                Care::Town=>{view.here.life.care.healer.as_ref()?;},
                Care::Medic {medic}=>{view.here.life.care.practices.iter().find(|practice|practice.medic==*medic)?;},
            }
            u64::from(medicine::fee(view,content,*patient,*care))
        },
        Action::Travel {to}=>u64::from(view.here.routes.iter().find(|route|route.to==*to)?.fee),
        _=>0,
    };
    Some(fee)
}

/// Purchases share the pack's remaining places, including the space inside a held
/// stack. Other acts have not settled, so no room is assumed from a proposed sale
/// or from something that might be consumed later in the turn.
pub(super) fn purchases_fit<'a>(view: &AgentView<'_>, content: &Content, acts: impl IntoIterator<Item = &'a Act>) -> bool {
    purchase_capacity_fits(view,content,acts.into_iter().filter_map(Purchase::from_act))
}

// A remembered supplier's goods need room alongside purchases already queued
// in this turn, before a journey can spend its fare.
pub(super) fn purchases_fit_with_item<'a>(view:&AgentView<'_>,content:&Content,acts:impl IntoIterator<Item=&'a Act>,kind:ItemKindId,qty:u16)->bool {
    purchase_capacity_fits(view,content,acts.into_iter().filter_map(Purchase::from_act).chain(std::iter::once(Purchase::Item {kind,qty})))
}

// Capacity depends on goods and quantities, so a remembered price can be checked
// before the buyer sees a vendor at the known shop.
pub(super) fn purchase_fits(view:&AgentView<'_>,content:&Content,kind:ItemKindId,qty:u16)->bool {
    purchase_capacity_fits(view,content,[Purchase::Item {kind,qty}])
}

enum Purchase {Item {kind:ItemKindId,qty:u16},Stock {stock:a2_base::Stock,amount:u16}}

impl Purchase {
    fn from_act(act:&Act)->Option<Self> {match act {
        Act::Buy {item,qty,..}=>Some(Self::Item {kind:*item,qty:*qty}),
        Act::BuyStock {stock,amount,..}=>Some(Self::Stock {stock:*stock,amount:*amount}),
        _=>None,
    }}
}

fn purchase_capacity_fits(view:&AgentView<'_>,content:&Content,purchases:impl IntoIterator<Item=Purchase>)->bool {
    if content.apothecary.pack_places == 0 { return true; }
    let mut stacks = Vec::<((ItemKindId, Option<u8>), u32)>::new();
    let mut stocks = [0u32; 5];
    let mut added = 0u32;
    for purchase in purchases {
        match purchase {
            Purchase::Item {kind:item,qty} => {
                let kind = content.items[item.index()].kind;
                if let a2_content::Need::Stock(stock, amount) = content.need(item, qty) {
                    stocks[stock.index()] += u32::from(amount);
                } else if matches!(kind, ItemKind::Weapon | ItemKind::Armor | ItemKind::Guide | ItemKind::Book) {
                    added += u32::from(qty);
                } else {
                    let grade = if kind == ItemKind::Consumable { Some(a2_content::making::PLAIN) }
                        else { content.fare.as_ref().filter(|_| matches!(kind, ItemKind::Food | ItemKind::Drink | ItemKind::Ingredient))
                            .map(|fare| a2_model::reckon::sold_grade(content, fare, view.me.location, item)) };
                    let key = (item, grade);
                    match stacks.binary_search_by_key(&key, |(kind, _)| *kind) {
                        Ok(index) => stacks[index].1 += u32::from(qty),
                        Err(index) => stacks.insert(index, (key, u32::from(qty))),
                    }
                }
            },
            Purchase::Stock {stock,amount} => stocks[stock.index()] += u32::from(amount),
        }
    }
    for ((kind, grade), qty) in stacks {
        let held = match grade {
            Some(grade) => view.me.larder.pantry.iter().find(|held| held.kind == kind && held.grade == grade).map_or(0, |held| u32::from(held.qty)),
            None => view.me.inventory.iter().filter(|held| held.kind == kind && held.item.is_none()).map(|held| u32::from(held.qty)).sum(),
        };
        let Some(total) = held.checked_add(qty).filter(|total| *total <= u32::from(u16::MAX)) else { return false; };
        added += content.item_places(kind, total) - content.item_places(kind, held);
    }
    for stock in a2_base::Stock::ALL {
        let held = view.me.making.stocks[stock.index()];
        let Ok(total) = u16::try_from(u32::from(held) + stocks[stock.index()]) else { return false; };
        added += content.household.places.bulk(total) - content.household.places.bulk(held);
    }
    added <= u32::from(view.me.pack.places.saturating_sub(view.me.pack.used))
}

/// Takes from what is offered what a turn does: everything in passing, the most pressing
/// first, as far as the turn has `room` for its acts and the `purse` has col for them;
/// and with `timed`, the most pressing thing that takes time, whose action is returned.
/// Between equals the one offered first comes first.
#[cfg(test)]
fn choose(offered:Vec<Candidate>,room:usize,purse:u64,timed:bool,price:impl Fn(&Act)->u64)->(Vec<Act>,Option<Action>) {choose_counted(offered.into_iter().map(|candidate|(crate::instrumentation::Stage::LifeChoice,candidate)).collect(),room,purse,timed,price,|_,_,_|0,|_,_|0,|_,_|true,None)}
fn choose_counted(mut offered:Vec<(crate::instrumentation::Stage,Candidate)>,room:usize,mut purse:u64,timed:bool,price:impl Fn(&Act)->u64,action_price:impl Fn(&Action,&[Act],&[Act])->u64,required_keep:impl Fn(&[Act],&Candidate)->u64,available:impl Fn(&[Act],&[Act])->bool,diagnostics:Option<&crate::instrumentation::DecisionTallies>)->(Vec<Act>,Option<Action>) {
    use crate::instrumentation::Reason as R;
    offered.sort_by_key(|(_,candidate)|std::cmp::Reverse(candidate.score));
    let (mut acts,mut action,mut reserved_fee)=(Vec::new(),None,0u64);
    let note=|stage,result|if let Some(counts)=diagnostics {counts.note(stage,None,result);};
    for (stage,candidate) in offered {
        if candidate.action.is_some()&&(!timed||action.is_some()) {note(stage,Err(if !timed {R::Follower}else{R::Busy}));continue;}
        if acts.len()+candidate.acts.len()>room {note(stage,Err(R::ActBudget));continue;}
        let next_fee=candidate.action.as_ref().or(action.as_ref()).map_or(0,|action|action_price(action,&acts,&candidate.acts));
        let asked=candidate.acts.iter().map(&price).sum::<u64>()+next_fee;
        // Later entry into a home can replace an already reserved inn fee with zero.
        let available_col=purse.checked_add(reserved_fee).expect("reserved fees remain in the purse");
        if asked.checked_add(required_keep(&acts,&candidate)).expect("purchase and required reserve fit")>available_col {note(stage,Err(R::InsufficientCol));continue;}
        if !available(&acts,&candidate.acts) {note(stage,Err(R::NoRoom));continue;}
        note(stage,Ok(()));purse=available_col-asked;reserved_fee=next_fee;acts.extend(candidate.acts);action=action.or(candidate.action);
    }
    (acts,action)
}

/// What daily life adds to a turn: what is done in passing, and with `timed` the one
/// thing that takes the person's time, which is then what they do next. Each part is
/// asked in a fixed order, which settles ties between them.
/// What daily life offers a person where they stand, in the order it is weighed. It rests on what they see alone and not on what the turn
/// already holds, so one look serves the whole turn.
pub(in crate::agent) struct Chores {
    kept: Vec<(crate::instrumentation::Stage,Candidate)>,
    leisure: Vec<(crate::instrumentation::Stage,Candidate)>,
    others: Vec<(crate::instrumentation::Stage,Candidate)>,
}

impl Chores {
    fn of(view:&Deliberation,content:&Content)->Self {
        use crate::instrumentation::Stage;
        let of=|stage:Stage,candidates:Vec<Candidate>|candidates.into_iter().map(move |candidate|(stage,candidate));
        Self {
            kept:of(Stage::LifeChoice,leisure::light_candidates(view,content)).chain(of(Stage::MakingChoice,making::candidates(view,content))).chain(of(Stage::LifeChoice,larder::candidates(view,content)))
                .chain(of(Stage::LifeChoice,water::candidates(view,content))).chain(of(Stage::LifeChoice,game::candidates(view,content))).collect(),
            leisure:of(Stage::HousingChoice,tavern::candidates(view,content)).chain(of(Stage::LifeChoice,leisure::candidates(view,content))).collect(),
            others:of(Stage::LifeChoice,garden::candidates(view,content)).chain(of(Stage::LifeChoice,super::romance::candidates(view,content))).chain(of(Stage::MakingChoice,counter::candidates(view,content)))
                .chain(of(Stage::LifeChoice,bar::candidates(view,content))).chain(of(Stage::MakingChoice,wants::candidates(view,content))).chain(of(Stage::LifeChoice,critics::candidates(view,content))).collect(),
        }
    }
}

pub(super) fn upkeep(view: &Deliberation, content: &Content, acts: &mut Vec<Act>, timed: bool) -> Option<Action> {
    upkeep_with_reservation(view,content,acts,timed,0)
}

/// Instant daily care may accompany a chosen course without spending its quoted fee.
pub(super) fn upkeep_reserving(view:&Deliberation,content:&Content,acts:&mut Vec<Act>,action:&Action) {
    let fee=action_cost(view,content,action,acts);
    let chosen=upkeep_with_reservation(view,content,acts,false,fee);
    debug_assert!(chosen.is_none(),"passing upkeep never selects another timed action");
}

/// What a company waits for its leader to do: a meal cooked at a kitchen or a campfire, and wounds seen to.
pub(super) fn company_waits_for(content:&Content,action:&Action)->bool {
    match action {
        Action::Make {recipe,..}=>matches!(content.recipes[recipe.index()].station,a2_content::Station::Kitchen|a2_content::Station::Campfire),
        Action::Treat {..}=>true,
        _=>false,
    }
}

fn upkeep_with_reservation(view:&Deliberation,content:&Content,acts:&mut Vec<Act>,timed:bool,reserved:u64)->Option<Action> {
    use crate::instrumentation::Stage;
    // Looking for a home and seeing to the body are counted each time they are asked, so they are asked each time.
    let chores=view.chores.get_or_init(||Chores::of(view,content));
    let offered=chores.kept.iter().cloned()
        .chain(home::candidates(view,content).into_iter().map(|candidate|(Stage::HousingChoice,candidate)))
        .chain(chores.leisure.iter().cloned())
        .chain(apothecary::candidates(view,content).into_iter().map(|candidate|(Stage::TreatmentChoice,candidate)))
        .chain(medicine::candidates(view,content).into_iter().map(|candidate|(Stage::TreatmentChoice,candidate)))
        .chain(chores.others.iter().cloned())
        .filter(|(_,candidate)|!crate::agent::leads_company(view)||candidate.action.as_ref().is_none_or(|action|company_waits_for(content,action))).collect();
    let purse = u64::from(uncommitted_col(view)).saturating_sub(acts.iter().map(|act| cost(view, act)).sum()).saturating_sub(reserved);
    let (added, action) = choose_counted(offered, MAX_ACTS_PER_TURN.saturating_sub(acts.len()), purse, timed, |act| cost(view, act),
        |action,chosen,cand|action_cost_slices(view,content,action,&[acts.as_slice(),chosen,cand]),
        |chosen,candidate|investment_keep(view,content,acts.iter().chain(chosen).chain(&candidate.acts)),
        // Makings bought to be cooked at once take no room in the pack: they are gone before the pack is carried.
        |chosen,candidate| purchases_fit(view,content,acts.iter().chain(chosen).chain(candidate).filter(|act|!matches!(act,Act::Buy {item,..} if content.items[item.index()].kind==ItemKind::Ingredient))),view.diagnostics);
    acts.extend(added);
    action
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::*;
    use a2_base::Permille;
    use a2_content::{ItemKindDef, ItemRarity, ScaleDef, ScaleRung, VendorDef, VendorStockDef};
    use a2_protocol::*;
    use crate::agent::fixtures::{pack, subjective, view};
    use crate::agent::Deliberation;

    /// A pack whose working day ends at six, whose night runs from eleven to six, and
    /// where three days of two plain meals and a bunk are kept back.
    fn shaped() -> Content {
        let mut content = pack();
        content.traits.push(a2_content::TraitDef::axis(AMBITION, "ambition"));
        content.scales.push(ScaleDef {better: a2_content::ScaleBetter::Neither,  id: ScaleId(0), name: "temperament-level".into(), quantity: String::new(), describe: String::new(), below: String::new(), rungs: [50, 150, 250, 350, 450].into_iter().map(|at| ScaleRung { at, rank: None, word: String::new() }).collect() });
        content.leisure.evening_from = 1080;
        content.leisure.evening_urge = 3000;
        content.leisure.urge_per_stress = 60;
        content.leisure.day = a2_content::DayDef { wake: 360, night_from: 1380, late_per_level: 30, night_urge: 3000, work_urge: 3000, keep_days: 3, meals_a_day: 2 };
        content
    }
    const AMBITION: TraitId = TraitId(4);
    fn at(minute: u32) -> Observation { let mut actor = view(); actor.time.minute_of_day = minute; actor.mind.traits.push(TraitStatus { kind: AMBITION, value: Permille::new(500) }); actor }
    fn view_at(minute: u32) -> Observation { let mut actor = view(); actor.time.minute_of_day = minute; actor }
    fn part(actor: &Observation, content: &mut Content) -> Hours { hours(&subjective(actor, content), content) }

    #[test]
    fn a_day_has_its_work_its_evening_and_its_night_and_the_driven_keep_later_hours() {
        let mut content = shaped();
        assert_eq!([359, 360, 1079, 1080, 1379, 1380, 0].map(|minute| part(&at(minute), &mut content)), [Hours::Night, Hours::Work, Hours::Work, Hours::Evening, Hours::Evening, Hours::Night, Hours::Night]);
        // Two levels driven is an hour later, two easygoing an hour earlier.
        let lean = |actor: &mut Observation, value: i32| actor.mind.traits.iter_mut().find(|held| held.kind == AMBITION).expect("everyone stands somewhere on it").value = Permille::new(value);
        let mut driven = at(1080);
        lean(&mut driven, 700);
        assert_eq!(part(&driven, &mut content), Hours::Work);
        driven.time.minute_of_day = 1140;
        assert_eq!(part(&driven, &mut content), Hours::Evening);
        driven.time.minute_of_day = 1400;
        assert_eq!(part(&driven, &mut content), Hours::Evening, "and so is their bedtime");
        let mut easy = at(1020);
        lean(&mut easy, 300);
        assert_eq!(part(&easy, &mut content), Hours::Evening);
        easy.time.minute_of_day = 1320;
        assert_eq!((part(&easy, &mut content), until_morning(&subjective(&easy, &mut content), &content)), (Hours::Night, 480));
        easy.time.minute_of_day = 300;
        assert_eq!(until_morning(&subjective(&easy, &mut content), &content), 60);
        // A pack that says nothing of the evening or the night has neither: every hour is for work.
        let mut bare = pack();
        assert_eq!([100, 1100, 1400].map(|minute| (part(&view_at(minute), &mut bare), until_morning(&subjective(&view_at(minute), &mut bare), &bare))), [(Hours::Work, 0); 3]);
        assert_eq!(work_left(&subjective(&at(600), &mut content), &content), 480);
    }

    #[test]
    fn a_purse_keeps_bed_and_board_back_before_anything_is_spare() {
        let mut content = shaped();
        let bread = ItemKindId(u16::try_from(content.items.len()).unwrap());
        content.items.push(ItemKindDef { id: bread, name: "bread".into(), kind: ItemKind::Food, rarity: ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 4, sell_price: 1, weapon_type: None, armor_slot: None });
        content.locations[0].inn_price = 10;
        let mut actor = view();
        actor.me.col = 100;
        actor.here.vendors = vec![VendorStatus { vendor: VendorId(0), stock: vec![VendorStock { kind: bread, buy_price: 4, sell_price: 1 }], buyback: Vec::new(), services: Vec::new() }];
        let purse = { let seen = subjective(&actor, &mut content); means(&Deliberation::new(&seen, &content), &content) };
        assert_eq!((purse.board, purse.bed, purse.keep, purse.spare(), purse.hard_up()), (8, 10, 54, 46, false));
        // Away from the town, the cheapest meal and safe bunk of the pack stand in for what is not sold here.
        content.vendors.push(VendorDef { id: VendorId(u16::try_from(content.vendors.len()).unwrap()), name: "Bakery".into(), location: LocationId(0), smith: false, stock: vec![VendorStockDef { item: bread, price: 4 }] });
        actor.me.location = LocationId(1);
        actor.here.location = LocationId(1);
        actor.here.vendors.clear();
        let purse = { let seen = subjective(&actor, &mut content); means(&Deliberation::new(&seen, &content), &content) };
        assert_eq!((purse.board, purse.bed), (8, 10), "a meal and a bed away from where either is sold");
        actor.me.location = LocationId(0);
        actor.here.location = LocationId(0);
        actor.me.col = 53;
        let purse = { let seen = subjective(&actor, &mut content); means(&Deliberation::new(&seen, &content), &content) };
        assert_eq!((purse.spare(), purse.hard_up()), (0, true));
        // A home's rent is the bed, by the night; the week to come is kept back whole, with anything owed.
        actor.me.home = Some(HomeStatus { dwelling: DwellingId(0), housemates: Vec::new(), paid_through_day: 6, share: 30, missed: 1, owed: 30, nights_away: 0, comfort: 1, furnishings: Vec::new(), store: Vec::new(), places: 4, places_used: 0 });
        let purse = { let seen = subjective(&actor, &mut content); means(&Deliberation::new(&seen, &content), &content) };
        assert_eq!((purse.bed, purse.keep), (5, 8 * 3 + 30 + 30));
    }

    #[test]
    fn what_takes_time_is_weighed_against_the_plan_unless_the_plan_only_waits() {
        let mut content = shaped();
        let mut actor = at(600);
        let weighed_to = |actor: &Observation, content: &mut Content, score: i32, action: Action| { let subject = subjective(actor, content); outweighs(&Deliberation::new(&subject, content), content, score, &action) };
        let weighed = |actor: &Observation, content: &mut Content, score: i32| weighed_to(actor, content, score, Action::Wait { minutes: 120 });
        assert!(weighed(&actor, &mut content, 1), "someone who means to do nothing is free");
        actor.mind.intention = Some(IntentionStatus { goal: 0, method: MethodId(0), step: 0, steps: [BoundStep::Action(Action::Explore)].into(), last_step_at: a2_base::SimTime::ZERO, assumptions: [].into(), utility: 2000, started: a2_base::SimTime::ZERO, protected_until: a2_base::SimTime::ZERO, failures: 0, reasons: [].into() });
        assert_eq!((weighed(&actor, &mut content, 1999), weighed(&actor, &mut content, 2000)), (false, true));
        actor.mind.intention.as_mut().unwrap().steps = [BoundStep::Act(Act::LeaveParty)].into();
        assert!(!weighed(&actor, &mut content, 9000), "what the plan would do this instant is done first");
        // A promise that would come due before the time was up is kept clear of: here a meeting in ninety minutes, twenty minutes' walk away.
        let mut bound = at(600);
        bound.here.routes = vec![RouteStatus {fee:0, to: LocationId(1), minutes: 20 }];
        bound.map.places = vec![LocationId(0), LocationId(1)];
        let meeting = |start: u32| { let window = Window { start: a2_base::SimTime(start), end: a2_base::SimTime(start + 600) };
            CommitmentStatus { id: CommitmentId(0), proposer: PlayerId(1), recipient: PlayerId(0), proposal: Proposal::Meet { at: LocationId(1), window: window.clone() }, state: CommitmentState::Accepted,
                obligations: vec![ObligationStatus { player: PlayerId(0), duty: ObligationDuty::Attend, state: ObligationState::Pending }], offered_items: Vec::new(), window: Some(window), location: Some(LocationId(1)) } };
        // Ten in the morning of day 1 is minute 960 of the world.
        bound.time.day = 1;
        bound.commitments = vec![meeting(960 + 140)];
        assert!(!weighed(&bound, &mut content, 9000), "two hours and the walk would run past its start");
        bound.commitments = vec![meeting(960 + 141)];
        assert!(weighed(&bound, &mut content, 9000));
        // Where they promised to be, they keep it by staying: sleeping or taking their ease there breaks nothing, and walking off does.
        bound.commitments = vec![meeting(960 + 10)];
        bound.commitments[0].location = Some(LocationId(0));
        assert!(weighed(&bound, &mut content, 9000) && !weighed_to(&bound, &mut content, 9000, Action::Travel { to: LocationId(1) }));
        // A muster counts only those standing ready.
        bound.commitments[0].proposal = Proposal::RaidSignup { boss: BossId(0) };
        assert!(!weighed(&bound, &mut content, 9000));
        // Stress urges ease at any hour, and the evening adds its own pull.
        actor.me.stress = 10;
        let urge = |actor: &Observation, content: &mut Content| ease_urge(&subjective(actor, content), content, false);
        assert_eq!(urge(&actor, &mut content), 600);
        actor.time.minute_of_day = 1100;
        assert_eq!(urge(&actor, &mut content), 3600);
    }

    fn candidate(score: i32, acts: usize, minutes: Option<u16>) -> Candidate { Candidate { score, acts: vec![Act::Use { kind: ItemKindId(u16::try_from(score).unwrap()), grade: 1, on: None }; acts], action: minutes.map(|minutes| Action::Wait { minutes }) } }
    fn used(acts: &[Act]) -> Vec<u16> { acts.iter().map(|act| match act { Act::Use { kind, .. } => kind.0, other => panic!("not one of the test's acts: {other:?}") }).collect() }

    #[test]
    fn a_queued_guild_contribution_reduces_discretionary_purchase_money() {
        let content=fixtures::shelf_content();
        let mut scene=fixtures::Scene::new(content);
        scene.observers[0].me.col=10_000;
        let observed=scene.observation(PlayerId(0));
        let view=crate::view::AgentView::from_observation(&observed);
        let before=discretionary_col(&Deliberation::new(&view,&scene.content),&scene.content,&[]);
        assert!(before>=100,"the member has genuine surplus after personal reserves");
        let donation=Act::GivePurse {amount:100};
        assert_eq!(discretionary_col(&Deliberation::new(&view,&scene.content),&scene.content,&[donation]),before-100,
            "later purchases cannot spend money this turn already gives to the guild");
    }

    #[test]
    fn routine_purchases_require_room_in_the_observed_pack() {
        let content = fixtures::shelf_content();
        let mut scene = fixtures::Scene::new(content);
        let actor = &mut scene.observers[0].me;
        actor.col = 10_000;
        actor.pack.places = 6;
        actor.pack.used = 6;
        let observed = scene.observation(PlayerId(0));
        let view = crate::view::AgentView::from_observation(&observed);
        assert!(!crate::agent::actions::routine_purchase_available(&Deliberation::new(&view, &scene.content), &scene.content, &Act::Buy { vendor: VendorId(0), item: ItemKindId(2), qty: 1 }, &[]), "a missing remedy cannot begin a stack in a full pack");
    }

    #[test]
    fn purchases_share_room_and_merge_only_with_the_grade_sold() {
        let mut scene = fixtures::Scene::new(fixtures::shelf_content());
        let actor = &mut scene.observers[0].me;
        actor.col = 10_000;
        actor.pack.places = 6;
        actor.pack.used = 6;
        actor.larder.pantry = vec![Graded { kind: ItemKindId(2), grade: a2_content::making::PLAIN, qty: 1 }];
        let buy = |item, qty| Act::Buy { vendor: VendorId(0), item, qty };
        let fits = |scene: &fixtures::Scene, acts: &[Act]| {
            let observed = scene.observation(PlayerId(0));
            purchases_fit(&crate::view::AgentView::from_observation(&observed), &scene.content, acts)
        };
        assert!(fits(&scene, &[buy(ItemKindId(2), 2)]), "two bandages fit beside the held plain one");
        assert!(!fits(&scene, &[buy(ItemKindId(2), 3)]), "the fourth starts another place");
        assert!(!fits(&scene, &[buy(ItemKindId(2), 1), buy(ItemKindId(2), 2)]), "two purchases cannot reuse the same space inside a stack");
        scene.observers[0].me.larder.pantry[0].grade = 3;
        assert!(!fits(&scene, &[buy(ItemKindId(2), 1)]), "a plain purchase does not merge with a fine stack");
        scene.observers[0].me.pack.used = 5;
        assert!(!fits(&scene, &[buy(ItemKindId(2), 1), buy(ItemKindId(3), 1)]), "two missing remedies need two places");
        assert!(fits(&scene, &[buy(ItemKindId(0), 1)]));
        assert!(!fits(&scene, &[buy(ItemKindId(0), 2)]), "unique weapons each need one place");
        scene.content.apothecary.pack_places = 0;
        scene.observers[0].me.pack = PackStatus::default();
        assert!(fits(&scene, &[buy(ItemKindId(0), 2)]), "a pack with no capacity rule is unbounded");
    }

    #[test]
    fn rejecting_a_purchase_leaves_the_useful_action_available() {
        let mut scene = fixtures::Scene::new(fixtures::shelf_content());
        scene.observers[0].me.pack.places = 6;
        scene.observers[0].me.pack.used = 6;
        let observed = scene.observation(PlayerId(0));
        let view = crate::view::AgentView::from_observation(&observed);
        let travel = Action::Travel { to: LocationId(1) };
        let offered = vec![(crate::instrumentation::Stage::TreatmentChoice, Candidate { score: 26, acts: vec![Act::Buy { vendor: VendorId(0), item: ItemKindId(2), qty: 1 }], action: None }),
            (crate::instrumentation::Stage::LifeChoice, Candidate { score: 20, acts: Vec::new(), action: Some(travel.clone()) })];
        let (acts, action) = choose_counted(offered, 8, 10_000, true, |act| cost(&view, act), |_,_,_|0, |_,_|0,
            |chosen, candidate| purchases_fit(&view, &scene.content, chosen.iter().chain(candidate)), None);
        assert!(acts.is_empty());
        assert_eq!(action, Some(travel));
    }

    #[test]
    fn purchase_room_counts_bulk_conversion_and_the_towns_food_grade() {
        let mut content = fixtures::materials_pack();
        content.apothecary.pack_places = 6;
        content.household.places.stock = 20;
        content.household.places.stack = 10;
        let table = fixtures::fixture::lay(&mut content);
        let mut scene = fixtures::Scene::new(content);
        let actor = &mut scene.observers[0].me;
        actor.pack.places = 6;
        actor.pack.used = 6;
        actor.making.stocks[a2_base::Stock::Metal.index()] = 16;
        actor.larder.pantry = vec![Graded { kind: table.chowder, grade: 3, qty: 9 }];
        let fits = |scene: &fixtures::Scene, acts: &[Act]| {
            let observed = scene.observation(PlayerId(0));
            purchases_fit(&crate::view::AgentView::from_observation(&observed), &scene.content, acts)
        };
        let iron = Act::Buy { vendor: VendorId(0), item: fixtures::IRON, qty: 1 };
        assert!(fits(&scene, std::slice::from_ref(&iron)), "one iron item becomes four units of the held metal stock");
        assert!(!fits(&scene, &[iron.clone(), iron]), "two iron purchases cross the twenty-unit stock boundary");
        assert!(!fits(&scene, &[Act::BuyStock { vendor: VendorId(0), stock: a2_base::Stock::Metal, amount: 5 }]));
        let chowder = Act::Buy { vendor: table.tavern, item: table.chowder, qty: 1 };
        assert!(fits(&scene, std::slice::from_ref(&chowder)), "the house dish is sold at the town's house grade");
        scene.observers[0].me.larder.pantry[0].grade = 2;
        assert!(!fits(&scene, &[chowder]), "the house grade does not merge into a plain meal stack");
    }

    #[test]
    fn a_full_pack_cannot_bind_a_purchase_ahead_of_a_viable_journey() {
        let mut content = pack();
        content.apothecary.pack_places = 6;
        content.household.places.stack = 10;
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "Paper".into(), kind: ItemKind::Page, rarity: ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 1, sell_price: 0, weapon_type: None, armor_slot: None });
        content.verbs.push(a2_content::VerbDef { id: VerbId(2), name: "buy".into(), kind: a2_content::VerbKind::Act, resolver: "buy".into(), describe: String::new(), min_minutes: 0, max_minutes: 0, fatigue_per_hour: 0, learns: Vec::new(), chronicles: Vec::new() });
        let mut journey = content.methods[0].clone();
        journey.id = MethodId(1);
        content.methods[0].steps = vec![a2_content::StepDef { operator: a2_content::StepOperator::Verb(VerbId(2)), selector: None, argument: Some("page".into()), until: None }];
        content.methods.push(journey);
        content.goals[0].methods = vec![MethodId(0), MethodId(1)];
        let mut actor = view();
        actor.me.pack.places = 6;
        actor.me.pack.used = 6;
        actor.here.vendors = vec![VendorStatus { vendor: VendorId(0), stock: vec![VendorStock { kind: ItemKindId(0), buy_price: 1, sell_price: 0 }], buyback: Vec::new(), services: Vec::new() }];
        actor.me.pack.used = 0;
        actor.mind = crate::agent::fixtures::review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().expect("the purchase initially fits").method, MethodId(0));
        actor.me.pack.used = 6;
        actor.mind = crate::agent::fixtures::review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().expect("the journey remains viable").method, MethodId(1));
        assert_eq!(crate::agent::fixtures::decide(&actor, &content).action, Action::Travel { to: LocationId(1) });
    }

    #[test]
    fn everything_in_passing_is_done_most_pressing_first_and_one_thing_that_takes_time() {
        let free = |_: &Act| 0;
        assert_eq!(choose(Vec::new(), 8, 0, true, free), (Vec::new(), None));
        // All that is done in passing, in order of how much it matters; of what takes time, the one that matters most, and the first offered between equals.
        let (acts, action) = choose(vec![candidate(3, 1, None), candidate(9, 1, Some(2)), candidate(9, 1, Some(3)), candidate(20, 2, None), candidate(4, 1, Some(4))], 8, 0, true, free);
        assert_eq!((used(&acts), action), (vec![20, 20, 9, 3], Some(Action::Wait { minutes: 2 })));
        // Someone who follows another does only what is done in passing.
        let (acts, action) = choose(vec![candidate(3, 1, None), candidate(9, 1, Some(2))], 8, 0, false, free);
        assert_eq!((used(&acts), action), (vec![3], None));
        // What does not fit the turn is passed over, and what the purse does not cover.
        let (acts, action) = choose(vec![candidate(9, 3, Some(1)), candidate(5, 2, Some(2)), candidate(2, 1, None)], 2, 0, true, free);
        assert_eq!((used(&acts), action), (vec![5, 5], Some(Action::Wait { minutes: 2 })));
        let (acts, _) = choose(vec![candidate(9, 1, None), candidate(5, 1, None), candidate(2, 1, None)], 8, 12, true, |act| u64::from(used(std::slice::from_ref(act))[0]));
        assert_eq!(used(&acts), [9, 2], "nine and two are within twelve, and five more would not be");
    }

    #[test]
    fn daily_life_asks_nothing_of_anyone_yet() {
        let mut content = pack();
        let actor = view();
        let mut acts = vec![Act::LeaveParty];
        assert_eq!(upkeep(&Deliberation::new(&subjective(&actor, &mut content), &content), &content, &mut acts, true), None);
        assert_eq!(acts, [Act::LeaveParty]);
    }
}

#[cfg(test)]
mod fixtures;

#[cfg(test)]
mod patronage_tests;
