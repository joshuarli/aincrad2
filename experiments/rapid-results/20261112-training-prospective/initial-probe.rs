use std::collections::BTreeSet;
use std::path::Path;

use a2_base::{ids::PlayerId, SimTime};
use a2_protocol::Proposal;
use a2_sim::{tuning_trace::TuningEvent, Life, World};
use a2_worldlab::{storage, Result};
use serde_json::{json, Value};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn actors(world: &World, cohort: &BTreeSet<PlayerId>) -> Vec<Value> {
    cohort.iter().map(|id| {
        let p = &world.players[id.index()];
        let death = match &p.life { Life::Alive => None, Life::Dead { at, .. } => Some(at.0) };
        json!({"player": id.0, "alive": p.is_alive(), "death_minute": death,
            "career": p.mind.career.map(|id| world.content.careers[id.index()].name.as_str()),
            "level": p.body.level, "level_xp": p.body.xp,
            "total_xp": world.content.tuning.total_xp(p.body.level, p.body.xp),
            "location": p.body.location.0, "party": p.party.map(|id| id.0)})
    }).collect()
}

fn commitments(world: &World, cohort: &BTreeSet<PlayerId>) -> Vec<Value> {
    world.standing.commitments.iter()
        .filter(|c| cohort.contains(&c.created_by) || cohort.contains(&c.recipient))
        .filter(|c| matches!(c.proposal, Proposal::PartyInvite))
        .map(|c| serde_json::to_value(&*c).expect("commitment serialization"))
        .collect()
}

fn main() -> Result<()> {
    let argv: Vec<_> = std::env::args().collect();
    if argv.len() != 2 { return Err("usage: training_prospective RUN".into()); }
    let start = 30 * 1440;
    let end = 32 * 1440;
    let mut world = storage::restore_day_for_timing(Path::new(&argv[1]), 30)?;
    world.validate_invariants()?;
    if world.time != SimTime(start) { return Err("checkpoint is not day 30".into()); }
    let checkpoint_hash = a2_sim::world::hex(&world.hash());
    let initial_deaths = world.players.iter().filter(|p| !p.is_alive()).count();
    let frontier = world.content.floors.iter().filter_map(|floor| floor.boss)
        .find(|boss| world.bosses[boss.index()].fallen.is_none()).ok_or("no standing floor boss")?;
    let ask = world.content.bosses[frontier.index()].raid_min_level;
    let cohort: BTreeSet<_> = world.players.iter().filter(|p| p.is_alive()
        && p.mind.career.is_some_and(|id| ["hunter", "frontliner"].contains(&world.content.careers[id.index()].name.as_str())))
        .map(|p| p.id).collect();
    let initial = actors(&world, &cohort);
    let mut commitment_samples = vec![json!({"minute": start, "records": commitments(&world, &cohort)})];
    let mut daily = Vec::new();
    let mut trace = Vec::new();
    world.enable_tuning_trace()?;
    for minute in (start + 60..=end).step_by(60) {
        world.run_until(SimTime(minute));
        if world.time != SimTime(minute) { return Err("continuation stopped before requested boundary".into()); }
        if minute % 1440 == 0 {
            world.validate_invariants()?;
            daily.push(json!({"minute": minute, "hash": a2_sim::world::hex(&world.hash()), "invariants": "ok"}));
        }
        commitment_samples.push(json!({"minute": minute, "records": commitments(&world, &cohort)}));
        let events = if minute == end { world.finish_tuning_trace() } else { world.take_tuning_trace() };
        for event in events {
            let keep = match &event {
                TuningEvent::Episode { player, .. } | TuningEvent::EpisodeStarted { player, .. }
                | TuningEvent::Encounter { player, .. } | TuningEvent::XpGain { player, .. }
                | TuningEvent::WaitingState { player, .. } | TuningEvent::DecisionMade { player, .. } => cohort.contains(player),
                _ => false,
            };
            if keep { trace.push(serde_json::to_value(&event)?); }
        }
    }
    println!("{}", serde_json::to_string(&json!({
        "format": 1, "seed": world.seed.to_string(), "start_minute": start, "end_minute": end,
        "checkpoint_hash": checkpoint_hash, "executable_blake3": storage::code_identity()?,
        "content_fingerprint": a2_sim::world::hex(&world.content_fp),
        "battle_fingerprint": a2_sim::world::hex(&world.battle_fp),
        "initial_invariants": "ok", "daily": daily,
        "initial_deaths": initial_deaths, "final_deaths": world.players.iter().filter(|p| !p.is_alive()).count(),
        "initial_floor_boss": frontier.0, "initial_boss_ask": ask,
        "cohort_rule": "all living actors with current hunter or frontliner career at day 30; fixed including later deaths",
        "cohort_size": cohort.len(), "initial": initial, "final": actors(&world, &cohort),
        "commitment_samples": commitment_samples, "trace": trace,
        "limitations": "Episode trace does not identify goal or material source; hourly commitment snapshots do not establish pending join visibility or contention."
    }))?);
    Ok(())
}
