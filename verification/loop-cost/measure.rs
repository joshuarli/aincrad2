use std::env;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::process::{Child, Command, ExitCode, ExitStatus, Stdio};
use std::time::Instant;

struct RunningChild(Option<Child>);

impl RunningChild {
    fn wait(mut self) -> io::Result<ExitStatus> {
        let status = self.0.as_mut().expect("child is owned").wait()?;
        self.0.take();
        Ok(status)
    }
}

impl Drop for RunningChild {
    fn drop(&mut self) {
        if let Some(child) = self.0.as_mut() {
            match child.try_wait() {
                Ok(Some(_)) => {}
                Ok(None) | Err(_) => {
                    let _ = child.kill();
                    let _ = child.wait();
                }
            }
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("loop-cost: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<u8, String> {
    let mut args = env::args_os().skip(1);
    match args.next().as_deref() {
        Some(arg) if arg == OsStr::new("run") => run_command(args.collect()),
        Some(arg) if arg == OsStr::new("size") => size_command(args.collect()),
        Some(arg) if arg == OsStr::new("help") || arg == OsStr::new("--help") => {
            print_help();
            Ok(0)
        }
        _ => Err("expected `run`, `size`, or `help`".into()),
    }
}

fn print_help() {
    println!("Usage:\n  loop-cost run LABEL STATE [--cwd DIR] -- PROGRAM [ARG ...]\n  loop-cost size PATH\n\nSTATE describes the caller's cache state; this tool does not clear or inspect build caches.\n`run` executes one command with inherited output and reports wall time and exit status only\nwhen perf-gate-ready passes both checks. `size` counts regular files and apparent bytes without\nfollowing symlinks.");
}

fn run_command(args: Vec<OsString>) -> Result<u8, String> {
    let mut args = args.into_iter();
    let label = text_arg(args.next(), "run needs a label")?;
    let state = text_arg(args.next(), "run needs a cache-state label")?;
    check_label(&label)?;
    check_label(&state)?;

    let mut cwd = None;
    let mut rest = Vec::new();
    let mut parsing_options = true;
    while let Some(arg) = args.next() {
        if parsing_options && arg == OsStr::new("--") {
            parsing_options = false;
            rest.extend(args);
            break;
        }
        if parsing_options && arg == OsStr::new("--cwd") {
            if cwd.is_some() {
                return Err("`--cwd` may be given once".into());
            }
            cwd = Some(PathBuf::from(args.next().ok_or("`--cwd` needs a directory")?));
        } else if parsing_options {
            return Err(format!("unexpected option {}", arg.to_string_lossy()));
        } else {
            rest.push(arg);
        }
    }
    if parsing_options {
        return Err("run needs `-- PROGRAM [ARG ...]`".into());
    }
    let Some(program) = rest.first().cloned() else {
        return Err("run needs a program after `--`".into());
    };
    let command_args = rest[1..].to_vec();

    let repo = repo_root(env::current_dir().map_err(|error| error.to_string())?)?;
    let run_cwd = match cwd {
        Some(path) if path.is_absolute() => path,
        Some(path) => repo.join(path),
        None => repo.clone(),
    }
    .canonicalize()
    .map_err(|error| format!("cannot resolve command directory: {error}"))?;
    if !run_cwd.starts_with(&repo) || !run_cwd.is_dir() {
        return Err("command directory must be a directory inside the repository".into());
    }
    let scratch = repo.join(".work/tmp");
    require_real_directory(&repo.join(".work"))?;
    require_real_directory(&scratch)?;
    let scratch = scratch.canonicalize().map_err(|error| error.to_string())?;
    if !scratch.starts_with(&repo) {
        return Err(".work/tmp resolves outside the repository".into());
    }

    if !perf_gate_ready()? {
        eprintln!("perf gate deferred: host busy");
        return Ok(75);
    }

    let start = Instant::now();
    let mut command = Command::new(&program);
    command
        .args(&command_args)
        .current_dir(&run_cwd)
        .stdin(Stdio::null())
        .env("TMPDIR", &scratch);
    let child = command
        .spawn()
        .map_err(|error| format!("cannot start {:?}: {error}", program))?;
    let status = RunningChild(Some(child))
        .wait()
        .map_err(|error| format!("cannot wait for {:?}: {error}", program))?;
    let elapsed = start.elapsed();

    if !perf_gate_ready()? {
        eprintln!("perf gate deferred: host busy; measurement discarded");
        return Ok(75);
    }

    println!(
        "loop-cost.v1\tlabel={label}\tstate={state}\texit={}\tsignal={}\twall_ns={}",
        status.code().map_or_else(|| "none".into(), |code| code.to_string()),
        signal_number(&status),
        elapsed.as_nanos()
    );
    println!("command\t{:?}\t{:?}", program, command_args);
    println!("cwd\t{}", run_cwd.display());
    for key in [
        "CARGO_BUILD_JOBS",
        "CARGO_TARGET_DIR",
        "CARGO_ENCODED_RUSTFLAGS",
        "RUSTFLAGS",
        "RUSTC",
        "RUSTC_WRAPPER",
        "RUSTC_WORKSPACE_WRAPPER",
        "LEAN_PATH",
    ] {
        println!("env\t{key}\t{:?}", env::var_os(key));
    }
    println!("env\tTMPDIR\t{:?}", scratch);
    Ok(status_code(&status))
}

fn size_command(args: Vec<OsString>) -> Result<u8, String> {
    if args.len() != 1 {
        return Err("size needs exactly one repository-relative path".into());
    }
    let path = PathBuf::from(&args[0]);
    if path.is_absolute()
        || path
            .components()
            .any(|part| matches!(part, Component::ParentDir | Component::RootDir | Component::Prefix(_)))
    {
        return Err("size path must stay inside the repository".into());
    }
    let repo = repo_root(env::current_dir().map_err(|error| error.to_string())?)?;
    let path = repo.join(path);
    let mut total = Census::default();
    census(&path, &mut total)?;
    println!(
        "loop-cost.size.v1\tpath={}\tfiles={}\tfile_bytes={}",
        path.strip_prefix(&repo).unwrap().display(),
        total.files,
        total.bytes
    );
    Ok(0)
}

#[derive(Default)]
struct Census {
    files: u64,
    bytes: u64,
}

fn census(path: &Path, total: &mut Census) -> Result<(), String> {
    let metadata = fs::symlink_metadata(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let kind = metadata.file_type();
    if kind.is_symlink() {
        return Err(format!("refusing to follow symlink {}", path.display()));
    }
    if kind.is_file() {
        total.files = total.files.checked_add(1).ok_or("file count overflow")?;
        total.bytes = total.bytes.checked_add(metadata.len()).ok_or("byte count overflow")?;
        return Ok(());
    }
    if !kind.is_dir() {
        return Err(format!("unsupported filesystem entry {}", path.display()));
    }
    let mut entries: Vec<_> = fs::read_dir(path)
        .map_err(|error| format!("{}: {error}", path.display()))?
        .map(|entry| entry.map_err(|error| error.to_string()))
        .collect::<Result<_, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        census(&entry.path(), total)?;
    }
    Ok(())
}

fn repo_root(mut path: PathBuf) -> Result<PathBuf, String> {
    loop {
        if path.join(".git").exists() {
            return path.canonicalize().map_err(|error| error.to_string());
        }
        if !path.pop() {
            return Err("current directory is not inside a git worktree".into());
        }
    }
}

fn require_real_directory(path: &Path) -> Result<(), String> {
    let metadata = fs::symlink_metadata(path).map_err(|error| format!("{}: {error}", path.display()))?;
    if metadata.file_type().is_dir() {
        Ok(())
    } else {
        Err(format!("{} must be a real directory", path.display()))
    }
}

fn perf_gate_ready() -> Result<bool, String> {
    let result = Command::new("perf-gate-ready")
        .arg("-1")
        .output()
        .map_err(|error| format!("cannot run perf-gate-ready: {error}"))?;
    match result.status.code() {
        Some(0) => Ok(true),
        Some(75) => Ok(false),
        Some(code) => Err(format!("perf-gate-ready exited {code}")),
        None => Err("perf-gate-ready ended without an exit code".into()),
    }
}

fn text_arg(arg: Option<OsString>, missing: &str) -> Result<String, String> {
    let arg = arg.ok_or_else(|| missing.to_string())?;
    let text = arg.into_string().map_err(|_| "label is not UTF-8".to_string())?;
    Ok(text)
}

fn check_label(label: &str) -> Result<(), String> {
    if label.is_empty() || label.chars().any(char::is_control) {
        Err("labels must be nonempty and contain no control characters".into())
    } else {
        Ok(())
    }
}

fn status_code(status: &ExitStatus) -> u8 {
    match status.code() {
        Some(0) => 0,
        Some(code) => code.clamp(1, 255) as u8,
        None => 128,
    }
}

#[cfg(unix)]
fn signal_number(status: &ExitStatus) -> String {
    use std::os::unix::process::ExitStatusExt;
    status.signal().map_or_else(|| "none".into(), |signal| signal.to_string())
}

#[cfg(not(unix))]
fn signal_number(_: &ExitStatus) -> String {
    "unsupported".into()
}
