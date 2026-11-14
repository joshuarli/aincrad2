//! Explicitly validated, read-only continuations of saved day checkpoints.
use super::*;
use a2_sim::instrumentation::Stage;

fn sample(world:&World)->(usize,usize,u64,u64,u64) {
    (world.players.iter().filter(|p|!p.is_alive()).count(),
     world.players.iter().map(|p|p.explored_locations.len()).sum(),
     world.tallies.count(Stage::BossSignup).passed,
     world.tallies.count(Stage::AscentArrival).passed,
     world.players.iter().map(|p|u64::from(p.body.level)).sum())
}

fn daily_deaths(before:usize,after:usize)->usize {after.saturating_sub(before)}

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
            "deaths":daily_deaths(previous.0,now.0),"total_deaths":now.0,
            "new_explored_locations":now.1.saturating_sub(previous.1),"boss_signups":now.2.saturating_sub(previous.2),"ascent_arrivals":now.3.saturating_sub(previous.3),"level_sum_change":i128::from(now.4)-i128::from(previous.4)}));
        previous=now;if !valid {break;}
    }
    Ok((rows,valid))
}

pub(super) fn run(root:&Path,day:u32,days:u32,tuning:Option<&Path>)->Result<()> {
    let mut world=storage::restore_day_for_timing(root,day)?;
    let expected=day.checked_mul(a2_base::time::MINUTES_PER_DAY).ok_or("checkpoint day exceeds simulation time")?;
    if world.time.0!=expected {return Err("checkpoint is not at the requested day boundary".into());}
    let checkpoint_hash=a2_sim::world::hex(&world.hash());
    let initial_error=world.validate_invariants().err();
    if let Some(dir)=tuning {graft_tuning(&mut world,dir)?;}
    let content_fingerprint=a2_sim::world::hex(&world.content_fp);
    let tuning_error=world.validate_invariants().err();
    let (rows,valid)=if initial_error.is_none()&&tuning_error.is_none() {advance(&mut world,day,days)?} else {(Vec::new(),false)};
    print_json(&serde_json::json!({"command":"diagnose-from","run":root,"checkpoint_day":day,"checkpoint_hash":checkpoint_hash,"seed":world.seed,
        "executable":storage::code_identity()?,"content_fingerprint":content_fingerprint,"battle_fingerprint":a2_sim::world::hex(&world.battle_fp),"tuning":tuning,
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
    fn diagnostic_counts_new_deaths() {
        let mut world=world();let before=sample(&world);
        world.players[0].life=a2_sim::state::Life::Dead {at:SimTime(1),event:EventId(0)};
        assert_eq!(daily_deaths(before.0,sample(&world).0),1);
        assert_eq!(daily_deaths(sample(&world).0,sample(&world).0),0);
    }
}
