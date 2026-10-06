//! Shipped content shared by tests in one process.
use std::sync::OnceLock;
use a2_content::Content;

pub(crate) fn content() -> &'static Content {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    CONTENT.get_or_init(|| a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap())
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
