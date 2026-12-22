//! `cargo xtask <command>` — the logic behind the Makefile's porcelain.
//!
//! - `lint-floats`: no `f32`/`f64` tokens in the deterministic crates.
//! - `lint-banned`: none of the names that make a run depend on the process it
//!   runs in (hash-ordered collections, the wall clock, unkeyed randomness, free
//!   threads) in the deterministic crates.
//! - `determinism`: each determinism seed, and each battle scenario marked for
//!   it, runs twice in separate processes and must print identical hashes.
//!   Hashes are printed for information only; nothing is stored, so a failure
//!   always means real nondeterminism.
//! - `ci`: builds the gate's artifacts once, then runs independent checks together.
#![allow(clippy::print_stdout)]

mod ci;
mod gate;

use a2_base::native_parallel;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const DETERMINISM_SEEDS: &[u64] = &[1, 2, 3, 42, 1337];
/// A world run is long enough to reach the mid-game systems, not a whole year: nondeterminism
/// shows up as soon as two processes diverge, and the full 365 days cost several times as much.
const DETERMINISM_DAYS: &str = "90";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("ci") if args.len() == 1 => ci::run(false),
        Some("ci") if args.as_slice() == ["ci", "--full"] => ci::run(true),
        Some("determinism") if args.len() == 1 => determinism(),
        Some("lint-floats") => lint_floats(),
        Some("lint-banned") => lint_banned(),
        Some("gate") => gate::run(&args[1..]),
        _ => Err("usage: cargo xtask <lint-floats | lint-banned | determinism | ci [--full] | gate <plan|run|status|manual>>".into()),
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

// ── lint-floats, lint-banned ──────────────────────────────────────────────────

/// The crates a run's result is computed in.
const DETERMINISTIC_CRATES: &[&str] = &[
    "crates/base",
    "crates/content",
    "crates/protocol",
    "crates/model",
    "crates/agent",
    "crates/sim",
    "crates/runtime",
    "crates/analysis",
    "crates/battle",
    "crates/battle-text",
];

fn lint_floats() -> Result<(), String> {
    let hits = lines_where(DETERMINISTIC_CRATES, has_float_token)?;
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

/// Causal state cannot acquire hash iteration order through a new collection.
const CAUSAL_CRATES: &[&str] = &[
    "crates/base", "crates/content", "crates/protocol", "crates/model",
    "crates/agent", "crates/sim", "crates/battle", "crates/runtime",
];
const BANNED_NAMES: &[&str] = &["Instant", "SystemTime", "thread_rng", "SmallRng"];
const BANNED_PATHS: &[&str] = &["std::time", "thread::spawn"];

fn lint_banned() -> Result<(), String> {
    let mut hits = lines_where(DETERMINISTIC_CRATES, has_banned_name)?;
    hits.extend(lines_where(CAUSAL_CRATES, has_hash_collection)?);
    hits.sort();
    if hits.is_empty() {
        println!("no hash collections in causal crates; no wall clock, unkeyed randomness or free threads in deterministic crates");
        Ok(())
    } else {
        Err(format!(
            "banned in deterministic crates (use BTreeMap or a Vec by id, simulation time, a keyed stream, bounded workers):\n{}",
            hits.join("\n")
        ))
    }
}

fn has_banned_name(code: &str) -> bool {
    BANNED_PATHS.iter().any(|path| code.contains(path)) || has_name(code, BANNED_NAMES)
}

fn has_hash_collection(code: &str) -> bool {
    has_name(code, &["HashMap", "HashSet"])
}

fn has_name(code: &str, names: &[&str]) -> bool {
    let b = code.as_bytes();
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    names.iter().any(|name| {
            code.match_indices(name).any(|(i, _)| {
                let before = i == 0 || !ident(b[i - 1]);
                let after = i + name.len() >= b.len() || !ident(b[i + name.len()]);
                before && after
            })
        })
}

/// Every line of the deterministic crates' sources whose code, comments aside, `banned`
/// holds of, as `path:line: text`.
fn lines_where(crates: &[&str], banned: fn(&str) -> bool) -> Result<Vec<String>, String> {
    let root = root();
    let mut hits = Vec::new();
    for krate in crates {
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
                        if banned(code) {
                            let rel = path.strip_prefix(&root).unwrap_or(&path).display();
                            hits.push(format!("{rel}:{}: {}", n + 1, line.trim()));
                        }
                    }
                }
            }
        }
    }
    Ok(hits)
}

fn has_float_token(code: &str) -> bool {
    // serde's `Serializer` requires a method for each float width, so a walker must name
    // them; no float value is read or written here.
    if code.contains("serialize_f32") || code.contains("serialize_f64") { return false; }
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
    build_tools()?;
    determinism_runs(DETERMINISM_SEEDS.len() * 2)
}

fn build_tools() -> Result<(), String> {
    let root = root();
    run(Command::new("cargo")
        .args(["build", "--release", "-p", "a2-worldlab", "-p", "a2-battlelab"])
        .current_dir(&root))
}

fn release_dir() -> Result<PathBuf, String> {
    let xtask = std::env::current_exe().map_err(|error| error.to_string())?;
    release_dir_for(&xtask)
}

fn release_dir_for(xtask: &Path) -> Result<PathBuf, String> {
    xtask.ancestors().nth(2).map(|dir| dir.join("release"))
        .ok_or_else(|| format!("missing Cargo profile directory for {}", xtask.display()))
}

fn determinism_runs(worker_limit: usize) -> Result<(), String> {
    let release = release_dir()?;
    let worldlab = release.join("worldlab");
    let battlelab = release.join("battlelab");

    // Each run compiles the content tree itself and refuses a battle pack that does not
    // cover the world pack, so the compiler is inside what must repeat.
    let results = repeat_runs("seed", worker_limit, |seed| { let mut command = Command::new(&worldlab); command.args(["run", "--seed", &seed.to_string(), "--content", "content", "--day-cap", DETERMINISM_DAYS]); command });
    for (&seed, result) in DETERMINISM_SEEDS.iter().zip(results) {
        let hash = result?;
        println!("seed {seed:>5}  {hash}");
    }

    // Every battle scenario marked for it, on the rules with the test layer on top.
    let results = repeat_runs("battle scenarios seed", worker_limit, |seed| { let mut command = Command::new(&battlelab); command.args(["digests", "--seed", &seed.to_string()]); command });
    let mut lines = Vec::new();
    for (&seed, result) in DETERMINISM_SEEDS.iter().zip(results) {
        let digests = result?;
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

/// Each copy is a separate worker job so a slow seed cannot leave the other workers
/// idle. Pairing in input order keeps comparisons and failures independent of timing.
fn repeat_runs(label: &str, worker_limit: usize, command: impl Fn(u64) -> Command + Sync) -> Vec<Result<String, String>> {
    let root = root();
    let seeds: Vec<_> = DETERMINISM_SEEDS.iter().flat_map(|&seed| [seed, seed]).collect();
    let run = |&seed: &u64| output(command(seed).env("A2_WORKERS", "1").current_dir(&root));
    let outputs = if std::env::var_os("A2_WORKERS").is_some() {
        native_parallel::map(&seeds, run)
    } else {
        // Two cores stay free so the machine is usable while the gate runs, whoever calls.
        let cores = std::thread::available_parallelism().expect("native worker availability").get();
        let workers = cores.saturating_sub(2).max(1).min(worker_limit);
        native_parallel::map_with_workers(&seeds, &run, workers)
    };
    let mut outputs = outputs.into_iter();
    DETERMINISM_SEEDS.iter().map(|seed| {
        let a = outputs.next().expect("first process per seed");
        let b = outputs.next().expect("second process per seed");
        let (a, b) = (a?, b?);
        if a != b { return Err(format!("{label} {seed}: two runs differ:\n{a}\nvs\n{b}")); }
        Ok(a)
    }).collect()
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

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn release_tools_follow_the_cargo_target_that_built_xtask() {
        for root in ["target", "out/x86_64-unknown-linux-musl", "out/aarch64-unknown-linux-musl"] {
            let root = Path::new(root);
            assert_eq!(release_dir_for(&root.join("debug/xtask")).unwrap(), root.join("release"));
        }
    }

    #[test]
    fn hash_collection_guard_is_separate_from_process_dependent_sources() {
        for code in ["use hashbrown::HashMap;", "HashSet<PlayerId>"] {
            assert!(has_hash_collection(code));
            assert!(!has_banned_name(code));
        }
        for code in ["MyHashMap", "HashSetView"] {assert!(!has_hash_collection(code));}
        for code in ["Instant::now()", "std::time::Duration", "thread_rng()"] {assert!(has_banned_name(code));}
        for krate in ["crates/sim", "crates/model", "crates/agent", "crates/battle", "crates/runtime"] {assert!(CAUSAL_CRATES.contains(&krate)); assert!(DETERMINISTIC_CRATES.contains(&krate));}
        for krate in ["crates/analysis", "crates/battle-text"] {
            assert!(DETERMINISTIC_CRATES.contains(&krate));
            assert!(!CAUSAL_CRATES.contains(&krate));
        }
    }

    #[test]
    fn a_failed_pair_does_not_shift_the_following_seed_comparisons() {
        let results = repeat_runs("seed", 4, |seed| {
            let mut command = Command::new("sh");
            command.args(["-c", "if [ \"$1\" = 1 ]; then exit 7; fi; printf '%s' \"$1\"", "repeat", &seed.to_string()]);
            command
        });
        let mut results = results.into_iter();
        assert!(results.next().unwrap().is_err());
        assert_eq!(results.collect::<Result<Vec<_>, _>>().unwrap(), vec!["2", "3", "42", "1337"]);
    }

    #[test]
    fn different_process_outputs_are_rejected_for_their_seed() {
        let directory = std::env::temp_dir().join(format!("a2-xtask-repeat-{}", std::process::id()));
        std::fs::create_dir(&directory).unwrap();
        let results = repeat_runs("seed", 4, |seed| {
            let mut command = Command::new("sh");
            // The shell's own exclusive create: some `mkdir` programs let both of two racing runs succeed.
            command.args(["-c", "if (set -C; : > \"$1\"); then printf first; else printf second; fi", "repeat"])
                .arg(directory.join(seed.to_string()));
            command
        });
        std::fs::remove_dir_all(directory).unwrap();
        for (&seed, result) in DETERMINISM_SEEDS.iter().zip(results) {
            assert!(result.unwrap_err().starts_with(&format!("seed {seed}: two runs differ:")));
        }
    }
}
