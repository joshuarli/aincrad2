use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;
use a2_base::{ids::PlayerId, SimTime};
use a2_content::runtime::GoalName;
use a2_protocol::Proposal;
use a2_sim::{instrumentation::Stage, World};
use a2_worldlab::{storage, Result};
use serde_json::{json, Value};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn actors(world: &World, cohort: &BTreeSet<PlayerId>, ask: u16) -> Vec<Value> {
    let clear = world.content.runtime.goal(GoalName::ClearBoss);
    cohort.iter().map(|id| {
        let p = &world.players[id.index()];
        json!({"player":id.0,"alive":p.is_alive(),"level":p.body.level,"qualified":u16::from(p.body.level)>=ask,
            "career":p.mind.career.map(|id|world.content.careers[id.index()].name.as_str()),
            "clear_goal":p.mind.goals.iter().any(|goal|Some(goal.kind)==clear),"goal_count":p.mind.goals.len(),"location":p.body.location.0})
    }).collect()
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if !(3..=4).contains(&args.len()) {return Err("usage: call_goal RUN SEED [CANDIDATE_CONTENT]".into());}
    let (expected_checkpoint,expected_end)=match args[2].as_str() {
        "603" => ("7c81d382d74d5fd5f1bb7ea67286479ae8e5383a2fabee8175687ab721ef9c9c","2dc5bca8d3215f3ae598a3afbcb62be83eccc68b2b59ea4229dc19277e954349"),
        "606" => ("7691e2f025ec48f376464e928fab4e50b3ce9684fe2538e0bb1ea5c0ac640c21","b9886d37431a3623c8f6e4168f1bb84bc24a0363fc1c62922ddf8326d8f5a669"),
        _ => return Err("unknown seed".into()),
    };
    let mut world=storage::restore_day_for_timing(Path::new(&args[1]),140)?;
    world.validate_invariants()?;
    if world.time != SimTime(140*1440) || world.seed.to_string()!=args[2] {return Err("wrong saved checkpoint".into());}
    let checkpoint_hash=a2_sim::world::hex(&world.hash());
    if checkpoint_hash != expected_checkpoint {return Err("checkpoint identity mismatch".into());}
    let saved_content=a2_sim::world::hex(&world.content_fp);
    let saved_battle=a2_sim::world::hex(&world.battle_fp);
    if saved_content!="b3c6acd3fcc136abf39f39f89eb08972a1e07c6230010cd05372807803684c6b" || saved_battle!="0173d4e62f4cabc5fbbb630552b8301d7e3ae97ab9ab8793927092b8c0e52084" {return Err("saved pack mismatch".into());}
    let boss=world.content.floors.iter().filter_map(|floor|floor.boss).find(|id|world.bosses[id.index()].fallen.is_none()).ok_or("no frontier boss")?;
    let ask=world.content.bosses[boss.index()].raid_min_level;
    let cohort:BTreeSet<_>=world.players.iter().filter(|player|player.is_alive() && u16::from(player.body.level)>=ask.saturating_sub(6)
        && player.mind.career.is_some_and(|career|["scout","broker"].contains(&world.content.careers[career.index()].name.as_str())))
        .map(|player|player.id).collect();
    let initial=actors(&world,&cohort,ask);
    let mut graft=Vec::new();
    if let Some(dir)=args.get(3) {
        let compiled=a2_cardinal::compile_with_overlays(Path::new(dir),&[])?;
        let content=Arc::make_mut(&mut world.content);
        let clear=content.runtime.goal(GoalName::ClearBoss).ok_or("missing clear goal")?;
        for name in ["scout","broker"] {
            let old=content.careers.iter().find(|career|career.name==name).ok_or("saved career missing")?.clone();
            let candidate=compiled.careers.iter().find(|career|career.name==name).ok_or("candidate career missing")?.clone();
            if old.goals.iter().any(|(goal,_)|*goal==clear) || candidate.goals.iter().filter(|(goal,_)|*goal==clear).count()!=1 {return Err("unexpected career clear-goal shape".into());}
            let mut normalized=candidate.clone();normalized.goals.retain(|(goal,_)|*goal!=clear);
            if serde_json::to_value(&normalized)?!=serde_json::to_value(&old)? {return Err("career graft changes more than clear-boss offer".into());}
            graft.push(json!({"old":old,"candidate":candidate}));
            content.careers[old.id.index()]=candidate;
        }
        content.resolve_runtime()?;world.content_fp=world.content.fingerprint();
    }
    world.validate_invariants()?;
    let content_fingerprint=a2_sim::world::hex(&world.content_fp);
    let deaths_before=world.players.iter().filter(|player|!player.is_alive()).count();
    let messages_before=world.standing.messages.len();
    let musters_before=world.tallies.boss(boss,Stage::BossMuster).passed;
    let attempts_before=world.tallies.boss(boss,Stage::BossAttempt).passed;
    let mut daily=Vec::new();
    let mut samples=vec![json!({"minute":world.time.0,"actors":actors(&world,&cohort,ask)})];
    for minute in (140*1440+120..=142*1440).step_by(120) {
        world.run_until(SimTime(minute));
        if world.time!=SimTime(minute) {return Err("unreached requested boundary".into());}
        if minute%1440==0 {world.validate_invariants()?;daily.push(json!({"minute":minute,"hash":a2_sim::world::hex(&world.hash()),"invariants":"ok"}));}
        samples.push(json!({"minute":minute,"actors":actors(&world,&cohort,ask)}));
    }
    let requests:Vec<_>=world.standing.messages.iter().skip(messages_before).filter(|message|cohort.contains(&message.from)).filter_map(|message| {
        let call=world.standing.commitments.get(message.commitment.index())?;
        if !matches!(call.proposal,Proposal::RaidSignup {boss:held} if held==boss) || message.to!=call.created_by || message.from==call.created_by {return None;}
        Some(json!({"message":message,"call":call}))
    }).collect();
    let requesters:BTreeSet<_>=requests.iter().filter_map(|row|row["message"]["from"].as_u64()).collect();
    let final_hash=a2_sim::world::hex(&world.hash());
    let valid=args.len()==4 || final_hash==expected_end;
    println!("{}",serde_json::to_string(&json!({"seed":args[2],"checkpoint_hash":checkpoint_hash,"saved_content":saved_content,"saved_battle":saved_battle,
        "content_fingerprint":content_fingerprint,"executable_blake3":storage::code_identity()?,"graft":graft,"cohort_size":cohort.len(),"original_boss":boss.0,"original_ask":ask,
        "initial":initial,"final":actors(&world,&cohort,ask),"samples":samples,"cohort_deaths":cohort.iter().filter(|id|!world.players[id.index()].is_alive()).count(),
        "total_deaths":world.players.iter().filter(|player|!player.is_alive()).count()-deaths_before,"requesters":requesters,"requests":requests,
        "original_boss_musters":world.tallies.boss(boss,Stage::BossMuster).passed-musters_before,
        "original_boss_attempts":world.tallies.boss(boss,Stage::BossAttempt).passed-attempts_before,
        "daily":daily,"expected_control_end":expected_end,"valid":valid}))?);
    if !valid {return Err("control endpoint mismatch".into());}
    Ok(())
}
