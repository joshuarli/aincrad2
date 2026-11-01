use std::ffi::OsString;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use a2_base::ids::PlayerId;
use a2_release::{Digest, EngineDescriptor, LoadedRelease};
use a2_runtime::{GameSession, NormalizedInput, SessionInput, SimInstant};
use a2_sim::World;
use lexopt::ValueExt;
use serde::{Deserialize, Serialize};

const MAX_FRAME_BYTES: usize = 8 * 1024 * 1024;
const ARCHIVE_FORMAT: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    protocol: u32,
    operation: Operation,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
enum Operation {
    Observe { actor: PlayerId },
    Opportunities { actor: PlayerId },
    LifecycleEvents { actor: PlayerId, after: u32, limit: u32 },
    SubmitInput { at: SimInstant, input: SessionInput },
    Advance { through: SimInstant, budget: u32 },
    Checkpoint {},
    Restore { checkpoint: String },
    Close {},
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum ErrorCategory {
    InvalidInput,
    IncompatibleVersion,
    Internal,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SessionError {
    category: ErrorCategory,
    message: String,
}

impl SessionError {
    fn invalid(message: impl Into<String>) -> Self {
        Self { category: ErrorCategory::InvalidInput, message: message.into() }
    }

    fn internal(message: impl Into<String>) -> Self {
        Self { category: ErrorCategory::Internal, message: message.into() }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Identity {
    actor: PlayerId,
    generation: a2_runtime::AuthorityGeneration,
    position: String,
}

#[derive(Serialize)]
#[serde(deny_unknown_fields)]
struct Response {
    protocol: u32,
    release: Digest,
    now: SimInstant,
    identity: Option<Identity>,
    result: ResponseResult,
    digest: Digest,
}

#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
enum ResponseResult {
    Observation(a2_protocol::Observation),
    Opportunities(Vec<a2_runtime::Opportunity>),
    LifecycleEvents(a2_protocol::LifecyclePage),
    HistoryUnavailable { after: u32, oldest_sequence: u32 },
    FutureCursor { after: u32, latest_sequence: u32 },
    Input(NormalizedInput),
    Advance(a2_runtime::AdvanceResult),
    Checkpoint(String),
    Restored(SimInstant),
    Closed(bool),
    Error(SessionError),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Archive {
    format: u32,
    protocol: u32,
    session_format: u32,
    release_id: Digest,
    engine: a2_release::EngineDescriptor,
    runtime_build: Digest,
    initial_digest: Digest,
    final_digest: Digest,
    initial_now: SimInstant,
    final_now: SimInstant,
    steps: Vec<ArchiveStep>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum ArchiveStep {
    Input { input: NormalizedInput },
    Advance { through: SimInstant, budget: u32 },
}

struct ArchiveWriter {
    root: PathBuf,
    release_id: Digest,
    engine: a2_release::EngineDescriptor,
    runtime_build: Digest,
    initial_digest: Digest,
    initial_now: SimInstant,
    steps: Vec<ArchiveStep>,
    completed: bool,
}

impl ArchiveWriter {
    fn create(root: &Path, release: &LoadedRelease, session: &GameSession) -> super::Result<Self> {
        let runtime_build = Digest::parse(&super::storage::code_identity()?)?;
        if let Some(parent) = root.parent().filter(|parent| !parent.as_os_str().is_empty()) {
            fs::create_dir_all(parent)?;
        }
        fs::create_dir(root)?;
        let initialized = (|| -> super::Result<()> {
            release.write_to(&root.join("release"))?;
            fs::write(root.join("initial.bin"), session.checkpoint())?;
            Ok(())
        })();
        if let Err(error) = initialized {
            let _ = fs::remove_dir_all(root);
            return Err(error);
        }
        Ok(Self {
            root: root.to_owned(),
            release_id: release.id(),
            engine: release.manifest().core.engine_requirement.clone(),
            runtime_build,
            initial_digest: Digest::from(session.digest()),
            initial_now: session.now(),
            steps: Vec::new(),
            completed: false,
        })
    }

    fn record(&mut self, step: ArchiveStep) {
        self.steps.push(step);
    }

    fn finish(&mut self, session: &GameSession) -> super::Result<Digest> {
        let final_digest = Digest::from(session.digest());
        let archive = Archive {
            format: ARCHIVE_FORMAT,
            protocol: a2_protocol::PROTOCOL_VERSION,
            session_format: a2_runtime::SESSION_FORMAT,
            release_id: self.release_id,
            engine: self.engine.clone(),
            runtime_build: self.runtime_build,
            initial_digest: self.initial_digest,
            final_digest,
            initial_now: self.initial_now,
            final_now: session.now(),
            steps: std::mem::take(&mut self.steps),
        };
        fs::write(self.root.join("final.bin"), session.checkpoint())?;
        fs::write(self.root.join("archive.json"), serde_json::to_vec_pretty(&archive)?)?;
        self.completed = true;
        Ok(final_digest)
    }
}

impl Drop for ArchiveWriter {
    fn drop(&mut self) {
        if !self.completed {
            let _ = fs::remove_dir_all(&self.root);
        }
    }
}

pub fn run_cli(args: impl IntoIterator<Item = OsString>) -> super::Result<()> {
    let mut parser = lexopt::Parser::from_args(args);
    let (mut release_path, mut seed, mut checkpoint, mut archive) = (None, None, None, None);
    while let Some(argument) = parser.next()? {
        match argument {
            lexopt::prelude::Long("release") => release_path = Some(PathBuf::from(parser.value()?)),
            lexopt::prelude::Long("seed") => seed = Some(parser.value()?.string()?.parse::<u64>()?),
            lexopt::prelude::Long("checkpoint") => checkpoint = Some(PathBuf::from(parser.value()?)),
            lexopt::prelude::Long("archive") => archive = Some(PathBuf::from(parser.value()?)),
            lexopt::prelude::Short('h') | lexopt::prelude::Long("help") => {
                eprintln!("usage: worldlab sdk-session --release PATH (--seed DECIMAL | --checkpoint PATH) [--archive DIR]");
                return Ok(());
            }
            argument => return Err(argument.unexpected().into()),
        }
    }
    if seed.is_some() == checkpoint.is_some() {
        return Err("sdk-session requires exactly one of --seed or --checkpoint".into());
    }
    let release = a2_release::load(&required(release_path, "--release")?, &EngineDescriptor::current())?;
    let mut session = if let Some(seed) = seed {
        let packs = release.packs();
        let world = World::new_shared(Arc::clone(packs.content()), Arc::clone(packs.battle()), seed)
            .told_in(Arc::clone(packs.telling()));
        GameSession::new(world)
    } else {
        restore_session(&release, &fs::read(required(checkpoint, "--checkpoint")?)?)?
    };
    let mut archive = archive.map(|path| ArchiveWriter::create(&path, &release, &session)).transpose()?;
    run_stdio(&mut session, &release, archive.as_mut())
}

pub fn verify_cli(args: impl IntoIterator<Item = OsString>) -> super::Result<()> {
    let mut parser = lexopt::Parser::from_args(args);
    let archive = match parser.next()? {
        Some(lexopt::prelude::Value(path)) => PathBuf::from(path),
        Some(argument) => return Err(argument.unexpected().into()),
        None => return Err("missing archive directory".into()),
    };
    if let Some(argument) = parser.next()? {
        return Err(argument.unexpected().into());
    }
    verify(&archive)
}

fn required<T>(value: Option<T>, flag: &str) -> super::Result<T> {
    value.ok_or_else(|| format!("missing required option {flag}").into())
}

fn restore_session(release: &LoadedRelease, bytes: &[u8]) -> super::Result<GameSession> {
    let mut session = GameSession::restore(release.packs().content(), release.packs().battle(), bytes)?;
    session.world.set_telling(Arc::clone(release.packs().telling()));
    Ok(session)
}

fn run_stdio(session: &mut GameSession, release: &LoadedRelease, archive: Option<&mut ArchiveWriter>) -> super::Result<()> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    run_io(session, release, archive, stdin.lock(), stdout.lock())
}

fn run_io<R: Read, W: Write>(session: &mut GameSession, release: &LoadedRelease, mut archive: Option<&mut ArchiveWriter>, reader: R, mut output: W) -> super::Result<()> {
    let mut input = BufReader::new(reader);
    let mut closed = false;
    while let Some(mut frame) = read_frame(&mut input, MAX_FRAME_BYTES)? {
        if frame.last() == Some(&b'\n') {
            frame.pop();
            if frame.last() == Some(&b'\r') {
                frame.pop();
            }
        }
        let request = match serde_json::from_slice::<Request>(&frame) {
            Ok(request) => request,
            Err(error) => {
                write_response(&mut output, response(release, session, None, ResponseResult::Error(SessionError::invalid(error.to_string()))))?;
                continue;
            }
        };
        if request.protocol != a2_protocol::PROTOCOL_VERSION {
            write_response(&mut output, response(release, session, None, ResponseResult::Error(
                SessionError { category: ErrorCategory::IncompatibleVersion, message: format!("protocol {}, expected {}", request.protocol, a2_protocol::PROTOCOL_VERSION) },
            )))?;
            continue;
        }
        let (identity, result, should_close) = match request.operation {
            Operation::Observe { actor } => match session.observe(actor) {
                Ok(observation) => (identity(session, actor, None), ResponseResult::Observation(observation), false),
                Err(error) if session.world.players.get(actor.index()).is_none() => (None, ResponseResult::Error(SessionError::invalid(error)), false),
                Err(error) => (None, ResponseResult::Error(SessionError::internal(error)), true),
            },
            Operation::Opportunities { actor } => match identity(session, actor, None) {
                Some(identity) => {
                    let opportunities = session.opportunities().into_iter().filter(|opportunity| opportunity.actor == actor).collect();
                    (Some(identity), ResponseResult::Opportunities(opportunities), false)
                }
                None => (None, ResponseResult::Error(SessionError::invalid("unknown actor")), false),
            },
            Operation::LifecycleEvents { actor, after, limit } => match session.lifecycle_events(actor, after, limit) {
                Ok(page) => (identity(session, actor, None), ResponseResult::LifecycleEvents(page), false),
                Err(a2_protocol::LifecycleHistoryError::HistoryUnavailable { after, oldest_sequence }) => (identity(session, actor, None),ResponseResult::HistoryUnavailable {after,oldest_sequence},false),
                Err(a2_protocol::LifecycleHistoryError::FutureCursor { after, latest_sequence }) => (identity(session, actor, None),ResponseResult::FutureCursor {after,latest_sequence},false),
                Err(a2_protocol::LifecycleHistoryError::UnknownActor { .. }) => (identity(session, actor, None),ResponseResult::Error(SessionError::invalid("unknown actor")),false),
                Err(a2_protocol::LifecycleHistoryError::InvalidLimit { .. }) => (identity(session, actor, None),ResponseResult::Error(SessionError::invalid(format!("lifecycle history limit must be 1..={}",a2_protocol::MAX_EVENT_PAGE))),false),
            },
            Operation::SubmitInput { at, input } => {
                let actor = input_actor(&input);
                let generation = input_generation(&input);
                let order = match session.last_order().checked_add(1) {
                    Some(order) => order,
                    None => {
                        write_response(&mut output, response(release, session, None, ResponseResult::Error(SessionError::internal("input order exhausted"))))?;
                        continue;
                    }
                };
                let normalized = NormalizedInput { at, order, after: session.position(), input };
                match session.submit_normalized(normalized.clone()) {
                    Ok(()) => {
                        if let Some(archive) = archive.as_deref_mut() {
                            archive.record(ArchiveStep::Input { input: normalized.clone() });
                        }
                        (actor.zip(generation).and_then(|(actor, generation)| identity(session, actor, Some(generation))), ResponseResult::Input(normalized), false)
                    }
                    Err(error) => (None, ResponseResult::Error(SessionError::invalid(error)), false),
                }
            }
            Operation::Advance { through, budget } => {
                if budget == 0 || through < session.now() {
                    (None, ResponseResult::Error(SessionError::invalid(if budget == 0 { "work budget must be positive" } else { "simulation horizon cannot rewind" })), false)
                } else {
                    match session.advance_through(through, budget) {
                        Ok(advance) => {
                            if let Some(archive) = archive.as_deref_mut() {
                                archive.record(ArchiveStep::Advance { through, budget });
                            }
                            (None, ResponseResult::Advance(advance), false)
                        }
                        Err(error) => (None, ResponseResult::Error(SessionError::internal(error)), true),
                    }
                }
            }
            Operation::Checkpoint {} => (None, ResponseResult::Checkpoint(encode_hex(&session.checkpoint())), false),
            Operation::Restore { checkpoint } => {
                if archive.is_some() {
                    (None, ResponseResult::Error(SessionError::invalid("restore is unavailable while archiving a fixed-start replay")), false)
                } else {
                    match decode_hex(&checkpoint).and_then(|bytes| restore_session(release, &bytes).map_err(|error| error.to_string())) {
                        Ok(restored) => {
                            *session = restored;
                            (None, ResponseResult::Restored(session.now()), false)
                        }
                        Err(error) => (None, ResponseResult::Error(SessionError::invalid(error)), false),
                    }
                }
            }
            Operation::Close {} => {
                let result = match archive.as_deref_mut() {
                    Some(archive) => match archive.finish(session) {
                        Ok(_) => ResponseResult::Closed(true),
                        Err(error) => ResponseResult::Error(SessionError::internal(error.to_string())),
                    },
                    None => ResponseResult::Closed(true),
                };
                (None, result, true)
            }
        };
        let fatal = matches!(&result, ResponseResult::Error(error) if matches!(error.category, ErrorCategory::Internal));
        write_response(&mut output, response(release, session, identity, result))?;
        if fatal {
            return Err("session operation failed after entering the runtime".into());
        }
        if should_close {
            if archive.as_ref().is_some_and(|archive| !archive.completed) {
                return Err("session archive could not be finalized".into());
            }
            closed = true;
            break;
        }
    }
    if !closed {
        return Err("session harness reached EOF before an explicit close operation".into());
    }
    Ok(())
}

fn response(release: &LoadedRelease, session: &GameSession, identity: Option<Identity>, result: ResponseResult) -> Response {
    Response { protocol: a2_protocol::PROTOCOL_VERSION, release: release.id(), now: session.now(), identity, result, digest: Digest::from(session.digest()) }
}

fn identity(session: &GameSession, actor: PlayerId, generation: Option<a2_runtime::AuthorityGeneration>) -> Option<Identity> {
    let current = session.controls().get(actor.index())?.generation;
    Some(Identity { actor, generation: generation.unwrap_or(current), position: session.position().to_string() })
}

fn input_actor(input: &SessionInput) -> Option<PlayerId> {
    match input {
        SessionInput::Admit { actor, .. } | SessionInput::TakeControl { actor, .. } | SessionInput::RevokeControl { actor, .. } | SessionInput::SetPlan { actor, .. } | SessionInput::MoveTo { actor, .. } | SessionInput::Act { actor, .. } => Some(*actor),
        SessionInput::Pause { .. } => None,
    }
}

fn input_generation(input: &SessionInput) -> Option<a2_runtime::AuthorityGeneration> {
    match input {
        SessionInput::Admit { .. } => Some(a2_runtime::AuthorityGeneration(1)),
        SessionInput::TakeControl { generation, .. } | SessionInput::RevokeControl { generation, .. } | SessionInput::SetPlan { generation, .. } | SessionInput::MoveTo { generation, .. } | SessionInput::Act { generation, .. } => Some(*generation),
        SessionInput::Pause { .. } => None,
    }
}

fn read_frame(reader: &mut impl BufRead, limit: usize) -> io::Result<Option<Vec<u8>>> {
    let mut frame = Vec::new();
    loop {
        let bytes = reader.fill_buf()?;
        if bytes.is_empty() {
            return if frame.is_empty() { Ok(None) } else { Err(io::Error::new(io::ErrorKind::UnexpectedEof, "truncated NDJSON frame")) };
        }
        let count = bytes.iter().position(|byte| *byte == b'\n').map_or(bytes.len(), |index| index + 1);
        if frame.len().checked_add(count).is_none_or(|length| length > limit + 1) {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "NDJSON frame exceeds 8388608 bytes"));
        }
        let complete = bytes[..count].last() == Some(&b'\n');
        frame.extend_from_slice(&bytes[..count]);
        reader.consume(count);
        if complete {
            if frame.len() > limit + 1 {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "NDJSON frame exceeds 8388608 bytes"));
            }
            return Ok(Some(frame));
        }
    }
}

fn write_response(writer: &mut impl Write, response: Response) -> super::Result<()> {
    let mut bytes = serde_json::to_vec(&response)?;
    if bytes.len() > MAX_FRAME_BYTES {
        let fallback = Response {
            protocol: response.protocol,
            release: response.release,
            now: response.now,
            identity: response.identity,
            result: ResponseResult::Error(SessionError::internal("response exceeds 8388608 bytes")),
            digest: response.digest,
        };
        bytes = serde_json::to_vec(&fallback)?;
    }
    if bytes.len() > MAX_FRAME_BYTES {
        return Err("session error response exceeds the frame limit".into());
    }
    writer.write_all(&bytes)?;
    writer.write_all(b"\n")?;
    writer.flush()?;
    Ok(())
}

fn encode_hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(char::from(DIGITS[usize::from(byte >> 4)]));
        output.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    output
}

fn decode_hex(value: &str) -> Result<Vec<u8>, String> {
    if value.len() % 2 != 0 {
        return Err("checkpoint hex must have an even number of digits".into());
    }
    value.as_bytes().chunks_exact(2).map(|pair| {
        let high = hex_digit(pair[0]).ok_or("checkpoint contains a non-hexadecimal digit")?;
        let low = hex_digit(pair[1]).ok_or("checkpoint contains a non-hexadecimal digit")?;
        Ok((high << 4) | low)
    }).collect()
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> super::Result<T> {
    Ok(a2_release::decode_json(&fs::read(path)?, &path.display().to_string())?)
}

fn verify(root: &Path) -> super::Result<()> {
    let archive: Archive = read_json(&root.join("archive.json"))?;
    if archive.format != ARCHIVE_FORMAT || archive.protocol != a2_protocol::PROTOCOL_VERSION || archive.session_format != a2_runtime::SESSION_FORMAT {
        return Err("unsupported SDK session archive format".into());
    }
    let engine = EngineDescriptor::current();
    archive.engine.check(&engine)?;
    let release = a2_release::load(&root.join("release"), &engine)?;
    if release.id() != archive.release_id {
        return Err("SDK session archive release identity mismatch".into());
    }
    let mut session = restore_session(&release, &fs::read(root.join("initial.bin"))?)?;
    if Digest::from(session.digest()) != archive.initial_digest || session.now() != archive.initial_now {
        return Err("SDK session archive initial checkpoint differs".into());
    }
    for step in &archive.steps {
        match step {
            ArchiveStep::Input { input } => session.submit_normalized(input.clone())?,
            ArchiveStep::Advance { through, budget } => {
                session.advance_through(*through, *budget)?;
            }
        }
    }
    session.world.validate_invariants()?;
    if Digest::from(session.digest()) != archive.final_digest || session.now() != archive.final_now {
        return Err("SDK session archive replay differs from its final digest or instant".into());
    }
    let final_state = restore_session(&release, &fs::read(root.join("final.bin"))?)?;
    if Digest::from(final_state.digest()) != archive.final_digest || final_state.now() != archive.final_now {
        return Err("SDK session archive final checkpoint differs".into());
    }
    println!("Verified SDK session {} at {}:{} (release {}, recorded runtime {})", archive.final_digest, archive.final_now.minute.0, archive.final_now.subminute_millis, archive.release_id, archive.runtime_build);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::SimTime;
    use a2_protocol::{Action, ActivityCategory, AttackSituation, AuthorityGeneration, PlanMode, StandingPlan, Turn};
    use std::io::Cursor;

    struct Chunked {
        bytes: Cursor<Vec<u8>>,
        chunk: usize,
    }

    impl Read for Chunked {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            let count = buffer.len().min(self.chunk);
            self.bytes.read(&mut buffer[..count])
        }
    }

    #[test]
    fn ndjson_frames_accept_split_utf8_and_multiple_requests() {
        let bytes = concat!(
            "{\"protocol\":46,\"operation\":{\"restore\":{\"checkpoint\":\"",
            "界",
            "\"}}}\n{\"protocol\":46,\"operation\":{\"close\":{}}}\n"
        ).as_bytes().to_vec();
        let mut reader = BufReader::with_capacity(3, Chunked { bytes: Cursor::new(bytes), chunk: 2 });
        let first = read_frame(&mut reader, MAX_FRAME_BYTES).unwrap().unwrap();
        let first: Request = serde_json::from_slice(&first).unwrap();
        assert!(matches!(first.operation, Operation::Restore { .. }));
        let second = read_frame(&mut reader, MAX_FRAME_BYTES).unwrap().unwrap();
        let second: Request = serde_json::from_slice(&second).unwrap();
        assert!(matches!(second.operation, Operation::Close {}));
        assert!(read_frame(&mut reader, MAX_FRAME_BYTES).unwrap().is_none());
    }

    #[test]
    fn ndjson_frames_reject_truncated_and_oversized_input() {
        let mut truncated = Cursor::new(b"{\"protocol\":46}".to_vec());
        assert_eq!(read_frame(&mut truncated, 32).unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
        let mut oversized = Cursor::new(b"12345\n".to_vec());
        assert_eq!(read_frame(&mut oversized, 4).unwrap_err().kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn checkpoint_hex_requires_complete_pairs() {
        assert_eq!(decode_hex("00aF").unwrap(), [0, 175]);
        assert!(decode_hex("0").is_err());
        assert!(decode_hex("gg").is_err());
    }

    fn release() -> &'static LoadedRelease {
        static RELEASE: std::sync::OnceLock<LoadedRelease> = std::sync::OnceLock::new();
        RELEASE.get_or_init(|| {
            let tree = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
            a2_cardinal::release::compile_release(
                a2_cardinal::release::BuildOptions { world: tree.clone(), battle: tree.clone(), narration: tree, overlays: Vec::new(), players: Some(3), floors: Some(10), calibration: None },
                &EngineDescriptor::current(),
            ).unwrap()
        })
    }

    #[test]
    fn seeded_session_matches_observation_and_outcome_corpus() {
        let full_value:serde_json::Value=serde_json::from_str(include_str!("../../../tests/conformance/full-observation-v49.json")).unwrap();
        let mut expected_initial:a2_protocol::Observation=serde_json::from_value(full_value).unwrap();
        expected_initial.protocol=a2_protocol::PROTOCOL_VERSION;
        let corpus:serde_json::Value=serde_json::from_str(include_str!("../../../tests/conformance/seeded-session-outcomes-v49.json")).unwrap();
        let expected_outcomes:Vec<a2_protocol::InputOutcome>=serde_json::from_value(corpus["outcomes"].clone()).unwrap();
        let mut expected_final:a2_protocol::Observation=serde_json::from_value(corpus["final_observation"].clone()).unwrap();
        expected_final.protocol=a2_protocol::PROTOCOL_VERSION;
        let release=release();
        let packs=release.packs();
        let mut session=GameSession::new(World::new_shared(Arc::clone(packs.content()),Arc::clone(packs.battle()),51).told_in(Arc::clone(packs.telling())));
        let actor=PlayerId(0);
        assert_eq!(session.observe(actor).unwrap(),expected_initial);
        let mut outcomes=Vec::new();
        session.submit_normalized(NormalizedInput {at:SimTime::ZERO.into(),order:1,after:0,input:SessionInput::TakeControl {actor,generation:AuthorityGeneration(1)}}).unwrap();
        outcomes.extend(session.advance_through(SimTime::ZERO.into(),1).unwrap().outcomes);
        let slot=session.opportunities().into_iter().find(|slot|slot.actor==actor).unwrap();
        session.submit_normalized(NormalizedInput {at:slot.cutoff,order:2,after:session.position(),input:SessionInput::Act {actor,generation:AuthorityGeneration(1),opportunity:slot.id,turn:Turn {acts:Vec::new(),action:Action::Wait {minutes:30}}}}).unwrap();
        for _ in 0..10000 {
            let progress=session.advance_through(SimTime(30).into(),1).unwrap();
            outcomes.extend(progress.outcomes);
            if !progress.more_due {break;}
        }
        assert_eq!(outcomes,expected_outcomes);
        assert_eq!(session.observe(actor).unwrap(),expected_final);
    }

    #[cfg(unix)]
    fn exchange(client: &mut std::os::unix::net::UnixStream, responses: &mut BufReader<std::os::unix::net::UnixStream>, operation: Operation) -> serde_json::Value {
        let request = Request { protocol: a2_protocol::PROTOCOL_VERSION, operation };
        serde_json::to_writer(&mut *client, &request).unwrap();
        client.write_all(b"\n").unwrap();
        client.flush().unwrap();
        let mut line = String::new();
        responses.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    }

    #[cfg(unix)]
    #[test]
    fn framed_world_and_battle_session_replays_from_host_archive() {
        let release = release();
        let packs = release.packs();
        let world = World::new_shared(Arc::clone(packs.content()), Arc::clone(packs.battle()), 51).told_in(Arc::clone(packs.telling()));
        let mut session = GameSession::new(world);
        let actor = PlayerId(0);
        let victim = PlayerId(1);
        let field = session.world.content.locations.iter().find(|location| !location.safe).unwrap().id;
        for player in [actor, victim] {
            session.world.players[player.index()].body.location = field;
        }
        let evil = session.world.content.runtime.trait_kind(a2_content::runtime::TraitName::Evil).unwrap();
        session.world.players[actor.index()].sheet.hold(evil, 1);
        let remedy = session.world.players[actor.index()].larder.pantry.iter().find(|held| session.world.links.consumables[held.kind.index()].is_some()).unwrap().kind;
        for player in [actor, victim] {
            let carried = session.world.players[player.index()].larder.pantry.iter().find(|held| held.kind == remedy).unwrap().clone();
            session.world.players[player.index()].apothecary.belt = vec![(remedy, carried.grade)];
        }
        let mut combat_policy = session.world.players[actor.index()].policy.clone();
        combat_policy.fights = a2_protocol::FightMode::ByHand;
        let archive_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../.work/tmp/sdk-server/engine/session-archive-{}", std::process::id()));
        let _ = fs::remove_dir_all(&archive_path);
        let mut archive = ArchiveWriter::create(&archive_path, release, &session).unwrap();
        let (mut client, host) = std::os::unix::net::UnixStream::pair().unwrap();
        client.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        let mut responses = BufReader::new(client.try_clone().unwrap());
        let host_reader = host.try_clone().unwrap();
        let host_thread = std::thread::spawn(move || run_io(&mut session, release, Some(&mut archive), host_reader, host));
        let now = SimTime::ZERO.into();
        let response = exchange(&mut client, &mut responses, Operation::SubmitInput { at: now, input: SessionInput::TakeControl { actor, generation: AuthorityGeneration(1) } });
        let initial_input: NormalizedInput = serde_json::from_value(response["result"]["input"].clone()).unwrap();
        assert_eq!(initial_input.after, 0);
        exchange(&mut client, &mut responses, Operation::Advance { through: now, budget: 1 });
        let attack = a2_protocol::Act::AttackPlayer { target: victim, situation: AttackSituation::Evil };
        let standing = StandingPlan {
            mode: PlanMode::LiveIntervention,
            allowed_activities: vec![ActivityCategory::Rest, ActivityCategory::Combat],
            destinations: Vec::new(),
            allowed_acts: vec![attack.clone()],
            spending_limit: 0,
            resources: Vec::new(),
            expires: SimTime(100).into(),
            commitments: Vec::new(),
            combat: combat_policy,
            fallback: Action::Wait { minutes: 1 },
        };
        let response = exchange(&mut client, &mut responses, Operation::SubmitInput { at: now, input: SessionInput::SetPlan { actor, generation: AuthorityGeneration(1), plan: standing } });
        assert!(response["result"]["input"].is_object());
        exchange(&mut client, &mut responses, Operation::Advance { through: now, budget: 1 });
        let response = exchange(&mut client, &mut responses, Operation::Opportunities { actor });
        let opportunities: Vec<a2_runtime::Opportunity> = serde_json::from_value(response["result"]["opportunities"].clone()).unwrap();
        let slot = opportunities.iter().find(|opportunity| opportunity.actor == actor).unwrap();
        let response = exchange(&mut client, &mut responses, Operation::SubmitInput {
            at: slot.cutoff,
            input: SessionInput::Act { actor, generation: AuthorityGeneration(1), opportunity: slot.id, turn: Turn { acts: vec![attack], action: Action::Wait { minutes: 1 } } },
        });
        let attack_input: NormalizedInput = serde_json::from_value(response["result"]["input"].clone()).unwrap();
        let mut attack_applied = false;
        let battle_request = (0..256).find_map(|_| {
            let advance = exchange(&mut client, &mut responses, Operation::Advance { through: SimTime(5).into(), budget: 1 });
            let advance = advance["result"]["advance"].clone();
            if advance["outcomes"].as_array().is_some_and(|outcomes| outcomes.iter().any(|outcome| outcome["order"] == attack_input.order && outcome["stage"] == "applied")) {
                attack_applied = true;
            }
            let response = exchange(&mut client, &mut responses, Operation::Observe { actor });
            serde_json::from_value::<a2_protocol::Observation>(response["result"]["observation"].clone()).unwrap().battle
        });
        let battle_request = battle_request.expect("attack did not expose a battle request within 256 causal work units");
        assert!(attack_applied, "battle request appeared before the attack input was applied");
        let response = exchange(&mut client, &mut responses, Operation::Opportunities { actor });
        let opportunities: Vec<a2_runtime::Opportunity> = serde_json::from_value(response["result"]["opportunities"].clone()).unwrap();
        let battle_slot = opportunities.iter().find(|opportunity| opportunity.actor == actor && opportunity.encounter.is_some()).unwrap();
        let battle = &battle_request;
        let (option_index, option) = battle.options.iter().enumerate().find(|(_, option)| {
            !option.sources.is_empty() && battle.target_groups.get(option.target_group as usize).is_some_and(|targets| !targets.is_empty())
        }).unwrap();
        let target = &battle.target_groups[option.target_group as usize][0];
        let move_turn = Turn {
            acts: Vec::new(),
            action: Action::BattleMove {
                option: u32::try_from(option_index).unwrap(),
                instance: option.sources[0].instance,
                target: target.actor,
                aim: target.aims.first().cloned(),
            },
        };
        let response = exchange(&mut client, &mut responses, Operation::SubmitInput {
            at: battle_slot.cutoff,
            input: SessionInput::Act { actor, generation: AuthorityGeneration(1), opportunity: battle_slot.id, turn: move_turn },
        });
        let battle_input: NormalizedInput = serde_json::from_value(response["result"]["input"].clone()).unwrap();
        let applied = (0..256).find_map(|_| {
            let response = exchange(&mut client, &mut responses, Operation::Advance { through: battle_slot.cutoff, budget: 1 });
            response["result"]["advance"]["outcomes"].as_array().unwrap().iter().any(|outcome| outcome["order"] == battle_input.order && outcome["stage"] == "applied").then_some(())
        });
        assert!(applied.is_some(), "battle input {} was not applied within 256 causal work units", battle_input.order);
        assert!(attack_input.order < battle_input.order);
        let response = exchange(&mut client, &mut responses, Operation::LifecycleEvents { actor, after: 0, limit: a2_protocol::MAX_EVENT_PAGE });
        let page: a2_protocol::LifecyclePage = serde_json::from_value(response["result"]["lifecycle-events"].clone()).unwrap();
        assert!(page.events.iter().any(|event| event.normalized_order == attack_input.order));
        let battle_event=page.events.iter().find(|event|event.normalized_order==battle_input.order).unwrap();
        assert!(matches!(battle_event.outcome,a2_protocol::LifecycleOutcome::Immediate {episode:Some(_),..}));
        let response = exchange(&mut client, &mut responses, Operation::LifecycleEvents { actor, after: u32::MAX, limit: a2_protocol::MAX_EVENT_PAGE });
        assert_eq!(response["result"]["future-cursor"]["after"], u32::MAX);
        assert_eq!(response["result"]["future-cursor"]["latest_sequence"], page.next_sequence);
        let response = exchange(&mut client, &mut responses, Operation::Close {});
        assert_eq!(response["result"]["closed"], true);
        let closed_at: SimInstant = serde_json::from_value(response["now"].clone()).unwrap();
        host_thread.join().unwrap().unwrap();
        assert_eq!(read_json::<Archive>(&archive_path.join("archive.json")).unwrap().final_now, closed_at);
        verify(&archive_path).unwrap();
        fs::remove_dir_all(archive_path).unwrap();
    }
}
