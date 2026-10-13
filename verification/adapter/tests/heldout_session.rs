use a2_base::ids::PlayerId;
use a2_protocol::{Action, Turn};
use a2_release::{EngineDescriptor, load};
use a2_runtime::{
    AuthorityGeneration, GameSession, InputStage, NormalizedInput, SessionInput, SimInstant,
};
use a2_sim::World;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct BoundaryCase {
    id: String,
    position: String,
    expected: String,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct CheckpointCase {
    id: String,
    checkpoint: String,
    expected_error: String,
}

#[derive(Clone, Deserialize)]
#[serde(untagged)]
enum SessionCase {
    Boundary(BoundaryCase),
    Checkpoint(CheckpointCase),
}

const CASES: &str = include_str!("../../corpus/heldout/session-boundaries.json");
const EXPECTED_BOUNDARIES: [(&str, &str, &str); 3] = [
    (
        "opportunity-one-millisecond-before-cutoff",
        "before-cutoff",
        "scheduled-and-applied",
    ),
    (
        "opportunity-at-cutoff",
        "at-cutoff",
        "scheduled-and-applied",
    ),
    (
        "opportunity-one-millisecond-after-cutoff",
        "after-cutoff",
        "rejected",
    ),
];
const EXPECTED_CHECKPOINTS: [(&str, &str, &str); 4] = [
    (
        "checkpoint-truncated-header",
        "truncated-header",
        "truncated session header",
    ),
    (
        "checkpoint-wrong-magic",
        "wrong-magic",
        "not a game session",
    ),
    (
        "checkpoint-old-format",
        "old-format",
        "session format 1, expected 2",
    ),
    (
        "checkpoint-truncated-payload",
        "truncated-payload",
        "any error",
    ),
];

fn fixture_cases() -> Vec<SessionCase> {
    serde_json::from_str(CASES).expect("authored held-out session cases are valid JSON")
}

fn has_exact_case_roster(cases: &[SessionCase]) -> bool {
    let mut boundaries = Vec::new();
    let mut checkpoints = Vec::new();
    for case in cases {
        match case {
            SessionCase::Boundary(case) => boundaries.push((
                case.id.as_str(),
                case.position.as_str(),
                case.expected.as_str(),
            )),
            SessionCase::Checkpoint(case) => checkpoints.push((
                case.id.as_str(),
                case.checkpoint.as_str(),
                case.expected_error.as_str(),
            )),
        }
    }
    boundaries.sort_unstable();
    checkpoints.sort_unstable();

    let mut expected_boundaries = EXPECTED_BOUNDARIES.to_vec();
    expected_boundaries.sort_unstable();
    let mut expected_checkpoints = EXPECTED_CHECKPOINTS.to_vec();
    expected_checkpoints.sort_unstable();
    boundaries == expected_boundaries && checkpoints == expected_checkpoints
}

#[test]
fn heldout_session_fixture_has_exact_case_roster() {
    assert!(
        has_exact_case_roster(&fixture_cases()),
        "held-out session case identities, kinds, and parameters must match the authored roster"
    );
}

#[test]
fn heldout_session_fixture_rejects_duplicate_replacing_required_case() {
    let mut cases = fixture_cases();
    let original_len = cases.len();
    let required = cases
        .iter()
        .position(|case| {
            matches!(
                case,
                SessionCase::Boundary(BoundaryCase { id, .. })
                    if id == "opportunity-one-millisecond-after-cutoff"
            )
        })
        .expect("fixture contains the after-cutoff case");
    let duplicate = cases
        .iter()
        .position(|case| {
            matches!(
                case,
                SessionCase::Boundary(BoundaryCase { id, .. })
                    if id == "opportunity-at-cutoff"
            )
        })
        .expect("fixture contains the exact-cutoff case");
    cases[required] = cases[duplicate].clone();

    assert_eq!(cases.len(), original_len, "replacement preserves the census");
    assert!(
        !has_exact_case_roster(&cases),
        "a duplicate cannot replace the required after-cutoff case"
    );
}

fn session() -> GameSession {
    let release_path = std::env::var_os("A2_HELDOUT_RELEASE")
        .map(PathBuf::from)
        .expect("set A2_HELDOUT_RELEASE to an engine-compatible release directory");
    let release = load(&release_path, &EngineDescriptor::current())
        .expect("A2_HELDOUT_RELEASE must name a valid engine-compatible release");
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
#[ignore = "requires an explicit engine-compatible release through A2_HELDOUT_RELEASE"]
fn heldout_session_inputs_obey_the_exact_opportunity_cutoff() {
    let cases = fixture_cases();
    assert!(has_exact_case_roster(&cases), "exact held-out case roster");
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
#[ignore = "requires an explicit engine-compatible release through A2_HELDOUT_RELEASE"]
fn heldout_session_restore_rejects_malformed_checkpoint_bytes() {
    let cases = fixture_cases();
    assert!(has_exact_case_roster(&cases), "exact held-out case roster");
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
