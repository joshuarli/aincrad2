//! Reducing a trace failure to a small reproducer.
//!
//! Only whole steps are removed. The profile, the domain and the initial parameters are
//! fixed, the kept steps keep their identity (input and injected random values) and
//! their order, and a reduction only counts when the real run still fails the same way:
//! same call, same field, at the end of the reduced trace, with every precondition
//! validated. A "reduction" that changes anything else is a different case and is
//! refused by `verify_reduction`. The original case is never modified.

// Part of the interface for domain lanes; the command line does not shrink yet.
#![allow(dead_code)]

use std::path::Path;

use crate::driver::Driver;
use crate::status::Status;
use crate::trace::{Case, CaseReport, Divergence, Mode, Model, Step, encode_case, run_case};

#[derive(Debug, PartialEq, Eq)]
pub enum ShrinkError {
    /// The case did not fail in trace mode, so there is nothing to reduce.
    NotAFailure(Status),
    /// A candidate reduction changed more than the removal of steps.
    NotAReduction(String),
}

/// What is retained about one failure.
#[derive(Debug, Clone)]
pub struct Reproducer {
    /// Identifies the engine and adapter build the failure was observed on, as given.
    pub release: String,
    pub profile: &'static str,
    pub domain: String,
    pub original: Case,
    pub reduced: Case,
    /// Indices into the original's steps that the reduced case keeps, ascending.
    pub kept: Vec<usize>,
    /// The first divergence of the reduced case (field, step, both results).
    pub divergence: Divergence,
    /// The first divergence of the original case.
    pub original_divergence: Divergence,
    pub runs: usize,
    /// False when the run budget stopped the reduction before a fixed point.
    pub minimal: bool,
}

/// `reduced` must be the original with some steps removed and nothing else changed.
pub fn verify_reduction(original: &Case, reduced: &Case) -> Result<Vec<usize>, ShrinkError> {
    let bad = |m: &str| Err(ShrinkError::NotAReduction(m.to_string()));
    if reduced.profile != original.profile {
        return bad("the profile changed");
    }
    if reduced.domain != original.domain {
        return bad("the domain changed");
    }
    if reduced.params != original.params {
        return bad("the initial parameters changed");
    }
    let mut kept = Vec::with_capacity(reduced.steps.len());
    let mut from = 0;
    for step in &reduced.steps {
        match original.steps[from..].iter().position(|s| s == step) {
            Some(off) => {
                kept.push(from + off);
                from += off + 1;
            }
            None => return bad("a step was changed, added or reordered"),
        }
    }
    Ok(kept)
}

fn first_divergence(r: &CaseReport) -> Option<&Divergence> {
    if r.status == Status::Fail { r.divergences.first() } else { None }
}

fn subset(original: &Case, idx: &[usize], id: String) -> Case {
    Case {
        id,
        profile: original.profile,
        domain: original.domain.clone(),
        params: original.params.clone(),
        steps: idx.iter().map(|&i| original.steps[i].clone()).collect::<Vec<Step>>(),
    }
}

/// Reduces a failing trace. `max_runs` bounds the number of candidate runs.
pub fn shrink<D: Driver>(
    d: &D,
    model: &mut dyn Model,
    original: &Case,
    release: &str,
    max_runs: usize,
) -> Result<Reproducer, ShrinkError> {
    let first = run_case(d, model, original, Mode::Trace);
    let Some(found) = first_divergence(&first).cloned() else {
        return Err(ShrinkError::NotAFailure(first.status));
    };
    // Everything after the divergent step is irrelevant by construction.
    let prefix: Vec<usize> = (0..found.step.min(original.steps.len())).collect();
    let id = format!("{}.min", original.id);
    let runs = std::cell::Cell::new(0usize);
    let fails = |idx: &[usize], model: &mut dyn Model| -> Option<Divergence> {
        runs.set(runs.get() + 1);
        let candidate = subset(original, idx, id.clone());
        verify_reduction(original, &candidate).ok()?;
        let r = run_case(d, model, &candidate, Mode::Trace);
        let div = first_divergence(&r)?;
        let same = div.call == found.call && div.field == found.field && div.step == idx.len();
        same.then(|| div.clone())
    };

    // Classic delta debugging over the kept indices.
    let mut best = prefix;
    let mut best_div = fails(&best, model).unwrap_or_else(|| found.clone());
    let mut n = 2usize;
    let mut minimal = true;
    'outer: while best.len() >= 2 {
        let chunk = best.len().div_ceil(n);
        let mut reduced = false;
        let mut start = 0;
        while start < best.len() {
            if runs.get() >= max_runs {
                minimal = false;
                break 'outer;
            }
            let end = (start + chunk).min(best.len());
            let complement: Vec<usize> =
                best[..start].iter().chain(&best[end..]).copied().collect();
            if let Some(div) = fails(&complement, model) {
                best = complement;
                best_div = div;
                n = (n - 1).max(2);
                reduced = true;
                break;
            }
            start = end;
        }
        if !reduced {
            if n >= best.len() {
                break;
            }
            n = (n * 2).min(best.len());
        }
    }
    // A single remaining step may still be removable.
    if minimal && best.len() == 1 && runs.get() < max_runs {
        if let Some(div) = fails(&[], model) {
            best = Vec::new();
            best_div = div;
        }
    }
    let reduced = subset(original, &best, id);
    let kept = verify_reduction(original, &reduced)?;
    Ok(Reproducer {
        release: release.to_string(),
        profile: original.profile.id(),
        domain: original.domain.clone(),
        original: original.clone(),
        reduced,
        kept,
        divergence: best_div,
        original_divergence: found,
        runs: runs.get(),
        minimal,
    })
}

/// Writes the original and the reduced case side by side with the record that links
/// them. The original is written first and never rewritten.
pub fn write_reproducer(dir: &Path, r: &Reproducer) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let put = |name: &str, text: String| {
        std::fs::write(dir.join(name), text + "\n").map_err(|e| format!("{name}: {e}"))
    };
    put("original.jsonl", encode_case(&r.original))?;
    put("reduced.jsonl", encode_case(&r.reduced))?;
    let dv = |d: &Divergence| {
        format!(
            "{{\"step\":{},\"call\":\"{}\",\"field\":\"{}\",\"model\":{},\"production\":{}}}",
            d.step,
            d.call,
            d.field,
            serde_json::to_string(&d.model).expect("string"),
            serde_json::to_string(&d.production).expect("string")
        )
    };
    put(
        "reproducer.json",
        format!(
            "{{\"release\":{},\"profile\":\"{}\",\"domain\":\"{}\",\"original\":\"original.jsonl\",\
             \"reduced\":\"reduced.jsonl\",\"original_steps\":{},\"kept_steps\":{:?},\"runs\":{},\
             \"minimal\":{},\"original_divergence\":{},\"divergence\":{}}}",
            serde_json::to_string(&r.release).expect("string"),
            r.profile,
            r.domain,
            r.original.steps.len(),
            r.kept,
            r.runs,
            r.minimal,
            dv(&r.original_divergence),
            dv(&r.divergence)
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ops::synthetic_counter::{Fault, SyntheticCounter};
    use crate::trace::{Case, Model, ModelError, parse_case};
    use crate::wire::Json;

    struct Double;
    impl Model for Double {
        fn ask(&mut self, line: &str) -> Result<String, ModelError> {
            let req = crate::wire2::parse_request(line, |d| crate::ops::find_domain(d).is_some())
                .map_err(|c| ModelError::Io(c.to_string()))?;
            let rec = crate::ops::find_domain(&req.domain)
                .unwrap()
                .answer(&req)
                .map_err(|c| ModelError::Io(c.to_string()))?;
            Ok(crate::wire2::encode_record(&rec))
        }
    }

    fn step(input: &str) -> String {
        format!("{{\"input\":{input},\"random\":[]}}")
    }

    fn case(limit: u32, steps: &[String]) -> Case {
        parse_case(&format!(
            "{{\"id\":\"orig\",\"profile\":\"reference-v1\",\"domain\":\"synthetic-counter\",\
             \"params\":{{\"limit\":\"{limit}\",\"schema\":\"synthetic-counter.params/1\",\"start\":\"0\"}},\
             \"steps\":[{}]}}",
            steps.join(",")
        ))
        .unwrap()
    }

    fn add() -> String {
        step("{\"add\":{\"n\":\"1\"}}")
    }

    #[test]
    fn irrelevant_inputs_are_removed_and_the_failure_is_kept() {
        let noisy = case(
            100,
            &[
                add(), step("{\"wait\":{}}"), add(), step("{\"checkpoint\":{}}"), add(),
                step("{\"finish\":{}}"), add(), add(), add(), add(),
            ],
        );
        let d = SyntheticCounter { fault: Fault::DelayedBonus };
        let r = shrink(&d, &mut Double, &noisy, "test-build", 1000).unwrap();
        assert_eq!(r.reduced.steps.len(), 5, "five adds are the least that trigger it");
        assert!(r.reduced.steps.iter().all(|s| matches!(&s.input, Json::Obj(m) if m[0].0 == "add")));
        assert_eq!(r.divergence.step, 5);
        assert_eq!((r.divergence.call, r.divergence.field), (r.original_divergence.call, r.original_divergence.field));
        assert!(r.minimal);
        assert_eq!(r.original.steps.len(), 10, "the original is kept");
        assert_eq!(r.reduced.id, "orig.min");
        // The reduced case, run on its own, fails the same way.
        let again = run_case(&d, &mut Double, &r.reduced, Mode::Trace);
        assert_eq!(again.status, Status::Fail);
        assert_eq!(verify_reduction(&noisy, &r.reduced).unwrap(), r.kept);
    }

    #[test]
    fn a_checkpoint_failure_reduces_to_the_checkpoint() {
        let c = case(5, &[add(), step("{\"wait\":{}}"), step("{\"checkpoint\":{}}"), add()]);
        let d = SyntheticCounter { fault: Fault::CheckpointCorruption };
        let r = shrink(&d, &mut Double, &c, "test-build", 100).unwrap();
        assert_eq!(r.reduced.steps.len(), 1);
        assert_eq!(r.divergence.field, "post");
    }

    #[test]
    fn a_passing_case_is_not_shrunk() {
        let c = case(5, &[add()]);
        let d = SyntheticCounter { fault: Fault::None };
        assert_eq!(
            shrink(&d, &mut Double, &c, "r", 10).unwrap_err(),
            ShrinkError::NotAFailure(Status::Pass)
        );
    }

    #[test]
    fn changed_profile_parameters_or_steps_are_not_reductions() {
        let c = case(100, &[add(), step("{\"wait\":{}}"), step("{\"finish\":{}}")]);
        let mut p = c.clone();
        p.params = case(7, &[]).params;
        assert!(verify_reduction(&c, &p).is_err(), "dropped or changed precondition");
        let mut reordered = c.clone();
        reordered.steps.reverse();
        assert!(verify_reduction(&c, &reordered).is_err());
        let mut altered = c.clone();
        altered.steps[0] = c.steps[1].clone();
        altered.steps.truncate(1);
        altered.steps.push(c.steps[1].clone());
        assert!(verify_reduction(&c, &altered).is_err(), "a step that is not a kept original step");
        let mut sub = c.clone();
        sub.steps.remove(1);
        assert_eq!(verify_reduction(&c, &sub).unwrap(), vec![0, 2]);
    }

    #[test]
    fn the_run_budget_stops_with_a_valid_but_not_minimal_reproducer() {
        let noisy = case(100, &[add(), add(), add(), add(), add(), add(), add(), add()]);
        let d = SyntheticCounter { fault: Fault::DelayedBonus };
        let r = shrink(&d, &mut Double, &noisy, "r", 2).unwrap();
        assert!(!r.minimal);
        assert_eq!(run_case(&d, &mut Double, &r.reduced, Mode::Trace).status, Status::Fail);
    }

    #[test]
    fn reproducers_are_written_with_the_original_beside_the_reduced_case() {
        let c = case(5, &[add(), step("{\"checkpoint\":{}}")]);
        let d = SyntheticCounter { fault: Fault::CheckpointCorruption };
        let r = shrink(&d, &mut Double, &c, "rel", 50).unwrap();
        let dir = std::env::temp_dir().join(format!("a2v-repro-{}", std::process::id()));
        write_reproducer(&dir, &r).unwrap();
        let orig = std::fs::read_to_string(dir.join("original.jsonl")).unwrap();
        assert_eq!(parse_case(orig.trim()).unwrap(), c);
        let red = std::fs::read_to_string(dir.join("reduced.jsonl")).unwrap();
        assert_eq!(parse_case(red.trim()).unwrap(), r.reduced);
        let meta: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join("reproducer.json")).unwrap()).unwrap();
        assert_eq!(meta["release"], "rel");
        assert_eq!(meta["profile"], "reference-v1");
        let _ = std::fs::remove_dir_all(dir);
    }
}
