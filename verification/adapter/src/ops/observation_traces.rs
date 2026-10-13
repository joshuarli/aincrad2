//! Fixed, native observation traces over the public session API.
//!
//! The report is a checker result for the exact cases below. It does not compare Rust
//! execution with Lean, and the quiet prefix ends before the first policy-authorized view
//! change.

use std::collections::BTreeSet;
use std::path::Path;

use a2_base::ids::PlayerId;
use a2_protocol::{Action, NormalizedInput, SessionInput, Turn};
use a2_runtime::{AuthorityGeneration, GameSession};
use a2_sim::World;
use serde::Serialize;
use serde_json::{Value, json};

const INF10_READS: &str = "session-observation-decision-journal-reads-inert";
const INF12_HIDDEN: &str = "stranger-through-action-restore-revocation";
const INF12_CONTROL: &str = "holder-control-authorizes-wallet-disclosure";
const OBSERVER: PlayerId = PlayerId(0);
const SECRET_HOLDER: PlayerId = PlayerId(1);
const BALANCING_HOLDER: PlayerId = PlayerId(2);

/// Run the registered native observation trace cases and return their structured report.
///
/// The result is a bounded checker run over the repository's current content. It records the
/// exact public session surfaces read and the exact hashes compared; it is not a Lean oracle.
pub fn check_observation_traces(repo_root: &Path) -> Result<Value, String> {
    let corpus = read_corpus(repo_root)?;
    let content_dir = repo_root.join("content");
    let mut content = a2_cardinal::compile(&content_dir)
        .map_err(|error| format!("compile content: {error:?}"))?;
    content.population.count = 8;
    content.population.cast = false;
    content
        .resolve_runtime()
        .map_err(|error| format!("resolve content: {error:?}"))?;
    let battle = a2_cardinal::battle::compile_battle(&content_dir)
        .map_err(|error| format!("compile battle pack: {error:?}"))?;
    let base = World::new(&content, &battle, 71);
    require(base.players.len() >= 3, "fixture requires at least three people")?;
    require(!base.players.is_empty(), "fixture world is empty")?;
    base.validate_invariants()
        .map_err(|error| format!("base world is invalid: {error}"))?;

    let mut hidden = base.clone();
    hidden.players[SECRET_HOLDER.index()].wallet = hidden.players[SECRET_HOLDER.index()]
        .wallet
        .checked_add(1)
        .ok_or("secret holder wallet overflow")?;
    hidden.players[BALANCING_HOLDER.index()].wallet = hidden.players[BALANCING_HOLDER.index()]
        .wallet
        .checked_sub(1)
        .ok_or("balancing holder has no coin to transfer")?;
    hidden
        .validate_invariants()
        .map_err(|error| format!("paired world is invalid: {error}"))?;
    require(
        hidden.hash() != base.hash(),
        "selected truth change did not alter the full world snapshot hash",
    )?;
    let mut neutralized = hidden.clone();
    neutralized.players[SECRET_HOLDER.index()].wallet = base.players[SECRET_HOLDER.index()].wallet;
    neutralized.players[BALANCING_HOLDER.index()].wallet = base.players[BALANCING_HOLDER.index()].wallet;
    require(
        neutralized.snapshot() == base.snapshot(),
        "the paired initial worlds differ outside the two selected wallet facts",
    )?;
    let initial_observer_views_equal = observation(&base, OBSERVER)? == observation(&hidden, OBSERVER)?;
    require(
        initial_observer_views_equal,
        "stranger observation changed before an authorized disclosure boundary",
    )?;

    let hidden_trace = run_hidden_session_trace(&base, &hidden)?;
    let disclosure_control = run_holder_disclosure_control(&base, &hidden)?;
    let read_check = run_read_inertness_trace(&base)?;

    let expected_ids = [INF10_READS, INF12_HIDDEN, INF12_CONTROL];
    for id in expected_ids {
        require(
            corpus["cases"]
                .as_array()
                .is_some_and(|cases| cases.iter().any(|case| case["id"] == id)),
            format!("corpus has no case {id}"),
        )?;
    }

    Ok(json!({
        "schema": "a2-observation-traces-report/1",
        "evidence_class": "checker-run",
        "status": "pass",
        "native_lean_comparison": "none",
        "contracts": ["INF-10", "INF-12"],
        "fields_checked": [
            "serialized GameSession::observe Observation",
            "serialized a2_agent::decide Turn",
            "serialized GameSession::decisions",
            "serialized World::journal entries",
            "GameSession::opportunities",
            "GameSession::controls",
            "GameSession::input_log and pending_inputs",
            "World::hash over World::snapshot bytes",
            "GameSession::digest over checkpoint bytes"
        ],
        "truth_secret": {
            "field": "self.col",
            "subject": SECRET_HOLDER.0,
            "balancing_subject": BALANCING_HOLDER.0,
            "transfer": 1,
            "valid_worlds": true,
            "initial_snapshot_diff_only_in_selected_wallets": true,
            "observer": OBSERVER.0,
            "class": "own-state",
            "initial_relation": "stranger",
            "precision": "exact"
        },
        "inf10": read_check,
        "cases": [hidden_trace, disclosure_control],
        "excluded_side_channels": [
            "wall-clock and scheduling latency",
            "panics and panic text",
            "allocation and memory counters",
            "non-causal decision tallies",
            "encoded size",
            "database timing",
            "server principal authentication"
        ],
        "corpus_schema": corpus["schema"]
    }))
}

fn read_corpus(repo_root: &Path) -> Result<Value, String> {
    let path = repo_root.join("verification/corpus/paired/observation-traces.json");
    let bytes = std::fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let corpus: Value = serde_json::from_slice(&bytes)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    require(
        corpus["schema"] == "a2-observation-traces/1",
        "unsupported observation trace corpus schema",
    )?;
    require(corpus["cases"].is_array(), "observation trace corpus has no cases")?;
    Ok(corpus)
}

fn run_hidden_session_trace(
    low: &World,
    high: &World,
) -> Result<Value, String> {
    let (mut left, mut right) = (GameSession::new(low.clone()), GameSession::new(high.clone()));
    let mut steps = Vec::new();
    steps.push(paired_step("initial", &left, &right, OBSERVER)?);

    apply_input_pair(
        &mut left,
        &mut right,
        1,
        SessionInput::TakeControl {
            actor: OBSERVER,
            generation: AuthorityGeneration(1),
        },
        Some(a2_protocol::InputStage::Applied),
    )?;
    steps.push(paired_step("authority-granted", &left, &right, OBSERVER)?);

    let left_slot = left
        .opportunities()
        .into_iter()
        .find(|slot| slot.actor == OBSERVER)
        .ok_or("observer has no opportunity after control grant")?;
    let right_slot = right
        .opportunities()
        .into_iter()
        .find(|slot| slot.actor == OBSERVER)
        .ok_or("paired observer has no opportunity after control grant")?;
    require(left_slot == right_slot, "paired opportunities differ before action admission")?;
    apply_input_pair(
        &mut left,
        &mut right,
        2,
        SessionInput::Act {
            actor: OBSERVER,
            generation: AuthorityGeneration(1),
            opportunity: left_slot.id,
            turn: Turn {
                acts: Vec::new(),
                action: Action::Wait { minutes: 1 },
            },
        },
        Some(a2_protocol::InputStage::Scheduled),
    )?;
    steps.push(paired_step("action-admitted", &left, &right, OBSERVER)?);

    let left_checkpoint = left.checkpoint();
    let right_checkpoint = right.checkpoint();
    let left_digest = left.digest();
    let right_digest = right.digest();
    left = GameSession::restore(&left.world.content, &left.world.battle, &left_checkpoint)
        .map_err(|error| format!("restore left session: {error}"))?;
    right = GameSession::restore(&right.world.content, &right.world.battle, &right_checkpoint)
        .map_err(|error| format!("restore right session: {error}"))?;
    require(left.digest() == left_digest, "left session digest changed across restore")?;
    require(right.digest() == right_digest, "right session digest changed across restore")?;
    steps.push(paired_step("checkpoint-restored", &left, &right, OBSERVER)?);

    let _wake_left = advance_pair(&mut left, &mut right)?;
    steps.push(paired_step("external-wake", &left, &right, OBSERVER)?);
    let settle = advance_pair(&mut left, &mut right)?;
    require(
        settle.0.outcomes.iter().any(|outcome| {
            outcome.order == 2
                && outcome.stage == a2_protocol::InputStage::Applied
                && outcome.result.is_ok()
        }),
        "admitted action did not settle successfully after restore",
    )?;
    steps.push(paired_step("action-settled", &left, &right, OBSERVER)?);

    apply_input_pair(
        &mut left,
        &mut right,
        3,
        SessionInput::RevokeControl {
            actor: OBSERVER,
            generation: AuthorityGeneration(2),
        },
        Some(a2_protocol::InputStage::Applied),
    )?;
    require(
        !left.controls()[OBSERVER.index()].active && !right.controls()[OBSERVER.index()].active,
        "control revocation did not deactivate the observer",
    )?;
    steps.push(paired_step("authority-revoked", &left, &right, OBSERVER)?);

    let mut normalized = left.world.clone();
    normalized.players[SECRET_HOLDER.index()].wallet =
        right.world.players[SECRET_HOLDER.index()].wallet;
    normalized.players[BALANCING_HOLDER.index()].wallet =
        right.world.players[BALANCING_HOLDER.index()].wallet;
    let future_state_same_after_secret_neutralization = normalized.snapshot() == right.world.snapshot();
    require(
        future_state_same_after_secret_neutralization,
        "paired trace changed future state beyond the selected wallet secret",
    )?;
    require(
        left.world.hash() != right.world.hash(),
        "selected world truth stopped binding the full snapshot hash",
    )?;
    require(
        left.input_log() == right.input_log(),
        "the paired session traces did not retain identical normalized inputs",
    )?;

    Ok(json!({
        "id": INF12_HIDDEN,
        "contract": "INF-12",
        "expected": "equal until a policy-authorized disclosure boundary",
        "observation_equal_until_disclosure": true,
        "same_normalized_inputs": true,
        "steps": steps,
        "checkpoint_restore_exact_per_branch": true,
        "full_snapshot_hashes_differ_for_selected_truth": true,
        "future_state_same_after_truth_secret_neutralization": future_state_same_after_secret_neutralization,
        "disclosure_boundary": "none in this trace",
        "policy": {
            "class": "own-state",
            "observer_relation": "stranger",
            "precision": "exact",
            "decision": "unauthorized state is not compared after an authorized distinguishing event"
        },
        "left_world_hash": hex(&left.world.hash()),
        "right_world_hash": hex(&right.world.hash())
    }))
}

fn run_holder_disclosure_control(
    low: &World,
    high: &World,
) -> Result<Value, String> {
    let (mut left, mut right) = (GameSession::new(low.clone()), GameSession::new(high.clone()));
    let stranger_left = session_observation(&left, OBSERVER)?;
    let stranger_right = session_observation(&right, OBSERVER)?;
    require(
        stranger_left == stranger_right,
        "stranger control differs before the authorized viewer changes",
    )?;
    apply_input_pair(
        &mut left,
        &mut right,
        1,
        SessionInput::TakeControl {
            actor: SECRET_HOLDER,
            generation: AuthorityGeneration(1),
        },
        Some(a2_protocol::InputStage::Applied),
    )?;
    require(
        left.controls()[SECRET_HOLDER.index()].active
            && right.controls()[SECRET_HOLDER.index()].active,
        "holder control grant did not become active",
    )?;
    let holder_left = session_observation(&left, SECRET_HOLDER)?;
    let holder_right = session_observation(&right, SECRET_HOLDER)?;
    let differing_fields = differing_json_paths(&holder_left, &holder_right);
    require(
        differing_fields == ["self.col"],
        format!("authorized positive control differs at {differing_fields:?}, expected only self.col"),
    )?;
    let mut normalized = left.world.clone();
    normalized.players[SECRET_HOLDER.index()].wallet =
        right.world.players[SECRET_HOLDER.index()].wallet;
    normalized.players[BALANCING_HOLDER.index()].wallet =
        right.world.players[BALANCING_HOLDER.index()].wallet;
    require(
        normalized.snapshot() == right.world.snapshot(),
        "holder-control worlds differ outside the selected wallet facts",
    )?;

    Ok(json!({
        "id": INF12_CONTROL,
        "contract": "INF-12",
        "expected": "the authorized holder view may differ at exact own-state precision",
        "authorized_wallet_disclosure": true,
        "same_normalized_input_on_both_worlds": true,
        "control_input": "TakeControl(actor=1, generation=1)",
        "viewer_before": OBSERVER.0,
        "viewer_after": SECRET_HOLDER.0,
        "differing_observation_fields": differing_fields,
        "policy": {
            "class": "own-state",
            "relation_before": "stranger",
            "authorized_before": false,
            "relation_after": "holder",
            "authorized_after": true,
            "precision": "exact",
            "model_reference": "Aincrad.Information.authorizes / LowEquivalent"
        },
        "boundary": "the trace changes viewer authority at TakeControl; no universal noninterference claim is made after this point",
        "limitation": "GameSession::observe selects an actor projection; this does not test server principal authentication"
    }))
}

fn run_read_inertness_trace(
    world: &World,
) -> Result<Value, String> {
    let (mut read, mut unread) = (GameSession::new(world.clone()), GameSession::new(world.clone()));
    apply_input_pair(
        &mut read,
        &mut unread,
        1,
        SessionInput::TakeControl {
            actor: OBSERVER,
            generation: AuthorityGeneration(1),
        },
        Some(a2_protocol::InputStage::Applied),
    )?;
    let slot = read
        .opportunities()
        .into_iter()
        .find(|slot| slot.actor == OBSERVER)
        .ok_or("observer has no opportunity in the read-inertness trace")?;
    apply_input_pair(
        &mut read,
        &mut unread,
        2,
        SessionInput::Act {
            actor: OBSERVER,
            generation: AuthorityGeneration(1),
            opportunity: slot.id,
            turn: Turn {
                acts: Vec::new(),
                action: Action::Wait { minutes: 1 },
            },
        },
        Some(a2_protocol::InputStage::Scheduled),
    )?;
    let read_checkpoint = read.checkpoint();
    let unread_checkpoint = unread.checkpoint();
    read = GameSession::restore(&read.world.content, &read.world.battle, &read_checkpoint)
        .map_err(|error| format!("restore read session: {error}"))?;
    unread = GameSession::restore(&unread.world.content, &unread.world.battle, &unread_checkpoint)
        .map_err(|error| format!("restore unread session: {error}"))?;
    let _read_wake = read.advance_through(read.now(), 1).map_err(|error| error.to_string())?;
    let _unread_wake = unread
        .advance_through(unread.now(), 1)
        .map_err(|error| error.to_string())?;
    let _read_settle = read.advance_through(read.now(), 1).map_err(|error| error.to_string())?;
    let _unread_settle = unread
        .advance_through(unread.now(), 1)
        .map_err(|error| error.to_string())?;
    require(
        read.decisions() == unread.decisions(),
        "read and unread sessions did not settle the same action",
    )?;
    require(
        read.decisions().iter().any(|decision| {
            decision.actor == OBSERVER && decision.result.as_ref().is_ok()
        }),
        "read-inertness action did not produce a successful native session decision",
    )?;

    let world_hash_before_reads = hex(&read.world.hash());
    let session_digest_before_reads = hex(&read.digest());
    require(
        read.world.hash() == unread.world.hash() && read.digest() == unread.digest(),
        "read and unread sessions differ before observer-surface reads",
    )?;
    let surfaces = capture_checked_surfaces(&read, OBSERVER)?;
    let world_hash_after_reads = hex(&read.world.hash());
    let session_digest_after_reads = hex(&read.digest());
    require(
        world_hash_before_reads == world_hash_after_reads,
        "observation, native decision or journal read changed World::hash",
    )?;
    require(
        session_digest_before_reads == session_digest_after_reads,
        "observation, native decision or journal read changed GameSession::digest",
    )?;
    require(
        read.world.hash() == unread.world.hash() && read.digest() == unread.digest(),
        "observer-surface reads moved the read session away from the unread baseline",
    )?;
    Ok(json!({
        "id": INF10_READS,
        "contract": "INF-10",
        "evidence_class": "checker-run",
        "world_hash_before_reads": world_hash_before_reads,
        "world_hash_after_reads": world_hash_after_reads,
        "session_digest_before_reads": session_digest_before_reads,
        "session_digest_after_reads": session_digest_after_reads,
        "equal_to_unread_baseline_before_and_after": true,
        "serialized_surfaces": surfaces,
        "surface_reads": [
            "GameSession::observe",
            "a2_agent::decide",
            "GameSession::decisions",
            "World::journal",
            "GameSession::opportunities"
        ],
        "hash_basis": "World::hash is BLAKE3 of the complete World::snapshot; GameSession::digest is BLAKE3 of its checkpoint"
    }))
}

fn apply_input_pair(
    left: &mut GameSession,
    right: &mut GameSession,
    order: u32,
    input: SessionInput,
    expected_stage: Option<a2_protocol::InputStage>,
) -> Result<(a2_runtime::AdvanceResult, a2_runtime::AdvanceResult), String> {
    require(
        left.now() == right.now() && left.position() == right.position(),
        "paired session positions diverged before input admission",
    )?;
    let normalized = NormalizedInput {
        after: left.position(),
        at: left.now(),
        order,
        input,
    };
    left.submit_normalized(normalized.clone())
        .map_err(|error| format!("admit left input {order}: {error}"))?;
    right
        .submit_normalized(normalized)
        .map_err(|error| format!("admit right input {order}: {error}"))?;
    require(
        left.input_log() == right.input_log()
            && left.pending_inputs() == right.pending_inputs(),
        "public input admission produced different recorded inputs",
    )?;
    let (left_result, right_result) = advance_pair(left, right)?;
    if let Some(expected) = expected_stage {
        for (name, result) in [("left", &left_result), ("right", &right_result)] {
            require(
                result
                    .outcomes
                    .iter()
                    .any(|outcome| outcome.order == order && outcome.stage == expected),
                format!("{name} input {order} did not reach {expected:?}"),
            )?;
        }
    }
    Ok((left_result, right_result))
}

fn advance_pair(
    left: &mut GameSession,
    right: &mut GameSession,
) -> Result<(a2_runtime::AdvanceResult, a2_runtime::AdvanceResult), String> {
    require(left.now() == right.now(), "paired session clocks differ")?;
    let left_result = left
        .advance_through(left.now(), 1)
        .map_err(|error| format!("advance left session: {error}"))?;
    let right_result = right
        .advance_through(right.now(), 1)
        .map_err(|error| format!("advance right session: {error}"))?;
    require(
        left_result == right_result,
        "same-input session advances returned different results",
    )?;
    Ok((left_result, right_result))
}

fn paired_step(
    name: &str,
    left: &GameSession,
    right: &GameSession,
    viewer: PlayerId,
) -> Result<Value, String> {
    let left_surfaces = capture_surfaces(left, viewer)?;
    let right_surfaces = capture_surfaces(right, viewer)?;
    for field in [
        "observation",
        "native_decision",
        "session_decisions",
        "journal",
        "opportunities",
    ] {
        require(
            left_surfaces[field] == right_surfaces[field],
            format!("{name}: paired {field} differs before an authorized disclosure"),
        )?;
    }
    require(
        left.controls() == right.controls()
            && left.input_log() == right.input_log()
            && left.pending_inputs() == right.pending_inputs()
            && left.position() == right.position()
            && left.now() == right.now(),
        format!("{name}: public session control or ingress state differs"),
    )?;
    Ok(json!({
        "step": name,
        "same_observation": true,
        "same_native_decision": true,
        "same_recorded_decisions": true,
        "same_journal": true,
        "same_opportunities": true,
        "same_control_and_input_state": true,
        "observation_hash": json_hash(&left_surfaces["observation"])?
    }))
}

fn capture_surfaces(game: &GameSession, actor: PlayerId) -> Result<Value, String> {
    let observation = game.observe(actor).map_err(|error| format!("observe actor: {error}"))?;
    let serialized_observation = to_value(&observation, "Observation")?;
    let decision = a2_agent::decide(&observation, &game.world.content);
    Ok(json!({
        "observation": serialized_observation,
        "native_decision": to_value(&decision, "native decision")?,
        "session_decisions": to_value(game.decisions(), "session decisions")?,
        "journal": to_value(&game.world.journal(actor), "journal")?,
        "opportunities": to_value(&game.opportunities(), "opportunities")?
    }))
}

fn capture_checked_surfaces(game: &GameSession, actor: PlayerId) -> Result<Value, String> {
    let (observation, observation_read) = checked_read(game, "Observation", || {
        game.observe(actor)
    })?;
    let (_, decision_read) = checked_read(game, "native decision", || {
        Ok(a2_agent::decide(&observation, &game.world.content))
    })?;
    let (_, session_decisions_read) = checked_read(game, "session decisions", || {
        Ok(game.decisions().to_vec())
    })?;
    let (_, journal_read) = checked_read(game, "journal", || Ok(game.world.journal(actor)))?;
    let (_, opportunities_read) = checked_read(game, "opportunities", || {
        Ok(game.opportunities())
    })?;
    Ok(json!({
        "observation": observation_read,
        "native_decision": decision_read,
        "session_decisions": session_decisions_read,
        "journal": journal_read,
        "opportunities": opportunities_read
    }))
}

fn checked_read<T: Serialize>(
    game: &GameSession,
    label: &str,
    read: impl FnOnce() -> Result<T, String>,
) -> Result<(T, Value), String> {
    let world_hash_before = hex(&game.world.hash());
    let session_digest_before = hex(&game.digest());
    let value = read()?;
    let serialized = to_value(&value, label)?;
    let world_hash_after = hex(&game.world.hash());
    let session_digest_after = hex(&game.digest());
    require(
        world_hash_before == world_hash_after,
        format!("{label} read changed World::hash"),
    )?;
    require(
        session_digest_before == session_digest_after,
        format!("{label} read changed GameSession::digest"),
    )?;
    Ok((
        value,
        json!({
            "value": serialized,
            "world_hash_before": world_hash_before,
            "world_hash_after": world_hash_after,
            "session_digest_before": session_digest_before,
            "session_digest_after": session_digest_after
        }),
    ))
}

fn observation(world: &World, actor: PlayerId) -> Result<Value, String> {
    to_value(&world.observe(actor), "World::observe")
}

fn session_observation(game: &GameSession, actor: PlayerId) -> Result<Value, String> {
    to_value(
        &game.observe(actor).map_err(|error| format!("observe actor: {error}"))?,
        "GameSession::observe",
    )
}

fn differing_json_paths(left: &Value, right: &Value) -> Vec<String> {
    fn visit(left: &Value, right: &Value, path: &str, out: &mut BTreeSet<String>) {
        match (left, right) {
            (Value::Object(left), Value::Object(right)) => {
                let keys: BTreeSet<_> = left.keys().chain(right.keys()).collect();
                for key in keys {
                    let next = if path.is_empty() {
                        key.clone()
                    } else {
                        format!("{path}.{key}")
                    };
                    match (left.get(key), right.get(key)) {
                        (Some(a), Some(b)) => visit(a, b, &next, out),
                        _ => {
                            out.insert(next);
                        }
                    }
                }
            }
            (Value::Array(left), Value::Array(right)) => {
                if left.len() != right.len() {
                    out.insert(path.to_string());
                }
                for (index, (a, b)) in left.iter().zip(right).enumerate() {
                    visit(a, b, &format!("{path}[{index}]"), out);
                }
            }
            _ if left != right => {
                out.insert(path.to_string());
            }
            _ => {}
        }
    }

    let mut out = BTreeSet::new();
    visit(left, right, "", &mut out);
    out.into_iter().collect()
}

fn json_hash(value: &Value) -> Result<String, String> {
    let bytes = serde_json::to_vec(value).map_err(|error| error.to_string())?;
    Ok(hex(blake3::hash(&bytes).as_bytes()))
}

fn to_value<T: Serialize + ?Sized>(value: &T, what: &str) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|error| format!("serialize {what}: {error}"))
}

fn hex(bytes: &[u8; 32]) -> String {
    blake3::Hash::from_bytes(*bytes).to_hex().to_string()
}

fn require(condition: bool, message: impl Into<String>) -> Result<(), String> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}

#[cfg(test)]
mod tests {
    use super::check_observation_traces;
    use std::path::Path;

    fn repo_root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn paired_session_observation_trace_matches_policy_boundary() {
        let report = check_observation_traces(&repo_root()).expect("trace cases pass");
        assert_eq!(report["evidence_class"], "checker-run");
        assert_eq!(report["native_lean_comparison"], "none");
        assert_eq!(report["cases"][0]["observation_equal_until_disclosure"], true);
        assert_eq!(report["cases"][1]["authorized_wallet_disclosure"], true);
        assert_eq!(report["cases"][1]["differing_observation_fields"][0], "self.col");
    }

    #[test]
    fn serialized_surface_reads_leave_causal_hash_unchanged() {
        let report = check_observation_traces(&repo_root()).expect("trace cases pass");
        assert_eq!(
            report["inf10"]["world_hash_before_reads"],
            report["inf10"]["world_hash_after_reads"]
        );
        assert_eq!(
            report["inf10"]["session_digest_before_reads"],
            report["inf10"]["session_digest_after_reads"]
        );
        assert_eq!(
            report["inf10"]["equal_to_unread_baseline_before_and_after"],
            true
        );
        assert!(report["inf10"]["serialized_surfaces"]["observation"]["value"].is_object());
        assert!(report["inf10"]["serialized_surfaces"]["native_decision"]["value"].is_object());
        assert!(report["inf10"]["serialized_surfaces"]["journal"]["value"].is_array());
        assert!(report["inf10"]["serialized_surfaces"]["session_decisions"]["value"].is_array());
    }
}
