//! Authoritative scene movement: pacing, supersession, interruption and persistence.
use std::sync::{Arc, OnceLock};

use a2_base::{ids::*, Facing, SimInstant, SimTime, TilePoint};
use a2_content::Content;

use crate::{DeathCause, World};
use a2_protocol::{Action, Turn};

fn packs() -> (&'static Arc<Content>, &'static Arc<a2_battle::BattlePack>) {
    static CONTENT: OnceLock<Arc<Content>> = OnceLock::new();
    static BATTLE: OnceLock<Arc<a2_battle::BattlePack>> = OnceLock::new();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let content = CONTENT.get_or_init(|| {
        Arc::new(a2_cardinal::compile_with_overlays(&root.join("content"), &[root.join("mvp/tolbana.kdl")]).expect("the MVP content compiles"))
    });
    let battle = BATTLE.get_or_init(|| {
        Arc::new(a2_cardinal::battle::compile_battle_for_world(&root.join("content"), content).expect("the MVP battle rules compile"))
    });
    (content, battle)
}

fn world() -> World {
    let (content, battle) = packs();
    World::new_shared(Arc::clone(content), Arc::clone(battle), 1)
}

fn instant(millis: u32) -> SimInstant {
    SimInstant::new(SimTime::ZERO, u16::try_from(millis % 60_000).unwrap()).unwrap()
}

#[test]
fn first_appearance_gives_each_resident_a_distinct_tile_near_the_spawn() {
    let mut world = world();
    let content = world.content.clone();
    let scene = content.scene_at(world.players[0].body.location).unwrap();
    let spawn = scene.spawns[0].at;
    let mut positions = Vec::new();
    for player in &world.players {
        let presence = player.scene.as_ref().expect("every resident of a compiled town has a presence");
        assert_eq!(presence.scene, scene.id);
        assert!(presence.motion.is_none(), "a first appearance is not a walk");
        assert!(scene.walkable(presence.at));
        assert!(presence.at.x.abs_diff(spawn.x).max(presence.at.y.abs_diff(spawn.y)) <= 3, "{:?} is not near the gate", presence.at);
        positions.push(presence.at);
    }
    let mut unique = positions.clone();
    unique.sort_by_key(|point| (point.y, point.x));
    unique.dedup();
    assert_eq!(unique.len(), positions.len(), "residents must not share a first tile");
    assert_eq!(world.players[0].scene.as_ref().unwrap().at, spawn, "the first resident takes the spawn tile");

    world.settle_scene(instant(10_000));
    for (player, expected) in world.players.iter().zip(&positions) {
        assert_eq!(&player.scene.as_ref().unwrap().at, expected, "a resident standing still keeps the tile they appeared on");
    }

    let first = world.scene_status(PlayerId(0), instant(0)).unwrap();
    let second = world.scene_status(PlayerId(1), instant(0)).unwrap();
    let mut shared = 0;
    for actor in &first.actors {
        if let Some(seen) = second.actors.iter().find(|other| other.actor == actor.actor) {
            assert_eq!(seen.position, actor.position);
            shared += 1;
        }
    }
    assert!(shared > 0, "the observers share at least one perceived resident");

    let snapshot = world.snapshot();
    let (content, battle) = packs();
    let restored = World::restore(content, battle, &snapshot).expect("a town at rest restores");
    for (player, expected) in restored.players.iter().zip(&positions) {
        assert_eq!(&player.scene.as_ref().unwrap().at, expected, "a reconnect keeps the assigned tile");
    }
}

#[test]
fn a_walk_starts_at_the_arrival_tile_and_arrives_on_the_server_pace() {
    let mut world = world();
    let content = world.content.clone();
    let player = PlayerId(0);
    let location = world.players[player.index()].body.location;
    let scene = content.scene_at(location).unwrap();
    let start = scene.spawns[0].at;
    let target = TilePoint::new(start.x, start.y - 3);
    assert!(scene.path(start, target).is_some(), "the test target is reachable");

    world.move_to(player, scene.id, target, instant(0)).unwrap();
    let presence = world.players[player.index()].scene.clone().unwrap();
    assert_eq!(presence.at, start);
    assert_eq!(presence.facing, Facing::North);
    let motion = presence.motion.unwrap();
    assert_eq!(motion.steps(), 3);
    assert_eq!(motion.generation, 1);
    assert_eq!(motion.arrival, instant(750));
    assert_eq!(world.scene_status(player, instant(0)).unwrap().self_actor.position, start);
    assert_eq!(world.scene_status(player, instant(500)).unwrap().self_actor.position, TilePoint::new(start.x, start.y - 2));

    world.settle_scene(instant(749));
    assert!(world.players[player.index()].scene.as_ref().unwrap().motion.is_some(), "a walk that has not arrived keeps its segment");
    world.settle_scene(instant(750));
    let presence = world.players[player.index()].scene.as_ref().unwrap();
    assert_eq!(presence.at, target);
    assert!(presence.motion.is_none());
    assert_eq!(presence.motion_gen, 1);
    assert_eq!(world.scene_status(player, instant(9000)).unwrap().self_actor.position, target);
    assert!(world.scene_status(player, instant(9000)).unwrap().self_actor.motion.is_none());
}

#[test]
fn a_newer_walk_supersedes_the_old_segment_from_the_tile_reached() {
    let mut world = world();
    let content = world.content.clone();
    let player = PlayerId(0);
    let location = world.players[player.index()].body.location;
    let scene = content.scene_at(location).unwrap();
    let start = scene.spawns[0].at;
    let first = TilePoint::new(start.x, start.y - 4);
    let second = TilePoint::new(start.x, start.y - 6);

    world.move_to(player, scene.id, first, instant(0)).unwrap();
    world.settle_scene(instant(500));
    world.move_to(player, scene.id, second, instant(500)).unwrap();
    let presence = world.players[player.index()].scene.clone().unwrap();
    assert_eq!(presence.motion_gen, 2);
    let motion = presence.motion.unwrap();
    assert_eq!(motion.generation, 2);
    assert_eq!(motion.path[0], TilePoint::new(start.x, start.y - 2), "the second walk begins where the first had reached");
    assert_eq!(motion.path.last(), Some(&second));
    assert_eq!(motion.started, instant(500));
}

#[test]
fn walking_to_the_tile_already_reached_stops_the_walk() {
    let mut world = world();
    let content = world.content.clone();
    let player = PlayerId(0);
    let location = world.players[player.index()].body.location;
    let scene = content.scene_at(location).unwrap();
    let start = scene.spawns[0].at;
    world.move_to(player, scene.id, TilePoint::new(start.x, start.y - 4), instant(0)).unwrap();
    let reached = world.players[player.index()].scene.as_ref().unwrap().position_at(instant(500));
    world.move_to(player, scene.id, reached, instant(500)).unwrap();
    let presence = world.players[player.index()].scene.as_ref().unwrap();
    assert_eq!(presence.at, reached);
    assert!(presence.motion.is_none());
    assert_eq!(presence.motion_gen, 2);
}

#[test]
fn blocked_and_out_of_bounds_targets_are_refused_without_moving() {
    let mut world = world();
    let content = world.content.clone();
    let player = PlayerId(0);
    let location = world.players[player.index()].body.location;
    let scene = content.scene_at(location).unwrap();
    let before = world.players[player.index()].scene.clone();
    for target in [TilePoint::new(0, 0), TilePoint::new(scene.width, 0), TilePoint::new(1000, 1000)] {
        assert!(world.move_to(player, scene.id, target, instant(0)).is_err(), "{target:?} must be refused");
    }
    assert_eq!(world.players[player.index()].scene, before);
}

#[test]
fn a_conflicting_world_activity_stops_the_walk_and_removes_the_scene() {
    let mut world = world();
    let content = world.content.clone();
    let player = PlayerId(0);
    let location = world.players[player.index()].body.location;
    let scene = content.scene_at(location).unwrap();
    let start = scene.spawns[0].at;
    world.move_to(player, scene.id, TilePoint::new(start.x, start.y - 8), instant(0)).unwrap();
    let horunka = content.locations.iter().find(|location| location.name == "Horunka").unwrap().id;
    let report = world.apply(player, Turn { acts: Vec::new(), action: Action::Travel { to: horunka } });
    assert!(report.action_failure.is_none(), "travel to a known route starts: {report:?}");
    assert!(world.players[player.index()].scene.as_ref().unwrap().motion.is_none(), "the walk stops when the body is taken by travel");
    assert!(world.scene_status(player, instant(600_000)).is_none(), "a traveller is not standing in the town");
}

#[test]
fn a_working_activity_refuses_a_walk_but_a_wait_keeps_it() {
    let mut world = world();
    let content = world.content.clone();
    let player = PlayerId(0);
    let location = world.players[player.index()].body.location;
    let scene = content.scene_at(location).unwrap();
    let start = scene.spawns[0].at;
    world.move_to(player, scene.id, TilePoint::new(start.x, start.y - 2), instant(0)).unwrap();
    world.players[player.index()].activity = Some(crate::Activity {
        id: EpisodeId(0),
        action: Action::Wait { minutes: 5 },
        started: SimTime::ZERO,
        ends: SimTime(5),
        attribution: Default::default(),
        expedition: None,
    });
    world.settle_scene(instant(500));
    world.move_to(player, scene.id, TilePoint::new(start.x, start.y - 3), instant(500)).expect("a walk continues while waiting");
    world.players[player.index()].activity.as_mut().unwrap().action = Action::Hunt { hours: 1 };
    assert!(world.move_to(player, scene.id, TilePoint::new(start.x, start.y - 4), instant(600)).is_err(), "a hunt owns the body");
}

#[test]
fn death_stops_the_walk_and_removes_the_presence_from_view() {
    let mut world = world();
    let content = world.content.clone();
    let player = PlayerId(0);
    let location = world.players[player.index()].body.location;
    let scene = content.scene_at(location).unwrap();
    let start = scene.spawns[0].at;
    world.move_to(player, scene.id, TilePoint::new(start.x, start.y - 8), instant(0)).unwrap();
    world.die(player, location, &[], &[], &[], DeathCause::Bleeding);
    assert!(!world.players[player.index()].is_alive());
    assert!(world.players[player.index()].scene.as_ref().unwrap().motion.is_none());
    assert!(world.scene_status(player, instant(0)).is_none());
}

#[test]
fn leaving_and_returning_replaces_the_presence_at_the_gate_used() {
    let mut world = world();
    let content = world.content.clone();
    let player = PlayerId(0);
    let tolbana = world.players[player.index()].body.location;
    let scene = content.scene_at(tolbana).unwrap();
    let start = scene.spawns[0].at;
    world.move_to(player, scene.id, TilePoint::new(start.x, start.y - 8), instant(0)).unwrap();
    let horunka = content.locations.iter().find(|location| location.name == "Horunka").unwrap().id;
    world.place_player(player, horunka);
    assert!(world.players[player.index()].scene.is_none(), "Horunka has no compiled scene");
    assert_eq!(world.players[player.index()].body.location, horunka);
    world.place_player(player, tolbana);
    let presence = world.players[player.index()].scene.as_ref().expect("re-entry places the actor in Tolbana");
    let exit = scene.exits.iter().find(|exit| exit.to == horunka).expect("Tolbana has a Horunka road");
    assert_eq!(presence.at, exit.at);
    assert_eq!(presence.facing, Facing::East);
    assert!(presence.motion.is_none());
    assert_eq!(presence.scene, scene.id);
}

#[test]
fn a_snapshot_taken_mid_walk_restores_the_same_segment_and_hash() {
    let mut world = world();
    let content = world.content.clone();
    let player = PlayerId(0);
    let location = world.players[player.index()].body.location;
    let scene = content.scene_at(location).unwrap();
    let start = scene.spawns[0].at;
    world.move_to(player, scene.id, TilePoint::new(start.x, start.y - 8), instant(0)).unwrap();
    world.settle_scene(instant(750));
    let snapshot = world.snapshot();
    let hash = world.hash();
    let (content, battle) = packs();
    let restored = World::restore(content, battle, &snapshot).expect("a mid-walk snapshot restores");
    assert_eq!(restored.hash(), hash);
    assert_eq!(restored.snapshot(), snapshot);
    assert_eq!(restored.players[player.index()].scene, world.players[player.index()].scene);
    assert_eq!(restored.scene_status(player, instant(750)), world.scene_status(player, instant(750)));
}

#[test]
fn a_tampered_presence_is_refused_by_the_world_invariants() {
    let mut world = world();
    let content = world.content.clone();
    let player = PlayerId(0);
    let location = world.players[player.index()].body.location;
    let scene = content.scene_at(location).unwrap();
    let start = scene.spawns[0].at;
    world.move_to(player, scene.id, TilePoint::new(start.x, start.y - 3), instant(0)).unwrap();
    world.players[player.index()].scene.as_mut().unwrap().motion.as_mut().unwrap().path[1] = TilePoint::new(0, 0);
    assert!(world.validate_invariants().is_err());

    world.players[player.index()].scene.as_mut().unwrap().motion = None;
    world.players[player.index()].scene.as_mut().unwrap().scene = SceneId(999);
    assert!(world.validate_invariants().is_err());

    world.players[player.index()].scene.as_mut().unwrap().scene = scene.id;
    world.players[player.index()].scene.as_mut().unwrap().at = start;
    world.players[player.index()].scene.as_mut().unwrap().motion = Some(a2_base::SceneMotion {
        path: vec![start, TilePoint::new(start.x, start.y - 1)],
        started: instant(0),
        arrival: instant(250),
        generation: 2,
    });
    world.players[player.index()].scene.as_mut().unwrap().motion_gen = 2;
    world.players[player.index()].life = crate::Life::Dead { at: SimTime::ZERO, event: EventId(0) };
    assert!(world.validate_invariants().is_err());
}

#[test]
fn an_agent_activity_walks_to_the_venue_its_own_action_names() {
    let mut world = world();
    let content = world.content.clone();
    let player = PlayerId(0);
    let location = world.players[player.index()].body.location;
    let scene = content.scene_at(location).unwrap();
    let tavern = scene.anchors.iter().find(|anchor| anchor.kind == a2_content::AnchorKind::Tavern).expect("Tolbana has its tavern").at;
    world.time = SimTime(120);
    let report = world.apply(player, Turn { acts: Vec::new(), action: Action::HangOut { slot: 2 } });
    assert!(report.action_failure.is_none(), "{report:?}");
    let activity = world.players[player.index()].activity.clone().expect("the session began");
    let presence = world.players[player.index()].scene.clone().expect("the actor stays in the scene");
    let motion = presence.motion.clone().expect("the tavern is not the arrival tile");
    assert_eq!(presence.walk_of, Some(activity.id));
    assert_eq!(motion.path.last(), Some(&tavern));
    assert_eq!(motion.path[0], scene.spawns[0].at);

    let seen = world.scene_status(PlayerId(1), instant(0)).expect("the observer stands in the town");
    let actor = seen.actors.iter().find(|actor| actor.actor == player).expect("a real actor is visible to the observer");
    assert_eq!(actor.position, motion.path[0]);
    assert!(seen.actors.windows(2).all(|pair| pair[0].actor < pair[1].actor), "the visible actors are ordered by id");
    assert!(seen.actors.iter().all(|other| other.actor != PlayerId(1)), "the observer is named once, by self");
    let other = world.scene_status(PlayerId(2), instant(0)).expect("a second observer stands in the town");
    assert!(seen.actors.iter().any(|actor| actor.actor == PlayerId(2)) && other.actors.iter().any(|actor| actor.actor == PlayerId(1)));
    assert!(seen.actors.iter().all(|actor| actor.actor != PlayerId(1)) && other.actors.iter().all(|actor| actor.actor != PlayerId(2)));
}

#[test]
fn a_successful_purchase_walks_to_the_stall_the_act_names() {
    let mut world = world();
    let content = world.content.clone();
    let player = PlayerId(0);
    let location = world.players[player.index()].body.location;
    let scene = content.scene_at(location).unwrap();
    let (vendor_id, anchor) = scene.anchors.iter().find_map(|anchor| match anchor.target {
        a2_content::AnchorTarget::Vendor(id) => Some((id, anchor.at)),
        _ => None,
    }).expect("Tolbana has a stall anchor");
    let vendor = content.vendors.iter().find(|vendor| vendor.id == vendor_id && vendor.location == location && !vendor.stock.is_empty()).expect("the anchored vendor is stocked");
    let item = vendor.stock[0].item;
    world.players[player.index()].wallet = 10_000;
    let report = world.apply(player, Turn { acts: vec![a2_protocol::Act::Buy { vendor: vendor.id, item, qty: 1 }], action: Action::Wait { minutes: 5 } });
    assert!(report.act_failures.is_empty(), "{report:?}");
    let presence = world.players[player.index()].scene.clone().expect("the buyer stays in the scene");
    assert_eq!(presence.motion.expect("the stall is not where they stood").path.last(), Some(&anchor));
}

#[test]
fn ending_the_activity_clears_only_the_walk_it_owned() {
    let mut world = world();
    let content = world.content.clone();
    let player = PlayerId(0);
    let location = world.players[player.index()].body.location;
    let scene = content.scene_at(location).unwrap();
    let report = world.apply(player, Turn { acts: Vec::new(), action: Action::RestToHeal { hours: 4 } });
    assert!(report.action_failure.is_none(), "{report:?}");
    world.settle_scene(instant(500));
    assert!(world.players[player.index()].scene.as_ref().unwrap().motion.is_some(), "the walk is still under way");

    world.current_episode_ended(player, crate::tuning_trace::EpisodeEnd::Interrupted);
    let presence = world.players[player.index()].scene.as_ref().unwrap();
    assert!(presence.motion.is_none(), "an interrupted activity cannot keep animating");
    assert_eq!(presence.walk_of, None);
    assert_eq!(presence.at, scene.spawns[0].at, "it stops at the committed instant");
}

#[test]
fn completing_the_activity_stops_its_walk_and_leaves_one_presence() {
    let mut world = world();
    let player = PlayerId(0);
    let report = world.apply(player, Turn { acts: Vec::new(), action: Action::RestToHeal { hours: 4 } });
    assert!(report.action_failure.is_none(), "{report:?}");
    world.settle_scene(instant(500));
    let activity = world.players[player.index()].activity.clone().expect("rest runs");
    world.players[player.index()].controller = crate::Controller::External(0);
    world.run_until(activity.ends);
    assert!(world.players[player.index()].activity.is_none(), "the rest completed");
    let presence = world.players[player.index()].scene.as_ref().expect("the actor is still in the town");
    assert!(presence.motion.is_none(), "a completed activity leaves no stale segment");
    assert_eq!(presence.walk_of, None);
}

#[test]
fn leaving_and_returning_changes_the_visible_set_and_keeps_one_appearance() {
    let mut world = world();
    let content = world.content.clone();
    let observer = PlayerId(0);
    let traveller = PlayerId(1);
    let tolbana = world.players[traveller.index()].body.location;
    let horunka = content.locations.iter().find(|location| location.name == "Horunka").unwrap().id;
    let before = world.scene_status(observer, instant(0)).expect("the observer stands in the town");
    let look = before.actors.iter().find(|actor| actor.actor == traveller).expect("a townsperson is visible").appearance.clone();
    assert_eq!(before.actors.iter().filter(|actor| actor.actor == traveller).count(), 1);

    world.place_player(traveller, horunka);
    let away = world.scene_status(observer, instant(0)).expect("the observer still stands in the town");
    assert!(away.actors.iter().all(|actor| actor.actor != traveller), "an actor out of the town is not in its scene");

    world.place_player(traveller, tolbana);
    let back = world.scene_status(observer, instant(0)).expect("the observer still stands in the town");
    let returning: Vec<_> = back.actors.iter().filter(|actor| actor.actor == traveller).collect();
    assert_eq!(returning.len(), 1, "re-entry yields exactly one representation");
    assert_eq!(returning[0].appearance, look, "the same person keeps the same look");
}

#[test]
fn a_dead_actor_is_not_projected_into_the_scene() {
    let mut world = world();
    let observer = PlayerId(0);
    let dead = PlayerId(1);
    let location = world.players[dead.index()].body.location;
    world.die(dead, location, &[], &[], &[], DeathCause::Bleeding);
    assert!(!world.players[dead.index()].is_alive());
    let seen = world.scene_status(observer, instant(0)).expect("the observer stands in the town");
    assert!(seen.actors.iter().all(|actor| actor.actor != dead), "a dead actor leaves no ghost");
    assert!(world.scene_status(dead, instant(0)).is_none(), "a dead actor has no scene view");
}
