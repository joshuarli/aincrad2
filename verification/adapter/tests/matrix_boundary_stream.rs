//! Harness-only IPC checks of the actual selected CLI. Synthetic counter exchanges
//! check conversation plumbing and never qualify native semantics or an R8 row.

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

struct Conversation {
    child: Child,
    input: Option<ChildStdin>,
    output: Receiver<String>,
    reader: Option<JoinHandle<()>>,
}

impl Conversation {
    fn open() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_a2-verification")).arg("call-stream")
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit()).spawn().unwrap();
        let input = child.stdin.take().unwrap();
        let stdout = child.stdout.take().unwrap();
        let (send, output) = mpsc::sync_channel(4);
        let reader = std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let line = line.unwrap();
                if send.try_send(line).is_err() { break; }
            }
        });
        Self { child, input:Some(input), output, reader:Some(reader) }
    }

    fn ask(&mut self, line: &str) -> serde_json::Value {
        let input = self.input.as_mut().unwrap();
        writeln!(input,"{line}").and_then(|()| input.flush()).unwrap();
        let reply = self.output.recv_timeout(Duration::from_secs(2))
            .expect("actual CLI must flush a reply before stdin closes");
        serde_json::from_str(&reply).unwrap()
    }

    fn finish(&mut self) -> bool {
        self.input.take();
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                self.reader.take().unwrap().join().unwrap();
                return status.success();
            }
            assert!(Instant::now() < deadline,"actual CLI must exit at EOF");
            std::thread::yield_now();
        }
    }
}

impl Drop for Conversation {
    fn drop(&mut self) {
        self.input.take();
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(reader) = self.reader.take() { let _ = reader.join(); }
    }
}

const INIT: &str = r#"{"v":2,"kind":"init","id":"harness-stream.init","profile":"reference-v1","domain":"synthetic-counter","params":{"limit":"10","schema":"synthetic-counter.params/1","start":"0"}}"#;

#[test]
fn matrix_boundary_harness_actual_cli_flushes_multiple_requests_before_eof() {
    let mut conversation = Conversation::open();
    let initialization = conversation.ask(INIT);
    assert_eq!(initialization["id"],"harness-stream.init");
    assert_eq!(initialization["post"]["count"],"0");
    let validation = format!("{{\"v\":2,\"kind\":\"validate\",\"id\":\"harness-stream.v0\",\"profile\":\"reference-v1\",\"domain\":\"synthetic-counter\",\"state\":{}}}",initialization["post"]);
    let reply = conversation.ask(&validation);
    assert_eq!(reply["id"],"harness-stream.v0");
    assert_eq!(reply["result"],serde_json::json!({"applied":{}}));
    assert!(conversation.finish());
}

#[test]
fn matrix_boundary_harness_actual_cli_protocol_error_remains_nonpassing() {
    let mut conversation = Conversation::open();
    let error = conversation.ask(r#"{"v":1}"#);
    assert_eq!(error["error"]["code"],"unknown-version");
    assert_eq!(conversation.ask(INIT)["id"],"harness-stream.init");
    assert!(!conversation.finish());
}

#[test]
fn matrix_boundary_actual_cli_refuses_a_caller_selected_source_root() {
    let output = Command::new(env!("CARGO_BIN_EXE_a2-verification"))
        .args(["matrix-boundary","--root",env!("CARGO_MANIFEST_DIR"),"--file","/unused-request"])
        .output().unwrap();
    assert_eq!(output.status.code(),Some(2));
    assert!(String::from_utf8(output.stderr).unwrap().contains("actual compile-time authored source root"));
}

#[cfg(unix)]
#[test]
fn matrix_boundary_actual_cli_checks_request_size_before_opening_its_contents() {
    use std::os::unix::fs::PermissionsExt;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
    let scratch = root.join(".work/tmp");
    std::fs::create_dir_all(&scratch).unwrap();
    let path = scratch.join(format!("oversized-boundary-request-{}",std::process::id()));
    let file = std::fs::OpenOptions::new().write(true).create_new(true).open(&path).unwrap();
    file.set_len(64 * 1024 + 1).unwrap();
    std::fs::set_permissions(&path,std::fs::Permissions::from_mode(0)).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_a2-verification"))
        .args(["matrix-boundary","--root"]).arg(&root).arg("--file").arg(&path).output().unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(output.status.code(),Some(2));
    assert!(String::from_utf8(output.stderr).unwrap().contains("request exceeds 64 KiB"),
        "oversized metadata must be rejected before an unreadable request is opened");
}
