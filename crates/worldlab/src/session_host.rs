//! Offline virtual host and independent complete-session replay archives.
use super::*;
use a2_release::{Digest,EngineDescriptor,LoadedRelease};
use a2_runtime::{GameSession,InputOutcome,NormalizedInput,SimInstant};

#[derive(Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {format:u32,#[serde(with="super::json_seed")] seed:u64,horizon:SimInstant,work_budget:u32,inputs:Vec<NormalizedInput>}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Archive {
    format:u32,session_format:u32,release_id:Digest,engine:EngineDescriptor,runtime_build:Digest,
    scenario_digest:Digest,initial_digest:Digest,final_digest:Digest,committed:SimInstant,
}
fn read_json<T:serde::de::DeserializeOwned>(path:&Path)->Result<T> {Ok(a2_release::decode_json(&fs::read(path)?,&path.display().to_string())?)}
fn scenario_digest(scenario:&Scenario)->Result<Digest> {
    let payload=a2_release::canonical_json(scenario)?;let mut hash=blake3::Hasher::new();
    hash.update(b"aincrad2-virtual-session-scenario-v1\0");hash.update(&u64::try_from(payload.len())?.to_le_bytes());hash.update(&payload);
    Ok(Digest::from(*hash.finalize().as_bytes()))
}
fn validate(scenario:&Scenario)->Result<()> {
    if scenario.format!=1||scenario.work_budget==0 {return Err("session scenario requires format 1 and a positive work budget".into());}
    if scenario.inputs.len()>65_536 {return Err("session scenario exceeds 65536 normalized inputs".into());}
    if scenario.inputs.first().is_some_and(|input|input.order==0)||scenario.inputs.windows(2).any(|pair|pair[0].order>=pair[1].order) {return Err("session scenario normalized orders must be positive and strictly increasing".into());}
    Ok(())
}
fn initial(release:&LoadedRelease,scenario:&Scenario)->Result<GameSession> {
    validate(scenario)?;let packs=release.packs();
    let world=World::new_shared(Arc::clone(packs.content()),Arc::clone(packs.battle()),scenario.seed).told_in(Arc::clone(packs.telling()));
    let mut session=GameSession::new(world);
    for input in &scenario.inputs {session.submit_normalized(input.clone())?;}
    Ok(session)
}
fn advance(session:&mut GameSession,scenario:&Scenario)->Result<Vec<InputOutcome>> {
    let mut outcomes=Vec::new();
    loop {
        let result=session.advance_through(scenario.horizon,scenario.work_budget)?;
        outcomes.extend(result.outcomes);
        if !result.more_due {break;}
        if result.work==0 {return Err("session host observed due work without progress".into());}
    }
    session.world.validate_invariants()?;Ok(outcomes)
}
pub(super) fn run(scenario_path:&Path,release_path:&Path,output:&Path)->Result<()> {
    let scenario:Scenario=read_json(scenario_path)?;validate(&scenario)?;
    let engine=EngineDescriptor::current();let release=a2_release::load(release_path,&engine)?;
    run_release(&scenario,&release,output)?;
    let archive:Archive=read_json(&output.join("session.json"))?;
    println!("Session {} at {}:{} archived at {}",archive.final_digest,archive.committed.minute.0,archive.committed.subminute_millis,output.display());Ok(())
}
fn run_release(scenario:&Scenario,release:&LoadedRelease,output:&Path)->Result<()> {
    let mut session=initial(release,scenario)?;let initial=session.checkpoint();let initial_digest=Digest::from(session.digest());
    if let Some(parent)=output.parent().filter(|parent|!parent.as_os_str().is_empty()) {fs::create_dir_all(parent)?;}fs::create_dir(output)?;
    release.write_to(&output.join("release"))?;
    fs::write(output.join("scenario.json"),serde_json::to_vec_pretty(scenario)?)?;fs::write(output.join("initial.bin"),initial)?;
    let outcomes=advance(&mut session,scenario)?;
    let archive=Archive {format:1,session_format:a2_runtime::SESSION_FORMAT,release_id:release.id(),engine:release.manifest().core.engine_requirement.clone(),runtime_build:Digest::parse(&storage::code_identity()?)?,scenario_digest:scenario_digest(scenario)?,initial_digest,final_digest:Digest::from(session.digest()),committed:session.now()};
    fs::write(output.join("final.bin"),session.checkpoint())?;fs::write(output.join("outcomes.json"),serde_json::to_vec_pretty(&outcomes)?)?;
    fs::write(output.join("session.json"),serde_json::to_vec_pretty(&archive)?)?;
    Ok(())
}
pub(super) fn verify(root:&Path)->Result<()> {
    let archive:Archive=read_json(&root.join("session.json"))?;
    if archive.format!=1||archive.session_format!=a2_runtime::SESSION_FORMAT {return Err("unsupported virtual session archive format".into());}
    let engine=EngineDescriptor::current();archive.engine.check(&engine)?;
    let release=a2_release::load(&root.join("release"),&engine)?;
    if release.id()!=archive.release_id {return Err("session archive release identity mismatch".into());}
    let scenario:Scenario=read_json(&root.join("scenario.json"))?;validate(&scenario)?;
    if scenario_digest(&scenario)?!=archive.scenario_digest {return Err("session archive scenario digest mismatch".into());}
    let mut replay=initial(&release,&scenario)?;
    if Digest::from(replay.digest())!=archive.initial_digest {return Err("session replay differs at the initial state".into());}
    let mut restored=GameSession::restore(release.packs().content(),release.packs().battle(),&fs::read(root.join("initial.bin"))?)?;
    restored.world.set_telling(Arc::clone(release.packs().telling()));
    if Digest::from(restored.digest())!=archive.initial_digest {return Err("restored initial session digest mismatch".into());}
    let recorded:Vec<InputOutcome>=read_json(&root.join("outcomes.json"))?;
    let replayed=advance(&mut replay,&scenario)?;let resumed=advance(&mut restored,&scenario)?;
    if replayed!=recorded||resumed!=recorded||Digest::from(replay.digest())!=archive.final_digest||restored.digest()!=replay.digest()||replay.now()!=archive.committed {return Err("session replay, restored continuation or input outcomes differ".into());}
    let final_state=GameSession::restore(release.packs().content(),release.packs().battle(),&fs::read(root.join("final.bin"))?)?;
    if Digest::from(final_state.digest())!=archive.final_digest||final_state.now()!=archive.committed {return Err("restored final session digest mismatch".into());}
    println!("Verified session {} at {}:{} (release {}, recorded runtime {})",archive.final_digest,archive.committed.minute.0,archive.committed.subminute_millis,archive.release_id,archive.runtime_build);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_protocol::{AuthorityGeneration,SessionInput};
    fn release()->&'static LoadedRelease {
        static RELEASE:std::sync::OnceLock<LoadedRelease>=std::sync::OnceLock::new();
        RELEASE.get_or_init(|| {
            let tree=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
            a2_cardinal::release::compile_release(a2_cardinal::release::BuildOptions {world:tree.clone(),battle:tree.clone(),narration:tree,overlays:Vec::new(),players:Some(3),floors:Some(1),calibration:None},&EngineDescriptor::current()).unwrap()
        })
    }
    fn scenario()->Scenario {
        Scenario {format:1,seed:42,horizon:SimTime(4).into(),work_budget:1,inputs:vec![
            NormalizedInput {at:SimInstant::ZERO,order:1,after:0,input:SessionInput::TakeControl {actor:PlayerId(0),generation:AuthorityGeneration(1)}},
            NormalizedInput {at:SimInstant::ZERO,order:2,after:0,input:SessionInput::TakeControl {actor:PlayerId(1),generation:AuthorityGeneration(1)}},
            NormalizedInput {at:SimTime(1).into(),order:3,after:0,input:SessionInput::Act {actor:PlayerId(0),generation:AuthorityGeneration(1),opportunity:0,turn:a2_protocol::Turn {acts:Vec::new(),action:a2_protocol::Action::Wait {minutes:1}}}},
        ]}
    }
    #[test]
    fn silent_and_delayed_controllers_replay_across_work_budgets_and_relocation() {
        let small=scenario();let mut large=small.clone();large.work_budget=1000;
        let mut a=initial(release(),&small).unwrap();let mut b=initial(release(),&large).unwrap();
        let ao=advance(&mut a,&small).unwrap();let bo=advance(&mut b,&large).unwrap();
        assert_eq!(a.digest(),b.digest());assert_eq!(ao,bo);assert_eq!(a.now(),small.horizon);assert!(ao.iter().any(|outcome|outcome.order==3&&outcome.result.is_err()));
        let root=std::env::temp_dir().join(format!("a2-virtual-host-{}",std::process::id()));let moved=root.with_extension("moved");
        for path in [&root,&moved] {if path.exists() {fs::remove_dir_all(path).unwrap();}}
        run_release(&small,release(),&root).unwrap();fs::rename(&root,&moved).unwrap();verify(&moved).unwrap();
        let mut changed:Scenario=read_json(&moved.join("scenario.json")).unwrap();changed.seed+=1;fs::write(moved.join("scenario.json"),serde_json::to_vec(&changed).unwrap()).unwrap();
        assert!(verify(&moved).unwrap_err().to_string().contains("scenario digest"));fs::remove_dir_all(moved).unwrap();
    }
    #[test]
    fn cli_requires_immutable_input_and_verify_uses_only_the_archive() {
        let args=|values:&[&str]|values.iter().map(OsString::from).collect::<Vec<_>>();
        assert!(matches!(parse(args(&["session","run","scenario.json","--release","artifact","-o","archive"])).unwrap(),Parsed::Command(Cmd::SessionRun {..})));
        assert!(parse(args(&["session","run","scenario.json","-o","archive"])).is_err());
        assert!(parse(args(&["session","run","scenario.json","--content","content","-o","archive"])).is_err());
        assert!(parse(args(&["session","verify","archive","--release","other"])).is_err());
        let example:Scenario=a2_release::decode_json(include_bytes!("../../../experiments/session-delay.json"),"session scenario").unwrap();validate(&example).unwrap();
    }
    #[test]
    fn maximum_seed_roundtrips_through_a_canonical_session_scenario_digest() {
        let mut scenario=scenario();scenario.seed=u64::MAX;
        let digest=scenario_digest(&scenario).unwrap();let bytes=a2_release::canonical_json(&scenario).unwrap();
        let decoded:Scenario=a2_release::decode_json(&bytes,"maximum session seed").unwrap();assert_eq!(decoded.seed,u64::MAX);assert_eq!(scenario_digest(&decoded).unwrap(),digest);
        let json:serde_json::Value=serde_json::from_slice(&bytes).unwrap();assert_eq!(json["seed"],u64::MAX.to_string());
    }
}
