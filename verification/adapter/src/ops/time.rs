//! The `time` domain: the world scheduler driven through `World::run_until`,
//! `advance_bounded`, `advance_until_external`, `submit_external` and
//! `snapshot`/`restore`, over small worlds whose people are all decided from outside.
//! It calls production for every result; the Lean model in `Aincrad/Time` is the oracle.

use a2_base::SimTime;
use a2_base::ids::PlayerId;
use a2_protocol::{Action, Turn};
use a2_sim::EventKind;
use a2_sim::World;

use crate::driver::{Driver, FieldCoverage, FieldStatus, Random, StartError, Stepped};
use crate::ops::world::{array, fresh, members, n, obj, opt, s, schema_of, small, unsupported, wire};
use crate::wire::{ErrorCode, Json, ResultClass, keys_exact};

const PARAMS_SCHEMA: &str = "time.params/1";
const STATE_SCHEMA: &str = "time/1";
/// The decision guard's allowance per person per minute (a literal in the scheduler).
const DECISIONS_EACH: u32 = 64;
const NO_HORIZON: u32 = u32::MAX;

pub struct TimeDomain;

pub static DRIVER: TimeDomain = TimeDomain;

fn rules_json(w: &World) -> Json {
    use a2_content::runtime::VerbName;
    let (wait_min, wait_max) = w
        .content
        .runtime
        .verb(VerbName::Wait)
        .map(|k| &w.content.verbs[k.index()])
        .map_or((1, 1), |v| (u32::from(v.min_minutes), u32::from(v.max_minutes)));
    obj(vec![
        ("decisions_each", n(DECISIONS_EACH)),
        ("episode_cap", n(w.content.tuning.max_episode_minutes)),
        ("rejected_wait", n(w.content.world_physics.rejected_turn_wait_minutes)),
        ("wait_max", n(wait_max)),
        ("wait_min", n(wait_min)),
    ])
}

fn entry(at: u32, seq: u64, kind: &EventKind) -> Json {
    match kind {
        EventKind::Wake { player, generation } => obj(vec![
            ("due", n(at)),
            ("generation", n(generation)),
            ("kind", s("wake")),
            ("player", n(player.0)),
            ("seq", n(seq)),
        ]),
        EventKind::DayStart => obj(vec![("due", n(at)), ("kind", s("day-start")), ("seq", n(seq))]),
        EventKind::ConditionEnd { player, condition, until } => obj(vec![
            ("condition", n(condition.0)),
            ("due", n(at)),
            ("ends", n(until.0)),
            ("kind", s("condition-end")),
            ("player", n(player.0)),
            ("seq", n(seq)),
        ]),
        other => {
            let debug = format!("{other:?}");
            let name = debug.split(|c: char| !c.is_alphanumeric()).next().unwrap_or("").to_string();
            obj(vec![("due", n(at)), ("kind", s("other")), ("name", s(name)), ("seq", n(seq))])
        }
    }
}

pub(crate) fn project(w: &World) -> Json {
    let players: Vec<Json> = w
        .players
        .iter()
        .map(|p| {
            obj(vec![
                ("alive", Json::Bool(p.is_alive())),
                (
                    "episode",
                    opt(p.activity.as_ref().map(|a| obj(vec![("ends", n(a.ends.0)), ("id", n(a.id.0))]))),
                ),
                ("wake_gen", n(p.wake_gen)),
            ])
        })
        .collect();
    let queue: Vec<Json> = w.queue.iter().map(|((at, seq), kind)| entry(at.0, *seq, kind)).collect();
    obj(vec![
        ("decided", n(w.scheduler_decided)),
        ("decisions", Json::Arr(w.decision_queue.iter().map(|p| n(p.0)).collect())),
        ("ended", Json::Bool(w.ended.is_some())),
        ("minute", n(w.scheduler_minute.0)),
        ("next_episode", n(w.next_episode)),
        (
            "pending",
            opt(w
                .pending
                .as_ref()
                .map(|p| obj(vec![("attempt", n(p.attempt)), ("player", n(p.player.0)), ("seq", n(p.seq))]))),
        ),
        ("players", Json::Arr(players)),
        ("queue", Json::Arr(queue)),
        ("rules", rules_json(w)),
        ("schema", s(STATE_SCHEMA)),
        ("seq", n(w.seq)),
        ("time", n(w.time.0)),
    ])
}

fn external_world(players: usize) -> World {
    let mut w = fresh(players);
    for p in 0..players {
        w.setup_external(PlayerId(u32::try_from(p).expect("small")), u16::try_from(p).expect("small"))
            .expect("a fresh person can be decided from outside");
    }
    w
}

/// The entries a projection's queue lists, as `(due, seq, kind)`.
fn queue_of(rows: &[Json]) -> Result<Vec<(u32, u64, EventKind)>, StartError> {
    let mut out = Vec::new();
    for row in rows {
        let r = members(row).map_err(wire)?;
        let kind = match r.iter().find(|(k, _)| k == "kind").map(|(_, v)| v) {
            Some(Json::Str(k)) => k.as_str(),
            _ => return Err(wire(ErrorCode::WrongType)),
        };
        let get = |key: &str| -> Result<u32, StartError> {
            r.iter().find(|(k, _)| k == key).map(|(_, v)| small(v).map_err(wire)).unwrap_or(Err(wire(ErrorCode::MissingKey)))
        };
        let (due, seq) = (get("due")?, u64::from(get("seq")?));
        let event = match kind {
            "wake" => {
                keys_exact(r, &["due", "generation", "kind", "player", "seq"]).map_err(wire)?;
                EventKind::Wake { player: PlayerId(get("player")?), generation: get("generation")? }
            }
            "day-start" => {
                keys_exact(r, &["due", "kind", "seq"]).map_err(wire)?;
                EventKind::DayStart
            }
            "condition-end" => {
                keys_exact(r, &["condition", "due", "ends", "kind", "player", "seq"]).map_err(wire)?;
                EventKind::ConditionEnd {
                    player: PlayerId(get("player")?),
                    condition: a2_base::ids::ConditionId(u16::try_from(get("condition")?).map_err(|_| wire(ErrorCode::OutOfRange))?),
                    until: SimTime(get("ends")?),
                }
            }
            _ => return Err(unsupported("event-kind")),
        };
        out.push((due, seq, event));
    }
    Ok(out)
}

fn build(
    players: usize,
    time: u32,
    seq: u64,
    queue: Vec<(u32, u64, EventKind)>,
    decisions: Vec<PlayerId>,
) -> World {
    let mut w = external_world(players);
    w.queue.clear();
    for (due, key, kind) in queue {
        w.queue.insert((SimTime(due), key), kind);
    }
    w.seq = seq;
    w.decision_queue = decisions;
    w.time = SimTime(time);
    w
}

impl Driver for TimeDomain {
    type State = World;

    fn name(&self) -> &'static str {
        "time"
    }

    fn fields(&self) -> Vec<FieldCoverage> {
        let p = |field: &'static str, key: &'static str| FieldCoverage { field, status: FieldStatus::Projected(key) };
        vec![
            p("World.time", "time"),
            p("World.seq", "seq"),
            p("World.queue", "queue"),
            p("World.decision_queue", "decisions"),
            p("World.pending", "pending"),
            p("PendingDecision.attempt", "pending"),
            p("PendingDecision.player", "pending"),
            p("PendingDecision.seq", "pending"),
            p("World.scheduler_minute", "minute"),
            p("World.scheduler_decided", "decided"),
            p("World.next_episode", "next_episode"),
            p("World.ended", "ended"),
            p("Player.wake_gen", "players"),
            p("Player.activity", "players"),
            p("Player.life", "players"),
            p("World.content", "rules"),
        ]
    }

    fn init(&self, params: &Json) -> Result<World, StartError> {
        let ms = members(params).map_err(wire)?;
        if schema_of(ms).map_err(wire)? != PARAMS_SCHEMA {
            return Err(unsupported("schema-version"));
        }
        keys_exact(ms, &["dead", "decisions", "players", "queue", "rules", "schema", "seq"]).map_err(wire)?;
        let count = small(&ms[2].1).map_err(wire)? as usize;
        if !(2..=8).contains(&count) {
            return Err(unsupported("population-size"));
        }
        let base = external_world(count);
        if ms[4].1 != rules_json(&base) {
            return Err(unsupported("content-binding"));
        }
        let queue = queue_of(array(&ms[3].1).map_err(wire)?)?;
        // The pack's own scheduling comes with the world; the recipe restates it and must agree.
        let made: Vec<(u32, u64, EventKind)> =
            base.queue.iter().map(|((at, seq), kind)| (at.0, *seq, kind.clone())).collect();
        let mut stated: Vec<_> = queue.iter().filter(|(_, seq, _)| *seq <= base.seq).cloned().collect();
        stated.sort_by_key(|(due, seq, _)| (*due, *seq));
        if made != stated {
            return Err(unsupported("content-binding"));
        }
        let seq = u64::from(small(&ms[6].1).map_err(wire)?);
        let decisions = array(&ms[1].1)
            .map_err(wire)?
            .iter()
            .map(|p| small(p).map(PlayerId))
            .collect::<Result<Vec<_>, _>>()
            .map_err(wire)?;
        let mut w = build(count, 0, seq, queue, decisions);
        for dead in array(&ms[0].1).map_err(wire)? {
            let p = &mut w.players[small(dead).map_err(wire)? as usize];
            p.life = a2_sim::state::Life::Dead { at: SimTime(0), event: a2_base::ids::EventId(0) };
            p.body.hp = 0;
        }
        Ok(w)
    }

    fn load(&self, projection: &Json) -> Result<World, StartError> {
        let ms = members(projection).map_err(wire)?;
        if schema_of(ms).map_err(wire)? != STATE_SCHEMA {
            return Err(unsupported("schema-version"));
        }
        keys_exact(
            ms,
            &["decided", "decisions", "ended", "minute", "next_episode", "pending", "players", "queue", "rules", "schema", "seq", "time"],
        )
        .map_err(wire)?;
        let rows = array(&ms[6].1).map_err(wire)?;
        if !(2..=8).contains(&rows.len()) {
            return Err(unsupported("population-size"));
        }
        let base = external_world(rows.len());
        if ms[8].1 != rules_json(&base) {
            return Err(unsupported("content-binding"));
        }
        let queue = queue_of(array(&ms[7].1).map_err(wire)?)?;
        let decisions = array(&ms[1].1)
            .map_err(wire)?
            .iter()
            .map(|p| small(p).map(PlayerId))
            .collect::<Result<Vec<_>, _>>()
            .map_err(wire)?;
        let mut w = build(rows.len(), small(&ms[11].1).map_err(wire)?, u64::from(small(&ms[10].1).map_err(wire)?), queue, decisions);
        w.scheduler_decided = small(&ms[0].1).map_err(wire)?;
        w.scheduler_minute = SimTime(small(&ms[3].1).map_err(wire)?);
        w.next_episode = small(&ms[4].1).map_err(wire)?;
        if matches!(ms[2].1, Json::Bool(true)) {
            return Err(unsupported("ended-run"));
        }
        w.pending = match &ms[5].1 {
            Json::Null => None,
            other => {
                let pm = members(other).map_err(wire)?;
                keys_exact(pm, &["attempt", "player", "seq"]).map_err(wire)?;
                Some(a2_sim::world::PendingDecision {
                    player: PlayerId(small(&pm[1].1).map_err(wire)?),
                    seq: u64::from(small(&pm[2].1).map_err(wire)?),
                    attempt: u8::try_from(small(&pm[0].1).map_err(wire)?).map_err(|_| wire(ErrorCode::OutOfRange))?,
                })
            }
        };
        for (i, row) in rows.iter().enumerate() {
            let r = members(row).map_err(wire)?;
            keys_exact(r, &["alive", "episode", "wake_gen"]).map_err(wire)?;
            let p = &mut w.players[i];
            p.wake_gen = small(&r[2].1).map_err(wire)?;
            if matches!(r[0].1, Json::Bool(false)) {
                p.life = a2_sim::state::Life::Dead { at: SimTime(0), event: a2_base::ids::EventId(0) };
                p.body.hp = 0;
            }
            p.activity = match &r[1].1 {
                Json::Null => None,
                other => {
                    let e = members(other).map_err(wire)?;
                    keys_exact(e, &["ends", "id"]).map_err(wire)?;
                    let ends = small(&e[0].1).map_err(wire)?;
                    Some(a2_sim::state::Activity {
                        id: a2_base::ids::EpisodeId(small(&e[1].1).map_err(wire)?),
                        action: Action::Wait { minutes: u16::try_from(ends.saturating_sub(w.time.0)).unwrap_or(u16::MAX) },
                        started: w.time,
                        ends: SimTime(ends),
                        attribution: Default::default(),
                        expedition: None,
                    })
                }
            };
        }
        Ok(w)
    }

    fn project(&self, state: &World) -> Json {
        project(state)
    }

    fn validity(&self, state: &World) -> Result<(), String> {
        state.validate_invariants().map(|_| ()).map_err(|m| {
            if m.contains("past events") {
                "queue-past".to_string()
            } else if m.contains("activity") {
                "episode".to_string()
            } else {
                "unclassified".to_string()
            }
        })
    }

    fn step(&self, state: &mut World, input: &Json, _random: &mut Random) -> Result<Stepped, ErrorCode> {
        let [(name, body)] = members(input)? else { return Err(ErrorCode::WrongType) };
        let a = members(body)?;
        let done = |input: &Json, result: ResultClass| Stepped { input: input.clone(), result, events: Vec::new() };
        match name.as_str() {
            "run-until" => {
                keys_exact(a, &["to"])?;
                state.run_until(SimTime(small(&a[0].1)?));
                Ok(done(input, ResultClass::Applied(Json::Obj(Vec::new()))))
            }
            "advance-until-external" => {
                keys_exact(a, &[])?;
                let who = state.advance_until_external();
                Ok(done(input, ResultClass::Applied(obj(vec![("pending", opt(who.map(|p| n(p.0))))]))))
            }
            "advance-bounded" => {
                keys_exact(a, &["budget", "to"])?;
                let work = state.advance_bounded(SimTime(small(&a[1].1)?), small(&a[0].1)?);
                Ok(done(input, ResultClass::Applied(obj(vec![("work", n(work))]))))
            }
            "submit-wait" => {
                keys_exact(a, &["minutes", "player"])?;
                let minutes = u16::try_from(small(&a[0].1)?).map_err(|_| ErrorCode::OutOfRange)?;
                let report = state.submit_external(
                    PlayerId(small(&a[1].1)?),
                    Turn { acts: Vec::new(), action: Action::Wait { minutes } },
                );
                let result = match report.action_failure {
                    None => ResultClass::Applied(Json::Obj(Vec::new())),
                    Some(_) => ResultClass::Refused("invalid-params".to_string()),
                };
                Ok(done(input, result))
            }
            "restore" => {
                keys_exact(a, &[])?;
                let bytes = state.snapshot();
                let restored = World::restore(&state.content, &state.battle, &bytes);
                match restored {
                    Ok(w) => {
                        *state = w;
                        Ok(done(input, ResultClass::Applied(Json::Obj(Vec::new()))))
                    }
                    Err(_) => Ok(done(input, ResultClass::Refused("restore-refused".to_string()))),
                }
            }
            _ => Err(ErrorCode::UnknownOp),
        }
    }

    fn panic_class(&self, message: &str) -> Option<&'static str> {
        if message.contains("does not end") {
            Some("decision-guard")
        } else if message.contains("cannot travel backward") {
            Some("backward-clock")
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests;
