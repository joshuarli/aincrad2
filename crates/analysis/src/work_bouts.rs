//! A retained work contest's telling comes from its actual engine events.
use a2_battle::{Recorder,record::EventKind};
use a2_sim::bridge::work::Record;

pub fn telling(pack:&a2_battle::BattlePack,content:&a2_content::Content,record:&Record)->Vec<String> {
    let profile=&pack.work[record.profile.index()];
    let outcome=record.replay(pack,Recorder::Log);
    let mut lines=Vec::new();
    for event in &outcome.log.events {
        match event.kind {
            EventKind::ActionIntentObserved {observer,cue,specificity,..} if observer==a2_battle::ActorId(0)=>lines.push(format!("At tick {}, they read {} (clarity {}).",event.tick,pack.cues[cue.index()].name.replace('-'," "),specificity)),
            EventKind::ActionStarted {actor,ability,..} if actor==a2_battle::ActorId(1)=>if let Some(phase)=profile.phases.iter().find(|phase|phase.ability==ability) {lines.push(format!("At tick {}, {} began.",event.tick,phase.name));},
            EventKind::ActionResolved {actor,ability} if actor==a2_battle::ActorId(0)&&ability!=pack.core.wait=>lines.push(format!("At tick {}, {} finished.",event.tick,pack.abilities[ability.index()].name.trim_start_matches("work-").replace('-'," "))),
            EventKind::StatusApplied {actor,status,..} if actor==a2_battle::ActorId(0)&&profile.phases.iter().any(|phase|phase.mishap==status)=>lines.push(format!("At tick {}, {} left {}.",event.tick,profile.phases.iter().find(|phase|phase.mishap==status).expect("phase was found").name,pack.statuses[status.index()].name.trim_start_matches(&format!("{}-",profile.name)).replace('-'," "))),
            EventKind::TideChanged {to,..}=>lines.push(format!("At tick {}, the run of the work moved to {}.",event.tick,if to>0 {"their favour"}else if to<0 {"against them"}else{"even"})),
            EventKind::MoraleStateChanged {actor,state} if actor==a2_battle::ActorId(0)=>lines.push(format!("At tick {}, their nerve became {}.",event.tick,format!("{state:?}").to_lowercase())),
            _=>{},
        }
    }
    lines.push(format!("The contest ended at tick {}, at grade {}.",outcome.duration,record.grade));
    if let Some(product)=&record.product {lines.push(format!("It made {} servings of {}, grade {}.",product.qty,content.items[product.kind.index()].name,product.grade));}
    lines
}
