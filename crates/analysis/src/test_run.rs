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
        let telling=std::sync::Arc::new(a2_cardinal::telling::compile(&root,&content).unwrap());
        let mut world=World::new(&content,&battle,1).told_in(telling);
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

/// The shipped words for a world whose content may differ from the shipped pack's: each kind
/// it has is told in the shipped sentence of that name, and a kind the shipped pack lacks by its name.
pub(crate) fn telling_for(content:&Content)->std::sync::Arc<a2_content::telling::TellingPack> {
    static SHIPPED:OnceLock<(Content,a2_content::telling::TellingPack)>=OnceLock::new();
    let (shipped,words)=SHIPPED.get_or_init(||{
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let world=a2_cardinal::compile(&root).unwrap();
        let telling=a2_cardinal::telling::compile(&root,&world).unwrap();
        (world,telling)
    });
    let sentences=content.chronicle_kinds.iter().map(|kind|shipped.chronicle_kinds.iter().position(|known|known.name==kind.name).map_or_else(||kind.name.clone(),|at|words.words.sentences[at].clone())).collect();
    let stakes=content.chronicle_kinds.iter().map(|kind|shipped.chronicle_kinds.iter().position(|known|known.name==kind.name).map_or(0,|at|words.words.stakes[at])).collect();
    let by_name=|at:&dyn Fn(usize)->String|content.chronicle_kinds.iter().map(|kind|shipped.chronicle_kinds.iter().position(|known|known.name==kind.name).map_or_else(String::new,|index|at(index))).collect::<Vec<_>>();
    let families=by_name(&|at|words.words.families[at].clone());
    let frames=content.chronicle_kinds.iter().map(|kind|shipped.chronicle_kinds.iter().position(|known|known.name==kind.name).map_or(a2_content::telling::Frame::Befell,|at|words.words.frames[at])).collect();
    let variants=content.chronicle_kinds.iter().map(|kind|shipped.chronicle_kinds.iter().position(|known|known.name==kind.name).map_or_else(Vec::new,|at|words.words.variants[at].clone())).collect();
    std::sync::Arc::new(a2_content::telling::TellingPack {world_fingerprint:content.fingerprint(),words:a2_content::telling::Words {templates:words.words.templates.clone(),sentences,stakes,families,frames,variants}})
}

/// A world told in the shipped words.
pub(crate) fn told_world(content:&Content,battle:&a2_battle::BattlePack,seed:u64)->World {
    World::new(content,battle,seed).told_in(telling_for(content))
}

/// A longer shared sample for assertions that need recorded deaths and retained fights:
/// the twelve-day run carried on, a day at a time, until someone has died in a fight the
/// run kept. A month without one is a valid run, so the sample is bounded by days and
/// not by a calendar date the shipped balance happens to meet.
pub(crate) fn thirty_days()->&'static (Content,World) {
    static RUN:OnceLock<(Content,World)>=OnceLock::new();
    RUN.get_or_init(||{
        let (content,earlier)=twelve_days();
        let mut world=earlier.clone();
        world.run_until(SimTime(30*1440));
        let none=crate::why::Decisions::new(world.players.len(),&[]);
        let kept_death=|world:&World|world.players.iter().any(|player|crate::why::death_story(world,content,&none,player.id).is_some_and(|story|story.fight.is_some()));
        for day in 31..=120 {
            if kept_death(&world) {break;}
            world.run_until(SimTime(day*1440));
        }
        assert!(kept_death(&world),"the death-history sample needs a death in a kept fight within 120 days");
        (content.clone(),world)
    })
}
