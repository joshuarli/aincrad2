use crate::World;
use crate::world::ChronicleKeeping;
use a2_base::SimTime;
use a2_base::time::MINUTES_PER_DAY;

fn world(days: u32) -> World { kept(ChronicleKeeping::Whole, days) }

fn kept(keeping: ChronicleKeeping, days: u32) -> World {
    let mut content = crate::tests::shipped_pack().clone();
    content.population.count = 150;
    content.resolve_runtime().unwrap();
    let mut world = World::new(&content, crate::combat::tests::battle_pack(), 7);
    match keeping {
        ChronicleKeeping::Whole => {}
        ChronicleKeeping::Seal {days} => world.seal_chronicle_older_than(days).unwrap(),
    }
    world.run_until(SimTime(days * MINUTES_PER_DAY));
    world
}

#[test]
fn sealing_old_events_changes_nothing_the_world_does_or_remembers() {
    let whole = world(34);
    let sealed = kept(ChronicleKeeping::Seal {days: 2}, 34);
    assert!(sealed.chronicle.is_sealed(), "thirty-four days is past twice the window");
    assert!(sealed.chronicle.resident() * 2 < whole.chronicle.len(), "{} of {} resident", sealed.chronicle.resident(), whole.chronicle.len());
    sealed.validate_invariants().unwrap();
    assert_eq!(sealed.hash(), whole.hash());
    let mut restored = World::restore(&sealed.content, &sealed.battle, &sealed.snapshot()).unwrap();
    restored.seal_chronicle_older_than(2).unwrap();
    restored.seal_chronicle();
    assert!(restored.chronicle.is_sealed(), "a world taken up again seals at once");
    assert_eq!(restored.hash(), whole.hash());
    // What a person can read of their life is all of it, however much of it is sealed.
    for person in whole.players.iter().step_by(37).map(|person| person.id) {
        let journal = whole.journal(person);
        assert!(journal.iter().any(|entry| entry.time.day() < 10));
        assert!(sealed.journal(person) == journal && restored.journal(person) == journal);
        for day in [0, 5, 32, 34] {
            let since: Vec<_> = journal.iter().filter(|entry| entry.time.day() >= day).cloned().collect();
            assert!(sealed.journal_since(person, day) == since, "since day {day}");
        }
    }
}

#[test]
fn the_services_the_halls_read_back_are_what_the_chronicle_holds_of_them() {
    let world = world(12);
    let from = SimTime(world.time.0.saturating_sub(crate::service_log::REACH_MINUTES));
    let rebuilt = crate::service_log::ServiceLog::rebuilt(world.chronicle.iter(), &world.content.runtime, world.time);
    assert!(rebuilt.since(from).count() > 0, "a week of a town's days holds services");
    assert_eq!(world.services.since(from).collect::<Vec<_>>(), rebuilt.since(from).collect::<Vec<_>>());
    let restored = World::restore(&world.content, &world.battle, &world.snapshot()).unwrap();
    assert_eq!(restored.services.since(from).collect::<Vec<_>>(), rebuilt.since(from).collect::<Vec<_>>());
}

#[test]
fn a_world_given_its_chronicle_in_pieces_holds_the_last_week_and_goes_on_the_same() {
    let mut whole = world(12);
    let mut taken = World::restore(&whole.content, &whole.battle, &whole.snapshot()).unwrap();
    let events: Vec<_> = std::mem::take(&mut taken.chronicle).held(..).map(std::borrow::Cow::into_owned).collect();
    // Many pieces lie wholly inside the last week, as they do in a long run.
    let pieces: Vec<_> = events.chunks(events.len() / 40).map(|piece| Ok::<_, String>(piece.to_vec())).collect();
    taken.take_sealed_chronicle(&whole.content, pieces).unwrap();
    let week = SimTime(whole.time.0 - crate::service_log::REACH_MINUTES);
    assert_eq!(taken.chronicle.first_recent(), whole.chronicle.partition_point(|event| event.time < week), "nothing of the last week is sealed");
    let mut taken = World::restore_decoded(&whole.content.clone(), &whole.battle.clone(), taken).unwrap();
    assert_eq!(taken.services, crate::service_log::ServiceLog::rebuilt(whole.chronicle.iter(), &whole.content.runtime, whole.time));
    for world in [&mut whole, &mut taken] { world.run_until(SimTime(14 * MINUTES_PER_DAY)); }
    assert_eq!(taken.hash(), whole.hash());
}

#[test]
fn stopping_where_a_floor_falls_changes_nothing_and_stops_at_its_clear() {
    let whole = world(34);
    let mut stepped = kept(ChronicleKeeping::Seal {days: 2}, 0);
    let until = SimTime(34 * MINUTES_PER_DAY);
    let cleared = |world: &World| world.chronicle.held(..).filter(|event| world.content.runtime.chronicle_name(event.kind) == Some(a2_content::runtime::ChronicleName::BossCleared)).map(|event| event.time).collect::<Vec<_>>();
    let mut stops = Vec::new();
    while stepped.run_until_floor_falls(until) { stops.push(stepped.time); assert_eq!(cleared(&stepped).last(), Some(&stepped.time), "a stop is in the minute a boss fell"); }
    assert!(!stops.is_empty(), "a floor falls in thirty-four days");
    assert_eq!(stepped.time, until);
    assert_eq!(stepped.hash(), whole.hash());
}

#[test]
fn a_bed_is_found_alike_by_walk_and_by_reading_every_way() {
    let mut content = crate::tests::shipped_pack().clone();
    content.population.count = 80;
    content.resolve_runtime().unwrap();
    let mut world = World::new(&content, crate::combat::tests::battle_pack(), 11);
    world.run_until(SimTime(3 * MINUTES_PER_DAY));
    world.a_bed_is_found_alike_by_walk_and_by_reading();
}
