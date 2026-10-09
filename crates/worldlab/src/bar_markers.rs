//! The bar's trade at a checkpoint: the drinks it mixes to order, the rumours it sells, the
//! songs its town's tavern sings and the secrets its bartender hears. Read from the passive
//! capture and the chronicle up to the checkpoint; nothing here decides anything.
use a2_content::runtime::ChronicleName;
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

/// The chronicle's events of a kind in the seven days to the checkpoint.
fn last_week(world: &World, name: ChronicleName) -> Vec<&a2_sim::state::ChronicleEvent> {
    let Some(kind) = world.content.runtime.chronicle(name) else { return Vec::new(); };
    let start = world.time.0.saturating_sub(7 * DAY);
    world.chronicle.iter().filter(|event| event.kind == kind && event.time.0 > start && event.time <= world.time).collect()
}
/// Rumours sold over a bar's counter in the seven days to the checkpoint, per hundred of the
/// living: whether the bar is a market for news. Its details give the col they fetched, how
/// many bars sold one and how many people bought one.
pub(super) fn rumours_sold(world: &World) -> Value {
    let sold = last_week(world, ChronicleName::RumourSold);
    let living = world.players.iter().filter(|player| player.is_alive()).count();
    let keepers: std::collections::BTreeSet<_> = sold.iter().filter_map(|event| event.actors.first()).collect();
    let buyers: std::collections::BTreeSet<_> = sold.iter().filter_map(|event| event.actors.get(1)).collect();
    let mut value = share(sold.len() * 100, living);
    value["definition"] = json!("rumours sold over a bar's counter (rumour-sold) in the trailing seven days, per hundred living; value_milli is thousandths of one a hundred");
    value["rumours"] = json!({"sold": sold.len(), "col": sold.iter().map(|event| i64::from(event.value)).sum::<i64>(), "bars_that_sold": keepers.len(), "buyers": buyers.len(), "living": living});
    value
}

/// People who first heard of a deed from a tavern song in the seven days to the checkpoint,
/// per hundred of the living: whether songs spread fame. Its details give the songs made in the
/// week and those standing.
pub(super) fn songs_heard(world: &World) -> Value {
    let sung = last_week(world, ChronicleName::SongSung);
    let heard: i64 = sung.iter().filter_map(|event| event.second).map(i64::from).sum();
    let living = world.players.iter().filter(|player| player.is_alive()).count();
    let mut value = share(usize::try_from(heard).expect("a count fits") * 100, living);
    value["definition"] = json!("people at a tavern session who heard of a deed for the first time from a song sung there (song-sung), in the trailing seven days, per hundred living; value_milli is thousandths of one a hundred");
    value["songs"] = json!({"made_in_the_week": last_week(world, ChronicleName::SongMade).len(), "standing": world.songs.len(), "towns_singing": world.songs.chunk_by(|a, b| a.town == b.town).count(), "first_heard_in_the_week": heard, "living": living});
    value
}

/// Secrets let slip to a bartender over a drink in the seven days to the checkpoint, per
/// hundred of the living: whether bartenders hear things. Its details say, of every secret heard
/// at a bar up to the checkpoint, how many the bartender who heard it later sold over the counter.
pub(super) fn secrets_heard(world: &World) -> Value {
    let heard = last_week(world, ChronicleName::HeardAtTheBar);
    let living = world.players.iter().filter(|player| player.is_alive()).count();
    let kind = |name: ChronicleName| world.content.runtime.chronicle(name);
    let upto = |event: &&a2_sim::state::ChronicleEvent| event.time <= world.time;
    let all: Vec<_> = kind(ChronicleName::HeardAtTheBar).map_or_else(Vec::new, |heard| world.chronicle.iter().filter(|event| event.kind == heard).filter(upto).collect());
    let sold: Vec<_> = kind(ChronicleName::RumourSold).map_or_else(Vec::new, |sold| world.chronicle.iter().filter(|event| event.kind == sold).filter(upto).collect());
    // A secret surfaces when the bartender who heard it sells that very fact over the counter afterwards.
    let surfaced = all.iter().filter(|secret| sold.iter().any(|sale| sale.time >= secret.time && sale.actors.first() == secret.actors.get(1) && sale.fact == secret.fact)).count();
    let mut value = share(heard.len() * 100, living);
    value["definition"] = json!("secrets a regular let slip to a bartender over a drink (heard-at-the-bar) in the trailing seven days, per hundred living; value_milli is thousandths of one a hundred");
    value["secrets"] = json!({"heard_in_the_week": heard.len(), "heard_so_far": all.len(), "later_sold_by_the_bartender": surfaced, "living": living});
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

    /// A chronicle event of a kind, as the world would have told it.
    pub(super) fn told(world: &mut World, name: ChronicleName, time: u32, actors: Vec<PlayerId>, value: i32) {
        let kind = world.content.runtime.chronicle(name).expect("the pack tells it");
        let id = a2_base::ids::EventId(u32::try_from(world.chronicle.len()).unwrap());
        let location = world.players[0].body.location;
        world.chronicle.push(a2_sim::state::ChronicleEvent { id, time: SimTime(time), kind, actors, location, reasons: Vec::new(), item: None, commitment: None, fact: None, value, second: None, expedition: None });
    }

    #[test]
    fn deeds_first_heard_in_a_song_are_counted_per_hundred_living() {
        let mut world = world();
        world.time = SimTime(10 * DAY);
        told(&mut world, ChronicleName::SongMade, 4 * DAY, vec![PlayerId(1), PlayerId(2)], 0);
        if let Some(event) = world.chronicle.last_mut() { event.second = None; }
        for (time, heard) in [(DAY, 9), (5 * DAY, 4), (6 * DAY, 2)] {
            told(&mut world, ChronicleName::SongSung, time, vec![PlayerId(1), PlayerId(2)], 0);
            world.chronicle.last_mut().unwrap().second = Some(heard);
        }
        let value = songs_heard(&world);
        assert_eq!(value["numerator"].as_u64(), Some(600), "six heard of it first in the week; the nine before it are not counted");
        assert_eq!(value["songs"]["made_in_the_week"], 1);
    }

    #[test]
    fn secrets_heard_at_a_bar_and_sold_on_are_counted() {
        let mut world = world();
        world.time = SimTime(10 * DAY);
        let fact = a2_sim::state::FactKey { kind: a2_base::ids::FactKindId(1), a: 4, b: 0 };
        told(&mut world, ChronicleName::HeardAtTheBar, 5 * DAY, vec![PlayerId(2), PlayerId(1)], 0);
        world.chronicle.last_mut().unwrap().fact = Some(fact);
        told(&mut world, ChronicleName::HeardAtTheBar, 6 * DAY, vec![PlayerId(3), PlayerId(1)], 0);
        world.chronicle.last_mut().unwrap().fact = Some(a2_sim::state::FactKey { b: 1, ..fact });
        told(&mut world, ChronicleName::RumourSold, 7 * DAY, vec![PlayerId(1), PlayerId(5)], 18);
        world.chronicle.last_mut().unwrap().fact = Some(fact);
        let value = secrets_heard(&world);
        assert_eq!(value["numerator"].as_u64(), Some(200));
        assert_eq!((value["secrets"]["heard_so_far"].as_u64(), value["secrets"]["later_sold_by_the_bartender"].as_u64()), (Some(2), Some(1)), "one of the two was sold on by the bartender who heard it");
    }

    #[test]
    fn rumours_sold_in_the_week_are_counted_per_hundred_living() {
        let mut world = world();
        world.time = SimTime(10 * DAY);
        told(&mut world, ChronicleName::RumourSold, 2 * DAY, vec![PlayerId(1), PlayerId(2)], 30);
        for (time, buyer) in [(4 * DAY, 2), (5 * DAY, 3), (9 * DAY, 3)] { told(&mut world, ChronicleName::RumourSold, time, vec![PlayerId(1), PlayerId(buyer)], 20); }
        let value = rumours_sold(&world);
        let living = world.players.iter().filter(|player| player.is_alive()).count();
        assert_eq!((value["numerator"].as_u64(), value["denominator"].as_u64()), (Some(300), Some(living as u64)), "three in the week; the one before it is not counted");
        assert_eq!(value["rumours"]["col"], 60);
        assert_eq!((value["rumours"]["bars_that_sold"].as_u64(), value["rumours"]["buyers"].as_u64()), (Some(1), Some(2)));
    }
}
