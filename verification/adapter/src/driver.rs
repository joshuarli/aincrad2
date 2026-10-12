//! The production side of a state-bearing domain. A domain implements [`Driver`] over
//! the real engine: it builds a state, applies an input, projects the state and states
//! whether it is valid. It never contains the expected answer; the model is the oracle.
//!
//! Panics from production are caught here and reported as integrity failures: a panic is
//! never turned into a refusal.

// The coverage hook and the field list are an interface for domain lanes and tests;
// this binary's own commands do not read them.
#![allow(dead_code)]

use std::panic::{self, AssertUnwindSafe};

use crate::ops::{UNCLASSIFIED, panic_message};
use crate::profiles::Profile;
use crate::trace::{Budget, Case, CaseReport, Mode, Model};
use crate::wire::{ErrorCode, Json, ResultClass};
use crate::wire2::{Body, Draw, Kind, Record, Request};

/// Why production could not produce a state from parameters or a projection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartError {
    /// The parameters are not well formed for this domain: a wire fault.
    Malformed(ErrorCode),
    /// An ordinary, defined rejection, named by its class.
    Refused(String),
    /// The adapter cannot construct this state (named feature).
    Unsupported(String),
}

/// What a step reports besides the mutation of the state.
pub struct Stepped {
    /// The input as production understood it, normalized.
    pub input: Json,
    pub result: ResultClass,
    pub events: Vec<Json>,
}

/// The injected random values a step may draw, and the draws it made.
pub struct Random<'a> {
    supply: &'a [u64],
    used: usize,
    drawn: Vec<Draw>,
}

impl<'a> Random<'a> {
    pub fn new(supply: &'a [u64]) -> Self {
        Self { supply, used: 0, drawn: Vec::new() }
    }

    /// Takes the next injected value for the described request. `None` means the case
    /// supplied too few values; the step must then answer `unsupported`.
    pub fn draw(&mut self, request: Json) -> Option<u64> {
        let value = *self.supply.get(self.used)?;
        self.used += 1;
        self.drawn.push(Draw { request, value });
        Some(value)
    }
}

/// How one production field appears in the projection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldStatus {
    /// Carried in the projection under this key.
    Projected(&'static str),
    /// Deliberately not carried; the reason is recorded in the domain's extraction register.
    Omitted(&'static str),
}

#[derive(Clone, Copy, Debug)]
pub struct FieldCoverage {
    pub field: &'static str,
    pub status: FieldStatus,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoverageGap {
    /// A field claims a projection key the projection does not carry.
    ProjectedKeyMissing { field: &'static str, key: &'static str },
    /// A field is omitted without a recorded reason.
    OmittedWithoutReason { field: &'static str },
    /// The projection carries a key no production field claims.
    UnclaimedKey { key: String },
}

pub trait Driver: Sync {
    type State;

    /// The domain name on the wire: kebab-case, unique across the table.
    fn name(&self) -> &'static str;

    /// Every field of the production state and where it goes. Write the state's own
    /// destructuring next to this list so a new field breaks the build.
    fn fields(&self) -> Vec<FieldCoverage>;

    /// Builds the initial state from normalized parameters.
    fn init(&self, params: &Json) -> Result<Self::State, StartError>;

    /// Builds a state from a projection (a checkpoint restore or a test constructor).
    /// A domain that cannot returns `Unsupported`.
    fn load(&self, projection: &Json) -> Result<Self::State, StartError>;

    /// The canonical projection: sorted keys, a `schema` member, nothing implicit.
    fn project(&self, state: &Self::State) -> Json;

    /// The domain's own validity rules; the error is the violated rule's class.
    fn validity(&self, state: &Self::State) -> Result<(), String>;

    /// Applies one normalized input. An argument fault is a wire error.
    fn step(
        &self,
        state: &mut Self::State,
        input: &Json,
        random: &mut Random,
    ) -> Result<Stepped, ErrorCode>;

    /// The class of the violated contract for a panic message, if it names one.
    fn panic_class(&self, _message: &str) -> Option<&'static str> {
        None
    }
}

fn integrity(class: Option<&'static str>) -> ResultClass {
    ResultClass::IntegrityFailure(class.unwrap_or(UNCLASSIFIED).to_string())
}

fn shell(kind: Kind, id: &str, profile: Profile, domain: &str) -> Record {
    Record {
        kind,
        id: id.to_string(),
        profile,
        implementation: crate::serve::IMPLEMENTATION.to_string(),
        domain: domain.to_string(),
        pre: Json::Null,
        input: Json::Null,
        result: ResultClass::Ended,
        events: Vec::new(),
        random: Vec::new(),
        post: Json::Null,
    }
}

fn start_failure(e: StartError, rec: &mut Record) -> Result<(), ErrorCode> {
    match e {
        StartError::Malformed(code) => return Err(code),
        StartError::Refused(c) => rec.result = ResultClass::Refused(c),
        StartError::Unsupported(f) => rec.result = ResultClass::Unsupported(f),
    }
    Ok(())
}

/// Production's `init` of a domain, as a record, with the state it built.
pub fn init_record<D: Driver>(
    d: &D,
    id: &str,
    profile: Profile,
    params: &Json,
) -> Result<(Record, Option<D::State>), ErrorCode> {
    let mut rec = shell(Kind::Init, id, profile, d.name());
    rec.input = params.clone();
    match panic::catch_unwind(AssertUnwindSafe(|| d.init(params))) {
        Ok(Ok(state)) => {
            rec.result = ResultClass::Applied(Json::Obj(Vec::new()));
            rec.post = d.project(&state);
            Ok((rec, Some(state)))
        }
        Ok(Err(e)) => {
            start_failure(e, &mut rec)?;
            Ok((rec, None))
        }
        Err(p) => {
            rec.result = integrity(d.panic_class(&panic_message(p.as_ref())));
            Ok((rec, None))
        }
    }
}

/// Production's validity verdict on a state, as a record. `pre` is the state's projection.
pub fn validate_record<D: Driver>(
    d: &D,
    id: &str,
    profile: Profile,
    state: &D::State,
) -> Record {
    let mut rec = shell(Kind::Validate, id, profile, d.name());
    rec.pre = d.project(state);
    rec.result = match d.validity(state) {
        Ok(()) => ResultClass::Applied(Json::Obj(Vec::new())),
        Err(class) => ResultClass::Refused(class),
    };
    rec
}

/// Production's step, as a record. A panic leaves the state unusable and the record's
/// `post` null; the caller must drop the state.
pub fn step_record<D: Driver>(
    d: &D,
    id: &str,
    profile: Profile,
    state: &mut D::State,
    input: &Json,
    supply: &[u64],
) -> Result<Record, ErrorCode> {
    let mut rec = shell(Kind::Transition, id, profile, d.name());
    rec.pre = d.project(state);
    let mut random = Random::new(supply);
    let call = panic::catch_unwind(AssertUnwindSafe(|| d.step(state, input, &mut random)));
    match call {
        Ok(Ok(stepped)) => {
            rec.input = stepped.input;
            rec.result = stepped.result;
            rec.events = stepped.events;
            rec.random = random.drawn;
            let usable = !matches!(rec.result, ResultClass::Unsupported(_));
            rec.post = if usable { d.project(state) } else { Json::Null };
            Ok(rec)
        }
        Ok(Err(code)) => Err(code),
        Err(p) => {
            rec.input = input.clone();
            rec.result = integrity(d.panic_class(&panic_message(p.as_ref())));
            rec.random = random.drawn;
            Ok(rec)
        }
    }
}

/// The coverage hook: how the projection of a sample state differs from what the
/// production fields claim. An empty list means every field is either carried or
/// omitted for a recorded reason, and nothing in the projection is unclaimed.
pub fn coverage_gaps<D: Driver>(d: &D, sample: &D::State) -> Vec<CoverageGap> {
    let fields = d.fields();
    let projection = d.project(sample);
    let keys: Vec<&str> = match &projection {
        Json::Obj(ms) => ms.iter().map(|(k, _)| k.as_str()).collect(),
        _ => Vec::new(),
    };
    let mut gaps = Vec::new();
    for f in &fields {
        match f.status {
            FieldStatus::Projected(key) if !keys.contains(&key) => {
                gaps.push(CoverageGap::ProjectedKeyMissing { field: f.field, key });
            }
            FieldStatus::Omitted("") => {
                gaps.push(CoverageGap::OmittedWithoutReason { field: f.field });
            }
            _ => {}
        }
    }
    for k in keys {
        let claimed = k == "schema"
            || fields.iter().any(|f| matches!(f.status, FieldStatus::Projected(key) if key == k));
        if !claimed {
            gaps.push(CoverageGap::UnclaimedKey { key: k.to_string() });
        }
    }
    gaps
}

/// A registered domain, type-erased: answers wire requests from projections and runs
/// whole cases against a model.
pub trait ErasedDriver: Sync {
    fn name(&self) -> &'static str;
    fn fields(&self) -> Vec<FieldCoverage>;
    /// Answers one version 2 request from production, statelessly (the state is built
    /// from the request's projection by `load`).
    fn answer(&self, req: &Request) -> Result<Record, ErrorCode>;
    fn run_case_budget(
        &self,
        model: &mut dyn Model,
        case: &Case,
        mode: Mode,
        budget: Budget,
    ) -> CaseReport;
}

impl<D: Driver> ErasedDriver for D {
    fn name(&self) -> &'static str {
        Driver::name(self)
    }

    fn fields(&self) -> Vec<FieldCoverage> {
        Driver::fields(self)
    }

    fn answer(&self, req: &Request) -> Result<Record, ErrorCode> {
        match &req.body {
            Body::Init { params } => init_record(self, &req.id, req.profile, params).map(|r| r.0),
            Body::Validate { state } => {
                let mut rec = shell(Kind::Validate, &req.id, req.profile, Driver::name(self));
                match self.load(state) {
                    Ok(s) => Ok(validate_record(self, &req.id, req.profile, &s)),
                    Err(e) => {
                        rec.pre = state.clone();
                        start_failure(e, &mut rec)?;
                        Ok(rec)
                    }
                }
            }
            Body::Transition { pre, input, random } => match self.load(pre) {
                Ok(mut s) => step_record(self, &req.id, req.profile, &mut s, input, random),
                Err(e) => {
                    let mut rec = shell(Kind::Transition, &req.id, req.profile, Driver::name(self));
                    rec.pre = pre.clone();
                    rec.input = input.clone();
                    start_failure(e, &mut rec)?;
                    Ok(rec)
                }
            },
        }
    }

    fn run_case_budget(
        &self,
        model: &mut dyn Model,
        case: &Case,
        mode: Mode,
        budget: Budget,
    ) -> CaseReport {
        crate::trace::run_case_budget(self, model, case, mode, budget)
    }
}
