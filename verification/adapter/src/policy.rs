//! Pure local evidence policy. A manifest is unsigned evidence, never publisher authority.

use std::collections::{BTreeMap, BTreeSet};
use serde::{Deserialize, Serialize};
use crate::status::{self, Status};

pub const BINDINGS: &[&str] = &[
    "release", "release-id", "release-manifest", "calibration", "executable", "adapter", "engine", "target", "rust-toolchain", "rust-build-toolchain",
    "build-profile", "features", "spec-source", "semantic-closure", "contracts",
    "profile", "lean-toolchain", "lean-dependencies", "checker", "axiom-policy",
    "extraction", "independent-reader", "corpus", "generators", "workload", "case-map",
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Requirement {
    pub contract: String,
    pub class: String,
    pub command: String,
    pub case_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaseEvidence {
    pub case: String,
    pub contract: String,
    pub class: String,
    pub status: Status,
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
    pub evidence: Vec<CaseEvidence>,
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
                } else if req.case_ids.is_empty() || req.case_ids.iter().collect::<BTreeSet<_>>().len() != req.case_ids.len() {
                    reasons.push(format!("empty/duplicate case obligation: {}", req.contract)); Status::Fail
                } else if r.status == Status::Pass {
                    let mut evidence_statuses = Vec::new();
                    for case in &req.case_ids {
                        let found: Vec<_> = r.evidence.iter().filter(|e| e.case == *case && e.contract == req.contract && e.class == req.class).collect();
                        match found.as_slice() {
                            [e] => evidence_statuses.push(e.status),
                            [] => { reasons.push(format!("missing case evidence: {} {} {}", req.contract, req.class, case)); evidence_statuses.push(Status::NotRun); },
                            _ => { reasons.push(format!("duplicate case evidence: {case}")); evidence_statuses.push(Status::Fail); },
                        }
                    }
                    status::aggregate(evidence_statuses)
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
        let req = vec![Requirement { contract: "CMP-06".into(), class: "conformance".into(), command: "check".into(), case_ids: vec!["execution".into()] }];
        let mut r = vec![ResultRecord { evidence: vec![], command: "check".into(), status: Status::Pass, exit: Some(0), completed: true, stdout: "digest".into(), stderr: "digest".into(), observations: Default::default(), reason: "ran".into() }];
        r[0].evidence.push(CaseEvidence { case: "execution".into(), contract: "CMP-06".into(), class: "conformance".into(), status: Status::Pass });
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
    #[test]
    fn dossier_policy_requires_actual_contract_case_evidence() {
        let bindings = BINDINGS.iter().map(|key| (key.to_string(), "pinned".into())).collect();
        let mut requirement = Requirement { contract: "INF-02".into(), class: "conformance".into(), command: "info".into(), case_ids: vec!["view-equivalence".into()] };
        let result = ResultRecord { command: "info".into(), status: Status::Pass, exit: Some(0), completed: true, stdout: String::new(), stderr: String::new(), observations: Default::default(), reason: String::new(), evidence: vec![CaseEvidence { case: "view-equivalence".into(), contract: "INF-02".into(), class: "conformance".into(), status: Status::Pass }] };
        assert_eq!(evaluate(&bindings, &bindings, &[requirement.clone()], &[result.clone()]).status, Status::Pass);
        requirement.contract = "WLD-03".into();
        assert_eq!(evaluate(&bindings, &bindings, &[requirement], &[result]).status, Status::NotRun);
    }
}
