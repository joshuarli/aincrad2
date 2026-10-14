//! The register checks: `contracts`, `coverage`, `matrix`, `mutations`. Each produces
//! requirements with a status; the exit code is zero only when the aggregate is `pass`.
//! A requirement whose subject does not exist yet is `not-run`, never a failure and
//! never a pass.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

use crate::evidence::DetectionRecord;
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

const REVIEW_PREFIX: &str = "verification/reviews/";
const REVIEW_PENDING_MARKERS: &[&str] = &["unreviewed", "pending", "not yet reviewed", "no reviewer"];

/// A parsed reviewer name cannot be empty; the raw register string is only a boundary format.
struct ReviewerName(String);

struct ReviewPath(PathBuf);

enum ReviewTarget {
    ContractId,
    Explicit(ReviewPath),
}

enum ReviewDeclaration {
    Missing,
    Pending(ReviewerName),
    Named { reviewer: ReviewerName, target: ReviewTarget },
}

const REVIEW_CERTIFICATE_SCHEMA: &str = "a2-verification-review/1";
const REVIEW_SUBJECTS_SCHEMA: &str = "a2-verification-review-subjects/1";

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReviewedTheorem {
    pub theorem: String,
    pub registry_fingerprint: String,
}

/// Exact register subject an independent review decision covers.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReviewSubject {
    pub statement_blake3: String,
    pub profile_id: String,
    pub profile_blake3: String,
    pub formal: Vec<ReviewedTheorem>,
    pub claim_blake3: String,
}

/// Current claim identities for contracts that declare a formal proof pass.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub(crate) struct ReviewSubjectRecord {
    contract: String,
    reviewer: Option<String>,
    subject: ReviewSubject,
}

/// Serializable inputs for independent review; this report does not record a review decision.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub(crate) struct ReviewSubjectReport {
    schema: &'static str,
    subjects: Vec<ReviewSubjectRecord>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
enum ReviewDecision {
    Approved,
    Rejected,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ReviewCertificate {
    schema: String,
    contract: String,
    reviewer: String,
    decision: ReviewDecision,
    subject: ReviewSubject,
}

#[derive(serde::Serialize)]
struct ReviewClaim<'a> {
    id: &'a str,
    area: &'a str,
    statement: &'a str,
    profile: &'a str,
    formal: &'a [String],
    depends: &'a [String],
    symbols: &'a [String],
    assumptions: &'a [serde_json::Value],
    witnesses: &'a [serde_json::Value],
    negatives: &'a [serde_json::Value],
    evidence: Vec<&'static str>,
    cases: &'a [serde_json::Value],
    gaps: &'a [serde_json::Value],
}

/// Computes the review subject without filesystem or process effects. The caller supplies
/// the exact profile tree digest and theorem fingerprints from the retained registry.
pub(crate) fn review_subject(
    contract: &Contract,
    profile_blake3: &str,
    registry: &BTreeMap<String, String>,
) -> Result<ReviewSubject, String> {
    a2_release::Digest::parse(profile_blake3).map_err(|error| format!("invalid profile fingerprint: {error}"))?;
    let mut seen = BTreeSet::new();
    let mut formal = Vec::with_capacity(contract.formal.len());
    for theorem in &contract.formal {
        if !seen.insert(theorem) {
            return Err(format!("{} repeats formal theorem {theorem}", contract.id));
        }
        let registry_fingerprint = registry
            .get(theorem)
            .ok_or_else(|| format!("{} names unregistered theorem {theorem}", contract.id))?;
        formal.push(ReviewedTheorem { theorem: theorem.clone(), registry_fingerprint: registry_fingerprint.clone() });
    }
    let evidence = contract.evidence.iter().map(|class| class.id()).collect();
    let claim = ReviewClaim {
        id: &contract.id,
        area: &contract.area,
        statement: &contract.statement,
        profile: &contract.profile,
        formal: &contract.formal,
        depends: &contract.depends,
        symbols: &contract.symbols,
        assumptions: &contract.assumptions,
        witnesses: &contract.witnesses,
        negatives: &contract.negatives,
        evidence,
        cases: &contract.cases,
        gaps: &contract.gaps,
    };
    let canonical = a2_release::canonical_json(&claim).map_err(|error| error.to_string())?;
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"a2-verification-review-claim-v1\0");
    hasher.update(&canonical);
    Ok(ReviewSubject {
        statement_blake3: crate::evidence::digest_bytes(contract.statement.as_bytes()),
        profile_id: contract.profile.clone(),
        profile_blake3: profile_blake3.to_string(),
        formal,
        claim_blake3: hasher.finalize().to_hex().to_string(),
    })
}

/// Captures the current review identity for every model or instance proof pass.
/// Contract register and identity errors fail the whole report instead of dropping a record.
pub(crate) fn review_subjects(root: &Path) -> Result<ReviewSubjectReport, String> {
    let verification = root.join("verification");
    let contract_dir = verification.join("contracts");
    let registry = registered_theorem_fingerprints(&contract_dir.join("registry"))?;
    let profile_blake3 = crate::dossier::digest(&contract_dir.join("profiles"))?;

    let directory = std::fs::read_dir(&contract_dir).map_err(|error| format!("{}: {error}", contract_dir.display()))?;
    let mut paths = Vec::new();
    for entry in directory {
        let path = entry.map_err(|error| format!("{}: {error}", contract_dir.display()))?.path();
        if path.extension().is_some_and(|extension| extension == "json") {
            let metadata = std::fs::symlink_metadata(&path).map_err(|error| format!("{}: {error}", path.display()))?;
            if metadata.file_type().is_symlink() {
                return Err(format!("{}: contract register is a symlink", path.display()));
            }
            if !metadata.is_file() {
                return Err(format!("{}: contract register is not a regular file", path.display()));
            }
            paths.push(path);
        }
    }
    paths.sort();
    if paths.is_empty() {
        return Err(format!("{}: no contract registers found", contract_dir.display()));
    }

    let mut ids = BTreeSet::new();
    let mut subjects = Vec::new();
    for path in paths {
        let name = file_stem(&path);
        let file = load_contracts(&path)?;
        if file.entries.is_empty() {
            return Err(format!("{}: contract file has no entries", path.display()));
        }
        if file.domain != name {
            return Err(format!("{}: domain {} does not match filename", path.display(), file.domain));
        }
        for contract in file.entries {
            if !ids.insert(contract.id.clone()) {
                return Err(format!("{}: {}: id also defined in another file", path.display(), contract.id));
            }
            if crate::profiles::Profile::of_id(&contract.profile).is_none() {
                return Err(format!("{}: {}: unknown semantic profile {:?}", path.display(), contract.id, contract.profile));
            }
            for class in &contract.evidence {
                if !contract.status.contains_key(class) {
                    return Err(format!("{}: {}: required class {class:?} has no status key", path.display(), contract.id));
                }
            }
            for class in contract.status.keys().filter(|class| !contract.evidence.contains(class)) {
                return Err(format!("{}: {}: status for {class:?}, which is not a required class", path.display(), contract.id));
            }
            let formal_pass = [EvidenceClass::ModelProof, EvidenceClass::InstanceProof]
                .iter()
                .any(|class| contract.status.get(class) == Some(&Status::Pass));
            let subject = review_subject(&contract, &profile_blake3, &registry)?;
            if formal_pass && contract.formal.is_empty() {
                return Err(format!(
                    "{}: {}: formal pass needs a non-empty set of registered formal statements",
                    path.display(),
                    contract.id
                ));
            }
            if formal_pass {
                subjects.push(ReviewSubjectRecord {
                    contract: contract.id,
                    reviewer: contract.reviewer,
                    subject,
                });
            }
        }
    }
    subjects.sort_by(|left, right| left.contract.cmp(&right.contract));
    Ok(ReviewSubjectReport { schema: REVIEW_SUBJECTS_SCHEMA, subjects })
}

impl ReviewerName {
    fn parse(raw: &str) -> Result<Self, String> {
        let name = raw.trim();
        if name.is_empty() {
            return Err("reviewer is empty".into());
        }
        Ok(Self(name.to_string()))
    }
}

impl ReviewPath {
    fn parse(raw: &str) -> Result<Self, String> {
        let Some(filename) = raw.strip_prefix(REVIEW_PREFIX) else {
            return Err(format!("review reference must be a flat path under {REVIEW_PREFIX}"));
        };
        if filename.is_empty()
            || filename == "."
            || filename == ".."
            || filename.contains('/')
            || filename.contains('\\')
            || filename.contains(':')
            || !filename.ends_with(".md")
        {
            return Err(format!("review reference is not a flat Markdown file under {REVIEW_PREFIX}"));
        }
        Ok(Self(PathBuf::from("verification").join("reviews").join(filename)))
    }
}

impl ReviewDeclaration {
    /// Pending markers are resolved before any path is opened, so an unfinished review stays NotRun.
    fn parse(raw: Option<&str>) -> Result<Self, String> {
        let Some(raw) = raw else { return Ok(Self::Missing) };
        let reviewer = ReviewerName::parse(raw)?;
        if review_is_pending(raw) {
            return Ok(Self::Pending(reviewer));
        }
        let explicit = explicit_review_path(raw)?;
        if explicit.is_some() && declared_reviewer_identity(raw).is_none() {
            return Err("explicit review path must include a named reviewer identity".into());
        }
        let target = explicit.map_or(ReviewTarget::ContractId, ReviewTarget::Explicit);
        Ok(Self::Named { reviewer, target })
    }
}

fn explicit_review_path(declaration: &str) -> Result<Option<ReviewPath>, String> {
    let mut references = declaration.match_indices(REVIEW_PREFIX);
    let Some((start, _)) = references.next() else { return Ok(None) };
    if references.next().is_some() {
        return Err("reviewer declaration contains multiple review paths".into());
    }
    if declaration[..start].ends_with(['/', '\\', '.']) {
        return Err("review path reference is not relative to the repository root".into());
    }
    let tail = &declaration[start..];
    let end = tail
        .find(|ch: char| ch.is_whitespace() || matches!(ch, ')' | ']' | '}' | ',' | ';' | '"' | '\''))
        .unwrap_or(tail.len());
    ReviewPath::parse(&tail[..end]).map(Some)
}

fn review_is_pending(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    REVIEW_PENDING_MARKERS.iter().any(|marker| lower.contains(marker))
}

fn canonical_review_path(id: &str) -> Result<ReviewPath, String> {
    if id.is_empty()
        || id == "."
        || id == ".."
        || id.contains('/')
        || id.contains('\\')
        || id.contains(':')
    {
        return Err(format!("contract ID {id:?} cannot name a flat review document"));
    }
    Ok(ReviewPath(PathBuf::from("verification").join("reviews").join(format!("{id}.md"))))
}

/// Review paths are flat children of the registered review directory; symlinks are rejected.
fn review_file_metadata(root: &Path, relative: &Path) -> Result<std::fs::Metadata, String> {
    let components: Vec<_> = relative.components().collect();
    if components.len() != 3
        || !matches!(components[0], Component::Normal(part) if part == "verification")
        || !matches!(components[1], Component::Normal(part) if part == "reviews")
        || !matches!(components[2], Component::Normal(_))
    {
        return Err(format!("review path {} is not a flat child of verification/reviews", relative.display()));
    }
    let target = root.join(relative);
    let mut path = root.to_path_buf();
    let mut final_metadata = None;
    for (index, component) in components.iter().enumerate() {
        let Component::Normal(part) = component else { unreachable!("components were validated") };
        path.push(part);
        let metadata = std::fs::symlink_metadata(&path).map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                format!("missing review file {} (path component {} is absent)", target.display(), path.display())
            } else {
                format!("{}: {error}", path.display())
            }
        })?;
        if metadata.file_type().is_symlink() {
            return Err(format!("review path contains symlink {}", path.display()));
        }
        if index < components.len() - 1 && !metadata.is_dir() {
            return Err(format!("review path component {} is not a directory", path.display()));
        }
        if index == components.len() - 1 {
            if !metadata.is_file() {
                return Err(format!("review path {} is not a regular file", path.display()));
            }
            final_metadata = Some(metadata);
        }
    }
    final_metadata.ok_or_else(|| format!("review path {} has no file component", relative.display()))
}

fn read_review(root: &Path, path: &ReviewPath) -> Result<String, String> {
    review_file_metadata(root, &path.0)?;
    let full_path = root.join(&path.0);
    std::fs::read_to_string(&full_path).map_err(|error| format!("{}: {error}", full_path.display()))
}

fn declared_reviewer_identity(raw: &str) -> Option<&str> {
    let Some((prefix, _)) = raw.split_once(REVIEW_PREFIX) else { return Some(raw.trim()) };
    let identity = prefix.trim().trim_end_matches(':').trim();
    (!identity.is_empty()).then_some(identity)
}

fn review_certificate_requirement(
    root: &Path,
    id: &str,
    declaration: &str,
    expected: Result<ReviewSubject, String>,
) -> Requirement {
    let name = format!("reviews/{id}");
    let path = match canonical_review_path(id) {
        Ok(path) => path.0.with_extension("json"),
        Err(problem) => return Requirement::new(name, Status::Fail, vec![problem]),
    };
    if let Err(problem) = review_file_metadata(root, &path) {
        let status = if problem.starts_with("missing review file ") { Status::NotRun } else { Status::Fail };
        return Requirement::new(name, status, vec![problem]);
    }
    let full_path = root.join(&path);
    let bytes = match std::fs::read(&full_path) {
        Ok(bytes) => bytes,
        Err(error) => return Requirement::new(name, Status::Fail, vec![format!("{}: {error}", full_path.display())]),
    };
    let certificate: ReviewCertificate = match a2_release::decode_json(&bytes, "verification review certificate") {
        Ok(certificate) => certificate,
        Err(error) => return Requirement::new(name, Status::Fail, vec![format!("{}: {error}", full_path.display())]),
    };
    let expected = match expected {
        Ok(expected) => expected,
        Err(problem) => return Requirement::new(name, Status::Fail, vec![problem]),
    };
    let mut problems = Vec::new();
    if certificate.schema != REVIEW_CERTIFICATE_SCHEMA {
        problems.push(format!("unknown review certificate schema {}", certificate.schema));
    }
    if certificate.contract != id {
        problems.push(format!("review certificate is for contract {}", certificate.contract));
    }
    if ReviewerName::parse(&certificate.reviewer).is_err() {
        problems.push("review certificate has an empty reviewer".into());
    } else if declared_reviewer_identity(declaration).is_some_and(|declared| declared != certificate.reviewer) {
        problems.push("review certificate reviewer differs from the declaration".into());
    }
    if certificate.decision != ReviewDecision::Approved {
        problems.push("review certificate decision is not approved".into());
    }
    if certificate.subject.statement_blake3 != expected.statement_blake3 {
        problems.push("review certificate statement differs from the current contract".into());
    }
    if certificate.subject.profile_id != expected.profile_id {
        problems.push("review certificate profile ID differs from the current contract".into());
    }
    if certificate.subject.profile_blake3 != expected.profile_blake3 {
        problems.push("review certificate profile inputs differ from the current profile tree".into());
    }
    if certificate.subject.formal != expected.formal {
        problems.push("review certificate formal theorem fingerprints differ from the registry".into());
    }
    if certificate.subject.claim_blake3 != expected.claim_blake3 {
        problems.push("review certificate claim differs from the current contract".into());
    }
    if problems.is_empty() {
        Requirement::new(name, Status::Pass, vec![format!("reviewer: {}", certificate.reviewer)])
    } else {
        Requirement::new(name, Status::Fail, problems)
    }
}

fn review_document_requirement(root: &Path, id: &str, pending: bool) -> Requirement {
    let name = format!("review-docs/{id}");
    if pending {
        return Requirement::new(name, Status::NotRun, vec!["reviewer declaration is pending or explicitly unreviewed".into()]);
    }
    match canonical_review_path(id).and_then(|path| review_file_metadata(root, &path.0).map(|_| ())) {
        Ok(()) => Requirement::new(name, Status::Pass, vec![]),
        Err(problem) => Requirement::new(name, Status::Fail, vec![problem]),
    }
}

fn review_requirements(
    root: &Path,
    contract: &Contract,
    raw: Option<&str>,
    formal_pass: bool,
    profile_blake3: &str,
    registry: &BTreeMap<String, String>,
) -> (Vec<Requirement>, Vec<String>) {
    let id = &contract.id;
    let review_name = format!("reviews/{id}");
    match ReviewDeclaration::parse(raw) {
        Ok(ReviewDeclaration::Missing) if formal_pass => (
            vec![Requirement::new(
                review_name,
                Status::NotRun,
                vec!["formal proof pass has no independent reviewer".into()],
            )],
            vec![],
        ),
        Ok(ReviewDeclaration::Missing) => (vec![], vec![]),
        Ok(ReviewDeclaration::Pending(reviewer)) => (
            vec![
                Requirement::new(
                    review_name,
                    Status::NotRun,
                    vec![format!("review by {} is pending or explicitly unreviewed", reviewer.0)],
                ),
                review_document_requirement(root, id, true),
            ],
            vec![],
        ),
        Ok(ReviewDeclaration::Named { reviewer, target }) => {
            let path = match target {
                ReviewTarget::ContractId => canonical_review_path(id),
                ReviewTarget::Explicit(path) => Ok(path),
            };
            let mut problems = Vec::new();
            let review = match path.and_then(|path| read_review(root, &path)) {
                Ok(text) => {
                    let opening = text.lines().take(6).collect::<Vec<_>>().join("\n");
                    if review_is_pending(&opening) {
                        Requirement::new(
                            review_name,
                            Status::NotRun,
                            vec![format!("review by {} is pending or explicitly unreviewed", reviewer.0)],
                        )
                    } else {
                        review_certificate_requirement(
                            root,
                            id,
                            raw.expect("named review has a declaration"),
                            review_subject(contract, profile_blake3, registry),
                        )
                    }
                }
                Err(problem) => {
                    problems.push(format!("{id}: {problem}"));
                    Requirement::new(review_name, Status::Fail, vec![problem])
                }
            };
            (
                vec![review, review_document_requirement(root, id, false)],
                problems,
            )
        }
        Err(problem) => {
            let mut reqs = vec![Requirement::new(review_name, Status::Fail, vec![problem.clone()])];
            let mut problems = vec![format!("{id}: {problem}")];
            if raw.is_some_and(|reviewer| !reviewer.trim().is_empty()) {
                reqs.push(review_document_requirement(root, id, false));
            } else {
                problems.push(format!("{id}: reviewer is empty"));
            }
            (reqs, problems)
        }
    }
}

pub fn contracts(root: &Path) -> Result<Vec<Requirement>, String> {
    let v = root.join("verification");
    let required = load_required(root)?;
    let registry = registered_theorem_fingerprints(&v.join("contracts/registry"))?;
    let profile_blake3 = crate::dossier::digest(&v.join("contracts/profiles"))?;
    // Contracts that need a transition: a transition that is not mapped cannot support a
    // conformance pass.
    let mut unmapped_ids = BTreeSet::new();
    let transition_files = json_files(&v.join("transitions"))?;
    for p in &transition_files {
        let f = load_transitions(p)?;
        if f.domain != file_stem(p) {
            return Err(format!("{}: domain {} does not match filename", p.display(), f.domain));
        }
        for t in f.entries.iter().filter(|t| t.coverage != Coverage::Mapped) {
            unmapped_ids.insert(t.id.clone());
            unmapped_ids.insert(t.symbol.clone());
        }
    }
    let mut reqs = Vec::new();
    if transition_files.is_empty() {
        reqs.push(Requirement::new("transitions", Status::NotRun, vec!["no transition inventories found".into()]));
    }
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
        if file.entries.is_empty() {
            problems.push("contract file has no entries".into());
        }
        if file.domain != name {
            problems.push(format!("domain {} in file {name}.json", file.domain));
        }
        for c in &file.entries {
            if crate::profiles::Profile::of_id(&c.profile).is_none() {
                problems.push(format!("{}: unknown semantic profile {:?}", c.id, c.profile));
            }
            if !ids.insert(c.id.clone()) {
                problems.push(format!("{}: id also defined in another file", c.id));
            }
            let formal_binding_valid = !c.formal.is_empty() && c.formal.iter().all(|theorem| registry.contains_key(theorem));
            for t in c.formal.iter().filter(|t| !registry.contains_key(*t)) {
                problems.push(format!("{}: formal theorem {t} is not in contracts/registry", c.id));
            }
            for class in &c.evidence {
                let evidence_name = format!("evidence/{}/{}", c.id, class.id());
                let mut evidence_details = Vec::new();
                let evidence_status = match c.status.get(class) {
                    Some(status) => *status,
                    None => {
                        problems.push(format!("{}: required class {class:?} has no status key", c.id));
                        reqs.push(Requirement::new(
                            evidence_name,
                            Status::Fail,
                            vec!["required evidence status is missing".into()],
                        ));
                        continue;
                    }
                };
                let evidence_status = if *class == EvidenceClass::Conformance && evidence_status == Status::Pass {
                    let unmapped: Vec<_> = c.symbols.iter().filter(|s| unmapped_ids.contains(*s)).collect();
                    if !unmapped.is_empty() {
                        evidence_details.extend(unmapped.iter().map(|s| format!("conformance pass needs {s}, which is not mapped")));
                        Status::Fail
                    } else {
                        evidence_status
                    }
                } else if matches!(*class, EvidenceClass::ModelProof | EvidenceClass::InstanceProof)
                    && evidence_status == Status::Pass
                    && !formal_binding_valid
                {
                    let problem = format!(
                        "{}: {} pass needs a non-empty set of registered formal statements",
                        c.id,
                        class.id()
                    );
                    evidence_details.push(problem.clone());
                    problems.push(problem);
                    Status::Fail
                } else {
                    evidence_status
                };
                reqs.push(Requirement::new(evidence_name, evidence_status, evidence_details));
            }
            for class in c.status.keys().filter(|k| !c.evidence.contains(k)) {
                problems.push(format!("{}: status for {class:?}, which is not a required class", c.id));
            }
            let formal_pass = [EvidenceClass::ModelProof, EvidenceClass::InstanceProof]
                .iter()
                .any(|class| c.status.get(class) == Some(&Status::Pass));
            let (review_reqs, review_problems) = review_requirements(
                root,
                c,
                c.reviewer.as_deref(),
                formal_pass,
                &profile_blake3,
                &registry,
            );
            reqs.extend(review_reqs);
            problems.extend(review_problems);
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
        match load_profile(&p) {
            Ok(profile) => {
                reqs.push(Requirement::new(
                    name.clone(),
                    Status::Pass,
                    vec![format!("profile {}: {} clauses classified", profile.id, profile.clauses.len())],
                ));
                for clause in profile.clauses {
                    let (status, detail) = match clause.status {
                        ProfileClauseStatus::Approved => (Status::Pass, "approved"),
                        ProfileClauseStatus::Observed => (Status::Unsupported, "observed behavior is not an approved profile rule"),
                    };
                    reqs.push(Requirement::new(
                        format!("{name}/{}", clause.id),
                        status,
                        vec![detail.into()],
                    ));
                }
            }
            Err(e) => reqs.push(Requirement::new(name, Status::Fail, vec![e])),
        }
    }
    Ok(reqs)
}

pub fn coverage(root: &Path) -> Result<Vec<Requirement>, String> {
    let v = root.join("verification");
    let mut reqs = Vec::new();
    let transition_files = json_files(&v.join("transitions"))?;
    if transition_files.is_empty() {
        reqs.push(Requirement::new("transitions", Status::NotRun, vec!["no transition inventories found".into()]));
    }
    for p in &transition_files {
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
        if f.domain != file_stem(&p) {
            problems.push(format!("domain {} in file {}", f.domain, file_stem(&p)));
        }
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
    let extraction_files = json_files(&v.join("extraction"))?;
    if extraction_files.is_empty() {
        reqs.push(Requirement::new("extraction", Status::NotRun, vec!["no extraction inventories found".into()]));
    }
    for p in extraction_files {
        let name = format!("extraction/{}", file_stem(&p));
        let f = match load_extraction(&p) {
            Ok(f) => f,
            Err(e) => {
                reqs.push(Requirement::new(name, Status::Fail, vec![e]));
                continue;
            }
        };
        if f.domain != file_stem(&p) {
            reqs.push(Requirement::new(name, Status::Fail, vec![format!("domain {} in file {}", f.domain, file_stem(&p))]));
            continue;
        }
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
        let mut problems = Vec::new();
        let mut unsupported = Vec::new();
        let mut details = Vec::new();
        for entry in &f.entries {
            if entry.status != ExtractionStatus::Modeled {
                unsupported.push(format!("{}: extraction status is {:?}: {}", entry.production, entry.status, entry.reason));
                continue;
            }
            if f.domain == "release" {
                match ops::release::extraction_projection(&entry.production) {
                    Some(ops::release::ExtractionProjection::Exact { path }) => {
                        details.push(format!("{}: exact -> {path}", entry.production));
                    }
                    Some(ops::release::ExtractionProjection::Summary { path, reason }) => {
                        unsupported.push(format!("{}: summary -> {path}: {reason}", entry.production));
                        details.push(format!("{}: summary -> {path}", entry.production));
                    }
                    Some(ops::release::ExtractionProjection::NotExported { reason }) => {
                        unsupported.push(format!("{}: not exported: {reason}", entry.production));
                        details.push(format!("{}: not exported", entry.production));
                    }
                    None => problems.push(format!("{}: no transition projection classification", entry.production)),
                }
            } else if projected.contains(entry.production.as_str()) {
                details.push(format!("{}: projected", entry.production));
            } else {
                problems.push(format!("{}: modeled but not in a driver's projected fields", entry.production));
            }
        }
        let status = if !problems.is_empty() {
            Status::Fail
        } else if !unsupported.is_empty() {
            Status::Unsupported
        } else {
            Status::Pass
        };
        details.extend(unsupported);
        details.extend(problems);
        reqs.push(Requirement::new(name, status, details));
    }
    for transition in transition_files {
        let domain = file_stem(&transition);
        let extraction = v.join("extraction").join(format!("{domain}.json"));
        if !extraction.is_file() {
            reqs.push(Requirement::new(
                format!("extraction/{domain}"),
                Status::NotRun,
                vec![format!("{} is absent", extraction.display())],
            ));
        }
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
    let report = crate::matrix::check(root)?;
    Ok(report
        .rows
        .into_iter()
        .map(|row| {
            let mut details = vec![format!("contracts: {}", row.contracts.join(", "))];
            details.extend(row.details);
            Requirement::new(format!("matrix/{}", row.id), row.status, details)
        })
        .collect())
}

/// Recomputes retained mutation subjects. The evidence root selects `release/shipped`;
/// each row derives its typed workload from its registered expectation, so non-release
/// mutations are always checked with no release workload.
pub fn mutations(root: &Path, evidence: &Path) -> Result<Vec<Requirement>, String> {
    use std::os::unix::fs::PermissionsExt;
    let required = load_required(root)?;
    let launcher = crate::evidence::executing_executable_path()
        .map_err(|e| format!("cannot locate adapter executable: {e}"))?;
    #[cfg(target_os = "linux")]
    let launcher_metadata = std::fs::metadata(&launcher).map_err(|e| format!("{}: {e}", launcher.display()))?;
    #[cfg(not(target_os = "linux"))]
    let launcher_metadata = std::fs::symlink_metadata(&launcher).map_err(|e| format!("{}: {e}", launcher.display()))?;
    if !launcher_metadata.file_type().is_file() {
        return Err(format!("adapter launcher is not a regular file: {}", launcher.display()));
    }
    let launcher_execute_bits = launcher_metadata.permissions().mode() & 0o111;
    if launcher_execute_bits == 0 {
        return Err(format!("adapter launcher has no execute permission: {}", launcher.display()));
    }
    let oracle = root.join("verification/lean/.lake/build/bin/oracle");
    let cases = root.join("verification/corpus/hand-authored/arith-slice.jsonl");
    let selected_release = evidence.join("release/shipped");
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
        let Some(_) = crate::mutation::expected_detector(&text) else {
            reqs.push(Requirement::new(name, Status::Fail, vec!["expect names no detector".into()]));
            continue;
        };
        let expected_class = match crate::mutation::expected_class(&text) {
            Ok(class) => class,
            Err(e) => {
                reqs.push(Requirement::new(name, Status::Fail, vec![e]));
                continue;
            }
        };
        if let Err(e) = crate::mutation::expected_cases(&text) {
            reqs.push(Requirement::new(name, Status::Fail, vec![e]));
            continue;
        }
        let row_workload = match crate::mutation::workload_for_expect(&text, Some(&selected_release)) {
            Ok(workload) => workload,
            Err(error) => {
                reqs.push(Requirement::new(name, Status::Fail, vec![error]));
                continue;
            }
        };
        if let Err(error) = crate::mutation::validate_workload(root, row_workload) {
            reqs.push(Requirement::new(name, Status::Fail, vec![error]));
            continue;
        }
        let record_path = evidence.join("mutations").join(format!("{id}.json"));
        if !record_path.is_file() {
            reqs.push(Requirement::new(name, Status::NotRun, vec![format!("no detection record at {}", record_path.display())]));
            continue;
        }
        let record: DetectionRecord = serde_json::from_str(
            &std::fs::read_to_string(&record_path).map_err(|e| format!("{}: {e}", record_path.display()))?,
        )
        .map_err(|e| format!("{}: {e}", record_path.display()))?;
        let baseline_digest = match (&record.subject, expected_class) {
            (crate::evidence::DetectionSubject::OracleCompared { adapter_blake3, .. }, "semantic")
            | (crate::evidence::DetectionSubject::NativeChoicePrivacy { adapter_blake3, .. }, "semantic")
            | (crate::evidence::DetectionSubject::ReleaseCorpus { adapter_blake3, .. }, "semantic") => Some(adapter_blake3),
            (crate::evidence::DetectionSubject::HarnessSelfTest { .. }, "harness") => None,
            _ => {
                reqs.push(Requirement::new(name, Status::Fail, vec!["record subject kind differs from the registered mutation class".into()]));
                continue;
            }
        };
        let baseline_path = if let Some(digest) = baseline_digest {
            a2_release::Digest::parse(digest).map_err(|e| format!("{}: {e}", record_path.display()))?;
            let path = evidence.join("mutations/baselines").join(format!("{digest}.a2-verification"));
            match std::fs::symlink_metadata(&path) {
                Ok(metadata) if metadata.file_type().is_file() => {
                    if let Err(error) = crate::mutation::verify_retained_baseline(&path, digest, launcher_execute_bits) {
                        reqs.push(Requirement::new(name, Status::Fail, vec![error]));
                        continue;
                    }
                    Some(path)
                }
                Ok(_) => {
                    reqs.push(Requirement::new(name, Status::Fail, vec![format!("clean baseline is not a regular file: {}", path.display())]));
                    continue;
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    reqs.push(Requirement::new(name, Status::NotRun, vec![format!("no retained clean baseline at {}", path.display())]));
                    continue;
                }
                Err(error) => return Err(format!("{}: {error}", path.display())),
            }
        } else {
            None
        };
        let expected = match crate::mutation::expected_detection(
            root,
            id,
            &oracle,
            &cases,
            baseline_path.as_deref(),
            &launcher,
            row_workload,
        ) {
            Ok(expected) => expected,
            Err(error) => {
                reqs.push(Requirement::new(name, Status::Fail, vec![error]));
                continue;
            }
        };
        let mut problems = Vec::new();
        if record.schema != crate::evidence::MUTATION_DETECTION_SCHEMA {
            problems.push(format!("unknown detection record schema {}", record.schema));
        }
        if record.id != *id {
            problems.push(format!("record is for {}", record.id));
        }
        if record.patch_blake3 != expected.patch_blake3 {
            problems.push("record was made for a different patch".into());
        }
        if record.expect_blake3 != expected.expect_blake3 {
            problems.push("record was made for a different expectation".into());
        }
        if record.class != expected.class {
            problems.push(format!("record is class {}, expected {}", record.class, expected.class));
        }
        if record.detector != expected.detector {
            problems.push(format!("detected by {}, expected {}", record.detector, expected.detector));
        }
        if record.subject != expected.subject {
            problems.extend(crate::mutation::subject_differences(&record.subject, &expected.subject));
        }
        if !record.detected {
            problems.push("not detected".into());
        }
        if record.expected_failing_cases != expected.expected_failing_cases {
            problems.push("record has a different expected case set".into());
        }
        if record.failing_cases != expected.expected_failing_cases {
            problems.push("failing cases differ from the expectation".into());
        }
        reqs.push(from_problems(name, problems));
    }
    Ok(reqs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evidence::digest_file;
    use std::fs;

    fn tree(tag: &str) -> std::path::PathBuf {
        let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
        let dir = repo.join(format!(".work/tmp/harness/checks-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("verification/corpus/mutations")).unwrap();
        fs::create_dir_all(dir.join("verification/contracts/profiles")).unwrap();
        fs::create_dir_all(dir.join("verification/transitions")).unwrap();
        for relative in [
            ".cargo",
            "docs",
            "tools",
            "content",
            "crates/base/src",
            "verification/adapter/src",
        ] {
            fs::create_dir_all(dir.join(relative)).unwrap();
        }
        fs::write(
            dir.join("verification/corpus/required.json"),
            r#"{"matrix":["A01","A02"],"mutations":["m1"],
                "obligations":[{"prefix":"FND","domain":"found","count":2},{"prefix":"WLD","domain":"world","count":1}]}"#,
        )
        .unwrap();
        fs::write(
            dir.join("verification/contracts/registry"),
            format!("# c\nAincrad.Semantics.Arith Aincrad.Semantics.floorDiv_spec {}\n", "a".repeat(64)),
        )
        .unwrap();
        fs::write(
            dir.join("Cargo.toml"),
            "[workspace]\nmembers = [\"crates/base\"]\n[workspace.dependencies]\na2-base = { path = \"crates/base\" }\n",
        )
        .unwrap();
        fs::write(dir.join("Cargo.lock"), "version = 4\n").unwrap();
        fs::write(dir.join("rust-toolchain.toml"), "[toolchain]\nchannel = 'stable'\n").unwrap();
        fs::write(dir.join(".cargo/config.toml"), "[build]\n").unwrap();
        fs::write(dir.join("docs/NUMERIC-ENVELOPE.md"), "numeric envelope\n").unwrap();
        fs::write(
            dir.join("tools/engine_identity.rs"),
            "const IDENTITY_CRATES: &[&str] = &[\"base\"];\n",
        )
        .unwrap();
        fs::write(dir.join("content/pack.kdl"), "pack\n").unwrap();
        fs::write(dir.join("crates/base/Cargo.toml"), "[package]\nname = \"a2-base\"\n").unwrap();
        fs::write(dir.join("crates/base/src/lib.rs"), "pub fn source() -> u8 { 1 }\n").unwrap();
        fs::write(
            dir.join("verification/adapter/Cargo.toml"),
            "[dependencies]\na2-base = { path = \"../../crates/base\" }\n",
        )
        .unwrap();
        fs::write(dir.join("verification/adapter/Cargo.lock"), "version = 4\n").unwrap();
        fs::write(dir.join("verification/adapter/src/main.rs"), "fn main() {}\n").unwrap();
        dir
    }

    fn expected_harness_record(root: &Path, id: &str, detected: bool) -> DetectionRecord {
        let expected = crate::mutation::expected_detection(
            root,
            id,
            Path::new("unused-oracle"),
            Path::new("unused-cases"),
            None,
            &crate::evidence::executing_executable_path().unwrap(),
            crate::mutation::DetectionWorkload::None,
        )
        .unwrap();
        DetectionRecord {
            schema: crate::evidence::MUTATION_DETECTION_SCHEMA.to_string(),
            id: expected.id,
            class: expected.class,
            detector: expected.detector,
            detected,
            subject: expected.subject,
            patch_blake3: expected.patch_blake3,
            expect_blake3: expected.expect_blake3,
            expected_failing_cases: expected.expected_failing_cases.clone(),
            failing_cases: expected.expected_failing_cases,
        }
    }

    fn write_detection(evidence: &Path, record: &DetectionRecord) {
        write_detection_as(evidence, &record.id, record);
    }

    fn write_detection_as(evidence: &Path, filename: &str, record: &DetectionRecord) {
        fs::create_dir_all(evidence.join("mutations")).unwrap();
        fs::write(
            evidence.join(format!("mutations/{filename}.json")),
            serde_json::to_vec(record).unwrap(),
        )
        .unwrap();
    }

    fn contract(id: &str, formal: &str, reviewer: &str, conf: &str) -> String {
        format!(
            r#"{{"id":"{id}","priority":"P0","area":"a","statement":"s","formal":[{formal}],"depends":[],
            "profile":"reference-v1","symbols":["time.x"],"assumptions":[],"witnesses":[],"negatives":[],
            "evidence":["model-proof","conformance"],"status":{{"model-proof":"pass","conformance":"{conf}"}},
            "cases":[],"gaps":[],"owner":"o","reviewer":{reviewer},"history":[]}}"#
        )
    }

    fn write_approved_review_certificate(root: &Path, id: &str, reviewer: &str) {
        let path = root.join("verification/contracts/found.json");
        let contract = load_contracts(&path).unwrap().entries.into_iter().find(|entry| entry.id == id).unwrap();
        let registry = registered_theorem_fingerprints(&root.join("verification/contracts/registry")).unwrap();
        let profile_blake3 = crate::dossier::digest(&root.join("verification/contracts/profiles")).unwrap();
        let subject = review_subject(&contract, &profile_blake3, &registry).unwrap();
        let certificate = ReviewCertificate {
            schema: REVIEW_CERTIFICATE_SCHEMA.into(),
            contract: id.into(),
            reviewer: reviewer.into(),
            decision: ReviewDecision::Approved,
            subject,
        };
        fs::write(
            root.join(format!("verification/reviews/{id}.json")),
            a2_release::canonical_json(&certificate).unwrap(),
        )
        .unwrap();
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
            contract("FND-02", "\"Aincrad.Semantics.floorDiv_spec\"", "null", "pass")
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
    fn evidence_statuses_and_unreviewed_claims_do_not_become_x12_passes() {
        let d = tree("evidence-status");
        fs::create_dir_all(d.join("verification/reviews")).unwrap();
        fs::write(d.join("verification/reviews/FND-01.md"), "review is still pending\n").unwrap();
        let mut f = contract("FND-01", "", "\"unreviewed\"", "pass");
        f = f.replace("\"model-proof\":\"pass\"", "\"model-proof\":\"not-run\"");
        fs::write(d.join("verification/contracts/found.json"), format!(r#"{{"domain":"found","entries":[{f}]}}"#))
            .unwrap();

        let r = contracts(&d).unwrap();

        assert_eq!(status_of(&r, "evidence/FND-01/model-proof"), Status::NotRun);
        assert_eq!(status_of(&r, "reviews/FND-01"), Status::NotRun);
        assert_ne!(aggregate(r.iter().map(|x| x.status)), Status::Pass);

        let observed = f.replace("\"not-run\"", "\"observed\"");
        fs::write(d.join("verification/contracts/found.json"), format!(r#"{{"domain":"found","entries":[{observed}]}}"#))
            .unwrap();
        assert!(load_contracts(&d.join("verification/contracts/found.json")).is_err());
    }

    #[test]
    fn formal_pass_without_a_reviewer_is_not_run() {
        let d = tree("review-required");
        let f = format!(
            r#"{{"domain":"found","entries":[{}]}}"#,
            contract("FND-01", "\"Aincrad.Semantics.floorDiv_spec\"", "null", "pass")
        );
        fs::write(d.join("verification/contracts/found.json"), f).unwrap();

        let reqs = contracts(&d).unwrap();

        assert_eq!(status_of(&reqs, "reviews/FND-01"), Status::NotRun);
        assert_ne!(aggregate(reqs.iter().map(|r| r.status)), Status::Pass);
    }

    #[test]
    fn pending_reviewer_is_not_run_before_a_missing_review_is_read() {
        let d = tree("review-pending");
        let f = format!(
            r#"{{"domain":"found","entries":[{}]}}"#,
            contract("FND-01", "\"Aincrad.Semantics.floorDiv_spec\"", r#""unreviewed""#, "pass")
        );
        fs::write(d.join("verification/contracts/found.json"), f).unwrap();

        let reqs = contracts(&d).unwrap();
        let review = reqs.iter().find(|r| r.name == "reviews/FND-01").unwrap();

        assert_eq!(review.status, Status::NotRun);
        assert!(review.details.iter().any(|detail| detail.contains("pending") || detail.contains("unreviewed")));
        assert!(!review.details.iter().any(|detail| detail.contains("missing")));
    }

    #[test]
    fn explicit_review_reference_is_not_replaced_by_the_old_canonical_file() {
        let d = tree("review-reference");
        fs::create_dir_all(d.join("verification/reviews")).unwrap();
        fs::write(d.join("verification/reviews/FND-01.md"), "approved old review\n").unwrap();
        let f = format!(
            r#"{{"domain":"found","entries":[{}]}}"#,
            contract(
                "FND-01",
                "\"Aincrad.Semantics.floorDiv_spec\"",
                r#""independent-review: verification/reviews/world-fresh-SUMMARY.md""#,
                "pass"
            )
        );
        fs::write(d.join("verification/contracts/found.json"), f).unwrap();

        let reqs = contracts(&d).unwrap();
        let review = reqs.iter().find(|r| r.name == "reviews/FND-01").unwrap();

        assert_eq!(review.status, Status::Fail);
        assert!(review.details.iter().any(|detail| detail.contains("world-fresh-SUMMARY.md")));
        assert_eq!(status_of(&reqs, "review-docs/FND-01"), Status::Pass);
    }

    #[test]
    fn explicit_review_path_requires_a_named_reviewer() {
        let d = tree("review-path-only");
        fs::create_dir_all(d.join("verification/reviews")).unwrap();
        fs::write(d.join("verification/reviews/FND-01.md"), "independent review completed\n").unwrap();
        let f = format!(
            r#"{{"domain":"found","entries":[{}]}}"#,
            contract(
                "FND-01",
                "\"Aincrad.Semantics.floorDiv_spec\"",
                r#""verification/reviews/fresh.md""#,
                "pass"
            )
        );
        fs::write(d.join("verification/contracts/found.json"), f).unwrap();

        let reqs = contracts(&d).unwrap();
        let review = reqs.iter().find(|r| r.name == "reviews/FND-01").unwrap();
        assert_eq!(review.status, Status::Fail);
        assert!(review.details.iter().any(|detail| detail.contains("named reviewer identity")));
    }

    #[test]
    fn conformance_only_contracts_do_not_need_a_formal_reviewer() {
        let d = tree("review-conformance-only");
        let f = contract("FND-01", "", "null", "pass")
            .replace(r#""model-proof","conformance""#, r#""conformance""#)
            .replace(r#""model-proof":"pass","#, "");
        fs::write(d.join("verification/contracts/found.json"), format!(r#"{{"domain":"found","entries":[{f}]}}"#))
            .unwrap();

        let reqs = contracts(&d).unwrap();

        assert_eq!(status_of(&reqs, "evidence/FND-01/conformance"), Status::Pass);
        assert!(!reqs.iter().any(|r| r.name == "reviews/FND-01"));
    }

    #[test]
    fn review_subject_export_is_stable_matches_certificates_and_tracks_current_inputs() {
        let d = tree("review-subject-export");
        fs::create_dir_all(d.join("verification/reviews")).unwrap();
        fs::write(d.join("verification/reviews/FND-01.md"), "independent review completed\n").unwrap();
        fs::write(d.join("verification/reviews/keep.md"), "preserve this source file\n").unwrap();
        let model = contract("FND-01", r#""Aincrad.Semantics.floorDiv_spec""#, r#""alice""#, "pass");
        let instance = contract("FND-02", r#""Aincrad.Semantics.floorDiv_spec""#, "null", "pass")
            .replace(r#""model-proof","conformance""#, r#""instance-proof","conformance""#)
            .replace(r#""model-proof":"pass","#, r#""instance-proof":"pass","#);
        let conformance = contract("FND-03", "", "null", "pass")
            .replace(r#""model-proof","conformance""#, r#""conformance""#)
            .replace(r#""model-proof":"pass","#, "");
        let path = d.join("verification/contracts/found.json");
        fs::write(
            &path,
            format!(r#"{{"domain":"found","entries":[{instance},{conformance},{model}]}}"#),
        )
        .unwrap();
        write_approved_review_certificate(&d, "FND-01", "alice");

        let report = review_subjects(&d).unwrap();
        assert_eq!(report.schema, "a2-verification-review-subjects/1");
        let serialized = serde_json::to_value(&report).unwrap();
        assert_eq!(serialized["schema"], "a2-verification-review-subjects/1");
        assert!(serialized["subjects"][1]["reviewer"].is_null());
        assert_eq!(
            report.subjects.iter().map(|subject| subject.contract.as_str()).collect::<Vec<_>>(),
            ["FND-01", "FND-02"]
        );
        assert_eq!(report.subjects[0].reviewer.as_deref(), Some("alice"));
        assert_eq!(report.subjects[1].reviewer, None);
        let certificate: ReviewCertificate = a2_release::decode_json(
            &fs::read(d.join("verification/reviews/FND-01.json")).unwrap(),
            "verification review certificate",
        )
        .unwrap();
        assert_eq!(report.subjects[0].subject, certificate.subject);
        assert_eq!(status_of(&contracts(&d).unwrap(), "reviews/FND-01"), Status::Pass);
        assert!(!d.join("verification/reviews/FND-02.json").exists());
        assert_eq!(
            fs::read(d.join("verification/reviews/keep.md")).unwrap(),
            b"preserve this source file\n"
        );

        let reordered = format!(r#"{{"domain":"found","entries":[{model},{conformance},{instance}]}}"#);
        fs::write(&path, &reordered).unwrap();
        assert_eq!(review_subjects(&d).unwrap().subjects, report.subjects);

        let changed_statement = model.replace(r#""statement":"s""#, r#""statement":"changed""#);
        fs::write(
            &path,
            format!(r#"{{"domain":"found","entries":[{changed_statement},{conformance},{instance}]}}"#),
        )
        .unwrap();
        let changed_statement = review_subjects(&d).unwrap();
        assert_ne!(changed_statement.subjects[0].subject.statement_blake3, report.subjects[0].subject.statement_blake3);
        assert_ne!(changed_statement.subjects[0].subject.claim_blake3, report.subjects[0].subject.claim_blake3);

        fs::write(&path, &reordered).unwrap();
        let profile_path = d.join("verification/contracts/profiles/reference-v1.release.json");
        fs::write(&profile_path, r#"{"profile":"reference-v1","entries":[]}"#).unwrap();
        let changed_profile = review_subjects(&d).unwrap();
        assert_ne!(changed_profile.subjects[0].subject.profile_blake3, report.subjects[0].subject.profile_blake3);
        fs::remove_file(profile_path).unwrap();

        fs::write(
            d.join("verification/contracts/registry"),
            format!("Aincrad.Semantics.Arith Aincrad.Semantics.floorDiv_spec {}\n", "b".repeat(64)),
        )
        .unwrap();
        let changed_registry = review_subjects(&d).unwrap();
        assert_ne!(changed_registry.subjects[0].subject.formal, report.subjects[0].subject.formal);

        fs::write(
            d.join("verification/contracts/registry"),
            format!("Aincrad.Semantics.Arith Aincrad.Semantics.floorDiv_spec {}\n", "a".repeat(64)),
        )
        .unwrap();
        let changed_gap = model.replace(r#""gaps":[]"#, r#""gaps":[{"kind":"scope","detail":"narrow"}]"#);
        fs::write(
            &path,
            format!(r#"{{"domain":"found","entries":[{changed_gap},{conformance},{instance}]}}"#),
        )
        .unwrap();
        let changed_gap = review_subjects(&d).unwrap();
        assert_ne!(changed_gap.subjects[0].subject.claim_blake3, report.subjects[0].subject.claim_blake3);

        let contract = load_contracts(&path).unwrap().entries.remove(0);
        let registry = registered_theorem_fingerprints(&d.join("verification/contracts/registry")).unwrap();
        assert!(review_subject(&contract, "not-a-profile-digest", &registry).is_err());
    }

    #[test]
    fn review_subject_export_rejects_invalid_contract_register_inputs() {
        let d = tree("review-subject-export-rejects");
        let valid = contract("FND-01", r#""Aincrad.Semantics.floorDiv_spec""#, "null", "pass");
        let path = d.join("verification/contracts/found.json");

        fs::write(&path, r#"{"domain":"found","entries":[}"#).unwrap();
        assert!(review_subjects(&d).is_err());

        let unknown_profile = valid.replace(r#""profile":"reference-v1""#, r#""profile":"future-profile""#);
        fs::write(&path, format!(r#"{{"domain":"found","entries":[{unknown_profile}]}}"#)).unwrap();
        assert!(review_subjects(&d).unwrap_err().contains("unknown semantic profile"));

        let no_formal = valid.replace(r#""formal":["Aincrad.Semantics.floorDiv_spec"]"#, r#""formal":[]"#);
        fs::write(&path, format!(r#"{{"domain":"found","entries":[{no_formal}]}}"#)).unwrap();
        assert!(review_subjects(&d).unwrap_err().contains("non-empty set of registered formal statements"));

        let unregistered = valid.replace("Aincrad.Semantics.floorDiv_spec", "Aincrad.Nope.missing");
        fs::write(&path, format!(r#"{{"domain":"found","entries":[{unregistered}]}}"#)).unwrap();
        assert!(review_subjects(&d).unwrap_err().contains("names unregistered theorem"));

        fs::write(&path, format!(r#"{{"domain":"found","entries":[{valid}]}}"#)).unwrap();
        let duplicate = d.join("verification/contracts/time.json");
        fs::write(&duplicate, format!(r#"{{"domain":"time","entries":[{valid}]}}"#)).unwrap();
        assert!(review_subjects(&d).unwrap_err().contains("id also defined in another file"));
    }

    #[test]
    fn canonical_contract_review_document_remains_separate_from_the_named_review() {
        let d = tree("review-canonical-document");
        fs::create_dir_all(d.join("verification/reviews")).unwrap();
        fs::write(d.join("verification/reviews/world-fresh-SUMMARY.md"), "independent review completed\n").unwrap();
        let f = format!(
            r#"{{"domain":"found","entries":[{}]}}"#,
            contract(
                "FND-01",
                "\"Aincrad.Semantics.floorDiv_spec\"",
                r#""independent-review: verification/reviews/world-fresh-SUMMARY.md""#,
                "pass"
            )
        );
        fs::write(d.join("verification/contracts/found.json"), f).unwrap();
        write_approved_review_certificate(&d, "FND-01", "independent-review");

        let reqs = contracts(&d).unwrap();

        assert_eq!(status_of(&reqs, "reviews/FND-01"), Status::Pass);
        assert_eq!(status_of(&reqs, "review-docs/FND-01"), Status::Fail);
    }

    #[test]
    fn explicit_review_paths_reject_traversal_instead_of_falling_back() {
        let d = tree("review-traversal");
        fs::create_dir_all(d.join("verification/reviews")).unwrap();
        fs::write(d.join("verification/reviews/FND-01.md"), "approved old review\n").unwrap();
        let f = format!(
            r#"{{"domain":"found","entries":[{}]}}"#,
            contract(
                "FND-01",
                "\"Aincrad.Semantics.floorDiv_spec\"",
                r#""reviewer: verification/reviews/../outside.md""#,
                "pass"
            )
        );
        fs::write(d.join("verification/contracts/found.json"), f).unwrap();

        let reqs = contracts(&d).unwrap();
        let review = reqs.iter().find(|r| r.name == "reviews/FND-01").unwrap();

        assert_eq!(review.status, Status::Fail);
        assert!(review.details.iter().any(|detail| detail.contains("flat Markdown file")));
        assert_eq!(status_of(&reqs, "review-docs/FND-01"), Status::Pass);
    }

    #[cfg(unix)]
    #[test]
    fn explicit_review_paths_reject_symlinks() {
        use std::os::unix::fs::symlink;

        let d = tree("review-symlink");
        fs::create_dir_all(d.join("verification/reviews")).unwrap();
        let external = d.join("outside.md");
        fs::write(&external, "approved external review\n").unwrap();
        symlink(&external, d.join("verification/reviews/world-fresh-SUMMARY.md")).unwrap();
        let f = format!(
            r#"{{"domain":"found","entries":[{}]}}"#,
            contract(
                "FND-01",
                "\"Aincrad.Semantics.floorDiv_spec\"",
                r#""independent-review: verification/reviews/world-fresh-SUMMARY.md""#,
                "pass"
            )
        );
        fs::write(d.join("verification/contracts/found.json"), f).unwrap();

        let reqs = contracts(&d).unwrap();
        let review = reqs.iter().find(|r| r.name == "reviews/FND-01").unwrap();

        assert_eq!(review.status, Status::Fail);
        assert!(review.details.iter().any(|detail| detail.contains("symlink")));
    }

    #[test]
    fn profiles_reject_unknown_ids_and_keep_observed_clauses_unsupported() {
        let d = tree("profile-status");
        let path = d.join("verification/contracts/profiles/reference-v1.release.json");
        fs::write(
            &path,
            r#"{"domain":"release","profile":"reference-v1","entries":[{"area":"a","basis":"b","id":"x","path":"p","statement":"s","status":"observed","value":null}]}"#,
        )
        .unwrap();
        let reqs = contracts(&d).unwrap();
        assert_eq!(status_of(&reqs, "profiles/reference-v1.release/x"), Status::Unsupported);

        let unknown = fs::read_to_string(&path).unwrap().replace("reference-v1", "future-v9");
        fs::write(&path, unknown).unwrap();
        assert_eq!(status_of(&contracts(&d).unwrap(), "profiles/reference-v1.release"), Status::Fail);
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
        let missing = ok.replace("\"area\":\"a\",", "");
        fs::write(d.join("verification/contracts/found.json"), format!(r#"{{"domain":"found","entries":[{missing}]}}"#)).unwrap();
        assert!(load_contracts(&d.join("verification/contracts/found.json")).is_err());
        let duplicate_evidence = ok.replace(
            "\"evidence\":[\"model-proof\",\"conformance\"]",
            "\"evidence\":[\"model-proof\",\"model-proof\"]",
        );
        fs::write(
            d.join("verification/contracts/found.json"),
            format!(r#"{{"domain":"found","entries":[{duplicate_evidence}]}}"#),
        )
        .unwrap();
        assert!(load_contracts(&d.join("verification/contracts/found.json")).unwrap_err().contains("duplicate evidence class"));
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
        let f = format!(r#"{{"domain":"time","entries":[{}]}}"#, contract("TIM-01", "\"Aincrad.Semantics.floorDiv_spec\"", "null", "pass"));
        fs::write(d.join("verification/contracts/time.json"), f).unwrap();
        let r = contracts(&d).unwrap();
        assert_eq!(status_of(&r, "contracts/time"), Status::Fail);
    }

    #[test]
    fn malformed_transition_registers_are_not_ignored_by_contract_checks() {
        let d = tree("malformed-transition");
        fs::write(d.join("verification/transitions/time.json"), "not-json\n").unwrap();
        assert!(contracts(&d).err().unwrap().contains("time.json"));
    }

    #[test]
    fn release_projection_summaries_are_not_exact_and_missing_maps_fail() {
        let d = tree("release-projection");
        fs::create_dir_all(d.join("verification/extraction")).unwrap();
        let path = d.join("verification/extraction/release.json");
        fs::write(
            &path,
            r#"{"domain":"release","entries":[{"production":"EdgeDef.from","path":"content:1","spec":"Release.Edge.from","status":"modeled","reason":""}]}"#,
        )
        .unwrap();

        let reqs = coverage(&d).unwrap();
        let summary = reqs.iter().find(|r| r.name == "extraction/release").unwrap();
        assert_eq!(summary.status, Status::Unsupported);
        assert!(summary.details.iter().any(|detail| detail.contains("summary")));

        fs::write(
            &path,
            r#"{"domain":"release","entries":[{"production":"DevelopmentVariant.numeric_override","path":"content:1","spec":"Release.DevelopmentVariant.numeric_override","status":"modeled","reason":""}]}"#,
        )
        .unwrap();
        let reqs = coverage(&d).unwrap();
        let not_exported = reqs.iter().find(|r| r.name == "extraction/release").unwrap();
        assert_eq!(not_exported.status, Status::Unsupported);
        assert!(not_exported.details.iter().any(|detail| detail.contains("not exported")));

        fs::write(
            &path,
            r#"{"domain":"release","entries":[{"production":"PayloadEntry.blake3","path":"content:1","spec":"Release.Payload.blake3","status":"modeled","reason":""}]}"#,
        )
        .unwrap();
        let reqs = coverage(&d).unwrap();
        let exact = reqs.iter().find(|r| r.name == "extraction/release").unwrap();
        assert_eq!(exact.status, Status::Pass);
        assert!(exact.details.iter().any(|detail| detail.contains("exact ->")));

        fs::write(
            &path,
            r#"{"domain":"release","entries":[{"production":"Missing.field","path":"content:1","spec":"Release.Missing.field","status":"modeled","reason":""}]}"#,
        )
        .unwrap();
        let reqs = coverage(&d).unwrap();
        let missing = reqs.iter().find(|r| r.name == "extraction/release").unwrap();
        assert_eq!(missing.status, Status::Fail);
        assert!(missing.details.iter().any(|detail| detail.contains("no transition projection classification")));
    }

    #[test]
    fn missing_extraction_register_is_not_reported_as_covered() {
        let d = tree("missing-extraction");
        fs::write(
            d.join("verification/transitions/time.json"),
            r#"{"domain":"time","entries":[{"id":"time.x","symbol":"time.x","path":"p:1","kind":"public-api","effect":"e","touches":[],"preconditions":[],"failures":[],"driver":"owner-test","coverage":"mapped","notes":""}]}"#,
        )
        .unwrap();

        assert_eq!(status_of(&coverage(&d).unwrap(), "extraction/time"), Status::NotRun);
    }

    #[test]
    fn empty_coverage_registers_are_not_reported_as_passes() {
        let d = tree("empty-coverage");
        let reqs = coverage(&d).unwrap();
        assert_eq!(status_of(&reqs, "transitions"), Status::NotRun);
        assert_eq!(status_of(&reqs, "extraction"), Status::NotRun);
    }

    #[test]
    fn contract_status_maps_reject_duplicate_keys() {
        let d = tree("duplicate-status");
        let entry = contract("FND-01", "", "null", "pass").replace(
            r#""conformance":"pass""#,
            r#""conformance":"fail","conformance":"pass""#,
        );
        let path = d.join("verification/contracts/found.json");
        fs::write(path, format!(r#"{{"domain":"found","entries":[{entry}]}}"#)).unwrap();

        assert!(load_contracts(&d.join("verification/contracts/found.json")).is_err());
    }

    #[test]
    fn contract_status_maps_reject_duplicates_after_escape_decoding() {
        let d = tree("escaped-duplicate-status");
        let entry = contract("FND-01", "", "null", "pass").replace(
            r#""conformance":"pass""#,
            r#""conformance":"fail","conform\u0061nce":"pass""#,
        );
        let path = d.join("verification/contracts/found.json");
        fs::write(path, format!(r#"{{"domain":"found","entries":[{entry}]}}"#)).unwrap();

        assert!(load_contracts(&d.join("verification/contracts/found.json")).is_err());
    }

    #[test]
    fn profile_clauses_reject_duplicate_keys_nested_in_value_registers() {
        let d = tree("nested-profile-duplicate");
        let path = d.join("verification/contracts/profiles/reference-v1.release.json");
        fs::write(
            &path,
            r#"{"domain":"release","entries":[{"area":"a","basis":"b","id":"canon.x","path":"p","statement":"s","status":"approved","status":"observed","value":null}],"profile":"reference-v1"}"#,
        )
        .unwrap();

        assert!(load_profile(&path).is_err());
    }

    #[test]
    fn model_proof_pass_requires_a_registered_formal_statement() {
        let d = tree("formal-statement");
        let v = d.join("verification");
        fs::write(
            v.join("corpus/required.json"),
            r#"{"matrix":["A01"],"mutations":["m1"],"obligations":[{"prefix":"FND","domain":"found","count":1}]}"#,
        )
        .unwrap();
        fs::write(
            v.join("contracts/registry"),
            format!("Aincrad.Semantics.Arith Aincrad.Semantics.floorDiv_spec {}\n", "a".repeat(64)),
        )
        .unwrap();
        fs::write(
            v.join("transitions/time.json"),
            r#"{"domain":"time","entries":[{"id":"time.x","symbol":"time.x","path":"p:1","kind":"public-api","effect":"e","touches":[],"preconditions":[],"failures":[],"driver":"owner-test","coverage":"mapped","notes":""}]}"#,
        )
        .unwrap();
        fs::create_dir_all(v.join("reviews")).unwrap();
        fs::write(v.join("reviews/FND-01.md"), "independent review completed\n").unwrap();

        let entry = contract(
            "FND-01",
            r#""Aincrad.Semantics.floorDiv_spec""#,
            r#""independent-review""#,
            "pass",
        );
        let path = v.join("contracts/found.json");
        fs::write(&path, format!(r#"{{"domain":"found","entries":[{entry}]}}"#)).unwrap();
        write_approved_review_certificate(&d, "FND-01", "independent-review");
        let control = contracts(&d).unwrap();
        assert_eq!(aggregate(control.iter().map(|requirement| requirement.status)), Status::Pass);

        let no_formal = entry.replace(
            r#""formal":["Aincrad.Semantics.floorDiv_spec"]"#,
            r#""formal":[]"#,
        );
        fs::write(path, format!(r#"{{"domain":"found","entries":[{no_formal}]}}"#)).unwrap();
        let result = contracts(&d).unwrap();

        assert_ne!(aggregate(result.iter().map(|requirement| requirement.status)), Status::Pass);
        assert_eq!(status_of(&result, "evidence/FND-01/model-proof"), Status::Fail);
    }

    #[test]
    fn review_certificate_is_bound_to_statement_and_registry_fingerprints() {
        let d = tree("review-certificate-binding");
        fs::create_dir_all(d.join("verification/reviews")).unwrap();
        fs::write(d.join("verification/reviews/FND-01.md"), "independent review completed\n").unwrap();
        let entry = contract(
            "FND-01",
            "\"Aincrad.Semantics.floorDiv_spec\"",
            "\"alice\"",
            "pass",
        );
        let path = d.join("verification/contracts/found.json");
        fs::write(&path, format!(r#"{{"domain":"found","entries":[{entry}]}}"#)).unwrap();
        write_approved_review_certificate(&d, "FND-01", "alice");

        let current = contracts(&d).unwrap();
        assert_eq!(status_of(&current, "reviews/FND-01"), Status::Pass);

        let different_reviewer = entry.replace(r#""reviewer":"alice""#, r#""reviewer":"bob""#);
        fs::write(&path, format!(r#"{{"domain":"found","entries":[{different_reviewer}]}}"#)).unwrap();
        let mismatched_reviewer = contracts(&d).unwrap();
        assert_eq!(status_of(&mismatched_reviewer, "reviews/FND-01"), Status::Fail);
        assert!(mismatched_reviewer.iter().find(|r| r.name == "reviews/FND-01").unwrap().details.iter().any(|detail| detail.contains("reviewer differs")));

        fs::write(&path, format!(r#"{{"domain":"found","entries":[{entry}]}}"#)).unwrap();
        let changed_statement = entry.replace("\"statement\":\"s\"", "\"statement\":\"changed\"");
        fs::write(&path, format!(r#"{{"domain":"found","entries":[{changed_statement}]}}"#)).unwrap();
        let stale_statement = contracts(&d).unwrap();
        assert_eq!(status_of(&stale_statement, "reviews/FND-01"), Status::Fail);
        assert!(stale_statement.iter().find(|r| r.name == "reviews/FND-01").unwrap().details.iter().any(|detail| detail.contains("statement differs")));

        fs::write(&path, format!(r#"{{"domain":"found","entries":[{entry}]}}"#)).unwrap();
        let profile_path = d.join("verification/contracts/profiles/reference-v1.release.json");
        fs::write(
            &profile_path,
            r#"{"domain":"release","profile":"reference-v1","entries":[{"area":"a","basis":"b","id":"x","path":"p","statement":"s","status":"observed","value":null}]}"#,
        )
        .unwrap();
        let stale_profile = contracts(&d).unwrap();
        assert_eq!(status_of(&stale_profile, "reviews/FND-01"), Status::Fail);
        assert!(stale_profile.iter().find(|r| r.name == "reviews/FND-01").unwrap().details.iter().any(|detail| detail.contains("profile inputs differ")));
        fs::remove_file(profile_path).unwrap();

        fs::write(
            d.join("verification/contracts/registry"),
            format!("Aincrad.Semantics.Arith Aincrad.Semantics.floorDiv_spec {}\n", "b".repeat(64)),
        )
        .unwrap();
        let stale_registry = contracts(&d).unwrap();
        assert_eq!(status_of(&stale_registry, "reviews/FND-01"), Status::Fail);
        assert!(stale_registry.iter().find(|r| r.name == "reviews/FND-01").unwrap().details.iter().any(|detail| detail.contains("theorem fingerprints")));

        fs::remove_file(d.join("verification/reviews/FND-01.json")).unwrap();
        let missing_certificate = contracts(&d).unwrap();
        assert_eq!(status_of(&missing_certificate, "reviews/FND-01"), Status::NotRun);
    }

    #[test]
    fn review_certificates_reject_rejection_unknown_fields_and_duplicate_keys() {
        let d = tree("review-certificate-strict");
        fs::create_dir_all(d.join("verification/reviews")).unwrap();
        fs::write(d.join("verification/reviews/FND-01.md"), "independent review completed\n").unwrap();
        let entry = contract("FND-01", "\"Aincrad.Semantics.floorDiv_spec\"", "\"alice\"", "pass");
        fs::write(
            d.join("verification/contracts/found.json"),
            format!(r#"{{"domain":"found","entries":[{entry}]}}"#),
        )
        .unwrap();
        write_approved_review_certificate(&d, "FND-01", "alice");
        let path = d.join("verification/reviews/FND-01.json");
        let valid = fs::read_to_string(&path).unwrap();

        fs::write(&path, valid.replace("\"approved\"", "\"rejected\"" )).unwrap();
        assert_eq!(status_of(&contracts(&d).unwrap(), "reviews/FND-01"), Status::Fail);

        fs::write(&path, valid.replace("\"schema\"", "\"extra\":true,\"schema\"" )).unwrap();
        assert_eq!(status_of(&contracts(&d).unwrap(), "reviews/FND-01"), Status::Fail);

        fs::write(&path, valid.replace("\"decision\":\"approved\"", "\"decision\":\"approved\",\"decision\":\"approved\"" )).unwrap();
        let duplicate = contracts(&d).unwrap();
        assert_eq!(status_of(&duplicate, "reviews/FND-01"), Status::Fail);
        assert!(duplicate.iter().find(|r| r.name == "reviews/FND-01").unwrap().details.iter().any(|detail| detail.contains("duplicate")));
    }

    #[test]
    fn matrix_requires_complete_evidence_and_mutation_rows_remain_not_run() {
        let d = tree("rows");
        assert!(matrix(&d).is_err());
        fs::write(
            d.join("verification/corpus/matrix.json"),
            r#"{"rows":[{"id":"A01","contracts":["FND-01"],"cases":[],"control":"","status":"pass"}]}"#,
        )
        .unwrap();
        assert!(matrix(&d).is_err());

        let ev = d.join("ev");
        let m = mutations(&d, &ev).unwrap();
        assert_eq!(status_of(&m, "mutations/m1"), Status::NotRun);
        let md = d.join("verification/corpus/mutations/m1");
        fs::create_dir_all(&md).unwrap();
        fs::write(md.join("mutation.patch"), "p").unwrap();
        fs::write(md.join("expect"), "class harness\npaths verification/adapter/src\nselftest c1\n").unwrap();
        assert_eq!(status_of(&mutations(&d, &ev).unwrap(), "mutations/m1"), Status::NotRun);
        let rec = |detected: bool, patch: &str| {
            let mut record = expected_harness_record(&d, "m1", detected);
            record.patch_blake3 = patch.to_string();
            write_detection(&ev, &record);
        };
        let digest = digest_file(&md.join("mutation.patch")).unwrap();
        fs::create_dir_all(ev.join("release/shipped")).unwrap();
        rec(true, &digest);
        assert_eq!(
            status_of(&mutations(&d, &ev).unwrap(), "mutations/m1"),
            Status::Pass,
            "non-release rows ignore the batch's invalid release workload"
        );
        rec(false, &digest);
        assert_eq!(status_of(&mutations(&d, &ev).unwrap(), "mutations/m1"), Status::Fail);
        rec(true, "stale");
        assert_eq!(status_of(&mutations(&d, &ev).unwrap(), "mutations/m1"), Status::Fail);
    }

    #[test]
    fn release_corpus_mutation_without_a_materialized_release_fails() {
        let d = tree("release-workload-required");
        let mutation = d.join("verification/corpus/mutations/m1");
        fs::create_dir_all(&mutation).unwrap();
        fs::write(mutation.join("mutation.patch"), "patch bytes\n").unwrap();
        fs::write(
            mutation.join("expect"),
            "class semantic\npaths crates/base\ndetector recipe-class-mismatch\ncommand release-corpus\ncases roster-extra-file\n",
        )
        .unwrap();

        let reqs = mutations(&d, &d.join("ev")).unwrap();
        let requirement = reqs.iter().find(|requirement| requirement.name == "mutations/m1").unwrap();
        assert_eq!(requirement.status, Status::Fail);
        assert!(requirement.details.iter().any(|detail| detail.contains("release/shipped")));
    }

    #[test]
    fn matrix_requirements_preserve_strict_row_results() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("repository root");
        let report = crate::matrix::check(&root).expect("strict matrix report");
        let reqs = matrix(&root).expect("matrix requirements");

        assert_eq!(reqs.len(), report.rows.len());
        for row in report.rows {
            let requirement = reqs
                .iter()
                .find(|requirement| requirement.name == format!("matrix/{}", row.id))
                .expect("matching matrix requirement");
            assert_eq!(requirement.status, row.status, "{}", row.id);
            let contract_detail = format!("contracts: {}", row.contracts.join(", "));
            assert_eq!(requirement.details.first(), Some(&contract_detail), "{}", row.id);
            assert_eq!(requirement.details[1..], row.details, "{}", row.id);
        }
    }

    #[test]
    fn a_detection_record_for_an_old_expectation_is_not_reused() {
        let d = tree("stale-expectation");
        let md = d.join("verification/corpus/mutations/m1");
        fs::create_dir_all(&md).unwrap();
        fs::write(md.join("mutation.patch"), "patch bytes\n").unwrap();
        fs::write(md.join("expect"), "class harness\npaths verification/adapter/src\nselftest c1\n").unwrap();
        let ev = d.join("ev");
        let record = expected_harness_record(&d, "m1", true);
        write_detection(&ev, &record);
        fs::write(md.join("expect"), "class harness\npaths verification/adapter/src\nselftest c2\n").unwrap();

        assert_eq!(status_of(&mutations(&d, &ev).unwrap(), "mutations/m1"), Status::Fail);
    }

    #[test]
    fn detection_records_must_match_the_required_subject_and_class() {
        let d = tree("wrong-subject");
        let md = d.join("verification/corpus/mutations/m1");
        fs::create_dir_all(&md).unwrap();
        fs::write(md.join("mutation.patch"), "patch bytes\n").unwrap();
        fs::write(md.join("expect"), "class harness\npaths verification/adapter/src\nselftest c1\n").unwrap();
        let ev = d.join("ev");
        let mut record = expected_harness_record(&d, "m1", true);
        record.id = "wrong-id".into();
        write_detection_as(&ev, "m1", &record);

        let reqs = mutations(&d, &ev).unwrap();
        assert_eq!(status_of(&reqs, "mutations/m1"), Status::Fail);
        let details = &reqs.iter().find(|r| r.name == "mutations/m1").unwrap().details;
        assert!(details.iter().any(|detail| detail.contains("record is for wrong-id")));

        let mut record = expected_harness_record(&d, "m1", true);
        record.subject = crate::evidence::DetectionSubject::OracleCompared {
            engine_blake3: "1".repeat(64),
            engine_inputs_blake3: "2".repeat(64),
            adapter_blake3: "3".repeat(64),
            adapter_source_blake3: "4".repeat(64),
            launcher_blake3: "5".repeat(64),
            oracle_blake3: "6".repeat(64),
            profile_id: "reference-v1".into(),
            profile_blake3: "7".repeat(64),
            corpus_blake3: "8".repeat(64),
        };
        write_detection(&ev, &record);
        let reqs = mutations(&d, &ev).unwrap();
        assert_eq!(status_of(&reqs, "mutations/m1"), Status::Fail);
        let details = &reqs.iter().find(|r| r.name == "mutations/m1").unwrap().details;
        assert!(details.iter().any(|detail| detail.contains("subject kind differs")));

        let mut record = expected_harness_record(&d, "m1", true);
        record.class = "semantic".into();
        write_detection(&ev, &record);
        let reqs = mutations(&d, &ev).unwrap();
        assert_eq!(status_of(&reqs, "mutations/m1"), Status::Fail);
        let details = &reqs.iter().find(|r| r.name == "mutations/m1").unwrap().details;
        assert!(details.iter().any(|detail| detail.contains("record is class semantic")));
    }
}
