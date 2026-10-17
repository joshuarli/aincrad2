//! A directory of card parts is one pack, and a pack is of one of two kinds. A pack
//! whose parts arrived at different times lies in several directories, read together.
//!
//! An arsenal pack says how the floors are fought: floors, zones, weapon types,
//! techniques, statuses, body plans, creatures, bosses, items, quests and vendors. A
//! life pack says how they are lived on. The two share no kind of card, so the cards
//! themselves say which a directory is; both name floor parts `floor-01`, `floor-02` and
//! so on, so the part names alone would not.
//!
//! A frontier pack rewrites floors of an arsenal pack and adds what they lack to be
//! climbed. Its parts are told by their names (`floor-02-bestiary`), since half its
//! kinds of card are the arsenal's own, and it is read beside the arsenal pack it
//! rewrites: the two are one pack in two directories. A floor above the tenth is the one
//! exception, since no arsenal pack describes it: its frontier parts are a pack alone.

use std::path::Path;

use crate::cards::PackPart;
use crate::{frontier, life};

/// The kinds of card an arsenal pack holds, as a card's `card` field spells them.
const ARSENAL: [&str; 13] = ["floor", "zone", "weapon-type", "weapon", "armor", "move", "status", "body-plan", "monster", "boss", "item", "quest", "vendor"];

pub enum Pack {
    /// An arsenal pack, and the parts of the frontier pack read beside it, if any.
    Arsenal(Vec<PackPart>, Vec<frontier::Part>),
    Life(Vec<life::Part>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort { Arsenal, Life }

impl Sort {
    fn name(self) -> &'static str { match self { Sort::Arsenal => "arsenal", Sort::Life => "life" } }
    fn pack(self) -> &'static str { match self { Sort::Arsenal => "an arsenal pack", Sort::Life => "a life pack" } }
}

/// Which kind of pack a part's text belongs to, with the card that says so: `None` for
/// a part with no cards, which fits either.
fn sort(name: &str, text: &str) -> Result<Option<(Sort, String)>, String> {
    let value: serde_json::Value = serde_json::from_str(text).map_err(|error| format!("{name}: {error}"))?;
    let mut told: Option<(Sort, String)> = None;
    for card in value.get("cards").and_then(serde_json::Value::as_array).into_iter().flatten() {
        // A card that does not say what it is is left to the strict reading to refuse.
        let Some(kind) = card.get("card").and_then(serde_json::Value::as_str) else { continue; };
        let sort = if ARSENAL.contains(&kind) { Sort::Arsenal } else if life::Kind::ALL.iter().any(|known| known.name() == kind) { Sort::Life } else { return Err(format!("{name}: `{kind}` is not a kind of card")); };
        match &told {
            Some((first, by)) if *first != sort => return Err(format!("{name}: holds the {} card `{by}` beside the {} card `{kind}`; a pack is of one kind", first.name(), sort.name())),
            Some(_) => {}
            None => told = Some((sort, kind.to_owned())),
        }
    }
    Ok(told)
}

/// Reads the named part texts as one pack.
pub fn parse(files: &[(String, String)]) -> Result<Pack, String> {
    // A frontier part is known by its name, whatever its cards.
    let named = |text: &str| serde_json::from_str::<serde_json::Value>(text).ok().and_then(|value| value.get("part").and_then(serde_json::Value::as_str).map(str::to_owned));
    let (rewrites, files): (Vec<&(String, String)>, Vec<&(String, String)>) = files.iter().partition(|(_, text)| named(text).is_some_and(|part| frontier::part_of(&part).is_some()));
    let files: Vec<(String, String)> = files.into_iter().cloned().collect();
    let files = &files[..];
    let mut frontier = Vec::new();
    for (name, text) in rewrites {
        let mut part: frontier::Part = serde_json::from_str(text).map_err(|error| format!("{name}: {error}"))?;
        part.lacking = frontier::missing_fields(text);
        frontier.push(part);
    }
    if !frontier.is_empty() && files.is_empty() {
        let above_the_tenth = frontier.iter().all(|part| frontier::part_of(&part.part).is_some_and(|(floor, _)| crate::frontier_scale::LADDER_FLOORS.contains(&floor)));
        if above_the_tenth { return Ok(Pack::Arsenal(Vec::new(), frontier)); }
        return Err("a frontier pack rewrites floors of an arsenal pack and is read beside it: give that pack's directory as well; only floors above the tenth are written without one".to_owned());
    }
    let mut told: Option<(Sort, &str)> = None;
    for (name, text) in files {
        let Some((sort, _)) = sort(name, text)? else { continue; };
        match told {
            Some((first, by)) if first != sort => return Err(format!("{name} is a part of {} and {by} of {}; a directory holds one pack", sort.pack(), first.pack())),
            Some(_) => {}
            None => told = Some((sort, name)),
        }
    }
    let Some((sort, _)) = told else { return Err("no part holds a card, so nothing says what kind of pack this is".to_owned()); };
    fn strict<T: serde::de::DeserializeOwned>(files: &[(String, String)]) -> Result<Vec<T>, String> {
        files.iter().map(|(name, text)| serde_json::from_str(text).map_err(|error| format!("{name}: {error}"))).collect()
    }
    if sort == Sort::Life && !frontier.is_empty() { return Err(format!("{} is a part of a frontier pack, which rewrites floors of an arsenal pack; these directories hold a life pack", frontier[0].part)); }
    Ok(match sort { Sort::Arsenal => Pack::Arsenal(strict(files)?, frontier), Sort::Life => Pack::Life(strict(files)?) })
}

/// Reads every `.json` file of the directories as the parts of one pack: the directories
/// in the order given, the files of each in name order. A pack lies in more than one
/// directory where its parts arrived at different times.
pub fn read<P: AsRef<Path>>(dirs: &[P]) -> Result<Pack, String> {
    let mut files = Vec::new();
    for dir in dirs {
        for path in crate::cards::files(dir.as_ref())? {
            files.push((path.display().to_string(), std::fs::read_to_string(&path).map_err(|error| format!("reading {}: {error}", path.display()))?));
        }
    }
    let places = || dirs.iter().map(|dir| dir.as_ref().display().to_string()).collect::<Vec<_>>().join(", ");
    parse(&files).map_err(|error| if files.is_empty() { format!("{}: {error}", places()) } else { error })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, text: &str) -> (String, String) { (name.to_owned(), text.to_owned()) }

    const ARSENAL_PART: &str = include_str!("../../../tests/cards/sample/floor-02.json");
    const LIFE_PART: &str = "{ \"part\": \"floor-02\", \"cards\": [{ \"card\": \"material\", \"id\": \"highland-hide\", \"floor\": 2, \"stock\": \"hide\", \"worth\": 2 }] }";

    #[test]
    fn the_cards_say_which_kind_of_pack_a_directory_is() {
        // Both kinds of pack have a part of this name; only its cards tell them apart.
        assert!(matches!(parse(&[file("floor-02.json", ARSENAL_PART)]), Ok(Pack::Arsenal(parts, frontier)) if parts.len() == 1 && frontier.is_empty()));
        assert!(matches!(parse(&[file("floor-02.json", LIFE_PART)]), Ok(Pack::Life(parts)) if parts.len() == 1 && parts[0].cards.len() == 1));
        // A part with no cards goes with the rest.
        let empty = "{ \"part\": \"shared-cast\", \"cards\": [] }";
        assert!(matches!(parse(&[file("empty.json", empty), file("floor-02.json", LIFE_PART)]), Ok(Pack::Life(parts)) if parts.len() == 2));
    }

    #[test]
    fn a_frontier_pack_stands_alone_only_for_floors_above_the_tenth() {
        let frontier = |floor: &str| file(&format!("{floor}-bestiary.json"), &format!("{{ \"part\": \"{floor}-bestiary\", \"cards\": [] }}"));
        assert!(matches!(parse(&[frontier("floor-11"), frontier("floor-100")]), Ok(Pack::Arsenal(parts, rewrites)) if parts.is_empty() && rewrites.len() == 2));
        for refused in [vec![frontier("floor-05")], vec![frontier("floor-11"), frontier("floor-10")]] {
            let Err(error) = parse(&refused) else { panic!("a frontier pack of the first ten floors read alone") };
            assert!(error.contains("give that pack's directory as well"), "{error}");
        }
    }

    #[test]
    fn mixing_the_two_kinds_is_refused_and_says_where() {
        let Err(error) = parse(&[file("a.json", ARSENAL_PART), file("b.json", LIFE_PART)]) else { panic!("a mixed directory read") };
        assert!(error.contains("b.json is a part of a life pack and a.json of an arsenal pack"), "{error}");
        let both = LIFE_PART.replacen("\"cards\": [", "\"cards\": [{ \"card\": \"zone\" }, ", 1);
        let Err(error) = parse(&[file("c.json", &both)]) else { panic!("a mixed part read") };
        assert!(error.contains("c.json: holds the arsenal card `zone` beside the life card `material`"), "{error}");
        let Err(error) = parse(&[file("d.json", "{ \"part\": \"shared\", \"cards\": [{ \"card\": \"spell\" }] }")]) else { panic!("an unknown card read") };
        assert!(error.contains("`spell` is not a kind of card"), "{error}");
        let Err(error) = parse(&[file("e.json", "{ \"part\": \"shared\", \"cards\": [] }")]) else { panic!("an empty pack read") };
        assert!(error.contains("nothing says what kind of pack this is"), "{error}");
    }
}
