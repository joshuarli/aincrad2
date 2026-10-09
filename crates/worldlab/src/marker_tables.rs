//! Houses and tables: what meals served to others leave behind, read from a day's state and
//! the chronicle up to it. Every row here is a watch row.
use super::*;
use a2_content::runtime::ChronicleName;
use serde_json::{json, Value};

const TABLES: &str = "Houses and tables";
const ROWS: [&str; 1] = [
    "Cooks known by a named dish, and the diners served one",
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

pub(super) fn observe(context: &super::balance_markers::Context<'_>) -> Result<Vec<Value>> {
    let mut rows = Vec::new();
    for day in [7, 14, 30] {
        let Some(world) = context.day(day) else {
            rows.extend(ROWS.iter().map(|marker| missing(marker, day, "requested day snapshot is unavailable")));
            continue;
        };
        rows.push(named_dishes(world, day));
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
