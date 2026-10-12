//! Checks the literal wire fixtures against both implementations. The fixtures are
//! written by hand: valid sets are `<name>.request.jsonl` with `<name>.response.jsonl`
//! (the response's `impl` is the placeholder `IMPL`); invalid records are
//! `<code>--<slug>.jsonl` and must be refused with `<code>` at record 1.

use std::path::{Path, PathBuf};

use crate::serve;
use crate::evidence::FixtureEvidence;
use crate::oracle;

fn list(dir: &Path, suffix: &str) -> Result<Vec<PathBuf>, String> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("cannot read {}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.ends_with(suffix)))
        .collect();
    out.sort();
    Ok(out)
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
}

fn name_of(path: &Path) -> String {
    path.file_name().and_then(|n| n.to_str()).unwrap_or("?").to_string()
}

/// Returns the evidence of a clean pass, or every failure found.
pub fn check(protocol_dir: &Path, oracle_path: &Path) -> Result<FixtureEvidence, Vec<String>> {
    let mut failures = Vec::new();
    let mut valid_sets = Vec::new();
    let mut invalid_records = Vec::new();
    let fixtures = protocol_dir.join("fixtures");

    let requests = list(&fixtures.join("valid"), ".request.jsonl").map_err(|e| vec![e])?;
    if requests.is_empty() {
        failures.push("no valid fixtures found".to_string());
    }
    for req_path in requests {
        let stem = name_of(&req_path).trim_end_matches(".request.jsonl").to_string();
        let resp_path = req_path.with_file_name(format!("{stem}.response.jsonl"));
        let (req_text, resp_text) = match (read(&req_path), read(&resp_path)) {
            (Ok(a), Ok(b)) => (a, b),
            (a, b) => {
                failures.extend([a.err(), b.err()].into_iter().flatten());
                continue;
            }
        };
        let req_lines = serve::records(&req_text);
        let expected = serve::records(&resp_text);
        if req_lines.len() != expected.len() {
            failures.push(format!("{stem}: request and response record counts differ"));
            continue;
        }
        let production: Vec<String> = req_lines
            .iter()
            .enumerate()
            .map(|(i, l)| serve::respond(l, i + 1).0)
            .collect();
        let owned: Vec<String> = req_lines.iter().map(|l| (*l).to_string()).collect();
        let lean = match oracle::exchange(oracle_path, &owned) {
            Ok((lines, 0)) => lines,
            Ok((_, code)) => {
                failures.push(format!("{stem}: oracle exited {code} on valid records"));
                continue;
            }
            Err(e) => {
                failures.push(e);
                continue;
            }
        };
        for (i, want) in expected.iter().enumerate() {
            for (who, got, impl_name) in [
                ("rust-adapter", production.get(i), serve::IMPLEMENTATION),
                ("lean-oracle", lean.get(i), "lean-oracle"),
            ] {
                let want = want.replace("\"impl\":\"IMPL\"", &format!("\"impl\":\"{impl_name}\""));
                if got.map(String::as_str) != Some(want.as_str()) {
                    failures.push(format!(
                        "{stem} record {}: {who} answered {:?}, fixture says {want}",
                        i + 1,
                        got
                    ));
                }
            }
        }
        valid_sets.push(stem);
    }

    let invalid = list(&fixtures.join("invalid"), ".jsonl").map_err(|e| vec![e])?;
    if invalid.is_empty() {
        failures.push("no invalid fixtures found".to_string());
    }
    for path in invalid {
        let name = name_of(&path);
        let Some((code, _)) = name.split_once("--") else {
            failures.push(format!("{name}: invalid fixture name must be <code>--<slug>.jsonl"));
            continue;
        };
        let text = match read(&path) {
            Ok(t) => t,
            Err(e) => {
                failures.push(e);
                continue;
            }
        };
        let lines = serve::records(&text);
        if lines.len() != 1 {
            failures.push(format!("{name}: an invalid fixture is exactly one record"));
            continue;
        }
        let want = format!("{{\"v\":1,\"error\":{{\"code\":\"{code}\",\"line\":1}}}}");
        let (rust, was_error) = serve::respond(lines[0], 1);
        if !was_error || rust != want {
            failures.push(format!("{name}: rust-adapter answered {rust}, expected {want}"));
        }
        let owned = vec![lines[0].to_string()];
        match oracle::exchange(oracle_path, &owned) {
            Ok((out, 2)) if out == [want.clone()] => {}
            Ok((out, status)) => failures.push(format!(
                "{name}: lean-oracle exited {status} with {out:?}, expected exit 2 and {want}"
            )),
            Err(e) => failures.push(e),
        }
        invalid_records.push(name);
    }

    if failures.is_empty() {
        Ok(FixtureEvidence { valid_sets, invalid_records })
    } else {
        Err(failures)
    }
}
