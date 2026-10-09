//! The bar's trade at a checkpoint: the drinks it mixes to order. Read from the passive
//! capture up to the checkpoint; nothing here decides anything.
use a2_sim::{World, tuning_trace::TuningEvent};
use serde_json::{json, Value};
use super::stage_health::{share, unread};

const DAY: u32 = a2_base::time::MINUTES_PER_DAY;

/// Drinks mixed to order at a counter over the seven days to the checkpoint, of every drink
/// poured at one: whether bars make what they do not stock.
pub(super) fn mixed_drinks(world: &World, events: Option<&[TuningEvent]>, trace_from: Option<u32>) -> Value {
    let end = world.time.0;
    let start = end.saturating_sub(7 * DAY);
    let Some(events) = events.filter(|_| super::meal_share::covers(trace_from, start)) else { return unread("passive serving capture does not cover the seven-day window"); };
    let (mixed, poured) = super::meal_share::window(world, events, start, end).mixed_drinks();
    let mut value = share(usize::try_from(mixed).expect("a count fits"), usize::try_from(poured).expect("a count fits"));
    value["definition"] = json!("drinks served at a counter in the trailing seven days that the keeper mixed to order from their makings, of every drink served at a counter");
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::SimTime;
    use a2_base::ids::{ItemKindId, PlayerId};

    /// A small world of the shipped pack.
    pub(super) fn world() -> World {
        let mut content = crate::test_support::content().clone();
        content.population.count = 10; content.population.cast = false;
        World::new(&content, &a2_battle::BattlePack::default(), 1)
    }

    #[test]
    fn drinks_mixed_to_order_are_counted_of_the_drinks_poured_at_counters() {
        let mut world = world();
        world.time = SimTime(8 * DAY);
        let drink = world.content.items.iter().find(|item| item.kind == a2_content::ItemKind::Drink).expect("a drink").id;
        let poured = |time: u32, item: ItemKindId, mixed: bool| TuningEvent::Served { time: SimTime(time), keeper: PlayerId(1), diner: PlayerId(0), location: world.players[0].body.location, item, grade: 2, price: 4, counter: a2_protocol::CounterKind::Bar, mixed };
        let events = [poured(2 * DAY, drink, true), poured(3 * DAY, drink, false), poured(4 * DAY, drink, false), poured(5 * DAY, drink, true)];
        let value = mixed_drinks(&world, Some(&events), Some(0));
        assert_eq!((value["numerator"].as_u64(), value["denominator"].as_u64(), value["value_milli"].as_i64()), (Some(2), Some(4), Some(500)));
        assert_eq!(mixed_drinks(&world, Some(&events), Some(3 * DAY))["status"], "unread", "a capture begun inside the window does not read it");
    }
}
