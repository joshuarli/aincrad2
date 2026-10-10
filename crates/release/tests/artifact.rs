//! Full loader checks use an explicitly supplied complete producer artifact.
use a2_release::*;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("a2-release-artifact-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir(&path).unwrap(); Self(path)
    }
    fn copy(&self, release: &InspectedRelease) -> PathBuf {
        let path = self.0.join("release.a2"); release.write_to(&path).unwrap(); path
    }
}
impl Drop for Scratch { fn drop(&mut self) { std::fs::remove_dir_all(&self.0).expect("remove artifact fixture scratch"); } }
fn fixture() -> InspectedRelease {
    let path = std::env::var_os("A2_RELEASE_FIXTURE").expect("set A2_RELEASE_FIXTURE to a complete producer artifact");
    inspect(Path::new(&path)).expect("complete fixture passes runtime validation")
}
fn rewrite_payload(root: &Path, role: PayloadRole, bytes: &[u8]) {
    std::fs::write(root.join(role.filename()), bytes).unwrap();
    let mut manifest: ReleaseManifest = decode_json(&std::fs::read(root.join("release.json")).unwrap(), "release.json").unwrap();
    let entry = manifest.core.entries.iter_mut().find(|entry| entry.role==role).unwrap();
    entry.length_decimal = bytes.len().to_string(); entry.blake3 = Digest::of(bytes);
    manifest.release_id = manifest.core.identity().unwrap();
    std::fs::write(root.join("release.json"), canonical_json(&manifest).unwrap()).unwrap();
}

#[test]
#[ignore = "requires A2_RELEASE_FIXTURE from the complete six-pack producer"]
fn complete_release_load_relocation_and_retained_bytes_are_stable() {
    let inspected = fixture(); let host = inspected.manifest().core.engine_requirement.clone();
    let scratch = Scratch::new(); let copied = scratch.copy(&inspected);
    let loaded = load(&copied, &host).unwrap();
    assert_eq!(loaded.id(), inspected.id());
    assert_eq!(loaded.manifest_digest(), inspected.manifest_digest());
    for role in PayloadRole::ALL { assert_eq!(loaded.payload_bytes(role), inspected.payload_bytes(role)); }
    let usage = loaded.decode_usage();
    println!("release {} decode container_items={} string_bytes={}", loaded.id(), usage.container_items, usage.string_bytes);
    assert!(usage.container_items>0 && usage.string_bytes>0);
    std::fs::write(copied.join("content.pack"), b"changed after inspection").unwrap();
    let archived = scratch.0.join("archived.a2"); loaded.write_to(&archived).unwrap();
    assert_eq!(inspect(&archived).unwrap().id(), loaded.id());
    assert_eq!(std::fs::read(archived.join("content.pack")).unwrap(), inspected.payload_bytes(PayloadRole::World));
    assert!(loaded.write_to(&archived).is_err());
}

#[test]
#[ignore = "requires A2_RELEASE_FIXTURE from the complete six-pack producer"]
fn every_payload_missing_truncated_and_tampered_is_refused() {
    let inspected = fixture();
    for role in PayloadRole::ALL {
        let scratch = Scratch::new(); let root = scratch.copy(&inspected); let path = root.join(role.filename());
        std::fs::remove_file(&path).unwrap();
        assert!(matches!(inspect(&root), Err(ReleaseError::MissingPayload { role: rejected }) if rejected==role), "{role:?}");
        let bytes = inspected.payload_bytes(role);
        std::fs::write(&path, &bytes[..bytes.len()/2]).unwrap();
        assert!(matches!(inspect(&root), Err(ReleaseError::LengthMismatch { role: rejected, .. }) if rejected==role), "{role:?}");
        let mut changed = bytes.to_vec(); changed[0] ^= 1; std::fs::write(&path, &changed).unwrap();
        assert!(matches!(inspect(&root), Err(ReleaseError::DigestMismatch { role: rejected, .. }) if rejected==role), "{role:?}");
    }
}

#[test]
#[ignore = "requires A2_RELEASE_FIXTURE from the complete six-pack producer"]
fn self_consistent_trailing_and_unsupported_pack_bytes_are_refused_for_all_six_roles() {
    let inspected = fixture();
    for role in PayloadRole::ALL.into_iter().skip(2) {
        let scratch = Scratch::new(); let root = scratch.copy(&inspected);
        let mut bytes = inspected.payload_bytes(role).to_vec(); bytes.push(0); rewrite_payload(&root, role, &bytes);
        assert!(matches!(inspect(&root), Err(ReleaseError::TrailingPackData { role: rejected, remaining: 1 }) if rejected==role), "{role:?}");
        let mut bytes = inspected.payload_bytes(role).to_vec(); bytes[4..8].copy_from_slice(&u32::MAX.to_le_bytes()); rewrite_payload(&root, role, &bytes);
        assert!(matches!(inspect(&root), Err(ReleaseError::UnsupportedPackFormat { role: rejected, .. }) if rejected==role), "{role:?}");
    }
}

#[test]
#[ignore = "requires A2_RELEASE_FIXTURE from the complete six-pack producer"]
fn self_consistent_invalid_world_and_battle_indices_fail_before_linkage() {
    let inspected = fixture();
    let scratch = Scratch::new(); let root = scratch.copy(&inspected);
    let mut content = (**inspected.packs().content()).clone(); content.population.start = a2_base::ids::LocationId(u16::MAX);
    rewrite_payload(&root, PayloadRole::World, &content.to_bytes());
    assert!(matches!(inspect(&root), Err(ReleaseError::InvalidRuntimeContent { role: Some(PayloadRole::World), .. })));
    let scratch = Scratch::new(); let root = scratch.copy(&inspected);
    let mut battle = (**inspected.packs().battle()).clone(); battle.species[0].body = a2_battle::ids::BodyPlanId(u16::MAX);
    rewrite_payload(&root, PayloadRole::Battle, &battle.to_bytes());
    assert!(matches!(inspect(&root), Err(ReleaseError::InvalidRuntimeContent { role: Some(PayloadRole::Battle), .. })));
}

#[test]
#[ignore = "requires A2_RELEASE_FIXTURE from the complete six-pack producer"]
fn metadata_duplicate_and_unknown_fields_are_rejected_with_verified_payload_digests() {
    let inspected = fixture();
    for role in [PayloadRole::BuildInputs, PayloadRole::EffectiveCalibration] {
        let scratch = Scratch::new(); let root = scratch.copy(&inspected);
        let text = std::str::from_utf8(inspected.payload_bytes(role)).unwrap();
        let duplicated = format!("{{\"format\":1,{}", &text[1..]); rewrite_payload(&root, role, duplicated.as_bytes());
        assert!(matches!(inspect(&root), Err(ReleaseError::DuplicateField { .. })), "{role:?}");
        let mut value: serde_json::Value = serde_json::from_str(text).unwrap(); value["unsupported_required"] = true.into();
        rewrite_payload(&root, role, &canonical_json(&value).unwrap());
        assert!(matches!(inspect(&root), Err(ReleaseError::InvalidJson { .. })), "{role:?}");
    }
}

#[test]
#[ignore = "requires A2_RELEASE_FIXTURE from the complete six-pack producer"]
fn readonly_inspection_and_authoritative_engine_checks_are_separate() {
    let inspected = fixture(); let scratch = Scratch::new(); let root = scratch.copy(&inspected);
    let mut other = inspected.manifest().core.engine_requirement.clone(); other.semantics_source_id = Digest::of(b"different host");
    assert!(matches!(load(&root, &other), Err(ReleaseError::EngineMismatch { .. })));
    assert_eq!(inspect(&root).unwrap().id(), inspected.id());
}

#[test]
#[ignore = "requires A2_RELEASE_FIXTURE from the complete six-pack producer"]
fn calibration_description_and_declared_selections_are_validated_without_retuning() {
    let inspected = fixture();
    let scratch = Scratch::new(); let root = scratch.copy(&inspected);
    let mut report = inspected.effective_calibration().clone(); report.calibration_description = " \n".into();
    rewrite_payload(&root, PayloadRole::EffectiveCalibration, &canonical_json(&report).unwrap());
    assert!(matches!(inspect(&root), Err(ReleaseError::InvalidManifest { message }) if message=="calibration description is empty"));
    let mut inputs = inspected.build_inputs().clone(); inputs.players = Some(inspected.effective_calibration().players.checked_add(1).unwrap());
    rewrite_payload(&root, PayloadRole::BuildInputs, &canonical_json(&inputs).unwrap());
    rewrite_payload(&root, PayloadRole::EffectiveCalibration, inspected.payload_bytes(PayloadRole::EffectiveCalibration));
    let mut manifest: ReleaseManifest = decode_json(&std::fs::read(root.join("release.json")).unwrap(), "release.json").unwrap();
    manifest.core.origin.recipe_digest = inputs.identity().unwrap(); manifest.release_id = manifest.core.identity().unwrap();
    std::fs::write(root.join("release.json"), canonical_json(&manifest).unwrap()).unwrap();
    assert!(matches!(inspect(&root), Err(ReleaseError::InvalidManifest { message }) if message=="declared population/floor selection disagrees with its authoritative packs"));
}
