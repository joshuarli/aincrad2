use std::fs;
use std::path::{Path, PathBuf};

use a2_base::SimTime;
use a2_content::Content;
use a2_sim::World;
use miette::{IntoDiagnostic, Result, miette};
use serde::{Deserialize, Serialize};

pub const RUN_FORMAT: u32 = 5;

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
}

pub use a2_sim::state::InputRecord as Input;

pub struct SavedRun {
    pub root: PathBuf,
    pub meta: RunMeta,
    pub content: Content,
    pub battle: a2_battle::BattlePack,
    /// The narration fights are told with, compiled against `battle`.
    pub text: a2_battle_text::NarrationPack,
    pub world: World,
    pub inputs: Vec<Input>,
}

pub fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    postcard::to_allocvec(value).into_diagnostic()
}

pub fn write_binary<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    fs::write(path, encode(value)?).into_diagnostic()
}

pub fn write_snapshot(path: &Path, world: &World) -> Result<()> {
    fs::write(path, world.snapshot()).into_diagnostic()
}

pub fn read_binary<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T> {
    postcard::from_bytes(&fs::read(path).into_diagnostic()?).into_diagnostic()
}

/// Each input is length-prefixed so an interrupted or corrupt log fails at its frame.
pub fn write_inputs(path: &Path, inputs: &[Input]) -> Result<()> {
    let mut bytes = Vec::new();
    for input in inputs {
        let frame = encode(input)?;
        let length = u32::try_from(frame.len()).into_diagnostic()?;
        bytes.extend_from_slice(&length.to_le_bytes());
        bytes.extend_from_slice(&frame);
    }
    fs::write(path, bytes).into_diagnostic()
}

pub fn read_inputs(path: &Path) -> Result<Vec<Input>> {
    let bytes = fs::read(path).into_diagnostic()?;
    let mut remaining = bytes.as_slice();
    let mut inputs = Vec::new();
    while !remaining.is_empty() {
        let (header, rest) = remaining.split_at_checked(4)
            .ok_or_else(|| miette!("truncated input frame header in {}", path.display()))?;
        let length = u32::from_le_bytes(header.try_into().expect("four-byte frame header"));
        let (frame, tail) = rest.split_at_checked(length as usize)
            .ok_or_else(|| miette!("truncated input frame body in {}", path.display()))?;
        inputs.push(postcard::from_bytes(frame).into_diagnostic()?);
        remaining = tail;
    }
    Ok(inputs)
}

pub fn create(root: &Path, content: &Content, battle: &a2_battle::BattlePack, text: &a2_battle_text::NarrationPack, world: &World) -> Result<()> {
    if let Some(parent) = root.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        fs::create_dir_all(parent).into_diagnostic()?;
    }
    fs::create_dir(root).into_diagnostic()?;
    fs::create_dir(root.join("snapshots")).into_diagnostic()?;
    fs::write(root.join("content.pack"), content.to_bytes()).into_diagnostic()?;
    fs::write(root.join("battle.pack"), battle.to_bytes()).into_diagnostic()?;
    fs::write(root.join("battle-text.pack"), text.to_bytes()).into_diagnostic()?;
    write_snapshot(&root.join("snapshots/d000.bin"), world)?;
    write_inputs(&root.join("inputs.log"), &[])
}

pub fn finish(root: &Path, meta: &RunMeta, world: &World, inputs: &[Input]) -> Result<()> {
    write_snapshot(&root.join("snapshots/final.bin"), world)?;
    write_inputs(&root.join("inputs.log"), inputs)?;
    fs::write(root.join("meta.json"), serde_json::to_vec_pretty(meta).into_diagnostic()?)
        .into_diagnostic()
}

pub fn load(root: &Path) -> Result<SavedRun> {
    let meta: RunMeta = serde_json::from_slice(&fs::read(root.join("meta.json")).into_diagnostic()?)
        .into_diagnostic()?;
    if meta.format != RUN_FORMAT {
        return Err(miette!("run format {}, expected {}", meta.format, RUN_FORMAT));
    }
    let content = Content::from_bytes(&fs::read(root.join("content.pack")).into_diagnostic()?)
        .map_err(|error| miette!("{error}"))?;
    let battle = a2_battle::BattlePack::from_bytes(&fs::read(root.join("battle.pack")).into_diagnostic()?)
        .map_err(|error| miette!("{error}"))?;
    let text = a2_battle_text::NarrationPack::from_bytes(&fs::read(root.join("battle-text.pack")).into_diagnostic()?)
        .map_err(|error| miette!("{error}"))?;
    if text.battle != battle.fingerprint() { return Err(miette!("run narration pack was compiled against another battle pack")); }
    let world = World::restore(&content, &battle, &fs::read(root.join("snapshots/final.bin")).into_diagnostic()?)
        .map_err(|error| miette!("{error}"))?;
    if a2_sim::world::hex(&content.fingerprint()) != meta.content_fingerprint
        || world.content_fp != content.fingerprint() {
        return Err(miette!("run content fingerprint does not match stored pack"));
    }
    if a2_sim::world::hex(&battle.fingerprint()) != meta.battle_fingerprint || world.battle_fp != battle.fingerprint() {
        return Err(miette!("run battle pack fingerprint does not match stored pack"));
    }
    if world.players.len() != meta.players as usize || world.seed != meta.seed || a2_sim::world::hex(&world.hash()) != meta.final_hash {
        return Err(miette!("stored final snapshot does not match run metadata"));
    }
    let inputs = read_inputs(&root.join("inputs.log"))?;
    if inputs != world.input_log { return Err(miette!("input log differs from final snapshot")); }
    Ok(SavedRun { root: root.to_owned(), meta, content, battle, text, world, inputs })
}

/// The first stored day boundary at or after `time` that lies before the end of the run.
/// `None` means the next recorded state is the run's final one.
pub fn following_snapshot(run: &SavedRun, time: SimTime) -> Result<Option<World>> {
    let mut paths: Vec<PathBuf> = fs::read_dir(run.root.join("snapshots")).into_diagnostic()?
        .map(|entry| entry.map(|entry| entry.path())).collect::<std::io::Result<_>>().into_diagnostic()?;
    paths.sort();
    let mut following = None;
    for path in paths {
        if path.extension().is_some_and(|extension| extension == "bin") {
            let snapshot = World::restore(&run.content, &run.battle, &fs::read(&path).into_diagnostic()?)
                .map_err(|error| miette!("{error}"))?;
            if snapshot.time >= time && snapshot.time < run.world.time && following.as_ref().is_none_or(|old: &World| snapshot.time < old.time) {
                following = Some(snapshot);
            }
        }
    }
    Ok(following)
}

pub fn nearest_snapshot(run: &SavedRun, time: SimTime) -> Result<World> {
    let mut paths: Vec<PathBuf> = fs::read_dir(run.root.join("snapshots")).into_diagnostic()?
        .map(|entry| entry.map(|entry| entry.path())).collect::<std::io::Result<_>>().into_diagnostic()?;
    paths.sort();
    let mut nearest = None;
    for path in paths {
        if path.extension().is_some_and(|extension| extension == "bin") {
            let snapshot = World::restore(&run.content, &run.battle, &fs::read(&path).into_diagnostic()?)
                .map_err(|error| miette!("{error}"))?;
            if snapshot.time <= time && nearest.as_ref().is_none_or(|old: &World| old.time < snapshot.time) {
                nearest = Some(snapshot);
            }
        }
    }
    nearest.ok_or_else(|| miette!("no snapshot precedes minute {}", time.0))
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
        let meta=RunMeta {format:1,seed:0,content_fingerprint:String::new(),battle_fingerprint:String::new(),code:String::new(),players:0,day_cap:0,end_reason:String::new(),final_hash:String::new(),elapsed_micros:0};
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
    }).clone().map_err(|error| miette!("{error}"))
}

#[cfg(test)]
mod snapshot_tests {
    use super::*;

    #[test]
    fn saved_pack_restores_runtime_content_and_rejects_snapshot_tampering() {
        let root = std::env::temp_dir().join(format!("a2-snapshot-test-{}", std::process::id()));
        let content = Content::empty("storage test");
        let mut world = World::new(&content,&a2_battle::BattlePack::default(),19);
        let text = a2_battle_text::NarrationPack { battle: world.battle_fp, ..Default::default() };
        create(&root, &content, &world.battle, &text, &world).unwrap();
        world.run_until(SimTime(1440));
        let meta = RunMeta { format: RUN_FORMAT, seed: 19,
            content_fingerprint: a2_sim::world::hex(&content.fingerprint()), battle_fingerprint: a2_sim::world::hex(&world.battle_fp),
            code: code_identity().unwrap(), players: 0, day_cap: 1,
            end_reason: "day-cap".into(), final_hash: a2_sim::world::hex(&world.hash()),
            elapsed_micros: 0 };
        finish(&root, &meta, &world, &[]).unwrap();
        let restored = load(&root).unwrap();
        assert_eq!(restored.world.hash(), world.hash());
        assert_eq!(restored.world.content, content);
        assert_eq!(nearest_snapshot(&restored, SimTime::ZERO).unwrap().time, SimTime::ZERO);
        let mut changed = world.clone();
        changed.time = SimTime(1441);
        write_snapshot(&root.join("snapshots/final.bin"), &changed).unwrap();
        assert!(load(&root).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
