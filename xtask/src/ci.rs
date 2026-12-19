use std::process::{Command, Output};
use std::time::Instant;

use super::{build_tools, determinism_runs, lint_banned, lint_floats, root};

pub fn run(full: bool) -> Result<(), String> {
    lint_floats()?;
    lint_banned()?;
    super::run(Command::new("cargo")
        .args(["test", "--profile", "iteration-test", "--workspace", "--all-features", "--no-run"])
        .current_dir(root()))?;
    build_tools()?;

    // Cargo builds share a directory lock. Finish those first, then keep execution
    // independent; tests use their harness threads instead of spawning workers too.
    let results = std::thread::scope(|scope| {
        let tests = scope.spawn(|| {
            command_stage("tests", Command::new("cargo")
                .args(["test", "--profile", "iteration-test", "--workspace", "--all-features", "--no-fail-fast"])
                .env("A2_WORKERS", "1")
                .current_dir(root()))
        });
        let determinism = scope.spawn(|| {
            let started = Instant::now();
            let result = determinism_runs(super::DETERMINISM_SEEDS.len());
            eprintln!("ci determinism: {:.2}s", started.elapsed().as_secs_f64());
            result
        });
        let battle = scope.spawn(|| if full { Ok(()) } else { battle_checks(false) });
        [tests.join().expect("CI tests worker panicked"),
            determinism.join().expect("CI determinism worker panicked"),
            battle.join().expect("CI battle worker panicked")]
    });
    let mut failures: Vec<_> = results.into_iter().filter_map(Result::err).collect();
    // The full tier includes a wall-time ratio check; other gates must have finished
    // before its measurements so their changing CPU load cannot skew the result.
    if full && let Err(error) = battle_checks(true) { failures.push(error); }
    if failures.is_empty() { Ok(()) } else { Err(failures.join("\n")) }
}

fn battle_checks(full: bool) -> Result<(), String> {
    let battlelab = super::release_dir()?.join("battlelab");
    let mut command = Command::new(&battlelab);
    command.arg("check").current_dir(root());
    if full { command.arg("--full"); }
    let checks = command_stage("battle checks", &mut command);
    let docs = command_stage("layout", Command::new(battlelab)
        .args(["check", "--docs"]).current_dir(root()));
    let failures: Vec<_> = [checks, docs].into_iter().filter_map(Result::err).collect();
    if failures.is_empty() { Ok(()) } else { Err(failures.join("\n")) }
}

/// Keep each subprocess's diagnostics together and report every failed gate even
/// when another gate finishes first or fails earlier.
fn command_stage(name: &str, command: &mut Command) -> Result<(), String> {
    let started = Instant::now();
    let output = command.output().map_err(|error| format!("{name}: {command:?}: {error}"))?;
    print_output(&output);
    eprintln!("ci {name}: {:.2}s", started.elapsed().as_secs_f64());
    if output.status.success() { Ok(()) } else { Err(format!("{name}: {command:?} failed with {}", output.status)) }
}

fn print_output(output: &Output) {
    use std::io::Write;
    std::io::stdout().lock().write_all(&output.stdout).expect("write CI output");
    std::io::stderr().lock().write_all(&output.stderr).expect("write CI errors");
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn subprocess_failures_keep_the_gate_name_and_exit_status() {
        let failure = command_stage("fixture", Command::new("sh").args(["-c", "exit 7"])).unwrap_err();
        assert!(failure.starts_with("fixture:"));
        assert!(failure.contains("exit status: 7"));
        assert!(command_stage("fixture", Command::new("sh").args(["-c", "exit 0"])).is_ok());
    }
}
