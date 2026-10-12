//! A synthetic stateful domain that proves the conformance modes: a bounded counter. It
//! calls no engine code; its state logic stands in for production, and the `Fault`
//! variants are the defects the modes must catch. The model it is compared against is
//! `Aincrad/Semantics/SyntheticCounter.lean`.

use crate::driver::{Driver, FieldCoverage, FieldStatus, Random, StartError, Stepped};
use crate::wire::{ErrorCode, Json, ResultClass, keys_exact, parse_i64};

/// A defect planted in the stand-in production code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    None,
    /// The fifth consecutive applied add silently adds one more. Nothing in the
    /// projection hints at it before then: a delayed divergence.
    DelayedBonus,
    /// A checkpoint round trip loses the limit.
    CheckpointCorruption,
    /// The projection drops `log` while its field claims to be projected.
    ProjectionDropsLog,
    /// Reset panics with a message that names no contract.
    PanicOnReset,
}

pub struct SyntheticCounter {
    pub fault: Fault,
}

/// The registered, fault-free driver.
pub static CLEAN: SyntheticCounter = SyntheticCounter { fault: Fault::None };

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    pub count: i64,
    pub limit: i64,
    pub log: u32,
    /// Consecutive applied adds. Behavior only; deliberately not projected.
    pub streak: u32,
}

const PARAMS_SCHEMA: &str = "synthetic-counter.params/1";
const STATE_SCHEMA: &str = "synthetic-counter/1";

fn s(v: impl ToString) -> Json {
    Json::Str(v.to_string())
}

fn obj(members: Vec<(&str, Json)>) -> Json {
    Json::Obj(members.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn dec(v: &Json) -> Result<i64, ErrorCode> {
    let Json::Str(t) = v else { return Err(ErrorCode::WrongType) };
    parse_i64(t)
}

fn members(v: &Json) -> Result<&[(String, Json)], ErrorCode> {
    match v {
        Json::Obj(ms) => Ok(ms),
        _ => Err(ErrorCode::WrongType),
    }
}

fn schema_of(ms: &[(String, Json)]) -> Result<&str, ErrorCode> {
    match ms.iter().find(|(k, _)| k == "schema") {
        Some((_, Json::Str(t))) => Ok(t),
        _ => Err(ErrorCode::WrongType),
    }
}

impl SyntheticCounter {
    fn add(&self, st: &mut State, n: i64, input: Json, draws: bool) -> Stepped {
        let mut n = n;
        let refuse = |class: &str| Stepped {
            input: input.clone(),
            result: ResultClass::Refused(class.to_string()),
            events: Vec::new(),
        };
        if n < 0 {
            return refuse("negative-amount");
        }
        if self.fault == Fault::DelayedBonus && st.streak >= 4 {
            n += 1;
        }
        let Some(next) = st.count.checked_add(n).filter(|c| *c <= st.limit) else {
            return refuse("over-limit");
        };
        st.count = next;
        st.log += 1;
        st.streak += 1;
        let _ = draws;
        Stepped {
            input,
            result: ResultClass::Applied(obj(vec![("count", s(next))])),
            events: vec![obj(vec![("count", s(next)), ("kind", s("added")), ("n", s(n))])],
        }
    }
}

impl Driver for SyntheticCounter {
    type State = State;

    fn name(&self) -> &'static str {
        "synthetic-counter"
    }

    fn fields(&self) -> Vec<FieldCoverage> {
        // Exhaustive destructuring keeps this list in step with the struct.
        let State { count: _, limit: _, log: _, streak: _ } =
            State { count: 0, limit: 0, log: 0, streak: 0 };
        vec![
            FieldCoverage { field: "count", status: FieldStatus::Projected("count") },
            FieldCoverage { field: "limit", status: FieldStatus::Projected("limit") },
            FieldCoverage { field: "log", status: FieldStatus::Projected("log") },
            FieldCoverage {
                field: "streak",
                status: FieldStatus::Omitted("run length of applied adds; behavior only under a fault"),
            },
        ]
    }

    fn init(&self, params: &Json) -> Result<State, StartError> {
        let ms = members(params).map_err(StartError::Malformed)?;
        if schema_of(ms).map_err(StartError::Malformed)? != PARAMS_SCHEMA {
            return Err(StartError::Unsupported("schema-version".to_string()));
        }
        keys_exact(ms, &["limit", "schema", "start"]).map_err(StartError::Malformed)?;
        let limit = dec(&ms[0].1).map_err(StartError::Malformed)?;
        let start = dec(&ms[2].1).map_err(StartError::Malformed)?;
        if limit <= 0 {
            return Err(StartError::Refused("limit-not-positive".to_string()));
        }
        if start < 0 || start > limit {
            return Err(StartError::Refused("start-out-of-range".to_string()));
        }
        Ok(State { count: start, limit, log: 0, streak: 0 })
    }

    fn load(&self, projection: &Json) -> Result<State, StartError> {
        let ms = members(projection).map_err(StartError::Malformed)?;
        if schema_of(ms).map_err(StartError::Malformed)? != STATE_SCHEMA {
            return Err(StartError::Unsupported("schema-version".to_string()));
        }
        keys_exact(ms, &["count", "limit", "log", "schema"]).map_err(StartError::Malformed)?;
        let Json::Num(log) = &ms[2].1 else {
            return Err(StartError::Malformed(ErrorCode::WrongType));
        };
        Ok(State {
            count: dec(&ms[0].1).map_err(StartError::Malformed)?,
            limit: dec(&ms[1].1).map_err(StartError::Malformed)?,
            log: log.parse().map_err(|_| StartError::Malformed(ErrorCode::OutOfRange))?,
            streak: 0,
        })
    }

    fn project(&self, st: &State) -> Json {
        let mut ms = vec![("count", s(st.count)), ("limit", s(st.limit))];
        if self.fault != Fault::ProjectionDropsLog {
            ms.push(("log", Json::Num(st.log.to_string())));
        }
        ms.push(("schema", s(STATE_SCHEMA)));
        obj(ms)
    }

    fn validity(&self, st: &State) -> Result<(), String> {
        if st.limit >= 1 && 0 <= st.count && st.count <= st.limit {
            Ok(())
        } else {
            Err("count-out-of-range".to_string())
        }
    }

    fn step(&self, st: &mut State, input: &Json, random: &mut Random) -> Result<Stepped, ErrorCode> {
        let Json::Obj(top) = input else { return Err(ErrorCode::WrongType) };
        let [(name, args)] = top.as_slice() else { return Err(ErrorCode::WrongType) };
        let Json::Obj(a) = args else { return Err(ErrorCode::WrongType) };
        let plain = |result: ResultClass, events: Vec<Json>| Stepped {
            input: input.clone(),
            result,
            events,
        };
        match name.as_str() {
            "add" => {
                keys_exact(a, &["n"])?;
                let n = dec(&a[0].1)?;
                Ok(self.add(st, n, input.clone(), false))
            }
            "roll" => {
                keys_exact(a, &["bound"])?;
                let bound = dec(&a[0].1)?;
                if bound <= 0 {
                    return Ok(plain(ResultClass::Refused("bound-not-positive".to_string()), vec![]));
                }
                let request = obj(vec![("bound", s(bound)), ("tag", s("roll"))]);
                let Some(value) = random.draw(request) else {
                    return Ok(plain(ResultClass::Unsupported("random-supply".to_string()), vec![]));
                };
                let n = i64::try_from(value % u64::try_from(bound).expect("bound is positive"))
                    .expect("remainder is below an i64 bound");
                Ok(self.add(st, n, input.clone(), true))
            }
            "reset" => {
                keys_exact(a, &[])?;
                assert!(self.fault != Fault::PanicOnReset, "reset exploded");
                st.count = 0;
                st.log += 1;
                st.streak = 0;
                Ok(plain(
                    ResultClass::Applied(obj(vec![])),
                    vec![obj(vec![("kind", s("reset"))])],
                ))
            }
            "wait" => {
                keys_exact(a, &[])?;
                Ok(plain(ResultClass::Yielded, vec![]))
            }
            "finish" => {
                keys_exact(a, &[])?;
                Ok(plain(ResultClass::Ended, vec![obj(vec![("kind", s("finished"))])]))
            }
            "checkpoint" => {
                keys_exact(a, &[])?;
                if self.fault == Fault::CheckpointCorruption {
                    st.limit = i64::MAX;
                }
                Ok(plain(
                    ResultClass::Applied(obj(vec![])),
                    vec![obj(vec![("kind", s("checkpoint"))])],
                ))
            }
            _ => Err(ErrorCode::UnknownOp),
        }
    }
}
