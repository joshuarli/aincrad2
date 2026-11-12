use super::*;
use a2_base::ids::BossId;
use a2_sim::instrumentation::Stage;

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

fn advance(world:&mut World,day:u32,days:u32)->Result<(Vec<serde_json::Value>,bool)> {
    let end=day.checked_add(days).and_then(|d|d.checked_mul(a2_base::time::MINUTES_PER_DAY)).ok_or("the diagnostic days exceed simulation time")?;
    if days==0 {return Err("DAYS must be positive".into());}
    let mut rows=Vec::new();let mut previous=sample(world);let mut valid=true;
    for boundary in day+1..=end/a2_base::time::MINUTES_PER_DAY {
        world.run_until(SimTime(boundary*a2_base::time::MINUTES_PER_DAY));
        let now=sample(world);let error=world.validate_invariants().err();
        let complete=world.time.0==boundary*a2_base::time::MINUTES_PER_DAY;
        valid=error.is_none()&&complete;
        rows.push(serde_json::json!({"day":boundary,"minute":world.time.0,"hash":a2_sim::world::hex(&world.hash()),"invariant_error":error,"valid":valid,
            "deaths":now.0.checked_sub(previous.0).ok_or("death count decreased")?,"total_deaths":now.0,
            "new_explored_locations":now.1.saturating_sub(previous.1),"passed_signup_requests":now.2.checked_sub(previous.2).ok_or("signup count decreased")?,"ascent_arrivals":now.3.checked_sub(previous.3).ok_or("arrival count decreased")?,"level_sum_change":i128::from(now.4)-i128::from(previous.4)}));
        previous=now;if !valid {break;}
    }
    Ok((rows,valid))
}

pub(super) fn run(root:&Path,day:u32,days:u32,tuning:Option<&Path>)->Result<()> {
    if days==0 {return Err("DAYS must be positive".into());}
    day.checked_add(days).and_then(|d|d.checked_mul(a2_base::time::MINUTES_PER_DAY)).ok_or("the diagnostic days exceed simulation time")?;
    let mut world=storage::restore_day_for_timing(root,day)?;
    let expected=day.checked_mul(a2_base::time::MINUTES_PER_DAY).ok_or("checkpoint day exceeds simulation time")?;
    if world.time.0!=expected {return Err("checkpoint is not at the requested day boundary".into());}
    let checkpoint_hash=a2_sim::world::hex(&world.hash());
    let initial_error=world.validate_invariants().err();
    let boss=if initial_error.is_none() {world.content.runtime.boss_order().iter().copied().find(|boss|world.bosses[boss.index()].fallen.is_none()
        &&world.content.floors.iter().any(|floor|floor.boss==Some(*boss)))} else {None};
    let cohort:Vec<_>=boss.map(|boss|world.players.iter().filter(|player|player.is_alive()
        &&u16::from(player.body.level)>=world.content.bosses[boss.index()].raid_min_level.saturating_sub(6)
        &&player.mind.career.is_some_and(|career|["scout","broker"].contains(&world.content.careers[career.index()].name.as_str())))
        .map(|player|player.id).collect()).unwrap_or_default();
    let initial_frontier=if initial_error.is_none() {boss.map(|boss|frontier_exposure(&world,boss,&cohort))} else {None};
    if let Some(dir)=tuning {graft_tuning(&mut world,dir)?;}
    let content_fingerprint=a2_sim::world::hex(&world.content_fp);
    let tuning_error=world.validate_invariants().err();
    let (rows,valid)=if initial_error.is_none()&&tuning_error.is_none() {advance(&mut world,day,days)?} else {(Vec::new(),false)};
    print_json(&serde_json::json!({"format":1,"command":"diagnose-from","run":root,"checkpoint_day":day,"checkpoint_hash":checkpoint_hash,"seed":world.seed.to_string(),
        "executable_blake3":storage::code_identity()?,"content_fingerprint":content_fingerprint,"battle_fingerprint":a2_sim::world::hex(&world.battle_fp),"tuning":tuning,
        "cohort_rule":"living scouts and brokers within six levels of the checkpoint frontier ask; fixed before continuation, including later deaths",
        "initial_frontier":initial_frontier,"final_frontier":if valid {boss.map(|boss|frontier_exposure(&world,boss,&cohort))} else {None},
        "initial_invariant_error":initial_error,"post_tuning_invariant_error":tuning_error,"days":rows,"valid":valid}))?;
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
        let (rows,valid)=advance(&mut observed,0,2).unwrap();
        assert!(valid);assert_eq!(rows.len(),2);assert_eq!(rows[1]["hash"],a2_sim::world::hex(&direct.hash()));
        let mut invalid=world();invalid.money_initial=invalid.money_initial.saturating_add(1);
        let (rows,valid)=advance(&mut invalid,0,1).unwrap();assert!(!valid);assert_eq!(rows[0]["valid"],false);assert!(!rows[0]["invariant_error"].is_null());
    }
    #[test]
    fn diagnostic_reports_existing_deaths_without_counting_them_again() {
        let mut world=world();let before=sample(&world);
        world.players[0].life=a2_sim::state::Life::Dead {at:SimTime(1),event:EventId(0)};
        assert_eq!(sample(&world).0-before.0,1);
        let (rows,_)=advance(&mut world,0,1).unwrap();
        assert_eq!(rows[0]["deaths"],0);assert!(rows[0]["total_deaths"].as_u64().unwrap()>=1);
    }
    #[test]
    fn diagnostic_rejects_invalid_windows_before_loading() {
        for (day,days) in [(0,0),(u32::MAX,1),(0,u32::MAX)] {
            let error=run(Path::new("missing-run"),day,days,None).unwrap_err().to_string();
            assert!(error.contains("DAYS")||error.contains("exceed simulation time"),"{error}");
        }
    }
    #[test]
    fn diagnostic_command_preserves_positional_and_tuning_inputs() {
        let Parsed::Command(Cmd::DiagnoseFrom {run,day,days,tuning})=parse(["diagnose-from","saved","140","2","--tuning","candidate"].map(OsString::from)).unwrap() else {panic!("wrong command");};
        assert_eq!((run,day,days,tuning),(PathBuf::from("saved"),140,2,Some(PathBuf::from("candidate"))));
    }
}
