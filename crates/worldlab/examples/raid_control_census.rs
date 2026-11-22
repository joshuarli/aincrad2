use std::path::Path;

use a2_base::{SimTime, ids::{BossId, CommitmentId}};
use a2_content::runtime::FactName;
use a2_protocol::{Act, Action, Proposal};
use a2_sim::{agent, state::CPhase, world::{World, hex}};
use a2_worldlab::{Result, storage};
use serde_json::{Value, json};

fn sample(world: &World, call: CommitmentId, boss: BossId) -> Option<Value> {
    let c = world.standing.commitments.get(call.index())?;
    if c.phase != CPhase::Open || c.window.start <= world.time || c.proposal != (Proposal::RaidSignup { boss }) {
        return None;
    }
    let at = c.location?;
    let organizer = world.observe(c.created_by);
    let (_, mut asked) = agent::believed_standing_boss(&organizer, &world.content).filter(|(id, _)| *id == boss)
        .unwrap_or((boss, world.content.bosses[boss.index()].raid_min_level));
    asked = asked.max(world.content.bosses[boss.index()].raid_min_level);
    let threshold = world.content.tuning.assumption_confidence;
    let meeting_kind = world.content.runtime.fact(FactName::RaidMeeting)?;
    let place_kind = world.content.runtime.fact(FactName::RaidMeetingLocation)?;
    let on_road = |action: &Action| matches!(action, Action::Travel { .. });
    let caller = &world.players[c.created_by.index()];
    let mut qualified = 0;
    let mut already_signed = Vec::new();
    let mut candidates = Vec::new();
    for player in world.players.iter().filter(|p| p.id != c.created_by && p.is_alive() && p.raid.is_none() && u16::from(p.body.level) >= asked) {
        qualified += 1;
        if c.obligations.iter().any(|duty| duty.who == player.id) {
            already_signed.push(player.id);
            continue;
        }
        let view = world.observe(player.id);
        let route = agent::travel_minutes(&view, &world.content, at);
        let ready_in = player.activity.as_ref().map_or(0, |activity| activity.ends.0.saturating_sub(world.time.0));
        let reachable = route.is_some_and(|minutes| minutes.saturating_add(ready_in) < c.window.start.0 - world.time.0);
        let at_town = player.body.location == at && !player.activity.as_ref().is_some_and(|a| on_road(&a.action));
        if !at_town && !reachable { continue; }
        let held = |kind, value| view.beliefs.iter().any(|b| b.fact.kind == kind && b.fact.a == u32::from(boss.0)
            && b.fact.b == c.created_by.0 && b.value == value && b.confidence.get() >= threshold);
        let notice = held(meeting_kind, i32::try_from(c.window.start.0).ok()?) && held(place_kind, i32::from(at.0));
        let visible = view.here.players.iter().any(|p| p.player == c.created_by);
        let seen_by_caller = organizer.here.players.iter().find(|p| p.player == player.id);
        let friend = view.relationships.iter().any(|tie| tie.player == c.created_by && tie.friend);
        let probe = (reachable && notice && (visible || friend) && view.me.nerve.level < 4)
            .then(|| agent::raid_review_probe(&view, &world.content, boss));
        let proposes_here = probe.as_ref().is_some_and(|probe| probe.turn_in_sampled_view.acts.iter().any(|act|
            matches!(act, Act::Propose {to, proposal:Proposal::RaidSignup {boss:id}, ..} if *to == c.created_by && *id == boss)));
        candidates.push(json!({
            "id": player.id, "level": player.body.level, "location": player.body.location, "at_town": at_town,
            "ready_in": ready_in, "activity": player.activity.as_ref().map(|a| &a.action), "reachable": reachable,
            "route": route, "notice": notice, "visible": visible, "friend": friend, "proposes_here": proposes_here,
            "caller_sees": seen_by_caller.map(|p| p.nerve_band), "nerve": view.me.nerve.level,
            "goal": view.mind.intention.as_ref().map(|i| i.goal), "method": view.mind.intention.as_ref().map(|i| i.method),
            "selected_call": probe.as_ref().and_then(|p| p.reachable.as_ref()).map(|p| p.organizer),
            "sampled_action": probe.as_ref().map(|p| &p.turn_in_sampled_view.action),
            "first_clear_boss_vetoes": probe.as_ref().map(|p| &p.first_gate_vetoes)
        }));
    }
    Some(json!({"minute": world.time, "call": call, "qualified_worldwide": qualified, "asked": asked,
        "at": at, "organizer": c.created_by, "caller_at": caller.body.location,
        "caller_activity": caller.activity.as_ref().map(|a| &a.action), "existing_signers": already_signed,
        "candidates": candidates}))
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let root = Path::new(&args[1]);
    let end_day: u32 = args[2].parse()?;
    if args[3] == "locations" {
        let world = storage::restore_floor_for_timing(root, 21)?;
        for raw in &args[4..] {
            let id = a2_base::ids::LocationId(raw.parse()?);
            let location = &world.content.locations[id.index()];
            println!("{} floor={} safe={} {:?}", raw, world.content.runtime.floor_of(id), location.safe, location.name);
        }
        return Ok(());
    }
    let expected = storage::restore_day_for_timing(root, end_day)?.hash();
    let mut world = storage::restore_floor_for_timing(root, 21)?;
    world.validate_invariants()?;
    let start_hash = hex(&world.hash());
    let mut requests = Vec::new();
    for spec in &args[3..] {
        let [id, start, end] = spec.split(':').collect::<Vec<_>>()[..] else { return Err("expected call:start:end".into()); };
        let call = CommitmentId(id.parse()?);
        for minute in (start.parse()? .. end.parse()?).step_by(30) {
            requests.push((minute, call));
        }
    }
    requests.sort_unstable();
    let mut samples = Vec::new();
    let mut unavailable = Vec::new();
    for (minute, call) in requests {
        world.run_until(SimTime(minute));
        if let Some(row) = sample(&world, call, BossId(41)) {
            samples.push(row);
        } else {
            let phase = world.standing.commitments.get(call.index()).map(|c| format!("{:?}", c.phase));
            unavailable.push((minute, call, phase));
        }
    }
    world.run_until(SimTime(end_day * 1440));
    world.validate_invariants()?;
    if world.hash() != expected { return Err("census changed the saved endpoint".into()); }
    println!("{}", json!({"seed": world.seed, "start_hash": start_hash, "end_hash": hex(&expected), "end_day": end_day, "samples": samples, "unavailable": unavailable}));
    Ok(())
}
