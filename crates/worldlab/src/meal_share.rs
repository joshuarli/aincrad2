//! Where the food people ate came from. Read from the passive capture's record of each
//! serving at the moment it was eaten: the capture follows a pantry's contents back to the
//! shop, the cook or the finding, and nothing here asks the lot system, which follows only
//! some goods and stops at its bounds. A serving the capture cannot follow is counted as
//! of unknown maker, never dropped and never guessed at.
use super::*;
use a2_base::ids::{ItemKindId, PlayerId};
use a2_content::{ItemKind, runtime::SkillName};
use a2_sim::tuning_trace::{EatenFrom, TuningEvent};
use serde_json::{json, Value};

const DAY: u32 = a2_base::time::MINUTES_PER_DAY;
const WEEK: u32 = 7 * DAY;

/// What a serving of food was, for the share of meals that people cooked. Drinks are not
/// servings of food and are counted apart.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
/// A fresh meal is a dish cooked for a sitting (it neither keeps nor is a found favourite) by a
/// person, the eater or another; every other dish is classed by where it came from. Food that
/// keeps is one class whoever made it: a person who bakes hardtack has not served a meal.
enum Serving { CookedByEater, CookedByOther, BoughtCooked, Supplied, MakerUnknown, Nonperishable, Raw, Favourite }
const SERVINGS: [(Serving, &str); 8] = [
    (Serving::CookedByEater, "cooked-by-eater"), (Serving::CookedByOther, "cooked-by-other"),
    (Serving::BoughtCooked, "bought-cooked"), (Serving::Supplied, "starting-stock-or-loot-or-found"),
    (Serving::MakerUnknown, "maker-unknown"), (Serving::Nonperishable, "food-that-keeps"),
    (Serving::Raw, "raw-ingredient"), (Serving::Favourite, "epic-favourite"),
];
const DRINKS: [&str; 3] = ["bought", "made", "other"];

enum Class { Food(Serving), Drink(usize) }

/// Servings eaten in a window, by what they were. `traded` counts the cooked-by-other
/// servings that changed hands in a paid exchange; the rest were given or shared. `served`
/// counts the dishes sold at a counter, by the kind of counter (house, stall, bar),
/// `served_drinks` the drinks poured at one and `mixed_drinks` those of them mixed to order;
/// `fed_by_others` is who ate a fresh meal another person cooked.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(super) struct Tally { servings: [u64; 8], traded: u64, drinks: [u64; 3], served: [u64; 3], served_drinks: u64, mixed_drinks: u64, fed_by_others: BTreeSet<PlayerId> }

impl Tally {
    fn count(&self, serving: Serving) -> u64 { self.servings[serving as usize] }
    /// Every serving of food eaten, drinks excluded.
    pub(super) fn food(&self) -> u64 { self.servings.iter().sum() }
    /// Fresh meals: dishes a person cooked for a sitting, whoever ate them.
    pub(super) fn fresh_meals(&self) -> u64 { self.count(Serving::CookedByEater) + self.count(Serving::CookedByOther) }
    /// Fresh meals cooked by someone other than the person who ate them.
    pub(super) fn cooked_by_other(&self) -> u64 { self.count(Serving::CookedByOther) }
    /// Dishes sold at counters of every kind.
    pub(super) fn served_meals(&self) -> u64 { self.served.iter().sum() }
    /// Drinks poured at a counter, and every drink drunk.
    pub(super) fn counter_drinks(&self) -> (u64, u64) { (self.served_drinks, self.drinks.iter().sum()) }
    /// Drinks mixed to order at a counter, and every drink poured at one.
    pub(super) fn mixed_drinks(&self) -> (u64, u64) { (self.mixed_drinks, self.served_drinks) }
    /// How many people ate a fresh meal someone else cooked.
    pub(super) fn people_fed_by_others(&self) -> u64 { self.fed_by_others.len() as u64 }
    pub(super) fn json(&self) -> Value {
        let by: serde_json::Map<String, Value> = SERVINGS.iter().map(|(serving, name)| ((*name).to_owned(), json!(self.count(*serving)))).collect();
        let drinks: serde_json::Map<String, Value> = DRINKS.iter().enumerate().map(|(index, name)| ((*name).to_owned(), json!(self.drinks[index]))).collect();
        let served: serde_json::Map<String, Value> = a2_protocol::CounterKind::ALL.iter().map(|kind| (kind.name().to_owned(), json!(self.served[*kind as usize]))).collect();
        json!({"servings_of_food": self.food(), "by_source": by, "cooked_by_other_traded": self.traded,
            "fresh_meals": self.fresh_meals(), "other_fed_share": share(self.cooked_by_other(), self.fresh_meals()), "people_fed_by_others": self.people_fed_by_others(),
            "drinks": drinks, "served_at_counters": served, "drinks_over_a_counter": share(self.served_drinks, self.drinks.iter().sum()),
            "drinks_mixed_to_order": share(self.mixed_drinks, self.served_drinks)})
    }
}

fn classify(world: &World, player: PlayerId, item: ItemKindId, from: EatenFrom) -> Option<Class> {
    let content = &world.content;
    Some(match content.items.get(item.index())?.kind {
        ItemKind::Ingredient => Class::Food(Serving::Raw),
        ItemKind::Drink => Class::Drink(match from { EatenFrom::Bought => 0, EatenFrom::Cooked { .. } => 1, _ => 2 }),
        ItemKind::Food if content.dishes.iter().any(|dish| dish.item == item && dish.genuine) => Class::Food(Serving::Favourite),
        ItemKind::Food if content.nonperishable(item) => Class::Food(Serving::Nonperishable),
        ItemKind::Food => Class::Food(match from {
            EatenFrom::Bought => Serving::BoughtCooked,
            EatenFrom::Cooked { by, .. } if by == player => Serving::CookedByEater,
            EatenFrom::Cooked { .. } => Serving::CookedByOther,
            EatenFrom::Birth | EatenFrom::Dropped | EatenFrom::Found | EatenFrom::Quest => Serving::Supplied,
            EatenFrom::Unknown => Serving::MakerUnknown,
        }),
        _ => return None,
    })
}

/// What was eaten in the window after `start` and up to `end`, in minutes.
pub(super) fn window(world: &World, events: &[TuningEvent], start: u32, end: u32) -> Tally {
    let mut tally = Tally::default();
    for event in events {
        if let TuningEvent::Served { time, item, counter, mixed, .. } = event && time.0 > start && time.0 <= end {
            match world.content.items.get(item.index()).map(|def| def.kind) {
                Some(ItemKind::Drink) => { tally.served_drinks += 1; tally.mixed_drinks += u64::from(*mixed); },
                Some(_) => tally.served[*counter as usize] += 1,
                None => {},
            }
            continue;
        }
        let TuningEvent::Eaten { time, player, item, qty, from, .. } = event else { continue };
        if time.0 <= start || time.0 > end { continue; }
        match classify(world, *player, *item, *from) {
            Some(Class::Food(serving)) => {
                tally.servings[serving as usize] += u64::from(*qty);
                if serving == Serving::CookedByOther { tally.fed_by_others.insert(*player); }
                if serving == Serving::CookedByOther && matches!(from, EatenFrom::Cooked { traded: true, .. }) { tally.traded += u64::from(*qty); }
            },
            Some(Class::Drink(index)) => tally.drinks[index] += u64::from(*qty),
            None => {},
        }
    }
    tally
}

/// Whether a capture that began at `trace_from` saw every minute of a window starting at `start`.
pub(super) fn covers(trace_from: Option<u32>, start: u32) -> bool { trace_from.is_some_and(|from| from <= start) }

fn share(numerator: u64, denominator: u64) -> Value {
    if denominator == 0 { return json!({"numerator": numerator, "denominator": 0, "value_milli": null}); }
    let (n, d) = (i64::try_from(numerator).expect("count fits"), i64::try_from(denominator).expect("count fits"));
    let value=i64::try_from((i128::from(n)*1000).div_euclid(i128::from(d))).expect("meal share fits");
    json!({"numerator": numerator, "denominator": denominator, "value_milli": value})
}

/// People with the cooking skill slotted (or the career that slots it), by the place they
/// stood in at the horizon, and how far their proficiency has come.
fn cooks(world: &World) -> Value {
    let Some(skill) = world.content.runtime.skill(SkillName::Cooking) else { return json!({"available": false, "reason": "pack has no cooking skill"}); };
    let living: Vec<_> = world.players.iter().filter(|player| player.is_alive()).collect();
    let mut by_place = BTreeMap::<String, u64>::new();
    let mut proficiency = Vec::new();
    for player in &living {
        if !super::marker_economy::has_skill(world, player, skill) { continue; }
        let place = if world.content.town(player.body.location).is_some() { format!("town-{}", player.body.location.0) } else { "afield".to_owned() };
        *by_place.entry(place).or_default() += 1;
        proficiency.push(i64::from(player.proficiency.get(&skill).map_or(0, |held| held.get())));
    }
    let ever = living.iter().filter(|player| player.proficiency.get(&skill).is_some_and(|held| held.get() > 0)).count();
    json!({"available": true, "living": living.len(), "with_skill_slotted": proficiency.len(), "with_any_proficiency": ever,
        "slotted_by_place_at_horizon": by_place, "slotted_proficiency_permille": {"median": statistics::median(&proficiency), "max": proficiency.iter().max()},
        "cohort": "living at the horizon; slotted or the corresponding career"})
}

/// The counters standing at the horizon, by kind and by the place they stand, and what they
/// have served and taken since they opened.
fn counters(world: &World) -> Value {
    let mut by_kind = BTreeMap::<&str, u64>::new();
    let mut by_place = BTreeMap::<String, u64>::new();
    let (mut served, mut takings) = (0u64, 0u64);
    for counter in world.players.iter().filter(|player| player.is_alive()).filter_map(|player| player.counter.as_ref()) {
        *by_kind.entry(counter.kind.name()).or_default() += 1;
        *by_place.entry(format!("place-{}", counter.at.0)).or_default() += 1;
        served += u64::from(counter.tally.served); takings += u64::from(counter.tally.takings);
    }
    json!({"standing": by_kind.values().sum::<u64>(), "by_kind": by_kind, "by_place": by_place, "served_since_opened": served, "takings_since_opened": takings,
        "cohort": "counters kept by the living at the horizon"})
}

/// Living people who hold nothing to eat (no dish and no ingredient) in a saved world.
fn empty_pantries(world: &World, day: u32) -> Value {
    let living: Vec<_> = world.players.iter().filter(|player| player.is_alive()).collect();
    let empty = living.iter().filter(|player| !player.larder.pantry.iter().any(|held| matches!(world.content.items[held.kind.index()].kind, ItemKind::Food | ItemKind::Ingredient))).count();
    let mut row = share(empty as u64, living.len() as u64);
    row["day"] = json!(day);
    row
}

/// Whether people were fed. The larder counts, for each person, the days they lived and the
/// days that ended after a proper meal; a person who is hungry at a checkpoint holds the
/// hungry condition. This is the adequacy reading (hunger, not literal starvation).
fn hunger(world: &World, days: &[(u32, World)]) -> Value {
    let (lived, fed) = world.players.iter().fold((0u64, 0u64), |(lived, fed), player| (lived + u64::from(player.larder.tally.days), fed + u64::from(player.larder.tally.fed_days)));
    let hungry_condition = |world: &World| world.content.conditions.iter().find(|condition| condition.name == "hungry").map(|condition| condition.id);
    let hungry_at = |world: &World| -> Value {
        let Some(hungry) = hungry_condition(world) else { return json!({"available": false}); };
        let living: Vec<_> = world.players.iter().filter(|player| player.is_alive()).collect();
        share(living.iter().filter(|player| player.conditions.iter().any(|held| held.kind == hungry)).count() as u64, living.len() as u64)
    };
    json!({"person_days_lived": lived, "person_days_ended_fed": fed, "fed_share": share(fed, lived),
        "hungry_at_horizon": hungry_at(world),
        "hungry_by_checkpoint_day": days.iter().map(|(day, snapshot)| { let mut row = hungry_at(snapshot); row["day"] = json!(day); row }).collect::<Vec<_>>(),
        "cohort": "every initial person, casualties included, for person-days; the living for the checkpoints"})
}

/// Who is hungry in a world, and what stands between them and a meal: where they are, what
/// they hold and what they can pay. A reading for working out why, not a marker.
fn hungry_profile(world: &World) -> Value {
    let content = &world.content;
    let Some(hungry) = content.conditions.iter().find(|condition| condition.name == "hungry").map(|condition| condition.id) else { return json!({"available": false}); };
    let mut rows = BTreeMap::<&str, u64>::new();
    let mut wallets = Vec::new();
    for player in world.players.iter().filter(|player| player.is_alive() && player.conditions.iter().any(|held| held.kind == hungry)) {
        let place = &content.locations[player.body.location.index()];
        *rows.entry(if place.safe { "in a safe place" } else if place.kind == a2_content::LocationKind::Field { "in a field" } else { "in a labyrinth or boss room" }).or_default() += 1;
        let holds = |pick: &dyn Fn(ItemKindId) -> bool| player.larder.pantry.iter().any(|held| pick(held.kind));
        if holds(&|kind| content.nonperishable(kind)) { *rows.entry("holding food that keeps").or_default() += 1; }
        if holds(&|kind| content.items[kind.index()].kind == ItemKind::Ingredient) { *rows.entry("holding some ingredient").or_default() += 1; }
        if player.party.is_some() { *rows.entry("in a party").or_default() += 1; }
        if world.time.day() < player.nerve.course.unfed_until { *rows.entry("refusing food").or_default() += 1; }
        wallets.push(i64::from(player.wallet));
    }
    json!({"hungry": wallets.len(), "first_ids": world.players.iter().filter(|player| player.is_alive() && player.conditions.iter().any(|held| held.kind == hungry) && content.locations[player.body.location.index()].safe).map(|player| player.id.0).take(8).collect::<Vec<_>>(), "by_state": rows, "wallet_median": statistics::median(&wallets), "wallet_below_20": wallets.iter().filter(|wallet| **wallet < 20).count()})
}

/// The carry rule over a run: cooked servings held by anyone who is not seated at a table
/// they were served at, counted in the final world and in each daily checkpoint (all of
/// which should be none), the servings lost uneaten, and the departures from a safe place with
/// their share of ones made fed and ones made with food that keeps packed.
fn carry(world: &World, days: &[(u32, World)]) -> Value {
    let outside = |world: &World| world.players.iter().filter(|player| world.cooked_held(player.id) > 0 && player.larder.sitting.is_none()).count();
    let held_afield = |world: &World| world.players.iter().filter(|player| world.cooked_held(player.id) > 0 && !world.content.locations[player.body.location.index()].safe).count();
    let tally = |pick: &dyn Fn(&a2_sim::life::Tally) -> u16| world.players.iter().map(|player| u64::from(pick(&player.larder.tally))).sum::<u64>();
    let (departures, fed, packed) = (tally(&|t| t.departures), tally(&|t| t.departed_fed), tally(&|t| t.departed_packed));
    json!({"cooked_servings_held_outside_a_sitting": {"final": outside(world), "checkpoints": days.iter().map(|(day, snapshot)| json!({"day": day, "count": outside(snapshot)})).collect::<Vec<_>>(),
            "worst": days.iter().map(|(_, snapshot)| outside(snapshot)).chain(std::iter::once(outside(world))).max()},
        "people_holding_a_cooked_serving_at_a_fire_in_the_wild": held_afield(world),
        "cooked_servings_lost_uneaten": tally(&|t| t.wasted),
        "departures": {"count": departures, "fed": share(fed, departures), "carrying_food_that_keeps": share(packed, departures)}})
}

/// Meals served at another's table: the hosted meals (a host's own cooking, offered, agreed to
/// and eaten there; a meal the host owed the guest is told as returned), the guests who sat down
/// to one more than once (to anyone's, and to the same host's), and the meals laid at guild hall
/// tables from a member's pot. Hosted meals are read from their chronicle entries; every count is
/// over the whole run, the dead included.
fn tables(world: &World) -> Value {
    use a2_content::runtime::ChronicleName;
    let tally = |pick: &dyn Fn(&a2_sim::life::Tally) -> u16| world.players.iter().map(|player| u64::from(pick(&player.larder.tally))).sum::<u64>();
    let people = |pick: &dyn Fn(&a2_sim::life::Tally) -> bool| world.players.iter().filter(|player| pick(&player.larder.tally)).count();
    let (hosted_kind, returned_kind) = (world.content.runtime.chronicle(ChronicleName::HostedMeal), world.content.runtime.chronicle(ChronicleName::MealReturned));
    let mut pairs = BTreeMap::<(u32, u32), u64>::new();
    let mut returned = 0u64;
    for event in world.chronicle.iter().filter(|event| Some(event.kind) == hosted_kind || Some(event.kind) == returned_kind) {
        returned += u64::from(Some(event.kind) == returned_kind);
        if let [host, guest, ..] = event.actors.as_slice() { *pairs.entry((host.0, guest.0)).or_default() += 1; }
    }
    json!({"hosted_meals": tally(&|t| t.hosted), "hosted_meals_told": pairs.values().sum::<u64>(), "meals_returned": returned,
        "hosts": people(&|t| t.hosted > 0), "guests": people(&|t| t.guested > 0), "guests_hosted_twice_or_more": people(&|t| t.guested >= 2),
        "pairs_hosted_twice_or_more": pairs.values().filter(|count| **count >= 2).count(),
        "hall_meals": tally(&|t| t.hall_meals), "people_fed_at_a_hall_table": people(&|t| t.hall_meals > 0)})
}

/// Food time: of the waking actor-minutes the capture observed (every episode but sleep and bed
/// rest, travel and waiting included), the share spent cooking. Eating, buying the makings and
/// sitting down to a served meal take no time of their own here, and nobody queues for a fire.
fn food_time(world: &World, events: &[TuningEvent]) -> Value {
    let mut closed = std::collections::BTreeSet::new();
    let (mut cooking, mut waking) = (0u64, 0u64);
    let mut count = |action: &a2_protocol::Action, minutes: u32| {
        if matches!(action, a2_protocol::Action::Rest { .. } | a2_protocol::Action::RestToHeal { .. }) { return; }
        waking += u64::from(minutes);
        if let a2_protocol::Action::Make { recipe, .. } = action && world.content.recipes.get(recipe.index()).is_some_and(|recipe| matches!(recipe.makes, a2_content::Made::Item(kind) if world.content.items[kind.index()].kind == ItemKind::Food)) {
            cooking += u64::from(minutes);
        }
    };
    for event in events {
        if let TuningEvent::Episode { player, episode, action, observed_from, end, .. } = event {
            closed.insert((*player, *episode));
            count(action, end.0.saturating_sub(observed_from.0));
        }
    }
    for event in events {
        if let TuningEvent::EpisodeStarted { player, episode, action, observed_from, planned_end, .. } = event && !closed.contains(&(*player, *episode)) {
            count(action, world.time.0.min(planned_end.0).saturating_sub(observed_from.0));
        }
    }
    json!({"cooking_minutes": cooking, "waking_actor_minutes": waking, "share": share(cooking, waking),
        "cohort": "every captured actor episode but sleep and bed rest"})
}

/// Where col came from and went, as the world's ledger counts it, and food's part in it over the
/// capture: what food takes out of the world (makings and any dish bought from shops, the hours
/// of a fire spent cooking, stalls' pitches) and what it passes between people (dishes and drinks
/// paid for at counters, food and ingredients sold by exchange). A payment at a counter is a
/// transfer, not a sink. `held_by_people` is all the col in the world, the dead's estates included.
fn money(world: &World, events: &[TuningEvent]) -> Value {
    use a2_sim::ledger::{MoneySink, MoneySource};
    let sources: BTreeMap<_, _> = MoneySource::ALL.iter().map(|source| (source.name(), world.ledger.money_sources[*source as usize])).collect();
    let sinks: BTreeMap<_, _> = MoneySink::ALL.iter().map(|sink| (sink.name(), world.ledger.money_sinks[*sink as usize])).collect();
    let held = world.ledger_holdings();
    let removed: u64 = sinks.values().sum();
    let col = super::marker_economy::food_col(world, events, None);
    let fees = u64::try_from(col.kitchens + col.pitches).expect("fees are paid, never refunded");
    let food_removed = sinks["food"] + fees;
    let exchanged = super::marker_economy::food_exchanges(world, None);
    json!({"sources": sources, "sinks": sinks, "held_by_people": held.col, "held_in_dead_estates": held.estates_col,
        "food_sink_share_of_all_sinks": share(sinks["food"], removed), "drink_sink_share_of_all_sinks": share(sinks["drink"], removed),
        "food": {"removed": {"shop_makings_and_food": sinks["food"], "cooking_fees": col.kitchens, "stall_pitches": col.pitches, "total": food_removed, "share_of_all_sinks": share(food_removed, removed)},
            "passed_between_people": {"dishes_at_counters": col.counter_dishes, "drinks_at_counters": col.counter_drinks, "food_and_ingredients_by_exchange": exchanged},
            "coverage": "shop makings are the whole run's ledger; fees and counter payments are the capture's, from its start; exchanges are every one met in the run"}})
}

pub(super) fn report(world: &World, events: Option<&[TuningEvent]>, trace_from: Option<u32>, days: &[(u32, World)]) -> Result<Value> {
    let Some(events) = events else { return Ok(json!({"available": false, "reason": "run has no passive tuning capture"})); };
    let Some(from) = trace_from else { return Ok(json!({"available": false, "reason": "capture start unknown"})); };
    let horizon = world.time.0;
    let whole = window(world, events, 0, horizon);
    let weeks: Vec<_> = (0..horizon.div_ceil(WEEK)).map(|week| {
        let through=(u64::from(week)+1)*u64::from(WEEK);
        let (start,end)=(week*WEEK,u32::try_from(through.min(u64::from(horizon))).expect("week endpoint fits horizon"));
        let tally = window(world, events, start, end);
        let mut row = tally.json();
        row["from_day"] = json!(start / DAY); row["through_day"] = json!(end / DAY);
        row["covered"] = json!(covers(trace_from, start));
        row["fresh_meal_share"] = share(tally.fresh_meals(), tally.food());
        row
    }).collect();
    // Trailing seven-day readings on the days the ramp names; a run that ended earlier has no reading.
    let ramp: Vec<_> = [7u32, 14, 30, 60, 90, 120, 150, 180].iter().map(|&day| {
        let end = day * DAY;
        if horizon < end { return json!({"day": day, "status": "unobserved", "reason": "the run ended before the day"}); }
        let start = end - WEEK;
        if !covers(trace_from, start) { return json!({"day": day, "status": "unobserved", "reason": "the capture began after the window opened"}); }
        let tally = window(world, events, start, end);
        let mut row = tally.json();
        row["day"] = json!(day); row["status"] = json!("observed");
        row["fresh_meal_share"] = share(tally.fresh_meals(), tally.food());
        row
    }).collect();
    let labor = super::subsystem_health::labor(world, Some(events))?;
    let minutes: u64 = labor["work_minutes_by_activity"].as_object().map_or(0, |rows| rows.values().filter_map(Value::as_u64).sum());
    let cooking = labor["work_minutes_by_activity"]["cooking"].as_u64().unwrap_or(0);
    Ok(json!({
        "available": true,
        "definition": "servings of food eaten (drinks excluded) by where the serving came from at the moment it was eaten; fresh_meals is cooked-by-eater plus cooked-by-other, dishes a person cooked for a sitting, over every serving of food, food that keeps (whoever made it), raw ingredients and epic favourites included; a cooked serving is held only at the sitting it was cooked or served for, so every cooked serving eaten was eaten at a table (see carry for the check)",
        "coverage": {"capture_from_minute": from, "to_minute": horizon},
        "whole_capture": whole.json(), "fresh_meal_share": share(whole.fresh_meals(), whole.food()),
        "weeks": weeks, "ramp": ramp, "cooks": cooks(world), "hunger": hunger(world, days), "money": money(world, events), "carry": carry(world, days), "hungry_profile": {"final": hungry_profile(world), "checkpoints": days.iter().filter(|(day, _)| day % 7 == 0).map(|(day, snapshot)| json!({"day": day, "profile": hungry_profile(snapshot)})).collect::<Vec<_>>()},
        "empty_pantries": days.iter().map(|(day, snapshot)| empty_pantries(snapshot, *day)).collect::<Vec<_>>(),
        "cooking_time": {"cooking_minutes": cooking, "observed_actor_minutes": minutes, "share": share(cooking, minutes),
            "cohort": "every captured actor episode, travel and waiting included"},
        "food_time": food_time(world, events), "tables": tables(world),
        "counters": counters(world),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::SimTime;
    #[test]
    fn meal_shares_preserve_wide_counter_products_and_unsigned_empty_counts() {
        let count=u64::try_from(i64::MAX).unwrap();
        assert_eq!(share(count,count)["value_milli"],json!(1000));
        assert_eq!(share(count/2,count)["value_milli"],json!(499));
        let empty=share(u64::MAX,0);
        assert_eq!(empty["numerator"],json!(u64::MAX));
        assert_eq!(empty["value_milli"],Value::Null);
    }
    fn world() -> World {
        let mut content = crate::test_support::content().clone();
        content.population.count = 10; content.population.cast = false;
        World::new(&content, &a2_battle::BattlePack::default(), 1)
    }
    #[test]
    #[ignore="Full u32 horizon creates 426089 weekly JSON rows (~1 GB); run once as targeted verification"]
    fn full_u32_horizon_keeps_the_partial_last_meal_week_and_inclusive_endpoint() {
        let mut world=world();world.time=SimTime(u32::MAX);
        let raw=world.content.items.iter().find(|item|item.kind==ItemKind::Ingredient).unwrap().id;
        let last_start=(u32::MAX/WEEK)*WEEK;
        let events=[eaten(&world,last_start,0,raw,EatenFrom::Birth),eaten(&world,u32::MAX,0,raw,EatenFrom::Birth)];
        let value=report(&world,Some(&events),Some(0),&[]).unwrap();
        let weeks=value["weeks"].as_array().unwrap();
        assert_eq!(weeks.len(),usize::try_from(u32::MAX.div_ceil(WEEK)).unwrap());
        let last=weeks.last().unwrap();
        assert_eq!(last["from_day"],json!(last_start/DAY));
        assert_eq!(last["through_day"],json!(u32::MAX/DAY));
        assert_eq!(last["covered"],json!(true));
        assert_eq!(last["servings_of_food"],json!(1));
        assert_eq!(weeks[weeks.len()-2]["servings_of_food"],json!(1));
        assert_eq!(value["whole_capture"]["servings_of_food"],json!(2));
        assert_eq!(value["coverage"]["to_minute"],json!(u32::MAX));
    }

    fn plain_dish(world: &World) -> ItemKindId {
        world.content.dishes.iter().find(|dish| world.content.cooked_dish(dish.item)).expect("a dish cooked for a sitting").item
    }
    fn eaten(world: &World, time: u32, player: u32, item: ItemKindId, from: EatenFrom) -> TuningEvent {
        TuningEvent::Eaten { time: SimTime(time), player: PlayerId(player), location: world.players[player as usize].body.location, item, grade: 2, qty: 1, from }
    }
    #[test]
    fn a_serving_is_classed_by_where_it_came_from_and_who_ate_it() {
        let world = world(); let dish = plain_dish(&world);
        let events = vec![
            eaten(&world, 10, 0, dish, EatenFrom::Cooked { by: PlayerId(0), traded: false }),
            eaten(&world, 20, 0, dish, EatenFrom::Cooked { by: PlayerId(1), traded: true }),
            eaten(&world, 30, 0, dish, EatenFrom::Bought),
            eaten(&world, 40, 0, dish, EatenFrom::Unknown),
            eaten(&world, 50, 0, dish, EatenFrom::Birth),
        ];
        let tally = window(&world, &events, 0, 100);
        assert_eq!((tally.count(Serving::CookedByEater), tally.count(Serving::CookedByOther), tally.traded), (1, 1, 1));
        assert_eq!((tally.count(Serving::BoughtCooked), tally.count(Serving::MakerUnknown), tally.count(Serving::Supplied)), (1, 1, 1));
        assert_eq!((tally.fresh_meals(), tally.food()), (2, 5));
    }
    #[test]
    fn food_that_keeps_is_never_a_fresh_meal_whoever_made_it() {
        let world = world();
        let ration = world.content.dishes.iter().find(|dish| dish.keeps).expect("a dish that keeps").item;
        let dish = plain_dish(&world);
        let events = vec![
            eaten(&world, 10, 0, ration, EatenFrom::Cooked { by: PlayerId(0), traded: false }),
            eaten(&world, 20, 0, ration, EatenFrom::Cooked { by: PlayerId(1), traded: true }),
            eaten(&world, 30, 0, ration, EatenFrom::Birth),
            eaten(&world, 40, 0, dish, EatenFrom::Cooked { by: PlayerId(0), traded: false }),
        ];
        let tally = window(&world, &events, 0, 100);
        assert_eq!(tally.count(Serving::Nonperishable), 3, "made by the eater, by another or supplied, it is food that keeps");
        assert_eq!((tally.fresh_meals(), tally.food(), tally.traded), (1, 4, 0));
    }
    #[test]
    fn raw_food_favourites_and_drinks_are_kept_apart_from_cooked_meals() {
        let world = world();
        let raw = world.content.items.iter().find(|item| item.kind == ItemKind::Ingredient).expect("an ingredient").id;
        let drink = world.content.items.iter().find(|item| item.kind == ItemKind::Drink).expect("a drink").id;
        let mut events = vec![eaten(&world, 10, 0, raw, EatenFrom::Bought), eaten(&world, 20, 0, drink, EatenFrom::Bought), eaten(&world, 30, 0, drink, EatenFrom::Cooked { by: PlayerId(2), traded: false })];
        if let Some(favourite) = world.content.dishes.iter().find(|dish| dish.genuine) { events.push(eaten(&world, 40, 0, favourite.item, EatenFrom::Cooked { by: PlayerId(0), traded: false })); }
        let tally = window(&world, &events, 0, 100);
        assert_eq!(tally.count(Serving::Raw), 1);
        assert_eq!(tally.drinks, [1, 1, 0]);
        assert_eq!(tally.fresh_meals(), 0, "a favourite is found food whoever is named as its cook");
        assert_eq!(tally.food(), 1 + u64::from(world.content.dishes.iter().any(|dish| dish.genuine)));
    }
    #[test]
    fn a_meal_served_at_a_counter_is_another_cooks_and_is_counted_by_its_counter_and_a_drink_poured_apart() {
        let world = world(); let dish = plain_dish(&world);
        let drink = world.content.items.iter().find(|item| item.kind == ItemKind::Drink).expect("a drink").id;
        let served = |time: u32, item: ItemKindId, counter: a2_protocol::CounterKind| TuningEvent::Served { time: SimTime(time), keeper: PlayerId(1), diner: PlayerId(0), location: world.players[0].body.location, item, grade: 2, price: 4, counter, mixed: false };
        let events = vec![
            served(10, dish, a2_protocol::CounterKind::Stall), eaten(&world, 10, 0, dish, EatenFrom::Cooked { by: PlayerId(1), traded: true }),
            served(20, dish, a2_protocol::CounterKind::House), eaten(&world, 20, 2, dish, EatenFrom::Cooked { by: PlayerId(1), traded: true }),
            eaten(&world, 30, 0, dish, EatenFrom::Cooked { by: PlayerId(0), traded: false }),
            served(40, drink, a2_protocol::CounterKind::Bar), eaten(&world, 40, 0, drink, EatenFrom::Cooked { by: PlayerId(1), traded: true }),
            eaten(&world, 50, 0, drink, EatenFrom::Bought),
        ];
        let tally = window(&world, &events, 0, 100);
        assert_eq!((tally.cooked_by_other(), tally.fresh_meals(), tally.people_fed_by_others()), (2, 3, 2), "two people fed by another's cooking, of three fresh meals");
        assert_eq!((tally.served_meals(), tally.counter_drinks()), (2, (1, 2)), "two dishes over counters; one drink of two poured at one");
        assert_eq!(tally.json()["served_at_counters"], json!({"house": 1, "stall": 1, "bar": 0}));
        assert_eq!(tally.json()["other_fed_share"]["value_milli"], json!(666));
    }
    #[test]
    fn a_window_takes_what_was_eaten_after_its_start_up_to_its_end() {
        let world = world(); let dish = plain_dish(&world);
        let events = vec![eaten(&world, 100, 0, dish, EatenFrom::Bought), eaten(&world, 101, 0, dish, EatenFrom::Bought), eaten(&world, 200, 0, dish, EatenFrom::Bought), eaten(&world, 201, 0, dish, EatenFrom::Bought)];
        assert_eq!(window(&world, &events, 100, 200).food(), 2);
    }
    #[test]
    fn a_capture_that_began_late_does_not_cover_an_earlier_window() {
        assert!(covers(Some(0), 0) && covers(Some(5), 10) && !covers(Some(11), 10) && !covers(None, 0));
    }
    #[test]
    fn a_run_that_ends_before_a_ramp_day_has_no_reading_for_it() {
        let mut world = world(); world.time = SimTime(10 * DAY);
        let value = report(&world, Some(&[]), Some(0), &[]).expect("report");
        let ramp = value["ramp"].as_array().expect("ramp rows");
        assert_eq!(ramp[0]["status"], "observed");
        assert_eq!(ramp[3]["day"], 60); assert_eq!(ramp[3]["status"], "unobserved");
    }
    #[test]
    fn a_cooked_serving_without_its_sitting_is_counted_and_a_departure_is_read_as_fed_or_packed() {
        let mut world = world();
        let cooked = world.content.dishes.iter().find(|dish| world.content.cooked_dish(dish.item)).expect("a cooked dish").item;
        world.add_graded(PlayerId(0), cooked, 2, 1, Some(a2_sim::ledger::Source::Birth)).unwrap();
        assert_eq!(carry(&world, &[])["cooked_servings_held_outside_a_sitting"]["final"], 0, "seated, it is not outside");
        world.players[0].larder.sitting = None;
        assert_eq!(carry(&world, &[])["cooked_servings_held_outside_a_sitting"]["final"], 1);
        world.players[0].larder.tally.departures = 4; world.players[0].larder.tally.departed_fed = 3; world.players[0].larder.tally.departed_packed = 1; world.players[0].larder.tally.wasted = 2;
        let reading = carry(&world, &[]);
        assert_eq!((reading["departures"]["fed"]["value_milli"].clone(), reading["departures"]["carrying_food_that_keeps"]["value_milli"].clone(), reading["cooked_servings_lost_uneaten"].clone()), (json!(750), json!(250), json!(2)));
    }
}
