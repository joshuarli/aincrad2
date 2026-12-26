//! A trial of the smallest worlds there are, through the program itself: frozen, stopped, taken up again, judged, and refused once anything is moved.
#![cfg(all(unix, feature = "authoring"))]
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }
fn worldlab(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_worldlab")).args(args).current_dir(root()).output().unwrap()
}
fn said(output: &Output) -> String { String::from_utf8_lossy(&output.stdout).into_owned() + &String::from_utf8_lossy(&output.stderr) }
fn read(path: &Path) -> Value { serde_json::from_slice(&fs::read(path).unwrap()).unwrap() }
fn write(path: &Path, value: &Value) { fs::write(path, serde_json::to_vec(value).unwrap()).unwrap(); }
fn copy(from: &Path, to: &Path) {
    fs::create_dir(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let to = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() { copy(&entry.path(), &to); } else { fs::copy(entry.path(), to).unwrap(); }
    }
}
/// Puts another program in a frozen trial's place, as if it had been frozen.
fn replace(out: &Path, script: &str) {
    let (program, frozen) = (out.join("worldlab"), out.join("frozen.json"));
    fs::remove_file(&program).unwrap();
    fs::write(&program, script).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    let mut value = read(&frozen);
    value["program"] = blake3::hash(script.as_bytes()).to_hex().to_string().into();
    write(&frozen, &value);
}

#[test]
fn a_trial_runs_through_and_counts_only_the_worlds_it_froze() {
    let work = std::env::temp_dir().join(format!("a2-trial-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir(&work).unwrap();
    let changed = work.join("changed");
    copy(&root().join("content"), &changed);
    let tuning = changed.join("rules/world/tuning.kdl");
    let text = fs::read_to_string(&tuning).unwrap();
    assert!(text.contains("    gate-fee 5\n"));
    fs::write(&tuning, text.replace("    gate-fee 5\n", "    gate-fee 6\n")).unwrap();
    let plan = work.join("plan.json");
    write(&plan, &json!({"format": 1, "name": "smallest", "version": 1, "class": "tuning", "profile": "reference", "change": "dearer",
        "worlds": {"players": 60, "floors": 1, "grown_days": 0, "days": 1}, "seeds": {"development": [1], "confirmation": [2, 3], "reserve": [4]},
        "measures": [{"name": "dead", "domain": "mortality", "worse": "more", "read": {"deaths": [0, 1]}}],
        "rule": [{"measure": "dead", "over": "sum", "at-least-more": -60}]}));
    let out = work.join("out");
    let (at, arm) = (out.to_str().unwrap(), format!("dearer={}", changed.display()));
    let same = worldlab(&["trial", "begin", plan.to_str().unwrap(), at, "--arm", "unchanged=content", "--arm", "dearer=content"]);
    assert!(said(&same).contains("changes nothing") && !out.exists());
    let begun = worldlab(&["trial", "begin", plan.to_str().unwrap(), at, "--arm", "unchanged=content", "--arm", &arm]);
    assert!(begun.status.success(), "{}", said(&begun));

    // A crash is the world's own end: the call stops, the next goes on past it, and only --again tries it once more.
    let kept = fs::read(out.join("worldlab")).unwrap();
    let frozen = fs::read(out.join("frozen.json")).unwrap();
    let receipt = |arm: &str, seed: u64| read(&out.join(format!("worlds/{arm}-{seed}.receipt.json")))["attempts"].as_array().unwrap().clone();
    replace(&out, "#!/bin/sh\nkill -ABRT $$\n");
    assert!(said(&worldlab(&["trial", "run", at])).contains("ended in error"));
    assert!(!out.join("worlds/dearer-2.receipt.json").exists());
    // A stop is somebody's hand: the world stays due.
    replace(&out, "#!/bin/sh\nkill -TERM $$\n");
    for _ in 0..2 { assert!(said(&worldlab(&["trial", "run", at])).contains("was stopped")); }
    assert_eq!((receipt("unchanged", 2).len(), receipt("dearer", 2).len()), (1, 2));
    assert_eq!(worldlab(&["trial", "judge", at]).status.code(), Some(3));

    fs::write(out.join("worldlab"), kept).unwrap();
    assert!(said(&worldlab(&["trial", "run", at])).contains("frozen worldlab was changed"));
    fs::write(out.join("frozen.json"), frozen).unwrap();
    let ran = worldlab(&["trial", "run", at, "--again"]);
    assert!(ran.status.success(), "{}", said(&ran));
    let judged = worldlab(&["trial", "judge", at]);
    assert!(judged.status.success() && said(&judged).contains("dearer passes"), "{}", said(&judged));
    let tries = receipt("dearer", 2);
    assert!(tries.len() == 3 && tries[2]["status"] == "completed" && tries[2]["cost"]["wall_millis"].as_u64().unwrap() > 0 && tries[2]["cost"]["at_least"] == false);

    // A world whose runner was killed and that finished alone is kept, and its cost is known only from below.
    let lone = out.join("worlds/dearer-3.receipt.json");
    write(&lone, &json!({"attempts": [{"status": "running", "cost": {"cpu_millis": 100, "wall_millis": 100, "peak_kib": null, "at_least": true}}]}));
    let hash = read(&out.join("worlds/dearer-3/meta.json"));
    assert!(worldlab(&["trial", "run", at]).status.success());
    assert_eq!((&receipt("dearer", 3)[0]["status"], receipt("dearer", 3).len(), read(&out.join("worlds/dearer-3/meta.json"))), (&json!("completed"), 1, hash));
    assert!(said(&worldlab(&["trial", "judge", at])).contains(">0.1"));

    // Another seed's world, and the other arm's, in this one's place.
    let (here, aside) = (out.join("worlds/dearer-3"), out.join("worlds/aside"));
    for (other, because) in [("dearer-2", "its seed is 2 and not 3"), ("unchanged-3", "its release is")] {
        fs::rename(&here, &aside).unwrap();
        copy(&out.join("worlds").join(other), &here);
        assert_eq!(worldlab(&["trial", "judge", at]).status.code(), Some(3));
        assert!(read(&out.join("judgment.json")).to_string().contains(because), "{because}");
        fs::remove_dir_all(&here).unwrap();
        fs::rename(&aside, &here).unwrap();
    }
    assert!(worldlab(&["trial", "judge", at]).status.success());
    let mut rule = read(&out.join("trial.json"));
    rule["rule"][0]["at-least-more"] = json!(-120);
    write(&out.join("trial.json"), &rule);
    assert!(said(&worldlab(&["trial", "judge", at])).contains("frozen trial.json was changed"));
    fs::remove_dir_all(work).unwrap();
}
