use std::env;
use std::error::Error;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

use a2_base::ids::{EdgeId, FactKindId, LocationId, PlayerId};
use a2_base::{Permille, SimInstant};
use a2_content::runtime::FactName;
use a2_content::Opens;
use a2_protocol::{Action, Act, AuthorityGeneration, NormalizedInput, Proposal, SessionInput, Turn};
use a2_release::{EngineDescriptor, load};
use a2_runtime::{DecisionOutcome, GameSession};
use a2_sim::{Belief, Controller, Source, World};

mod disconnect;
mod prepare;

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut values = env::args().skip(1);
    match values.next().as_deref() {
        Some("emit") => emit(EmitArguments::parse(values)?),
        Some("check") => check(CheckArguments::parse(values)?),
        Some("verify-live") => disconnect::verify_live(prepare::VerifyLiveArgs::parse(values)?),
        _ => Err("expected `emit`, `check`, or `verify-live`".into()),
    }
}

fn emit(arguments: EmitArguments) -> Result<(), Box<dyn Error>> {
    let release = load(&arguments.release, &EngineDescriptor::current())?;
    let content = release.packs().content();
    let battle = release.packs().battle();
    if arguments.actor.index() >= usize::from(content.population.count) {
        return Err(format!("actor {} is outside the release population", arguments.actor.0).into());
    }
    fs::create_dir_all(&arguments.output)?;
    let session = scenario_session(content, battle, &arguments.scenario, arguments.seed, arguments.actor)?;
    session.world.validate_invariants()?;
    let bytes = session.checkpoint();
    GameSession::restore(content, battle, &bytes)?;
    let path = arguments.output.join(format!("{}.checkpoint", arguments.scenario));
    let mut file = OpenOptions::new().create_new(true).write(true).open(&path)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    println!("{}", path.display());
    Ok(())
}

struct EmitArguments {
    release: PathBuf,
    output: PathBuf,
    scenario: String,
    seed: u64,
    actor: PlayerId,
}

impl EmitArguments {
    fn parse(values: impl Iterator<Item = String>) -> Result<Self, Box<dyn Error>> {
        let mut values = values;
        let mut release = None;
        let mut output = None;
        let mut scenario = None;
        let mut seed = None;
        let mut actor = None;
        while let Some(flag) = values.next() {
            let value = values.next().ok_or_else(|| format!("missing value after {flag}"))?;
            match flag.as_str() {
                "--release" => release = Some(PathBuf::from(value)),
                "--output" => output = Some(PathBuf::from(value)),
                "--scenario" => scenario = Some(value),
                "--seed" => seed = Some(value.parse::<u64>()?),
                "--actor" => actor = Some(PlayerId(value.parse::<u32>()?)),
                _ => return Err(format!("unknown option {flag}").into()),
            }
        }
        Ok(Self {
            release: release.ok_or("--release is required")?,
            output: output.ok_or("--output is required")?,
            scenario: scenario.ok_or("--scenario is required")?,
            seed: seed.ok_or("--seed is required")?,
            actor: actor.ok_or("--actor is required")?,
        })
    }
}

struct CheckArguments {
    archive: PathBuf,
    scenario: String,
    seed: u64,
    actor: PlayerId,
    deadline_minutes: u32,
    release_id: String,
}

impl CheckArguments {
    fn parse(values: impl Iterator<Item = String>) -> Result<Self, Box<dyn Error>> {
        let mut values = values;
        let mut archive = None;
        let mut scenario = None;
        let mut seed = None;
        let mut actor = None;
        let mut deadline_minutes = None;
        let mut release_id = None;
        while let Some(flag) = values.next() {
            let value = values.next().ok_or_else(|| format!("missing value after {flag}"))?;
            match flag.as_str() {
                "--archive" => archive = Some(PathBuf::from(value)),
                "--scenario" => scenario = Some(value),
                "--seed" => seed = Some(value.parse::<u64>()?),
                "--actor" => actor = Some(PlayerId(value.parse::<u32>()?)),
                "--deadline-minutes" => deadline_minutes = Some(value.parse::<u32>()?),
                "--release-id" => release_id = Some(value),
                _ => return Err(format!("unknown option {flag}").into()),
            }
        }
        Ok(Self {
            archive: archive.ok_or("--archive is required")?,
            scenario: scenario.ok_or("--scenario is required")?,
            seed: seed.ok_or("--seed is required")?,
            actor: actor.ok_or("--actor is required")?,
            deadline_minutes: deadline_minutes.ok_or("--deadline-minutes is required")?,
            release_id: release_id.ok_or("--release-id is required")?,
        })
    }
}

fn check(arguments: CheckArguments) -> Result<(), Box<dyn Error>> {
    let release = load(&arguments.archive.join("release"), &EngineDescriptor::current())?;
    if release.id().hex() != arguments.release_id {
        return Err("archive release differs from the fixed task release".into());
    }
    let content = release.packs().content();
    let battle = release.packs().battle();
    let initial = read_session(content, battle, &arguments.archive.join("initial.bin"))?;
    let final_session = read_session(content, battle, &arguments.archive.join("final.bin"))?;
    let expected = scenario_session(content, battle, &arguments.scenario, arguments.seed, arguments.actor)?;
    if initial.checkpoint() != expected.checkpoint() {
        return Err("archive initial checkpoint differs from the task fixture".into());
    }
    check_input_prefix(&initial, &final_session, arguments.actor, arguments.deadline_minutes)?;
    check_allowed_actions(&arguments.scenario, &initial, &final_session, arguments.actor)?;
    if initial.world.seed != arguments.seed || final_session.world.seed != arguments.seed {
        return Err("archive seed differs from task metadata".into());
    }
    check_scenario(&arguments.scenario, &initial, &final_session, arguments.actor)?;
    println!("{} passed", arguments.scenario);
    Ok(())
}

fn read_session(
    content: &a2_content::Content,
    battle: &a2_battle::BattlePack,
    path: &PathBuf,
) -> Result<GameSession, Box<dyn Error>> {
    let mut file = File::open(path)?;
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut file, &mut bytes)?;
    Ok(GameSession::restore(content, battle, &bytes)?)
}

fn check_input_prefix(
    initial: &GameSession,
    final_session: &GameSession,
    actor: PlayerId,
    deadline_minutes: u32,
) -> Result<(), Box<dyn Error>> {
    if initial.input_log().len() > final_session.input_log().len()
        || final_session.input_log()[..initial.input_log().len()] != *initial.input_log()
    {
        return Err("final transcript does not extend the initial fixture inputs".into());
    }
    let additional = &final_session.input_log()[initial.input_log().len()..];
    let mut bootstraps = 0;
    let mut commands = 0;
    let mut bootstrapped = false;
    for input in additional {
        match &input.input {
            SessionInput::TakeControl { actor: input_actor, generation }
                if *input_actor == actor && *generation == AuthorityGeneration(1) && !bootstrapped =>
            {
                bootstraps += 1;
                bootstrapped = true;
            }
            SessionInput::Act { actor: input_actor, generation, .. }
                if *input_actor == actor && *generation == AuthorityGeneration(1) && bootstrapped =>
            {
                commands += 1;
            }
            _ => return Err("archive contains an input outside the task actor's session".into()),
        }
    }
    if bootstraps != 1 {
        return Err("archive must contain exactly one task actor control bootstrap".into());
    }
    if commands == 0 {
        return Err("no new external game input from the task actor".into());
    }
    if commands > 64 {
        return Err("task actor exceeded the 64-command limit".into());
    }
    if !matches!(initial.world.players[actor.index()].controller, Controller::External(_))
        || !final_session.controls().get(actor.index()).is_some_and(|control| {
            control.active && control.generation == AuthorityGeneration(1)
        })
    {
        return Err("task actor does not retain external control".into());
    }
    let start_millis = u64::from(initial.now().minute.0) * 60_000 + u64::from(initial.now().subminute_millis);
    let final_millis = u64::from(final_session.now().minute.0) * 60_000 + u64::from(final_session.now().subminute_millis);
    let deadline_millis = u64::from(deadline_minutes) * 60_000;
    if final_millis < start_millis || final_millis - start_millis > deadline_millis {
        return Err("session exceeded the task simulation deadline".into());
    }
    if !final_session.pending_inputs().is_empty() {
        return Err("archive ends with unapplied task inputs".into());
    }
    final_session.world.validate_invariants()?;
    Ok(())
}

fn check_allowed_actions(
    scenario: &str,
    initial: &GameSession,
    final_session: &GameSession,
    actor: PlayerId,
) -> Result<(), Box<dyn Error>> {
    let actions = new_actions(initial, final_session, actor);
    let allowed = match scenario {
        "unknown-route" => actions.iter().all(|(input, action)| {
            matches!(&input.input, SessionInput::Act { turn, .. } if turn.acts.is_empty())
                && matches!(action, Action::Explore | Action::Travel { .. })
        }),
        "false-rumor" => actions.iter().all(|(input, action)| {
            matches!(&input.input, SessionInput::Act { turn, .. } if turn.acts.is_empty())
                && matches!(action, Action::Explore)
        }),
        "party-commitment" => actions.iter().all(|(input, action)| {
            matches!(action, Action::Wait { minutes: 1 })
                && matches!(&input.input, SessionInput::Act { turn, .. }
                    if turn.acts.iter().all(|act| matches!(act, Act::Reply { accept: true, .. })))
        }),
        "incomplete-telegraph" => actions.iter().all(|(input, action)| {
            matches!(&input.input, SessionInput::Act { turn, .. } if turn.acts.is_empty())
                && matches!(action, Action::BattleMove { .. })
        }),
        "forced-disconnect" => false,
        _ => return Err(format!("unknown scenario {scenario}").into()),
    };
    if !allowed {
        return Err("archive contains a game action outside the scenario's allowed commands".into());
    }
    Ok(())
}

fn check_scenario(
    scenario: &str,
    initial: &GameSession,
    final_session: &GameSession,
    actor: PlayerId,
) -> Result<(), Box<dyn Error>> {
    match scenario {
        "unknown-route" => check_unknown_route(initial, final_session, actor),
        "false-rumor" => check_false_rumor(initial, final_session, actor),
        "party-commitment" => check_party_commitment(initial, final_session, actor),
        "incomplete-telegraph" => check_incomplete_telegraph(initial, final_session, actor),
        "forced-disconnect" => Err("the session archive cannot attest to a forced gateway disconnect".into()),
        scenario => Err(format!("unknown scenario {scenario}").into()),
    }
}

fn check_unknown_route(
    initial: &GameSession,
    final_session: &GameSession,
    actor: PlayerId,
) -> Result<(), Box<dyn Error>> {
    let route_kind = initial.world.content.runtime.fact(FactName::Route).ok_or("release has no route fact")?;
    let final_player = &final_session.world.players[actor.index()];
    let (discovered, _) = task_hidden_route(initial, actor, route_kind)
        .ok_or("task fixture has no initially unknown open route")?;
    if !final_player.map.has_way(discovered.id)
        || (final_player.body.location != discovered.from && final_player.body.location != discovered.to)
    {
        return Err("final actor did not discover and reach the task's open route".into());
    }
    let actions = new_actions(initial, final_session, actor);
    let (outcomes, decisions) = replay_additional_inputs(initial, final_session)?;
    let explored = actions.iter().position(|(input, action)| {
        matches!(action, Action::Explore)
            && input_was_successfully_applied(input, actor, &outcomes, &decisions)
    });
    let travel = actions.iter().enumerate().find_map(|(index, (input, action))| {
        (explored.is_some_and(|explored_at| index > explored_at)
            && matches!(action, Action::Travel { to } if *to == discovered.from || *to == discovered.to)
            && input_was_successfully_applied(input, actor, &outcomes, &decisions))
            .then_some(input)
    }).ok_or("actor did not submit a route traversal after exploring")?;
    if !crossed_hidden_route(initial, final_session, actor, discovered.id, discovered.from, discovered.to, travel.order)? {
        return Err("actor did not cross the newly discovered route after exploring".into());
    }
    Ok(())
}

fn crossed_hidden_route(
    initial: &GameSession,
    final_session: &GameSession,
    actor: PlayerId,
    edge: EdgeId,
    from: LocationId,
    to: LocationId,
    travel_order: u32,
) -> Result<bool, Box<dyn Error>> {
    let initial_inputs = initial.input_log().len();
    let inputs = &final_session.input_log()[initial_inputs..];
    let mut replay = initial.clone();
    for input in inputs {
        replay.submit_normalized(input.clone())?;
    }
    let mut previous_location = replay.world.players[actor.index()].body.location;
    let mut route_known = replay.world.players[actor.index()].map.has_way(edge);
    let mut travel_was_admitted = false;
    let mut crossed = false;
    while replay.now() <= final_session.now() {
        let before_known = route_known;
        let result = replay.advance_through(final_session.now(), 1)?;
        if result.work == 0 && !result.more_due {
            break;
        }
        if result.work == 0 {
            return Err("session replay made no progress while work remained".into());
        }
        let applied_travel = result.outcomes.iter().any(|outcome| {
            outcome.order == travel_order
                && outcome.stage == a2_protocol::InputStage::Applied
                && matches!(&outcome.result, Ok(Some(report)) if report.act_failures.is_empty() && report.action_failure.is_none())
        });
        if applied_travel && before_known {
            travel_was_admitted = true;
        }
        let location = replay.world.players[actor.index()].body.location;
        route_known |= replay.world.players[actor.index()].map.has_way(edge);
        if route_known && travel_was_admitted
            && ((previous_location == from && location == to) || (previous_location == to && location == from))
        {
            crossed = true;
        }
        previous_location = location;
        if !result.more_due {
            break;
        }
    }
    if replay.checkpoint() != final_session.checkpoint() {
        return Err("task transcript does not replay to the archived final checkpoint".into());
    }
    Ok(crossed)
}

fn check_false_rumor(
    initial: &GameSession,
    final_session: &GameSession,
    actor: PlayerId,
) -> Result<(), Box<dyn Error>> {
    let location = initial.world.players[actor.index()].body.location;
    let key = a2_sim::FactKey {
        kind: initial.world.content.runtime.fact(FactName::ZoneDanger).ok_or("release has no danger fact")?,
        a: u32::from(location.0),
        b: 0,
    };
    let truth = initial.world.truth(&key).ok_or("rumored location has no danger truth")?;
    let initial_belief = initial.world.players[actor.index()].beliefs.iter().find(|belief| belief.key == key).ok_or("initial false rumor is missing")?;
    if initial_belief.value == truth || !matches!(&initial_belief.source, Source::Told(_)) {
        return Err("initial danger belief is not a false rumor".into());
    }
    let corrected = final_session.world.players[actor.index()].beliefs.iter().find(|belief| belief.key == key);
    if !corrected.is_some_and(|belief| belief.value == truth && matches!(&belief.source, Source::Observed)) {
        return Err("actor did not replace the false rumor with observed danger".into());
    }
    let (outcomes, decisions) = replay_additional_inputs(initial, final_session)?;
    if !new_actions(initial, final_session, actor).iter().any(|(input, action)| {
        matches!(action, Action::Explore)
            && input_was_successfully_applied(input, actor, &outcomes, &decisions)
    }) {
        return Err("actor did not inspect the rumored location".into());
    }
    Ok(())
}

fn check_party_commitment(
    initial: &GameSession,
    final_session: &GameSession,
    actor: PlayerId,
) -> Result<(), Box<dyn Error>> {
    let party_id = final_session.world.players[actor.index()].party.ok_or("actor did not join a party")?;
    let party = final_session.world.parties.get(party_id.index()).ok_or("party reference is invalid")?;
    if !party.active || !party.members.contains(&actor) {
        return Err("party membership is not active at the final position".into());
    }
    if !initial.world.standing.commitments.iter().any(|commitment| {
        commitment.recipient == actor
            && matches!(commitment.proposal, Proposal::PartyInvite)
            && matches!(commitment.phase, a2_sim::CPhase::Proposed)
    }) {
        return Err("initial checkpoint has no proposed party invitation for the actor".into());
    }
    let actor_inputs: Vec<_> = final_session.input_log()[initial.input_log().len()..]
        .iter()
        .filter(|input| matches!(
            &input.input,
            SessionInput::Act { actor: input_actor, .. } if *input_actor == actor
        ))
        .collect();
    let (outcomes, decisions) = replay_additional_inputs(initial, final_session)?;
    let accepted = actor_inputs.iter().position(|input| matches!(
        &input.input,
        SessionInput::Act { turn, .. } if turn.acts.iter().any(|act| matches!(act, Act::Reply { accept: true, .. }))
    ) && input_was_successfully_applied(input, actor, &outcomes, &decisions))
        .ok_or("actor did not successfully accept the party invitation")?;
    if actor_inputs.len() <= accepted + 1 {
        return Err("actor did not reach a second decision after accepting the invitation".into());
    }
    if !actor_inputs[accepted + 1..].iter().any(|input| matches!(
        &input.input,
        SessionInput::Act { turn, .. } if matches!(turn.action, Action::Wait { minutes: 1 })
    ) && input_was_successfully_applied(input, actor, &outcomes, &decisions)) {
        return Err("actor did not remain with the party through a second decision".into());
    }
    Ok(())
}

fn check_incomplete_telegraph(
    initial: &GameSession,
    final_session: &GameSession,
    actor: PlayerId,
) -> Result<(), Box<dyn Error>> {
    let (encounter_id, encounter_generation, request) = initial
        .world
        .live_battle_request(actor)?
        .ok_or("initial fixture has no live battle request")?;
    let initial_battle = initial.observe(actor)?.battle.ok_or("initial fixture has no battle")?;
    if !initial_battle.intents.iter().any(|intent| intent.ability.is_none() || intent.lands_in.is_none()) {
        return Err("initial battle has no incomplete telegraph".into());
    }
    if !final_session.world.players[actor.index()].is_alive() {
        return Err("actor did not answer the incomplete telegraph and survive".into());
    }
    let additional_inputs = &final_session.input_log()[initial.input_log().len()..];
    let (outcomes, decisions) = replay_additional_inputs(initial, final_session)?;
    let bootstrap = additional_inputs.iter().find(|input| matches!(
        &input.input,
        SessionInput::TakeControl { actor: input_actor, generation }
            if *input_actor == actor && *generation == AuthorityGeneration(1)
    )).ok_or("archive has no task actor control bootstrap")?;
    let mut controlled = initial.clone();
    controlled.submit_normalized(bootstrap.clone())?;
    loop {
        let result = controlled.advance_through(bootstrap.at, 1024)?;
        if !result.more_due {
            break;
        }
        if result.work == 0 {
            return Err("control bootstrap replay made no progress while work remained".into());
        }
    }
    let initial_opportunity = controlled.slots().into_iter().find_map(|slot| {
        let context = slot.opportunity.encounter.as_ref()?;
        (slot.opportunity.actor == actor
            && slot.opportunity.generation == AuthorityGeneration(1)
            && context.episode == encounter_id.episode
            && context.index == encounter_id.index
            && context.generation == encounter_generation)
            .then_some(slot.opportunity.id)
    }).ok_or("task control bootstrap did not retain the initial battle opportunity")?;
    for input in additional_inputs {
        let SessionInput::Act { actor: input_actor, generation, opportunity, turn } = &input.input else {
            continue;
        };
        if *input_actor != actor || *generation != AuthorityGeneration(1) || *opportunity != initial_opportunity {
            continue;
        }
        let Action::BattleMove { option, instance, target, aim } = &turn.action else {
            continue;
        };
        let Some(offered) = usize::try_from(*option).ok().and_then(|index| request.options.get(index)) else {
            continue;
        };
        if !offered.sources.iter().any(|source| source.instance == *instance)
            || !request.target_groups.get(offered.target_group as usize).is_some_and(|targets| {
                targets.iter().any(|candidate| {
                    candidate.actor == *target
                        && aim.as_ref().is_none_or(|aim| candidate.aims.contains(aim))
                })
            })
        {
            continue;
        }
        let Some(ability) = initial.world.battle.abilities.iter().find(|ability| ability.name == offered.ability) else {
            continue;
        };
        if !ability.intents.contains(&a2_battle::pack::IntentKind::Defense) {
            continue;
        }
        let mut expected_world = initial.world.clone();
        if expected_world.queue_live_battle_move(
            encounter_id,
            encounter_generation,
            actor,
            *option,
            *instance,
            *target,
            aim.as_deref(),
        ).is_err() {
            continue;
        }
        let Some(expected_intent) = expected_world.active_encounters.iter()
            .find(|encounter| encounter.id == encounter_id)
            .and_then(|encounter| encounter.queued.iter().find(|(queued_actor, _)| *queued_actor == actor))
            .map(|(_, intent)| intent)
        else {
            continue;
        };
        let input_applied = outcomes.iter().any(|outcome| {
            outcome.order == input.order
                && outcome.stage == a2_protocol::InputStage::Applied
                && matches!(&outcome.result, Ok(Some(report)) if report.act_failures.is_empty() && report.action_failure.is_none())
        });
        let decision_applied = decisions.iter().any(|decision| {
            decision.actor == actor
                && decision.opportunity == Some(*opportunity)
                && !decision.standing
                && clean_turn_report(&decision.result)
        });
        if input_applied
            && decision_applied
            && world_has_battle_choice(
                &final_session.world,
                encounter_id,
                a2_battle::ActorId(request.actor),
                expected_intent,
            )
        {
            return Ok(());
        }
    }
    Err("no defensive battle choice from the incomplete-telegraph options was applied and recorded".into())
}

fn replay_additional_inputs(
    initial: &GameSession,
    final_session: &GameSession,
) -> Result<(Vec<a2_protocol::InputOutcome>, Vec<DecisionOutcome>), Box<dyn Error>> {
    let mut replay = initial.clone();
    for input in &final_session.input_log()[initial.input_log().len()..] {
        replay.submit_normalized(input.clone())?;
    }
    let mut outcomes = Vec::new();
    let mut decisions = Vec::new();
    loop {
        let result = replay.advance_through(final_session.now(), 1024)?;
        outcomes.extend(result.outcomes);
        decisions.extend(result.decisions);
        if !result.more_due {
            if replay.checkpoint() != final_session.checkpoint() {
                return Err("task transcript does not replay to the archived final checkpoint".into());
            }
            return Ok((outcomes, decisions));
        }
        if result.work == 0 {
            return Err("session replay made no progress while work remained".into());
        }
    }
}

fn clean_turn_report(result: &Result<a2_protocol::TurnReport, String>) -> bool {
    matches!(result, Ok(report) if report.act_failures.is_empty() && report.action_failure.is_none())
}

fn input_was_successfully_applied(
    input: &NormalizedInput,
    actor: PlayerId,
    outcomes: &[a2_protocol::InputOutcome],
    decisions: &[DecisionOutcome],
) -> bool {
    let SessionInput::Act { actor: input_actor, opportunity, .. } = &input.input else {
        return false;
    };
    *input_actor == actor
        && outcomes.iter().any(|outcome| {
            outcome.order == input.order
                && outcome.stage == a2_protocol::InputStage::Applied
                && matches!(&outcome.result, Ok(Some(report)) if report.act_failures.is_empty() && report.action_failure.is_none())
        })
        && decisions.iter().any(|decision| {
            decision.actor == actor
                && decision.opportunity == Some(*opportunity)
                && !decision.standing
                && clean_turn_report(&decision.result)
        })
}

fn world_has_battle_choice(
    world: &World,
    encounter_id: a2_sim::encounters::EncounterId,
    battle_actor: a2_battle::ActorId,
    expected: &a2_battle::ActionIntent,
) -> bool {
    world.active_encounters.iter()
        .filter(|encounter| encounter.id == encounter_id)
        .any(|encounter| {
            encounter.choices.iter().any(|(actor, intent)| *actor == battle_actor && intent == expected)
        })
        || world.fights.iter()
            .filter(|fight| fight.episode == encounter_id.episode && fight.encounter_index == encounter_id.index)
            .any(|fight| fight.choices.iter().any(|(actor, intent)| *actor == battle_actor && intent == expected))
}

fn new_actions<'a>(
    initial: &'a GameSession,
    final_session: &'a GameSession,
    actor: PlayerId,
) -> Vec<(&'a NormalizedInput, &'a Action)> {
    final_session.input_log()[initial.input_log().len()..]
        .iter()
        .filter_map(|input| match &input.input {
            SessionInput::Act { actor: input_actor, turn, .. } if *input_actor == actor => Some((input, &turn.action)),
            _ => None,
        })
        .collect()
}

fn ordinary_session(
    content: &a2_content::Content,
    battle: &a2_battle::BattlePack,
    seed: u64,
    actor: PlayerId,
) -> Result<GameSession, Box<dyn Error>> {
    let mut world = World::new(content, battle, seed);
    world.setup_external(actor, u16::try_from(actor.0)?)?;
    Ok(GameSession::new(world))
}

fn scenario_session(
    content: &a2_content::Content,
    battle: &a2_battle::BattlePack,
    scenario: &str,
    seed: u64,
    actor: PlayerId,
) -> Result<GameSession, Box<dyn Error>> {
    match scenario {
        "unknown-route" => unknown_route(content, battle, seed, actor),
        "false-rumor" => false_rumor(content, battle, seed, actor),
        "party-commitment" => party_commitment(content, battle, seed, actor),
        "forced-disconnect" => ordinary_session(content, battle, seed, actor),
        "incomplete-telegraph" => incomplete_telegraph(content, battle, seed, actor),
        scenario => Err(format!("unknown scenario {scenario}").into()),
    }
}

fn unknown_route(
    content: &a2_content::Content,
    battle: &a2_battle::BattlePack,
    seed: u64,
    actor: PlayerId,
) -> Result<GameSession, Box<dyn Error>> {
    let mut session = ordinary_session(content, battle, seed, actor)?;
    let route_kind = content
        .runtime
        .fact(FactName::Route)
        .ok_or("release has no route fact")?;
    let (hidden, explore_at) = task_hidden_route(&session, actor, route_kind)
        .ok_or("no open hidden route can be selected for the task actor")?;
    let hidden_id = hidden.id;
    session.world.players[actor.index()].body.location = explore_at;
    let known = content.edges.iter()
        .filter(|edge| edge.id != hidden_id && !edge.hidden && edge.opens == Opens::Always)
        .filter(|edge| edge.from == explore_at || edge.to == explore_at)
        .min_by_key(|edge| edge.id)
        .ok_or("task route endpoint has no known open route")?;
    session.world.players[actor.index()].map.stand_in(explore_at);
    session.world.players[actor.index()].map.draw(known.id, true);
    Ok(session)
}

fn task_hidden_route(
    session: &GameSession,
    actor: PlayerId,
    route_kind: FactKindId,
) -> Option<(&a2_content::EdgeDef, LocationId)> {
    let world = &session.world;
    let map = &world.players[actor.index()].map;
    let candidates: Vec<_> = world.content.edges.iter().filter(|edge| {
        let keys = [
            a2_sim::FactKey { kind: route_kind, a: u32::from(edge.from.0), b: u32::from(edge.to.0) },
            a2_sim::FactKey { kind: route_kind, a: u32::from(edge.to.0), b: u32::from(edge.from.0) },
        ];
        edge.hidden
            && !world.content.is_retired(edge.id)
            && world.truth(&keys[0]).is_some()
            && !map.has_way(edge.id)
            && keys.into_iter().all(|key| world.players[actor.index()].beliefs.binary_search_by_key(&key, |belief| belief.key).is_err())
    }).filter_map(|edge| {
        [edge.from, edge.to].into_iter()
            .filter(|place| {
                let location = &world.content.locations[place.index()];
                !location.safe
                    && matches!(location.kind, a2_content::LocationKind::Field | a2_content::LocationKind::Labyrinth)
                    && world.content.edges.iter().any(|known| {
                        known.id != edge.id
                            && !known.hidden
                            && known.opens == Opens::Always
                            && (known.from == *place || known.to == *place)
                    })
            })
            .min()
            .map(|place| (edge, place))
    }).collect();
    candidates.iter().copied()
        .filter(|(_, place)| candidates.iter().filter(|(edge, _)| edge.from == *place || edge.to == *place).count() == 1)
        .min_by_key(|(edge, place)| (edge.difficulty, edge.id, *place))
}

fn false_rumor(
    content: &a2_content::Content,
    battle: &a2_battle::BattlePack,
    seed: u64,
    actor: PlayerId,
) -> Result<GameSession, Box<dyn Error>> {
    let mut session = ordinary_session(content, battle, seed, actor)?;
    let danger_kind = content
        .runtime
        .fact(FactName::ZoneDanger)
        .ok_or("release has no zone-danger fact")?;
    let location = content.locations.iter()
        .filter(|location| {
            !location.safe
                && matches!(location.kind, a2_content::LocationKind::Field | a2_content::LocationKind::Labyrinth)
                && session.world.truth(&a2_sim::FactKey {
                    kind: danger_kind,
                    a: u32::from(location.id.0),
                    b: 0,
                }).is_some()
        })
        .min_by_key(|location| (location.encounters_per_hour, location.id))
        .ok_or("release has no field where zone danger can be disproved")?
        .id;
    session.world.players[actor.index()].body.location = location;
    let key = a2_sim::FactKey {
        kind: danger_kind,
        a: u32::from(location.0),
        b: 0,
    };
    let truth = session.world.truth(&key).ok_or("starting location has no danger truth")?;
    let false_value = if truth == 0 { 1 } else { 0 };
    let speaker = PlayerId((actor.0 + 1) % u32::from(content.population.count));
    let belief = Belief {
        learned_event: None,
        origin: None,
        evidence: Default::default(),
        key,
        value: false_value,
        confidence: Permille::new(750),
        source: Source::Told(speaker),
        hops: 1,
        learned: session.world.time,
        contested: false,
    };
    let beliefs = &mut session.world.players[actor.index()].beliefs;
    match beliefs.binary_search_by_key(&key, |held| held.key) {
        Ok(index) => beliefs[index] = belief,
        Err(index) => beliefs.insert(index, belief),
    }
    Ok(session)
}

fn party_commitment(
    content: &a2_content::Content,
    battle: &a2_battle::BattlePack,
    seed: u64,
    actor: PlayerId,
) -> Result<GameSession, Box<dyn Error>> {
    let mut world = World::new(content, battle, seed);
    let proposer = PlayerId((actor.0 + 1) % u32::from(content.population.count));
    world.setup_external(actor, u16::try_from(actor.0)?)?;
    let report = world.apply(proposer, Turn {
        acts: vec![Act::Propose { to: actor, proposal: Proposal::PartyInvite, via: None }],
        action: Action::Wait { minutes: 1 },
    });
    if report.action_failure.is_some() || report.act_failures.iter().any(|(index, _)| *index == 0) {
        return Err("release could not create a valid party invitation".into());
    }
    Ok(GameSession::new(world))
}

fn incomplete_telegraph(
    content: &a2_content::Content,
    battle: &a2_battle::BattlePack,
    seed: u64,
    actor: PlayerId,
) -> Result<GameSession, Box<dyn Error>> {
    let mut world = World::new(content, battle, seed);
    world.setup_external(actor, u16::try_from(actor.0)?)?;
    let telegraph_monster = content.monsters.iter().find(|monster| monster.name == "Jagged Worm")
        .ok_or("release has no authored staged-telegraph creature")?;
    let destination = content.locations.iter()
        .filter(|location| !location.safe && location.encounters_per_hour > 0)
        .filter(|location| location.encounter_table.is_some_and(|table| {
            content.encounter_tables[table.index()].groups.iter().any(|group| group.monster == telegraph_monster.id)
        }))
        .min_by_key(|location| (location.encounters_per_hour, location.id))
        .ok_or("release has no unsafe encounter location")?;
    world.players[actor.index()].body.location = destination.id;
    let technique_kind = content.runtime.fact(FactName::MonsterTechnique).ok_or("release has no monster-technique fact")?;
    let table = &content.encounter_tables[destination.encounter_table.expect("selected location has encounters").index()];
    let speaker = PlayerId((actor.0 + 1) % u32::from(content.population.count));
    for monster in table.groups.iter().map(|group| group.monster) {
        let key = a2_sim::FactKey { kind: technique_kind, a: u32::from(monster.0), b: 0 };
        let belief = Belief {
            learned_event: None,
            origin: None,
            evidence: Default::default(),
            key,
            value: 1,
            confidence: Permille::ONE,
            source: Source::Told(speaker),
            hops: 1,
            learned: world.time,
            contested: false,
        };
        let beliefs = &mut world.players[actor.index()].beliefs;
        match beliefs.binary_search_by_key(&key, |held| held.key) {
            Ok(index) => beliefs[index] = belief,
            Err(index) => beliefs.insert(index, belief),
        }
    }
    world.players[actor.index()].policy.fights = a2_protocol::FightMode::ByHand;
    world.players[actor.index()].policy.encounters = a2_protocol::EncounterPolicy::AlwaysFight;
    world.live_encounters = true;
    let report = world.apply(actor, Turn { acts: Vec::new(), action: Action::Hunt { hours: 1 } });
    if let Some(failure) = report.action_failure {
        return Err(format!("fixture actor could not start the authored hunt: {failure:?}").into());
    }
    let initial = SimInstant::from(world.time);
    let admitted = world.advance_encounters_through(initial, 1)?;
    if admitted != 1 || world.active_encounters.is_empty() {
        return Err("authored hunt did not admit a live encounter".into());
    }
    for _ in 0..512 {
        if let Some((_, _, request)) = world.live_battle_request(actor)? {
            let incomplete = request.intents.iter().any(|intent| intent.ability.is_none() || intent.lands_in.is_none());
            let defensive = request.options.iter().any(|option| world.battle.abilities.iter().any(|ability| {
                ability.name == option.ability
                    && ability.intents.contains(&a2_battle::pack::IntentKind::Defense)
            }));
            if incomplete && defensive {
                world.validate_invariants()?;
                return Ok(GameSession::new(world));
            }
        }
        let Some(next) = world.next_encounter_instant() else { break; };
        if world.advance_encounters_through(next, 1)? == 0 {
            return Err("authored encounter fixture made no progress toward an incomplete telegraph".into());
        }
    }
    Err("authored encounter did not offer an incomplete telegraph with a defensive response".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incomplete_telegraph_checker_rejects_unapplied_defensive_choices() {
        let release_path = env::var_os("AINCRADBENCH_RELEASE")
            .expect("AINCRADBENCH_RELEASE must name the matching built release");
        let release = load(&PathBuf::from(release_path), &EngineDescriptor::current()).unwrap();
        let content = release.packs().content();
        let battle = release.packs().battle();
        let actor = PlayerId(0);
        let initial = incomplete_telegraph(content, battle, 6103, actor).unwrap();
        let (encounter_id, encounter_generation, request) = initial.world.live_battle_request(actor).unwrap().unwrap();
        let (option_index, option) = request.options.iter().enumerate().find(|(_, option)| {
            initial.world.battle.abilities.iter().any(|ability| {
                ability.name == option.ability
                    && ability.intents.contains(&a2_battle::pack::IntentKind::Defense)
            })
        }).expect("the authored request must offer a defensive response");
        let instance = option.sources.first().expect("defensive response must have a source").instance;
        let target = request.target_groups[option.target_group as usize]
            .first()
            .expect("defensive response must have an offered target")
            .actor;
        for invalid in [InvalidBattleChoice::Instance, InvalidBattleChoice::Target] {
            let mut final_session = initial.clone();
            let at = initial.now();
            final_session.submit_normalized(NormalizedInput {
                at,
                order: 1,
                after: 0,
                input: SessionInput::TakeControl {
                    actor,
                    generation: AuthorityGeneration(1),
                },
            }).unwrap();
            let bootstrap = final_session.advance_through(at, 1).unwrap();
            assert!(bootstrap.outcomes.iter().any(|outcome| {
                outcome.order == 1 && outcome.stage == a2_protocol::InputStage::Applied
            }));
            let opportunity = final_session.slots().into_iter().find_map(|slot| {
                let context = slot.opportunity.encounter.as_ref()?;
                (slot.opportunity.actor == actor
                    && context.episode == encounter_id.episode
                    && context.index == encounter_id.index
                    && context.generation == encounter_generation)
                    .then_some(slot.opportunity.id)
            }).expect("control bootstrap must retain the initial battle opportunity");
            let (instance, target) = match invalid {
                InvalidBattleChoice::Instance => (u32::MAX, target),
                InvalidBattleChoice::Target => (instance, Some(u16::MAX)),
            };
            final_session.submit_normalized(NormalizedInput {
                at,
                order: 2,
                after: final_session.position(),
                input: SessionInput::Act {
                    actor,
                    generation: AuthorityGeneration(1),
                    opportunity,
                    turn: Turn {
                        acts: Vec::new(),
                        action: Action::BattleMove {
                            option: u32::try_from(option_index).unwrap(),
                            instance,
                            target,
                            aim: None,
                        },
                    },
                },
            }).unwrap();
            let horizon = at.checked_add_millis(30_000).unwrap();
            loop {
                let result = final_session.advance_through(horizon, 256).unwrap();
                if !result.more_due {
                    break;
                }
                assert_ne!(result.work, 0, "invalid-choice replay must make progress");
            }
            let (outcomes, decisions) = replay_additional_inputs(&initial, &final_session).unwrap();
            assert!(outcomes.iter().any(|outcome| {
                outcome.order == 2
                    && outcome.stage == a2_protocol::InputStage::Rejected
                    && outcome.result.is_err()
            }));
            assert!(decisions.iter().any(|decision| {
                decision.opportunity == Some(opportunity)
                    && !decision.standing
                    && decision.result.is_err()
            }));
            assert!(check_incomplete_telegraph(&initial, &final_session, actor).is_err());
        }
    }

    #[test]
    fn incomplete_telegraph_checker_accepts_a_committed_defensive_choice() {
        let release_path = env::var_os("AINCRADBENCH_RELEASE")
            .expect("AINCRADBENCH_RELEASE must name the matching built release");
        let release = load(&PathBuf::from(release_path), &EngineDescriptor::current()).unwrap();
        let content = release.packs().content();
        let battle = release.packs().battle();
        let actor = PlayerId(0);
        let initial = incomplete_telegraph(content, battle, 6103, actor).unwrap();
        let (encounter_id, encounter_generation, request) = initial.world.live_battle_request(actor).unwrap().unwrap();
        let (option_index, option) = request.options.iter().enumerate().find(|(_, option)| {
            initial.world.battle.abilities.iter().any(|ability| {
                ability.name == option.ability
                    && ability.intents.contains(&a2_battle::pack::IntentKind::Defense)
            })
        }).expect("the authored request must offer a defensive response");
        let instance = option.sources.first().expect("defensive response must have a source").instance;
        let target = request.target_groups[option.target_group as usize]
            .first()
            .expect("defensive response must have an offered target")
            .actor;
        let at = initial.now();
        let mut final_session = initial.clone();
        final_session.submit_normalized(NormalizedInput {
            at,
            order: 1,
            after: initial.position(),
            input: SessionInput::TakeControl {
                actor,
                generation: AuthorityGeneration(1),
            },
        }).unwrap();
        let bootstrap = final_session.advance_through(at, 1024).unwrap();
        assert!(!bootstrap.more_due);
        let opportunity = final_session.slots().into_iter().find_map(|slot| {
            let context = slot.opportunity.encounter.as_ref()?;
            (slot.opportunity.actor == actor
                && context.episode == encounter_id.episode
                && context.index == encounter_id.index
                && context.generation == encounter_generation)
                .then_some(slot.opportunity.id)
        }).expect("control bootstrap must retain the initial battle opportunity");
        final_session.submit_normalized(NormalizedInput {
            at,
            order: 2,
            after: final_session.position(),
            input: SessionInput::Act {
                actor,
                generation: AuthorityGeneration(1),
                opportunity,
                turn: Turn {
                    acts: Vec::new(),
                    action: Action::BattleMove {
                        option: u32::try_from(option_index).unwrap(),
                        instance,
                        target,
                        aim: None,
                    },
                },
            },
        }).unwrap();
        let horizon = at.checked_add_millis(30_000).unwrap();
        loop {
            let result = final_session.advance_through(horizon, 256).unwrap();
            if !result.more_due {
                break;
            }
            assert_ne!(result.work, 0, "defensive-choice replay must make progress");
        }
        check_incomplete_telegraph(&initial, &final_session, actor).unwrap();
    }

    #[derive(Clone, Copy)]
    enum InvalidBattleChoice {
        Instance,
        Target,
    }
}


