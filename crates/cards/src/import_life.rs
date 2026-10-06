//! Turns the life cards the game has a place for into the world pack's own files.
//!
//! Each kind of card the world pack can hold becomes one file of declarations, written
//! in the cards' order because source order is id order. The kinds the game cannot hold
//! yet are read and checked like the rest and left where they are, with a note. What
//! the import changes on the way, and what it leaves out, it says in its notes.

use std::fmt::Write as _;
use std::path::Path;

use a2_content::stats::{Stat, StatError};

use crate::cards::Inventory;
use crate::import::{Imported, MARK, Written};
use crate::life::{Card, Condition, Habit, Kind, Modifier, ModifierKind, Part, Scale};

/// What the writer of one kind may look at: every card of the pack, and what the tree defines.
struct Life<'a> {
    parts: &'a [Part],
    have: &'a Inventory,
}

impl<'a> Life<'a> {
    fn cards(&self) -> impl Iterator<Item = &'a Card> { self.parts.iter().flat_map(|part| &part.cards) }
}

/// One kind's way into the tree: the file its cards become, what the file is in a line,
/// and the function that writes its declarations.
struct Sheet {
    kind: Kind,
    path: &'static str,
    about: &'static str,
    write: fn(&Life<'_>, &mut Vec<String>) -> String,
}

/// The kinds the game can hold. A kind is imported by writing its function and adding
/// its line here; nothing else changes, and every kind without a line is left with a note.
const SHEETS: &[Sheet] = &[
    Sheet { kind: Kind::Scale, path: "rules/world/scales.kdl", about: "The scales that turn a number into a word for the reader.", write: scales },
    Sheet { kind: Kind::Condition, path: "rules/world/conditions.kdl", about: "The timed states a person can be in, and what each does to them.", write: conditions },
    Sheet { kind: Kind::Habit, path: "rules/world/habits.kdl", about: "What repeated use turns into, and what going without it is.", write: habits },
];

/// Whether a file of the tree, by its path from the root, is one a life pack writes.
pub fn owns(path: &str) -> bool { SHEETS.iter().any(|sheet| sheet.path == path) }

/// A scale the cards write on a different measure than the game carries the quantity
/// on: where a rung written at `at` stands in the game, and why.
struct Measure {
    scale: &'static str,
    place: fn(u32) -> u32,
    how: &'static str,
    why: &'static str,
}

const MEASURES: [Measure; 2] = [
    Measure { scale: "stress", place: |at| (at + 50) / 10, how: "(at + 50) / 10", why: "its rungs are written on 0 to 1000 and stress is carried on 0 to 100" },
    Measure { scale: "belief-age", place: |at| at / 100, how: "at / 100", why: "the age of a belief is read in whole days" },
];

fn scales(life: &Life<'_>, notes: &mut Vec<String>) -> String {
    let mut out = String::new();
    for card in life.cards().filter_map(|card| match card { Card::Scale(card) => Some(card), _ => None }) { scale(card, notes, &mut out); }
    out
}

fn scale(card: &Scale, notes: &mut Vec<String>, out: &mut String) {
    if !out.is_empty() { out.push('\n'); }
    let measure = MEASURES.iter().find(|measure| measure.scale == card.id);
    let _ = writeln!(out, "scale {:?} {{\n    quantity {:?}\n    describe {:?}\n    below {:?}", card.id, card.quantity, card.describe, card.below);
    let mut moved = Vec::new();
    for rung in &card.rungs {
        let at = measure.map_or(rung.at, |measure| (measure.place)(rung.at));
        if measure.is_some() { moved.push(format!("{} to {at}", rung.at)); }
        let rank = rung.rank.as_ref().map(|rank| format!(" rank={rank:?}")).unwrap_or_default();
        let _ = writeln!(out, "    rung {at} {:?}{rank}", rung.word);
    }
    let _ = writeln!(out, "}}");
    if let Some(measure) = measure { notes.push(format!("scale {}: {}; each rung is written at {}: {}", card.id, measure.why, measure.how, moved.join(", "))); }
}

/// Why the game cannot hold a modifier on this stat yet, if it cannot. A skill is one
/// the world pack defines; a habit is one of the cards being imported, since the habits
/// of the world are these cards and nothing else.
fn unheld(stat: &str, life: &Life<'_>) -> Option<String> {
    match Stat::parse(stat, |_| None, |_| None, |_| None, |_| None) {
        Ok(_) => None,
        Err(StatError::Skill(skill)) => (!life.have.skills.contains(&skill)).then(|| format!("the world has no {skill} skill yet")),
        Err(StatError::Habit(habit)) => (!life.cards().any(|card| matches!(card, Card::Habit(card) if card.id == habit))).then(|| format!("the world has no {habit} habit yet")),
        Err(StatError::Cause(cause)) => Some(format!("the world has no {cause} stress cause yet")),
        Err(StatError::WeaponType(kind)) => Some(format!("the world has no {kind} weapon type yet")),
        Err(StatError::Stat(stat)) => Some(format!("the world has no {stat} stat yet")),
        // No pastime is imported yet, so what is enjoyed can only be a food group here.
        Err(StatError::Enjoyed(_)) => Some(format!("the world has no {stat} stat yet")),
    }
}

/// One modifier as the world pack writes it, or a comment in its place where the game
/// has nothing yet for it to act on. The comment is all that is lost: importing again
/// once the game has the thing writes the modifier.
fn modifier(owner: &str, modifier: &Modifier, life: &Life<'_>, notes: &mut Vec<String>, out: &mut String) {
    let kind = match modifier.kind { ModifierKind::Flat => "flat", ModifierKind::Scale => "scale" };
    if let Some(why) = unheld(&modifier.stat, life) {
        let left = format!("{} ({kind} {}{}) is left out: {why}", modifier.stat, modifier.amount, if modifier.per_level { " per level" } else { "" });
        let _ = writeln!(out, "    // {left}");
        notes.push(format!("{owner}: {left}"));
        return;
    }
    let _ = writeln!(out, "    modifier stat={:?} kind={kind:?} amount={}{}", modifier.stat, modifier.amount, if modifier.per_level { " per-level=#true" } else { "" });
}

fn conditions(life: &Life<'_>, notes: &mut Vec<String>) -> String {
    let mut out = String::new();
    for card in life.cards().filter_map(|card| match card { Card::Condition(card) => Some(card), _ => None }) { condition(card, life, notes, &mut out); }
    out
}

fn condition(card: &Condition, life: &Life<'_>, notes: &mut Vec<String>, out: &mut String) {
    if !out.is_empty() { out.push('\n'); }
    let _ = writeln!(out, "condition {:?} {{\n    title {:?}", card.id, card.name);
    if let Some(slot) = &card.slot { let _ = writeln!(out, "    slot {slot:?}"); }
    let _ = writeln!(out, "    describe {:?}\n    lasts-minutes {}", card.describe, card.lasts_minutes);
    if card.graded { let _ = writeln!(out, "    graded #true"); }
    for each in &card.modifiers { modifier(&format!("condition {}", card.id), each, life, notes, out); }
    if let Some(text) = &card.in_a_fight { let _ = writeln!(out, "    in-a-fight {text:?}"); }
    if let Some(then) = &card.then { let _ = writeln!(out, "    then {then:?}"); }
    let _ = writeln!(out, "}}");
}

fn habits(life: &Life<'_>, _notes: &mut Vec<String>) -> String {
    let mut out = String::new();
    for card in life.cards().filter_map(|card| match card { Card::Habit(card) => Some(card), _ => None }) { habit(card, &mut out); }
    out
}

fn habit(card: &Habit, out: &mut String) {
    if !out.is_empty() { out.push('\n'); }
    let _ = write!(out, "habit {:?} {{\n    title {:?}\n    describe {:?}\n    gain-per-use {}\n    fade-per-day {}\n    tolerance-at {}\n    dependence-at {}\n    without {:?}\n    dry-days-to-clear {}\n}}\n",
        card.id, card.name, card.describe, card.gain_per_use, card.fade_per_day, card.tolerance_at, card.dependence_at, card.without, card.dry_days_to_clear);
}

/// The files a life pack becomes: one for each kind the game can hold that the pack has
/// cards of. Nothing is rescaled or capped beyond what the notes say; in particular a
/// modifier that grows with a grade is written as it is, because the game itself bounds
/// what one source may add to a fight attribute.
pub fn import(parts: &[Part], have: &Inventory) -> Imported {
    let life = Life { parts, have };
    let (mut files, mut notes) = (Vec::new(), Vec::new());
    for kind in Kind::ALL {
        let count = life.cards().filter(|card| card.kind() == kind).count();
        if count == 0 { continue; }
        match SHEETS.iter().find(|sheet| sheet.kind == kind) {
            Some(sheet) => files.push(Written { path: sheet.path.to_owned(), text: format!("pack \"world\"\n\n{MARK}\n// {}\n\n{}", sheet.about, (sheet.write)(&life, &mut notes)) }),
            None => notes.push(format!("{} cards ({count}) are checked and not imported; the game has nothing to hold them yet", kind.name())),
        }
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Imported { files, notes }
}

/// Imports a life pack into a content tree and returns what was written and noted, and
/// the files kept because somebody had taken them over.
///
/// The world pack does not build without its scales, so what exists is read with an
/// earlier import of these cards still in place; nothing the import reads there is its
/// own. Only then are the files a life pack owns replaced, and no other file is touched.
pub fn into(tree: &Path, parts: &[Part], dry_run: bool) -> crate::Result<(Imported, Vec<String>)> {
    let battle = a2_cardinal::battle::compile_battle_unlocked(tree)?.0;
    let inventory = Inventory::of(&a2_cardinal::compile(tree)?, &battle);
    let imported = import(parts, &inventory);
    if dry_run { return Ok((imported, Vec::new())); }
    crate::import::clear(tree, owns)?;
    let kept = crate::import::write(tree, &imported)?;
    // What was written has to build, and the lock has to say so.
    a2_cardinal::compile(tree)?;
    Ok((imported, kept))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::tests::{root, tree};
    use std::collections::BTreeMap;

    const OWNED: [&str; 3] = ["rules/world/conditions.kdl", "rules/world/habits.kdl", "rules/world/scales.kdl"];

    fn shipped() -> Vec<Part> {
        match crate::pack::read(&root().join("content/cards/pack-02")).unwrap() { crate::pack::Pack::Life(parts) => parts, crate::pack::Pack::Arsenal(_) => panic!("pack 02 is a life pack") }
    }

    /// Every source file of a tree by its path from the root.
    fn sources(dir: &Path) -> BTreeMap<String, String> {
        fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, String>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() { walk(root, &path, out); } else { out.insert(path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"), std::fs::read_to_string(&path).unwrap()); }
            }
        }
        let mut out = BTreeMap::new();
        walk(dir, dir, &mut out);
        out
    }

    #[test]
    fn the_shipped_life_pack_becomes_the_world_packs_scales_conditions_and_habits() {
        let dir = tree("life");
        let (imported, kept) = into(&dir, &shipped(), false).unwrap_or_else(|error| panic!("the import lands: {error}"));
        assert_eq!(imported.files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>(), OWNED);
        assert_eq!(kept, Vec::<String>::new());
        // What the tree ships is what the cards say: importing again changes nothing.
        for file in &imported.files {
            assert!(file.text.lines().take(4).any(|line| line == MARK), "{} carries the mark", file.path);
            assert_eq!(std::fs::read_to_string(dir.join(&file.path)).unwrap(), file.text);
            assert_eq!(std::fs::read_to_string(root().join("content").join(&file.path)).unwrap(), file.text, "{} is as the import writes it", file.path);
        }
        let world = a2_cardinal::compile(&dir).unwrap_or_else(|error| panic!("the world pack compiles: {error:?}"));
        // The imported conditions and the one written by hand beside them, of being afraid.
        assert_eq!((world.scales.len(), world.conditions.len(), world.habits.len()), (14, 30, 3));
        let rungs = |name: &str| world.scales.iter().find(|scale| scale.name == name).unwrap().rungs.iter().map(|rung| rung.at).collect::<Vec<_>>();
        assert_eq!(rungs("stress"), [20, 40, 60, 80, 95]);
        assert_eq!(rungs("belief-age"), [1, 3, 5, 7, 9]);
        assert_eq!(rungs("fatigue"), [150, 350, 550, 750, 900]);
        // Each of the two rules is said once, and so is every kind left for later.
        for note in ["scale stress: its rungs are written on 0 to 1000 and stress is carried on 0 to 100; each rung is written at (at + 50) / 10: 150 to 20, 350 to 40, 550 to 60, 750 to 80, 900 to 95",
            "scale belief-age: the age of a belief is read in whole days; each rung is written at at / 100: 100 to 1, 300 to 3, 500 to 5, 700 to 7, 900 to 9",
            "trait cards (91) are checked and not imported; the game has nothing to hold them yet", "cast-member cards (35) are checked and not imported; the game has nothing to hold them yet"] {
            assert_eq!(imported.notes.iter().filter(|known| *known == note).count(), 1, "`{note}` among {:#?}", imported.notes);
        }
        assert_eq!(imported.notes.len(), 2 + Kind::ALL.len() - SHEETS.len());
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }

    #[test]
    fn importing_a_life_pack_touches_no_file_but_its_own() {
        let dir = tree("life-beside");
        let before = sources(&dir);
        let arsenal = before.iter().filter(|(path, text)| !owns(path) && text.lines().take(4).any(|line| line == MARK)).count();
        assert!(arsenal > 0, "the shipped tree holds files an arsenal pack wrote");
        // A stale file of its own is replaced; one somebody took over is kept as it is.
        std::fs::write(dir.join("rules/world/scales.kdl"), format!("pack \"world\"\n\n{MARK}\n")).unwrap();
        let mine = before["rules/world/habits.kdl"].replace(MARK, "// Mine now.");
        std::fs::write(dir.join("rules/world/habits.kdl"), &mine).unwrap();
        // With no scales the world pack does not build, and the import says so and writes nothing.
        let error = into(&dir, &shipped(), false).err().expect("a tree without scales is refused").to_string();
        assert!(error.contains("missing runtime scale"), "{error}");
        std::fs::write(dir.join("rules/world/scales.kdl"), before["rules/world/scales.kdl"].replace("rung 20 \"uneasy\"", "rung 21 \"uneasy\"")).unwrap();
        let (_, kept) = into(&dir, &shipped(), false).unwrap_or_else(|error| panic!("the import lands: {error}"));
        assert_eq!(kept, ["rules/world/habits.kdl"]);
        let after = sources(&dir);
        assert_eq!(after["rules/world/habits.kdl"], mine);
        assert_eq!(after["rules/world/scales.kdl"], before["rules/world/scales.kdl"]);
        for (path, text) in &before { if !owns(path) { assert_eq!(after.get(path), Some(text), "{path} is as it was"); } }
        // Building the world pack leaves its lock, and that is all that is new.
        assert_eq!(after.keys().filter(|path| *path != "ids.lock").collect::<Vec<_>>(), before.keys().collect::<Vec<_>>());
        // And a dry run writes nothing at all.
        std::fs::write(dir.join("rules/world/conditions.kdl"), before["rules/world/conditions.kdl"].replace("lasts-minutes 600", "lasts-minutes 601")).unwrap();
        let changed = sources(&dir);
        let (imported, _) = into(&dir, &shipped(), true).unwrap();
        assert_eq!(imported.files.len(), 3);
        assert_eq!(sources(&dir), changed);
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }

    #[test]
    fn what_the_game_cannot_hold_yet_is_left_out_in_a_comment_and_nothing_else_is_changed() {
        let part: Part = serde_json::from_str(r#"{"part": "shared-rules", "cards": [
            {"card": "scale", "id": "stress", "quantity": "stress", "describe": "What has piled up.", "below": "calm", "rungs": [{"at": 0, "rank": null, "word": "easy"}, {"at": 149, "rank": null, "word": "uneasy"}, {"at": 950, "rank": "V", "word": "broken"}]},
            {"card": "scale", "id": "belief-age", "quantity": "age", "describe": "How old.", "below": "new", "rungs": [{"at": 199, "rank": null, "word": "fresh"}, {"at": 200, "rank": null, "word": "settled"}]},
            {"card": "scale", "id": "warmth", "quantity": "warmth", "describe": "How \"warm\".", "below": "cold", "rungs": [{"at": 100, "rank": null, "word": "civil"}]},
            {"card": "condition", "id": "keen", "name": "Keen", "slot": null, "describe": "Sharp for a while.", "lasts_minutes": 90, "graded": true, "modifiers": [
                {"stat": "perception", "kind": "flat", "amount": 1, "per_level": true}, {"stat": "speed:searching", "kind": "scale", "amount": 20, "per_level": false},
                {"stat": "speed:mixing", "kind": "scale", "amount": -30, "per_level": true}, {"stat": "habit-gain:tea", "kind": "scale", "amount": 40, "per_level": false},
                {"stat": "habit-gain:dice", "kind": "scale", "amount": 40, "per_level": false}, {"stat": "carry", "kind": "flat", "amount": 2, "per_level": false},
                {"stat": "enjoys:fishing", "kind": "scale", "amount": 60, "per_level": false}], "in_a_fight": null, "then": null},
            {"card": "habit", "id": "tea", "name": "Tea", "describe": "A cup at the same hour.", "gain_per_use": 30, "fade_per_day": 5, "tolerance_at": 310, "dependence_at": 610, "without": "keen", "dry_days_to_clear": 9},
            {"card": "pastime", "id": "fishing", "name": "Fishing", "describe": "An hour by the water.", "needs": "water", "fee": 0, "eases_per_hour": 8, "leaves": null, "company": "either", "liked_by": [], "also_gives": null}
        ]}"#).unwrap();
        let have = Inventory { skills: vec!["combat".to_owned(), "searching".to_owned()], ..Inventory::default() };
        let imported = import(&[part], &have);
        let text = |path: &str| imported.files.iter().find(|file| file.path == path).unwrap_or_else(|| panic!("{path} is written")).text.as_str();
        // Stress comes down from 0..1000 to 0..100 and a belief's age to whole days; no other scale moves.
        assert_eq!(text("rules/world/scales.kdl"), format!("pack \"world\"\n\n{MARK}\n// The scales that turn a number into a word for the reader.\n\nscale \"stress\" {{\n    quantity \"stress\"\n    describe \"What has piled up.\"\n    below \"calm\"\n    rung 5 \"easy\"\n    rung 19 \"uneasy\"\n    rung 100 \"broken\" rank=\"V\"\n}}\n\nscale \"belief-age\" {{\n    quantity \"age\"\n    describe \"How old.\"\n    below \"new\"\n    rung 1 \"fresh\"\n    rung 2 \"settled\"\n}}\n\nscale \"warmth\" {{\n    quantity \"warmth\"\n    describe \"How \\\"warm\\\".\"\n    below \"cold\"\n    rung 100 \"civil\"\n}}\n"));
        // A skill the world has and a habit the pack has are kept; a modifier that grows with
        // the grade is written as it is; what the game has no word for yet is a comment.
        assert_eq!(text("rules/world/conditions.kdl"), format!("pack \"world\"\n\n{MARK}\n// The timed states a person can be in, and what each does to them.\n\ncondition \"keen\" {{\n    title \"Keen\"\n    describe \"Sharp for a while.\"\n    lasts-minutes 90\n    graded #true\n    modifier stat=\"perception\" kind=\"flat\" amount=1 per-level=#true\n    modifier stat=\"speed:searching\" kind=\"scale\" amount=20\n    // speed:mixing (scale -30 per level) is left out: the world has no mixing skill yet\n    modifier stat=\"habit-gain:tea\" kind=\"scale\" amount=40\n    // habit-gain:dice (scale 40) is left out: the world has no dice habit yet\n    modifier stat=\"carry\" kind=\"flat\" amount=2\n    // enjoys:fishing (scale 60) is left out: the world has no enjoys:fishing stat yet\n}}\n"));
        assert!(text("rules/world/habits.kdl").ends_with("habit \"tea\" {\n    title \"Tea\"\n    describe \"A cup at the same hour.\"\n    gain-per-use 30\n    fade-per-day 5\n    tolerance-at 310\n    dependence-at 610\n    without \"keen\"\n    dry-days-to-clear 9\n}\n"));
        assert_eq!(imported.notes, ["scale stress: its rungs are written on 0 to 1000 and stress is carried on 0 to 100; each rung is written at (at + 50) / 10: 0 to 5, 149 to 19, 950 to 100",
            "scale belief-age: the age of a belief is read in whole days; each rung is written at at / 100: 199 to 1, 200 to 2",
            "condition keen: speed:mixing (scale -30 per level) is left out: the world has no mixing skill yet", "condition keen: habit-gain:dice (scale 40) is left out: the world has no dice habit yet",
            "condition keen: enjoys:fishing (scale 60) is left out: the world has no enjoys:fishing stat yet",
            "pastime cards (1) are checked and not imported; the game has nothing to hold them yet"]);
        assert!(OWNED.iter().all(|path| owns(path)) && !owns("rules/statuses.kdl") && !owns("rules/world/traits.kdl"));
    }
}
