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
    let frames = content.chronicle_kinds.iter().map(|kind| position(kind).map_or(a2_content::telling::Frame::Befell, |at| words.words.frames[at])).collect();
    let variants = content.chronicle_kinds.iter().map(|kind| position(kind).map_or_else(Vec::new, |at| words.words.variants[at].clone())).collect();
    std::sync::Arc::new(a2_content::telling::TellingPack { world_fingerprint: content.fingerprint(), words: a2_content::telling::Words { templates: words.words.templates.clone(), sentences, stakes, families, frames, variants } })
}

/// A world told in the shipped words.
pub(crate) fn told_world(content: &Content, battle: &a2_battle::BattlePack, seed: u64) -> a2_sim::World {
    a2_sim::World::new(content, battle, seed).told_in(telling_for(content))
}

/// Freeze the synthetic six-pack fixture through the same archive writer as real runs.
pub(crate) fn create(root:&std::path::Path,content:&Content,battle:&a2_battle::BattlePack,text:&a2_battle_text::NarrationPack,story:&a2_story::StoryPack,codex:&a2_content::codex::CodexPack,world:&a2_sim::World)->super::Result<()> {
    let telling=world.telling.as_ref().clone();
    let packs=a2_release::LoadedPacks::new(content.clone(),battle.clone(),text.clone(),story.clone(),codex.clone(),telling)?;
    let calibration=a2_release::EffectiveCalibration::new(&a2_base::calibration::CALIBRATION,&packs);
    let inputs=a2_release::BuildInputs {development_variant:None,format:a2_release::BUILD_INPUTS_FORMAT,sources:Vec::new(),overlays:Vec::new(),calibration_digest:calibration.calibration_digest,players:None,floors:None,producer:a2_release::current_producer()};
    let release=a2_release::LoadedRelease::from_packs(packs,inputs,calibration,a2_release::EngineDescriptor::current())?;
    super::storage::create_release(root,&release,world)
}

/// Read-only analysis fixtures have no archived artifact and never claim a recorded replay.
pub(crate) fn binding()->super::storage::ReleaseBinding {
    use super::storage::{ExecutionIdentity,ReleaseBinding,Scenario};
    ReleaseBinding {format:1,release_id:a2_release::Digest::of(b"synthetic analysis fixture"),manifest_digest:a2_release::Digest::of(b"synthetic analysis fixture manifest"),manifest_format:a2_release::RELEASE_FORMAT,
        execution:ExecutionIdentity {engine:a2_release::EngineDescriptor::current(),executable_digest:a2_release::Digest::of(b"synthetic analysis fixture executable"),target:env!("A2_BUILD_TARGET").into(),toolchain:env!("A2_BUILD_TOOLCHAIN").into(),profile:env!("A2_BUILD_PROFILE").into(),features:Vec::new()},
        scenario:Scenario {seed:0,day_cap:0,external_players:Vec::new(),profile:None}}
}

/// A complete shipped vocabulary with no people, for persistence tests of exact clocks.
pub(crate) fn quiet_release()->&'static a2_release::LoadedRelease {
    static RELEASE:OnceLock<a2_release::LoadedRelease>=OnceLock::new();
    RELEASE.get_or_init(|| {
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let source=a2_cardinal::release::compile_release(a2_cardinal::release::BuildOptions {world:root.clone(),battle:root.clone(),narration:root,overlays:Vec::new(),players:Some(1),floors:None,calibration:None},&a2_release::EngineDescriptor::current()).unwrap();
        let pack=source.packs();let mut content=pack.content().as_ref().clone();content.population.count=0;content.population.cast=false;content.resolve_runtime().unwrap();
        let fingerprint=content.fingerprint();let mut story=pack.story().as_ref().clone();story.world_fingerprint=fingerprint;
        let mut codex=pack.codex().as_ref().clone();codex.world_fingerprint=fingerprint;let mut telling=pack.telling().as_ref().clone();telling.world_fingerprint=fingerprint;
        let packs=a2_release::LoadedPacks::new(content,pack.battle().as_ref().clone(),pack.narration().as_ref().clone(),story,codex,telling).unwrap();
        let calibration=a2_release::EffectiveCalibration::new(&a2_base::calibration::CALIBRATION,&packs);
        let mut inputs=source.build_inputs().clone();inputs.players=None;
        a2_release::LoadedRelease::from_packs(packs,inputs,calibration,a2_release::EngineDescriptor::current()).unwrap()
    })
}
