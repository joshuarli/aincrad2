//! A real run shared by the tests that check a reading against the world it is read from.
use std::sync::OnceLock;
use a2_base::SimTime;
use a2_content::Content;
use a2_sim::World;

/// The shipped packs and the first twelve days of seed 1 under them, run once.
pub(crate) fn twelve_days()->&'static (Content,World) {
    static RUN:OnceLock<(Content,World)>=OnceLock::new();
    RUN.get_or_init(||{
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let content=a2_cardinal::compile(&root).unwrap();
        let battle=a2_cardinal::battle::compile_battle_unlocked(&root).unwrap().0;
        let mut world=World::new(&content,&battle,1);
        world.run_until(SimTime(12*1440));
        let content=world.content.as_ref().clone();
        (content,world)
    })
}

/// The schema the shipped pack authors for a chronicle kind, so a hand-built fixture
/// records and reads its events under the same contract a real run does.
pub(crate) fn shipped_schema(name:&str)->a2_content::ChronicleSchemaDef {
    static PACK:OnceLock<Content>=OnceLock::new();
    let pack=PACK.get_or_init(||a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap());
    pack.chronicle_kinds.iter().find(|kind|kind.name==name).unwrap_or_else(||panic!("the shipped pack declares no chronicle kind `{name}`")).schema.clone()
}
