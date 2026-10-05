//! `cargo xtask <command>` — the logic behind the Makefile's porcelain.
//!
//! - `codegen [--check]`: regenerate TS types, JSON Schemas and projection
//!   constants from `a2-protocol`; `--check` fails if the committed files are
//!   stale.
//! - `lint-floats`: no `f32`/`f64` tokens in the deterministic crates (clippy's
//!   `float_arithmetic` only catches arithmetic, not types or casts).
//! - `determinism [--require-wasm] [--bless]`: golden seeds run natively twice
//!   (and as `wasm32-wasip1` under wasmtime when available) must print
//!   identical hashes, equal to `tests/golden/hashes.txt`. `--bless` rewrites
//!   that file after an intentional behavior change.
#![allow(clippy::print_stdout)]

use rayon::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

#[cfg(test)]
#[path = "../../crates/sim/build_profile.rs"]
mod simulation_build_profile;

#[path = "../../crates/sim/src/native_parallel.rs"]
mod native_parallel;

const GOLDEN_SEEDS: &[u64] = &[1, 2, 3, 42, 1337];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |f: &str| args.iter().any(|a| a == f);
    let result = match args.first().map(String::as_str) {
        Some("codegen") => codegen(flag("--check")),
        Some("determinism") => determinism(flag("--require-wasm"), flag("--bless")),
        Some("lint-floats") => lint_floats(),
        _ => Err(
            "usage: cargo xtask <codegen [--check] | lint-floats | determinism [--require-wasm] [--bless]>"
                .into(),
        ),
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

// ── codegen ───────────────────────────────────────────────────────────────────

const TS_OUT: &str = "web/packages/protocol/src/generated";
const SCHEMA_OUT: &str = "web/packages/protocol/schemas";

fn codegen(check: bool) -> Result<(), String> {
    let root = root();
    let stage = root.join("target/xtask-codegen");
    let _ = fs::remove_dir_all(&stage);
    let (ts, schemas) = (stage.join("ts"), stage.join("schemas"));
    fs::create_dir_all(&ts).map_err(|e| e.to_string())?;
    fs::create_dir_all(&schemas).map_err(|e| e.to_string())?;

    a2_protocol::codegen::export_typescript(&ts).map_err(|e| e.to_string())?;
    fs::write(
        ts.join("projection.ts"),
        a2_protocol::codegen::projection_ts(),
    )
    .map_err(|e| e.to_string())?;
    brand_ids(&ts)?;
    write_index(&ts)?;
    for (name, schema) in a2_protocol::codegen::json_schemas() {
        let text = serde_json::to_string_pretty(&schema).map_err(|e| e.to_string())? + "\n";
        fs::write(schemas.join(format!("{name}.schema.json")), text).map_err(|e| e.to_string())?;
    }

    let pairs = [(ts, root.join(TS_OUT)), (schemas, root.join(SCHEMA_OUT))];
    if check {
        for (fresh, committed) in &pairs {
            if snapshot(fresh)? != snapshot(committed)? {
                return Err(format!(
                    "{} is stale — run `make codegen` and commit the result",
                    committed.strip_prefix(&root).unwrap_or(committed).display()
                ));
            }
        }
        println!("contracts up to date");
    } else {
        for (fresh, committed) in &pairs {
            let _ = fs::remove_dir_all(committed);
            copy_dir(fresh, committed)?;
        }
        println!("wrote {TS_OUT} and {SCHEMA_OUT}");
    }
    Ok(())
}

/// Turns `export type PlayerId = number;` into a branded type, so IDs of
/// different kinds cannot be mixed up in TypeScript. Decoders cast at the
/// boundary (`web/packages/protocol/src/ids.ts`).
fn brand_ids(dir: &Path) -> Result<(), String> {
    for e in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let path = e.map_err(|e| e.to_string())?.path();
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()).map(str::to_owned) else {
            continue;
        };
        if !stem.ends_with("Id") {
            continue;
        }
        let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let plain = format!("export type {stem} = number;");
        if text.contains(&plain) {
            let branded =
                format!("export type {stem} = number & {{ readonly __brand: \"{stem}\" }};");
            fs::write(&path, text.replace(&plain, &branded)).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// `index.ts` re-exporting every generated module, so consumers import from one place.
fn write_index(dir: &Path) -> Result<(), String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().to_str().map(str::to_owned))
        .filter(|n| n.ends_with(".ts") && n != "index.ts")
        .collect();
    names.sort();
    let mut s = String::from("// Generated by `make codegen`. Do not edit.\n");
    for n in names {
        let stem = n.trim_end_matches(".ts");
        if stem == "projection" {
            s.push_str("export * from \"./projection.js\";\n");
        } else {
            s.push_str(&format!("export type {{ {stem} }} from \"./{stem}.js\";\n"));
        }
    }
    fs::write(dir.join("index.ts"), s).map_err(|e| e.to_string())
}

fn snapshot(dir: &Path) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut out = Vec::new();
    if !dir.exists() {
        return Ok(out);
    }
    for e in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let e = e.map_err(|e| e.to_string())?;
        out.push((
            e.file_name().to_string_lossy().into_owned(),
            fs::read(e.path()).map_err(|e| e.to_string())?,
        ));
    }
    out.sort();
    Ok(out)
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|e| e.to_string())?;
    for e in fs::read_dir(from).map_err(|e| e.to_string())? {
        let e = e.map_err(|e| e.to_string())?;
        fs::copy(e.path(), to.join(e.file_name())).map_err(|e| e.to_string())?;
    }
    Ok(())
}

// ── lint-floats ───────────────────────────────────────────────────────────────

const NO_FLOAT_CRATES: &[&str] = &[
    "crates/base",
    "crates/content",
    "crates/protocol",
    "crates/sim",
    "crates/analysis",
];

fn lint_floats() -> Result<(), String> {
    let root = root();
    let mut hits = Vec::new();
    for krate in NO_FLOAT_CRATES {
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
                        if has_float_token(code) {
                            let rel = path.strip_prefix(&root).unwrap_or(&path).display();
                            hits.push(format!("{rel}:{}: {}", n + 1, line.trim()));
                        }
                    }
                }
            }
        }
    }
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

fn has_float_token(code: &str) -> bool {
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

const GOLDEN_FILE: &str = "tests/golden/hashes.txt";

fn determinism(require_wasm: bool, bless: bool) -> Result<(), String> {
    let root = root();
    run(Command::new("cargo")
        .args(["build", "--release", "-p", "a2-runner", "-p", "a2-cardinal"])
        .current_dir(&root))?;
    let native = root.join("target/release/a2-runner");
    let pack = root.join("target/content/floor1.pack");
    run(Command::new(root.join("target/release/a2-cardinal"))
        .arg("build").arg(root.join("content/floor1")).arg("-o").arg(&pack)
        .current_dir(&root))?;

    let wasm = root.join("target/wasm32-wasip1/release/a2-runner.wasm");
    let quiet = |c: &mut Command| {
        if !require_wasm {
            c.stdout(Stdio::null()).stderr(Stdio::null());
        }
    };
    let mut build = Command::new("cargo");
    build
        .args([
            "build",
            "--release",
            "-p",
            "a2-runner",
            "--target",
            "wasm32-wasip1",
        ])
        .current_dir(&root);
    quiet(&mut build);
    let wasm_ok = build.status().is_ok_and(|s| s.success())
        && Command::new("wasmtime")
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success());
    if !wasm_ok && require_wasm {
        return Err("wasm32-wasip1 build or wasmtime unavailable".into());
    }

    let results: Vec<Result<(u64, String), String>> = native_parallel::with_workers(|| GOLDEN_SEEDS.par_iter().map(|&seed| {
        let s = seed.to_string();
        let a = output(Command::new(&native).env("RAYON_NUM_THREADS", "1").arg(&s).arg(&pack))?;
        let b = output(Command::new(&native).env("RAYON_NUM_THREADS", "1").arg(&s).arg(&pack))?;
        if a != b {
            return Err(format!("seed {seed}: native runs differ: {a} vs {b}"));
        }
        if wasm_ok {
            let w = output(Command::new("wasmtime").arg("--dir").arg(&root)
                .arg(&wasm).arg(&s).arg(&pack))?;
            if w != a {
                return Err(format!("seed {seed}: native {a} vs wasm32-wasip1 {w}"));
            }
        }
        Ok((seed, a))
    }).collect());
    let mut lines = String::new();
    for result in results {
        let (seed, hash) = result?;
        lines.push_str(&format!("{seed} {hash}\n"));
        println!("seed {seed:>5}  {hash}{}", if wasm_ok { "  (native = wasip1)" } else { "" });
    }
    if !wasm_ok {
        println!("note: wasm32-wasip1 comparison skipped (target or wasmtime missing)");
    }

    let golden = root.join(GOLDEN_FILE);
    if bless {
        fs::create_dir_all(golden.parent().expect("parent")).map_err(|e| e.to_string())?;
        fs::write(&golden, &lines).map_err(|e| e.to_string())?;
        println!("blessed {GOLDEN_FILE}");
    } else if fs::read_to_string(&golden).map_err(|e| format!("{GOLDEN_FILE}: {e}"))? != lines {
        return Err(format!(
            "hashes differ from {GOLDEN_FILE}: behavior changed. If intended, run \
             `make bless` and commit it with an explanation"
        ));
    }
    Ok(())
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
