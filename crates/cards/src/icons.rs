use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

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
    let boards = write_boards(out, boards(stratum, &template, &entries, &pictured))?;
    Ok(format!("stratum {} ({}): {} names, {} rows, {} boards in {}", stratum.number, stratum.name, entries.len(), boards.rows, boards.texts.len(), out.display()))
}

static NEXT_STAGE: AtomicU64 = AtomicU64::new(0);

fn board_file(name: &OsStr) -> bool {
    let Some(name) = name.to_str() else { return false; };
    let Some(number) = name.strip_prefix("board-").and_then(|name| name.strip_suffix(".md")) else { return false; };
    number.len() == 3 && number.bytes().all(|byte| byte.is_ascii_digit())
}

fn output_directory(out: &Path) -> Result<PathBuf, String> {
    match std::fs::symlink_metadata(out) {
        Ok(metadata) if metadata.file_type().is_symlink() => return Err(format!("{} is a symlinked output directory", out.display())),
        Ok(metadata) if !metadata.is_dir() => return Err(format!("{} is not a directory", out.display())),
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            std::fs::create_dir_all(out).map_err(|error| format!("creating {}: {error}", out.display()))?;
        }
        Err(error) => return Err(format!("reading {}: {error}", out.display())),
    }
    std::fs::canonicalize(out).map_err(|error| format!("resolving {}: {error}", out.display()))
}

fn stage_directory(out: &Path) -> Result<PathBuf, String> {
    for _ in 0..64 {
        let index = NEXT_STAGE.fetch_add(1, Ordering::Relaxed);
        let path = out.join(format!(".icon-prompts-stage-{}-{index}", std::process::id()));
        match std::fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(format!("creating {}: {error}", path.display())),
        }
    }
    Err(format!("could not reserve a staging directory in {}", out.display()))
}

fn generated_files(out: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(out).map_err(|error| format!("reading {}: {error}", out.display()))? {
        let entry = entry.map_err(|error| format!("reading {}: {error}", out.display()))?;
        if board_file(&entry.file_name()) {
            let file_type = entry.file_type().map_err(|error| format!("reading {}: {error}", entry.path().display()))?;
            if file_type.is_file() || file_type.is_symlink() { files.push(entry.path()); }
        }
    }
    Ok(files)
}

fn restore_boards(backup: &Path, backed_up: &[PathBuf], installed: &[PathBuf]) -> Vec<String> {
    let mut errors = Vec::new();
    for path in installed.iter().rev() {
        if let Err(error) = std::fs::remove_file(path) { errors.push(format!("removing {}: {error}", path.display())); }
    }
    for original in backed_up.iter().rev() {
        let Some(name) = original.file_name() else { continue; };
        let saved = backup.join(name);
        if let Err(error) = std::fs::rename(&saved, original) { errors.push(format!("restoring {} from {}: {error}", original.display(), saved.display())); }
    }
    errors
}

fn write_boards(out: &Path, rendered: Result<Boards, String>) -> Result<Boards, String> {
    let boards = rendered?;
    let out = output_directory(out)?;
    let stage = stage_directory(&out)?;
    let backup = stage.join("previous");
    if let Err(error) = std::fs::create_dir(&backup) {
        let _ = std::fs::remove_dir_all(&stage);
        return Err(format!("creating {}: {error}", backup.display()));
    }
    for (index, text) in boards.texts.iter().enumerate() {
        let path = stage.join(format!("board-{:03}.md", index + 1));
        if let Err(error) = std::fs::write(&path, text) {
            let _ = std::fs::remove_dir_all(&stage);
            return Err(format!("writing {}: {error}", path.display()));
        }
    }
    let existing = match generated_files(&out) {
        Ok(files) => files,
        Err(error) => {
            let _ = std::fs::remove_dir_all(&stage);
            return Err(error);
        }
    };
    let mut backed_up = Vec::new();
    for path in existing {
        let Some(name) = path.file_name() else { continue; };
        if let Err(error) = std::fs::rename(&path, backup.join(name)) {
            let recovery = restore_boards(&backup, &backed_up, &[]);
            if recovery.is_empty() { let _ = std::fs::remove_dir_all(&stage); }
            return Err(format!("staging {}: {error}{}", path.display(), if recovery.is_empty() { String::new() } else { format!("; recovery failed: {}", recovery.join("; ")) }));
        }
        backed_up.push(path);
    }
    let mut installed = Vec::new();
    for (index, _) in boards.texts.iter().enumerate() {
        let name = format!("board-{:03}.md", index + 1);
        let staged = stage.join(&name);
        let path = out.join(&name);
        if let Err(error) = std::fs::rename(&staged, &path) {
            let recovery = restore_boards(&backup, &backed_up, &installed);
            if recovery.is_empty() { let _ = std::fs::remove_dir_all(&stage); }
            return Err(format!("installing {}: {error}{}", path.display(), if recovery.is_empty() { String::new() } else { format!("; recovery failed: {}", recovery.join("; ")) }));
        }
        installed.push(path);
    }
    std::fs::remove_dir_all(&stage).map_err(|error| format!("removing {}: {error}", stage.display()))?;
    Ok(boards)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    const TEMPLATE: &str = include_str!("../../../docs/content/icon-prompt.template.md");

    fn entry(floor: u8, name: &str, description: &str) -> Entry { Entry { floor, name: name.to_owned(), kind: Kind::Other, description: description.to_owned() } }

    fn lowlands() -> &'static Stratum { Stratum::numbered(1).unwrap() }

    fn named(count: usize) -> Vec<Entry> { (1..=count).map(|at| entry(1, &format!("Thing {at}"), &format!("It is thing number {at}."))).collect() }

    fn scratch(name: &str) -> PathBuf {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.work/tmp");
        std::fs::create_dir_all(&root).unwrap();
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let path = root.join(format!("icons-{name}-{}-{nonce}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        path
    }

    fn files(dir: &Path) -> BTreeSet<std::ffi::OsString> {
        std::fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().file_name()).collect()
    }

    fn rendered(texts: &[&str]) -> Result<Boards, String> {
        Ok(Boards { texts: texts.iter().map(|text| (*text).to_owned()).collect(), rows: texts.len() * BOARD_SIZE })
    }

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
    }

    #[test]
    fn shorter_generation_removes_only_stale_boards_and_repeats_identically() {
        let root = scratch("shrink");
        let out = root.join("boards");
        std::fs::create_dir(&out).unwrap();
        std::fs::write(out.join("keep.txt"), "keep").unwrap();
        std::fs::write(out.join("board-1.md"), "not a generated name").unwrap();
        write_boards(&out, rendered(&["one", "two", "three"])).unwrap();
        assert!(out.join("board-003.md").is_file());
        write_boards(&out, rendered(&["one", "two"])).unwrap();
        assert!(!out.join("board-003.md").exists());
        assert_eq!(files(&out), BTreeSet::from(["board-001.md".into(), "board-002.md".into(), "board-1.md".into(), "keep.txt".into()]));
        let repeated: Vec<Vec<u8>> = (1..=2).map(|index| std::fs::read(out.join(format!("board-{index:03}.md"))).unwrap()).collect();
        let fresh = root.join("fresh");
        write_boards(&fresh, rendered(&["one", "two"])).unwrap();
        let generated: Vec<Vec<u8>> = (1..=2).map(|index| std::fs::read(fresh.join(format!("board-{index:03}.md"))).unwrap()).collect();
        assert_eq!(repeated, generated);
        assert_eq!(files(&fresh), BTreeSet::from(["board-001.md".into(), "board-002.md".into()]));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn zero_board_generation_clears_only_generated_files() {
        let root = scratch("empty");
        let out = root.join("boards");
        write_boards(&out, rendered(&["one", "two"])).unwrap();
        std::fs::write(out.join("keep.txt"), "keep").unwrap();
        write_boards(&out, boards(lowlands(), TEMPLATE, &[], &BTreeSet::new())).unwrap();
        assert_eq!(files(&out), BTreeSet::from(["keep.txt".into()]));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn render_error_leaves_the_existing_output_set_unchanged() {
        let root = scratch("render-error");
        let out = root.join("boards");
        write_boards(&out, rendered(&["old one", "old two", "old three"])).unwrap();
        std::fs::write(out.join("keep.txt"), "keep").unwrap();
        let before: BTreeMap<_, _> = std::fs::read_dir(&out).unwrap().map(|entry| {
            let entry = entry.unwrap();
            (entry.file_name(), std::fs::read(entry.path()).unwrap())
        }).collect();
        let invalid = boards(lowlands(), &TEMPLATE.replace("{{LAST}}", "{{FINAL}}"), &named(1), &BTreeSet::new());
        assert!(invalid.is_err());
        assert!(write_boards(&out, invalid).is_err());
        let after: BTreeMap<_, _> = std::fs::read_dir(&out).unwrap().map(|entry| {
            let entry = entry.unwrap();
            (entry.file_name(), std::fs::read(entry.path()).unwrap())
        }).collect();
        assert_eq!(before, after);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn install_error_restores_the_previous_board_set() {
        let root = scratch("install-error");
        let out = root.join("boards");
        std::fs::create_dir(&out).unwrap();
        std::fs::write(out.join("board-001.md"), "old one").unwrap();
        std::fs::create_dir(out.join("board-002.md")).unwrap();
        let error = write_boards(&out, rendered(&["new one", "new two"])).unwrap_err();
        assert!(error.contains("installing"), "{error}");
        assert_eq!(std::fs::read(out.join("board-001.md")).unwrap(), b"old one");
        assert!(out.join("board-002.md").is_dir());
        assert_eq!(files(&out), BTreeSet::from(["board-001.md".into(), "board-002.md".into()]));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn generated_symlinks_are_replaced_without_touching_their_targets() {
        use std::os::unix::fs::symlink;

        let root = scratch("symlink");
        let out = root.join("boards");
        std::fs::create_dir(&out).unwrap();
        let target = root.join("target.md");
        std::fs::write(&target, "outside").unwrap();
        symlink(&target, out.join("board-001.md")).unwrap();
        write_boards(&out, rendered(&["one"])).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"outside");
        assert!(!std::fs::symlink_metadata(out.join("board-001.md")).unwrap().file_type().is_symlink());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_output_directories_are_rejected_without_writing_the_target() {
        use std::os::unix::fs::symlink;

        let root = scratch("output-symlink");
        let target = root.join("target");
        std::fs::create_dir(&target).unwrap();
        std::fs::write(target.join("board-001.md"), "old").unwrap();
        let out = root.join("boards");
        symlink(&target, &out).unwrap();
        let error = write_boards(&out, rendered(&["new"])).unwrap_err();
        assert!(error.contains("symlinked output directory"), "{error}");
        assert_eq!(std::fs::read(target.join("board-001.md")).unwrap(), b"old");
        std::fs::remove_dir_all(root).unwrap();
    }
}
