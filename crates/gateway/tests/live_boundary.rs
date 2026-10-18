#![cfg(unix)]

use a2_server::bridge::{BridgeErrorCategory, BridgeIdentity, BridgePayload};
use a2_server::{ReceiptState, RealmWriter, Store};
use a2_gateway::GatewayCommand;
use serde::Deserialize;
use serde_json::{json, Value};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command as Process, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const GATEWAY_SHUTDOWN_DEADLINE: Duration = Duration::from_secs(5);
const HTTP_IO_DEADLINE: Duration = Duration::from_secs(10);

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
    stdout: BufReader<ChildStdout>,
}

impl ChildProcess {
    fn read_startup_line(&mut self) -> String {
        let mut line = String::new();
        self.stdout.read_line(&mut line).unwrap();
        assert!(!line.is_empty(), "child exited before announcing readiness");
        line
    }

    fn stop_with_sigterm(&mut self) {
        if self.child.try_wait().unwrap().is_some() {
            return;
        }
        let pid = self.child.id().to_string();
        let status = Process::new("kill").arg("-TERM").arg(pid).status().unwrap();
        assert!(status.success(), "could not signal gateway process");
        let deadline = Instant::now() + GATEWAY_SHUTDOWN_DEADLINE;
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                assert!(status.success(), "gateway did not shut down cleanly");
                return;
            }
            if Instant::now() >= deadline {
                let _ = self.child.kill();
                let _ = self.child.wait();
                panic!("gateway shutdown exceeded five seconds");
            }
            thread::sleep(Duration::from_millis(20));
        }
    }
}

impl Drop for ChildProcess {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

#[derive(Deserialize)]
struct HttpEnvelope {
    protocol: u32,
    realm: Option<String>,
    result: HttpResult,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum HttpResult {
    Ok(BridgePayload),
    Err(HttpFailure),
}

#[derive(Deserialize)]
struct HttpFailure {
    category: BridgeErrorCategory,
    message: String,
}

#[derive(Debug, PartialEq, Eq)]
struct ReceiptSnapshot {
    request_id: String,
    state: ReceiptState,
    position: Option<String>,
    reason: Option<String>,
    has_turn_report: bool,
}

#[test]
#[ignore = "requires A2_SERVER_TEST_DATABASE, A2_SERVER_TEST_RELEASE and A2_SERVER_TEST_SERVER_BINARY"]
fn two_profiles_keep_identity_and_command_dedupe_across_gateway_restart() {
    let database_url = std::env::var("A2_SERVER_TEST_DATABASE").expect("set A2_SERVER_TEST_DATABASE");
    let release_path = PathBuf::from(std::env::var_os("A2_SERVER_TEST_RELEASE").expect("set A2_SERVER_TEST_RELEASE"));
    let server_binary = PathBuf::from(std::env::var_os("A2_SERVER_TEST_SERVER_BINARY").expect("set A2_SERVER_TEST_SERVER_BINARY"));
    let gateway_binary = PathBuf::from(env!("CARGO_BIN_EXE_a2-gateway"));
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let scratch = TemporaryDirectory::new();
    let socket_path = scratch.path().join("writer.sock");
    assert!(socket_path.as_os_str().as_bytes().len() < 100);
    let realm = format!("gateway-test-{}-{nonce}", std::process::id());

    let mut store = Store::connect_nominated_build(&database_url, &server_binary).unwrap();
    store.migrate().unwrap();
    store.initialize(&realm, &release_path, 17).unwrap();
    let mut writer = RealmWriter::take_over(
        Store::connect_nominated_build(&database_url, &server_binary).unwrap(),
        &realm,
    )
    .unwrap();
    writer.claim_profile("alice", serde_json::from_value(json!(0)).unwrap()).unwrap();
    writer.claim_profile("bob", serde_json::from_value(json!(1)).unwrap()).unwrap();
    drop(writer);

    let mut writer_process = start_writer(&server_binary, &database_url, &realm, &socket_path);
    let first_gateway = start_gateway(&gateway_binary, &socket_path);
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
    assert_eq!(alice.actor.0, 0);
    assert_eq!(bob.actor.0, 1);
    assert_eq!(alice.release, bob.release);
    assert!(!alice.position.is_empty());
    assert!(!bob.position.is_empty());
    for (path, actor) in [
        (format!("{alice_path}/observation"), alice.actor.0),
        (format!("{bob_path}/observation"), bob.actor.0),
        (format!("{alice_path}/opportunities"), alice.actor.0),
        (format!("{bob_path}/opportunities"), bob.actor.0),
        (format!("{alice_path}/events"), alice.actor.0),
        (format!("{bob_path}/events"), bob.actor.0),
    ] {
        let (status, response) = get_json(first_gateway.address, &path);
        assert_eq!(status, 200);
        assert_eq!(response_identity_actor(response), actor);
    }

    let command: GatewayCommand = serde_json::from_value(json!({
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
    let command_body = serde_json::to_vec(&command).unwrap();
    let request_id = "restart-idempotency-key";
    let command_path = format!("/v1/realms/{realm}/profiles/alice/commands");
    let (first_status, first_command_response) = post_json(
        first_gateway.address,
        &command_path,
        request_id,
        &command_body,
    );
    assert_eq!(first_status, 200);
    let first_receipt = receipt_snapshot(first_command_response);
    assert_eq!(first_receipt.request_id, request_id);
    assert_eq!(first_receipt.state, ReceiptState::Received);
    let terminal_receipt = wait_for_rejected_receipt(
        first_gateway.address,
        &format!("{command_path}/{request_id}"),
    );
    assert!(terminal_receipt.position.is_some());
    assert!(terminal_receipt.reason.as_ref().is_some_and(|reason| !reason.is_empty()));
    assert!(!terminal_receipt.has_turn_report);

    let mut first_gateway = first_gateway.process;
    first_gateway.stop_with_sigterm();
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
    assert!(!alice_after_restart.position.is_empty());
    assert_eq!(bob_after_restart.actor.0, bob.actor.0);
    assert_eq!(bob_after_restart.generation, bob.generation);
    assert_eq!(bob_after_restart.release, bob.release);
    assert!(!bob_after_restart.position.is_empty());

    let receipt_path = format!("{command_path}/{request_id}");
    let (receipt_status, receipt_response) = get_json(second_gateway.address, &receipt_path);
    assert_eq!(receipt_status, 200);
    assert_eq!(receipt_snapshot(receipt_response), terminal_receipt);
    let (replay_status, replay_response) = post_json(
        second_gateway.address,
        &command_path,
        request_id,
        &command_body,
    );
    assert_eq!(replay_status, 200);
    assert_eq!(receipt_snapshot(replay_response), terminal_receipt);

    let mut database = a2_server::pg::Client::connect(
        &database_url,
        Duration::from_millis(a2_server::MAX_DATABASE_WAIT_MILLIS),
        Duration::from_millis(a2_server::MAX_DATABASE_SILENCE_MILLIS),
    )
    .unwrap();
    let receipt_count: i64 = database
        .query_one(
            "SELECT count(*) FROM command_requests WHERE realm=$1 AND principal=$2 AND request_id=$3",
            &[&realm, &"alice", &request_id],
        )
        .unwrap()
        .get(0);
    assert_eq!(receipt_count, 1);

    let mut second_gateway = second_gateway.process;
    second_gateway.stop_with_sigterm();
    writer_process.stop_now();
}

struct GatewayProcess {
    process: ChildProcess,
    address: SocketAddr,
}

fn start_gateway(binary: &Path, socket_path: &Path) -> GatewayProcess {
    let mut child = Process::new(binary)
        .arg(socket_path)
        .arg("127.0.0.1:0")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let stdout = BufReader::new(child.stdout.take().unwrap());
    let mut process = ChildProcess { stdout, child };
    let line = process.read_startup_line();
    let address = line
        .trim()
        .strip_prefix("a2-gateway listening on http://")
        .unwrap()
        .parse()
        .unwrap();
    GatewayProcess { process, address }
}

fn start_writer(binary: &Path, database_url: &str, realm: &str, socket_path: &Path) -> ChildProcess {
    let mut child = Process::new(binary)
        .arg("serve")
        .arg(database_url)
        .arg(realm)
        .arg("60000")
        .arg(socket_path)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let stdout = BufReader::new(child.stdout.take().unwrap());
    let mut process = ChildProcess { stdout, child };
    let ready: Value = serde_json::from_str(&process.read_startup_line()).unwrap();
    assert_eq!(ready["ready"], true);
    process
}

impl ChildProcess {
    fn stop_now(&mut self) {
        if self.child.try_wait().unwrap().is_none() {
            self.child.kill().unwrap();
            self.child.wait().unwrap();
        }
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
            position: receipt.position,
            reason: receipt.reason,
            has_turn_report: receipt.result.is_some(),
        },
        HttpResult::Ok(payload) => panic!("expected receipt payload, got {payload:?}"),
        HttpResult::Err(error) => panic!("receipt request failed: {:?}: {}", error.category, error.message),
    }
}

fn wait_for_rejected_receipt(address: SocketAddr, path: &str) -> ReceiptSnapshot {
    let deadline = Instant::now() + HTTP_IO_DEADLINE;
    loop {
        let (status, response) = get_json(address, path);
        assert_eq!(status, 200);
        let receipt = receipt_snapshot(response);
        if receipt.state == ReceiptState::Rejected {
            return receipt;
        }
        assert_eq!(receipt.state, ReceiptState::Received);
        assert!(Instant::now() < deadline, "writer did not reject the invalid opportunity in time");
        thread::sleep(Duration::from_millis(50));
    }
}

fn response_identity_actor(response: HttpEnvelope) -> u32 {
    match response.result {
        HttpResult::Ok(BridgePayload::Profile { identity, .. })
        | HttpResult::Ok(BridgePayload::Observation { identity, .. })
        | HttpResult::Ok(BridgePayload::Opportunities { identity, .. })
        | HttpResult::Ok(BridgePayload::Receipt { identity, .. })
        | HttpResult::Ok(BridgePayload::Events { identity, .. }) => identity.actor.0,
        HttpResult::Err(error) => panic!("profile request failed: {:?}: {}", error.category, error.message),
    }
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
