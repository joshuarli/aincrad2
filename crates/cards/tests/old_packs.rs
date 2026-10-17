use std::path::Path;
use std::process::Command;

#[test]
fn the_old_packs_are_checked_to_the_same_problems_as_before_the_ladder() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = Command::new(env!("CARGO_BIN_EXE_a2-cards"))
        .current_dir(&root)
        .args(["check-cards", "content/cards/pack-01", "content/cards/pack-04/corrected", "content/cards/pack-05/corrected", "--world", "content", "--battle", "content"])
        .output()
        .expect("a2-cards runs");
    let stdout = String::from_utf8(output.stdout).expect("a2-cards prints text");
    assert_eq!(stdout.lines().last(), Some("29 parts, 954 cards, 36 problems, 1 allowed, 63 superseded"), "{stdout}");
    assert_eq!(output.status.code(), Some(1));
}
