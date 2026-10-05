//! `cargo xtask <command>` — the logic behind the Makefile's porcelain.
//!
//! - `lint-floats`: no `f32`/`f64` tokens in the deterministic crates (clippy's
//!   `float_arithmetic` only catches arithmetic, not types or casts).
//! - `determinism`: each determinism seed, and each battle scenario marked for
//!   it, runs twice in separate processes and must print identical hashes.
//!   Hashes are printed for information only; nothing is stored, so a failure
//!   always means real nondeterminism.
#![allow(clippy::print_stdout)]

use rayon::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

#[path = "../../crates/sim/src/native_parallel.rs"]
mod native_parallel;

const DETERMINISM_SEEDS: &[u64] = &[1, 2, 3, 42, 1337];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("determinism") if args.len() == 1 => determinism(),
        Some("lint-floats") => lint_floats(),
        _ => Err("usage: cargo xtask <lint-floats | determinism>".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("xtask: {e}");
            ExitCode::FAILURE
        }
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

// ── lint-floats ───────────────────────────────────────────────────────────────

const NO_FLOAT_CRATES: &[&str] = &[
    "crates/base",
    "crates/content",
    "crates/protocol",
    "crates/sim",
    "crates/analysis",
    "crates/battle",
    "crates/battle-text",
];

fn lint_floats() -> Result<(), String> {
    let root = root();
    let mut hits = Vec::new();
    for krate in NO_FLOAT_CRATES {
        let mut stack = vec![root.join(krate).join("src")];
        while let Some(dir) = stack.pop() {
            for e in fs::read_dir(&dir).map_err(|e| e.to_string())? {
                let path = e.map_err(|e| e.to_string())?.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|x| x == "rs") {
                    let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
                    for (n, line) in text.lines().enumerate() {
                        let code = line.split("//").next().unwrap_or("");
                        if has_float_token(code) {
                            let rel = path.strip_prefix(&root).unwrap_or(&path).display();
                            hits.push(format!("{rel}:{}: {}", n + 1, line.trim()));
                        }
                    }
                }
            }
        }
    }
    if hits.is_empty() {
        println!("no floats in deterministic crates");
        Ok(())
    } else {
        Err(format!(
            "floats are banned in deterministic crates:\n{}",
            hits.join("\n")
        ))
    }
}

fn has_float_token(code: &str) -> bool {
    let b = code.as_bytes();
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    ["f32", "f64"].iter().any(|t| {
        code.match_indices(t).any(|(i, _)| {
            // a digit before is a literal suffix (`1.0f64`): still a float
            let before = i == 0 || !(b[i - 1].is_ascii_alphabetic() || b[i - 1] == b'_');
            let after = i + 3 >= b.len() || !ident(b[i + 3]);
            before && after
        })
    })
}

// ── determinism ───────────────────────────────────────────────────────────────

/// Two separate processes per case, so nothing that varies per process (address layout,
/// hasher keys, thread scheduling) can agree with itself by accident.
fn determinism() -> Result<(), String> {
    let root = root();
    run(Command::new("cargo")
        .args(["build", "--release", "-p", "a2-worldlab", "-p", "a2-battlelab"])
        .current_dir(&root))?;
    let worldlab = root.join("target/release/worldlab");
    let battlelab = root.join("target/release/battlelab");
    let twice = |label: String, command: &dyn Fn() -> Command| -> Result<String, String> {
        let a = output(command().env("RAYON_NUM_THREADS", "1").current_dir(&root))?;
        let b = output(command().env("RAYON_NUM_THREADS", "1").current_dir(&root))?;
        if a != b {
            return Err(format!("{label}: two runs differ:\n{a}\nvs\n{b}"));
        }
        Ok(a)
    };

    // Each run compiles the content tree itself and refuses a battle pack that does not
    // cover the world pack, so the compiler is inside what must repeat.
    let results: Vec<Result<(u64, String), String>> = native_parallel::with_workers(|| DETERMINISM_SEEDS.par_iter().map(|&seed| {
        twice(format!("seed {seed}"), &|| { let mut c = Command::new(&worldlab); c.args(["run", "--seed", &seed.to_string(), "--content", "content"]); c }).map(|hash| (seed, hash))
    }).collect());
    for result in results {
        let (seed, hash) = result?;
        println!("seed {seed:>5}  {hash}");
    }

    // Every battle scenario marked for it, on the rules with the test layer on top.
    let results: Vec<Result<(u64, String), String>> = native_parallel::with_workers(|| DETERMINISM_SEEDS.par_iter().map(|&seed| {
        twice(format!("battle scenarios seed {seed}"), &|| { let mut c = Command::new(&battlelab); c.args(["digests", "--seed", &seed.to_string()]); c }).map(|digests| (seed, digests))
    }).collect());
    let mut lines = Vec::new();
    for result in results {
        let (seed, digests) = result?;
        if digests.is_empty() {
            return Err("no battle scenario is marked for the determinism run".into());
        }
        lines.extend(digests.lines().map(|line| { let (name, digest) = line.split_once(' ').unwrap_or((line, "")); (name.to_owned(), seed, digest.to_owned()) }));
    }
    lines.sort();
    for (name, seed, digest) in lines {
        println!("battle {name} seed {seed} {digest}");
    }
    Ok(())
}

fn run(cmd: &mut Command) -> Result<(), String> {
    let st = cmd.status().map_err(|e| e.to_string())?;
    if st.success() {
        Ok(())
    } else {
        Err(format!("{cmd:?} failed"))
    }
}

fn output(cmd: &mut Command) -> Result<String, String> {
    let o = cmd.output().map_err(|e| e.to_string())?;
    if !o.status.success() {
        return Err(format!("{cmd:?}: {}", String::from_utf8_lossy(&o.stderr)));
    }
    Ok(String::from_utf8_lossy(&o.stdout).trim().to_owned())
}
