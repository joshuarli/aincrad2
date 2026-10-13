//! Conformance modes over a state-bearing domain.
//!
//! *Transition*: both sides start from independently built and validated equivalent
//! preconditions, take one input, and the complete result is compared.
//!
//! *Trace*: each side is initialized once and advanced through the same inputs. The model
//! state is only ever the model's own previous post-state: it is never overwritten with
//! production's. The run stops at the first divergence and keeps it with the agreed prefix.
//!
//! *Diagnostic resync*: after a divergence the model state is replaced by production's
//! projection so later divergences can be listed. It exists to help read a failure and
//! can never pass.
//!
//! Case results are ordered by case identity, never by worker completion.

// Single-case entry points and the diagnostic mode are an interface for domain lanes and
// tests; the command line reaches them through `run_suite`.
#![allow(dead_code)]

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde::{Deserialize, Serialize};

use crate::driver::{Driver, ErasedDriver, init_record, step_record, validate_record};
use crate::profiles::Profile;
use crate::status::{Status, aggregate};
use crate::wire::{ErrorCode, Json, ResultClass, V2_LIMITS, keys_exact, parse_record_with, valid_id};
use crate::wire2::{self, Body, Record, Reply, Request};

/// One peer that answers version 2 request lines: the Lean oracle, or a test double.
pub trait Model {
    fn ask(&mut self, line: &str) -> Result<String, ModelError>;
}

#[derive(Debug)]
pub enum ModelError {
    /// No reply within the time allowed: the check is inconclusive.
    Timeout,
    /// The peer closed its output without answering: the check fails.
    Closed,
    Io(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    Transition,
    Trace,
    DiagnosticResync,
}

impl Mode {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Transition => "transition",
            Self::Trace => "trace",
            Self::DiagnosticResync => "diagnostic-resync",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub input: Json,
    pub random: Vec<u64>,
}

/// A case: a domain, its initial parameters and the inputs applied in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    pub id: String,
    pub profile: Profile,
    pub domain: String,
    pub params: Json,
    pub steps: Vec<Step>,
}

/// The longest case identity: calls derive their wire identities by appending a suffix
/// of at most 12 characters, and a reduced case appends `.min` to its original's identity.
const MAX_CASE_ID: usize = 52;

/// Reads one case line: `{"id","profile","domain","params","steps":[{"input","random"}]}`.
pub fn parse_case(line: &str) -> Result<Case, ErrorCode> {
    let Json::Obj(top) = parse_record_with(line, V2_LIMITS)? else {
        return Err(ErrorCode::WrongType);
    };
    keys_exact(&top, &["id", "profile", "domain", "params", "steps"])?;
    let (Json::Str(id), Json::Str(profile), Json::Str(domain)) =
        (&top[0].1, &top[1].1, &top[2].1)
    else {
        return Err(ErrorCode::WrongType);
    };
    if !valid_id(id) || id.len() > MAX_CASE_ID {
        return Err(ErrorCode::BadId);
    }
    let profile = Profile::of_id(profile).ok_or(ErrorCode::UnknownProfile)?;
    wire2::check_projection(&top[3].1)?;
    let Json::Arr(raw) = &top[4].1 else { return Err(ErrorCode::WrongType) };
    let mut steps = Vec::with_capacity(raw.len());
    for s in raw {
        let Json::Obj(fields) = s else { return Err(ErrorCode::WrongType) };
        keys_exact(fields, &["input", "random"])?;
        wire2::check_input(&fields[0].1)?;
        let Json::Arr(values) = &fields[1].1 else { return Err(ErrorCode::WrongType) };
        let mut random = Vec::with_capacity(values.len());
        for v in values {
            let Json::Str(t) = v else { return Err(ErrorCode::WrongType) };
            random.push(wire2::parse_u64(t)?);
        }
        steps.push(Step { input: fields[0].1.clone(), random });
    }
    Ok(Case { id: id.clone(), profile, domain: domain.clone(), params: top[3].1.clone(), steps })
}

/// The first place two sides stated different things.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Divergence {
    /// 0 is the initialization; step `n` is the nth input.
    pub step: usize,
    pub call: String,
    pub field: String,
    pub model: String,
    pub production: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "kebab-case", deny_unknown_fields)]
pub enum InitializationEvidence {
    NotObserved,
    Observed { record: String },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaseReport {
    pub id: String,
    pub mode: Mode,
    pub status: Status,
    /// A diagnostic report never counts toward a pass.
    pub diagnostic: bool,
    /// The exact comparable initialization record, captured before it is judged.
    pub initialization: InitializationEvidence,
    pub steps_requested: usize,
    pub steps_agreed: usize,
    /// The agreed records, in the form both sides stated them.
    pub prefix: Vec<String>,
    pub divergences: Vec<Divergence>,
    #[serde(deserialize_with = "deserialize_required_option")]
    pub note: Option<String>,
}

fn deserialize_required_option<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer)
}

impl CaseReport {
    fn new(case: &Case, mode: Mode) -> Self {
        Self {
            id: case.id.clone(),
            mode,
            status: Status::NotRun,
            diagnostic: mode == Mode::DiagnosticResync,
            initialization: InitializationEvidence::NotObserved,
            steps_requested: case.steps.len(),
            steps_agreed: 0,
            prefix: Vec::new(),
            divergences: Vec::new(),
            note: None,
        }
    }
}

/// Limits on how much one run explores. Running out is inconclusive, never a pass.
#[derive(Clone, Copy, Debug)]
pub struct Budget {
    pub max_cases: usize,
    pub max_steps_per_case: usize,
}

impl Budget {
    pub const UNLIMITED: Self = Self { max_cases: usize::MAX, max_steps_per_case: usize::MAX };
}

struct Halt {
    status: Status,
    note: String,
}

fn halt(status: Status, note: impl Into<String>) -> Halt {
    Halt { status, note: note.into() }
}

fn ask(model: &mut dyn Model, req: &Request) -> Result<Record, Halt> {
    let line = wire2::encode_request(req);
    let reply = model.ask(&line).map_err(|e| match e {
        ModelError::Timeout => halt(Status::Inconclusive, "the model did not answer in time"),
        ModelError::Closed => halt(Status::Fail, "the model ended its output without answering"),
        ModelError::Io(m) => halt(Status::Fail, format!("the model failed: {m}")),
    })?;
    match wire2::parse_reply(&reply) {
        Err(code) => Err(halt(Status::Fail, format!("unparseable model reply: {code}"))),
        Ok(Reply::Error { code, line }) => {
            Err(halt(Status::Fail, format!("the model refused the request: {code} at record {line}")))
        }
        Ok(Reply::Record(r)) => {
            if r.id != req.id || r.kind != req.kind() || r.profile != req.profile || r.domain != req.domain
            {
                return Err(halt(Status::Fail, "the model answered a different request"));
            }
            Ok(*r)
        }
    }
}

fn first_difference(step: usize, m: &Record, p: &Record) -> Option<Divergence> {
    let enc = |j: &Json| crate::wire::encode_json(j);
    let fields: [(&'static str, String, String); 6] = [
        ("pre", enc(&m.pre), enc(&p.pre)),
        ("input", enc(&m.input), enc(&p.input)),
        ("result", crate::wire::encode_result(&m.result), crate::wire::encode_result(&p.result)),
        (
            "events",
            m.events.iter().map(enc).collect::<Vec<_>>().join(","),
            p.events.iter().map(enc).collect::<Vec<_>>().join(","),
        ),
        (
            "random",
            format!("{:?}", m.random.iter().map(|d| (enc(&d.request), d.value)).collect::<Vec<_>>()),
            format!("{:?}", p.random.iter().map(|d| (enc(&d.request), d.value)).collect::<Vec<_>>()),
        ),
        ("post", enc(&m.post), enc(&p.post)),
    ];
    fields.into_iter().find(|(_, a, b)| a != b).map(|(field, model, production)| Divergence {
        step,
        call: m.kind.id().to_string(),
        field: field.to_string(),
        model,
        production,
    })
}

fn unsupported_in(m: &Record, p: &Record) -> Option<String> {
    [m, p].into_iter().find_map(|r| match &r.result {
        ResultClass::Unsupported(f) => Some(f.clone()),
        _ => None,
    })
}

fn request(case: &Case, suffix: &str, body: Body) -> Request {
    Request {
        id: format!("{}.{suffix}", case.id),
        profile: case.profile,
        domain: case.domain.clone(),
        body,
    }
}

/// The canonical case line: what `parse_case` reads back.
pub fn encode_case(c: &Case) -> String {
    use crate::wire::encode_json;
    let steps: Vec<String> = c
        .steps
        .iter()
        .map(|s| {
            format!(
                "{{\"input\":{},\"random\":[{}]}}",
                encode_json(&s.input),
                s.random.iter().map(|v| format!("\"{v}\"")).collect::<Vec<_>>().join(",")
            )
        })
        .collect();
    format!(
        "{{\"id\":\"{}\",\"profile\":\"{}\",\"domain\":\"{}\",\"params\":{},\"steps\":[{}]}}",
        c.id,
        c.profile.id(),
        c.domain,
        encode_json(&c.params),
        steps.join(",")
    )
}

/// Runs one case against the model with production driver `d`.
pub fn run_case<D: Driver>(d: &D, model: &mut dyn Model, case: &Case, mode: Mode) -> CaseReport {
    run_case_budget(d, model, case, mode, Budget::UNLIMITED)
}

pub fn run_case_budget<D: Driver>(
    d: &D,
    model: &mut dyn Model,
    case: &Case,
    mode: Mode,
    budget: Budget,
) -> CaseReport {
    let mut report = CaseReport::new(case, mode);
    match drive(d, model, case, mode, budget, &mut report) {
        Ok(status) => report.status = status,
        Err(h) => {
            report.status = h.status;
            report.note = Some(h.note);
        }
    }
    report
}

/// Checks one call. `Ok(true)` agreed; `Ok(false)` diverged (recorded); `Err` is a halt
/// for an unsupported feature.
fn judge(report: &mut CaseReport, step: usize, m: &Record, p: &Record) -> Result<bool, Halt> {
    if let Some(feature) = unsupported_in(m, p) {
        return Err(halt(Status::Unsupported, format!("step {step}: unsupported feature {feature}")));
    }
    match first_difference(step, m, p) {
        None => Ok(true),
        Some(d) => {
            report.divergences.push(d);
            Ok(false)
        }
    }
}

fn drive<D: Driver>(
    d: &D,
    model: &mut dyn Model,
    case: &Case,
    mode: Mode,
    budget: Budget,
    report: &mut CaseReport,
) -> Result<Status, Halt> {
    if mode == Mode::Transition && case.steps.len() != 1 {
        return Err(halt(Status::Fail, "transition mode takes exactly one step"));
    }
    let diagnostic = mode == Mode::DiagnosticResync;

    // Initialization: each side builds its own state from the same parameters.
    let m0 = ask(model, &request(case, "init", Body::Init { params: case.params.clone() }))?;
    let (p0, state) = init_record(d, &format!("{}.init", case.id), case.profile, &case.params)
        .map_err(|c| halt(Status::Fail, format!("production rejected the parameters: {c}")))?;
    report.initialization = InitializationEvidence::Observed { record: wire2::comparable(&p0) };
    if !judge(report, 0, &m0, &p0)? {
        return Ok(Status::Fail);
    }
    let Some(mut state) = state else {
        if let ResultClass::IntegrityFailure(class) = &p0.result {
            return Err(halt(Status::Fail, format!("matched initialization integrity failure: {class}")));
        }
        return Ok(if case.steps.is_empty() && !diagnostic {
            Status::Pass
        } else {
            Status::Inconclusive
        });
    };
    report.prefix.push(wire2::comparable(&p0));

    // Preconditions are validated on both sides before anything is applied.
    let mut model_state = m0.post.clone();
    if !check_validity(d, model, case, &state, &model_state, "v0", 0, report)? {
        return Ok(Status::Fail);
    }

    let allowed = case.steps.len().min(budget.max_steps_per_case);
    for (i, step) in case.steps.iter().take(allowed).enumerate() {
        let n = i + 1;
        let m = ask(
            model,
            &request(
                case,
                &format!("s{n}"),
                Body::Transition {
                    pre: model_state.clone(),
                    input: step.input.clone(),
                    random: step.random.clone(),
                },
            ),
        )?;
        let id = format!("{}.s{n}", case.id);
        let p = step_record(d, &id, case.profile, &mut state, &step.input, &step.random)
            .map_err(|c| halt(Status::Fail, format!("step {n}: production rejected the input: {c}")))?;
        if judge(report, n, &m, &p)? {
            report.steps_agreed = n;
            report.prefix.push(wire2::comparable(&p));
            if let ResultClass::IntegrityFailure(class) = &p.result {
                return Err(halt(Status::Fail, format!("matched step {n} integrity failure: {class}")));
            }
        } else if diagnostic {
            if p.post == Json::Null {
                break;
            }
            // Diagnostic only: the model is forced onto production's state.
            model_state = p.post.clone();
            continue;
        } else {
            return Ok(Status::Fail);
        }
        if m.post == Json::Null {
            // Both sides agree the step left no state to continue from.
            return Ok(if n == case.steps.len() { Status::Pass } else { Status::Inconclusive });
        }
        model_state = m.post.clone();
        if !check_validity(d, model, case, &state, &model_state, &format!("v{n}"), n, report)?
            && !diagnostic
        {
            return Ok(Status::Fail);
        }
    }

    if !report.divergences.is_empty() {
        return Ok(Status::Fail);
    }
    if diagnostic || allowed < case.steps.len() {
        report.note = Some(if diagnostic {
            "diagnostic replay: not evidence".to_string()
        } else {
            format!("step budget of {} reached", budget.max_steps_per_case)
        });
        return Ok(Status::Inconclusive);
    }
    Ok(Status::Pass)
}

/// Both sides state whether the current state is valid; the statements must agree and
/// the state must be valid.
#[allow(clippy::too_many_arguments)]
fn check_validity<D: Driver>(
    d: &D,
    model: &mut dyn Model,
    case: &Case,
    state: &D::State,
    model_state: &Json,
    suffix: &str,
    step: usize,
    report: &mut CaseReport,
) -> Result<bool, Halt> {
    let m = ask(model, &request(case, suffix, Body::Validate { state: model_state.clone() }))?;
    let p = validate_record(d, &format!("{}.{suffix}", case.id), case.profile, state);
    if !judge(report, step, &m, &p)? {
        return Ok(false);
    }
    match &m.result {
        ResultClass::Applied(_) => Ok(true),
        other => Err(halt(
            Status::Inconclusive,
            format!("step {step}: both sides state the state is not valid: {}", crate::wire::encode_result(other)),
        )),
    }
}

pub const CONFORM_REPORT_SCHEMA: &str = "a2-verification-conform/2";

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuiteReport {
    pub schema: String,
    pub status: Status,
    pub cases: Vec<CaseReport>,
}

/// Validates the observed initialization record and its relationship to the agreed prefix.
/// Callers with the registered corpus can additionally bind it to nominal input fields.
pub(crate) fn validate_initialization_prefix(case: &CaseReport) -> Result<(), String> {
    let InitializationEvidence::Observed { record: raw_record } = &case.initialization else {
        if !case.prefix.is_empty() || case.steps_agreed != 0 || case.status == Status::Pass {
            return Err(format!("case {} has no initialization observation for its result", case.id));
        }
        if !case.divergences.is_empty() {
            return Err(format!("case {} has divergences without an initialization observation", case.id));
        }
        return Ok(());
    };

    let parsed = crate::wire2::parse_reply(raw_record)
        .map_err(|error| format!("case {} has an invalid initialization record: {error}", case.id))?;
    let crate::wire2::Reply::Record(record) = parsed else {
        return Err(format!("case {} initialization evidence is not a record", case.id));
    };
    if crate::wire2::comparable(&record) != *raw_record {
        return Err(format!("case {} initialization record is not canonical", case.id));
    }
    if !crate::wire::valid_id(&case.id)
        || !crate::wire::valid_id(&record.id)
        || record.kind != crate::wire2::Kind::Init
        || record.id != format!("{}.init", case.id)
        || crate::ops::find_domain(&record.domain).is_none()
        || !matches!(&record.pre, crate::wire::Json::Null)
    {
        return Err(format!("case {} has a malformed comparable initialization record", case.id));
    }
    crate::wire2::check_projection(&record.input)
        .map_err(|error| format!("case {} initialization parameters are invalid: {error}", case.id))?;
    if !record.events.is_empty() || !record.random.is_empty() {
        return Err(format!("case {} initialization record carries events or random draws", case.id));
    }

    let applied = match &record.result {
        crate::wire::ResultClass::Applied(crate::wire::Json::Obj(payload)) if payload.is_empty() => true,
        crate::wire::ResultClass::Refused(class) if !class.is_empty() => false,
        crate::wire::ResultClass::Unsupported(feature) if !feature.is_empty() => false,
        crate::wire::ResultClass::IntegrityFailure(class) if !class.is_empty() => false,
        _ => return Err(format!("case {} has an invalid initialization result", case.id)),
    };
    let has_state = !matches!(&record.post, crate::wire::Json::Null);
    if applied != has_state {
        return Err(format!("case {} initialization result disagrees with its post-state", case.id));
    }
    if has_state {
        crate::wire2::check_projection(&record.post)
            .map_err(|error| format!("case {} initialization post-state is invalid: {error}", case.id))?;
    }

    let init_diverged = case.divergences.iter().any(|divergence| divergence.step == 0);
    if init_diverged {
        if case.status != Status::Fail || case.steps_agreed != 0 || !case.prefix.is_empty() {
            return Err(format!("case {} has an inconsistent initialization divergence", case.id));
        }
        return Ok(());
    }
    if has_state {
        if case.prefix.first() != Some(raw_record)
            || case.prefix.len() != case.steps_agreed.saturating_add(1)
        {
            return Err(format!("case {} initialization record disagrees with its prefix", case.id));
        }
        let mut previous_post = record.post.clone();
        for (step, raw_record) in case.prefix.iter().enumerate().skip(1) {
            let parsed = crate::wire2::parse_reply(raw_record)
                .map_err(|error| format!("case {} has an invalid transition record: {error}", case.id))?;
            let crate::wire2::Reply::Record(transition) = parsed else {
                return Err(format!("case {} transition evidence is not a record", case.id));
            };
            if crate::wire2::comparable(&transition) != *raw_record {
                return Err(format!("case {} transition record is not canonical", case.id));
            }
            if transition.kind != crate::wire2::Kind::Transition
                || transition.id != format!("{}.s{step}", case.id)
                || transition.profile != record.profile
                || transition.domain != record.domain
            {
                return Err(format!("case {} has a malformed transition record", case.id));
            }
            if previous_post == crate::wire::Json::Null || transition.pre != previous_post {
                return Err(format!("case {} transition pre-state disagrees with its preceding post-state", case.id));
            }
            crate::wire2::check_input(&transition.input)
                .map_err(|error| format!("case {} transition input is invalid: {error}", case.id))?;
            let no_state = matches!(
                &transition.result,
                crate::wire::ResultClass::Unsupported(_) | crate::wire::ResultClass::IntegrityFailure(_)
            );
            if no_state != matches!(&transition.post, crate::wire::Json::Null) {
                return Err(format!("case {} transition result disagrees with its post-state", case.id));
            }
            if case.status == Status::Pass && no_state {
                return Err(format!("case {} passes with an unsupported or integrity-failed transition", case.id));
            }
            if let crate::wire::ResultClass::IntegrityFailure(class) = &transition.result {
                let expected_note = format!("matched step {step} integrity failure: {class}");
                if case.status != Status::Fail || case.note.as_deref() != Some(expected_note.as_str()) {
                    return Err(format!("case {} has an inconsistent transition integrity failure", case.id));
                }
            }
            if matches!(&transition.result, crate::wire::ResultClass::Refused(_)) && transition.post != transition.pre {
                return Err(format!("case {} refusal changed its state", case.id));
            }
            if !matches!(&transition.post, crate::wire::Json::Null) {
                crate::wire2::check_projection(&transition.post)
                    .map_err(|error| format!("case {} transition post-state is invalid: {error}", case.id))?;
            } else if step != case.prefix.len() - 1 {
                return Err(format!("case {} continues after a transition produced no state", case.id));
            }
            previous_post = transition.post.clone();
        }
        if case.status == Status::Pass && case.steps_agreed != case.steps_requested {
            return Err(format!("case {} passes without completing its requested steps", case.id));
        }
    } else {
        if !case.prefix.is_empty() || case.steps_agreed != 0 {
            return Err(format!("case {} has a prefix after initialization produced no state", case.id));
        }
        match &record.result {
            crate::wire::ResultClass::IntegrityFailure(class) => {
                let expected_note = format!("matched initialization integrity failure: {class}");
                if case.status != Status::Fail || case.note.as_deref() != Some(expected_note.as_str()) {
                    return Err(format!("case {} has an inconsistent initialization integrity failure", case.id));
                }
            }
            crate::wire::ResultClass::Unsupported(_) if case.status == Status::Pass => {
                return Err(format!("case {} passes after unsupported initialization", case.id));
            }
            _ => {}
        }
        if case.status == Status::Pass && case.steps_requested != 0 {
            return Err(format!("case {} passes nonempty work without an initialized state", case.id));
        }
    }
    Ok(())
}

/// Runs every case, in parallel when `workers > 1`. Cases are sorted by identity and the
/// report lists them in that order, so equal inputs give equal report bytes. Cases beyond
/// the budget are listed as inconclusive, never dropped.
pub fn run_suite(
    mut cases: Vec<Case>,
    mode: Mode,
    budget: Budget,
    workers: usize,
    drivers: &[&dyn ErasedDriver],
    make_model: &(dyn Fn() -> Result<Box<dyn Model + Send>, ModelError> + Sync),
) -> Result<SuiteReport, String> {
    cases.sort_by(|a, b| a.id.cmp(&b.id));
    if let Some(w) = cases.windows(2).find(|w| w[0].id == w[1].id) {
        return Err(format!("duplicate case identity {}", w[0].id));
    }
    let take = cases.len().min(budget.max_cases);
    let slots: Mutex<Vec<Option<CaseReport>>> = Mutex::new(vec![None; take]);
    let next = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..workers.clamp(1, take.max(1)) {
            s.spawn(|| {
                let mut model = make_model();
                loop {
                    let i = next.fetch_add(1, Ordering::SeqCst);
                    if i >= take {
                        break;
                    }
                    let case = &cases[i];
                    let report = match (&mut model, drivers.iter().find(|d| d.name() == case.domain)) {
                        (Err(e), _) => failed(case, mode, format!("cannot start the model: {e:?}")),
                        (_, None) => failed(case, mode, format!("no driver for domain {}", case.domain)),
                        (Ok(m), Some(drv)) => {
                            drv.run_case_budget(m.as_mut(), case, mode, budget)
                        }
                    };
                    slots.lock().expect("report lock")[i] = Some(report);
                }
            });
        }
    });
    let mut reports: Vec<CaseReport> = slots
        .into_inner()
        .expect("report lock")
        .into_iter()
        .map(|r| r.expect("every claimed case reports"))
        .collect();
    for case in &cases[take..] {
        let mut r = CaseReport::new(case, mode);
        r.status = Status::Inconclusive;
        r.note = Some(format!("case budget of {} reached", budget.max_cases));
        reports.push(r);
    }
    let status = if reports.iter().any(|r| r.diagnostic) {
        // A diagnostic replay is never evidence; the suite cannot pass on it.
        aggregate(reports.iter().map(|r| r.status).chain([Status::Inconclusive]))
    } else {
        aggregate(reports.iter().map(|r| r.status))
    };
    Ok(SuiteReport { schema: CONFORM_REPORT_SCHEMA.to_string(), status, cases: reports })
}

fn failed(case: &Case, mode: Mode, note: String) -> CaseReport {
    let mut r = CaseReport::new(case, mode);
    r.status = Status::Fail;
    r.note = Some(note);
    r
}
