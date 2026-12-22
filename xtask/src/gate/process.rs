use super::host::{HostEvidence, HostObserver, SamplePosition};
use serde::Serialize;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

const MAX_LOG_BYTES: u64 = 16 * 1024 * 1024;
const POLL_INTERVAL: Duration = Duration::from_millis(100);
const TERMINATION_GRACE: Duration = Duration::from_secs(2);

#[derive(Clone)]
pub struct CancellationFlag(Arc<AtomicBool>);

impl CancellationFlag {
    pub fn register() -> Result<Self, String> {
        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        return Err("gate process cleanup supports macOS and Linux".into());
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        {
            let flag = Arc::new(AtomicBool::new(false));
            signal_hook::flag::register(signal_hook::consts::SIGINT, Arc::clone(&flag)).map_err(|error| error.to_string())?;
            signal_hook::flag::register(signal_hook::consts::SIGTERM, Arc::clone(&flag)).map_err(|error| error.to_string())?;
            Ok(Self(flag))
        }
    }

    fn cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum ProcessState {
    Succeeded { exit_code: i32 },
    Failed { exit_code: Option<i32> },
    TimedOut,
    OutputLimit,
    LogFailure { error: String },
    Cancelled,
    SpawnFailed { error: String },
}

#[derive(Clone, Debug, Serialize)]
pub struct ProcessRecord {
    pub command: Vec<String>,
    pub workload_pid: Option<u32>,
    pub state: ProcessState,
    pub elapsed_millis: u64,
    pub output_bytes: u64,
    pub output_limit_bytes: u64,
    pub log_path: String,
    pub host: HostEvidence,
}

pub struct CommandSpec<'a> {
    pub root: &'a Path,
    pub program: &'a OsStr,
    pub args: &'a [OsString],
    pub env: &'a [(&'a str, &'a str)],
    pub timeout: Duration,
    pub log_path: &'a Path,
    pub log_relative: &'a str,
    pub temp_dir: &'a Path,
    pub cancellation: &'a CancellationFlag,
    pub host_observation: bool,
}

pub fn run(spec: CommandSpec<'_>) -> Result<ProcessRecord, String> {
    let started = Instant::now();
    let log = OpenOptions::new().write(true).create_new(true).open(spec.log_path)
        .map_err(|error| format!("{}: {error}", spec.log_path.display()))?;
    let mut command = Command::new(spec.program);
    command.args(spec.args)
        .current_dir(spec.root)
        .env("TMPDIR", spec.temp_dir)
        .env("A2_WORKERS", "1")
        .env_remove("CARGO_TARGET_DIR")
        .env_remove("FULL")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (key, value) in spec.env {
        command.env(key, value);
    }
    let mut observer = HostObserver::new();
    if spec.host_observation {
        observer.sample(SamplePosition::Before, None);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            if spec.host_observation {
                observer.sample(SamplePosition::After, None);
            }
            return Ok(ProcessRecord {
                command: display_command(spec.program, spec.args)?,
                workload_pid: None,
                state: ProcessState::SpawnFailed { error: error.to_string() },
                elapsed_millis: elapsed_millis(started),
                output_bytes: 0,
                output_limit_bytes: MAX_LOG_BYTES,
                log_path: spec.log_relative.into(),
                host: observer.finish(),
            });
        }
    };
    let pid = child.id();
    if spec.host_observation {
        observer.sample(SamplePosition::During, Some(pid));
    }
    let captured_log = Arc::new(Mutex::new(log));
    let output_total = Arc::new(std::sync::atomic::AtomicU64::new(0));
    let output_bytes = Arc::new(std::sync::atomic::AtomicU64::new(0));
    let exceeded_limit = Arc::new(AtomicBool::new(false));
    let reader_error = Arc::new(Mutex::new(None::<String>));
    let stdout = match child.stdout.take() {
        Some(stdout) => stdout,
        None => { terminate_group(&mut child, pid)?; return Err("child stdout pipe was not created".into()); }
    };
    let stderr = match child.stderr.take() {
        Some(stderr) => stderr,
        None => { terminate_group(&mut child, pid)?; return Err("child stderr pipe was not created".into()); }
    };
    let stdout_reader = match output_reader(stdout, Arc::clone(&captured_log), Arc::clone(&output_total), Arc::clone(&output_bytes), Arc::clone(&exceeded_limit), Arc::clone(&reader_error)) {
        Ok(reader) => reader,
        Err(error) => { terminate_group(&mut child, pid)?; return Err(error); }
    };
    let stderr_reader = match output_reader(stderr, Arc::clone(&captured_log), Arc::clone(&output_total), Arc::clone(&output_bytes), Arc::clone(&exceeded_limit), Arc::clone(&reader_error)) {
        Ok(reader) => reader,
        Err(error) => {
            terminate_group(&mut child, pid)?;
            stdout_reader.join().map_err(|_| "stdout log collector panicked")?;
            return Err(error);
        }
    };
    let state = loop {
        if spec.cancellation.cancelled() {
            terminate_group(&mut child, pid)?;
            break ProcessState::Cancelled;
        }
        if elapsed_millis(started) >= duration_millis(spec.timeout) {
            terminate_group(&mut child, pid)?;
            break ProcessState::TimedOut;
        }
        if exceeded_limit.load(Ordering::Relaxed) {
            terminate_group(&mut child, pid)?;
            break ProcessState::OutputLimit;
        }
        if let Some(error) = reader_error.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone() {
            terminate_group(&mut child, pid)?;
            break ProcessState::LogFailure { error };
        }
        let status = match child.try_wait() {
            Ok(status) => status,
            Err(error) => { terminate_group(&mut child, pid)?; return Err(format!("cannot wait for child {pid}: {error}")); }
        };
        match status {
            Some(status) => {
                if group_exists(pid) {
                    stop_remaining_group(&mut child, pid)?;
                }
                break process_state(status);
            }
            None => {}
        }
        if spec.host_observation && observer.due() {
            observer.sample(SamplePosition::During, Some(pid));
        }
        thread::sleep(POLL_INTERVAL);
    };
    let _ = child.wait().map_err(|error| format!("cannot reap child {pid}: {error}"))?;
    stdout_reader.join().map_err(|_| "stdout log collector panicked")?;
    stderr_reader.join().map_err(|_| "stderr log collector panicked")?;
    if spec.host_observation {
        observer.sample(SamplePosition::After, Some(pid));
    }
    captured_log.lock().unwrap_or_else(std::sync::PoisonError::into_inner).sync_all().map_err(|error| format!("{}: {error}", spec.log_path.display()))?;
    Ok(ProcessRecord {
        command: display_command(spec.program, spec.args)?,
        workload_pid: Some(pid),
        state,
        elapsed_millis: elapsed_millis(started),
        output_bytes: output_bytes.load(Ordering::Relaxed),
        output_limit_bytes: MAX_LOG_BYTES,
        log_path: spec.log_relative.into(),
        host: observer.finish(),
    })
}

fn output_reader<R: Read + Send + 'static>(
    mut input: R,
    log: Arc<Mutex<File>>,
    total: Arc<std::sync::atomic::AtomicU64>,
    captured: Arc<std::sync::atomic::AtomicU64>,
    exceeded: Arc<AtomicBool>,
    error: Arc<Mutex<Option<String>>>,
) -> Result<thread::JoinHandle<()>, String> {
    thread::Builder::new().name("a2-gate-output".into()).spawn(move || {
        let mut buffer = [0u8; 32 * 1024];
        loop {
            let count = match input.read(&mut buffer) {
                Ok(0) => return,
                Ok(count) => count as u64,
                Err(read_error) => {
                    *error.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(read_error.to_string());
                    return;
                }
            };
            let offset = total.fetch_add(count, Ordering::Relaxed);
            let keep = count.min(MAX_LOG_BYTES.saturating_sub(offset));
            if keep < count {
                exceeded.store(true, Ordering::Relaxed);
            }
            if keep > 0 {
                let write_result = log.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
                    .write_all(&buffer[..keep as usize]);
                if let Err(write_error) = write_result {
                    *error.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(write_error.to_string());
                    return;
                }
                captured.fetch_add(keep, Ordering::Relaxed);
            }
        }
    }).map_err(|error| format!("cannot start bounded log collector: {error}"))
}

fn display_command(program: &OsStr, args: &[OsString]) -> Result<Vec<String>, String> {
    let mut result = vec![program.to_str().ok_or("non-UTF-8 program path cannot be recorded")?.to_owned()];
    for arg in args {
        result.push(arg.to_str().ok_or("non-UTF-8 command argument cannot be recorded")?.to_owned());
    }
    Ok(result)
}

fn process_state(status: ExitStatus) -> ProcessState {
    if status.success() {
        ProcessState::Succeeded { exit_code: status.code().unwrap_or(0) }
    } else {
        ProcessState::Failed { exit_code: status.code() }
    }
}

fn terminate_group(child: &mut Child, pid: u32) -> Result<(), String> {
    signal_group(pid, "-TERM");
    let deadline = Instant::now() + TERMINATION_GRACE;
    loop {
        let _ = child.try_wait().map_err(|error| format!("cannot wait for child {pid}: {error}"))?;
        if !group_exists(pid) {
            break;
        }
        if Instant::now() >= deadline {
            break;
        }
        thread::sleep(POLL_INTERVAL);
    }
    if group_exists(pid) {
        signal_group(pid, "-KILL");
    }
    if child.try_wait().map_err(|error| format!("cannot wait for child {pid}: {error}"))?.is_none() {
        child.kill().map_err(|error| format!("cannot kill child {pid}: {error}"))?;
    }
    child.wait().map_err(|error| format!("cannot reap killed child {pid}: {error}"))?;
    Ok(())
}

fn stop_remaining_group(child: &mut Child, pid: u32) -> Result<(), String> {
    signal_group(pid, "-TERM");
    let deadline = Instant::now() + TERMINATION_GRACE;
    while group_exists(pid) && Instant::now() < deadline {
        thread::sleep(POLL_INTERVAL);
    }
    if group_exists(pid) {
        signal_group(pid, "-KILL");
    }
    let _ = child.try_wait().map_err(|error| format!("cannot wait for child {pid}: {error}"))?;
    Ok(())
}

fn signal_group(pid: u32, signal: &str) {
    #[cfg(unix)]
    {
        // Without `--`, procps reads the group as another option, signals nothing and exits 0.
        let group = format!("-{pid}");
        let _ = Command::new("/bin/kill").args([signal, "--", &group]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
    #[cfg(not(unix))]
    {
        let _ = (pid, signal);
    }
}

fn group_exists(pid: u32) -> bool {
    #[cfg(unix)]
    {
        let group = format!("-{pid}");
        Command::new("/bin/kill").args(["-0", "--", &group]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
            .status().is_ok_and(|status| status.success())
    }
    #[cfg(not(unix))]
    {
        let _ = pid;
        false
    }
}

fn elapsed_millis(started: Instant) -> u64 {
    started.elapsed().as_millis().min(u128::from(u64::MAX)) as u64
}

fn duration_millis(duration: Duration) -> u64 {
    duration.as_millis().min(u128::from(u64::MAX)) as u64
}

pub fn executable_hash(path: &Path) -> Result<String, String> {
    super::source::file_digest(path)
}

pub fn parse_executable_path(root: &Path, output: &str) -> Result<PathBuf, String> {
    let mut executable = None;
    for line in output.lines() {
        let line = line.trim();
        if !line.starts_with("Executable ") {
            continue;
        }
        let Some((_, suffix)) = line.rsplit_once(" (") else { continue };
        let Some(value) = suffix.strip_suffix(')') else { continue };
        let path = Path::new(value);
        let path = if path.is_absolute() { path.to_path_buf() } else { root.join(path) };
        executable = Some(path);
    }
    let path = executable.ok_or("cargo test --no-run did not report the required test executable")?;
    let metadata = fs::symlink_metadata(&path).map_err(|error| format!("required test executable {} is missing: {error}", path.display()))?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(format!("required test executable is not a regular file: {}", path.display()));
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn filtered_run_sums_every_test_executable() {
        let output = "running 3 tests\ntest a::x ... ok\ntest a::y ... FAILED\ntest a::z ... ignored\n\ntest result: FAILED.\n\nrunning 1 test\ntest a::bin ... ok\n";
        assert_eq!(
            parse_filtered_run(output),
            TestCounts { started: 4, completed: 4, passed: 2, failed: 1, ignored: 1, unmatched: 0 }
        );
    }

    #[test]
    fn filtered_run_with_no_match_starts_nothing_and_a_crash_is_unmatched() {
        assert_eq!(parse_filtered_run("running 0 tests\n\ntest result: ok.\nrunning 0 tests\n"), TestCounts::default());
        let crashed = parse_filtered_run("running 2 tests\ntest a::x ... ok\n");
        assert_eq!((crashed.started, crashed.completed, crashed.unmatched), (2, 1, 1));
    }

    static TEST_ROOT_SEQUENCE: AtomicU64 = AtomicU64::new(0);

    fn test_root() -> PathBuf {
        let root = super::super::source::workspace_root().unwrap();
        let scratch = root.join(".work/tmp");
        fs::create_dir_all(&scratch).unwrap();
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let sequence = TEST_ROOT_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        scratch.join(format!("gate-process-{}-{timestamp}-{sequence}", std::process::id()))
    }

    #[cfg(unix)]
    #[test]
    fn timeout_terminates_and_reaps_the_process_group() {
        let root = test_root();
        fs::create_dir(&root).unwrap();
        let log = root.join("run.log");
        let args = vec![OsString::from("-c"), OsString::from("sleep 30 & wait")];
        let cancellation = CancellationFlag(Arc::new(AtomicBool::new(false)));
        let result = run(CommandSpec {
            root: &root,
            program: OsStr::new("sh"),
            args: &args,
            env: &[],
            timeout: Duration::from_millis(150),
            log_path: &log,
            log_relative: "run.log",
            temp_dir: &root,
            cancellation: &cancellation,
            host_observation: false,
        }).unwrap();
        assert!(matches!(result.state, ProcessState::TimedOut));
        assert!(!group_exists(result.workload_pid.unwrap()));
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn cancellation_terminates_and_reaps_the_process_group() {
        let root = test_root();
        fs::create_dir(&root).unwrap();
        let log = root.join("run.log");
        let args = vec![OsString::from("-c"), OsString::from("sleep 30 & wait")];
        let cancellation = CancellationFlag(Arc::new(AtomicBool::new(true)));
        let result = run(CommandSpec {
            root: &root,
            program: OsStr::new("sh"),
            args: &args,
            env: &[],
            timeout: Duration::from_secs(30),
            log_path: &log,
            log_relative: "run.log",
            temp_dir: &root,
            cancellation: &cancellation,
            host_observation: false,
        }).unwrap();
        assert!(matches!(result.state, ProcessState::Cancelled));
        assert!(!group_exists(result.workload_pid.unwrap()));
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn normal_parent_exit_stops_remaining_processes_in_its_group() {
        let root = test_root();
        fs::create_dir(&root).unwrap();
        let log = root.join("run.log");
        let args = vec![OsString::from("-c"), OsString::from("sleep 30 & exit 0")];
        let cancellation = CancellationFlag(Arc::new(AtomicBool::new(false)));
        let result = run(CommandSpec {
            root: &root,
            program: OsStr::new("sh"),
            args: &args,
            env: &[],
            timeout: Duration::from_secs(5),
            log_path: &log,
            log_relative: "run.log",
            temp_dir: &root,
            cancellation: &cancellation,
            host_observation: false,
        }).unwrap();
        assert!(matches!(result.state, ProcessState::Succeeded { .. }));
        assert!(!group_exists(result.workload_pid.unwrap()));
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn host_observer_samples_a_live_fixed_duration_process_tree() {
        let root = test_root();
        fs::create_dir(&root).unwrap();
        let log = root.join("run.log");
        let args = vec![OsString::from("-c"), OsString::from("sleep 1.2")];
        let cancellation = CancellationFlag(Arc::new(AtomicBool::new(false)));
        let result = run(CommandSpec {
            root: &root,
            program: OsStr::new("sh"),
            args: &args,
            env: &[],
            timeout: Duration::from_secs(5),
            log_path: &log,
            log_relative: "run.log",
            temp_dir: &root,
            cancellation: &cancellation,
            host_observation: true,
        }).unwrap();

        assert!(matches!(result.state, ProcessState::Succeeded { .. }));
        assert!(result.host.frames.iter().any(|frame| {
            matches!(frame.position, SamplePosition::During)
                && frame.workload_tree_sampled_rss_bytes.is_some()
                && frame.workload_rss_scope.starts_with("sum of sampled descendant RSS")
        }));
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn retained_log_has_a_hard_byte_limit_and_stops_the_command() {
        let root = test_root();
        fs::create_dir(&root).unwrap();
        let log = root.join("run.log");
        let args = vec![OsString::from("-c"), OsString::from("yes gate-output")];
        let cancellation = CancellationFlag(Arc::new(AtomicBool::new(false)));
        let result = run(CommandSpec {
            root: &root,
            program: OsStr::new("sh"),
            args: &args,
            env: &[],
            timeout: Duration::from_secs(10),
            log_path: &log,
            log_relative: "run.log",
            temp_dir: &root,
            cancellation: &cancellation,
            host_observation: false,
        }).unwrap();
        assert!(matches!(result.state, ProcessState::OutputLimit));
        assert_eq!(result.output_bytes, MAX_LOG_BYTES);
        assert_eq!(fs::metadata(&log).unwrap().len(), MAX_LOG_BYTES);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn libtest_selector_listing_requires_the_exact_name_and_marks_ignored() {
        let listing = "agent::tests::works: test\nagent::tests::later: test [ignored, reason]\n\n2 tests, 0 benchmarks\n";
        assert_eq!(listed_test(listing, "agent::tests::works"), Some(ListedTest::Runnable));
        assert_eq!(listed_test(listing, "agent::tests::later"), Some(ListedTest::Ignored));
        assert_eq!(listed_test(listing, "agent::tests::missing"), None);
        assert_eq!(listed_test("prefix_agent::tests::works: test\n", "agent::tests::works"), None);
    }

    #[test]
    fn libtest_run_summary_requires_one_started_and_completed_expected_test() {
        let output = "running 1 test\ntest agent::tests::works ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s\n";
        assert_eq!(parse_test_run(output, "agent::tests::works"), TestCounts { started: 1, completed: 1, passed: 1, failed: 0, ignored: 0, unmatched: 0 });
        assert_eq!(parse_test_run("running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 0.00s\n", "agent::tests::works").started, 0);
        assert_eq!(parse_test_run("running 1 test\ntest other::case ... ok\n", "agent::tests::works").unmatched, 1);
        assert_eq!(parse_test_run("running 1 test\ntest agent::tests::works ... ignored\n", "agent::tests::works").ignored, 1);
    }

    #[test]
    fn python_unittest_summary_counts_results_and_rejects_missing_work() {
        let output = "test_one (test_acceptance.AcceptanceTests.test_one) ... ok\ntest_two (test_acceptance.AcceptanceTests.test_two) ... FAIL\ntest_three (test_acceptance.AcceptanceTests.test_three) ... skipped 'not available'\nRan 3 tests in 0.01s\nFAILED (failures=1, skipped=1)\n";
        assert_eq!(parse_python_test_run(output), TestCounts { started: 3, completed: 3, passed: 1, failed: 1, ignored: 1, unmatched: 0 });
        assert_eq!(parse_python_test_run("Ran 0 tests in 0.00s\nOK\n").started, 0);
        assert_eq!(parse_python_test_run("test_one (test_acceptance.AcceptanceTests.test_one) ... ok\n").unmatched, 1);
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ListedTest {
    Runnable,
    Ignored,
}

pub fn listed_test(listing: &str, selector: &str) -> Option<ListedTest> {
    listing.lines().find_map(|line| {
        let line = line.trim();
        if let Some(name) = line.strip_suffix(": test") {
            (name == selector).then_some(ListedTest::Runnable)
        } else if let Some(name) = line.split_once(": test [") {
            (name.0 == selector).then_some(ListedTest::Ignored)
        } else {
            None
        }
    })
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
pub struct TestCounts {
    pub started: usize,
    pub completed: usize,
    pub passed: usize,
    pub failed: usize,
    pub ignored: usize,
    pub unmatched: usize,
}

pub fn parse_test_run(output: &str, selector: &str) -> TestCounts {
    let mut counts = TestCounts::default();
    for line in output.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("running ") {
            if let Some(count) = rest.split_whitespace().next().and_then(|value| value.parse::<usize>().ok()) {
                counts.started = count;
            }
        }
        if let Some(test) = line.strip_prefix("test ") {
            let Some((name, result)) = test.rsplit_once(" ... ") else { continue };
            counts.completed += 1;
            if name != selector {
                counts.unmatched += 1;
                continue;
            }
            match result {
                "ok" => counts.passed += 1,
                "FAILED" => counts.failed += 1,
                "ignored" => counts.ignored += 1,
                _ => counts.unmatched += 1,
            }
        }
    }
    counts
}

pub fn parse_filtered_run(output: &str) -> TestCounts {
    let mut counts = TestCounts::default();
    for line in output.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("running ") {
            if let Some(count) = rest.split_whitespace().next().and_then(|value| value.parse::<usize>().ok()) {
                counts.started += count;
            }
        }
        let Some(test) = line.strip_prefix("test ") else { continue };
        let Some((_, result)) = test.rsplit_once(" ... ") else { continue };
        counts.completed += 1;
        match result {
            "ok" => counts.passed += 1,
            "FAILED" => counts.failed += 1,
            "ignored" => counts.ignored += 1,
            _ => counts.unmatched += 1,
        }
    }
    counts.unmatched += counts.started.abs_diff(counts.completed);
    counts
}

pub fn parse_python_test_run(output: &str) -> TestCounts {
    let mut counts = TestCounts::default();
    let mut reported = None;
    for line in output.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("Ran ") {
            reported = rest.split_whitespace().next().and_then(|value| value.parse::<usize>().ok());
            continue;
        }
        let Some((name, result)) = line.rsplit_once(" ... ") else { continue };
        if !name.starts_with("test") {
            continue;
        }
        counts.completed += 1;
        match result {
            "ok" => counts.passed += 1,
            "FAIL" | "ERROR" | "unexpected success" => counts.failed += 1,
            "expected failure" | "ignored" => counts.ignored += 1,
            skipped if skipped.starts_with("skipped ") => counts.ignored += 1,
            _ => counts.unmatched += 1,
        }
    }
    if let Some(started) = reported {
        counts.started = started;
        counts.unmatched += started.abs_diff(counts.completed);
    } else {
        counts.unmatched += counts.completed.max(1);
    }
    counts
}
