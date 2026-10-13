use super::*;

use crate::wire::encode_json;

fn start_params(players: usize) -> String {
    let w = external_world(players);
    let mut queue = Vec::new();
    for ((at, seq), kind) in w.queue.iter() {
        queue.push(encode_json(&entry(at.0, *seq, kind)));
    }
    format!(
        r#"{{"dead":[],"decisions":[],"players":{},"queue":[{}],"rules":{},"schema":"{}","seq":{}}}"#,
        players,
        queue.join(","),
        encode_json(&rules_json(&w)),
        PARAMS_SCHEMA,
        w.seq
    )
}

/// Two starts (three and four people) and the inputs that move the scheduler: ask, answer
/// with a wait or a refused length, run to a time, spend a small budget, restore.
fn alphabet(players: u32) -> Vec<String> {
    let mut out = vec![
        r#"{"advance-until-external":{}}"#.to_string(),
        r#"{"advance-bounded":{"budget":1,"to":100}}"#.to_string(),
        r#"{"advance-bounded":{"budget":2,"to":100}}"#.to_string(),
        r#"{"run-until":{"to":100}}"#.to_string(),
        r#"{"restore":{}}"#.to_string(),
    ];
    for p in 0..players.min(2) {
        for minutes in [0, 30] {
            out.push(format!(r#"{{"submit-wait":{{"minutes":{minutes},"player":{p}}}}}"#));
        }
    }
    out
}

fn sequences(width: usize, depth: usize) -> Vec<Vec<usize>> {
    let mut all = vec![Vec::new()];
    for _ in 0..depth {
        all = all
            .into_iter()
            .flat_map(|prefix| {
                (0..width).map(move |i| {
                    let mut next = prefix.clone();
                    next.push(i);
                    next
                })
            })
            .collect();
    }
    all
}

fn shard() -> Vec<String> {
    let mut lines = Vec::new();
    for players in [3usize, 4] {
        let params = start_params(players);
        let alphabet = alphabet(players as u32);
        for seq in sequences(alphabet.len(), 4) {
            let mut id = format!("time-d4-{players}p");
            let mut steps = Vec::new();
            for i in &seq {
                id.push_str(&format!("-{i:02}"));
                steps.push(format!(r#"{{"input":{},"random":[]}}"#, alphabet[*i]));
            }
            lines.push(format!(
                r#"{{"id":"{id}","profile":"reference-v1","domain":"time","params":{params},"steps":[{}]}}"#,
                steps.join(",")
            ));
        }
    }
    lines
}

#[test]
fn the_time_shard_has_its_stated_size() {
    assert_eq!(alphabet(3).len(), 9);
    assert_eq!(shard().len(), 2 * 9usize.pow(4));
}

/// Writes the shard under `$A2_WORLD_SHARDS` (default `.work/evidence/world`).
#[test]
#[ignore = "expands the finite domain to a case file; run before `conform`"]
fn expand_the_time_shards() {
    let dir = std::env::var("A2_WORLD_SHARDS").unwrap_or_else(|_| {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.work/evidence/world").display().to_string()
    });
    std::fs::create_dir_all(&dir).expect("shard directory");
    let mut text = shard().join("\n");
    text.push('\n');
    std::fs::write(std::path::Path::new(&dir).join("time-d4.jsonl"), text).expect("shard file");
}

#[test]
fn print_rules() {
    println!("RULES {}", encode_json(&rules_json(&external_world(3))));
}
