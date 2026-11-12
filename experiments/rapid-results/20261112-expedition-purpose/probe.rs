use std::collections::{BTreeMap,BTreeSet};
use std::path::Path;
use std::sync::Arc;
use a2_base::{SimTime,ids::PlayerId};
use a2_content::runtime::GoalName;
use a2_protocol::{Action,Proposal};
use a2_sim::{World,tuning_trace::TuningEvent};
use a2_worldlab::{Result,storage};
use serde_json::{Value,json};

#[global_allocator]
static ALLOC:mimalloc::MiMalloc=mimalloc::MiMalloc;

fn actors(world:&World,cohort:&BTreeSet<PlayerId>)->Vec<Value> {
    cohort.iter().map(|id| {
        let p=&world.players[id.index()];
        json!({"player":id.0,"alive":p.is_alive(),"level":p.body.level,"xp":world.content.tuning.total_xp(p.body.level,p.body.xp),
            "location":p.body.location.0,"explored":p.explored_locations.len(),"party":p.party.map(|id|id.0)})
    }).collect()
}

fn main()->Result<()> {
    let argv:Vec<_>=std::env::args().collect();
    if !(4..=5).contains(&argv.len()) {return Err("RUN DAY DAYS [GRAFT_CONTENT]".into());}
    let day:u32=argv[2].parse()?;let days:u32=argv[3].parse()?;
    if days==0||days>10 {return Err("diagnostic horizon must be 1..10 days".into());}
    let start=day.checked_mul(1440).ok_or("start overflow")?;
    let end=day.checked_add(days).and_then(|day|day.checked_mul(1440)).ok_or("end overflow")?;
    let mut world=storage::restore_day_for_timing(Path::new(&argv[1]),day)?;
    world.validate_invariants()?;assert_eq!(world.time,SimTime(start));
    let checkpoint_hash=a2_sim::world::hex(&world.hash());
    let frontier=world.content.floors.iter().filter_map(|floor|floor.boss).find(|boss|world.bosses[boss.index()].fallen.is_none()).ok_or("no frontier")?;
    let ask=world.content.bosses[frontier.index()].raid_min_level;
    let discovery=world.content.runtime.goal(GoalName::Discover);
    let cohort:BTreeSet<_>=world.players.iter().filter(|p|p.is_alive()&&p.party.is_none()&&p.raid.is_none()
        &&u16::from(p.body.level)>=ask.saturating_sub(6)
        &&p.mind.career.is_some_and(|id|["scout","broker"].contains(&world.content.careers[id.index()].name.as_str()))
        &&p.mind.goals.iter().any(|goal|Some(goal.kind)==discovery)).map(|p|p.id).collect();
    let initial=actors(&world,&cohort);
    let mut graft=Vec::new();
    if let Some(dir)=argv.get(4) {
        let compiled=a2_cardinal::compile_with_overlays(Path::new(dir),&[])?;
        let content=Arc::make_mut(&mut world.content);
        for name in ["gather-dungeon-scouts"] {
            let old=content.methods.iter().find(|method|method.name==name).ok_or("missing saved gathering method")?.clone();
            let candidate=compiled.methods.iter().find(|method|method.name==name).ok_or("missing candidate gathering method")?.clone();
            let mut normalized=candidate.clone();
            assert_eq!(candidate.steps[0].argument.as_deref(),Some("frontier-escort"));
            normalized.steps[0].argument=Some("party-invite".into());
            assert_eq!(candidate.says,"gather company to explore the frontier");normalized.says=old.says.clone();
            let mut expected=old.considerations.clone();
            expected[0].consideration=compiled.considerations.iter().find(|row|row.name=="frontier-information-gain").ok_or("missing frontier consideration")?.id;
            expected.push(a2_content::WeightedConsideration {consideration:compiled.considerations.iter().find(|row|row.name=="social").ok_or("missing social consideration")?.id,gate:false});
            assert_eq!(serde_json::to_value(&candidate.considerations)?,serde_json::to_value(&expected)?);
            normalized.considerations=old.considerations.clone();
            assert_eq!(serde_json::to_value(&normalized)?,serde_json::to_value(&old)?,"graft must change only the declared proposal, its frontier gate, social value and wording");
            graft.push(json!({"old":old,"candidate":candidate}));
            content.methods[old.id.index()]=candidate;
        }
        content.resolve_runtime()?;world.content_fp=world.content.fingerprint();
    }
    world.validate_invariants()?;
    let mut exposure=BTreeMap::<String,u64>::new();
    for id in &cohort {
        let trace=a2_sim::agent::trace(&world.observe(*id),&world.content);
        for method in trace.methods.iter().filter(|method|method.allowed) {
            let name=&world.content.methods[usize::from(method.id)].name;
            if name.starts_with("gather-") {*exposure.entry(name.clone()).or_default()+=1;}
        }
    }
    let deaths_before=world.players.iter().filter(|p|!p.is_alive()).count();
    let attempts_before=world.tallies.boss(frontier,a2_sim::instrumentation::Stage::BossAttempt).passed;
    let commitments_before=world.standing.commitments.len();
    let mut rows=Vec::new();let mut episodes=Vec::new();let mut encounters=Vec::new();
    let mut explore_ids=BTreeSet::new();let mut grouped_xp_ids=BTreeSet::new();
    let mut xp_grouped=0u64;let mut wait_minutes=0u64;let mut recovery_minutes=0u64;
    world.enable_tuning_trace()?;
    for minute in (start+60..=end).step_by(60) {
        world.run_until(SimTime(minute));
        if world.time!=SimTime(minute) {return Err("continuation stopped before its requested boundary".into());}
        if minute%1440==0 {
            world.validate_invariants()?;
            rows.push(json!({"day":minute/1440,"hash":a2_sim::world::hex(&world.hash()),"deaths":world.players.iter().filter(|p|!p.is_alive()).count()-deaths_before,"invariant_error":Value::Null}));
        }
        let events=if minute==end {world.finish_tuning_trace()} else {world.take_tuning_trace()};
        for event in events {
            match &event {
                TuningEvent::Episode {player,episode,action,observed_from,end,..} if cohort.contains(player)=> {
                    let minutes=u64::from(end.0-observed_from.0);
                    if matches!(action,Action::Wait {..}) {wait_minutes+=minutes;}
                    if matches!(action,Action::Rest {..}|Action::RestToHeal {..}|Action::Treat {..}) {recovery_minutes+=minutes;}
                    if matches!(action,Action::Explore) {explore_ids.insert(*episode);}
                    episodes.push(serde_json::to_value(&event)?);
                },
                TuningEvent::Encounter {player,episode,party_size,xp,..} if cohort.contains(player)=> {
                    if *party_size>=2&&*xp>0 {if let Some(id)=episode {grouped_xp_ids.insert(*id);}xp_grouped+=u64::from(*xp);}
                    encounters.push(serde_json::to_value(&event)?);
                },
                _=>{},
            }
        }
    }
    let productive:Vec<_>=explore_ids.intersection(&grouped_xp_ids).map(|id|id.0).collect();
    let invitations:Vec<_>=world.standing.commitments.iter().skip(commitments_before)
        .filter(|c|cohort.contains(&c.created_by)||cohort.contains(&c.recipient))
        .filter(|c|matches!(c.proposal,Proposal::PartyInvite|Proposal::Escort {..})).collect();
    let final_actors=actors(&world,&cohort);
    println!("{}",serde_json::to_string(&json!({"format":1,"seed":world.seed.to_string(),"day":day,"days":days,
        "checkpoint_hash":checkpoint_hash,"executable_blake3":storage::code_identity()?,"content_fingerprint":a2_sim::world::hex(&world.content_fp),
        "battle_fingerprint":a2_sim::world::hex(&world.battle_fp),"graft":graft,"valid":true,"daily":rows,
        "cohort_rule":"living ungrouped scouts/brokers within six levels of frontier ask holding Discover at checkpoint; fixed before outcomes",
        "cohort_size":cohort.len(),"level_ask":ask,"initial":initial,"final":final_actors,"initial_allowed_gather_methods":exposure,
        "original_frontier_attempts":world.tallies.boss(frontier,a2_sim::instrumentation::Stage::BossAttempt).passed-attempts_before,
        "productive_group_explore_episode_ids":productive,"grouped_fight_xp_all_actions":xp_grouped,"wait_minutes":wait_minutes,"recovery_minutes":recovery_minutes,
        "invitations":invitations,"episodes":episodes,"encounters":encounters}))?);
    Ok(())
}
