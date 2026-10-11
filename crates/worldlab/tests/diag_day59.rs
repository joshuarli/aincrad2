//! Temporary diagnostic for the day-59 scale run: which story matches reference
//! events outside the chronicle they are told against.
use std::path::Path;

#[test]
fn diagnose_day59_story_oob() {
    let root = Path::new("/tmp/repro-day59");
    if !root.exists() {
        eprintln!("no repro run; skipping");
        return;
    }
    let saved = a2_worldlab::storage::load(root).unwrap();
    let len = saved.world.chronicle.len() as u32;
    eprintln!("world chronicle len: {len}, matches: {}", saved.recognised.matches.len());
    let mut worst: Option<(u16, u32, u32)> = None;
    let mut oob_matches = 0u32;
    for matched in &saved.recognised.matches {
        let top = matched.evidence.iter().chain([matched.completed]).map(|e| e.0).max().unwrap_or(0);
        if top >= len {
            oob_matches += 1;
            if worst.is_none_or(|(_, w, _)| top > w) {
                worst = Some((matched.pattern, top, matched.completed.0));
            }
        }
    }
    eprintln!("oob matches: {oob_matches}, worst (pattern, top evidence, completed): {worst:?}");
    for floor in &saved.meta.floors {
        eprintln!("floor {} clear minute {} day {}", floor.floor, floor.minute, floor.day);
    }
    panic!("diagnostic only: len={len} oob_matches={oob_matches} worst={worst:?}");
}
