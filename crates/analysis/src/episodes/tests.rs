//! The grouping on hand-built chronicles of awkward shapes: a death with a crowd of mourners, two deaths on one march, a thief who
//! strikes again and again, a pair that duels again and again, a raid called four times, and a record that leaves its causes out.
use super::*;

const PLAIN: u16 = 0;
const DEATH: u16 = 1;
const GRIEF: u16 = 2;
const WAKE: u16 = 3;
const STOLE: u16 = 4;
const SAW: u16 = 5;
const DUEL: u16 = 6;
const DUEL_LOST: u16 = 7;
const CALL: u16 = 8;
const MUSTER: u16 = 9;
const ATTEMPT: u16 = 10;
const NOISE: u16 = 11;
const HEARTENED: u16 = 12;
const BROKE: u16 = 13;
const SURPRISE: u16 = 14;
const LENT: u16 = 15;
const JOINED: u16 = 16;

fn rules() -> Rules {
    let mut kinds = vec![KindRule::PLAIN; 17];
    kinds[usize::from(DEATH)] = KindRule { role: Role::Death, must_tell: true, ..KindRule::PLAIN };
    kinds[usize::from(GRIEF)] = KindRule { role: Role::Aftermath, phase: Phase::Grief, ..KindRule::PLAIN };
    kinds[usize::from(WAKE)] = KindRule { role: Role::Aftermath, phase: Phase::Grief, ..KindRule::PLAIN };
    kinds[usize::from(STOLE)] = KindRule { role: Role::Theft, ..KindRule::PLAIN };
    kinds[usize::from(SAW)] = KindRule { role: Role::Theft, ..KindRule::PLAIN };
    kinds[usize::from(DUEL)] = KindRule { role: Role::Duel, mirror: Some(1), ..KindRule::PLAIN };
    kinds[usize::from(DUEL_LOST)] = KindRule { role: Role::Duel, mirror: Some(1), ..KindRule::PLAIN };
    kinds[usize::from(CALL)] = KindRule { role: Role::Raid, phase: Phase::Why, ..KindRule::PLAIN };
    kinds[usize::from(MUSTER)] = KindRule { role: Role::Raid, phase: Phase::Why, ..KindRule::PLAIN };
    kinds[usize::from(ATTEMPT)] = KindRule { role: Role::Raid, phase: Phase::How, ..KindRule::PLAIN };
    kinds[usize::from(NOISE)] = KindRule { bookkeeping: true, ..KindRule::PLAIN };
    kinds[usize::from(HEARTENED)] = KindRule { phase: Phase::How, ..KindRule::PLAIN };
    kinds[usize::from(BROKE)] = KindRule { phase: Phase::Grief, must_tell: true, by_value: true, folds_in_story: true, ..KindRule::PLAIN };
    kinds[usize::from(SURPRISE)] = KindRule { role: Role::Raid, phase: Phase::How, by_value: true, folds_in_story: true, ..KindRule::PLAIN };
    kinds[usize::from(LENT)] = KindRule::PLAIN;
    kinds[usize::from(JOINED)] = KindRule { role: Role::Founding, by_value: true, ..KindRule::PLAIN };
    Rules { kinds }
}

/// The world's clock starts at 18:00, so these are minutes since the world began.
fn at(day: u32, hour: u32, minute: u32) -> SimTime { SimTime(day * 1440 + hour * 60 + minute - a2_base::time::T0_MINUTE_OF_DAY) }

struct Chronicle { events: Vec<Ev>, quiet: Vec<Quiet> }
impl Chronicle {
    fn new() -> Self { Self { events: Vec::new(), quiet: Vec::new() } }
    fn put(&mut self, kind: u16, time: SimTime, place: u16, actors: &[u32], score: i64) -> EventId {
        let id = EventId(u32::try_from(self.events.len() + self.quiet.len()).unwrap());
        self.events.push(Ev { id, time, place: LocationId(place), kind: ChronicleKindId(kind), actors: actors.iter().map(|who| PlayerId(*who)).collect(), outing: None, commitment: None, value: 0, second: None, causes: Vec::new(), cited: false, score });
        id
    }
    fn last(&mut self) -> &mut Ev { self.events.last_mut().unwrap() }
    /// The event just put names these earlier events as its causes.
    fn caused_by(&mut self, causes: &[EventId]) { let last = self.last(); last.causes = causes.to_vec(); last.cited = true; }
    fn quiet(&mut self, time: SimTime, place: u16, first: u32) -> EventId {
        let id = EventId(u32::try_from(self.events.len() + self.quiet.len()).unwrap());
        self.quiet.push(Quiet { id, time, place: LocationId(place), kind: ChronicleKindId(NOISE), outing: None, first: Some(PlayerId(first)) });
        id
    }
    fn build(&self) -> Episodes { build(&self.events, &self.quiet, &[], &rules()) }
}

#[test]
fn a_death_at_ten_to_seven_is_one_scene_with_its_fight_its_grief_and_the_bookkeeping_beside_it() {
    let mut run = Chronicle::new();
    let when = at(27, 6, 54);
    run.put(PLAIN, when, 4, &[1, 2], 300);
    let death = run.put(DEATH, when, 4, &[1], 1500);
    run.put(GRIEF, SimTime(when.0 + 1), 4, &[2, 1], 200);
    run.caused_by(&[death]);
    run.put(GRIEF, SimTime(when.0 + 1), 4, &[3, 1], 200);
    run.caused_by(&[death]);
    run.quiet(when, 4, 2);
    // Nothing joins it from another place or another day.
    run.put(PLAIN, at(27, 6, 54), 9, &[8, 9], 400);
    run.put(PLAIN, at(29, 6, 54), 4, &[1, 2], 400);
    let found = run.build();
    let scene = found.episodes.iter().find(|scene| scene.turning == death).expect("the death is a scene");
    assert_eq!(scene.shape, Shape::Death { dead: vec![PlayerId(1)] });
    assert_eq!(scene.events, 4, "the fight, the death and two griefs");
    assert_eq!(scene.quiet.len(), 1, "the bookkeeping of that minute is in its disclosure");
    assert_eq!(found.episodes.len(), 3, "the other place and the other day stand alone");
    assert_eq!(scene.cast[0], PlayerId(1), "the dead are the subject");
}

#[test]
fn two_who_die_in_one_raid_are_one_scene_naming_both() {
    let mut run = Chronicle::new();
    run.put(ATTEMPT, at(27, 6, 40), 4, &[1, 2, 3], 400);
    run.put(DEATH, at(27, 6, 54), 4, &[1], 1500);
    let second = run.put(DEATH, at(27, 7, 20), 4, &[2], 1500);
    run.put(GRIEF, at(27, 7, 21), 4, &[3, 2], 100);
    run.caused_by(&[second]);
    for event in &mut run.events { event.outing = Some(ExpeditionId(7)); }
    let found = run.build();
    let deaths: Vec<_> = found.episodes.iter().filter(|scene| matches!(scene.shape, Shape::Death { .. })).collect();
    assert_eq!(deaths.len(), 1, "one outing at one place within the hour of each other is one scene");
    assert_eq!(deaths[0].shape, Shape::Death { dead: vec![PlayerId(1), PlayerId(2)] });
}

#[test]
fn forty_nine_mourners_are_one_beat_with_a_roster_of_forty_nine() {
    let mut run = Chronicle::new();
    let when = at(27, 6, 54);
    let death = run.put(DEATH, when, 4, &[0], 1500);
    for who in 1..=49 {
        // Each grieves, and each keeps a wake on each of three nights, at other places than the death; each cites the death.
        run.put(GRIEF, SimTime(when.0 + 5 + who), 4, &[who, 0], 200);
        run.caused_by(&[death]);
        for night in 1..=3 { run.put(WAKE, SimTime(when.0 + night * 600 + who), u16::try_from(who % 5).unwrap(), &[who, 0], 20); run.caused_by(&[death]); }
    }
    let found = run.build();
    assert_eq!(found.episodes.len(), 1, "everything that followed the death is its aftermath, wherever it was kept");
    let beats = &found.episodes[0].beats;
    let grief = beats.iter().find(|beat| beat.kind == BeatKind::Crowd && beat.lead_kind == ChronicleKindId(GRIEF)).expect("the grief is a crowd");
    assert_eq!(grief.roster.len(), 49);
    assert_eq!(grief.varies, Some(0), "the mourner is the place that varies");
    let wakes = beats.iter().find(|beat| beat.lead_kind == ChronicleKindId(WAKE)).expect("the wakes are a beat");
    assert_eq!((wakes.kind, wakes.roster.len(), wakes.count()), (BeatKind::Crowd, 49, 147), "three nights of forty-nine are one crowd of forty-nine, counted 147 times");
    assert_eq!(beats.len(), 3, "the death, the grief and the wakes: no line for each of 197 events");
}

#[test]
fn aftermath_past_the_window_is_not_the_deaths() {
    let mut run = Chronicle::new();
    let when = at(10, 6, 0);
    let death = run.put(DEATH, when, 4, &[0], 1500);
    run.put(GRIEF, SimTime(when.0 + 10), 4, &[1, 0], 200);
    run.caused_by(&[death]);
    run.put(GRIEF, SimTime(when.0 + tuning::AFTERMATH_DAYS * 1440 + 10), 9, &[2, 0], 200);
    run.caused_by(&[death]);
    let found = run.build();
    let death = found.episodes.iter().find(|scene| matches!(scene.shape, Shape::Death { .. })).unwrap();
    assert_eq!(death.events, 2);
    assert_eq!(found.measure.joined[1], 1, "one union was made by the recorded cause and the late grief, past the window, made none");
}

#[test]
fn three_who_saw_a_theft_are_one_crowd_of_witnesses() {
    let mut run = Chronicle::new();
    let when = at(3, 2, 15);
    let theft = run.put(STOLE, when, 2, &[5, 9], 600);
    for witness in [1, 2, 3] { run.put(SAW, SimTime(when.0 + 1), 2, &[5, witness], 300); run.caused_by(&[theft]); }
    let found = run.build();
    assert_eq!(found.episodes.len(), 1);
    let scene = &found.episodes[0];
    assert_eq!(scene.shape, Shape::Theft { thief: PlayerId(5) });
    let crowd = scene.beats.iter().find(|beat| beat.kind == BeatKind::Crowd).expect("the witnesses are a crowd");
    assert_eq!((crowd.roster.clone(), crowd.varies), (vec![PlayerId(1), PlayerId(2), PlayerId(3)], Some(1)));
}

#[test]
fn the_same_thief_seventeen_times_over_eighteen_days_is_one_story_with_one_series_of_seventeen() {
    let mut run = Chronicle::new();
    for day in 0..17 {
        let victim = day % 4;
        run.put(STOLE, at(day + 2, 3, 0), 2, &[5, victim], 400 + i64::from(day));
    }
    let found = run.build();
    assert_eq!(found.episodes.len(), 17, "a day apart is not one scene");
    assert_eq!(found.threads.len(), 1, "but it is one story about one thief");
    let thread = &found.threads[0];
    assert_eq!(thread.subject, Subject::Person(PlayerId(5)));
    assert_eq!(thread.beats.len(), 1, "seventeen thefts are not seventeen lines");
    let series = &thread.beats[0];
    assert_eq!((series.kind, series.count()), (BeatKind::Series, 17));
    assert_eq!(series.span, (at(2, 3, 0), at(18, 3, 0)));
    assert_eq!(series.lead, EventId(16), "the most notable of them leads");
    assert_eq!(series.roster, vec![PlayerId(0), PlayerId(1), PlayerId(2), PlayerId(3), PlayerId(5)]);
}

#[test]
fn a_thief_who_pauses_for_longer_than_three_days_starts_another_story() {
    let mut run = Chronicle::new();
    run.put(STOLE, at(2, 3, 0), 2, &[5, 1], 400);
    run.put(STOLE, at(3, 3, 0), 2, &[5, 1], 400);
    run.put(STOLE, at(12, 3, 0), 2, &[5, 1], 400);
    let found = run.build();
    assert_eq!(found.threads.len(), 2);
}

#[test]
fn a_pair_that_duels_four_times_is_four_mirrors_in_one_story_told_as_one_series() {
    let mut run = Chronicle::new();
    for (day, hour, first) in [(8u32, 10u32, 4u32), (8, 13, 6), (9, 10, 4), (9, 15, 4)] {
        let second = if first == 4 { 6 } else { 4 };
        run.put(DUEL, at(day, hour, 0), 1, &[first, second], 500);
        run.put(DUEL_LOST, at(day, hour, 0), 1, &[second, first], 300);
    }
    let found = run.build();
    assert!(found.episodes.iter().all(|scene| matches!(scene.shape, Shape::Duels { .. })));
    assert_eq!(found.threads.len(), 1);
    let thread = &found.threads[0];
    assert_eq!(thread.subject, Subject::Pair(PlayerId(4), PlayerId(6)));
    let series = thread.beats.iter().find(|beat| beat.kind == BeatKind::Series).expect("the duels are a series");
    assert_eq!(series.count(), 8, "four duels, each recorded from both sides");
    assert!(thread.beats.iter().all(|beat| beat.kind != BeatKind::Single), "no duel is left a line of its own");
}

#[test]
fn a_raid_called_four_times_is_four_marches_on_one_place_and_one_story() {
    let mut run = Chronicle::new();
    for (index, day) in [4u32, 5, 20, 27].into_iter().enumerate() {
        let promise = CommitmentId(u32::try_from(index).unwrap() + 100);
        run.put(CALL, at(day, 9, 0), 3, &[10 + u32::try_from(index).unwrap()], 500);
        run.last().commitment = Some(promise);
        run.put(MUSTER, at(day, 9, 40), 3, &[10, 11, 12], 600);
        run.last().commitment = Some(promise);
        // The attempt comes hours after the call, inside the promise's day, and in no scene of the call by the clock.
        run.put(ATTEMPT, at(day, 20, 0), 3, &[10, 11, 12], 700);
        run.last().commitment = Some(promise);
    }
    let found = run.build();
    assert_eq!(found.episodes.len(), 4);
    assert!(found.episodes.iter().all(|scene| scene.shape == Shape::March { place: LocationId(3) }));
    assert_eq!(found.threads.len(), 1, "four marches on one place are one story");
    assert_eq!(found.threads[0].episodes.len(), 4);
}

#[test]
fn a_record_that_names_no_cause_is_bridged_by_the_minute_and_the_bridge_is_counted() {
    let mut run = Chronicle::new();
    let when = at(5, 9, 0);
    run.put(PLAIN, when, 4, &[1, 2], 300);
    run.put(DEATH, when, 4, &[1], 1500);
    run.put(GRIEF, SimTime(when.0 + 30), 6, &[2, 1], 200);
    run.put(PLAIN, at(6, 9, 0), 4, &[7], 100);
    let found = run.build();
    assert_eq!(found.measure.joined, [0, 0, 0, 1], "the death joined its fight by the person at the place in the minute; a grief that cites nothing is not the death's");
    assert_eq!(found.measure.rescued, 2, "the fight and the death were each alone until the bridge joined them");
    let death = &found.measure.kinds[usize::from(DEATH)];
    assert_eq!((death.events, death.caused), (1, 0), "the death names no cause");
}

#[test]
fn a_recorded_cause_joins_wherever_it_happened_but_not_days_later() {
    let mut run = Chronicle::new();
    let first = run.put(PLAIN, at(5, 9, 0), 4, &[1], 300);
    // At another place, within the hour: the record says it followed, so it is the same scene.
    run.put(HEARTENED, at(5, 9, 50), 6, &[2], 300);
    run.caused_by(&[first]);
    // Days later it is another scene, however it is recorded.
    run.put(HEARTENED, at(7, 13, 0), 4, &[3], 300);
    run.caused_by(&[first]);
    // Nothing is joined by being near: this one names no cause.
    run.put(HEARTENED, at(5, 9, 40), 4, &[4], 300);
    let found = run.build();
    assert_eq!(found.episodes.len(), 3);
    assert_eq!(found.episodes.iter().map(|scene| scene.events).max(), Some(2));
    assert_eq!(found.measure.joined[1], 1);
    assert_eq!(found.measure.kinds[usize::from(PLAIN)].causing, 1, "the first is named as the cause of two events and counted once");
    assert_eq!(found.measure.kinds[usize::from(HEARTENED)].caused, 2);
}

#[test]
fn bookkeeping_is_no_line_and_no_bridge() {
    let mut run = Chronicle::new();
    run.put(PLAIN, at(5, 9, 0), 4, &[1], 300);
    run.put(PLAIN, at(5, 9, 0), 4, &[2], 300);
    // Bookkeeping that names both would join them if it counted.
    run.quiet(at(5, 9, 0), 4, 1);
    run.quiet(at(5, 9, 0), 4, 2);
    let found = run.build();
    assert_eq!(found.episodes.len(), 2, "two separate scenes stay two, whatever was recorded beside both");
    assert!(found.episodes.iter().all(|scene| scene.beats.len() == 1 && scene.quiet.len() == 1));
}

#[test]
fn a_recognised_story_replaces_the_lines_it_summarises_and_keeps_their_events() {
    let mut run = Chronicle::new();
    let when = at(5, 9, 0);
    let a = run.put(PLAIN, when, 4, &[1, 2], 300);
    let b = run.put(HEARTENED, SimTime(when.0 + 5), 4, &[1, 2], 200);
    let c = run.put(ATTEMPT, SimTime(when.0 + 10), 4, &[1, 3], 100);
    for event in &mut run.events { event.outing = Some(ExpeditionId(1)); }
    let evidence = [a, b];
    let found = build(&run.events, &run.quiet, &[StoryHit { evidence: &evidence }], &rules());
    let scene = &found.episodes[0];
    let story = scene.beats.iter().find(|beat| beat.kind == BeatKind::Story).expect("the story is a beat");
    assert_eq!((story.story, story.events.clone()), (Some(0), vec![a, b]));
    assert!(scene.beats.iter().all(|beat| beat.kind == BeatKind::Story || beat.lead == c), "the two stage lines it summarises are gone as lines");
    assert_eq!(scene.events, 3, "but the scene still counts them");
}

#[test]
fn a_scene_is_told_by_phase_and_then_by_time() {
    let mut run = Chronicle::new();
    let when = at(5, 9, 0);
    run.put(GRIEF, SimTime(when.0 + 50), 4, &[2, 1], 200);
    run.put(DEATH, SimTime(when.0 + 20), 4, &[1], 1500);
    run.put(CALL, SimTime(when.0 + 40), 4, &[2], 400);
    run.put(ATTEMPT, SimTime(when.0 + 30), 4, &[1, 2], 400);
    for event in &mut run.events { event.outing = Some(ExpeditionId(1)); }
    let found = run.build();
    let phases: Vec<Phase> = found.episodes[0].beats.iter().map(|beat| beat.phase).collect();
    assert_eq!(phases, [Phase::Why, Phase::How, Phase::Event, Phase::Grief], "the call came after the attempt on the clock but explains it");
}

#[test]
fn the_same_events_always_make_the_same_stories() {
    let mut run = Chronicle::new();
    for day in 0..6 { for who in 0..5 { run.put(PLAIN, at(day + 1, 9, who), 4, &[who, who + 1], 100 + i64::from(who)); } }
    assert_eq!(run.build(), run.build());
}

#[test]
fn a_thing_recorded_twice_in_one_minute_is_one_mirrored_beat_and_only_a_real_repeat_is_a_repeat() {
    let mut run = Chronicle::new();
    // One lending, told from the record of each party.
    run.put(LENT, at(44, 10, 0), 4, &[1, 2], 300);
    run.put(LENT, at(44, 10, 0), 4, &[1, 2], 300);
    // A date kept again an hour later.
    run.put(PLAIN, at(44, 12, 0), 4, &[1, 2], 300);
    run.put(PLAIN, at(44, 13, 0), 4, &[1, 2], 300);
    for event in &mut run.events { event.outing = Some(ExpeditionId(3)); }
    let found = run.build();
    let beats: Vec<&Beat> = found.episodes.iter().flat_map(|scene| scene.beats.iter()).collect();
    let lending = beats.iter().find(|beat| beat.lead_kind == ChronicleKindId(LENT)).expect("the lending is a beat");
    assert_eq!((lending.kind, lending.count()), (BeatKind::Mirror, 2), "two records of one minute are one thing, not a repeat");
    let again = beats.iter().find(|beat| beat.lead_kind == ChronicleKindId(PLAIN)).expect("the date is a beat");
    assert_eq!((again.kind, again.count()), (BeatKind::Repeat, 2), "an hour apart it did happen again");
}

#[test]
fn twenty_two_breaks_of_one_nerve_over_twenty_days_are_one_series_in_time_order() {
    let mut run = Chronicle::new();
    // Each break leaves a different mark, which is the event's value, and the days are given out of order.
    let days = [49u32, 40, 56, 41, 42, 43, 44, 45, 46, 47, 48, 50, 51, 52, 53, 54, 55, 57, 58, 59, 40, 41];
    for (at_day, day) in days.into_iter().enumerate() {
        // The accusation that broke them is the same minute and place, which is what puts a break in the story of the accusations.
        run.put(STOLE, at(day, 9, 0), 4, &[3, 5], 600);
        run.put(BROKE, at(day, 9, 0), 4, &[3], 350 + at_day as i64);
        run.last().value = at_day as i32;
    }
    let found = run.build();
    assert_eq!(found.threads.len(), 1, "one person's nerve at one place is one story");
    let thread = &found.threads[0];
    let series = thread.beats.iter().find(|beat| beat.lead_kind == ChronicleKindId(BROKE)).expect("the breaks are a beat");
    assert_eq!((series.kind, series.count()), (BeatKind::Series, 22), "twenty-two lines are one");
    assert_eq!(series.span, (at(40, 9, 0), at(59, 9, 0)));
    assert_eq!(series.lead, EventId(43), "the most notable of them leads");
    let days: Vec<u32> = thread.beats.iter().map(|beat| beat.span.0.day()).collect();
    assert!(days.windows(2).all(|pair| pair[0] <= pair[1]), "the days of a story read forward: {days:?}");
}

#[test]
fn a_lord_that_changes_form_three_times_is_one_beat_of_three() {
    let mut run = Chronicle::new();
    let when = at(50, 9, 0);
    run.put(ATTEMPT, when, 3, &[10, 11], 400);
    for phase in 1..=3 {
        run.put(SURPRISE, SimTime(when.0 + 5 * phase), 3, &[10, 11], 700);
        run.last().value = phase as i32;
    }
    for event in &mut run.events { event.outing = Some(ExpeditionId(2)); }
    let found = run.build();
    assert_eq!(found.threads.len(), 1);
    let surprise: Vec<&Beat> = found.threads[0].beats.iter().filter(|beat| beat.lead_kind == ChronicleKindId(SURPRISE)).collect();
    assert_eq!(surprise.len(), 1, "no line for each phase");
    assert_eq!((surprise[0].kind, surprise[0].count()), (BeatKind::Series, 3));
}

#[test]
fn people_joining_one_band_over_several_days_are_one_crowd_and_a_join_of_another_band_is_not_among_them() {
    let mut run = Chronicle::new();
    for (day, who, band) in [(2u32, 1u32, 7), (4, 2, 7), (6, 3, 7), (7, 4, 8)] {
        run.put(JOINED, at(day, 9, 0), 4, &[who], 450);
        run.last().value = band;
    }
    let found = run.build();
    let gathered: Vec<&Beat> = found.threads.iter().flat_map(|thread| thread.beats.iter()).filter(|beat| beat.kind == BeatKind::Crowd).collect();
    assert_eq!(gathered.len(), 1, "the three who joined one band are one beat");
    assert_eq!((gathered[0].roster.clone(), gathered[0].varies, gathered[0].span), (vec![PlayerId(1), PlayerId(2), PlayerId(3)], Some(0), (at(2, 9, 0), at(6, 9, 0))));
    let alone: Vec<&Beat> = found.threads.iter().flat_map(|thread| thread.beats.iter()).filter(|beat| beat.roster == [PlayerId(4)]).collect();
    assert_eq!(alone.len(), 1, "the one who joined another band stands alone");
}

#[test]
fn the_days_of_a_story_read_forward_though_a_later_day_holds_an_earlier_phase() {
    let mut run = Chronicle::new();
    run.put(STOLE, at(40, 9, 0), 4, &[3, 5], 600);
    run.put(STOLE, at(41, 9, 0), 4, &[3, 6], 600);
    run.put(HEARTENED, at(41, 9, 0), 4, &[3, 4], 200);
    let found = run.build();
    assert_eq!(found.threads.len(), 1);
    let kinds: Vec<(u32, ChronicleKindId)> = found.threads[0].beats.iter().map(|beat| (beat.span.0.day(), beat.lead_kind)).collect();
    assert_eq!(kinds, [(40, ChronicleKindId(STOLE)), (41, ChronicleKindId(HEARTENED))], "the thefts of day 40 come before the help of day 41, though help is told before theft within a scene");
}
