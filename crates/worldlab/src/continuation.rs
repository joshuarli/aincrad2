use super::*;
use a2_base::ids::BossId;
use a2_content::runtime::{FactName, GoalName};
use a2_sim::instrumentation::Stage;

const DAY: u32 = a2_base::time::MINUTES_PER_DAY;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Checkpoint {
    Day(u32),
    Floor(u8),
    Latest,
}

/// A history of at most this many events is unpacked once for `--measure`, which goes over it some twenty times. One world is held
/// here and not a batch of them, so this is above the batch's own limit.
const OPENED_TO_MEASURE:usize=1<<20;

/// What a report adds beyond its daily rows.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Extra {pub raid_trace:bool,pub measure:bool}

fn raid_sample(world:&World,boss:BossId,cohort:&[PlayerId])->serde_json::Value {
    let content=&world.content;
    let goal=content.runtime.goal(GoalName::ClearBoss);
    let meeting=content.runtime.fact(FactName::RaidMeeting);
    let location=content.runtime.fact(FactName::RaidMeetingLocation);
    let ask=content.bosses[boss.index()].raid_min_level;
    let mut qualified=0;
    let mut actors=Vec::new();
    for &id in cohort {
        let player=&world.players[id.index()];
        if !player.is_alive()||u16::from(player.body.level)<ask {continue;}
        qualified+=1;
        let view=world.observe(id);
        let meetings:Vec<_>=view.beliefs.iter().filter(|belief|Some(belief.fact.kind)==meeting&&belief.fact.a==u32::from(boss.0)).map(|belief|{
            let place=view.beliefs.iter().find(|place|Some(place.fact.kind)==location&&place.fact.a==belief.fact.a&&place.fact.b==belief.fact.b);
            serde_json::json!({"start":belief,"location":place})
        }).collect();
        if meetings.is_empty()&&!view.mind.goals.iter().any(|held|Some(held.kind)==goal) {continue;}
        let probe=a2_sim::agent::raid_review_probe(&view,content,boss);
        let matching_open_call=probe.reachable.as_ref().and_then(|call|{
            let organizer=world.players.get(call.organizer.index())?;
            organizer.standing.commitments.iter().filter_map(|id|world.standing.commitments.get(id.index())).find(|open|{
                open.phase==a2_sim::state::CPhase::Open&&matches!(open.proposal,a2_protocol::Proposal::RaidSignup {boss:held} if held==boss)
                &&open.created_by==call.organizer&&open.location==Some(call.location)
                &&open.window.start.0==world.time.0+call.minutes_to_start
            })
        }).map(|call|call.id);
        let settled_here = |p:&a2_sim::state::Player,at|p.is_alive()&&p.body.location==at
            &&!p.activity.as_ref().is_some_and(|activity|matches!(activity.action,a2_protocol::Action::Travel {..}));
        let both_at_muster=matching_open_call.is_some()&&probe.reachable.as_ref().is_some_and(|call|
            settled_here(player,call.location)&&settled_here(&world.players[call.organizer.index()],call.location));
        actors.push(serde_json::json!({"player":id,"location":view.me.location,"level":view.me.level,"career":view.mind.career,
            "believed_boss":a2_sim::agent::believed_standing_boss(&view,content),"held_meetings":meetings,
            "matching_open_call":matching_open_call,"both_settled_at_muster":both_at_muster,
            "activity":player.activity.as_ref().map(|activity|serde_json::json!({"action":activity.action,"ends":activity.ends})),
            "recovery":{"hp":view.me.hp,"hp_max":view.me.hp_max,"fatigue":view.me.fatigue,"injuries":view.me.injuries,
                "stress":view.me.stress,"nerve":view.me.nerve.level,"conditions":view.me.conditions},
            "probe":probe}));
    }
    serde_json::json!({"minute":world.time.0,"qualified":qualified,"actors":actors})
}

fn frontier_exposure(world:&World,boss:BossId,cohort:&[PlayerId])->serde_json::Value {
    let goal=world.content.runtime.goal(a2_content::runtime::GoalName::ClearBoss);
    let actors:Vec<_>=cohort.iter().map(|id| {
        let player=&world.players[id.index()];
        let believed=if player.is_alive() {a2_sim::agent::believed_standing_boss(&world.observe(*id),&world.content).map(|(held,_)|held.0)} else {None};
        serde_json::json!({"player":id.0,"alive":player.is_alive(),"level":player.body.level,"location":player.body.location.0,
            "floor":world.content.runtime.floor_of(player.body.location),"believed_standing_boss":believed,
            "clear_boss_goal":player.mind.goals.iter().any(|held|Some(held.kind)==goal)})
    }).collect();
    serde_json::json!({"boss":boss.0,"floor":world.content.runtime.floor_of(world.content.bosses[boss.index()].location),
        "level_ask":world.content.bosses[boss.index()].raid_min_level,"actors":actors,
        "passed_signup_requests":world.tallies.boss(boss,Stage::BossSignup).passed,
        "musters":world.tallies.boss(boss,Stage::BossMuster).passed,"attempts":world.tallies.boss(boss,Stage::BossAttempt).passed})
}

fn sample(world:&World)->(usize,usize,u64,u64,u64) {
    (world.players.iter().filter(|p|!p.is_alive()).count(),
     world.players.iter().map(|p|p.explored_locations.len()).sum(),
     world.tallies.count(Stage::BossSignup).passed,
     world.tallies.count(Stage::AscentArrival).passed,
     world.players.iter().map(|p|u64::from(p.body.level)).sum())
}

fn window_end(start:u32,days:u32)->Result<u32> {
    if days==0 {return Err("DAYS must be positive".into());}
    days.checked_mul(DAY).and_then(|duration|start.checked_add(duration)).ok_or_else(||"the diagnostic days exceed simulation time".into())
}

fn advance(world:&mut World,days:u32,mut observe:Option<&mut dyn FnMut(&World)>)->Result<(Vec<serde_json::Value>,bool)> {
    let start=world.time.0;
    let end=window_end(start,days)?;
    let mut rows=Vec::new();let mut previous=sample(world);let mut census=a2_worldlab::ready::Census::of(world);let mut valid=true;
    for limit in (start+DAY..=end).step_by(DAY as usize) {
        if let Some(observe)=observe.as_mut() {
            for minute in (world.time.0+a2_base::time::MINUTES_PER_HOUR..limit).step_by(a2_base::time::MINUTES_PER_HOUR as usize) {
                world.run_until(SimTime(minute));
                if world.time.0!=minute {break;}
                observe(world);
            }
        }
        world.run_until(SimTime(limit));
        let now=sample(world);let counted=a2_worldlab::ready::Census::of(world);let error=world.validate_invariants().err();
        let complete=world.time.0==limit;
        valid=error.is_none()&&complete;
        rows.push(serde_json::json!({"day":limit/DAY,"minute":world.time.0,"hash":a2_sim::world::hex(&world.hash()),"invariant_error":error,"valid":valid,"ready":census.flow(&counted),
            "deaths":now.0.checked_sub(previous.0).ok_or("death count decreased")?,"total_deaths":now.0,
            "new_explored_locations":now.1.saturating_sub(previous.1),"passed_signup_requests":now.2.checked_sub(previous.2).ok_or("signup count decreased")?,"ascent_arrivals":now.3.checked_sub(previous.3).ok_or("arrival count decreased")?,"level_sum_change":i128::from(now.4)-i128::from(previous.4)}));
        previous=now;census=counted;if !valid {break;}
        if let Some(observe)=observe.as_mut() {observe(world);}
    }
    Ok((rows,valid))
}

pub(super) fn run(root:&Path,checkpoint:Checkpoint,days:u32,fork:&fork::Fork,extra:Extra,draw_count:Option<boss_draws::DrawCount>)->Result<()> {
    let Extra {raid_trace,measure}=extra;
    window_end(0,days)?;
    if raid_trace&&days>2 {return Err("--raid-trace supports at most two days".into());}
    let mut world=match checkpoint {
        Checkpoint::Day(day)=>{
            let expected=day.checked_mul(DAY).ok_or("the diagnostic days exceed simulation time")?;
            window_end(expected,days)?;
            let world=storage::restore_day_to_run(root,day)?;
            if world.time.0!=expected {return Err("checkpoint is not at the requested day boundary".into());}
            world
        }
        Checkpoint::Floor(floor)=>storage::restore_floor_to_run(root,floor)?,
        Checkpoint::Latest=>{
            let day=storage::latest_restorable_day(root)?;
            let expected=day.checked_mul(DAY).ok_or("the diagnostic days exceed simulation time")?;
            window_end(expected,days)?;
            let world=storage::restore_day_to_run(root,day)?;
            if world.time.0!=expected {return Err("checkpoint is not at the expected day boundary".into());}
            world
        }
    };
    let checkpoint_minute=world.time.0;
    let end=window_end(checkpoint_minute,days)?;
    let checkpoint_hash=a2_sim::world::hex(&world.hash());
    if let Checkpoint::Floor(floor)=checkpoint {
        let meta=storage::retained_meta(root)?;
        if world.seed!=meta.seed || a2_sim::world::hex(&world.content_fp)!=meta.content_fingerprint ||
            a2_sim::world::hex(&world.battle_fp)!=meta.battle_fingerprint ||
            !storage::read_inputs(&root.join("inputs.log"))?.is_empty() ||
            !meta.floors.iter().any(|entry|entry.floor==floor&&entry.minute==checkpoint_minute&&entry.hash==checkpoint_hash) {
            return Err("floor diagnostic requires a matching input-free retained floor checkpoint".into());
        }
    }
    let initial_error=world.validate_invariants().err();
    let boss=if initial_error.is_none() {world.content.runtime.boss_order().iter().copied().find(|boss|world.bosses[boss.index()].fallen.is_none()
        &&world.content.floors.iter().any(|floor|floor.boss==Some(*boss)))} else {None};
    let cohort:Vec<_>=boss.map(|boss|world.players.iter().filter(|player|player.is_alive()
        &&u16::from(player.body.level)>=world.content.bosses[boss.index()].raid_min_level.saturating_sub(6)
        &&player.mind.career.is_some_and(|career|["scout","broker"].contains(&world.content.careers[career.index()].name.as_str())))
        .map(|player|player.id).collect()).unwrap_or_default();
    let initial_frontier=if initial_error.is_none() {boss.map(|boss|frontier_exposure(&world,boss,&cohort))} else {None};
    let settling=fork.apply(&mut world)?;
    let content_fingerprint=a2_sim::world::hex(&world.content_fp);
    let tuning_error=world.validate_invariants().err();
    let boss_draws=draw_count.map(|draws|boss_draws::BossDraws::start(&world,draws));
    let mut raid_samples=Vec::new();let census=a2_worldlab::ready::Census::of(&world);
    let (rows,valid)=if initial_error.is_none()&&tuning_error.is_none() {
        if let Some(boss)=boss.filter(|_|raid_trace) {
            let ask=world.content.bosses[boss.index()].raid_min_level;
            let raid_cohort:Vec<_>=world.players.iter().filter(|p|p.is_alive()&&u16::from(p.body.level)>=ask.saturating_sub(2)).map(|p|p.id).collect();
            let mut observe=|world:&World|raid_samples.push(raid_sample(world,boss,&raid_cohort));
            observe(&world);
            advance(&mut world,days,Some(&mut observe))?
        } else {advance(&mut world,days,None)?}
    } else {(Vec::new(),false)};
    let clears:Vec<_>=world.content.floors.iter().filter_map(|floor|{
        let (at,_)=world.bosses[floor.boss?.index()].fallen?;
        Some((floor.number,at.0))
    }).collect();
    let mut report=serde_json::json!({"format":1,"command":"diagnose-from","run":root,"checkpoint_day":checkpoint_minute/DAY,
        "checkpoint_floor":match checkpoint {Checkpoint::Floor(floor)=>Some(floor),Checkpoint::Day(_)|Checkpoint::Latest=>None},
        "checkpoint_minute":checkpoint_minute,"requested_end_minute":end,"checkpoint_hash":checkpoint_hash,"seed":world.seed.to_string(),
        "executable_blake3":storage::code_identity()?,"content_fingerprint":content_fingerprint,"battle_fingerprint":a2_sim::world::hex(&world.battle_fp),"tuning":fork.tuning,"profile":settling.profile.name(),"settle_full_every":settling.full_every,
        "checkpoint_profile":settling.saved.name(),"checkpoint_settle_full_every":settling.saved_full_every,
        "cohort_rule":"living scouts and brokers within six levels of the checkpoint frontier ask; fixed before continuation, including later deaths",
        "initial_frontier":initial_frontier,"final_frontier":if valid {boss.map(|boss|frontier_exposure(&world,boss,&cohort))} else {None},
        "initial_invariant_error":initial_error,"post_tuning_invariant_error":tuning_error,"days":rows,
        "ready":census.flow(&a2_worldlab::ready::Census::of(&world)),"floor_clears":clears,"valid":valid});
    if raid_trace {
        report["raid_trace"]=serde_json::json!({"boss":boss,"interval_minutes":a2_base::time::MINUTES_PER_HOUR,
            "cohort_rule":"living players within two levels of the checkpoint ask; trace currently qualified actors who have the goal or hold meeting beliefs",
            "limitations":"Sampled subjective evaluation, not live decision dispatch. Bindable methods and first gate vetoes are evaluated on held goals; protection or ranking may prevent live evaluation. The exact open call and settled-presence flags use resolver state only for the audit. Visibility and friendship describe the applicant's conversation channel, not organizer acceptance.",
            "careers":world.content.careers.iter().map(|c|(&c.id,&c.name)).collect::<Vec<_>>(),
            "methods":world.content.methods.iter().map(|m|(&m.id,&m.name)).collect::<Vec<_>>(),
            "considerations":world.content.considerations.iter().map(|c|(&c.id,&c.name)).collect::<Vec<_>>(),"samples":raid_samples});
    }
    if measure&&valid {
        if world.chronicle.len()<=OPENED_TO_MEASURE {world.chronicle.unseal();}
        report["metrics"]=serde_json::to_value(metrics::measure(&world,&world.content).values)?;
    }
    if let Some(draws)=boss_draws.filter(|_|valid) {report["boss_draws"]=draws.score(&world)?;}
    print_json(&report)?;
    if !valid {return Err("diagnostic continuation invalid".into());}Ok(())
}

#[cfg(all(test,feature="authoring"))]
mod tests {
    use super::*;
    fn world()->World {World::new_shared(Arc::new(test_support::content().clone()),Arc::clone(&super::super::tests::battle_rules().pack),1)}
    #[test]
    fn diagnostic_continuation_matches_unchanged_replay_and_reports_failure() {
        let mut direct=world();let mut observed=direct.clone();
        direct.run_until(SimTime(2*a2_base::time::MINUTES_PER_DAY));
        let (rows,valid)=advance(&mut observed,2,None).unwrap();
        assert!(valid);assert_eq!(rows.len(),2);assert_eq!(rows[1]["hash"],a2_sim::world::hex(&direct.hash()));
        let mut sampled=world();let mut minutes=Vec::new();
        let (sampled_rows,valid)=advance(&mut sampled,2,Some(&mut |world|minutes.push(world.time.0))).unwrap();
        assert!(valid);assert_eq!(minutes,(1..=48).map(|hour|hour*60).collect::<Vec<_>>());
        assert_eq!(sampled_rows,rows);
        let mut invalid=world();invalid.money_initial=invalid.money_initial.saturating_add(1);
        let (rows,valid)=advance(&mut invalid,1,None).unwrap();assert!(!valid);assert_eq!(rows[0]["valid"],false);assert!(!rows[0]["invariant_error"].is_null());
    }
    #[test]
    fn diagnostic_reports_existing_deaths_without_counting_them_again() {
        let mut world=world();let before=sample(&world);
        world.players[0].life=a2_sim::state::Life::Dead {at:SimTime(1),event:EventId(0)};
        assert_eq!(sample(&world).0-before.0,1);
        let (rows,_)=advance(&mut world,1,None).unwrap();
        let (that_day,ever)=(rows[0]["deaths"].as_u64().unwrap(),rows[0]["total_deaths"].as_u64().unwrap());
        assert_eq!(that_day,ever-1,"whoever was dead before the day began is not one of its dead");
    }
    #[test]
    fn diagnostic_rejects_invalid_windows_before_loading() {
        for (day,days) in [(0,0),(u32::MAX,1),(0,u32::MAX)] {
            let error=run(Path::new("missing-run"),Checkpoint::Day(day),days,&fork::Fork::default(),Extra::default(),None).unwrap_err().to_string();
            assert!(error.contains("DAYS")||error.contains("exceed simulation time"),"{error}");
        }
    }
    #[test]
    fn diagnostic_command_preserves_positional_and_tuning_inputs() {
        let Parsed::Command(Cmd::DiagnoseFrom {run,checkpoint,days,fork,raid_trace,measure:true,..})=parse(["diagnose-from","saved","140","2","--tuning","candidate","--raid-trace","--measure"].map(OsString::from)).unwrap() else {panic!("wrong command");};
        assert_eq!((run,checkpoint,days,fork.tuning,raid_trace),(PathBuf::from("saved"),Checkpoint::Day(140),2,Some(PathBuf::from("candidate")),true));
    }
    #[test]
    fn diagnostic_boss_draws_report_zero_and_reject_missing_fights() {
        let mut world=world();
        let draws="64".parse().unwrap();
        let hash=world.hash();
        let report=boss_draws::BossDraws::start(&world,draws).score(&world).unwrap();
        assert_eq!(report["attempts"],serde_json::json!([]));
        assert_eq!(report["expected_clears"],0.0);
        assert_eq!(report["actual_world_deaths"],0);
        assert_eq!(world.hash(),hash);
        let scorer=boss_draws::BossDraws::start(&world,draws);
        world.tallies.note(Stage::BossAttempt,Some(world.content.bosses[0].id),Ok(()));
        assert!(scorer.score(&world).unwrap_err().to_string().contains("native counters do not match"));
        let Parsed::Command(Cmd::DiagnoseFrom {boss_draws,..})=parse(["diagnose-from","saved","140","2","--boss-draws","64"].map(OsString::from)).unwrap() else {panic!("wrong command");};
        assert_eq!(boss_draws,Some(draws));
    }
    #[test]
    fn diagnostic_floor_window_preserves_the_checkpoint_minute_offset() {
        let Parsed::Command(Cmd::DiagnoseFrom {checkpoint,days,..})=parse(["diagnose-from","saved","floor:21","2"].map(OsString::from)).unwrap() else {panic!("wrong command");};
        assert_eq!(checkpoint,Checkpoint::Floor(21));
        let mut observed=world();
        observed.run_until(SimTime(25));
        let mut direct=observed.clone();
        direct.run_until(SimTime(25+2*DAY));
        let (rows,valid)=advance(&mut observed,days,None).unwrap();
        assert!(valid);
        assert_eq!(rows[0]["minute"],25+DAY);
        assert_eq!(rows[1]["minute"],25+2*DAY);
        assert_eq!(rows[1]["hash"],a2_sim::world::hex(&direct.hash()));
    }
}
