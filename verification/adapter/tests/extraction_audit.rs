#[path = "../src/extraction_audit.rs"]
mod extraction_audit;

use extraction_audit::{
    CensusField, CensusStatus, EnumEvidence, Finding, Identity, ProjectionClaim,
    ProjectionClass, ProjectionObservation, RELEASE_FIELDS, Shape, Unit, VariantSet,
};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct CensusFile {
    entries: Vec<CensusRow>,
}

#[derive(Deserialize)]
struct CensusRow {
    production: String,
    spec: Option<String>,
    status: String,
    reason: String,
}

fn census() -> Vec<CensusField> {
    let source: CensusFile = serde_json::from_str(include_str!("../../extraction/release.json"))
        .expect("release extraction census parses");
    source
        .entries
        .into_iter()
        .map(|row| CensusField {
            production: row.production,
            spec: row.spec,
            status: match row.status.as_str() {
                "modeled" => CensusStatus::Modeled,
                "parsed-unmodeled" => CensusStatus::ParsedUnmodeled,
                "omitted" => CensusStatus::Omitted,
                "unsupported" => CensusStatus::Unsupported,
                unknown => panic!("unknown extraction status {unknown}"),
            },
            reason: row.reason,
        })
        .collect()
}

fn claims() -> Vec<(String, Option<ProjectionClaim>)> {
    RELEASE_FIELDS
        .iter()
        .map(|field| (field.production.to_owned(), Some(field.claim)))
        .collect()
}

fn projection_paths() -> Vec<ProjectionObservation> {
    RELEASE_FIELDS
        .iter()
        .flat_map(|field| {
            if !field.projected_components.is_empty() {
                field.projected_components
                    .iter()
                    .map(|component| ProjectionObservation {
                        path: component.path.to_owned(),
                        shape: Some(component.shape),
                    })
                    .collect::<Vec<_>>()
            } else if let (Some(path), Some(shape)) = (field.claim.path, field.projected_shape) {
                path.split(',')
                    .map(|path| ProjectionObservation { path: path.to_owned(), shape: Some(shape) })
                    .collect()
            } else {
                Vec::new()
            }
        })
        .collect()
}

fn enum_evidence() -> Vec<EnumEvidence> {
    [
        (VariantSet::PayloadRole, vec!["build-inputs", "effective-calibration", "world", "battle", "narration", "story", "codex", "telling"]),
        (VariantSet::OriginClass, vec!["authored"]),
        (VariantSet::Subsystem, vec!["eating", "leisure", "medicine", "shelf", "styles", "cast", "gossip"]),
    ]
    .into_iter()
    .map(|(set, reader_variants)| EnumEvidence {
        set,
        source_variants: extraction_audit::production_enum_variants(set),
        reader_variants: reader_variants.into_iter().map(str::to_owned).collect(),
    })
    .collect()
}

fn report() -> extraction_audit::CheckReport {
    extraction_audit::check(&census(), &claims(), Some(&projection_paths()), Some(&enum_evidence()))
}

fn fixture(name: &str) -> Value {
    let source = match name {
        "missing-projection" => include_str!("fixtures/extraction-audit/missing-projection.json"),
        "wrong-unit" => include_str!("fixtures/extraction-audit/wrong-unit.json"),
        "stale-generation" => include_str!("fixtures/extraction-audit/stale-generation.json"),
        "new-variant" => include_str!("fixtures/extraction-audit/new-variant.json"),
        "wrong-order" => include_str!("fixtures/extraction-audit/wrong-order.json"),
        "wrong-identity" => include_str!("fixtures/extraction-audit/wrong-identity.json"),
        "summary-as-exact" => include_str!("fixtures/extraction-audit/summary-as-exact.json"),
        _ => panic!("unknown extraction-audit fixture {name}"),
    };
    serde_json::from_str(source).expect("fixture parses")
}

#[test]
fn census_and_declared_profile_are_complete() {
    let _: fn(&a2_release::InspectedRelease) = extraction_audit::assert_production_field_types;
    let result = report();
    assert!(result.is_clean(), "{:?}", result.findings);
    assert_eq!(result.census_rows, 6_490);
    assert_eq!(result.modeled_rows, 63);
    assert_eq!(result.mapped_modeled_rows, 63);
    assert_eq!(result.parsed_unmodeled_rows, 6_003);
    assert_eq!(result.omitted_rows, 424);
    assert_eq!(result.safety_rows, 2_748);
    assert_eq!(result.safety_parsed_unmodeled_rows, 2_747);
    assert_eq!(result.safety_omitted_rows, 1);
    assert_eq!(result.examples.len(), 63);

    let unobserved = extraction_audit::check(&census(), &claims(), None, None);
    assert!(!unobserved.findings.iter().any(|finding| matches!(finding, Finding::MissingProjection { .. })));
}

#[test]
fn missing_modeled_projection_is_reported() {
    let fixture = fixture("missing-projection");
    let field = fixture["field"].as_str().expect("fixture field");
    let mut claims = claims();
    let observed = claims.iter_mut().find(|(name, _)| name == field).expect("projection exists");
    observed.1 = None;

    let result = extraction_audit::check(&census(), &claims, Some(&projection_paths()), Some(&enum_evidence()));
    assert!(result.findings.iter().any(|finding| matches!(finding, Finding::MissingProjection { field: found } if found == field)));
}

#[test]
fn duplicated_census_fields_are_reported_even_when_row_counts_match() {
    let mut census = census();
    let duplicated_name = census[0].production.clone();
    census.last_mut().expect("census is nonempty").production = duplicated_name.clone();

    let result = extraction_audit::check(&census, &claims(), Some(&projection_paths()), Some(&enum_evidence()));
    assert!(result.findings.iter().any(|finding| matches!(finding, Finding::DuplicateCensusField { field } if field == &duplicated_name)));
}

#[test]
fn wrong_units_are_not_accepted_as_summary_shapes() {
    let fixture = fixture("wrong-unit");
    let field = fixture["field"].as_str().expect("fixture field");
    let path = fixture["path"].as_str().expect("fixture path");
    let unit = match fixture["unit"].as_str().expect("fixture unit") {
        "characters" => Unit::Characters,
        other => panic!("unknown fixture unit {other}"),
    };
    let mut paths = projection_paths();
    let observation = paths.iter_mut().find(|observation| observation.path == path).expect("projection path exists");
    observation.shape = Some(observation.shape.expect("declared observation shape").with_unit(unit));

    let result = extraction_audit::check(&census(), &claims(), Some(&paths), Some(&enum_evidence()));
    assert!(result.findings.iter().any(|finding| matches!(finding, Finding::MismatchedSummary { field: found, .. } if found == field)));
}

#[test]
fn stale_generations_are_detected_by_shape_comparison() {
    let fixture = fixture("stale-generation");
    let source_generation = fixture["source_generation"].as_u64().expect("source generation");
    let reader_generation = fixture["reader_generation"].as_u64().expect("reader generation");
    let source = Shape::digest(Identity::SourceGeneration).with_generation(source_generation);
    let reader = Shape::digest(Identity::SourceGeneration).with_generation(reader_generation);

    let finding = extraction_audit::compare_shape(
        fixture["field"].as_str().expect("fixture field"),
        "reader",
        source,
        reader,
    );
    assert!(matches!(finding, Some(Finding::ShapeMismatch { .. })));
}

#[test]
fn added_enum_variants_fail_coverage() {
    let fixture = fixture("new-variant");
    let mut evidence = enum_evidence();
    let role = evidence.iter_mut().find(|entry| entry.set == VariantSet::PayloadRole).expect("role evidence");
    let variant = fixture["variant"].as_str().expect("fixture variant").to_owned();
    role.reader_variants.push(variant.clone());

    let result = extraction_audit::check(&census(), &claims(), Some(&projection_paths()), Some(&evidence));
    assert!(result.findings.iter().any(|finding| matches!(finding, Finding::VariantSetMismatch { set: VariantSet::PayloadRole, extra_reader, .. } if extra_reader.contains(&variant))));
}

#[test]
fn payload_role_order_is_preserved() {
    let fixture = fixture("wrong-order");
    let mut evidence = enum_evidence();
    let roles = evidence.iter_mut().find(|entry| entry.set == VariantSet::PayloadRole).expect("role evidence");
    let first = fixture["first"].as_str().expect("first role");
    let second = fixture["second"].as_str().expect("second role");
    let first_at = roles.reader_variants.iter().position(|role| role == first).expect("first role position");
    let second_at = roles.reader_variants.iter().position(|role| role == second).expect("second role position");
    roles.reader_variants.swap(first_at, second_at);

    let result = extraction_audit::check(&census(), &claims(), Some(&projection_paths()), Some(&evidence));
    assert!(result.findings.iter().any(|finding| matches!(finding, Finding::VariantOrderMismatch { set: VariantSet::PayloadRole, side: "reader", .. })));
    assert!(!result.findings.iter().any(|finding| matches!(finding, Finding::VariantSetMismatch { set: VariantSet::PayloadRole, .. })));
}

#[test]
fn digest_identity_is_part_of_shape_matching() {
    let fixture = fixture("wrong-identity");
    let identity = |value: &str| match value {
        "WorldPack" => Identity::WorldPack,
        "BattlePack" => Identity::BattlePack,
        other => panic!("unknown fixture identity {other}"),
    };
    let source = Shape::digest(identity(fixture["source_identity"].as_str().expect("source identity")));
    let reader = Shape::digest(identity(fixture["reader_identity"].as_str().expect("reader identity")));

    let finding = extraction_audit::compare_shape(
        fixture["field"].as_str().expect("fixture field"),
        "reader",
        source,
        reader,
    );
    assert!(matches!(finding, Some(Finding::ShapeMismatch { .. })));
}

#[test]
fn summary_cannot_be_relabelled_exact() {
    let fixture = fixture("summary-as-exact");
    let field = fixture["field"].as_str().expect("fixture field");
    let mut claims = claims();
    let observed = claims.iter_mut().find(|(name, _)| name == field).expect("projection exists");
    let mut claim = observed.1.expect("claim exists");
    claim.class = ProjectionClass::Exact;
    observed.1 = Some(claim);

    let result = extraction_audit::check(&census(), &claims, Some(&projection_paths()), Some(&enum_evidence()));
    assert!(result.findings.iter().any(|finding| matches!(finding, Finding::FalseProjectionClaim { field: found, expected: ProjectionClass::Summary, observed: ProjectionClass::Exact } if found == field)));
}
