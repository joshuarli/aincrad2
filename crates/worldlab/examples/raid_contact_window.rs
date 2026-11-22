use std::{collections::BTreeMap, path::Path};

use a2_base::{SimTime, ids::{BossId, CommitmentId, PlayerId}};
use a2_content::runtime::FactName;
use a2_protocol::{Action, Proposal};
use a2_sim::{agent, state::{CPhase, OStatus}, world::{World, hex}};
use a2_worldlab::{Result, storage};
use serde_json::{Value, json};

const CALL: CommitmentId = CommitmentId(1497714);
const BOSS: BossId = BossId(41);
const CALLER: PlayerId = PlayerId(8051);
const SIGNER: PlayerId = PlayerId(11);
const ANNOUNCE: u32 = 159571;
const START: u32 = 160291;

fn activity(world: &World, player: PlayerId) -> Value {
    let player = &world.players[player.index()];
    json!({"at":player.body.location,"level":player.body.level,"alive":player.is_alive(),
        "raid":player.raid,"act":player.activity.as_ref().map(|a| &a.action),
        "until":player.activity.as_ref().map(|a| a.ends)})
}

fn main() -> Result<()> {
    let root = std::env::args().nth(1).ok_or("expected saved seed 603 run")?;
    let root = Path::new(&root);
    let expected = storage::restore_day_for_timing(root, 133)?.hash();
    let mut world = storage::restore_floor_for_timing(root, 21)?;
    let start_hash = hex(&world.hash());
    world.validate_invariants()?;
    if world.seed != 603 || world.barrier_enabled() || world.players.len() != 10000 {return Err("unexpected seed or scheduler".into());}
    world.run_until(SimTime(ANNOUNCE-1));
    let ask = world.content.bosses[BOSS.index()].raid_min_level;
    let meeting = world.content.runtime.fact(FactName::RaidMeeting).ok_or("meeting kind missing")?;
    let place = world.content.runtime.fact(FactName::RaidMeetingLocation).ok_or("place kind missing")?;
    let threshold = world.content.tuning.assumption_confidence;
    let mut timeline = BTreeMap::new();
    let mut decisions = Vec::new();
    let mut checks = 0u32;
    world.audit_until(SimTime(START), |w| {
        let Some(call) = w.standing.commitments.get(CALL.index()) else {return;};
        if call.phase != CPhase::Open || w.time >= call.window.start {return;}
        assert_eq!((call.created_by, call.window.start, call.proposal.clone()), (CALLER, SimTime(START), Proposal::RaidSignup {boss:BOSS}));
        let at = call.location.expect("call has muster location");
        let signed = call.obligations.iter().any(|duty| duty.who==SIGNER&&duty.status==OStatus::Pending);
        let settled = |id:PlayerId| {
            let p=&w.players[id.index()];
            p.is_alive() && p.body.location==at && !p.activity.as_ref().is_some_and(|a| matches!(a.action, Action::Travel {..}))
        };
        if !timeline.contains_key(&w.time.0) {
            let local:Vec<_>=w.players.iter().filter(|p|p.id!=CALLER&&p.id!=SIGNER&&u16::from(p.body.level)>=ask&&settled(p.id)&&p.raid.is_none())
                .map(|p|json!([p.id,activity(w,p.id)])).collect();
            timeline.insert(w.time.0,json!({"signed":signed,"caller":activity(w,CALLER),"signer":activity(w,SIGNER),"local":local}));
        }
        let Some(&actor)=w.decision_queue.first() else {return;};
        let p=&w.players[actor.index()];
        if actor!=CALLER && actor!=SIGNER && (!p.is_alive()||u16::from(p.body.level)<ask||p.raid.is_some()) {return;}
        checks+=1;
        let view=w.observe(actor);
        let caller_here=actor==CALLER || view.here.players.iter().any(|p|p.player==CALLER);
        let friend=view.relationships.iter().any(|tie|tie.player==CALLER&&tie.friend);
        let holds=|kind,value|view.beliefs.iter().any(|b|b.fact.kind==kind&&b.fact.a==u32::from(BOSS.0)&&b.fact.b==CALLER.0&&b.value==value&&b.confidence.get()>=threshold);
        let notice=holds(meeting,START as i32)&&holds(place,i32::from(at.0));
        let caller_view=(actor!=CALLER&&(caller_here||friend||settled(actor))).then(||w.observe(CALLER));
        let caller_sees=caller_view.as_ref().and_then(|view|view.here.players.iter().find(|p|p.player==actor)).map(|p|p.nerve_band);
        let exact_ask=caller_view.as_ref().and_then(|v|agent::believed_standing_boss(v,&w.content))
            .filter(|(boss,_)|*boss==BOSS).map_or(ask,|(_,level)|level.max(ask));
        let both_local=caller_here&&caller_sees.is_some_and(|nerve|nerve<2)&&u16::from(p.body.level)>=exact_ask;
        let probe=(actor!=CALLER&&(both_local||friend||actor==SIGNER)&&notice)
            .then(||agent::raid_review_probe(&view,&w.content,BOSS));
        decisions.push(json!({"minute":w.time,"actor":actor,"location":p.body.location,"at_muster":settled(actor),
            "level":p.body.level,"ask":exact_ask,"signed":signed,"caller_here":caller_here,"caller_sees":caller_sees,"friend":friend,
            "notice":notice,"both_local":both_local,"route":agent::travel_minutes(&view,&w.content,at),
            "probe":probe.as_ref().map(|p|&p.turn_in_sampled_view),"nerve":view.me.nerve.level,
            "caller":activity(w,CALLER),"signer":activity(w,SIGNER)}));
    });
    world.run_until(SimTime(133*1440));
    world.validate_invariants()?;
    let end_hash=hex(&world.hash());
    if world.hash()!=expected {return Err(format!("observed replay changed expected endpoint {} to {}",hex(&expected),end_hash).into());}
    let call=world.standing.commitments.get(CALL.index()).ok_or("call missing at endpoint")?;
    let requests:Vec<_>=world.standing.messages.iter().filter(|m|m.commitment==CALL).map(|m|json!([m.created,m.from,m.to])).collect();
    println!("{}",json!({"seed":world.seed,"start_hash":start_hash,"end_hash":end_hash,"valid":true,"call":CALL,"asked":ask,
        "decisions_checked":checks,"muster":call.location,"duties":call.obligations.iter().map(|o|json!([o.who,format!("{:?}",o.status)])).collect::<Vec<_>>(),
        "requests":requests,"decisions":decisions,"timeline":timeline}));
    Ok(())
}
