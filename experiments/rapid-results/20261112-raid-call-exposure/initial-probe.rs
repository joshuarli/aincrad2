use std::collections::BTreeSet;
use std::path::Path;
use a2_base::{ids::{BossId, LocationId, PlayerId}, SimTime};
use a2_content::runtime::{FactName, GoalName};
use a2_protocol::Proposal;
use a2_sim::World;
use a2_worldlab::{storage, Result};
use serde_json::{json, Value};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn sample(world: &World, cohort: &BTreeSet<PlayerId>, boss: BossId, ask: u16) -> Result<Value> {
    let meeting_kind = world.content.runtime.fact(FactName::RaidMeeting).ok_or("missing raid meeting fact")?;
    let location_kind = world.content.runtime.fact(FactName::RaidMeetingLocation).ok_or("missing raid meeting location fact")?;
    let clear_goal = world.content.runtime.goal(GoalName::ClearBoss);
    let mut actors = Vec::new();
    for id in cohort {
        let player = &world.players[id.index()];
        if !player.is_alive() {
            actors.push(json!({"player":id.0,"alive":false,"level":player.body.level}));
            continue;
        }
        let view = world.observe(*id);
        let standing = a2_sim::agent::believed_standing_boss(&view, &world.content).map(|(id, level)| json!({"boss":id.0,"ask":level}));
        let calls: Vec<_> = view.beliefs.iter().filter(|belief| belief.fact.kind == meeting_kind && belief.fact.a == u32::from(boss.0)).map(|meeting| {
            let place = view.beliefs.iter().find(|belief| belief.fact.kind == location_kind && belief.fact.a == meeting.fact.a && belief.fact.b == meeting.fact.b);
            let at = place.and_then(|belief| u16::try_from(belief.value).ok()).map(LocationId).filter(|at| at.index() < world.content.locations.len());
            let minutes = at.and_then(|at| a2_sim::agent::travel_minutes(&view, &world.content, at));
            let start = u32::try_from(meeting.value).ok();
            let confident = meeting.confidence.get() >= world.content.tuning.assumption_confidence && place.is_some_and(|belief| belief.confidence.get() >= world.content.tuning.assumption_confidence);
            let reachable_before_start = confident && start.is_some_and(|start| start > world.time.0 && minutes.is_some_and(|minutes| minutes <= start - world.time.0));
            json!({"organizer":meeting.fact.b,"meeting":meeting,"location_belief":place,"route_minutes":minutes,"confident_upcoming_reachable":reachable_before_start})
        }).collect();
        let signups: Vec<_> = view.commitments.iter().filter(|commitment| matches!(commitment.proposal, Proposal::RaidSignup {boss: held} if held == boss)).collect();
        actors.push(json!({"player":id.0,"alive":true,"level":player.body.level,"qualified":u16::from(player.body.level)>=ask,
            "location":player.body.location.0,"floor":world.content.runtime.floor_of(player.body.location),"standing":standing,
            "clear_goal":player.mind.goals.iter().any(|goal| Some(goal.kind)==clear_goal),"calls":calls,"signups":signups}));
    }
    Ok(json!({"minute":world.time.0,"actors":actors}))
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.len()!=3 {return Err("usage: raid_call_exposure RUN SEED".into());}
    let expected = match args[2].as_str() {
        "603" => "2dc5bca8d3215f3ae598a3afbcb62be83eccc68b2b59ea4229dc19277e954349",
        "606" => "b9886d37431a3623c8f6e4168f1bb84bc24a0363fc1c62922ddf8326d8f5a669",
        _ => return Err("unknown seed".into()),
    };
    let mut world = storage::restore_day_for_timing(Path::new(&args[1]),140)?;
    world.validate_invariants()?;
    if world.time != SimTime(140*1440) || world.seed.to_string()!=args[2] {return Err("wrong saved checkpoint".into());}
    let checkpoint_hash = a2_sim::world::hex(&world.hash());
    let expected_checkpoint = if args[2] == "603" {"7c81d382d74d5fd5f1bb7ea67286479ae8e5383a2fabee8175687ab721ef9c9c"} else {"7691e2f025ec48f376464e928fab4e50b3ce9684fe2538e0bb1ea5c0ac640c21"};
    if checkpoint_hash != expected_checkpoint {return Err("checkpoint identity mismatch".into());}
    let boss = world.content.floors.iter().filter_map(|floor| floor.boss).find(|id|world.bosses[id.index()].fallen.is_none()).ok_or("no standing floor boss")?;
    let ask = world.content.bosses[boss.index()].raid_min_level;
    let cohort: BTreeSet<_> = world.players.iter().filter(|player|player.is_alive()
        && u16::from(player.body.level)>=ask.saturating_sub(6)
        && player.mind.career.is_some_and(|career|["scout","broker"].contains(&world.content.careers[career.index()].name.as_str())))
        .map(|player|player.id).collect();
    let deaths_before=world.players.iter().filter(|player|!player.is_alive()).count();
    let mut samples=vec![sample(&world,&cohort,boss,ask)?];
    let mut daily=Vec::new();
    for minute in (140*1440+120..=142*1440).step_by(120) {
        world.run_until(SimTime(minute));
        if world.time != SimTime(minute) {return Err("unreached requested boundary".into());}
        if minute%1440==0 {world.validate_invariants()?;daily.push(json!({"minute":minute,"hash":a2_sim::world::hex(&world.hash()),"invariants":"ok"}));}
        samples.push(sample(&world,&cohort,boss,ask)?);
    }
    let final_hash=a2_sim::world::hex(&world.hash());
    let valid=final_hash==expected;
    println!("{}",serde_json::to_string(&json!({"seed":args[2],"checkpoint_hash":checkpoint_hash,"content_fingerprint":a2_sim::world::hex(&world.content_fp),"battle_fingerprint":a2_sim::world::hex(&world.battle_fp),"executable_blake3":storage::code_identity()?,"initial_invariants":"ok","daily":daily,"expected_day142_hash":expected,"valid":valid,"cohort_size":cohort.len(),"original_boss":boss.0,"original_ask":ask,"deaths":world.players.iter().filter(|player|!player.is_alive()).count()-deaths_before,"samples":samples}))?);
    if !valid {return Err("saved endpoint mismatch".into());}
    Ok(())
}
