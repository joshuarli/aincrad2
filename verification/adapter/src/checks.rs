//! The register checks: `contracts`, `coverage`, `matrix`, `mutations`. Each produces
//! requirements with a status; the exit code is zero only when the aggregate is `pass`.
//! A requirement whose subject does not exist yet is `not-run`, never a failure and
//! never a pass.

use std::collections::BTreeSet;
use std::path::Path;

use crate::evidence::{DetectionRecord, digest_file};
use crate::ops;
use crate::registers::*;
use crate::status::{Status, aggregate, exit_code};

pub struct Requirement {
    pub name: String,
    pub status: Status,
    pub details: Vec<String>,
}

impl Requirement {
    fn new(name: impl Into<String>, status: Status, details: Vec<String>) -> Self {
        Self { name: name.into(), status, details }
    }
}

/// Prints the requirements and returns the process exit code.
pub fn report(title: &str, reqs: &[Requirement]) -> u8 {
    for r in reqs {
        println!("{:<14} {}", r.status.id(), r.name);
        for d in r.details.iter().take(12) {
            println!("    {d}");
        }
        if r.details.len() > 12 {
            println!("    ... and {} more", r.details.len() - 12);
        }
    }
    let total = aggregate(reqs.iter().map(|r| r.status));
    println!("{title}: {} ({} requirements)", total.id(), reqs.len());
    exit_code(total)
}

fn from_problems(name: String, problems: Vec<String>) -> Requirement {
    let status = if problems.is_empty() { Status::Pass } else { Status::Fail };
    Requirement::new(name, status, problems)
}

fn file_stem(p: &Path) -> String {
    p.file_stem().and_then(|s| s.to_str()).unwrap_or("?").to_string()
}

pub fn contracts(root: &Path) -> Result<Vec<Requirement>, String> {
    let v = root.join("verification");
    let required = load_required(root)?;
    let theorems = registered_theorems(&v.join("contracts/registry"))?;
    // Contracts that need a transition: a transition that is not mapped cannot support a
    // conformance pass.
    let mut unmapped_ids = BTreeSet::new();
    for p in json_files(&v.join("transitions"))? {
        if let Ok(f) = load_transitions(&p) {
            for t in f.entries.iter().filter(|t| t.coverage != Coverage::Mapped) {
                unmapped_ids.insert(t.id.clone());
                unmapped_ids.insert(t.symbol.clone());
            }
        }
    }
    let mut reqs = Vec::new();
    let mut ids: BTreeSet<String> = BTreeSet::new();
    let mut domains: BTreeSet<String> = BTreeSet::new();
    for p in json_files(&v.join("contracts"))? {
        let name = file_stem(&p);
        let file = match load_contracts(&p) {
            Ok(f) => f,
            Err(e) => {
                reqs.push(Requirement::new(format!("contracts/{name}"), Status::Fail, vec![e]));
                continue;
            }
        };
        domains.insert(name.clone());
        let mut problems = Vec::new();
        if file.domain != name {
            problems.push(format!("domain {} in file {name}.json", file.domain));
        }
        for c in &file.entries {
            if !ids.insert(c.id.clone()) {
                problems.push(format!("{}: id also defined in another file", c.id));
            }
            for t in c.formal.iter().filter(|t| !theorems.contains(*t)) {
                problems.push(format!("{}: formal theorem {t} is not in contracts/registry", c.id));
            }
            for class in &c.evidence {
                if !c.status.contains_key(class) {
                    problems.push(format!("{}: required class {class:?} has no status key", c.id));
                }
            }
            for class in c.status.keys().filter(|k| !c.evidence.contains(k)) {
                problems.push(format!("{}: status for {class:?}, which is not a required class", c.id));
            }
            if c.reviewer.as_deref().is_some_and(|r| !r.is_empty())
                && !v.join("reviews").join(format!("{}.md", c.id)).is_file()
            {
                problems.push(format!("{}: reviewer named but reviews/{}.md is missing", c.id, c.id));
            }
            if c.status.get(&EvidenceClass::Conformance) == Some(&Status::Pass) {
                for s in c.symbols.iter().filter(|s| unmapped_ids.contains(*s)) {
                    problems.push(format!("{}: conformance pass needs {s}, which is not mapped", c.id));
                }
            }
        }
        reqs.push(from_problems(format!("contracts/{name}"), problems));
    }
    for o in &required.obligations {
        let name = format!("obligations/{}", o.prefix);
        if !domains.contains(&o.domain) {
            reqs.push(Requirement::new(
                name,
                Status::NotRun,
                vec![format!("contracts/{}.json does not exist yet", o.domain)],
            ));
            continue;
        }
        let missing: Vec<String> = (1..=o.count)
            .map(|n| format!("{}-{n:02}", o.prefix))
            .filter(|id| !ids.contains(id))
            .map(|id| format!("missing {id}"))
            .collect();
        reqs.push(from_problems(name, missing));
    }
    for p in json_files(&v.join("contracts/profiles"))? {
        let name = format!("profiles/{}", file_stem(&p));
        reqs.push(match load_profile(&p) {
            Ok(_) => Requirement::new(name, Status::Pass, vec![]),
            Err(e) => Requirement::new(name, Status::Fail, vec![e]),
        });
    }
    Ok(reqs)
}

pub fn coverage(root: &Path) -> Result<Vec<Requirement>, String> {
    let v = root.join("verification");
    let mut reqs = Vec::new();
    for p in json_files(&v.join("transitions"))? {
        let name = format!("transitions/{}", file_stem(&p));
        let f = match load_transitions(&p) {
            Ok(f) => f,
            Err(e) => {
                reqs.push(Requirement::new(name, Status::Fail, vec![e]));
                continue;
            }
        };
        let mut problems = Vec::new();
        let mut blocked = Vec::new();
        for t in &f.entries {
            match t.coverage {
                Coverage::Unmapped => problems.push(format!("{}: unmapped", t.id)),
                Coverage::Mapped if t.driver == DriverKind::None => {
                    problems.push(format!("{}: mapped but names no driver", t.id));
                }
                Coverage::Mapped => {}
                Coverage::Blocked if t.notes.trim().is_empty() => {
                    problems.push(format!("{}: blocked without a reason", t.id));
                }
                Coverage::Blocked => blocked.push(format!("{}: blocked", t.id)),
            }
        }
        reqs.push(if !problems.is_empty() {
            Requirement::new(name, Status::Fail, problems)
        } else if !blocked.is_empty() {
            // A claim that needs a blocked entry cannot pass.
            Requirement::new(name, Status::Unsupported, blocked)
        } else {
            Requirement::new(name, Status::Pass, vec![])
        });
    }
    for p in json_files(&v.join("extraction"))? {
        let name = format!("extraction/{}", file_stem(&p));
        let f = match load_extraction(&p) {
            Ok(f) => f,
            Err(e) => {
                reqs.push(Requirement::new(name, Status::Fail, vec![e]));
                continue;
            }
        };
        let prefix = format!("{}-", f.domain);
        let drivers: Vec<_> = ops::DOMAINS
            .iter()
            .filter(|d| d.name() == f.domain || d.name().starts_with(&prefix))
            .collect();
        if drivers.is_empty() {
            reqs.push(Requirement::new(
                name,
                Status::NotRun,
                vec![format!("no driver registered for domain {}", f.domain)],
            ));
            continue;
        }
        let projected: BTreeSet<&str> = drivers
            .iter()
            .flat_map(|d| d.fields())
            .filter(|c| matches!(c.status, crate::driver::FieldStatus::Projected(_)))
            .map(|c| c.field)
            .collect();
        let problems = f
            .entries
            .iter()
            .filter(|e| e.status == ExtractionStatus::Modeled && !projected.contains(e.production.as_str()))
            .map(|e| format!("{}: modeled but not in a driver's projected fields", e.production))
            .collect();
        reqs.push(from_problems(name, problems));
    }
    let surfaces = v.join("surfaces.json");
    if surfaces.is_file() {
        reqs.push(match load_surfaces(&surfaces) {
            Ok(s) => {
                let n: usize = s.surfaces.iter().map(|x| x.fields.len()).sum();
                Requirement::new("surfaces", Status::Pass, vec![format!("{n} fields classified")])
            }
            Err(e) => Requirement::new("surfaces", Status::Fail, vec![e]),
        });
    } else {
        reqs.push(Requirement::new("surfaces", Status::NotRun, vec!["surfaces.json is absent".into()]));
    }
    Ok(reqs)
}

pub fn matrix(root: &Path) -> Result<Vec<Requirement>, String> {
    let required = load_required(root)?;
    let path = root.join("verification/corpus/matrix.json");
    let rows = if path.is_file() { Some(load_matrix(&path)?) } else { None };
    let mut reqs = Vec::new();
    if let Some(m) = &rows {
        let unknown: Vec<String> = m
            .rows
            .iter()
            .filter(|r| !required.matrix.contains(&r.id))
            .map(|r| format!("{} is not a row of the matrix", r.id))
            .collect();
        if !unknown.is_empty() {
            reqs.push(Requirement::new("matrix/rows", Status::Fail, unknown));
        }
    }
    for id in &required.matrix {
        let row = rows.as_ref().and_then(|m| m.rows.iter().find(|r| &r.id == id));
        reqs.push(match row {
            None => Requirement::new(format!("matrix/{id}"), Status::NotRun, vec!["no evidence record".into()]),
            Some(r) if r.status == Status::Pass && (r.cases.is_empty() || r.control.is_empty()) => {
                Requirement::new(
                    format!("matrix/{id}"),
                    Status::Fail,
                    vec!["pass recorded without instances or a valid control".into()],
                )
            }
            Some(r) => Requirement::new(format!("matrix/{id}"), r.status, vec![]),
        });
    }
    Ok(reqs)
}

fn expected_detector(expect: &str) -> Option<String> {
    // A harness mutation is detected by its named self-test.
    expect.lines().find_map(|l| {
        l.strip_prefix("detector ")
            .map(|d| d.trim().to_string())
            .or_else(|| l.strip_prefix("selftest ").map(|t| format!("selftest:{}", t.trim())))
    })
}

pub fn mutations(root: &Path, evidence: &Path) -> Result<Vec<Requirement>, String> {
    let required = load_required(root)?;
    let mut reqs = Vec::new();
    for id in &required.mutations {
        let name = format!("mutations/{id}");
        let dir = root.join("verification/corpus/mutations").join(id);
        let (patch, expect) = (dir.join("mutation.patch"), dir.join("expect"));
        if !patch.is_file() || !expect.is_file() {
            reqs.push(Requirement::new(name, Status::NotRun, vec!["no patch or expectation recorded".into()]));
            continue;
        }
        let text = std::fs::read_to_string(&expect).map_err(|e| format!("{}: {e}", expect.display()))?;
        let Some(detector) = expected_detector(&text) else {
            reqs.push(Requirement::new(name, Status::Fail, vec!["expect names no detector".into()]));
            continue;
        };
        let record_path = evidence.join("mutations").join(format!("{id}.json"));
        if !record_path.is_file() {
            reqs.push(Requirement::new(name, Status::NotRun, vec![format!("no detection record at {}", record_path.display())]));
            continue;
        }
        let record: DetectionRecord = serde_json::from_str(
            &std::fs::read_to_string(&record_path).map_err(|e| format!("{}: {e}", record_path.display()))?,
        )
        .map_err(|e| format!("{}: {e}", record_path.display()))?;
        let mut problems = Vec::new();
        if record.id != *id {
            problems.push(format!("record is for {}", record.id));
        }
        if record.patch_blake3 != digest_file(&patch)? {
            problems.push("record was made for a different patch".into());
        }
        if record.detector != detector {
            problems.push(format!("detected by {}, expected {detector}", record.detector));
        }
        if !record.detected {
            problems.push("not detected".into());
        }
        if record.failing_cases != record.expected_failing_cases {
            problems.push("failing cases differ from the expectation".into());
        }
        reqs.push(from_problems(name, problems));
    }
    Ok(reqs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tree(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("a2v-checks-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("verification/corpus/mutations")).unwrap();
        fs::create_dir_all(dir.join("verification/contracts/profiles")).unwrap();
        fs::create_dir_all(dir.join("verification/transitions")).unwrap();
        fs::write(
            dir.join("verification/corpus/required.json"),
            r#"{"matrix":["A01","A02"],"mutations":["m1"],
                "obligations":[{"prefix":"FND","domain":"found","count":2},{"prefix":"WLD","domain":"world","count":1}]}"#,
        )
        .unwrap();
        fs::write(
            dir.join("verification/contracts/registry"),
            "# c\nAincrad.Semantics.Arith Aincrad.Semantics.floorDiv_spec ab\n",
        )
        .unwrap();
        dir
    }

    fn contract(id: &str, formal: &str, reviewer: &str, conf: &str) -> String {
        format!(
            r#"{{"id":"{id}","priority":"P0","area":"a","statement":"s","formal":[{formal}],"depends":[],
            "profile":"reference-v1","symbols":["time.x"],"assumptions":[],"witnesses":[],"negatives":[],
            "evidence":["model-proof","conformance"],"status":{{"model-proof":"pass","conformance":"{conf}"}},
            "cases":[],"gaps":[],"owner":"o","reviewer":{reviewer},"history":[]}}"#
        )
    }

    fn status_of(reqs: &[Requirement], name: &str) -> Status {
        reqs.iter().find(|r| r.name == name).unwrap_or_else(|| panic!("no {name}")).status
    }

    #[test]
    fn a_missing_domain_file_is_not_run_and_a_complete_one_passes() {
        let d = tree("obl");
        let r = contracts(&d).unwrap();
        assert_eq!(status_of(&r, "obligations/FND"), Status::NotRun);
        let f = format!(
            r#"{{"domain":"found","entries":[{},{}]}}"#,
            contract("FND-01", "\"Aincrad.Semantics.floorDiv_spec\"", "null", "pass"),
            contract("FND-02", "", "null", "pass")
        );
        fs::write(d.join("verification/contracts/found.json"), f).unwrap();
        let r = contracts(&d).unwrap();
        assert_eq!(status_of(&r, "obligations/FND"), Status::Pass);
        assert_eq!(status_of(&r, "contracts/found"), Status::Pass);
        assert_eq!(status_of(&r, "obligations/WLD"), Status::NotRun);
        assert_eq!(aggregate(r.iter().map(|x| x.status)), Status::NotRun);
    }

    #[test]
    fn contract_faults_are_failures() {
        let d = tree("bad");
        let f = format!(
            r#"{{"domain":"found","entries":[{}]}}"#,
            contract("FND-01", "\"Aincrad.Nope.missing\"", "\"alice\"", "pass")
        );
        fs::write(d.join("verification/contracts/found.json"), f).unwrap();
        let r = contracts(&d).unwrap();
        let req = r.iter().find(|x| x.name == "contracts/found").unwrap();
        assert_eq!(req.status, Status::Fail);
        assert!(req.details.iter().any(|m| m.contains("not in contracts/registry")));
        assert!(req.details.iter().any(|m| m.contains("reviews/FND-01.md")));
        assert_eq!(status_of(&r, "obligations/FND"), Status::Fail, "FND-02 is missing");
    }

    #[test]
    fn strictness_rejects_unknown_fields_duplicates_and_collapsed_status() {
        let d = tree("strict");
        let ok = contract("FND-01", "", "null", "pass");
        let extra = ok.replacen("\"id\"", "\"flag\":true,\"id\"", 1);
        fs::write(d.join("verification/contracts/found.json"), format!(r#"{{"domain":"found","entries":[{extra}]}}"#)).unwrap();
        assert!(load_contracts(&d.join("verification/contracts/found.json")).is_err());
        fs::write(d.join("verification/contracts/found.json"), format!(r#"{{"domain":"found","entries":[{ok},{ok}]}}"#)).unwrap();
        assert!(load_contracts(&d.join("verification/contracts/found.json")).unwrap_err().contains("duplicate"));
        let flag = ok.replace(r#""status":{"model-proof":"pass","conformance":"pass"}"#, r#""status":"pass""#);
        fs::write(d.join("verification/contracts/found.json"), format!(r#"{{"domain":"found","entries":[{flag}]}}"#)).unwrap();
        assert!(load_contracts(&d.join("verification/contracts/found.json")).is_err());
        let bad = ok.replace("\"pass\"", "\"green\"");
        fs::write(d.join("verification/contracts/found.json"), format!(r#"{{"domain":"found","entries":[{bad}]}}"#)).unwrap();
        assert!(load_contracts(&d.join("verification/contracts/found.json")).is_err());
    }

    #[test]
    fn a_blocked_transition_blocks_the_claim_that_needs_it() {
        let d = tree("blocked");
        let t = |cov: &str, notes: &str| {
            format!(
                r#"{{"domain":"time","entries":[{{"id":"time.x","symbol":"time.x","path":"p:1","kind":"public-api",
                "effect":"e","touches":[],"preconditions":[],"failures":[],"driver":"owner-test",
                "coverage":"{cov}","notes":"{notes}"}}]}}"#
            )
        };
        fs::write(d.join("verification/transitions/time.json"), t("blocked", "needs a hook")).unwrap();
        assert_eq!(status_of(&coverage(&d).unwrap(), "transitions/time"), Status::Unsupported);
        fs::write(d.join("verification/transitions/time.json"), t("blocked", "")).unwrap();
        assert_eq!(status_of(&coverage(&d).unwrap(), "transitions/time"), Status::Fail);
        fs::write(d.join("verification/transitions/time.json"), t("unmapped", "")).unwrap();
        assert_eq!(status_of(&coverage(&d).unwrap(), "transitions/time"), Status::Fail);
        fs::write(d.join("verification/transitions/time.json"), t("mapped", "")).unwrap();
        assert_eq!(status_of(&coverage(&d).unwrap(), "transitions/time"), Status::Pass);
        // A conformance pass that needs a transition which is not mapped is a failure.
        fs::write(d.join("verification/transitions/time.json"), t("blocked", "needs a hook")).unwrap();
        let f = format!(r#"{{"domain":"time","entries":[{}]}}"#, contract("TIM-01", "", "null", "pass"));
        fs::write(d.join("verification/contracts/time.json"), f).unwrap();
        let r = contracts(&d).unwrap();
        assert_eq!(status_of(&r, "contracts/time"), Status::Fail);
    }

    #[test]
    fn matrix_and_mutation_rows_are_not_run_until_recorded() {
        let d = tree("rows");
        let r = matrix(&d).unwrap();
        assert!(r.iter().all(|x| x.status == Status::NotRun));
        fs::write(
            d.join("verification/corpus/matrix.json"),
            r#"{"rows":[{"id":"A01","contracts":["FND-01"],"cases":[],"control":"","status":"pass"}]}"#,
        )
        .unwrap();
        let r = matrix(&d).unwrap();
        assert_eq!(status_of(&r, "matrix/A01"), Status::Fail);
        assert_eq!(status_of(&r, "matrix/A02"), Status::NotRun);

        let ev = d.join("ev");
        let m = mutations(&d, &ev).unwrap();
        assert_eq!(status_of(&m, "mutations/m1"), Status::NotRun);
        let md = d.join("verification/corpus/mutations/m1");
        fs::create_dir_all(&md).unwrap();
        fs::write(md.join("mutation.patch"), "p").unwrap();
        fs::write(md.join("expect"), "detector result-mismatch\ncases c1\n").unwrap();
        assert_eq!(status_of(&mutations(&d, &ev).unwrap(), "mutations/m1"), Status::NotRun);
        let rec = |detected: bool, patch: &str| {
            fs::create_dir_all(d.join("ev/mutations")).unwrap();
            fs::write(
                d.join("ev/mutations/m1.json"),
                format!(
                    r#"{{"id":"m1","class":"semantic","detector":"result-mismatch","detected":{detected},"patch_blake3":"{patch}","expected_failing_cases":["c1"],"failing_cases":["c1"]}}"#
                ),
            )
            .unwrap();
        };
        let digest = digest_file(&md.join("mutation.patch")).unwrap();
        rec(true, &digest);
        assert_eq!(status_of(&mutations(&d, &ev).unwrap(), "mutations/m1"), Status::Pass);
        rec(false, &digest);
        assert_eq!(status_of(&mutations(&d, &ev).unwrap(), "mutations/m1"), Status::Fail);
        rec(true, "stale");
        assert_eq!(status_of(&mutations(&d, &ev).unwrap(), "mutations/m1"), Status::Fail);
    }
}
