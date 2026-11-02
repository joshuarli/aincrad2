use crate::World;
use crate::world::ChronicleKeeping;
use a2_base::SimTime;
use a2_base::time::MINUTES_PER_DAY;

fn world(window: Option<u32>, days: u32) -> World {
    kept(window.map_or(ChronicleKeeping::Whole, |days| ChronicleKeeping::Retire {days}), days)
}

fn kept(keeping: ChronicleKeeping, days: u32) -> World {
    let mut content = crate::tests::shipped_pack().clone();
    content.population.count = 150;
    content.resolve_runtime().unwrap();
    let mut world = World::new(&content, crate::combat::tests::battle_pack(), 7);
    match keeping {
        ChronicleKeeping::Whole => {}
        ChronicleKeeping::Retire {days} => world.retire_chronicle_older_than(days).unwrap(),
        ChronicleKeeping::Seal {days} => world.seal_chronicle_older_than(days).unwrap(),
    }
    world.run_until(SimTime(days * MINUTES_PER_DAY));
    world
}

#[test]
fn sealing_old_events_changes_nothing_the_world_does_or_remembers() {
    let whole = world(None, 34);
    let sealed = kept(ChronicleKeeping::Seal {days: 2}, 34);
    assert!(sealed.chronicle.is_retired() && !sealed.chronicle.dropped_events(), "thirty-four days is past twice the window");
    assert!(sealed.chronicle.resident() * 2 < whole.chronicle.len(), "{} of {} resident", sealed.chronicle.resident(), whole.chronicle.len());
    sealed.validate_invariants().unwrap();
    assert_eq!(sealed.hash(), whole.hash());
    assert_eq!(World::restore(&sealed.content, &sealed.battle, &sealed.snapshot()).unwrap().hash(), whole.hash());
}

#[test]
fn retiring_old_events_changes_nothing_the_world_does() {
    let whole = world(None, 34);
    let retired = world(Some(2), 34);
    assert!(retired.chronicle.is_retired(), "thirty-four days is past twice the window");
    assert!(retired.chronicle.resident() * 2 < whole.chronicle.len(), "{} of {} held", retired.chronicle.resident(), whole.chronicle.len());
    assert_eq!(retired.chronicle.len(), whole.chronicle.len());
    retired.validate_invariants().unwrap();
    if let Some(event)=retired.chronicle.iter().find(|event|*event!=&whole.chronicle[event.id.index()]) {
        let name=|e:&crate::state::ChronicleEvent|retired.content.chronicle_kinds[e.kind.index()].name.clone();
        eprintln!("FIRST DIFFERENCE {} day {} first_recent {}\n retired {:?}\n whole   {:?}",name(event),event.time.day(),retired.chronicle.first_recent(),event,whole.chronicle[event.id.index()]);
        for e in retired.chronicle.iter().filter(|e|e.id.index()+40>=event.id.index()&&e.id.index()<=event.id.index()+3) {eprintln!("  near {} {:?}",name(e),e);}
    }
    for event in retired.chronicle.iter() { assert_eq!(event, &whole.chronicle[event.id.index()]); }
    let without_chronicle = |mut world: World| { world.chronicle.clear(); world.propagation = Default::default(); world.hash() };
    assert_eq!(without_chronicle(whole), without_chronicle(retired), "the world is the same but for what it remembers");
}

#[test]
fn the_services_the_halls_read_back_are_what_the_chronicle_holds_of_them() {
    let world = world(None, 12);
    let from = SimTime(world.time.0.saturating_sub(crate::service_log::REACH_MINUTES));
    let rebuilt = crate::service_log::ServiceLog::rebuilt(world.chronicle.iter(), &world.content.runtime, world.time);
    assert!(rebuilt.since(from).count() > 0, "a week of a town's days holds services");
    assert_eq!(world.services.since(from).collect::<Vec<_>>(), rebuilt.since(from).collect::<Vec<_>>());
    let restored = World::restore(&world.content, &world.battle, &world.snapshot()).unwrap();
    assert_eq!(restored.services.since(from).collect::<Vec<_>>(), rebuilt.since(from).collect::<Vec<_>>());
}
