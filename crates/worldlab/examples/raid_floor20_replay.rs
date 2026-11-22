use std::collections::BTreeMap;
use std::path::Path;

use a2_base::{ids::BossId, time::MINUTES_PER_DAY, SimTime};
use a2_content::runtime::{ChronicleName, FactName};
use a2_protocol::Proposal;
use a2_sim::{instrumentation::Stage, world::hex};
use a2_worldlab::{storage, Result};
use serde_json::{json, Value};

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let [_, root, mode] = args.as_slice() else { return Err("expected RUN control|candidate|candidate-native|candidate-saved".into()); };
    let root=Path::new(root);
    let meta:storage::RunMeta=serde_json::from_reader(std::fs::File::open(root.join("meta.json"))?)?;
    let check_day=match mode.as_str() {"control"=>Some(75),"candidate-native"=>Some(80),"candidate"|"candidate-saved"=>None,_=>return Err("invalid replay mode".into())};
    let expected=check_day.map(|day|storage::restore_day_for_timing(root,day).map(|world|world.hash())).transpose()?;
    let mut world=storage::restore_floor_for_timing(root,19)?;
    world.validate_invariants()?;
    let start=world.time;
    let start_hash=hex(&world.hash());
    let baseline_floor=meta.floors.iter().find(|row|row.floor==19).ok_or("missing floor-19 record")?;
    if world.barrier_enabled()||world.seed!=601||world.players.len()!=10000||start.0!=baseline_floor.minute||start_hash!=baseline_floor.hash {
        return Err("unexpected shared checkpoint".into());
    }
    let end=if matches!(mode.as_str(),"candidate-native"|"candidate-saved") {SimTime(81*MINUTES_PER_DAY)}else{start.plus_minutes(10*MINUTES_PER_DAY)};
    let story_start=world.chronicle.len();
    let message_start=world.standing.messages.len();
    let base=world.tallies.clone();
    let boss=world.content.floors.iter().find(|floor|floor.number==20).and_then(|floor|floor.boss).ok_or("missing floor boss")?;
    let field_bosses:Vec<_>=world.content.bosses.iter().filter(|b|b.field&&world.content.runtime.floor_of(b.location)==20).map(|b|b.id).collect();
    let mut bosses=field_bosses;
    bosses.push(boss);
    let earlier=world.content.floor_hub(19).ok_or("missing floor-19 hub")?;
    let later=world.content.floor_hub(20).ok_or("missing floor-20 hub")?;
    let meeting=world.content.runtime.fact(FactName::RaidMeeting).ok_or("missing meeting fact")?;
    let mut day75=None;
    let mut day80=None;
    if mode=="candidate-saved" {
        world=storage::restore_day_for_timing(root,81)?;
        if world.time!=end || hex(&world.hash())!=meta.final_hash {return Err("saved native endpoint does not match metadata".into());}
    } else {
    for minute in (71..=80).map(|day|day*MINUTES_PER_DAY).filter(|minute|start.0<*minute&&*minute<end.0).chain(std::iter::once(end.0)) {
        world.run_until(SimTime(minute));
        if world.time.0!=minute {return Err("incomplete replay".into());}
        if minute==75*MINUTES_PER_DAY || check_day.is_some_and(|day|minute==day*MINUTES_PER_DAY) {
            let hash=world.hash();
            if check_day.is_some_and(|day|minute==day*MINUTES_PER_DAY)&&expected.is_some_and(|saved|saved!=hash) {return Err("replay did not reproduce saved daily checkpoint".into());}
            if minute==75*MINUTES_PER_DAY {day75=Some(hex(&hash));}else{day80=Some(hex(&hash));}
        }
    }
    }
    world.validate_invariants()?;
    let delta=world.tallies.delta_from(&base)?;
    let mut calls=BTreeMap::new();
    let mut formed=BTreeMap::new();
    let mut attempts=Vec::new();
    let mut notices=Vec::new();
    for event in world.chronicle.range(story_start..) {
        match world.content.runtime.chronicle_name(event.kind) {
            Some(ChronicleName::RaidAnnounced) => {
                let Some(id)=event.commitment else {continue;};
                let Some(call)=world.standing.commitments.get(id.index()) else {continue;};
                let Proposal::RaidSignup {boss}=call.proposal else {continue;};
                if bosses.contains(&boss) {calls.insert(id, call);}
            }
            Some(ChronicleName::RaidFormed) => {
                if let Some(id)=event.commitment.filter(|id|calls.contains_key(id)) {
                    formed.insert(id,json!([event.time,event.actors]));
                }
            }
            Some(ChronicleName::BossAttempt) => {
                let Ok(raw)=u16::try_from(event.value) else {continue;};
                if bosses.contains(&BossId(raw)) {attempts.push(json!([raw,event.time,event.actors]));}
            }
            Some(ChronicleName::FactLearned) => {
                if let Some(key)=event.fact.filter(|key|key.kind==meeting&&key.a==u32::from(boss.0)) {
                    notices.push(json!([event.time,event.location,event.actors.first(),key.b,event.value,event.second]));
                }
            }
            _ => {}
        }
    }
    let mut requests:BTreeMap<_,Vec<_>>=BTreeMap::new();
    for message in world.standing.messages.iter().skip(message_start) {
        if calls.contains_key(&message.commitment) {
            requests.entry(message.commitment).or_default().push(json!([message.created,message.from,message.to]));
        }
    }
    let calls:Vec<_>=calls.into_iter().map(|(id,call)|json!({
        "call":id,"boss":match call.proposal {Proposal::RaidSignup {boss}=>boss,_=>unreachable!()},
        "caller":call.created_by,"at":call.location,"announced":call.created,"start":call.window.start,"end":call.window.end,
        "phase":format!("{:?}",call.phase),"duties":call.obligations.iter().map(|duty|json!([duty.who,format!("{:?}",duty.status)])).collect::<Vec<_>>(),
        "muster":formed.get(&id),"requests":requests.remove(&id).unwrap_or_default()
    })).collect();
    let rows:Vec<Value>=bosses.into_iter().map(|id| {
        let def=&world.content.bosses[id.index()];
        let stages=[Stage::BossCalled,Stage::BossSignup,Stage::CommitmentAccepted,Stage::BossMuster,Stage::BossAttempt,Stage::BossWin];
        json!({"id":id,"name":def.name,"field":def.field,"ask_level":def.raid_min_level,"ask_size":def.raid_min_size,
            "fallen":world.bosses[id.index()].fallen.map(|row|row.0),
            "funnel":stages.into_iter().map(|stage|(stage.name(),delta.boss(id,stage).passed)).collect::<BTreeMap<_,_>>()})
    }).collect();
    println!("{}",json!({"seed":world.seed,"mode":mode,"start":start,"start_hash":start_hash,"end":end,"end_hash":hex(&world.hash()),
        "day75_hash":day75,"day80_hash":day80,"validated_saved_day75":mode=="control"&&day75.is_some(),"validated_saved_day80":mode=="candidate-native"&&day80.is_some(),"earlier_hub":earlier,"muster_hub":later,
        "bosses":rows,"calls":calls,"attempt_events":attempts,"notice_events":notices,"valid":true}));
    Ok(())
}
