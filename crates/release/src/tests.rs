use super::*;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

struct Fixture(std::path::PathBuf);
impl Fixture {
    fn new() -> Self {
        let number = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("a2-release-{}-{number}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) { std::fs::remove_dir_all(&self.0).expect("remove release test directory"); }
}

fn manifest() -> ReleaseManifest {
    let entries = PayloadRole::ALL.into_iter().map(|role| PayloadEntry {
        role, path: role.filename().into(), length_decimal: "0".into(), blake3: Digest::of(b""), format_version: role.format_version(),
    }).collect();
    ReleaseManifest::new(ReleaseCore { engine_requirement: EngineDescriptor::current(), origin: ReleaseOrigin { class: OriginClass::Authored, recipe_digest: Digest::of(b"recipe") }, entries }).unwrap()
}

#[test]
fn duplicate_keys_are_rejected_at_every_depth_and_after_unescaping() {
    for json in [r#"{"release_format":1,"release_format":1}"#, r#"{"core":{"entries":[],"entries":[]}}"#, r#"{"core":{"role":1,"r\u006fle":2}}"#] {
        assert!(matches!(strict_json::<ReleaseManifest>(json.as_bytes(), "release.json"), Err(ReleaseError::DuplicateField { .. })));
    }
}

#[test]
fn manifest_schema_rejects_unknown_fields_and_trailing_json() {
    let mut value = serde_json::to_value(manifest()).unwrap();
    value["core"]["engine_requirement"]["surprise"] = true.into();
    assert!(matches!(strict_json::<ReleaseManifest>(&serde_json::to_vec(&value).unwrap(), "release.json"), Err(ReleaseError::InvalidJson { .. })));
    let mut bytes = serde_json::to_vec(&manifest()).unwrap(); bytes.extend_from_slice(b" {}");
    assert!(strict_json::<ReleaseManifest>(&bytes, "release.json").is_err());
    let mut value = serde_json::to_value(manifest()).unwrap(); value["core"]["origin"]["class"] = "imported-legacy".into();
    assert!(strict_json::<ReleaseManifest>(&serde_json::to_vec(&value).unwrap(), "release.json").is_err());
    let mut unsupported = manifest(); unsupported.release_format = u32::MAX;
    assert!(matches!(unsupported.validate(), Err(ReleaseError::UnsupportedReleaseFormat { observed: u32::MAX })));
    let mut changed = manifest(); changed.release_id = Digest::of(b"changed release identity");
    assert!(matches!(changed.validate(), Err(ReleaseError::ReleaseIdentityMismatch { .. })));
}

#[test]
fn canonical_core_identity_ignores_json_property_insertion_order() {
    let original = manifest();
    let value = serde_json::to_value(&original).unwrap();
    let decoded: ReleaseManifest = strict_json(&serde_json::to_vec(&value).unwrap(), "release.json").unwrap();
    assert_eq!(decoded.core.identity().unwrap(), original.release_id);
    assert_eq!(decoded, original);
}

#[test]
fn canonical_json_has_fixed_bytes_and_utf16_property_order() {
    let value = serde_json::json!({"z": [1, true, null], "a": "雪\n\"\\", "\u{e000}": "last", "😀": "first"});
    let expected = "{\"a\":\"雪\\n\\\"\\\\\",\"z\":[1,true,null],\"😀\":\"first\",\"\u{e000}\":\"last\"}";
    assert_eq!(canonical_json(&value).unwrap(), expected.as_bytes());
    assert!(canonical_json(&serde_json::json!({"number": 9_007_199_254_740_992u64})).is_err());
}

#[test]
fn closed_roster_rejects_unsafe_paths_duplicate_roles_and_noncanonical_lengths() {
    for path in ["../content.pack", "/content.pack", "nested/content.pack", "./content.pack", "content.pack/"] {
        let mut manifest = manifest(); manifest.core.entries[2].path = path.into();
        assert!(matches!(manifest.core.validate(), Err(ReleaseError::UnsafePath { .. })));
    }
    let mut repeated = manifest(); repeated.core.entries[3].role = PayloadRole::World;
    assert!(matches!(repeated.core.validate(), Err(ReleaseError::DuplicateRole { .. })));
    for length in ["", "01", "+1", "-1", "18446744073709551616"] {
        let mut invalid = manifest(); invalid.core.entries[0].length_decimal = length.into();
        assert!(invalid.core.validate().is_err(), "{length}");
    }
}

#[test]
fn payload_read_rejects_length_and_digest_mismatch() {
    let fixture = Fixture::new();
    let mut entry = manifest().core.entries[2].clone();
    std::fs::write(fixture.0.join(entry.role.filename()), b"bad").unwrap();
    assert!(matches!(read_payload(&fixture.0, &entry), Err(ReleaseError::LengthMismatch { .. })));
    entry.length_decimal = "3".into();
    assert!(matches!(read_payload(&fixture.0, &entry), Err(ReleaseError::DigestMismatch { .. })));
}

#[test]
fn payload_roster_rejects_missing_extra_and_directory_entries() {
    let fixture = Fixture::new();
    assert!(matches!(check_roster(&fixture.0), Err(ReleaseError::MissingPayload { .. })));
    for name in std::iter::once("release.json").chain(PayloadRole::ALL.into_iter().map(PayloadRole::filename)) {
        std::fs::write(fixture.0.join(name), b"").unwrap();
    }
    check_roster(&fixture.0).unwrap();
    std::fs::write(fixture.0.join("extra.pack"), b"").unwrap();
    assert!(matches!(check_roster(&fixture.0), Err(ReleaseError::UnexpectedPayload { .. })));
    std::fs::remove_file(fixture.0.join("extra.pack")).unwrap();
    std::fs::remove_file(fixture.0.join("content.pack")).unwrap();
    std::fs::create_dir(fixture.0.join("content.pack")).unwrap();
    assert!(matches!(check_roster(&fixture.0), Err(ReleaseError::UnsafePath { .. })));
}

#[cfg(unix)]
#[test]
fn symlinked_payloads_are_rejected() {
    let fixture = Fixture::new();
    std::fs::write(fixture.0.join("target"), b"").unwrap();
    std::os::unix::fs::symlink("target", fixture.0.join("content.pack")).unwrap();
    let entry = manifest().core.entries[2].clone();
    assert!(matches!(read_payload(&fixture.0, &entry), Err(ReleaseError::UnsafePath { .. })));
}

#[test]
fn engine_contract_requires_source_features_and_time_to_match() {
    let expected = EngineDescriptor::current();
    expected.check(&expected).unwrap();
    let mut changed = expected.clone(); changed.semantics_source_id = Digest::of(b"different causal bytes");
    assert!(matches!(expected.check(&changed), Err(ReleaseError::EngineMismatch { .. })));
    let mut changed = expected.clone(); changed.required_causal_features.push("different-policy".into());
    assert!(matches!(expected.check(&changed), Err(ReleaseError::EngineMismatch { .. })));
    let mut changed = expected.clone(); changed.supported_time_contract = "other-clock".into();
    assert!(matches!(expected.check(&changed), Err(ReleaseError::EngineMismatch { .. })));
}

#[test]
fn declared_payload_and_aggregate_byte_budgets_are_enforced() {
    let mut oversized = manifest(); oversized.core.entries[2].length_decimal = (MAX_PACK_BYTES+1).to_string();
    assert!(matches!(oversized.core.validate(), Err(ReleaseError::InputLimitExceeded { role: Some(PayloadRole::World), .. })));
    let mut oversized = manifest();
    for entry in &mut oversized.core.entries { entry.length_decimal = payload_limit(entry.role).to_string(); }
    assert!(matches!(oversized.core.validate(), Err(ReleaseError::InputLimitExceeded { role: None, .. })));
}

#[test]
fn retained_payload_buffer_is_independent_of_later_file_replacement() {
    let fixture = Fixture::new();
    let original = a2_content::Content::empty("original");
    let bytes = original.to_bytes(); let role = PayloadRole::World;
    let entry = PayloadEntry { role, path: role.filename().into(), length_decimal: bytes.len().to_string(), blake3: Digest::of(&bytes), format_version: role.format_version() };
    std::fs::write(fixture.0.join(role.filename()), &bytes).unwrap();
    let retained = read_payload(&fixture.0, &entry).unwrap();
    let mut replacement = original; replacement.meta.name = "replacement".into();
    std::fs::write(fixture.0.join(role.filename()), replacement.to_bytes()).unwrap();
    assert_eq!(Digest::of(&retained), entry.blake3);
    assert_eq!(a2_content::Content::from_bytes(&retained).unwrap().meta.name, "original");
}

fn development_recipe(variant: DevelopmentVariant) -> BuildInputs {
    BuildInputs { format: BUILD_INPUTS_FORMAT, sources: Vec::new(), overlays: Vec::new(), calibration_digest: Digest::of(b"calibration"), players: None, floors: None, development_variant: Some(variant), producer: current_producer() }
}

#[test]
fn development_metadata_is_closed_and_preserves_canonical_values_and_order() {
    let number = NumericOverride { canonical_selector: "boss[\"Illfang the Kobold Lord\"].hp.arg[0]".into(), value_decimal: i64::MIN.to_string() };
    let recipe = development_recipe(DevelopmentVariant { format: DEVELOPMENT_VARIANT_FORMAT, baseline_world_overlays: Vec::new(), numeric_override: Some(number), disabled_subsystems: vec![Subsystem::Cast, Subsystem::Eating] });
    let bytes = canonical_json(&recipe).unwrap();
    let decoded: BuildInputs = decode_json(&bytes, "build-inputs.json").unwrap();
    decoded.validate().unwrap(); assert_eq!(decoded, recipe);
    let mut reversed = recipe.clone(); reversed.development_variant.as_mut().unwrap().disabled_subsystems.reverse();
    assert_ne!(recipe.identity().unwrap(), reversed.identity().unwrap());
    let mut value = serde_json::to_value(&recipe).unwrap(); value["development_variant"]["numeric_override"]["callback"] = true.into();
    assert!(decode_json::<BuildInputs>(&serde_json::to_vec(&value).unwrap(), "build-inputs.json").is_err());
    value["development_variant"]["numeric_override"].as_object_mut().unwrap().remove("callback");
    value["development_variant"]["disabled_subsystems"][0] = "unknown-runtime-hook".into();
    assert!(decode_json::<BuildInputs>(&serde_json::to_vec(&value).unwrap(), "build-inputs.json").is_err());
}

#[test]
fn malformed_development_records_are_rejected_without_applying_them() {
    let valid = DevelopmentVariant { format: DEVELOPMENT_VARIANT_FORMAT, baseline_world_overlays: Vec::new(), numeric_override: Some(NumericOverride { canonical_selector: "population.wallet.arg[0]".into(), value_decimal: "0".into() }), disabled_subsystems: Vec::new() };
    for decimal in ["+1", "-0", "01", "-01", "9223372036854775808", "-9223372036854775809"] {
        let mut variant = valid.clone(); variant.numeric_override.as_mut().unwrap().value_decimal = decimal.into();
        assert!(development_recipe(variant).validate().is_err(), "{decimal}");
    }
    for selector in ["", "wallet", "population.wallet.arg[01]", "population.wallet.arg[-1]", "population.wallet.prop[]", "population\n.wallet.arg[0]"] {
        let mut variant = valid.clone(); variant.numeric_override.as_mut().unwrap().canonical_selector = selector.into();
        assert!(development_recipe(variant).validate().is_err(), "{selector}");
    }
    let mut repeated = valid.clone(); repeated.disabled_subsystems = vec![Subsystem::Eating, Subsystem::Eating];
    assert!(development_recipe(repeated).validate().is_err());
    let mut unknown = valid; unknown.format = DEVELOPMENT_VARIANT_FORMAT+1;
    assert!(matches!(development_recipe(unknown).validate(), Err(ReleaseError::UnsupportedDevelopmentVariantFormat { .. })));
}

#[test]
fn baseline_overlay_recipe_is_ordered_metadata_with_safe_logical_sources() {
    let first = SourceGroup { name: "baseline/0/first.kdl".into(), sources: vec![SourceInput { path: "baseline/0/first.kdl".into(), blake3: Digest::of(b"first") }] };
    let second = SourceGroup { name: "baseline/1/second.kdl".into(), sources: vec![SourceInput { path: "baseline/1/second.kdl".into(), blake3: Digest::of(b"second") }] };
    let recipe = development_recipe(DevelopmentVariant { format: DEVELOPMENT_VARIANT_FORMAT, baseline_world_overlays: vec![first, second], numeric_override: None, disabled_subsystems: Vec::new() });
    let mut reversed = recipe.clone(); reversed.development_variant.as_mut().unwrap().baseline_world_overlays.reverse();
    assert_ne!(recipe.identity().unwrap(), reversed.identity().unwrap());
    let mut unsafe_recipe = recipe; unsafe_recipe.development_variant.as_mut().unwrap().baseline_world_overlays[0].sources[0].path = "../outside.kdl".into();
    assert!(matches!(unsafe_recipe.validate(), Err(ReleaseError::UnsafePath { .. })));
}
