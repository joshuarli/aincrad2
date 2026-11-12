use std::collections::BTreeSet;
use std::path::Path;
use std::io::{self, Write};

use a2_base::{ids::PlayerId, SimTime};
use a2_protocol::Action;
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

fn emit(out: &mut impl Write, bytes: &mut usize, value: Value) -> Result<()> {
    let row = serde_json::to_vec(&value)?;
    *bytes += row.len() + 1;
    if *bytes > 64 * 1024 * 1024 { return Err("64 MiB evidence limit exceeded; output incomplete".into()); }
    out.write_all(&row)?;
    out.write_all(b"\n")?;
    Ok(())
}

fn main() -> Result<()> {
    let argv: Vec<_> = std::env::args().collect();
    if argv.len() != 3 { return Err("usage: training-decision-trace RUN SEED (603 or 606)".into()); }
    let expected = match argv[2].as_str() {
        "603" => "27edf7a8ac8bf43589101d8cd3dbf89a7e52f37a9b995bdc5e3fdb4a08d1d2c6",
        "606" => "d14cf5f44c2bbdb8d40240075d1eb6938ba2f9cf49b5d7c857eb350f7a0bb72c",
        _ => return Err("seed must be 603 or 606".into()),
    };
    let start = 30 * 1440;
    let end = 32 * 1440;
    let mut world = storage::restore_day_for_timing(Path::new(&argv[1]), 30)?;
    world.validate_invariants()?;
    if world.seed.to_string() != argv[2] { return Err("restored seed mismatch".into()); }
    if world.time != SimTime(start) { return Err("checkpoint is not day 30".into()); }
    let checkpoint_hash = a2_sim::world::hex(&world.hash());
    let initial_deaths = world.players.iter().filter(|p| !p.is_alive()).count();
    let frontier = world.content.floors.iter().filter_map(|floor| floor.boss)
        .find(|boss| world.bosses[boss.index()].fallen.is_none()).ok_or("no standing floor boss")?;
    let ask = world.content.bosses[frontier.index()].raid_min_level;
    let cohort: BTreeSet<_> = world.players.iter().filter(|p| p.is_alive()
        && p.mind.career.is_some_and(|id| ["hunter", "frontliner"].contains(&world.content.careers[id.index()].name.as_str())))
        .map(|p| p.id).collect::<BTreeSet<_>>().into_iter().take(50).collect();
    let initial = actors(&world, &cohort);
    let mut daily = Vec::new();
    if cohort.len() != 50 { return Err("fewer than 50 eligible actors".into()); }
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut bytes = 0;
    world.traced = cohort.iter().copied().collect();
    world.enable_tuning_trace()?;
    for minute in (start + 5..=end).step_by(5) {
        world.run_until(SimTime(minute));
        if world.time != SimTime(minute) { return Err("continuation stopped before requested boundary".into()); }
        if minute % 1440 == 0 {
            world.validate_invariants()?;
            daily.push(json!({"minute": minute, "hash": a2_sim::world::hex(&world.hash()), "invariants": "ok"}));
        }
        for record in std::mem::take(&mut world.traces) {
            emit(&mut out, &mut bytes, json!({"type": "decision", "record": record}))?;
        }
        let events = if minute == end { world.finish_tuning_trace() } else { world.take_tuning_trace() };
        for event in events {
            let keep = match &event {
                TuningEvent::Episode { player, action, .. } | TuningEvent::EpisodeStarted { player, action, .. } =>
                    cohort.contains(player) && matches!(action, Action::Hunt { .. }),
                TuningEvent::Encounter { player, .. } => cohort.contains(player),
                _ => false,
            };
            if keep { emit(&mut out, &mut bytes, json!({"type": "tuning", "event": event}))?; }
        }
    }
    let final_hash = a2_sim::world::hex(&world.hash());
    emit(&mut out, &mut bytes, json!({
        "type": "endpoint", "expected_day32_hash": expected, "final_hash": final_hash, "endpoint_parity": final_hash == expected,
        "format": 1, "seed": world.seed.to_string(), "start_minute": start, "end_minute": end,
        "checkpoint_hash": checkpoint_hash, "executable_blake3": storage::code_identity()?,
        "content_fingerprint": a2_sim::world::hex(&world.content_fp),
        "battle_fingerprint": a2_sim::world::hex(&world.battle_fp),
        "initial_invariants": "ok", "daily": daily,
        "initial_deaths": initial_deaths, "final_deaths": world.players.iter().filter(|p| !p.is_alive()).count(),
        "initial_floor_boss": frontier.0, "initial_boss_ask": ask,
        "cohort_rule": "first 50 ascending IDs among living actors with current hunter or frontliner career at day 30; fixed including later deaths",
        "cohort_size": cohort.len(), "initial": initial, "final": actors(&world, &cohort),
        "methods": world.content.methods.iter().map(|method| json!({"id":method.id.0,"name":method.name,"goal":method.goal.0})).collect::<Vec<_>>(),
        "goals": world.content.goals.iter().map(|goal| json!({"id":goal.id.0,"name":goal.name})).collect::<Vec<_>>(),
        "limitations": "Decision method and scored goal slots do not by themselves identify the goal kind; decision records have no episode ID. Encounter episode IDs associate encounters to episodes where present. PartyFull is a reported failure, not proof of its underlying cause."
    }))?;
    out.flush()?;
    if final_hash != expected { return Err("day-32 hash differs from saved control".into()); }
    Ok(())
}
