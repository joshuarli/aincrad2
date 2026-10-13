//! The `session` domain compares GameSession ingress, paused work budgets and restore.
//! The world projection is held fixed: this domain never claims a model for agent,
//! scheduler, standing-plan, or retained-encounter execution.

use a2_base::SimTime;
use a2_protocol::{NormalizedInput, SessionInput};
use a2_runtime::{GameSession, SimInstant};

use crate::driver::{Driver, FieldCoverage, FieldStatus, Random, StartError, Stepped};
use crate::ops::world::{fresh, members, n, obj, schema_of, small, s, unsupported, wire};
use crate::wire::{ErrorCode, Json, ResultClass, keys_exact};

const PARAMS_SCHEMA: &str = "session.params/1";
const STATE_SCHEMA: &str = "session/1";

pub struct SessionDomain;
pub static DRIVER: SessionDomain = SessionDomain;

pub struct State {
    game: GameSession,
    players: usize,
    world: Json,
}

fn value_to_json(value: serde_json::Value) -> Json {
    match value {
        serde_json::Value::Null => Json::Null,
        serde_json::Value::Bool(value) => Json::Bool(value),
        serde_json::Value::Number(value) => Json::Num(value.to_string()),
        serde_json::Value::String(value) => Json::Str(value),
        serde_json::Value::Array(values) => Json::Arr(values.into_iter().map(value_to_json).collect()),
        serde_json::Value::Object(values) => {
            let mut members: Vec<_> = values.into_iter().map(|(key, value)| (key, value_to_json(value))).collect();
            members.sort_by(|a, b| a.0.cmp(&b.0));
            Json::Obj(members)
        }
    }
}

fn json_to_value(value: &Json) -> Result<serde_json::Value, ErrorCode> {
    Ok(match value {
        Json::Null => serde_json::Value::Null,
        Json::Bool(value) => serde_json::Value::Bool(*value),
        Json::Num(value) => serde_json::from_str(value).map_err(|_| ErrorCode::MalformedNumber)?,
        Json::Str(value) => serde_json::Value::String(value.clone()),
        Json::Arr(values) => serde_json::Value::Array(values.iter().map(json_to_value).collect::<Result<_, _>>()?),
        Json::Obj(values) => {
            let mut out = serde_json::Map::new();
            for (key, value) in values {
                out.insert(key.clone(), json_to_value(value)?);
            }
            serde_json::Value::Object(out)
        }
    })
}

fn serialized<T: serde::Serialize>(value: &T) -> Json {
    value_to_json(serde_json::to_value(value).expect("session projection types serialize"))
}

fn field<'a>(members: &'a [(String, Json)], key: &str) -> Result<&'a Json, ErrorCode> {
    members.iter().find(|(name, _)| name == key).map(|(_, value)| value).ok_or(ErrorCode::MissingKey)
}

fn instant(minute: u32, millis: u16) -> Json {
    obj(vec![("minute", n(minute)), ("subminute_millis", n(millis))])
}

fn project(state: &State) -> Json {
    let game = &state.game;
    let controls = game.controls().into_iter().map(|control| {
        obj(vec![
            ("active", Json::Bool(control.active)),
            ("generation", n(control.generation.0)),
            ("plan", control.plan.as_ref().map(serialized).unwrap_or(Json::Null)),
            ("resource_spent", serialized(&control.resource_spent)),
            ("spent", n(control.spent)),
        ])
    }).collect();
    let observed_debits = Json::Arr(game.observed_debits().iter().map(n).collect());
    obj(vec![
        ("controls", Json::Arr(controls)),
        ("decisions", serialized(&game.decisions())),
        ("encounter_resources", Json::Arr(Vec::new())),
        ("input_log", serialized(&game.input_log())),
        ("last_order", n(game.last_order())),
        ("next_opportunity", n(game.next_opportunity())),
        ("now", instant(game.now().minute.0, game.now().subminute_millis)),
        ("observed_debits", observed_debits),
        ("paused", Json::Bool(game.is_paused())),
        ("pending_inputs", serialized(&game.pending_inputs())),
        ("players", n(state.players)),
        ("position", n(game.position())),
        ("schema", s(STATE_SCHEMA)),
        ("slots", Json::Arr(Vec::new())),
        ("turns", Json::Arr(Vec::new())),
        ("world", state.world.clone()),
        ("world_live_encounters", Json::Bool(game.world.live_encounters)),
    ])
}

fn refused(class: &str) -> ResultClass {
    ResultClass::Refused(class.to_string())
}

impl Driver for SessionDomain {
    type State = State;

    fn name(&self) -> &'static str { "session" }

    fn fields(&self) -> Vec<FieldCoverage> {
        let p = |field, key| FieldCoverage { field, status: FieldStatus::Projected(key) };
        vec![
            p("GameSession.now", "now"), p("GameSession.controls", "controls"),
            p("GameSession.observed_debits", "observed_debits"), p("GameSession.slots", "slots"),
            p("GameSession.turns", "turns"), p("GameSession.pending_inputs", "pending_inputs"),
            p("GameSession.input_log", "input_log"), p("GameSession.encounter_resources", "encounter_resources"),
            p("GameSession.decisions", "decisions"), p("GameSession.next_opportunity", "next_opportunity"),
            p("GameSession.last_order", "last_order"), p("GameSession.position", "position"),
            p("GameSession.paused", "paused"), p("GameSession.world", "world"),
            p("World.live_encounters", "world_live_encounters"),
        ]
    }

    fn init(&self, params: &Json) -> Result<State, StartError> {
        let ms = members(params).map_err(wire)?;
        if schema_of(ms).map_err(wire)? != PARAMS_SCHEMA { return Err(unsupported("schema-version")); }
        keys_exact(ms, &["players", "schema", "world"]).map_err(wire)?;
        let players = small(field(ms, "players").map_err(wire)?).map_err(wire)? as usize;
        if !(2..=8).contains(&players) { return Err(unsupported("population-size")); }
        let world = crate::ops::time::project(&fresh(players));
        if *field(ms, "world").map_err(wire)? != world { return Err(unsupported("world-binding")); }
        let game = GameSession::new(fresh(players));
        let state = State { game, players, world };
        if !state.game.controls().iter().all(|control| !control.active)
            || !state.game.slots().is_empty() || state.game.world.live_encounters == false
        {
            return Err(unsupported("initial-session-shape"));
        }
        Ok(state)
    }

    fn load(&self, projection: &Json) -> Result<State, StartError> {
        let ms = members(projection).map_err(wire)?;
        if schema_of(ms).map_err(wire)? != STATE_SCHEMA { return Err(unsupported("schema-version")); }
        keys_exact(ms, &["controls", "decisions", "encounter_resources", "input_log", "last_order", "next_opportunity", "now", "observed_debits", "paused", "pending_inputs", "players", "position", "schema", "slots", "turns", "world", "world_live_encounters"]).map_err(wire)?;
        let players = small(field(ms, "players").map_err(wire)?).map_err(wire)? as usize;
        if !(2..=8).contains(&players) { return Err(unsupported("population-size")); }
        let world = crate::ops::time::project(&fresh(players));
        if *field(ms, "world").map_err(wire)? != world { return Err(unsupported("world-binding")); }
        let log: Vec<NormalizedInput> = serde_json::from_value(json_to_value(field(ms, "input_log").map_err(wire)?).map_err(wire)?)
            .map_err(|_| wire(ErrorCode::WrongType))?;
        let pending: Vec<NormalizedInput> = serde_json::from_value(json_to_value(field(ms, "pending_inputs").map_err(wire)?).map_err(wire)?)
            .map_err(|_| wire(ErrorCode::WrongType))?;
        if pending.len() > log.len() { return Err(wire(ErrorCode::OutOfRange)); }
        if log.iter().any(|input| input.at != SimInstant::ZERO || !matches!(input.input, SessionInput::Pause { paused: true })) {
            return Err(unsupported("non-paused-session-input"));
        }
        let mut game = GameSession::new(fresh(players));
        for input in &log { game.submit_normalized(input.clone()).map_err(|_| wire(ErrorCode::OutOfRange))?; }
        let processed = log.len() - pending.len();
        for _ in 0..processed {
            let progress = game.advance_through(SimInstant::ZERO, 1).map_err(|_| wire(ErrorCode::OutOfRange))?;
            if progress.work != 1 { return Err(wire(ErrorCode::OutOfRange)); }
        }
        let state = State { game, players, world };
        if project(&state) != *projection { return Err(wire(ErrorCode::OutOfRange)); }
        Ok(state)
    }

    fn project(&self, state: &State) -> Json { project(state) }

    fn validity(&self, state: &State) -> Result<(), String> {
        if state.game.world.live_encounters && state.game.controls().iter().all(|control| !control.active)
            && state.game.slots().is_empty() && state.game.turns().is_empty()
        { Ok(()) } else { Err("outside-paused-session-slice".into()) }
    }

    fn step(&self, state: &mut State, input: &Json, _random: &mut Random) -> Result<Stepped, ErrorCode> {
        let ms = members(input)?;
        if ms.len() != 1 { return Err(ErrorCode::WrongType); }
        let (name, body) = &ms[0];
        let args = members(body)?;
        let result = match name.as_str() {
            "submit-pause" => {
                keys_exact(args, &["after", "at", "order", "paused"])?;
                let at = members(field(args, "at")?)?;
                keys_exact(at, &["minute", "subminute_millis"])?;
                let input = NormalizedInput {
                    after: small(field(args, "after")?)?,
                    at: SimInstant { minute: SimTime(small(field(at, "minute")? )?), subminute_millis: u16::try_from(small(field(at, "subminute_millis")? )?).map_err(|_| ErrorCode::OutOfRange)? },
                    order: small(field(args, "order")?)?,
                    input: SessionInput::Pause { paused: matches!(field(args, "paused")?, Json::Bool(true)) },
                };
                if !matches!(field(args, "paused")?, Json::Bool(_)) { return Err(ErrorCode::WrongType); }
                match state.game.submit_normalized(input) {
                    Ok(()) => ResultClass::Applied(obj(Vec::new())),
                    Err(_) => refused("invalid-params"),
                }
            }
            "advance" => {
                keys_exact(args, &["budget", "horizon"])?;
                let horizon = members(field(args, "horizon")?)?;
                keys_exact(horizon, &["minute", "subminute_millis"])?;
                let horizon = SimInstant { minute: SimTime(small(field(horizon, "minute")? )?), subminute_millis: u16::try_from(small(field(horizon, "subminute_millis")? )?).map_err(|_| ErrorCode::OutOfRange)? };
                let budget = small(field(args, "budget")?)?;
                match state.game.advance_through(horizon, budget) {
                    Ok(progress) => ResultClass::Applied(obj(vec![
                        ("more_due", Json::Bool(progress.more_due)), ("now", instant(progress.now.minute.0, progress.now.subminute_millis)), ("work", n(progress.work)),
                    ])),
                    Err(_) => refused("invalid-params"),
                }
            }
            "checkpoint-restore" => {
                keys_exact(args, &[])?;
                let bytes = state.game.checkpoint();
                match GameSession::restore(&state.game.world.content, &state.game.world.battle, &bytes) {
                    Ok(restored) => { state.game = restored; ResultClass::Applied(obj(Vec::new())) }
                    Err(_) => refused("invalid-checkpoint"),
                }
            }
            _ => return Err(ErrorCode::UnknownOp),
        };
        Ok(Stepped { input: input.clone(), result, events: Vec::new() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(players: usize) -> Json {
        obj(vec![
            ("players", n(players)),
            ("schema", s(PARAMS_SCHEMA)),
            ("world", crate::ops::time::project(&fresh(players))),
        ])
    }

    fn submit_pause(state: &mut State, order: u32) {
        let input = obj(vec![("submit-pause", obj(vec![
            ("after", n(0)),
            ("at", instant(0, 0)),
            ("order", n(order)),
            ("paused", Json::Bool(true)),
        ]))]);
        let mut random = Random::new(&[]);
        let stepped = DRIVER.step(state, &input, &mut random).unwrap();
        assert!(matches!(stepped.result, ResultClass::Applied(_)));
    }

    fn advance(state: &mut State, budget: u32) {
        let input = obj(vec![("advance", obj(vec![
            ("budget", n(budget)),
            ("horizon", instant(0, 0)),
        ]))]);
        let mut random = Random::new(&[]);
        let stepped = DRIVER.step(state, &input, &mut random).unwrap();
        assert!(matches!(stepped.result, ResultClass::Applied(_)));
    }

    #[test]
    fn paused_inputs_keep_projection_across_budget_partition_and_checkpoint_restore() {
        let mut partitioned = DRIVER.init(&params(2)).unwrap();
        let mut combined = DRIVER.init(&params(2)).unwrap();
        for state in [&mut partitioned, &mut combined] {
            submit_pause(state, 1);
            submit_pause(state, 2);
        }

        advance(&mut partitioned, 1);
        let restore = obj(vec![("checkpoint-restore", obj(Vec::new()))]);
        let mut random = Random::new(&[]);
        let restored = DRIVER.step(&mut partitioned, &restore, &mut random).unwrap();
        assert!(matches!(restored.result, ResultClass::Applied(_)));
        let checkpoint_state = DRIVER.project(&partitioned);
        let reloaded = DRIVER.load(&checkpoint_state).unwrap();
        assert_eq!(DRIVER.project(&reloaded), checkpoint_state);

        advance(&mut partitioned, 1);
        advance(&mut combined, 2);
        assert_eq!(DRIVER.project(&partitioned), DRIVER.project(&combined));
        assert!(partitioned.game.is_paused());
        assert_eq!(partitioned.game.position(), 2);
        assert_eq!(partitioned.game.input_log().len(), 2);
        assert!(partitioned.game.pending_inputs().is_empty());
    }
}
