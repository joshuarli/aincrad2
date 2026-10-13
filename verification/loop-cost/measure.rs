use std::env;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
#[cfg(not(unix))]
compile_error!("loop-cost requires Unix process-group support");
#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, ExitCode, ExitStatus, Stdio};
use std::time::Instant;

struct RunningChild {
    child: Option<Child>,
    process_group: u32,
    group_owned: bool,
}

impl RunningChild {
    fn spawn(mut command: Command) -> io::Result<Self> {
        command.process_group(0);
        let child = command.spawn()?;
        Ok(Self {
            process_group: child.id(),
            child: Some(child),
            group_owned: true,
        })
    }

    fn wait_direct(&mut self) -> io::Result<ExitStatus> {
        let status = self.child.as_mut().expect("child is owned").wait()?;
        self.child.take();
        Ok(status)
    }

    fn cleanup_group(&mut self) -> io::Result<bool> {
        if !self.group_owned {
            return Ok(false);
        }
        let signalled = signal_process_group(self.process_group, "-KILL")?;
        self.group_owned = false;
        Ok(signalled)
    }

    fn reap_direct_child(&mut self) -> io::Result<()> {
        let Some(child) = self.child.as_mut() else {
            return Ok(());
        };
        match child.try_wait() {
            Ok(Some(_)) => {
                self.child.take();
                Ok(())
            }
            probe => {
                let kill_error = child.kill().err();
                match child.wait() {
                    Ok(_) => {
                        // A failed kill is harmless once wait confirms the child exited.
                        self.child.take();
                        Ok(())
                    }
                    Err(wait_error) => Err(io::Error::other(format!(
                        "cannot reap direct child: wait={wait_error}; try_wait={probe:?}; kill={kill_error:?}"
                    ))),
                }
            }
        }
    }
}

impl Drop for RunningChild {
    fn drop(&mut self) {
        let group_error = self.cleanup_group().err();
        let child_error = self.reap_direct_child().err();
        // Drop cannot return cleanup failures or replace an active command error.
        let mut stderr = io::stderr().lock();
        if let Some(error) = group_error {
            let _ = writeln!(stderr, "loop-cost: process-group cleanup failed: {error}");
        }
        if let Some(error) = child_error {
            let _ = writeln!(stderr, "loop-cost: direct-child reap failed: {error}");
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
    run_command_with_gate(args, OsStr::new("perf-gate-ready"))
}

fn run_command_with_gate(args: Vec<OsString>, gate_program: &OsStr) -> Result<u8, String> {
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

    if !perf_gate_ready(gate_program, &[])? {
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
    let mut child = RunningChild::spawn(command)
        .map_err(|error| format!("cannot start {:?}: {error}", program))?;
    let status = child
        .wait_direct()
        .map_err(|error| format!("cannot wait for {:?}: {error}", program))?;
    let group_signal = child
        .cleanup_group()
        .map_err(|error| format!("cannot clean process group for {:?}: {error}", program))?;
    let elapsed = start.elapsed();

    if !perf_gate_ready(gate_program, &["-1"])? {
        eprintln!("perf gate deferred: host busy; measurement discarded");
        return Ok(75);
    }

    println!(
        "loop-cost.v1\tlabel={label}\tstate={state}\texit={}\tsignal={}\tgroup_signal={}\twall_ns={}",
        status.code().map_or_else(|| "none".into(), |code| code.to_string()),
        signal_number(&status),
        if group_signal { "sent" } else { "none" },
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

fn perf_gate_ready(program: &OsStr, args: &[&str]) -> Result<bool, String> {
    let result = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("cannot run {program:?}: {error}"))?;
    match result.status.code() {
        Some(0) => Ok(true),
        Some(75) => Ok(false),
        Some(code) => Err(format!("perf-gate-ready exited {code}")),
        None => Err("perf-gate-ready ended without an exit code".into()),
    }
}

fn signal_process_group(process_group: u32, signal: &str) -> io::Result<bool> {
    let group = format!("-{process_group}");
    let output = Command::new("/bin/kill")
        .arg(signal)
        .arg(&group)
        .env_clear()
        .env("LC_ALL", "C")
        .output()?;
    if output.status.success() {
        return Ok(true);
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    if stderr.to_ascii_lowercase().contains("no such process") {
        return Ok(false);
    }
    Err(io::Error::other(format!(
        "/bin/kill {signal} {group} exited {:?}: {}",
        output.status.code(),
        stderr.trim()
    )))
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Duration;

    static NEXT_SCRATCH: AtomicU64 = AtomicU64::new(0);

    struct Scratch(PathBuf);

    impl Scratch {
        fn new() -> Self {
            let repo = repo_root(env::current_dir().unwrap()).unwrap();
            let parent = repo.join(".work/tmp");
            let path = parent.join(format!(
                "loop-cost-test-{}-{}",
                std::process::id(),
                NEXT_SCRATCH.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    fn executable(path: &Path, source: &str) -> PathBuf {
        fs::write(path, source).unwrap();
        let mut permissions = fs::metadata(path).unwrap().permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(path, permissions).unwrap();
        path.to_path_buf()
    }

    fn command_args(script: &str, marker: &Path) -> Vec<OsString> {
        vec![
            "gate-test".into(),
            "warm".into(),
            "--".into(),
            "/bin/sh".into(),
            "-c".into(),
            script.into(),
            "sh".into(),
            marker.as_os_str().to_owned(),
        ]
    }

    #[test]
    fn busy_pre_gate_has_no_arguments_and_skips_the_command() {
        let scratch = Scratch::new();
        let gate = executable(
            &scratch.0.join("gate"),
            "#!/bin/sh\n[ \"$#\" -eq 0 ] && exit 75\nexit 99\n",
        );
        let marker = scratch.0.join("spawned");
        let code = run_command_with_gate(command_args(": > \"$1\"", &marker), gate.as_os_str())
            .unwrap();
        assert_eq!(code, 75);
        assert!(!marker.exists());
    }

    #[test]
    fn busy_post_gate_uses_minus_one_and_discards_the_measurement() {
        let scratch = Scratch::new();
        let gate = executable(
            &scratch.0.join("gate"),
            "#!/bin/sh\nif [ \"$#\" -eq 0 ]; then exit 0; fi\n[ \"$#\" -eq 1 ] && [ \"$1\" = \"-1\" ] && exit 75\nexit 99\n",
        );
        let marker = scratch.0.join("spawned");
        let code = run_command_with_gate(command_args(": > \"$1\"", &marker), gate.as_os_str())
            .unwrap();
        assert_eq!(code, 75);
        assert!(marker.is_file());
    }

    #[test]
    fn successful_gates_preserve_the_command_exit_code() {
        let scratch = Scratch::new();
        let gate = executable(
            &scratch.0.join("gate"),
            "#!/bin/sh\n[ \"$#\" -eq 0 ] && exit 0\n[ \"$#\" -eq 1 ] && [ \"$1\" = \"-1\" ] && exit 0\nexit 99\n",
        );
        let marker = scratch.0.join("spawned");
        let code = run_command_with_gate(command_args("exit 23", &marker), gate.as_os_str())
            .unwrap();
        assert_eq!(code, 23);
        assert!(!marker.exists());
    }

    fn start_grouped_shell(script: &str) -> RunningChild {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", script]);
        RunningChild::spawn(command).unwrap()
    }

    fn assert_group_gone(process_group: u32) {
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            if !signal_process_group(process_group, "-0").unwrap() {
                return;
            }
            assert!(Instant::now() < deadline, "process group {process_group} remains");
            std::thread::yield_now();
        }
    }

    #[test]
    fn successful_wrapper_cleans_its_remaining_process_group() {
        let mut running = start_grouped_shell("sleep 30 & exit 0");
        let process_group = running.process_group;
        assert_eq!(running.wait_direct().unwrap().code(), Some(0));
        assert!(running.cleanup_group().unwrap());
        assert_group_gone(process_group);
    }

    #[test]
    fn failed_command_cleans_its_remaining_process_group() {
        let mut running = start_grouped_shell("sleep 30 & exit 23");
        let process_group = running.process_group;
        assert_eq!(running.wait_direct().unwrap().code(), Some(23));
        assert!(running.cleanup_group().unwrap());
        assert_group_gone(process_group);
    }

    #[test]
    fn timeout_drop_kills_the_group_and_reaps_the_direct_child() {
        let mut running = start_grouped_shell("sleep 30 & wait");
        let process_group = running.process_group;
        running.child.as_mut().unwrap().kill().unwrap();
        drop(running);
        assert_group_gone(process_group);
    }
}
