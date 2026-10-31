use super::*;
use a2_base::calibration::CALIBRATION;

fn sources(root: &Path) -> BuildOptions {
    let dir=root.join("content");
    copy_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),&dir,"fixture",&mut Vec::new()).unwrap();
    BuildOptions {world:dir.clone(),battle:dir.clone(),narration:dir,overlays:Vec::new(),players:Some(6),floors:Some(1),calibration:None}
}

#[test]
fn a_floor_request_builds_floors_the_manifest_leaves_unbuilt() {
    let root=Stage::new(&std::env::temp_dir(),"release-floor-request").unwrap();
    let mut options=sources(&root.path);
    options.floors=Some(12);
    let release=compile_release(options,&EngineDescriptor::current()).unwrap();
    let content=release.packs().content();
    assert_eq!(content.floors.last().map(|floor|floor.number),Some(12));
    assert_eq!(release.build_inputs().floors,Some(12));
    let mut by_default=sources(&root.path);
    by_default.floors=None;
    let release=compile_release(by_default,&EngineDescriptor::current()).unwrap();
    assert_eq!(release.packs().content().floors.len(),10);
}


#[test]
fn relocated_sources_produce_identical_complete_releases() {
    let first=Stage::new(&std::env::temp_dir(),"release-relocation-a").unwrap();
    let second=Stage::new(&std::env::temp_dir(),"release-relocation-b").unwrap();
    let engine=EngineDescriptor::current();
    // The two compile separate copies of the tree, so they run side by side.
    let (left,right)=std::thread::scope(|scope| {
        let left=scope.spawn(|| compile_release(sources(&first.path),&engine));
        let right=compile_release(sources(&second.path),&engine);
        (left.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)).unwrap(),right.unwrap())
    });
    assert_eq!(left.manifest(),right.manifest());
    assert_eq!(left.build_inputs(),right.build_inputs());
    left.write_to(&first.path.join("artifact")).unwrap();
    right.write_to(&second.path.join("artifact")).unwrap();
    for entry in &left.manifest().core.entries {
        assert_eq!(fs::read(first.path.join("artifact").join(&entry.path)).unwrap(),fs::read(second.path.join("artifact").join(&entry.path)).unwrap(),"{}",entry.path);
    }
}

#[test]
fn overlay_order_is_preserved_in_effective_values_and_recipe() {
    let root=Stage::new(&std::env::temp_dir(),"release-overlay-order").unwrap();
    let mut options=sources(&root.path);
    let first=root.path.join("first.patch");
    let second=root.path.join("second.patch");
    fs::write(&first,"patch monster \"Dire Wolf\" { level 20; }\n").unwrap();
    fs::write(&second,"patch monster \"Dire Wolf\" { level 21; }\n").unwrap();
    options.overlays=vec![first.clone(),second.clone()];
    let engine=EngineDescriptor::current();
    let mut reversed=options.clone();
    reversed.overlays.reverse();
    // The same sources under the overlays in either order, compiled side by side.
    let (left,right)=std::thread::scope(|scope| {
        let left=scope.spawn(|| compile_release(options.clone(),&engine));
        let right=compile_release(reversed,&engine);
        (left.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)).unwrap(),right.unwrap())
    });
    assert_ne!(left.manifest().release_id,right.manifest().release_id);
    let level=|release:&LoadedRelease| release.packs().content().monsters.iter().find(|monster|monster.name=="Dire Wolf").unwrap().level;
    assert_eq!((level(&left),level(&right)),(21,20));
    assert!(left.build_inputs().overlays[0].name.ends_with("first.patch"));
    assert!(right.build_inputs().overlays[0].name.ends_with("second.patch"));
}

#[test]
fn failed_late_facet_leaves_source_locks_and_destination_untouched() {
    let root=Stage::new(&std::env::temp_dir(),"release-failure").unwrap();
    let options=sources(&root.path);
    let locks=["ids.lock","battle.ids.lock","text.ids.lock"];
    for lock in locks { fs::write(options.world.join(lock),format!("retained {lock}")).unwrap(); }
    fs::write(options.world.join("rules/telling/zz-invalid.kdl"),"pack \"telling\"\nunknown \"rejected\"\n").unwrap();
    let destination=root.path.join("artifact");
    let error=build_release(options.clone(),&EngineDescriptor::current(),&destination).err().expect("invalid telling facet must fail");
    assert!(error.to_string().contains("unknown telling declaration"));
    assert!(!destination.exists());
    assert!(!root.path.join(".a2-release-artifact.publish-lock").exists());
    for lock in locks { assert_eq!(fs::read_to_string(options.world.join(lock)).unwrap(),format!("retained {lock}")); }
    assert!(fs::read_dir(&root.path).unwrap().all(|entry|!entry.unwrap().file_name().to_string_lossy().contains("publish-stage")));
}

#[test]
fn existing_destination_is_rejected_without_changing_it() {
    let root=Stage::new(&std::env::temp_dir(),"release-existing").unwrap();
    let options=sources(&root.path);
    let destination=root.path.join("artifact");
    fs::create_dir(&destination).unwrap();
    fs::write(destination.join("sentinel"),"existing bytes").unwrap();
    let error=build_release(options,&EngineDescriptor::current(),&destination).err().expect("expected release rejection");
    assert!(error.to_string().contains("already exists"));
    assert_eq!(fs::read_to_string(destination.join("sentinel")).unwrap(),"existing bytes");
    assert_eq!(fs::read_dir(&destination).unwrap().count(),1);
}

#[test]
fn unsupported_overlay_facets_fail_explicitly_without_source_writes() {
    let root=Stage::new(&std::env::temp_dir(),"release-unsupported-overlay").unwrap();
    let mut options=sources(&root.path);
    let overlay=root.path.join("unsupported.patch");
    options.overlays.push(overlay.clone());
    for text in ["pack \"battle\"\npatch species \"Frenzy Boar\" { level 20; }\n", "pack \"text\"\n"] {
        fs::write(&overlay,text).unwrap();
        let error=compile_release(options.clone(),&EngineDescriptor::current()).err().expect("expected release rejection");
        assert!(error.to_string().contains("battle and text overlays are unsupported"));
    }
}

#[test]
fn population_selection_preserves_authored_cast_truncation() {
    let root=Stage::new(&std::env::temp_dir(),"release-small-population").unwrap();
    let mut options=sources(&root.path);
    options.players=Some(1);
    let release=compile_release(options,&EngineDescriptor::current()).unwrap();
    assert_eq!(release.packs().content().population.count,1);
    assert_eq!(release.packs().content().cast_present().count(),1);
    assert_eq!(release.effective_calibration().players,1);
}

#[test]
fn concurrent_producers_publish_once_and_never_overwrite_a_release() {
    for different in [false,true] {
        let root=Stage::new(&std::env::temp_dir(),"release-concurrent").unwrap();
        let first=sources(&root.path);
        let mut second=first.clone();
        if different { second.players=Some(7); }
        let destination=root.path.join("artifact");
        let engine=EngineDescriptor::current();
        let barrier=std::sync::Barrier::new(2);
        let results=std::thread::scope(|scope| {
            let left=scope.spawn(|| {barrier.wait();build_release(first,&engine,&destination)});
            let right=scope.spawn(|| {barrier.wait();build_release(second,&engine,&destination)});
            [left.join().unwrap(),right.join().unwrap()]
        });
        assert_eq!(results.iter().filter(|result|result.is_ok()).count(),1);
        let winner=results.iter().find_map(|result|result.as_ref().ok()).unwrap();
        let loaded=a2_release::load(&destination,&engine).unwrap();
        assert_eq!(loaded.manifest(),winner.manifest());
        let rejected=results.iter().find_map(|result|result.as_ref().err()).unwrap().to_string();
        assert!(rejected.contains("ReleasePublishBusy")||rejected.contains("already exists"),"{rejected}");
        assert!(!root.path.join(".a2-release-artifact.publish-lock").exists());
    }
}

#[test]
fn publication_lock_is_a_named_immediate_failure() {
    let root=Stage::new(&std::env::temp_dir(),"release-busy").unwrap();
    let destination=root.path.join("artifact");
    let _lock=PublishLock::acquire(&root.path,&destination).unwrap();
    let options=BuildOptions {world:root.path.join("absent"),battle:root.path.join("absent"),narration:root.path.join("absent"),overlays:Vec::new(),players:None,floors:None,calibration:None};
    let error=build_release(options,&EngineDescriptor::current(),&destination).err().expect("expected release rejection");
    assert!(error.to_string().contains("ReleasePublishBusy"));
    assert!(!destination.exists());
}

#[cfg(unix)]
#[test]
fn existing_dangling_destination_symlink_is_rejected() {
    let root=Stage::new(&std::env::temp_dir(),"release-existing-link").unwrap();
    let destination=root.path.join("artifact");
    std::os::unix::fs::symlink(root.path.join("absent"),&destination).unwrap();
    let options=BuildOptions {world:root.path.join("absent"),battle:root.path.join("absent"),narration:root.path.join("absent"),overlays:Vec::new(),players:None,floors:None,calibration:None};
    let error=build_release(options,&EngineDescriptor::current(),&destination).err().expect("expected release rejection");
    assert!(error.to_string().contains("already exists"));
    assert!(fs::symlink_metadata(&destination).unwrap().file_type().is_symlink());
}

#[test]
fn ordinary_releases_describe_selected_calibration_and_have_no_lab_transform() {
    let root=Stage::new(&std::env::temp_dir(),"release-described-calibration").unwrap();
    let options=sources(&root.path);
    let release=compile_release(options.clone(),&EngineDescriptor::current()).unwrap();
    let report=release.effective_calibration();
    let description=&report.calibration_description;
    for (name,value) in [
        ("raid_notice",CALIBRATION.pacing.raid_notice),
        ("ordinary_vitality",CALIBRATION.combat.ordinary_vitality),
        ("floor_boss_vitality",CALIBRATION.combat.floor_boss_vitality),
        ("starting_money",CALIBRATION.economy.starting_money),
        ("rejected_turn_wait_minutes",u32::from(CALIBRATION.world_physics.rejected_turn_wait_minutes)),
    ] {
        assert!(description.contains(&format!("{name}: {value},")),"report must describe selected {name}");
    }
    assert_eq!(report.calibration_digest,Digest::of(&CALIBRATION.identity_bytes()));
    assert_eq!(report.world_fingerprint,Digest::from(release.packs().content().fingerprint()));
    assert!(release.build_inputs().development_variant.is_none());
    let described=build_inputs(&options,report).unwrap();
    assert!(described.development_variant.is_none());
    assert_eq!(described,release.build_inputs().clone());
}

#[test]
fn complete_profiles_preserve_baseline_bytes_and_freeze_selected_world_and_battle_controls() {
    let root=Stage::new(&std::env::temp_dir(),"release-profiles").unwrap();
    let mut options=sources(&root.path); let engine=EngineDescriptor::current();
    let baseline=compile_release(options.clone(),&engine).unwrap();
    let encoded=serde_json::to_vec(&a2_base::calibration::profile::CalibrationProfile::baseline()).unwrap();
    let mut profile=crate::calibration::decode(&encoded).unwrap();
    options.calibration=Some(profile.clone());
    let imported=compile_release(options.clone(),&engine).unwrap();
    for role in a2_release::PayloadRole::ALL { assert_eq!(baseline.payload_bytes(role),imported.payload_bytes(role),"{role:?}"); }
    profile.controls.world_physics.prior_friend_trust=-123;
    profile.controls.world_physics.battle_tick_millis=2048;
    profile.controls.battle_physics.flee_fleet_weight+=1;
    options.calibration=Some(profile.clone());
    let selected=compile_release(options,&engine).unwrap();
    assert_eq!(selected.packs().content().world_physics.prior_friend_trust,-123);
    assert_eq!(selected.packs().content().world_physics.battle_tick_millis,2048);
    let decoded=a2_content::Content::from_bytes(selected.payload_bytes(a2_release::PayloadRole::World)).unwrap();
    assert_eq!(decoded.world_physics.battle_tick_millis,2048);
    assert_eq!(selected.effective_calibration().profile,profile);
    assert_ne!(selected.payload_bytes(a2_release::PayloadRole::Battle),baseline.payload_bytes(a2_release::PayloadRole::Battle));
    let diff=a2_release::diff(&baseline.into_inspected(),&selected.into_inspected()).unwrap();
    assert!(diff.calibration.iter().any(|change|change.path=="/controls/world_physics/prior_friend_trust"));
    assert!(diff.effective_values.iter().any(|change|change.path=="world/world_physics/prior_friend_trust"));
    assert!(diff.engine.is_empty()); assert!(diff.definitions.added.is_empty()); assert!(diff.definitions.removed.is_empty());
}
