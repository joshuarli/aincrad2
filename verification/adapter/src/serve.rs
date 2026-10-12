//! The adapter answering wire records: one request line in, one response line out.

use crate::ops;
use crate::wire::{self, Request, ResultClass};
use crate::wire2;

/// Name this adapter reports as the `impl` of its responses.
pub const IMPLEMENTATION: &str = "rust-adapter";

/// Calls production for a parsed request.
pub fn execute(req: &Request) -> ResultClass {
    req.bound.execute()
}

/// One request line in, one response line out, and whether the line was a protocol
/// error. `line_no` is the 1-based record number.
pub fn respond(line: &str, line_no: usize) -> (String, bool) {
    if wire::announces_v2(line) {
        return respond_v2(line, line_no);
    }
    match wire::parse_request(line) {
        Ok(req) => {
            let outcome = execute(&req);
            let response = wire::Response {
                id: req.id,
                profile: req.profile,
                implementation: IMPLEMENTATION.to_string(),
                outcome,
            };
            (wire::encode_response(&response), false)
        }
        Err(code) => (wire::encode_error(code, line_no), true),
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

fn respond_v2(line: &str, line_no: usize) -> (String, bool) {
    let answered = wire2::parse_request(line, |d| ops::find_domain(d).is_some()).and_then(|req| {
        let driver = ops::find_domain(&req.domain).expect("the reader checked the domain");
        driver.answer(&req)
    });
    match answered {
        Ok(rec) => (wire2::encode_record(&rec), false),
        Err(code) => (wire::encode_error(code, line_no), true),
    }
}
