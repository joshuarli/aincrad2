//! Compile and publish a complete immutable release without changing authored ID locks.

#[cfg(test)]
mod tests;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use a2_release::{BuildInputs, Digest, EffectiveCalibration, EngineDescriptor, LoadedPacks, LoadedRelease, ProducerIdentity, SourceGroup, SourceInput, BUILD_INPUTS_FORMAT};
use crate::{Error, Result};

/// Population and floor selections change the frozen world before its dependent packs compile.
#[derive(Clone, Debug)]
pub struct BuildOptions {
    pub world: PathBuf,
    pub battle: PathBuf,
    pub narration: PathBuf,
    pub overlays: Vec<PathBuf>,
    pub players: Option<u16>,
    pub floors: Option<u8>,
    pub calibration: Option<a2_base::calibration::profile::CalibrationProfile>,
}

/// The compiler writes locks only into private disposable copies. Returned packs have
/// no reference to those copies and can be consumed without source files.
pub fn compile_release(options: BuildOptions, engine: &EngineDescriptor) -> Result<LoadedRelease> {
    validate_overlays(&options.overlays)?;
    let stage=Stage::new(&std::env::temp_dir(),"a2-release-source-stage")?;
    let mut sources=Vec::new();
    let world=staged_source(&options.world,&stage.path,"world",&mut sources)?;
    let battle=staged_source(&options.battle,&stage.path,"battle",&mut sources)?;
    let narration=staged_source(&options.narration,&stage.path,"narration",&mut sources)?;
    sources.sort_by(|left,right|left.path.cmp(&right.path));
    let mut overlays=Vec::new();
    let mut overlay_paths=Vec::new();
    for (index,path) in options.overlays.iter().enumerate() {
        let basename=path.file_name().and_then(|name|name.to_str()).ok_or_else(||Error::new("overlay file names must be valid UTF-8"))?;
        let name=format!("overlays/{index}/{basename}");
        let bytes=fs::read(path)?;
        let copied=stage.path.join(&name);
        fs::create_dir_all(copied.parent().expect("overlay has a parent"))?;
        fs::write(&copied,&bytes)?;
        overlays.push(SourceGroup {name:name.clone(),sources:vec![SourceInput {path:name,blake3:Digest::of(&bytes)}]});
        overlay_paths.push(copied);
    }
    validate_overlays(&overlay_paths)?;
    let profile=options.calibration.clone().unwrap_or_else(a2_base::calibration::profile::CalibrationProfile::baseline);
    crate::calibration::validate(&profile)?;
    let calibration=profile.borrowed();
    let mut content=crate::compile_with_calibration(&world,&overlay_paths,&calibration)?;
    apply_build_overrides(&mut content,options.players,options.floors)?;
    let battle=crate::battle::compile_battle_for_world_with_calibration(&battle,&content,&calibration)?;
    let narration=crate::battle::text::compile_text(&narration,&battle)?;
    let story=crate::story::compile(&world,&overlay_paths,&content)?;
    let codex=crate::codex::compile(&world,&content)?;
    let telling=crate::telling::compile(&world,&content)?;
    let packs=LoadedPacks::new(content,battle,narration,story,codex,telling).map_err(Error::new)?;
    let mut effective=EffectiveCalibration::new(&calibration,&packs);
    effective.profile_digest=crate::calibration::digest(&profile)?;
    effective.profile=profile;
    let inputs=BuildInputs {
        format:BUILD_INPUTS_FORMAT,
        sources,
        overlays,
        calibration_digest:effective.calibration_digest,
        players:options.players,
        floors:options.floors,
        development_variant:None,
        producer:producer_identity(),
    };
    LoadedRelease::from_packs(packs,inputs,effective,engine.clone()).map_err(Error::new)
}

/// A completed artifact is renamed from a sibling directory on the destination
/// filesystem. Existing destinations are rejected, including identical releases.
pub fn build_release(options: BuildOptions, engine: &EngineDescriptor, destination: &Path) -> Result<LoadedRelease> {
    if path_exists(destination)? { return Err(Error::new(format!("{} already exists; choose a new release destination",destination.display()))); }
    let parent=destination.parent().filter(|path|!path.as_os_str().is_empty()).unwrap_or_else(||Path::new("."));
    fs::create_dir_all(parent)?;
    let _publication=PublishLock::acquire(parent,destination)?;
    if path_exists(destination)? { return Err(Error::new(format!("{} already exists; release was not published",destination.display()))); }
    let release=compile_release(options,engine)?;
    let stage=Stage::new(parent,"a2-release-publish-stage")?;
    let artifact=stage.path.join("artifact");
    release.write_to(&artifact).map_err(Error::new)?;
    a2_release::load(&artifact,engine).map_err(Error::new)?;
    if path_exists(destination)? { return Err(Error::new(format!("{} already exists; release was not published",destination.display()))); }
    fs::rename(&artifact,destination)?;
    Ok(release)
}

/// Retaining the floor list changes the runtime index and final-boss selection,
/// while definitions and their IDs remain available to authored dependent packs.
fn apply_build_overrides(content: &mut a2_content::Content, players: Option<u16>, floors: Option<u8>) -> Result<()> {
    if let Some(players)=players {
        if players==0 { return Err(Error::new("players must be positive")); }
        content.population.count=players;
        let cast=content.cast_present().count();
        let generated=content.names.len().checked_sub(content.cast.len()).ok_or_else(||Error::new("authored cast exceeds available names"))?;
        let unnamed=usize::from(players).checked_sub(cast).ok_or_else(||Error::new(format!("population {players} is smaller than its {cast} authored players")))?;
        if unnamed>generated { return Err(Error::new(format!("population {players} exceeds {generated} generated unique names"))); }
    }
    if let Some(highest_floor)=floors {
        if highest_floor==0 { return Err(Error::new("floors must be positive")); }
        if !content.floors.iter().any(|floor|floor.number==highest_floor) { return Err(Error::new(format!("floor {highest_floor} is not built in the content pack"))); }
        content.floors.retain(|floor|floor.number<=highest_floor);
    }
    content.resolve_runtime().map_err(Error::new)
}

fn staged_source(source: &Path, stage: &Path, role: &str, inputs: &mut Vec<SourceInput>) -> Result<PathBuf> {
    let canonical=source.canonicalize()?;
    let basename=source.file_name().or_else(||canonical.file_name()).ok_or_else(||Error::new(format!("{}: source tree must have a directory name",source.display())))?;
    let destination=stage.join(role).join(basename);
    copy_sources(source,&destination,role,inputs)?;
    Ok(destination)
}

/// Only compiler inputs enter the recipe: source KDL and codex SVG drawings.
/// ID locks are generated authoring outputs and are never inputs to dense compilation.
fn copy_sources(source: &Path, destination: &Path, role: &str, inputs: &mut Vec<SourceInput>) -> Result<()> {
    read_source_inputs(source,Some(destination),role,inputs)
}

fn read_source_inputs(source: &Path, destination: Option<&Path>, role: &str, inputs: &mut Vec<SourceInput>) -> Result<()> {
    fn walk(root: &Path, source: &Path, destination: Option<&Path>, role: &str, inputs: &mut Vec<SourceInput>) -> Result<()> {
        if let Some(destination)=destination { fs::create_dir_all(destination)?; }
        let mut entries=fs::read_dir(source)?.collect::<std::io::Result<Vec<_>>>()?;
        entries.sort_by_key(|entry|entry.file_name());
        for entry in entries {
            let path=entry.path();
            let kind=entry.file_type()?;
            if kind.is_symlink() { return Err(Error::new(format!("{}: symlinked source inputs are unsupported",path.display()))); }
            let copied=destination.map(|directory|directory.join(entry.file_name()));
            if kind.is_dir() {
                if entry.file_name()!=".git" { walk(root,&path,copied.as_deref(),role,inputs)?; }
            } else if kind.is_file() && (path.extension().is_some_and(|extension|extension=="kdl") || path.strip_prefix(root).ok().is_some_and(|relative|relative.starts_with("icons/shapes")&&path.extension().is_some_and(|extension|extension=="svg"))) {
                let relative=path.strip_prefix(root).expect("walk stays within source root").to_str().ok_or_else(||Error::new("source paths must be valid UTF-8"))?.replace('\\',"/");
                let bytes=fs::read(&path)?;
                if let Some(copied)=copied { fs::write(copied,&bytes)?; }
                inputs.push(SourceInput {path:format!("{role}/{relative}"),blake3:Digest::of(&bytes)});
            }
        }
        Ok(())
    }
    walk(source,source,destination,role,inputs)
}

/// Describe retained source inputs for an authoring operation that transformed an
/// already compiled pack. The supplied report identifies its final frozen values.
pub fn build_inputs(options: &BuildOptions, calibration: &EffectiveCalibration) -> Result<BuildInputs> {
    validate_overlays(&options.overlays)?;
    let mut sources=Vec::new();
    for (role,path) in [("world",&options.world),("battle",&options.battle),("narration",&options.narration)] {
        read_source_inputs(path,None,role,&mut sources)?;
    }
    sources.sort_by(|left,right|left.path.cmp(&right.path));
    let mut overlays=Vec::new();
    for (index,path) in options.overlays.iter().enumerate() {
        let basename=path.file_name().and_then(|name|name.to_str()).ok_or_else(||Error::new("overlay file names must be valid UTF-8"))?;
        let name=format!("overlays/{index}/{basename}");
        overlays.push(SourceGroup {name:name.clone(),sources:vec![SourceInput {path:name,blake3:Digest::of(&fs::read(path)?)}]});
    }
    Ok(BuildInputs {format:BUILD_INPUTS_FORMAT,sources,overlays,calibration_digest:calibration.calibration_digest,players:options.players,floors:options.floors,development_variant:None,producer:producer_identity()})
}

fn validate_overlays(overlays: &[PathBuf]) -> Result<()> {
    for overlay in overlays {
        crate::source::read_overlay(overlay,crate::source::Facet::World)?;
        let parsed=crate::source::parse_source(overlay)?;
        let facet=parsed.nodes.first().filter(|source|source.category()=="pack").and_then(|source|crate::source::string(&source.node,0));
        if matches!(facet,Some("battle" | "text")) {
            return Err(Error::new(format!("{}: battle and text overlays are unsupported; use an authored source tree",overlay.display())));
        }
    }
    Ok(())
}

fn producer_identity() -> ProducerIdentity {
    a2_release::current_producer()
}

static NEXT_STAGE: AtomicU64=AtomicU64::new(0);
struct Stage { path: PathBuf }
impl Stage {
    fn new(parent: &Path, prefix: &str) -> Result<Self> {
        loop {
            let sequence=NEXT_STAGE.fetch_add(1,Ordering::Relaxed);
            let path=parent.join(format!(".{prefix}-{}-{sequence}",std::process::id()));
            match create_private_directory(&path) {
                Ok(())=>return Ok(Self {path}),
                Err(error) if error.kind()==std::io::ErrorKind::AlreadyExists=>continue,
                Err(error)=>return Err(error.into()),
            }
        }
    }
}
impl Drop for Stage {
    fn drop(&mut self) {
        if let Err(error)=fs::remove_dir_all(&self.path) { eprintln!("abandoned release staging directory {}: {error}",self.path.display()); }
    }
}


fn path_exists(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_)=>Ok(true),
        Err(error) if error.kind()==std::io::ErrorKind::NotFound=>Ok(false),
        Err(error)=>Err(error.into()),
    }
}

fn create_private_directory(path: &Path) -> std::io::Result<()> {
    let mut builder=fs::DirBuilder::new();
    #[cfg(unix)] {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(path)
}

// Cooperating producers serialize publication for one destination. The directory
// is not a lease: an abandoned lock requires inspection and explicit removal.
struct PublishLock { path: PathBuf }
impl PublishLock {
    fn acquire(parent: &Path, destination: &Path) -> Result<Self> {
        let basename=destination.file_name().ok_or_else(||Error::new("release destination must name a new directory"))?;
        let mut name=std::ffi::OsString::from(".a2-release-");
        name.push(basename);
        name.push(".publish-lock");
        let path=parent.join(name);
        match create_private_directory(&path) {
            Ok(())=>Ok(Self {path}),
            Err(error) if error.kind()==std::io::ErrorKind::AlreadyExists=>Err(Error::new(format!("ReleasePublishBusy: {} already exists; inspect an abandoned lock before removing it",path.display()))),
            Err(error)=>Err(error.into()),
        }
    }
}
impl Drop for PublishLock {
    fn drop(&mut self) {
        if let Err(error)=fs::remove_dir(&self.path) { eprintln!("abandoned release publication lock {}: {error}",self.path.display()); }
    }
}
