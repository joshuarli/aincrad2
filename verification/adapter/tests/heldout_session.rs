use a2_base::ids::PlayerId;
use a2_protocol::{Action, Turn};
use a2_release::{EngineDescriptor, load};
use a2_runtime::{
    AuthorityGeneration, GameSession, InputStage, NormalizedInput, SessionInput, SimInstant,
};
use a2_sim::World;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Deserialize)]
struct BoundaryCase {
    id: String,
    position: String,
    expected: String,
}

#[derive(Deserialize)]
struct CheckpointCase {
    id: String,
    checkpoint: String,
    expected_error: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum SessionCase {
    Boundary(BoundaryCase),
    Checkpoint(CheckpointCase),
}

const CASES: &str = include_str!("../../corpus/heldout/session-boundaries.json");

fn session() -> GameSession {
    let worktree = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("canonical worktree root");
    let repository = worktree
        .ancestors()
        .find(|path| path.join(".git").is_dir())
        .expect("primary repository metadata directory")
        .canonicalize()
        .expect("canonical primary repository root");
    let release = load(
        &repository.join(".work/tmp/resumed-release-984f2d77"),
        &EngineDescriptor::current(),
    )
    .expect("retained development release is valid");
    let packs = release.packs();
    let world = World::new_shared(
        packs.content().clone(),
        packs.battle().clone(),
        0x4845_4c44_4f55_54,
    )
    .told_in(packs.telling().clone());
    GameSession::new(world)
}

fn advance_fully(session: &mut GameSession, horizon: SimInstant) -> Vec<a2_runtime::InputOutcome> {
    let mut outcomes = Vec::new();
    loop {
        let progress = session
            .advance_through(horizon, 10_000)
            .expect("session advances through the finite horizon");
        outcomes.extend(progress.outcomes);
        if !progress.more_due {
            break;
        }
    }
    outcomes
}

fn previous_millisecond(instant: SimInstant) -> Option<SimInstant> {
    if instant.subminute_millis > 0 {
        Some(SimInstant {
            minute: instant.minute,
            subminute_millis: instant.subminute_millis - 1,
        })
    } else if instant.minute.0 > 0 {
        Some(SimInstant {
            minute: a2_base::SimTime(instant.minute.0 - 1),
            subminute_millis: 59_999,
        })
    } else {
        None
    }
}

fn take_control(session: &mut GameSession) {
    let actor = PlayerId(0);
    session
        .submit_normalized(NormalizedInput {
            after: session.position(),
            at: session.now(),
            order: 1,
            input: SessionInput::TakeControl {
                actor,
                generation: AuthorityGeneration(1),
            },
        })
        .expect("control input is admitted");
    let outcomes = advance_fully(session, session.now());
    assert!(outcomes.iter().any(|outcome| {
        outcome.order == 1 && outcome.stage == InputStage::Applied
    }));
}

#[test]
fn heldout_session_inputs_obey_the_exact_opportunity_cutoff() {
    let cases: Vec<SessionCase> = serde_json::from_str(CASES)
        .expect("authored cutoff cases are valid JSON");
    let cases: Vec<_> = cases
        .into_iter()
        .filter_map(|case| match case {
            SessionCase::Boundary(case) => Some(case),
            SessionCase::Checkpoint(_) => None,
        })
        .collect();
    assert_eq!(cases.len(), 3, "three authored cutoff positions");

    for case in cases {
        let mut session = session();
        take_control(&mut session);
        let actor = PlayerId(0);
        let opportunity = session
            .opportunities()
            .into_iter()
            .find(|opportunity| opportunity.actor == actor)
            .expect("external actor has a decision opportunity");

        let (at, expected) = match case.position.as_str() {
            "before-cutoff" => {
                let before = previous_millisecond(opportunity.cutoff)
                    .expect("opportunity cutoff has a preceding instant");
                assert!(before >= opportunity.opened, "{}: cutoff is not immediate", case.id);
                (before, "scheduled-and-applied")
            }
            "at-cutoff" => (opportunity.cutoff, "scheduled-and-applied"),
            "after-cutoff" => {
                advance_fully(&mut session, opportunity.cutoff);
                assert!(!session
                    .opportunities()
                    .iter()
                    .any(|current| current.id == opportunity.id));
                (
                    opportunity
                        .cutoff
                        .checked_add_millis(1)
                        .expect("one millisecond after cutoff is representable"),
                    "rejected",
                )
            }
            other => panic!("{} has unknown cutoff position {other}", case.id),
        };
        assert_eq!(case.expected, expected, "{} authored expectation", case.id);

        session
            .submit_normalized(NormalizedInput {
                after: session.position(),
                at,
                order: 2,
                input: SessionInput::Act {
                    actor,
                    generation: AuthorityGeneration(1),
                    opportunity: opportunity.id,
                    turn: Turn {
                        acts: Vec::new(),
                        action: Action::Wait { minutes: 1 },
                    },
                },
            })
            .expect("timestamp is not older than committed simulation time");

        let outcomes = advance_fully(
            &mut session,
            if at > opportunity.cutoff {
                at
            } else {
                opportunity.cutoff
            },
        );
        match expected {
            "scheduled-and-applied" => {
                assert!(outcomes.iter().any(|outcome| {
                    outcome.order == 2 && outcome.stage == InputStage::Scheduled
                }), "{} admitted the turn", case.id);
                assert!(outcomes.iter().any(|outcome| {
                    outcome.order == 2 && outcome.stage == InputStage::Applied
                }), "{} settled the admitted turn", case.id);
            }
            "rejected" => assert!(outcomes.iter().any(|outcome| {
                outcome.order == 2
                    && outcome.stage == InputStage::Rejected
                    && outcome
                        .result
                        .as_ref()
                        .is_err_and(|error| error.contains("opportunity has settled"))
            }), "{} cannot reopen the settled opportunity", case.id),
            _ => unreachable!("expectations were checked against authored cases"),
        }
    }
}

#[test]
fn heldout_session_restore_rejects_malformed_checkpoint_bytes() {
    let cases: Vec<SessionCase> = serde_json::from_str(CASES)
        .expect("authored checkpoint cases are valid JSON");
    let cases: Vec<_> = cases
        .into_iter()
        .filter_map(|case| match case {
            SessionCase::Boundary(_) => None,
            SessionCase::Checkpoint(case) => Some(case),
        })
        .collect();
    assert_eq!(cases.len(), 4, "four authored malformed checkpoint cases");

    let session = session();
    let content = &session.world.content;
    let battle = &session.world.battle;
    for case in cases {
        let bytes = match case.checkpoint.as_str() {
            "truncated-header" => b"A2G".to_vec(),
            "wrong-magic" => b"NOPE\x02\0\0\0".to_vec(),
            "old-format" => b"A2GS\x01\0\0\0".to_vec(),
            "truncated-payload" => b"A2GS\x02\0\0\0\xff".to_vec(),
            other => panic!("{} has unknown checkpoint kind {other}", case.id),
        };
        let error = GameSession::restore(content, battle, &bytes)
            .expect_err("malformed session checkpoint is rejected");
        if case.expected_error != "any error" {
            assert_eq!(error, case.expected_error, "{}", case.id);
        }
    }
}
