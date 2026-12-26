use std::fs;
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};

use a2_analysis::floors::{self,Clear};
use a2_base::{SimTime,ids::BossId};
use a2_content::Content;
use a2_sim::{PropagationHistory,World,state::ChronicleLog};
use crate::Result;
use serde::{Deserialize, Serialize};

pub const RUN_FORMAT: u32 = 32;
pub(crate) const DECISIONS_FILE: &str = "decisions.bin";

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
    /// The authored run profile, when a native harness selected one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    /// The floors completed, in the order they fell.
    pub floors: Vec<FloorMeta>,
}

/// The execution contract and immutable artifact retained beside one recorded run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseBinding {
    pub format:u32,
    pub release_id:a2_release::Digest,
    pub manifest_digest:a2_release::Digest,
    pub manifest_format:u32,
    pub execution:ExecutionIdentity,
    pub scenario:Scenario,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExecutionIdentity {
    pub engine:a2_release::EngineDescriptor,
    pub executable_digest:a2_release::Digest,
    pub target:String,
    pub toolchain:String,
    pub profile:String,
    pub features:Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub seed:u64,
    pub day_cap:u32,
    pub external_players:Vec<u32>,
    pub profile:Option<String>,
}
#[derive(Serialize,Deserialize)]
struct ArchivedRunMeta {
    #[serde(flatten)]
    run:RunMeta,
    release:ReleaseBinding,
}
impl ExecutionIdentity {
    const FEATURES:&[(&str,bool)]=&[
        ("allocation-audit",cfg!(feature="allocation-audit")),
        ("authoring",cfg!(feature="authoring")),
        ("memory-audit",cfg!(feature="memory-audit")),
        ("presentation",cfg!(feature="presentation")),
    ];
    fn validate(&self,code:&str)->Result<()> {
        if code!=self.executable_digest.hex() {return Err("run executable digest differs from its recorded code identity".into());}
        if self.target.trim().is_empty()||self.toolchain.trim().is_empty()||self.profile.trim().is_empty() {return Err("run execution identity has an empty build field".into());}
        if self.features.windows(2).any(|pair|pair[0]>=pair[1])||self.features.iter().any(|feature|!Self::FEATURES.iter().any(|(name,_)|feature.as_str()==*name)) {return Err("run execution features must be known, sorted and unique".into());}
        Ok(())
    }
    fn current()->Result<Self> {
        let features=Self::FEATURES.iter().filter(|(_,enabled)|*enabled).map(|(name,_)|String::from(*name)).collect();
        Ok(Self {engine:a2_release::EngineDescriptor::current(),executable_digest:a2_release::Digest::parse(&code_identity()?)?,target:env!("A2_BUILD_TARGET").into(),toolchain:env!("A2_BUILD_TOOLCHAIN").into(),profile:crate::BUILD_PROFILE.into(),features})
    }
}
fn scenario(world:&World,day_cap:u32,profile:Option<&str>)->Scenario {
    Scenario {seed:world.seed,day_cap,external_players:world.players.iter().filter(|player|matches!(player.controller,a2_sim::state::Controller::External(_))).map(|player|player.id.0).collect(),profile:profile.map(str::to_owned)}
}
fn read_archived_meta(root:&Path)->Result<ArchivedRunMeta> {
    let mut bytes=Vec::new();
    fs::File::open(root.join("meta.json"))?.take(1_048_577).read_to_end(&mut bytes)?;
    if bytes.len()>1_048_576 {return Err("run metadata exceeds 1 MiB".into());}
    #[derive(Deserialize)]
    struct Format {format:u32}
    let value:serde_json::Value=a2_release::decode_json(&bytes,"run metadata")?;
    let format:Format=serde_json::from_value(value.clone())?;
    if format.format!=RUN_FORMAT {return Err(format!("run format {}, expected {RUN_FORMAT}; use the preserved executable that recorded this run",format.format).into());}
    const FIELDS:&[&str]=&["format","seed","content_fingerprint","battle_fingerprint","code","players","day_cap","end_reason","final_hash","elapsed_micros","profile","floors","release"];
    let fields=value.as_object().ok_or("run metadata must be an object")?;
    for field in fields.keys() {if !FIELDS.contains(&field.as_str()) {return Err(format!("unknown run metadata field {field}").into());}}
    let archived:ArchivedRunMeta=serde_json::from_value(value)?;
    if archived.run.floors.len()>usize::from(u8::MAX) {return Err("run metadata lists more than 255 floors".into());}
    Ok(archived)
}
/// Inspection validates stored state without asserting that this engine reproduces it.
/// Causal replay additionally requires the archived and recorded engine contracts.
pub fn require_execution(saved:&SavedRun)->Result<()> {
    saved.release.execution.engine.check(&a2_release::EngineDescriptor::current())?;
    Ok(())
}

/// A floor's completion as a run's metadata lists it: the minute its boss fell, the day
/// that minute is in, the hash of the world stored for it, and the digest of the checkpoint
/// that stores it. Loading a run checks the checkpoint against `checkpoint`, which proves the
/// world restored from it is the one `hash` was computed from at save without hashing it again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FloorMeta {
    pub floor: u8,
    pub boss: String,
    pub minute: u32,
    pub day: u32,
    pub hash: String,
    /// The floor checkpoint's `CheckpointDigest`, in hexadecimal.
    pub checkpoint: String,
}

/// Evaluates jobs that each hold a whole restored world, on at most `workers` workers (and no more
/// than the tools' own worker budget), with results in input order. A world of a long run carries
/// its chronicle prefix, a gigabyte or more at 200 people and 60 days, so how many are held at once
/// is chosen by the caller against its memory. Jobs are dealt out to the workers in turn, so the
/// split is the same whatever order they finish in.
pub fn map_worlds<T: Sync, R: Send>(jobs: &[T], workers: usize, operation: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let lanes: Vec<Vec<usize>> = (0..workers).map(|lane| (lane..jobs.len()).step_by(workers).collect()).collect();
    let mut results: Vec<Option<R>> = jobs.iter().map(|_| None).collect();
    for lane in a2_base::native_parallel::map(&lanes, |indices| indices.iter().map(|&index| (index, operation(&jobs[index]))).collect::<Vec<_>>()) {
        for (index, result) in lane { results[index] = Some(result); }
    }
    results.into_iter().map(|result| result.expect("every world job completed")).collect()
}

/// A world that is cloned by reference. A report tab stands at the run's final world or at
/// a floor's fall, and every tab copy of a world would hold its own copy of the chronicle
/// prefix, which is most of a long run's memory. Reading goes through to the world;
/// mutating a world that is shared first takes a copy of its own, so a shared world is
/// never seen to change.
///
/// It also keeps the digests of its histories' prefixes that restoring checkpoints against
/// it has computed, so a run's checkpoints read in any order hash each part of a history
/// once. Mutable access drops them, since they describe the world as it was.
#[derive(Clone)]
pub struct SharedWorld { world:std::sync::Arc<World>, digests:std::sync::Arc<PrefixDigests> }
impl From<World> for SharedWorld {
    fn from(world: World) -> Self { Self { world:std::sync::Arc::new(world), digests:Default::default() } }
}
impl SharedWorld {
    /// The world itself, to tell whether two holders share it.
    pub fn world_arc(&self) -> &std::sync::Arc<World> { &self.world }
}
impl std::ops::Deref for SharedWorld {
    type Target = World;
    fn deref(&self) -> &World { &self.world }
}
impl std::ops::DerefMut for SharedWorld {
    fn deref_mut(&mut self) -> &mut World { self.digests=Default::default(); std::sync::Arc::make_mut(&mut self.world) }
}
/// Digests of prefixes of one unchanging world's histories, by prefix length.
#[derive(Default)]
struct PrefixDigests { chronicle:KnownDigests, propagation:KnownDigests }
type KnownDigests=std::sync::Mutex<std::collections::BTreeMap<usize,HistoryDigest>>;
/// The digests of the prefixes of one run's histories that its checkpoint writers have already
/// computed. A writer given them (`CheckpointWriter::sharing`) starts from the longest prefix
/// known, so a floor's checkpoint, written from a replay that is a prefix of the run's
/// histories, digests only what the replay added to the day it began from. Cloning shares them.
#[derive(Clone,Default)]
pub struct HistoryDigests(std::sync::Arc<PrefixDigests>);

/// The world as it stood at the end of the minute a floor's boss fell.
#[derive(Clone)]
pub struct FloorSnapshot {
    pub floor: u8,
    pub boss: BossId,
    pub time: SimTime,
    pub world: SharedWorld,
}

pub use a2_sim::state::InputRecord as Input;

#[derive(Clone)]
pub struct SavedRun {
    pub root: PathBuf,
    pub meta: RunMeta,
    pub release: ReleaseBinding,
    pub content: Content,
    pub battle: a2_battle::BattlePack,
    /// The narration fights are told with, compiled against `battle`.
    pub text: a2_battle_text::NarrationPack,
    pub story: a2_story::StoryPack,
    /// What is said of the world's things. Nothing causal reads it; the report does.
    pub codex: a2_content::codex::CodexPack,
    pub story_program: a2_story::Program,
    /// What the story program recognised in the run, as its story log holds it.
    pub recognised: a2_analysis::stories::Recognised,
    pub world: SharedWorld,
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
    world.validate_invariants().map_err(|error|format!("snapshot {} violates an invariant: {error}",path.display()))?;
    let bytes=world.snapshot();
    let restored=World::restore(&world.content,&world.battle,&bytes).map_err(|error|format!("snapshot {} cannot be restored: {error}",path.display()))?;
    if restored.hash()!=world.hash() {return Err(format!("snapshot {} changes state on restore",path.display()).into());}
    fs::write(path,bytes).map_err(Into::into)
}

/// A daily, floor or final checkpoint: the world without its two append-only histories, the
/// chronicle and the propagation records, which the run stores once (`chronicle.bin`,
/// `propagation.bin`). The head names how long each history was and a digest of that prefix,
/// and a digest of the body, so a checkpoint grows with the live state rather than with the
/// run's past, and writing one encodes and hashes only what was appended since the last.
/// Restoring refuses a stored history whose prefix differs from what the run had appended,
/// so a wrong prefix cannot produce a trusted replay boundary.
#[derive(PartialEq, Eq, Serialize, Deserialize)]
struct CheckpointHead { save_format:u32, chronicle_len:u32, chronicle:[u8;32], propagation_len:u32, propagation:[u8;32], body:[u8;32] }
const CHECKPOINT_MAGIC:&[u8;4]=b"A2C2";
/// The earlier layout, which kept the propagation records and the complete world's hash in
/// every checkpoint. It is recognised only to be refused by name.
const RETIRED_CHECKPOINT_MAGIC:&[u8;4]=b"A2CP";

/// The digest of an append-only history: BLAKE3 over its items' postcard encodings, one after
/// another. A writer feeds it what was appended since its previous checkpoint; a reader
/// recomputes it over the stored history's prefix.
#[derive(Clone, Default)]
struct HistoryDigest { hasher:blake3::Hasher, len:usize }
impl HistoryDigest {
    /// Feeds what `history` holds beyond what was fed before and returns the digest of all of it.
    fn extend<I:Iterator>(&mut self,history:I,len:usize)->Result<[u8;32]> where I::Item:Serialize {
        // Encoding into one buffer and hashing it in large pieces keeps BLAKE3 on its many-chunk path.
        const PIECE:usize=1<<20;
        if self.len>len {return Err("a history shrank between checkpoints; it must only be appended to".into());}
        let mut buffer=Vec::with_capacity(PIECE);
        for item in history.take(len-self.len) {
            buffer=postcard::to_extend(&item,buffer)?;
            if buffer.len()>=PIECE {self.hasher.update(&buffer);buffer.clear();}
        }
        self.hasher.update(&buffer);self.len=len;
        Ok(*self.hasher.finalize().as_bytes())
    }
}

/// Where a restored world's history prefix comes from: copied out of the run's stored history
/// (with the digests of its prefixes already computed, when it is a shared world's), or the
/// whole stored history handed over when the restored world is the one that ends it, which
/// saves holding the history twice while the run loads.
///
/// `Stored` is the file itself, for a world that is only to be run on: the prefix is read a frame
/// at a time into a world that seals its old events, so it is never whole in memory.
enum Prefix<'a> { Borrowed(&'a ChronicleLog,Option<&'a KnownDigests>), Whole(ChronicleLog,Option<&'a KnownDigests>), Stored(&'a [u8]) }
impl Prefix<'_> {
    fn give(self,world:&mut World,content:&Content,len:u32,digest:&[u8;32],what:&str)->Result<()> {
        if let Prefix::Stored(file)=self {return give_stored(world,content,file,usize::try_from(len)?,digest,what);}
        world.chronicle=self.prefix(len,digest,what)?;Ok(())
    }
    fn prefix(self,len:u32,digest:&[u8;32],what:&str)->Result<ChronicleLog> {
        let len=usize::try_from(len)?;
        match self {
            Prefix::Borrowed(saved,known)=>{check_prefix(saved,known,len,digest,what)?;Ok(saved.prefix(len))}
            Prefix::Whole(saved,known) if saved.len()==len=>{check_digest(saved.held(..),known,digest,what)?;Ok(saved)}
            Prefix::Whole(..)=>Err(format!("final checkpoint does not use the complete stored {what}").into()),
            Prefix::Stored(_)=>Err(format!("a stored {what} is read into its world").into()),
        }
    }
}
fn give_stored(world:&mut World,content:&Content,file:&[u8],len:usize,digest:&[u8;32],what:&str)->Result<()> {
    let mut read=HistoryDigest::default();let mut frames=a2_analysis::chronicle_storage::frames(file,&content.fingerprint())?;
    world.take_sealed_chronicle(content,std::iter::from_fn(|| {
        if read.len>=len {return None;}
        Some(match frames.next()? {
            Ok(mut frame)=>{frame.truncate(len-read.len);let end=read.len+frame.len();read.extend(frame.iter(),end).map(|_|frame)},
            Err(error)=>Err(error.into()),
        })
    }))?;
    if read.len<len {return Err(format!("checkpoint {what} prefix exceeds the stored history").into());}
    if read.hasher.finalize().as_bytes()!=digest {return Err(format!("checkpoint {what} prefix differs from the stored history").into());}
    Ok(())
}
/// The first `len` events of a stored history, once they are shown to have the digest a
/// checkpoint names, continuing from (and adding to) the digests already `known` for it.
fn check_prefix(saved:&ChronicleLog,known:Option<&KnownDigests>,len:usize,digest:&[u8;32],what:&str)->Result<()> {
    if len>saved.len() {return Err(format!("checkpoint {what} prefix exceeds the stored history").into());}
    check_digest(saved.held(..len),known,digest,what)
}
fn check_digest<E:Serialize>(prefix:impl ExactSizeIterator<Item=E>,known:Option<&KnownDigests>,digest:&[u8;32],what:&str)->Result<()> {
    if &digest_prefix(prefix,known)?!=digest {return Err(format!("checkpoint {what} prefix differs from the stored history").into());}
    Ok(())
}
enum PropagationPrefix<'a> {Borrowed(&'a PropagationHistory,Option<&'a KnownDigests>),Whole(PropagationHistory,Option<&'a KnownDigests>),Stored(fs::File)}
impl PropagationPrefix<'_> {
    fn prefix(self,len:u32,digest:&[u8;32],what:&str)->Result<PropagationHistory> {
        let len=usize::try_from(len)?;
        match self {
            PropagationPrefix::Borrowed(saved,known)=>check_propagation_prefix(saved,known,len,digest,what),
            PropagationPrefix::Whole(saved,known) if saved.len()==len=>{check_propagation_prefix(&saved,known,len,digest,what)?;Ok(saved)},
            PropagationPrefix::Whole(..)=>Err(format!("final checkpoint does not use the complete stored {what}").into()),
            // The digest is over the records' encodings, which are what the file holds.
            PropagationPrefix::Stored(file)=>{
                let mut hasher=blake3::Hasher::new();
                let history=PropagationHistory::read_prefix(file,len,|bytes|{hasher.update(bytes);})?;
                if hasher.finalize().as_bytes()!=digest {return Err(format!("checkpoint {what} prefix differs from the stored history").into());}
                Ok(history)
            }
        }
    }
}
fn check_propagation_prefix(saved:&PropagationHistory,known:Option<&KnownDigests>,len:usize,digest:&[u8;32],what:&str)->Result<PropagationHistory> {
    if len>saved.len() {return Err(format!("checkpoint {what} prefix exceeds the stored history").into());}
    if &digest_propagation_prefix(saved,len,known)?!=digest {return Err(format!("checkpoint {what} prefix differs from the stored history").into());}
    saved.prefix(len).ok_or_else(||format!("checkpoint {what} prefix exceeds the stored history").into())
}
/// The digest of `prefix`, continuing from the longest prefix of it already `known` and
/// adding it to them.
fn digest_prefix<E:Serialize>(prefix:impl ExactSizeIterator<Item=E>,known:Option<&KnownDigests>)->Result<[u8;32]> {
    // The map stays whole whatever a holder did, so a poisoned lock is still usable.
    fn lock(known:&KnownDigests)->std::sync::MutexGuard<'_,std::collections::BTreeMap<usize,HistoryDigest>> {known.lock().unwrap_or_else(std::sync::PoisonError::into_inner)}
    let len=prefix.len();
    // Continue from the longest prefix already digested; compute outside the lock.
    let mut computed=known.and_then(|known|lock(known).range(..=len).next_back().map(|(_,digest)|digest.clone())).unwrap_or_default();
    let found=computed.extend(prefix.skip(computed.len),len)?;
    if let Some(known)=known {lock(known).insert(len,computed);}
    Ok(found)
}
fn digest_propagation_prefix(history:&PropagationHistory,len:usize,known:Option<&KnownDigests>)->Result<[u8;32]> {
    fn lock(known:&KnownDigests)->std::sync::MutexGuard<'_,std::collections::BTreeMap<usize,HistoryDigest>> {known.lock().unwrap_or_else(std::sync::PoisonError::into_inner)}
    if len>history.len() {return Err("propagation prefix exceeds the stored history".into());}
    let mut computed=known.and_then(|known|lock(known).range(..=len).next_back().map(|(_,digest)|digest.clone())).unwrap_or_default();
    let suffix=history.iter_from(computed.len).ok_or("propagation history shrank while checking a prefix")?;
    let found=computed.extend(suffix,len)?;
    if let Some(known)=known {lock(known).insert(len,computed);}
    Ok(found)
}
/// `own`, or a known digest of a longer prefix that is no longer than `len`.
fn longest_known(own:HistoryDigest,known:&KnownDigests,len:usize)->HistoryDigest {
    let known=known.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    match known.range(..=len).next_back() {Some((_,digest)) if digest.len>own.len=>digest.clone(),_=>own}
}
fn record_known(known:&KnownDigests,digest:&HistoryDigest) {
    known.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(digest.len,digest.clone());
}
/// Writes one checkpoint and returns its digest (see `CheckpointDigest`).
pub fn write_checkpoint(path:&Path,world:&mut World)->Result<CheckpointDigest> {CheckpointWriter::default().submit(path,world)}
/// BLAKE3 over a checkpoint's magic and encoded head. The head names the body's digest and
/// the length and digest of each history prefix, and a restore checks all three, so this one
/// digest stands for the complete world the checkpoint restores to. A run's metadata records
/// it for each floor's checkpoint, so loading a run proves which world a floor is without
/// hashing that world again.
pub type CheckpointDigest=[u8;32];
/// The body of a checkpoint on its way to a file: hashed and written a piece at a time, so that saving a world
/// never holds a second one in memory. A failed write is kept until `finish`.
struct BodySink<'a> { file:&'a mut fs::File, hasher:blake3::Hasher, buffer:Vec<u8>, failed:Option<std::io::Error> }
impl<'a> BodySink<'a> {
    const PIECE:usize=1<<20;
    fn new(file:&'a mut fs::File)->Self {Self {file,hasher:blake3::Hasher::new(),buffer:Vec::with_capacity(Self::PIECE),failed:None}}
    fn put(&mut self) {
        self.hasher.update(&self.buffer);
        if self.failed.is_none() {self.failed=self.file.write_all(&self.buffer).err();}
        self.buffer.clear();
    }
    fn finish(mut self)->std::io::Result<[u8;32]> {
        self.put();
        match self.failed {Some(error)=>Err(error),None=>Ok(*self.hasher.finalize().as_bytes())}
    }
}
impl Extend<u8> for BodySink<'_> {
    fn extend<I:IntoIterator<Item=u8>>(&mut self,bytes:I) {
        self.buffer.extend(bytes);
        if self.buffer.len()>=Self::PIECE {self.put();}
    }
}
/// Writes checkpoints of one world, whose digests continue from its last one.
#[derive(Default)]
pub struct CheckpointWriter { chronicle:HistoryDigest, propagation:HistoryDigest, shared:Option<HistoryDigests>, validated:a2_sim::world::ChronicleChecked }
impl CheckpointWriter {
    /// A writer that records the digest of every prefix it writes in `shared` and starts from the
    /// longest prefix already there. The world it follows must have the histories `shared`
    /// describes as prefixes.
    pub fn sharing(shared:&HistoryDigests)->Self {Self {shared:Some(shared.clone()),..Self::default()}}
    /// Validates the invariants (concurrently with digesting what the histories gained since the previous
    /// checkpoint, both read-only) and writes the checkpoint. A refused or failed one leaves no file.
    pub fn submit(&mut self,path:&Path,world:&mut World)->Result<CheckpointDigest> {
        let head=self.prepare(world).map_err(|error|format!("checkpoint {}: {error}",path.display()))?;
        // A kill mid-write must leave no checkpoint rather than part of one.
        let partial=path.with_extension("part");
        Self::write(&partial,head,world).and_then(|digest|{fs::rename(&partial,path)?;Ok(digest)}).map_err(|error|{
            let _=fs::remove_file(&partial);
            format!("writing checkpoint {}: {error}",path.display()).into()
        })
    }
    fn write(path:&Path,head:CheckpointHead,world:&mut World)->Result<CheckpointDigest> {
        // The head names the body's digest, which is known only once the body is written: its place is kept, and it takes as
        // many bytes whatever the digest is.
        let encoded=|head:&CheckpointHead|postcard::to_extend(head,CHECKPOINT_MAGIC.to_vec());
        let mut file=fs::File::create(path)?;file.write_all(&encoded(&head)?)?;
        let histories=(std::mem::take(&mut world.chronicle),std::mem::take(&mut world.propagation));
        let body=postcard::to_extend(&*world,BodySink::new(&mut file));
        (world.chronicle,world.propagation)=histories;
        let bytes=encoded(&CheckpointHead {body:body?.finish()?,..head})?;
        file.seek(std::io::SeekFrom::Start(0))?;file.write_all(&bytes)?;
        Ok(*blake3::hash(&bytes).as_bytes())
    }
    #[cfg(feature="memory-audit")]
    pub fn prepare_for_memory_audit(&mut self,world:&mut World)->Result<()> {
        let _=self.prepare(world)?;
        Ok(())
    }
    /// The head of a world's checkpoint, all but the digest of its body.
    fn prepare(&mut self,world:&mut World)->Result<CheckpointHead> {
        #[cfg(feature="memory-audit")]
        a2_sim::memory::capture(world);
        let (mut chronicle,mut propagation)=(self.chronicle.clone(),self.propagation.clone());
        if let Some(shared)=&self.shared {
            chronicle=longest_known(chronicle,&shared.0.chronicle,world.chronicle.len());propagation=longest_known(propagation,&shared.0.propagation,world.propagation.len());
        }
        let validated=&mut self.validated;
        let (valid,digests)=std::thread::scope(|scope| {
            let validation=scope.spawn(|| world.validate_invariants_after(validated));
            let chronicle_suffix=world.chronicle.held(chronicle.len.min(world.chronicle.len())..);
            let propagation_suffix=world.propagation.iter_from(propagation.len);
            let digests=match propagation_suffix {
                Some(propagation_suffix)=>chronicle.extend(chronicle_suffix,world.chronicle.len()).and_then(|chronicle_digest|Ok((chronicle_digest,propagation.extend(propagation_suffix,world.propagation.len())?))),
                None=>Err("a history shrank between checkpoints; it must only be appended to".into()),
            };
            (validation.join().expect("invariant validation panicked"),digests)
        });
        #[cfg(feature="memory-audit")]
        a2_sim::memory::capture(world);
        valid.map_err(|error|format!("checkpoint violates an invariant: {error}"))?;
        let (chronicle_digest,propagation_digest)=digests?;
        let head=CheckpointHead {save_format:a2_sim::world::SAVE_FORMAT,chronicle_len:u32::try_from(world.chronicle.len())?,chronicle:chronicle_digest,propagation_len:u32::try_from(world.propagation.len())?,propagation:propagation_digest,body:[0;32]};
        if let Some(shared)=&self.shared {record_known(&shared.0.chronicle,&chronicle);record_known(&shared.0.propagation,&propagation);}
        (self.chronicle,self.propagation)=(chronicle,propagation);
        #[cfg(feature="memory-audit")]
        a2_sim::memory::capture(world);
        Ok(head)
    }
}
/// Restores a complete snapshot, or a checkpoint whose histories are prefixes of `chronicle`
/// and `propagation` (the run's stored histories, or a live world's that has gone on from it).
pub fn restore_snapshot(content:&Content,battle:&a2_battle::BattlePack,path:&Path,chronicle:&ChronicleLog,propagation:&PropagationHistory)->Result<World> {
    restore_snapshot_from(content,battle,path,Prefix::Borrowed(chronicle,None),PropagationPrefix::Borrowed(propagation,None))
}
/// `restore_snapshot` for a world that has gone on from the checkpoint, reusing and adding to the
/// digests of the run's history prefixes that `digests` holds.
pub fn restore_snapshot_sharing(content:&Content,battle:&a2_battle::BattlePack,path:&Path,chronicle:&ChronicleLog,propagation:&PropagationHistory,digests:&HistoryDigests)->Result<World> {
    restore_snapshot_from(content,battle,path,Prefix::Borrowed(chronicle,Some(&digests.0.chronicle)),PropagationPrefix::Borrowed(propagation,Some(&digests.0.propagation)))
}
/// `restore_snapshot` against a loaded run's histories, reusing the prefix digests its world keeps.
fn restore_run_snapshot(run:&SavedRun,path:&Path)->Result<World> {
    let world=&run.world;
    restore_snapshot_from(&run.content,&run.battle,path,Prefix::Borrowed(&world.chronicle,Some(&world.digests.chronicle)),PropagationPrefix::Borrowed(&world.propagation,Some(&world.digests.propagation)))
}
fn restore_snapshot_from(content:&Content,battle:&a2_battle::BattlePack,path:&Path,chronicle:Prefix<'_>,propagation:PropagationPrefix<'_>)->Result<World> {
    let bytes=fs::read(path)?;
    if bytes.starts_with(RETIRED_CHECKPOINT_MAGIC) {return Err(retired_checkpoint(path));}
    if !bytes.starts_with(CHECKPOINT_MAGIC) {return World::restore(content,battle,&bytes).map_err(|error|error.into());}
    restore_checkpoint_bytes(content,battle,path,chronicle,propagation,&bytes).map(|(world,_)|world)
}
fn retired_checkpoint(path:&Path)->Box<dyn std::error::Error+Send+Sync> {
    format!("checkpoint {} uses the retired A2CP layout; use the preserved executable that recorded this run",path.display()).into()
}
fn restore_shared_checkpoint(content:&Content,battle:&a2_battle::BattlePack,path:&Path,chronicle:Prefix<'_>,propagation:PropagationPrefix<'_>)->Result<(World,CheckpointDigest)> {
    let bytes=fs::read(path)?;
    if bytes.starts_with(RETIRED_CHECKPOINT_MAGIC) {return Err(retired_checkpoint(path));}
    if !bytes.starts_with(CHECKPOINT_MAGIC) {return Err(format!("saved checkpoint {} must reference the run's stored histories",path.display()).into());}
    restore_checkpoint_bytes(content,battle,path,chronicle,propagation,&bytes)
}
/// The digest of the checkpoint `bytes` hold, as its writer computed it.
fn checkpoint_digest(bytes:&[u8],body:&[u8])->CheckpointDigest {*blake3::hash(&bytes[..bytes.len()-body.len()]).as_bytes()}
fn restore_checkpoint_bytes(content:&Content,battle:&a2_battle::BattlePack,path:&Path,chronicle:Prefix<'_>,propagation:PropagationPrefix<'_>,bytes:&[u8])->Result<(World,CheckpointDigest)> {
    let (head,body):(CheckpointHead,&[u8])=postcard::take_from_bytes(&bytes[CHECKPOINT_MAGIC.len()..])?;
    let digest=checkpoint_digest(bytes,body);
    if head.save_format!=a2_sim::world::SAVE_FORMAT {return Err(format!("checkpoint save format {}, expected {}",head.save_format,a2_sim::world::SAVE_FORMAT).into());}
    if blake3::hash(body).as_bytes()!=&head.body {return Err(format!("checkpoint {} differs from its body digest",path.display()).into());}
    let (mut world,tail):(World,&[u8])=postcard::take_from_bytes(body)?;
    if !tail.is_empty() {return Err("trailing bytes in checkpoint".into());}
    if !world.chronicle.is_empty()||!world.propagation.is_empty() {return Err("checkpoint duplicates the run's stored histories".into());}
    chronicle.give(&mut world,content,head.chronicle_len,&head.chronicle,"chronicle").map_err(|error|format!("{}: {error}",path.display()))?;
    world.propagation=propagation.prefix(head.propagation_len,&head.propagation,"propagation").map_err(|error|format!("{}: {error}",path.display()))?;
    Ok((World::restore_decoded(content,battle,world)?,digest))
}
/// The latest stored week boundary preceding a minute, before final metadata exists.
pub fn preceding_day_path(root:&Path,time:SimTime)->Result<PathBuf> {
    let mut nearest=(0,root.join("snapshots/d000.bin"));
    for entry in fs::read_dir(root.join("snapshots"))? {let path=entry?.path();let Some(day)=path.file_name().and_then(|name|name.to_str()).and_then(|name|name.strip_prefix('d')).and_then(|name|name.strip_suffix(".bin")) else {continue;};let minute=day.parse::<u32>()?.checked_mul(a2_base::time::MINUTES_PER_DAY).ok_or("checkpoint time overflow")?;if minute<=time.0&&minute>nearest.0 {nearest=(minute,path);}}
    Ok(nearest.1)
}

pub fn floor_path(root: &Path, floor: u8) -> PathBuf {
    root.join(format!("snapshots/floor-{floor:02}.bin"))
}

/// Stores the world at a floor's completion and returns its entry for the run's metadata.
/// `digests` are those of the run's histories, of which the world's must be prefixes.
pub fn write_floor(root: &Path, clear: &Clear, world: &mut World, digests: &HistoryDigests) -> Result<FloorMeta> {
    let checkpoint=CheckpointWriter::sharing(digests).submit(&floor_path(root, clear.floor), world)?;
    Ok(floor_meta(clear, world, checkpoint))
}
/// The entry for the run's metadata of a floor already stored, restored against the
/// histories of `world`, a world that has gone on from it.
pub fn stored_floor_meta(root: &Path, clear: &Clear, world: &World) -> Result<FloorMeta> {
    let (floor,checkpoint)=restore_shared_checkpoint(&world.content,&world.battle,&floor_path(root,clear.floor),Prefix::Borrowed(&world.chronicle,None),PropagationPrefix::Borrowed(&world.propagation,None))?;
    Ok(floor_meta(clear, &floor, checkpoint))
}

fn floor_meta(clear: &Clear, world: &World, checkpoint: CheckpointDigest) -> FloorMeta {
    FloorMeta { floor: clear.floor, boss: world.content.bosses[clear.boss.index()].name.clone(), minute: clear.time.0, day: clear.time.day(), hash: a2_sim::world::hex(&world.hash()), checkpoint: a2_sim::world::hex(&checkpoint) }
}

pub fn read_binary<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T> {
    postcard::from_bytes(&fs::read(path)?).map_err(Into::into)
}
/// The stored propagation records, decoded as they are read: the file of a long run is many times
/// the compressed chunks it is held in. Refuses bytes after the last record.
fn read_propagation(root:&Path)->Result<PropagationHistory> {
    let path=root.join("propagation.bin");
    let read=|| -> Result<PropagationHistory> {
        let (history,(mut file,_))=postcard::from_io((std::io::BufReader::with_capacity(1<<16,fs::File::open(&path)?),&mut [0u8;64][..]))?;
        if file.read(&mut [0])?!=0 {return Err("trailing bytes".into());}
        Ok(history)
    };
    read().map_err(|error|format!("{}: {error}",path.display()).into())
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

pub fn create_release(root:&Path,release:&a2_release::LoadedRelease,world:&World)->Result<()> {
    if world.content_fp!=release.packs().content().fingerprint()||world.battle_fp!=release.packs().battle().fingerprint() {return Err("initial world does not use the retained release".into());}
    if world.telling.as_ref()!=release.packs().telling().as_ref() {return Err("initial world telling differs from the retained release".into());}
    if let Some(parent)=root.parent().filter(|parent|!parent.as_os_str().is_empty()) {fs::create_dir_all(parent)?;}
    fs::create_dir(root)?;
    fs::create_dir(root.join("snapshots"))?;
    release.write_to(&root.join("release"))?;
    write_snapshot(&root.join("snapshots/d000.bin"),world)?;
    write_inputs(&root.join("inputs.log"),&[])?;
    crate::weekly::Writer::begin(root,world)?.finish(world,&world.hash())
}

/// The closed history of a world that is running, in a file of its own beside the run. The file is the process's alone: it has no
/// name once it is open, so nothing is left of it however the run ends.
struct PageFile {file:std::sync::Mutex<PageEnd>}
struct PageEnd {file:fs::File,end:u64}
impl a2_sim::pages::PageStore for PageFile {
    fn put(&self,page:&[u8])->Option<u64> {
        let mut held=self.file.lock().expect("a page file is never poisoned");let at=held.end;
        held.file.seek(std::io::SeekFrom::Start(at)).and_then(|_|held.file.write_all(page)).ok()?;
        held.end=at.checked_add(u64::try_from(page.len()).ok()?)?;Some(at)
    }
    fn get(&self,at:u64,len:usize)->Vec<u8> {
        let mut held=self.file.lock().expect("a page file is never poisoned");let mut page=vec![0;len];
        held.file.seek(std::io::SeekFrom::Start(at)).and_then(|_|held.file.read_exact(&mut page)).expect("a page of history reads back");
        page
    }
}
/// Has `world` keep its closed history in a file of `root`'s disk in place of memory.
pub fn page_history(root:&Path,world:&mut World)->Result<()> {
    let path=root.join(format!("history.pages.{}",std::process::id()));
    let file=fs::OpenOptions::new().read(true).write(true).create_new(true).open(&path)?;
    fs::remove_file(&path)?;
    world.keep_history_in(&a2_sim::pages::Pages::new(PageFile {file:std::sync::Mutex::new(PageEnd {file,end:0})}));
    Ok(())
}

/// Writes the run's two append-only histories, which every checkpoint holds a prefix of. It
/// reads the world only, so it may run while other readers of the final world work.
/// Writes the chronicle a frame at a time to a file beside its final name and moves it into place, so no whole-history
/// buffer is built and a save that stops partway leaves no half-written history.
fn write_chronicle(root:&Path,world:&World)->Result<()> {
    let (path,partial)=(root.join("chronicle.bin"),root.join(format!("chronicle.bin.{}",std::process::id())));
    let file=std::io::BufWriter::new(fs::File::create(&partial)?);
    a2_analysis::chronicle_storage::write(world.chronicle.held(..),&world.content_fp,file)?;
    fs::rename(&partial,&path)?;Ok(())
}
fn write_propagation(root:&Path,world:&World)->Result<()> {
    let (path,partial)=(root.join("propagation.bin"),root.join(format!("propagation.bin.{}",std::process::id())));
    // Encoded straight into the file: whole, the encoding of a long run is larger than its world.
    let mut file=postcard::to_io(&world.propagation,std::io::BufWriter::new(fs::File::create(&partial)?))?;
    file.flush()?;
    fs::rename(&partial,&path)?;Ok(())
}
pub fn write_histories(root:&Path,world:&World)->Result<()> {
    std::thread::scope(|scope| {
        let propagation=scope.spawn(|| write_propagation(root,world).map_err(|error|error.to_string()));
        let chronicle=write_chronicle(root,world);
        let propagation=propagation.join().expect("propagation writer panicked");
        chronicle?;propagation?;Ok(())
    })
}

/// Returns the latest daily checkpoint in `root/snapshots/dNNN.bin` whose history prefix is
/// covered by the on-disk `chronicle.bin` and `propagation.bin`, allowing an interrupted run
/// without `meta.json` to be restored cleanly.
pub fn latest_restorable_day(root:&Path)->Result<u32> {
    let release=a2_release::inspect(&root.join("release"))?;
    // Lengths decide here; restoring the day proves its prefixes by their digests.
    let events=a2_analysis::chronicle_storage::frames(&fs::read(root.join("chronicle.bin"))?,&release.packs().content().fingerprint())?.total();
    let mut start=Vec::new();fs::File::open(root.join("propagation.bin"))?.take(16).read_to_end(&mut start)?;
    let (records,_)=PropagationHistory::stored_len(&start)?;
    let mut days=Vec::new();
    for entry in fs::read_dir(root.join("snapshots"))? {
        let name=entry?.file_name();
        let Some(text)=name.to_str() else {continue;};
        let Some(rest)=text.strip_prefix('d').and_then(|s|s.strip_suffix(".bin")) else {continue;};
        if let Ok(day)=rest.parse::<u32>() {if day>0 {days.push(day);}}
    }
    days.sort_unstable();
    for day in days.into_iter().rev() {
        let path=root.join(format!("snapshots/d{day:03}.bin"));
        if let Ok(Some(head))=read_checkpoint_head(&path)
            && usize::try_from(head.chronicle_len).ok().is_some_and(|n|n<=events)
            && u64::from(head.propagation_len)<=records {
            return Ok(day);
        }
    }
    Err("no restorable daily checkpoint found".into())
}

/// Completes a saved run whose histories are not yet written. `meta.final_hash` must be
/// `world.hash()`: the caller computes it once for the metadata and the weekly series, and it
/// is not computed again here. A run whose metadata names another hash is refused when it is loaded.
pub fn finish(root: &Path, meta: &RunMeta, world: &mut World) -> Result<()> {
    write_histories(root,world)?;
    finish_after_histories(root,meta,world,&mut CheckpointWriter::default())
}

/// Completes a saved run whose histories `write_histories` has written. The final checkpoint
/// is written by `checkpoints`, the writer that followed the run's daily checkpoints, so only
/// what the histories gained since its last one is encoded and digested, and the final world's
/// invariants are validated once, by that write. `meta.json` is written last: until it exists
/// the run does not load.
pub fn finish_after_histories(root: &Path, meta: &RunMeta, world: &mut World, checkpoints: &mut CheckpointWriter) -> Result<()> {
    let execution=ExecutionIdentity::current()?;execution.validate(&meta.code)?;
    let release=a2_release::load(&root.join("release"),&a2_release::EngineDescriptor::current())?;
    if world.content_fp!=release.packs().content().fingerprint()||world.battle_fp!=release.packs().battle().fingerprint()||world.telling.as_ref()!=release.packs().telling().as_ref() {return Err("final world does not use the retained release".into());}
    crate::weekly::read(root,world,a2_release::Digest::parse(&meta.final_hash)?.bytes())?;
    checkpoints.submit(&root.join("snapshots/final.bin"), world).map_err(|error|format!("final world: {error}"))?;
    write_inputs(&root.join("inputs.log"), &world.input_log)?;
    let binding=ReleaseBinding {format:1,release_id:release.id(),manifest_digest:release.manifest_digest(),manifest_format:release.manifest().release_format,execution,scenario:scenario(world,meta.day_cap,meta.profile.as_deref())};
    fs::write(root.join("meta.json"), serde_json::to_vec_pretty(&ArchivedRunMeta {run:meta.clone(),release:binding})?)
        .map_err(Into::into)
}

pub fn retained_meta(root:&Path)->Result<RunMeta> {
    Ok(read_archived_meta(root)?.run)
}
/// What a finished run says of itself and of the release and program that made it.
pub fn retained_binding(root:&Path)->Result<(RunMeta,ReleaseBinding)> {
    let archived=read_archived_meta(root)?;Ok((archived.run,archived.release))
}

pub fn read_retained_checkpoints<R>(root:&Path,paths:&[PathBuf],mut read:impl FnMut(&Path,&World)->Result<R>)->Result<Vec<R>> {
    let release=a2_release::inspect(&root.join("release"))?;
    let packs=release.packs();
    let chronicle=ChronicleLog::frozen(a2_analysis::chronicle_storage::decode_frames(&fs::read(root.join("chronicle.bin"))?,&packs.content().fingerprint())?);
    let propagation=read_propagation(root)?;
    let digests=HistoryDigests::default();
    paths.iter().map(|path| {
        let world=restore_snapshot_sharing(packs.content(),packs.battle(),path,&chronicle,&propagation,&digests)?
            .told_in(packs.telling().clone());
        read(path,&world)
    }).collect()
}

pub fn load(root: &Path) -> Result<SavedRun> {
    let archived=read_archived_meta(root)?;let meta=archived.run;let binding=archived.release;
    binding.execution.validate(&meta.code)?;
    let release=a2_release::inspect(&root.join("release"))?;
    if binding.format!=1||binding.release_id!=release.id()||binding.manifest_digest!=release.manifest_digest()||binding.manifest_format!=release.manifest().release_format {return Err("run release binding does not match its retained artifact".into());}
    if binding.scenario.seed!=meta.seed||binding.scenario.day_cap!=meta.day_cap||binding.scenario.profile!=meta.profile {return Err("run scenario differs from its metadata".into());}
    binding.execution.engine.check(&release.manifest().core.engine_requirement)?;
    let packs=release.packs();
    let content=packs.content().as_ref().clone();let battle=packs.battle().as_ref().clone();let text=packs.narration().as_ref().clone();
    let story=packs.story().as_ref().clone();let story_program=packs.story_program().as_ref().clone();let codex=packs.codex().as_ref().clone();let telling=packs.telling().clone();
    let chronicle=ChronicleLog::frozen(a2_analysis::chronicle_storage::decode_frames(&fs::read(root.join("chronicle.bin"))?,&content.fingerprint())?);
    let propagation=read_propagation(root)?;
    // The floors' checkpoints hold prefixes of the same histories. Digesting those prefixes on
    // the way to the whole lets one pass over each history serve the final world and every floor.
    // Only lengths are taken here; `load_floors` reads each floor and refuses one that is wrong.
    let digests=PrefixDigests::default();
    for listed in &meta.floors {
        let Ok(Some(head))=read_checkpoint_head(&floor_path(root,listed.floor)) else {continue;};
        let len=usize::try_from(head.chronicle_len)?;
        if len<=chronicle.len() {digest_prefix(chronicle.range(..len),Some(&digests.chronicle))?;}
        if usize::try_from(head.propagation_len)?<=propagation.len() {digest_propagation_prefix(&propagation,usize::try_from(head.propagation_len)?,Some(&digests.propagation))?;}
    }
    let (mut world,_) = restore_shared_checkpoint(&content, &battle, &root.join("snapshots/final.bin"),Prefix::Whole(chronicle,Some(&digests.chronicle)),PropagationPrefix::Whole(propagation,Some(&digests.propagation)))?;
    world.set_telling(telling.clone());
    if a2_sim::world::hex(&content.fingerprint()) != meta.content_fingerprint
        || world.content_fp != content.fingerprint() {
        return Err("run content fingerprint does not match stored pack".into());
    }
    if a2_sim::world::hex(&battle.fingerprint()) != meta.battle_fingerprint || world.battle_fp != battle.fingerprint() {
        return Err("run battle pack fingerprint does not match stored pack".into());
    }
    // The final world is hashed once, for the metadata and the weekly series both.
    let final_hash=world.hash();
    if world.players.len() != meta.players as usize || world.seed != meta.seed || a2_sim::world::hex(&final_hash) != meta.final_hash {
        return Err("stored final snapshot does not match run metadata".into());
    }
    if binding.scenario!=scenario(&world,meta.day_cap,meta.profile.as_deref()) {return Err("run scenario differs from its stored world".into());}
    let inputs = read_inputs(&root.join("inputs.log"))?;
    if inputs != world.input_log { return Err("input log differs from final snapshot".into()); }
    crate::weekly::read(root,&world,&final_hash)?;
    let world=SharedWorld {world:std::sync::Arc::new(world),digests:std::sync::Arc::new(digests)};
    let floors = load_floors(root, &meta, &content, &battle, &world, &telling)?;
    let recognised = match StoryLog::read(root, &code_identity()?, &meta.final_hash)? {
        Some(story_matches) => {
            for matched in &story_matches {
                if usize::from(matched.pattern) >= story.definition.patterns.len() || matched.values.len() != story_program.variables(matched.pattern).len() { return Err("story log names a pattern outside its saved story pack".into()); }
                if matched.evidence.iter().chain([&matched.completed]).any(|id| id.index() >= world.chronicle.len()) { return Err("story log references an event outside its saved chronicle".into()); }
            }
            a2_analysis::stories::Recognised::from_matches(&story_program, &world, &content, story_matches)
        }
        None => a2_analysis::stories::Recognised::of(&story_program, &world, &content)?,
    };
    let scores = root.join(DECISIONS_FILE);
    let decisions = if scores.exists() {read_binary(&scores)?} else {Vec::new()};
    Ok(SavedRun { root: root.to_owned(), meta, release:binding, content, battle, text, story, codex, story_program, recognised, world, inputs, floors, decisions })
}

/// What the story program recognised in a run, kept beside it so the next load by the same
/// build reads it instead of recognising again. A run is saved without it; a different build or
/// run finds nothing here, and loading recognises the stories again.
#[derive(Serialize,Deserialize)]
struct StoryLog {code:String,run:String,matches:Vec<a2_story::StoryMatch>}
pub const STORY_LOG_FILE:&str="story-log.bin";
impl StoryLog {
    fn read(root:&Path,code:&str,run:&str)->Result<Option<Vec<a2_story::StoryMatch>>> {
        let path=root.join(STORY_LOG_FILE);
        let bytes=match fs::read(&path) {Ok(bytes)=>bytes,Err(error) if error.kind()==std::io::ErrorKind::NotFound=>return Ok(None),Err(error)=>return Err(format!("{} could not be read: {error}",path.display()).into())};
        let kept:Self=postcard::from_bytes(&bytes).map_err(|error|format!("{} is damaged ({error}); delete it and it is made again",path.display()))?;
        Ok((kept.code==code&&kept.run==run).then_some(kept.matches))
    }
}
/// Keeps what a loaded run's stories are beside it, unless the same build already kept them for
/// this run: `story-log.bin` for the next load and `observations.json` for a person to read.
pub fn keep_stories(saved:&SavedRun,observations:impl FnOnce()->Result<Vec<u8>>)->Result<()> {
    if StoryLog::read(&saved.root,&code_identity()?,&saved.meta.final_hash)?.is_some() {return Ok(());}
    write_stories(&saved.root,&saved.meta.final_hash,&saved.recognised.matches,&observations()?)
}
/// Writes the stories recognised in the run whose final hash is `run`, bound to this build.
pub fn write_stories(root:&Path,run:&str,matches:&[a2_story::StoryMatch],observations:&[u8])->Result<()> {
    let kept=StoryLog {code:code_identity()?,run:run.to_owned(),matches:matches.to_vec()};
    let (path,partial)=(root.join(STORY_LOG_FILE),root.join(format!("{STORY_LOG_FILE}.{}",std::process::id())));
    fs::write(&partial,encode(&kept)?).and_then(|()|fs::rename(&partial,&path)).map_err(|error|format!("{} could not be written: {error}",path.display()))?;
    fs::write(root.join("observations.json"),observations)?;
    Ok(())
}

/// Each listed floor's stored world, required to be the state the metadata names: of this
/// run, at that minute, stored by the checkpoint it names (so with that hash), ending on that
/// floor's clear and holding a prefix of the run's inputs. The final world must list the same
/// completions; the one it may add is a clear in a minute the run was saved inside, which has
/// no settled state yet.
fn load_floors(root: &Path, meta: &RunMeta, content: &Content, battle: &a2_battle::BattlePack, world: &SharedWorld, telling: &std::sync::Arc<a2_content::telling::TellingPack>) -> Result<Vec<FloorSnapshot>> {
    let mut stored = Vec::with_capacity(meta.floors.len());
    for listed in &meta.floors {
        let mismatch = |what: &str| format!("stored snapshot of floor {} {what}", listed.floor);
        let (mut snapshot,checkpoint) = restore_shared_checkpoint(content, battle, &floor_path(root, listed.floor),Prefix::Borrowed(&world.chronicle,Some(&world.digests.chronicle)),PropagationPrefix::Borrowed(&world.propagation,Some(&world.digests.propagation)))
            .map_err(|error| mismatch(&format!("cannot be restored: {error}")))?;
        snapshot.set_telling(telling.clone());
        if snapshot.content_fp != world.content_fp || snapshot.seed != meta.seed || snapshot.players.len() != meta.players as usize
            || snapshot.time.0 != listed.minute || a2_sim::world::hex(&checkpoint) != listed.checkpoint {
            return Err(mismatch("does not match run metadata").into());
        }
        let Some(clear) = floors::clears(&snapshot, content).last().copied().filter(|clear| clear.floor == listed.floor && clear.time == snapshot.time) else {
            return Err(mismatch("is not the world at that floor's completion").into());
        };
        if !world.input_log.starts_with(&snapshot.input_log) { return Err(mismatch("holds inputs the run does not").into()); }
        stored.push(FloorSnapshot { floor: clear.floor, boss: clear.boss, time: clear.time, world: snapshot.into() });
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

/// Snapshot names encode their simulation minute; only the selected checkpoint is decoded.
fn snapshot_paths(run: &SavedRun) -> Result<Vec<(SimTime, PathBuf)>> {
    let mut paths = vec![(run.world.time, run.root.join("snapshots/final.bin"))];
    for entry in fs::read_dir(run.root.join("snapshots"))? {
        let path = entry?.path();
        let Some(name) = path.file_name().and_then(|name|name.to_str()) else {continue;};
        if let Some(day) = name.strip_prefix('d').and_then(|name|name.strip_suffix(".bin")) {
            let day: u32 = day.parse()?;
            paths.push((SimTime(day.checked_mul(a2_base::time::MINUTES_PER_DAY).ok_or("snapshot day exceeds time range")?), path));
        }
    }
    paths.extend(run.meta.floors.iter().map(|floor|(SimTime(floor.minute), floor_path(&run.root,floor.floor))));
    paths.sort_by(|a,b|a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    Ok(paths)
}
fn restore_checkpoint(run: &SavedRun, time: SimTime, path: &Path) -> Result<World> {
    let world = restore_run_snapshot(run,path)?.told_in(run.world.telling.clone());
    if world.time != time || world.seed != run.meta.seed || !run.inputs.starts_with(&world.input_log) {
        return Err(format!("checkpoint {} does not belong to its recorded minute and run",path.display()).into());
    }
    Ok(world)
}
/// The first stored checkpoint at or after `time`, before the final state.
pub fn following_snapshot(run: &SavedRun, time: SimTime) -> Result<Option<World>> {
    snapshot_paths(run)?.into_iter().find(|(at,_)|*at>=time&&*at<run.world.time)
        .map(|(at,path)|restore_checkpoint(run,at,&path)).transpose()
}
/// A saved run's checkpoint at the end of `day`, restored under this build from the run's own
/// release packs and histories, for timing what follows it. The run's code identity is not
/// checked, so the world may go on differently from the recorded run; nothing is saved.
pub fn restore_day_for_timing(root:&Path,day:u32)->Result<World> {
    restore_for_timing(root,&root.join(format!("snapshots/d{day:03}.bin")))
}

pub fn restore_floor_for_timing(root:&Path,floor:u8)->Result<World> {
    restore_for_timing(root,&floor_path(root,floor))
}

fn restore_for_timing(root:&Path,path:&Path)->Result<World> {
    let release=a2_release::inspect(&root.join("release"))?;
    let packs=release.packs();
    let chronicle=ChronicleLog::frozen(a2_analysis::chronicle_storage::decode_frames(&fs::read(root.join("chronicle.bin"))?,&packs.content().fingerprint())?);
    let propagation=read_propagation(root)?;
    let world=restore_snapshot_from(packs.content(),packs.battle(),path,Prefix::Borrowed(&chronicle,None),PropagationPrefix::Borrowed(&propagation,None))?;
    Ok(world.told_in(packs.telling().clone()))
}
/// `restore_day_for_timing` for a world that is only run on. Its chronicle is held as a run holds its own: every event is
/// there and `held` reads it, but an old one of a common kind is not resident, so `iter`, `get` and indexing pass over it.
/// The histories are read no further than the checkpoint, and never held whole.
pub fn restore_day_to_run(root:&Path,day:u32)->Result<World> {restore_to_run(root,&root.join(format!("snapshots/d{day:03}.bin")))}
/// The world a finished run ended with, as `restore_day_to_run` gives a day.
pub fn restore_final_to_run(root:&Path)->Result<World> {restore_to_run(root,&root.join("snapshots/final.bin"))}
pub fn restore_floor_to_run(root:&Path,floor:u8)->Result<World> {restore_to_run(root,&floor_path(root,floor))}
fn restore_to_run(root:&Path,path:&Path)->Result<World> {
    let release=a2_release::inspect(&root.join("release"))?;
    let packs=release.packs();
    let world=restore_snapshot_from(packs.content(),packs.battle(),path,Prefix::Stored(&fs::read(root.join("chronicle.bin"))?),PropagationPrefix::Stored(fs::File::open(root.join("propagation.bin"))?))?;
    Ok(world.told_in(packs.telling().clone()))
}
pub fn nearest_snapshot(run: &SavedRun, time: SimTime) -> Result<World> {
    let (at,path)=snapshot_paths(run)?.into_iter().rev().find(|(at,_)|*at<=time)
        .ok_or_else(||format!("no snapshot precedes minute {}",time.0))?;
    restore_checkpoint(run,at,&path)
}
/// Persist exact week boundaries; the final state is stored separately even for a partial week.
pub fn weekly_snapshot_due(day: u32, world: &World) -> bool {
    day % 7 == 0 && day.checked_mul(a2_base::time::MINUTES_PER_DAY)==Some(world.time.0) && world.ended.is_none()
}

/// Persist exact day boundaries for saved observation; partial days use the final state.
pub fn daily_snapshot_due(day:u32,world:&World)->bool {
    day>0&&day.checked_mul(a2_base::time::MINUTES_PER_DAY)==Some(world.time.0)&&world.ended.is_none()
}

/// The exact day boundary a run stored, without advancing or replaying it. Day numbers
/// are snapshot suffixes: the initial state is 0, and day 1 is minute 1440.
pub fn saved_day(run:&SavedRun,day:u32)->Result<World> {
    let (minute,path)=saved_day_path(run,day)?;
    let world=restore_run_snapshot(run,&path).map_err(|error|format!("saved snapshot for day {day}: {error}"))?;
    check_saved_day(run,day,minute,&world)?;
    Ok(world)
}
/// The minute of a stored day boundary and its existing file.
fn saved_day_path(run:&SavedRun,day:u32)->Result<(u32,PathBuf)> {
    let minute=day.checked_mul(a2_base::time::MINUTES_PER_DAY).ok_or("saved day exceeds simulation time range")?;
    if minute>run.world.time.0 {return Err(format!("requested saved day {day} follows the end of the recorded run at minute {}",run.world.time.0).into());}
    let path=run.root.join(format!("snapshots/d{day:03}.bin"));
    let _=fs::metadata(&path).map_err(|error|if error.kind()==std::io::ErrorKind::NotFound {format!("saved snapshot for day {day} is missing: {}",path.display())} else {format!("cannot read saved snapshot for day {day}: {error}")})?;
    Ok((minute,path))
}
/// That a state read for a day boundary is that day's of this run.
fn check_saved_day(run:&SavedRun,day:u32,minute:u32,world:&World)->Result<()> {
    if world.time.0!=minute {return Err(format!("saved snapshot for day {day} is at minute {}, expected {minute}",world.time.0).into());}
    if world.seed!=run.meta.seed||world.players.len()!=usize::try_from(run.meta.players)?||!run.inputs.starts_with(&world.input_log)||world.input_log.last().is_some_and(|input|input.time>world.time) {return Err(format!("saved snapshot for day {day} belongs to another run").into());}
    Ok(())
}

/// Reads the states a run stored for several day boundaries, each handed to `read`, for
/// figures of the live state alone: purses, the ledger, prices and what people hold. The
/// result is in the order of `days`, and the first day (in that order) that cannot be read
/// is the error.
///
/// A state read here is never a replay starting point and never leaves this function, so it
/// skips what only a restore needs. Its checkpoint is checked as a restore checks it: the body
/// digest, both histories' prefix digests against the run's stored histories, its minute,
/// seed, population and inputs. But the world `read` sees has an empty chronicle and
/// propagation, its content is the run's own already-bound pack rather than a fresh one, and
/// its invariants are not validated again: the run validated this state before writing it,
/// and the body digest shows these are the bytes it wrote. A day stored as a complete
/// snapshot rather than a checkpoint (the initial state) takes the full restore.
///
/// The prefix digests are checked first, one day after another, so the run's histories are
/// digested once however many days there are; the bodies are then decoded side by side.
pub fn read_saved_days<R:Send>(run:&SavedRun,days:&[u32],read:impl Fn(&World)->R+Sync)->Result<Vec<R>> {
    let world=&run.world;
    let mut stored=Vec::with_capacity(days.len());
    for &day in days {
        let (minute,path)=saved_day_path(run,day)?;
        let head=read_checkpoint_head(&path).map_err(|error|format!("saved snapshot for day {day}: {error}"))?;
        if let Some(head)=&head {
            let what=|error:Box<dyn std::error::Error+Send+Sync>|format!("saved snapshot for day {day}: {}: {error}",path.display());
            check_prefix(&world.chronicle,Some(&world.digests.chronicle),usize::try_from(head.chronicle_len)?,&head.chronicle,"chronicle").map_err(what)?;
            check_propagation_prefix(&world.propagation,Some(&world.digests.propagation),usize::try_from(head.propagation_len)?,&head.propagation,"propagation").map_err(what)?;
        }
        stored.push((day,minute,path,head));
    }
    let results=a2_base::native_parallel::map(&stored,|(day,minute,path,head)|->std::result::Result<R,String> {
        let Some(head)=head else {return saved_day(run,*day).map(|world|read(&world)).map_err(|error|error.to_string());};
        let day_state=decode_checked_body(run,path,head).map_err(|error|format!("saved snapshot for day {day}: {}: {error}",path.display()))?;
        check_saved_day(run,*day,*minute,&day_state).map_err(|error|error.to_string())?;
        Ok(read(&day_state))
    });
    results.into_iter().map(|result|result.map_err(Into::into)).collect()
}
/// The head of a stored checkpoint, or none when the file is a complete snapshot.
fn read_checkpoint_head(path:&Path)->Result<Option<CheckpointHead>> {
    // A head is a few varints and three digests; this bound leaves it room to spare.
    const HEAD_BOUND:u64=256;
    let mut bytes=Vec::new();
    fs::File::open(path)?.take(HEAD_BOUND).read_to_end(&mut bytes)?;
    if bytes.starts_with(RETIRED_CHECKPOINT_MAGIC) {return Err(retired_checkpoint(path));}
    if !bytes.starts_with(CHECKPOINT_MAGIC) {return Ok(None);}
    let (head,_):(CheckpointHead,&[u8])=postcard::take_from_bytes(&bytes[CHECKPOINT_MAGIC.len()..])?;
    Ok(Some(head))
}
/// A checkpoint's body under the head whose history prefixes were already checked, decoded and
/// bound to the run's packs, without its histories and without validating its invariants again.
fn decode_checked_body(run:&SavedRun,path:&Path,checked:&CheckpointHead)->Result<World> {
    let bytes=fs::read(path)?;
    let (head,body):(CheckpointHead,&[u8])=postcard::take_from_bytes(bytes.strip_prefix(CHECKPOINT_MAGIC).ok_or("checkpoint changed while it was read")?)?;
    if &head!=checked {return Err("checkpoint changed while it was read".into());}
    if head.save_format!=a2_sim::world::SAVE_FORMAT {return Err(format!("checkpoint save format {}, expected {}",head.save_format,a2_sim::world::SAVE_FORMAT).into());}
    if blake3::hash(body).as_bytes()!=&head.body {return Err("checkpoint differs from its body digest".into());}
    let (mut world,tail):(World,&[u8])=postcard::take_from_bytes(body)?;
    if !tail.is_empty() {return Err("trailing bytes in checkpoint".into());}
    if !world.chronicle.is_empty()||!world.propagation.is_empty() {return Err("checkpoint duplicates the run's stored histories".into());}
    if world.content_fp!=run.world.content_fp {return Err("snapshot content fingerprint differs".into());}
    if world.battle_fp!=run.world.battle_fp {return Err("snapshot battle pack fingerprint differs".into());}
    world.content=std::sync::Arc::clone(&run.world.content);world.battle=std::sync::Arc::clone(&run.world.battle);world.telling=run.world.telling.clone();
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
        let meta=RunMeta {format:14,seed:0,content_fingerprint:String::new(),battle_fingerprint:String::new(),code:String::new(),players:0,day_cap:0,end_reason:String::new(),final_hash:String::new(),elapsed_micros:0,profile:None,floors:Vec::new()};
        for format in [14,17,18] {
            let meta=RunMeta {format,..meta.clone()};
            fs::write(root.join("meta.json"),serde_json::to_vec(&meta).unwrap()).unwrap();
            let error=load(&root).err().expect("old run formats must fail before opening packs");
            assert_eq!(error.to_string(),format!("run format {format}, expected {RUN_FORMAT}; use the preserved executable that recorded this run"));
        }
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

    #[test]
    fn daily_checkpoints_preserve_state_and_require_an_exact_live_boundary() {
        let content=Content::empty("daily checkpoint");let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);
        assert!(!daily_snapshot_due(0,&world));
        for day in [1,2,7,14,30] {
            world.time=SimTime(day*1440);
            assert!(daily_snapshot_due(day,&world));assert!(!daily_snapshot_due(day+1,&world));
        }
        let root=std::env::temp_dir().join(format!("a2-daily-checkpoint-{}",std::process::id()));fs::create_dir_all(&root).unwrap();
        let before=world.hash();write_checkpoint(&root.join("d030.bin"),&mut world).unwrap();
        assert_eq!(world.hash(),before);
        assert_eq!(restore_snapshot(&content,&world.battle,&root.join("d030.bin"),&world.chronicle,&world.propagation).unwrap().hash(),before);
        world.time=SimTime(30*1440-1);assert!(!daily_snapshot_due(30,&world));
        world.time=SimTime(30*1440);world.ended=Some(a2_sim::state::EndReason::AllDead);assert!(!daily_snapshot_due(30,&world));
        assert!(!daily_snapshot_due(u32::MAX,&world));fs::remove_dir_all(root).unwrap();
    }

    /// A small peopled world written through one writer at three day boundaries, as a run
    /// writes them: each checkpoint's path, its world's hash and its histories' lengths.
    fn peopled_checkpoints(name:&str)->(PathBuf,Content,World,Vec<(PathBuf,[u8;32],usize,usize)>) {
        let packs=crate::test_support::first_floor();let mut content=packs.content.clone();content.population.count=6;content.resolve_runtime().unwrap();
        let mut world=World::new(&content,&packs.battle,3);
        let root=std::env::temp_dir().join(format!("a2-shared-history-{name}-{}",std::process::id()));let _=fs::remove_dir_all(&root);fs::create_dir_all(&root).unwrap();
        let mut writer=CheckpointWriter::default();let mut days=Vec::new();
        for day in 1..=3 {
            world.run_until(SimTime(day*1440));let path=root.join(format!("d{day:03}.bin"));
            writer.submit(&path,&mut world).unwrap();
            days.push((path,world.hash(),world.chronicle.len(),world.propagation.len()));
        }
        assert!(days[0].2<days[2].2&&days[0].3<days[2].3,"the fixture's histories grow between checkpoints");
        (root,content,world,days)
    }
    #[test]
    fn a_world_that_keeps_its_history_in_a_file_is_the_same_world_and_leaves_no_file() {
        let (root,_,mut world,_)=peopled_checkpoints("paged");
        // A closed stretch of each kind: the fixture is too small to close one itself.
        while world.propagation.len()<5000 {let record=world.propagation.get(world.propagation.len()/2).unwrap();world.propagation.push(record);}
        let upto=world.chronicle.len()/2;world.chronicle.seal(upto,|_|false);
        let mut paged=world.clone();let (hash,held)=(world.hash(),(world.chronicle.sealed_bytes(),world.propagation.allocation_bytes()));
        page_history(&root,&mut paged).unwrap();
        assert!(held.0>0&&paged.chronicle.sealed_bytes()==0&&paged.propagation.allocation_bytes()<held.1);
        assert!(fs::read_dir(&root).unwrap().all(|entry|!entry.unwrap().file_name().to_str().unwrap().contains("pages")),"nothing is left to clear up");
        assert_eq!((paged.hash(),paged.snapshot()),(hash,world.snapshot()));
        let copy=paged.clone();drop(paged);
        assert_eq!(copy.hash(),hash,"a copy goes on reading the file");
        write_histories(&root,&copy).unwrap();
        let _=fs::remove_dir_all(&root);
    }
    #[test]
    fn checkpoints_keep_histories_out_and_restore_the_exact_world_from_the_run_histories() {
        let (root,content,world,days)=peopled_checkpoints("round-trip");let battle=&crate::test_support::first_floor().battle;
        for (path,hash,chronicle_len,propagation_len) in &days {
            let bytes=fs::read(path).unwrap();assert!(bytes.starts_with(CHECKPOINT_MAGIC));
            let (head,body):(CheckpointHead,&[u8])=postcard::take_from_bytes(&bytes[CHECKPOINT_MAGIC.len()..]).unwrap();
            assert_eq!((head.chronicle_len as usize,head.propagation_len as usize),(*chronicle_len,*propagation_len));
            let stored:World=postcard::from_bytes(body).unwrap();
            assert!(stored.chronicle.is_empty()&&stored.propagation.is_empty(),"a checkpoint stores neither history");
            // The writer's digests were fed day by day; the reader digests the whole prefix at once.
            let restored=restore_snapshot(&content,battle,path,&world.chronicle,&world.propagation).unwrap();
            assert_eq!(restored.hash(),*hash);
        }
        let mut replayed=restore_snapshot(&content,battle,&days[0].0,&world.chronicle,&world.propagation).unwrap();
        replayed.run_until(world.time);
        assert_eq!(replayed.hash(),world.hash(),"replay from a checkpoint arrives where the run did");
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn a_shared_worlds_prefix_digests_match_fresh_ones_in_any_order_and_are_dropped_on_mutation() {
        let (root,_,world,days)=peopled_checkpoints("known-digests");
        let heads:Vec<CheckpointHead>=days.iter().map(|(path,..)|postcard::take_from_bytes(&fs::read(path).unwrap()[CHECKPOINT_MAGIC.len()..]).unwrap().0).collect();
        let mut shared=SharedWorld::from(world);
        for index in [1,2,0,2] {
            let head=&heads[index];
            let restored=Prefix::Borrowed(&shared.chronicle,Some(&shared.digests.chronicle)).prefix(head.chronicle_len,&head.chronicle,"chronicle").unwrap();
            assert_eq!(restored.len(),days[index].2);
            let mut wrong=head.propagation;wrong[0]^=1;
            assert!(PropagationPrefix::Borrowed(&shared.propagation,Some(&shared.digests.propagation)).prefix(head.propagation_len,&wrong,"propagation").is_err(),"a known length does not vouch for another digest");
        }
        assert_eq!(shared.digests.chronicle.lock().unwrap().keys().copied().collect::<Vec<_>>(),days.iter().map(|day|day.2).collect::<Vec<_>>());
        shared.chronicle[0].value+=1;
        assert!(shared.digests.chronicle.lock().unwrap().is_empty(),"digests of the world before a change are dropped");
        assert!(Prefix::Borrowed(&shared.chronicle,Some(&shared.digests.chronicle)).prefix(heads[0].chronicle_len,&heads[0].chronicle,"chronicle").is_err());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn a_writer_sharing_digests_writes_the_bytes_a_fresh_writer_would() {
        let packs=crate::test_support::first_floor();let mut content=packs.content.clone();content.population.count=6;content.resolve_runtime().unwrap();
        let mut world=World::new(&content,&packs.battle,3);
        let root=std::env::temp_dir().join(format!("a2-shared-writer-{}",std::process::id()));let _=fs::remove_dir_all(&root);fs::create_dir_all(&root).unwrap();
        let shared=HistoryDigests::default();let mut daily=CheckpointWriter::sharing(&shared);
        world.run_until(SimTime(1440));daily.submit(&root.join("d001.bin"),&mut world).unwrap();
        // A mid-day moment, as a floor's fall is, written by a writer of its own that starts from the day's digests.
        world.run_until(SimTime(1440+500));
        let shared_digest=CheckpointWriter::sharing(&shared).submit(&root.join("shared.bin"),&mut world).unwrap();
        let fresh_digest=write_checkpoint(&root.join("fresh.bin"),&mut world).unwrap();
        assert_eq!(shared_digest,fresh_digest);
        assert_eq!(fs::read(root.join("shared.bin")).unwrap(),fs::read(root.join("fresh.bin")).unwrap());
        // The day's own writer goes on from its last checkpoint to the same bytes too.
        daily.submit(&root.join("daily.bin"),&mut world).unwrap();
        assert_eq!(fs::read(root.join("daily.bin")).unwrap(),fs::read(root.join("fresh.bin")).unwrap());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn checkpoints_refuse_altered_histories_bodies_and_the_retired_layout() {
        let (root,content,mut world,days)=peopled_checkpoints("tampering");let battle=&crate::test_support::first_floor().battle;
        let (path,_,chronicle_len,propagation_len)=&days[1];
        let restore=|chronicle:&ChronicleLog,propagation:&PropagationHistory|restore_snapshot(&content,battle,path,chronicle,propagation).err().expect("refused").to_string();
        let mut propagation:PropagationHistory=world.propagation.iter().collect();let mut altered:Vec<_>=propagation.iter().collect();altered[propagation_len-1].value+=1;propagation=altered.into_iter().collect();
        assert!(restore(&world.chronicle,&propagation).contains("propagation prefix differs from the stored history"));
        let mut chronicle=world.chronicle.clone();chronicle[0].value+=1;
        assert!(restore(&chronicle,&world.propagation).contains("chronicle prefix differs from the stored history"));
        assert!(restore(&world.chronicle.range(..chronicle_len-1).cloned().collect::<ChronicleLog>(),&world.propagation).contains("chronicle prefix exceeds the stored history"));
        let original=fs::read(path).unwrap();
        let mut flipped=original.clone();*flipped.last_mut().unwrap()^=1;fs::write(path,&flipped).unwrap();
        assert!(restore(&world.chronicle,&world.propagation).contains("body digest"));
        let mut retired=original.clone();retired[..4].copy_from_slice(RETIRED_CHECKPOINT_MAGIC);fs::write(path,&retired).unwrap();
        assert!(restore(&world.chronicle,&world.propagation).contains("retired A2CP layout"));
        // A writer follows one append-only world; a history that shrinks is refused and the world is left whole.
        let mut writer=CheckpointWriter::default();writer.submit(&root.join("again.bin"),&mut world).unwrap();
        world.propagation=world.propagation.prefix(world.propagation.len()-1).unwrap();let before=world.snapshot();
        assert!(writer.submit(&root.join("shrunk.bin"),&mut world).err().unwrap().to_string().contains("shrank"));
        assert_eq!(world.snapshot(),before);assert!(!root.join("shrunk.bin").exists());
        fs::remove_dir_all(root).unwrap();
    }

    fn day_fixture(name:&str)->SavedRun {
        let root=std::env::temp_dir().join(format!("a2-saved-day-{name}-{}",std::process::id()));
        let release=crate::test_support::quiet_release();let content=release.packs().content();
        let mut world=World::new_shared(content.clone(),release.packs().battle().clone(),19).told_in(release.packs().telling().clone());
        create_release(&root,release,&world).unwrap();
        let mut weekly=crate::weekly::Writer::resume(&root,&world).unwrap();
        world.run_until(SimTime(1440));world.next_episode=7;
        write_snapshot(&root.join("snapshots/d001.bin"),&world).unwrap();
        world.run_until(SimTime(4320));
        let meta=RunMeta {format:RUN_FORMAT,seed:19,content_fingerprint:a2_sim::world::hex(&content.fingerprint()),battle_fingerprint:a2_sim::world::hex(&world.battle_fp),code:code_identity().unwrap(),players:0,day_cap:3,end_reason:"day-cap".into(),final_hash:a2_sim::world::hex(&world.hash()),elapsed_micros:0,profile:None,floors:Vec::new()};
        weekly.checkpoint(&world,&world.hash()).unwrap();
        finish(&root,&meta,&mut world).unwrap();load(&root).unwrap()
    }
    #[test]
    fn run_binding_is_required_strict_and_matches_the_retained_release() {
        let saved=day_fixture("binding-errors");let path=saved.root.join("meta.json");let bytes=fs::read(&path).unwrap();
        let original:serde_json::Value=serde_json::from_slice(&bytes).unwrap();
        let mut missing=original.clone();missing.as_object_mut().unwrap().remove("release");fs::write(&path,serde_json::to_vec(&missing).unwrap()).unwrap();
        assert!(load(&saved.root).err().unwrap().to_string().contains("release"));
        for (field,value) in [("release_id",a2_release::Digest::of(b"another release").hex().into()),("manifest_digest",a2_release::Digest::of(b"another manifest").hex().into()),("format",2.into()),("manifest_format",2.into())] {
            let mut changed=original.clone();changed["release"][field]=value;fs::write(&path,serde_json::to_vec(&changed).unwrap()).unwrap();
            assert!(load(&saved.root).err().unwrap().to_string().contains("release binding"));
        }
        let mut scenario=original.clone();scenario["release"]["scenario"]["seed"]=20.into();fs::write(&path,serde_json::to_vec(&scenario).unwrap()).unwrap();
        assert!(load(&saved.root).err().unwrap().to_string().contains("scenario"));
        let mut unknown=original.clone();unknown["unknown"]=true.into();fs::write(&path,serde_json::to_vec(&unknown).unwrap()).unwrap();
        assert!(load(&saved.root).err().unwrap().to_string().contains("unknown run metadata field"));
        let json=String::from_utf8(bytes.clone()).unwrap();let duplicate=json.replacen("{",&format!("{{\"format\":{RUN_FORMAT},"),1);fs::write(&path,duplicate).unwrap();
        assert!(load(&saved.root).err().unwrap().to_string().contains("duplicate"));
        fs::write(&path,bytes).unwrap();assert_eq!(load(&saved.root).unwrap().release,saved.release);
        fs::remove_dir_all(saved.root).unwrap();
    }

    #[test]
    fn executable_identity_is_consistent_without_requiring_the_current_binary() {
        let saved=day_fixture("executable-identity");let path=saved.root.join("meta.json");let original=fs::read(&path).unwrap();
        let features=&saved.release.execution.features;
        assert_eq!(features.iter().any(|f|f=="presentation"),cfg!(feature="presentation"));
        let mut other_build=saved.release.execution.clone();
        other_build.features=vec!["authoring".into(),"presentation".into()];
        other_build.validate(&saved.meta.code).unwrap();
        let recorded:serde_json::Value=serde_json::from_slice(&original).unwrap();
        let other=a2_release::Digest::of(b"another preserved executable");
        let mut wrong_meta=saved.meta.clone();wrong_meta.code=other.hex();let mut world=saved.world.clone();
        let snapshot_before=fs::read(saved.root.join("snapshots/final.bin")).unwrap();
        assert!(finish(&saved.root,&wrong_meta,&mut world).err().unwrap().to_string().contains("executable"));
        assert_eq!(fs::read(&path).unwrap(),original);assert_eq!(fs::read(saved.root.join("snapshots/final.bin")).unwrap(),snapshot_before);
        for field in ["code","executable_digest"] {
            let mut changed=recorded.clone();
            if field=="code" {changed["code"]=other.hex().into();} else {changed["release"]["execution"][field]=other.hex().into();}
            fs::write(&path,serde_json::to_vec(&changed).unwrap()).unwrap();
            assert!(load(&saved.root).err().unwrap().to_string().contains("executable"));
        }
        for features in [vec!["unknown-feature"],vec!["authoring","authoring"],vec!["memory-audit","authoring"]] {
            let mut changed=recorded.clone();changed["release"]["execution"]["features"]=serde_json::to_value(features).unwrap();
            fs::write(&path,serde_json::to_vec(&changed).unwrap()).unwrap();
            assert!(load(&saved.root).err().unwrap().to_string().contains("features"));
        }
        let mut changed=recorded;changed["code"]=other.hex().into();changed["release"]["execution"]["executable_digest"]=other.hex().into();
        fs::write(&path,serde_json::to_vec(&changed).unwrap()).unwrap();
        let inspected=load(&saved.root).unwrap();assert_eq!(inspected.release.execution.executable_digest,other);
        assert_ne!(inspected.meta.code,code_identity().unwrap());assert_eq!(inspected.world.hash(),saved.world.hash());
        require_execution(&inspected).unwrap();
        #[cfg(feature="presentation")]
        assert!(!crate::report::render(&inspected).is_empty());
        fs::remove_dir_all(saved.root).unwrap();
    }
    #[test]
    fn compatible_forensic_reads_do_not_authorize_a_different_engine_to_replay() {
        let saved=day_fixture("forensic-engine");let path=saved.root.join("release/release.json");
        let mut manifest:a2_release::ReleaseManifest=serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        let other_engine=a2_release::Digest::of(b"another engine");manifest.core.engine_requirement.semantics_source_id=other_engine;
        let inputs_path=saved.root.join("release/build-inputs.json");let mut inputs:a2_release::BuildInputs=serde_json::from_slice(&fs::read(&inputs_path).unwrap()).unwrap();
        inputs.producer.semantics_source_id=other_engine;let inputs_bytes=a2_release::canonical_json(&inputs).unwrap();fs::write(inputs_path,&inputs_bytes).unwrap();
        manifest.core.origin.recipe_digest=inputs.identity().unwrap();
        let entry=manifest.core.entries.iter_mut().find(|entry|entry.role==a2_release::PayloadRole::BuildInputs).unwrap();entry.blake3=a2_release::Digest::of(&inputs_bytes);entry.length_decimal=inputs_bytes.len().to_string();
        manifest.release_id=manifest.core.identity().unwrap();
        let manifest_bytes=a2_release::canonical_json(&manifest).unwrap();fs::write(&path,&manifest_bytes).unwrap();
        let meta_path=saved.root.join("meta.json");let mut archived:ArchivedRunMeta=serde_json::from_slice(&fs::read(&meta_path).unwrap()).unwrap();
        archived.release.release_id=manifest.release_id;archived.release.manifest_digest=a2_release::Digest::of(&manifest_bytes);archived.release.execution.engine=manifest.core.engine_requirement;
        fs::write(&meta_path,serde_json::to_vec(&archived).unwrap()).unwrap();
        let inspected=load(&saved.root).unwrap();assert_eq!(inspected.world.hash(),saved.world.hash());
        assert!(require_execution(&inspected).err().unwrap().to_string().contains("engine"));
        #[cfg(feature="presentation")]
        assert!(!crate::report::render(&inspected).is_empty());
        fs::remove_dir_all(saved.root).unwrap();
    }

    #[test]
    fn invalid_world_is_rejected_before_a_snapshot_or_checkpoint_is_written() {
        let saved=day_fixture("invalid-writer");let mut world=saved.world.clone();
        world.money_sources=world.money_sources.checked_add(1).unwrap();
        let snapshot=saved.root.join("invalid.bin");let checkpoint=saved.root.join("invalid-checkpoint.bin");
        assert!(write_snapshot(&snapshot,&world).is_err());assert!(!snapshot.exists());
        let before=world.snapshot();assert!(write_checkpoint(&checkpoint,&mut world).is_err());assert!(!checkpoint.exists());
        assert_eq!(world.snapshot(),before);
        fs::remove_dir_all(saved.root).unwrap();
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
    fn reading_saved_days_sees_the_stored_live_state_and_refuses_what_a_restore_refuses() {
        let saved=day_fixture("read-days");
        // Store day 1 as a run stores its days: a checkpoint against the run's histories.
        let path=saved.root.join("snapshots/d001.bin");
        let mut restored=saved_day(&saved,1).unwrap();write_checkpoint(&path,&mut restored).unwrap();
        let body=|world:&World|{let mut world=world.clone();world.chronicle.clear();world.propagation.clear();world.snapshot()};
        let read=read_saved_days(&saved,&[0,1],|world|(world.time,world.chronicle.len(),body(world),a2_analysis::economy::economy(world,&saved.content))).unwrap();
        assert_eq!(read.iter().map(|(time,..)|*time).collect::<Vec<_>>(),[SimTime::ZERO,SimTime(1440)]);
        assert_eq!(read[1].1,0,"a checkpoint's histories are not attached");
        assert_eq!(read[1].2,body(&restored),"everything but the histories is the stored state");
        assert_eq!(read[1].3,a2_analysis::economy::economy(&restored,&saved.content));
        assert_eq!(read[0].2,body(&saved_day(&saved,0).unwrap()),"a complete snapshot takes the full restore");
        let error=|saved:&SavedRun|read_saved_days(saved,&[1],|_|()).err().expect("refused").to_string();
        // A body that is not the one its head names, and histories that are not the run's.
        let original=fs::read(&path).unwrap();
        let mut flipped=original.clone();*flipped.last_mut().unwrap()^=1;fs::write(&path,&flipped).unwrap();
        assert!(error(&saved).contains("body digest"));
        let (mut head,body):(CheckpointHead,&[u8])=postcard::take_from_bytes(&original[CHECKPOINT_MAGIC.len()..]).unwrap();
        head.chronicle[0]^=1;
        let mut altered=postcard::to_extend(&head,CHECKPOINT_MAGIC.to_vec()).unwrap();altered.extend_from_slice(body);fs::write(&path,&altered).unwrap();
        assert!(error(&saved).contains("chronicle prefix differs from the stored history"));
        // A state of another run is refused as `saved_day` refuses it.
        let mut foreign=restored.clone();foreign.seed=20;write_checkpoint(&path,&mut foreign).unwrap();
        assert!(error(&saved).contains("belongs to another run"));
        assert!(read_saved_days(&saved,&[2],|_|()).err().unwrap().to_string().contains("missing"));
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
        let release=crate::test_support::quiet_release();let content=release.packs().content();
        let mut world=World::new_shared(content.clone(),release.packs().battle().clone(),19).told_in(release.packs().telling().clone());
        create_release(&root,release,&world).unwrap();
        let mut weekly=crate::weekly::Writer::resume(&root,&world).unwrap();
        world.run_until(SimTime(1440));
        let meta = RunMeta {format: RUN_FORMAT, seed: 19,
            content_fingerprint: a2_sim::world::hex(&content.fingerprint()), battle_fingerprint: a2_sim::world::hex(&world.battle_fp),
            code: code_identity().unwrap(), players: 0, day_cap: 1,
            end_reason: "day-cap".into(), final_hash: a2_sim::world::hex(&world.hash()),
            elapsed_micros: 0, profile: None, floors: Vec::new() };
        weekly.checkpoint(&world,&world.hash()).unwrap();
        finish(&root, &meta, &mut world).unwrap();
        let restored = load(&root).unwrap();
        assert_eq!(restored.world.hash(), world.hash());
        let shared=fs::read(root.join("chronicle.bin")).unwrap();
        assert!(a2_analysis::chronicle_storage::decode(&shared,&content.fingerprint()).unwrap().iter().eq(world.chronicle.iter()));
        let checkpoint=fs::read(root.join("snapshots/final.bin")).unwrap();
        assert!(checkpoint.starts_with(CHECKPOINT_MAGIC));
        let (head,body):(CheckpointHead,&[u8])=postcard::take_from_bytes(&checkpoint[CHECKPOINT_MAGIC.len()..]).unwrap();
        let decoded:World=postcard::from_bytes(body).unwrap();
        assert!(decoded.chronicle.is_empty()&&decoded.propagation.is_empty(),"final snapshots reference history instead of duplicating it");
        assert_eq!((head.chronicle_len as usize,head.propagation_len as usize),(world.chronicle.len(),world.propagation.len()));
        assert_eq!(read_propagation(&root).unwrap(),world.propagation);
        let mut wrong=shared.clone();wrong[5]^=1;fs::write(root.join("chronicle.bin"),wrong).unwrap();
        assert!(load(&root).err().unwrap().to_string().contains("fingerprint"));
        fs::write(root.join("chronicle.bin"),shared).unwrap();
        assert_eq!(restored.world.content.as_ref(), content.as_ref());
        restored.world.content.validate_runtime_cache().unwrap();
        restored.world.validate_invariants().unwrap();
        let initial=nearest_snapshot(&restored, SimTime::ZERO).unwrap();
        assert_eq!(initial.time, SimTime::ZERO);
        assert_eq!(initial.telling,restored.world.telling,"restoring a checkpoint retains the run's telling pack");
        let mut changed = world.clone();
        changed.time = SimTime(1441);
        write_snapshot(&root.join("snapshots/final.bin"), &changed).unwrap();
        assert!(load(&root).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn required_weekly_evidence_is_checked_before_saving_and_loading_a_run() {
        let mut saved=day_fixture("weekly-required");let path=saved.root.join("weekly.bin");let bytes=fs::read(&path).unwrap();
        fs::remove_file(&path).unwrap();assert!(load(&saved.root).is_err());
        assert!(finish(&saved.root,&saved.meta,&mut saved.world).is_err());
        fs::write(&path,&bytes[..bytes.len()-1]).unwrap();assert!(load(&saved.root).is_err());
        fs::write(&path,&bytes).unwrap();assert_eq!(load(&saved.root).unwrap().world.hash(),saved.world.hash());
        let mut changed=saved.world.clone();changed.next_episode+=1;
        let mut meta=saved.meta.clone();meta.final_hash=a2_sim::world::hex(&changed.hash());
        assert!(finish(&saved.root,&meta,&mut changed).is_err());
        assert_eq!(load(&saved.root).unwrap().world.hash(),saved.world.hash(),"a missing current checkpoint must not overwrite the last valid snapshot");
        fs::remove_dir_all(saved.root).unwrap();
    }

    #[test]
    fn interrupted_run_restores_latest_checkpoint_to_unbroken_hash() {
        let root=std::env::temp_dir().join(format!("a2-interrupted-test-{}",std::process::id()));
        let _=fs::remove_dir_all(&root);
        let release=crate::test_support::quiet_release();
        let content=release.packs().content();
        let battle=release.packs().battle();
        let mut unbroken=World::new_shared(content.clone(),battle.clone(),23).told_in(release.packs().telling().clone());
        create_release(&root,release,&unbroken).unwrap();
        let mut checkpoints=CheckpointWriter::default();
        // Simulate day 1, write checkpoint + atomic histories, then simulate an abrupt kill (no meta.json, no final.bin).
        unbroken.run_until(SimTime(1440));
        checkpoints.submit(&root.join("snapshots/d001.bin"),&mut unbroken).unwrap();
        write_histories(&root,&unbroken).unwrap();
        assert!(!root.join("meta.json").exists());
        // Continue unbroken world to day 3.
        unbroken.run_until(SimTime(3*1440));
        // Restore from the interrupted directory and advance to day 3.
        let day=latest_restorable_day(&root).unwrap();
        assert_eq!(day,1);
        let mut resumed=restore_day_for_timing(&root,day).unwrap();
        resumed.run_until(SimTime(3*1440));
        assert_eq!(resumed.hash(),unbroken.hash(),"resumed interrupted run matches unbroken hash");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_world_restored_to_run_holds_its_old_events_sealed_and_goes_on_the_same() {
        let root=std::env::temp_dir().join(format!("a2-sealed-restore-test-{}",std::process::id()));
        let _=fs::remove_dir_all(&root);
        // A world with people in it, so its first days hold events old enough to seal.
        let shipped=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let release=&a2_cardinal::release::compile_release(a2_cardinal::release::BuildOptions {world:shipped.clone(),battle:shipped.clone(),narration:shipped,overlays:Vec::new(),players:Some(30),floors:None,calibration:None},&a2_release::EngineDescriptor::current()).unwrap();
        let mut unbroken=World::new_shared(release.packs().content().clone(),release.packs().battle().clone(),29).told_in(release.packs().telling().clone());
        create_release(&root,release,&unbroken).unwrap();
        let day=|day:u32|SimTime(day*a2_base::time::MINUTES_PER_DAY);
        unbroken.run_until(day(10));
        write_checkpoint(&root.join("snapshots/d010.bin"),&mut unbroken).unwrap();
        // The stored histories go on past the checkpoint, and only its prefix is taken.
        unbroken.run_until(day(12));write_histories(&root,&unbroken).unwrap();
        let mut whole=restore_day_for_timing(&root,10).unwrap();let mut sealed=restore_day_to_run(&root,10).unwrap();
        assert_eq!(sealed.time,day(10));assert!(sealed.chronicle.is_sealed());assert!(sealed.chronicle.resident()<whole.chronicle.len());
        assert!(sealed.chronicle.held(..).eq(whole.chronicle.held(..)));
        assert_eq!(sealed.propagation,whole.propagation);
        assert_eq!(sealed.hash(),whole.hash());sealed.validate_invariants().unwrap();
        sealed.run_until(day(12));whole.run_until(day(12));
        assert_eq!(sealed.hash(),unbroken.hash());assert_eq!(whole.hash(),unbroken.hash());

        let refused=|name:&str,at_from_end:usize| {
            let path=root.join(name);let good=fs::read(&path).unwrap();
            let mut bad=good.clone();let at=bad.len()-at_from_end;bad[at]^=1;fs::write(&path,&bad).unwrap();
            let refused=restore_day_to_run(&root,10).is_err();
            fs::write(&path,good).unwrap();refused
        };
        let stored=fs::metadata(root.join("propagation.bin")).unwrap().len() as usize;
        assert!(refused("propagation.bin",stored-12),"another propagation record");
        let stored=fs::metadata(root.join("chronicle.bin")).unwrap().len() as usize;
        assert!(refused("chronicle.bin",stored/2),"another event");
        assert!(refused("chronicle.bin",stored-10),"another pack's chronicle");
        fs::remove_dir_all(&root).unwrap();
    }
}
