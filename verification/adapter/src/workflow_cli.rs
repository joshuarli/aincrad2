//! The typed command-line boundary for qualification workflows.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::Value;

use crate::profiles::Profile;
use crate::status::{self, Status};
use crate::workflow::{self, CheckResult, FullCheck, ItemResult};

const MAKE_TIMEOUT: Duration = Duration::from_secs(1800);
const COMMAND_OUTPUT_LIMIT: u64 = 24 * 1024;
const CONFORM_CASES: &[(&str, crate::trace::Mode)] = &[
    ("verification/corpus/hand-authored/arith-slice.jsonl", crate::trace::Mode::Trace),
    ("verification/corpus/hand-authored/synthetic-counter.trace.jsonl", crate::trace::Mode::Trace),
    ("verification/corpus/hand-authored/synthetic-counter.transition.jsonl", crate::trace::Mode::Transition),
    ("verification/corpus/battle/anatomy.trace.jsonl", crate::trace::Mode::Trace),
    ("verification/corpus/battle/anatomy.transition.jsonl", crate::trace::Mode::Transition),
    ("verification/corpus/battle/fight.trace.jsonl", crate::trace::Mode::Trace),
    ("verification/corpus/battle/fight.transition.jsonl", crate::trace::Mode::Transition),
    ("verification/corpus/world/literal.jsonl", crate::trace::Mode::Trace),
    ("verification/corpus/world/scenarios.jsonl", crate::trace::Mode::Trace),
];

static NEXT_SCRATCH_ID: AtomicU64 = AtomicU64::new(0);

const USAGE: &str = "usage: a2-verification workflow <full|drills|release|reproduce> [options]
  full --root ROOT --oracle ORACLE --evidence EVIDENCE --profile PROFILE
  drills --root ROOT
  release --release RELEASE --engine ENGINE --profile PROFILE --evidence NEWDIR --nomination REQUEST
  reproduce --evidence DOSSIER --nomination REQUEST --output NEWDIR
";

/// Parsed workflow operations carry their complete paths and selectors; execution does
/// not recover missing values from ambient working-directory assumptions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CliRequest {
    Help,
    Full {
        root: PathBuf,
        oracle: PathBuf,
        evidence: PathBuf,
        profile: Profile,
    },
    Drills {
        root: PathBuf,
    },
    Release {
        request: workflow::ReleaseRequest,
        nomination: PathBuf,
    },
    Reproduce {
        request: workflow::ReproduceRequest,
        nomination: PathBuf,
        output: PathBuf,
    },
}

pub(crate) fn run() -> ExitCode {
    let parsed = parse(std::env::args_os().skip(2));
    let request = match parsed {
        Ok(request) => request,
        Err(error) => {
            eprintln!("a2-verification: {error}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match execute(request) {
        Ok(status) => ExitCode::from(status::exit_code(status)),
        Err(error) => {
            eprintln!("a2-verification: {error}");
            ExitCode::from(2)
        }
    }
}

pub(crate) fn parse(args: impl IntoIterator<Item = OsString>) -> Result<CliRequest, String> {
    let mut args = args.into_iter();
    let command = args
        .next()
        .ok_or_else(|| "workflow needs a subcommand".to_string())?
        .into_string()
        .map_err(|_| "workflow subcommand must be UTF-8".to_string())?;
    if command == "help" || command == "--help" || command == "-h" {
        if args.next().is_some() {
            return Err("workflow help takes no options".into());
        }
        return Ok(CliRequest::Help);
    }

    let mut flags = BTreeMap::new();
    while let Some(flag) = args.next() {
        let flag = flag
            .into_string()
            .map_err(|_| "workflow option must be UTF-8".to_string())?;
        if !flag.starts_with("--") {
            return Err(format!("unexpected workflow argument {flag:?}"));
        }
        let value = args
            .next()
            .ok_or_else(|| format!("{flag} needs a value"))?;
        if flags.insert(flag.clone(), value).is_some() {
            return Err(format!("duplicate workflow option {flag}"));
        }
    }

    match command.as_str() {
        "full" => {
            reject_unknown(&flags, &["--root", "--oracle", "--evidence", "--profile"])?;
            Ok(CliRequest::Full {
                root: required_path(&flags, "--root")?,
                oracle: required_path(&flags, "--oracle")?,
                evidence: required_path(&flags, "--evidence")?,
                profile: workflow::profile_from_id(&required_text(&flags, "--profile")?)?,
            })
        }
        "drills" => {
            reject_unknown(&flags, &["--root"])?;
            Ok(CliRequest::Drills {
                root: required_path(&flags, "--root")?,
            })
        }
        "release" => {
            reject_unknown(
                &flags,
                &["--release", "--engine", "--profile", "--evidence", "--nomination"],
            )?;
            let request = workflow::ReleaseRequest::new(
                required_path(&flags, "--release")?,
                required_path(&flags, "--engine")?,
                &required_text(&flags, "--profile")?,
                required_path(&flags, "--evidence")?,
            )?;
            Ok(CliRequest::Release {
                request,
                nomination: required_path(&flags, "--nomination")?,
            })
        }
        "reproduce" => {
            reject_unknown(&flags, &["--evidence", "--nomination", "--output"])?;
            Ok(CliRequest::Reproduce {
                request: workflow::ReproduceRequest::new(required_path(&flags, "--evidence")?)?,
                nomination: required_path(&flags, "--nomination")?,
                output: required_path(&flags, "--output")?,
            })
        }
        other => Err(format!("unknown workflow subcommand {other:?}")),
    }
}

fn reject_unknown(flags: &BTreeMap<String, OsString>, allowed: &[&str]) -> Result<(), String> {
    if let Some(flag) = flags.keys().find(|flag| !allowed.contains(&flag.as_str())) {
        Err(format!("unknown workflow option {flag}"))
    } else {
        Ok(())
    }
}

fn required_path(flags: &BTreeMap<String, OsString>, flag: &str) -> Result<PathBuf, String> {
    let path = flags
        .get(flag)
        .map(PathBuf::from)
        .ok_or_else(|| format!("workflow command needs {flag}"))?;
    if !path.is_absolute() {
        return Err(format!("{flag} must be an absolute path: {}", path.display()));
    }
    Ok(path)
}

fn required_text(flags: &BTreeMap<String, OsString>, flag: &str) -> Result<String, String> {
    flags
        .get(flag)
        .ok_or_else(|| format!("workflow command needs {flag}"))?
        .clone()
        .into_string()
        .map_err(|_| format!("{flag} must be UTF-8"))
}

fn execute(request: CliRequest) -> Result<Status, String> {
    match request {
        CliRequest::Help => {
            print!("{USAGE}");
            Ok(Status::Pass)
        }
        CliRequest::Full {
            root,
            oracle,
            evidence,
            profile,
        } => {
            let root = require_directory(&root, "ROOT")?;
            require_regular_file(&oracle, "ORACLE")?;
            if evidence != crate::ops::release::evidence_root() {
                return Err(format!(
                    "--evidence must equal the active A2_EVIDENCE path ({}) so release and mutation checks use the same subject store",
                    crate::ops::release::evidence_root().display()
                ));
            }
            let mut scratch = ScratchDir::new(&root)?
                .ok_or("full workflow needs TMPDIR under the primary .work/tmp directory")?;
            let mut report = workflow::run_full(profile, |check, profile| {
                run_full_check(check, profile, &root, &oracle, &evidence, &mut scratch)
            });
            if let Err(error) = scratch.cleanup() {
                if let Some(check) = report
                    .checks
                    .iter_mut()
                    .find(|check| check.check == FullCheck::ProofSpine)
                {
                    check.status = Status::Fail;
                    check.details.push(format!("scratch cleanup failed: {error}"));
                    check.rows.push(ItemResult {
                        id: "workflow/scratch-cleanup".into(),
                        status: Status::Fail,
                        details: vec![error],
                    });
                }
                report.status = status::aggregate(report.checks.iter().map(|check| check.status));
            }
            print_json(&report)?;
            Ok(report.status)
        }
        CliRequest::Drills { root } => {
            let report = workflow::run_local_drills(&require_directory(&root, "ROOT")?)?;
            print_json(&report)?;
            Ok(report.status)
        }
        CliRequest::Release {
            request,
            nomination,
        } => run_release(request, &nomination),
        CliRequest::Reproduce {
            request,
            nomination,
            output,
        } => run_reproduce(request, &nomination, &output),
    }
}

fn run_full_check(
    check: FullCheck,
    profile: Profile,
    root: &Path,
    oracle: &Path,
    evidence: &Path,
    scratch: &mut ScratchDir,
) -> Result<CheckResult, String> {
    let result = match check {
        FullCheck::ProofSpine => run_make_check(root, "verification-check", scratch)?,
        FullCheck::NegativeFixtures => run_make_check(root, "verification-negative", scratch)?,
        FullCheck::ReferenceConformance => run_reference_conformance(root, oracle, scratch)?,
        FullCheck::ReleaseCorpus => run_release_corpus(root, oracle, evidence, scratch)?,
        FullCheck::InformationCases => run_information_cases(root, oracle, profile, scratch)?,
        FullCheck::ContractEvidence => check_rows(crate::checks::contracts(root)?, "contracts"),
        FullCheck::Coverage => run_coverage(root)?,
        FullCheck::Matrix => check_rows(crate::checks::matrix(root)?, "matrix"),
        FullCheck::MutationEvidence => check_rows(
            crate::checks::mutations(root, evidence)?,
            "mutation-evidence",
        ),
    };
    Ok(result)
}

fn check_rows(rows: Vec<crate::checks::Requirement>, prefix: &str) -> CheckResult {
    CheckResult::rows(
        rows.into_iter()
            .map(|row| ItemResult {
                id: format!("{prefix}/{}", row.name),
                status: row.status,
                details: row.details,
            })
            .collect(),
    )
}

fn run_make_check(root: &Path, target: &str, scratch: &mut ScratchDir) -> Result<CheckResult, String> {
    let output = run_owned_command(
        Command::new("make").arg("-C").arg(root).arg(target),
        scratch,
        MAKE_TIMEOUT,
    )?;
    let status = if output.cleanup_error.is_some() {
        Status::Fail
    } else {
        match output.exit {
            Some(exit) if exit.success() => Status::Pass,
            Some(_) => Status::Fail,
            None if output.timed_out => Status::Inconclusive,
            None => Status::Fail,
        }
    };
    let row = ItemResult {
        id: format!("{target}/process"),
        status,
        details: output.details,
    };
    Ok(CheckResult::rows(vec![row]))
}

fn run_reference_conformance(
    root: &Path,
    oracle: &Path,
    scratch: &mut ScratchDir,
) -> Result<CheckResult, String> {
    let mut rows = Vec::new();
    for (relative, mode) in CONFORM_CASES {
        let cases = root.join(relative);
        let report_path = scratch.path().join(format!("conform-{}.json", rows.len()));
        let code = match crate::conform::run(&crate::conform::Options {
            oracle: oracle.to_path_buf(),
            cases: cases.clone(),
            mode: *mode,
            workers: 4,
            budget: crate::trace::Budget::UNLIMITED,
            timeout: Duration::from_millis(30_000),
            report: Some(report_path.clone()),
        }) {
            Ok(code) => code,
            Err(error) => {
                rows.push(ItemResult {
                    id: format!("conformance/{relative}/runner"),
                    status: Status::Fail,
                    details: vec![error],
                });
                continue;
            }
        };
        let mut parsed = match read_suite_rows(&report_path, relative) {
            Ok(rows) => rows,
            Err(error) => {
                rows.push(ItemResult {
                    id: format!("conformance/{relative}/report"),
                    status: Status::Fail,
                    details: vec![error],
                });
                continue;
            }
        };
        if code != 0 && parsed.iter().all(|row| row.status == Status::Pass) {
            parsed.push(ItemResult {
                id: format!("conformance/{relative}/runner"),
                status: Status::Fail,
                details: vec![format!("conform exited {code} despite a passing case report")],
            });
        }
        rows.extend(parsed);
    }

    let relative = "verification/corpus/hand-authored/release-decode-budget.jsonl";
    let cases_path = root.join(relative);
    match std::fs::read_to_string(&cases_path) {
        Err(error) => rows.push(ItemResult {
            id: format!("conformance/{relative}/read"),
            status: Status::Fail,
            details: vec![format!("{}: {error}", cases_path.display())],
        }),
        Ok(text) => {
            let requests = crate::serve::records(&text);
            match crate::compare::run(oracle, &requests) {
                Err(error) => rows.push(ItemResult {
                    id: format!("conformance/{relative}/runner"),
                    status: Status::Fail,
                    details: vec![error],
                }),
                Ok(report) => {
                    rows.extend(report.cases.into_iter().map(|case| ItemResult {
                        id: format!("conformance/{}", case.id),
                        status: if case.detector.is_none() {
                            Status::Pass
                        } else {
                            Status::Fail
                        },
                        details: case
                            .detector
                            .map(|detector| {
                                vec![format!(
                                    "{}: oracle {}, production {}",
                                    detector.id(), case.oracle, case.production
                                )]
                            })
                            .unwrap_or_default(),
                    }));
                    if report.oracle_exit != 0 {
                        rows.push(ItemResult {
                            id: format!("conformance/{relative}/oracle-exit"),
                            status: Status::Fail,
                            details: vec![format!(
                                "oracle exited with {}",
                                report.oracle_exit
                            )],
                        });
                    }
                }
            }
        }
    }

    let recipe_path = root.join("verification/corpus/generated/synthetic-counter-depth3.json");
    let recipe = match crate::recipe::load(&recipe_path) {
        Ok(recipe) => recipe,
        Err(error) => {
            rows.push(ItemResult {
                id: "conformance/recipe/synthetic-counter-depth3/load".into(),
                status: Status::Fail,
                details: vec![error],
            });
            return Ok(CheckResult::rows(rows));
        }
    };
    let oracle = oracle.to_path_buf();
    let timeout = Duration::from_millis(30_000);
    let make_model = move || -> Result<Box<dyn crate::trace::Model + Send>, crate::trace::ModelError> {
        Ok(Box::new(crate::oracle::Session::open(&oracle, timeout)?))
    };
    let report = match crate::recipe::run_recipe(
        &recipe,
        crate::trace::Mode::Trace,
        crate::trace::Budget::UNLIMITED,
        4,
        crate::ops::DOMAINS,
        &make_model,
    ) {
        Ok(report) => report,
        Err(error) => {
            rows.push(ItemResult {
                id: format!("conformance/recipe/{}/runner", recipe.name),
                status: Status::Fail,
                details: vec![error],
            });
            return Ok(CheckResult::rows(rows));
        }
    };
    rows.extend(report.shards.into_iter().map(|shard| ItemResult {
        id: format!("conformance/recipe/{}/{}", report.recipe, shard.name),
        status: shard.status,
        details: shard
            .note
            .into_iter()
            .chain(shard.failing.into_iter().map(|case| format!("failing case: {case}")))
            .collect(),
    }));
    Ok(CheckResult::rows(rows))
}

fn read_suite_rows(path: &Path, source: &str) -> Result<Vec<ItemResult>, String> {
    let report: Value = crate::dossier::load(path)?;
    let cases = report
        .get("cases")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{source}: conformance report has no cases"))?;
    if cases.is_empty() {
        return Ok(vec![ItemResult {
            id: format!("conformance/{source}/empty"),
            status: Status::NotRun,
            details: vec!["conformance report has no cases".into()],
        }]);
    }
    cases
        .iter()
        .map(|case| {
            let id = case
                .get("id")
                .and_then(Value::as_str)
                .ok_or_else(|| format!("{source}: conformance case is missing its identity"))?;
            let status = read_status(case.get("status"), "conformance case status")?;
            let mut details = Vec::new();
            if let Some(note) = case.get("note").and_then(Value::as_str) {
                details.push(note.to_string());
            }
            if let Some(divergences) = case.get("divergences").and_then(Value::as_array) {
                details.extend(divergences.iter().filter_map(|divergence| {
                    Some(format!(
                        "step {} {} {}: model {}, production {}",
                        divergence.get("step")?.as_u64()?,
                        divergence.get("call")?.as_str()?,
                        divergence.get("field")?.as_str()?,
                        divergence.get("model")?.as_str()?,
                        divergence.get("production")?.as_str()?
                    ))
                }));
            }
            Ok(ItemResult {
                id: format!("conformance/{source}/{id}"),
                status,
                details,
            })
        })
        .collect()
}

fn run_information_cases(
    root: &Path,
    oracle: &Path,
    profile: Profile,
    scratch: &mut ScratchDir,
) -> Result<CheckResult, String> {
    if profile != Profile::ReferenceV1 {
        return Ok(CheckResult::rows(vec![ItemResult {
            id: "information/profile".into(),
            status: Status::Unsupported,
            details: vec![format!("information workflow has no {} implementation", profile.id())],
        }]));
    }
    let report_path = scratch.path().join("information.json");
    let code = crate::ops::info::run_info(&crate::ops::info::Options {
        root: root.to_path_buf(),
        oracle: oracle.to_path_buf(),
        report: Some(report_path.clone()),
        only: None,
        small_state: false,
    });
    let report: Value = crate::dossier::load(&report_path)?;
    let cases = report
        .get("cases")
        .and_then(Value::as_array)
        .ok_or("information report has no cases")?;
    let mut rows = Vec::with_capacity(cases.len() + 1);
    for case in cases {
        let id = case
            .get("id")
            .and_then(Value::as_str)
            .ok_or("information case is missing its identity")?;
        let raw_status = case.get("status").and_then(Value::as_str);
        let status = match raw_status {
            Some("pass") if case.get("detector").is_some_and(Value::is_null) => Status::Pass,
            Some("observed-divergence") => Status::Inconclusive,
            Some("fail" | "integrity-failure") => Status::Fail,
            _ => Status::Unsupported,
        };
        let details = case
            .get("note")
            .and_then(Value::as_str)
            .filter(|note| !note.is_empty())
            .map(|note| vec![note.to_string()])
            .unwrap_or_default();
        rows.push(ItemResult {
            id: format!("information/{id}"),
            status,
            details,
        });
    }
    if code != ExitCode::SUCCESS
        && !rows
            .iter()
            .any(|row| matches!(row.status, Status::Fail | Status::Inconclusive | Status::Unsupported))
    {
        rows.push(ItemResult {
            id: "information/runner".into(),
            status: Status::Fail,
            details: vec![format!("information command returned {code:?} with passing rows")],
        });
    }
    Ok(CheckResult::rows(rows))
}

fn run_coverage(root: &Path) -> Result<CheckResult, String> {
    let mut rows = check_rows(crate::checks::coverage(root)?, "coverage").rows;
    let surfaces_path = root.join("verification/surfaces.json");
    let surfaces: Value = crate::dossier::load(&surfaces_path)?;
    let (gaps, types, fields) = crate::ops::info_coverage::check(root, &surfaces)?;
    rows.push(ItemResult {
        id: "coverage/information-surfaces".into(),
        status: if gaps.is_empty() { Status::Pass } else { Status::Fail },
        details: std::iter::once(format!(
            "{types} types, {fields} classified fields, {} gaps",
            gaps.len()
        ))
        .chain(gaps.into_iter().map(|gap| format!("{gap:?}")))
        .collect(),
    });
    let generated = crate::ops::info_table::render(&surfaces)?;
    let table_path = root.join("verification/lean/Aincrad/Information/Table.lean");
    let table_status = match std::fs::read_to_string(&table_path) {
        Ok(table) if table == generated => Status::Pass,
        Ok(_) => Status::Fail,
        Err(_) => Status::NotRun,
    };
    rows.push(ItemResult {
        id: "coverage/information-table".into(),
        status: table_status,
        details: if table_status == Status::Pass {
            vec![]
        } else {
            vec![format!("{} is not the generated surface policy table", table_path.display())]
        },
    });
    Ok(CheckResult::rows(rows))
}

fn run_release_corpus(
    root: &Path,
    oracle: &Path,
    evidence: &Path,
    scratch: &mut ScratchDir,
) -> Result<CheckResult, String> {
    if crate::ops::release::evidence_root() != evidence {
        return Err("release corpus evidence root differs from --evidence".into());
    }
    if !evidence.is_dir() {
        return Ok(CheckResult::rows(vec![ItemResult {
            id: "release-corpus/evidence-root".into(),
            status: Status::NotRun,
            details: vec![format!("{} is absent", evidence.display())],
        }]));
    }
    let base = evidence.join("release/shipped");
    if !base.is_dir() {
        return Ok(CheckResult::rows(vec![ItemResult {
            id: "release-corpus/base-release".into(),
            status: Status::NotRun,
            details: vec![format!("{} is absent; the release corpus needs an existing immutable base release", base.display())],
        }]));
    }
    let recipes_path = root.join("verification/corpus/releases/recipes.jsonl");
    let recipes = std::fs::read_to_string(&recipes_path)
        .map_err(|error| format!("{}: {error}", recipes_path.display()))?;
    let output_rel = format!("workflow-release-{}-{}", std::process::id(), next_scratch_id());
    let output_path = evidence.join(&output_rel);
    let owned_output = OwnedDirectory::create(output_path)?;
    let report = crate::ops::release_corpus::run("release/shipped", &output_rel, &recipes, oracle)?;
    let mut rows: Vec<_> = report
        .outcomes
        .iter()
        .map(|outcome| ItemResult {
            id: format!("release-corpus/{}", outcome.id),
            status: if outcome.ok() { Status::Pass } else { Status::Fail },
            details: if outcome.ok() {
                vec![]
            } else {
                vec![format!(
                    "production {} (expected {}); reader {} (expected {})",
                    outcome.rust, outcome.expected_rust, outcome.reader, outcome.expected_reader
                )]
            },
        })
        .collect();
    if rows.is_empty() {
        rows.push(ItemResult {
            id: "release-corpus/recipes".into(),
            status: Status::NotRun,
            details: vec!["release recipe file produced no outcomes".into()],
        });
    }
    if report.cases.is_empty() {
        rows.push(ItemResult {
            id: "release-corpus/conformance".into(),
            status: Status::NotRun,
            details: vec!["no recipe had matching production and reader answers".into()],
        });
    } else {
        let cases_path = scratch.path().join("release-corpus.cases.jsonl");
        std::fs::write(&cases_path, report.cases.join("\n") + "\n")
            .map_err(|error| format!("{}: {error}", cases_path.display()))?;
        let report_path = scratch.path().join("release-corpus-conformance.json");
        let code = crate::conform::run(&crate::conform::Options {
            oracle: oracle.to_path_buf(),
            cases: cases_path,
            mode: crate::trace::Mode::Trace,
            workers: 4,
            budget: crate::trace::Budget::UNLIMITED,
            timeout: Duration::from_millis(60_000),
            report: Some(report_path.clone()),
        })?;
        let conformance_rows = read_suite_rows(&report_path, "release-corpus")?;
        if code != 0
            && !conformance_rows
                .iter()
                .any(|row| row.status != Status::Pass)
        {
            rows.push(ItemResult {
                id: "release-corpus/conformance-runner".into(),
                status: Status::Fail,
                details: vec![format!("release conformance exited {code} despite passing rows")],
            });
        }
        rows.extend(conformance_rows);
    }
    if let Err(error) = owned_output.cleanup() {
        rows.push(ItemResult {
            id: "release-corpus/output-cleanup".into(),
            status: Status::Fail,
            details: vec![error],
        });
    }
    Ok(CheckResult::rows(rows))
}

fn run_release(request: workflow::ReleaseRequest, nomination: &Path) -> Result<Status, String> {
    require_supported_dossier_v3()?;
    require_regular_file(nomination, "NOMINATION")?;
    let request = normalize_release_destination(request)?;
    match std::fs::symlink_metadata(request.evidence()) {
        Ok(_) => return Err(format!("--evidence must be a new directory: {}", request.evidence().display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("inspect --evidence {}: {error}", request.evidence().display())),
    }
    let expected: crate::dossier::Request = crate::dossier::load(nomination)?;
    validate_nomination_subject(&expected, &request)?;
    let map = expected
        .inputs
        .get("case-map")
        .ok_or("dossier /3 nomination is missing the required case-map input")?;
    require_regular_file(&map.path, "case-map input")?;
    let case_map: Value = crate::dossier::load(&map.path)
        .map_err(|error| format!("independent case-map nomination: {error}"))?;
    if case_map.get("profile").and_then(Value::as_str) != Some(request.profile().id()) {
        return Err("--profile differs from the independently nominated case-map profile".into());
    }
    let manifest = crate::dossier::create(&expected, request.evidence())?;
    let decision = crate::dossier::verify(&manifest, request.evidence(), &expected)?;
    print_json(&serde_json::json!({
        "schema": crate::dossier::SCHEMA,
        "evidence": request.evidence(),
        "request_blake3": manifest.request_blake3,
        "status": decision.status,
        "reasons": decision.reasons,
        "commands": manifest
            .results
            .iter()
            .map(serde_json::to_value)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())?,
    }))?;
    Ok(decision.status)
}

fn run_reproduce(
    request: workflow::ReproduceRequest,
    nomination: &Path,
    output: &Path,
) -> Result<Status, String> {
    require_supported_dossier_v3()?;
    require_regular_file(nomination, "NOMINATION")?;
    let expected: crate::dossier::Request = crate::dossier::load(nomination)?;
    let evidence = require_directory(request.evidence(), "EVIDENCE")?;
    require_independent_nomination(nomination, &evidence)?;
    let output = validate_new_output(output, &evidence, &expected)?;
    let manifest = evidence.join("verification.json");
    let decision = crate::reproduce::reproduce(&manifest, &expected, &output)?;
    print_json(&serde_json::json!({
        "schema": crate::dossier::SCHEMA,
        "evidence": evidence,
        "output": output,
        "status": decision.status,
        "reasons": decision.reasons,
    }))?;
    Ok(decision.status)
}

fn validate_nomination_subject(
    expected: &crate::dossier::Request,
    request: &workflow::ReleaseRequest,
) -> Result<(), String> {
    if expected.schema != crate::dossier::SCHEMA {
        return Err(format!(
            "unsupported dossier nomination schema {}; expected {}",
            expected.schema,
            crate::dossier::SCHEMA
        ));
    }
    if expected.release.path != request.release() {
        return Err("--release path differs from the independently nominated release input".into());
    }
    let engine = expected
        .inputs
        .get("executable")
        .ok_or("dossier /3 nomination is missing the required executable input")?;
    if engine.path != request.engine() {
        return Err("--engine path differs from the independently nominated executable input".into());
    }
    if !expected.inputs.contains_key("case-map") {
        return Err("dossier /3 nomination is missing the required case-map input".into());
    }
    Ok(())
}

fn normalize_release_destination(
    request: workflow::ReleaseRequest,
) -> Result<workflow::ReleaseRequest, String> {
    let destination = request.evidence();
    let parent = destination
        .parent()
        .ok_or_else(|| format!("--evidence has no parent: {}", destination.display()))?
        .canonicalize()
        .map_err(|error| format!("--evidence parent: {error}"))?;
    let name = destination
        .file_name()
        .ok_or_else(|| format!("--evidence has no final path component: {}", destination.display()))?;
    workflow::ReleaseRequest::new(
        request.release().to_path_buf(),
        request.engine().to_path_buf(),
        request.profile().id(),
        parent.join(name),
    )
}

fn require_supported_dossier_v3() -> Result<(), String> {
    if crate::dossier::SCHEMA != "a2-verification-dossier/3" {
        return Err("workflow release/reproduce requires dossier /3; this adapter has no compatible dossier implementation".into());
    }
    Ok(())
}

fn validate_new_output(
    output: &Path,
    evidence: &Path,
    expected: &crate::dossier::Request,
) -> Result<PathBuf, String> {
    match std::fs::symlink_metadata(output) {
        Ok(_) => return Err(format!("--output must be a new directory: {}", output.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("inspect --output {}: {error}", output.display())),
    }
    let parent = output
        .parent()
        .ok_or_else(|| format!("--output has no parent: {}", output.display()))?
        .canonicalize()
        .map_err(|error| format!("--output parent: {error}"))?;
    let name = output
        .file_name()
        .ok_or_else(|| format!("--output has no final path component: {}", output.display()))?;
    let destination = parent.join(name);
    let evidence = evidence
        .canonicalize()
        .map_err(|error| format!("retained dossier: {error}"))?;
    if destination.starts_with(&evidence) || evidence.starts_with(&destination) {
        return Err("--output must be distinct from and outside the retained dossier".into());
    }
    let source_roots = std::iter::once(&expected.release.path)
        .chain(expected.inputs.values().map(|input| &input.path));
    for source in source_roots {
        let canonical = match source.canonicalize() {
            Ok(path) => path,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!("nominated input {}: {error}", source.display()));
            }
        };
        if destination.starts_with(&canonical) || canonical.starts_with(&destination) {
            return Err(format!(
                "--output must be distinct from nominated input {}",
                source.display()
            ));
        }
    }
    Ok(destination)
}

fn require_independent_nomination(nomination: &Path, evidence: &Path) -> Result<(), String> {
    let nomination = nomination
        .canonicalize()
        .map_err(|error| format!("NOMINATION {}: {error}", nomination.display()))?;
    if nomination.starts_with(evidence) {
        return Err("NOMINATION must be outside the retained dossier".into());
    }
    Ok(())
}

fn require_directory(path: &Path, name: &str) -> Result<PathBuf, String> {
    let metadata = std::fs::symlink_metadata(path)
        .map_err(|error| format!("{name} {}: {error}", path.display()))?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(format!("{name} is not a real directory: {}", path.display()));
    }
    path.canonicalize()
        .map_err(|error| format!("cannot resolve {name}: {error}"))
}

fn require_regular_file(path: &Path, name: &str) -> Result<(), String> {
    let metadata = std::fs::symlink_metadata(path)
        .map_err(|error| format!("{name} {}: {error}", path.display()))?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(format!("{name} is not a regular file: {}", path.display()));
    }
    Ok(())
}

fn read_status(value: Option<&Value>, label: &str) -> Result<Status, String> {
    serde_json::from_value(value.cloned().ok_or_else(|| format!("missing {label}"))?)
        .map_err(|error| format!("invalid {label}: {error}"))
}

fn print_json(value: &impl Serialize) -> Result<(), String> {
    let text = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    println!("{text}");
    Ok(())
}

struct ScratchDir {
    path: PathBuf,
    owned: bool,
}

impl ScratchDir {
    fn new(repo_root: &Path) -> Result<Option<Self>, String> {
        let Some(raw) = std::env::var_os("TMPDIR") else {
            return Ok(None);
        };
        let path = PathBuf::from(raw);
        let metadata = std::fs::symlink_metadata(&path)
            .map_err(|error| format!("inspect TMPDIR {}: {error}", path.display()))?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Err(format!("TMPDIR is not a real directory: {}", path.display()));
        }
        let path = path
            .canonicalize()
            .map_err(|error| format!("resolve TMPDIR: {error}"))?;
        let expected = primary_work_tmp(repo_root)?;
        if path != expected {
            return Ok(None);
        }
        for _ in 0..16 {
            let scratch = path.join(format!(
                "verification-workflow-{}-{}",
                std::process::id(),
                next_scratch_id()
            ));
            match std::fs::create_dir(&scratch) {
                Ok(()) => return Ok(Some(Self { path: scratch, owned: true })),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(format!("create workflow scratch: {error}")),
            }
        }
        Err("cannot allocate a unique workflow scratch directory".into())
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn cleanup(&mut self) -> Result<(), String> {
        if !self.owned {
            return Ok(());
        }
        std::fs::remove_dir_all(&self.path)
            .map_err(|error| format!("remove workflow scratch {}: {error}", self.path.display()))?;
        self.owned = false;
        Ok(())
    }
}

fn primary_work_tmp(repo_root: &Path) -> Result<PathBuf, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .output()
        .map_err(|error| format!("locate primary repository for TMPDIR: {error}"))?;
    if !output.status.success() {
        return Err("git rev-parse --git-common-dir failed while checking TMPDIR".into());
    }
    let common = PathBuf::from(
        String::from_utf8(output.stdout)
            .map_err(|error| format!("git returned a non-UTF-8 repository path: {error}"))?
            .trim(),
    );
    let primary = common
        .parent()
        .ok_or_else(|| format!("git common directory has no parent: {}", common.display()))?
        .canonicalize()
        .map_err(|error| format!("resolve primary repository: {error}"))?;
    let ignore = primary.join(".git/info/exclude");
    let ignore_rules = std::fs::read_to_string(&ignore)
        .map_err(|error| format!("read {} before creating workflow scratch: {error}", ignore.display()))?;
    if !ignore_rules
        .lines()
        .map(str::trim)
        .any(|line| matches!(line, ".work/" | "/.work/"))
    {
        return Err(".work/ is not ignored by .git/info/exclude".into());
    }
    let work = primary.join(".work");
    let work_meta = std::fs::symlink_metadata(&work)
        .map_err(|error| format!("inspect {}: {error}", work.display()))?;
    if work_meta.file_type().is_symlink() || !work_meta.is_dir() {
        return Err(format!("workflow state root is not a real directory: {}", work.display()));
    }
    let temp = work.join("tmp");
    let temp_meta = std::fs::symlink_metadata(&temp)
        .map_err(|error| format!("inspect {}: {error}", temp.display()))?;
    if temp_meta.file_type().is_symlink() || !temp_meta.is_dir() {
        return Err(format!("workflow scratch root is not a real directory: {}", temp.display()));
    }
    temp.canonicalize()
        .map_err(|error| format!("resolve primary workflow scratch root: {error}"))
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        if let Err(error) = self.cleanup() {
            eprintln!("workflow cleanup: {error}");
        }
    }
}

struct OwnedDirectory {
    path: PathBuf,
    owned: bool,
}

impl OwnedDirectory {
    fn create(path: PathBuf) -> Result<Self, String> {
        std::fs::create_dir(&path)
            .map_err(|error| format!("create workflow output {}: {error}", path.display()))?;
        Ok(Self { path, owned: true })
    }

    fn cleanup(mut self) -> Result<(), String> {
        if self.owned {
            std::fs::remove_dir_all(&self.path)
                .map_err(|error| format!("remove workflow output {}: {error}", self.path.display()))?;
            self.owned = false;
        }
        Ok(())
    }
}

impl Drop for OwnedDirectory {
    fn drop(&mut self) {
        if self.owned {
            if let Err(error) = std::fs::remove_dir_all(&self.path) {
                eprintln!("workflow cleanup: remove {}: {error}", self.path.display());
            }
        }
    }
}

struct CommandOutput {
    exit: Option<ExitStatus>,
    timed_out: bool,
    cleanup_error: Option<String>,
    details: Vec<String>,
    #[cfg(test)]
    child_id: u32,
}

/// Owns the spawned direct child and, on Unix, its process group. Descendants can be
/// signaled as a group, but only the direct child can be waited on here; the OS reaper
/// owns any descendants reparented by group termination.
struct ChildOwner {
    child: Child,
    direct_child_reaped: bool,
    #[cfg(unix)]
    process_group_cleaned: bool,
}

impl ChildOwner {
    fn cleanup(&mut self) -> Result<(), String> {
        let mut errors = Vec::new();
        #[cfg(unix)]
        if !self.process_group_cleaned {
            match Command::new("/bin/kill")
                .args(["-KILL", &format!("-{}", self.child.id())])
                .env_clear()
                .env("LC_ALL", "C")
                .output()
            {
                Ok(output) if output.status.success() => self.process_group_cleaned = true,
                Ok(output) if String::from_utf8_lossy(&output.stderr).contains("No such process") => {
                    self.process_group_cleaned = true;
                }
                Ok(output) => errors.push(format!(
                    "process-group cleanup: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                )),
                Err(error) => errors.push(format!("process-group cleanup: {error}")),
            }
        }
        // Non-Unix targets can stop and reap only the direct child; Unix process
        // groups additionally cover descendants, which the OS reaper ultimately reaps.

        if !self.direct_child_reaped {
            match self.child.try_wait() {
                Ok(Some(_)) => self.direct_child_reaped = true,
                Ok(None) | Err(_) => {
                    let kill_error = self.child.kill().err();
                    match self.child.wait() {
                        Ok(_) => self.direct_child_reaped = true,
                        Err(error) => errors.push(match kill_error {
                            Some(kill) => format!("child cleanup kill: {kill}; child reap: {error}"),
                            None => format!("child reap: {error}"),
                        }),
                    }
                }
            }
        }

        #[cfg(unix)]
        let complete = self.process_group_cleaned && self.direct_child_reaped;
        #[cfg(not(unix))]
        let complete = self.direct_child_reaped;
        if complete && errors.is_empty() {
            Ok(())
        } else if errors.is_empty() {
            Err("workflow command cleanup is incomplete".into())
        } else {
            Err(errors.join("; "))
        }
    }
}

impl Drop for ChildOwner {
    fn drop(&mut self) {
        if let Err(error) = self.cleanup() {
            eprintln!("workflow cleanup: {error}");
        }
    }
}

fn run_owned_command(
    command: &mut Command,
    scratch: &mut ScratchDir,
    timeout: Duration,
) -> Result<CommandOutput, String> {
    let id = next_scratch_id();
    let stdout_path = scratch.path().join(format!("command-{id}.stdout"));
    let stderr_path = scratch.path().join(format!("command-{id}.stderr"));
    let stdout = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&stdout_path)
        .map_err(|error| format!("create workflow stdout log: {error}"))?;
    let stderr = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&stderr_path)
        .map_err(|error| format!("create workflow stderr log: {error}"))?;
    command
        .stdin(Stdio::null())
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::from(stderr));
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let child = command.spawn().map_err(|error| format!("start workflow command: {error}"))?;
    #[cfg(test)]
    let child_id = child.id();
    let mut owner = ChildOwner {
        child,
        direct_child_reaped: false,
        #[cfg(unix)]
        process_group_cleaned: false,
    };
    let deadline = Instant::now() + timeout;
    let mut exit = None;
    let mut timed_out = false;
    let mut wait_error = None;
    loop {
        match owner.child.try_wait() {
            Ok(Some(status)) => {
                exit = Some(status);
                break;
            }
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(50)),
            Ok(None) => {
                timed_out = true;
                break;
            }
            Err(error) => {
                wait_error = Some(error.to_string());
                break;
            }
        }
    }
    let cleanup = owner.cleanup();
    if let Some(error) = wait_error {
        return Err(match cleanup {
            Ok(()) => format!("workflow command wait failed: {error}"),
            Err(cleanup) => format!("workflow command wait failed: {error}; cleanup failed: {cleanup}"),
        });
    }
    let mut details = Vec::new();
    let status_text = match exit {
        Some(status) => format!("exit: {status}"),
        None if timed_out => format!("timed out after {} seconds", timeout.as_secs()),
        None => "process ended without an exit status".into(),
    };
    details.push(status_text);
    if timed_out || exit.is_some_and(|status| !status.success()) {
        details.extend(read_log_excerpt(&stdout_path, "stdout")?);
        details.extend(read_log_excerpt(&stderr_path, "stderr")?);
    } else {
        details.push(format!(
            "captured {} stdout bytes and {} stderr bytes",
            std::fs::metadata(&stdout_path).map_err(|error| error.to_string())?.len(),
            std::fs::metadata(&stderr_path).map_err(|error| error.to_string())?.len()
        ));
    }
    let cleanup_error = cleanup.err();
    if let Some(error) = &cleanup_error {
        details.push(format!("workflow command cleanup failed: {error}"));
    }
    Ok(CommandOutput {
        exit,
        timed_out,
        cleanup_error,
        details,
        #[cfg(test)]
        child_id,
    })
}

fn read_log_excerpt(path: &Path, label: &str) -> Result<Vec<String>, String> {
    let size = std::fs::metadata(path)
        .map_err(|error| format!("inspect {}: {error}", path.display()))?
        .len();
    let file = std::fs::File::open(path)
        .map_err(|error| format!("open {}: {error}", path.display()))?;
    let mut bytes = Vec::new();
    file.take(COMMAND_OUTPUT_LIMIT)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("read {}: {error}", path.display()))?;
    let truncation = if size > COMMAND_OUTPUT_LIMIT {
        format!(" (first {COMMAND_OUTPUT_LIMIT} of {size} bytes)")
    } else {
        String::new()
    };
    Ok(vec![format!(
        "{label}{truncation}: {}",
        String::from_utf8_lossy(&bytes)
    )])
}

fn next_scratch_id() -> u64 {
    NEXT_SCRATCH_ID.fetch_add(1, Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    #[test]
    fn full_workflow_requires_explicit_absolute_subject_paths() {
        let parsed = parse(args(&[
            "full",
            "--root",
            "/repo",
            "--oracle",
            "/repo/oracle",
            "--evidence",
            "/repo/.work/evidence",
            "--profile",
            "reference-v1",
        ]))
        .unwrap();
        assert!(matches!(parsed, CliRequest::Full { profile: Profile::ReferenceV1, .. }));
        assert!(parse(args(&["full", "--root", "repo"])).is_err());
    }

    #[test]
    fn dossier_commands_require_independent_nomination_and_new_replay_output() {
        assert!(parse(args(&[
            "release",
            "--release",
            "/release",
            "--engine",
            "/worldlab",
            "--profile",
            "reference-v1",
            "--evidence",
            "/new-dossier",
        ]))
        .unwrap_err()
        .contains("--nomination"));
        let parsed = parse(args(&[
            "reproduce",
            "--evidence",
            "/dossier",
            "--nomination",
            "/request.json",
            "--output",
            "/reproduction",
        ]))
        .unwrap();
        assert!(matches!(parsed, CliRequest::Reproduce { .. }));
        assert!(parse(args(&[
            "reproduce",
            "--evidence",
            "/dossier",
            "--nomination",
            "/request.json",
        ]))
        .unwrap_err()
        .contains("--output"));
    }

    #[test]
    fn workflow_parser_rejects_duplicate_and_unknown_flags() {
        assert!(parse(args(&[
            "drills",
            "--root",
            "/repo",
            "--root",
            "/other",
        ]))
        .unwrap_err()
        .contains("duplicate"));
        assert!(parse(args(&["drills", "--root", "/repo", "--profile", "reference-v1"]))
            .unwrap_err()
            .contains("unknown"));
    }

    #[test]
    fn make_process_failure_keeps_exit_and_captured_output() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap();
        let mut scratch = ScratchDir::new(&root).unwrap().unwrap();
        let output = run_owned_command(
            Command::new("sh")
                .arg("-c")
                .arg("printf failure-out; printf failure-err >&2; exit 9"),
            &mut scratch,
            Duration::from_secs(5),
        )
        .unwrap();
        assert_eq!(output.exit.and_then(|status| status.code()), Some(9));
        assert!(output.details.iter().any(|detail| detail.contains("failure-out")));
        assert!(output.details.iter().any(|detail| detail.contains("failure-err")));
        scratch.cleanup().unwrap();
    }

    #[cfg(unix)]
    fn process_is_live(pid: u32) -> bool {
        let output = Command::new("ps")
            .args(["-o", "stat=", "-p", &pid.to_string()])
            .output()
            .unwrap();
        output.status.success()
            && !String::from_utf8_lossy(&output.stdout)
                .trim_start()
                .starts_with('Z')
    }

    #[cfg(unix)]
    fn process_stops(pid: u32) -> bool {
        let deadline = Instant::now() + Duration::from_secs(1);
        loop {
            if !process_is_live(pid) {
                return true;
            }
            if Instant::now() >= deadline {
                return false;
            }
            std::thread::yield_now();
        }
    }

    #[cfg(unix)]
    fn assert_group_stopped(pid: u32, group: u32) {
        let stopped = process_stops(pid);
        if !stopped {
            let _ = Command::new("/bin/kill")
                .args(["-KILL", &format!("-{group}")])
                .status();
        }
        assert!(stopped, "workflow left descendant process {pid} running");
    }

    #[cfg(unix)]
    #[test]
    fn make_owner_cleans_group_after_success_failure_and_timeout() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap();
        let mut scratch = ScratchDir::new(&root).unwrap().unwrap();
        for code in [0, 9] {
            let pid_path = scratch.path().join(format!("descendant-{code}.pid"));
            let output = run_owned_command(
                Command::new("sh")
                    .arg("-c")
                    .arg("tail -f /dev/null & echo $! > \"$1\"; printf child-output; exit \"$2\"")
                    .arg("workflow-test")
                    .arg(&pid_path)
                    .arg(code.to_string()),
                &mut scratch,
                Duration::from_secs(5),
            )
            .unwrap();
            assert_eq!(output.exit.and_then(|status| status.code()), Some(code));
            assert!(!output.timed_out);
            assert_eq!(output.cleanup_error, None);
            if code != 0 {
                assert!(output.details.iter().any(|detail| detail.contains("child-output")));
            }
            let descendant: u32 = std::fs::read_to_string(&pid_path).unwrap().trim().parse().unwrap();
            assert_group_stopped(descendant, output.child_id);
        }

        let output = run_owned_command(
            Command::new("tail").args(["-f", "/dev/null"]),
            &mut scratch,
            Duration::ZERO,
        )
        .unwrap();
        assert!(output.exit.is_none());
        assert!(output.timed_out);
        assert_eq!(output.cleanup_error, None);
        assert_group_stopped(output.child_id, output.child_id);
        scratch.cleanup().unwrap();
    }

    #[test]
    fn reproduction_rejects_a_nomination_copied_from_the_dossier() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap();
        let mut scratch = ScratchDir::new(&root).unwrap().unwrap();
        let dossier = scratch.path().join("dossier");
        std::fs::create_dir(&dossier).unwrap();
        let nomination = dossier.join("reproduce.json");
        std::fs::write(&nomination, "{}").unwrap();
        assert!(require_independent_nomination(&nomination, &dossier)
            .unwrap_err()
            .contains("outside"));
        scratch.cleanup().unwrap();
    }
}
