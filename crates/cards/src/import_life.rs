//! Turns life cards into the content tree's own files.
//!
//! The rules of how people live (scales, conditions, habits, traits, backgrounds and
//! pastimes) each become one file of the world pack, written here in the cards' order
//! because source order is id order. The things people gather, make, eat and live in
//! are written by `import_goods`. The cast is not imported: its files are kept by hand.
//! What the import changes on the way, and what it leaves out, it says in its notes.

use hashbrown::HashMap;
use std::fmt::Write as _;
use std::path::Path;

use a2_content::stats::{Stat, StatError};

use crate::cards::Inventory;
use crate::import::{Imported, MARK, Written};
use crate::life::{Background, Card, Company, Condition, Family, Habit, Kind, Modifier, ModifierKind, Part, Pastime, Scale, Trait};

/// What the writer of one kind may look at: every card of the pack, and what the tree
/// held before any life pack was written into it.
pub(crate) struct Life<'a> {
    pub(crate) parts: &'a [Part],
    pub(crate) have: &'a Inventory,
}

impl<'a> Life<'a> {
    pub(crate) fn cards(&self) -> impl Iterator<Item = &'a Card> + use<'a> { self.parts.iter().flat_map(|part| &part.cards) }

    /// The cards of one floor's parts, or of the parts that belong to none.
    pub(crate) fn of(&self, floor: Option<u8>) -> Vec<&'a Card> {
        self.parts.iter().filter(|part| crate::life_check::floor_of(&part.part) == floor).flat_map(|part| &part.cards).collect()
    }

    /// Whether the tree already had an item under this id, so that a card with the id
    /// says more about that item and brings no item of its own.
    pub(crate) fn exists(&self, id: &str) -> bool { self.have.goods.iter().any(|good| good.id == id) }

    /// What the world calls the thing a card of one of these kinds has this id for: the
    /// name of the item the tree already had, or else the card's own.
    pub(crate) fn called(&self, kinds: &[Kind], id: &str) -> Option<String> {
        if let Some(good) = self.have.goods.iter().find(|good| good.id == id) { return Some(good.name.clone()); }
        self.cards().find(|card| kinds.contains(&card.kind()) && card.id() == id).and_then(|card| card.label()).map(str::to_owned)
    }
}

/// One kind's way into the tree: the file its cards become, what the file is in a line,
/// and the function that writes its declarations.
struct Sheet {
    kind: Kind,
    path: &'static str,
    about: &'static str,
    write: fn(&Life<'_>, &mut Vec<String>) -> String,
}

/// The kinds of rule, each with its file.
const SHEETS: &[Sheet] = &[
    Sheet { kind: Kind::Scale, path: "rules/world/scales.kdl", about: "The scales that turn a number into a word for the reader.", write: scales },
    Sheet { kind: Kind::Condition, path: "rules/world/conditions.kdl", about: "The timed states a person can be in, and what each does to them.", write: conditions },
    Sheet { kind: Kind::Habit, path: "rules/world/habits.kdl", about: "What repeated use turns into, and what going without it is.", write: habits },
    Sheet { kind: Kind::Trait, path: "rules/world/traits.kdl", about: "Who a person can be: the temperament axes everyone stands somewhere on, the gifts, flaws, fears, aptitudes and knacks a character sheet is bought from, and the ways of living a person comes by.", write: traits },
    Sheet { kind: Kind::Background, path: "rules/world/backgrounds.kdl", about: "The lives people had outside, and what each brought in with it.", write: backgrounds },
    Sheet { kind: Kind::Pastime, path: "rules/world/pastimes.kdl", about: "The ways to spend an hour that ease the nerves, and who enjoys which.", write: pastimes },
];

/// Whether a file of the tree, by its path from the root, is one a life pack writes.
pub fn owns(path: &str) -> bool {
    SHEETS.iter().any(|sheet| sheet.path == path) || crate::import_goods::SHARED_FILES.contains(&path)
        || path.strip_prefix("floors/").and_then(|rest| rest.split_once('/')).is_some_and(|(floor, file)| floor.parse::<u8>().is_ok() && crate::import_goods::FLOOR_FILES.contains(&file))
}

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

/// Which end of each scale the game reads is the good one. The cards carry words and
/// rungs; this is the game's to say, as where a rung is placed is.
const BETTER: &[(&str, &str)] = &[("gear-grade", "higher"), ("fare-grade", "higher"), ("skill-proficiency", "neither"), ("belief-confidence", "neither"), ("belief-age", "neither"),
    ("warmth", "higher"), ("trust", "higher"), ("respect", "higher"), ("stress", "lower"), ("health-between-fights", "higher"), ("fatigue", "lower"), ("success-chance", "higher"),
    ("home-comfort", "higher"), ("habit", "lower"), ("armor-protection", "higher")];

fn scales(life: &Life<'_>, notes: &mut Vec<String>) -> String {
    let mut out = String::new();
    for card in life.cards().filter_map(|card| match card { Card::Scale(card) => Some(card), _ => None }) { scale(card, notes, &mut out); }
    out
}

fn scale(card: &Scale, notes: &mut Vec<String>, out: &mut String) {
    if !out.is_empty() { out.push('\n'); }
    let measure = MEASURES.iter().find(|measure| measure.scale == card.id);
    // A card does not say which end of a scale is to a person's good; the game does, for the scales it reads.
    let better = BETTER.iter().find(|(scale, _)| *scale == card.id).map_or_else(|| { notes.push(format!("scale {}: the cards do not say which end is better, so it is written as neither", card.id)); "neither" }, |(_, better)| *better);
    let _ = writeln!(out, "scale {:?} {{\n    quantity {:?}\n    describe {:?}\n    below {:?}\n    better {better:?}", card.id, card.quantity, card.describe, card.below);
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

/// Why the game cannot hold a modifier on this stat yet, if it cannot. A skill, a stress
/// cause and a weapon type are ones the world pack defines; a habit and a pastime are ones of the
/// cards being imported, since those of the world are these cards and nothing else.
fn unheld(stat: &str, life: &Life<'_>) -> Option<String> {
    match Stat::parse(stat, |_| None, |_| None, |_| None, |_| None, |_| None) {
        Ok(_) => None,
        Err(StatError::Skill(skill)) => (!life.have.skills.contains(&skill)).then(|| format!("the world has no {skill} skill yet")),
        Err(StatError::Habit(habit)) => (!life.cards().any(|card| matches!(card, Card::Habit(card) if card.id == habit))).then(|| format!("the world has no {habit} habit yet")),
        Err(StatError::Cause(cause)) => (!life.have.stress_causes.contains(&cause)).then(|| format!("the world has no {cause} stress cause yet")),
        Err(StatError::WeaponType(kind)) => (!life.have.weapon_types.contains(&kind)).then(|| format!("the world has no {kind} weapon type yet")),
        Err(StatError::Stat(stat)) => Some(format!("the world has no {stat} stat yet")),
        // What is enjoyed and is no food group is a pastime.
        Err(StatError::Enjoyed(pastime)) => (!life.cards().any(|card| matches!(card, Card::Pastime(card) if card.id == pastime))).then(|| format!("the world has no {pastime} pastime yet")),
    }
}

/// A modifier as a comment says it when it is left out.
fn spelled(modifier: &Modifier) -> String {
    let kind = match modifier.kind { ModifierKind::Flat => "flat", ModifierKind::Scale => "scale" };
    format!("{} ({kind} {}{})", modifier.stat, modifier.amount, if modifier.per_level { " per level" } else { "" })
}

/// One modifier as the world pack writes it, or a comment in its place where the game
/// has nothing yet for it to act on. The comment is all that is lost: importing again
/// once the game has the thing writes the modifier.
fn modifier(owner: &str, modifier: &Modifier, life: &Life<'_>, notes: &mut Vec<String>, out: &mut String) {
    let kind = match modifier.kind { ModifierKind::Flat => "flat", ModifierKind::Scale => "scale" };
    if let Some(why) = unheld(&modifier.stat, life) {
        let left = format!("{} is left out: {why}", spelled(modifier));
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

/// The temperament axes the game's decisions know by another name than their cards'.
const AXES: [(&str, &str); 4] = [("courage", "boldness"), ("drive", "ambition"), ("steadfastness", "loyalty"), ("grasping", "greed")];

/// A trait's name in the world pack: its card's id, but for the axes the game has its own names for.
fn trait_name(id: &str) -> &str { AXES.iter().find(|(card, _)| *card == id).map_or(id, |(_, game)| game) }

/// What each fear is of in the game's own terms: the tags a kind of creature carries in a
/// fight, and places by their kind or by what their ground may be. A card says it only in
/// words, and a fear not listed here is of something no floor holds.
const FEARS: [(&str, &[&str], &[&str]); 4] = [("afraid-of-deep-water", &[], &["deep-water"]), ("afraid-of-dark-places", &[], &["labyrinth", "boss", "dark"]), ("afraid-of-heights", &[], &["heights"]), ("afraid-of-insects", &["insect"], &[])];

/// What a knack does is a technique of the fight, which a card cannot say: every knack
/// card carries a stand-in modifier on one of these in its place.
fn stand_in(card: &Trait, modifier: &Modifier) -> bool { card.family == Family::Knack && matches!(modifier.stat.as_str(), "speed:combat" | "reach:combat") }

/// Why a trait is not written, where it is not: everything it would do acts on
/// something the game does not have yet, so it would be a name and nothing more.
fn unwritten(card: &Trait, life: &Life<'_>) -> Option<String> {
    if card.family == Family::Temperament { return None; }
    let acting: Vec<&Modifier> = card.modifiers.iter().filter(|modifier| !stand_in(card, modifier)).collect();
    let mut whys: Vec<String> = acting.iter().filter_map(|modifier| unheld(&modifier.stat, life)).collect();
    if acting.is_empty() || whys.len() < acting.len() { return None; }
    whys.sort();
    whys.dedup();
    Some(whys.join("; "))
}

/// The traits of the pack that are not written, each with why.
fn unwritten_traits<'a>(life: &Life<'a>) -> HashMap<&'a str, String> {
    life.cards().filter_map(|card| match card { Card::Trait(card) => unwritten(card, life).map(|why| (card.id.as_str(), why)), _ => None }).collect()
}

fn traits(life: &Life<'_>, notes: &mut Vec<String>) -> String {
    let left = unwritten_traits(life);
    let mut out = String::new();
    for card in life.cards().filter_map(|card| match card { Card::Trait(card) => Some(card), _ => None }) {
        if !out.is_empty() { out.push('\n'); }
        match left.get(card.id.as_str()) {
            Some(why) => { let _ = writeln!(out, "// {} is not written: {why}", card.id); notes.push(format!("trait {}: not written: {why}", card.id)); }
            None => trait_card(card, life, &left, notes, &mut out),
        }
    }
    out
}

fn trait_card(card: &Trait, life: &Life<'_>, left: &HashMap<&str, String>, notes: &mut Vec<String>, out: &mut String) {
    let name = trait_name(&card.id);
    let owner = format!("trait {}", card.id);
    if name != card.id { notes.push(format!("{owner}: written as {name}, the name the game knows this axis by")); }
    let words = |words: &[String]| words.iter().map(|word| format!(" {word:?}")).collect::<String>();
    let _ = writeln!(out, "trait {name:?} {{\n    family {:?}\n    title {:?}\n    describe {:?}", card.family.name(), card.name, card.describe);
    if let Some(low) = &card.low { let _ = writeln!(out, "    low{}", words(low)); }
    if card.weight != 0 { let _ = writeln!(out, "    weight {}", card.weight); }
    // Five names that are one name say the trait has no names for its levels.
    let levels = if card.family != Family::Temperament && card.levels.windows(2).all(|pair| pair[0] == pair[1]) { &card.levels[..card.levels.len().min(1)] } else { &card.levels[..] };
    let _ = writeln!(out, "    levels{}", words(levels));
    match (card.family, &card.about) {
        (Family::Aptitude, Some(about)) if life.have.weapon_types.contains(about) => { let _ = writeln!(out, "    about-weapon {about:?}"); }
        (Family::Aptitude, Some(about)) => { let _ = writeln!(out, "    about-skill {about:?}"); }
        // A knack is the build node of its own name in the battle pack; the card's words for the technique stay on the card.
        (Family::Knack, Some(_)) => { let _ = writeln!(out, "    node {:?}", card.id); }
        (Family::Fear, Some(about)) => {
            let _ = writeln!(out, "    feared {about:?}");
            if let Some((_, creatures, places)) = FEARS.iter().find(|(id, _, _)| *id == card.id) {
                if !creatures.is_empty() { let _ = writeln!(out, "    fears-creature{}", creatures.iter().map(|tag| format!(" {tag:?}")).collect::<String>()); }
                if !places.is_empty() { let _ = writeln!(out, "    fears-place{}", places.iter().map(|kind| format!(" {kind:?}")).collect::<String>()); }
            }
        }
        _ => {}
    }
    for each in &card.modifiers {
        if stand_in(card, each) {
            let _ = writeln!(out, "    // {} is left out: what a knack does in a fight is given to it later", spelled(each));
            continue;
        }
        modifier(&owner, each, life, notes, out);
    }
    if let Some(opposite) = &card.opposite {
        if left.contains_key(opposite.as_str()) { let _ = writeln!(out, "    // opposite {opposite} is left out: that trait is not written yet"); notes.push(format!("{owner}: its opposite {opposite} is left out: that trait is not written yet")); }
        else { let _ = writeln!(out, "    opposite {:?}", trait_name(opposite)); }
    }
    if let Some(earned) = &card.earned_by { let _ = writeln!(out, "    earned-by {earned:?}"); }
    let _ = writeln!(out, "}}");
}

fn backgrounds(life: &Life<'_>, notes: &mut Vec<String>) -> String {
    let left = unwritten_traits(life);
    let mut out = String::new();
    for card in life.cards().filter_map(|card| match card { Card::Background(card) => Some(card), _ => None }) { background(card, &left, notes, &mut out); }
    out
}

fn background(card: &Background, left: &HashMap<&str, String>, notes: &mut Vec<String>, out: &mut String) {
    if !out.is_empty() { out.push('\n'); }
    let _ = writeln!(out, "background {:?} {{\n    title {:?}\n    ages {} {}\n    cost {}", card.id, card.name, card.age_min, card.age_max, card.cost);
    for grant in &card.grants {
        if left.contains_key(grant.held.as_str()) {
            let _ = writeln!(out, "    // grant {} (level {}) is left out: that trait is not written yet", grant.held, grant.level);
            notes.push(format!("background {}: grant {} (level {}) is left out: that trait is not written yet", card.id, grant.held, grant.level));
        } else { let _ = writeln!(out, "    grant {:?} level={}", trait_name(&grant.held), grant.level); }
    }
    for dish in &card.comfort_foods { let _ = writeln!(out, "    comfort-food {dish:?}"); }
    let _ = writeln!(out, "    first-line {:?}\n}}", card.first_line);
}

fn pastimes(life: &Life<'_>, notes: &mut Vec<String>) -> String {
    let left = unwritten_traits(life);
    let mut out = String::new();
    for card in life.cards().filter_map(|card| match card { Card::Pastime(card) => Some(card), _ => None }) { pastime(card, life, &left, notes, &mut out); }
    out
}

fn pastime(card: &Pastime, life: &Life<'_>, left: &HashMap<&str, String>, notes: &mut Vec<String>, out: &mut String) {
    if !out.is_empty() { out.push('\n'); }
    let owner = format!("pastime {}", card.id);
    let mut leave = |out: &mut String, what: String| { let _ = writeln!(out, "    // {what}"); notes.push(format!("{owner}: {what}")); };
    let _ = writeln!(out, "pastime {:?} {{\n    title {:?}\n    describe {:?}", card.id, card.name, card.describe);
    if let Some(needs) = &card.needs { let _ = writeln!(out, "    needs {needs:?}"); }
    let _ = writeln!(out, "    fee {}\n    eases-per-hour {}", card.fee, card.eases_per_hour);
    if let Some(leaves) = &card.leaves { let _ = writeln!(out, "    leaves {leaves:?}"); }
    let _ = writeln!(out, "    company {:?}", match card.company { Company::Alone => "alone", Company::Together => "together", Company::Either => "either" });
    for liking in &card.liked_by {
        if left.contains_key(liking.liker.as_str()) { leave(out, format!("liked by {} ({} a level) is left out: that trait is not written yet", liking.liker, liking.amount)); }
        else { let _ = writeln!(out, "    liked-by {:?} amount={}", trait_name(&liking.liker), liking.amount); }
    }
    // What an hour of it leaves besides ease is practice at a skill of the world, or a step along a habit of the pack.
    if let Some(gives) = &card.also_gives {
        if life.have.skills.contains(gives) { let _ = writeln!(out, "    also-gives-skill {gives:?}"); }
        else if life.cards().any(|other| matches!(other, Card::Habit(habit) if habit.id == *gives)) { let _ = writeln!(out, "    also-gives-habit {gives:?}"); }
        else { leave(out, format!("also gives {gives} is left out: the world has no skill and the pack no habit of that name")); }
    }
    let _ = writeln!(out, "}}");
}

/// The files a life pack becomes. Nothing is rescaled or capped beyond what the notes
/// say; in particular a modifier that grows with a grade is written as it is, because
/// the game itself bounds what one source may add to a fight attribute.
pub fn import(parts: &[Part], have: &Inventory) -> Imported {
    let life = Life { parts, have };
    let (mut files, mut notes) = (Vec::new(), Vec::new());
    for sheet in SHEETS {
        if !life.cards().any(|card| card.kind() == sheet.kind) { continue; }
        files.push(Written { path: sheet.path.to_owned(), text: format!("pack \"world\"\n\n{MARK}\n// {}\n\n{}", sheet.about, (sheet.write)(&life, &mut notes)) });
    }
    crate::import_goods::import(&life, &mut files, &mut notes);
    let cast = life.cards().filter(|card| card.kind() == Kind::CastMember).count();
    if cast > 0 { notes.push(format!("cast-member cards ({cast}) are checked and not imported: the cast's files are written and kept by hand")); }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Imported { files, notes, removes: Vec::new() }
}

/// The floors a pack's parts are of.
pub fn floors(parts: &[Part]) -> std::collections::BTreeSet<u8> { parts.iter().filter_map(|part| crate::life_check::floor_of(&part.part)).collect() }

/// Imports a life pack into a content tree and returns what was written and noted, and
/// the files kept because somebody had taken them over.
///
/// The cards are read against the tree as it was before any life pack was written into
/// it: what an earlier import brought is the pack's own and is written again, not
/// referred to. A floor the pack describes is read whether or not the tree builds it,
/// since its cards name that floor's zones, creatures and shops. Nothing of the tree
/// changes unless what the import writes builds.
pub fn into(tree: &Path, parts: &[Part], dry_run: bool) -> crate::Result<(Imported, Vec<String>)> {
    let reading = crate::import::Reading::of(tree, &floors(parts))?;
    let (inventory, _) = crate::import::authored(reading.path(), owns)?;
    let imported = import(parts, &inventory);
    if dry_run { return Ok((imported, Vec::new())); }
    let kept = crate::import::apply(tree, &imported, owns)?;
    Ok((imported, kept))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::tests::{root, tree};
    use std::collections::BTreeMap;

    /// The life of the shipped tree is one pack in two directories: the rules, the larder,
    /// the cast and the first floor arrived in one, the floors above it in the other.
    fn shipped() -> Vec<Part> {
        match crate::pack::read(&["content/cards/pack-02", "content/cards/pack-03/corrected"].map(|dir| root().join(dir))).unwrap() { crate::pack::Pack::Life(parts) => parts, crate::pack::Pack::Arsenal(..) => panic!("packs 02 and 03 are a life pack") }
    }

    /// How many cards of a kind the parts hold between them.
    fn count(parts: &[Part], kind: Kind) -> usize { parts.iter().flat_map(|part| &part.cards).filter(|card| card.kind() == kind).count() }

    /// Every source file of a tree by its path from the root.
    fn sources(dir: &Path) -> BTreeMap<String, String> {
        fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, String>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() { walk(root, &path, out); } else if path.extension().is_some_and(|extension| extension == "kdl") { out.insert(path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"), std::fs::read_to_string(&path).unwrap()); }
            }
        }
        let mut out = BTreeMap::new();
        walk(dir, dir, &mut out);
        out
    }

    fn kept_paths(before:&BTreeMap<String,String>,imported:&Imported)->Vec<String> {
        imported.files.iter().filter(|file|before.get(&file.path).is_some_and(|text|!text.lines().take(4).any(|line|line==MARK))).map(|file|file.path.clone()).collect()
    }

    #[test]
    fn imported_taverns_sell_drinks_and_keep_dishes_for_cooks() {
        let raw = || ["content/cards/pack-02", "content/cards/pack-03/corrected"].into_iter().flat_map(|dir| std::fs::read_dir(root().join(dir)).unwrap().map(|entry|entry.unwrap().path())).filter(|path|path.extension().is_some_and(|extension|extension=="json")).map(|path|{let bytes=std::fs::read(&path).unwrap();(path,bytes)}).collect::<BTreeMap<_,_>>();
        let before=raw();
        let parts=shipped();let have=Inventory::default();let life=Life {parts:&parts,have:&have};
        let imported=import(&parts,&have);
        let dishes:Vec<_>=life.cards().filter_map(|card|match card {Card::Dish(dish)=>Some(dish),_=>None}).collect();
        let shared=life.of(None);
        let feast:std::collections::BTreeSet<_>=shared.iter().filter_map(|card|match card {Card::FeastDay(day)=>Some(day.served.as_str()),_=>None}).collect();
        let fare:Vec<_>=shared.iter().filter_map(|card|match card {Card::Drink(drink) if drink.kind!=crate::life::DrinkKind::Draught&&!feast.contains(drink.id.as_str())=>Some(drink),_=>None}).collect();
        let text=imported.files.iter().map(|file|file.text.as_str()).collect::<Vec<_>>().join("\n");
        assert!(!dishes.is_empty()&&!fare.is_empty());
        for dish in &dishes {
            assert!(text.contains(&format!("dish {:?} {{",dish.name)),"{} keeps its dish definition",dish.id);
            assert!(text.contains(&format!("recipe {:?} {{",dish.id)),"{} keeps its cooking recipe",dish.id);
        }
        let mut towns=0;
        for town in life.cards().filter_map(|card|match card {Card::Town(town)=>Some(town),_=>None}) {
            towns+=1;
            let start=format!("vendor {:?} {{",format!("{}-tavern",town.zone));
            let shelf=text.split_once(&start).unwrap().1.split_once("\n}").unwrap().0;
            for dish in &dishes {assert!(!shelf.contains(&format!("stock {:?} ",dish.name)),"{} must be cooked rather than stocked by {}",dish.name,town.zone);}
            for drink in &fare {assert!(shelf.contains(&format!("stock {:?} price={}",drink.name,drink.price)),"{} keeps shared drink {}",town.zone,drink.id);}
            let house=life.cards().find_map(|card|match card {Card::Drink(drink) if drink.id==town.house_drink=>Some(drink),_=>None}).unwrap();
            assert!(shelf.contains(&format!("stock {:?} price={}",house.name,house.price)),"{} keeps its house drink",town.zone);
            let house_dish=life.called(&[Kind::Dish],&town.house_dish).unwrap();
            let place=text.split_once(&format!("town {:?} {{",town.zone)).unwrap().1.split_once("\n}").unwrap().0;
            assert!(place.contains(&format!("house-dish {house_dish:?}")),"{} keeps its house dish metadata",town.zone);
        }
        assert!(towns>0);
        assert_eq!(raw(),before,"received cards retain their exact bytes");
    }

    #[test]
    fn importing_the_shipped_life_pack_into_the_shipped_tree_changes_nothing() {
        let dir = tree("life");
        let before = sources(&dir);
        let (imported, kept) = into(&dir, &shipped(), false).unwrap_or_else(|error| panic!("the import lands: {error}"));
        assert_eq!(kept,kept_paths(&before,&imported));
        // Imported files still match their cards; files maintained by hand retain their exact source.
        for file in &imported.files {
            assert!(owns(&file.path), "{} is a life pack's file", file.path);
            assert!(file.text.lines().take(4).any(|line| line == MARK), "{} carries the mark", file.path);
            if !kept.contains(&file.path) {assert_eq!(before.get(&file.path), Some(&file.text), "{} is as the import writes it", file.path);}
        }
        assert_eq!(sources(&dir), before);
        let written: Vec<&str> = imported.files.iter().map(|file| file.path.as_str()).collect();
        for path in before.keys().filter(|path| owns(path)) { assert!(written.contains(&path.as_str()), "{path} is a life pack's file and the pack writes it"); }
        for path in ["floors/1/town.kdl", "floors/1/workshop.kdl", "floors/2/waters.kdl", "floors/10/library.kdl", "larder/drinks.kdl", "rules/world/pastimes.kdl", "rules/world/scales.kdl", "rules/world/traits.kdl"] { assert!(written.contains(&path), "{path} is written"); }
        // What is counted below is the first floor's and no floor's, so the copy is built from
        // its first floor alone; the cards of every floor are counted where every floor is built.
        crate::import::tests::lists(&dir, "1");
        let world = a2_cardinal::compile(&dir).unwrap_or_else(|error| panic!("the world pack compiles: {error:?}"));
        assert_eq!(world.floors.iter().map(|floor| floor.number).collect::<Vec<_>>(), [1]);
        let built: Vec<Part> = shipped().into_iter().filter(|part| crate::life_check::floor_of(&part.part).is_none_or(|floor| floor == 1)).collect();
        let declarations=a2_cardinal::declarations(&dir).unwrap();
        let declared_names=|category:&str|declarations.iter().filter(|entry|entry.facet=="world"&&entry.category==category).map(|entry|entry.name.clone()).collect::<std::collections::BTreeSet<_>>();
        // Imported conditions coexist with the actual authored medicine and expedition conditions.
        assert_eq!((world.scales.len(), world.habits.len()), (16, 4));
        let conditions:std::collections::BTreeSet<_>=world.conditions.iter().map(|condition|condition.name.clone()).collect();
        assert_eq!(conditions,declared_names("condition"),"every authored condition has its compiled entry");
        for card in built.iter().flat_map(|part|&part.cards).filter(|card|card.kind()==Kind::Condition) {assert!(conditions.contains(&card.id()),"{} is compiled from its card",card.id());}
        let rungs = |name: &str| world.scales.iter().find(|scale| scale.name == name).unwrap().rungs.iter().map(|rung| rung.at).collect::<Vec<_>>();
        assert_eq!(rungs("stress"), [20, 40, 60, 80, 95]);
        assert_eq!(rungs("belief-age"), [1, 3, 5, 7, 9]);
        assert_eq!(rungs("fatigue"), [150, 350, 550, 750, 900]);
        // Every card of a kind the world has a table for is in its table.
        let cards = |kind: Kind| count(&built, kind);
        // The tree also holds a tavern's four house events, written by hand: song, quiz and
        // storytelling nights and the feast-day gathering.
        assert_eq!(world.pastimes.len(), cards(Kind::Pastime) + 4);
        assert_eq!(world.backgrounds.len(), cards(Kind::Background));
        // Carded axes and traits coexist with every authored fighting style and earned way of life.
        let traits=world.traits.iter().map(|trait_def|trait_def.name.clone()).collect::<std::collections::BTreeSet<_>>();
        assert_eq!(traits,declared_names("trait"));
        for card in built.iter().flat_map(|part|&part.cards).filter(|card|card.kind()==Kind::Trait) {let id=card.id();assert!(traits.contains(trait_name(&id)),"{id} has its actual typed trait entry");}
        for (category,names) in [
            ("material",world.materials.iter().map(|entry|world.items[entry.item.index()].name.clone()).collect::<std::collections::BTreeSet<_>>()),
            ("key",world.keys.iter().map(|entry|world.items[entry.item.index()].name.clone()).collect()),
            ("ingredient",world.ingredients.iter().map(|entry|world.items[entry.item.index()].name.clone()).collect()),
            ("fish",world.fish.iter().map(|entry|world.items[entry.item.index()].name.clone()).collect()),
            ("water",world.waters.iter().map(|entry|entry.name.clone()).collect()),
            ("dish",world.dishes.iter().map(|entry|world.items[entry.item.index()].name.clone()).collect()),
            ("drink",world.drinks.iter().map(|entry|world.items[entry.item.index()].name.clone()).collect()),
        ] {assert_eq!(names,declared_names(category),"each {category} declaration keeps its typed entry");}
        // Authored remedies, tools and books remain beside the incoming recipes and shelves.
        let recipes=world.recipes.iter().map(|recipe|recipe.name.clone()).collect::<std::collections::BTreeSet<_>>();assert_eq!(recipes,declared_names("recipe"));
        for card in built.iter().flat_map(|part|&part.cards).filter(|card|card.kind()==Kind::Recipe) {assert!(recipes.contains(&card.id()),"{} remains a compiled recipe",card.id());}
        assert_eq!(world.tools.iter().map(|tool|world.items[tool.item.index()].name.clone()).collect::<std::collections::BTreeSet<_>>(),declared_names("tool"));
        assert_eq!(world.books.iter().map(|book|world.items[book.item.index()].name.clone()).collect::<std::collections::BTreeSet<_>>(),declared_names("book"));
        for (category,names) in [
            ("furnishing",world.furnishings.iter().map(|entry|world.items[entry.item.index()].name.clone()).collect::<std::collections::BTreeSet<_>>()),
            ("chest",world.chests.iter().map(|entry|entry.name.clone()).collect()),
            ("dwelling",world.dwellings.iter().map(|entry|entry.name.clone()).collect()),
            ("vista",world.vistas.iter().map(|entry|entry.name.clone()).collect()),
            ("town",world.towns.iter().map(|entry|world.locations[entry.location.index()].name.clone()).collect()),
            ("floor-life",world.floor_lives.iter().map(|entry|entry.floor.to_string()).collect()),
            ("feast-day",world.feast_days.iter().map(|entry|entry.name.clone()).collect()),
            ("errand",world.errands.iter().map(|entry|entry.name.clone()).collect()),
        ] {assert_eq!(names,declared_names(category),"each {category} declaration keeps its typed entry");}
        // Each rule the import applies is said once.
        for note in ["scale stress: its rungs are written on 0 to 1000 and stress is carried on 0 to 100; each rung is written at (at + 50) / 10: 150 to 20, 350 to 40, 550 to 60, 750 to 80, 900 to 95",
            "scale belief-age: the age of a belief is read in whole days; each rung is written at at / 100: 100 to 1, 300 to 3, 500 to 5, 700 to 7, 900 to 9",
            "trait courage: written as boldness, the name the game knows this axis by",
            "cast-member cards (35) are checked and not imported: the cast's files are written and kept by hand"] {
            assert_eq!(imported.notes.iter().filter(|known| *known == note).count(), 1, "`{note}` among {:#?}", imported.notes);
        }
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }

    /// The packs may be built from fewer floors than the tree holds, and then nothing that
    /// runs the game would notice the life of the floors above them ceasing to compile.
    /// Built with every floor the tree holds, the three packs compile and hold to one
    /// another, and every card of every floor is in its table.
    #[test]
    fn the_life_of_the_floors_nobody_builds_compiles_with_every_card_in_its_table() {
        let dir = tree("life-every-floor");
        let whole = crate::import::Reading::whole(&dir).unwrap();
        let world = a2_cardinal::compile(whole.path()).unwrap_or_else(|error| panic!("the world pack compiles with every floor: {error:?}"));
        let battle = a2_cardinal::battle::compile_battle(whole.path()).unwrap_or_else(|error| panic!("the battle pack compiles with every floor: {error:?}"));
        a2_cardinal::battle::text::compile_text(whole.path(), &battle).unwrap_or_else(|error| panic!("the narration pack compiles with every floor: {error:?}"));
        a2_cardinal::battle::check_bridge(&world, &battle).unwrap_or_else(|error| panic!("every world thing of every floor has its battle counterpart: {error:?}"));
        let parts = shipped();
        let floors = floors(&parts);
        assert_eq!(floors.iter().copied().collect::<Vec<_>>(), (1..=10).collect::<Vec<u8>>(), "the pack says how each of the ten floors is lived on");
        assert_eq!(world.floors.iter().map(|floor| floor.number).collect::<Vec<_>>(), floors.iter().copied().collect::<Vec<_>>());
        let cards = |kind: Kind| count(&parts, kind);
        // The larder also holds food written by hand beside the carded: each floor's named
        // finds, dishes and drinks, the favourite dishes of home and the provisions carried
        // out. They are the things declared outside every file a life pack writes.
        let by_hand: std::collections::BTreeSet<String> = a2_cardinal::declarations(whole.path()).unwrap().into_iter().filter(|found| found.facet == "world" && found.category == "item" && !owns(&found.path)).map(|found| found.name).collect();
        let written_by_hand = |items: &mut dyn Iterator<Item = usize>| items.filter(|&item| by_hand.contains(&world.items[item].name)).count();
        let hand = (written_by_hand(&mut world.ingredients.iter().map(|def| def.item.index())), written_by_hand(&mut world.dishes.iter().map(|def| def.item.index())), written_by_hand(&mut world.drinks.iter().map(|def| def.item.index())));
        assert!(hand.0 > 0 && hand.1 > 0 && hand.2 > 0, "the larder holds food written by hand: {hand:?}");
        assert_eq!((world.materials.len(), world.keys.len(), world.ingredients.len()), (cards(Kind::Material), cards(Kind::Key), cards(Kind::Ingredient) + hand.0));
        assert_eq!((world.fish.len(), world.waters.len()), (cards(Kind::Fish), cards(Kind::Water)));
        // A draught is carded as a drink and lands on the remedy shelf, not the drinks table.
        let draughts = parts.iter().flat_map(|part| &part.cards).filter(|card| matches!(card, Card::Drink(drink) if drink.kind == crate::life::DrinkKind::Draught)).count();
        // Drinks mixed to order at a bar are written by hand in the drinks file the cards also describe.
        assert!(world.dishes.len() >= cards(Kind::Dish) + hand.1 && world.drinks.len() >= cards(Kind::Drink) - draughts + hand.2);
        // The tree also holds recipes written by hand and not carded (the remedies and field tools), so the cards' are among the world's and not all of them.
        assert!(world.recipes.iter().filter(|recipe| !world.bespoke(recipe)).count() >= cards(Kind::Recipe) + cards(Kind::Dish) + cards(Kind::Drink));
        // So are the first floor's lights, a torch and a lantern.
        let lights = written_by_hand(&mut world.tools.iter().map(|def| def.item.index()));
        assert_eq!((world.tools.len(), world.furnishings.len()), (cards(Kind::Tool) + lights, cards(Kind::Furnishing)));
        // The two books of the remedy shelf are written by hand.
        assert!(world.books.len() >= cards(Kind::Book));
        assert_eq!(world.chests.len(), cards(Kind::Chest));
        // Twelve further places to live on each of the ten floors are the frontier packs' additions,
        // and the cookshops beside them are written by hand.
        assert!(world.dwellings.len() >= cards(Kind::Dwelling) + 120, "every dwelling card and every frontier addition is in the table");
        assert_eq!((world.vistas.len(), world.towns.len()), (cards(Kind::Vista), cards(Kind::Town)));
        assert_eq!((world.floor_lives.len(), world.errands.len()), (cards(Kind::FloorLife), cards(Kind::Errand)));
        assert_eq!(world.floor_lives.iter().map(|life| life.floor).collect::<std::collections::BTreeSet<_>>(), floors);
        // A made weapon is measured against what its own floor's shops sell, not the best in
        // the tree: the second floor's rare spear is one point of a card's power above the
        // spear its smith sells, which is two points in a fight.
        let power = |name: &str| battle.equipment.iter().find(|equipment| equipment.name == name).and_then(|equipment| match &equipment.kind { a2_battle::pack::EquipKind::Weapon(weapon) => Some(weapon.power), a2_battle::pack::EquipKind::Armor(_) => None }).unwrap_or_else(|| panic!("{name} is a weapon of the battle pack"));
        assert_eq!(power("horn-ferrule-spear"), power("redstone-spear") + 2);
        drop(whole);
        std::fs::remove_dir_all(dir.parent().unwrap()).unwrap();
    }

    #[test]
    fn importing_a_life_pack_touches_no_file_but_its_own() {
        let dir = tree("life-beside");
        let before = sources(&dir);
        let arsenal = before.iter().filter(|(path, text)| !owns(path) && text.lines().take(4).any(|line| line == MARK)).count();
        assert!(arsenal > 0, "the shipped tree holds files an arsenal pack wrote");
        // A stale file of its own is replaced; one somebody took over is kept as it is.
        let stale=before["rules/world/habits.kdl"].replace("gain-per-use 24", "gain-per-use 25");assert_ne!(stale,before["rules/world/habits.kdl"],"the fixture actually changes a marked rule");
        std::fs::write(dir.join("rules/world/habits.kdl"), stale).unwrap();
        assert!(before["rules/world/furnishings.kdl"].lines().take(4).any(|line|line==MARK),"the controlled furnishings file is imported");
        let mine = before["rules/world/furnishings.kdl"].replace(MARK, "// Mine now.");
        assert_ne!(mine,before["rules/world/furnishings.kdl"],"the fixture actually takes over a marked file");
        std::fs::write(dir.join("rules/world/furnishings.kdl"), &mine).unwrap();
        let changed=sources(&dir);
        let (imported, kept) = into(&dir, &shipped(), false).unwrap_or_else(|error| panic!("the import lands: {error}"));
        assert_eq!(kept,kept_paths(&changed,&imported));
        assert!(kept.iter().any(|path|path=="rules/world/furnishings.kdl"));
        let after = sources(&dir);
        assert_eq!(after["rules/world/furnishings.kdl"], mine);
        assert_eq!(after["rules/world/habits.kdl"], before["rules/world/habits.kdl"]);
        for path in &kept {assert_eq!(after.get(path),changed.get(path),"{path} stays exactly as its owner wrote it");}
        for (path, text) in &before { if !owns(path) { assert_eq!(after.get(path), Some(text), "{path} is as it was"); } }
        assert_eq!(after.keys().collect::<Vec<_>>(), before.keys().collect::<Vec<_>>());
        // With no scales the world pack does not build: the import says so and changes nothing.
        std::fs::write(dir.join("rules/world/furnishings.kdl"), &before["rules/world/furnishings.kdl"]).unwrap();
        std::fs::write(dir.join("rules/world/scales.kdl"), format!("pack \"world\"\n\n{MARK}\n")).unwrap();
        let broken = sources(&dir);
        let error = into(&dir, &shipped(), false).err().expect("a tree without scales is refused").to_string();
        assert!(error.contains("missing runtime scale"), "{error}");
        assert_eq!(sources(&dir), broken);
        std::fs::write(dir.join("rules/world/scales.kdl"), &before["rules/world/scales.kdl"]).unwrap();
        // And a dry run writes nothing at all.
        std::fs::write(dir.join("rules/world/conditions.kdl"), before["rules/world/conditions.kdl"].replace("lasts-minutes 600", "lasts-minutes 601")).unwrap();
        let changed = sources(&dir);
        let (imported, _) = into(&dir, &shipped(), true).unwrap();
        assert!(imported.files.len() > 10);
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
                {"stat": "enjoys:fishing", "kind": "scale", "amount": 60, "per_level": false}, {"stat": "enjoys:golf", "kind": "scale", "amount": 60, "per_level": false}], "in_a_fight": null, "then": null},
            {"card": "habit", "id": "tea", "name": "Tea", "describe": "A cup at the same hour.", "gain_per_use": 30, "fade_per_day": 5, "tolerance_at": 310, "dependence_at": 610, "without": "keen", "dry_days_to_clear": 9},
            {"card": "trait", "id": "courage", "family": "temperament", "name": "Courage", "low": ["a", "b", "c", "d", "e"], "levels": ["f", "g", "h", "i", "j"], "weight": 0, "describe": "Stepping toward it.", "modifiers": [], "opposite": null, "about": null, "earned_by": null},
            {"card": "trait", "id": "neat", "family": "gift", "name": "Neat", "low": null, "levels": ["Neat", "Neat", "Neat", "Neat", "Neat"], "weight": 2, "describe": "Tidy.", "modifiers": [{"stat": "speed:searching", "kind": "scale", "amount": 10, "per_level": true}, {"stat": "speed:mixing", "kind": "scale", "amount": 10, "per_level": true}], "opposite": "messy", "about": null, "earned_by": null},
            {"card": "trait", "id": "messy", "family": "flaw", "name": "Messy", "low": null, "levels": ["Messy", "Messy", "Messy", "Messy", "Messy"], "weight": -2, "describe": "Not tidy.", "modifiers": [{"stat": "speed:mixing", "kind": "scale", "amount": -10, "per_level": true}], "opposite": "neat", "about": null, "earned_by": null},
            {"card": "trait", "id": "knack-lunge", "family": "knack", "name": "Lunge", "low": null, "levels": ["Lunge", "Lunge", "Lunge", "Lunge", "Lunge"], "weight": 1, "describe": "Goes in.", "modifiers": [{"stat": "speed:combat", "kind": "scale", "amount": 10, "per_level": true}], "opposite": null, "about": "the lunge", "earned_by": null},
            {"card": "trait", "id": "afraid-of-geese", "family": "fear", "name": "Afraid of geese", "low": null, "levels": ["Afraid of geese", "Afraid of geese", "Afraid of geese", "Afraid of geese", "Afraid of geese"], "weight": -1, "describe": "Reasonably.", "modifiers": [{"stat": "stress-gain:fear", "kind": "scale", "amount": 25, "per_level": true}], "opposite": null, "about": "geese", "earned_by": null},
            {"card": "trait", "id": "angler", "family": "lifestyle", "name": "Angler", "low": null, "levels": ["Dabbler", "Angler", "Fisher", "Old hand", "Legend"], "weight": 0, "describe": "Fishes.", "modifiers": [{"stat": "enjoys:fishing", "kind": "scale", "amount": 60, "per_level": true}], "opposite": null, "about": null, "earned_by": "Twenty hours with a line in the water."},
            {"card": "background", "id": "clerk", "name": "Clerk", "age_min": 20, "age_max": 60, "cost": 2, "grants": [{"trait": "neat", "level": 1}, {"trait": "messy", "level": 2}], "comfort_foods": ["rice", "soup"], "first_line": "a {age}-year-old clerk"},
            {"card": "pastime", "id": "fishing", "name": "Fishing", "describe": "An hour by the water.", "needs": "water", "fee": 0, "eases_per_hour": 8, "leaves": null, "company": "either", "liked_by": [{"trait": "angler", "amount": 100}, {"trait": "messy", "amount": 20}], "also_gives": "tea"},
            {"card": "pastime", "id": "search", "name": "Looking about", "describe": "An hour of it.", "needs": null, "fee": 2, "eases_per_hour": 5, "leaves": "keen", "company": "alone", "liked_by": [{"trait": "courage", "amount": 10}], "also_gives": "searching"},
            {"card": "pastime", "id": "idling", "name": "Idling", "describe": "An hour of nothing.", "needs": null, "fee": 0, "eases_per_hour": 4, "leaves": null, "company": "together", "liked_by": [], "also_gives": "golf"}
        ]}"#).unwrap();
        let have = Inventory { skills: vec!["combat".to_owned(), "searching".to_owned()], stress_causes: vec!["fear".to_owned()], ..Inventory::default() };
        let imported = import(&[part], &have);
        let text = |path: &str| imported.files.iter().find(|file| file.path == path).unwrap_or_else(|| panic!("{path} is written")).text.as_str();
        // Stress comes down from 0..1000 to 0..100 and a belief's age to whole days; no other scale moves.
        assert_eq!(text("rules/world/scales.kdl"), format!("pack \"world\"\n\n{MARK}\n// The scales that turn a number into a word for the reader.\n\nscale \"stress\" {{\n    quantity \"stress\"\n    describe \"What has piled up.\"\n    below \"calm\"\n    better \"lower\"\n    rung 5 \"easy\"\n    rung 19 \"uneasy\"\n    rung 100 \"broken\" rank=\"V\"\n}}\n\nscale \"belief-age\" {{\n    quantity \"age\"\n    describe \"How old.\"\n    below \"new\"\n    better \"neither\"\n    rung 1 \"fresh\"\n    rung 2 \"settled\"\n}}\n\nscale \"warmth\" {{\n    quantity \"warmth\"\n    describe \"How \\\"warm\\\".\"\n    below \"cold\"\n    better \"higher\"\n    rung 100 \"civil\"\n}}\n"));
        // A skill the world has and a habit and a pastime the pack has are kept; a modifier that
        // grows with the grade is written as it is; what the game has no word for yet is a comment.
        assert_eq!(text("rules/world/conditions.kdl"), format!("pack \"world\"\n\n{MARK}\n// The timed states a person can be in, and what each does to them.\n\ncondition \"keen\" {{\n    title \"Keen\"\n    describe \"Sharp for a while.\"\n    lasts-minutes 90\n    graded #true\n    modifier stat=\"perception\" kind=\"flat\" amount=1 per-level=#true\n    modifier stat=\"speed:searching\" kind=\"scale\" amount=20\n    // speed:mixing (scale -30 per level) is left out: the world has no mixing skill yet\n    modifier stat=\"habit-gain:tea\" kind=\"scale\" amount=40\n    // habit-gain:dice (scale 40) is left out: the world has no dice habit yet\n    modifier stat=\"carry\" kind=\"flat\" amount=2\n    modifier stat=\"enjoys:fishing\" kind=\"scale\" amount=60\n    // enjoys:golf (scale 60) is left out: the world has no golf pastime yet\n}}\n"));
        assert!(text("rules/world/habits.kdl").ends_with("habit \"tea\" {\n    title \"Tea\"\n    describe \"A cup at the same hour.\"\n    gain-per-use 30\n    fade-per-day 5\n    tolerance-at 310\n    dependence-at 610\n    without \"keen\"\n    dry-days-to-clear 9\n}\n"));
        // An axis takes the game's name; one name five times is one name; a knack's stand-in is
        // dropped and its build node named; a trait with nothing left to do is not written,
        // and whoever named it says so in its place.
        let traits = text("rules/world/traits.kdl");
        assert!(traits.ends_with("\n\ntrait \"boldness\" {\n    family \"temperament\"\n    title \"Courage\"\n    describe \"Stepping toward it.\"\n    low \"a\" \"b\" \"c\" \"d\" \"e\"\n    levels \"f\" \"g\" \"h\" \"i\" \"j\"\n}\n\ntrait \"neat\" {\n    family \"gift\"\n    title \"Neat\"\n    describe \"Tidy.\"\n    weight 2\n    levels \"Neat\"\n    modifier stat=\"speed:searching\" kind=\"scale\" amount=10 per-level=#true\n    // speed:mixing (scale 10 per level) is left out: the world has no mixing skill yet\n    // opposite messy is left out: that trait is not written yet\n}\n\n// messy is not written: the world has no mixing skill yet\n\ntrait \"knack-lunge\" {\n    family \"knack\"\n    title \"Lunge\"\n    describe \"Goes in.\"\n    weight 1\n    levels \"Lunge\"\n    node \"knack-lunge\"\n    // speed:combat (scale 10 per level) is left out: what a knack does in a fight is given to it later\n}\n\ntrait \"afraid-of-geese\" {\n    family \"fear\"\n    title \"Afraid of geese\"\n    describe \"Reasonably.\"\n    weight -1\n    levels \"Afraid of geese\"\n    feared \"geese\"\n    modifier stat=\"stress-gain:fear\" kind=\"scale\" amount=25 per-level=#true\n}\n\ntrait \"angler\" {\n    family \"lifestyle\"\n    title \"Angler\"\n    describe \"Fishes.\"\n    levels \"Dabbler\" \"Angler\" \"Fisher\" \"Old hand\" \"Legend\"\n    modifier stat=\"enjoys:fishing\" kind=\"scale\" amount=60 per-level=#true\n    earned-by \"Twenty hours with a line in the water.\"\n}\n"), "{traits}");
        assert!(text("rules/world/backgrounds.kdl").ends_with("\n\nbackground \"clerk\" {\n    title \"Clerk\"\n    ages 20 60\n    cost 2\n    grant \"neat\" level=1\n    // grant messy (level 2) is left out: that trait is not written yet\n    comfort-food \"rice\"\n    comfort-food \"soup\"\n    first-line \"a {age}-year-old clerk\"\n}\n"));
        let pastimes = text("rules/world/pastimes.kdl");
        assert!(pastimes.ends_with("\n\npastime \"fishing\" {\n    title \"Fishing\"\n    describe \"An hour by the water.\"\n    needs \"water\"\n    fee 0\n    eases-per-hour 8\n    company \"either\"\n    liked-by \"angler\" amount=100\n    // liked by messy (20 a level) is left out: that trait is not written yet\n    also-gives-habit \"tea\"\n}\n\npastime \"search\" {\n    title \"Looking about\"\n    describe \"An hour of it.\"\n    fee 2\n    eases-per-hour 5\n    leaves \"keen\"\n    company \"alone\"\n    liked-by \"boldness\" amount=10\n    also-gives-skill \"searching\"\n}\n\npastime \"idling\" {\n    title \"Idling\"\n    describe \"An hour of nothing.\"\n    fee 0\n    eases-per-hour 4\n    company \"together\"\n    // also gives golf is left out: the world has no skill and the pack no habit of that name\n}\n"), "{pastimes}");
        assert_eq!(imported.notes, ["scale stress: its rungs are written on 0 to 1000 and stress is carried on 0 to 100; each rung is written at (at + 50) / 10: 0 to 5, 149 to 19, 950 to 100",
            "scale belief-age: the age of a belief is read in whole days; each rung is written at at / 100: 199 to 1, 200 to 2",
            "condition keen: speed:mixing (scale -30 per level) is left out: the world has no mixing skill yet", "condition keen: habit-gain:dice (scale 40) is left out: the world has no dice habit yet",
            "condition keen: enjoys:golf (scale 60) is left out: the world has no golf pastime yet",
            "trait courage: written as boldness, the name the game knows this axis by",
            "trait neat: speed:mixing (scale 10 per level) is left out: the world has no mixing skill yet", "trait neat: its opposite messy is left out: that trait is not written yet",
            "trait messy: not written: the world has no mixing skill yet",
            "background clerk: grant messy (level 2) is left out: that trait is not written yet",
            "pastime fishing: liked by messy (20 a level) is left out: that trait is not written yet",
            "pastime idling: also gives golf is left out: the world has no skill and the pack no habit of that name"]);
        assert!(owns("rules/world/scales.kdl") && owns("rules/world/traits.kdl") && owns("larder/dishes.kdl") && owns("floors/3/workshop.kdl") && !owns("rules/statuses.kdl") && !owns("floors/3/items.kdl") && !owns("cast/asuna.kdl"));
    }
}
