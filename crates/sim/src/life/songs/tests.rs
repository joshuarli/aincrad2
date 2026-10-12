//! Songs at the resolver and in the room: what a song may be made of, the oldest giving way,
//! and two worlds alike but for a song, in which those who heard it welcome its hero.

use super::*;
use crate::life::larder::provisions::{world, P, Q};
use crate::state::Activity;
use a2_base::ids::EpisodeId;
use a2_protocol::{Act, Action, Proposal, Turn};

fn deed(world: &World, name: &str) -> DeedKindId { world.content.deeds.iter().find(|deed| deed.name == name).unwrap_or_else(|| panic!("no deed {name}")).id }
/// `holder` holds, as having seen it, that `subject` did `deed` once.
fn witnessed(world: &mut World, holder: PlayerId, subject: PlayerId, deed: DeedKindId) {
    let key = world.song_key(subject, deed).unwrap();
    world.learn(holder, Belief { learned_event: None, origin: None, evidence: Default::default(), key, value: 1, confidence: Permille::ONE, source: Source::Observed, hops: 0, learned: world.time, contested: false });
}
fn make(world: &mut World, maker: PlayerId, subject: PlayerId, deed: DeedKindId) -> Result<(), Failure> {
    world.players[maker.index()].activity = None;
    let report = world.apply(maker, Turn { acts: vec![Act::MakeSong { subject, deed }], action: Action::Wait { minutes: 1 } });
    world.players[maker.index()].activity = None;
    report.act_failures.into_iter().next().map_or(Ok(()), |(_, failure)| Err(failure))
}
fn told(world: &World, name: &str) -> Vec<(Vec<PlayerId>, i32, Option<i32>)> {
    world.chronicle.iter().filter(|event| world.content.chronicle_kinds[event.kind.index()].name == name).map(|event| (event.actors.clone(), event.value, event.second)).collect()
}
fn person(raw: u32) -> PlayerId { PlayerId(raw) }
/// A session of the tavern where P stands ends now with `attendees` at it.
fn session(world: &mut World, attendees: &[PlayerId]) {
    let town = world.players[P.index()].body.location;
    for (at, &id) in attendees.iter().enumerate() {
        world.players[id.index()].body.location = town;
        world.players[id.index()].activity = Some(Activity { id: EpisodeId(9000 + u32::try_from(at).unwrap()), action: Action::HangOut { slot: 0 }, started: world.time, ends: world.time, attribution: Default::default(), expedition: None });
    }
    world.gossip(town, 0);
}
fn holds(world: &World, holder: PlayerId, subject: PlayerId, deed: DeedKindId) -> bool {
    let key = world.song_key(subject, deed).unwrap();
    world.knowledge_of(holder, &key).is_some_and(|held| held.value > 0)
}

#[test]
fn a_song_is_made_only_of_a_deed_held_and_loud_enough_and_gives_way_to_newer_ones() {
    let mut world = world();
    let town = world.players[P.index()].body.location;
    assert!(world.sings_songs(town), "people begin in a town whose tavern holds sessions");
    let (last_blow, kept_word) = (deed(&world, "boss-last-attack"), deed(&world, "kept-word"));
    let hero = person(2);
    // Not of a deed the maker does not hold, nor of their own, nor of one that weighs too little.
    assert_eq!(make(&mut world, P, hero, last_blow), Err(Failure::InvalidParams), "not held");
    witnessed(&mut world, P, hero, last_blow);
    witnessed(&mut world, P, hero, kept_word);
    witnessed(&mut world, P, P, last_blow);
    assert_eq!(make(&mut world, P, P, last_blow), Err(Failure::InvalidParams), "nobody sings their own deed");
    assert_eq!(make(&mut world, P, hero, kept_word), Err(Failure::InvalidParams), "a kept word is no song");
    make(&mut world, P, hero, last_blow).unwrap();
    assert_eq!(told(&world, "song-made"), [(vec![P, hero], i32::from(last_blow.0), None)]);
    assert_eq!(world.observe(Q).here.life.songs, [SongHere { subject: hero, deed: last_blow, maker: P, made: world.time.day() }]);
    // A town sings a deed of one person once, and nobody makes two songs in a week.
    witnessed(&mut world, Q, hero, last_blow);
    assert_eq!(make(&mut world, Q, hero, last_blow), Err(Failure::InvalidParams));
    witnessed(&mut world, P, person(3), last_blow);
    assert_eq!(make(&mut world, P, person(3), last_blow), Err(Failure::InvalidParams), "the week since P's last song is not out");
    // Out of a town nothing is sung.
    let field = crate::life::larder::provisions::open_ground(&world.content);
    let home = world.players[Q.index()].body.location;
    world.players[Q.index()].body.location = field;
    witnessed(&mut world, Q, person(3), last_blow);
    assert_eq!(make(&mut world, Q, person(3), last_blow), Err(Failure::NotAllowedHere));
    world.players[Q.index()].body.location = home;
    // A town that sings as many songs as it can lets the oldest go for a new one.
    let most = usize::from(world.content.bar.songs_per_town);
    for raw in 0..u32::try_from(most).unwrap() {
        let (maker, subject) = (person(10 + raw), person(30 + raw));
        // A minute apart, the test standing in for the scheduler's wakes in between.
        let next = world.time.plus_minutes(1);
        world.queue.retain(|&(when, _), _| when >= next);
        world.move_clock(next);
        witnessed(&mut world, maker, subject, last_blow);
        make(&mut world, maker, subject, last_blow).unwrap();
    }
    let here: Vec<_> = world.songs.iter().filter(|song| song.town == town).map(|song| song.subject).collect();
    assert_eq!(here.len(), most);
    assert!(!here.contains(&hero), "the first song gave way");
    world.validate_invariants().unwrap();
}

/// Two worlds alike in every way until in one of them P makes a song of a boss's last blow
/// struck by R. One session later everyone at it holds the deed in that world and nobody in the
/// other; and S, who heard the song and has no other reason to, accepts R's invitation to a party
/// that S in the other world refuses.
#[test]
fn a_song_reaches_the_whole_room_and_its_hero_is_welcomed_by_those_who_heard_it() {
    let hero = person(2);
    let room: Vec<PlayerId> = (3..10).map(person).collect();
    // The listener is someone in the room with no tie to the hero: people begin with friends.
    let listener = { let world = world(); room.iter().copied().find(|&id| world.players[id.index()].relations.iter().all(|tie| tie.to != hero)).expect("someone in the room who does not know the hero") };
    let scene = |song: bool| {
        let mut world = world();
        let last_blow = deed(&world, "boss-last-attack");
        witnessed(&mut world, P, hero, last_blow);
        if song { make(&mut world, P, hero, last_blow).unwrap(); }
        session(&mut world, &room);
        (world, last_blow)
    };
    let ((mut sung, last_blow), (mut unsung, _)) = (scene(true), scene(false));
    assert!(room.iter().all(|&id| holds(&sung, id, hero, last_blow)), "everyone in the room heard the song");
    assert!(room.iter().all(|&id| !holds(&unsung, id, hero, last_blow)), "nobody there had heard of it");
    assert_eq!(told(&sung, "song-sung"), [(vec![P, hero], i32::from(last_blow.0), Some(i32::try_from(room.len()).unwrap()))]);
    assert_eq!(sung.songs[0].taught, u16::try_from(room.len()).unwrap());
    // Hearing it again at the next session is the same account, and adds nothing.
    let held = |world: &World| world.knowledge_of(listener, &world.song_key(hero, last_blow).unwrap()).unwrap().confidence;
    let before = held(&sung);
    session(&mut sung, &room);
    assert_eq!(held(&sung), before);
    assert_eq!(told(&sung, "song-sung").len(), 1, "a song sung to a room that knew it is not told");
    // The hero asks the listener to join them. The listener cares for company only so much, and has no tie to the hero.
    let sociability = sung.content.runtime.trait_kind(a2_content::runtime::TraitName::Sociability).unwrap();
    for world in [&mut sung, &mut unsung] {
        let town = world.players[P.index()].body.location;
        for id in [hero, listener] { world.players[id.index()].body.location = town; world.players[id.index()].activity = None; }
        world.players[listener.index()].traits.insert(sociability, Permille::new(350));
        for held in world.players[listener.index()].mind.traits.iter_mut().filter(|held| held.kind == sociability) { held.value = Permille::new(350); }
        world.propose(hero, listener, Proposal::PartyInvite, None).unwrap();
    }
    let accepts = |world: &World| a2_agent::trace(&world.observe(listener), &world.content).proposals.first().expect("the invitation is weighed").accept;
    assert!(accepts(&sung), "one who heard the song of the hero's last blow joins them");
    assert!(!accepts(&unsung), "one who never heard of it does not");
}
