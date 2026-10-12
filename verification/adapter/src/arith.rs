//! Drives the production fixed-point helpers. This is a call-and-classify layer: the
//! expected answer never appears here, only what the production function did.

use std::any::Any;
use std::panic::{self, AssertUnwindSafe};

use a2_base::fixed::{mul_div, mul_div_wide, try_mul_div_wide};

use crate::wire::{FailureClass, OpName, Outcome, Request};

/// Silences the default panic report: a caught panic is reported as a result, not as
/// stderr noise. Process-wide, called once at start.
pub fn install_quiet_panic_hook() {
    panic::set_hook(Box::new(|_| {}));
}

/// Names the production contract a panic message belongs to. The strings are the
/// assertion and `expect` messages of `a2_base::fixed`; a message that matches none is
/// reported as unclassified, which never agrees with the oracle.
fn classify_panic(payload: &(dyn Any + Send)) -> FailureClass {
    let message = payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_default();
    if message.contains("divisor must be positive") {
        FailureClass::DivisorNotPositive
    } else if message.contains("product overflows i64") {
        FailureClass::ProductOverflow
    } else if message.contains("quotient overflows i64") {
        FailureClass::QuotientOverflow
    } else {
        FailureClass::Unclassified
    }
}

/// Calls the production helper. A panic never leaves this function: it becomes an
/// integrity failure carrying the class of the violated contract.
pub fn execute(req: &Request) -> Outcome {
    let (a, b, c) = (req.a, req.b, req.c);
    let call = panic::catch_unwind(AssertUnwindSafe(|| match req.op {
        OpName::MulDiv => Outcome::Applied(mul_div(a, b, c)),
        OpName::MulDivWide => Outcome::Applied(mul_div_wide(a, b, c)),
        OpName::TryMulDivWide => match try_mul_div_wide(a, b, c) {
            Ok(v) => Outcome::Applied(v),
            Err(_) => Outcome::Refused(FailureClass::QuotientOverflow),
        },
    }));
    match call {
        Ok(outcome) => outcome,
        Err(payload) => Outcome::IntegrityFailure(classify_panic(payload.as_ref())),
    }
}

/// Name this adapter reports as the `impl` of its responses.
pub const IMPLEMENTATION: &str = "rust-adapter";

/// One request line in, one response line out, and whether the line was a protocol
/// error. `line` is the 1-based record number.
pub fn respond(line: &str, line_no: usize) -> (String, bool) {
    match crate::wire::parse_request(line) {
        Ok(req) => {
            let outcome = execute(&req);
            let response = crate::wire::Response {
                id: req.id,
                profile: req.profile,
                implementation: IMPLEMENTATION.to_string(),
                outcome,
            };
            (crate::wire::encode_response(&response), false)
        }
        Err(code) => (crate::wire::encode_error(code, line_no), true),
    }
}

/// Splits a JSON Lines text into records. A final newline does not make an empty record.
pub fn records(text: &str) -> Vec<&str> {
    let mut v: Vec<&str> = text.split('\n').collect();
    if v.last() == Some(&"") {
        v.pop();
    }
    v
}
