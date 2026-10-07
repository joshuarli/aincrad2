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
use a2_content::codex::{CodexPack, CreatureLore, Eaten, FodderDef, Icons, Lore, MaterialDef, Recipe};
use crate::{Error, Result, icons, source::{self, Facet, SourceNode, check_fields, children, string}};

/// Compiles the codex half of a content tree against the world pack compiled from the
/// same tree. Every name must be one the world pack declares, or fodder the codex declares, a
/// thing is described once, and no two things share a description.
pub fn compile(tree: &Path, world: &Content) -> Result<CodexPack> {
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

    let mut icons = Icons { shapes: icons::read_shapes(tree)?, ..Icons::default() };
    let (mut ink, mut plate) = (None, None);
    for source in &nodes {
        match source.category() {
            "fodder" | "icon" => {}
            "ink" | "plate" => {
                check_fields(source, &source.node, &[], &[])?;
                let colour = string(&source.node, 0).and_then(icons::hex).ok_or_else(|| source.error(format!("{} is a colour written #rrggbb", source.category())))?;
                let slot = if source.category() == "ink" { &mut ink } else { &mut plate };
                if slot.replace(colour).is_some() { return Err(source.error(format!("{} is declared once", source.category()))); }
            }
            "material" => {
                check_fields(source, &source.node, &[], &["base", "shade", "light"])?;
                let name = source.name()?;
                if icons.materials.iter().any(|known| known.name == name) { return Err(source.error(format!("material {name} is declared twice"))); }
                let tone = |property: &str| source.node.prop(property).and_then(|value| value.as_string()).and_then(icons::hex).ok_or_else(|| source.error(format!("material {name} has {property}=\"#rrggbb\"")));
                icons.materials.push(MaterialDef { name: name.to_owned(), base: tone("base")?, shade: tone("shade")?, light: tone("light")? });
            }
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
    for source in nodes.iter().filter(|source| source.category() == "icon") {
        check_fields(source, &source.node, &[], &["shape", "a", "b", "c"])?;
        let name = source.name()?;
        let shape = source.node.prop("shape").and_then(|value| value.as_string()).ok_or_else(|| source.error(format!("icon {name} names a shape")))?;
        let shape_at = icons.shapes.iter().position(|known| known.name == shape).ok_or_else(|| source.error(format!("icon {name}: no drawing named {shape}")))?;
        let mut slots = [None; 3];
        for (at, letter) in ["a", "b", "c"].into_iter().enumerate() {
            let used = icons.shapes[shape_at].slots & (1 << at) != 0;
            match (source.node.prop(letter).and_then(|value| value.as_string()), used) {
                (Some(material), true) => slots[at] = Some(icons.materials.iter().position(|known| known.name == material).ok_or_else(|| source.error(format!("icon {name}: no material named {material}")))? as u16),
                (None, true) => return Err(source.error(format!("icon {name}: {shape} has a slot {letter}; give it a material"))),
                (Some(_), false) => return Err(source.error(format!("icon {name}: {shape} has no slot {letter}"))),
                (None, false) => {}
            }
        }
        let recipe = Recipe { shape: shape_at as u16, slots };
        if let Some(item) = world.items.iter().find(|def| def.name == name) {
            if icons.items.iter().any(|(id, _)| *id == item.id) { return Err(source.error(format!("icon {name} is declared twice"))); }
            icons.items.push((item.id, recipe));
        } else if let Some(monster) = world.monsters.iter().find(|def| def.name == name) {
            if icons.creatures.iter().any(|(id, _)| *id == monster.id) { return Err(source.error(format!("icon {name} is declared twice"))); }
            icons.creatures.push((monster.id, recipe));
        } else { return Err(source.error(format!("icon {name}: no item or creature of that name"))); }
    }
    if !icons.shapes.is_empty() || !icons.items.is_empty() || !icons.creatures.is_empty() || !icons.materials.is_empty() {
        icons.ink = ink.ok_or_else(|| Error::new("pictures need an ink: ink \"#rrggbb\""))?;
        icons.plate = plate.ok_or_else(|| Error::new("pictures need a plate: plate \"#rrggbb\""))?;
    }
    icons.items.sort_by_key(|(id, _)| *id);
    icons.creatures.sort_by_key(|(id, _)| *id);
    lore.icons = icons;
    lore.items.sort_by_key(|(id, _)| *id);
    lore.places.sort_by_key(|(id, _)| *id);
    lore.creatures.sort_by_key(|known| known.monster);
    Ok(CodexPack { world_fingerprint: world.fingerprint(), lore })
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
    let pictured = !codex.lore.icons.shapes.is_empty();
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

    /// A tree holding one drawing and `codex`, against the shipped world pack.
    fn with_icons(name: &str, codex: &str) -> String {
        let (dir, world) = with_codex(name, codex);
        std::fs::create_dir_all(dir.join("icons/shapes")).unwrap();
        std::fs::write(dir.join("icons/shapes/box.svg"), "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 240 240\">\n<!-- a: body  b: band -->\n<path class=\"a\" d=\"M30 30L60 30L60 60Z\"/>\n<path class=\"b\" d=\"M40 40L50 40L50 50Z\"/>\n</svg>\n").unwrap();
        match compile(&dir, &world) { Ok(_) => String::new(), Err(refusal) => refusal.to_string() }
    }
    const PALETTE: &str = "ink \"#3a2e26\"\nplate \"#efe6d2\"\nmaterial \"oak\" base=\"#86623e\" shade=\"#745638\" light=\"#a38767\"\nmaterial \"horn\" base=\"#d8ccaa\" shade=\"#b2a68a\" light=\"#ded3b0\"\n";

    #[test]
    fn an_icon_is_a_shape_in_materials_and_reads_back() {
        let (dir, world) = with_codex("icon-ok", &format!("{PALETTE}icon \"Boar Hide\" shape=\"box\" a=\"oak\" b=\"horn\"\n"));
        std::fs::create_dir_all(dir.join("icons/shapes")).unwrap();
        std::fs::write(dir.join("icons/shapes/box.svg"), "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 240 240\">\n<!-- a: body  b: band -->\n<path class=\"a\" d=\"M30 30L60 30L60 60Z\"/>\n<path class=\"b\" d=\"M40 40L50 40L50 50Z\"/>\n</svg>\n").unwrap();
        let pack = compile(&dir, &world).unwrap();
        let hide = world.items.iter().find(|item| item.name == "Boar Hide").unwrap().id;
        let recipe = pack.item_icon(hide).unwrap();
        assert_eq!(pack.lore.icons.shapes[usize::from(recipe.shape)].name, "box");
        assert_eq!(recipe.slots, [Some(0), Some(1), None]);
        assert_eq!(CodexPack::from_bytes(&pack.to_bytes()).unwrap(), pack);
        assert!(!gaps(&world, &pack).contains(&"item Boar Hide has no icon".to_owned()));
        assert!(gaps(&world, &pack).contains(&"item Wolf Pelt has no icon".to_owned()));
    }

    #[test]
    fn an_icon_that_cannot_be_drawn_is_refused() {
        let icon = |line: &str| with_icons("icon-bad", &format!("{PALETTE}{line}\n"));
        assert!(icon("icon \"Boar Hide\" shape=\"nope\" a=\"oak\" b=\"horn\"").contains("no drawing named nope"));
        assert!(icon("icon \"Boar Hide\" shape=\"box\" a=\"oak\" b=\"tin\"").contains("no material named tin"));
        assert!(icon("icon \"Boar Hide\" shape=\"box\" a=\"oak\"").contains("slot b"));
        assert!(icon("icon \"Boar Hide\" shape=\"box\" a=\"oak\" b=\"horn\" c=\"oak\"").contains("slot c"));
        assert!(icon("icon \"No Such Thing\" shape=\"box\" a=\"oak\" b=\"horn\"").contains("no item or creature of that name"));
        assert!(icon("icon \"Boar Hide\" shape=\"box\" a=\"oak\" b=\"horn\"\nicon \"Boar Hide\" shape=\"box\" a=\"horn\" b=\"oak\"").contains("twice"));
        assert!(with_icons("icon-noink", &format!("{}icon \"Boar Hide\" shape=\"box\" a=\"oak\" b=\"horn\"\n", PALETTE.replace("ink \"#3a2e26\"\n", ""))).contains("need an ink"));
    }
}
