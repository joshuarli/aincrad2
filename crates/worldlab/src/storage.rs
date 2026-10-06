use std::fs;
use std::path::{Path, PathBuf};

use a2_analysis::floors::{self,Clear};
use a2_base::{SimTime,ids::BossId};
use a2_content::Content;
use a2_sim::World;
use crate::Result;
use serde::{Deserialize, Serialize};

pub const RUN_FORMAT: u32 = 10;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RunMeta {
    pub format: u32,
    pub seed: u64,
    pub content_fingerprint: String,
    pub battle_fingerprint: String,
    pub code: String,
    pub players: u32,
    pub day_cap: u32,
    pub end_reason: String,
    pub final_hash: String,
    pub elapsed_micros: u64,
    /// The floors completed, in the order they fell.
    pub floors: Vec<FloorMeta>,
}

/// A floor's completion as a run's metadata lists it: the minute its boss fell, the day
/// that minute is in, and the hash of the world stored for it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FloorMeta {
    pub floor: u8,
    pub boss: String,
    pub minute: u32,
    pub day: u32,
    pub hash: String,
}

/// The world as it stood at the end of the minute a floor's boss fell.
#[derive(Clone)]
pub struct FloorSnapshot {
    pub floor: u8,
    pub boss: BossId,
    pub time: SimTime,
    pub world: World,
}

pub use a2_sim::state::InputRecord as Input;

#[derive(Clone)]
pub struct SavedRun {
    pub root: PathBuf,
    pub meta: RunMeta,
    pub content: Content,
    pub battle: a2_battle::BattlePack,
    /// The narration fights are told with, compiled against `battle`.
    pub text: a2_battle_text::NarrationPack,
    pub story: a2_story::StoryPack,
    pub story_program: a2_story::Program,
    /// What the story program recognised in the run, as its story log holds it.
    pub recognised: a2_analysis::stories::Recognised,
    pub world: World,
    pub inputs: Vec<Input>,
    /// One for each floor `meta` lists, in the same order.
    pub floors: Vec<FloorSnapshot>,
    /// The decisions whose scoring was kept beside the run; none where it was saved without them.
    pub decisions: Vec<a2_analysis::why::Decision>,
}

pub fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    postcard::to_allocvec(value).map_err(Into::into)
}

pub fn write_binary<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    fs::write(path, encode(value)?).map_err(Into::into)
}

pub fn write_snapshot(path: &Path, world: &World) -> Result<()> {
    fs::write(path, world.snapshot()).map_err(Into::into)
}

pub fn floor_path(root: &Path, floor: u8) -> PathBuf {
    root.join(format!("snapshots/floor-{floor:02}.bin"))
}

/// Stores the world at a floor's completion and returns its entry for the run's metadata.
pub fn write_floor(root: &Path, clear: &Clear, world: &World) -> Result<FloorMeta> {
    write_snapshot(&floor_path(root, clear.floor), world)?;
    Ok(floor_meta(clear, world))
}

pub fn floor_meta(clear: &Clear, world: &World) -> FloorMeta {
    FloorMeta { floor: clear.floor, boss: world.content.bosses[clear.boss.index()].name.clone(), minute: clear.time.0, day: clear.time.day(), hash: a2_sim::world::hex(&world.hash()) }
}

pub fn read_binary<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T> {
    postcard::from_bytes(&fs::read(path)?).map_err(Into::into)
}

/// Each input is length-prefixed so an interrupted or corrupt log fails at its frame.
pub fn write_inputs(path: &Path, inputs: &[Input]) -> Result<()> {
    let mut bytes = Vec::new();
    for input in inputs {
        let frame = encode(input)?;
        let length = u32::try_from(frame.len())?;
        bytes.extend_from_slice(&length.to_le_bytes());
        bytes.extend_from_slice(&frame);
    }
    fs::write(path, bytes).map_err(Into::into)
}

pub fn read_inputs(path: &Path) -> Result<Vec<Input>> {
    let bytes = fs::read(path)?;
    let mut remaining = bytes.as_slice();
    let mut inputs = Vec::new();
    while !remaining.is_empty() {
        let (header, rest) = remaining.split_at_checked(4)
            .ok_or_else(|| format!("truncated input frame header in {}", path.display()))?;
        let length = u32::from_le_bytes(header.try_into().expect("four-byte frame header"));
        let (frame, tail) = rest.split_at_checked(length as usize)
            .ok_or_else(|| format!("truncated input frame body in {}", path.display()))?;
        inputs.push(postcard::from_bytes(frame)?);
        remaining = tail;
    }
    Ok(inputs)
}

pub fn create(root: &Path, content: &Content, battle: &a2_battle::BattlePack, text: &a2_battle_text::NarrationPack, story: &a2_story::StoryPack, world: &World) -> Result<()> {
    story.check_world(&content.fingerprint())?;
    if let Some(parent) = root.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    fs::create_dir(root)?;
    fs::create_dir(root.join("snapshots"))?;
    fs::write(root.join("content.pack"), content.to_bytes())?;
    fs::write(root.join("battle.pack"), battle.to_bytes())?;
    fs::write(root.join("battle-text.pack"), text.to_bytes())?;
    fs::write(root.join("story.pack"), story.to_bytes())?;
    write_snapshot(&root.join("snapshots/d000.bin"), world)?;
    write_inputs(&root.join("inputs.log"), &[])?;
    crate::weekly::Writer::begin(root,world)?.finish(world)
}

pub fn finish(root: &Path, meta: &RunMeta, world: &World, inputs: &[Input]) -> Result<()> {
    crate::weekly::read(root,world)?;
    write_snapshot(&root.join("snapshots/final.bin"), world)?;
    write_inputs(&root.join("inputs.log"), inputs)?;
    fs::write(root.join("meta.json"), serde_json::to_vec_pretty(meta)?)
        .map_err(Into::into)
}

pub fn load(root: &Path) -> Result<SavedRun> {
    let meta: RunMeta = serde_json::from_slice(&fs::read(root.join("meta.json"))?)
        ?;
    if meta.format != RUN_FORMAT {
        return Err(format!("run format {}, expected {}", meta.format, RUN_FORMAT).into());
    }
    let content = Content::from_bytes(&fs::read(root.join("content.pack"))?)
        .map_err(|error| error.to_string())?;
    let battle = a2_battle::BattlePack::from_bytes(&fs::read(root.join("battle.pack"))?)
        .map_err(|error| error.to_string())?;
    let text = a2_battle_text::NarrationPack::from_bytes(&fs::read(root.join("battle-text.pack"))?)
        .map_err(|error| error.to_string())?;
    if text.battle != battle.fingerprint() { return Err("run narration pack was compiled against another battle pack".into()); }
    let story = a2_story::StoryPack::from_bytes(&fs::read(root.join("story.pack"))?)
        .map_err(|error| error.to_string())?;
    story.check_world(&content.fingerprint()).map_err(|error| error.to_string())?;
    let story_program = story.program().map_err(|error| error.to_string())?;
    let world = World::restore(&content, &battle, &fs::read(root.join("snapshots/final.bin"))?)
        .map_err(|error| error.to_string())?;
    if a2_sim::world::hex(&content.fingerprint()) != meta.content_fingerprint
        || world.content_fp != content.fingerprint() {
        return Err("run content fingerprint does not match stored pack".into());
    }
    if a2_sim::world::hex(&battle.fingerprint()) != meta.battle_fingerprint || world.battle_fp != battle.fingerprint() {
        return Err("run battle pack fingerprint does not match stored pack".into());
    }
    if world.players.len() != meta.players as usize || world.seed != meta.seed || a2_sim::world::hex(&world.hash()) != meta.final_hash {
        return Err("stored final snapshot does not match run metadata".into());
    }
    let inputs = read_inputs(&root.join("inputs.log"))?;
    if inputs != world.input_log { return Err("input log differs from final snapshot".into()); }
    crate::weekly::read(root,&world)?;
    let floors = load_floors(root, &meta, &content, &battle, &world)?;
    let story_matches: Vec<a2_story::StoryMatch> = read_binary(&root.join("story-log.bin"))?;
    for matched in &story_matches {
        if usize::from(matched.pattern) >= story.definition.patterns.len() || matched.values.len() != story_program.variables(matched.pattern).len() { return Err("story log names a pattern outside its saved story pack".into()); }
        // An event's id is its place in the chronicle, which the restored world has checked.
        if matched.evidence.iter().chain([&matched.completed]).any(|id| id.index() >= world.chronicle.len()) { return Err("story log references an event outside its saved chronicle".into()); }
    }
    let recognised = a2_analysis::stories::Recognised::from_matches(&story_program, &world, &content, story_matches);
    let decisions = crate::decisions::read(root)?;
    Ok(SavedRun { root: root.to_owned(), meta, content, battle, text, story, story_program, recognised, world, inputs, floors, decisions })
}

/// Each listed floor's stored world, required to be the state the metadata names: of this
/// run, at that minute, with that hash, ending on that floor's clear and holding a prefix
/// of the run's inputs. The final world must list the same completions; the one it may
/// add is a clear in a minute the run was saved inside, which has no settled state yet.
fn load_floors(root: &Path, meta: &RunMeta, content: &Content, battle: &a2_battle::BattlePack, world: &World) -> Result<Vec<FloorSnapshot>> {
    let mut stored = Vec::with_capacity(meta.floors.len());
    for listed in &meta.floors {
        let mismatch = |what: &str| format!("stored snapshot of floor {} {what}", listed.floor);
        let snapshot = World::restore(content, battle, &fs::read(floor_path(root, listed.floor))?)
            .map_err(|error| mismatch(&format!("cannot be restored: {error}")))?;
        if snapshot.content_fp != world.content_fp || snapshot.seed != meta.seed || snapshot.players.len() != meta.players as usize
            || snapshot.time.0 != listed.minute || a2_sim::world::hex(&snapshot.hash()) != listed.hash {
            return Err(mismatch("does not match run metadata").into());
        }
        let Some(clear) = floors::clears(&snapshot, content).last().copied().filter(|clear| clear.floor == listed.floor && clear.time == snapshot.time) else {
            return Err(mismatch("is not the world at that floor's completion").into());
        };
        if !world.input_log.starts_with(&snapshot.input_log) { return Err(mismatch("holds inputs the run does not").into()); }
        stored.push(FloorSnapshot { floor: clear.floor, boss: clear.boss, time: clear.time, world: snapshot });
    }
    let completed = floors::clears(world, content);
    if stored.len() > completed.len() { return Err("run metadata lists a floor the final snapshot has not completed".into()); }
    for (index, clear) in completed.iter().enumerate() {
        match stored.get(index) {
            Some(floor) => if (floor.floor, floor.time) != (clear.floor, clear.time) { return Err(format!("stored snapshot of floor {} is not where the final snapshot completes floor {}", floor.floor, clear.floor).into()); },
            None => if world.time != clear.time || world.ended.is_some() { return Err(format!("run lacks the snapshot of floor {}", clear.floor).into()); },
        }
    }
    Ok(stored)
}

/// The first stored day boundary at or after `time` that lies before the end of the run.
/// `None` means the next recorded state is the run's final one.
pub fn following_snapshot(run: &SavedRun, time: SimTime) -> Result<Option<World>> {
    let mut paths: Vec<PathBuf> = fs::read_dir(run.root.join("snapshots"))?
        .map(|entry| entry.map(|entry| entry.path())).collect::<std::io::Result<_>>()?;
    paths.sort();
    let mut following = None;
    for path in paths {
        if path.extension().is_some_and(|extension| extension == "bin") {
            let snapshot = World::restore(&run.content, &run.battle, &fs::read(&path)?)
                .map_err(|error| error.to_string())?;
            if snapshot.time >= time && snapshot.time < run.world.time && following.as_ref().is_none_or(|old: &World| snapshot.time < old.time) {
                following = Some(snapshot);
            }
        }
    }
    Ok(following)
}

pub fn nearest_snapshot(run: &SavedRun, time: SimTime) -> Result<World> {
    let mut paths: Vec<PathBuf> = fs::read_dir(run.root.join("snapshots"))?
        .map(|entry| entry.map(|entry| entry.path())).collect::<std::io::Result<_>>()?;
    paths.sort();
    let mut nearest = None;
    for path in paths {
        if path.extension().is_some_and(|extension| extension == "bin") {
            let snapshot = World::restore(&run.content, &run.battle, &fs::read(&path)?)
                .map_err(|error| error.to_string())?;
            if snapshot.time <= time && nearest.as_ref().is_none_or(|old: &World| old.time < snapshot.time) {
                nearest = Some(snapshot);
            }
        }
    }
    nearest.ok_or_else(|| format!("no snapshot precedes minute {}", time.0).into())
}

/// The exact day boundary a run stored, without advancing or replaying it. Day numbers
/// are snapshot suffixes: the initial state is 0, and day 1 is minute 1440.
pub fn saved_day(run:&SavedRun,day:u32)->Result<World> {
    let minute=day.checked_mul(a2_base::time::MINUTES_PER_DAY).ok_or("saved day exceeds simulation time range")?;
    if minute>run.world.time.0 {return Err(format!("requested saved day {day} follows the end of the recorded run at minute {}",run.world.time.0).into());}
    let path=run.root.join(format!("snapshots/d{day:03}.bin"));
    let bytes=fs::read(&path).map_err(|error|if error.kind()==std::io::ErrorKind::NotFound {format!("saved snapshot for day {day} is missing: {}",path.display())} else {format!("cannot read saved snapshot for day {day}: {error}")})?;
    let world=World::restore(&run.content,&run.battle,&bytes).map_err(|error|format!("saved snapshot for day {day}: {error}"))?;
    if world.time.0!=minute {return Err(format!("saved snapshot for day {day} is at minute {}, expected {minute}",world.time.0).into());}
    if world.seed!=run.meta.seed||world.players.len()!=usize::try_from(run.meta.players)?||!run.inputs.starts_with(&world.input_log)||world.input_log.last().is_some_and(|input|input.time>world.time) {return Err(format!("saved snapshot for day {day} belongs to another run").into());}
    world.validate_invariants().map_err(|error|format!("saved snapshot for day {day} violates an invariant: {error}"))?;
    Ok(world)
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_protocol::{Action, Turn};
    use a2_base::ids::PlayerId;

    #[test]
    fn run_format_rejects_old_snapshots_before_loading_content() {
        let root=std::env::temp_dir().join(format!("a2-old-run-format-test-{}",std::process::id()));
        fs::create_dir(&root).unwrap();
        let meta=RunMeta {format:1,seed:0,content_fingerprint:String::new(),battle_fingerprint:String::new(),code:String::new(),players:0,day_cap:0,end_reason:String::new(),final_hash:String::new(),elapsed_micros:0,floors:Vec::new()};
        fs::write(root.join("meta.json"),serde_json::to_vec(&meta).unwrap()).unwrap();
        let error=load(&root).err().expect("old run formats must fail");
        assert_eq!(error.to_string(),format!("run format 1, expected {RUN_FORMAT}"));
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn input_frames_preserve_rejected_attempts_and_detect_truncation() {
        let path = std::env::temp_dir().join(format!("a2-input-test-{}", std::process::id()));
        let input = Input { time: SimTime(9), seq: 3, player: PlayerId(7), attempt: 2,
            turn: Turn { acts: vec![], action: Action::Wait { minutes: 60 } } };
        write_inputs(&path, std::slice::from_ref(&input)).unwrap();
        let restored = read_inputs(&path).unwrap();
        assert_eq!(restored[0].turn, input.turn);
        assert_eq!(restored[0].attempt, 2);
        let mut bytes = fs::read(&path).unwrap();
        bytes.pop();
        fs::write(&path, bytes).unwrap();
        assert!(read_inputs(&path).is_err());
        fs::remove_file(path).unwrap();
    }
}

/// What produced a run: the digest of the running executable's own bytes.
///
/// It names the exact compiled program, including toolchain, profile and features, so
/// evidence from different builds can never be mistaken for evidence from one. It costs
/// nothing at compile time, and it cannot label an older executable with newer source.
/// Two tools, or two profiles, never share an identity: whether another executable may
/// replay a run is decided by reproducing the run's recorded hashes, not by this value.
pub fn code_identity() -> Result<String> {
    static IDENTITY: std::sync::OnceLock<std::result::Result<String, String>> = std::sync::OnceLock::new();
    IDENTITY.get_or_init(|| {
        let path = std::env::current_exe().map_err(|error| format!("cannot locate the running executable: {error}"))?;
        let bytes = fs::read(&path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        Ok(a2_sim::world::hex(blake3::hash(&bytes).as_bytes()))
    }).clone().map_err(Into::into)
}

#[cfg(test)]
mod snapshot_tests {
    use super::*;

    fn day_fixture(name:&str)->SavedRun {
        let root=std::env::temp_dir().join(format!("a2-saved-day-{name}-{}",std::process::id()));
        let content=Content::empty("saved day test");let mut world=World::new(&content,&a2_battle::BattlePack::default(),19);
        let text=a2_battle_text::NarrationPack {battle:world.battle_fp,..Default::default()};
        let story=a2_story::StoryPack {world_fingerprint:content.fingerprint(),definition:a2_story::ProgramDef::default()};
        create(&root,&content,&world.battle,&text,&story,&world).unwrap();
        let mut weekly=crate::weekly::Writer::resume(&root,&world).unwrap();
        world.run_until(SimTime(1440));world.next_episode=7;
        write_snapshot(&root.join("snapshots/d001.bin"),&world).unwrap();
        world.run_until(SimTime(4320));
        let meta=RunMeta {format:RUN_FORMAT,seed:19,content_fingerprint:a2_sim::world::hex(&content.fingerprint()),battle_fingerprint:a2_sim::world::hex(&world.battle_fp),code:"another executable".into(),players:0,day_cap:3,end_reason:"day-cap".into(),final_hash:a2_sim::world::hex(&world.hash()),elapsed_micros:0,floors:Vec::new()};
        weekly.checkpoint(&world).unwrap();
        write_binary(&root.join("story-log.bin"),&Vec::<a2_story::StoryMatch>::new()).unwrap();
        finish(&root,&meta,&world,&[]).unwrap();load(&root).unwrap()
    }
    #[test]
    fn saved_day_reads_the_exact_stored_state_without_replay_or_other_snapshots() {
        let saved=day_fixture("exact");
        fs::write(saved.root.join("snapshots/unrelated.bin"),b"not a snapshot").unwrap();
        let at=saved_day(&saved,1).unwrap();
        assert_eq!((at.time,at.next_episode),(SimTime(1440),7),"the stored state is returned, even when a fresh simulation would differ");
        assert_eq!(saved_day(&saved,0).unwrap().time,SimTime::ZERO);
        fs::remove_dir_all(saved.root).unwrap();
    }
    #[test]
    fn saved_day_rejects_missing_future_mismatched_and_foreign_states() {
        let saved=day_fixture("errors");
        assert!(saved_day(&saved,2).err().unwrap().to_string().contains("saved snapshot for day 2 is missing"));
        assert!(saved_day(&saved,4).err().unwrap().to_string().contains("follows the end"));
        assert!(saved_day(&saved,u32::MAX).err().unwrap().to_string().contains("time range"));
        let path=saved.root.join("snapshots/d001.bin");
        let mut changed=saved.world.clone();write_snapshot(&path,&changed).unwrap();
        assert!(saved_day(&saved,1).err().unwrap().to_string().contains("is at minute 4320, expected 1440"));
        changed.time=SimTime(1440);changed.seed=20;write_snapshot(&path,&changed).unwrap();
        assert!(saved_day(&saved,1).err().unwrap().to_string().contains("belongs to another run"));
        fs::remove_dir_all(saved.root).unwrap();
    }

    #[test]
    fn saved_pack_restores_runtime_content_and_rejects_snapshot_tampering() {
        let root = std::env::temp_dir().join(format!("a2-snapshot-test-{}", std::process::id()));
        let content = Content::empty("storage test");
        let mut world = World::new(&content,&a2_battle::BattlePack::default(),19);
        let text = a2_battle_text::NarrationPack { battle: world.battle_fp, ..Default::default() };
        let story = a2_story::StoryPack { world_fingerprint: content.fingerprint(), definition: a2_story::ProgramDef::default() };
        create(&root, &content, &world.battle, &text, &story, &world).unwrap();
        let mut weekly=crate::weekly::Writer::resume(&root,&world).unwrap();
        world.run_until(SimTime(1440));
        let meta = RunMeta { format: RUN_FORMAT, seed: 19,
            content_fingerprint: a2_sim::world::hex(&content.fingerprint()), battle_fingerprint: a2_sim::world::hex(&world.battle_fp),
            code: code_identity().unwrap(), players: 0, day_cap: 1,
            end_reason: "day-cap".into(), final_hash: a2_sim::world::hex(&world.hash()),
            elapsed_micros: 0, floors: Vec::new() };
        weekly.checkpoint(&world).unwrap();
        write_binary(&root.join("story-log.bin"), &Vec::<a2_story::StoryMatch>::new()).unwrap();
        finish(&root, &meta, &world, &[]).unwrap();
        let restored = load(&root).unwrap();
        assert_eq!(restored.world.hash(), world.hash());
        assert_eq!(*restored.world.content, content);
        assert_eq!(nearest_snapshot(&restored, SimTime::ZERO).unwrap().time, SimTime::ZERO);
        let mut changed = world.clone();
        changed.time = SimTime(1441);
        write_snapshot(&root.join("snapshots/final.bin"), &changed).unwrap();
        assert!(load(&root).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn required_weekly_evidence_is_checked_before_saving_and_loading_a_run() {
        let saved=day_fixture("weekly-required");let path=saved.root.join("weekly.bin");let bytes=fs::read(&path).unwrap();
        fs::remove_file(&path).unwrap();assert!(load(&saved.root).is_err());
        assert!(finish(&saved.root,&saved.meta,&saved.world,&saved.inputs).is_err());
        fs::write(&path,&bytes[..bytes.len()-1]).unwrap();assert!(load(&saved.root).is_err());
        fs::write(&path,&bytes).unwrap();assert_eq!(load(&saved.root).unwrap().world.hash(),saved.world.hash());
        let mut changed=saved.world.clone();changed.next_episode+=1;
        let mut meta=saved.meta.clone();meta.final_hash=a2_sim::world::hex(&changed.hash());
        assert!(finish(&saved.root,&meta,&changed,&saved.inputs).is_err());
        assert_eq!(load(&saved.root).unwrap().world.hash(),saved.world.hash(),"a missing current checkpoint must not overwrite the last valid snapshot");
        fs::remove_dir_all(saved.root).unwrap();
    }
}
