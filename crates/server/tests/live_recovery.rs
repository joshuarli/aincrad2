//! Local process recovery uses the same artifact and causal session as the virtual host.
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use a2_base::SimTime;
use a2_release::{EngineDescriptor, LoadedRelease};
use a2_runtime::{GameSession, SimInstant};
use a2_server::{RealmWriter, Store};

fn advance(game: &mut GameSession, horizon: SimInstant, budget: u32) {
    loop {
        let result = game.advance_through(horizon, budget).unwrap();
        if !result.more_due { break; }
        assert!(result.work > 0, "due work must make progress");
    }
}
fn virtual_session(release: &LoadedRelease) -> GameSession {
    GameSession::new(a2_sim::World::new_shared(release.packs().content().clone(), release.packs().battle().clone(), 17).told_in(release.packs().telling().clone()))
}
fn encounter_horizon(release: &LoadedRelease) -> SimInstant {
    let mut game = virtual_session(release);
    for _ in 0..10_000 {
        if game.world.active_encounters.iter().any(|encounter| !encounter.settled) {
            let horizon = game.now().checked_add_millis(500).unwrap();
            advance(&mut game, horizon, 4096);
            if game.world.active_encounters.iter().any(|encounter| !encounter.settled) { return horizon; }
        }
        let next_world = if !game.world.decision_queue.is_empty() || game.world.pending.is_some() { Some(game.world.time.into()) }
            else { game.world.queue.first_key_value().map(|((time, _), _)| SimInstant::from(*time)) };
        let next = next_world.into_iter().chain(game.world.next_encounter_instant()).min().expect("fixture must have future work");
        assert!(next.minute < SimTime(1440), "fixture must enter combat within one day");
        advance(&mut game, next, 4096);
    }
    panic!("fixture never entered a retained encounter");
}

#[test]
#[ignore = "requires explicit local PostgreSQL and compiled release"]
fn killed_mid_encounter_restores_and_matches_virtual_session() {
    let url = std::env::var("A2_SERVER_TEST_DATABASE").expect("set A2_SERVER_TEST_DATABASE");
    let path = PathBuf::from(std::env::var("A2_SERVER_TEST_RELEASE").expect("set A2_SERVER_TEST_RELEASE"));
    let release = a2_release::load(&path, &EngineDescriptor::current()).unwrap();
    let horizon = encounter_horizon(&release);
    let realm = format!("live-recovery-{}", std::process::id());
    let binary = Path::new(env!("CARGO_BIN_EXE_a2-server"));
    let mut store = Store::connect_nominated_build(&url, binary).unwrap();
    store.migrate().unwrap(); store.initialize(&realm, &path, 17).unwrap();
    let mut process = Command::new(binary).args(["writer", &url, &realm]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let mut output = BufReader::new(process.stdout.take().unwrap());
    let mut line = String::new(); output.read_line(&mut line).unwrap(); assert!(line.contains("ready"), "{line}");
    writeln!(process.stdin.as_mut().unwrap(), "advance-millis {} {}", horizon.minute.0, horizon.subminute_millis).unwrap();
    line.clear(); output.read_line(&mut line).unwrap(); assert!(line.contains("ok"), "{line}");
    writeln!(process.stdin.as_mut().unwrap(), "checkpoint").unwrap();
    line.clear(); output.read_line(&mut line).unwrap(); assert!(line.contains("ok"), "{line}");
    let mut database = a2_server::pg::Client::connect(&url, std::time::Duration::from_millis(a2_server::MAX_DATABASE_WAIT_MILLIS), std::time::Duration::from_millis(a2_server::MAX_DATABASE_SILENCE_MILLIS)).unwrap();
    let row = database.query_one("SELECT c.snapshot FROM realm_head h JOIN checkpoints c ON c.id=h.checkpoint WHERE h.realm=$1", &[&realm]).unwrap();
    let snapshot: Vec<u8> = row.get(0);
    let restored = GameSession::restore(release.packs().content(), release.packs().battle(), &snapshot).unwrap();
    assert!(restored.world.active_encounters.iter().any(|encounter| !encounter.settled), "crash point must retain actual combat");
    process.kill().unwrap(); assert!(!process.wait().unwrap().success());
    let mut writer = RealmWriter::take_over(Store::connect_nominated_build(&url, binary).unwrap(), &realm).unwrap();
    assert_eq!(writer.now().unwrap(), horizon, "outage cannot authorize wall catchup");
    assert_eq!(writer.digest().unwrap(), restored.digest());
    let mut reference = virtual_session(&release);
    advance(&mut reference, horizon, 1);
    assert_eq!(writer.digest().unwrap(), reference.digest(), "wall host and virtual trace differ before restart continuation");
    for offset in [1, 5, 20] {
        let end = horizon.checked_add_millis(offset * 60_000).unwrap();
        writer.advance(end).unwrap(); advance(&mut reference, end, 1);
        assert_eq!(writer.digest().unwrap(), reference.digest(), "restored live combat differs at {end:?}");
    }
    writer.checkpoint().unwrap();
    let digest = writer.digest().unwrap(); drop(writer);
    let recovered = RealmWriter::take_over(Store::connect_nominated_build(&url, binary).unwrap(), &realm).unwrap();
    assert_eq!(recovered.digest().unwrap(), digest);
}
