//! Checker-run evidence for future-suffix equality across real session restore.

use std::path::{Path, PathBuf};

use a2_base::ids::{EventId, PlayerId};
use a2_base::{SimInstant, SimTime};
use a2_battle::{ActionIntent, ids::ActorId};
use a2_battle::engine::BoundaryReceipt;
use a2_protocol::{
    Action, ActivityCategory, AuthorityGeneration, NormalizedInput, PlanMode, SessionInput,
    StandingPlan, Turn,
};
use a2_release::{EngineDescriptor, LoadedRelease, ReleaseError};
use a2_runtime::{DecisionOutcome, GameSession, InputOutcome, InputStage, Opportunity, QueuedTurnView};
use serde::{Deserialize, Serialize};

const CORPUS: &str = include_str!("../../../corpus/time/session-restore.json");
const ACTOR: PlayerId = PlayerId(0);
const CONTROL: AuthorityGeneration = AuthorityGeneration(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RestoreScenario {
    QueuedAct,
    PlanExpiryRevocation,
    SilentController,
    RetainedBattle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RestoreCase {
    pub seed: u64,
    pub scenario: RestoreScenario,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CorpusFile {
    format: u32,
    seeds: Vec<u64>,
    scenarios: Vec<RestoreScenario>,
}

/// The fixed corpus expands every declared deterministic seed across every scenario.
pub fn generate_corpus() -> Result<Vec<RestoreCase>, RestoreError> {
    let corpus: CorpusFile = serde_json::from_str(CORPUS).map_err(RestoreError::InvalidCorpus)?;
    if corpus.format != 1 || corpus.seeds.len() < 3 || corpus.scenarios.len() != 4 {
        return Err(RestoreError::InvalidCorpusShape);
    }
    let mut seeds = corpus.seeds.clone();
    seeds.sort_unstable();
    seeds.dedup();
    if seeds.len() != corpus.seeds.len() {
        return Err(RestoreError::InvalidCorpusShape);
    }
    let mut scenarios = corpus.scenarios.clone();
    scenarios.sort_unstable();
    scenarios.dedup();
    if scenarios.len() != corpus.scenarios.len() {
        return Err(RestoreError::InvalidCorpusShape);
    }
    Ok(corpus
        .seeds
        .into_iter()
        .flat_map(|seed| {
            corpus
                .scenarios
                .iter()
                .copied()
                .map(move |scenario| RestoreCase { seed, scenario })
        })
        .collect())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum EvidenceKind {
    CheckerRun,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RandomRequestCapture {
    UnavailableThroughPublicSessionApi,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum LeanComparison {
    NotPerformed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CheckpointStage {
    BeforeInput,
    QueuedAct,
    PlanActive,
    PlanExpired,
    SilentController,
    RestoredBattleMove,
    Final,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SessionCutCapture {
    pub stage: CheckpointStage,
    pub now: SimInstant,
    pub position: u32,
    pub opportunities: Vec<Opportunity>,
    pub controls: Vec<ControlCapture>,
    pub queued_turns: Vec<QueuedTurnCapture>,
    pub pending_inputs: Vec<NormalizedInput>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ControlCapture {
    pub generation: AuthorityGeneration,
    pub active: bool,
    pub plan: Option<StandingPlan>,
    pub spent: u32,
    pub resource_spent: Vec<(a2_base::ids::ItemKindId, u32)>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct QueuedTurnCapture {
    pub opportunity: u32,
    pub order: u32,
    pub actor: PlayerId,
    pub generation: AuthorityGeneration,
    pub turn: Turn,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EventOrderEntry {
    pub id: EventId,
    pub time: SimTime,
    pub kind: a2_base::ids::ChronicleKindId,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RetainedEncounterCapture {
    pub id: a2_sim::encounters::EncounterId,
    pub anchor: SimInstant,
    pub frontier: SimInstant,
    pub settled: bool,
    pub event_watermark: u32,
    pub engine_snapshot_digest: [u8; 32],
    pub choices: Vec<(ActorId, ActionIntent)>,
    pub queued: Vec<(PlayerId, ActionIntent)>,
    pub boundaries: Vec<BoundaryReceipt>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SuffixCapture {
    pub stage: CheckpointStage,
    /// Hash of the complete serialized GameSession causal root, not a world projection.
    pub causal_digest: [u8; 32],
    pub now: SimInstant,
    pub position: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RestoreCaseReport {
    pub case: RestoreCase,
    pub checkpoint_digest: [u8; 32],
    pub suffix_equal: bool,
    pub suffixes: Vec<SuffixCapture>,
    pub input_log: Vec<NormalizedInput>,
    pub input_outcomes: Vec<InputOutcome>,
    pub decisions: Vec<DecisionOutcome>,
    pub session_cuts: Vec<SessionCutCapture>,
    pub checkpoint_event_order: Vec<EventOrderEntry>,
    pub event_order: Vec<EventOrderEntry>,
    pub retained_encounters: Vec<RetainedEncounterCapture>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RestoreReport {
    pub evidence: EvidenceKind,
    pub lean_comparison: LeanComparison,
    pub random_requests: RandomRequestCapture,
    pub accepted_release_nonempty: bool,
    pub cases: Vec<RestoreCaseReport>,
}

/// Failures that prevent the checker from producing a complete corpus report.
#[derive(Debug)]
pub enum RestoreError {
    Release { path: PathBuf, source: ReleaseError },
    InvalidCorpus(serde_json::Error),
    InvalidCorpusShape,
    Session { scenario: RestoreScenario, message: String },
    MissingOpportunity { scenario: RestoreScenario },
    MissingBattleRequest,
    MissingBattleOption,
    MissingRetainedBattle,
    EmptyAcceptedRelease,
    MissingControlGrant,
    MissingControlRevocation,
    QueuedOpportunityNotConsumed,
    MissingExpiredPlanDecision,
    SilentControllerBlocked,
    MetamorphicMismatch { scenario: RestoreScenario, stage: CheckpointStage },
}

impl std::fmt::Display for RestoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Release { path, source } => {
                write!(f, "cannot load accepted release at {}: {source}", path.display())
            }
            Self::InvalidCorpus(source) => write!(f, "invalid session restore corpus: {source}"),
            Self::InvalidCorpusShape => f.write_str("session restore corpus has an invalid shape"),
            Self::Session { scenario, message } => {
                write!(f, "{scenario:?} session operation failed: {message}")
            }
            Self::MissingOpportunity { scenario } => {
                write!(f, "{scenario:?} did not expose the expected decision opportunity")
            }
            Self::MissingBattleRequest => f.write_str("retained battle has no public battle request"),
            Self::MissingBattleOption => f.write_str("public battle request has no legal option"),
            Self::MissingRetainedBattle => f.write_str("boss action did not retain a live encounter"),
            Self::EmptyAcceptedRelease => f.write_str("accepted release has no playable population or world content"),
            Self::MissingControlGrant => f.write_str("control grant was not applied by the session"),
            Self::MissingControlRevocation => f.write_str("control revocation was not applied by the session"),
            Self::QueuedOpportunityNotConsumed => f.write_str("queued opportunity was not consumed in the future suffix"),
            Self::MissingExpiredPlanDecision => {
                f.write_str("expired standing plan did not produce the expected decision")
            }
            Self::SilentControllerBlocked => {
                f.write_str("silent external controller prevented the other actor from progressing")
            }
            Self::MetamorphicMismatch { scenario, stage } => {
                write!(f, "restored suffix differs for {scenario:?} at {stage:?}")
            }
        }
    }
}

impl std::error::Error for RestoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Release { source, .. } => Some(source),
            Self::InvalidCorpus(source) => Some(source),
            _ => None,
        }
    }
}

/// Run all fixed cases using a release artifact accepted by the current engine.
/// Random requests are explicitly unavailable because the public session API exposes no draw log.
pub fn run_accepted_release_corpus(path: &Path) -> Result<RestoreReport, RestoreError> {
    let release = a2_release::load(path, &EngineDescriptor::current()).map_err(|source| {
        RestoreError::Release { path: path.to_path_buf(), source }
    })?;
    let content = release.packs().content();
    if content.population.count == 0 || content.locations.is_empty() || content.bosses.is_empty() {
        return Err(RestoreError::EmptyAcceptedRelease);
    }
    let cases = generate_corpus()?;
    let mut reports = Vec::with_capacity(cases.len());
    for case in cases {
        reports.push(run_case(&release, case)?);
    }
    Ok(RestoreReport {
        evidence: EvidenceKind::CheckerRun,
        lean_comparison: LeanComparison::NotPerformed,
        random_requests: RandomRequestCapture::UnavailableThroughPublicSessionApi,
        accepted_release_nonempty: true,
        cases: reports,
    })
}

struct PreparedCase {
    content: a2_content::Content,
    game: GameSession,
    checkpoint: Vec<u8>,
    session_cuts: Vec<SessionCutCapture>,
    input_outcomes: Vec<InputOutcome>,
    horizons: Vec<(CheckpointStage, SimInstant)>,
}

fn error(case: RestoreCase, message: impl Into<String>) -> RestoreError {
    RestoreError::Session { scenario: case.scenario, message: message.into() }
}

fn submit(
    game: &mut GameSession,
    case: RestoreCase,
    input: NormalizedInput,
) -> Result<(), RestoreError> {
    game.submit_normalized(input).map_err(|message| error(case, message))
}

fn advance(
    game: &mut GameSession,
    case: RestoreCase,
    horizon: SimInstant,
    budget: u32,
) -> Result<Vec<InputOutcome>, RestoreError> {
    let mut outcomes = Vec::new();
    for _ in 0..4096 {
        let result = game
            .advance_through(horizon, budget)
            .map_err(|message| error(case, message))?;
        outcomes.extend(result.outcomes);
        if !result.more_due {
            return Ok(outcomes);
        }
    }
    Err(error(case, "session advancement exceeded the deterministic work bound"))
}

fn advance_one(
    game: &mut GameSession,
    case: RestoreCase,
    horizon: SimInstant,
) -> Result<Vec<InputOutcome>, RestoreError> {
    game.advance_through(horizon, 1)
        .map(|result| result.outcomes)
        .map_err(|message| error(case, message))
}

fn advance_through_input(
    game: &mut GameSession,
    case: RestoreCase,
    horizon: SimInstant,
    order: u32,
) -> Result<Vec<InputOutcome>, RestoreError> {
    let mut outcomes = Vec::new();
    for _ in 0..4096 {
        let result = game
            .advance_through(horizon, 1)
            .map_err(|message| error(case, message))?;
        let applied = result.outcomes.iter().any(|outcome| outcome.order == order);
        outcomes.extend(result.outcomes);
        if applied {
            return Ok(outcomes);
        }
        if !result.more_due {
            return Err(error(case, format!("input order {order} did not become due")));
        }
    }
    Err(error(case, format!("input order {order} exceeded the deterministic work bound")))
}

fn advance_until_battle_request(
    game: &mut GameSession,
    case: RestoreCase,
    horizon: SimInstant,
) -> Result<(Vec<InputOutcome>, bool), RestoreError> {
    let mut outcomes = Vec::new();
    for _ in 0..4096 {
        if game.world.active_encounters.iter().any(|encounter| !encounter.settled)
            && game.observe(ACTOR).map_err(|message| error(case, message))?.battle.is_some()
        {
            return Ok((outcomes, true));
        }
        let result = game
            .advance_through(horizon, 1)
            .map_err(|message| error(case, message))?;
        outcomes.extend(result.outcomes);
        if !result.more_due {
            return Ok((outcomes, false));
        }
    }
    Err(error(case, "battle request search exceeded the deterministic work bound"))
}

fn next_opportunity(game: &GameSession, case: RestoreCase) -> Result<Opportunity, RestoreError> {
    game.opportunities()
        .into_iter()
        .find(|opportunity| opportunity.actor == ACTOR)
        .ok_or(RestoreError::MissingOpportunity { scenario: case.scenario })
}

fn session_cut(stage: CheckpointStage, game: &GameSession) -> SessionCutCapture {
    SessionCutCapture {
        stage,
        now: game.now(),
        position: game.position(),
        opportunities: game.opportunities(),
        controls: game.controls().into_iter().map(|control| ControlCapture {
            generation: control.generation,
            active: control.active,
            plan: control.plan,
            spent: control.spent,
            resource_spent: control.resource_spent,
        }).collect(),
        queued_turns: game.turns().into_iter().map(|turn: QueuedTurnView| QueuedTurnCapture {
            opportunity: turn.opportunity,
            order: turn.order,
            actor: turn.actor,
            generation: turn.generation,
            turn: turn.turn,
        }).collect(),
        pending_inputs: game.pending_inputs().to_vec(),
    }
}

fn next_minute(now: SimInstant, minutes: u32) -> SimInstant {
    SimInstant { minute: SimTime(now.minute.0.checked_add(minutes).expect("fixture horizon fits")), subminute_millis: 0 }
}

fn prepare_case(release: &LoadedRelease, case: RestoreCase) -> Result<PreparedCase, RestoreError> {
    let packs = release.packs();
    let mut content = (**packs.content()).clone();
    content.population.count = 2;
    content.population.cast = false;
    if case.scenario == RestoreScenario::RetainedBattle {
        let boss = content.bosses.first().ok_or(RestoreError::MissingRetainedBattle)?;
        content.population.start = boss.location;
    }
    content.resolve_runtime().map_err(|message| error(case, message))?;
    let world = a2_sim::World::new(&content, packs.battle().as_ref(), case.seed);
    let mut game = GameSession::new(world);
    let mut input_outcomes = Vec::new();
    let mut session_cuts = Vec::new();
    let mut horizons = Vec::new();
    let start = game.now();

    submit(
        &mut game,
        case,
        NormalizedInput {
            at: start,
            order: 1,
            after: 0,
            input: SessionInput::TakeControl { actor: ACTOR, generation: CONTROL },
        },
    )?;
    input_outcomes.extend(advance_one(&mut game, case, start)?);
    let opportunity = next_opportunity(&game, case)?;
    session_cuts.push(session_cut(CheckpointStage::BeforeInput, &game));

    match case.scenario {
        RestoreScenario::QueuedAct => {
            let after = game.position();
            submit(
                &mut game,
                case,
                NormalizedInput {
                    at: opportunity.cutoff,
                    order: 2,
                    after,
                    input: SessionInput::Act {
                        actor: ACTOR,
                        generation: CONTROL,
                        opportunity: opportunity.id,
                        turn: Turn { acts: Vec::new(), action: Action::Wait { minutes: 2 } },
                    },
                },
            )?;
            input_outcomes.extend(advance_through_input(&mut game, case, opportunity.cutoff, 2)?);
            if game.turns().is_empty() {
                return Err(error(case, "Act input was not left queued at the cutoff"));
            }
            session_cuts.push(session_cut(CheckpointStage::QueuedAct, &game));
            horizons.push((CheckpointStage::Final, next_minute(start, 8)));
        }
        RestoreScenario::PlanExpiryRevocation => {
            let plan = StandingPlan {
                mode: PlanMode::LiveIntervention,
                allowed_activities: vec![ActivityCategory::Rest],
                destinations: Vec::new(),
                allowed_acts: Vec::new(),
                spending_limit: 0,
                resources: Vec::new(),
                expires: next_minute(start, 1),
                commitments: Vec::new(),
                combat: game.world.players[ACTOR.index()].policy.clone(),
                fallback: Action::Wait { minutes: 2 },
            };
            let after = game.position();
            submit(
                &mut game,
                case,
                NormalizedInput {
                    at: start,
                    order: 2,
                    after,
                    input: SessionInput::SetPlan { actor: ACTOR, generation: CONTROL, plan },
                },
            )?;
            input_outcomes.extend(advance_through_input(&mut game, case, start, 2)?);
            submit(
                &mut game,
                case,
                NormalizedInput {
                    at: next_minute(start, 3),
                    order: 3,
                    after: 0,
                    input: SessionInput::RevokeControl {
                        actor: ACTOR,
                        generation: AuthorityGeneration(2),
                    },
                },
            )?;
            session_cuts.push(session_cut(CheckpointStage::PlanActive, &game));
            horizons.push((CheckpointStage::PlanExpired, next_minute(start, 2)));
            horizons.push((CheckpointStage::Final, next_minute(start, 4)));
        }
        RestoreScenario::SilentController => {
            session_cuts.push(session_cut(CheckpointStage::SilentController, &game));
            horizons.push((CheckpointStage::Final, next_minute(start, 30)));
        }
        RestoreScenario::RetainedBattle => {
            let after = game.position();
            submit(
                &mut game,
                case,
                NormalizedInput {
                    at: opportunity.cutoff,
                    order: 2,
                    after,
                    input: SessionInput::Act {
                        actor: ACTOR,
                        generation: CONTROL,
                        opportunity: opportunity.id,
                        turn: Turn { acts: Vec::new(), action: Action::FightBoss },
                    },
                },
            )?;
            input_outcomes.extend(advance_through_input(&mut game, case, opportunity.cutoff, 2)?);
            let mut found = false;
            for delta in [60, 120, 240, 360, 480] {
                let (outcomes, has_request) = advance_until_battle_request(
                    &mut game,
                    case,
                    next_minute(start, delta),
                )?;
                input_outcomes.extend(outcomes);
                if has_request {
                    found = true;
                    break;
                }
            }
            if !found {
                return Err(error(case, format!(
                    "boss action produced no retained battle by minute 480: outcomes={input_outcomes:?}, decisions={:?}, activity={:?}, location={:?}, boss_location={:?}",
                    game.decisions(), game.world.players[ACTOR.index()].activity,
                    game.world.players[ACTOR.index()].body.location,
                    game.world.content.bosses.first().map(|boss| boss.location),
                )));
            }
            let request = game.observe(ACTOR).map_err(|message| error(case, message))?.battle
                .ok_or(RestoreError::MissingBattleRequest)?;
            let (option_index, option) = request.options.iter().enumerate().next()
                .ok_or(RestoreError::MissingBattleOption)?;
            let source = option.sources.first().ok_or(RestoreError::MissingBattleOption)?;
            let target = request.target_groups.get(option.target_group as usize)
                .and_then(|targets| targets.first());
            let aim = target.and_then(|target| target.aims.first()).cloned();
            let act_at = game.now();
            let act_after = game.position();
            let battle_opportunity = next_opportunity(&game, case)?.id;
            submit(
                &mut game,
                case,
                NormalizedInput {
                    at: act_at,
                    order: 3,
                    after: act_after,
                    input: SessionInput::Act {
                        actor: ACTOR,
                        generation: CONTROL,
                        opportunity: battle_opportunity,
                        turn: Turn {
                            acts: Vec::new(),
                            action: Action::BattleMove {
                                option: u32::try_from(option_index).expect("battle option index fits"),
                                instance: source.instance,
                                target: target.and_then(|target| target.actor),
                                aim,
                            },
                        },
                    },
                },
            )?;
            input_outcomes.extend(advance_through_input(&mut game, case, act_at, 3)?);
            if game.turns().is_empty() {
                return Err(error(case, "battle move was not left queued before encounter settlement"));
            }
            session_cuts.push(session_cut(CheckpointStage::RestoredBattleMove, &game));
            horizons.push((CheckpointStage::Final, next_minute(game.now(), 120)));
        }
    }

    let checkpoint = game.checkpoint();
    Ok(PreparedCase {
        content,
        game,
        checkpoint,
        session_cuts,
        input_outcomes,
        horizons,
    })
}

fn run_case(release: &LoadedRelease, case: RestoreCase) -> Result<RestoreCaseReport, RestoreError> {
    let packs = release.packs();
    let prepared = prepare_case(release, case)?;
    let checkpoint_event_order = capture_event_order(&prepared.game);
    let retained_encounters = capture_retained_encounters(&prepared.game);
    let restored = GameSession::restore(&prepared.content, packs.battle(), &prepared.checkpoint)
        .map_err(|message| error(case, format!("restore rejected the causal checkpoint: {message}")))?;
    if restored.checkpoint() != prepared.checkpoint {
        return Err(RestoreError::MetamorphicMismatch { scenario: case.scenario, stage: CheckpointStage::QueuedAct });
    }
    let checkpoint_digest = prepared.game.digest();
    let mut uninterrupted = prepared.game;
    let mut resumed = restored;
    let mut uninterrupted_outcomes = prepared.input_outcomes.clone();
    let mut resumed_outcomes = prepared.input_outcomes;
    let mut session_cuts = prepared.session_cuts;
    let mut suffixes = Vec::new();

    for (stage, horizon) in prepared.horizons {
        uninterrupted_outcomes.extend(advance(&mut uninterrupted, case, horizon, 16)?);
        resumed_outcomes.extend(advance(&mut resumed, case, horizon, 1)?);
        let left = uninterrupted.checkpoint();
        let right = resumed.checkpoint();
        if left != right
            || uninterrupted_outcomes != resumed_outcomes
            || uninterrupted.input_log() != resumed.input_log()
            || uninterrupted.decisions() != resumed.decisions()
        {
            return Err(RestoreError::MetamorphicMismatch { scenario: case.scenario, stage });
        }
        session_cuts.push(session_cut(stage, &uninterrupted));
        suffixes.push(SuffixCapture {
            stage,
            causal_digest: uninterrupted.digest(),
            now: uninterrupted.now(),
            position: uninterrupted.position(),
        });
        if case.scenario == RestoreScenario::PlanExpiryRevocation
            && stage == CheckpointStage::PlanExpired
            && !uninterrupted.decisions().iter().any(|decision| {
                decision.actor == ACTOR && decision.standing && decision.at >= next_minute(horizon, 0)
            })
        {
            return Err(RestoreError::MissingExpiredPlanDecision);
        }
    }

    if case.scenario == RestoreScenario::SilentController {
        let standing_used = uninterrupted.decisions().iter().any(|decision| {
            decision.actor == ACTOR && decision.standing
        });
        let other_progressed = uninterrupted.world.players.get(1).is_some_and(|player| player.activity.is_some())
            || uninterrupted.world.chronicle.iter().any(|event| event.actors.contains(&PlayerId(1)));
        if !standing_used || !other_progressed {
            return Err(RestoreError::SilentControllerBlocked);
        }
    }

    if !uninterrupted_outcomes.iter().any(|outcome| outcome.order == 1 && outcome.stage == InputStage::Applied) {
        return Err(RestoreError::MissingControlGrant);
    }
    match case.scenario {
        RestoreScenario::QueuedAct => {
            if !uninterrupted_outcomes.iter().any(|outcome| outcome.order == 2 && outcome.stage == InputStage::Applied)
                || !uninterrupted.decisions().iter().any(|decision| decision.actor == ACTOR && decision.opportunity.is_some())
            {
                return Err(RestoreError::QueuedOpportunityNotConsumed);
            }
        }
        RestoreScenario::PlanExpiryRevocation => {
            if !uninterrupted_outcomes.iter().any(|outcome| outcome.order == 3 && outcome.stage == InputStage::Applied) {
                return Err(RestoreError::MissingControlRevocation);
            }
        }
        RestoreScenario::SilentController => {}
        RestoreScenario::RetainedBattle => {
            if !uninterrupted_outcomes.iter().any(|outcome| outcome.order == 3 && outcome.stage == InputStage::Applied) {
                return Err(RestoreError::QueuedOpportunityNotConsumed);
            }
        }
    }

    session_cuts.push(session_cut(CheckpointStage::Final, &uninterrupted));
    let event_order = capture_event_order(&uninterrupted);

    Ok(RestoreCaseReport {
        case,
        checkpoint_digest,
        suffix_equal: true,
        suffixes,
        input_log: uninterrupted.input_log().to_vec(),
        input_outcomes: uninterrupted_outcomes,
        decisions: uninterrupted.decisions().to_vec(),
        session_cuts,
        checkpoint_event_order,
        event_order,
        retained_encounters,
    })
}

fn capture_event_order(game: &GameSession) -> Vec<EventOrderEntry> {
    game.world.chronicle.iter().map(|event| EventOrderEntry {
        id: event.id,
        time: event.time,
        kind: event.kind,
    }).collect()
}

fn capture_retained_encounters(game: &GameSession) -> Vec<RetainedEncounterCapture> {
    game.world.active_encounters.iter().map(|encounter| RetainedEncounterCapture {
        id: encounter.id,
        anchor: encounter.anchor,
        frontier: encounter.frontier,
        settled: encounter.settled,
        event_watermark: encounter.event_watermark,
        engine_snapshot_digest: *blake3::hash(&encounter.engine_snapshot).as_bytes(),
        choices: encounter.choices.clone(),
        queued: encounter.queued.clone(),
        boundaries: encounter.boundaries.clone(),
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generator_expands_three_seeds_across_all_required_session_slices() {
        let cases = generate_corpus().unwrap();
        assert_eq!(cases.len(), 12);
        assert_eq!(cases.iter().map(|case| case.seed).collect::<std::collections::BTreeSet<_>>().len(), 3);
        for scenario in [
            RestoreScenario::QueuedAct,
            RestoreScenario::PlanExpiryRevocation,
            RestoreScenario::SilentController,
            RestoreScenario::RetainedBattle,
        ] {
            assert_eq!(cases.iter().filter(|case| case.scenario == scenario).count(), 3);
        }
    }

    #[test]
    #[ignore = "requires A2_SESSION_RESTORE_RELEASE to name an accepted nonempty release artifact"]
    fn accepted_release_session_restore_preserves_future_causal_suffixes() {
        let path = std::env::var_os("A2_SESSION_RESTORE_RELEASE").expect("accepted release path is required");
        let report = run_accepted_release_corpus(Path::new(&path)).unwrap();
        assert_eq!(report.evidence, EvidenceKind::CheckerRun);
        assert_eq!(report.lean_comparison, LeanComparison::NotPerformed);
        assert!(report.accepted_release_nonempty);
        assert_eq!(report.random_requests, RandomRequestCapture::UnavailableThroughPublicSessionApi);
        assert_eq!(report.cases.len(), 12);
        assert!(report.cases.iter().all(|case| case.suffix_equal && !case.suffixes.is_empty()));
        assert!(report.cases.iter().filter(|case| case.case.scenario == RestoreScenario::QueuedAct).all(|case| {
            case.session_cuts.iter().any(|cut| cut.stage == CheckpointStage::QueuedAct && !cut.queued_turns.is_empty())
        }));
        assert!(report.cases.iter().filter(|case| case.case.scenario == RestoreScenario::PlanExpiryRevocation).all(|case| {
            case.session_cuts.iter().any(|cut| cut.stage == CheckpointStage::PlanActive && cut.controls[0].plan.is_some())
                && case.input_log.iter().any(|input| matches!(&input.input, SessionInput::RevokeControl { .. }))
        }));
        assert_eq!(report.cases.iter().filter(|case| case.case.scenario == RestoreScenario::RetainedBattle && !case.retained_encounters.is_empty()).count(), 3);
        assert!(report.cases.iter().filter(|case| case.case.scenario == RestoreScenario::RetainedBattle).all(|case| {
            case.session_cuts.iter().any(|cut| cut.stage == CheckpointStage::RestoredBattleMove && !cut.queued_turns.is_empty())
        }));
    }
}
