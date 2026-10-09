//! Houses and tables: what meals served to others leave behind, read from a day's state and
//! the chronicle up to it. Every row here is a watch row.
use super::*;
use a2_content::runtime::ChronicleName;
use serde_json::{json, Value};

const TABLES: &str = "Houses and tables";
const ROWS: [&str; 4] = [
    "Cooks known by a named dish, and the diners served one",
    "Diners who are a house's regular, and the usuals served them",
    "Pairs who shared meals at a table and became friends, and meals returned",
    "Diners who left a house after a bad meal there, and rival houses",
];

fn missing(marker: &str, day: u32, reason: &str) -> Value {
    json!({"section":TABLES,"marker":marker,"day":day,"status":"unobserved","numerator":null,"denominator":null,"value_milli":null,"reason":reason})
}
fn fraction(marker: &str, day: u32, numerator: i64, denominator: i64) -> Value {
    if denominator <= 0 {
        let mut row = missing(marker, day, "zero denominator");
        row["numerator"] = json!(numerator); row["denominator"] = json!(denominator); return row;
    }
    json!({"section":TABLES,"marker":marker,"day":day,"status":"observed","numerator":numerator,"denominator":denominator,
        "value_milli":i64::try_from((i128::from(numerator) * 1000).div_euclid(i128::from(denominator))).expect("a table rate fits")})
}
fn count(marker: &str, day: u32, value: usize) -> Value { fraction(marker, day, i64::try_from(value).expect("a count fits"), 1) }

/// The events of a kind the chronicle holds up to the day's state.
fn told(world: &World, name: ChronicleName) -> Vec<&a2_sim::ChronicleEvent> {
    let Some(kind) = world.content.runtime.chronicle(name) else { return Vec::new(); };
    world.chronicle.iter().filter(|event| event.kind == kind && event.time <= world.time).collect()
}

/// The living whose cooking is called by their name, and what the chronicle says of named
/// dishes up to the day: dishes named, named dishes served, and how many different diners were
/// served one and by how many cooks.
fn named_dishes(world: &World, day: u32) -> Value {
    let cooks = world.players.iter().filter(|player| player.is_alive() && player.larder.signature.is_some()).count();
    let meals = told(world, ChronicleName::SignatureMeal);
    let diners: BTreeSet<PlayerId> = meals.iter().filter_map(|event| event.actors.get(1).copied()).collect();
    let serving: BTreeSet<PlayerId> = meals.iter().filter_map(|event| event.actors.first().copied()).collect();
    let mut row = count(ROWS[0], day, cooks);
    row["details"] = json!({"living_cooks_with_a_named_dish": cooks, "dishes_named": told(world, ChronicleName::SignatureDish).len(), "named_dishes_served": meals.len(),
        "diners_served_a_named_dish": diners.len(), "cooks_who_served_their_named_dish": serving.len(),
        "meaning": "living people whose cooking is called by a dish's name (praised enough by diners they served at a counter or table); the details count the signature-dish and signature-meal entries to the day"});
    row
}

/// The living who are the regular of some counter (served there the pack's count of times and
/// not gone from it after a bad meal), of the living; with what the chronicle says to the day of
/// diners becoming regulars, and of keepers serving a regular the dish of home they learned.
fn regulars(world: &World, day: u32) -> Value {
    let needed = world.content.counters.regular_visits;
    let living: Vec<_> = world.players.iter().filter(|player| player.is_alive()).collect();
    let regular = living.iter().filter(|player| needed > 0 && player.larder.houses.iter().any(|house| !house.left && house.visits >= needed)).count();
    let home = world.content.runtime.fact(a2_content::runtime::FactName::HomeDish);
    let known = living.iter().map(|player| player.beliefs.iter().filter(|belief| Some(belief.key.kind) == home).count()).sum::<usize>();
    let usuals = told(world, ChronicleName::UsualServed);
    let mut row = fraction(ROWS[1], day, i64::try_from(regular).expect("a count fits"), i64::try_from(living.len()).expect("a count fits"));
    row["details"] = json!({"living_regulars": regular, "living": living.len(), "became_regular": told(world, ChronicleName::BecameRegular).len(),
        "home_dishes_keepers_know": known, "usuals_served": usuals.len(), "regulars_served_their_usual": usuals.iter().filter_map(|event| event.actors.get(1).copied()).collect::<BTreeSet<_>>().len(),
        "meaning": "the living who are the regular of some counter, of the living; the details count became-regular and usual-served entries to the day, and the home-dish beliefs the living hold of regulars"});
    row
}

/// Of the pairs who have shared the agents' count of meals at a table (either one hosting the
/// other), the share who are friends on the day; with the hosted meals told to the day, the meals
/// returned (a host who owed the guest one), and the pairs who have hosted each other both ways.
fn table_friends(world: &World, day: u32) -> Value {
    let needed = u64::from(world.content.agent_scoring.table_friend_meals.max(1));
    let mut pairs = BTreeMap::<(PlayerId, PlayerId), (u64, bool, bool)>::new();
    let (hosted, returned) = (told(world, ChronicleName::HostedMeal), told(world, ChronicleName::MealReturned));
    for event in hosted.iter().chain(&returned) {
        let [host, guest, ..] = event.actors.as_slice() else { continue; };
        let entry = pairs.entry(((*host).min(*guest), (*host).max(*guest))).or_default();
        entry.0 += 1;
        if host < guest { entry.1 = true; } else { entry.2 = true; }
    }
    let shared: Vec<_> = pairs.iter().filter(|(_, (meals, ..))| *meals >= needed).map(|(pair, _)| *pair).collect();
    let friends = shared.iter().filter(|(a, b)| world.players[a.index()].relations.iter().any(|tie| tie.to == *b && tie.friend)).count();
    let mut row = fraction(ROWS[2], day, i64::try_from(friends).expect("a count fits"), i64::try_from(shared.len()).expect("a count fits"));
    row["details"] = json!({"meals_needed": needed, "pairs_who_shared_that_many": shared.len(), "of_them_friends": friends, "hosted_meals_told": hosted.len() + returned.len(),
        "meals_returned": returned.len(), "pairs_who_hosted_each_other": pairs.values().filter(|(_, one_way, other_way)| *one_way && *other_way).count(),
        "meaning": "of the pairs who shared the agents' count of meals at a table (hosted-meal and meal-returned entries to the day, either one hosting), the share who are friends on the day"});
    row
}

/// The living who left a house after a meal served there made them ill, of the living; with the
/// bad meals told to the day and how many served them, and the places where two or more people
/// keep a house or a stall at once (rival houses).
fn bad_meals(world: &World, day: u32) -> Value {
    let living: Vec<_> = world.players.iter().filter(|player| player.is_alive()).collect();
    let left = living.iter().filter(|player| player.larder.houses.iter().any(|house| house.left)).count();
    let meals = told(world, ChronicleName::BadMeal);
    let servers: BTreeSet<PlayerId> = meals.iter().filter_map(|event| event.actors.first().copied()).collect();
    let mut keepers = BTreeMap::<a2_base::ids::LocationId, usize>::new();
    for counter in living.iter().filter_map(|player| player.counter.as_ref()).filter(|counter| counter.kind != a2_protocol::CounterKind::Bar) { *keepers.entry(counter.at).or_default() += 1; }
    let mut row = fraction(ROWS[3], day, i64::try_from(left).expect("a count fits"), i64::try_from(living.len()).expect("a count fits"));
    let eaten: u64 = world.players.iter().map(|player| u64::from(player.larder.tally.sickened)).sum();
    row["details"] = json!({"living_who_left_a_house": left, "living": living.len(), "bad_meals": meals.len(), "who_served_them": servers.len(), "bad_servings_eaten": eaten,
        "places_with_rival_houses": keepers.values().filter(|count| **count >= 2).count(), "food_counters_standing": keepers.values().sum::<usize>(),
        "meaning": "the living who left a house after a meal there made them ill, of the living; the details count bad-meal entries to the day, and places where two or more houses or stalls stand at once"});
    row
}

pub(super) fn observe(context: &super::balance_markers::Context<'_>) -> Result<Vec<Value>> {
    let mut rows = Vec::new();
    for day in [7, 14, 30] {
        let Some(world) = context.day(day) else {
            rows.extend(ROWS.iter().map(|marker| missing(marker, day, "requested day snapshot is unavailable")));
            continue;
        };
        rows.push(named_dishes(world, day));
        rows.push(regulars(world, day));
        rows.push(table_friends(world, day));
        rows.push(bad_meals(world, day));
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_table_row_is_a_registered_watch_row_read_at_each_checkpoint_day() {
        for marker in ROWS {
            let spec = super::super::marker_catalogue::SPECS.iter().find(|spec| spec.section == TABLES && spec.marker == marker).unwrap_or_else(|| panic!("{marker} is not registered"));
            assert!(!spec.gate, "{marker} is watched, not gated");
        }
        let row = count(ROWS[0], 7, 2);
        assert_eq!((row["value_milli"].as_i64(), row["status"].as_str()), (Some(2000), Some("observed")));
        assert_eq!(missing(ROWS[0], 7, "x")["status"], "unobserved");
    }
}
