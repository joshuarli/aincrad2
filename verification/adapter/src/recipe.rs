//! Corpus recipes: a generator name and version, a fixed seed, constraints, the finite
//! domain stated completely, a depth, and named shards. Expansion is a pure function of
//! the recipe: no clock, no ambient randomness. A shard reports how many cases it
//! generated and ran and whether it finished; a shard stopped by a case limit or a
//! timeout is `inconclusive` and says so, never silently smaller. A shard set is
//! complete only when every shard finished.

use std::collections::BTreeSet;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::driver::ErasedDriver;
use crate::profiles::Profile;
use crate::status::{Status, aggregate};
use crate::trace::{Budget, Case, Mode, Model, ModelError, Step, run_suite};
use crate::wire::Json;
use crate::wire2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Generator {
    /// Every sequence of up to `depth` symbols over the alphabet.
    ExhaustiveSequences,
    /// `cases` sequences drawn with the recipe's seed.
    SeededSequences,
}

impl Generator {
    /// The version of the expansion algorithm. A recipe names the version it was
    /// written for; any other is refused.
    const fn version(self) -> u32 {
        1
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Constraints {
    /// The longest run of one symbol; 0 means no limit.
    pub max_run: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Symbol {
    pub input: Value,
    pub random: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FiniteDomain {
    pub domain: String,
    pub profile: String,
    /// Initial parameter objects, each a versioned projection.
    pub params: Vec<Value>,
    pub alphabet: Vec<Symbol>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShardSpec {
    pub name: String,
    /// Indices into `domain.params` the shard covers.
    pub params: Vec<usize>,
    /// The exact number of cases the shard contains.
    pub cases: usize,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub name: String,
    pub generator: Generator,
    pub version: u32,
    /// Decimal u64.
    pub seed: String,
    pub constraints: Constraints,
    pub depth: u32,
    pub domain: FiniteDomain,
    pub shards: Vec<ShardSpec>,
}

pub fn load(path: &Path) -> Result<Recipe, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let r: Recipe = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    r.validate().map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(r)
}

fn to_json(v: &Value) -> Result<Json, String> {
    Ok(match v {
        Value::Null => Json::Null,
        Value::Bool(b) => Json::Bool(*b),
        Value::Number(n) if n.is_i64() => Json::Num(n.to_string()),
        Value::Number(n) => return Err(format!("number {n} is not an integer")),
        Value::String(s) => Json::Str(s.clone()),
        Value::Array(a) => Json::Arr(a.iter().map(to_json).collect::<Result<_, _>>()?),
        // serde_json keeps object keys sorted, which is the canonical projection order.
        Value::Object(m) => Json::Obj(
            m.iter().map(|(k, v)| Ok((k.clone(), to_json(v)?))).collect::<Result<_, String>>()?,
        ),
    })
}

impl Recipe {
    fn validate(&self) -> Result<(), String> {
        if self.version != self.generator.version() {
            return Err(format!("generator version {} is not {}", self.version, self.generator.version()));
        }
        self.seed.parse::<u64>().map_err(|_| "seed is not a decimal u64".to_string())?;
        if Profile::of_id(&self.domain.profile).is_none() {
            return Err(format!("unknown profile {}", self.domain.profile));
        }
        if self.domain.params.is_empty() || self.domain.alphabet.is_empty() {
            return Err("the finite domain is empty".to_string());
        }
        for p in &self.domain.params {
            wire2::check_projection(&to_json(p)?).map_err(|c| format!("params: {c}"))?;
        }
        for s in &self.domain.alphabet {
            wire2::check_input(&to_json(&s.input)?).map_err(|c| format!("alphabet: {c}"))?;
            for v in &s.random {
                wire2::parse_u64(v).map_err(|c| format!("alphabet random: {c}"))?;
            }
        }
        let mut seen = BTreeSet::new();
        let mut covered = BTreeSet::new();
        for sh in &self.shards {
            if !seen.insert(&sh.name) {
                return Err(format!("duplicate shard {}", sh.name));
            }
            for &p in &sh.params {
                if p >= self.domain.params.len() {
                    return Err(format!("shard {} names parameter {p}, which does not exist", sh.name));
                }
                if !covered.insert(p) {
                    return Err(format!("parameter {p} is in two shards"));
                }
            }
        }
        if covered.len() != self.domain.params.len() {
            return Err("shards do not cover every parameter object".to_string());
        }
        Ok(())
    }

    fn symbol_step(&self, i: usize) -> Step {
        let s = &self.domain.alphabet[i];
        Step {
            input: to_json(&s.input).expect("validated"),
            random: s.random.iter().map(|v| v.parse().expect("validated")).collect(),
        }
    }

    /// Whether appending symbol `s` to `seq` keeps every run within the constraint.
    fn run_ok(&self, seq: &[usize], s: usize) -> bool {
        let max = self.constraints.max_run as usize;
        max == 0 || seq.iter().rev().take(max).filter(|&&x| x == s).count() < max
    }

    /// Expands one shard. The order is fixed: parameters in listed order, then the
    /// sequences shortest first, then lexicographically by alphabet position.
    pub fn expand(&self, shard: &ShardSpec) -> Vec<Case> {
        let mut out = Vec::new();
        let push = |p: usize, seq: &[usize], out: &mut Vec<Case>| {
            out.push(Case {
                id: format!("{}.{}.{:06}", self.name, shard.name, out.len()),
                profile: Profile::of_id(&self.domain.profile).expect("validated"),
                domain: self.domain.domain.clone(),
                params: to_json(&self.domain.params[p]).expect("validated"),
                steps: seq.iter().map(|&i| self.symbol_step(i)).collect(),
            });
        };
        let n = self.domain.alphabet.len();
        match self.generator {
            Generator::ExhaustiveSequences => {
                for &p in &shard.params {
                    let mut level: Vec<Vec<usize>> = vec![Vec::new()];
                    for len in 0..=self.depth {
                        for seq in &level {
                            push(p, seq, &mut out);
                        }
                        if len == self.depth {
                            break;
                        }
                        level = level
                            .iter()
                            .flat_map(|seq| {
                                (0..n).filter(|&s| self.run_ok(seq, s)).map(move |s| {
                                    let mut next = seq.clone();
                                    next.push(s);
                                    next
                                })
                            })
                            .collect();
                    }
                }
            }
            Generator::SeededSequences => {
                let shard_index = self.shards.iter().position(|s| s.name == shard.name).unwrap_or(0) as u64;
                let mut state = self.seed.parse::<u64>().expect("validated")
                    ^ (shard_index + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                for k in 0..shard.cases {
                    let p = shard.params[k % shard.params.len().max(1)];
                    let len = (splitmix(&mut state) % (u64::from(self.depth) + 1)) as usize;
                    let mut seq = Vec::new();
                    for _ in 0..len {
                        let candidates: Vec<usize> =
                            (0..n).filter(|&s| self.run_ok(&seq, s)).collect();
                        if candidates.is_empty() {
                            break;
                        }
                        seq.push(candidates[(splitmix(&mut state) % candidates.len() as u64) as usize]);
                    }
                    push(p, &seq, &mut out);
                }
            }
        }
        out
    }
}

/// SplitMix64: a fixed, documented generator, so a recipe expands the same everywhere.
fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[derive(Debug, Serialize)]
pub struct ShardReport {
    pub name: String,
    pub declared: usize,
    pub generated: usize,
    /// Cases that were executed (not skipped by the case limit).
    pub run: usize,
    /// Every declared case ran to a verdict.
    pub complete: bool,
    pub status: Status,
    pub failing: Vec<String>,
    pub note: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct RecipeReport {
    pub recipe: String,
    pub generator: Generator2,
    pub version: u32,
    pub seed: String,
    pub depth: u32,
    pub status: Status,
    /// True only when every shard is complete.
    pub complete: bool,
    pub shards: Vec<ShardReport>,
}

/// The generator's wire name, for reports.
#[derive(Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Generator2 {
    ExhaustiveSequences,
    SeededSequences,
}

pub fn run_recipe(
    r: &Recipe,
    mode: Mode,
    budget: Budget,
    workers: usize,
    drivers: &[&dyn ErasedDriver],
    make_model: &(dyn Fn() -> Result<Box<dyn Model + Send>, ModelError> + Sync),
) -> Result<RecipeReport, String> {
    let mut shards = Vec::new();
    for spec in &r.shards {
        let cases = r.expand(spec);
        let generated = cases.len();
        if generated != spec.cases {
            shards.push(ShardReport {
                name: spec.name.clone(),
                declared: spec.cases,
                generated,
                run: 0,
                complete: false,
                status: Status::Fail,
                failing: Vec::new(),
                note: Some(format!("the stated domain has {} cases, the generator produced {generated}", spec.cases)),
            });
            continue;
        }
        let suite = run_suite(cases, mode, budget, workers, drivers, make_model)?;
        let run = suite.cases.iter().filter(|c| !is_skipped(c)).count();
        let unfinished = suite.cases.iter().any(|c| matches!(c.status, Status::Inconclusive | Status::NotRun));
        shards.push(ShardReport {
            name: spec.name.clone(),
            declared: spec.cases,
            generated,
            run,
            complete: run == generated && !unfinished,
            status: suite.status,
            failing: suite
                .cases
                .iter()
                .filter(|c| c.status == Status::Fail)
                .map(|c| c.id.clone())
                .take(20)
                .collect(),
            note: (run < generated).then(|| format!("stopped after {run} of {generated} cases")),
        });
    }
    let complete = shards.iter().all(|s| s.complete);
    let mut status = aggregate(shards.iter().map(|s| s.status));
    if !complete && status == Status::Pass {
        status = Status::Inconclusive;
    }
    Ok(RecipeReport {
        recipe: r.name.clone(),
        generator: match r.generator {
            Generator::ExhaustiveSequences => Generator2::ExhaustiveSequences,
            Generator::SeededSequences => Generator2::SeededSequences,
        },
        version: r.version,
        seed: r.seed.clone(),
        depth: r.depth,
        status,
        complete,
        shards,
    })
}

fn is_skipped(c: &crate::trace::CaseReport) -> bool {
    c.note.as_deref().is_some_and(|n| n.starts_with("case budget"))
}

/// What must be equal for two states to be the same exploration node. Everything that
/// can change a later outcome is part of the key, whether or not it is visible: two
/// states that look alike but differ in a counter, a generation history, an RNG
/// identity, a consumed reward or a pending plan are different nodes.
// The key helper is the interface explorers use; the shipped generators enumerate inputs
// and do not deduplicate states.
#[allow(dead_code)]
#[derive(Debug, Clone, Default)]
pub struct FutureCausal {
    /// Named sequence counters (next event sequence, next id, ...).
    pub sequence_counters: Vec<(String, u64)>,
    /// Per source, the generations seen, in the order they were issued.
    pub generation_history: Vec<(String, Vec<u64>)>,
    /// The identity of the random stream and its position, as the domain names them.
    pub rng_identity: Option<String>,
    /// Rewards already consumed (a set).
    pub consumed_rewards: Vec<String>,
    /// Pending plans in queue order.
    pub pending_plans: Vec<String>,
}

/// The canonical text of a node: the visible projection and every future-causal part.
/// Named parts and sets are sorted; histories and plan queues keep their order.
#[allow(dead_code)]
pub fn dedup_key(visible: &Json, f: &FutureCausal) -> String {
    let mut counters = f.sequence_counters.clone();
    counters.sort();
    let mut history = f.generation_history.clone();
    history.sort_by(|a, b| a.0.cmp(&b.0));
    let mut rewards = f.consumed_rewards.clone();
    rewards.sort();
    rewards.dedup();
    format!(
        "visible={};counters={:?};generations={:?};rng={:?};rewards={:?};plans={:?}",
        crate::wire::encode_json(visible),
        counters,
        history,
        f.rng_identity,
        rewards,
        f.pending_plans
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ops::synthetic_counter::{Fault, SyntheticCounter};

    fn recipe(generator: &str, shards: &str, depth: u32) -> Recipe {
        let text = format!(
            r#"{{"name":"r","generator":"{generator}","version":1,"seed":"7","constraints":{{"max_run":0}},"depth":{depth},
            "domain":{{"domain":"synthetic-counter","profile":"reference-v1",
              "params":[{{"limit":"3","schema":"synthetic-counter.params/1","start":"0"}},
                        {{"limit":"6","schema":"synthetic-counter.params/1","start":"0"}}],
              "alphabet":[{{"input":{{"add":{{"n":"1"}}}},"random":[]}},{{"input":{{"wait":{{}}}},"random":[]}}]}},
            "shards":{shards}}}"#
        );
        let r: Recipe = serde_json::from_str(&text).unwrap();
        r.validate().unwrap();
        r
    }

    // 2 symbols, depth 3: 1 + 2 + 4 + 8 = 15 sequences per parameter object.
    const SHARDS: &str = r#"[{"name":"a","params":[0],"cases":15},{"name":"b","params":[1],"cases":15}]"#;

    #[test]
    fn expansion_is_exact_and_repeatable() {
        let r = recipe("exhaustive-sequences", SHARDS, 3);
        let a = r.expand(&r.shards[0]);
        assert_eq!(a.len(), 15);
        assert_eq!(a, r.expand(&r.shards[0]));
        assert_eq!(a[0].steps.len(), 0);
        assert_eq!(a[0].id, "r.a.000000");
        let s = recipe("seeded-sequences", r#"[{"name":"a","params":[0,1],"cases":9}]"#, 4);
        let x = s.expand(&s.shards[0]);
        assert_eq!(x.len(), 9);
        assert_eq!(x, s.expand(&s.shards[0]));
    }

    #[test]
    fn a_stated_domain_that_is_not_the_generated_one_fails() {
        let r = recipe("exhaustive-sequences", r#"[{"name":"a","params":[0],"cases":14},{"name":"b","params":[1],"cases":15}]"#, 3);
        let d = SyntheticCounter { fault: Fault::None };
        let drivers: [&dyn ErasedDriver; 1] = [&d];
        let make = || -> Result<Box<dyn Model + Send>, ModelError> { Ok(Box::new(Double)) };
        let rep = run_recipe(&r, Mode::Trace, Budget::UNLIMITED, 1, &drivers, &make).unwrap();
        assert_eq!(rep.shards[0].status, Status::Fail);
        assert!(!rep.complete);
    }

    struct Double;
    impl Model for Double {
        fn ask(&mut self, line: &str) -> Result<String, ModelError> {
            let req = wire2::parse_request(line, |d| crate::ops::find_domain(d).is_some())
                .map_err(|c| ModelError::Io(c.to_string()))?;
            let rec = crate::ops::find_domain(&req.domain)
                .unwrap()
                .answer(&req)
                .map_err(|c| ModelError::Io(c.to_string()))?;
            Ok(wire2::encode_record(&rec))
        }
    }

    #[test]
    fn a_limit_makes_the_shard_inconclusive_and_the_set_incomplete() {
        let r = recipe("exhaustive-sequences", SHARDS, 3);
        let d = SyntheticCounter { fault: Fault::None };
        let drivers: [&dyn ErasedDriver; 1] = [&d];
        let make = || -> Result<Box<dyn Model + Send>, ModelError> { Ok(Box::new(Double)) };
        let full = run_recipe(&r, Mode::Trace, Budget::UNLIMITED, 2, &drivers, &make).unwrap();
        assert!(full.complete);
        assert_eq!(full.status, Status::Pass);
        assert_eq!((full.shards[0].run, full.shards[0].generated), (15, 15));

        let cut = Budget { max_cases: 10, max_steps_per_case: usize::MAX };
        let part = run_recipe(&r, Mode::Trace, cut, 1, &drivers, &make).unwrap();
        assert!(!part.complete);
        assert_eq!(part.status, Status::Inconclusive);
        assert_eq!(part.shards[0].run, 10);
        assert!(part.shards[0].note.is_some());
    }

    #[test]
    fn a_planted_fault_is_found_in_the_failing_shard() {
        let r = recipe("exhaustive-sequences", SHARDS, 5);
        let sh = r#"[{"name":"a","params":[0],"cases":63},{"name":"b","params":[1],"cases":63}]"#;
        let r = Recipe { shards: serde_json::from_str(sh).unwrap(), ..r };
        let d = SyntheticCounter { fault: Fault::DelayedBonus };
        let drivers: [&dyn ErasedDriver; 1] = [&d];
        let make = || -> Result<Box<dyn Model + Send>, ModelError> { Ok(Box::new(Double)) };
        let rep = run_recipe(&r, Mode::Trace, Budget::UNLIMITED, 1, &drivers, &make).unwrap();
        // Five consecutive adds: only the limit-6 shard applies all five.
        assert_eq!(rep.status, Status::Fail);
        assert_eq!(rep.shards[1].failing, vec!["r.b.000031"]);
        assert!(rep.complete, "a failing shard that ran everything is still complete");
    }

    #[test]
    fn states_equal_in_visible_fields_but_not_in_future_causal_fields_stay_distinct() {
        let visible = Json::Obj(vec![("count".into(), Json::Str("3".into()))]);
        let base = FutureCausal {
            sequence_counters: vec![("event".into(), 4)],
            generation_history: vec![("src".into(), vec![1, 2])],
            rng_identity: Some("stream-a@3".into()),
            consumed_rewards: vec!["r1".into()],
            pending_plans: vec!["p1".into(), "p2".into()],
        };
        let k = dedup_key(&visible, &base);
        assert_eq!(k, dedup_key(&visible, &base.clone()));
        let variants: Vec<FutureCausal> = vec![
            FutureCausal { sequence_counters: vec![("event".into(), 5)], ..base.clone() },
            FutureCausal { generation_history: vec![("src".into(), vec![1, 3])], ..base.clone() },
            FutureCausal { generation_history: vec![("src".into(), vec![2, 1])], ..base.clone() },
            FutureCausal { rng_identity: Some("stream-a@4".into()), ..base.clone() },
            FutureCausal { consumed_rewards: vec![], ..base.clone() },
            FutureCausal { pending_plans: vec!["p2".into(), "p1".into()], ..base.clone() },
        ];
        for v in variants {
            assert_ne!(dedup_key(&visible, &v), k);
        }
        // A set is a set: order and repeats of consumed rewards do not matter.
        let a = FutureCausal { consumed_rewards: vec!["b".into(), "a".into()], ..base.clone() };
        let b = FutureCausal { consumed_rewards: vec!["a".into(), "b".into(), "a".into()], ..base };
        assert_eq!(dedup_key(&visible, &a), dedup_key(&visible, &b));
    }
}
