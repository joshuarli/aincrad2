//! The dedicated Tolbana MVP release and its first claim.
use std::path::PathBuf;
use a2_base::{ids::PlayerId, SimTime};
use a2_content::Content;
use a2_sim::{Controller, World};
use crate::{AuthorityGeneration, GameSession, InputStage, NormalizedInput, SessionInput, SimInstant};

fn root() -> PathBuf { std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

fn mvp_packs() -> (Content, a2_battle::BattlePack) {
    let root = root();
    let content = a2_cardinal::compile_with_overlays(&root.join("content"), &[root.join("mvp/tolbana.kdl")]).expect("the MVP overlay compiles over Floor 1");
    let battle = a2_cardinal::battle::compile_battle_for_world(&root.join("content"), &content).expect("Floor 1 battles compile against the MVP world");
    (content, battle)
}

#[test]
fn the_mvp_starts_twenty_real_people_in_tolbana_and_claims_one() {
    let (content, battle) = mvp_packs();
    let tolbana = content.locations.iter().find(|location| location.name == "Tolbana").expect("Floor 1 has Tolbana").id;
    assert_eq!(content.population.count, 20);
    assert_eq!(content.population.start, tolbana);
    assert_eq!(content.cast_present().count(), 20, "the twenty places are authored people, not generated slots");

    let world = World::new(&content, &battle, 1);
    assert_eq!(world.players.len(), 20);
    assert!(world.players.iter().all(|player| player.is_alive()));
    assert!(world.players.iter().all(|player| player.body.location == tolbana));
    assert!(world.players.iter().all(|player| matches!(player.controller, Controller::Heuristic)));
    let kirito = world.players.iter().find(|player| content.names[player.name.index()] == "Kirito").expect("the seeded actor is present").id;

    let mut session = GameSession::new(world);
    let opening = session.observe(kirito).expect("the seeded actor observes");
    assert_eq!(opening.here.players.len(), 19, "the whole town is within the local attention policy before the first decision");
    assert!(opening.here.players.iter().all(|seen| seen.player != kirito));

    let claim = NormalizedInput {
        at: SimInstant::from(SimTime(0)),
        after: 0,
        order: 1,
        input: SessionInput::TakeControl { actor: kirito, generation: AuthorityGeneration(1) },
    };
    session.submit_normalized(claim).expect("the claim is ordered and in time");
    let advanced = session.advance_through(SimInstant::from(SimTime(0)), 512).expect("the first minute settles");
    assert!(advanced.outcomes.iter().any(|outcome| outcome.stage == InputStage::Applied), "the claim is applied");
    assert!(matches!(session.world.players[kirito.index()].controller, Controller::External(_)));
    let autonomous: Vec<PlayerId> = session.world.players.iter().filter(|player| player.id != kirito && matches!(player.controller, Controller::Heuristic)).map(|player| player.id).collect();
    assert_eq!(autonomous.len(), 19);
    let decided: u32 = autonomous.iter().map(|player| session.world.players[player.index()].cognition.decisions).sum();
    assert!(decided > 0, "the nineteen autonomous people decide in the first minute");

    let checkpoint = session.checkpoint();
    let restored = GameSession::restore(&content, &battle, &checkpoint).expect("the session checkpoint restores");
    assert_eq!(restored.digest(), session.digest(), "the claim and the first decisions survive a checkpoint");
    assert_eq!(restored.observe(kirito).expect("the restored claim observes").me.location, tolbana);
    assert!(restored.world.players.iter().filter(|player| player.id != kirito).all(|player| matches!(player.controller, Controller::Heuristic)));
}
