//! `a2-verification`: development-only adapter between the Lean oracle and the real
//! engine. Nothing here is linked into the simulation.

mod ops;
mod profiles;
mod serve;
mod recipe;
mod shrink;
mod paths;
mod child_group;
mod registers;
mod checks;
mod status;
mod trace;
#[cfg(test)]
mod trace_tests;
mod wire2;
mod compare;
mod conform;
mod driver;
mod evidence;
mod dossier;
mod drill_scope;
mod policy;
mod reproduce;
mod fixtures;
mod mutation;
mod matrix;
mod matrix_server;
mod matrix_server_cli;
mod extraction_audit;
mod extraction_cli;
mod workflow;
mod workflow_cli;
mod oracle;
mod wire;

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: a2-verification <command> [options]
  workflow <full|drills|release|reproduce|help>
                                           run qualification workflows with explicit nominations
  dossier --file NOMINATION --report NEWDIR
                                           archive pinned subject inputs and run required evidence recipes
  policy --file MANIFEST --cases NOMINATION
                                           evaluate retained evidence against independently nominated inputs
  reproduce --file MANIFEST --cases NOMINATION --report NEWDIR
                                           rerun retained commands and diagnose exact result differences
  digest --file PATH                       compute file or directory identity for nomination
  identity                                print this executable's exact digest and engine descriptor
  matrix-a42 --file REQUEST --root REPO  run the actual A42 server pair and print its report binding
  matrix-boundary --file REQUEST --root REPO
                                           run an executable /2 boundary pair against the selected adapter and oracle
  matrix-release-init --file REQUEST --root REPO
                                           inspect a retained release-init refusal/control pair with both actual peers
  build-parity --file RECIPE --root NEWDIR --report REPORT
                                           compare actual worldlab and adapter-linked build on fixed seeds
  drill-report --file SUBJECT --cases RECORDS --report REPORT
                                           seal imported typed server records as developmental, not-run evidence
  call [--file PATH]                       answer JSON Lines requests with the production helpers
  call-stream                             answer bounded wire v2 requests and flush each reply
  compare --oracle PATH --cases PATH [--report PATH]
                                           compare production and oracle; exit 1 on any mismatch
  fixtures --oracle PATH [--root DIR]      check the literal wire fixtures against both sides
  mutation-check --oracle PATH [--root DIR] [--mutation ID|all] [--cases REGISTERED-CASES]
                                           apply a mutation to a temporary engine copy and require detection
  smoke --oracle PATH [--root DIR]         fixtures, comparison, mutation, and the evidence record
  recipe --recipe PATH --oracle PATH [--workers N] [--max-cases N] [--timeout-ms N] [--report PATH]
                                           expand a corpus recipe and run every shard; exit 0 only when all finish and pass
  contracts|coverage|matrix|mutations check [--root DIR]
                                           check the registers; exit 0 only when every requirement passes
  contracts subjects [--root DIR] [--report FILE]
                                           export current formal review inputs; no approval or proof execution
  info --oracle PATH [--report PATH] [--mutation CASE] [--mode small-state]
                                           paired-world information-boundary cases against the policy;
                                           `info-coverage` checks the surface register against the sources;
                                           `info-table [check]` generates or checks the Lean policy table
  info-content [--root DIR] [--report PATH]
                                           audit selected content-read paths; unmapped paths remain inconclusive
  choice-privacy [--root DIR] [--report PATH]
                                           compare native legal-choice lists and authorized controls
  session-restore --release PATH [--report PATH]
                                           run same-implementation checkpoint suffix checks, not Lean conformance
  observation-traces [--root DIR] [--report PATH]
                                           run bounded native disclosure traces, not Lean conformance
  extraction-audit [--root DIR] [--release REFERENCE] [--report NEWFILE]
                                           inspect live field classifications; missing reader evidence stays inconclusive
  conform --oracle PATH --cases PATH [--mode transition|trace|diagnostic-resync] [--workers N]
          [--max-cases N] [--max-steps N] [--timeout-ms N] [--report PATH]
                                           run state-bearing cases; exit 0 only when every case passes
  release-corpus --oracle PATH [--cases RECIPES] [--root DIR]
                                           derive the release corpus from the built release and check every
                                           recipe on production and on the independent reader";

const PROFILE: &str = "reference-v1";
const DEFAULT_MUTATION: &str = "floor-to-truncation";
const HARNESS_MUTATION: &str = "harness-mutation";

struct Args {
    command: String,
    sub: String,
    recipe: Option<PathBuf>,
    file: Option<PathBuf>,
    oracle: Option<PathBuf>,
    cases: Option<PathBuf>,
    report: Option<PathBuf>,
    root: Option<PathBuf>,
    mutation: Option<String>,
    mode: Option<String>,
    workers: Option<usize>,
    max_cases: Option<usize>,
    max_steps: Option<usize>,
    timeout_ms: Option<u64>,
    engine: Option<PathBuf>,
    release: Option<PathBuf>,
}

fn parse_args() -> Result<Args, lexopt::Error> {
    use lexopt::prelude::*;
    let mut p = lexopt::Parser::from_env();
    let mut a = Args {
        command: String::new(),
        sub: String::new(),
        recipe: None,
        file: None,
        oracle: None,
        cases: None,
        report: None,
        root: None,
        mutation: None,
        mode: None,
        workers: None,
        max_cases: None,
        max_steps: None,
        timeout_ms: None,
        engine: None,
        release: None,
    };
    while let Some(arg) = p.next()? {
        match arg {
            Long("file") => a.file = Some(p.value()?.into()),
            Long("oracle") => a.oracle = Some(p.value()?.into()),
            Long("cases") => a.cases = Some(p.value()?.into()),
            Long("report") => a.report = Some(p.value()?.into()),
            Long("root") => a.root = Some(p.value()?.into()),
            Long("mutation") => a.mutation = Some(p.value()?.string()?),
            Long("recipe") => a.recipe = Some(p.value()?.into()),
            Long("mode") => a.mode = Some(p.value()?.string()?),
            Long("workers") => a.workers = Some(p.value()?.parse()?),
            Long("max-cases") => a.max_cases = Some(p.value()?.parse()?),
            Long("max-steps") => a.max_steps = Some(p.value()?.parse()?),
            Long("timeout-ms") => a.timeout_ms = Some(p.value()?.parse()?),
            Long("engine") => a.engine = Some(p.value()?.into()),
            Long("release") => a.release = Some(p.value()?.into()),
            Value(v) if a.command.is_empty() => a.command = v.string()?,
            Value(v) if a.sub.is_empty() => a.sub = v.string()?,
            _ => return Err(arg.unexpected()),
        }
    }
    Ok(a)
}

/// The repository root this adapter was built in (two levels above its manifest).
fn default_root() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    root.canonicalize().unwrap_or(root)
}

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("a2-verification: {msg}");
    ExitCode::from(2)
}

pub(crate) fn with_reaping<T>(run: impl FnOnce(&child_group::ReapingGuard<'_>) -> Result<T,String>) -> Result<T,String> {
    let mut owner = child_group::InvocationOwner::new(std::time::Duration::from_secs(2));
    #[cfg(test)]
    let result = { let guard = child_group::ReapingGuard::test_guard(&owner); run(&guard) };
    #[cfg(not(test))]
    let result = match owner.configure_reaping(std::time::Duration::from_secs(2)) {
        Ok(guard) => run(&guard),
        Err(error) => Err(error.diagnostic().to_owned()),
    };
    match (result,owner.shutdown()) {
        (result,Ok(())) => result,
        (Ok(_),Err(cleanup)) => Err(cleanup),
        (Err(primary),Err(cleanup)) => Err(format!("{primary}; invocation cleanup: {cleanup}")),
    }
}

fn main() -> ExitCode {
    match std::env::args_os().nth(1).as_deref().and_then(|arg| arg.to_str()) {
        Some(child_group::ANCHOR_MODE) => {
            if std::env::args_os().nth(2).is_some() { return fail("anchor mode accepts no additional arguments"); }
            return match child_group::run_anchor() { Ok(()) => ExitCode::SUCCESS, Err(error) => fail(error) };
        },
        Some(child_group::POLICY_PROBE_MODE) => {
            if std::env::args_os().nth(2).is_some() { return fail("policy probe mode accepts no additional arguments"); }
            child_group::run_policy_probe();
            return ExitCode::SUCCESS;
        },
        _ => {},
    }
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("workflow")) {
        ops::install_quiet_panic_hook();
        return match with_reaping(|guard| Ok(workflow_cli::run(guard))) { Ok(code) => code, Err(error) => fail(error) };
    }
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("a2-verification: {e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    ops::install_quiet_panic_hook();
    let root = args.root.clone().unwrap_or_else(default_root);
    let oracle = args
        .oracle
        .clone()
        .unwrap_or_else(|| root.join("verification/lean/.lake/build/bin/oracle"));
    match args.command.as_str() {
        "matrix-release-init" => {
            let Some(request) = args.file.as_deref() else { return fail("matrix-release-init needs --file REQUEST") };
            let Some(root) = args.root.as_deref() else { return fail("matrix-release-init needs --root REPO") };
            match with_reaping(|guard| matrix::boundary::run_release_init(root,request,guard)) {
                Ok(binding) => {
                    println!("{}",serde_json::json!({"actual":{"path":binding.path,"blake3":binding.blake3},
                        "qualification":"developmental-unqualified"}));
                    ExitCode::SUCCESS
                }
                Err(error) => fail(error),
            }
        }
        "matrix-boundary" => {
            let Some(request) = args.file.as_deref() else { return fail("matrix-boundary needs --file REQUEST") };
            let Some(root) = args.root.as_deref() else { return fail("matrix-boundary needs --root REPO") };
            match with_reaping(|guard| matrix::boundary::run(root, request,guard)) {
                Ok(binding) => {
                    println!("{}", serde_json::json!({"actual":{"path":binding.path,"blake3":binding.blake3},
                        "qualification":"developmental-unqualified"}));
                    ExitCode::SUCCESS
                }
                Err(error) => fail(error),
            }
        }
        "matrix-a42" => {
            let Some(request) = args.file.as_deref() else { return fail("matrix-a42 needs --file REQUEST") };
            let Some(root) = args.root.as_deref() else { return fail("matrix-a42 needs --root REPO") };
            match with_reaping(|guard| matrix_server_cli::run(root, request,guard).map_err(|error| error.to_string())) {
                Ok(binding) => {
                    println!("{}", serde_json::json!({
                        "actual": {
                            "path": binding.path,
                            "blake3": binding.blake3,
                        }
                    }));
                    ExitCode::SUCCESS
                }
                Err(error) => fail(error),
            }
        }
        "drill-report" => {
            let run = || -> Result<(), String> {
                let subject: dossier::DrillSealRequest = dossier::load(args.file.as_deref().ok_or("drill-report needs --file SUBJECT")?)?;
                let report = dossier::seal_drills(&subject, args.cases.as_deref().ok_or("drill-report needs --cases RECORDS")?, false)?;
                dossier::write(args.report.as_deref().ok_or("drill-report needs --report REPORT")?, &report)
            };
            match run() { Ok(()) => { println!("server drill import: not-run (developmental records retained)"); ExitCode::SUCCESS }, Err(e) => fail(e) }
        }
        "build-parity" => {
            let run = || -> Result<u8, String> {
                let mut recipe: dossier::ParityRequest = dossier::load(args.file.as_deref().ok_or("build-parity needs --file RECIPE")?)?;
                if let Some(path) = &args.engine { recipe.executable.path = path.clone(); }
                if let Some(path) = &args.release { recipe.release.path = path.clone(); }
                let destination = args.root.as_deref().ok_or("build-parity needs --root NEWDIR")?;
                let report = with_reaping(|guard| dossier::run_parity(&recipe, destination,guard))?;
                dossier::write(args.report.as_deref().ok_or("build-parity needs --report REPORT")?, &report)?;
                let status: status::Status = serde_json::from_value(report["status"].clone()).map_err(|e| e.to_string())?;
                println!("nominated build parity: {}", status.id());
                Ok(status::exit_code(status))
            };
            match run() { Ok(code) => ExitCode::from(code), Err(e) => fail(e) }
        }
        "digest" => {
            let Some(path) = args.file.as_deref() else { return fail("digest needs --file") };
            let result = match args.sub.as_str() {
                "" => dossier::digest(path),
                "source-snapshot" => dossier::source_snapshot_digest(path),
                _ => Err("unknown digest retention kind".into()),
            };
            match result { Ok(d) => { println!("{d}"); ExitCode::SUCCESS }, Err(e) => fail(e) }
        }
        "identity" => {
            let executable = match evidence::executing_executable_path() {
                Ok(path) => path,
                Err(error) => return fail(format!("cannot locate executable: {error}")),
            };
            let report = match evidence::digest_file(&executable) {
                Ok(digest) => serde_json::json!({
                    "schema": "a2-verification-identity/1",
                    "executable_blake3": digest,
                    "engine": a2_release::EngineDescriptor::current(),
                }),
                Err(error) => return fail(error),
            };
            match serde_json::to_string(&report) {
                Ok(json) => { println!("{json}"); ExitCode::SUCCESS },
                Err(error) => fail(error),
            }
        }
        "dossier" | "policy" | "reproduce" => {
            let Some(file) = args.file.as_deref() else { return fail("dossier commands need --file") };
            let run = || -> Result<policy::Decision, String> {
                if args.command == "dossier" {
                    let request: dossier::Request = dossier::load(file)?;
                    let destination = args.report.as_deref().ok_or("dossier needs --report NEWDIR")?;
                    let manifest = with_reaping(|guard| dossier::create(&request, destination,guard))?;
                    dossier::verify(&manifest, destination, &request)
                } else {
                    let nomination = args.cases.as_deref().ok_or("policy/reproduce needs --cases NOMINATION")?;
                    let request: dossier::Request = dossier::load(nomination)?;
                    if args.command == "reproduce" {
                        let destination = args.report.as_deref().ok_or("reproduce needs --report NEWDIR")?;
                        with_reaping(|guard| reproduce::reproduce(file, &request, destination,guard))
                    } else {
                        let manifest: dossier::Manifest = dossier::load(file)?;
                        dossier::verify(&manifest, file.parent().ok_or("manifest has no parent")?, &request)
                    }
                }
            };
            match run() {
                Ok(decision) => {
                    println!("dossier policy: {}", decision.status.id());
                    for reason in decision.reasons { eprintln!("DOSSIER {reason}"); }
                    ExitCode::from(status::exit_code(decision.status))
                },
                Err(e) => fail(e),
            }
        }
        "call" => call(args.file.as_deref()),
        "call-stream" => call_stream(),
        "compare" => {
            let Some(cases) = &args.cases else { return fail("compare needs --cases") };
            run_compare(&oracle, cases, args.report.as_deref())
        }
        "fixtures" => match fixtures::check(&root.join("verification/protocol"), &oracle) {
            Ok(ev) => {
                println!(
                    "fixtures: {} valid sets and {} invalid records agree on both sides",
                    ev.valid_sets.len(),
                    ev.invalid_records.len()
                );
                ExitCode::SUCCESS
            }
            Err(failures) => {
                for f in &failures {
                    eprintln!("FIXTURE {f}");
                }
                ExitCode::from(1)
            }
        },
        "mutation-check" => {
            let id = args.mutation.as_deref().unwrap_or(DEFAULT_MUTATION);
            let ids: Vec<String> = if id == "all" {
                let mut v: Vec<String> = std::fs::read_dir(root.join("verification/corpus/mutations"))
                    .into_iter()
                    .flatten()
                    .filter_map(Result::ok)
                    .filter(|e| e.path().join("mutation.patch").is_file())
                    .filter_map(|e| e.file_name().into_string().ok())
                    .collect();
                v.sort();
                v
            } else {
                vec![id.to_string()]
            };
            if ids.is_empty() { return fail("mutation selection contains no executable cases"); }
            let mut all_detected = true;
            let mut certificates = Vec::<evidence::MutationCertificate>::new();
            for id in &ids {
                match run_mutation(&root, id, &oracle, args.cases.as_deref()) {
                    Ok(m) => {
                        report_mutation(&m);
                        all_detected &= m.detected;
                        if args.report.is_some() {
                            let certificate = || -> Result<evidence::MutationCertificate, String> {
                                let record: evidence::DetectionRecord = dossier::load(&paths::evidence_root(&root)?.join("mutations").join(format!("{id}.json")))?;
                                if record.schema != evidence::MUTATION_DETECTION_SCHEMA || record.id != m.id || record.class != m.class
                                    || record.detector != m.detector || record.detected != m.detected || record.patch_blake3 != m.patch_blake3
                                    || record.expect_blake3 != m.expect_blake3 || record.expected_failing_cases != m.expected_failing_cases || record.failing_cases != m.failing_cases {
                                    return Err(format!("fresh mutation certificate differs from completed execution: {id}"));
                                }
                                let artifacts = m.artifact_descriptor()?;
                                Ok(evidence::MutationCertificate { detection: record, artifacts })
                            };
                            match certificate() { Ok(record) => certificates.push(record), Err(e) => return fail(e) }
                        }
                    }
                    Err(e) => return fail(e),
                }
            }
            if let Some(path) = &args.report {
                let envelope = evidence::MutationCertificateEnvelope {
                    schema: evidence::MUTATION_CERTIFICATES_SCHEMA.to_string(),
                    records: certificates,
                };
                if let Err(e) = dossier::write(path, &envelope) { return fail(e); }
            }
            if all_detected { ExitCode::SUCCESS } else { ExitCode::from(1) }
        }
        "smoke" => smoke(&root, &oracle),
        "contracts" if args.sub == "subjects" => {
            let report = match checks::review_subjects(&root) {
                Ok(report) => report,
                Err(error) => return fail(error),
            };
            let json = match serde_json::to_string(&report) {
                Ok(json) => json,
                Err(error) => return fail(error),
            };
            if let Some(path) = &args.report {
                if let Err(error) = dossier::write(path, &report) { return fail(error); }
            }
            println!("{json}");
            ExitCode::SUCCESS
        }
        "contracts" | "coverage" | "matrix" | "mutations" => {
            if args.sub != "check" {
                return fail(format!("usage: {} check", args.command));
            }
            let reqs = match args.command.as_str() {
                "contracts" => checks::contracts(&root),
                "coverage" => checks::coverage(&root),
                "matrix" => checks::matrix(&root),
                _ => paths::evidence_root(&root).and_then(|e| checks::mutations(&root, &e)),
            };
            match reqs {
                Ok(r) => {
                    if let Some(path) = &args.report {
                        let cases: Vec<_> = r.iter().map(|r| serde_json::json!({"id": r.name, "status": r.status,
                            "steps_requested": 1, "steps_agreed": if r.status == status::Status::Pass { 1 } else { 0 }, "details": r.details})).collect();
                        let report = serde_json::json!({"schema": "a2-verification-requirements/1", "status": status::aggregate(r.iter().map(|r| r.status)), "cases": cases});
                        if let Err(e) = dossier::write(path, &report) { return fail(e); }
                    }
                    ExitCode::from(checks::report(&format!("{} check", args.command), &r))
                },
                Err(e) => fail(e),
            }
        }
        "recipe" => {
            let Some(path) = args.recipe.clone() else { return fail("recipe needs --recipe") };
            let run = || -> Result<u8, String> {
                let r = recipe::load(&path)?;
                let o = oracle.clone();
                let timeout = std::time::Duration::from_millis(args.timeout_ms.unwrap_or(30_000));
                let make = move || -> Result<Box<dyn trace::Model + Send>, trace::ModelError> {
                    Ok(Box::new(oracle::Session::open(&o, timeout)?))
                };
                let budget = trace::Budget {
                    max_cases: args.max_cases.unwrap_or(usize::MAX),
                    max_steps_per_case: usize::MAX,
                };
                let rep = recipe::run_recipe(&r, trace::Mode::Trace, budget, args.workers.unwrap_or(1), ops::DOMAINS, &make)?;
                for s in &rep.shards {
                    println!(
                        "{:<14} shard {} (declared {}, generated {}, run {}, {}){}",
                        s.status.id(), s.name, s.declared, s.generated, s.run,
                        if s.complete { "complete" } else { "incomplete" },
                        s.note.as_deref().map(|n| format!(" {n}")).unwrap_or_default()
                    );
                    for f in &s.failing {
                        println!("    failing {f}");
                    }
                }
                println!("recipe {}: {} ({})", rep.recipe, rep.status.id(), if rep.complete { "complete" } else { "incomplete" });
                if let Some(p) = &args.report {
                    let mut t = serde_json::to_string_pretty(&rep).map_err(|e| e.to_string())?;
                    t.push('\n');
                    std::fs::write(p, t).map_err(|e| format!("{}: {e}", p.display()))?;
                }
                Ok(status::exit_code(rep.status))
            };
            match run() {
                Ok(c) => ExitCode::from(c),
                Err(e) => fail(e),
            }
        }
        "info-coverage" => ops::info::run_coverage(&root),
        "choice-privacy" => ops::choice_privacy::run_choice_privacy(&root, args.report.as_deref()),
        "extraction-audit" => {
            let options = extraction_cli::RunOptions {
                release_reference: args.release.as_deref(),
                report_path: args.report.as_deref(),
            };
            match extraction_cli::run(&root, options) {
                Ok(report) => {
                    println!("release extraction: {}", report.status.id());
                    ExitCode::from(status::exit_code(report.status))
                },
                Err(error) => fail(error),
            }
        }
        "observation-traces" => {
            let run = || -> Result<u8, String> {
                let report = ops::observation_traces::check_observation_traces(&root)?;
                if let Some(path) = &args.report { dossier::write(path, &report)?; }
                let outcome: status::Status = serde_json::from_value(report["status"].clone()).map_err(|e| e.to_string())?;
                println!("observation traces: {} (same-implementation checker only)", outcome.id());
                Ok(status::exit_code(outcome))
            };
            match run() { Ok(code) => ExitCode::from(code), Err(error) => fail(error) }
        }
        "session-restore" => {
            let Some(release) = args.release.as_deref() else { return fail("session-restore needs --release") };
            match ops::session_restore::run_accepted_release_corpus(release) {
                Ok(report) => {
                    if let Some(path) = &args.report {
                        if let Err(error) = dossier::write(path, &report) { return fail(error) }
                    }
                    println!("session restore: {} same-implementation checker cases passed; Lean comparison not performed", report.cases.len());
                    ExitCode::SUCCESS
                },
                Err(error) => fail(error),
            }
        }
        "info-content" => {
            let run = || -> Result<u8, String> {
                let report = ops::info_content::check(&root)?;
                if let Some(path) = &args.report { dossier::write(path, &report)?; }
                let outcome: status::Status = serde_json::from_value(report["status"].clone()).map_err(|e| e.to_string())?;
                println!("content-read inventory: {}", outcome.id());
                Ok(status::exit_code(outcome))
            };
            match run() { Ok(code) => ExitCode::from(code), Err(e) => fail(e) }
        }
        "info-table" => ops::info_table::run(&root, args.sub == "check"),
        "info" => ops::info::run_info(&ops::info::Options {
            root: root.clone(),
            oracle: oracle.clone(),
            report: args.report.clone(),
            only: args.mutation.clone(),
            small_state: args.mode.as_deref() == Some("small-state"),
        }),
        "conform" => {
            let Some(cases) = args.cases.clone() else { return fail("conform needs --cases") };
            let mode = match args.mode.as_deref().map(conform::mode_of) {
                None => trace::Mode::Trace,
                Some(Some(m)) => m,
                Some(None) => return fail("unknown mode"),
            };
            let options = conform::Options {
                oracle,
                cases,
                mode,
                workers: args.workers.unwrap_or(1),
                budget: trace::Budget {
                    max_cases: args.max_cases.unwrap_or(usize::MAX),
                    max_steps_per_case: args.max_steps.unwrap_or(usize::MAX),
                },
                timeout: std::time::Duration::from_millis(args.timeout_ms.unwrap_or(30_000)),
                report: args.report.clone(),
            };
            match conform::run(&options) {
                Ok(code) => ExitCode::from(code),
                Err(e) => fail(e),
            }
        }
        "release-corpus" => release_corpus(&root, &oracle, args.cases.as_deref()),
        "" | "help" => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        other => fail(format!("unknown command {other}\n{USAGE}")),
    }
}

fn call_stream() -> ExitCode {
    let stdin = std::io::stdin();
    let mut input = stdin.lock();
    let stdout = std::io::stdout();
    let mut output = stdout.lock();
    match stream_requests(&mut input, &mut output) {
        Ok(false) => ExitCode::SUCCESS,
        Ok(true) => ExitCode::from(2),
        Err(error) => fail(error),
    }
}

fn stream_requests(input: &mut impl std::io::BufRead, output: &mut impl std::io::Write) -> Result<bool, String> {
    use std::io::BufRead;
    let mut line_number = 0;
    let mut any_error = false;
    loop {
        let mut bytes = Vec::new();
        match input.by_ref().take((wire::V2_LIMITS.max_bytes + 2) as u64).read_until(b'\n', &mut bytes) {
            Ok(0) => return Ok(any_error),
            Ok(_) => {},
            Err(error) => return Err(format!("cannot read streaming request: {error}")),
        }
        line_number += 1;
        let oversized = bytes.len() > wire::V2_LIMITS.max_bytes + 1;
        let terminated = bytes.last() == Some(&b'\n');
        if terminated { bytes.pop(); }
        let reply = if oversized || !terminated {
            any_error = true;
            wire::encode_error(if oversized { wire::ErrorCode::Oversized } else { wire::ErrorCode::MalformedJson }, line_number)
        } else {
            let line = match std::str::from_utf8(&bytes) {
                Ok(line) => line,
                Err(error) => return Err(format!("streaming request is not UTF-8: {error}")),
            };
            match wire2::parse_request(line, |domain| ops::find_domain(domain).is_some()).and_then(|request| {
                ops::find_domain(&request.domain).expect("parser checked the domain").answer(&request)
            }) {
                Ok(record) => wire2::encode_record(&record),
                Err(code) => { any_error = true; wire::encode_error(code, line_number) },
            }
        };
        if let Err(error) = writeln!(output, "{reply}").and_then(|()| output.flush()) {
            return Err(format!("cannot write streaming reply: {error}"));
        }
        if oversized || !terminated { return Ok(true); }
    }
}

fn call(file: Option<&Path>) -> ExitCode {
    let mut bytes = Vec::new();
    let read = match file {
        Some(p) => std::fs::read(p).map(|b| bytes = b),
        None => std::io::stdin().read_to_end(&mut bytes).map(|_| ()),
    };
    if let Err(e) = read {
        return fail(format!("cannot read input: {e}"));
    }
    let text = String::from_utf8_lossy(&bytes);
    let mut any_error = false;
    for (i, line) in serve::records(&text).into_iter().enumerate() {
        let (out, was_error) = serve::respond(line, i + 1);
        any_error |= was_error;
        println!("{out}");
    }
    if any_error { ExitCode::from(2) } else { ExitCode::SUCCESS }
}

fn run_compare(oracle: &Path, cases: &Path, report: Option<&Path>) -> ExitCode {
    let text = match std::fs::read_to_string(cases) {
        Ok(t) => t,
        Err(e) => return fail(format!("cannot read {}: {e}", cases.display())),
    };
    let report_data = match compare::run(oracle, &serve::records(&text)) {
        Ok(r) => r,
        Err(e) => return fail(e),
    };
    let bad: Vec<_> = report_data.mismatches().collect();
    for c in &bad {
        println!(
            "MISMATCH {} detector={} oracle={} production={}",
            c.id,
            c.detector.map_or("?", compare::Detector::id),
            c.oracle,
            c.production
        );
    }
    println!(
        "compare: {} cases, {} mismatches, oracle exit {}",
        report_data.cases.len(),
        bad.len(),
        report_data.oracle_exit
    );
    if let Some(path) = report {
        match serde_json::to_string_pretty(&report_data) {
            Ok(s) => {
                if let Err(e) = std::fs::write(path, s + "\n") {
                    return fail(format!("cannot write {}: {e}", path.display()));
                }
            }
            Err(e) => return fail(e),
        }
    }
    if bad.is_empty() && report_data.oracle_exit == 0 { ExitCode::SUCCESS } else { ExitCode::from(1) }
}

fn run_mutation(
    root: &Path,
    id: &str,
    oracle: &Path,
    cases: Option<&Path>,
) -> Result<evidence::MutationEvidence, String> {
    let dir = root.join("verification/corpus/mutations").join(id);
    let evidence = paths::evidence_root(root)?;
    mutation::check(root, &dir, oracle, cases, &evidence)
}

fn report_mutation(m: &evidence::MutationEvidence) {
    println!(
        "mutation {}: {} (detector {}, failing cases {}, expected {}, unmutated mismatches {})",
        m.id,
        if m.detected { "detected" } else { "NOT DETECTED" },
        m.detector,
        m.failing_cases.len(),
        m.expected_failing_cases.len(),
        m.unmutated_mismatches
    );
}

fn smoke(root: &Path, oracle: &Path) -> ExitCode {
    let fixture_ev = match fixtures::check(&root.join("verification/protocol"), oracle) {
        Ok(ev) => ev,
        Err(failures) => {
            for f in &failures {
                eprintln!("FIXTURE {f}");
            }
            return ExitCode::from(1);
        }
    };
    println!(
        "fixtures: {} valid sets and {} invalid records agree on both sides",
        fixture_ev.valid_sets.len(),
        fixture_ev.invalid_records.len()
    );
    let cases_path = mutation::default_cases(root);
    let cases_text = match std::fs::read_to_string(&cases_path) {
        Ok(t) => t,
        Err(e) => return fail(format!("{}: {e}", cases_path.display())),
    };
    let report = match compare::run(oracle, &serve::records(&cases_text)) {
        Ok(r) => r,
        Err(e) => return fail(e),
    };
    let mismatches = report.mismatches().count();
    println!("compare: {} cases, {mismatches} mismatches", report.cases.len());
    if mismatches != 0 || report.oracle_exit != 0 {
        for c in report.mismatches() {
            eprintln!("MISMATCH {} oracle={} production={}", c.id, c.oracle, c.production);
        }
        return ExitCode::from(1);
    }
    let mutation_ev = match run_mutation(root, DEFAULT_MUTATION, oracle, None) {
        Ok(m) => m,
        Err(e) => return fail(e),
    };
    report_mutation(&mutation_ev);
    if !mutation_ev.detected {
        return ExitCode::from(1);
    }
    match run_mutation(root, HARNESS_MUTATION, oracle, None) {
        Ok(h) => {
            report_mutation(&h);
            if !h.detected {
                return ExitCode::from(1);
            }
        }
        Err(e) => return fail(e),
    }
    let own = match evidence::executing_executable_path() {
        Ok(p) => p,
        Err(e) => return fail(e),
    };
    let binaries = match (evidence::digest_file(&own), evidence::digest_file(oracle)) {
        (Ok(a), Ok(o)) => vec![
            evidence::Binary { role: "adapter".to_string(), blake3: a },
            evidence::Binary { role: "oracle".to_string(), blake3: o },
            evidence::Binary {
                role: "adapter-mutated".to_string(),
                blake3: mutation_ev.mutated_adapter_blake3.clone(),
            },
        ],
        (a, b) => return fail(a.err().or(b.err()).unwrap_or_default()),
    };
    let record = evidence::Evidence {
        schema: evidence::SCHEMA,
        profile: PROFILE.to_string(),
        wire_version: wire::VERSION,
        binaries,
        corpus_blake3: evidence::digest_bytes(cases_text.as_bytes()),
        cases: report.cases,
        fixtures: fixture_ev,
        mutation: mutation_ev,
    };
    let path = match paths::evidence_root(root) {
        Ok(e) => e.join("slice/evidence.json"),
        Err(e) => return fail(e),
    };
    if let Err(e) = evidence::write(&path, &record) {
        return fail(e);
    }
    println!("evidence: {}", path.display());
    ExitCode::SUCCESS
}

/// Derives the release corpus from the release under test and requires every recipe's
/// two stated answers, then runs the agreeing ones through the conformance modes.
fn release_corpus(root: &Path, oracle: &Path, recipes: Option<&Path>) -> ExitCode {
    let recipes_path = recipes
        .map(Path::to_path_buf)
        .unwrap_or_else(|| root.join("verification/corpus/releases/recipes.jsonl"));
    let text = match std::fs::read_to_string(&recipes_path) {
        Ok(t) => t,
        Err(e) => return fail(format!("{}: {e}", recipes_path.display())),
    };
    let base = "release/shipped";
    if let Ok(cardinal) = std::env::var("A2_CARDINAL") {
        let dir = ops::release::evidence_root().join(base);
        if !dir.exists() {
            let built = std::process::Command::new(&cardinal)
                .args(["release", "build", "content", "--out"])
                .arg(&dir)
                .current_dir(root)
                .status();
            match built {
                Ok(s) if s.success() => {}
                other => return fail(format!("cannot build the release under test with {cardinal}: {other:?}")),
            }
        }
    }
    let report = match ops::release_corpus::run(base, "release/corpus", &text, oracle) {
        Ok(r) => r,
        Err(e) => return fail(e),
    };
    let mut bad = 0;
    for o in &report.outcomes {
        if o.ok() {
            println!("ok       {:<44} production {:<44} reader {}", o.id, o.rust, o.reader);
        } else {
            bad += 1;
            println!(
                "WRONG    {:<44} production {} (expected {}) reader {} (expected {})",
                o.id, o.rust, o.expected_rust, o.reader, o.expected_reader
            );
        }
    }
    println!("release-corpus: {} recipes, {bad} answered otherwise than written", report.outcomes.len());
    if bad != 0 {
        return ExitCode::from(1);
    }
    let cases_path = ops::release::evidence_root().join("release/corpus.cases.jsonl");
    if let Err(e) = std::fs::write(&cases_path, report.cases.join("\n") + "\n") {
        return fail(format!("{}: {e}", cases_path.display()));
    }
    let options = conform::Options {
        oracle: oracle.to_path_buf(),
        cases: cases_path,
        mode: trace::Mode::Trace,
        workers: 4,
        budget: trace::Budget::UNLIMITED,
        timeout: std::time::Duration::from_millis(60_000),
        report: None,
    };
    match conform::run(&options) {
        Ok(code) => ExitCode::from(code),
        Err(e) => fail(e),
    }
}
