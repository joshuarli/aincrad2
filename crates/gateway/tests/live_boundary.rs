#![cfg(unix)]

use a2_server::bridge::{BridgeErrorCategory, BridgeIdentity, BridgePayload, JoinReceipt, JoinRefusal};
use a2_server::{Event, PublicationPayload, ReceiptState, RealmWriter, Store};
use a2_gateway::GatewayCommand;
use serde::Deserialize;
use serde_json::{json, Value};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command as Process, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const GATEWAY_SHUTDOWN_DEADLINE: Duration = Duration::from_secs(5);
const HTTP_IO_DEADLINE: Duration = Duration::from_secs(10);
const CHILD_STARTUP_DEADLINE: Duration = Duration::from_secs(10);
const SDK_DRIVER_DEADLINE: Duration = Duration::from_secs(100);
const CHILD_DIAGNOSTIC_LIMIT: usize = 16 * 1024;

struct TemporaryDirectory(PathBuf);

impl TemporaryDirectory {
    fn new() -> Self {
        let root = PathBuf::from(std::env::var_os("TMPDIR").expect("TMPDIR must point under .work/tmp"));
        let path = root.join(format!("gateway-boundary-{}", std::process::id()));
        match fs::remove_dir_all(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => panic!("cannot clear gateway test directory: {error}"),
        }
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TemporaryDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct ChildProcess {
    child: Child,
    process_name: &'static str,
    startup: Receiver<Result<String, String>>,
    stderr_capture: Arc<Mutex<Vec<u8>>>,
    stderr_output: Option<String>,
    stdout_reader: Option<JoinHandle<()>>,
    stderr_reader: Option<JoinHandle<()>>,
}

impl ChildProcess {
    fn new(mut child: Child, process_name: &'static str) -> Self {
        let stdout = child.stdout.take().expect("child stdout is piped");
        let stderr = child.stderr.take().expect("child stderr is piped");
        let (startup_sender, startup) = mpsc::sync_channel(1);
        let stdout_reader = thread::spawn(move || {
            let mut stdout = BufReader::new(stdout);
            let mut line = String::new();
            let result = stdout.read_line(&mut line)
                .map(|_| line)
                .map_err(|error| error.to_string());
            let _ = startup_sender.send(result);
            let _ = std::io::copy(&mut stdout, &mut std::io::sink());
        });
        let stderr_capture = Arc::new(Mutex::new(Vec::with_capacity(CHILD_DIAGNOSTIC_LIMIT)));
        let stderr_target = Arc::clone(&stderr_capture);
        let stderr_reader = thread::spawn(move || {
            let mut stderr = stderr;
            let mut buffer = [0; 1024];
            loop {
                match stderr.read(&mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(read) => {
                        let mut captured = stderr_target.lock().expect("stderr buffer is not poisoned");
                        let remaining = CHILD_DIAGNOSTIC_LIMIT.saturating_sub(captured.len());
                        captured.extend_from_slice(&buffer[..read.min(remaining)]);
                    }
                }
            }
        });
        Self {
            child,
            process_name,
            startup,
            stderr_capture,
            stderr_output: None,
            stdout_reader: Some(stdout_reader),
            stderr_reader: Some(stderr_reader),
        }
    }

    fn read_startup_line(&mut self) -> String {
        self.read_startup_line_with_deadline(CHILD_STARTUP_DEADLINE)
    }

    fn read_startup_line_with_deadline(&mut self, deadline: Duration) -> String {
        match self.startup.recv_timeout(deadline) {
            Ok(Ok(line)) if !line.is_empty() => line,
            Ok(Ok(_)) => self.fail_startup("child exited before announcing readiness"),
            Ok(Err(error)) => self.fail_startup(&format!("cannot read child readiness: {error}")),
            Err(mpsc::RecvTimeoutError::Timeout) => self.fail_startup(&format!("readiness exceeded {deadline:?}")),
            Err(mpsc::RecvTimeoutError::Disconnected) => self.fail_startup("readiness reader stopped"),
        }
    }

    fn fail_startup(&mut self, reason: &str) -> ! {
        let stderr = self.stop_now();
        let status = self.child.try_wait().ok().flatten();
        panic!("{} {reason}; child status {status:?}; stderr: {stderr}", self.process_name)
    }

    fn finish_readers(&mut self) -> String {
        if let Some(reader) = self.stdout_reader.take() {
            let _ = reader.join();
        }
        if self.stderr_output.is_none() {
            if let Some(reader) = self.stderr_reader.take() {
                let _ = reader.join();
            }
            self.stderr_output = Some(self.stderr_snapshot());
        }
        self.stderr_output.clone().expect("stderr capture is complete")
    }

    fn stderr_snapshot(&self) -> String {
        let captured = self.stderr_capture.lock().expect("stderr buffer is not poisoned");
        String::from_utf8_lossy(&captured).into_owned()
    }

    fn status_after_failure(&mut self) -> (Option<std::process::ExitStatus>, String) {
        match self.child.try_wait().unwrap() {
            Some(status) => (Some(status), self.finish_readers()),
            None => (None, self.stderr_snapshot()),
        }
    }

    fn wait_for_success(&mut self, timeout: Duration) {
        let deadline = Instant::now() + timeout;
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                let stderr = self.finish_readers();
                assert!(status.success(), "{} exited with {status}; stderr: {stderr}", self.process_name);
                return;
            }
            if Instant::now() >= deadline {
                let stderr = self.stop_now();
                panic!("{} exceeded its {timeout:?} deadline; stderr: {stderr}", self.process_name);
            }
            thread::sleep(Duration::from_millis(20));
        }
    }

    fn stop_with_sigterm(&mut self) {
        if let Some(status) = self.child.try_wait().unwrap() {
            let stderr = self.finish_readers();
            assert!(status.success(), "child exited before SIGTERM with {status}; stderr: {stderr}");
            return;
        }
        let pid = self.child.id().to_string();
        let status = Process::new("kill").arg("-TERM").arg(pid).status().unwrap();
        assert!(status.success(), "could not signal gateway process");
        let deadline = Instant::now() + GATEWAY_SHUTDOWN_DEADLINE;
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                let stderr = self.finish_readers();
                assert!(status.success(), "gateway did not shut down cleanly: {stderr}");
                return;
            }
            if Instant::now() >= deadline {
                let _ = self.child.kill();
                let _ = self.child.wait();
                let stderr = self.finish_readers();
                panic!("gateway shutdown exceeded five seconds: {stderr}");
            }
            thread::sleep(Duration::from_millis(20));
        }
    }

    fn stop_now(&mut self) -> String {
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
        self.finish_readers()
    }
}

impl Drop for ChildProcess {
    fn drop(&mut self) {
        let _ = self.stop_now();
    }
}

#[derive(Debug, Deserialize)]
struct HttpEnvelope {
    protocol: u32,
    realm: Option<String>,
    result: HttpResult,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum HttpResult {
    Ok(BridgePayload),
    Err(HttpFailure),
}

#[derive(Debug, Deserialize)]
struct HttpFailure {
    category: BridgeErrorCategory,
    message: String,
}

#[derive(Debug, PartialEq, Eq)]
struct ReceiptSnapshot {
    request_id: String,
    state: ReceiptState,
    normalized_order: Option<u32>,
    position: Option<String>,
    reason: Option<String>,
    has_turn_report: bool,
}

#[derive(Deserialize)]
struct SdkDriverReceipt {
    request_id: String,
    state: ReceiptState,
    normalized_order: Option<u32>,
}

#[derive(Deserialize)]
struct SdkDriverOutput {
    request_id: String,
    gateway_command: GatewayCommand,
    status: String,
    receipt: SdkDriverReceipt,
    lifecycle_event: a2_protocol::LifecycleEvent,
}

#[test]
#[ignore = "requires A2_SERVER_TEST_DATABASE, A2_SERVER_TEST_RELEASE and A2_SERVER_TEST_SERVER_BINARY"]
fn two_profiles_restart_without_duplicate_effects() {
    let database_url = std::env::var("A2_SERVER_TEST_DATABASE").expect("set A2_SERVER_TEST_DATABASE");
    let release_path = PathBuf::from(std::env::var_os("A2_SERVER_TEST_RELEASE").expect("set A2_SERVER_TEST_RELEASE"));
    let server_binary = PathBuf::from(std::env::var_os("A2_SERVER_TEST_SERVER_BINARY").expect("set A2_SERVER_TEST_SERVER_BINARY"));
    let gateway_binary = PathBuf::from(env!("CARGO_BIN_EXE_a2-gateway"));
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let scratch = TemporaryDirectory::new();
    let socket_path = scratch.path().join("writer.sock");
    assert!(socket_path.as_os_str().as_bytes().len() < 100);
    let realm = format!("gateway-test-{}-{nonce}", std::process::id());

    let release = a2_release::load(&release_path, &a2_release::EngineDescriptor::current()).unwrap();
    let assert_safe_observation = |observation: &a2_protocol::Observation| {
        let location = release.packs().content().locations.get(observation.me.location.index())
            .expect("profile observation references a release location");
        assert!(location.safe, "profile must remain in a safe location");
        assert!(observation.battle.is_none(), "safe-town profile must not have an active battle");
    };
    let mut store = Store::connect_nominated_build(&database_url, &server_binary).unwrap();
    store.migrate().unwrap();
    store.initialize(&realm, &release_path, 17).unwrap();
    let mut writer = RealmWriter::take_over(
        Store::connect_nominated_build(&database_url, &server_binary).unwrap(),
        &realm,
    )
    .unwrap();
    writer.advance(a2_runtime::SimInstant::ZERO).unwrap();
    let alice_actor = serde_json::from_value(json!(1)).unwrap();
    let bob_actor = serde_json::from_value(json!(2)).unwrap();
    let alice_generation = writer.claim_profile("alice", alice_actor).unwrap();
    let bob_generation = writer.claim_profile("bob", bob_actor).unwrap();
    assert_safe_observation(&writer.observe("alice", alice_actor, alice_generation).unwrap());
    assert_safe_observation(&writer.observe("bob", bob_actor, bob_generation).unwrap());
    let setup_alice_opportunity = writer
        .opportunities("alice", alice_actor, alice_generation)
        .unwrap()
        .into_iter()
        .next()
        .expect("Alice has an open setup opportunity");
    let setup_bob_opportunity = writer
        .opportunities("bob", bob_actor, bob_generation)
        .unwrap()
        .into_iter()
        .next()
        .expect("Bob has an open setup opportunity");
    assert_eq!(setup_alice_opportunity.cutoff, setup_bob_opportunity.cutoff);
    let cutoff_millis = instant_millis(&serde_json::to_value(setup_alice_opportunity.cutoff).unwrap());
    let prepared_horizon_millis = cutoff_millis.checked_sub(15_000).expect("opportunity has a fifteen-second setup margin");
    let prepared_horizon = serde_json::from_value(json!({
        "minute": prepared_horizon_millis / 60_000,
        "subminute_millis": prepared_horizon_millis % 60_000
    }))
    .unwrap();
    writer.advance(prepared_horizon).unwrap();
    assert_safe_observation(&writer.observe("alice", alice_actor, alice_generation).unwrap());
    assert_safe_observation(&writer.observe("bob", bob_actor, bob_generation).unwrap());
    let prepared_alice_opportunity = writer.opportunities("alice", alice_actor, alice_generation).unwrap().remove(0);
    let prepared_bob_opportunity = writer.opportunities("bob", bob_actor, bob_generation).unwrap().remove(0);
    assert_eq!(prepared_alice_opportunity.cutoff, setup_alice_opportunity.cutoff);
    assert_eq!(prepared_bob_opportunity.cutoff, setup_alice_opportunity.cutoff);
    let alice_cutoff_millis = instant_millis(&serde_json::to_value(prepared_alice_opportunity.cutoff).unwrap());
    let bob_cutoff_millis = instant_millis(&serde_json::to_value(prepared_bob_opportunity.cutoff).unwrap());
    assert_eq!(alice_cutoff_millis, bob_cutoff_millis);
    writer.checkpoint().unwrap();
    drop(writer);

    let first_gateway = start_gateway(&gateway_binary, &socket_path);
    let join_path = format!("/v1/realms/{realm}/profiles/alice/join");
    assert_error(
        post_json(
            first_gateway.address,
            &join_path,
            "incompatible-join-request",
            br#"{"protocol":0}"#,
        ),
        426,
        BridgeErrorCategory::IncompatibleVersion,
    );
    let pace_started = Instant::now();
    let mut writer_process = start_writer(&server_binary, &database_url, &realm, &socket_path);
    let alice_path = format!("/v1/realms/{realm}/profiles/alice");
    let bob_path = format!("/v1/realms/{realm}/profiles/bob");
    let (alice_status, alice_response) = get_json(first_gateway.address, &alice_path);
    let (bob_status, bob_response) = get_json(first_gateway.address, &bob_path);
    assert_eq!(alice_status, 200);
    assert_eq!(bob_status, 200);
    assert_eq!(alice_response.protocol, a2_protocol::PROTOCOL_VERSION);
    assert_eq!(bob_response.protocol, a2_protocol::PROTOCOL_VERSION);
    assert_eq!(alice_response.realm.as_deref(), Some(realm.as_str()));
    assert_eq!(bob_response.realm.as_deref(), Some(realm.as_str()));
    let alice = profile_identity(alice_response);
    let bob = profile_identity(bob_response);
    assert_eq!(alice.actor.0, 1);
    assert_eq!(bob.actor.0, 2);
    assert_eq!(alice.release, bob.release);
    assert!(!alice.position.is_empty());
    assert!(!bob.position.is_empty());
    let join_body = serde_json::to_vec(&json!({ "protocol": a2_protocol::PROTOCOL_VERSION })).unwrap();
    let (join_status, join_response) = post_json(
        first_gateway.address,
        &join_path,
        "already-claimed-join",
        &join_body,
    );
    assert_eq!(join_status, 200);
    match join_response.result {
        HttpResult::Ok(BridgePayload::Join {
            receipt: a2_server::bridge::JoinReceipt::Refused {
                request_id,
                reason: a2_server::bridge::JoinRefusal::ProfileUsed,
            },
        }) => assert_eq!(request_id, "already-claimed-join"),
        _ => panic!("joining an active profile must return a typed profile-used receipt"),
    }
    let alice_events_path = format!("{alice_path}/events");
    let (events_status, events_response) = get_json(first_gateway.address, &alice_events_path);
    assert_eq!(events_status, 200);
    let initial_events = events_snapshot(events_response);
    let resume_cursor = initial_events.cursor.clone().expect("profile claim publishes a resumable event cursor");
    let (observation_status, observation_response) = get_json(
        first_gateway.address,
        &format!("{alice_path}/observation"),
    );
    assert_eq!(observation_status, 200);
    let (observation_position, offered_opportunities) = match observation_response.result {
        HttpResult::Ok(BridgePayload::Observation { identity, opportunities, .. }) => (identity.position, opportunities),
        HttpResult::Ok(payload) => panic!("expected Alice observation, got {payload:?}"),
        HttpResult::Err(error) => panic!("Alice observation failed: {:?}: {}", error.category, error.message),
    };
    let opportunities_position = observation_position.clone();
    let (opportunity, opened, alice_cutoff) = first_opportunity_fields(offered_opportunities, alice.actor.0);
    let command_path = format!("{alice_path}/commands");
    let request_id = "restart-idempotency-key";
    let bob_command_path = format!("{bob_path}/commands");
    let bob_request_id = "bob-progress-while-alice-disconnected";
    let (bob_observation_status, bob_observation_response) = get_json(
        first_gateway.address,
        &format!("{bob_path}/observation"),
    );
    assert_eq!(bob_observation_status, 200);
    let (_bob_observation_position, bob_opportunities) = match bob_observation_response.result {
        HttpResult::Ok(BridgePayload::Observation { identity, opportunities, .. }) => (identity.position, opportunities),
        HttpResult::Ok(payload) => panic!("expected Bob observation, got {payload:?}"),
        HttpResult::Err(error) => panic!("Bob observation failed: {:?}: {}", error.category, error.message),
    };
    let (bob_opportunity, bob_opened, bob_cutoff) = first_opportunity_fields(bob_opportunities, bob.actor.0);
    let bob_command: GatewayCommand = serde_json::from_value(json!({
        "protocol": a2_protocol::PROTOCOL_VERSION,
        "command": {
            "actor": bob.actor.0,
            "generation": bob.generation,
            "not_before": bob_opened,
            "expires": bob_cutoff,
            "intent": {"act": {
                "opportunity": bob_opportunity,
                "turn": {"acts": [], "action": {"wait": {"minutes": 1}}}
            }}
        }
    }))
    .unwrap();
    let bob_command_body = serde_json::to_vec(&bob_command).unwrap();
    let (bob_submit_status, bob_submit_response) = post_json(
        first_gateway.address,
        &bob_command_path,
        bob_request_id,
        &bob_command_body,
    );
    assert_eq!(bob_submit_status, 200);
    let queued_bob = receipt_snapshot(bob_submit_response);
    assert_eq!(queued_bob.request_id, bob_request_id);
    assert!(matches!(queued_bob.state, ReceiptState::Received | ReceiptState::Accepted));
    let sdk_driver = std::env::var_os("A2_SERVER_TEST_SDK_BUN").map(PathBuf::from);
    let sdk_result = sdk_driver.as_ref().map(|bun| {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_sdk_driver(
                bun,
                first_gateway.address,
                &realm,
                "alice",
                request_id,
                alice.actor.0,
                alice.generation.0,
                None,
            )
        })) {
            Ok(output) => output,
            Err(failure) => {
                let message = failure
                    .downcast_ref::<String>()
                    .map(String::as_str)
                    .or_else(|| failure.downcast_ref::<&str>().copied())
                    .unwrap_or("Bun SDK live driver panicked");
                let (writer_status, writer_stderr) = writer_process.status_after_failure();
                let writer_health = writer_health(&database_url, &server_binary, &realm);
                let receipt = Store::connect_nominated_build(&database_url, &server_binary)
                    .and_then(|mut store| store.receipt(&realm, "alice", request_id))
                    .map(|receipt| {
                        format!(
                            "state={:?}, normalized_order={:?}, position={:?}, reason={:?}",
                            receipt.state, receipt.normalized_order, receipt.position, receipt.reason
                        )
                    })
                    .unwrap_or_else(|error| format!("unavailable: {error}"));
                let actor_events = Store::connect_nominated_build(&database_url, &server_binary)
                    .and_then(|mut store| store.events_since(&realm, "alice", 0, -1, a2_protocol::MAX_EVENT_PAGE))
                    .map(|events| format!("{events:?}"))
                    .unwrap_or_else(|error| format!("unavailable: {error}"));
                let current_outcome = get_json(
                    first_gateway.address,
                    &format!("{alice_path}/observation"),
                ).1;
                let current_outcome = match current_outcome.result {
                    HttpResult::Ok(BridgePayload::Observation { observation, .. }) => format!(
                        "last={:?}, party={:?}, raid={:?}, group={:?}, commitments={:?}",
                        observation.last_outcome,
                        observation.me.party,
                        observation.me.raid,
                        observation.me.group,
                        observation.commitments,
                    ),
                    HttpResult::Ok(payload) => format!("{payload:?}"),
                    HttpResult::Err(error) => format!("{:?}: {}", error.category, error.message),
                };
                panic!(
                    "{message}; prepared_horizon={prepared_horizon_millis}, opened={}, cutoff={}, opportunities_position={opportunities_position}, observation_position={observation_position}, pace_elapsed_ms={}, receipt={receipt}; actor events: {actor_events}; current outcome: {current_outcome}; writer status {writer_status:?}; writer health {writer_health:?}; writer stderr: {writer_stderr}",
                    instant_millis(&opened),
                    instant_millis(&alice_cutoff),
                    pace_started.elapsed().as_millis(),
                );
            }
        }
    });
    let command = sdk_result.as_ref().map_or_else(
        || {
            serde_json::from_value(json!({
                "protocol": a2_protocol::PROTOCOL_VERSION,
                "command": {
                    "actor": alice.actor.0,
                    "generation": alice.generation,
                    "not_before": opened.clone(),
                    "expires": null,
                    "intent": {"act": {
                        "opportunity": opportunity,
                        "turn": {"acts": [], "action": {"wait": {"minutes": 1}}}
                    }}
                }
            }))
            .unwrap()
        },
        |output| output.gateway_command.clone(),
    );
    let command_body = serde_json::to_vec(&command).unwrap();
    let actor_field = format!("\"actor\":{},", alice.actor.0);
    let duplicate_actor_field = format!("\"actor\":{},\"actor\":{},", alice.actor.0, bob.actor.0);
    let duplicate_body = String::from_utf8(command_body.clone())
        .unwrap()
        .replacen(&actor_field, &duplicate_actor_field, 1);
    assert_ne!(duplicate_body.as_bytes(), command_body);
    assert_error(
        post_json(
            first_gateway.address,
            &command_path,
            "duplicate-field-key",
            duplicate_body.as_bytes(),
        ),
        400,
        BridgeErrorCategory::InvalidInput,
    );
    let (first_status, first_command_response) = if sdk_result.is_some() {
        get_json(first_gateway.address, &format!("{command_path}/{request_id}"))
    } else {
        post_json(
            first_gateway.address,
            &command_path,
            request_id,
            &command_body,
        )
    };
    assert_eq!(first_status, 200);
    let queued_alice = receipt_snapshot(first_command_response);
    assert_eq!(queued_alice.request_id, request_id);
    if let Some(output) = &sdk_result {
        assert_eq!(output.request_id, request_id);
        assert_eq!(output.status, "max-steps");
        assert_eq!(output.receipt.request_id, request_id);
        assert_eq!(output.receipt.state, ReceiptState::Applied);
        assert_eq!(queued_alice.state, ReceiptState::Applied);
        assert_eq!(queued_alice.normalized_order, output.receipt.normalized_order);
        let order = output.receipt.normalized_order.expect("SDK driver returns an applied command order");
        assert_eq!(output.lifecycle_event.actor.0, alice.actor.0);
        assert_eq!(output.lifecycle_event.generation.0, alice.generation.0);
        assert_eq!(output.lifecycle_event.normalized_order, order);
        assert!(matches!(&output.lifecycle_event.outcome, a2_protocol::LifecycleOutcome::Completed { .. }));
    } else {
        assert!(matches!(queued_alice.state, ReceiptState::Received | ReceiptState::Accepted));
    }

    let bob_receipt = wait_for_receipt_state(
        first_gateway.address,
        &format!("{bob_command_path}/{bob_request_id}"),
        ReceiptState::Applied,
        HTTP_IO_DEADLINE,
        &mut writer_process,
        &database_url,
        &server_binary,
        &realm,
        "Bob's paced wait action",
    );
    assert!(bob_receipt.position.is_some());
    assert!(bob_receipt.has_turn_report);
    let mut database = a2_server::pg::Client::connect(
        &database_url,
        Duration::from_millis(a2_server::MAX_DATABASE_WAIT_MILLIS),
        Duration::from_millis(a2_server::MAX_DATABASE_SILENCE_MILLIS),
    )
    .unwrap();
    let bob_order: Option<i64> = database
        .query_one(
            "SELECT normalized_order FROM command_requests WHERE realm=$1 AND principal=$2 AND request_id=$3 AND state='applied'",
            &[&realm, &"bob", &bob_request_id],
        )
        .unwrap()
        .get(0);
    let bob_order = bob_order.expect("Bob's applied command owns a normalized causal order");
    assert_eq!(bob_receipt.normalized_order, Some(u32::try_from(bob_order).unwrap()));
    let bob_order_count: i64 = database
        .query_one(
            "SELECT count(*) FROM command_requests WHERE realm=$1 AND normalized_order=$2",
            &[&realm, &bob_order],
        )
        .unwrap()
        .get(0);
    assert_eq!(bob_order_count, 1, "Bob's applied action owns one causal order");

    let action_end_millis = cutoff_millis.checked_add(60_000).expect("one-minute action end fits");
    let until_action_end = Duration::from_millis(action_end_millis.saturating_sub(prepared_horizon_millis));
    let receipt_deadline = until_action_end.saturating_sub(pace_started.elapsed()) + Duration::from_secs(5);
    let applied_receipt = wait_for_receipt_state(
        first_gateway.address,
        &format!("{command_path}/{request_id}"),
        ReceiptState::Applied,
        receipt_deadline,
        &mut writer_process,
        &database_url,
        &server_binary,
        &realm,
        "Alice command after live SDK delivery",
    );
    assert!(applied_receipt.position.is_some());
    assert!(applied_receipt.has_turn_report);
    let alice_order: Option<i64> = database
        .query_one(
            "SELECT normalized_order FROM command_requests WHERE realm=$1 AND principal=$2 AND request_id=$3",
            &[&realm, &"alice", &request_id],
        )
        .unwrap()
        .get(0);
    let alice_order = alice_order.expect("Alice's applied command owns a normalized causal order");
    assert_eq!(applied_receipt.normalized_order, Some(u32::try_from(alice_order).unwrap()));
    assert_ne!(
        alice_order,
        bob_order,
        "Alice and Bob have distinct normalized command order"
    );

    assert_error(
        get_json(first_gateway.address, &format!("/v1/realms/{realm}/profiles/missing")),
        404,
        BridgeErrorCategory::MissingProfile,
    );

    for (path, actor) in [
        (format!("{alice_path}/observation"), alice.actor.0),
        (format!("{bob_path}/observation"), bob.actor.0),
        (format!("{bob_path}/opportunities"), bob.actor.0),
        (format!("{bob_path}/events"), bob.actor.0),
    ] {
        let (status, response) = get_json(first_gateway.address, &path);
        assert_eq!(status, 200);
        assert_eq!(response_identity_actor(response), actor);
    }

    let malformed_body = serde_json::to_vec(&json!({
        "protocol": a2_protocol::PROTOCOL_VERSION,
        "command": {"actor": alice.actor.0}
    }))
    .unwrap();
    let (malformed_status, malformed_response) = post_json(
        first_gateway.address,
        &command_path,
        "malformed-command",
        &malformed_body,
    );
    assert_error_response(malformed_status, malformed_response, 400, BridgeErrorCategory::InvalidInput);
    let incompatible_body = serde_json::to_vec(&json!({
        "protocol": a2_protocol::PROTOCOL_VERSION + 1,
        "command": {}
    }))
    .unwrap();
    let (incompatible_status, incompatible_response) = post_json(
        first_gateway.address,
        &command_path,
        "incompatible-command",
        &incompatible_body,
    );
    assert_error_response(incompatible_status, incompatible_response, 426, BridgeErrorCategory::IncompatibleVersion);

    let rejected_command: GatewayCommand = serde_json::from_value(json!({
        "protocol": a2_protocol::PROTOCOL_VERSION,
        "command": {
            "actor": alice.actor.0,
            "generation": alice.generation,
            "not_before": {"minute": 0, "subminute_millis": 0},
            "expires": null,
            "intent": {"act": {
                "opportunity": u32::MAX,
                "turn": {"acts": [], "action": {"wait": {"minutes": 2}}}
            }}
        }
    }))
    .unwrap();
    let rejected_body = serde_json::to_vec(&rejected_command).unwrap();
    let rejected_id = "rejected-opportunity";
    let (rejected_status, rejected_response) = post_json(
        first_gateway.address,
        &command_path,
        rejected_id,
        &rejected_body,
    );
    assert_eq!(rejected_status, 200);
    assert_eq!(receipt_snapshot(rejected_response).request_id, rejected_id);
    let rejected_receipt = wait_for_receipt_state(
        first_gateway.address,
        &format!("{command_path}/{rejected_id}"),
        ReceiptState::Rejected,
        HTTP_IO_DEADLINE,
        &mut writer_process,
        &database_url,
        &server_binary,
        &realm,
        "invalid opportunity rejection",
    );
    assert!(rejected_receipt.position.is_some());
    assert!(rejected_receipt.reason.as_ref().is_some_and(|reason| !reason.is_empty()));
    assert!(!rejected_receipt.has_turn_report);

    let mut first_gateway = first_gateway.process;
    first_gateway.stop_with_sigterm();
    writer_process.stop_now();
    let unavailable_gateway = start_gateway(&gateway_binary, &socket_path);
    assert_error(
        get_json(unavailable_gateway.address, &alice_path),
        503,
        BridgeErrorCategory::UnavailableWriter,
    );
    let mut unavailable_gateway = unavailable_gateway.process;
    unavailable_gateway.stop_with_sigterm();

    let mut restarted_writer = start_writer(&server_binary, &database_url, &realm, &socket_path);
    let second_gateway = start_gateway(&gateway_binary, &socket_path);
    let (alice_after_restart_status, alice_after_restart) = get_json(second_gateway.address, &alice_path);
    let (bob_after_restart_status, bob_after_restart) = get_json(second_gateway.address, &bob_path);
    assert_eq!(alice_after_restart_status, 200);
    assert_eq!(bob_after_restart_status, 200);
    let alice_after_restart = profile_identity(alice_after_restart);
    let bob_after_restart = profile_identity(bob_after_restart);
    assert_eq!(alice_after_restart.actor.0, alice.actor.0);
    assert_eq!(alice_after_restart.generation, alice.generation);
    assert_eq!(alice_after_restart.release, alice.release);
    assert!(alice_after_restart.position.parse::<u64>().unwrap() >= alice.position.parse::<u64>().unwrap());
    assert_eq!(bob_after_restart.actor.0, bob.actor.0);
    assert_eq!(bob_after_restart.generation, bob.generation);
    assert_eq!(bob_after_restart.release, bob.release);
    assert!(bob_after_restart.position.parse::<u64>().unwrap() >= bob.position.parse::<u64>().unwrap());

    let receipt_path = format!("{command_path}/{request_id}");
    let (receipt_status, receipt_response) = get_json(second_gateway.address, &receipt_path);
    assert_eq!(receipt_status, 200);
    assert_eq!(receipt_snapshot(receipt_response), applied_receipt);
    let (replay_status, replay_response) = post_json(
        second_gateway.address,
        &command_path,
        request_id,
        &command_body,
    );
    assert_eq!(replay_status, 200);
    assert_eq!(receipt_snapshot(replay_response), applied_receipt);

    let resumed_events_path = format!("{alice_events_path}?cursor={}", resume_cursor.replace(':', "%3A"));
    let (resumed_status, resumed_response) = get_json(second_gateway.address, &resumed_events_path);
    assert_eq!(resumed_status, 200);
    let resumed_events = events_snapshot(resumed_response);
    assert!(!resumed_events.ids.is_empty(), "events after Alice's disconnected cursor are retained");
    assert!(resumed_events.ids.iter().all(|id| !initial_events.ids.contains(id)));

    let receipt_count: i64 = database
        .query_one(
            "SELECT count(*) FROM command_requests WHERE realm=$1 AND principal=$2 AND request_id=$3",
            &[&realm, &"alice", &request_id],
        )
        .unwrap()
        .get(0);
    assert_eq!(receipt_count, 1);
    let normalized_order: Option<i64> = database
        .query_one(
            "SELECT normalized_order FROM command_requests WHERE realm=$1 AND principal=$2 AND request_id=$3",
            &[&realm, &"alice", &request_id],
        )
        .unwrap()
        .get(0);
    let normalized_order = normalized_order.expect("one applied request owns one normalized causal order");
    let causal_rows: i64 = database
        .query_one(
            "SELECT count(*) FROM command_requests WHERE realm=$1 AND normalized_order=$2",
            &[&realm, &normalized_order],
        )
        .unwrap()
        .get(0);
    assert_eq!(causal_rows, 1, "replaying the request does not allocate a second causal order");

    let enrollment_path = format!("/v1/realms/{realm}/profiles/charlie/join");
    let enrollment_request_id = "profile-enrollment-1";
    let enrollment_body = serde_json::to_vec(&json!({ "protocol": a2_protocol::PROTOCOL_VERSION })).unwrap();
    let (enrollment_status, enrollment_response) = post_json(
        second_gateway.address,
        &enrollment_path,
        enrollment_request_id,
        &enrollment_body,
    );
    assert_eq!(enrollment_status, 200);
    let enrollment_receipt = join_receipt(enrollment_response);
    let enrolled_identity = match &enrollment_receipt {
        JoinReceipt::Admitted { request_id, identity } => {
            assert_eq!(request_id, enrollment_request_id);
            identity.clone()
        }
        JoinReceipt::Refused { reason, .. } => panic!("profile admission was refused: {reason:?}"),
    };
    assert_ne!(enrolled_identity.actor, alice.actor);
    assert_ne!(enrolled_identity.actor, bob.actor);

    let (retry_status, retry_response) = post_json(
        second_gateway.address,
        &enrollment_path,
        enrollment_request_id,
        &enrollment_body,
    );
    assert_eq!(retry_status, 200);
    assert_eq!(join_receipt(retry_response), enrollment_receipt);

    let (conflict_status, conflict_response) = post_json(
        second_gateway.address,
        &enrollment_path,
        "profile-enrollment-different-key",
        &enrollment_body,
    );
    assert_eq!(conflict_status, 200);
    assert_eq!(
        join_receipt(conflict_response),
        JoinReceipt::Refused {
            request_id: "profile-enrollment-different-key".into(),
            reason: JoinRefusal::ProfileUsed,
        }
    );

    let enrolled_profile_path = format!("/v1/realms/{realm}/profiles/charlie");
    let (enrolled_profile_status, enrolled_profile_response) =
        get_json(second_gateway.address, &enrolled_profile_path);
    assert_eq!(enrolled_profile_status, 200);
    let profile_identity = profile_identity(enrolled_profile_response);
    assert_same_control_identity(&profile_identity, &enrolled_identity);
    let (enrolled_observation_status, enrolled_observation_response) = get_json(
        second_gateway.address,
        &format!("{enrolled_profile_path}/observation"),
    );
    assert_eq!(enrolled_observation_status, 200);
    match enrolled_observation_response.result {
        HttpResult::Ok(BridgePayload::Observation { identity, .. }) => {
            assert_same_control_identity(&identity, &enrolled_identity);
        }
        HttpResult::Ok(payload) => panic!("expected enrolled observation payload, got {payload:?}"),
        HttpResult::Err(error) => panic!("enrolled observation failed: {:?}: {}", error.category, error.message),
    }
    let (enrolled_events_status, enrolled_events_response) = get_json(
        second_gateway.address,
        &format!("{enrolled_profile_path}/events"),
    );
    assert_eq!(enrolled_events_status, 200);
    let enrolled_events = events_snapshot(enrolled_events_response);
    let join_events: Vec<_> = enrolled_events
        .events
        .iter()
        .filter_map(|event| match &event.payload {
            PublicationPayload::Join(receipt) => Some(receipt),
            _ => None,
        })
        .collect();
    assert_eq!(join_events, vec![&enrollment_receipt]);

    let mut second_gateway = second_gateway.process;
    second_gateway.stop_with_sigterm();
    restarted_writer.stop_now();
}

#[test]
#[ignore = "requires A2_SERVER_TEST_DATABASE, A2_SERVER_TEST_RELEASE, A2_SERVER_TEST_SERVER_BINARY, A2_SERVER_TEST_BATTLE_CHECKPOINT and A2_SERVER_TEST_SDK_BUN"]
fn live_battle_queues_offered_move_until_future_cutoff_through_http_gateway() {
    let database_url = std::env::var("A2_SERVER_TEST_DATABASE").expect("set A2_SERVER_TEST_DATABASE");
    let release_path = PathBuf::from(std::env::var_os("A2_SERVER_TEST_RELEASE").expect("set A2_SERVER_TEST_RELEASE"));
    let server_binary = PathBuf::from(std::env::var_os("A2_SERVER_TEST_SERVER_BINARY").expect("set A2_SERVER_TEST_SERVER_BINARY"));
    let checkpoint_path = PathBuf::from(
        std::env::var_os("A2_SERVER_TEST_BATTLE_CHECKPOINT").expect("set A2_SERVER_TEST_BATTLE_CHECKPOINT"),
    );
    let bun = PathBuf::from(std::env::var_os("A2_SERVER_TEST_SDK_BUN").expect("set A2_SERVER_TEST_SDK_BUN"));
    let gateway_binary = PathBuf::from(env!("CARGO_BIN_EXE_a2-gateway"));
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let realm = format!("gateway-battle-{}-{nonce}", std::process::id());
    let scratch = TemporaryDirectory::new();
    let socket_path = scratch.path().join("writer.sock");
    assert!(socket_path.as_os_str().as_bytes().len() < 100);

    let release = a2_release::load(&release_path, &a2_release::EngineDescriptor::current()).unwrap();
    let checkpoint = fs::read(&checkpoint_path).unwrap_or_else(|error| {
        panic!("cannot read battle fixture checkpoint {}: {error}", checkpoint_path.display())
    });
    let session = a2_runtime::GameSession::restore(
        release.packs().content(),
        release.packs().battle(),
        &checkpoint,
    )
    .unwrap_or_else(|error| panic!("cannot restore battle fixture checkpoint: {error}"));
    assert_eq!(session.now(), a2_runtime::SimInstant::ZERO);
    assert_eq!(session.position(), 0);
    let actor = session.world.players.first().expect("checkpoint has its actor population").id;
    assert_eq!(actor.0, 0);
    let initial_observation = session.observe(actor).unwrap();
    let initial_battle = initial_observation.battle.expect("checkpoint exposes an active battle decision");
    assert!(initial_battle.intents.iter().any(|intent| intent.ability.is_none() || intent.lands_in.is_none()));

    let mut store = Store::connect_nominated_build(&database_url, &server_binary).unwrap();
    store.migrate().unwrap();
    store.initialize(&realm, &release_path, 17).unwrap();
    let initialized = store.health(&realm).unwrap();
    assert_eq!(initialized.position, "0");
    assert_eq!(initialized.horizon, session.now());
    let mut database = a2_server::pg::Client::connect(
        &database_url,
        Duration::from_millis(a2_server::MAX_DATABASE_WAIT_MILLIS),
        Duration::from_millis(a2_server::MAX_DATABASE_SILENCE_MILLIS),
    )
    .unwrap();
    let initialized_checkpoint = database
        .query_one(
            "SELECT checkpoint FROM realm_head WHERE realm=$1 AND position=0 AND next_order=1",
            &[&realm],
        )
        .unwrap()
        .get::<Option<i64>>(0)
        .expect("initialized realm has its position-zero checkpoint");
    let snapshot_digest = a2_release::Digest::of(&checkpoint).bytes().to_vec();
    let execution_digest = session.digest().to_vec();
    let mut transaction = database.transaction().unwrap();
    assert_eq!(
        transaction
            .execute(
                "UPDATE checkpoints SET snapshot=$3,snapshot_digest=$4,execution_digest=$5 WHERE realm=$1 AND id=$2 AND position=0",
                &[&realm, &initialized_checkpoint, &checkpoint, &snapshot_digest, &execution_digest],
            )
            .unwrap(),
        1,
        "test fixture replaces exactly the fresh realm checkpoint",
    );
    assert_eq!(
        transaction
            .execute(
                "UPDATE realm_head SET execution_digest=$2 WHERE realm=$1 AND checkpoint=$3 AND position=0 AND next_order=1",
                &[&realm, &execution_digest, &initialized_checkpoint],
            )
            .unwrap(),
        1,
        "test fixture keeps the realm head and checkpoint digest aligned",
    );
    transaction.commit().unwrap();

    let mut writer = RealmWriter::take_over(
        Store::connect_nominated_build(&database_url, &server_binary).unwrap(),
        &realm,
    )
    .unwrap();
    assert_eq!(writer.now().unwrap(), session.now());
    assert_eq!(writer.position(), 0);
    let generation = writer.claim_profile("alice", actor).unwrap();
    let claimed_observation = writer.observe("alice", actor, generation).unwrap();
    assert!(claimed_observation.battle.is_some(), "checkpoint recovery retains its offered battle decision");
    drop(writer);

    let mut writer_process = start_writer(&server_binary, &database_url, &realm, &socket_path);
    let mut gateway_process = start_gateway(&gateway_binary, &socket_path);
    let profile_path = format!("/v1/realms/{realm}/profiles/alice");
    let (profile_status, profile_response) = get_json(gateway_process.address, &profile_path);
    assert_eq!(profile_status, 200);
    let identity = profile_identity(profile_response);
    assert_eq!(identity.actor, actor);
    assert_eq!(identity.generation.0, generation.0);
    assert_eq!(identity.release, release.id());
    let (observation_status, observation_response) =
        get_json(gateway_process.address, &format!("{profile_path}/observation"));
    assert_eq!(observation_status, 200);
    let (offered_now, offered_observation, offered_opportunity) = match observation_response.result {
        HttpResult::Ok(BridgePayload::Observation { identity: observed, now, observation, opportunities, .. }) => {
            assert_same_control_identity(&observed, &identity);
            let opportunity = opportunities.into_iter()
                .find(|opportunity| opportunity.actor == actor && opportunity.encounter.is_some())
                .expect("battle observation contains its offered future decision cutoff");
            assert!(opportunity.cutoff > now, "the battle offer is available before its bound readiness");
            (now, observation, opportunity)
        }
        HttpResult::Ok(payload) => panic!("expected battle observation, got {payload:?}"),
        HttpResult::Err(error) => panic!("battle observation failed: {:?}: {}", error.category, error.message),
    };
    let request_id = "live-battle-response";
    let output = run_sdk_driver(
        &bun,
        gateway_process.address,
        &realm,
        "alice",
        request_id,
        actor.0,
        generation.0,
        Some("battle"),
    );
    assert_eq!(output.gateway_command.command.not_before, offered_opportunity.opened);
    assert!(output.gateway_command.command.not_before <= offered_now);
    assert!(offered_opportunity.cutoff > offered_now);
    assert!(output.gateway_command.command.expires.is_none_or(|expires| expires >= offered_opportunity.cutoff));
    assert_battle_command_was_offered(&output.gateway_command, &offered_observation);
    assert!(matches!(
        &output.lifecycle_event.outcome,
        a2_protocol::LifecycleOutcome::Immediate { report, .. }
            if report.action_failure.is_none() && report.act_failures.is_empty()
    ));

    let receipt = Store::connect_nominated_build(&database_url, &server_binary)
        .and_then(|mut store| store.receipt(&realm, "alice", request_id))
        .unwrap();
    assert_eq!(receipt.state, ReceiptState::Applied);
    let normalized_order = output.receipt.normalized_order.expect("battle command has a normalized order");
    assert_eq!(receipt.normalized_order, Some(normalized_order));
    let report = receipt.result.expect("applied battle command retains its turn report");
    assert_eq!(report.action_failure, None);
    assert!(report.act_failures.is_empty());
    let causal_order = i64::from(normalized_order);
    assert_eq!(
        database
            .query_one(
                "SELECT count(*) FROM command_requests WHERE realm=$1 AND principal=$2 AND normalized_order=$3 AND state='applied'",
                &[&realm, &"alice", &causal_order],
            )
            .unwrap()
            .get::<i64>(0),
        1,
        "live battle response has one durable applied command",
    );
    let (events_status, events_response) = get_json(gateway_process.address, &format!("{profile_path}/events"));
    assert_eq!(events_status, 200);
    let events = events_snapshot(events_response);
    let correlated_events: Vec<_> = events
        .events
        .iter()
        .filter_map(|event| match &event.payload {
            PublicationPayload::Lifecycle(lifecycle) if lifecycle.normalized_order == normalized_order => {
                Some(lifecycle)
            }
            _ => None,
        })
        .collect();
    assert_eq!(correlated_events, vec![&output.lifecycle_event]);

    gateway_process.process.stop_with_sigterm();
    writer_process.stop_now();
}

struct GatewayProcess {
    process: ChildProcess,
    address: SocketAddr,
}

fn start_gateway(binary: &Path, socket_path: &Path) -> GatewayProcess {
    let child = Process::new(binary)
        .arg(socket_path)
        .arg("127.0.0.1:0")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut process = ChildProcess::new(child, "gateway");
    let line = process.read_startup_line();
    let address = line
        .trim()
        .strip_prefix("a2-gateway listening on http://")
        .unwrap_or_else(|| process.fail_startup("gateway readiness line has an unexpected shape"))
        .parse()
        .unwrap_or_else(|error| process.fail_startup(&format!("gateway readiness address is invalid: {error}")));
    GatewayProcess { process, address }
}

fn start_writer(binary: &Path, database_url: &str, realm: &str, socket_path: &Path) -> ChildProcess {
    let child = Process::new(binary)
        .arg("serve")
        .arg(database_url)
        .arg(realm)
        .arg("60000")
        .arg(socket_path)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut process = ChildProcess::new(child, "writer");
    let line = process.read_startup_line();
    let ready: Value = serde_json::from_str(&line)
        .unwrap_or_else(|error| process.fail_startup(&format!("writer readiness JSON is invalid: {error}")));
    if ready["ready"] != true {
        process.fail_startup("writer readiness did not confirm ready state");
    }
    process
}

fn run_sdk_driver(
    bun: &Path,
    address: SocketAddr,
    realm: &str,
    profile: &str,
    request_id: &str,
    actor: u32,
    generation: u32,
    mode: Option<&str>,
) -> SdkDriverOutput {
    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let driver = workspace.join("packages/sdk/tests/transport/live-gateway.driver.ts");
    let child = Process::new(bun)
        .arg("--bun")
        .arg(&driver)
        .arg(format!("http://{address}"))
        .arg(realm)
        .arg(profile)
        .arg(request_id)
        .args(mode)
        .current_dir(workspace)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("cannot start Bun SDK driver {}: {error}", bun.display()));
    let mut process = ChildProcess::new(child, "Bun SDK live driver");
    let line = process.read_startup_line_with_deadline(SDK_DRIVER_DEADLINE);
    process.wait_for_success(SDK_DRIVER_DEADLINE);
    let output: SdkDriverOutput = serde_json::from_str(&line)
        .unwrap_or_else(|error| panic!("Bun SDK driver emitted invalid JSON: {error}: {line}"));
    assert_eq!(output.request_id, request_id);
    assert_eq!(output.status, "max-steps");
    assert_eq!(output.receipt.request_id, request_id);
    assert_eq!(output.receipt.state, ReceiptState::Applied);
    let normalized_order = output.receipt.normalized_order.expect("applied SDK receipt has a normalized order");
    assert_eq!(output.gateway_command.protocol, a2_protocol::PROTOCOL_VERSION);
    assert_eq!(output.gateway_command.command.actor.0, actor);
    assert_eq!(output.gateway_command.command.generation.0, generation);
    assert_eq!(output.lifecycle_event.actor.0, actor);
    assert_eq!(output.lifecycle_event.generation.0, generation);
    assert_eq!(output.lifecycle_event.normalized_order, normalized_order);
    match mode {
        Some("battle") => assert!(matches!(
            &output.lifecycle_event.outcome,
            a2_protocol::LifecycleOutcome::Immediate { .. }
        )),
        Some(value) => panic!("unknown SDK driver mode {value}"),
        None => assert!(matches!(
            &output.lifecycle_event.outcome,
            a2_protocol::LifecycleOutcome::Completed { .. }
        )),
    }
    output
}

fn assert_battle_command_was_offered(command: &GatewayCommand, observation: &a2_protocol::Observation) {
    let battle = observation.battle.as_ref().expect("battle command was chosen from an observed battle");
    let turn = match &command.command.intent {
        a2_server::Intent::Act { turn, .. } => turn,
        a2_server::Intent::SetPlan { .. } | a2_server::Intent::Move { .. } => panic!("battle SDK emitted no turn"),
    };
    let (option_index, instance, target_actor, aim) = match &turn.action {
        a2_protocol::Action::BattleMove { option, instance, target, aim } => (*option, *instance, *target, aim.as_deref()),
        action => panic!("battle SDK emitted a non-battle action: {action:?}"),
    };
    let option = battle
        .options
        .get(usize::try_from(option_index).unwrap())
        .expect("SDK battle option index is present in the offer");
    assert!(option.sources.iter().any(|source| source.instance == instance));
    let targets = battle
        .target_groups
        .get(usize::try_from(option.target_group).unwrap())
        .expect("offered battle target group exists");
    let offered_target = targets
        .iter()
        .find(|target_option| target_option.actor == target_actor)
        .expect("SDK battle target is in the offered group");
    if let Some(aim) = aim {
        assert!(offered_target.aims.iter().any(|offered_aim| offered_aim == aim));
    }
}

fn profile_identity(response: HttpEnvelope) -> BridgeIdentity {
    match response.result {
        HttpResult::Ok(BridgePayload::Profile { identity, active }) => {
            assert!(active);
            identity
        }
        HttpResult::Ok(payload) => panic!("expected profile payload, got {payload:?}"),
        HttpResult::Err(error) => panic!("profile request failed: {:?}: {}", error.category, error.message),
    }
}

fn receipt_snapshot(response: HttpEnvelope) -> ReceiptSnapshot {
    match response.result {
        HttpResult::Ok(BridgePayload::Receipt { receipt, .. }) => ReceiptSnapshot {
            request_id: receipt.request_id,
            state: receipt.state,
            normalized_order: receipt.normalized_order,
            position: receipt.position,
            reason: receipt.reason,
            has_turn_report: receipt.result.is_some(),
        },
        HttpResult::Ok(payload) => panic!("expected receipt payload, got {payload:?}"),
        HttpResult::Err(error) => panic!("receipt request failed: {:?}: {}", error.category, error.message),
    }
}

fn wait_for_receipt_state(
    address: SocketAddr,
    path: &str,
    expected: ReceiptState,
    timeout: Duration,
    writer: &mut ChildProcess,
    database_url: &str,
    server_binary: &Path,
    realm: &str,
    context: &str,
) -> ReceiptSnapshot {
    let deadline = Instant::now() + timeout;
    loop {
        let (status, response) = get_json(address, path);
        if status != 200 {
            let (writer_status, stderr) = writer.status_after_failure();
            let (category, message) = match response.result {
                HttpResult::Err(error) => (Some(error.category), error.message),
                HttpResult::Ok(payload) => (None, format!("unexpected successful payload {payload:?}")),
            };
            let health = writer_health(database_url, server_binary, realm);
            let transient = status == 503
                && matches!(category, Some(BridgeErrorCategory::Busy | BridgeErrorCategory::UnavailableWriter))
                && writer_status.is_none()
                && health.as_ref().is_ok_and(|health| health.mode == "running");
            if transient && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(50));
                continue;
            }
            let health_detail = health.map_or_else(|error| format!("health query failed: {error}"), |health| format!("{health:?}"));
            panic!("receipt lookup returned HTTP {status} ({category:?}: {message}); writer status {writer_status:?}; health: {health_detail}; stderr: {stderr}");
        }
        let receipt = receipt_snapshot(response);
        if receipt.state == expected {
            return receipt;
        }
        assert!(
            matches!(receipt.state, ReceiptState::Received | ReceiptState::Accepted),
            "receipt ended in {:?}, expected {expected:?}",
            receipt.state
        );
        if Instant::now() >= deadline {
            let (writer_status, stderr) = writer.status_after_failure();
            let health = writer_health(database_url, server_binary, realm);
            panic!(
                "writer did not reach {expected:?} in time ({context}); receipt={receipt:?}; writer status {writer_status:?}; health: {health:?}; stderr: {stderr}"
            );
        }
        thread::sleep(Duration::from_millis(50));
    }
}

fn writer_health(database_url: &str, server_binary: &Path, realm: &str) -> Result<a2_server::Health, String> {
    Store::connect_nominated_build(database_url, server_binary)
        .and_then(|mut store| store.health(realm))
}

struct EventsSnapshot {
    ids: Vec<String>,
    cursor: Option<String>,
    events: Vec<Event>,
}

fn events_snapshot(response: HttpEnvelope) -> EventsSnapshot {
    match response.result {
        HttpResult::Ok(BridgePayload::Events { events, cursor, .. }) => EventsSnapshot {
            ids: events.iter().map(|event| event.id.clone()).collect(),
            cursor: cursor.map(|cursor| cursor.0),
            events,
        },
        HttpResult::Ok(payload) => panic!("expected events payload, got {payload:?}"),
        HttpResult::Err(error) => panic!("events request failed: {:?}: {}", error.category, error.message),
    }
}

fn first_opportunity_fields(opportunities: Vec<a2_runtime::Opportunity>, actor: u32) -> (u32, Value, Value) {
    let opportunity = opportunities
        .into_iter()
        .find(|opportunity| opportunity.actor.0 == actor)
        .expect("profile has an open decision opportunity");
    (
        opportunity.id,
        serde_json::to_value(opportunity.opened).unwrap(),
        serde_json::to_value(opportunity.cutoff).unwrap(),
    )
}

fn instant_millis(value: &Value) -> u64 {
    value["minute"].as_u64().unwrap() * 60_000
        + value["subminute_millis"].as_u64().unwrap()
}

fn assert_error(
    response: (u16, HttpEnvelope),
    expected_status: u16,
    expected_category: BridgeErrorCategory,
) {
    assert_error_response(response.0, response.1, expected_status, expected_category);
}

fn assert_error_response(
    status: u16,
    response: HttpEnvelope,
    expected_status: u16,
    expected_category: BridgeErrorCategory,
) {
    assert_eq!(status, expected_status, "response={response:?}");
    assert_eq!(response.protocol, a2_protocol::PROTOCOL_VERSION);
    match response.result {
        HttpResult::Err(error) => {
            assert_eq!(error.category, expected_category);
            assert!(!error.message.is_empty());
        }
        HttpResult::Ok(payload) => panic!("expected {expected_category:?}, got {payload:?}"),
    }
}

fn response_identity_actor(response: HttpEnvelope) -> u32 {
    match response.result {
        HttpResult::Ok(BridgePayload::Profile { identity, .. })
        | HttpResult::Ok(BridgePayload::Observation { identity, .. })
        | HttpResult::Ok(BridgePayload::Opportunities { identity, .. })
        | HttpResult::Ok(BridgePayload::Receipt { identity, .. })
        | HttpResult::Ok(BridgePayload::Events { identity, .. }) => identity.actor.0,
        HttpResult::Ok(BridgePayload::Join { receipt: JoinReceipt::Admitted { identity, .. } }) => identity.actor.0,
        HttpResult::Ok(BridgePayload::Join { receipt: JoinReceipt::Refused { .. } }) => {
            panic!("refused profile admission has no controller identity")
        }
        HttpResult::Err(error) => panic!("profile request failed: {:?}: {}", error.category, error.message),
    }
}

fn join_receipt(response: HttpEnvelope) -> JoinReceipt {
    match response.result {
        HttpResult::Ok(BridgePayload::Join { receipt }) => receipt,
        HttpResult::Ok(payload) => panic!("expected profile admission receipt, got {payload:?}"),
        HttpResult::Err(error) => panic!("profile admission failed: {:?}: {}", error.category, error.message),
    }
}

fn assert_same_control_identity(actual: &BridgeIdentity, expected: &BridgeIdentity) {
    assert_eq!(actual.release, expected.release);
    assert_eq!(actual.actor, expected.actor);
    assert_eq!(actual.generation, expected.generation);
}

fn get_json(address: SocketAddr, path: &str) -> (u16, HttpEnvelope) {
    request_json(
        address,
        format!("GET {path} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n").as_bytes(),
    )
}

fn post_json(address: SocketAddr, path: &str, request_id: &str, body: &[u8]) -> (u16, HttpEnvelope) {
    let request = format!(
        "POST {path} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\nContent-Type: application/json\r\nIdempotency-Key: {request_id}\r\nContent-Length: {}\r\n\r\n",
        body.len()
    );
    let mut bytes = request.into_bytes();
    bytes.extend_from_slice(body);
    request_json(address, &bytes)
}

fn request_json(address: SocketAddr, request: &[u8]) -> (u16, HttpEnvelope) {
    let mut stream = TcpStream::connect(address).unwrap();
    stream.set_read_timeout(Some(HTTP_IO_DEADLINE)).unwrap();
    stream.set_write_timeout(Some(HTTP_IO_DEADLINE)).unwrap();
    stream.write_all(request).unwrap();
    let mut response = Vec::new();
    stream.read_to_end(&mut response).unwrap();
    let separator = response.windows(4).position(|window| window == b"\r\n\r\n").unwrap();
    let headers = std::str::from_utf8(&response[..separator]).unwrap();
    let status = headers
        .lines()
        .next()
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    let body = &response[separator + 4..];
    (status, serde_json::from_slice(body).unwrap())
}

#[cfg(target_os = "linux")]
mod o1_measurement {
use super::*;
use a2_server::bridge::{BridgeOperation, BridgeRequest, EventCursor, BRIDGE_PROTOCOL, MAX_BRIDGE_REQUESTS};
use a2_server::{Command as WriterCommand, Intent};
use serde::Serialize;
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Barrier;

const O1_READS: usize = 208;
const O1_ACTORS: usize = 16;
const O1_EVENT_READS: usize = O1_ACTORS * 2;
const O1_POPULATION: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PollingPath {
    DirectBridge,
    GatewayHttp,
}

#[derive(Clone, Copy, Debug)]
struct PollingCase {
    path: PollingPath,
    width: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct O1Receipt {
    request_id: String,
    actor: u32,
    state: ReceiptState,
    normalized_order: Option<u32>,
    position: Option<String>,
    lifecycle_completed: bool,
}

#[derive(Clone, Debug, Deserialize)]
struct O1WriterReport {
    digest: String,
    final_minute: u32,
    reads: usize,
    event_pages: usize,
    connections_opened: usize,
    applied_commands: usize,
    completed_actions: usize,
    receipts: Vec<O1Receipt>,
    writer_cpu_ticks: u64,
    writer_max_rss_kib: u64,
    bridge_peak_pending: usize,
    bridge_peak_active: usize,
    bridge_peak_reply_dispatch: usize,
    bridge_request_capacity: usize,
    bridge_active_capacity: usize,
    bridge_reply_queue_capacity: usize,
    bridge_reply_producer_reservations: usize,
    bridge_reply_consumer_handoffs: usize,
    bridge_reply_dispatch_capacity: usize,
}

#[derive(Serialize)]
struct O1Sample {
    repetition: usize,
    path: &'static str,
    pollers: usize,
    reads: usize,
    event_pages: usize,
    connections_opened: usize,
    wall_millis: u128,
    latency_p50_micros: u64,
    latency_p95_micros: u64,
    digest: String,
    applied_commands: usize,
    completed_actions: usize,
    writer_cpu_ticks: u64,
    writer_max_rss_kib: u64,
    bridge_peak_pending: usize,
    bridge_peak_active: usize,
    bridge_peak_reply_dispatch: usize,
    bridge_request_capacity: usize,
    bridge_active_capacity: usize,
    bridge_reply_queue_capacity: usize,
    bridge_reply_producer_reservations: usize,
    bridge_reply_consumer_handoffs: usize,
    bridge_reply_dispatch_capacity: usize,
    client_in_flight_peak: usize,
    client_headroom: usize,
    client_cpu_ticks: u64,
    client_cpu_capacity: usize,
    available_cores: usize,
    gateway_cpu_ticks: Option<u64>,
    gateway_max_rss_kib: Option<u64>,
    clock_ticks_per_second: u64,
}

#[test]
#[ignore = "requires P2 approval and A2_SERVER_TEST_DATABASE, A2_SERVER_TEST_RELEASE, A2_SERVER_TEST_SERVER_BINARY, A2_SERVER_TEST_GATEWAY_BINARY and A2_O1_WRITER_BINARY"]
fn polling_paths_preserve_digest_at_one_and_sixteen_controllers() {
    let database_url = std::env::var("A2_SERVER_TEST_DATABASE").expect("set A2_SERVER_TEST_DATABASE");
    let release_path = PathBuf::from(std::env::var_os("A2_SERVER_TEST_RELEASE").expect("set A2_SERVER_TEST_RELEASE"));
    let server_binary = PathBuf::from(std::env::var_os("A2_SERVER_TEST_SERVER_BINARY").expect("set A2_SERVER_TEST_SERVER_BINARY"));
    let gateway_binary = std::env::var_os("A2_SERVER_TEST_GATEWAY_BINARY")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_a2-gateway")));
    let writer_binary = PathBuf::from(std::env::var_os("A2_O1_WRITER_BINARY").expect("set A2_O1_WRITER_BINARY"));
    let clock_ticks_per_second = Process::new("getconf").arg("CLK_TCK").output().unwrap();
    assert!(clock_ticks_per_second.status.success());
    let clock_ticks_per_second: u64 = String::from_utf8(clock_ticks_per_second.stdout).unwrap().trim().parse().unwrap();
    let available_cores = std::thread::available_parallelism().expect("operating system reports available parallelism").get();
    let repetition_orders = [
        [
            PollingCase { path: PollingPath::DirectBridge, width: 1 },
            PollingCase { path: PollingPath::GatewayHttp, width: 1 },
            PollingCase { path: PollingPath::DirectBridge, width: 16 },
            PollingCase { path: PollingPath::GatewayHttp, width: 16 },
        ],
        [
            PollingCase { path: PollingPath::GatewayHttp, width: 16 },
            PollingCase { path: PollingPath::DirectBridge, width: 16 },
            PollingCase { path: PollingPath::GatewayHttp, width: 1 },
            PollingCase { path: PollingPath::DirectBridge, width: 1 },
        ],
        [
            PollingCase { path: PollingPath::DirectBridge, width: 16 },
            PollingCase { path: PollingPath::GatewayHttp, width: 16 },
            PollingCase { path: PollingPath::DirectBridge, width: 1 },
            PollingCase { path: PollingPath::GatewayHttp, width: 1 },
        ],
        [
            PollingCase { path: PollingPath::GatewayHttp, width: 1 },
            PollingCase { path: PollingPath::DirectBridge, width: 1 },
            PollingCase { path: PollingPath::GatewayHttp, width: 16 },
            PollingCase { path: PollingPath::DirectBridge, width: 16 },
        ],
        [
            PollingCase { path: PollingPath::DirectBridge, width: 1 },
            PollingCase { path: PollingPath::GatewayHttp, width: 1 },
            PollingCase { path: PollingPath::GatewayHttp, width: 16 },
            PollingCase { path: PollingPath::DirectBridge, width: 16 },
        ],
    ];
    let mut expected_digest = None;
    let mut expected_receipts = None;
    let (actors, cutoff) = select_o1_actors(&release_path);
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    for (repetition, cases) in repetition_orders.into_iter().enumerate() {
        for (case_index, case) in cases.into_iter().enumerate() {
            let realm = format!("gateway-o1-{}-{nonce}-{repetition}-{case_index}", std::process::id());
            let scratch = TemporaryDirectory::new();
            let socket_path = scratch.path().join("writer.sock");
            assert!(socket_path.as_os_str().as_bytes().len() < 100);
            prepare_o1_sample(&database_url, &release_path, &server_binary, &realm, &actors, cutoff);
            let mut writer_process = start_o1_writer(
                &writer_binary,
                &database_url,
                &server_binary,
                &realm,
                cutoff,
                &socket_path,
            );
            let mut gateway = (case.path == PollingPath::GatewayHttp)
                .then(|| start_gateway(&gateway_binary, &socket_path));
            let gateway_cpu_start = gateway.as_ref().map(|process| process_cpu_ticks(process.process.child.id()));
            writer_process.begin_measurement();
            let client_cpu_start = process_cpu_ticks(std::process::id());
            let started = Instant::now();
            let client_load = Arc::new(ClientLoad::default());
            let mut latencies = poll_observations(
                case,
                gateway.as_ref().map(|process| process.address),
                &socket_path,
                &realm,
                &actors,
                &client_load,
            );
            read_event_backlogs(
                case,
                gateway.as_ref().map(|process| process.address),
                &socket_path,
                &realm,
                &actors,
                &client_load,
            );
            let wall_millis = started.elapsed().as_millis();
            let client_cpu_ticks = process_cpu_ticks(std::process::id()).saturating_sub(client_cpu_start);
            let gateway_cpu_ticks = gateway.as_ref().map(|process| {
                process_cpu_ticks(process.process.child.id()).saturating_sub(gateway_cpu_start.expect("gateway CPU baseline exists"))
            });
            let gateway_max_rss_kib = gateway.as_ref().map(|process| process_max_rss_kib(process.process.child.id()));
            writer_process.finish();
            let report = writer_process.wait_for_report(Duration::from_secs(30));
            if let Some(process) = &mut gateway {
                process.process.stop_with_sigterm();
            }
            let start = cutoff.checked_sub(5).expect("selected cutoff has a five-minute lead-in");
            assert_eq!(report.final_minute, start + 10);
            assert_eq!(report.reads, O1_READS);
            assert_eq!(report.event_pages, O1_EVENT_READS);
            assert_eq!(report.connections_opened, O1_READS + O1_EVENT_READS);
            assert_eq!(report.bridge_request_capacity, MAX_BRIDGE_REQUESTS);
            assert_eq!(report.bridge_reply_queue_capacity, MAX_BRIDGE_REQUESTS);
            assert_eq!(report.bridge_reply_producer_reservations, 2);
            assert_eq!(report.bridge_reply_consumer_handoffs, 4);
            assert_eq!(report.bridge_reply_dispatch_capacity, MAX_BRIDGE_REQUESTS + 2 + 4);
            assert_eq!(report.bridge_active_capacity, MAX_BRIDGE_REQUESTS * 2 + 5);
            assert_eq!(report.applied_commands, O1_ACTORS);
            assert_eq!(report.completed_actions, O1_ACTORS);
            assert_eq!(report.receipts.len(), O1_ACTORS);
            assert_eq!(report.receipts.iter().map(|receipt| receipt.actor).collect::<Vec<_>>(), actors);
            assert!(report.receipts.iter().all(|receipt| receipt.state == ReceiptState::Applied));
            assert!(report.receipts.iter().all(|receipt| receipt.normalized_order.is_some()));
            assert!(report.receipts.iter().all(|receipt| receipt.lifecycle_completed));
            assert_eq!(report.receipts.iter().filter_map(|receipt| receipt.normalized_order).collect::<BTreeSet<_>>().len(), O1_ACTORS);
            assert_eq!(client_load.active.load(Ordering::Acquire), 0);
            let client_in_flight_peak = client_load.peak.load(Ordering::Acquire);
            assert!(client_in_flight_peak > 0 && client_in_flight_peak <= MAX_BRIDGE_REQUESTS);
            assert!(report.bridge_peak_pending <= report.bridge_request_capacity);
            assert!(report.bridge_peak_active <= report.bridge_active_capacity);
            assert!(report.bridge_peak_reply_dispatch <= report.bridge_reply_dispatch_capacity);
            if let Some(digest) = &expected_digest {
                assert_eq!(&report.digest, digest, "all polling paths and widths preserve the same final session digest");
            } else {
                expected_digest = Some(report.digest.clone());
            }
            if let Some(receipts) = &expected_receipts {
                assert_eq!(&report.receipts, receipts, "all cases apply the same command transcript");
            } else {
                expected_receipts = Some(report.receipts.clone());
            }
            latencies.sort_unstable();
            let latency_p50_micros = percentile_micros(&latencies, 50);
            let latency_p95_micros = percentile_micros(&latencies, 95);
            let sample = O1Sample {
                repetition,
                path: match case.path {
                    PollingPath::DirectBridge => "direct-uds",
                    PollingPath::GatewayHttp => "gateway-http",
                },
                pollers: case.width,
                reads: report.reads,
                event_pages: report.event_pages,
                connections_opened: report.connections_opened,
                wall_millis,
                latency_p50_micros,
                latency_p95_micros,
                digest: report.digest,
                applied_commands: report.applied_commands,
                completed_actions: report.completed_actions,
                writer_cpu_ticks: report.writer_cpu_ticks,
                writer_max_rss_kib: report.writer_max_rss_kib,
                bridge_peak_pending: report.bridge_peak_pending,
                bridge_peak_active: report.bridge_peak_active,
                bridge_peak_reply_dispatch: report.bridge_peak_reply_dispatch,
                bridge_request_capacity: report.bridge_request_capacity,
                bridge_active_capacity: report.bridge_active_capacity,
                bridge_reply_queue_capacity: report.bridge_reply_queue_capacity,
                bridge_reply_producer_reservations: report.bridge_reply_producer_reservations,
                bridge_reply_consumer_handoffs: report.bridge_reply_consumer_handoffs,
                bridge_reply_dispatch_capacity: report.bridge_reply_dispatch_capacity,
                client_in_flight_peak,
                client_headroom: MAX_BRIDGE_REQUESTS - client_in_flight_peak,
                client_cpu_ticks,
                client_cpu_capacity: case.width,
                available_cores,
                gateway_cpu_ticks,
                gateway_max_rss_kib,
                clock_ticks_per_second,
            };
            println!("O1_SAMPLE {}", serde_json::to_string(&sample).unwrap());
        }
    }
}

fn select_o1_actors(release_path: &Path) -> (Vec<u32>, u32) {
    let release = a2_release::load(release_path, &a2_release::EngineDescriptor::current()).unwrap();
    let world = a2_sim::World::new_shared(
        release.packs().content().clone(),
        release.packs().battle().clone(),
        17,
    ).told_in(release.packs().telling().clone());
    let mut base = a2_runtime::GameSession::new(world);
    assert_eq!(base.world.players.len(), O1_POPULATION, "the measurement uses the full seeded release population");
    advance_o1_session(&mut base, a2_runtime::SimInstant::ZERO);
    let content = release.packs().content();
    let mut cohorts = std::collections::BTreeMap::<a2_runtime::SimInstant, Vec<u32>>::new();
    for actor_index in 0..base.world.players.len() {
        let actor = serde_json::from_value(json!(actor_index as u32)).unwrap();
        let player = &base.world.players[actor_index];
        let safe = content.locations.get(player.body.location.index()).is_some_and(|location| location.safe);
        if !safe || !player.is_alive() {
            continue;
        }
        let mut single_actor = base.clone();
        take_o1_control(&mut single_actor, actor_index as u32);
        let now = single_actor.now();
        advance_o1_session(&mut single_actor, now);
        let Some(opportunity) = single_actor.opportunities().into_iter().find(|opportunity| opportunity.actor == actor) else {
            continue;
        };
        assert!(opportunity.encounter.is_none());
        assert!(opportunity.cutoff > now);
        cohorts.entry(opportunity.cutoff).or_default().push(actor.0);
    }
    let cohort_sizes = cohorts.iter().map(|(cutoff, actors)| (cutoff.minute.0, actors.len())).collect::<Vec<_>>();
    let mut failures = Vec::new();
    for (cutoff, candidates) in cohorts.into_iter()
        .filter(|(cutoff, actors)| cutoff.minute.0 >= 15 && cutoff.subminute_millis == 0 && actors.len() >= O1_ACTORS)
    {
        for actors in candidates.windows(O1_ACTORS) {
            match verify_o1_cohort(&base, actors, cutoff) {
                Ok(()) => return (actors.to_vec(), cutoff.minute.0),
                Err(reason) => failures.push(format!("cutoff={} actors={actors:?}: {reason}", cutoff.minute.0)),
            }
        }
    }
    panic!("seeded release has no safe sixteen-actor cohort whose exact Wait1 transcript completes; cohorts: {cohort_sizes:?}; trials: {failures:?}");
}

fn take_o1_control(session: &mut a2_runtime::GameSession, actor_index: u32) {
    let actor = serde_json::from_value(json!(actor_index)).unwrap();
    let now = session.now();
    let order = session.last_order().checked_add(1).expect("scout input order fits");
    session.submit_normalized(a2_runtime::NormalizedInput {
        at: now,
        after: session.position(),
        order,
        input: a2_runtime::SessionInput::TakeControl {
            actor,
            generation: a2_runtime::AuthorityGeneration(1),
        },
    }).unwrap();
}

fn verify_o1_cohort(
    base: &a2_runtime::GameSession,
    actors: &[u32],
    expected_cutoff: a2_runtime::SimInstant,
) -> Result<(), String> {
    let mut session = base.clone();
    for actor_index in actors.iter().copied() {
        take_o1_control(&mut session, actor_index);
        let now = session.now();
        advance_o1_session(&mut session, now);
    }

    let mut opportunities = Vec::with_capacity(O1_ACTORS);
    for actor_index in actors.iter().copied() {
        let actor = serde_json::from_value(json!(actor_index)).unwrap();
        let Some(opportunity) = session.opportunities().into_iter().find(|opportunity| opportunity.actor == actor) else {
            return Err(format!("actor {actor_index} had no opportunity after control admission"));
        };
        if opportunity.cutoff != expected_cutoff || opportunity.encounter.is_some() {
            return Err(format!("actor {actor_index} offer changed to cutoff {:?} or encounter {:?}", opportunity.cutoff, opportunity.encounter));
        }
        opportunities.push(opportunity);
    }

    let start = expected_cutoff.minute.0.checked_sub(5).ok_or("cutoff has no five-minute lead-in")?;
    advance_o1_session(&mut session, o1_instant(start));
    if session.now() != o1_instant(start) {
        return Err(format!("preparation stopped at {:?} instead of minute {start}", session.now()));
    }
    let content = session.world.content.clone();
    let mut measured_opportunities = Vec::with_capacity(O1_ACTORS);
    for (actor_index, admitted_opportunity) in actors.iter().copied().zip(&opportunities) {
        let actor = serde_json::from_value(json!(actor_index)).unwrap();
        let Some(current) = session.opportunities().into_iter().find(|current| current.actor == actor) else {
            return Err(format!("actor {actor_index} lost its opportunity before the measured cutoff"));
        };
        let player = &session.world.players[actor.index()];
        if current.cutoff != expected_cutoff || current.encounter.is_some() || current.generation != admitted_opportunity.generation {
            return Err(format!("actor {actor_index} offer changed before the measured cutoff"));
        }
        if !content.locations.get(player.body.location.index()).is_some_and(|location| location.safe) {
            return Err(format!("actor {actor_index} left a safe location before the measured cutoff"));
        }
        measured_opportunities.push(current);
    }

    let mut orders = Vec::with_capacity(O1_ACTORS);
    for (actor_index, opportunity) in actors.iter().copied().zip(&measured_opportunities) {
        let actor = serde_json::from_value(json!(actor_index)).unwrap();
        let order = session.last_order().checked_add(1).ok_or("scout input order exhausted")?;
        session.submit_normalized(a2_runtime::NormalizedInput {
            at: expected_cutoff,
            after: session.position(),
            order,
            input: a2_runtime::SessionInput::Act {
                actor,
                generation: opportunity.generation,
                opportunity: opportunity.id,
                turn: a2_protocol::Turn {
                    acts: Vec::new(),
                    action: a2_protocol::Action::Wait { minutes: 1 },
                },
            },
        }).map_err(|error| format!("actor {actor_index} Wait1 admission failed: {error}"))?;
        orders.push(order);
    }

    let wait_end = expected_cutoff.checked_add_millis(60_000)?;
    let (outcomes, events) = advance_o1_session_collect(&mut session, wait_end);
    for ((actor_index, opportunity), order) in actors.iter().copied().zip(&measured_opportunities).zip(orders) {
        let applied = outcomes.iter().filter(|outcome| outcome.order == order && outcome.stage == a2_runtime::InputStage::Applied && outcome.at == expected_cutoff).count();
        if applied != 1 {
            return Err(format!("actor {actor_index} Wait1 applied {applied} times"));
        }
        let lifecycle = events.iter().filter(|event| event.normalized_order == order && event.actor.0 == actor_index && event.generation == opportunity.generation && event.opportunity == opportunity.id).collect::<Vec<_>>();
        let started = lifecycle.iter().filter(|event| event.at == expected_cutoff && matches!(&event.outcome, a2_protocol::LifecycleOutcome::Started { .. })).count();
        let completed = lifecycle.iter().filter(|event| event.at == wait_end && matches!(
            &event.outcome,
            a2_protocol::LifecycleOutcome::Completed { evidence, .. }
                if evidence.minutes == 1 && matches!(&evidence.action, a2_protocol::Action::Wait { minutes: 1 })
        )).count();
        if started != 1 || completed != 1 || lifecycle.len() != 2 {
            let outcomes = lifecycle.iter().map(|event| format!("{:?}@{:?}", event.outcome, event.at)).collect::<Vec<_>>();
            return Err(format!("actor {actor_index} Wait1 lifecycle was {outcomes:?}"));
        }
    }

    let safe_horizon = expected_cutoff.checked_add_millis(5 * 60_000)?;
    advance_o1_session(&mut session, safe_horizon);
    for actor_index in actors.iter().copied() {
        let player = &session.world.players[actor_index as usize];
        let actor = player.id;
        if !player.is_alive()
            || !content.locations.get(player.body.location.index()).is_some_and(|location| location.safe)
            || session.world.encounter_for(actor).is_some()
        {
            return Err(format!("actor {actor_index} was not alive, safe, and encounter-free through minute {}", safe_horizon.minute.0));
        }
    }
    Ok(())
}

fn advance_o1_session(session: &mut a2_runtime::GameSession, horizon: a2_runtime::SimInstant) {
    loop {
        let progress = session.advance_through(horizon, 4096).unwrap();
        if !progress.more_due {
            return;
        }
        assert!(progress.work > 0, "due O1 scout work makes progress");
    }
}

fn advance_o1_session_collect(
    session: &mut a2_runtime::GameSession,
    horizon: a2_runtime::SimInstant,
) -> (Vec<a2_runtime::InputOutcome>, Vec<a2_protocol::LifecycleEvent>) {
    let mut outcomes = Vec::new();
    let mut events = Vec::new();
    loop {
        let progress = session.advance_through(horizon, 4096).unwrap();
        outcomes.extend(progress.outcomes);
        events.extend(progress.lifecycle_events);
        if !progress.more_due {
            return (outcomes, events);
        }
        assert!(progress.work > 0, "due O1 scout work makes progress");
    }
}

fn prepare_o1_sample(
    database_url: &str,
    release_path: &Path,
    server_binary: &Path,
    realm: &str,
    actors: &[u32],
    cutoff: u32,
) {
    let mut store = Store::connect_nominated_build(database_url, server_binary).unwrap();
    store.migrate().unwrap();
    store.initialize(realm, release_path, 17).unwrap();
    let mut writer = RealmWriter::take_over(
        Store::connect_nominated_build(database_url, server_binary).unwrap(),
        realm,
    )
    .unwrap();
    writer.advance(a2_runtime::SimInstant::ZERO).unwrap();
    acknowledge_o1_publications(&mut writer);
    let mut generations = Vec::with_capacity(O1_ACTORS);
    for (profile_index, actor_index) in actors.iter().copied().enumerate() {
        let profile = o1_profile(profile_index);
        let actor = serde_json::from_value(json!(actor_index)).unwrap();
        generations.push(writer.claim_profile(&profile, actor).unwrap());
        acknowledge_o1_publications(&mut writer);
    }
    let start = cutoff.checked_sub(5).expect("selected cutoff has a five-minute lead-in");
    for (profile_index, actor_index) in actors.iter().copied().enumerate() {
        let profile = o1_profile(profile_index);
        let actor = serde_json::from_value(json!(actor_index)).unwrap();
        let opportunity = writer.opportunities(&profile, actor, generations[profile_index]).unwrap()
            .into_iter().find(|opportunity| opportunity.actor == actor)
            .expect("selected profile has an open ordinary opportunity before its common cutoff");
        assert_eq!(opportunity.cutoff, o1_instant(cutoff));
        assert!(opportunity.encounter.is_none());
    }
    writer.advance(o1_instant(start)).unwrap();
    acknowledge_o1_publications(&mut writer);
    assert_eq!(writer.now().unwrap(), o1_instant(start));
    for (profile_index, actor_index) in actors.iter().copied().enumerate() {
        let profile = o1_profile(profile_index);
        let actor = serde_json::from_value(json!(actor_index)).unwrap();
        let generation = generations[profile_index];
        let opportunities = writer.opportunities(&profile, actor, generation).unwrap();
        let opportunity = opportunities.into_iter().find(|opportunity| opportunity.actor == actor)
            .expect("each admitted actor has a decision opportunity at the preparation horizon");
        assert_eq!(opportunity.cutoff, o1_instant(cutoff));
        assert_eq!(opportunity.generation, generation);
        let command = WriterCommand {
            actor,
            generation: opportunity.generation,
            not_before: opportunity.cutoff,
            expires: None,
            intent: Intent::Act {
                opportunity: opportunity.id,
                turn: a2_protocol::Turn {
                    acts: Vec::new(),
                    action: a2_protocol::Action::Wait { minutes: 1 },
                },
            },
        };
        let response = writer.execute_bridge(BridgeRequest {
            protocol: BRIDGE_PROTOCOL,
            realm: realm.into(),
            operation: BridgeOperation::SubmitTurn {
                profile,
                request_id: o1_request_id(profile_index),
                command,
            },
        });
        match response.result.unwrap() {
            BridgePayload::Receipt { receipt, .. } => assert_eq!(receipt.state, ReceiptState::Received),
            payload => panic!("pre-admitted action returned {payload:?}"),
        }
    }
    acknowledge_o1_publications(&mut writer);
    writer.checkpoint().unwrap();
}

struct O1WriterProcess {
    child: Child,
    stdin: Option<std::process::ChildStdin>,
    output: Receiver<String>,
    stdout_reader: Option<JoinHandle<()>>,
    stderr_reader: Option<JoinHandle<()>>,
    stderr: Arc<Mutex<Vec<u8>>>,
}

impl O1WriterProcess {
    fn wait_for_ready(&self, timeout: Duration) {
        let deadline = Instant::now() + timeout;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            let line = self.output.recv_timeout(remaining).unwrap_or_else(|error| {
                panic!("writer test child did not become ready: {error}; stderr: {}", self.stderr_snapshot())
            });
            if line.contains("O1_READY") {
                return;
            }
        }
    }

    fn begin_measurement(&mut self) {
        self.stdin.as_mut().expect("writer child stdin is piped").write_all(b"begin\n").unwrap();
        let deadline = Instant::now() + CHILD_STARTUP_DEADLINE;
        loop {
            let line = self.output.recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .unwrap_or_else(|error| panic!("writer did not acknowledge measurement start: {error}; stderr: {}", self.stderr_snapshot()));
            if line.contains("O1_MEASURING") {
                return;
            }
        }
    }

    fn wait_for_report(&mut self, timeout: Duration) -> O1WriterReport {
        let deadline = Instant::now() + timeout;
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                self.join_readers();
                assert!(status.success(), "writer test child exited with {status}; stderr: {}", self.stderr_snapshot());
                let report = self.output.try_iter().find_map(|line| {
                    let start = line.find("O1_RESULT ")? + "O1_RESULT ".len();
                    Some(line[start..].trim().to_owned())
                })
                    .expect("writer test child emitted its final metrics");
                return serde_json::from_str(&report).unwrap();
            }
            if Instant::now() >= deadline {
                let _ = self.child.kill();
                let _ = self.child.wait();
                self.join_readers();
                panic!("writer test child exceeded {timeout:?}; stderr: {}", self.stderr_snapshot());
            }
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn finish(&mut self) {
        self.stdin.as_mut().expect("writer child stdin is piped").write_all(b"finish\n").unwrap();
        self.stdin.take();
    }

    fn stderr_snapshot(&self) -> String {
        String::from_utf8_lossy(&self.stderr.lock().unwrap()).into_owned()
    }

    fn join_readers(&mut self) {
        if let Some(reader) = self.stdout_reader.take() {
            let _ = reader.join();
        }
        if let Some(reader) = self.stderr_reader.take() {
            let _ = reader.join();
        }
    }
}

impl Drop for O1WriterProcess {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
        self.join_readers();
    }
}

fn start_o1_writer(
    executable: &Path,
    database_url: &str,
    server_binary: &Path,
    realm: &str,
    cutoff: u32,
    socket_path: &Path,
) -> O1WriterProcess {
    let mut child = Process::new(executable)
        .env("A2_O1_DATABASE", database_url)
        .env("A2_O1_REALM", realm)
        .env("A2_O1_CUTOFF_MINUTE", cutoff.to_string())
        .env("A2_O1_SOCKET", socket_path)
        .env("A2_SERVER_TEST_SERVER_BINARY", server_binary)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let stdin = child.stdin.take().expect("writer child stdin is piped");
    let stdout = child.stdout.take().expect("writer child stdout is piped");
    let stderr = child.stderr.take().expect("writer child stderr is piped");
    let (output_sender, output) = mpsc::sync_channel(16);
    let stdout_reader = thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        loop {
            let mut line = String::new();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => return,
                Ok(_) if output_sender.send(line).is_err() => return,
                Ok(_) => {}
            }
        }
    });
    let stderr_capture = Arc::new(Mutex::new(Vec::with_capacity(CHILD_DIAGNOSTIC_LIMIT)));
    let stderr_target = Arc::clone(&stderr_capture);
    let stderr_reader = thread::spawn(move || {
        let mut stderr = stderr;
        let mut buffer = [0; 1024];
        loop {
            match stderr.read(&mut buffer) {
                Ok(0) | Err(_) => return,
                Ok(read) => {
                    let mut capture = stderr_target.lock().unwrap();
                    let remaining = CHILD_DIAGNOSTIC_LIMIT.saturating_sub(capture.len());
                    capture.extend_from_slice(&buffer[..read.min(remaining)]);
                }
            }
        }
    });
    let process = O1WriterProcess {
        child,
        stdin: Some(stdin),
        output,
        stdout_reader: Some(stdout_reader),
        stderr_reader: Some(stderr_reader),
        stderr: stderr_capture,
    };
    process.wait_for_ready(CHILD_STARTUP_DEADLINE);
    process
}

fn poll_observations(
    case: PollingCase,
    gateway_address: Option<SocketAddr>,
    socket_path: &Path,
    realm: &str,
    actors: &[u32],
    client_load: &Arc<ClientLoad>,
) -> Vec<u64> {
    let mut pollers = Vec::with_capacity(case.width);
    let start = Arc::new(Barrier::new(case.width + 1));
    for poller_index in 0..case.width {
        let profile_index = if case.width == 1 { 0 } else { poller_index };
        let profile = o1_profile(profile_index);
        let actor = actors[profile_index];
        let realm = realm.to_owned();
        let socket_path = socket_path.to_owned();
        let gateway_address = gateway_address;
        let start = Arc::clone(&start);
        let client_load = Arc::clone(client_load);
        let handle = thread::Builder::new()
            .name(format!("o1-poller-{poller_index}"))
            .spawn(move || {
                start.wait();
                let reads_per_poller = O1_READS / case.width;
                let mut latencies = Vec::with_capacity(reads_per_poller);
                for _ in 0..reads_per_poller {
                    let started = Instant::now();
                    client_load.request(|| match case.path {
                        PollingPath::DirectBridge => {
                            let response = a2_server::bridge::call(
                                &socket_path,
                                &BridgeRequest {
                                    protocol: BRIDGE_PROTOCOL,
                                    realm: realm.clone(),
                                    operation: BridgeOperation::Observe { profile: profile.clone() },
                                },
                            )
                            .unwrap();
                            assert_eq!(response.protocol, BRIDGE_PROTOCOL);
                            assert_eq!(response.realm, realm);
                            match response.result.unwrap() {
                                BridgePayload::Observation { identity, opportunities, .. } => {
                                    assert_eq!(identity.actor.0, actor);
                                    assert!(opportunities.iter().all(|opportunity| opportunity.actor == identity.actor));
                                }
                                payload => panic!("direct observation returned {payload:?}"),
                            }
                        }
                        PollingPath::GatewayHttp => {
                            let address = gateway_address.expect("gateway case has a loopback address");
                            let path = format!("/v1/realms/{realm}/profiles/{profile}/observation");
                            let (status, response) = get_json(address, &path);
                            assert_eq!(status, 200);
                            assert_eq!(response.protocol, a2_protocol::PROTOCOL_VERSION);
                            assert_eq!(response.realm.as_deref(), Some(realm.as_str()));
                            match response.result {
                                HttpResult::Ok(BridgePayload::Observation { identity, opportunities, .. }) => {
                                    assert_eq!(identity.actor.0, actor);
                                    assert!(opportunities.iter().all(|opportunity| opportunity.actor == identity.actor));
                                }
                                HttpResult::Ok(payload) => panic!("gateway observation returned {payload:?}"),
                                HttpResult::Err(error) => panic!("gateway observation failed: {:?}: {}", error.category, error.message),
                            }
                        }
                    });
                    latencies.push(u64::try_from(started.elapsed().as_micros()).expect("request latency fits microseconds"));
                }
                latencies
            })
            .unwrap();
        pollers.push(handle);
    }
    start.wait();
    pollers.into_iter().flat_map(|poller| poller.join().unwrap()).collect()
}

#[derive(Default)]
struct ClientLoad {
    active: AtomicUsize,
    peak: AtomicUsize,
}

impl ClientLoad {
    fn request<T>(&self, request: impl FnOnce() -> T) -> T {
        let active = self.active.fetch_add(1, Ordering::AcqRel) + 1;
        self.peak.fetch_max(active, Ordering::AcqRel);
        let _tracked = ClientRequest(self);
        request()
    }
}

struct ClientRequest<'a>(&'a ClientLoad);

impl Drop for ClientRequest<'_> {
    fn drop(&mut self) {
        self.0.active.fetch_sub(1, Ordering::AcqRel);
    }
}

struct EventPage {
    actor: u32,
    events: Vec<Event>,
    cursor: Option<EventCursor>,
}

fn read_event_backlogs(
    case: PollingCase,
    gateway_address: Option<SocketAddr>,
    socket_path: &Path,
    realm: &str,
    actors: &[u32],
    client_load: &ClientLoad,
) {
    let mut requests = 0;
    for (profile_index, actor) in actors.iter().enumerate() {
        let profile = o1_profile(profile_index);
        let first = client_load.request(|| read_event_page(case, gateway_address, socket_path, realm, &profile, None, 1));
        requests += 1;
        assert_eq!(first.actor, *actor);
        assert_eq!(first.events.len(), 1, "each profile has its claim projection before the measured receipt");
        let cursor = first.cursor.expect("first event page returns a resumable cursor");
        let second = client_load.request(|| read_event_page(
            case,
            gateway_address,
            socket_path,
            realm,
            &profile,
            Some(&cursor),
            a2_server::MAX_EVENT_PAGE,
        ));
        requests += 1;
        assert_eq!(second.actor, *actor);
        assert!(!second.events.is_empty(), "cursor resume returns the backlog after the first event");
        let first_ids = first.events.iter().map(|event| event.id.as_str()).collect::<BTreeSet<_>>();
        assert!(second.events.iter().all(|event| !first_ids.contains(event.id.as_str())), "cursor pages do not repeat events");
        let last_event = second.events.last().expect("nonempty resumed page has a last event");
        let expected_cursor = last_event.id.strip_prefix(&format!("{realm}:"))
            .expect("event belongs to the requested realm");
        assert_eq!(second.cursor.as_ref().map(|cursor| cursor.0.as_str()), Some(expected_cursor));
        let expected_request_id = o1_request_id(profile_index);
        let events = first.events.iter().chain(&second.events).collect::<Vec<_>>();
        let receipt = events.iter().find_map(|event| match &event.payload {
            PublicationPayload::Receipt(receipt)
                if receipt.request_id == expected_request_id && receipt.state == ReceiptState::Applied => Some(receipt),
            _ => None,
        }).expect("resumed event backlog includes the applied measured command receipt");
        assert_eq!(receipt.state, ReceiptState::Applied);
        let normalized_order = receipt.normalized_order.expect("applied event receipt has a normalized order");
        assert!(events.iter().any(|event| matches!(
            &event.payload,
            PublicationPayload::Lifecycle(lifecycle)
                if lifecycle.actor.0 == *actor
                    && lifecycle.normalized_order == normalized_order
                    && matches!(
                        &lifecycle.outcome,
                        a2_protocol::LifecycleOutcome::Completed { evidence, .. }
                            if evidence.minutes == 1
                                && matches!(&evidence.action, a2_protocol::Action::Wait { minutes: 1 })
                    )
        )), "resumed event backlog includes matching completion evidence");
    }
    assert_eq!(requests, O1_EVENT_READS);
}

fn read_event_page(
    case: PollingCase,
    gateway_address: Option<SocketAddr>,
    socket_path: &Path,
    realm: &str,
    profile: &str,
    cursor: Option<&EventCursor>,
    limit: u32,
) -> EventPage {
    match case.path {
        PollingPath::DirectBridge => {
            let response = a2_server::bridge::call(socket_path, &BridgeRequest {
                protocol: BRIDGE_PROTOCOL,
                realm: realm.to_owned(),
                operation: BridgeOperation::Events {
                    profile: profile.to_owned(),
                    cursor: cursor.cloned(),
                    limit,
                },
            }).unwrap();
            assert_eq!(response.protocol, BRIDGE_PROTOCOL);
            assert_eq!(response.realm, realm);
            match response.result.unwrap() {
                BridgePayload::Events { identity, events, cursor } => EventPage { actor: identity.actor.0, events, cursor },
                payload => panic!("direct events request returned {payload:?}"),
            }
        }
        PollingPath::GatewayHttp => {
            let address = gateway_address.expect("gateway case has a loopback address");
            let mut path = format!("/v1/realms/{realm}/profiles/{profile}/events?");
            if let Some(cursor) = cursor {
                path.push_str("cursor=");
                path.push_str(&cursor.0.replace(':', "%3A"));
                path.push('&');
            }
            path.push_str(&format!("limit={limit}"));
            let (status, response) = get_json(address, &path);
            assert_eq!(status, 200);
            assert_eq!(response.protocol, a2_protocol::PROTOCOL_VERSION);
            assert_eq!(response.realm.as_deref(), Some(realm));
            match response.result {
                HttpResult::Ok(BridgePayload::Events { identity, events, cursor }) => EventPage { actor: identity.actor.0, events, cursor },
                HttpResult::Ok(payload) => panic!("gateway events request returned {payload:?}"),
                HttpResult::Err(error) => panic!("gateway events request failed: {:?}: {}", error.category, error.message),
            }
        }
    }
}

fn percentile_micros(values: &[u64], percentile: usize) -> u64 {
    assert!(!values.is_empty());
    let index = values.len().saturating_mul(percentile).div_ceil(100).saturating_sub(1).min(values.len() - 1);
    values[index]
}

fn acknowledge_o1_publications(writer: &mut RealmWriter) {
    loop {
        let publications = writer.publications().unwrap();
        if publications.is_empty() {
            return;
        }
        for publication in publications {
            writer.acknowledge_publication(&publication).unwrap();
        }
    }
}

fn o1_profile(index: usize) -> String {
    format!("poller-{index:02}")
}

fn o1_request_id(index: usize) -> String {
    format!("o1-wait-{index:02}")
}

fn o1_instant(minute: u32) -> a2_runtime::SimInstant {
    serde_json::from_value(json!({ "minute": minute, "subminute_millis": 0 })).unwrap()
}

fn process_cpu_ticks(pid: u32) -> u64 {
    process_stat_ticks(&PathBuf::from(format!("/proc/{pid}/stat")))
}

fn process_stat_ticks(path: &Path) -> u64 {
    let stat = fs::read_to_string(path).unwrap();
    let close = stat.rfind(')').unwrap();
    let fields = stat[close + 2..].split_whitespace().collect::<Vec<_>>();
    fields[11].parse::<u64>().unwrap() + fields[12].parse::<u64>().unwrap()
}

fn process_max_rss_kib(pid: u32) -> u64 {
    let status = fs::read_to_string(format!("/proc/{pid}/status")).unwrap();
    status.lines()
        .find_map(|line| line.strip_prefix("VmHWM:").and_then(|value| value.split_whitespace().next()).and_then(|value| value.parse::<u64>().ok()))
        .expect("Linux process status reports VmHWM")
}
}
