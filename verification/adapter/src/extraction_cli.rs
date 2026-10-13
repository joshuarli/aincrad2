//! Effectful boundary for the release extraction audit.

use std::fmt;
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};

use serde::Serialize;

use crate::driver::{Driver, StartError};
use crate::extraction_audit::{
    self, CensusField, CensusStatus, CheckReport, ProjectionClaim, ProjectionClass,
    ProjectionObservation, RELEASE_FIELDS,
};
use crate::ops::release::ExtractionProjection;
use crate::status::Status;
use crate::wire::Json;

const EXTRACTION_REGISTER: &str = "verification/extraction/release.json";
const RELEASE_PARAMS_SCHEMA: &str = "release.params/1";

/// Named options keep the two path-like CLI inputs from being swapped accidentally.
pub(crate) struct RunOptions<'a> {
    /// A normal path relative to the release driver's evidence root.
    pub(crate) release_reference: Option<&'a Path>,
    /// A new report file, relative to the repository root unless absolute.
    pub(crate) report_path: Option<&'a Path>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum ProjectionEvidence {
    NotObserved,
    PathPresenceOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum ReaderEvidence {
    NotCollected,
}

/// The command never claims a pass without independent reader and typed projection
/// observations; missing observations remain visible to report consumers.
#[derive(Debug, Serialize)]
pub(crate) struct RunReport {
    pub(crate) status: Status,
    pub(crate) census: CheckReport,
    projection_evidence: ProjectionEvidence,
    reader_evidence: ReaderEvidence,
    limitations: [&'static str; 3],
}

#[derive(Debug)]
pub(crate) enum RunError {
    Register { path: PathBuf, detail: String },
    InvalidReleaseReference { path: PathBuf, detail: &'static str },
    ReleaseInspection { reference: PathBuf, error: StartError },
    Serialize(serde_json::Error),
    ReportWrite { path: PathBuf, source: io::Error },
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Register { path, detail } => write!(f, "{}: {detail}", path.display()),
            Self::InvalidReleaseReference { path, detail } => {
                write!(f, "invalid release reference {}: {detail}", path.display())
            }
            Self::ReleaseInspection { reference, error } => {
                write!(f, "release {}: {error:?}", reference.display())
            }
            Self::Serialize(source) => write!(f, "serialize extraction report: {source}"),
            Self::ReportWrite { path, source } => write!(f, "write report {}: {source}", path.display()),
        }
    }
}

impl std::error::Error for RunError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Serialize(source) => Some(source),
            Self::ReportWrite { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Reads the live extraction register and Rust classification map, optionally asking
/// the existing release driver for a real projected state. The independent Lean reader
/// and semantic projection shapes are deliberately not inferred here.
pub(crate) fn run(root: &Path, options: RunOptions<'_>) -> Result<RunReport, RunError> {
    let register_path = root.join(EXTRACTION_REGISTER);
    let extraction = crate::registers::load_extraction(&register_path).map_err(|detail| RunError::Register {
        path: register_path,
        detail,
    })?;
    let census: Vec<CensusField> = extraction
        .entries
        .into_iter()
        .map(|entry| CensusField {
            production: entry.production,
            spec: entry.spec,
            status: match entry.status {
                crate::registers::ExtractionStatus::Modeled => CensusStatus::Modeled,
                crate::registers::ExtractionStatus::ParsedUnmodeled => CensusStatus::ParsedUnmodeled,
                crate::registers::ExtractionStatus::Unsupported => CensusStatus::Unsupported,
                crate::registers::ExtractionStatus::Omitted => CensusStatus::Omitted,
            },
            reason: entry.reason,
        })
        .collect();

    let claims = live_claims(&census, crate::ops::release::extraction_projection);
    let projection = options
        .release_reference
        .map(project_release)
        .transpose()?;
    let observed_paths = projection
        .as_ref()
        .map(|state| observed_projection_paths(state, &claims));
    let check = extraction_audit::check(&census, &claims, observed_paths.as_deref(), None);
    let status = if check.findings.is_empty() { Status::Inconclusive } else { Status::Fail };
    let report = RunReport {
        status,
        census: check,
        projection_evidence: if projection.is_some() {
            ProjectionEvidence::PathPresenceOnly
        } else {
            ProjectionEvidence::NotObserved
        },
        reader_evidence: ReaderEvidence::NotCollected,
        limitations: [
            "no independent Lean-reader observations were collected",
            "projection output is checked for path presence only; semantic shapes, units, identities, and ordering are unobserved",
            "the Rust projection classifier is queried only for census rows; it does not expose an enumerable map",
        ],
    };

    if let Some(report_path) = options.report_path {
        write_report(root, report_path, &report)?;
    }
    Ok(report)
}

fn live_claims(
    census: &[CensusField],
    mut classify: impl FnMut(&str) -> Option<ExtractionProjection>,
) -> Vec<(String, Option<ProjectionClaim>)> {
    census
        .iter()
        .filter(|field| field.status == CensusStatus::Modeled)
        .map(|field| {
            let claim = classify(&field.production).map(|projection| match projection {
                ExtractionProjection::Exact { path } => ProjectionClaim {
                    class: ProjectionClass::Exact,
                    path: Some(path),
                    reason: None,
                },
                ExtractionProjection::Summary { path, reason } => ProjectionClaim {
                    class: ProjectionClass::Summary,
                    path: Some(path),
                    reason: Some(reason),
                },
                ExtractionProjection::NotExported { reason } => ProjectionClaim {
                    class: ProjectionClass::NotExported,
                    path: None,
                    reason: Some(reason),
                },
            });
            (field.production.clone(), claim)
        })
        .collect()
}

fn project_release(reference: &Path) -> Result<Json, RunError> {
    let Some(reference_text) = reference.to_str() else {
        return Err(RunError::InvalidReleaseReference {
            path: reference.to_path_buf(),
            detail: "the driver reference must be UTF-8",
        });
    };
    if reference.is_absolute()
        || reference.components().any(|component| !matches!(component, Component::Normal(_)))
        || reference_text.is_empty()
        || !reference_text.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-' | b'/')
        })
    {
        return Err(RunError::InvalidReleaseReference {
            path: reference.to_path_buf(),
            detail: "use a relative evidence-root path with no parent, root, or prefix components",
        });
    }

    let params = Json::Obj(vec![
        ("release".to_owned(), Json::Str(reference_text.to_owned())),
        ("schema".to_owned(), Json::Str(RELEASE_PARAMS_SCHEMA.to_owned())),
    ]);
    let state = Driver::init(&crate::ops::release::DOMAIN, &params)
        .map_err(|error| RunError::ReleaseInspection { reference: reference.to_path_buf(), error })?;
    Ok(Driver::project(&crate::ops::release::DOMAIN, &state))
}

fn observed_projection_paths(
    state: &Json,
    claims: &[(String, Option<ProjectionClaim>)],
) -> Vec<ProjectionObservation> {
    let mut seen = std::collections::BTreeSet::new();
    let mut observations = Vec::new();
    for (_, claim) in claims {
        let Some(claim) = *claim else {
            continue;
        };
        let Some(path) = claim.path else {
            continue;
        };
        for component in path.split(',').map(str::trim).filter(|path| !path.is_empty()) {
            if path_exists(state, component) && seen.insert(component.to_owned()) {
                observations.push(ProjectionObservation {
                    path: component.to_owned(),
                    shape: None,
                });
            }
        }
    }
    observations
}

fn path_exists(root: &Json, path: &str) -> bool {
    let parts: Vec<_> = path.split('.').collect();
    !parts.is_empty() && path_exists_at(root, &parts)
}

fn path_exists_at(value: &Json, parts: &[&str]) -> bool {
    let Some((segment, tail)) = parts.split_first() else {
        return true;
    };
    let (key, selector) = match segment.split_once('[') {
        Some((key, selector)) if selector.ends_with(']') => {
            (key, Some(&selector[..selector.len() - 1]))
        }
        Some(_) => return false,
        None => (*segment, None),
    };
    if key.is_empty() {
        return false;
    }
    let Some(member) = object_field(value, key) else {
        return false;
    };
    match selector {
        None => path_exists_at(member, tail),
        Some("") => match member {
            Json::Arr(items) if !items.is_empty() => items.iter().all(|item| path_exists_at(item, tail)),
            _ => false,
        },
        Some(role) => match member {
            Json::Arr(items) => items.iter().any(|item| {
                matches!(object_field(item, "role"), Some(Json::Str(found)) if found == role)
                    && path_exists_at(item, tail)
            }),
            _ => false,
        },
    }
}

fn object_field<'a>(value: &'a Json, key: &str) -> Option<&'a Json> {
    match value {
        Json::Obj(fields) => fields.iter().find(|(name, _)| name == key).map(|(_, value)| value),
        _ => None,
    }
}

fn write_report(root: &Path, report_path: &Path, report: &RunReport) -> Result<(), RunError> {
    let path = if report_path.is_absolute() { report_path.to_path_buf() } else { root.join(report_path) };
    let text = serde_json::to_vec_pretty(report).map_err(RunError::Serialize)?;
    // Audit reports are retained evidence; never replace an existing report silently.
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|source| RunError::ReportWrite { path: path.clone(), source })?;
    file.write_all(&text)
        .and_then(|()| file.write_all(b"\n"))
        .map_err(|source| RunError::ReportWrite { path: path.clone(), source })?;
    file.sync_all().map_err(|source| RunError::ReportWrite { path, source })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn census() -> Vec<CensusField> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../verification/extraction/release.json");
        let register = crate::registers::load_extraction(&path).expect("release extraction register");
        register
            .entries
            .into_iter()
            .map(|entry| CensusField {
                production: entry.production,
                spec: entry.spec,
                status: match entry.status {
                    crate::registers::ExtractionStatus::Modeled => CensusStatus::Modeled,
                    crate::registers::ExtractionStatus::ParsedUnmodeled => CensusStatus::ParsedUnmodeled,
                    crate::registers::ExtractionStatus::Unsupported => CensusStatus::Unsupported,
                    crate::registers::ExtractionStatus::Omitted => CensusStatus::Omitted,
                },
                reason: entry.reason,
            })
            .collect()
    }

    #[test]
    fn live_release_projection_map_matches_the_field_contracts() {
        let census = census();
        let claims = live_claims(&census, crate::ops::release::extraction_projection);
        let result = extraction_audit::check(&census, &claims, None, None);
        assert!(result.findings.is_empty(), "{:?}", result.findings);
        assert_eq!(result.mapped_modeled_rows, RELEASE_FIELDS.len());
    }

    #[test]
    fn run_without_an_artifact_reports_inconclusive_observation_state() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let report = run(
            &root,
            RunOptions { release_reference: None, report_path: None },
        )
        .expect("read live extraction register and map");
        assert_eq!(report.status, Status::Inconclusive);
        assert_eq!(report.census.census_rows, 6_490);
        assert_eq!(report.census.mapped_modeled_rows, 63);
        assert_eq!(report.projection_evidence, ProjectionEvidence::NotObserved);
        assert_eq!(report.reader_evidence, ReaderEvidence::NotCollected);
        let serialized = serde_json::to_value(&report).expect("serialize inconclusive report");
        assert_eq!(serialized["status"], "inconclusive");
        assert_eq!(serialized["projection_evidence"], "not-observed");
        assert_eq!(serialized["reader_evidence"], "not-collected");
    }

    #[test]
    fn missing_live_projection_classification_is_a_failure() {
        let census = census();
        let missing_field = "PayloadEntry.blake3";
        let claims = live_claims(&census, |field| {
            if field == missing_field {
                None
            } else {
                crate::ops::release::extraction_projection(field)
            }
        });
        let result = extraction_audit::check(&census, &claims, None, None);
        assert!(result.findings.iter().any(
            |finding| matches!(finding, extraction_audit::Finding::MissingProjection { field } if field == missing_field)
        ));
    }

    #[test]
    fn false_live_projection_classification_is_a_failure() {
        let census = census();
        let false_field = "EdgeDef.from";
        let claims = live_claims(&census, |field| {
            if field == false_field {
                Some(ExtractionProjection::Exact {
                    path: "packs[world].extra.edge_endpoints_blake3",
                })
            } else {
                crate::ops::release::extraction_projection(field)
            }
        });
        let result = extraction_audit::check(&census, &claims, None, None);
        assert!(result.findings.iter().any(|finding| matches!(
            finding,
            extraction_audit::Finding::FalseProjectionClaim {
                field,
                expected: ProjectionClass::Summary,
                observed: ProjectionClass::Exact,
            } if field == false_field
        )));
    }

    #[test]
    fn output_paths_are_checked_against_driver_json_without_inventing_shapes() {
        let projected = Json::Obj(vec![
            (
                "packs".to_owned(),
                Json::Arr(vec![
                    Json::Obj(vec![
                        ("role".to_owned(), Json::Str("world".to_owned())),
                        ("magic".to_owned(), Json::Str("A2PK".to_owned())),
                    ]),
                    Json::Obj(vec![
                        ("role".to_owned(), Json::Str("story".to_owned())),
                        ("magic".to_owned(), Json::Str("A2ST".to_owned())),
                        ("header_fingerprint".to_owned(), Json::Str("fingerprint".to_owned())),
                    ]),
                ]),
            ),
            (
                "manifest".to_owned(),
                Json::Obj(vec![("entries".to_owned(), Json::Arr(vec![Json::Obj(vec![
                    ("blake3".to_owned(), Json::Str("digest".to_owned())),
                ])]))]),
            ),
        ]);
        let claims = vec![
            (
                "pack-frame.magic+format".to_owned(),
                Some(ProjectionClaim {
                    class: ProjectionClass::Exact,
                    path: Some("packs[].magic,packs[].format"),
                    reason: None,
                }),
            ),
            (
                "StoryPack.world_fingerprint".to_owned(),
                Some(ProjectionClaim {
                    class: ProjectionClass::Exact,
                    path: Some("packs[story].header_fingerprint"),
                    reason: None,
                }),
            ),
            (
                "PayloadEntry.blake3".to_owned(),
                Some(ProjectionClaim {
                    class: ProjectionClass::Exact,
                    path: Some("manifest.entries[].blake3"),
                    reason: None,
                }),
            ),
        ];
        let observed = observed_projection_paths(&projected, &claims);
        assert_eq!(observed.len(), 3);
        assert!(observed.iter().all(|observation| observation.shape.is_none()));
        assert!(observed.iter().any(|observation| observation.path == "packs[].magic"));
        assert!(observed.iter().any(|observation| observation.path == "packs[story].header_fingerprint"));
        assert!(observed.iter().any(|observation| observation.path == "manifest.entries[].blake3"));
        assert!(!observed.iter().any(|observation| observation.path == "packs[].format"));
    }

}
