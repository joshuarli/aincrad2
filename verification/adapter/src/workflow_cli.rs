//! The typed command-line boundary for qualification workflows.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::Value;

use crate::child_group::{ReapingGuard, ReservedChildGroup};
#[cfg(test)]
use crate::child_group::InvocationOwner;
use crate::profiles::Profile;
use crate::registers::EvidenceClass;
use crate::status::{self, Status};
use crate::workflow::{self, CheckResult, FullCheck, ItemResult};

const MAKE_TIMEOUT: Duration = Duration::from_secs(1800);
const DIRECT_CHILD_REAP_TIMEOUT: Duration = Duration::from_secs(2);
const COMMAND_OUTPUT_LIMIT: u64 = 24 * 1024;
const FOUNDATION_EXHAUSTIVE_SHARDS: usize = 795;
const BATTLE_EXHAUSTIVE_SHARDS: [(&str, u64); 3] = [
    ("parents", 256),
    ("loss-plain", 32_000),
    ("loss-grouped", 32_000),
];
const SETTLEMENT_TESTS: &[&str] = &[
    "ops::settlement::tests::hunt_settlement_restore_and_terminal_retry_preserve_complete_world",
    "ops::settlement::tests::boss_reward_has_one_causal_fight_and_survives_terminal_retry",
    "ops::settlement::tests::duplicated_body_owner_and_changed_identity_are_rejected_on_restore",
    "ops::settlement::tests::admitted_supply_cap_controls_real_consumption_and_survives_restore",
    "ops::settlement::tests::carried_injury_keeps_its_identity_through_live_settlement_and_restore",
];
const CONFORM_CASES: &[(&str, crate::trace::Mode)] = &[
    ("verification/corpus/hand-authored/synthetic-counter.trace.jsonl", crate::trace::Mode::Trace),
    ("verification/corpus/hand-authored/synthetic-counter.transition.jsonl", crate::trace::Mode::Transition),
    ("verification/corpus/battle/anatomy.trace.jsonl", crate::trace::Mode::Trace),
    ("verification/corpus/battle/anatomy.transition.jsonl", crate::trace::Mode::Transition),
    ("verification/corpus/battle/fight.trace.jsonl", crate::trace::Mode::Trace),
    ("verification/corpus/battle/fight.transition.jsonl", crate::trace::Mode::Transition),
    ("verification/corpus/world/literal.jsonl", crate::trace::Mode::Trace),
    ("verification/corpus/world/scenarios.jsonl", crate::trace::Mode::Trace),
    ("verification/corpus/time/literal.jsonl", crate::trace::Mode::Trace),
    ("verification/corpus/time/mutation.jsonl", crate::trace::Mode::Trace),
];
const COMPARE_CASES: &[&str] = &[
    "verification/corpus/hand-authored/arith-slice.jsonl",
    "verification/corpus/hand-authored/release-decode-budget.jsonl",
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

pub(crate) fn run(guard: &ReapingGuard<'_>) -> ExitCode {
    let parsed = parse(std::env::args_os().skip(2));
    let request = match parsed {
        Ok(request) => request,
        Err(error) => {
            eprintln!("a2-verification: {error}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match execute(request, guard) {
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

fn execute(request: CliRequest, guard: &ReapingGuard<'_>) -> Result<Status, String> {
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
            let evidence = selected_evidence_root(&evidence)?;
            let mut scratch = ScratchDir::new(&root)?
                .ok_or("full workflow needs TMPDIR under the primary .work/tmp directory")?;
            let mut report = workflow::run_full(profile, |check, profile| {
                run_full_check(check, profile, &root, &oracle, &evidence, &mut scratch, guard)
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
                        evidence_class: EvidenceClass::CheckerRun,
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
            let report = workflow::run_local_drills(&require_directory(&root, "ROOT")?, guard)?;
            print_json(&report)?;
            Ok(report.status)
        }
        CliRequest::Release {
            request,
            nomination,
        } => run_release(request, &nomination, guard),
        CliRequest::Reproduce {
            request,
            nomination,
            output,
        } => run_reproduce(request, &nomination, &output, guard),
    }
}

fn run_full_check(
    check: FullCheck,
    profile: Profile,
    root: &Path,
    oracle: &Path,
    evidence: &Path,
    scratch: &mut ScratchDir,
    guard: &ReapingGuard<'_>,
) -> Result<CheckResult, String> {
    run_full_check_with_guard(guard, || {
        let result = match check {
            FullCheck::ProofSpine => run_make_check(root, "verification-check", EvidenceClass::ModelProof, scratch, guard)?,
            FullCheck::NegativeFixtures => run_make_check(root, "verification-negative", EvidenceClass::CheckerRun, scratch, guard)?,
            FullCheck::ReferenceConformance => run_reference_conformance(root, oracle, scratch, guard)?,
            FullCheck::FoundationExhaustive => run_foundation_exhaustive(root, oracle, evidence, scratch, guard)?,
            FullCheck::BattleExhaustive => run_battle_exhaustive(root, oracle, evidence, scratch, guard)?,
            FullCheck::ReleaseCorpus => run_release_corpus(root, oracle, evidence, scratch, guard)?,
            FullCheck::InformationCases => run_information_cases(root, oracle, profile, false, scratch)?,
            FullCheck::InformationSmallState => run_information_cases(root, oracle, profile, true, scratch)?,
            FullCheck::SessionRestore => run_session_restore(evidence)?,
            FullCheck::SettlementTests => run_settlement_tests(root, scratch, guard)?,
            FullCheck::ChoicePrivacy => run_choice_privacy(root, scratch)?,
            FullCheck::ObservationTraces => run_observation_traces(root)?,
            FullCheck::ContentReadAudit => run_content_read_audit(root)?,
            FullCheck::ExtractionAudit => run_extraction_audit(root, evidence, scratch, guard)?,
            FullCheck::ContractEvidence => check_contract_rows(crate::checks::contracts(root)?)?,
            FullCheck::Coverage => run_coverage(root)?,
            FullCheck::Matrix => run_matrix_check(root)?,
            FullCheck::MutationEvidence => check_rows(
                crate::checks::mutations(root, evidence)?,
                "mutation-evidence",
                EvidenceClass::MutationDetection,
            ),
        };
        Ok(result)
    })
}

fn run_full_check_with_guard(
    guard: &ReapingGuard<'_>,
    dispatch: impl FnOnce() -> Result<CheckResult, String>,
) -> Result<CheckResult, String> {
    guard.ensure_active()?;
    dispatch()
}

fn check_rows(
    rows: Vec<crate::checks::Requirement>,
    prefix: &str,
    evidence_class: EvidenceClass,
) -> CheckResult {
    CheckResult::rows(
        rows.into_iter()
            .map(|row| ItemResult {
                id: format!("{prefix}/{}", row.name),
                evidence_class,
                status: row.status,
                details: row.details,
            })
            .collect(),
    )
}

fn check_contract_rows(rows: Vec<crate::checks::Requirement>) -> Result<CheckResult, String> {
    let rows = rows
        .into_iter()
        .map(|row| {
            let evidence_class = match row.name.strip_prefix("evidence/") {
                Some(evidence) => match evidence.rsplit('/').next() {
                    Some("model-proof") => EvidenceClass::ModelProof,
                    Some("instance-proof") => EvidenceClass::InstanceProof,
                    Some("checker-run") => EvidenceClass::CheckerRun,
                    Some("conformance") => EvidenceClass::Conformance,
                    Some("bounded-exhaustive") => EvidenceClass::BoundedExhaustive,
                    Some("recovery-drill") => EvidenceClass::RecoveryDrill,
                    Some("mutation-detection") => EvidenceClass::MutationDetection,
                    other => return Err(format!("contract evidence row has unknown class {other:?}")),
                },
                None => EvidenceClass::CheckerRun,
            };
            Ok(ItemResult {
                id: format!("contracts/{}", row.name),
                evidence_class,
                status: row.status,
                details: row.details,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(CheckResult::rows(rows))
}

fn run_matrix_check(root: &Path) -> Result<CheckResult, String> {
    let mut rows: Vec<_> = crate::checks::matrix(root)?
        .into_iter()
        .map(|row| ItemResult {
            id: row.name,
            evidence_class: EvidenceClass::CheckerRun,
            status: row.status,
            details: row.details,
        })
        .collect();
    rows.push(matrix_pair_summary(&rows));
    Ok(CheckResult::rows(rows))
}

fn matrix_pair_summary(rows: &[ItemResult]) -> ItemResult {
    let expected: BTreeSet<_> = (1..=50).map(|number| format!("A{number:02}")).collect();
    let observed: BTreeMap<_, _> = rows
        .iter()
        .filter_map(|row| {
            let id = row.id.strip_prefix("matrix/")?;
            expected.contains(id).then_some((id.to_string(), row.status))
        })
        .collect();
    let complete = observed.len() == expected.len();
    let status = if !complete {
        Status::Fail
    } else {
        status::aggregate(expected.iter().map(|id| observed[id]))
    };
    let mut details = vec![format!("{} of 50 declared matrix pairs have a row", observed.len())];
    if observed.values().all(|row_status| *row_status == Status::NotRun) {
        details.push("no retained full 50-pair execution report is available".into());
    } else {
        details.push(format!(
            "pair rows by status: pass {}, fail {}, not-run {}, inconclusive {}, unsupported {}, not-applicable {}",
            observed.values().filter(|status| **status == Status::Pass).count(),
            observed.values().filter(|status| **status == Status::Fail).count(),
            observed.values().filter(|status| **status == Status::NotRun).count(),
            observed.values().filter(|status| **status == Status::Inconclusive).count(),
            observed.values().filter(|status| **status == Status::Unsupported).count(),
            observed.values().filter(|status| **status == Status::NotApplicable).count(),
        ));
    }
    ItemResult {
        id: "matrix/full-50-pair-execution".into(),
        evidence_class: EvidenceClass::CheckerRun,
        status,
        details,
    }
}

fn run_make_check(
    root: &Path,
    target: &str,
    evidence_class: EvidenceClass,
    scratch: &mut ScratchDir,
    guard: &ReapingGuard<'_>,
) -> Result<CheckResult, String> {
    let output = run_owned_command(
        Command::new("make").arg("-C").arg(root).arg(target),
        scratch,
        MAKE_TIMEOUT,
        guard,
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
        evidence_class,
        status,
        details: output.details,
    };
    Ok(CheckResult::rows(vec![row]))
}

fn run_reference_conformance(
    root: &Path,
    oracle: &Path,
    scratch: &mut ScratchDir,
    guard: &ReapingGuard<'_>,
) -> Result<CheckResult, String> {
    let mut rows = Vec::new();
    for (relative, mode) in CONFORM_CASES {
        if let Err(error) = guard.ensure_active() {
            rows.push(ItemResult {
                id: format!("conformance/{relative}/runner"),
                evidence_class: EvidenceClass::Conformance,
                status: Status::Fail,
                details: vec![error],
            });
            continue;
        }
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
                    evidence_class: EvidenceClass::Conformance,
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
                    evidence_class: EvidenceClass::Conformance,
                    status: Status::Fail,
                    details: vec![error],
                });
                continue;
            }
        };
        if code != 0 && parsed.iter().all(|row| row.status == Status::Pass) {
            parsed.push(ItemResult {
                id: format!("conformance/{relative}/runner"),
                evidence_class: EvidenceClass::Conformance,
                status: Status::Fail,
                details: vec![format!("conform exited {code} despite a passing case report")],
            });
        }
        rows.extend(parsed);
    }

    for relative in COMPARE_CASES {
        rows.extend(run_compare_corpus(root, oracle, relative, guard));
    }

    let recipe_path = root.join("verification/corpus/generated/synthetic-counter-depth3.json");
    if let Err(error) = guard.ensure_active() {
        rows.push(ItemResult {
            id: "conformance/recipe/synthetic-counter-depth3/runner".into(),
            evidence_class: EvidenceClass::Conformance,
            status: Status::Fail,
            details: vec![error],
        });
        return Ok(CheckResult::rows(rows));
    }
    let recipe = match crate::recipe::load(&recipe_path) {
        Ok(recipe) => recipe,
        Err(error) => {
            rows.push(ItemResult {
                id: "conformance/recipe/synthetic-counter-depth3/load".into(),
                evidence_class: EvidenceClass::Conformance,
                status: Status::Fail,
                details: vec![error],
            });
            return Ok(CheckResult::rows(rows));
        }
    };
    let oracle = oracle.to_path_buf();
    let session_guard = guard.clone();
    let timeout = Duration::from_millis(30_000);
    let make_model = move || -> Result<Box<dyn crate::trace::Model + Send>, crate::trace::ModelError> {
        session_guard
            .ensure_active()
            .map_err(crate::trace::ModelError::Io)?;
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
                evidence_class: EvidenceClass::Conformance,
                status: Status::Fail,
                details: vec![error],
            });
            return Ok(CheckResult::rows(rows));
        }
    };
    rows.extend(report.shards.into_iter().map(|shard| ItemResult {
        id: format!("conformance/recipe/{}/{}", report.recipe, shard.name),
        evidence_class: EvidenceClass::Conformance,
        status: shard.status,
        details: shard
            .note
            .into_iter()
            .chain(shard.failing.into_iter().map(|case| format!("failing case: {case}")))
            .collect(),
    }));
    Ok(CheckResult::rows(rows))
}

fn run_compare_corpus(
    root: &Path,
    oracle: &Path,
    relative: &str,
    guard: &ReapingGuard<'_>,
) -> Vec<ItemResult> {
    if let Err(error) = guard.ensure_active() {
        return vec![ItemResult {
            id: format!("conformance/{relative}/runner"),
            evidence_class: EvidenceClass::Conformance,
            status: Status::Fail,
            details: vec![error],
        }];
    }
    let cases_path = root.join(relative);
    let text = match std::fs::read_to_string(&cases_path) {
        Ok(text) => text,
        Err(error) => return vec![ItemResult {
            id: format!("conformance/{relative}/read"),
            evidence_class: EvidenceClass::Conformance,
            status: Status::Fail,
            details: vec![format!("{}: {error}", cases_path.display())],
        }],
    };
    let requests = crate::serve::records(&text);
    if requests.iter().all(|line| line.trim().is_empty()) {
        return vec![ItemResult {
            id: format!("conformance/{relative}/empty"),
            evidence_class: EvidenceClass::Conformance,
            status: Status::NotRun,
            details: vec!["required compare corpus contains no requests".into()],
        }];
    }
    match crate::compare::run(oracle, &requests) {
        Err(error) => vec![ItemResult {
            id: format!("conformance/{relative}/runner"),
            evidence_class: EvidenceClass::Conformance,
            status: Status::Fail,
            details: vec![error],
        }],
        Ok(report) => compare_report_rows(relative, report),
    }
}

fn compare_report_rows(relative: &str, report: crate::compare::Report) -> Vec<ItemResult> {
    let oracle_exit = report.oracle_exit;
    let cases = report.cases;
    let mut seen = BTreeSet::new();
    let mut rows: Vec<_> = cases.iter().map(|case| {
        let duplicate = !seen.insert(case.id.clone());
        ItemResult {
            id: format!("conformance/{relative}/{}", case.id),
            evidence_class: EvidenceClass::Conformance,
            status: if duplicate || case.detector.is_some() { Status::Fail } else { Status::Pass },
            details: case.detector.map(|detector| {
                vec![format!("{}: oracle {}, production {}", detector.id(), case.oracle, case.production)]
            }).unwrap_or_default(),
        }
    }).collect();
    for id in seen {
        if cases.iter().filter(|case| case.id == id).count() > 1 {
            rows.push(ItemResult {
                id: format!("conformance/{relative}/duplicate/{id}"),
                evidence_class: EvidenceClass::Conformance,
                status: Status::Fail,
                details: vec!["compare corpus repeats this case identity".into()],
            });
        }
    }
    if oracle_exit != 0 {
        rows.push(ItemResult {
            id: format!("conformance/{relative}/oracle-exit"),
            evidence_class: EvidenceClass::Conformance,
            status: Status::Fail,
            details: vec![format!("oracle exited with {oracle_exit}")],
        });
    }
    rows
}

#[cfg(target_os = "linux")]
fn exhaustive_prerequisite_error(root: &Path, oracle: &Path) -> Option<String> {
    let root = match root.canonicalize() {
        Ok(path) => path,
        Err(error) => return Some(format!("cannot resolve repository root for exhaustive checks: {error}")),
    };
    let adapter = root.join("verification/adapter/target/verif/a2-verification");
    let expected_oracle = root.join("verification/lean/.lake/build/bin/oracle");
    if let Err(error) = require_regular_file(&adapter, "standard adapter") {
        return Some(error);
    }
    let adapter_path = match adapter.canonicalize() {
        Ok(path) => path,
        Err(error) => return Some(format!("cannot resolve standard adapter {}: {error}", adapter.display())),
    };
    if !adapter_path.starts_with(&root) {
        return Some("standard adapter resolves outside the repository root".into());
    }

    let mut executing = match std::fs::File::open(crate::child_group::executing_driver()) {
        Ok(file) => file,
        Err(error) => return Some(format!("cannot read executing workflow executable: {error}")),
    };
    let mut standard = match std::fs::File::open(&adapter_path) {
        Ok(file) => file,
        Err(error) => return Some(format!("cannot read standard adapter {}: {error}", adapter_path.display())),
    };
    let same_bytes = match file_contents_match(&mut executing, &mut standard) {
        Ok(same) => same,
        Err(error) => return Some(format!("cannot compare standard adapter executable bytes: {error}")),
    };
    if !same_bytes {
        return Some("standard adapter executable bytes differ from the executing workflow binary".into());
    }

    let adapter_metadata = match std::fs::symlink_metadata(&adapter) {
        Ok(metadata) if !metadata.file_type().is_symlink() && metadata.is_file() => metadata,
        Ok(_) => return Some(format!("standard adapter is not a regular file: {}", adapter.display())),
        Err(error) => return Some(format!("inspect standard adapter {}: {error}", adapter.display())),
    };
    let opened_metadata = match standard.metadata() {
        Ok(metadata) => metadata,
        Err(error) => return Some(format!("inspect opened standard adapter: {error}")),
    };
    if !same_file(&adapter_metadata, &opened_metadata) {
        return Some("standard adapter changed during executable identity check".into());
    }
    match adapter.canonicalize() {
        Ok(path) if path == adapter_path => {}
        Ok(_) => return Some("standard adapter path changed during executable identity check".into()),
        Err(error) => return Some(format!("recheck standard adapter path: {error}")),
    }

    let default_oracle = std::fs::canonicalize(&expected_oracle).ok();
    let selected_oracle = std::fs::canonicalize(oracle).ok();
    if default_oracle.is_none() || selected_oracle != default_oracle {
        return Some(format!(
            "exhaustive scripts use {}; it differs from the selected oracle {}",
            expected_oracle.display(),
            oracle.display()
        ));
    }
    None
}

#[cfg(not(target_os = "linux"))]
fn exhaustive_prerequisite_error(_root: &Path, _oracle: &Path) -> Option<String> {
    Some("exhaustive checks require Linux executing-inode identity".into())
}

/// Compare executable contents without materializing both images in memory.
#[cfg(target_os = "linux")]
fn file_contents_match(left: &mut std::fs::File, right: &mut std::fs::File) -> std::io::Result<bool> {
    let left_len = left.metadata()?.len();
    if right.metadata()?.len() != left_len {
        return Ok(false);
    }
    let mut left_buffer = [0_u8; 64 * 1024];
    let mut right_buffer = [0_u8; 64 * 1024];
    let mut remaining = left_len;
    while remaining != 0 {
        let count = remaining.min(left_buffer.len() as u64) as usize;
        left.read_exact(&mut left_buffer[..count])?;
        right.read_exact(&mut right_buffer[..count])?;
        if left_buffer[..count] != right_buffer[..count] {
            return Ok(false);
        }
        remaining -= count as u64;
    }
    let mut trailing = [0_u8; 1];
    Ok(left.read(&mut trailing)? == 0 && right.read(&mut trailing)? == 0)
}

#[cfg(target_os = "linux")]
fn same_file(left: &std::fs::Metadata, right: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    left.dev() == right.dev() && left.ino() == right.ino()
}

fn prepare_exhaustive_root(root: &Path, scratch: &ScratchDir) -> Result<PathBuf, String> {
    let alias = scratch
        .path()
        .join(format!("exhaustive-root-{}", next_scratch_id()));
    std::fs::create_dir(&alias).map_err(|error| format!("create isolated exhaustive root: {error}"))?;
    let verification = root.join("verification").canonicalize()
        .map_err(|error| format!("resolve verification source tree: {error}"))?;
    #[cfg(unix)]
    std::os::unix::fs::symlink(&verification, alias.join("verification"))
        .map_err(|error| format!("link verification sources into exhaustive scratch root: {error}"))?;
    #[cfg(not(unix))]
    return Err("exhaustive workflow scratch roots require Unix directory symlinks".into());
    Ok(alias)
}

fn not_run_exhaustive(prefix: &str, reason: String) -> CheckResult {
    CheckResult::rows(vec![
        ItemResult {
            id: format!("{prefix}/bounded-exhaustive"),
            evidence_class: EvidenceClass::BoundedExhaustive,
            status: Status::NotRun,
            details: vec![reason.clone()],
        },
        ItemResult {
            id: format!("{prefix}/conformance"),
            evidence_class: EvidenceClass::Conformance,
            status: Status::NotRun,
            details: vec![reason],
        },
    ])
}

fn run_foundation_exhaustive(
    root: &Path,
    oracle: &Path,
    evidence: &Path,
    scratch: &mut ScratchDir,
    guard: &ReapingGuard<'_>,
) -> Result<CheckResult, String> {
    if let Some(reason) = exhaustive_prerequisite_error(root, oracle) {
        return Ok(not_run_exhaustive("foundation-exhaustive", reason));
    }
    let run_evidence = create_evidence_run_root(evidence, "foundation-exhaustive")?;
    let alias = prepare_exhaustive_root(root, scratch)?;
    let mut command = Command::new("sh");
    command
        .current_dir(&alias)
        .arg("verification/corpus/foundation/run-exhaustive.sh")
        .arg("4");
    pin_evidence_env(&mut command, &run_evidence);
    command
        .env("A2_ORACLE", oracle)
        .env("A2_VERIFICATION_BIN", root.join("verification/adapter/target/verif/a2-verification"));
    let output = run_owned_command(
        &mut command,
        scratch,
        MAKE_TIMEOUT,
        guard,
    )?;
    let output_dir = run_evidence.join("foundation");
    let shards = read_text_if_exists(&output_dir.join("shards.txt"))?;
    let log = read_text_if_exists(&output_dir.join("exhaustive.log"))?;
    let generator = format!(
        "Generate.lean {}, run-exhaustive.sh {}",
        crate::dossier::digest(&root.join("verification/corpus/foundation/Generate.lean"))?,
        crate::dossier::digest(&root.join("verification/corpus/foundation/run-exhaustive.sh"))?
    );
    let manifest_path = root.join("verification/corpus/foundation/manifest.json");
    let manifest: Value = crate::dossier::load(&manifest_path)?;
    let expected_cases = manifest
        .pointer("/results/total_exhaustive_cases")
        .and_then(Value::as_u64)
        .ok_or_else(|| "foundation manifest has no exhaustive case total".to_string())?;
    let generator = format!("{generator}, manifest.json {}", crate::dossier::digest(&manifest_path)?);
    let mut result = foundation_exhaustive_rows(
        &shards,
        &log,
        &output.captured_stdout,
        generator,
        expected_cases,
        output.exit.is_some_and(|status| status.success()),
        output.timed_out,
        output.stdout_truncated,
    );
    if output.cleanup_error.is_some() {
        result.rows.push(ItemResult {
            id: "foundation-exhaustive/process-cleanup".into(),
            evidence_class: EvidenceClass::CheckerRun,
            status: Status::Fail,
            details: output.cleanup_error.into_iter().collect(),
        });
    }
    if let Some(runner) = result.rows.iter_mut().find(|row| row.id == "foundation-exhaustive/runner") {
        runner.details.extend(output.details);
    }
    for row in &mut result.rows {
        row.details.push(format!("run evidence root: {}", run_evidence.display()));
    }
    Ok(CheckResult::rows(result.rows))
}

fn run_battle_exhaustive(
    root: &Path,
    oracle: &Path,
    evidence: &Path,
    scratch: &mut ScratchDir,
    guard: &ReapingGuard<'_>,
) -> Result<CheckResult, String> {
    if let Some(reason) = exhaustive_prerequisite_error(root, oracle) {
        return Ok(not_run_exhaustive("battle-exhaustive", reason));
    }
    let run_evidence = create_evidence_run_root(evidence, "battle-exhaustive")?;
    let alias = prepare_exhaustive_root(root, scratch)?;
    let mut command = Command::new("sh");
    command
        .current_dir(&alias)
        .arg("verification/corpus/battle/recipe/exhaustive.sh");
    pin_evidence_env(&mut command, &run_evidence);
    command
        .env("A2_ORACLE", oracle)
        .env("A2_VERIFICATION_BIN", root.join("verification/adapter/target/verif/a2-verification"));
    let output = run_owned_command(
        &mut command,
        scratch,
        MAKE_TIMEOUT,
        guard,
    )?;
    let generated = run_evidence.join("battle");
    let mut file_cases = BTreeMap::new();
    let mut file_errors = BTreeMap::new();
    let mut file_digests = BTreeMap::new();
    let mut conform_logs = BTreeMap::new();
    for (name, _) in BATTLE_EXHAUSTIVE_SHARDS {
        let path = generated.join(format!("exhaustive-{name}.jsonl"));
        if path.is_file() {
            match std::fs::read_to_string(&path)
                .map_err(|error| format!("{}: {error}", path.display()))
                .and_then(|text| parse_battle_generated_cases(&text))
            {
                Ok(cases) => {
                    file_cases.insert(name.to_string(), cases);
                }
                Err(error) => {
                    file_errors.insert(name.to_string(), error);
                }
            }
            file_digests.insert(name.to_string(), crate::dossier::digest(&path)?);
        }
        let log_path = generated.join(format!("exhaustive-{name}.jsonl.conform.log"));
        if log_path.is_file() {
            match std::fs::read_to_string(&log_path) {
                Ok(log) => {
                    conform_logs.insert(name.to_string(), log);
                }
                Err(error) => {
                    file_errors.insert(name.to_string(), format!("{}: {error}", log_path.display()));
                }
            }
        }
    }
    let generator = format!(
        "exhaustive.jq {}, base.json {}, exhaustive.sh {}",
        crate::dossier::digest(&root.join("verification/corpus/battle/recipe/exhaustive.jq"))?,
        crate::dossier::digest(&root.join("verification/corpus/battle/recipe/base.json"))?,
        crate::dossier::digest(&root.join("verification/corpus/battle/recipe/exhaustive.sh"))?
    );
    let mut result = battle_exhaustive_rows(
        &output.captured_stdout,
        &file_cases,
        &file_errors,
        &file_digests,
        &conform_logs,
        &generator,
        output.exit.is_some_and(|status| status.success()),
        output.timed_out,
        output.stdout_truncated,
    );
    if output.cleanup_error.is_some() {
        result.rows.push(ItemResult {
            id: "battle-exhaustive/process-cleanup".into(),
            evidence_class: EvidenceClass::CheckerRun,
            status: Status::Fail,
            details: output.cleanup_error.into_iter().collect(),
        });
    }
    if let Some(runner) = result.rows.iter_mut().find(|row| row.id == "battle-exhaustive/runner") {
        runner.details.extend(output.details);
    }
    for row in &mut result.rows {
        row.details.push(format!("run evidence root: {}", run_evidence.display()));
    }
    Ok(CheckResult::rows(result.rows))
}

fn read_text_if_exists(path: &Path) -> Result<String, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

fn parse_battle_generated_cases(text: &str) -> Result<BTreeMap<String, u64>, String> {
    let mut cases = BTreeMap::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            return Err(format!("generated battle file has an empty line at {}", index + 1));
        }
        let case: Value = serde_json::from_str(line)
            .map_err(|error| format!("generated battle case {}: {error}", index + 1))?;
        let id = case
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("generated battle case {} has no identity", index + 1))?;
        let steps = case
            .get("steps")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("generated battle case {id} has no steps array"))?;
        if cases.insert(id.to_owned(), steps.len() as u64).is_some() {
            return Err(format!("generated battle file repeats case identity {id}"));
        }
    }
    Ok(cases)
}

fn foundation_expected_shards() -> BTreeMap<String, u64> {
    let mut shards = BTreeMap::new();
    for a in -128..=127 {
        shards.insert(format!("E-i8-mul-div-family i8-shard {a}"), 196_608);
        shards.insert(format!("E-i8-mul-div-wide-u64 u64-shard {a}"), 65_536);
    }
    for hi in 0..=255 {
        shards.insert(format!("E-i16-axes-mul-div i16-shard {hi}"), 21_504);
    }
    for (name, cases) in [
        ("u8-ceil-div", 131_072),
        ("scaled-grid", 136_565),
        ("decoders", 147_458),
        ("score-edges", 225),
        ("range-spans", 65_568),
        ("key-sweep", 27_648),
        ("fixed-vec", 1_125),
    ] {
        shards.insert(format!("E-{name} single {name}"), cases);
    }
    for n in [2_u64, 3] {
        for x in -4_i64..=3 {
            let remaining = (4 - x) as u64;
            let cases = if n == 2 {
                remaining * 81 * 13
            } else {
                remaining * (remaining - 1) / 2 * 729 * 13
            };
            shards.insert(format!("E-curve-small curve-shard {n} {x}"), cases);
        }
    }
    for minute in [0_u64, 1, 4_294_967_294, 4_294_967_295] {
        shards.insert(format!("E-time-fine-clock time-shard {minute}"), 458_752);
    }
    shards
}

fn foundation_exhaustive_rows(
    shard_text: &str,
    log_text: &str,
    stdout: &str,
    generator: String,
    expected_cases: u64,
    process_succeeded: bool,
    timed_out: bool,
    stdout_truncated: bool,
) -> CheckResult {
    let mut problems = Vec::new();
    let expected_shards = foundation_expected_shards();
    let expected_ids: BTreeSet<_> = expected_shards.keys().map(String::as_str).collect();
    let expected_total = expected_shards.values().copied().sum::<u64>();
    let mut malformed = false;
    if expected_shards.len() != FOUNDATION_EXHAUSTIVE_SHARDS {
        problems.push(format!(
            "workflow declares {} canonical shards, expected {FOUNDATION_EXHAUSTIVE_SHARDS}",
            expected_shards.len()
        ));
        malformed = true;
    }
    if expected_cases != expected_total {
        problems.push(format!(
            "foundation manifest declares {expected_cases} cases, canonical shards declare {expected_total}"
        ));
        malformed = true;
    }
    let shard_lines: Vec<_> = shard_text.lines().map(str::trim).collect();
    let shard_ids: BTreeSet<_> = shard_lines.iter().copied().filter(|line| !line.is_empty()).collect();
    if shard_lines.len() != expected_shards.len() || shard_ids.len() != expected_shards.len() {
        problems.push(format!(
            "expected {} unique shard commands, found {} lines and {} unique commands",
            expected_shards.len(),
            shard_lines.len(),
            shard_ids.len()
        ));
        malformed = true;
    }
    if shard_ids != expected_ids {
        let missing = expected_ids.difference(&shard_ids).count();
        let unexpected = shard_ids.difference(&expected_ids).count();
        problems.push(format!("shard command roster differs: {missing} missing and {unexpected} unexpected commands"));
        malformed = true;
    }
    if shard_lines.iter().any(|line| line.is_empty()) {
        problems.push("shard command list contains an empty line".into());
        malformed = true;
    }

    let mut summaries = BTreeMap::<String, (u64, u64, i32)>::new();
    for (index, line) in log_text.lines().enumerate() {
        let Some((id, summary)) = line.split_once(" :: ") else {
            problems.push(format!("malformed exhaustive log row {}", index + 1));
            malformed = true;
            continue;
        };
        if id.is_empty() || !expected_ids.contains(id) {
            problems.push(format!("unexpected exhaustive log shard {id:?}"));
            malformed = true;
            continue;
        }
        if summaries.contains_key(id) {
            problems.push(format!("duplicate exhaustive log shard {id}"));
            malformed = true;
            continue;
        }
        match parse_compare_summary(summary) {
            Some(parsed) => {
                summaries.insert(id.to_owned(), parsed);
            }
            None => {
                problems.push(format!("malformed compare summary for shard {id}"));
                malformed = true;
            }
        }
    }
    let summary_ids: BTreeSet<_> = summaries.keys().map(String::as_str).collect();
    let missing: Vec<_> = expected_ids.difference(&summary_ids).copied().collect();
    if !missing.is_empty() {
        problems.push(format!("{} shard commands have no complete compare summary", missing.len()));
    }
    let wrong_shard_counts: Vec<_> = summaries
        .iter()
        .filter_map(|(id, summary)| {
            expected_shards
                .get(id)
                .filter(|expected| **expected != summary.0)
                .map(|expected| (id, *expected, summary.0))
        })
        .collect();
    for (id, expected, actual) in &wrong_shard_counts {
        problems.push(format!("{id}: expected {expected} cases, found {actual}"));
    }

    let cases = summaries.values().try_fold(0_u64, |total, summary| total.checked_add(summary.0));
    let mismatches = summaries.values().try_fold(0_u64, |total, summary| total.checked_add(summary.1));
    let (cases, mismatches) = match (cases, mismatches) {
        (Some(cases), Some(mismatches)) => (cases, mismatches),
        _ => {
            problems.push("exhaustive log totals overflow u64".into());
            malformed = true;
            (0, 0)
        }
    };
    let bad_oracle_exits = summaries.values().filter(|summary| summary.2 != 0).count();
    let shard_count = parse_shards_run(stdout);
    if shard_count != Some(expected_shards.len()) {
        problems.push(format!(
            "runner summary must report {} shards, found {shard_count:?}",
            expected_shards.len()
        ));
    }
    if cases != expected_total {
        problems.push(format!("expected {expected_total} explored cases, found {cases}"));
    }
    if timed_out {
        problems.push("exhaustive runner timed out".into());
    }
    if stdout_truncated {
        problems.push("exhaustive runner output exceeded the capture limit".into());
    }

    let complete = !malformed
        && shard_lines.len() == expected_shards.len()
        && shard_ids == expected_ids
        && summaries.len() == expected_shards.len()
        && missing.is_empty()
        && wrong_shard_counts.is_empty()
        && shard_count == Some(expected_shards.len())
        && cases == expected_total
        && !timed_out
        && !stdout_truncated;
    let conformance_failed = mismatches > 0 || bad_oracle_exits > 0 || !process_succeeded;
    let bounded_status = if complete {
        Status::Pass
    } else if malformed
        || shard_lines.len() != expected_shards.len()
        || shard_ids != expected_ids
        || !wrong_shard_counts.is_empty()
        || (missing.is_empty() && cases != expected_total)
    {
        Status::Fail
    } else {
        Status::Inconclusive
    };
    let conformance_status = if !complete {
        if malformed
            || shard_lines.len() != expected_shards.len()
            || shard_ids != expected_ids
            || !wrong_shard_counts.is_empty()
            || (missing.is_empty() && cases != expected_total)
        {
            Status::Fail
        } else {
            Status::Inconclusive
        }
    } else if conformance_failed {
        Status::Fail
    } else {
        Status::Pass
    };
    let runner_status = if timed_out || stdout_truncated {
        Status::Inconclusive
    } else if process_succeeded {
        Status::Pass
    } else {
        Status::Fail
    };
    let mut details = vec![
        generator,
        format!("explored {cases} cases across {} compare summaries", summaries.len()),
    ];
    details.extend(problems);
    if mismatches != 0 {
        details.push(format!("{mismatches} production/oracle mismatches across exhaustive shards"));
        details.extend(summaries.iter().filter(|(_, summary)| summary.1 > 0).map(|(id, summary)| {
            format!("{id}: {} cases, {} mismatches, oracle exit {}", summary.0, summary.1, summary.2)
        }));
    }
    if bad_oracle_exits != 0 {
        details.push(format!("oracle exited unsuccessfully for {bad_oracle_exits} shards"));
        details.extend(summaries.iter().filter(|(_, summary)| summary.2 != 0).map(|(id, summary)| {
            format!("{id}: oracle exit {}", summary.2)
        }));
    }
    CheckResult::rows(vec![
        ItemResult {
            id: "foundation-exhaustive/bounded-exhaustive".into(),
            evidence_class: EvidenceClass::BoundedExhaustive,
            status: bounded_status,
            details: details.clone(),
        },
        ItemResult {
            id: "foundation-exhaustive/conformance".into(),
            evidence_class: EvidenceClass::Conformance,
            status: conformance_status,
            details: details.clone(),
        },
        ItemResult {
            id: "foundation-exhaustive/runner".into(),
            evidence_class: EvidenceClass::CheckerRun,
            status: runner_status,
            details,
        },
    ])
}

fn parse_compare_summary(text: &str) -> Option<(u64, u64, i32)> {
    let rest = text.strip_prefix("compare: ")?;
    let (cases, rest) = rest.split_once(" cases, ")?;
    let (mismatches, exit) = rest.split_once(" mismatches, oracle exit ")?;
    Some((cases.parse().ok()?, mismatches.parse().ok()?, exit.parse().ok()?))
}

fn parse_shards_run(stdout: &str) -> Option<usize> {
    let summaries: Vec<_> = stdout
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("shards run:"))
        .collect();
    let [summary] = summaries.as_slice() else { return None };
    summary.strip_prefix("shards run: ")?.parse().ok()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BattleSummary {
    cases: u64,
    status: Status,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BattleCaseOutcome {
    status: Status,
    steps_agreed: u64,
    steps_requested: u64,
    divergences: u64,
    note: Option<String>,
}

#[derive(Debug)]
struct BattleConformReport {
    cases: BTreeMap<String, BattleCaseOutcome>,
    summary: BattleSummary,
}

fn parse_battle_summary(line: &str) -> Option<BattleSummary> {
    let rest = line.strip_prefix("conform: ")?;
    let (status, detail) = rest.split_once(" (")?;
    let status = status_from_id(status)?;
    let (count, mode) = detail.strip_suffix(')')?.split_once(" cases, mode ")?;
    if mode != "trace" {
        return None;
    }
    Some(BattleSummary { cases: count.parse().ok()?, status })
}

fn parse_battle_conform_log(text: &str) -> Result<BattleConformReport, String> {
    let mut cases = BTreeMap::<String, BattleCaseOutcome>::new();
    let mut summary = None;
    let mut current_case: Option<String> = None;
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with("conform: ") {
            if summary.is_some() {
                return Err("battle conformance log has multiple summaries".into());
            }
            summary = Some(parse_battle_summary(line).ok_or_else(|| {
                format!("malformed battle conformance summary on line {}", index + 1)
            })?);
            continue;
        }
        if summary.is_some() {
            return Err(format!("battle conformance log has data after its summary on line {}", index + 1));
        }
        if line.starts_with("step ") {
            let rest = line
                .strip_prefix("step ")
                .ok_or_else(|| format!("malformed battle comparison detail on line {}", index + 1))?;
            let (step, difference) = rest
                .split_once(' ')
                .ok_or_else(|| format!("malformed battle comparison detail on line {}", index + 1))?;
            step.parse::<u64>()
                .map_err(|_| format!("malformed battle comparison step on line {}", index + 1))?;
            if !difference.contains(": model ") || !difference.contains(" production ") {
                return Err(format!("malformed battle comparison detail on line {}", index + 1));
            }
            let Some(id) = current_case.as_ref() else {
                return Err(format!("battle conformance detail precedes its case on line {}", index + 1));
            };
            let outcome = cases.get_mut(id).ok_or_else(|| {
                format!("battle conformance detail has no recorded case on line {}", index + 1)
            })?;
            outcome.divergences += 1;
            continue;
        }
        let (status, rest) = line
            .split_once(char::is_whitespace)
            .ok_or_else(|| format!("malformed battle case result on line {}", index + 1))?;
        let status = status_from_id(status)
            .ok_or_else(|| format!("unknown battle case status {status:?} on line {}", index + 1))?;
        let rest = rest.trim_start();
        let (id, step_text) = rest
            .split_once(" (")
            .ok_or_else(|| format!("malformed battle case identity on line {}", index + 1))?;
        if id.is_empty() {
            return Err(format!("empty battle case identity on line {}", index + 1));
        }
        let (counts, note_text) = step_text
            .split_once(" steps)")
            .ok_or_else(|| format!("malformed battle step counts on line {}", index + 1))?;
        let (agreed, requested) = counts
            .split_once(" of ")
            .ok_or_else(|| format!("malformed battle step counts on line {}", index + 1))?;
        let outcome = BattleCaseOutcome {
            status,
            steps_agreed: agreed
                .parse()
                .map_err(|_| format!("invalid agreed step count on line {}", index + 1))?,
            steps_requested: requested
                .parse()
                .map_err(|_| format!("invalid requested step count on line {}", index + 1))?,
            divergences: 0,
            note: (!note_text.trim().is_empty()).then(|| note_text.trim().to_owned()),
        };
        if cases.insert(id.to_owned(), outcome).is_some() {
            return Err(format!("battle conformance log repeats case identity {id}"));
        }
        current_case = Some(id.to_owned());
    }
    let summary = summary.ok_or("battle conformance log has no final summary")?;
    if summary.cases != cases.len() as u64 {
        return Err(format!(
            "battle conformance summary reports {} cases, but {} case rows were recorded",
            summary.cases,
            cases.len()
        ));
    }
    let cases_status = status::aggregate(cases.values().map(|outcome| outcome.status));
    if summary.status != cases_status {
        return Err(format!(
            "battle conformance summary status {} differs from case statuses {}",
            summary.status.id(),
            cases_status.id()
        ));
    }
    Ok(BattleConformReport { cases, summary })
}

fn battle_exhaustive_rows(
    stdout: &str,
    file_cases: &BTreeMap<String, BTreeMap<String, u64>>,
    file_errors: &BTreeMap<String, String>,
    file_digests: &BTreeMap<String, String>,
    conform_logs: &BTreeMap<String, String>,
    generator: &str,
    process_succeeded: bool,
    timed_out: bool,
    stdout_truncated: bool,
) -> CheckResult {
    let mut problems = Vec::new();
    let mut malformed = false;
    let mut complete = true;
    let mut runner_summaries = BTreeMap::<String, BattleSummary>::new();
    let mut pending: Option<(String, u64)> = None;
    for line in stdout.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if let Some(rest) = line.strip_prefix("shard ") {
            let Some((name, count)) = rest.split_once(": ") else {
                malformed = true;
                complete = false;
                problems.push(format!("malformed battle shard count {line:?}"));
                continue;
            };
            let Some(count) = count.strip_suffix(" cases").and_then(|count| count.parse::<u64>().ok()) else {
                malformed = true;
                complete = false;
                problems.push(format!("malformed battle shard count {line:?}"));
                continue;
            };
            if pending.replace((name.to_owned(), count)).is_some() {
                malformed = true;
                complete = false;
                problems.push("battle output reported a shard before the previous conformance summary".into());
            }
        } else if line.starts_with("conform: ") {
            let Some((name, printed_cases)) = pending.take() else {
                malformed = true;
                complete = false;
                problems.push("battle conformance summary had no preceding shard count".into());
                continue;
            };
            let Some(summary) = parse_battle_summary(line) else {
                malformed = true;
                complete = false;
                problems.push(format!("malformed battle conformance summary {line:?}"));
                continue;
            };
            if summary.cases != printed_cases {
                malformed = true;
                complete = false;
                problems.push(format!("battle shard {name} printed {printed_cases} cases but summary reported {}", summary.cases));
            }
            if runner_summaries.insert(name.clone(), summary).is_some() {
                malformed = true;
                complete = false;
                problems.push(format!("duplicate battle runner summary {name}"));
            }
        } else {
            malformed = true;
            complete = false;
            problems.push(format!("unexpected battle runner output {line:?}"));
        }
    }
    if pending.is_some() {
        complete = false;
        problems.push("battle output ended before the final conformance summary".into());
    }

    let expected_names: BTreeSet<_> = BATTLE_EXHAUSTIVE_SHARDS.iter().map(|(name, _)| (*name).to_owned()).collect();
    let runner_names: BTreeSet<_> = runner_summaries.keys().cloned().collect();
    let extra_runner_names: Vec<_> = runner_names.difference(&expected_names).cloned().collect();
    if !extra_runner_names.is_empty() {
        malformed = true;
        complete = false;
        problems.push(format!("unexpected battle runner shards {extra_runner_names:?}"));
    }
    for name in expected_names.difference(&runner_names) {
        complete = false;
        problems.push(format!("battle shard {name} has no runner summary"));
    }

    let mut completed_cases = 0_u64;
    let mut generated_cases = 0_u64;
    let mut expected_steps = 0_u64;
    let mut completed_steps = 0_u64;
    let mut observed_statuses = Vec::new();
    for (name, expected_count) in BATTLE_EXHAUSTIVE_SHARDS {
        if let Some(error) = file_errors.get(name) {
            malformed = true;
            complete = false;
            problems.push(format!("battle shard {name} generated file: {error}"));
        }
        let generated = file_cases.get(name);
        if let Some(generated) = generated {
            generated_cases += generated.len() as u64;
        }
        let log = conform_logs.get(name);
        let report = match log {
            Some(log) => match parse_battle_conform_log(log) {
                Ok(report) => Some(report),
                Err(error) => {
                    malformed = true;
                    complete = false;
                    problems.push(format!("battle shard {name} conformance log: {error}"));
                    None
                }
            },
            None => {
                complete = false;
                problems.push(format!("battle shard {name} has no retained per-case conformance log"));
                None
            }
        };
        let runner_summary = runner_summaries.get(name);
        if let (Some(report), Some(summary)) = (&report, runner_summary) {
            if report.summary != *summary {
                malformed = true;
                complete = false;
                problems.push(format!("battle shard {name} runner summary differs from its retained case log"));
            }
        }
        if let Some(summary) = runner_summary {
            if summary.cases != expected_count {
                malformed = true;
                complete = false;
                problems.push(format!("battle shard {name} expected {expected_count} cases, summary reported {}", summary.cases));
            }
        }
        match (generated, report.as_ref()) {
            (Some(generated), Some(report)) => {
                if generated.len() as u64 > expected_count || report.cases.len() as u64 > expected_count {
                    malformed = true;
                    complete = false;
                    problems.push(format!("battle shard {name} contains more than {expected_count} cases"));
                } else if generated.len() as u64 != expected_count {
                    complete = false;
                    problems.push(format!("battle shard {name} generated {} of {expected_count} expected cases", generated.len()));
                }
                let generated_ids: BTreeSet<_> = generated.keys().map(String::as_str).collect();
                let report_ids: BTreeSet<_> = report.cases.keys().map(String::as_str).collect();
                if report_ids.difference(&generated_ids).next().is_some() {
                    malformed = true;
                    complete = false;
                    problems.push(format!("battle shard {name} conformance log contains cases absent from its generated file"));
                }
                if generated_ids.difference(&report_ids).next().is_some() {
                    complete = false;
                    problems.push(format!("battle shard {name} is missing generated case results"));
                }
                for (id, step_count) in generated {
                    expected_steps += *step_count;
                    if let Some(outcome) = report.cases.get(id) {
                        observed_statuses.push(outcome.status);
                        if outcome.steps_requested != *step_count {
                            malformed = true;
                            complete = false;
                            problems.push(format!("battle case {id} requested {} steps, generated case has {step_count}", outcome.steps_requested));
                        }
                        completed_steps += outcome.steps_agreed.min(outcome.steps_requested);
                        if battle_case_completed(outcome, *step_count) {
                            completed_cases += 1;
                        } else {
                            complete = false;
                        }
                    }
                }
                if report.cases.len() as u64 != expected_count {
                    complete = false;
                    problems.push(format!("battle shard {name} recorded {} of {expected_count} case results", report.cases.len()));
                }
            }
            (None, _) => {
                complete = false;
                problems.push(format!("battle shard {name} has no generated case file"));
            }
            (_, None) => complete = false,
        }
        match file_digests.get(name) {
            Some(digest) => problems.push(format!("exhaustive-{name}.jsonl blake3 {digest}")),
            None => {
                complete = false;
                problems.push(format!("battle shard {name} has no generated case digest"));
            }
        }
    }
    if timed_out {
        complete = false;
        problems.push("battle exhaustive runner timed out".into());
    }
    if stdout_truncated {
        complete = false;
        problems.push("battle exhaustive runner output exceeded the capture limit".into());
    }
    let total_expected = BATTLE_EXHAUSTIVE_SHARDS.iter().map(|(_, count)| count).sum::<u64>();
    if completed_cases != total_expected || completed_steps != expected_steps {
        complete = false;
    }
    let bounded_status = if complete && !malformed {
        Status::Pass
    } else if malformed {
        Status::Fail
    } else {
        Status::Inconclusive
    };
    let case_conformance = status::aggregate(observed_statuses.iter().copied());
    let conformance_status = if malformed || !process_succeeded || case_conformance == Status::Fail {
        Status::Fail
    } else if !complete {
        Status::Inconclusive
    } else {
        case_conformance
    };
    let runner_status = if timed_out || stdout_truncated {
        Status::Inconclusive
    } else if process_succeeded {
        Status::Pass
    } else {
        Status::Fail
    };
    let mut details = vec![generator.to_owned()];
    details.push(format!(
        "completed {completed_cases} of {total_expected} cases and {completed_steps} of {expected_steps} requested steps across {generated_cases} generated cases"
    ));
    for (name, expected) in BATTLE_EXHAUSTIVE_SHARDS {
        if let Some(summary) = runner_summaries.get(name) {
            details.push(format!("{name}: {} cases, {}", summary.cases, summary.status.id()));
        }
        if let Some(digest) = file_digests.get(name) {
            details.push(format!("exhaustive-{name}.jsonl blake3 {digest}"));
        }
        if !file_cases.contains_key(name) && !file_errors.contains_key(name) {
            details.push(format!("expected generated batch of {expected} cases"));
        }
    }
    details.extend(problems);
    CheckResult::rows(vec![
        ItemResult {
            id: "battle-exhaustive/bounded-exhaustive".into(),
            evidence_class: EvidenceClass::BoundedExhaustive,
            status: bounded_status,
            details: details.clone(),
        },
        ItemResult {
            id: "battle-exhaustive/conformance".into(),
            evidence_class: EvidenceClass::Conformance,
            status: conformance_status,
            details: details.clone(),
        },
        ItemResult {
            id: "battle-exhaustive/runner".into(),
            evidence_class: EvidenceClass::CheckerRun,
            status: runner_status,
            details,
        },
    ])
}

fn battle_case_completed(outcome: &BattleCaseOutcome, generated_steps: u64) -> bool {
    if outcome.steps_requested != generated_steps
        || outcome.steps_agreed != generated_steps
        || outcome.note.is_some()
    {
        return false;
    }
    match outcome.status {
        Status::Pass => outcome.divergences == 0,
        Status::Fail => outcome.divergences > 0,
        _ => false,
    }
}

fn status_from_id(id: &str) -> Option<Status> {
    match id {
        "pass" => Some(Status::Pass),
        "fail" => Some(Status::Fail),
        "not-run" => Some(Status::NotRun),
        "inconclusive" => Some(Status::Inconclusive),
        "unsupported" => Some(Status::Unsupported),
        "not-applicable" => Some(Status::NotApplicable),
        _ => None,
    }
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
            evidence_class: EvidenceClass::Conformance,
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
                evidence_class: EvidenceClass::Conformance,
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
    small_state: bool,
    scratch: &mut ScratchDir,
) -> Result<CheckResult, String> {
    if profile != Profile::ReferenceV1 {
        return Ok(CheckResult::rows(vec![ItemResult {
            id: "information/profile".into(),
            evidence_class: EvidenceClass::Conformance,
            status: Status::Unsupported,
            details: vec![format!("information workflow has no {} implementation", profile.id())],
        }]));
    }
    let report_path = scratch.path().join(if small_state {
        "information-small-state.json"
    } else {
        "information.json"
    });
    let code = crate::ops::info::run_info(&crate::ops::info::Options {
        root: root.to_path_buf(),
        oracle: oracle.to_path_buf(),
        report: Some(report_path.clone()),
        only: None,
        small_state,
    });
    let report: Value = crate::dossier::load(&report_path)?;
    let cases = report
        .get("cases")
        .and_then(Value::as_array)
        .ok_or("information report has no cases")?;
    let prefix = if small_state { "information/small-state" } else { "information" };
    let mut rows = Vec::with_capacity(cases.len() + 2);
    if small_state {
        let profile_path = root.join("verification/corpus/paired/small-state.json");
        let finite_profile: Value = crate::dossier::load(&profile_path)?;
        let people = finite_profile["people"]
            .as_u64()
            .ok_or("small-state profile has no people bound")?;
        let secrets = finite_profile["secrets"]
            .as_array()
            .ok_or("small-state profile has no secrets")?;
        let expected_ids: BTreeSet<_> = secrets
            .iter()
            .map(|secret| secret.as_str().ok_or("small-state secret kind is not a string"))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .flat_map(|kind| {
                (0..people).flat_map(move |subject| {
                    (0..people).map(move |observer| {
                        format!("small-{kind}-of-{subject}-seen-by-{observer}")
                    })
                })
            })
            .collect();
        let expected = (secrets.len() as u64)
            .checked_mul(people)
            .and_then(|n| n.checked_mul(people))
            .ok_or("small-state case count overflows u64")?;
        let explored = cases.len() as u64;
        let (status, unique_ids, completed_comparisons) = small_state_completion(&cases, &expected_ids, expected)?;
        rows.push(ItemResult {
            id: "information/small-state/bounded-exhaustive".into(),
            evidence_class: EvidenceClass::BoundedExhaustive,
            status,
            details: vec![format!(
                "generator: run_small_state; secrets {}, subjects {}, observers {}; expected {expected}, explored {explored}, unique IDs {}, completed comparisons {completed_comparisons}; initial observation and decision only, no transition steps",
                secrets.len(), people, people, unique_ids,
            )],
        });
    }
    if cases.is_empty() {
        rows.push(ItemResult {
            id: format!("{prefix}/empty"),
            evidence_class: EvidenceClass::Conformance,
            status: Status::NotRun,
            details: vec!["information report contains no cases".into()],
        });
    }
    for case in cases {
        let id = case
            .get("id")
            .and_then(Value::as_str)
            .ok_or("information case is missing its identity")?;
        let status = information_case_status(case);
        let details = case
            .get("note")
            .and_then(Value::as_str)
            .filter(|note| !note.is_empty())
            .map(|note| vec![note.to_string()])
            .unwrap_or_default();
        rows.push(ItemResult {
            id: format!("{prefix}/{id}"),
            evidence_class: EvidenceClass::Conformance,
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
            id: format!("{prefix}/runner"),
            evidence_class: EvidenceClass::Conformance,
            status: Status::Fail,
            details: vec![format!("information command returned {code:?} with passing rows")],
        });
    }
    Ok(CheckResult::rows(rows))
}

fn small_state_completion(
    cases: &[Value],
    expected_ids: &BTreeSet<String>,
    expected_count: u64,
) -> Result<(Status, usize, usize), String> {
    let observed_ids: BTreeSet<_> = cases
        .iter()
        .map(|case| {
            case.get("id")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| "small-state case is missing its identity".to_string())
        })
        .collect::<Result<_, _>>()?;
    let exact_roster = cases.len() as u64 == expected_count
        && observed_ids.len() == cases.len()
        && &observed_ids == expected_ids;
    let compared_cases = cases
        .iter()
        .filter(|case| small_state_comparison_completed(case))
        .count();
    let status = if exact_roster && compared_cases == cases.len() {
        Status::Pass
    } else if exact_roster || ((cases.len() as u64) < expected_count && observed_ids.is_subset(expected_ids)) {
        Status::Inconclusive
    } else {
        Status::Fail
    };
    Ok((status, observed_ids.len(), compared_cases))
}

fn small_state_comparison_completed(case: &Value) -> bool {
    let comparison_result = matches!(
        case.get("expectation").and_then(Value::as_str),
        Some("agree" | "may-differ")
    ) && matches!(case.get("observed").and_then(Value::as_str), Some("equal" | "differs"));
    if !comparison_result {
        return false;
    }
    match case.get("status").and_then(Value::as_str) {
        Some("pass") => case.get("detector").is_some_and(Value::is_null),
        Some("fail") => matches!(
            case.get("detector").and_then(Value::as_str),
            Some("paired-view-differs" | "control-did-not-move")
        ),
        _ => false,
    }
}

fn information_case_status(case: &Value) -> Status {
    match case.get("status").and_then(Value::as_str) {
        Some("pass") if case.get("detector").is_some_and(Value::is_null) => Status::Pass,
        Some("observed-divergence") => Status::Inconclusive,
        Some("fail" | "integrity-failure") => Status::Fail,
        _ => Status::Unsupported,
    }
}

fn run_session_restore(evidence: &Path) -> Result<CheckResult, String> {
    let release = evidence.join("release/shipped");
    if !release.is_dir() {
        return Ok(CheckResult::rows(vec![ItemResult {
            id: "session-restore/accepted-release".into(),
            evidence_class: EvidenceClass::CheckerRun,
            status: Status::NotRun,
            details: vec![format!("{} is absent; restore requires the exact accepted shipped release", release.display())],
        }]));
    }
    let expected = crate::ops::session_restore::generate_corpus()
        .map_err(|error| format!("load session-restore corpus: {error}"))?;
    let report = crate::ops::session_restore::run_accepted_release_corpus(&release)
        .map_err(|error| format!("run accepted-release session restore: {error}"))?;
    let mut rows = Vec::with_capacity(expected.len() + 1);
    if report.evidence != crate::ops::session_restore::EvidenceKind::CheckerRun
        || report.lean_comparison != crate::ops::session_restore::LeanComparison::NotPerformed
        || !report.accepted_release_nonempty
    {
        rows.push(ItemResult {
            id: "session-restore/report-contract".into(),
            evidence_class: EvidenceClass::CheckerRun,
            status: Status::Fail,
            details: vec!["runner report changed its checker-run or accepted-release declaration".into()],
        });
    }
    if report.cases.len() != expected.len() {
        rows.push(ItemResult {
            id: "session-restore/corpus-completeness".into(),
            evidence_class: EvidenceClass::CheckerRun,
            status: Status::Fail,
            details: vec![format!("{} expected cases, {} reported", expected.len(), report.cases.len())],
        });
    }
    for (index, case) in report.cases.iter().enumerate() {
        let scenario = match case.case.scenario {
            crate::ops::session_restore::RestoreScenario::QueuedAct => "queued-act",
            crate::ops::session_restore::RestoreScenario::PlanExpiryRevocation => "plan-expiry-revocation",
            crate::ops::session_restore::RestoreScenario::SilentController => "silent-controller",
            crate::ops::session_restore::RestoreScenario::RetainedBattle => "retained-battle",
        };
        let identity = format!("seed-{}-{scenario}", case.case.seed);
        let identity_ok = expected.get(index) == Some(&case.case);
        rows.push(ItemResult {
            id: format!("session-restore/{identity}"),
            evidence_class: EvidenceClass::CheckerRun,
            status: if !identity_ok {
                Status::Fail
            } else if case.suffix_equal {
                Status::Pass
            } else {
                Status::Fail
            },
            details: if identity_ok && case.suffix_equal {
                vec!["native restore suffixes match; Lean comparison was not performed and random requests are unavailable through the public session API".into()]
            } else if !identity_ok {
                vec!["reported case identity differs from the generated fixed corpus".into()]
            } else {
                vec!["restored future suffix differs".into()]
            },
        });
    }
    if rows.is_empty() {
        rows.push(ItemResult {
            id: "session-restore/empty".into(),
            evidence_class: EvidenceClass::CheckerRun,
            status: Status::NotRun,
            details: vec!["fixed session-restore corpus has no cases".into()],
        });
    }
    Ok(CheckResult::rows(rows))
}

fn run_choice_privacy(root: &Path, scratch: &mut ScratchDir) -> Result<CheckResult, String> {
    let report_path = scratch.path().join("choice-privacy.json");
    let code = crate::ops::choice_privacy::run_choice_privacy(root, Some(&report_path));
    let report: Value = crate::dossier::load(&report_path)?;
    let cases = report
        .get("cases")
        .and_then(Value::as_array)
        .ok_or("choice-privacy report has no cases")?;
    let mut rows = Vec::with_capacity(cases.len() + 1);
    for case in cases {
        let id = case
            .get("id")
            .and_then(Value::as_str)
            .ok_or("choice-privacy case is missing its identity")?;
        let raw_status = case.get("status").and_then(Value::as_str);
        let status = match raw_status {
            Some("pass") if case.get("detector").is_some_and(Value::is_null) => Status::Pass,
            Some("fail" | "integrity-failure") => Status::Fail,
            _ => Status::Unsupported,
        };
        let details = case
            .get("observed")
            .and_then(Value::as_str)
            .map(|observed| vec![observed.to_string()])
            .unwrap_or_default();
        rows.push(ItemResult {
            id: format!("choice-privacy/{id}"),
            evidence_class: EvidenceClass::CheckerRun,
            status,
            details,
        });
    }
    if rows.is_empty() {
        rows.push(ItemResult {
            id: "choice-privacy/empty".into(),
            evidence_class: EvidenceClass::CheckerRun,
            status: Status::NotRun,
            details: vec!["choice-privacy report contains no cases".into()],
        });
    }
    if code != ExitCode::SUCCESS && rows.iter().all(|row| row.status == Status::Pass) {
        rows.push(ItemResult {
            id: "choice-privacy/runner".into(),
            evidence_class: EvidenceClass::CheckerRun,
            status: Status::Fail,
            details: vec![format!("choice-privacy runner returned {code:?} with passing rows")],
        });
    }
    Ok(CheckResult::rows(rows))
}

fn run_observation_traces(root: &Path) -> Result<CheckResult, String> {
    let report = crate::ops::observation_traces::check_observation_traces(root)?;
    let mut rows = Vec::new();
    let inf10 = &report["inf10"];
    let inf10_pass = report["schema"] == "a2-observation-traces-report/1"
        && report["status"] == "pass"
        && inf10["evidence_class"] == "checker-run"
        && inf10["equal_to_unread_baseline_before_and_after"] == true;
    rows.push(ItemResult {
        id: "observation-traces/INF-10".into(),
        evidence_class: EvidenceClass::CheckerRun,
        status: if inf10_pass { Status::Pass } else { Status::Fail },
        details: vec!["session observation and journal reads preserve world and session digests".into()],
    });
    let cases = report["cases"]
        .as_array()
        .ok_or("observation-traces report has no cases")?;
    let mut seen = BTreeMap::new();
    for case in cases {
        let id = case["id"]
            .as_str()
            .ok_or("observation-traces case is missing its identity")?;
        let passes = case["contract"] == "INF-12"
            && if case["authorized_wallet_disclosure"] == true {
                case["same_normalized_input_on_both_worlds"] == true
            } else {
                case["observation_equal_until_disclosure"] == true
                    && case["checkpoint_restore_exact_per_branch"] == true
            };
        if seen.insert(id.to_string(), ()).is_some() {
            rows.push(ItemResult {
                id: format!("observation-traces/{id}/duplicate"),
                evidence_class: EvidenceClass::CheckerRun,
                status: Status::Fail,
                details: vec!["duplicate report case identity".into()],
            });
        } else {
            rows.push(ItemResult {
                id: format!("observation-traces/{id}"),
                evidence_class: EvidenceClass::CheckerRun,
                status: if passes { Status::Pass } else { Status::Fail },
                details: vec!["bounded observation trace completed; no Lean comparison was performed".into()],
            });
        }
    }
    if cases.len() != 2 {
        rows.push(ItemResult {
            id: "observation-traces/corpus-completeness".into(),
            evidence_class: EvidenceClass::CheckerRun,
            status: Status::Fail,
            details: vec![format!("expected two INF-12 traces, found {}", cases.len())],
        });
    }
    let expected: BTreeSet<_> = [
        "stranger-through-action-restore-revocation",
        "holder-control-authorizes-wallet-disclosure",
    ]
    .into_iter()
    .collect();
    let observed: BTreeSet<_> = seen.keys().map(String::as_str).collect();
    if observed != expected {
        rows.push(ItemResult {
            id: "observation-traces/INF-12-completeness".into(),
            evidence_class: EvidenceClass::CheckerRun,
            status: Status::Fail,
            details: vec![format!("expected cases {expected:?}, found {observed:?}")],
        });
    }
    Ok(CheckResult::rows(rows))
}

fn run_content_read_audit(root: &Path) -> Result<CheckResult, String> {
    let report = crate::ops::info_content::check(root)?;
    let status = match report["status"].as_str() {
        Some("inconclusive") => Status::Inconclusive,
        Some("fail") => Status::Fail,
        _ => Status::Unsupported,
    };
    let details = [
        "unmapped_total_direct_content_expressions",
        "direct_battlepack_field_expressions",
    ]
    .into_iter()
    .filter_map(|field| report["counts"][field].as_u64().map(|count| format!("{field}: {count}")))
    .collect();
    Ok(CheckResult::rows(vec![ItemResult {
        id: "content-read-audit/INF-03".into(),
        evidence_class: EvidenceClass::CheckerRun,
        status,
        details,
    }]))
}

fn run_extraction_audit(
    root: &Path,
    evidence: &Path,
    scratch: &mut ScratchDir,
    guard: &ReapingGuard<'_>,
) -> Result<CheckResult, String> {
    let shipped_release = evidence.join("release/shipped");
    let (run_evidence, release_identity) = if shipped_release.is_dir() {
        let run_evidence = create_evidence_run_root(evidence, "extraction-audit")?;
        let release = copy_release_into_run(&shipped_release, &run_evidence)?;
        (run_evidence, Some(release))
    } else {
        (evidence.to_path_buf(), None)
    };
    let report_path = scratch.path().join(format!("extraction-audit-{}.json", next_scratch_id()));
    let mut command = Command::new(std::env::current_exe().map_err(|error| format!("locate workflow executable: {error}"))?);
    command.arg("extraction-audit").arg("--root").arg(root).arg("--report").arg(&report_path);
    if release_identity.is_some() {
        command.arg("--release").arg("release/shipped");
    }
    pin_evidence_env(&mut command, &run_evidence);
    let output = run_owned_command(&mut command, scratch, MAKE_TIMEOUT, guard)?;
    let report: Value = crate::dossier::load(&report_path)?;
    let raw_status = report
        .get("status")
        .and_then(Value::as_str)
        .ok_or("extraction audit report has no status")?;
    let report_status = status_from_id(raw_status)
        .ok_or_else(|| format!("extraction audit report has unknown status {raw_status:?}"))?;
    let output_status = parse_single_status_line(&output.captured_stdout, "release extraction: ")?;
    let exit_matches = output
        .exit
        .and_then(|status| status.code())
        .is_some_and(|code| code == i32::from(status::exit_code(report_status)));
    let status = if output.timed_out || output.stdout_truncated {
        Status::Inconclusive
    } else if !exit_matches || output_status != report_status || output.cleanup_error.is_some() {
        Status::Fail
    } else {
        report_status
    };
    let census = &report["census"];
    let mut details = vec![format!(
        "{} census rows, {} mapped modeled rows, {} findings; independent reader evidence was not collected",
        census["census_rows"].as_u64().unwrap_or_default(),
        census["mapped_modeled_rows"].as_u64().unwrap_or_default(),
        census["findings"].as_array().map_or(0, |findings| findings.len()),
    )];
    if let Some((release_id, manifest_digest)) = release_identity {
        details.push(format!("verified run copy release {release_id}, manifest {manifest_digest}; all payload bytes matched"));
        details.push(format!("run evidence root: {}", run_evidence.display()));
    }
    details.extend(output.details);
    Ok(CheckResult::rows(vec![ItemResult {
        id: "extraction-audit/release".into(),
        evidence_class: EvidenceClass::CheckerRun,
        status,
        details,
    }]))
}

fn run_settlement_tests(root: &Path, scratch: &mut ScratchDir, guard: &ReapingGuard<'_>) -> Result<CheckResult, String> {
    let output = run_owned_command(
        Command::new("cargo")
            .current_dir(root)
            .arg("test")
            .arg("--quiet")
            .arg("--manifest-path")
            .arg(root.join("verification/adapter/Cargo.toml"))
            .args([
                "--profile", "verif", "--bin", "a2-verification", "ops::settlement::tests", "--",
                "--format", "pretty", "--test-threads=1",
            ]),
        scratch,
        MAKE_TIMEOUT,
        guard,
    )?;
    let succeeded = output.exit.is_some_and(|status| status.success());
    let mut rows = settlement_test_rows(
        &output.captured_stdout,
        succeeded,
        output.timed_out,
        output.stdout_truncated,
    );
    if output.cleanup_error.is_some() {
        rows.push(ItemResult {
            id: "settlement/cleanup".into(),
            evidence_class: EvidenceClass::CheckerRun,
            status: Status::Fail,
            details: output.cleanup_error.into_iter().collect(),
        });
    }
    if let Some(runner) = rows.iter_mut().find(|row| row.id == "settlement/runner") {
        runner.details.extend(output.details);
    }
    Ok(CheckResult::rows(rows))
}

fn settlement_test_rows(
    stdout: &str,
    process_succeeded: bool,
    timed_out: bool,
    output_truncated: bool,
) -> Vec<ItemResult> {
    let mut observed = BTreeMap::new();
    let mut duplicates = BTreeSet::new();
    let mut malformed_records = false;
    let mut summaries = Vec::new();
    for line in stdout.lines() {
        let line = line.trim();
        if line.starts_with("test result:") {
            summaries.push(line);
            continue;
        }
        let Some(result) = line.strip_prefix("test ") else { continue };
        let Some((name, result)) = result.rsplit_once(" ... ") else {
            malformed_records = true;
            continue;
        };
        if observed.insert(name.to_string(), result.trim().to_string()).is_some() {
            duplicates.insert(name.to_string());
        }
    }
    let expected: BTreeSet<_> = SETTLEMENT_TESTS.iter().copied().collect();
    let actual: BTreeSet<_> = observed.keys().map(String::as_str).collect();
    let summary_ok = matches!(summaries.as_slice(), [summary] if settlement_summary_is_clean(summary));
    let identities_ok = actual == expected;
    let mut rows = SETTLEMENT_TESTS
        .iter()
        .map(|name| {
            let test_status = if duplicates.contains(*name) {
                Status::Fail
            } else {
                match observed.get(*name).map(String::as_str) {
                    Some("ok") => Status::Pass,
                    Some("ignored") | None => Status::NotRun,
                    Some(_) => Status::Fail,
                }
            };
            ItemResult {
                id: format!("settlement/{name}"),
                evidence_class: EvidenceClass::CheckerRun,
                status: test_status,
                details: Vec::new(),
            }
        })
        .collect::<Vec<_>>();
    for name in actual.difference(&expected) {
        rows.push(ItemResult {
            id: format!("settlement/unexpected/{name}"),
            evidence_class: EvidenceClass::CheckerRun,
            status: Status::Fail,
            details: vec!["test filter selected an unregistered settlement test".into()],
        });
    }
    let runner_status = if timed_out {
        Status::Inconclusive
    } else if process_succeeded
        && summary_ok
        && identities_ok
        && duplicates.is_empty()
        && !malformed_records
        && !output_truncated
    {
        Status::Pass
    } else {
        Status::Fail
    };
    let mut details = Vec::new();
    if !identities_ok {
        details.push(format!("expected tests {expected:?}, observed {actual:?}"));
    }
    if !summary_ok {
        details.push(format!(
            "cargo test must report exactly one clean summary for five passes and zero failures; found {} summaries",
            summaries.len()
        ));
    }
    if !duplicates.is_empty() {
        details.push(format!("duplicate named test records: {duplicates:?}"));
    }
    if malformed_records {
        details.push("cargo test output contains a malformed named test record".into());
    }
    if output_truncated {
        details.push("captured test output exceeded the workflow output bound".into());
    }
    if !process_succeeded && !timed_out {
        details.push("filtered settlement tests exited unsuccessfully".into());
    }
    rows.push(ItemResult {
        id: "settlement/runner".into(),
        evidence_class: EvidenceClass::CheckerRun,
        status: runner_status,
        details,
    });
    rows
}

fn settlement_summary_is_clean(line: &str) -> bool {
    let Some(summary) = line.strip_prefix("test result: ok. ") else { return false };
    let fields: Vec<_> = summary.split(';').map(str::trim).collect();
    matches!(fields.as_slice(), [passed, failed, ignored, measured, filtered, duration]
        if *passed == format!("{} passed", SETTLEMENT_TESTS.len())
            && *failed == "0 failed"
            && *ignored == "0 ignored"
            && measured.starts_with("0 measured")
            && filtered.ends_with("filtered out")
            && duration.starts_with("finished in ")
            && duration.ends_with('s'))
}

fn run_coverage(root: &Path) -> Result<CheckResult, String> {
    let mut rows = check_rows(crate::checks::coverage(root)?, "coverage", EvidenceClass::CheckerRun).rows;
    let surfaces_path = root.join("verification/surfaces.json");
    let surfaces: Value = crate::dossier::load(&surfaces_path)?;
    let (gaps, types, fields) = crate::ops::info_coverage::check(root, &surfaces)?;
    rows.push(ItemResult {
        id: "coverage/information-surfaces".into(),
        evidence_class: EvidenceClass::CheckerRun,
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
        evidence_class: EvidenceClass::CheckerRun,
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
    guard: &ReapingGuard<'_>,
) -> Result<CheckResult, String> {
    if !evidence.is_dir() {
        return Ok(CheckResult::rows(vec![ItemResult {
            id: "release-corpus/evidence-root".into(),
            evidence_class: EvidenceClass::CheckerRun,
            status: Status::NotRun,
            details: vec![format!("{} is absent", evidence.display())],
        }]));
    }
    let base = evidence.join("release/shipped");
    if !base.is_dir() {
        return Ok(CheckResult::rows(vec![ItemResult {
            id: "release-corpus/base-release".into(),
            evidence_class: EvidenceClass::CheckerRun,
            status: Status::NotRun,
            details: vec![format!("{} is absent; the release corpus needs an existing immutable base release", base.display())],
        }]));
    }
    let recipes_path = root.join("verification/corpus/releases/recipes.jsonl");
    let recipes = std::fs::read_to_string(&recipes_path)
        .map_err(|error| format!("{}: {error}", recipes_path.display()))?;
    let expected_recipes = release_recipe_ids(&recipes)?;
    let run_evidence = create_evidence_run_root(evidence, "release-corpus")?;
    let release_identity = copy_release_into_run(&base, &run_evidence)?;
    let executable = std::env::current_exe()
        .map_err(|error| format!("locate workflow executable: {error}"))?;
    let mut command = Command::new(executable);
    command
        .current_dir(root)
        .arg("release-corpus")
        .arg("--root")
        .arg(root)
        .arg("--oracle")
        .arg(oracle);
    pin_evidence_env(&mut command, &run_evidence);
    let output = run_owned_command(&mut command, scratch, MAKE_TIMEOUT, guard)?;
    let cases_path = run_evidence.join("release/corpus.cases.jsonl");
    let generated_cases = match std::fs::read_to_string(&cases_path) {
        Ok(text) if text.trim().is_empty() => BTreeMap::new(),
        Ok(text) => parse_battle_generated_cases(&text)
            .map_err(|error| format!("release corpus cases {}: {error}", cases_path.display()))?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => BTreeMap::new(),
        Err(error) => return Err(format!("{}: {error}", cases_path.display())),
    };
    let mut rows = release_corpus_rows(
        &output.captured_stdout,
        &expected_recipes,
        &generated_cases,
        output.exit.is_some_and(|status| status.success()),
        output.timed_out,
        output.stdout_truncated,
    );
    for row in &mut rows {
        row.details.push(format!("verified run copy release {}, manifest {}; all payload bytes matched", release_identity.0, release_identity.1));
        row.details.push(format!("run evidence root: {}", run_evidence.display()));
    }
    if output.cleanup_error.is_some() {
        rows.push(ItemResult {
            id: "release-corpus/process-cleanup".into(),
            evidence_class: EvidenceClass::CheckerRun,
            status: Status::Fail,
            details: output.cleanup_error.into_iter().collect(),
        });
    }
    if let Some(runner) = rows.iter_mut().find(|row| row.id == "release-corpus/runner") {
        runner.details.extend(output.details);
    }
    Ok(CheckResult::rows(rows))
}

fn release_recipe_ids(recipes: &str) -> Result<BTreeSet<String>, String> {
    let mut ids = BTreeSet::new();
    for (index, line) in recipes.lines().filter(|line| !line.trim().is_empty()).enumerate() {
        let recipe: Value = serde_json::from_str(line)
            .map_err(|error| format!("release recipe {}: {error}", index + 1))?;
        let id = recipe
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .ok_or_else(|| format!("release recipe {} has no identity", index + 1))?;
        if !ids.insert(id.to_owned()) {
            return Err(format!("release recipe file repeats identity {id}"));
        }
    }
    if ids.is_empty() {
        return Err("required release recipe file contains no recipes".into());
    }
    Ok(ids)
}

fn copy_release_into_run(source: &Path, run_evidence: &Path) -> Result<(String, String), String> {
    let original = crate::ops::release::inspect_directory(source)
        .map_err(|error| format!("inspect selected release {}: {error}", source.display()))?;
    let release_dir = run_evidence.join("release");
    std::fs::create_dir(&release_dir)
        .map_err(|error| format!("create private release evidence directory {}: {error}", release_dir.display()))?;
    let destination = release_dir.join("shipped");
    original
        .write_to(&destination)
        .map_err(|error| format!("copy verified release to {}: {error}", destination.display()))?;
    let copied = crate::ops::release::inspect_directory(&destination)
        .map_err(|error| format!("reinspect run release copy {}: {error}", destination.display()))?;
    let payloads_match = a2_release::PayloadRole::ALL
        .into_iter()
        .all(|role| original.payload_bytes(role) == copied.payload_bytes(role));
    if original.id() != copied.id()
        || original.manifest_digest() != copied.manifest_digest()
        || !payloads_match
    {
        return Err("verified release copy changed its identity, manifest, or payload bytes".into());
    }
    Ok((original.id().to_string(), original.manifest_digest().to_string()))
}

fn release_corpus_rows(
    stdout: &str,
    expected_recipes: &BTreeSet<String>,
    generated_cases: &BTreeMap<String, u64>,
    process_succeeded: bool,
    timed_out: bool,
    output_truncated: bool,
) -> Vec<ItemResult> {
    let mut outcomes = BTreeMap::<String, Status>::new();
    let mut outcome_details = BTreeMap::<String, Vec<String>>::new();
    let mut duplicate_outcomes = BTreeSet::new();
    let mut conform_lines = Vec::new();
    let mut summary = None;
    let mut summary_count = 0_u8;
    let mut malformed = false;
    let mut problems = Vec::new();
    for line in stdout.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if line.starts_with("release-corpus:") {
            summary_count = summary_count.saturating_add(1);
            if summary_count != 1 {
                malformed = true;
                problems.push("release corpus output has multiple summaries".into());
            }
            summary = parse_release_corpus_summary(line);
            if summary.is_none() {
                malformed = true;
                problems.push("release corpus output has a malformed summary".into());
            }
        } else if line.starts_with("ok ") || line.starts_with("WRONG ") {
            match parse_release_outcome(line) {
                Some((id, status, details)) => {
                    if outcomes.insert(id.clone(), status).is_some() {
                        duplicate_outcomes.insert(id.clone());
                        malformed = true;
                        problems.push(format!("release corpus output repeats recipe {id}"));
                    }
                    outcome_details.insert(id, details);
                }
                None => {
                    malformed = true;
                    problems.push(format!("malformed release corpus outcome {line:?}"));
                }
            }
        } else if line.starts_with("step ")
            || line.starts_with("conform: ")
            || line.split_once(char::is_whitespace).is_some_and(|(status, _)| status_from_id(status).is_some())
        {
            conform_lines.push(line.to_owned());
        } else {
            malformed = true;
            problems.push(format!("unexpected release corpus output {line:?}"));
        }
    }

    let observed_recipe_ids: BTreeSet<_> = outcomes.keys().cloned().collect();
    if observed_recipe_ids != *expected_recipes {
        let missing = expected_recipes.difference(&observed_recipe_ids).count();
        let unexpected = observed_recipe_ids.difference(expected_recipes).count();
        problems.push(format!("release recipe roster differs: {missing} missing and {unexpected} unexpected"));
    }
    let wrong = outcomes.values().filter(|status| **status == Status::Fail).count();
    if let Some((reported, reported_wrong)) = summary {
        if reported != expected_recipes.len() || reported_wrong != wrong {
            malformed = true;
            problems.push(format!(
                "release summary reports {reported} recipes and {reported_wrong} wrong answers; expected {} and {wrong}",
                expected_recipes.len()
            ));
        }
    } else {
        problems.push("release corpus output has no summary".into());
    }
    if generated_cases.is_empty()
        && outcomes.len() == expected_recipes.len()
        && outcomes.values().all(|status| *status == Status::Pass)
    {
        malformed = true;
        problems.push("all release answers passed but no conformance cases were generated".into());
    }
    for id in expected_recipes.difference(&observed_recipe_ids) {
        problems.push(format!("release recipe {id} has no result"));
    }
    for id in observed_recipe_ids.difference(expected_recipes) {
        malformed = true;
        problems.push(format!("unexpected release recipe {id}"));
    }

    let conform_report = if conform_lines.is_empty() {
        None
    } else {
        match parse_battle_conform_log(&conform_lines.join("\n")) {
            Ok(report) => Some(report),
            Err(error) => {
                malformed = true;
                problems.push(format!("release conformance output: {error}"));
                None
            }
        }
    };
    let generated_ids: BTreeSet<_> = generated_cases.keys().cloned().collect();
    let conform_ids: BTreeSet<_> = conform_report
        .as_ref()
        .map(|report| report.cases.keys().cloned().collect())
        .unwrap_or_default();
    if conform_ids != generated_ids && (!generated_cases.is_empty() || conform_report.is_some()) {
        let missing = generated_ids.difference(&conform_ids).count();
        let unexpected = conform_ids.difference(&generated_ids).count();
        problems.push(format!("release conformance roster differs: {missing} missing and {unexpected} unexpected cases"));
    }
    if let Some(report) = &conform_report {
        for (id, steps) in generated_cases {
            if let Some(outcome) = report.cases.get(id) {
                if outcome.steps_requested != *steps {
                    malformed = true;
                    problems.push(format!("release case {id} requested {} steps, generated case has {steps}", outcome.steps_requested));
                }
            }
        }
    }
    let complete_conformance = if generated_cases.is_empty() {
        conform_report
            .as_ref()
            .map_or(true, |report| report.summary.cases == 0 && report.cases.is_empty())
    } else {
        conform_report.as_ref().is_some_and(|report| {
            report.cases.len() == generated_cases.len()
                && conform_ids == generated_ids
                && generated_cases.iter().all(|(id, steps)| {
                    report
                        .cases
                        .get(id)
                        .is_some_and(|outcome| battle_case_completed(outcome, *steps))
                })
        })
    };
    if !complete_conformance {
        problems.push("release conformance did not report every generated case".into());
    }
    let reported_conformance_status = conform_report.as_ref().map(|report| report.summary.status);
    let conformance_status = if generated_cases.is_empty() {
        Status::NotRun
    } else if malformed || reported_conformance_status == Some(Status::Fail) {
        Status::Fail
    } else if !complete_conformance {
        match reported_conformance_status {
            Some(Status::Pass) | None => Status::Inconclusive,
            Some(status) => status,
        }
    } else {
        reported_conformance_status.unwrap_or(Status::Fail)
    };

    let mut rows: Vec<_> = expected_recipes
        .iter()
        .map(|id| ItemResult {
            id: format!("release-corpus/{id}"),
            evidence_class: EvidenceClass::CheckerRun,
            status: if duplicate_outcomes.contains(id) {
                Status::Fail
            } else {
                outcomes.get(id).copied().unwrap_or(Status::NotRun)
            },
            details: outcome_details.get(id).cloned().unwrap_or_default(),
        })
        .collect();
    rows.extend(observed_recipe_ids.difference(expected_recipes).map(|id| ItemResult {
        id: format!("release-corpus/unexpected/{id}"),
        evidence_class: EvidenceClass::CheckerRun,
        status: Status::Fail,
        details: vec!["runner reported a recipe outside the required corpus".into()],
    }));
    if let Some(report) = &conform_report {
        for (id, outcome) in &report.cases {
            let generated_steps = generated_cases.get(id).copied();
            rows.push(ItemResult {
                id: format!("release-corpus/conformance/{id}"),
                evidence_class: EvidenceClass::Conformance,
                status: match generated_steps {
                    None => Status::Fail,
                    Some(steps) if outcome.steps_requested != steps => Status::Fail,
                    Some(steps) if battle_case_completed(outcome, steps) => outcome.status,
                    Some(_) if outcome.status == Status::Pass => Status::Inconclusive,
                    Some(_) => outcome.status,
                },
                details: vec![format!("{} of {} requested steps", outcome.steps_agreed, outcome.steps_requested)],
            });
        }
        for id in generated_ids.difference(&conform_ids) {
            rows.push(ItemResult {
                id: format!("release-corpus/conformance/{id}"),
                evidence_class: EvidenceClass::Conformance,
                status: Status::NotRun,
                details: vec!["generated release case has no conformance result".into()],
            });
        }
    } else {
        for id in &generated_ids {
            rows.push(ItemResult {
                id: format!("release-corpus/conformance/{id}"),
                evidence_class: EvidenceClass::Conformance,
                status: Status::NotRun,
                details: vec!["generated release case has no conformance result".into()],
            });
        }
    }
    rows.push(ItemResult {
        id: "release-corpus/conformance".into(),
        evidence_class: EvidenceClass::Conformance,
        status: conformance_status,
        details: conform_report
            .as_ref()
            .map(|report| vec![format!("{} cases, {}", report.summary.cases, report.summary.status.id())])
            .unwrap_or_else(|| vec!["no release recipe produced conformance cases".into()]),
    });
    let all_cases_pass = outcomes.len() == expected_recipes.len()
        && outcomes.values().all(|status| *status == Status::Pass)
        && conformance_status == Status::Pass;
    let exit_matches = process_succeeded == all_cases_pass;
    let runner_status = if timed_out || output_truncated {
        Status::Inconclusive
    } else if malformed || summary.is_none() || !exit_matches {
        Status::Fail
    } else {
        Status::Pass
    };
    if timed_out {
        problems.push("release corpus runner timed out".into());
    }
    if output_truncated {
        problems.push("release corpus output exceeded the capture limit".into());
    }
    if !exit_matches {
        problems.push(format!("release process success={process_succeeded} disagrees with all-passing report={all_cases_pass}"));
    }
    rows.push(ItemResult {
        id: "release-corpus/runner".into(),
        evidence_class: EvidenceClass::CheckerRun,
        status: runner_status,
        details: problems,
    });
    rows
}

fn parse_release_outcome(line: &str) -> Option<(String, Status, Vec<String>)> {
    let fields: Vec<_> = line.split_whitespace().collect();
    match fields.as_slice() {
        ["ok", id, "production", _, "reader", _] if !id.is_empty() => {
            Some(((*id).into(), Status::Pass, Vec::new()))
        }
        ["WRONG", id, "production", _, "(expected", _, "reader", _, "(expected", _]
            if !id.is_empty() => Some(((*id).into(), Status::Fail, vec![line.into()])),
        _ => None,
    }
}

fn parse_release_corpus_summary(line: &str) -> Option<(usize, usize)> {
    let rest = line.strip_prefix("release-corpus: ")?;
    let (recipes, rest) = rest.split_once(" recipes, ")?;
    Some((
        recipes.parse().ok()?,
        rest.strip_suffix(" answered otherwise than written")?.parse().ok()?,
    ))
}

fn parse_single_status_line(stdout: &str, prefix: &str) -> Result<Status, String> {
    let lines: Vec<_> = stdout.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
    let [line] = lines.as_slice() else {
        return Err(format!("expected one status line, found {}", lines.len()));
    };
    status_from_id(line.strip_prefix(prefix).ok_or("unexpected status output")?)
        .ok_or_else(|| format!("unknown status output {line:?}"))
}

fn run_release(
    request: workflow::ReleaseRequest,
    nomination: &Path,
    guard: &ReapingGuard<'_>,
) -> Result<Status, String> {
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
        .ok_or("nomination is missing the required case-map input")?;
    require_regular_file(&map.path, "case-map input")?;
    let case_map: Value = crate::dossier::load(&map.path)
        .map_err(|error| format!("independent case-map nomination: {error}"))?;
    if case_map.get("profile").and_then(Value::as_str) != Some(request.profile().id()) {
        return Err("--profile differs from the independently nominated case-map profile".into());
    }
    let manifest = crate::dossier::create(&expected, request.evidence(), guard)?;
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
    guard: &ReapingGuard<'_>,
) -> Result<Status, String> {
    require_regular_file(nomination, "NOMINATION")?;
    let expected: crate::dossier::Request = crate::dossier::load(nomination)?;
    validate_dossier_schema(&expected.schema)?;
    let evidence = require_directory(request.evidence(), "EVIDENCE")?;
    require_independent_nomination(nomination, &evidence)?;
    let output = validate_new_output(output, &evidence, &expected)?;
    let manifest = evidence.join("verification.json");
    let decision = crate::reproduce::reproduce(&manifest, &expected, &output, guard)?;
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
    validate_dossier_schema(&expected.schema)?;
    if expected.release.path != request.release() {
        return Err("--release path differs from the independently nominated release input".into());
    }
    let engine = expected
        .inputs
        .get("executable")
        .ok_or("nomination is missing the required executable input")?;
    if engine.path != request.engine() {
        return Err("--engine path differs from the independently nominated executable input".into());
    }
    if !expected.inputs.contains_key("case-map") {
        return Err("nomination is missing the required case-map input".into());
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

fn validate_dossier_schema(actual: &str) -> Result<(), String> {
    if actual != crate::dossier::SCHEMA {
        return Err(format!(
            "unsupported dossier nomination schema {actual}; expected {}",
            crate::dossier::SCHEMA
        ));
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

fn selected_evidence_root(path: &Path) -> Result<PathBuf, String> {
    if !path.is_absolute() {
        return Err(format!("--evidence must be absolute: {}", path.display()));
    }
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
            Err(format!("--evidence is not a real directory: {}", path.display()))
        }
        Ok(_) => path
            .canonicalize()
            .map_err(|error| format!("cannot resolve --evidence {}: {error}", path.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let parent = path
                .parent()
                .ok_or_else(|| format!("--evidence has no parent: {}", path.display()))?
                .canonicalize()
                .map_err(|error| format!("--evidence parent {}: {error}", path.display()))?;
            let name = path
                .file_name()
                .ok_or_else(|| format!("--evidence has no final path component: {}", path.display()))?;
            Ok(parent.join(name))
        }
        Err(error) => Err(format!("inspect --evidence {}: {error}", path.display())),
    }
}

fn pin_evidence_env(command: &mut Command, evidence: &Path) {
    command
        .env("A2_EVIDENCE", evidence)
        .env("A2_EVIDENCE_ROOT", evidence);
}

fn create_evidence_run_root(evidence: &Path, label: &str) -> Result<PathBuf, String> {
    if !evidence.is_absolute() {
        return Err(format!("evidence root must be absolute: {}", evidence.display()));
    }
    match std::fs::symlink_metadata(evidence) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
            return Err(format!("evidence root is not a real directory: {}", evidence.display()));
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            std::fs::create_dir(evidence)
                .map_err(|error| format!("create evidence root {}: {error}", evidence.display()))?;
        }
        Err(error) => return Err(format!("inspect evidence root {}: {error}", evidence.display())),
    }
    let evidence = evidence
        .canonicalize()
        .map_err(|error| format!("resolve evidence root: {error}"))?;
    for _ in 0..16 {
        let run = evidence.join(format!(
            "workflow-{label}-{}-{}",
            std::process::id(),
            next_scratch_id()
        ));
        match std::fs::create_dir(&run) {
            Ok(()) => return run.canonicalize().map_err(|error| format!("resolve run evidence root {}: {error}", run.display())),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(format!("create run evidence root {}: {error}", run.display())),
        }
    }
    Err("could not allocate a unique workflow evidence directory".into())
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

struct CommandOutput {
    exit: Option<ExitStatus>,
    timed_out: bool,
    cleanup_error: Option<String>,
    details: Vec<String>,
    captured_stdout: String,
    stdout_truncated: bool,
}

struct ChildOwner<'invocation> {
    child: Option<Child>,
    group: ReservedChildGroup<'invocation>,
    guard: ReapingGuard<'invocation>,
    direct_child_reaped: bool,
    cleanup_result: Option<Result<(), String>>,
}

impl<'invocation> ChildOwner<'invocation> {
    fn new(child: Child, group: ReservedChildGroup<'invocation>, guard: ReapingGuard<'invocation>) -> Self {
        Self {
            child: Some(child),
            group,
            guard,
            direct_child_reaped: false,
            cleanup_result: None,
        }
    }

    fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>> {
        let Some(child) = self.child.as_mut() else {
            return Err(std::io::Error::other("workflow command child ownership was transferred"));
        };
        match child.try_wait() {
            Ok(Some(status)) => {
                self.direct_child_reaped = true;
                Ok(Some(status))
            }
            Ok(None) => Ok(None),
            Err(error) => {
                self.retain_unwaitable_member();
                Err(error)
            }
        }
    }

    fn cleanup(&mut self) -> Result<(), String> {
        if let Some(result) = &self.cleanup_result {
            return result.clone();
        }

        let result = self.cleanup_once();
        if let Err(error) = &result {
            self.guard.record_cleanup_failure(error);
        }
        self.cleanup_result = Some(result.clone());
        result
    }

    fn cleanup_once(&mut self) -> Result<(), String> {
        let mut errors = Vec::new();
        if let Err(error) = self.group.terminate() {
            errors.push(format!("process-group cleanup: {}", error.diagnostic()));
        }

        if self.direct_child_reaped {
            self.child.take();
        } else if let Some(mut child) = self.child.take() {
            match wait_for_direct_child(&mut child) {
                Ok(()) => self.direct_child_reaped = true,
                Err(DirectChildWaitFailure::Deadline) => {
                    self.guard.retain_member(child, "workflow command child");
                    errors.push("workflow command child reap timed out; retained for invocation shutdown".into());
                }
                Err(DirectChildWaitFailure::Ownership(error)) => {
                    self.guard.retain_unwaitable_member(child, "workflow command child");
                    errors.push(format!("workflow command child wait failed: {error}; retained for invocation shutdown"));
                }
            }
        }

        if errors.is_empty() { Ok(()) } else { Err(errors.join("; ")) }
    }

    fn retain_unwaitable_member(&mut self) {
        if let Some(child) = self.child.take() {
            self.guard.retain_unwaitable_member(child, "workflow command child");
        }
    }
}

enum DirectChildWaitFailure {
    Deadline,
    Ownership(std::io::Error),
}

fn wait_for_direct_child(child: &mut Child) -> Result<(), DirectChildWaitFailure> {
    let deadline = Instant::now() + DIRECT_CHILD_REAP_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return Ok(()),
            Ok(None) if Instant::now() < deadline => std::thread::yield_now(),
            Ok(None) => return Err(DirectChildWaitFailure::Deadline),
            Err(error) => return Err(DirectChildWaitFailure::Ownership(error)),
        }
    }
}

impl Drop for ChildOwner<'_> {
    fn drop(&mut self) {
        if self.cleanup_result.is_none() {
            if let Err(error) = self.cleanup() {
                eprintln!("workflow cleanup: {error}");
            }
        }
    }
}

fn run_owned_command(
    command: &mut Command,
    scratch: &mut ScratchDir,
    timeout: Duration,
    guard: &ReapingGuard<'_>,
) -> Result<CommandOutput, String> {
    guard.ensure_active()?;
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
    let mut group = guard
        .spawn_anchor()
        .map_err(|error| format!("reserve workflow command process group: {}", error.diagnostic()))?;
    let child = match group.spawn_member(command) {
        Ok(child) => child,
        Err(error) => {
            let primary = format!("start workflow command: {}", error.diagnostic());
            return Err(match group.terminate() {
                Ok(()) => primary,
                Err(cleanup) => {
                    let diagnostic = format!("process-group cleanup failed: {}", cleanup.diagnostic());
                    guard.record_cleanup_failure(&diagnostic);
                    format!("{primary}; {diagnostic}")
                }
            });
        }
    };
    let mut owner = ChildOwner::new(child, group, guard.clone());
    let deadline = Instant::now() + timeout;
    let mut exit = None;
    let mut timed_out = false;
    let mut wait_error = None;
    loop {
        match owner.try_wait() {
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
    let (captured_stdout, stdout_truncated) = read_bounded_output(&stdout_path)?;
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
        captured_stdout,
        stdout_truncated,
    })
}

fn read_bounded_output(path: &Path) -> Result<(String, bool), String> {
    let size = std::fs::metadata(path)
        .map_err(|error| format!("inspect {}: {error}", path.display()))?
        .len();
    let file = std::fs::File::open(path)
        .map_err(|error| format!("open {}: {error}", path.display()))?;
    let mut bytes = Vec::new();
    file.take(COMMAND_OUTPUT_LIMIT)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("read {}: {error}", path.display()))?;
    Ok((String::from_utf8_lossy(&bytes).into_owned(), size > COMMAND_OUTPUT_LIMIT))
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

    #[cfg(target_os = "linux")]
    fn exhaustive_prerequisite_fixture() -> (ScratchDir, PathBuf, PathBuf, PathBuf) {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap();
        let scratch = ScratchDir::new(&repo).unwrap().unwrap();
        let root = scratch.path().join("repository");
        let adapter = root.join("verification/adapter/target/verif/a2-verification");
        let oracle = root.join("verification/lean/.lake/build/bin/oracle");
        std::fs::create_dir_all(adapter.parent().unwrap()).unwrap();
        std::fs::create_dir_all(oracle.parent().unwrap()).unwrap();
        std::fs::write(&adapter, b"previous adapter image").unwrap();
        std::fs::write(&oracle, b"oracle image").unwrap();
        let root = root.canonicalize().unwrap();
        (scratch, root, adapter, oracle)
    }

    #[cfg(target_os = "linux")]
    fn replace_file_atomically(path: &Path, contents: &[u8]) {
        let mut replacement_name = path.file_name().unwrap().to_os_string();
        replacement_name.push(".replacement");
        let replacement = path.with_file_name(replacement_name);
        std::fs::write(&replacement, contents).unwrap();
        std::fs::rename(replacement, path).unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn exhaustive_prerequisite_accepts_same_bytes_after_standard_path_replacement() {
        let (mut scratch, root, adapter, oracle) = exhaustive_prerequisite_fixture();
        let executing_bytes = std::fs::read(std::env::current_exe().unwrap()).unwrap();

        replace_file_atomically(&adapter, &executing_bytes);

        assert_eq!(exhaustive_prerequisite_error(&root, &oracle), None);
        scratch.cleanup().unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn exhaustive_prerequisite_rejects_different_standard_adapter_bytes() {
        let (mut scratch, root, adapter, oracle) = exhaustive_prerequisite_fixture();

        replace_file_atomically(&adapter, b"different adapter image");

        let reason = exhaustive_prerequisite_error(&root, &oracle).unwrap();
        assert!(reason.contains("standard adapter executable bytes differ"), "{reason}");
        scratch.cleanup().unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn exhaustive_prerequisite_rejects_symlinked_standard_adapter() {
        use std::os::unix::fs::symlink;

        let (mut scratch, root, adapter, oracle) = exhaustive_prerequisite_fixture();
        let executing = std::env::current_exe().unwrap();
        std::fs::remove_file(&adapter).unwrap();
        symlink(executing, &adapter).unwrap();

        let reason = exhaustive_prerequisite_error(&root, &oracle).unwrap();
        assert!(reason.contains("standard adapter is not a regular file"), "{reason}");
        scratch.cleanup().unwrap();
    }

    #[test]
    fn full_checks_keep_failed_rows_without_dispatch_after_cleanup_failure() {
        let mut invocation = InvocationOwner::new(DIRECT_CHILD_REAP_TIMEOUT);
        let guard = ReapingGuard::test_guard(&invocation);
        guard.record_cleanup_failure("prior child cleanup failed");
        let mut dispatched = 0;

        let report = workflow::run_full(Profile::ReferenceV1, |_, _| {
            run_full_check_with_guard(&guard, || {
                dispatched += 1;
                Ok(CheckResult::status(Status::Pass))
            })
        });

        assert_eq!(dispatched, 0);
        assert_eq!(report.checks.len(), FullCheck::ALL.len());
        assert_eq!(report.status, Status::Fail);
        assert!(report.checks.iter().all(|check| check.status == Status::Fail));
        assert!(report.checks.iter().all(|check| {
            check.rows.len() == 1 && check.rows[0].status == Status::Fail
        }));

        drop(guard);
        assert!(invocation.shutdown().unwrap_err().contains("prior child cleanup failed"));
    }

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
    fn full_workflow_uses_and_pins_the_selected_evidence_root() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap();
        let mut scratch = ScratchDir::new(&root).unwrap().unwrap();
        let requested = scratch.path().join("evidence");
        std::fs::create_dir(&requested).unwrap();
        let selected = selected_evidence_root(&requested).unwrap();
        assert_eq!(selected, requested.canonicalize().unwrap());

        let mut child = Command::new("true");
        pin_evidence_env(&mut child, &selected);
        for key in ["A2_EVIDENCE", "A2_EVIDENCE_ROOT"] {
            assert!(child.get_envs().any(|(name, value)| {
                name == std::ffi::OsStr::new(key) && value == Some(selected.as_os_str())
            }));
        }

        let not_yet_created = scratch.path().join("future-evidence");
        assert_eq!(selected_evidence_root(&not_yet_created).unwrap(), not_yet_created);
        scratch.cleanup().unwrap();
    }

    #[test]
    fn exhaustive_runs_get_distinct_retained_evidence_roots() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap();
        let mut scratch = ScratchDir::new(&root).unwrap().unwrap();
        let evidence = scratch.path().join("evidence");
        let first = create_evidence_run_root(&evidence, "foundation-exhaustive").unwrap();
        std::fs::write(first.join("prior-run.txt"), "retained").unwrap();
        let second = create_evidence_run_root(&evidence, "foundation-exhaustive").unwrap();
        assert_ne!(first, second);
        assert!(first.starts_with(&evidence));
        assert!(second.starts_with(&evidence));
        assert_eq!(std::fs::read_to_string(first.join("prior-run.txt")).unwrap(), "retained");

        let mut child = Command::new("true");
        pin_evidence_env(&mut child, &second);
        for key in ["A2_EVIDENCE", "A2_EVIDENCE_ROOT"] {
            assert!(child.get_envs().any(|(name, value)| {
                name == std::ffi::OsStr::new(key) && value == Some(second.as_os_str())
            }));
        }
        scratch.cleanup().unwrap();
    }

    #[test]
    fn release_corpus_report_requires_exact_recipe_and_conformance_rosters() {
        let expected_recipes = ["recipe-a".to_owned()].into_iter().collect();
        let generated_cases = [("rel-recipe-a".to_owned(), 0)].into_iter().collect();
        let stdout = concat!(
            "ok       recipe-a production applied reader applied\n",
            "pass rel-recipe-a (0 of 0 steps)\n",
            "conform: pass (1 cases, mode trace)\n",
            "release-corpus: 1 recipes, 0 answered otherwise than written\n",
        );
        let rows = release_corpus_rows(stdout, &expected_recipes, &generated_cases, true, false, false);
        assert_eq!(rows.iter().find(|row| row.id == "release-corpus/recipe-a").unwrap().status, Status::Pass);
        assert_eq!(rows.iter().find(|row| row.id == "release-corpus/conformance").unwrap().status, Status::Pass);
        assert_eq!(rows.iter().find(|row| row.id == "release-corpus/runner").unwrap().status, Status::Pass);

        let empty_cases = release_corpus_rows(
            "ok       recipe-a production applied reader applied\nrelease-corpus: 1 recipes, 0 answered otherwise than written\n",
            &expected_recipes,
            &BTreeMap::new(),
            true,
            false,
            false,
        );
        assert_eq!(empty_cases.iter().find(|row| row.id == "release-corpus/conformance").unwrap().status, Status::NotRun);

        let duplicate = release_corpus_rows(
            &format!("{stdout}release-corpus: 1 recipes, 0 answered otherwise than written\n"),
            &expected_recipes,
            &generated_cases,
            true,
            false,
            false,
        );
        assert_eq!(duplicate.iter().find(|row| row.id == "release-corpus/runner").unwrap().status, Status::Fail);
    }

    #[test]
    fn release_conformance_does_not_credit_unagreed_steps_or_failed_initialization() {
        let expected_recipes = ["recipe-init".to_owned(), "recipe-steps".to_owned()]
            .into_iter()
            .collect();
        let generated_cases = [
            ("rel-recipe-init".to_owned(), 0),
            ("rel-recipe-steps".to_owned(), 2),
        ]
        .into_iter()
        .collect();
        let stdout = concat!(
            "ok       recipe-init production applied reader applied\n",
            "ok       recipe-steps production applied reader applied\n",
            "pass rel-recipe-steps (0 of 2 steps)\n",
            "pass rel-recipe-init (0 of 0 steps) cannot start the model: Io(missing)\n",
            "conform: pass (2 cases, mode trace)\n",
            "release-corpus: 2 recipes, 0 answered otherwise than written\n",
        );
        let rows = release_corpus_rows(stdout, &expected_recipes, &generated_cases, true, false, false);
        assert_eq!(
            rows.iter().find(|row| row.id == "release-corpus/conformance").unwrap().status,
            Status::Inconclusive,
        );
        assert_eq!(
            rows.iter().find(|row| row.id == "release-corpus/conformance/rel-recipe-steps").unwrap().status,
            Status::Inconclusive,
        );
        assert_eq!(
            rows.iter().find(|row| row.id == "release-corpus/conformance/rel-recipe-init").unwrap().status,
            Status::Inconclusive,
        );
        assert_eq!(rows.iter().find(|row| row.id == "release-corpus/runner").unwrap().status, Status::Fail);
    }

    #[test]
    fn invalid_release_source_is_rejected_before_creating_a_copy() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap();
        let mut scratch = ScratchDir::new(&root).unwrap().unwrap();
        let source = scratch.path().join("source");
        std::fs::create_dir(&source).unwrap();
        let run_evidence = scratch.path().join("run");
        std::fs::create_dir(&run_evidence).unwrap();
        assert!(copy_release_into_run(&source, &run_evidence).is_err());
        assert!(!run_evidence.join("release").exists());
        scratch.cleanup().unwrap();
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
    fn contract_evidence_rows_keep_their_registered_classes() {
        let report = check_contract_rows(vec![
            crate::checks::Requirement {
                name: "evidence/TIM-01/model-proof".into(),
                status: Status::Pass,
                details: Vec::new(),
            },
            crate::checks::Requirement {
                name: "evidence/TIM-01/conformance".into(),
                status: Status::NotRun,
                details: Vec::new(),
            },
        ])
        .unwrap();
        assert_eq!(report.rows[0].evidence_class, EvidenceClass::ModelProof);
        assert_eq!(report.rows[1].evidence_class, EvidenceClass::Conformance);
    }

    #[test]
    fn full_matrix_summary_keeps_unexecuted_pairs_not_run() {
        let rows: Vec<_> = (1..=50)
            .map(|number| ItemResult {
                id: format!("matrix/A{number:02}"),
                evidence_class: EvidenceClass::CheckerRun,
                status: Status::NotRun,
                details: Vec::new(),
            })
            .collect();
        let summary = matrix_pair_summary(&rows);
        assert_eq!(summary.status, Status::NotRun);
        assert!(summary.details.iter().any(|detail| detail.contains("no retained full 50-pair execution report")));

        let mut partial = rows;
        partial.pop();
        assert_eq!(matrix_pair_summary(&partial).status, Status::Fail);
    }

    #[test]
    fn foundation_exhaustive_requires_all_unique_shards_and_exact_case_total() {
        let manifest_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../corpus/foundation/manifest.json");
        let manifest: Value = crate::dossier::load(&manifest_path).unwrap();
        let expected = manifest.pointer("/results/total_exhaustive_cases").unwrap().as_u64().unwrap();
        let mut shards = String::new();
        let mut log = String::new();
        for (id, cases) in synthetic_foundation_shards() {
            shards.push_str(&id);
            shards.push('\n');
            log.push_str(&format!("{id} :: compare: {cases} cases, 0 mismatches, oracle exit 0\n"));
        }
        let rows = foundation_exhaustive_rows(
            &shards,
            &log,
            &format!("shards run: {FOUNDATION_EXHAUSTIVE_SHARDS}\n"),
            "synthetic generators".into(),
            expected,
            true,
            false,
            false,
        );
        assert_eq!(rows.rows[0].evidence_class, EvidenceClass::BoundedExhaustive);
        assert_eq!(rows.rows[0].status, Status::Pass);
        assert_eq!(rows.rows[1].evidence_class, EvidenceClass::Conformance);
        assert_eq!(rows.rows[1].status, Status::Pass);
        assert_eq!(rows.rows[2].evidence_class, EvidenceClass::CheckerRun);
        assert_eq!(rows.rows[2].status, Status::Pass);

        let duplicate = foundation_exhaustive_rows(
            "same\nsame\n",
            "same :: compare: 1 cases, 0 mismatches, oracle exit 0\n",
            "shards run: 2\n",
            "synthetic generators".into(),
            1,
            true,
            false,
            false,
        );
        assert_eq!(duplicate.rows[0].status, Status::Fail);
        assert_eq!(duplicate.rows[1].status, Status::Fail);
    }

    fn synthetic_foundation_shards() -> Vec<(String, u64)> {
        let mut shards = Vec::new();
        for a in -128..=127 {
            shards.push((format!("E-i8-mul-div-family i8-shard {a}"), 196_608));
        }
        for a in -128..=127 {
            shards.push((format!("E-i8-mul-div-wide-u64 u64-shard {a}"), 65_536));
        }
        for hi in 0..=255 {
            shards.push((format!("E-i16-axes-mul-div i16-shard {hi}"), 21_504));
        }
        for (name, cases) in [
            ("u8-ceil-div", 131_072),
            ("scaled-grid", 136_565),
            ("decoders", 147_458),
            ("score-edges", 225),
            ("range-spans", 65_568),
            ("key-sweep", 27_648),
            ("fixed-vec", 1_125),
        ] {
            shards.push((format!("E-{name} single {name}"), cases));
        }
        for n in [2, 3] {
            for x in -4..=3 {
                let remaining = (4 - x) as u64;
                let cases = if n == 2 {
                    remaining * 81 * 13
                } else {
                    remaining * (remaining - 1) / 2 * 729 * 13
                };
                shards.push((format!("E-curve-small curve-shard {n} {x}"), cases));
            }
        }
        for minute in [0_u64, 1, 4_294_967_294, 4_294_967_295] {
            shards.push((format!("E-time-fine-clock time-shard {minute}"), 458_752));
        }
        shards
    }

    #[test]
    fn foundation_exhaustive_rejects_arbitrary_shards_that_claim_the_manifest_total() {
        let manifest_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../corpus/foundation/manifest.json");
        let manifest: Value = crate::dossier::load(&manifest_path).unwrap();
        let expected = manifest.pointer("/results/total_exhaustive_cases").unwrap().as_u64().unwrap();
        let mut shards = String::new();
        let mut log = String::new();
        for index in 0..FOUNDATION_EXHAUSTIVE_SHARDS {
            let id = format!("recipe shard-{index}");
            let cases = if index == 0 { expected } else { 0 };
            shards.push_str(&id);
            shards.push('\n');
            log.push_str(&format!("{id} :: compare: {cases} cases, 0 mismatches, oracle exit 0\n"));
        }
        let rows = foundation_exhaustive_rows(
            &shards,
            &log,
            &format!("shards run: {FOUNDATION_EXHAUSTIVE_SHARDS}\n"),
            "synthetic generators".into(),
            expected,
            true,
            false,
            false,
        );
        assert_eq!(rows.rows[0].status, Status::Fail);
        assert_eq!(rows.rows[1].status, Status::Fail);
    }

    #[test]
    fn foundation_exhaustive_rejects_per_shard_count_redistribution() {
        let manifest_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../corpus/foundation/manifest.json");
        let manifest: Value = crate::dossier::load(&manifest_path).unwrap();
        let expected = manifest.pointer("/results/total_exhaustive_cases").unwrap().as_u64().unwrap();
        let mut shards = String::new();
        let mut log = String::new();
        for (index, (id, mut cases)) in synthetic_foundation_shards().into_iter().enumerate() {
            if index == 0 {
                cases += 1;
            } else if index == 1 {
                cases -= 1;
            }
            shards.push_str(&id);
            shards.push('\n');
            log.push_str(&format!("{id} :: compare: {cases} cases, 0 mismatches, oracle exit 0\n"));
        }
        let rows = foundation_exhaustive_rows(
            &shards,
            &log,
            &format!("shards run: {FOUNDATION_EXHAUSTIVE_SHARDS}\n"),
            "synthetic generators".into(),
            expected,
            true,
            false,
            false,
        );
        assert_eq!(rows.rows[0].status, Status::Fail);
        assert_eq!(rows.rows[1].status, Status::Fail);
    }

    #[test]
    fn foundation_exhaustive_keeps_partial_and_mismatching_runs_distinct() {
        let mut shards = String::new();
        let mut log = String::new();
        let expected_shards = synthetic_foundation_shards();
        for (index, (id, cases)) in expected_shards.iter().enumerate() {
            shards.push_str(&id);
            shards.push('\n');
            if index + 1 != expected_shards.len() {
                log.push_str(&format!("{id} :: compare: {cases} cases, 0 mismatches, oracle exit 0\n"));
            }
        }
        let partial = foundation_exhaustive_rows(
            &shards,
            &log,
            &format!("shards run: {FOUNDATION_EXHAUSTIVE_SHARDS}\n"),
            "synthetic generators".into(),
            expected_shards.iter().map(|(_, cases)| cases).sum(),
            false,
            true,
            false,
        );
        assert_eq!(partial.rows[0].status, Status::Inconclusive);
        assert_eq!(partial.rows[1].status, Status::Inconclusive);
        assert_eq!(partial.rows[2].status, Status::Inconclusive);

        let mut complete_log = String::new();
        for (index, (id, cases)) in expected_shards.iter().enumerate() {
            let mismatches = u8::from(index == 0);
            complete_log.push_str(&format!("{id} :: compare: {cases} cases, {mismatches} mismatches, oracle exit 0\n"));
        }
        let mismatch = foundation_exhaustive_rows(
            &shards,
            &complete_log,
            &format!("shards run: {FOUNDATION_EXHAUSTIVE_SHARDS}\n"),
            "synthetic generators".into(),
            expected_shards.iter().map(|(_, cases)| cases).sum(),
            false,
            false,
            false,
        );
        assert_eq!(mismatch.rows[0].status, Status::Pass);
        assert_eq!(mismatch.rows[1].status, Status::Fail);
        assert_eq!(mismatch.rows[2].status, Status::Fail);
    }

    #[cfg(unix)]
    #[test]
    fn exhaustive_runner_roots_are_unique_and_stay_under_scratch() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap();
        let mut scratch = ScratchDir::new(&root).unwrap().unwrap();
        let first = prepare_exhaustive_root(&root, &scratch).unwrap();
        let second = prepare_exhaustive_root(&root, &scratch).unwrap();
        assert_ne!(first, second);
        assert!(first.starts_with(scratch.path()));
        assert!(second.starts_with(scratch.path()));
        assert_eq!(first.join("verification").canonicalize().unwrap(), root.join("verification"));
        scratch.cleanup().unwrap();
    }

    fn synthetic_battle_output(
        statuses: &[&str],
    ) -> (
        String,
        BTreeMap<String, BTreeMap<String, u64>>,
        BTreeMap<String, String>,
        BTreeMap<String, String>,
    ) {
        let mut stdout = String::new();
        let mut cases = BTreeMap::new();
        let mut digests = BTreeMap::new();
        let mut logs = BTreeMap::new();
        for ((name, count), status) in BATTLE_EXHAUSTIVE_SHARDS.iter().zip(statuses) {
            stdout.push_str(&format!("shard {name}: {count} cases\nconform: {status} ({count} cases, mode trace)\n"));
            let mut shard_cases = BTreeMap::new();
            let mut log = String::new();
            let mut add = |id: String, steps: u64| {
                shard_cases.insert(id.clone(), steps);
                log.push_str(&format!("{status} {id} ({steps} of {steps} steps)\n"));
                if *status == "fail" {
                    log.push_str(&format!("  step {steps} init result: model applied production refused\n"));
                }
            };
            if *name == "parents" {
                for index in 0..256 {
                    add(format!("par-{index}"), 0);
                }
            } else {
                let prefix = if *name == "loss-grouped" { "g" } else { "p" };
                for forest in 0..125 {
                    for mask in 0..16 {
                        for first in 0..4 {
                            for second in 0..4 {
                                add(format!("{prefix}-{forest}-{mask}-{first}{second}"), 2);
                            }
                        }
                    }
                }
            }
            log.push_str(&format!("conform: {status} ({count} cases, mode trace)\n"));
            cases.insert((*name).to_owned(), shard_cases);
            digests.insert((*name).to_owned(), format!("digest-{name}"));
            logs.insert((*name).to_owned(), log);
        }
        (stdout, cases, digests, logs)
    }

    #[test]
    fn battle_exhaustive_requires_exact_roster_and_matching_generated_case_counts() {
        let (stdout, cases, digests, logs) = synthetic_battle_output(&["pass", "pass", "pass"]);
        let rows = battle_exhaustive_rows(&stdout, &cases, &BTreeMap::new(), &digests, &logs, "synthetic generator", true, false, false);
        assert_eq!(rows.rows[0].evidence_class, EvidenceClass::BoundedExhaustive);
        assert_eq!(rows.rows[0].status, Status::Pass);
        assert_eq!(rows.rows[1].evidence_class, EvidenceClass::Conformance);
        assert_eq!(rows.rows[1].status, Status::Pass);

        let (extra, cases, digests, logs) = synthetic_battle_output(&["pass", "pass", "pass"]);
        let extra = format!("{extra}shard unexpected: 1 cases\nconform: pass (1 cases, mode trace)\n");
        let rows = battle_exhaustive_rows(&extra, &cases, &BTreeMap::new(), &digests, &logs, "synthetic generator", true, false, false);
        assert_eq!(rows.rows[0].status, Status::Fail);

        let (stdout, mut cases, digests, logs) = synthetic_battle_output(&["pass", "fail", "pass"]);
        cases.get_mut("loss-plain").unwrap().pop_first();
        let rows = battle_exhaustive_rows(&stdout, &cases, &BTreeMap::new(), &digests, &logs, "synthetic generator", false, false, false);
        assert_eq!(rows.rows[0].status, Status::Fail);
        assert_eq!(rows.rows[1].status, Status::Fail);

        let (stdout, mut cases, mut digests, mut logs) = synthetic_battle_output(&["pass", "pass", "pass"]);
        cases.remove("loss-grouped");
        digests.remove("loss-grouped");
        logs.remove("loss-grouped");
        let rows = battle_exhaustive_rows(&stdout, &cases, &BTreeMap::new(), &digests, &logs, "synthetic generator", true, false, false);
        assert_eq!(rows.rows[0].status, Status::Inconclusive);

        let rows = battle_exhaustive_rows(
            "shard parents: 256 cases\n",
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            "synthetic generator",
            false,
            false,
            false,
        );
        assert_eq!(rows.rows[0].status, Status::Inconclusive);
        assert_eq!(rows.rows[1].status, Status::Fail);
    }

    #[test]
    fn battle_exhaustive_does_not_count_echoed_summaries_as_completed_cases() {
        let (stdout, cases, digests, _) = synthetic_battle_output(&["pass", "pass", "pass"]);
        let rows = battle_exhaustive_rows(
            &stdout,
            &cases,
            &BTreeMap::new(),
            &digests,
            &BTreeMap::new(),
            "synthetic generator",
            true,
            false,
            false,
        );
        assert_ne!(rows.rows[0].status, Status::Pass);
        assert_ne!(rows.rows[1].status, Status::Pass);

        let (stdout, cases, digests, mut logs) = synthetic_battle_output(&["pass", "pass", "pass"]);
        let partial_log = logs.get_mut("loss-plain").unwrap();
        *partial_log = partial_log.replacen("(2 of 2 steps)", "(1 of 2 steps)", 1);
        let rows = battle_exhaustive_rows(
            &stdout,
            &cases,
            &BTreeMap::new(),
            &digests,
            &logs,
            "synthetic generator",
            true,
            false,
            false,
        );
        assert_eq!(rows.rows[0].status, Status::Inconclusive);
    }

    #[test]
    fn battle_exhaustive_requires_a_completed_model_comparison_for_zero_step_cases() {
        let (stdout, cases, digests, mut logs) = synthetic_battle_output(&["fail", "pass", "pass"]);
        let rows = battle_exhaustive_rows(&stdout, &cases, &BTreeMap::new(), &digests, &logs, "synthetic generator", false, false, false);
        assert_eq!(rows.rows[0].status, Status::Pass);
        assert_eq!(rows.rows[1].status, Status::Fail);

        let parent_log = logs.get_mut("parents").unwrap();
        *parent_log = parent_log.replacen(
            "fail par-0 (0 of 0 steps)",
            "fail par-0 (0 of 0 steps) cannot start the model: Io(missing)",
            1,
        );
        let rows = battle_exhaustive_rows(&stdout, &cases, &BTreeMap::new(), &digests, &logs, "synthetic generator", false, false, false);
        assert_eq!(rows.rows[0].status, Status::Inconclusive);
        assert_eq!(rows.rows[1].status, Status::Fail);
    }

    #[test]
    fn battle_case_artifacts_pin_identities_and_requested_steps() {
        let generated = parse_battle_generated_cases(
            "{\"id\":\"case-a\",\"steps\":[{},{}]}\n{\"id\":\"case-b\",\"steps\":[]}\n",
        )
        .unwrap();
        assert_eq!(generated.get("case-a"), Some(&2));
        assert_eq!(generated.get("case-b"), Some(&0));
        let duplicate = parse_battle_generated_cases(
            "{\"id\":\"case-a\",\"steps\":[]}\n{\"id\":\"case-a\",\"steps\":[]}\n",
        )
        .unwrap_err();
        assert!(duplicate.contains("repeats case identity"));

        let report = parse_battle_conform_log(
            "pass case-a (2 of 2 steps)\npass case-b (0 of 0 steps)\nconform: pass (2 cases, mode trace)\n",
        )
        .unwrap();
        assert_eq!(report.cases["case-a"].steps_requested, 2);
        assert_eq!(report.cases["case-b"].steps_agreed, 0);
        assert!(parse_battle_conform_log(
            "pass case-a (1 of 2 steps)\nconform: pass (1 cases, mode trace)\n"
        )
        .is_ok());
    }

    #[test]
    fn small_state_bounded_completion_requires_terminal_results_for_the_exact_roster() {
        let expected_ids: BTreeSet<_> = ["small-a", "small-b"].into_iter().map(str::to_owned).collect();
        let completed = vec![
            serde_json::json!({"id":"small-a", "status":"pass", "detector":null, "expectation":"agree", "observed":"equal"}),
            serde_json::json!({"id":"small-b", "status":"fail", "detector":"paired-view-differs", "expectation":"agree", "observed":"differs"}),
        ];
        assert_eq!(small_state_completion(&completed, &expected_ids, 2).unwrap().0, Status::Pass);
        assert_eq!(information_case_status(&completed[1]), Status::Fail);

        let incomplete = vec![
            completed[0].clone(),
            serde_json::json!({"id":"small-b", "status":"observed-divergence", "detector":null}),
        ];
        assert_eq!(small_state_completion(&incomplete, &expected_ids, 2).unwrap().0, Status::Inconclusive);

        let oracle_unavailable = vec![
            completed[0].clone(),
            serde_json::json!({"id":"small-b", "status":"fail", "detector":"oracle-unavailable"}),
        ];
        assert_eq!(small_state_completion(&oracle_unavailable, &expected_ids, 2).unwrap().0, Status::Inconclusive);

        let integrity_failure = vec![
            completed[0].clone(),
            serde_json::json!({"id":"small-b", "status":"integrity-failure", "detector":"integrity-failure"}),
        ];
        assert_eq!(small_state_completion(&integrity_failure, &expected_ids, 2).unwrap().0, Status::Inconclusive);

        let unknown_failure = vec![
            completed[0].clone(),
            serde_json::json!({"id":"small-b", "status":"fail", "detector":"other", "expectation":"agree", "observed":"differs"}),
        ];
        assert_eq!(small_state_completion(&unknown_failure, &expected_ids, 2).unwrap().0, Status::Inconclusive);
    }

    #[test]
    fn make_process_failure_keeps_exit_and_captured_output() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap();
        let mut scratch = ScratchDir::new(&root).unwrap().unwrap();
        let mut invocation = InvocationOwner::new(DIRECT_CHILD_REAP_TIMEOUT);
        let guard = ReapingGuard::test_guard(&invocation);
        let output = run_owned_command(
            Command::new("sh")
                .arg("-c")
                .arg("printf failure-out; printf failure-err >&2; exit 9"),
            &mut scratch,
            Duration::from_secs(5),
            &guard,
        )
        .unwrap();
        assert_eq!(output.exit.and_then(|status| status.code()), Some(9));
        assert!(output.captured_stdout.contains("failure-out"));
        assert!(output.details.iter().any(|detail| detail.contains("failure-out")));
        assert!(output.details.iter().any(|detail| detail.contains("failure-err")));
        scratch.cleanup().unwrap();
        drop(guard);
        invocation.shutdown().unwrap();
    }

    #[test]
    fn settlement_report_requires_the_exact_five_public_test_identities() {
        let mut lines = vec!["running 5 tests".to_string()];
        lines.extend(SETTLEMENT_TESTS.iter().map(|name| format!("test {name} ... ok")));
        lines.push("test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.01s".into());
        let rows = settlement_test_rows(&lines.join("\n"), true, false, false);
        assert_eq!(rows.len(), 6);
        assert!(rows.iter().all(|row| row.status == Status::Pass));
        assert_eq!(
            rows.iter().filter(|row| row.evidence_class == EvidenceClass::CheckerRun).count(),
            6
        );
    }

    #[test]
    fn settlement_report_does_not_pass_when_a_named_test_is_missing_or_extra() {
        let mut lines = vec!["running 4 tests".to_string()];
        lines.extend(SETTLEMENT_TESTS[..4].iter().map(|name| format!("test {name} ... ok")));
        lines.push("test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s".into());
        let missing = settlement_test_rows(&lines.join("\n"), true, false, false);
        assert_eq!(missing.iter().find(|row| row.id.ends_with(SETTLEMENT_TESTS[4])).unwrap().status, Status::NotRun);
        assert_eq!(missing.last().unwrap().status, Status::Fail);

        lines.insert(1, "test ops::settlement::tests::unexpected ... ok".into());
        let extra = settlement_test_rows(&lines.join("\n"), true, false, false);
        assert!(extra.iter().any(|row| row.id == "settlement/unexpected/ops::settlement::tests::unexpected"));
        assert_eq!(extra.last().unwrap().status, Status::Fail);
    }

    #[test]
    fn settlement_report_rejects_duplicate_test_lines_and_multiple_summaries() {
        let mut lines = vec!["running 5 tests".to_string()];
        lines.extend(SETTLEMENT_TESTS.iter().map(|name| format!("test {name} ... ok")));
        lines.push("test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.01s".into());
        lines.insert(2, format!("test {} ... ok", SETTLEMENT_TESTS[0]));
        let duplicate = settlement_test_rows(&lines.join("\n"), true, false, false);
        assert_eq!(duplicate.last().unwrap().status, Status::Fail);

        lines.pop();
        lines.push("test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.01s".into());
        lines.push("test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.01s".into());
        let multiple_summaries = settlement_test_rows(&lines.join("\n"), true, false, false);
        assert_eq!(multiple_summaries.last().unwrap().status, Status::Fail);
    }

    #[test]
    fn arithmetic_wire_v1_corpus_is_not_sent_to_stateful_conformance() {
        assert!(!CONFORM_CASES.iter().any(|(path, _)| *path == "verification/corpus/hand-authored/arith-slice.jsonl"));
        assert!(COMPARE_CASES.iter().any(|path| *path == "verification/corpus/hand-authored/arith-slice.jsonl"));
    }

    #[test]
    fn empty_required_compare_corpus_produces_a_not_run_row() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap();
        let mut invocation = InvocationOwner::new(DIRECT_CHILD_REAP_TIMEOUT);
        let guard = ReapingGuard::test_guard(&invocation);
        let mut scratch = ScratchDir::new(&root).unwrap().unwrap();
        let relative = "empty-required-corpus.jsonl";
        std::fs::write(scratch.path().join(relative), "\n").unwrap();
        let rows = run_compare_corpus(scratch.path(), Path::new("/unused-oracle"), relative, &guard);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, format!("conformance/{relative}/empty"));
        assert_eq!(rows[0].status, Status::NotRun);
        scratch.cleanup().unwrap();
        drop(guard);
        invocation.shutdown().unwrap();
    }

    #[test]
    fn compare_rows_qualify_case_ids_by_source_and_keep_duplicates_visible() {
        let report = crate::compare::Report {
            cases: vec![
                crate::compare::CaseReport {
                    id: "same-id".into(),
                    request: String::new(),
                    oracle: String::new(),
                    production: String::new(),
                    detector: None,
                },
                crate::compare::CaseReport {
                    id: "same-id".into(),
                    request: String::new(),
                    oracle: String::new(),
                    production: String::new(),
                    detector: None,
                },
            ],
            oracle_exit: 0,
        };
        let rows = compare_report_rows("verification/corpus/a.jsonl", report);
        assert_eq!(rows[0].id, "conformance/verification/corpus/a.jsonl/same-id");
        assert_eq!(rows[1].id, "conformance/verification/corpus/a.jsonl/same-id");
        assert!(rows.iter().any(|row| row.id == "conformance/verification/corpus/a.jsonl/duplicate/same-id"));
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
    fn assert_process_stopped(pid: u32) {
        assert!(process_stops(pid), "workflow left descendant process {pid} running");
    }

    #[cfg(unix)]
    #[test]
    fn make_owner_cleans_group_after_success_failure_and_timeout() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap();
        let mut scratch = ScratchDir::new(&root).unwrap().unwrap();
        let mut invocation = InvocationOwner::new(DIRECT_CHILD_REAP_TIMEOUT);
        let guard = ReapingGuard::test_guard(&invocation);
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
                &guard,
            )
            .unwrap();
            assert_eq!(output.exit.and_then(|status| status.code()), Some(code));
            assert!(!output.timed_out);
            assert_eq!(output.cleanup_error, None);
            if code != 0 {
                assert!(output.details.iter().any(|detail| detail.contains("child-output")));
            }
            let descendant: u32 = std::fs::read_to_string(&pid_path).unwrap().trim().parse().unwrap();
            assert_process_stopped(descendant);
        }

        let output = run_owned_command(
            Command::new("sh").arg("-c").arg("tail -f /dev/null & echo $!; wait"),
            &mut scratch,
            Duration::ZERO,
            &guard,
        )
        .unwrap();
        assert!(output.exit.is_none());
        assert!(output.timed_out);
        assert_eq!(output.cleanup_error, None);
        let descendant: u32 = output.captured_stdout.trim().parse().unwrap();
        assert_process_stopped(descendant);
        scratch.cleanup().unwrap();
        drop(guard);
        invocation.shutdown().unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn child_owner_drop_retains_completed_group_cleanup_failure() {
        let mut invocation = InvocationOwner::new(DIRECT_CHILD_REAP_TIMEOUT);
        let guard = ReapingGuard::test_guard(&invocation);
        let mut anchor = Command::new("sh");
        anchor.arg("-c").arg("IFS= read -r blocked");
        let mut group = guard.spawn_test_anchor(anchor).unwrap();
        let mut failed_helper = Command::new("sh");
        failed_helper.arg("-c").arg("exit 7");
        group.set_signal_test(failed_helper);
        let mut member_command = Command::new("sh");
        member_command.arg("-c").arg("exit 0");
        let member = group.spawn_member(&mut member_command).unwrap();
        let mut owner = ChildOwner::new(member, group, guard.clone());

        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            match owner.try_wait().unwrap() {
                Some(status) => {
                    assert_eq!(status.code(), Some(0));
                    break;
                }
                None => {
                    assert!(Instant::now() < deadline, "workflow test child did not exit");
                    std::thread::yield_now();
                }
            }
        }
        drop(owner);

        assert!(guard.ensure_active().is_err());
        drop(guard);
        let shutdown = invocation.shutdown().unwrap_err();
        assert!(shutdown.contains("process-group cleanup: group signal helper exited with exit status: 7"));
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
