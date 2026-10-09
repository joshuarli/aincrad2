//! Shipped content shared by tests in one process.
use std::sync::OnceLock;
use a2_content::Content;

pub(crate) fn content() -> &'static Content {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    CONTENT.get_or_init(|| a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap())
}

/// The shipped words of the telling pack, compiled against `content` for a world a test builds for itself.
pub(crate) fn telling(content: &Content) -> std::sync::Arc<a2_content::telling::TellingPack> {
    std::sync::Arc::new(a2_cardinal::telling::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"), content).unwrap())
}

/// The three packs of a world that is the shipped first floor and nothing above it.
pub(crate) struct FirstFloor { pub content: Content, pub battle: a2_battle::BattlePack, pub text: a2_battle_text::NarrationPack }

/// The shipped tree built from its first floor alone, whatever floors the shipped packs
/// are built from. A run of this world ends when the first floor falls, and its one floor
/// is "the floor": a test that needs either, or that writes a floor of its own above the
/// first, runs this world and not one that goes on to the floors above.
pub(crate) fn first_floor() -> &'static FirstFloor {
    static PACKS: OnceLock<FirstFloor> = OnceLock::new();
    PACKS.get_or_init(|| {
        let shipped = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let root = std::env::temp_dir().join(format!("a2-worldlab-first-floor-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        // Each pack's part of the tree as a directory of that pack alone, keeping of the
        // floors written out only the first.
        let alone = |facet: &str| {
            let dir = root.join(facet).join("floor1");
            std::fs::create_dir_all(&dir).unwrap();
            a2_cardinal::export_facet(&shipped, facet, &dir).unwrap();
            for entry in std::fs::read_dir(dir.join("floors")).unwrap() {
                let path = entry.unwrap().path();
                if path.file_name().is_some_and(|name| name != "1") { std::fs::remove_dir_all(path).unwrap(); }
            }
            dir
        };
        let content = a2_cardinal::compile(&alone("world")).unwrap();
        let battle = a2_cardinal::battle::compile_battle_unlocked(&alone("battle")).unwrap().0;
        let text = a2_cardinal::battle::text::compile_text_unlocked(&alone("text"), &battle).unwrap().0;
        a2_cardinal::battle::check_bridge(&content, &battle).unwrap();
        std::fs::remove_dir_all(&root).unwrap();
        FirstFloor { content, battle, text }
    })
}

/// The words of the shipped tree: its world pack, the telling pack compiled against it.
fn shipped_words() -> &'static (Content, a2_content::telling::TellingPack) {
    static WORDS: OnceLock<(Content, a2_content::telling::TellingPack)> = OnceLock::new();
    WORDS.get_or_init(|| {
        let tree = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let world = content();
        (world.clone(), a2_cardinal::telling::compile(&tree, world).unwrap())
    })
}

/// The shipped words for a world whose content may differ from the shipped pack's: each
/// kind it has is told in the shipped sentence of that name, and a kind the shipped pack lacks by its name.
pub(crate) fn telling_for(content: &Content) -> std::sync::Arc<a2_content::telling::TellingPack> {
    let (shipped, words) = shipped_words();
    let sentences = content.chronicle_kinds.iter().map(|kind| {
        shipped.chronicle_kinds.iter().position(|known| known.name == kind.name).map_or_else(|| kind.name.clone(), |at| words.words.sentences[at].clone())
    }).collect();
    let stakes = content.chronicle_kinds.iter().map(|kind| shipped.chronicle_kinds.iter().position(|known| known.name == kind.name).map_or(0, |at| words.words.stakes[at])).collect();
    let position = |kind: &a2_content::ChronicleKindDef| shipped.chronicle_kinds.iter().position(|known| known.name == kind.name);
    let families = content.chronicle_kinds.iter().map(|kind| position(kind).map_or_else(String::new, |at| words.words.families[at].clone())).collect();
    let variants = content.chronicle_kinds.iter().map(|kind| position(kind).map_or_else(Vec::new, |at| words.words.variants[at].clone())).collect();
    std::sync::Arc::new(a2_content::telling::TellingPack { world_fingerprint: content.fingerprint(), words: a2_content::telling::Words { templates: words.words.templates.clone(), sentences, stakes, families, variants } })
}

/// A world told in the shipped words.
pub(crate) fn told_world(content: &Content, battle: &a2_battle::BattlePack, seed: u64) -> a2_sim::World {
    a2_sim::World::new(content, battle, seed).told_in(telling_for(content))
}
