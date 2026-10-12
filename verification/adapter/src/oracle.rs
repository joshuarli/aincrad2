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
