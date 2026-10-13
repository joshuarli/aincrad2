//! Tests of the conformance modes over the synthetic counter. The model double answers
//! with the fault-free driver and checks it is never handed a state it did not produce.

use crate::driver::{CoverageGap, Driver, ErasedDriver, Random, StartError, Stepped, coverage_gaps};
use crate::ops::synthetic_counter::{Fault, SyntheticCounter};
use crate::ops::{self, UNCLASSIFIED};
use std::time::Duration;

use crate::status::Status;
use crate::trace::{
    Budget, CaseReport, Mode, Model, ModelError, Case, parse_case, run_suite,
};
use crate::wire::Json;
use crate::wire2;

fn clean() -> SyntheticCounter {
    SyntheticCounter { fault: Fault::None }
}

fn faulty(fault: Fault) -> SyntheticCounter {
    SyntheticCounter { fault }
}

/// Answers from the fault-free driver. Every `pre` it receives must be the post-state it
/// last returned: the harness may not feed it production's state.
struct ModelDouble {
    last_post: Option<Json>,
    /// Diagnostic replay deliberately hands the model a foreign state.
    strict: bool,
}

impl ModelDouble {
    fn new() -> Self {
        Self { last_post: None, strict: true }
    }

    fn lenient() -> Self {
        Self { last_post: None, strict: false }
    }
}

impl Model for ModelDouble {
    fn ask(&mut self, line: &str) -> Result<String, ModelError> {
        let req = wire2::parse_request(line, |d| ops::find_domain(d).is_some())
            .map_err(|c| ModelError::Io(format!("bad request {c}")))?;
        if let (true, wire2::Body::Transition { pre, .. }) = (self.strict, &req.body) {
            assert_eq!(Some(pre), self.last_post.as_ref(), "model handed a foreign state");
        }
        let rec = ops::find_domain(&req.domain).unwrap().answer(&req).map_err(|c| {
            ModelError::Io(format!("answer {c}"))
        })?;
        if rec.kind != wire2::Kind::Validate && rec.post != Json::Null {
            self.last_post = Some(rec.post.clone());
        }
        Ok(wire2::encode_record(&rec))
    }
}

fn step(input: &str) -> String {
    format!("{{\"input\":{input},\"random\":[]}}")
}

fn add(n: u32) -> String {
    step(&format!("{{\"add\":{{\"n\":\"{n}\"}}}}"))
}

fn case(id: &str, limit: u32, steps: &[String]) -> Case {
    let line = format!(
        "{{\"id\":\"{id}\",\"profile\":\"reference-v1\",\"domain\":\"synthetic-counter\",\
         \"params\":{{\"limit\":\"{limit}\",\"schema\":\"synthetic-counter.params/1\",\"start\":\"0\"}},\
         \"steps\":[{}]}}",
        steps.join(",")
    );
    parse_case(&line).expect("case parses")
}

fn run(d: &SyntheticCounter, c: &Case, mode: Mode) -> CaseReport {
    d.run_case_budget(&mut ModelDouble::new(), c, mode, Budget::UNLIMITED)
}

#[test]
fn clean_trace_passes_and_keeps_every_agreed_record() {
    let c = case("clean", 100, &[add(1), add(2), step("{\"checkpoint\":{}}"), add(3)]);
    let r = run(&clean(), &c, Mode::Trace);
    assert_eq!(r.status, Status::Pass, "{r:?}");
    assert_eq!(r.steps_agreed, 4);
    assert_eq!(r.prefix.len(), 5);
    assert!(r.divergences.is_empty());
}

#[test]
fn delayed_divergence_is_found_without_resynchronization() {
    let c = case("delayed", 100, &[add(1), add(1), add(1), add(1), add(1), add(1)]);
    let r = run(&faulty(Fault::DelayedBonus), &c, Mode::Trace);
    assert_eq!(r.status, Status::Fail);
    assert_eq!(r.steps_agreed, 4);
    assert_eq!(r.prefix.len(), 5, "init and the four agreed steps are kept");
    let d = &r.divergences[0];
    assert_eq!((d.step, d.call.as_str()), (5, "transition"));
    assert!(!r.diagnostic);
    // The first state to differ is visible in the result, not hidden by earlier steps.
    assert_eq!(r.divergences.len(), 1, "the run stops at the first divergence");
}

#[test]
fn checkpoint_corruption_stops_at_the_checkpoint() {
    let c = case("ckpt", 5, &[add(1), step("{\"checkpoint\":{}}"), add(9)]);
    let r = run(&faulty(Fault::CheckpointCorruption), &c, Mode::Trace);
    assert_eq!(r.status, Status::Fail);
    assert_eq!(r.divergences[0].step, 2);
    assert_eq!(r.divergences[0].field, "post");
}

#[test]
fn resynchronizing_replay_is_diagnostic_and_never_passes() {
    let c = case("diag", 5, &[add(1), step("{\"checkpoint\":{}}"), add(1)]);
    let diag = |d: &SyntheticCounter| {
        d.run_case_budget(&mut ModelDouble::lenient(), &c, Mode::DiagnosticResync, Budget::UNLIMITED)
    };
    let r = diag(&faulty(Fault::CheckpointCorruption));
    assert!(r.diagnostic);
    assert!(!r.divergences.is_empty());
    assert_ne!(r.status, Status::Pass);
    // A fault-free run replayed with resynchronization is still not evidence.
    let ok = diag(&clean());
    assert!(ok.diagnostic);
    assert_ne!(ok.status, Status::Pass);
}

#[test]
fn transition_mode_takes_exactly_one_step_from_a_validated_precondition() {
    let one = case("one", 10, &[add(4)]);
    assert_eq!(run(&clean(), &one, Mode::Transition).status, Status::Pass);
    let two = case("two", 10, &[add(1), add(1)]);
    assert_eq!(run(&clean(), &two, Mode::Transition).status, Status::Fail);
    let broken = case("broken", 10, &[step("{\"checkpoint\":{}}")]);
    let r = run(&faulty(Fault::CheckpointCorruption), &broken, Mode::Transition);
    assert_eq!(r.status, Status::Fail);
}

#[test]
fn an_unsupported_side_never_agrees_with_a_refusal() {
    struct Unsupporting(ModelDouble);
    impl Model for Unsupporting {
        fn ask(&mut self, line: &str) -> Result<String, ModelError> {
            let out = self.0.ask(line)?;
            // The model states a refusal as unsupported.
            Ok(out.replace("{\"refused\":{\"class\":\"negative-amount\"}}", "{\"unsupported\":{\"feature\":\"negative-amount\"}}"))
        }
    }
    let c = case("unsup", 10, &[step("{\"add\":{\"n\":\"-1\"}}")]);
    let r = clean().run_case_budget(&mut Unsupporting(ModelDouble::new()), &c, Mode::Trace, Budget::UNLIMITED);
    assert_eq!(r.status, Status::Unsupported);
    // The same refusal on both sides passes.
    let matched_refusal = run(&clean(), &c, Mode::Trace);
    assert_eq!(matched_refusal.status, Status::Pass);
    crate::trace::validate_initialization_prefix(&matched_refusal).unwrap();
}

#[test]
fn unsupported_initialization_cannot_pass_a_zero_step_case() {
    let mut unsupported_case = case("unsupported-init", 10, &[]);
    let Json::Obj(params) = &mut unsupported_case.params else { unreachable!() };
    let (_, schema) = params.iter_mut().find(|(key, _)| key == "schema").unwrap();
    *schema = Json::Str("synthetic-counter.params/2".to_string());

    let unsupported = run(&clean(), &unsupported_case, Mode::Trace);
    assert_eq!(unsupported.status, Status::Unsupported);
    crate::trace::validate_initialization_prefix(&unsupported).unwrap();

    let mut forged_pass = unsupported;
    forged_pass.status = Status::Pass;
    assert!(crate::trace::validate_initialization_prefix(&forged_pass).is_err());

    let matched_refusal = run(&clean(), &case("refused-init", 0, &[]), Mode::Trace);
    assert_eq!(matched_refusal.status, Status::Pass);
    crate::trace::validate_initialization_prefix(&matched_refusal).unwrap();
}

#[test]
fn matched_initialization_integrity_failure_is_a_diagnostic_failure() {
    struct PanickingInit;
    impl Driver for PanickingInit {
        type State = crate::ops::synthetic_counter::State;

        fn name(&self) -> &'static str {
            "synthetic-counter"
        }

        fn fields(&self) -> Vec<crate::driver::FieldCoverage> {
            Driver::fields(&clean())
        }

        fn init(&self, _: &Json) -> Result<Self::State, StartError> {
            panic!("fixture initialization panic")
        }

        fn load(&self, projection: &Json) -> Result<Self::State, StartError> {
            clean().load(projection)
        }

        fn project(&self, state: &Self::State) -> Json {
            clean().project(state)
        }

        fn validity(&self, state: &Self::State) -> Result<(), String> {
            clean().validity(state)
        }

        fn step(
            &self,
            state: &mut Self::State,
            input: &Json,
            random: &mut Random,
        ) -> Result<Stepped, crate::wire::ErrorCode> {
            clean().step(state, input, random)
        }
    }

    struct IntegrityModel;
    impl Model for IntegrityModel {
        fn ask(&mut self, line: &str) -> Result<String, ModelError> {
            let req = wire2::parse_request(line, |domain| ops::find_domain(domain).is_some())
                .map_err(|error| ModelError::Io(format!("bad request {error}")))?;
            let mut record = crate::ops::synthetic_counter::CLEAN
                .answer(&req)
                .map_err(|error| ModelError::Io(format!("answer {error}")))?;
            record.result = crate::wire::ResultClass::IntegrityFailure(UNCLASSIFIED.to_string());
            record.post = Json::Null;
            Ok(wire2::encode_record(&record))
        }
    }

    let r = PanickingInit.run_case_budget(
        &mut IntegrityModel,
        &case("panic-init", 10, &[]),
        Mode::Trace,
        Budget::UNLIMITED,
    );
    assert_eq!(r.status, Status::Fail, "{r:?}");
    assert_eq!(r.steps_agreed, 0);
    assert!(r.prefix.is_empty());
    assert!(r.divergences.is_empty());
    assert!(matches!(
        &r.initialization,
        crate::trace::InitializationEvidence::Observed { record }
            if record.contains("integrity-failure") && record.contains(UNCLASSIFIED)
    ));
    assert!(r.note.as_deref().is_some_and(|note| note.contains(UNCLASSIFIED)));
    crate::trace::validate_initialization_prefix(&r).unwrap();

    let mut forged_pass = r;
    forged_pass.status = Status::Pass;
    assert!(crate::trace::validate_initialization_prefix(&forged_pass).is_err());
}

#[test]
fn passing_prefix_rejects_an_appended_unsupported_transition() {
    let c = case(
        "unsupported-prefix",
        10,
        &[add(1), step("{\"roll\":{\"bound\":\"10\"}}")],
    );
    let mut report = run(&clean(), &c, Mode::Trace);
    assert_eq!(report.status, Status::Unsupported);
    assert_eq!(report.steps_agreed, 1);
    assert_eq!(report.prefix.len(), 2);

    let (_, Some(mut state)) = crate::driver::init_record(&clean(), "unsupported-prefix.init", c.profile, &c.params).unwrap() else {
        unreachable!()
    };
    crate::driver::step_record(&clean(), "unsupported-prefix.s1", c.profile, &mut state, &c.steps[0].input, &c.steps[0].random).unwrap();
    let unsupported = crate::driver::step_record(
        &clean(),
        "unsupported-prefix.s2",
        c.profile,
        &mut state,
        &c.steps[1].input,
        &c.steps[1].random,
    ).unwrap();
    assert!(matches!(unsupported.result, crate::wire::ResultClass::Unsupported(_)));

    report.status = Status::Pass;
    report.steps_agreed = 2;
    report.prefix.push(wire2::comparable(&unsupported));
    assert!(crate::trace::validate_initialization_prefix(&report).is_err());
}

#[test]
fn transition_prefix_records_are_canonical_and_chained_to_initialization() {
    let c = case("prefix-chain", 10, &[add(1), add(2)]);
    let report = run(&clean(), &c, Mode::Trace);
    assert_eq!(report.status, Status::Pass);
    crate::trace::validate_initialization_prefix(&report).unwrap();

    let mutate_last = |mut report: CaseReport, change: fn(&mut crate::wire2::Record)| {
        let raw = report.prefix.last_mut().unwrap();
        let crate::wire2::Reply::Record(mut record) = wire2::parse_reply(raw).unwrap() else {
            unreachable!()
        };
        change(&mut record);
        *raw = wire2::comparable(&record);
        assert!(crate::trace::validate_initialization_prefix(&report).is_err());
    };

    mutate_last(report.clone(), |record| record.id = "prefix-chain.s1".to_string());
    mutate_last(report.clone(), |record| record.kind = wire2::Kind::Init);
    mutate_last(report.clone(), |record| record.domain = "other-domain".to_string());
    mutate_last(report.clone(), |record| record.pre = Json::Null);

    let mut noncanonical = report.clone();
    noncanonical.prefix.last_mut().unwrap().push(' ');
    assert!(crate::trace::validate_initialization_prefix(&noncanonical).is_err());

    let mut wrong_profile = report.clone();
    let last = wrong_profile.prefix.len() - 1;
    wrong_profile.prefix[last] = wrong_profile.prefix[last].replace("reference-v1", "unknown-profile");
    assert!(crate::trace::validate_initialization_prefix(&wrong_profile).is_err());

    mutate_last(report, |record| {
        record.result = crate::wire::ResultClass::IntegrityFailure(UNCLASSIFIED.to_string());
        record.post = Json::Null;
    });
}

#[test]
fn a_production_panic_is_an_integrity_failure_not_a_refusal() {
    let c = case("panic", 10, &[step("{\"reset\":{}}")]);
    let r = run(&faulty(Fault::PanicOnReset), &c, Mode::Trace);
    assert_eq!(r.status, Status::Fail);
    let d = &r.divergences[0];
    assert!(d.production.contains(UNCLASSIFIED), "{d:?}");
    assert!(d.model.contains("applied"));
}

#[test]
fn an_omitted_projection_field_is_reported_by_the_coverage_hook() {
    let sample = clean().init(&sample_params()).unwrap_or_else(|_| unreachable!());
    assert_eq!(coverage_gaps(&clean(), &sample), vec![]);
    let gaps = coverage_gaps(&faulty(Fault::ProjectionDropsLog), &sample);
    assert_eq!(gaps, vec![CoverageGap::ProjectedKeyMissing { field: "log", key: "log" }]);
}

fn sample_params() -> Json {
    let line = "{\"limit\":\"5\",\"schema\":\"synthetic-counter.params/1\",\"start\":\"0\"}";
    let Json::Obj(ms) = crate::wire::parse_record_with(line, crate::wire::V2_LIMITS).unwrap() else {
        unreachable!()
    };
    Json::Obj(ms)
}

#[test]
fn peers_that_fail_to_answer_are_never_passes() {
    struct Silent(ModelError);
    impl Model for Silent {
        fn ask(&mut self, _: &str) -> Result<String, ModelError> {
            Err(std::mem::replace(&mut self.0, ModelError::Closed))
        }
    }
    let c = case("silent", 10, &[add(1)]);
    let t = clean().run_case_budget(&mut Silent(ModelError::Timeout), &c, Mode::Trace, Budget::UNLIMITED);
    assert_eq!(t.status, Status::Inconclusive);
    let k = clean().run_case_budget(&mut Silent(ModelError::Closed), &c, Mode::Trace, Budget::UNLIMITED);
    assert_eq!(k.status, Status::Fail);
    struct Garbage;
    impl Model for Garbage {
        fn ask(&mut self, _: &str) -> Result<String, ModelError> {
            Ok("not json".to_string())
        }
    }
    let g = clean().run_case_budget(&mut Garbage, &c, Mode::Trace, Budget::UNLIMITED);
    assert_eq!(g.status, Status::Fail);
}

#[test]
fn exhausted_budgets_are_inconclusive_and_nothing_is_dropped() {
    let long = case("long", 100, &[add(1), add(1), add(1)]);
    let r = clean().run_case_budget(
        &mut ModelDouble::new(),
        &long,
        Mode::Trace,
        Budget { max_cases: usize::MAX, max_steps_per_case: 2 },
    );
    assert_eq!(r.status, Status::Inconclusive);
    assert_eq!(r.steps_agreed, 2);

    let d = clean();
    let drivers: [&dyn ErasedDriver; 1] = [&d];
    let make = || -> Result<Box<dyn Model + Send>, ModelError> {
        Ok(Box::new(ModelDouble::new()))
    };
    let cases = vec![case("b", 10, &[add(1)]), case("a", 10, &[add(1)]), case("c", 10, &[add(1)])];
    let s = run_suite(cases, Mode::Trace, Budget { max_cases: 2, max_steps_per_case: 9 }, 1, &drivers, &make)
        .unwrap();
    assert_eq!(s.status, Status::Inconclusive);
    let ids: Vec<_> = s.cases.iter().map(|c| (c.id.as_str(), c.status)).collect();
    assert_eq!(ids, [("a", Status::Pass), ("b", Status::Pass), ("c", Status::Inconclusive)]);
}

#[test]
fn suite_reports_are_ordered_by_identity_and_repeatable_across_workers() {
    let d = faulty(Fault::DelayedBonus);
    let drivers: [&dyn ErasedDriver; 1] = [&d];
    let make = || -> Result<Box<dyn Model + Send>, ModelError> {
        Ok(Box::new(ModelDouble::new()))
    };
    let mk = || {
        (0..12)
            .rev()
            .map(|i| {
                let n = (i % 7) + 1;
                case(&format!("case-{i:02}"), 100, &vec![add(1); n])
            })
            .collect::<Vec<_>>()
    };
    let json = |workers| {
        let r = run_suite(mk(), Mode::Trace, Budget::UNLIMITED, workers, &drivers, &make).unwrap();
        assert_eq!(r.status, Status::Fail);
        let ids: Vec<_> = r.cases.iter().map(|c| c.id.clone()).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        assert_eq!(ids, sorted);
        serde_json::to_string(&r).unwrap()
    };
    assert_eq!(json(1), json(4));
    assert_eq!(json(4), json(4));
    let dup = vec![case("same", 10, &[]), case("same", 10, &[])];
    assert!(run_suite(dup, Mode::Trace, Budget::UNLIMITED, 1, &drivers, &make).is_err());
}

#[test]
fn injected_random_values_are_requested_and_compared() {
    let line = "{\"id\":\"rnd\",\"profile\":\"reference-v1\",\"domain\":\"synthetic-counter\",\
        \"params\":{\"limit\":\"100\",\"schema\":\"synthetic-counter.params/1\",\"start\":\"0\"},\
        \"steps\":[{\"input\":{\"roll\":{\"bound\":\"10\"}},\"random\":[\"37\"]},\
        {\"input\":{\"roll\":{\"bound\":\"10\"}},\"random\":[]}]}";
    let c = parse_case(line).unwrap();
    let r = run(&clean(), &c, Mode::Trace);
    // The second roll has no supplied value: both sides say so, and it is unsupported.
    assert_eq!(r.status, Status::Unsupported, "{r:?}");
    assert_eq!(r.steps_agreed, 1);
    let rec_line = r.prefix[1].clone();
    assert!(rec_line.contains("\"random\":[{\"request\":{\"bound\":\"10\",\"tag\":\"roll\"},\"value\":\"37\"}]"));
    assert!(rec_line.contains("\"count\":\"7\""));
}

fn oracle_path() -> std::path::PathBuf {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../lean/.lake/build/bin/oracle");
    assert!(p.exists(), "build the oracle first: (cd verification/lean && lake build oracle)");
    p
}

fn lean() -> crate::oracle::Session {
    crate::oracle::Session::open(&oracle_path(), Duration::from_secs(30)).unwrap()
}

#[test]
fn the_lean_oracle_agrees_with_the_clean_driver_and_finds_each_planted_fault() {
    let walk = case("walk", 100, &[add(1), add(1), add(1), add(1), add(1), add(1)]);
    let r = clean().run_case_budget(&mut lean(), &walk, Mode::Trace, Budget::UNLIMITED);
    assert_eq!(r.status, Status::Pass, "{r:?}");

    let r = faulty(Fault::DelayedBonus).run_case_budget(&mut lean(), &walk, Mode::Trace, Budget::UNLIMITED);
    assert_eq!((r.status, r.steps_agreed, r.divergences[0].step), (Status::Fail, 4, 5));

    let ck = case("ck", 5, &[add(1), step("{\"checkpoint\":{}}"), add(1)]);
    let r = faulty(Fault::CheckpointCorruption).run_case_budget(&mut lean(), &ck, Mode::Trace, Budget::UNLIMITED);
    assert_eq!((r.status, r.divergences[0].step), (Status::Fail, 2));

    let panics = case("pn", 5, &[step("{\"reset\":{}}")]);
    let r = faulty(Fault::PanicOnReset).run_case_budget(&mut lean(), &panics, Mode::Trace, Budget::UNLIMITED);
    assert_eq!(r.status, Status::Fail);
}

#[test]
fn a_dead_oracle_fails_and_a_slow_one_is_inconclusive() {
    use std::io::Write;
    let dir = std::env::temp_dir();
    // A script that reads one request and exits without answering.
    let silent = dir.join(format!("a2v-silent-{}", std::process::id()));
    let slow = dir.join(format!("a2v-slow-{}", std::process::id()));
    std::fs::File::create(&silent).unwrap().write_all(b"#!/bin/sh\nread l\nexit 0\n").unwrap();
    std::fs::File::create(&slow).unwrap().write_all(b"#!/bin/sh\nsleep 5\n").unwrap();
    for p in [&silent, &slow] {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let c = case("dead", 10, &[add(1)]);
    let mut s = crate::oracle::Session::open(&silent, Duration::from_secs(10)).unwrap();
    assert_eq!(clean().run_case_budget(&mut s, &c, Mode::Trace, Budget::UNLIMITED).status, Status::Fail);
    let mut s = crate::oracle::Session::open(&slow, Duration::from_millis(100)).unwrap();
    assert_eq!(
        clean().run_case_budget(&mut s, &c, Mode::Trace, Budget::UNLIMITED).status,
        Status::Inconclusive
    );
    let _ = (std::fs::remove_file(silent), std::fs::remove_file(slow));
}
