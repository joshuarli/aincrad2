//! Pure local evidence policy. A manifest is unsigned evidence, never publisher authority.

use std::collections::{BTreeMap, BTreeSet};
use serde::{Deserialize, Serialize};
use crate::status::{self, Status};

pub const BINDINGS: &[&str] = &[
    "release", "release-id", "release-manifest", "calibration", "executable", "adapter", "engine", "target", "rust-toolchain", "rust-build-toolchain",
    "build-profile", "features", "spec-source", "semantic-closure", "contracts",
    "profile", "lean-toolchain", "lean-dependencies", "checker", "axiom-policy",
    "extraction", "independent-reader", "corpus", "generators", "workload",
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Requirement {
    pub contract: String,
    pub class: String,
    pub command: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResultRecord {
    pub command: String,
    pub status: Status,
    pub exit: Option<i32>,
    pub completed: bool,
    pub stdout: String,
    pub stderr: String,
    pub observations: BTreeMap<String, String>,
    pub reason: String,
}

#[derive(Debug, Serialize)]
pub struct Decision {
    pub status: Status,
    pub reasons: Vec<String>,
}

/// Expected bindings and obligations come from the separately nominated request,
/// never from the candidate's own claim about what it was asked to establish.
pub fn evaluate(
    expected: &BTreeMap<String, String>, observed: &BTreeMap<String, String>,
    required: &[Requirement], results: &[ResultRecord],
) -> Decision {
    let mut reasons = Vec::new();
    let mut statuses = Vec::new();
    for key in BINDINGS {
        match (expected.get(*key), observed.get(*key)) {
            (Some(a), Some(b)) if !a.is_empty() && a == b => {},
            _ => { reasons.push(format!("binding mismatch: {key}")); statuses.push(Status::Fail); }
        }
    }
    if expected != observed {
        reasons.push("binding set differs from nomination".into());
        statuses.push(Status::Fail);
    }
    let mut seen = BTreeSet::new();
    for result in results {
        if !seen.insert(&result.command) {
            reasons.push(format!("duplicate result: {}", result.command));
            statuses.push(Status::Fail);
        }
    }
    if required.is_empty() { reasons.push("no obligations requested".into()); statuses.push(Status::NotRun); }
    for req in required {
        match results.iter().find(|r| r.command == req.command) {
            None => { reasons.push(format!("missing {} {}: {}", req.contract, req.class, req.command)); statuses.push(Status::NotRun); },
            Some(r) => {
                let s = if r.status == Status::Pass && (!r.completed || r.exit != Some(0)) {
                    reasons.push(format!("invalid passing result: {}", r.command)); Status::Fail
                } else { r.status };
                if s != Status::Pass { reasons.push(format!("{} {}: {} ({})", req.contract, req.class, r.command, s.id())); }
                statuses.push(s);
            }
        }
    }
    Decision { status: status::aggregate(statuses), reasons }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dossier_policy_rejects_rebinding_and_missing_results() {
        let b: BTreeMap<_, _> = BINDINGS.iter().map(|k| (k.to_string(), "pinned".into())).collect();
        let req = vec![Requirement { contract: "CMP-06".into(), class: "conformance".into(), command: "check".into() }];
        let mut r = vec![ResultRecord { command: "check".into(), status: Status::Pass, exit: Some(0), completed: true, stdout: "digest".into(), stderr: "digest".into(), observations: Default::default(), reason: "ran".into() }];
        assert_eq!(evaluate(&b, &b, &req, &r).status, Status::Pass);
        for key in BINDINGS {
            let mut wrong = b.clone(); wrong.insert(key.to_string(), "other".into());
            assert_eq!(evaluate(&b, &wrong, &req, &r).status, Status::Fail, "{key}");
        }
        assert_eq!(evaluate(&b, &b, &req, &[]).status, Status::NotRun);
        for s in [Status::Fail, Status::NotRun, Status::Inconclusive, Status::Unsupported, Status::NotApplicable] {
            r[0].status = s; assert_eq!(evaluate(&b, &b, &req, &r).status, s);
        }
        r[0].status = Status::Pass; r[0].completed = false;
        assert_eq!(evaluate(&b, &b, &req, &r).status, Status::Fail);
        assert_eq!(evaluate(&b, &b, &[], &[]).status, Status::NotRun);
    }
}
