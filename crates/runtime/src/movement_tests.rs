//! Movement on the authoritative input path: ordering, receipt outcomes and replay.
use std::sync::{Arc, OnceLock};

use a2_base::{ids::*, SimInstant, SimTime, TilePoint};
use a2_content::Content;
use a2_sim::{Life, World};

use crate::{AuthorityGeneration, GameSession, InputStage, NormalizedInput, SessionInput};
use a2_protocol::{Action, Failure, Turn};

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

fn session() -> GameSession {
    let (content, battle) = packs();
    GameSession::new(World::new_shared(Arc::clone(content), Arc::clone(battle), 1))
}

fn instant(millis: u32) -> SimInstant {
    SimInstant::new(SimTime::ZERO, u16::try_from(millis % 60_000).unwrap()).unwrap()
}

fn take_control(session: &mut GameSession, actor: PlayerId) -> AuthorityGeneration {
    take_control_at(session, 1, actor)
}

fn take_control_at(session: &mut GameSession, order: u32, actor: PlayerId) -> AuthorityGeneration {
    let generation = AuthorityGeneration(1);
    session
        .submit_normalized(NormalizedInput {
            at: SimInstant::from(SimTime::ZERO),
            order,
            after: session.position(),
            input: SessionInput::TakeControl { actor, generation },
        })
        .unwrap();
    session.advance_through(SimInstant::from(SimTime::ZERO), 64).unwrap();
    generation
}

fn scene_of(session: &GameSession, actor: PlayerId) -> (SceneId, TilePoint, LocationId) {
    let content = session.world.content.clone();
    let location = session.world.players[actor.index()].body.location;
    let scene = content.scene_at(location).expect("the actor's location has a compiled scene");
    (scene.id, scene.spawns[0].at, location)
}

fn submit_move(session: &mut GameSession, order: u32, actor: PlayerId, generation: AuthorityGeneration, scene: SceneId, to: TilePoint, at: SimInstant) {
    session
        .submit_normalized(NormalizedInput {
            at,
            order,
            after: session.position(),
            input: SessionInput::MoveTo { actor, generation, scene, to },
        })
        .unwrap();
}

#[test]
fn a_move_input_sets_the_segment_and_the_observation_progresses() {
    let mut session = session();
    let actor = PlayerId(0);
    let generation = take_control(&mut session, actor);
    let (scene, start, _) = scene_of(&session, actor);
    let target = TilePoint::new(start.x, start.y - 3);
    assert_eq!(session.observe(actor).unwrap().scene.unwrap().self_actor.position, start);

    submit_move(&mut session, 2, actor, generation, scene, target, instant(0));
    let advanced = session.advance_through(instant(0), 8).unwrap();
    assert!(advanced.outcomes.iter().any(|outcome| outcome.order == 2 && outcome.stage == InputStage::Applied), "{:?}", advanced.outcomes);
    let opening = session.observe(actor).unwrap().scene.unwrap();
    assert_eq!(opening.self_actor.position, start);
    assert_eq!(opening.self_actor.motion.as_ref().unwrap().generation, 1);

    session.advance_through(instant(500), 8).unwrap();
    let midway = session.observe(actor).unwrap().scene.unwrap();
    assert_eq!(midway.self_actor.position, TilePoint::new(start.x, start.y - 2));
    assert!(midway.self_actor.motion.is_some());

    session.advance_through(instant(750), 8).unwrap();
    let arrived = session.observe(actor).unwrap().scene.unwrap();
    assert_eq!(arrived.self_actor.position, target);
    assert!(arrived.self_actor.motion.is_none());
}

#[test]
fn two_controlled_actors_see_each_other_move_once_in_the_same_scene() {
    let mut session = session();
    let first = PlayerId(0);
    let second = PlayerId(1);
    let first_generation = AuthorityGeneration(1);
    for (order, actor) in [(1, first), (2, second)] {
        session
            .submit_normalized(NormalizedInput {
                at: SimInstant::from(SimTime::ZERO),
                order,
                after: session.position(),
                input: SessionInput::TakeControl { actor, generation: AuthorityGeneration(1) },
            })
            .unwrap();
    }
    session.advance_through(SimInstant::from(SimTime::ZERO), 64).unwrap();
    let (scene, start, _) = scene_of(&session, first);
    let seen = session.observe(second).unwrap().scene.expect("the second actor stands in the town");
    assert!(seen.actors.iter().any(|actor| actor.actor == first), "the two actors perceive one another");
    let target = TilePoint::new(start.x, start.y - 3);
    submit_move(&mut session, 3, first, first_generation, scene, target, instant(0));
    session.advance_through(instant(500), 16).unwrap();

    let after = session.observe(second).unwrap().scene.expect("the second actor still stands in the town");
    let moved: Vec<_> = after.actors.iter().filter(|actor| actor.actor == first).collect();
    assert_eq!(moved.len(), 1, "a moving actor is projected once");
    assert_eq!(moved[0].position, TilePoint::new(start.x, start.y - 2));
    let other = session.observe(first).unwrap().scene.expect("the first actor still stands in the town");
    assert_eq!(other.actors.iter().filter(|actor| actor.actor == second).count(), 1, "the other actor is projected once");
}

#[test]
fn an_act_submitted_in_reach_is_refused_when_the_actor_walks_away_before_it_settles() {
    let mut session = session();
    let actor = PlayerId(0);
    let generation = take_control(&mut session, actor);
    let (scene, start, location) = scene_of(&session, actor);
    let content = session.world.content.clone();
    let compiled = content.scene_at(location).unwrap();
    let (vendor_id, anchor) = compiled.anchors.iter().find_map(|anchor| match anchor.target {
        a2_content::AnchorTarget::Vendor(id) => Some((id, anchor.at)),
        _ => None,
    }).expect("the square has a stall");
    let stocked = content.vendors.iter().find(|vendor| vendor.id == vendor_id && vendor.location == location && !vendor.stock.is_empty()).expect("the stall is stocked");
    let item = stocked.stock[0].item;

    submit_move(&mut session, 2, actor, generation, scene, anchor, instant(0));
    session.advance_through(instant(10_000), 64).unwrap();
    let at_stall = session.observe(actor).unwrap().scene.unwrap().self_actor.position;
    assert_eq!(at_stall, anchor, "the buyer reaches the stall before the turn");

    let slot = session.opportunities().into_iter().find(|slot| slot.actor == actor).expect("the buyer has a decision opportunity");
    let buy = Turn { acts: vec![a2_protocol::Act::Buy { vendor: vendor_id, item, qty: 1 }], action: Action::Wait { minutes: 30 } };
    session.submit_normalized(NormalizedInput {
        at: instant(10_000),
        order: 3,
        after: session.position(),
        input: SessionInput::Act { actor, generation, opportunity: slot.id, turn: buy },
    }).unwrap();
    submit_move(&mut session, 4, actor, generation, scene, start, instant(10_000));

    let mut applied = None;
    for _ in 0..10_000 {
        let progress = session.advance_through(slot.cutoff, 64).unwrap();
        if let Some(outcome) = progress.outcomes.into_iter().find(|outcome| outcome.order == 3 && outcome.stage == InputStage::Applied) {
            applied = Some(outcome);
            break;
        }
        if !progress.more_due { break; }
    }
    let outcome = applied.expect("the queued purchase settles at its cutoff");
    let report = outcome.result.unwrap().expect("an applied act carries its report");
    assert_eq!(report.act_failures, vec![(0, Failure::TooFar)], "the stall is checked at submission, not at decision time");
}

#[test]
fn a_rejected_move_is_a_receipt_outcome_and_leaves_the_position_alone() {
    let mut session = session();
    let actor = PlayerId(0);
    let generation = take_control(&mut session, actor);
    let (scene, start, _) = scene_of(&session, actor);
    submit_move(&mut session, 2, actor, generation, scene, TilePoint::new(0, 0), instant(0));
    let advanced = session.advance_through(instant(0), 8).unwrap();
    let outcome = advanced.outcomes.iter().find(|outcome| outcome.order == 2).expect("the refused move reports an outcome");
    assert_eq!(outcome.stage, InputStage::Rejected);
    assert!(outcome.result.as_ref().err().is_some_and(|reason| reason.contains("blocked")), "{:?}", outcome.result);
    assert_eq!(session.observe(actor).unwrap().scene.unwrap().self_actor.position, start);
}

#[test]
fn a_later_move_supersedes_the_earlier_segment_in_commit_order() {
    let mut session = session();
    let actor = PlayerId(0);
    let generation = take_control(&mut session, actor);
    let (scene, start, _) = scene_of(&session, actor);
    submit_move(&mut session, 2, actor, generation, scene, TilePoint::new(start.x, start.y - 4), instant(0));
    session.advance_through(instant(250), 8).unwrap();
    let first = session.observe(actor).unwrap().scene.unwrap();
    assert_eq!(first.self_actor.position, TilePoint::new(start.x, start.y - 1));

    submit_move(&mut session, 3, actor, generation, scene, TilePoint::new(start.x, start.y - 6), instant(250));
    let advanced = session.advance_through(instant(250), 8).unwrap();
    assert!(advanced.outcomes.iter().any(|outcome| outcome.order == 3 && outcome.stage == InputStage::Applied));
    let second = session.observe(actor).unwrap().scene.unwrap();
    let motion = second.self_actor.motion.expect("the newer walk is authoritative");
    assert_eq!(motion.generation, 2);
    assert_eq!(motion.path[0], first.self_actor.position, "the newer walk begins where the earlier one had reached");
    assert_eq!(motion.path.last(), Some(&TilePoint::new(start.x, start.y - 6)));
}

#[test]
fn a_checkpoint_taken_mid_walk_restores_the_same_segment_and_digest() {
    let (content, battle) = packs();
    let mut session = session();
    let actor = PlayerId(0);
    let generation = take_control(&mut session, actor);
    let (scene, start, _) = scene_of(&session, actor);
    submit_move(&mut session, 2, actor, generation, scene, TilePoint::new(start.x, start.y - 4), instant(0));
    session.advance_through(instant(250), 8).unwrap();
    let checkpoint = session.checkpoint();
    let digest = session.digest();
    let observation = session.observe(actor).unwrap();
    assert!(observation.scene.as_ref().unwrap().self_actor.motion.is_some());

    let mut restored = GameSession::restore(content, battle, &checkpoint).expect("a mid-walk checkpoint restores");
    assert_eq!(restored.digest(), digest);
    assert_eq!(restored.observe(actor).unwrap(), observation);

    session.advance_through(instant(1_000), 8).unwrap();
    restored.advance_through(instant(1_000), 8).unwrap();
    assert_eq!(restored.digest(), session.digest());
    assert_eq!(restored.observe(actor).unwrap(), session.observe(actor).unwrap());
    assert_eq!(restored.observe(actor).unwrap().scene.unwrap().self_actor.position, TilePoint::new(start.x, start.y - 4));
}

#[test]
fn replaying_the_same_inputs_reaches_the_same_state_and_digest() {
    fn run() -> ([u8; 32], crate::SimInstant, a2_protocol::Observation) {
        let mut session = session();
        let actor = PlayerId(0);
        let generation = take_control(&mut session, actor);
        let (scene, start, _) = scene_of(&session, actor);
        submit_move(&mut session, 2, actor, generation, scene, TilePoint::new(start.x, start.y - 4), instant(0));
        session.advance_through(instant(250), 8).unwrap();
        submit_move(&mut session, 3, actor, generation, scene, TilePoint::new(start.x, start.y - 1), instant(250));
        session.advance_through(instant(500), 8).unwrap();
        submit_move(&mut session, 4, actor, generation, scene, TilePoint::new(0, 0), instant(500));
        session.advance_through(instant(1_000), 8).unwrap();
        (session.digest(), session.now(), session.observe(actor).unwrap())
    }
    let (first_digest, first_now, first_observation) = run();
    let (second_digest, second_now, second_observation) = run();
    assert_eq!(first_digest, second_digest);
    assert_eq!(first_now, second_now);
    assert_eq!(first_observation, second_observation);
}

#[test]
fn two_readers_see_the_same_authoritative_position_and_a_read_changes_nothing() {
    let mut session = session();
    let actor = PlayerId(0);
    let generation = take_control(&mut session, actor);
    let (scene, start, _) = scene_of(&session, actor);
    submit_move(&mut session, 2, actor, generation, scene, TilePoint::new(start.x, start.y - 3), instant(0));
    session.advance_through(instant(500), 8).unwrap();
    let first = session.observe(actor).unwrap();
    let second = session.observe(actor).unwrap();
    assert_eq!(first.scene, second.scene);
    assert_eq!(first.scene.unwrap().self_actor.position, TilePoint::new(start.x, start.y - 2));
    let digest = session.digest();
    let _ = session.observe(actor).unwrap();
    assert_eq!(session.digest(), digest);
}

#[test]
fn death_removes_the_scene_and_a_dead_actor_cannot_move() {
    let mut session = session();
    let actor = PlayerId(0);
    let generation = take_control(&mut session, actor);
    let (scene, start, _) = scene_of(&session, actor);
    submit_move(&mut session, 2, actor, generation, scene, TilePoint::new(start.x, start.y - 4), instant(0));
    session.advance_through(instant(250), 8).unwrap();
    session.world.players[actor.index()].life = Life::Dead { at: SimTime::ZERO, event: EventId(0) };
    session.world.stop_scene_motion(actor, instant(250));
    assert!(session.observe(actor).unwrap().scene.is_none());

    submit_move(&mut session, 3, actor, generation, scene, TilePoint::new(start.x, start.y - 1), instant(250));
    let advanced = session.advance_through(instant(250), 8).unwrap();
    let outcome = advanced.outcomes.iter().find(|outcome| outcome.order == 3).expect("a dead actor's move reports an outcome");
    assert_eq!(outcome.stage, InputStage::Rejected);
}

#[test]
fn a_move_before_its_control_claim_is_rejected_and_after_it_is_applied() {
    let mut session = session();
    let actor = PlayerId(0);
    let (scene, start, _) = scene_of(&session, actor);
    let generation = AuthorityGeneration(1);
    submit_move(&mut session, 1, actor, AuthorityGeneration(9), scene, TilePoint::new(start.x, start.y - 2), instant(0));
    session
        .submit_normalized(NormalizedInput {
            at: instant(0),
            order: 2,
            after: session.position(),
            input: SessionInput::TakeControl { actor, generation },
        })
        .unwrap();
    let first = session.advance_through(instant(0), 8).unwrap();
    assert!(first.outcomes.iter().any(|outcome| outcome.order == 1 && outcome.stage == InputStage::Rejected));
    assert_eq!(session.observe(actor).unwrap().scene.unwrap().self_actor.position, start);

    submit_move(&mut session, 3, actor, generation, scene, TilePoint::new(start.x, start.y - 2), instant(0));
    let accepted = session.advance_through(instant(0), 8).unwrap();
    assert!(accepted.outcomes.iter().any(|outcome| outcome.order == 3 && outcome.stage == InputStage::Applied));
}

#[test]
fn observing_the_scene_never_changes_the_simulation() {
    let mut watched = session();
    let mut quiet = session();
    for millis in [0u32, 250, 500, 750, 1_000, 1_250, 1_500] {
        let horizon = instant(millis);
        watched.advance_through(horizon, 64).unwrap();
        quiet.advance_through(horizon, 64).unwrap();
        for actor in 0..watched.world.players.len() {
            let seen = watched.observe(PlayerId(actor as u32)).expect("every living actor observes");
            if let Some(scene) = &seen.scene {
                assert_eq!(scene.cursor, watched.now(), "the cursor is the instant the actors were read at");
                assert!(scene.actors.windows(2).all(|pair| pair[0].actor < pair[1].actor), "visible actors are ordered");
                assert!(scene.actors.iter().all(|other| other.actor != PlayerId(actor as u32)), "the observer is not repeated in actors");
                assert!(scene.actors.iter().all(|other| other.appearance.variant < 6), "the look is one of the authored variants");
            }
        }
    }
    assert_eq!(watched.digest(), quiet.digest(), "reading the scene has no causal effect");
    assert_eq!(watched.world.hash(), quiet.world.hash());
    assert_eq!(watched.observe(PlayerId(0)).unwrap().scene, quiet.observe(PlayerId(0)).unwrap().scene);
}
