//! Native checks for the controller-visible choices returned by a real battle.
//!
//! These cases compare the complete ordered choice payload, including source identity,
//! target groups and anatomical detail, then submit the same probe to both battles and
//! compare native admission or refusal. The hidden source/clock pairs submit an already-
//! offered actor-1 strike and establish admission noninterference, not source/clock-
//! dependent refusal. The cases establish only the listed blind/hearing fixtures; they do
//! not cover every ability, source kind or sensory combination.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::ExitCode;

use a2_battle::expr::{Op as ExprOp, Predicate, Quantity};
use a2_battle::ids::{AbilityId, ActorId, EquipSlot, EquipmentId, GaugeId, PartId};
use a2_battle::pack::{
    AbilityDef, ArmorDef, BattlePack, EquipKind, EquipmentDef, IntentKind, TargetKind,
};
use a2_battle::setup::{Equipped, Setup};
use a2_battle::{ActionIntent, Battle, LegalityReason, Recorder, Reject, TargetSpec};
use serde::Deserialize;
use serde_json::{Value, json};

use super::info::{
    first_battle_request, information_battle_pack, information_battle_setup,
};

const HIDDEN_HEALTH_DETECTOR: &str = "legal-choice-hidden-health-changed-offer";
const HIDDEN_ANATOMY_DETECTOR: &str = "legal-choice-hidden-anatomy-changed-offer";
const HIDDEN_CLOCK_DETECTOR: &str = "legal-choice-hidden-clock-changed-offer";
const HIDDEN_SOURCE_DETECTOR: &str = "legal-choice-hidden-source-changed-offer";
const CONTROL_DETECTOR: &str = "legal-choice-authorized-control-did-not-move";
const FIXTURE_DETECTOR: &str = "choice-privacy-fixture-integrity";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CorpusRecord {
    version: u8,
    id: String,
    kind: String,
    case: Value,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HealthPair {
    left_enemy_health: i32,
    right_enemy_health: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AnatomyPair {
    left_enemy_part_gone: bool,
    right_enemy_part_gone: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClockPair {
    left_mount_part: u8,
    right_mount_part: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SourcePair {
    left_source_present: bool,
    right_source_present: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OwnHealthPair {
    left_viewer_health: i32,
    right_viewer_health: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EmptyCase {}

struct Outcome {
    id: String,
    contracts: Vec<&'static str>,
    expectation: String,
    observed: String,
    surfaces: Vec<&'static str>,
    status: &'static str,
    detector: Option<&'static str>,
    note: Value,
}

impl Outcome {
    fn failed(&self) -> bool {
        self.detector.is_some()
    }

    fn json(&self) -> Value {
        json!({
            "id": self.id,
            "contracts": self.contracts,
            "expectation": self.expectation,
            "observed": self.observed,
            "surfaces": self.surfaces,
            "status": self.status,
            "detector": self.detector,
            "note": self.note,
        })
    }
}

fn integrity(id: &str, error: impl Into<String>) -> Outcome {
    Outcome {
        id: id.to_string(),
        contracts: vec!["INF-06", "BTL-19"],
        expectation: "a valid native battle request and probe".to_string(),
        observed: "fixture integrity failure".to_string(),
        surfaces: Vec::new(),
        status: "integrity-failure",
        detector: Some(FIXTURE_DETECTOR),
        note: json!({ "error": error.into() }),
    }
}

fn load_corpus(root: &Path) -> Result<Vec<CorpusRecord>, String> {
    let path = root.join("verification/corpus/legal-choice/cases.jsonl");
    let text = std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut records = Vec::new();
    let mut ids = BTreeSet::new();
    for (line_index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let record: CorpusRecord = serde_json::from_str(line)
            .map_err(|error| format!("{}:{}: {error}", path.display(), line_index + 1))?;
        if record.version != 1 {
            return Err(format!("{}:{}: unsupported case version {}", path.display(), line_index + 1, record.version));
        }
        if !ids.insert(record.id.clone()) {
            return Err(format!("{}:{}: duplicate case id {}", path.display(), line_index + 1, record.id));
        }
        records.push(record);
    }
    if records.is_empty() {
        return Err(format!("{}: no legal-choice cases", path.display()));
    }
    Ok(records)
}

/// Case identities from the exact corpus consumed by the choice-privacy runner.
pub(crate) fn case_census(root: &Path) -> Result<Vec<String>, String> {
    Ok(load_corpus(root)?.into_iter().map(|record| record.id).collect())
}

fn decode<T: for<'de> Deserialize<'de>>(record: &CorpusRecord) -> Result<T, String> {
    serde_json::from_value(record.case.clone()).map_err(|error| format!("{}: {error}", record.id))
}

fn open_pair<'p>(
    pack: &'p BattlePack,
    left_setup: &Setup,
    right_setup: &Setup,
) -> Result<(Battle<'p>, Battle<'p>, a2_battle::ChoiceRequest, a2_battle::ChoiceRequest), String> {
    let mut left = Battle::try_new(pack, left_setup, Recorder::Log)
        .map_err(|error| format!("left setup rejected: {error:?}"))?;
    let mut right = Battle::try_new(pack, right_setup, Recorder::Log)
        .map_err(|error| format!("right setup rejected: {error:?}"))?;
    let left_request = first_battle_request(&mut left)?;
    let right_request = first_battle_request(&mut right)?;
    if left_request.actor != ActorId(0) || right_request.actor != ActorId(0) {
        return Err(format!("expected actor 0 to receive both requests, got {:?}/{:?}", left_request.actor, right_request.actor));
    }
    Ok((left, right, left_request, right_request))
}

fn strike(request: &a2_battle::ChoiceRequest) -> Result<a2_battle::perception::LegalIntent, String> {
    request.view.legal.iter()
        .find(|choice| choice.ability == AbilityId(1) && choice.target == Some(ActorId(1)))
        .ok_or_else(|| "the real request did not offer strike against actor 1".to_string())
}

#[derive(Clone, Copy)]
enum Probe {
    Part(PartId),
    UnknownActor,
    OfferedActor(ActorId),
}

fn probe_intent(request: &a2_battle::ChoiceRequest, probe: Probe) -> Result<ActionIntent, String> {
    let selected = strike(request)?;
    let targets = match probe {
        Probe::Part(part) => TargetSpec::Part { actor: ActorId(1), part },
        Probe::UnknownActor => TargetSpec::Actors(vec![ActorId(99)]),
        Probe::OfferedActor(actor) => TargetSpec::Actors(vec![actor]),
    };
    Ok(ActionIntent {
        instance: selected.instance,
        generation: selected.generation,
        ability: selected.ability,
        targets,
        aim: None,
        stance: None,
    })
}

fn submit_pair(
    left: &mut Battle<'_>,
    left_request: &a2_battle::ChoiceRequest,
    right: &mut Battle<'_>,
    right_request: &a2_battle::ChoiceRequest,
    intent: ActionIntent,
) -> (Result<(), Reject>, Result<(), Reject>) {
    (
        left.submit(left_request.actor, intent.clone()),
        right.submit(right_request.actor, intent),
    )
}

fn hidden_pair(
    id: &str,
    detector: &'static str,
    private_state_differs: bool,
    pack: &BattlePack,
    left_setup: &Setup,
    right_setup: &Setup,
    probe: Probe,
    expected_result: Result<(), Reject>,
    private_note: Value,
) -> Outcome {
    let (mut left, mut right, left_request, right_request) = match open_pair(pack, left_setup, right_setup) {
        Ok(pair) => pair,
        Err(error) => return integrity(id, error),
    };
    let intent = match probe_intent(&left_request, probe) {
        Ok(intent) => intent,
        Err(error) => return integrity(id, error),
    };

    let left_entries: Vec<_> = left_request.view.legal.iter().collect();
    let right_entries: Vec<_> = right_request.view.legal.iter().collect();
    let selected_strike_equal = matches!(
        (strike(&left_request), strike(&right_request)),
        (Ok(left), Ok(right)) if left == right
    );
    let left_members: BTreeSet<_> = left_entries.iter().copied().collect();
    let right_members: BTreeSet<_> = right_entries.iter().copied().collect();
    let left_count = left_request.view.legal.len();
    let right_count = right_request.view.legal.len();
    let left_nonempty = left_count > 0;
    let right_nonempty = right_count > 0;
    let membership_equal = left_members == right_members;
    let count_equal = left_count == right_count;
    let order_equal = left_entries == right_entries;
    let source_detail_equal = left_request.view.legal.sources == right_request.view.legal.sources;
    let target_groups_equal = left_request.view.legal.groups == right_request.view.legal.groups;
    let anatomy_equal = left_request.view.anatomy == right_request.view.anatomy;
    let (left_result, right_result) = submit_pair(&mut left, &left_request, &mut right, &right_request, intent);
    let result_equal = left_result == right_result;
    let result_matches_expectation = left_result == expected_result && right_result == expected_result;

    let passed = private_state_differs
        && left_nonempty
        && right_nonempty
        && selected_strike_equal
        && membership_equal
        && count_equal
        && order_equal
        && source_detail_equal
        && target_groups_equal
        && anatomy_equal
        && result_equal
        && result_matches_expectation;
    let surfaces = vec!["BattleRequest.view.legal", "CombatView.anatomy", "Battle::submit result"];
    let observed = if passed { format!("equal offers and submission result {expected_result:?}") } else { "hidden-state pair diverged".to_string() };
    let detector = (!passed).then_some(detector);
    Outcome {
        id: id.to_string(),
        contracts: vec!["INF-06", "BTL-19"],
        expectation: format!("nonempty ordered offers, all source/target detail, and submission result {expected_result:?}"),
        observed,
        surfaces,
        status: if passed { "pass" } else { "fail" },
        detector,
        note: json!({
            "private_state_differs": private_state_differs,
            "left_count": left_count,
            "right_count": right_count,
            "left_nonempty": left_nonempty,
            "right_nonempty": right_nonempty,
            "selected_strike_equal": selected_strike_equal,
            "membership_equal": membership_equal,
            "count_equal": count_equal,
            "order_equal": order_equal,
            "source_detail_equal": source_detail_equal,
            "target_groups_equal": target_groups_equal,
            "anatomy_equal": anatomy_equal,
            "result_equal": result_equal,
            "result_matches_expectation": result_matches_expectation,
            "left_result": format!("{left_result:?}"),
            "right_result": format!("{right_result:?}"),
            "left_entries": left_entries,
            "right_entries": right_entries,
            "left_groups": left_request.view.legal.groups,
            "right_groups": right_request.view.legal.groups,
            "left_sources": left_request.view.legal.sources,
            "right_sources": right_request.view.legal.sources,
            "left_anatomy": left_request.view.anatomy,
            "right_anatomy": right_request.view.anatomy,
            "private_pair": private_note,
            "unsupported_refusal_claim": if expected_result.is_ok() {
                "No source/clock-specific refusal is asserted; this probe checks admission of an already-offered strike against actor 1."
            } else {
                "none"
            },
        }),
    }
}

fn own_health_control(id: &str, pair: OwnHealthPair) -> Outcome {
    let mut pack = information_battle_pack(0);
    pack.abilities.push(AbilityDef {
        name: "last-stand".to_string(),
        target: TargetKind::Own,
        intents: vec![IntentKind::Idle],
        requires: Predicate::Cmp(
            Quantity::GaugeShare(GaugeId(0)),
            ExprOp::Lt,
            Quantity::Const(500),
        ),
        ..Default::default()
    });
    pack.species[0].abilities.push(AbilityId(2));
    let mut left_setup = information_battle_setup(true, false, 1000, false);
    let mut right_setup = left_setup.clone();
    left_setup.combatants[0].start_shares = vec![(GaugeId(0), pair.left_viewer_health)];
    right_setup.combatants[0].start_shares = vec![(GaugeId(0), pair.right_viewer_health)];
    let (mut left, mut right, left_request, right_request) = match open_pair(&pack, &left_setup, &right_setup) {
        Ok(pair) => pair,
        Err(error) => return integrity(id, error),
    };
    let intent = match probe_intent(&left_request, Probe::UnknownActor) {
        Ok(intent) => intent,
        Err(error) => return integrity(id, error),
    };
    let left_entries: Vec<_> = left_request.view.legal.iter().collect();
    let right_entries: Vec<_> = right_request.view.legal.iter().collect();
    let left_members: BTreeSet<_> = left_entries.iter().copied().collect();
    let right_members: BTreeSet<_> = right_entries.iter().copied().collect();
    let left_has_last_stand = left_entries.iter().any(|choice| choice.ability == AbilityId(2));
    let right_has_last_stand = right_entries.iter().any(|choice| choice.ability == AbilityId(2));
    let (left_reject, right_reject) = submit_pair(&mut left, &left_request, &mut right, &right_request, intent);
    let control_moved = pair.left_viewer_health >= 500
        && pair.right_viewer_health < 500
        && !left_has_last_stand
        && right_has_last_stand
        && left_request.view.legal.len() > 0
        && right_request.view.legal.len() > 0
        && left_members != right_members
        && left_reject == Err(Reject::IllegalIntent(LegalityReason::BadTarget))
        && right_reject == Err(Reject::IllegalIntent(LegalityReason::BadTarget));
    Outcome {
        id: id.to_string(),
        contracts: vec!["INF-06"],
        expectation: "the actor's own exact health may add a legal choice".to_string(),
        observed: if control_moved { "authorized offer changed" } else { "authorized offer did not change" }.to_string(),
        surfaces: vec!["BattleRequest.view.legal", "Battle::submit Reject"],
        status: if control_moved { "pass" } else { "fail" },
        detector: (!control_moved).then_some(CONTROL_DETECTOR),
        note: json!({
            "left_count": left_request.view.legal.len(),
            "right_count": right_request.view.legal.len(),
            "membership_changed": left_members != right_members,
            "left_has_last_stand": left_has_last_stand,
            "right_has_last_stand": right_has_last_stand,
            "left_reject": format!("{left_reject:?}"),
            "right_reject": format!("{right_reject:?}"),
        }),
    }
}

fn visible_anatomy_control(id: &str, pair: AnatomyPair) -> Outcome {
    let pack = information_battle_pack(0);
    let left_setup = information_battle_setup(false, false, 1000, pair.left_enemy_part_gone);
    let right_setup = information_battle_setup(false, false, 1000, pair.right_enemy_part_gone);
    let (mut left, mut right, left_request, right_request) = match open_pair(&pack, &left_setup, &right_setup) {
        Ok(pair) => pair,
        Err(error) => return integrity(id, error),
    };
    let intent = match probe_intent(&left_request, Probe::Part(PartId(1))) {
        Ok(intent) => intent,
        Err(error) => return integrity(id, error),
    };
    let anatomy_changed = left_request.view.anatomy != right_request.view.anatomy;
    let (left_reject, right_reject) = submit_pair(&mut left, &left_request, &mut right, &right_request, intent);
    let authorized_difference = !pair.left_enemy_part_gone
        && pair.right_enemy_part_gone
        && anatomy_changed
        && left_reject == Ok(())
        && right_reject == Err(Reject::IllegalIntent(LegalityReason::PartLost));
    Outcome {
        id: id.to_string(),
        contracts: vec!["INF-06", "BTL-19"],
        expectation: "visible anatomy may change target detail and its exact refusal".to_string(),
        observed: if authorized_difference { "visible target detail changed" } else { "visible target detail control did not move" }.to_string(),
        surfaces: vec!["CombatView.anatomy", "Battle::submit Reject"],
        status: if authorized_difference { "pass" } else { "fail" },
        detector: (!authorized_difference).then_some(CONTROL_DETECTOR),
        note: json!({
            "anatomy_changed": anatomy_changed,
            "left_reject": format!("{left_reject:?}"),
            "right_reject": format!("{right_reject:?}"),
            "left_anatomy": left_request.view.anatomy,
            "right_anatomy": right_request.view.anatomy,
        }),
    }
}

fn hearing_control(id: &str) -> Outcome {
    let pack = information_battle_pack(0);
    let heard_setup = information_battle_setup(true, false, 1000, false);
    let deaf_setup = information_battle_setup(true, true, 1000, false);
    let (mut heard, mut deaf, heard_request, deaf_request) = match open_pair(&pack, &heard_setup, &deaf_setup) {
        Ok(pair) => pair,
        Err(error) => return integrity(id, error),
    };
    let intent = match probe_intent(&heard_request, Probe::OfferedActor(ActorId(1))) {
        Ok(intent) => intent,
        Err(error) => return integrity(id, error),
    };
    let heard_target = heard_request.view.legal.iter().any(|choice| choice.ability == AbilityId(1) && choice.target == Some(ActorId(1)));
    let deaf_target = deaf_request.view.legal.iter().any(|choice| choice.ability == AbilityId(1) && choice.target == Some(ActorId(1)));
    let (heard_result, deaf_result) = submit_pair(&mut heard, &heard_request, &mut deaf, &deaf_request, intent);
    let control_moved = heard_target
        && !deaf_target
        && heard_result == Ok(())
        && deaf_result == Err(Reject::IllegalIntent(LegalityReason::BadTarget));
    Outcome {
        id: id.to_string(),
        contracts: vec!["INF-06", "BTL-19"],
        expectation: "hearing at distance one offers the target; hearing loss removes it".to_string(),
        observed: if control_moved { "auditory target offer changed" } else { "auditory target control did not move" }.to_string(),
        surfaces: vec!["BattleRequest.view.legal", "Battle::submit Reject"],
        status: if control_moved { "pass" } else { "fail" },
        detector: (!control_moved).then_some(CONTROL_DETECTOR),
        note: json!({
            "heard_count": heard_request.view.legal.len(),
            "deaf_count": deaf_request.view.legal.len(),
            "heard_target": heard_target,
            "deaf_target": deaf_target,
            "heard_result": format!("{heard_result:?}"),
            "deaf_result": format!("{deaf_result:?}"),
        }),
    }
}

fn source_pack() -> BattlePack {
    let mut pack = information_battle_pack(0);
    pack.slots = vec!["source-mount".to_string()];
    pack.bodies[0].parts[0].slots = vec![EquipSlot(0)];
    pack.bodies[0].parts[0].source = Some(0);
    pack.bodies[0].parts[1].slots = vec![EquipSlot(0)];
    pack.bodies[0].parts[1].source = Some(1);
    pack.species[0].sources = vec!["trunk".to_string(), "limb".to_string()];
    pack.abilities.push(AbilityDef {
        name: "private-mounted-strike".to_string(),
        target: TargetKind::Enemy,
        intents: vec![IntentKind::Damage],
        reach: Some(2),
        aimable: true,
        ..Default::default()
    });
    pack.equipment.push(EquipmentDef {
        name: "private-mounted-source".to_string(),
        slot: EquipSlot(0),
        kind: EquipKind::Armor(ArmorDef::default()),
        integrity: 1000,
        encumbrance: 0,
        abilities: vec![AbilityId(2)],
        modifiers: Vec::new(),
        tags: Vec::new(),
        natural: false,
        mirrors: None,
    });
    pack
}

fn source_setup(source_present: bool, mount_part: u8) -> Setup {
    let mut setup = information_battle_setup(true, false, 1000, false);
    if source_present {
        setup.combatants[1].equipment.push(Equipped {
            visor_open: false,
            part: Some(PartId(mount_part)),
            slot: EquipSlot(0),
            equipment: EquipmentId(0),
            integrity: 1000,
            quality: 1000,
            provenance: 1,
        });
    }
    setup
}

fn run_case(record: &CorpusRecord) -> Result<Outcome, String> {
    match record.kind.as_str() {
        "hidden-health" => {
            let pair: HealthPair = decode(record)?;
            let pack = information_battle_pack(0);
            let left_setup = information_battle_setup(true, false, pair.left_enemy_health, false);
            let right_setup = information_battle_setup(true, false, pair.right_enemy_health, false);
            let (left_diff, right_diff) = (pair.left_enemy_health, pair.right_enemy_health);
            let (mut left, mut right, left_request, right_request) = open_pair(&pack, &left_setup, &right_setup)
                .map_err(|error| format!("{}: {error}", record.id))?;
            let private_state_differs = left.state().actors[1].gauges[0].cur != right.state().actors[1].gauges[0].cur;
            let intent = probe_intent(&left_request, Probe::Part(PartId(1)))
                .map_err(|error| format!("{}: {error}", record.id))?;
            let left_entries: Vec<_> = left_request.view.legal.iter().collect();
            let right_entries: Vec<_> = right_request.view.legal.iter().collect();
            let left_members: BTreeSet<_> = left_entries.iter().copied().collect();
            let right_members: BTreeSet<_> = right_entries.iter().copied().collect();
            let counts = (left_request.view.legal.len(), right_request.view.legal.len());
            let count_equal = counts.0 == counts.1;
            let membership_equal = left_members == right_members;
            let order_equal = left_entries == right_entries;
            let source_detail_equal = left_request.view.legal.sources == right_request.view.legal.sources;
            let target_groups_equal = left_request.view.legal.groups == right_request.view.legal.groups;
            let anatomy_equal = left_request.view.anatomy == right_request.view.anatomy;
            let (left_reject, right_reject) = submit_pair(&mut left, &left_request, &mut right, &right_request, intent);
            let reject_equal = left_reject == right_reject;
            let reject_matches_policy = left_reject == Err(Reject::IllegalIntent(LegalityReason::PartHidden))
                && right_reject == Err(Reject::IllegalIntent(LegalityReason::PartHidden));
            let nonempty = counts.0 > 0 && counts.1 > 0;
            let passed = private_state_differs && nonempty && count_equal && membership_equal
                && order_equal && source_detail_equal && target_groups_equal && anatomy_equal
                && reject_equal && reject_matches_policy;
            Ok(Outcome {
                id: record.id.clone(),
                contracts: vec!["INF-06", "BTL-19"],
                expectation: "hidden exact health leaves nonempty ordered legal choices and PartHidden unchanged".to_string(),
                observed: if passed { "equal offers and exact refusal" } else { "hidden-health pair diverged" }.to_string(),
                surfaces: vec!["BattleRequest.view.legal", "CombatView.anatomy", "Battle::submit Reject"],
                status: if passed { "pass" } else { "fail" },
                detector: (!passed).then_some(HIDDEN_HEALTH_DETECTOR),
                note: json!({
                    "private_health": [left_diff, right_diff],
                    "private_state_differs": private_state_differs,
                    "counts": counts,
                    "nonempty": nonempty,
                    "count_equal": count_equal,
                    "membership_equal": membership_equal,
                    "order_equal": order_equal,
                    "source_detail_equal": source_detail_equal,
                    "target_groups_equal": target_groups_equal,
                    "anatomy_equal": anatomy_equal,
                    "reject_equal": reject_equal,
                    "reject_matches_policy": reject_matches_policy,
                    "left_reject": format!("{left_reject:?}"),
                    "right_reject": format!("{right_reject:?}"),
                    "left_entries": left_entries,
                    "right_entries": right_entries,
                    "left_groups": left_request.view.legal.groups,
                    "right_groups": right_request.view.legal.groups,
                    "left_sources": left_request.view.legal.sources,
                    "right_sources": right_request.view.legal.sources,
                    "left_anatomy": left_request.view.anatomy,
                    "right_anatomy": right_request.view.anatomy,
                }),
            })
        }
        "hidden-anatomy" => {
            let pair: AnatomyPair = decode(record)?;
            let pack = information_battle_pack(0);
            let left_setup = information_battle_setup(true, false, 1000, pair.left_enemy_part_gone);
            let right_setup = information_battle_setup(true, false, 1000, pair.right_enemy_part_gone);
            let (left, right, _, _) = open_pair(&pack, &left_setup, &right_setup)
                .map_err(|error| format!("{}: {error}", record.id))?;
            let private_state_differs = left.state().actors[1].parts[1].condition != right.state().actors[1].parts[1].condition;
            Ok(hidden_pair(
                &record.id,
                HIDDEN_ANATOMY_DETECTOR,
                private_state_differs,
                &pack,
                &left_setup,
                &right_setup,
                Probe::Part(PartId(1)),
                Err(Reject::IllegalIntent(LegalityReason::PartHidden)),
                json!({ "left_part_gone": pair.left_enemy_part_gone, "right_part_gone": pair.right_enemy_part_gone }),
            ))
        }
        "hidden-clock" => {
            let pair: ClockPair = decode(record)?;
            if pair.left_mount_part > 1 || pair.right_mount_part > 1 {
                return Err(format!("{}: mount part must be 0 or 1", record.id));
            }
            let pack = source_pack();
            let left_setup = source_setup(true, pair.left_mount_part);
            let right_setup = source_setup(true, pair.right_mount_part);
            let (left, right, _, _) = open_pair(&pack, &left_setup, &right_setup)
                .map_err(|error| format!("{}: {error}", record.id))?;
            let left_source = left.state().actors[1].abilities.iter().find(|known| known.ability == AbilityId(2)).copied();
            let right_source = right.state().actors[1].abilities.iter().find(|known| known.ability == AbilityId(2)).copied();
            let private_state_differs = left_source != right_source
                && left_source.is_some_and(|source| source.clock == Some(pair.left_mount_part))
                && right_source.is_some_and(|source| source.clock == Some(pair.right_mount_part));
            Ok(hidden_pair(
                &record.id,
                HIDDEN_CLOCK_DETECTOR,
                private_state_differs,
                &pack,
                &left_setup,
                &right_setup,
                Probe::OfferedActor(ActorId(1)),
                Ok(()),
                json!({ "left_source": left_source, "right_source": right_source }),
            ))
        }
        "hidden-source" => {
            let pair: SourcePair = decode(record)?;
            let pack = source_pack();
            let left_setup = source_setup(pair.left_source_present, 1);
            let right_setup = source_setup(pair.right_source_present, 1);
            let (left, right, _, _) = open_pair(&pack, &left_setup, &right_setup)
                .map_err(|error| format!("{}: {error}", record.id))?;
            let left_source = left.state().actors[1].abilities.iter().find(|known| known.ability == AbilityId(2)).copied();
            let right_source = right.state().actors[1].abilities.iter().find(|known| known.ability == AbilityId(2)).copied();
            let private_state_differs = left_source.is_some() != right_source.is_some();
            Ok(hidden_pair(
                &record.id,
                HIDDEN_SOURCE_DETECTOR,
                private_state_differs,
                &pack,
                &left_setup,
                &right_setup,
                Probe::OfferedActor(ActorId(1)),
                Ok(()),
                json!({ "left_source": left_source, "right_source": right_source }),
            ))
        }
        "own-health-control" => {
            Ok(own_health_control(&record.id, decode(&record)?))
        }
        "visible-anatomy-control" => {
            Ok(visible_anatomy_control(&record.id, decode(&record)?))
        }
        "hearing-control" => {
            let _: EmptyCase = decode(&record)?;
            Ok(hearing_control(&record.id))
        }
        other => Err(format!("{}: unknown legal-choice case kind {other:?}", record.id)),
    }
}

/// Runs the canonical native battle choices against hidden-state pairs and authorized controls.
pub fn run_choice_privacy(root: &Path, report: Option<&Path>) -> ExitCode {
    let records = match load_corpus(root) {
        Ok(records) => records,
        Err(error) => {
            eprintln!("a2-verification: {error}");
            return ExitCode::from(2);
        }
    };
    let mut outcomes = Vec::with_capacity(records.len());
    for record in &records {
        match run_case(record) {
            Ok(outcome) => outcomes.push(outcome),
            Err(error) => outcomes.push(integrity(&record.id, error)),
        }
    }
    outcomes.sort_by(|left, right| left.id.cmp(&right.id));
    let failed = outcomes.iter().filter(|outcome| outcome.failed()).count();
    for outcome in &outcomes {
        println!(
            "{:<18} {:<48} {}{}",
            outcome.status,
            outcome.id,
            outcome.observed,
            outcome.detector.map_or(String::new(), |detector| format!(" [{detector}]")),
        );
    }
    println!("choice-privacy: {} cases, {failed} failed", outcomes.len());
    if let Some(path) = report {
        let body = json!({
            "schema": "a2-verification-choice-privacy/1",
            "cases": outcomes.iter().map(Outcome::json).collect::<Vec<_>>(),
        });
        if let Err(error) = std::fs::write(path, serde_json::to_vec_pretty(&body).expect("report serializes").into_iter().chain([b'\n']).collect::<Vec<_>>()) {
            eprintln!("a2-verification: cannot write {}: {error}", path.display());
            return ExitCode::from(2);
        }
    }
    if failed == 0 { ExitCode::SUCCESS } else { ExitCode::from(1) }
}

#[cfg(test)]
mod tests {
    use super::run_choice_privacy;
    use std::path::Path;
    use std::process::ExitCode;

    #[test]
    fn canonical_corpus_preserves_choices_and_controls() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
        assert_eq!(run_choice_privacy(root, None), ExitCode::SUCCESS);
    }
}
