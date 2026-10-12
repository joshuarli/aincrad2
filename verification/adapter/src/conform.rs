//! The `conform` command: run a file of cases against the oracle in one mode and write
//! the report. The exit status is zero only for an aggregate `pass`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::ops;
use crate::oracle::Session;
use crate::serve::records;
use crate::status::exit_code;
use crate::trace::{Budget, Case, Mode, Model, ModelError, parse_case, run_suite};

pub struct Options {
    pub oracle: PathBuf,
    pub cases: PathBuf,
    pub mode: Mode,
    pub workers: usize,
    pub budget: Budget,
    pub timeout: Duration,
    pub report: Option<PathBuf>,
}

pub fn mode_of(id: &str) -> Option<Mode> {
    [Mode::Transition, Mode::Trace, Mode::DiagnosticResync].into_iter().find(|m| m.id() == id)
}

pub fn run(o: &Options) -> Result<u8, String> {
    let text = std::fs::read_to_string(&o.cases)
        .map_err(|e| format!("cannot read {}: {e}", o.cases.display()))?;
    let mut cases: Vec<Case> = Vec::new();
    for (i, line) in records(&text).into_iter().enumerate() {
        cases.push(parse_case(line).map_err(|c| format!("case record {}: {c}", i + 1))?);
    }
    run_cases(cases, o)
}

fn run_cases(cases: Vec<Case>, o: &Options) -> Result<u8, String> {
    let oracle: &Path = &o.oracle;
    let timeout = o.timeout;
    let make = move || -> Result<Box<dyn Model + Send>, ModelError> {
        Ok(Box::new(Session::open(oracle, timeout)?))
    };
    let report = run_suite(cases, o.mode, o.budget, o.workers, ops::DOMAINS, &make)?;
    for c in &report.cases {
        println!("{:<14} {} ({} of {} steps){}", c.status.id(), c.id, c.steps_agreed, c.steps_requested,
            c.note.as_deref().map(|n| format!(" {n}")).unwrap_or_default());
        for d in &c.divergences {
            println!("  step {} {} {}: model {} production {}", d.step, d.call, d.field, d.model, d.production);
        }
    }
    println!("conform: {} ({} cases, mode {})", report.status.id(), report.cases.len(), o.mode.id());
    if let Some(path) = &o.report {
        let mut text = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
        text.push('\n');
        std::fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    }
    Ok(exit_code(report.status))
}
