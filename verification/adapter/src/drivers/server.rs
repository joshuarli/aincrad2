//! Disposable database drills. CLI execution and diagnostic library calls are reported separately.
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread::JoinHandle;
use std::time::Duration;
use a2_base::{ids::PlayerId, SimTime};
use a2_protocol::{Action, Turn};
use a2_runtime::{AuthorityGeneration, GameSession, SessionInput, SimInstant};
use a2_server::{Intent, ReceiptState, RealmWriter, Store};
mod server_proxy;

type Result<T> = std::result::Result<T, String>;

// Only this exclusively-created directory is removed, never the caller's scratch root.
struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Result<Self> {
        let root = PathBuf::from(std::env::var_os("TMPDIR").ok_or("set TMPDIR to the repository .work/tmp directory")?).canonicalize().map_err(|e|e.to_string())?;
        ensure(root.file_name() == Some(std::ffi::OsStr::new("tmp")) && root.parent().and_then(Path::file_name) == Some(std::ffi::OsStr::new(".work")), "TMPDIR must resolve to the repository .work/tmp directory")?;
        let path = root.join(format!("durability-drill-{}", std::process::id()));
        std::fs::create_dir(&path).map_err(|e|format!("create exclusive drill scratch {}: {e}",path.display()))?;
        Ok(Self(path))
    }
    fn command(&self, name: &str, payload: &[u8]) -> Result<PathBuf> {
        let path = self.0.join(name);
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&path).map_err(|e|e.to_string())?;
        file.write_all(payload).map_err(|e|e.to_string())?;
        Ok(path)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        if let Err(e) = std::fs::remove_dir_all(&self.0) { eprintln!("drill scratch cleanup {}: {e}",self.0.display()); }
    }
}

// The owner kills and reaps its child before joining the pipe reader, including on errors.
struct Host {
    child: Child,
    input: Option<ChildStdin>,
    lines: Receiver<Result<String>>,
    reader: Option<JoinHandle<()>>,
    errors: Receiver<Result<String>>,
    error_reader: Option<JoinHandle<()>>,
}
impl Host {
    fn start(binary: &Path, args: &[&str]) -> Result<Self> {
        let mut child = Command::new(binary).args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
        let output = child.stdout.take().ok_or("missing child stdout")?;
        let error_output = child.stderr.take().ok_or("missing child stderr")?;
        let input = child.stdin.take();
        let (send, lines) = mpsc::sync_channel(128);
        let reader = std::thread::spawn(move || {
            let mut output = BufReader::new(output);
            loop {
                let mut bytes = Vec::new();
                use std::io::Read;
                let read = output.by_ref().take(1024 * 1024 + 1).read_until(b'\n', &mut bytes);
                let value = match read {
                    Ok(0) => break,
                    Ok(_) if bytes.len() > 1024 * 1024 => Err("child output line exceeds 1 MiB".into()),
                    Ok(_) => String::from_utf8(bytes).map_err(|e| e.to_string()),
                    Err(e) => Err(e.to_string()),
                };
                if send.try_send(value).is_err() { break; }
            }
        });
        let (send, errors) = mpsc::sync_channel(128);
        let error_reader = std::thread::spawn(move || {
            let mut output = BufReader::new(error_output);
            loop {
                let mut bytes = Vec::new();
                use std::io::Read;
                let read = output.by_ref().take(1024 * 1024 + 1).read_until(b'\n', &mut bytes);
                let value = match read {
                    Ok(0) => break,
                    Ok(_) if bytes.len() > 1024 * 1024 => Err("child error line exceeds 1 MiB".into()),
                    Ok(_) => String::from_utf8(bytes).map_err(|e|e.to_string()),
                    Err(e) => Err(e.to_string()),
                };
                if send.try_send(value).is_err() { break; }
            }
        });
        Ok(Self { child, input, lines, reader: Some(reader), errors, error_reader:Some(error_reader) })
    }
    fn line(&self) -> Result<String> {
        self.lines.recv_timeout(Duration::from_secs(30)).map_err(|e| format!("child response: {e}"))?
    }
    fn send(&mut self, command: &str) -> Result<()> {
        let input = self.input.as_mut().ok_or("child stdin closed")?;
        writeln!(input, "{command}").and_then(|()| input.flush()).map_err(|e| e.to_string())
    }
    fn ok(&mut self, command: &str) -> Result<()> {
        self.send(command)?;
        let line = self.line()?;
        ensure(line.contains("\"ok\":true"), &format!("{command}: {line}"))
    }
    fn ready(&self) -> Result<()> {
        let line = self.line()?;
        ensure(line.contains("\"ready\":true"), &format!("writer readiness: {line}"))
    }
}
impl Drop for Host {
    fn drop(&mut self) {
        self.input.take();
        match self.child.try_wait() {
            Ok(Some(_)) => {},
            _ => { if let Err(e) = self.child.kill() { eprintln!("drill child cleanup kill: {e}"); } },
        }
        if let Err(e) = self.child.wait() { eprintln!("drill child cleanup wait: {e}"); }
        if let Some(reader) = self.reader.take() {
            if reader.join().is_err() { eprintln!("drill pipe reader panicked"); }
        }
        if let Some(reader) = self.error_reader.take() {
            if reader.join().is_err() { eprintln!("drill stderr reader panicked"); }
        }
    }
}
fn ensure(condition: bool, reason: &str) -> Result<()> {
    if condition { Ok(()) } else { Err(reason.into()) }
}
fn database(url: &str) -> Result<a2_server::pg::Client> {
    a2_server::pg::Client::connect(url, Duration::from_secs(5), Duration::from_secs(15)).map_err(|e| e.to_string())
}
fn cli(binary: &Path, args: &[&str]) -> Result<String> {
    let host = Host::start(binary, args)?;
    // Migration and initialization emit no result, so completion cannot wait on stdout.
    let mut host = host;
    host.input.take();
    let deadline = std::time::Instant::now() + Duration::from_secs(30);
    loop {
        if let Some(status) = host.child.try_wait().map_err(|e| e.to_string())? {
            if let Some(reader) = host.error_reader.take() { reader.join().map_err(|_|"stderr reader panicked")?; }
            let mut errors = String::new();
            while let Ok(line) = host.errors.try_recv() { errors.push_str(&line?); }
            ensure(status.success(), &format!("server CLI failed: {args:?} {status}: {errors}"))?;
            let mut output = String::new();
            if let Some(reader) = host.reader.take() { reader.join().map_err(|_| "pipe reader panicked")?; }
            while let Ok(line) = host.lines.try_recv() { output.push_str(&line?); }
            return Ok(output);
        }
        ensure(std::time::Instant::now() < deadline, "server CLI timed out")?;
        std::thread::sleep(Duration::from_millis(10));
    }
}
fn store(url: &str, binary: &Path) -> Result<Store> { Store::connect_nominated_build(url, binary) }
fn writer(binary: &Path, url: &str, realm: &str) -> Result<Host> {
    let host = Host::start(binary, &["writer", url, realm])?;
    host.ready()?;
    Ok(host)
}
fn fresh(binary: &Path, url: &str, release: &str, label: &str) -> Result<String> {
    let realm = format!("verification-{}-{label}", std::process::id());
    cli(binary, &["init", url, &realm, release, "17"])?;
    Ok(realm)
}
fn actual_digest(host: &mut Host) -> Result<String> {
    host.send("digest")?;
    let digest = host.line()?.trim().to_owned();
    ensure(host.line()?.contains("\"ok\":true"), "actual digest failed")?;
    Ok(digest)
}
fn prepare_wait(binary: &Path, url: &str, realm: &str) -> Result<(Host, Vec<u8>, a2_runtime::Opportunity)> {
    let mut host = writer(binary,url,realm)?;
    host.send("grant alice 0")?;
    let generation:AuthorityGeneration = serde_json::from_str(&host.line()?).map_err(|e|e.to_string())?;
    ensure(host.line()?.contains("\"ok\":true"),"grant failed")?;
    host.ok("advance 0")?;
    drop(host);
    // The CLI has no observation/opportunity command. This separately nominated reader
    // supplies subjective command parameters; all mutations below execute in the actual CLI.
    let mut reader = RealmWriter::take_over(store(url,binary)?,realm)?;
    reader.observe("alice",PlayerId(0),generation)?;
    let now = reader.now()?;
    let slot = reader.opportunities("alice",PlayerId(0),generation)?.into_iter().find(|slot|slot.cutoff > now).ok_or("fixture has no future external decision opportunity")?;
    drop(reader);
    let payload = a2_release::canonical_json(&a2_server::Command { actor:PlayerId(0),generation,not_before:now,expires:None,
        intent:Intent::Act { opportunity:slot.id,turn:Turn { acts:vec![],action:Action::Wait { minutes:2 } } } }).map_err(|e|e.to_string())?;
    Ok((writer(binary,url,realm)?,payload,slot))
}
fn applied_retry(binary: &Path, url: &str, release: &str, scratch: &Scratch) -> Result<()> {
    let control = fresh(binary,url,release,"applied-control")?;
    let retry = fresh(binary,url,release,"applied-retry")?;
    let (mut baseline,body,slot) = prepare_wait(binary,url,&control)?;
    let (mut candidate,other,other_slot) = prepare_wait(binary,url,&retry)?;
    ensure(body == other && slot == other_slot,"applied retry fixtures did not have equivalent subjective opportunities")?;
    let command = scratch.command("applied-wait.json",&body)?;
    let command = command.to_str().ok_or("command scratch path must be UTF-8")?;
    let mut ingress = store(url,binary)?;
    for (realm,host) in [(&control,&mut baseline),(&retry,&mut candidate)] {
        let received = cli(binary,&["submit",url,realm,"alice","applied-wait",command])?;
        ensure(received.contains("\"state\":\"received\""),&received)?;
        host.ok("advance 0")?;
        host.ok(&format!("advance-millis {} {}",slot.cutoff.minute.0,slot.cutoff.subminute_millis))?;
        let receipt = cli(binary,&["receipt",url,realm,"alice","applied-wait"])?;
        ensure(receipt.contains("\"state\":\"applied\""),&receipt)?;
    }
    let before = actual_digest(&mut candidate)?;
    ensure(actual_digest(&mut baseline)? == before,"initial applied traces differed")?;
    let head = ingress.health(&retry)?;
    let receipt = ingress.receipt(&retry,"alice","applied-wait")?;
    let repeated = cli(binary,&["submit",url,&retry,"alice","applied-wait",command])?;
    ensure(repeated.contains("\"state\":\"applied\""),&repeated)?;
    let mut altered:a2_server::Command = serde_json::from_slice(&body).map_err(|e|e.to_string())?;
    if let Intent::Act { turn,.. } = &mut altered.intent { turn.action = Action::Wait { minutes:3 }; }
    let conflict = scratch.command("conflicting-wait.json",&a2_release::canonical_json(&altered).map_err(|e|e.to_string())?)?;
    match cli(binary,&["submit",url,&retry,"alice","applied-wait",conflict.to_str().ok_or("scratch path must be UTF-8")?]) {
        Err(e) => ensure(e.contains("request-id conflict"),&e)?,
        Ok(_) => return Err("different payload retry was accepted".into()),
    }
    let after = ingress.health(&retry)?;
    ensure(head.position == after.position && head.horizon == after.horizon && actual_digest(&mut candidate)? == before,"retry or conflict changed causal state")?;
    ensure(ingress.receipt(&retry,"alice","applied-wait")?.position == receipt.position,"retry replaced application position")?;
    candidate.ok("checkpoint")?;
    let mut db = database(url)?;
    let snapshot:Vec<u8> = db.query_one("SELECT c.snapshot FROM realm_head h JOIN checkpoints c ON c.id=h.checkpoint WHERE h.realm=$1",&[&retry]).map_err(|e|e.to_string())?.get(0);
    let loaded = a2_release::load(Path::new(release),&a2_release::EngineDescriptor::current()).map_err(|e|e.to_string())?;
    let restored = GameSession::restore(loaded.packs().content(),loaded.packs().battle(),&snapshot)?;
    let applications:Vec<_> = restored.input_log().iter().filter(|input|matches!(&input.input, SessionInput::Act { actor,opportunity,.. } if *actor == PlayerId(0) && *opportunity == slot.id)).collect();
    ensure(applications.len() == 1,"durable normalized log contains other than one requested application")?;
    let order:i64 = db.query_one("SELECT normalized_order FROM command_requests WHERE realm=$1 AND principal='alice' AND request_id='applied-wait'",&[&retry]).map_err(|e|e.to_string())?.get(0);
    ensure(i64::from(applications[0].order) == order,"receipt normalized order differs from the sole logged application")?;
    for offset in [60_000,180_000] {
        let horizon:SimInstant = slot.cutoff.checked_add_millis(offset)?;
        let advance = format!("advance-millis {} {}",horizon.minute.0,horizon.subminute_millis);
        baseline.ok(&advance)?; candidate.ok(&advance)?;
        ensure(actual_digest(&mut baseline)? == actual_digest(&mut candidate)?,"retry changed the future causal suffix")?;
    }
    println!("{}",serde_json::json!({"case":"A06-applied-wait-retry","status":"pass","host":"actual-server mutations + separately nominated subjective reader and checkpoint extraction","normalized_applications":applications.len(),"application_order":order.to_string(),"suffix_controls":"same seed and payload, without retry; cutoff+60000ms and cutoff+180000ms","scope":"Wait application; currency transfer not claimed"}));
    Ok(())
}
fn main() {
    if let Err(e) = run() { eprintln!("durability drills: {e}"); std::process::exit(1); }
}
fn run() -> Result<()> {
    let url = std::env::var("A2_SERVER_TEST_DATABASE").map_err(|_| "set A2_SERVER_TEST_DATABASE")?;
    let binary = PathBuf::from(std::env::var_os("A2_SERVER_TEST_BINARY").ok_or("set A2_SERVER_TEST_BINARY to the actual archived a2-server executable")?);
    let release = std::env::var("A2_SERVER_TEST_RELEASE").map_err(|_| "set A2_SERVER_TEST_RELEASE")?;
    let release = Path::new(&release).canonicalize().map_err(|e| e.to_string())?;
    let release = release.to_str().ok_or("release path must be UTF-8")?;
    let config = a2_server::pg::Config::parse(&url).map_err(|e| e.to_string())?;
    ensure(config.host == "127.0.0.1", "drills require a disposable loopback database")?;
    let scratch = Scratch::new()?;
    cli(&binary, &["migrate", &url])?;
    let bytes = std::fs::read(&binary).map_err(|e| e.to_string())?;
    println!("{}", serde_json::json!({"actual_server_digest": blake3::hash(&bytes).to_hex().to_string(), "driver_digest": blake3::hash(&std::fs::read(std::env::current_exe().map_err(|e|e.to_string())?).map_err(|e|e.to_string())?).to_hex().to_string(), "release": release, "evidence": "recovery-drill"}));

    let realm = fresh(&binary, &url, release, "rollback")?;
    let mut host = writer(&binary, &url, &realm)?;
    let mut ingress = store(&url, &binary)?;
    let before = ingress.health(&realm)?;
    let mut db = database(&url)?;
    db.batch_execute("CREATE OR REPLACE FUNCTION verification_reject_journal() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION 'verification before-commit failure'; END $$;").map_err(|e| e.to_string())?;
    let trigger = format!("verification_reject_{}", std::process::id());
    db.batch_execute(&format!("CREATE TRIGGER {trigger} BEFORE INSERT ON journal_batches FOR EACH ROW WHEN (NEW.realm = '{realm}') EXECUTE FUNCTION verification_reject_journal()")).map_err(|e| e.to_string())?;
    let outcome = (|| {
        host.send("advance 1")?;
        let failed = host.line()?;
        ensure(failed.contains("verification before-commit failure"), &failed)
    })();
    // Remove the failpoint even when the expected response differs.
    let cleanup = db.batch_execute(&format!("DROP TRIGGER {trigger} ON journal_batches")).map_err(|e|e.to_string());
    if let Err(e) = &cleanup { eprintln!("failpoint cleanup: {e}"); }
    outcome?; cleanup?; drop(host);
    ensure(ingress.health(&realm)?.position == before.position, "failed batch changed durable position")?;
    let mut recovered = writer(&binary, &url, &realm)?;
    recovered.ok("advance 1")?;
    drop(recovered);
    println!("{}", serde_json::json!({"case":"A41-before-commit", "status":"pass", "host":"actual-server"}));

    let realm = fresh(&binary,&url,release,"killed-before-commit")?;
    let mut host = writer(&binary,&url,&realm)?;
    let before_digest = actual_digest(&mut host)?;
    let before = ingress.health(&realm)?;
    let lock = 1_000_000_000i64 + i64::from(std::process::id());
    let trigger = format!("verification_journal_wait_{}",std::process::id());
    db.batch_execute(&format!("CREATE OR REPLACE FUNCTION verification_block_journal() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN PERFORM pg_advisory_xact_lock({lock}); RETURN NEW; END $$; CREATE TRIGGER {trigger} BEFORE INSERT ON journal_batches FOR EACH ROW WHEN (NEW.realm = '{realm}') EXECUTE FUNCTION verification_block_journal(); SELECT pg_advisory_lock({lock})")).map_err(|e|e.to_string())?;
    let killed = (|| {
        host.send("advance 1")?;
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        loop {
            let waiting:i64 = db.query_one("SELECT count(*) FROM pg_locks WHERE locktype='advisory' AND NOT granted AND objid::bigint=$1",&[&lock]).map_err(|e|e.to_string())?.get(0);
            if waiting > 0 { break; }
            ensure(std::time::Instant::now() < deadline,"server did not reach blocked journal insertion before commit")?;
            std::thread::sleep(Duration::from_millis(10));
        }
        // The lock wait is the observed transaction boundary, after speculative application
        // and before journal insertion. Killing the owner cannot acknowledge a commit.
        drop(host);
        Ok::<_,String>(())
    })();
    let cleanup = db.batch_execute(&format!("SELECT pg_advisory_unlock({lock}); DROP TRIGGER {trigger} ON journal_batches")).map_err(|e|e.to_string());
    if let Err(e) = &cleanup { eprintln!("journal crash failpoint cleanup: {e}"); }
    killed?; cleanup?;
    ensure(ingress.health(&realm)?.position == before.position,"precommit process kill changed committed head")?;
    let mut recovered = writer(&binary,&url,&realm)?;
    ensure(actual_digest(&mut recovered)? == before_digest,"precommit kill recovery retained speculative mutation")?;
    recovered.ok("advance 1")?; drop(recovered);
    println!("{}",serde_json::json!({"case":"A41-killed-before-commit","status":"pass","host":"actual-server","fault":"observe blocked journal INSERT through pg_locks, then kill writer before releasing lock"}));

    let realm = fresh(&binary, &url, release, "fence")?;
    let mut old = writer(&binary, &url, &realm)?;
    let newer = writer(&binary, &url, &realm)?;
    old.send("advance 1")?;
    let failed = old.line()?;
    ensure(failed.contains("fenced"), &failed)?;
    ensure(ingress.health(&realm)?.position == "0", "fenced writer changed head")?;
    drop(old); drop(newer);
    println!("{}", serde_json::json!({"case":"A42", "status":"pass", "host":"actual-server"}));

    let realm = fresh(&binary, &url, release, "restart")?;
    let mut host = writer(&binary, &url, &realm)?;
    host.ok("advance 2")?;
    host.ok("checkpoint")?;
    let before = ingress.health(&realm)?;
    drop(host);
    let recovered = writer(&binary, &url, &realm)?;
    let after = ingress.health(&realm)?;
    ensure(before.horizon == after.horizon && before.position == after.position, "restart changed committed frontier")?;
    drop(recovered);
    println!("{}", serde_json::json!({"case":"A41-after-commit", "status":"pass", "host":"actual-server", "boundary":"after successful acknowledgement; lost acknowledgement is separate"}));

    let realm = fresh(&binary, &url, release, "unknown")?;
    let proxy = server_proxy::CommitProxy::start(&url)?;
    let mut host = writer(&binary, &proxy.url, &realm)?;
    let before = ingress.health(&realm)?;
    proxy.arm();
    host.send("advance 1")?;
    let failure = host.line()?;
    ensure(failure.contains("uncertain"), &failure)?;
    drop(host);
    proxy.finish()?;
    let after = ingress.health(&realm)?;
    let expected = before.position.parse::<u64>().map_err(|e|e.to_string())? + 1;
    ensure(after.position == expected.to_string(), "lost response incorrectly treated as rollback")?;
    let recovered = writer(&binary,&url,&realm)?;
    ensure(ingress.health(&realm)?.horizon == SimTime(1).into(), "unknown outcome recovery lost committed horizon")?;
    drop(recovered);
    println!("{}",serde_json::json!({"case":"A41-lost-commit-ack", "status":"pass", "host":"actual-server", "fault":"actual PostgreSQL COMMIT completion dropped"}));

    let realm = fresh(&binary, &url, release, "scope")?;
    let mut host = writer(&binary, &url, &realm)?;
    host.send("grant alice 0")?;
    let generation: AuthorityGeneration = serde_json::from_str(&host.line()?).map_err(|e|e.to_string())?;
    ensure(host.line()?.contains("\"ok\":true"), "grant failed")?;
    let payload = a2_release::canonical_json(&a2_server::Command { actor: PlayerId(0), generation, not_before: SimTime(10).into(), expires: None,
        intent: Intent::Act { opportunity: u32::MAX, turn: Turn { acts: vec![], action: Action::Wait { minutes: 2 } } } }).map_err(|e|e.to_string())?;
    ensure(ingress.submit(&realm,"alice","scoped",&payload)?.state == ReceiptState::Received, "ingress mislabeled application")?;
    ensure(ingress.submit(&realm,"alice","scoped",&payload)?.state == ReceiptState::Received, "retry changed receipt")?;
    let mut conflict: a2_server::Command = serde_json::from_slice(&payload).map_err(|e|e.to_string())?;
    conflict.not_before = SimTime(11).into();
    let conflict = a2_release::canonical_json(&conflict).map_err(|e|e.to_string())?;
    ensure(ingress.submit(&realm,"alice","scoped",&conflict).unwrap_err().contains("conflict"), "payload conflict accepted")?;
    ensure(ingress.receipt(&realm,"bob","scoped").is_err(), "receipt crossed principal")?;
    host.ok("advance 0")?;
    host.send("revoke alice 0")?;
    let _revoked: AuthorityGeneration = serde_json::from_str(&host.line()?).map_err(|e|e.to_string())?;
    ensure(host.line()?.contains("\"ok\":true"), "revoke failed")?;
    host.ok("advance 10")?;
    ensure(ingress.receipt(&realm,"alice","scoped")?.state == ReceiptState::Rejected, "revoked accepted request was applied")?;
    let first = ingress.events_since(&realm,"alice",0,-1,64)?;
    ensure(!first.is_empty(), "no committed output")?;
    let second = ingress.events_since(&realm,"alice",0,-1,64)?;
    ensure(first.iter().map(|e|&e.id).eq(second.iter().map(|e|&e.id)), "unacknowledged output lost stable identity")?;
    ensure(ingress.events_since(&realm,"bob",0,-1,64)?.is_empty(), "output crossed principal")?;
    let lock = i64::from(std::process::id());
    db.batch_execute(&format!("CREATE OR REPLACE FUNCTION verification_block_ack() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN PERFORM pg_advisory_xact_lock({lock}); RETURN NEW; END $$;")).map_err(|e|e.to_string())?;
    let trigger = format!("verification_ack_{}",std::process::id());
    db.batch_execute(&format!("CREATE TRIGGER {trigger} BEFORE UPDATE ON outbox FOR EACH ROW WHEN (NEW.realm = '{realm}' AND NEW.delivered) EXECUTE FUNCTION verification_block_ack(); SELECT pg_advisory_lock({lock})")).map_err(|e|e.to_string())?;
    let publication_result = (|| {
        host.send("publish")?;
        let printed:serde_json::Value = serde_json::from_str(&host.line()?).map_err(|e|e.to_string())?;
        let id = printed.pointer("/event/id").and_then(|v|v.as_str()).ok_or("publish did not print event identity")?.to_owned();
        // PostgreSQL blocks acknowledgement behind the held lock after stdout flush.
        drop(host);
        ensure(ingress.events(&realm,"alice",64)?.iter().any(|e|e.id == id), "printed event disappeared before acknowledgement")?;
        Ok::<_,String>(id)
    })();
    let cleanup = db.batch_execute(&format!("DROP TRIGGER {trigger} ON outbox; SELECT pg_advisory_unlock({lock})")).map_err(|e|e.to_string());
    if let Err(e) = &cleanup { eprintln!("ack failpoint cleanup: {e}"); }
    let published_id = publication_result?; cleanup?;
    let mut redelivery = writer(&binary,&url,&realm)?;
    redelivery.send("publish")?;
    let mut repeated = false;
    for _ in 0..65 {
        let line = redelivery.line()?;
        if line.contains("\"ok\":true") { break; }
        let event:serde_json::Value = serde_json::from_str(&line).map_err(|e|e.to_string())?;
        repeated |= event.pointer("/event/id").and_then(|v|v.as_str()) == Some(published_id.as_str());
    }
    ensure(repeated,"actual gateway did not redeliver the printed event")?;
    drop(redelivery);
    println!("{}",serde_json::json!({"case":"A41-after-publish-before-ack", "status":"pass", "host":"actual-server", "fault":"ack blocked by PostgreSQL advisory lock; kill after observing flushed publication", "event":published_id}));
    let mut diagnostic = RealmWriter::take_over(store(&url,&binary)?, &realm)?;
    ensure(diagnostic.observe("alice",PlayerId(0),generation).is_err(), "revoked generation read current observation")?;
    drop(diagnostic);
    println!("{}", serde_json::json!({"case":"A44", "status":"pass", "host":"actual-server + separately nominated library reader", "historical_receipts_after_revoke":"permitted", "cursor":"principal-scoped; generation checked when reading observation"}));

    for (label,sql,reason) in [
        ("corrupt", "UPDATE checkpoints SET snapshot_digest=decode(repeat('00',32),'hex') WHERE realm=$1", "checkpoint byte digest mismatch"),
        ("missing-release", "UPDATE releases SET artifact_path='/nonexistent-aincrad-verification-release' WHERE release_id=(SELECT release_id FROM realm_head WHERE realm=$1)", "missing or incompatible archived release"),
    ] {
        let realm = fresh(&binary,&url,release,label)?;
        // Releases are shared, so restore the archived path immediately after this one check.
        db.execute(sql,&[&realm]).map_err(|e|e.to_string())?;
        let outcome = cli(&binary,&["writer",&url,&realm]);
        if label == "missing-release" {
            db.execute("UPDATE releases SET artifact_path=$2 WHERE release_id=(SELECT release_id FROM realm_head WHERE realm=$1)",&[&realm,&release]).map_err(|e|e.to_string())?;
        }
        match outcome {
            Err(e) => ensure(e.contains(reason),&e)?,
            Ok(_) => return Err(format!("{label}: invalid recovery became ready")),
        }
        println!("{}",serde_json::json!({"case":format!("A43-{label}"),"status":"pass","host":"actual-server"}));
    }
    let realm = fresh(&binary,&url,release,"gap")?;
    let mut host = writer(&binary,&url,&realm)?;
    host.ok("advance 1")?; drop(host);
    db.execute("DELETE FROM journal_batches WHERE realm=$1 AND position=1",&[&realm]).map_err(|e|e.to_string())?;
    match cli(&binary,&["writer",&url,&realm]) {
        Err(e) => ensure(e.contains("missing journal"),&e)?,
        Ok(_) => return Err("journal gap recovered".into()),
    }
    println!("{}",serde_json::json!({"case":"A43-gap","status":"pass","host":"actual-server"}));
    let realm = fresh(&binary,&url,release,"wrong-build")?;
    // Mutate only the disposable realm's required executable identity, retaining its real executable.
    db.batch_execute("INSERT INTO runtime_builds (build_id,engine_identity,executable_path) VALUES (repeat('0',64),'verification-invalid','missing-server') ON CONFLICT DO NOTHING").map_err(|e|e.to_string())?;
    db.execute("UPDATE realm_head SET runtime_build_id=repeat('0',64) WHERE realm=$1",&[&realm]).map_err(|e|e.to_string())?;
    match cli(&binary,&["writer",&url,&realm]) {
        Err(e) => ensure(e.contains("runtime build mismatch"),&e)?,
        Ok(_) => return Err("wrong executable identity recovered".into()),
    }
    println!("{}",serde_json::json!({"case":"A43-wrong-build","status":"pass","host":"actual-server", "scope":"durable identity mismatch; altered actual executable checked separately below"}));
    let realm = fresh(&binary,&url,release,"altered-executable")?;
    let altered = scratch.0.join("a2-server-altered-bytes");
    std::fs::copy(&binary,&altered).map_err(|e|e.to_string())?;
    let mut file = std::fs::OpenOptions::new().append(true).open(&altered).map_err(|e|e.to_string())?;
    file.write_all(&[0]).map_err(|e|e.to_string())?; drop(file);
    let altered_digest = blake3::hash(&std::fs::read(&altered).map_err(|e|e.to_string())?);
    ensure(altered_digest != blake3::hash(&bytes),"alternate executable identity did not change")?;
    match cli(&altered,&["writer",&url,&realm]) {
        Err(e) => ensure(e.contains("runtime build mismatch"),&e)?,
        Ok(_) => return Err("altered executable bytes recovered original realm".into()),
    }
    ensure(blake3::hash(&std::fs::read(&binary).map_err(|e|e.to_string())?) == blake3::hash(&bytes),"original executable changed")?;
    println!("{}",serde_json::json!({"case":"A43-altered-executable","status":"pass","host":"actual copied server executable","scope":"same code, harmless trailing byte; different executable digest, not different semantics","altered_digest":altered_digest.to_hex().to_string()}));
    applied_retry(&binary,&url,release,&scratch)?;
    Ok(())
}
