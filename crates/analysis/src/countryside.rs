//! Read-only counts of named finds, mistaken doubles and encounters a field treat changed.
use std::collections::BTreeMap;
use a2_sim::World;
pub fn metrics(world:&World)->BTreeMap<String,i64> {
    let mut values=BTreeMap::new();
    for (name,of) in [
        ("named_found",(|t:&a2_sim::life::countryside::CountrysideTally|t.named_found) as fn(&a2_sim::life::countryside::CountrysideTally)->u32),
        ("timed_finds",|t|t.timed_found),("lookalike_mistakes",|t|t.mistakes),("lookalikes_spotted",|t|t.doubles_spotted),
        ("named_food_consumed",|t|t.consumed),("treats_taken",|t|t.treats_taken),("treats_wasted",|t|t.treats_wasted),
        ("creatures_driven_off",|t|t.driven_off),("creatures_enraged",|t|t.enraged),
    ] {values.insert(format!("whimsy.{name}"),world.players.iter().map(|player|i64::from(of(&player.larder.countryside.tally))).sum());}
    values
}
