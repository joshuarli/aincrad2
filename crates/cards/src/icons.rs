use std::collections::BTreeSet;
use std::path::Path;

use a2_cardinal::codex::icon_slug;
use a2_content::{Content, ItemKind, ItemKindDef};

use crate::import::Reading;
use crate::prompts::{fill, Stratum};

const BOARD_SIZE: usize = 100;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Weapon, Armor, Tool, Ingredient, Material, Drink, Remedy, Dish, Book, Creature, Hide, Cloth, Other }

impl Kind {
    const fn name(self) -> &'static str {
        match self {
            Kind::Weapon => "weapon", Kind::Armor => "armor", Kind::Tool => "tool", Kind::Ingredient => "ingredient", Kind::Material => "material",
            Kind::Drink => "drink", Kind::Remedy => "remedy", Kind::Dish => "dish", Kind::Book => "book", Kind::Creature => "creature",
            Kind::Hide => "hide", Kind::Cloth => "cloth", Kind::Other => "other",
        }
    }
}

#[derive(Debug)]
pub struct Entry { pub floor: u8, pub name: String, pub kind: Kind, pub description: String }

#[derive(Debug)]
pub struct Boards { pub texts: Vec<String>, pub rows: usize }

fn item_kind(content: &Content, item: &ItemKindDef) -> Kind {
    match item.kind {
        ItemKind::Weapon => Kind::Weapon,
        ItemKind::Armor => Kind::Armor,
        ItemKind::Tool => Kind::Tool,
        ItemKind::Ingredient | ItemKind::Seed => Kind::Ingredient,
        ItemKind::Material => match content.material(item.id).map(|material| material.stock.name()) {
            Some("hide") => Kind::Hide,
            Some("fibre") => Kind::Cloth,
            _ => Kind::Material,
        },
        ItemKind::Drink => Kind::Drink,
        ItemKind::Food => Kind::Dish,
        ItemKind::Consumable => match content.remedies.iter().find(|remedy| remedy.item == item.id) {
            Some(remedy) if remedy.kind.tool() => Kind::Tool,
            Some(_) => Kind::Remedy,
            None => Kind::Other,
        },
        ItemKind::Book | ItemKind::Page | ItemKind::Guide => Kind::Book,
        ItemKind::Key | ItemKind::Furnishing | ItemKind::Keepsake | ItemKind::Prosthetic => Kind::Other,
    }
}

fn csv_field(field: &str) -> String {
    if field.contains([',', '"', '\r', '\n']) { format!("\"{}\"", field.replace('"', "\"\"")) } else { field.to_owned() }
}

pub fn boards(stratum: &Stratum, template: &str, entries: &[Entry], pictured: &BTreeSet<String>) -> Result<Boards, String> {
    let mut seen = BTreeSet::new();
    let mut rows: Vec<&Entry> = Vec::new();
    for entry in entries {
        if entry.description.trim().is_empty() { return Err(format!("floor {}: {} has no description", entry.floor, entry.name)); }
        let slug = icon_slug(&entry.name);
        if slug.is_empty() { return Err(format!("floor {}: {:?} has no letter or digit to name a picture by", entry.floor, entry.name)); }
        if !pictured.contains(&slug) && seen.insert(slug) { rows.push(entry); }
    }
    let total = rows.len().div_ceil(BOARD_SIZE);
    let mut texts = Vec::with_capacity(total);
    for (index, chunk) in rows.chunks(BOARD_SIZE).enumerate() {
        let first = index * BOARD_SIZE + 1;
        let listed: Vec<String> = chunk.iter().enumerate().map(|(at, entry)| format!("{:04},{},{},{}", first + at, csv_field(&entry.name), entry.kind.name(), csv_field(&entry.description))).collect();
        texts.push(fill(template, &[
            ("STRATUM", stratum.name.to_owned()),
            ("BOARD", format!("{:03}", index + 1)),
            ("BOARDS", format!("{total:03}")),
            ("COUNT", chunk.len().to_string()),
            ("FIRST", format!("{first:04}")),
            ("LAST", format!("{:04}", first + chunk.len() - 1)),
            ("ROWS", listed.join("\n")),
        ])?);
    }
    Ok(Boards { texts, rows: rows.len() })
}

fn entries(world: &Path, stratum: &Stratum) -> crate::Result<Vec<Entry>> {
    for floor in stratum.floors() {
        if !world.join(format!("floors/{floor}")).is_dir() { return Err(format!("{}: floor {floor} of the {} is not in the tree", world.display(), stratum.name).into()); }
    }
    let built: BTreeSet<u8> = (1..=*stratum.floors().end()).collect();
    let reading = Reading::of(world, &built)?;
    let content = a2_cardinal::compile(reading.path())?;
    let codex = a2_cardinal::codex::compile(reading.path(), &content)?;
    let declared = a2_cardinal::declarations(reading.path())?;
    let mut entries = Vec::new();
    for floor in stratum.floors() {
        let prefix = format!("floors/{floor}/");
        for declaration in declared.iter().filter(|declaration| declaration.facet == "codex" && declaration.path.starts_with(&prefix)) {
            let name = declaration.name.clone();
            let (kind, description) = match declaration.category.as_str() {
                "item" => {
                    let item = content.items.iter().find(|item| item.name == name).ok_or_else(|| format!("{}: {name} is no item of the world pack", declaration.path))?;
                    (item_kind(&content, item), codex.item(item.id))
                }
                "creature" => {
                    let monster = content.monsters.iter().find(|monster| monster.name == name).ok_or_else(|| format!("{}: {name} is no creature of the world pack", declaration.path))?;
                    (Kind::Creature, codex.creature(monster.id).map(|lore| lore.says.as_str()))
                }
                _ => continue,
            };
            entries.push(Entry { floor, name, kind, description: description.unwrap_or_default().to_owned() });
        }
    }
    Ok(entries)
}

fn pictured(world: &Path) -> crate::Result<BTreeSet<String>> {
    let dir = world.join("icons");
    let mut slugs = BTreeSet::new();
    if !dir.is_dir() { return Ok(slugs); }
    for entry in std::fs::read_dir(&dir).map_err(|error| format!("reading {}: {error}", dir.display()))? {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == "webp") && let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) { slugs.insert(stem.to_owned()); }
    }
    Ok(slugs)
}

pub fn run(world: &Path, stratum: u8, template: &Path, out: &Path) -> crate::Result<String> {
    let stratum = Stratum::numbered(stratum)?;
    let template = std::fs::read_to_string(template).map_err(|error| format!("reading {}: {error}", template.display()))?;
    let entries = entries(world, stratum)?;
    let pictured = pictured(world)?;
    let boards = boards(stratum, &template, &entries, &pictured)?;
    std::fs::create_dir_all(out).map_err(|error| format!("creating {}: {error}", out.display()))?;
    for (index, text) in boards.texts.iter().enumerate() {
        let path = out.join(format!("board-{:03}.md", index + 1));
        std::fs::write(&path, text).map_err(|error| format!("writing {}: {error}", path.display()))?;
    }
    Ok(format!("stratum {} ({}): {} names, {} rows, {} boards in {}", stratum.number, stratum.name, entries.len(), boards.rows, boards.texts.len(), out.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEMPLATE: &str = include_str!("../../../docs/content/icon-prompt.template.md");

    fn entry(floor: u8, name: &str, description: &str) -> Entry { Entry { floor, name: name.to_owned(), kind: Kind::Other, description: description.to_owned() } }

    fn lowlands() -> &'static Stratum { Stratum::numbered(1).unwrap() }

    fn named(count: usize) -> Vec<Entry> { (1..=count).map(|at| entry(1, &format!("Thing {at}"), &format!("It is thing number {at}."))).collect() }

    #[test]
    fn two_hundred_fifty_names_make_three_boards_with_nothing_unfilled() {
        let made = boards(lowlands(), TEMPLATE, &named(250), &BTreeSet::new()).unwrap();
        assert_eq!(made.rows, 250);
        assert_eq!(made.texts.len(), 3);
        assert!(made.texts.iter().all(|text| !text.contains("{{")));
        assert!(made.texts[0].starts_with("# Icon board request: Lowlands, board 001 of 003"));
        assert!(made.texts[1].contains("0101–0200"));
        assert!(made.texts[1].contains("0101,Thing 101,other,It is thing number 101."));
        assert!(made.texts[2].contains("draw 50 small illustrations"));
        assert!(made.texts[2].contains("0201–0250"));
        assert!(made.texts[2].trim_end().ends_with("0250,Thing 250,other,It is thing number 250.\n```"));
        assert!(!made.texts[2].contains("0251"));
    }

    #[test]
    fn a_name_with_a_picture_is_skipped_and_two_names_of_one_slug_are_one_row() {
        let entries = [entry(1, "Iron Sabre", "A plain blade."), entry(1, "Boar Hide", "Thick and bristled."), entry(2, "iron-sabre!", "Another blade, same slug."), entry(2, "Wolf Pelt", "Grey and long.")];
        let made = boards(lowlands(), TEMPLATE, &entries, &BTreeSet::from(["boar-hide".to_owned()])).unwrap();
        assert_eq!(made.rows, 2);
        assert!(made.texts[0].contains("0001,Iron Sabre,other,A plain blade.\n0002,Wolf Pelt,other,Grey and long.\n"));
        assert!(!made.texts[0].contains("Boar Hide") && !made.texts[0].contains("same slug"));
    }

    #[test]
    fn rows_are_quoted_as_rfc_4180_says() {
        let made = boards(lowlands(), TEMPLATE, &[entry(1, "Founder's Token, Old", "A \"plain\" disc.")], &BTreeSet::new()).unwrap();
        assert!(made.texts[0].contains("0001,\"Founder's Token, Old\",other,\"A \"\"plain\"\" disc.\""));
    }

    #[test]
    fn an_entry_without_a_description_is_refused_even_where_it_has_a_picture() {
        let error = boards(lowlands(), TEMPLATE, &[entry(3, "Boar Hide", "  ")], &BTreeSet::from(["boar-hide".to_owned()])).unwrap_err();
        assert_eq!(error, "floor 3: Boar Hide has no description");
    }

    #[test]
    fn a_template_with_an_unknown_placeholder_is_refused() {
        let error = boards(lowlands(), &TEMPLATE.replace("{{LAST}}", "{{FINAL}}"), &named(1), &BTreeSet::new()).unwrap_err();
        assert!(error.contains("{{FINAL}}"), "{error}");
    }

    #[test]
    fn the_shipped_first_stratum_is_read_in_floor_then_codex_order_with_its_kinds() {
        let world = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let read = entries(&world, lowlands()).unwrap();
        let at = |name: &str| read.iter().position(|entry| entry.name == name).unwrap_or_else(|| panic!("{name} is not read"));
        assert_eq!(read[at("Frenzy Boar")].kind, Kind::Creature);
        assert_eq!(read[at("Boar Hide")].kind, Kind::Hide);
        assert!(read.iter().all(|entry| !entry.description.is_empty() && (1..=10).contains(&entry.floor)));
        assert!(read.windows(2).all(|pair| pair[0].floor <= pair[1].floor));
        assert!(entries(&world, Stratum::numbered(10).unwrap()).unwrap_err().to_string().contains("floor 91"));
    }
}
