//! A saved frontier read as counts, recorded attendance and evaluated gates.
use a2_base::fixed::mul_div_wide;
use std::fmt::Write;
use std::path::Path;
use a2_analysis::{history,stuck};
use a2_base::SimTime;
use a2_protocol::Action;
use a2_sim::{World,instrumentation::GateCounts,state::{Player,BreakReason,CPhase,OStatus}};
use a2_worldlab::{Result,storage};

fn clock(time:SimTime)->String {format!("day {} {:02}:{:02} (minute {})",time.day(),time.minute_of_day()/60,time.minute_of_day()%60,time.0)}
fn status(status:&OStatus)->&'static str {match status {OStatus::Pending=>"pending",OStatus::Met=>"met",OStatus::Withdrawn=>"withdrawn",OStatus::Void=>"void",OStatus::Broken(why)=>match why {BreakReason::NoShow=>"broken: no-show",BreakReason::GoodsUnavailable=>"broken: goods unavailable",BreakReason::InsufficientCol=>"broken: insufficient col",BreakReason::LeftEarly=>"broken: left early"}}}
fn phase(phase:&CPhase)->&'static str {match phase {CPhase::Proposed=>"proposed",CPhase::Refused=>"refused",CPhase::Expired=>"expired",CPhase::Open=>"open",CPhase::Closed=>"closed"}}
// Retained gate evaluations are lifetime counters; scaling their share can
// exceed i64 before division while the bounded share still fits.
fn gate(out:&mut String,name:&str,counts:&GateCounts) {
    if counts.attempts==0 {writeln!(out,"  {name}: not evaluated").expect("string write");return;}
    let share=mul_div_wide(i64::try_from(counts.passed).expect("passes fit"),1000,i64::try_from(counts.attempts).expect("evaluations fit"));
    write!(out,"  {name}: {} evaluated, {} passed ({share}/1000)",counts.attempts,counts.passed).expect("string write");
    for (reason,count) in &counts.reasons {write!(out,"; {} {count}",reason.name()).expect("string write");}
    out.push('\n');
}

const CENSUS_BAND:u16=6;
const CENSUS_LINES:usize=60;
const CENSUS_SAMPLE:usize=30;

fn action_name(action:&Action)->String {
    let text=format!("{action:?}");
    text.split(|c:char|!c.is_alphanumeric()).next().unwrap_or_default().to_lowercase()
}

fn census(out:&mut String,world:&World,ask:u16) {
    let content=&world.content;let floor_min=ask.saturating_sub(CENSUS_BAND);
    let mut rows:Vec<(u8,&str,u8,&Player)>=world.players.iter().filter(|player|player.is_alive()&&u16::from(player.body.level)>=floor_min)
        .map(|player|(player.body.level,history::player_name(world,content,player.id),content.runtime.floor_of(player.body.location),player)).collect();
    rows.sort_by(|a,b|b.0.cmp(&a.0).then_with(||a.1.cmp(b.1)).then_with(||a.3.id.cmp(&b.3.id)));
    writeln!(out,"Living people by level (level {floor_min} or above, the ask less {CENSUS_BAND}): {}.",rows.len()).expect("string write");
    let career_name=|player:&Player|player.mind.career.map_or("no career",|career|content.careers[career.index()].name.as_str());
    let mut careers:std::collections::BTreeMap<&str,usize>=std::collections::BTreeMap::new();
    for (_,_,_,player) in &rows {*careers.entry(career_name(player)).or_default()+=1;}
    let tally:Vec<String>=careers.iter().map(|(career,count)|format!("{count} {career}")).collect();
    writeln!(out,"  By career: {}.",tally.join(", ")).expect("string write");
    let mut everyone:std::collections::BTreeMap<&str,Vec<u8>>=std::collections::BTreeMap::new();
    for player in world.players.iter().filter(|player|player.is_alive()) {everyone.entry(career_name(player)).or_default().push(player.body.level);}
    let population:Vec<String>=everyone.iter_mut().map(|(career,levels)|{levels.sort_unstable();format!("{} {career} (median level {})",levels.len(),levels[levels.len()/2])}).collect();
    writeln!(out,"  All the living by career: {}.",population.join(", ")).expect("string write");
    let mut doing:std::collections::BTreeMap<(&str,String),usize>=std::collections::BTreeMap::new();
    for player in world.players.iter().filter(|player|player.is_alive()) {*doing.entry((career_name(player),player.activity.as_ref().map_or_else(||"idle".to_owned(),|episode|action_name(&episode.action)))).or_default()+=1;}
    let mut by_career:std::collections::BTreeMap<&str,Vec<(String,usize)>>=std::collections::BTreeMap::new();
    for ((career,action),count) in doing {by_career.entry(career).or_default().push((action,count));}
    let mut waiting:std::collections::BTreeMap<&str,usize>=std::collections::BTreeMap::new();
    for player in world.players.iter().filter(|player|player.is_alive()&&player.activity.as_ref().is_some_and(|episode|action_name(&episode.action)=="wait")) {
        *waiting.entry(player.mind.status().intention.as_ref().map_or("no plan",|plan|content.methods[plan.method.index()].name.as_str())).or_default()+=1;
    }
    let mut waiting:Vec<(&str,usize)>=waiting.into_iter().collect();waiting.sort_by(|a,b|b.1.cmp(&a.1).then_with(||a.0.cmp(b.0)));
    writeln!(out,"  Waiting, by the plan they hold: {}.",waiting.iter().take(10).map(|(plan,count)|format!("{count} {plan}")).collect::<Vec<_>>().join(", ")).expect("string write");
    let mut stranded:std::collections::BTreeMap<u8,(usize,u32)>=std::collections::BTreeMap::new();
    for player in world.players.iter().filter(|player|player.is_alive()&&player.mind.status().intention.is_none()) {
        let entry=stranded.entry(content.runtime.floor_of(player.body.location)).or_default();entry.0+=1;entry.1+=u32::from(player.body.level);
    }
    let mut barriers:std::collections::BTreeMap<String,usize>=std::collections::BTreeMap::new();
    for player in world.players.iter().filter(|player|player.is_alive()&&player.mind.status().intention.is_none()) {*barriers.entry(format!("{:?}",a2_sim::agent::training_barrier(&world.observe(player.id),content))).or_default()+=1;}
    for player in world.players.iter().filter(|player|player.is_alive()&&player.mind.status().intention.is_none()).filter_map(|player|a2_sim::agent::unreachable_training_zone(&world.observe(player.id),content).map(|zone|(player,zone))).take(8).map(|(player,zone)|(player,zone)).collect::<Vec<_>>() {
        writeln!(out,"  No route to ground to train on: {} [{}], level {}, at {} on floor {}, to {} on floor {}.",history::player_name(world,content,player.0.id),player.0.id.0,player.0.body.level,content.locations[player.0.body.location.index()].name,content.runtime.floor_of(player.0.body.location),content.locations[player.1.index()].name,content.runtime.floor_of(player.1)).expect("string write");
    }
    let mut held:std::collections::BTreeMap<(&str,usize),usize>=std::collections::BTreeMap::new();
    for player in world.players.iter().filter(|player|player.is_alive()) {*held.entry((career_name(player),player.mind.goals.len())).or_default()+=1;}
    let mut goal_tally:std::collections::BTreeMap<&str,Vec<String>>=std::collections::BTreeMap::new();
    for ((career,goals),count) in held {goal_tally.entry(career).or_default().push(format!("{count} with {goals}"));}
    for (career,tally) in goal_tally {writeln!(out,"  Goals held, {career}: {}.",tally.join(", ")).expect("string write");}
    let open_ground:Vec<&Player>=world.players.iter().filter(|player|player.is_alive()&&player.mind.status().intention.is_none()&&a2_sim::agent::training_barrier(&world.observe(player.id),content)==a2_sim::agent::TrainingBarrier::Open).collect();
    let mut open_goals:std::collections::BTreeMap<usize,usize>=std::collections::BTreeMap::new();
    for player in &open_ground {*open_goals.entry(player.mind.goals.len()).or_default()+=1;}
    writeln!(out,"  With no plan though ground to train on is open to them ({}; goals held: {}):",open_ground.len(),open_goals.iter().map(|(goals,count)|format!("{count} with {goals}")).collect::<Vec<_>>().join(", ")).expect("string write");
    for player in world.players.iter().filter(|player|player.is_alive()&&player.mind.status().intention.is_none()&&a2_sim::agent::training_barrier(&world.observe(player.id),content)==a2_sim::agent::TrainingBarrier::Open).step_by(40).take(10) {
        census_line(out,world,player.body.level,history::player_name(world,content,player.id),content.runtime.floor_of(player.body.location),player);
    }
    writeln!(out,"  With no plan, the furthest their search for ground to train on got: {}.",barriers.iter().map(|(barrier,count)|format!("{count} {barrier}")).collect::<Vec<_>>().join(", ")).expect("string write");
    writeln!(out,"  With no plan, by floor (people, mean level): {}.",stranded.iter().map(|(floor,(count,levels))|format!("floor {floor} {count} at {}",levels/u32::try_from(*count).expect("a count fits"))).collect::<Vec<_>>().join(", ")).expect("string write");
    for (career,mut actions) in by_career {actions.sort_by(|a,b|b.1.cmp(&a.1).then_with(||a.0.cmp(&b.0)));writeln!(out,"  Doing now, {career}: {}.",actions.iter().take(6).map(|(action,count)|format!("{count} {action}")).collect::<Vec<_>>().join(", ")).expect("string write");}
    for (level,name,floor,player) in rows.iter().take(CENSUS_LINES) {census_line(out,world,*level,name,*floor,player);}
    if rows.len()>CENSUS_LINES {writeln!(out,"  and {} more.",rows.len()-CENSUS_LINES).expect("string write");}
    let living:Vec<&Player>=world.players.iter().filter(|player|player.is_alive()).collect();
    let stride=(living.len()/CENSUS_SAMPLE).max(1);
    writeln!(out,"A sample of the living, every {stride}th by id:").expect("string write");
    for player in living.iter().step_by(stride).take(CENSUS_SAMPLE) {census_line(out,world,player.body.level,history::player_name(world,content,player.id),content.runtime.floor_of(player.body.location),player);}
}

fn census_line(out:&mut String,world:&World,level:u8,name:&str,floor:u8,player:&Player) {
    let content=&world.content;
    let career_name=player.mind.career.map_or("no career",|career|content.careers[career.index()].name.as_str());
    let doing=player.activity.as_ref().map_or_else(||"idle".to_owned(),|episode|action_name(&episode.action));
    let company=match (player.raid,player.party) {(Some(raid),_)=>format!(", raid {}",raid.0),(None,Some(party))=>format!(", party {}",party.0),(None,None)=>String::new()};
    let goals:Vec<&str>=player.mind.goals.iter().map(|goal|content.goals[goal.kind.index()].name.as_str()).collect();
    let status=player.mind.status();let method=status.intention.as_ref().map_or("no plan",|plan|content.methods[plan.method.index()].name.as_str());
    let believes=a2_sim::agent::believed_standing_boss(&world.observe(player.id),content).map_or_else(||"holds every boss fallen".to_owned(),|(boss,asked)|format!("holds floor {} boss to ask {asked}",content.runtime.floor_of(content.bosses[boss.index()].location)));
    writeln!(out,"  {name} [{}]: level {level}, floor {floor}, at {}, {doing}{company}; {career_name}, goals {}, plan {method}; {believes}",player.id.0,content.locations[player.body.location.index()].name,goals.join("/")).expect("string write");
}

fn render(world:&World)->String {
    let diagnosis=stuck::inspect(world);let content=&world.content;
    let mut out=format!("Saved state at {}\n",clock(diagnosis.time));
    let Some(frontier)=diagnosis.frontier else {out.push_str("All frontier bosses have fallen.\n");return out;};
    let boss=&content.bosses[frontier.boss.index()];
    writeln!(out,"Frontier: floor {}, {}{} at {}",frontier.floor,boss.name,if boss.field {" (field boss)"} else {""},content.locations[boss.location.index()].name).expect("string write");
    writeln!(out,"Requested preparation: {} people of level {} or above (raid-min-size={}, raid-min-level={}).",frontier.size,frontier.level,frontier.size,frontier.level).expect("string write");
    if let Some(check)=frontier.first_shortfall() {
        let step=frontier.steps.iter().find(|step|step.check==check).expect("the first shortfall is a step");
        writeln!(out,"First shortfall: {} — {} available, {} needed.",check.name(),step.count,step.needed).expect("string write");
    }
    out.push_str("Current preparation and retained milestones:\n");
    for step in &frontier.steps {writeln!(out,"  {}: {} / {} {}",step.check.name(),step.count,step.needed,if step.short() {"short"} else {"met"}).expect("string write");}
    writeln!(out,"  Among the people at the requested level on this floor: {} have no activity, pending obligation or raid; {} know a usable route to the boss place; {} have injuries or less than full HP.",frontier.free_ready,frontier.route_ready,frontier.hurt_ready).expect("string write");
    if !frontier.ready_elsewhere.is_empty() {
        let floors:Vec<String>=frontier.ready_elsewhere.iter().map(|(floor,count)|format!("{count} on floor {floor}")).collect();
        writeln!(out,"  People at the requested level elsewhere: {}.",floors.join(", ")).expect("string write");
    }
    census(&mut out,world,frontier.level);
    out.push_str("Level and present-state readiness are planning guidance, not enforced signup or muster refusals. Goal holders may believe a different boss is the frontier.\n");
    if let Some(call)=&frontier.last_call {
        let name=|player|history::player_name(world,content,player);
        writeln!(out,"Last call #{}: {} called at {}; {}. Gather at {} from {} until {}.",call.id.0,name(call.caller),clock(call.created),phase(&call.phase),content.locations[call.place.index()].name,clock(call.start),clock(call.end)).expect("string write");
        if world.time<call.start {out.push_str("  The meeting is not due yet; attendance is still unresolved.\n");}
        for signer in &call.signers {
            writeln!(out,"  {} [{}]{}: {}; now {}, level {}, at {}{}{}{}",name(signer.player),signer.player.0,if signer.player==call.caller {" (caller)"} else {""},status(&signer.status),if signer.alive {"alive"} else {"dead"},signer.level,content.locations[signer.location.index()].name,if signer.on_floor {""} else {", on another floor"},if signer.busy {", occupied by an activity"} else {""},if signer.raiding {", in a raid"} else {""}).expect("string write");
        }
        if let Some(leader)=call.current_leader {
            writeln!(out,"  Recorded muster: {} people{}. Company's retained leader: {}.",call.mustered.len(),if !call.mustered.contains(&call.caller) {", the caller absent"} else {""},name(leader)).expect("string write");
        } else {out.push_str("  No muster is recorded for this call.\n");}
    } else {out.push_str("No raid call against this boss is retained.\n");}
    out.push_str("Evaluated gates for this boss, accumulated up to the saved minute:\n");
    for (stage,counts) in &frontier.gates {gate(&mut out,stage.name(),counts);}
    out.push_str("Campaign-wide boss gates, including evaluations without a boss identity:\n");
    for (stage,_) in &frontier.gates {gate(&mut out,stage.name(),&world.tallies.count(*stage));}
    out.push_str("Each denominator counts evaluations of that gate. Present-state checks describe now; recorded outcomes describe what happened. Refusal tallies cannot identify which candidate received each reason, and a no-show outcome alone does not distinguish absence, an activity or another raid.\n");
    out
}

pub(super) fn show(root:&Path,day:Option<u32>)->Result<()> {
    let saved=storage::load(root)?;
    let at=day.map(|day|storage::saved_day(&saved,day)).transpose()?;
    print!("{}",render(at.as_ref().unwrap_or(&saved.world)));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_sim::instrumentation::{Reason,Stage};

    #[test]
    fn campaign_gates_show_refusals_without_a_boss_identity() {
        let content=crate::test_support::content();
        let mut world=World::new(content,&a2_battle::BattlePack::default(),1);
        world.tallies.note(Stage::BossCallCandidate,None,Err(Reason::UnknownRoom));
        let text=render(&world);
        assert!(text.contains("Campaign-wide boss gates, including evaluations without a boss identity:"));
        assert!(text.contains("boss-call-candidate: 1 evaluated, 0 passed (0/1000); unknown-room 1"));
        assert!(text.contains("boss-call-candidate: not evaluated"));
    }
}

#[cfg(test)]
mod numeric_boundary_tests {
    use super::*;
    #[test]
    fn maximum_supported_gate_counters_keep_their_exact_share() {
        let counts=GateCounts {attempts:i64::MAX as u64,passed:i64::MAX as u64,..Default::default()};
        let mut text=String::new();gate(&mut text,"gate",&counts);
        assert!(text.contains("(1000/1000)"));
    }

}
