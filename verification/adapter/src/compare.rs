//! Compare the production helper against the Lean oracle over the same request lines.
//! Results are ordered by input position, never by completion.

use std::path::Path;

use serde::Serialize;

use crate::serve;
use crate::oracle;
use crate::wire::{self, Reply, ResultClass};

/// Why a case failed. `ResultMismatch` is the detector the semantic mutations expect.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Detector {
    ResultMismatch,
    ProfileMismatch,
    IdMismatch,
    OracleProtocolError,
    OracleMissingReply,
}

impl Detector {
    pub const fn id(self) -> &'static str {
        match self {
            Self::ResultMismatch => "result-mismatch",
            Self::ProfileMismatch => "profile-mismatch",
            Self::IdMismatch => "id-mismatch",
            Self::OracleProtocolError => "oracle-protocol-error",
            Self::OracleMissingReply => "oracle-missing-reply",
        }
    }
}

#[derive(Debug, Serialize)]
pub struct CaseReport {
    pub id: String,
    pub request: String,
    pub oracle: String,
    pub production: String,
    pub detector: Option<Detector>,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub cases: Vec<CaseReport>,
    pub oracle_exit: i32,
}

impl Report {
    pub fn mismatches(&self) -> impl Iterator<Item = &CaseReport> {
        self.cases.iter().filter(|c| c.detector.is_some())
    }
}

pub fn run(oracle_path: &Path, request_lines: &[&str]) -> Result<Report, String> {
    let mut requests = Vec::new();
    for (i, line) in request_lines.iter().enumerate() {
        let req = wire::parse_request(line)
            .map_err(|code| format!("case record {} is not a valid request: {code}", i + 1))?;
        if wire::encode_request(&req) != *line {
            return Err(format!("case record {} is not in canonical form", i + 1));
        }
        requests.push(req);
    }
    let lines: Vec<String> = request_lines.iter().map(|l| (*l).to_string()).collect();
    let (replies, oracle_exit) = oracle::exchange(oracle_path, &lines)?;
    let mut cases = Vec::new();
    for (i, req) in requests.iter().enumerate() {
        let production = serve::execute(req);
        let production_json = wire::encode_result(&production);
        let (oracle_json, detector) = match replies.get(i).map(|l| wire::parse_reply(l)) {
            None => ("<missing>".to_string(), Some(Detector::OracleMissingReply)),
            Some(Err(code)) => (format!("<unparseable: {code}>"), Some(Detector::OracleProtocolError)),
            Some(Ok(Reply::Error { code, .. })) => {
                (format!("<error: {code}>"), Some(Detector::OracleProtocolError))
            }
            Some(Ok(Reply::Result(r))) => {
                let shown = wire::encode_result(&r.outcome);
                let d = if r.id != req.id {
                    Some(Detector::IdMismatch)
                } else if r.profile != req.profile {
                    Some(Detector::ProfileMismatch)
                } else if !same_outcome(&r.outcome, &production) {
                    Some(Detector::ResultMismatch)
                } else {
                    None
                };
                (shown, d)
            }
        };
        cases.push(CaseReport {
            id: req.id.clone(),
            request: wire::encode_request(req),
            oracle: oracle_json,
            production: production_json,
            detector,
        });
    }
    Ok(Report { cases, oracle_exit })
}

fn same_outcome(a: &ResultClass, b: &ResultClass) -> bool {
    a == b
}
