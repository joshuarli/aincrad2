//! KDL reader for the codex pack: what is said of the world's things and what its
//! creatures eat, resolved against a compiled world pack.
//!
//! ```kdl
//! pack "codex"
//!
//! item "Boar Hide" "The skin of a frenzy boar, thick over the shoulder."
//! place "West Field" "Open grass with nothing in it to stand behind."
//! fodder "Field Clover" "Low and sweet; it is what the boars are in the field for."
//! creature "Frenzy Boar" {
//!     says "A low, heavy pig that grazes in the open."
//!     sign "Turf turned over in a line, as if by a narrow plough."
//!     eats "Field Clover"
//! }
//! creature "Quarry Golem" {
//!     says "A figure built of squared blocks."
//!     eats-nothing
//! }
//! ```

use std::collections::BTreeMap;
use std::path::Path;
use a2_content::Content;
use a2_content::codex::{CodexPack, CreatureLore, Eaten, FodderDef, IconImage, Icons, Lore};
use crate::{Error, Result, source::{self, Facet, SourceNode, check_fields, children, string}};

/// Compiles the codex half of a content tree against the world pack compiled from the
/// same tree. Every name must be one the world pack declares, or fodder the codex declares, a
/// thing is described once, and no two things share a description.
pub fn compile(tree: &Path, world: &Content) -> Result<CodexPack> { compile_pictures(tree, world, None, false) }

/// As `compile`, with the pictures under `tree/icons` already read, by file stem, instead of
/// found on disk. A release stages its sources once and holds the bytes it hashed.
pub(crate) fn compile_with_pictures(tree: &Path, world: &Content, pictures: &BTreeMap<String, Vec<u8>>, permit_unbuilt_floors: bool) -> Result<CodexPack> { compile_pictures(tree, world, Some(pictures), permit_unbuilt_floors) }

fn compile_pictures(tree: &Path, world: &Content, pictures: Option<&BTreeMap<String, Vec<u8>>>, permit_unbuilt_floors: bool) -> Result<CodexPack> {
    let nodes: Vec<SourceNode> = source::read_facet(tree, Facet::Codex)?.into_iter().flat_map(|file| file.nodes).collect();
    let mut lore = Lore::default();
    // The first declaration to use each text, so a second can be told where the first is.
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    let mut said = |source: &SourceNode, text: Option<&str>| -> Result<String> {
        let text = text.map(str::trim).filter(|text| !text.is_empty()).ok_or_else(|| source.error("expected a nonempty description"))?;
        let here = format!("{}:{}", source.path, source.line);
        if let Some(first) = texts.insert(text.to_owned(), here) { return Err(source.error(format!("this description is already used at {first}; a description is true of one thing"))); }
        Ok(text.to_owned())
    };

    for source in nodes.iter().filter(|source| source.category() == "fodder") {
        check_fields(source, &source.node, &[], &[])?;
        let name = source.name()?;
        if lore.fodder.iter().any(|known| known.name == name) { return Err(source.error(format!("fodder {name} is declared twice"))); }
        if world.monsters.iter().any(|def| def.name == name) || world.items.iter().any(|def| def.name == name) { return Err(source.error(format!("{name} is already a thing of the world pack; describe it there and do not declare it as fodder"))); }
        let says = said(source, string(&source.node, 1))?;
        lore.fodder.push(FodderDef { name: name.to_owned(), says });
    }

    for source in &nodes {
        match source.category() {
            "fodder" => {}
            "item" => {
                check_fields(source, &source.node, &[], &[])?;
                let name = source.name()?;
                let item = world.items.iter().find(|def| def.name == name).ok_or_else(|| source.error(format!("unknown item {name}")))?.id;
                if lore.items.iter().any(|(id, _)| *id == item) { return Err(source.error(format!("item {name} is described twice"))); }
                lore.items.push((item, said(source, string(&source.node, 1))?));
            }
            "place" => {
                check_fields(source, &source.node, &[], &[])?;
                let name = source.name()?;
                let place = world.locations.iter().find(|def| def.name == name).ok_or_else(|| source.error(format!("unknown place {name}")))?.id;
                if lore.places.iter().any(|(id, _)| *id == place) { return Err(source.error(format!("place {name} is described twice"))); }
                lore.places.push((place, said(source, string(&source.node, 1))?));
            }
            "creature" => {
                check_fields(source, &source.node, &["says", "sign", "eats", "eats-nothing"], &[])?;
                let name = source.name()?;
                let monster = world.monsters.iter().find(|def| def.name == name).ok_or_else(|| source.error(format!("unknown creature {name}")))?.id;
                if lore.creatures.iter().any(|known| known.monster == monster) { return Err(source.error(format!("creature {name} is described twice"))); }
                let one = |field: &str| -> Result<Option<&str>> {
                    let mut found = children(&source.node).iter().filter(|child| child.name() == field);
                    let first = found.next();
                    if found.next().is_some() { return Err(source.error(format!("{field} is written once"))); }
                    Ok(first.and_then(|child| string(child, 0)))
                };
                let says = said(source, one("says")?)?;
                let sign = match children(&source.node).iter().any(|child| child.name() == "sign") { true => Some(said(source, one("sign")?)?), false => None };
                let mut eats = Vec::new();
                for child in children(&source.node).iter().filter(|child| child.name() == "eats") {
                    if child.entries().is_empty() { return Err(source.error("eats names at least one thing")); }
                    for entry in child.entries() {
                        let prey = entry.value().as_string().filter(|_| entry.name().is_none()).ok_or_else(|| source.error("eats takes names"))?;
                        let eaten = eaten(world, &lore.fodder, prey).ok_or_else(|| source.error(format!("{name} eats {prey}, which is no creature, item or fodder")))?;
                        if eaten == Eaten::Creature(monster) { return Err(source.error(format!("{name} eats itself"))); }
                        if eats.contains(&eaten) { return Err(source.error(format!("{name} eats {prey} twice"))); }
                        eats.push(eaten);
                    }
                }
                eats.sort();
                let nothing: Vec<_> = children(&source.node).iter().filter(|child| child.name() == "eats-nothing").collect();
                if nothing.len() > 1 || nothing.iter().any(|child| !child.entries().is_empty()) { return Err(source.error("eats-nothing is written once and takes nothing")); }
                let eats_nothing = !nothing.is_empty();
                if eats_nothing && !eats.is_empty() { return Err(source.error(format!("{name} eats nothing and eats something"))); }
                lore.creatures.push(CreatureLore { monster, says, sign, eats, eats_nothing });
            }
            other => return Err(source.error(format!("unknown codex declaration `{other}`"))),
        }
    }
    lore.icons = read_icons(tree, world, pictures, permit_unbuilt_floors)?;
    lore.items.sort_by_key(|(id, _)| *id);
    lore.places.sort_by_key(|(id, _)| *id);
    lore.creatures.sort_by_key(|known| known.monster);
    Ok(CodexPack { world_fingerprint: world.fingerprint(), lore })
}

/// A name as its picture's file is named: lowercase, each run of characters that are not
/// ASCII letters or digits one hyphen, none at either end.
pub fn icon_slug(name: &str) -> String {
    let mut slug = String::new();
    for letter in name.chars() {
        if letter.is_ascii_alphanumeric() { slug.push(letter.to_ascii_lowercase()); }
        else if !slug.is_empty() && !slug.ends_with('-') { slug.push('-'); }
    }
    slug.truncate(slug.trim_end_matches('-').len());
    slug
}

/// The pictures under `tree/icons`: `<slug>.webp` is the picture of the item or creature whose
/// name has that slug. A thing with no file has no picture, so pictures can be added later
/// without touching anything else; a file that names no thing is refused, since it is a
/// misspelling or a picture of something that no longer exists.
fn read_icons(tree: &Path, world: &Content, pictures: Option<&BTreeMap<String, Vec<u8>>>, permit_unbuilt_floors: bool) -> Result<Icons> {
    let dir = tree.join("icons");
    let mut files: BTreeMap<String, std::path::PathBuf> = BTreeMap::new();
    if let Some(pictures) = pictures {
        for slug in pictures.keys() { files.insert(slug.clone(), dir.join(format!("{slug}.webp"))); }
    } else if dir.is_dir() {
        for entry in std::fs::read_dir(&dir)? {
            let path = entry?.path();
            if path.extension().is_some_and(|extension| extension == "webp") {
                let slug = path.file_stem().and_then(|stem| stem.to_str()).ok_or_else(|| Error::new(format!("{}: a picture is named by its file", path.display())))?.to_owned();
                files.insert(slug, path);
            }
        }
    }
    let mut icons = Icons::default();
    // Slug to index into `images`, so things that share a name's slug share the bytes.
    let mut loaded: BTreeMap<String, u16> = BTreeMap::new();
    let mut load = |name: &str| -> Result<Option<u16>> {
        let slug = icon_slug(name);
        if let Some(&at) = loaded.get(&slug) { return Ok(Some(at)); }
        let Some(path) = files.get(&slug) else { return Ok(None); };
        let webp = match pictures { Some(pictures) => pictures[&slug].clone(), None => std::fs::read(path)? };
        if !(webp.len() > 12 && webp.starts_with(b"RIFF") && &webp[8..12] == b"WEBP") { return Err(Error::new(format!("{}: not a WebP file", path.display()))); }
        let at = u16::try_from(icons.images.len()).map_err(|_| Error::new("more pictures than a codex pack can index"))?;
        icons.images.push(IconImage { webp });
        loaded.insert(slug, at);
        Ok(Some(at))
    };
    let mut items = Vec::new();
    for def in &world.items { if let Some(at) = load(&def.name)? { items.push((def.id, at)); } }
    let mut creatures = Vec::new();
    for def in &world.monsters { if let Some(at) = load(&def.name)? { creatures.push((def.id, at)); } }
    icons.items = items;
    icons.creatures = creatures;
    let named: std::collections::BTreeSet<String> = world.items.iter().map(|def| icon_slug(&def.name)).chain(world.monsters.iter().map(|def| icon_slug(&def.name))).collect();
    if !permit_unbuilt_floors && let Some((slug, path)) = files.iter().find(|(slug, _)| !named.contains(*slug)) {
        return Err(Error::new(format!("{}: no item or creature is named {slug}", path.display())));
    }
    Ok(icons)
}

/// A name in an `eats` line: a creature first, then a thing of the world pack, then fodder.
fn eaten(world: &Content, fodder: &[FodderDef], name: &str) -> Option<Eaten> {
    if let Some(def) = world.monsters.iter().find(|def| def.name == name) { return Some(Eaten::Creature(def.id)); }
    if let Some(def) = world.items.iter().find(|def| def.name == name) { return Some(Eaten::Item(def.id)); }
    fodder.iter().position(|known| known.name == name).map(|at| Eaten::Fodder(at as u16))
}

/// What a codex leaves unsaid about a world pack: each item, place and creature with no
/// description, each described creature with no sign, and each one that eats nothing
/// and is eaten by nothing without the codex saying it eats nothing. One line apiece
/// in id order.
pub fn gaps(world: &Content, codex: &CodexPack) -> Vec<String> {
    let mut out = Vec::new();
    let pictured = !codex.lore.icons.images.is_empty();
    for def in &world.items { if codex.item(def.id).is_none() { out.push(format!("item {}", def.name)); } }
    for def in &world.locations { if codex.place(def.id).is_none() { out.push(format!("place {}", def.name)); } }
    for def in &world.monsters {
        match codex.creature(def.id) {
            None => out.push(format!("creature {}", def.name)),
            Some(known) => {
                if known.sign.is_none() { out.push(format!("creature {} leaves no sign", def.name)); }
                if known.eats.is_empty() && !known.eats_nothing && codex.eaters(Eaten::Creature(def.id)).next().is_none() { out.push(format!("creature {} is outside the food web", def.name)); }
            }
        }
    }
    if pictured {
        for def in &world.items { if codex.item_icon(def.id).is_none() { out.push(format!("item {} has no icon", def.name)); } }
        for def in &world.monsters { if codex.creature_icon(def.id).is_none() { out.push(format!("creature {} has no icon", def.name)); } }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn tree() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content") }

    /// The shipped world pack, and a directory holding `codex` as its only file.
    fn with_codex(name: &str, codex: &str) -> (PathBuf, Content) {
        let dir = std::env::temp_dir().join(format!("a2-codex-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("codex.kdl"), codex).unwrap();
        (dir, crate::compile(&tree()).unwrap())
    }

    fn refused(name: &str, codex: &str) -> String {
        let (dir, world) = with_codex(name, codex);
        compile(&dir, &world).unwrap_err().to_string()
    }

    #[test]
    fn the_shipped_codex_compiles_against_the_shipped_world_and_round_trips() {
        let world = crate::compile(&tree()).unwrap();
        let pack = compile(&tree(), &world).unwrap();
        pack.check_world(&world.fingerprint()).unwrap();
        assert_eq!(CodexPack::from_bytes(&pack.to_bytes()).unwrap(), pack);
    }

    #[test]
    fn a_codex_file_does_not_enter_the_world_fingerprint() {
        let dir = std::env::temp_dir().join(format!("a2-codex-apart-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let copy = |from: &Path, to: &Path| { fn walk(from: &Path, to: &Path) { std::fs::create_dir_all(to).unwrap(); for entry in std::fs::read_dir(from).unwrap() { let entry = entry.unwrap(); let target = to.join(entry.file_name()); if entry.path().is_dir() { walk(&entry.path(), &target); } else { std::fs::copy(entry.path(), target).unwrap(); } } } walk(from, to) };
        copy(&tree(), &dir);
        let before = crate::compile(&dir).unwrap().fingerprint();
        std::fs::write(dir.join("floors/1/zz-test-codex.kdl"), "pack \"codex\"\nfodder \"Test Moss\" \"It grows on the north side of nothing in particular.\"\n").unwrap();
        let world = crate::compile(&dir).unwrap();
        assert_eq!(world.fingerprint(), before, "a codex file is no part of the world pack");
        assert!(compile(&dir, &world).unwrap().lore.fodder.iter().any(|known| known.name == "Test Moss"));
    }

    #[test]
    fn names_resolve_and_a_creature_knows_what_eats_it() {
        let (dir, world) = with_codex("web", "fodder \"Test Clover\" \"Low and sweet.\"\ncreature \"Frenzy Boar\" {\n    says \"A low heavy pig.\"\n    sign \"Turned turf.\"\n    eats \"Test Clover\"\n}\ncreature \"Dire Wolf\" {\n    says \"A grey wolf of the hills.\"\n    eats \"Frenzy Boar\"\n}\n");
        let pack = compile(&dir, &world).unwrap();
        let id = |name: &str| world.monsters.iter().find(|def| def.name == name).unwrap().id;
        assert_eq!(pack.creature(id("Frenzy Boar")).unwrap().eats, [Eaten::Fodder(0)]);
        assert_eq!(pack.eaters(Eaten::Creature(id("Frenzy Boar"))).collect::<Vec<_>>(), [id("Dire Wolf")]);
        let gaps = gaps(&world, &pack);
        assert!(gaps.contains(&"creature Dire Wolf leaves no sign".to_owned()));
        assert!(!gaps.iter().any(|gap| gap.contains("Frenzy Boar")));
    }

    #[test]
    fn a_thing_that_eats_nothing_is_no_gap() {
        let (dir, world) = with_codex("unfed", "creature \"Frenzy Boar\" {\n    says \"A pig of stone.\"\n    sign \"Dust.\"\n    eats-nothing\n}\n");
        let pack = compile(&dir, &world).unwrap();
        let gaps = gaps(&world, &pack);
        assert!(!gaps.iter().any(|gap| gap.contains("Frenzy Boar")), "{gaps:?}");
        assert!(gaps.contains(&"item Boar Hide".to_owned()), "what this codex does not describe is unsaid");
        assert!(refused("both", "fodder \"Grit\" \"Grit.\"\ncreature \"Frenzy Boar\" {\n    says \"A pig.\"\n    eats \"Grit\"\n    eats-nothing\n}").contains("eats nothing and eats something"));
    }

    #[test]
    fn what_cannot_be_true_is_refused() {
        assert!(refused("unknown", "item \"No Such Thing\" \"It is not there.\"").contains("unknown item No Such Thing"));
        assert!(refused("prey", "creature \"Frenzy Boar\" {\n    says \"A pig.\"\n    eats \"Moonbeams\"\n}").contains("which is no creature, item or fodder"));
        assert!(refused("self", "creature \"Frenzy Boar\" {\n    says \"A pig.\"\n    eats \"Frenzy Boar\"\n}").contains("eats itself"));
        assert!(refused("stamp", "fodder \"A\" \"Found on this floor.\"\nfodder \"B\" \"Found on this floor.\"").contains("a description is true of one thing"));
        assert!(refused("twice", "fodder \"A\" \"One.\"\nfodder \"A\" \"Two.\"").contains("declared twice"));
        assert!(refused("empty", "fodder \"A\" \"  \"").contains("nonempty description"));
        assert!(refused("field", "creature \"Frenzy Boar\" {\n    says \"A pig.\"\n    lives \"West Field\"\n}").contains("unknown field lives"));
    }

    /// The smallest bytes the compiler takes for a WebP: its container header.
    const WEBP: &[u8] = b"RIFF    WEBPVP8X";

    fn with_pictures(name: &str, files: &[(&str, &[u8])]) -> (PathBuf, Content) {
        let (dir, world) = with_codex(name, "");
        std::fs::create_dir_all(dir.join("icons")).unwrap();
        for (file, bytes) in files { std::fs::write(dir.join("icons").join(file), bytes).unwrap(); }
        (dir, world)
    }

    #[test]
    fn a_picture_is_found_by_the_things_name_and_a_thing_without_one_has_none() {
        let (dir, world) = with_pictures("icon-ok", &[("boar-hide.webp", WEBP), ("frenzy-boar.webp", WEBP)]);
        let pack = compile(&dir, &world).unwrap();
        let hide = world.items.iter().find(|item| item.name == "Boar Hide").unwrap().id;
        let boar = world.monsters.iter().find(|monster| monster.name == "Frenzy Boar").unwrap().id;
        let pelt = world.items.iter().find(|item| item.name == "Wolf Pelt").unwrap().id;
        assert_eq!(pack.item_icon(hide), Some(0));
        assert_eq!(pack.creature_icon(boar), Some(1));
        assert_eq!(pack.item_icon(pelt), None);
        assert_eq!(CodexPack::from_bytes(&pack.to_bytes()).unwrap(), pack);
        assert!(!gaps(&world, &pack).contains(&"item Boar Hide has no icon".to_owned()));
        assert!(gaps(&world, &pack).contains(&"item Wolf Pelt has no icon".to_owned()));
    }

    #[test]
    fn a_picture_that_cannot_belong_is_refused() {
        let refusal = |files: &[(&str, &[u8])]| { let (dir, world) = with_pictures("icon-bad", files); compile(&dir, &world).unwrap_err().to_string() };
        assert!(refusal(&[("no-such-thing.webp", WEBP)]).contains("no item or creature is named no-such-thing"));
        assert!(refusal(&[("boar-hide.webp", b"GIF89a plus padding")]).contains("not a WebP file"));
    }

    #[test]
    fn names_become_slugs_as_the_atlas_writes_them() {
        assert_eq!(icon_slug("Tolbana Iron Sabre"), "tolbana-iron-sabre");
        assert_eq!(icon_slug("Founder's  Token (Old)"), "founder-s-token-old");
        assert_eq!(icon_slug("Green-Scale Plate"), "green-scale-plate");
    }
}
