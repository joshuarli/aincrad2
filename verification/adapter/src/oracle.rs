//! The Lean oracle as a child process: JSON Lines in, JSON Lines out.

use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};

/// Sends every line to the oracle and returns its stdout lines and exit status. A
/// writer thread keeps both pipes draining so a large batch cannot deadlock.
pub fn exchange(oracle: &Path, lines: &[String]) -> Result<(Vec<String>, i32), String> {
    let mut child = Command::new(oracle)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("cannot start oracle {}: {e}", oracle.display()))?;
    let mut stdin = child.stdin.take().expect("piped stdin");
    let mut stdout = child.stdout.take().expect("piped stdout");
    let mut input = String::new();
    for l in lines {
        input.push_str(l);
        input.push('\n');
    }
    let mut output = String::new();
    std::thread::scope(|s| {
        s.spawn(move || {
            // A closed pipe means the oracle exited early; the exit status reports it.
            let _ = stdin.write_all(input.as_bytes());
        });
        let _ = stdout.read_to_string(&mut output);
    });
    let status = child.wait().map_err(|e| format!("oracle wait failed: {e}"))?;
    let code = status.code().unwrap_or(-1);
    Ok((output.lines().map(str::to_string).collect(), code))
}

/// The oracle kept open for a request-reply conversation, so each request can be built
/// from the previous reply. A reply that does not come in `timeout` is a timeout; an
/// oracle that stops writing is a closed peer. Neither is ever an agreement.
pub struct Session {
    child: std::process::Child,
    stdin: std::process::ChildStdin,
    replies: std::sync::mpsc::Receiver<String>,
    timeout: std::time::Duration,
}

impl Session {
    pub fn open(oracle: &Path, timeout: std::time::Duration) -> Result<Self, crate::trace::ModelError> {
        use std::io::BufRead;
        let mut child = Command::new(oracle)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| {
                crate::trace::ModelError::Io(format!("cannot start oracle {}: {e}", oracle.display()))
            })?;
        let stdin = child.stdin.take().expect("piped stdin");
        let stdout = child.stdout.take().expect("piped stdout");
        let (tx, replies) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in std::io::BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        Ok(Self { child, stdin, replies, timeout })
    }
}

impl crate::trace::Model for Session {
    fn ask(&mut self, line: &str) -> Result<String, crate::trace::ModelError> {
        use crate::trace::ModelError;
        writeln!(self.stdin, "{line}")
            .and_then(|()| self.stdin.flush())
            .map_err(|e| ModelError::Io(format!("write to oracle: {e}")))?;
        match self.replies.recv_timeout(self.timeout) {
            Ok(l) => Ok(l),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Err(ModelError::Timeout),
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => Err(ModelError::Closed),
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
