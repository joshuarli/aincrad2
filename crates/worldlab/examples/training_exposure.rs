use std::collections::{BTreeSet, HashMap};
use std::io::{self, Write};
use std::path::Path;

use a2_base::{ids::PlayerId, SimTime};
use a2_content::runtime::FactName;
use a2_protocol::Action;
use a2_sim::{tuning_trace::TuningEvent, Life, World};
use a2_worldlab::{storage, Result};
use serde_json::{json, Value};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[derive(Default)]
struct OpenHunt {
    encounters: u32,
    encounter_xp: u64,
    outcomes: [u32; 4],
    max_danger: Option<i32>,
}
impl OpenHunt {
    fn outcome_index(result: a2_sim::bridge::FightResult) -> usize {
        match result {
            a2_sim::bridge::FightResult::Won => 0,
            a2_sim::bridge::FightResult::Fled => 1,
            a2_sim::bridge::FightResult::Defeated => 2,
            a2_sim::bridge::FightResult::Stalemate => 3,
        }
    }
}

fn emit(out: &mut impl Write, bytes: &mut usize, value: Value) -> Result<()> {
    let row = serde_json::to_vec(&value)?;
    *bytes += row.len() + 1;
    if *bytes > 64 * 1024 * 1024 { return Err("64 MiB evidence limit exceeded; output incomplete".into()); }
    out.write_all(&row)?;
    out.write_all(b"\n")?;
    Ok(())
}

fn zone_beliefs(world: &World, player: PlayerId) -> Vec<Value> {
    let zone_material = world.content.runtime.fact(FactName::ZoneMaterial);
    let key_source = world.content.runtime.fact(FactName::KeySource);
    world.players[player.index()].beliefs.iter()
        .filter(|belief| Some(belief.key.kind) == zone_material || Some(belief.key.kind) == key_source)
        .map(|belief| json!({
            "kind": world.content.runtime.fact_name(belief.key.kind).map(|name| format!("{name:?}")),
            "location": belief.key.a, "item": belief.key.b, "value": belief.value,
            "confidence": belief.confidence.get(), "hops": belief.hops,
            "learned": belief.learned.0, "truth": world.truth(&belief.key),
        })).collect()
}

fn main() -> Result<()> {
    let argv: Vec<_> = std::env::args().collect();
    if argv.len() != 3 { return Err("usage: training-exposure RUN SEED (603 or 606)".into()); }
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
    let cohort: BTreeSet<PlayerId> = world.players.iter().filter(|p| p.is_alive()
        && p.mind.career.is_some_and(|id| ["hunter", "frontliner"].contains(&world.content.careers[id.index()].name.as_str())))
        .map(|p| p.id).collect();
    if cohort.is_empty() { return Err("no eligible actors at day 30".into()); }
    let census_with_source = cohort.iter().filter(|&&player| {
        let zone_material = world.content.runtime.fact(FactName::ZoneMaterial);
        world.players[player.index()].beliefs.iter().any(|belief| Some(belief.key.kind) == zone_material && belief.value > 0)
    }).count();
    let methods: HashMap<u16, String> = world.content.methods.iter().map(|method| (method.id.0, method.name.clone())).collect();
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut bytes = 0;
    emit(&mut out, &mut bytes, json!({"type": "census", "seed": argv[2], "cohort": cohort.len(),
        "with_positive_zone_material_belief": census_with_source,
        "methods": world.content.methods.iter().map(|method| json!({"id": method.id.0, "name": method.name})).collect::<Vec<_>>() }))?;
    world.enable_tuning_trace()?;
    let mut daily = Vec::new();
    let mut open: HashMap<u32, OpenHunt> = HashMap::new();
    for minute in (start + 60..=end).step_by(60) {
        world.run_until(SimTime(minute));
        if world.time != SimTime(minute) { return Err("continuation stopped before requested boundary".into()); }
        if minute % 1440 == 0 {
            world.validate_invariants()?;
            let hash = a2_sim::world::hex(&world.hash());
            daily.push(json!({"minute": minute, "hash": hash.clone(), "invariants": "ok"}));
            emit(&mut out, &mut bytes, json!({"type": "day", "minute": minute, "hash": hash, "invariants": "ok"}))?;
        }
        let events = if minute == end { world.finish_tuning_trace() } else { world.take_tuning_trace() };
        for event in events {
            match event {
                TuningEvent::EpisodeStarted { player, episode, action: Action::Hunt { .. }, location, start: at, .. } => {
                    if !cohort.contains(&player) { continue; }
                    let intention = world.players[player.index()].mind.intention.as_ref().map(|status| status.method.0);
                    emit(&mut out, &mut bytes, json!({"type": "hunt_start", "time": at.0, "player": player.0, "episode": episode.0,
                        "location": location.0, "intention_method": intention,
                        "method_name": intention.and_then(|id| methods.get(&id)).cloned(),
                        "level": world.players[player.index()].body.level,
                        "zone_beliefs": zone_beliefs(&world, player) }))?;
                    open.insert(episode.0, OpenHunt::default());
                }
                TuningEvent::Encounter { episode: Some(episode), effective_danger, result, xp, .. } => {
                    if let Some(entry) = open.get_mut(&episode.0) {
                        entry.encounters += 1;
                        entry.encounter_xp += u64::from(xp);
                        entry.outcomes[OpenHunt::outcome_index(result)] += 1;
                        if let Some(danger) = effective_danger { entry.max_danger = Some(entry.max_danger.map_or(danger, |held| held.max(danger))); }
                    }
                }
                TuningEvent::Episode { player, episode, action: Action::Hunt { .. }, location, end, end_reason, xp, .. } => {
                    if !cohort.contains(&player) { continue; }
                    let entry = open.remove(&episode.0).unwrap_or_default();
                    emit(&mut out, &mut bytes, json!({"type": "hunt_end", "time": end.0, "player": player.0, "episode": episode.0,
                        "location": location.0, "xp": xp, "end_reason": end_reason, "encounters": entry.encounters,
                        "encounter_xp": entry.encounter_xp, "outcomes": {"won": entry.outcomes[0], "fled": entry.outcomes[1], "defeated": entry.outcomes[2], "stalemate": entry.outcomes[3]}, "max_danger": entry.max_danger }))?;
                }
                _ => {}
            }
        }
    }
    let final_hash = a2_sim::world::hex(&world.hash());
    emit(&mut out, &mut bytes, json!({
        "type": "endpoint", "expected_day32_hash": expected, "final_hash": final_hash, "endpoint_parity": final_hash == expected,
        "format": 1, "seed": argv[2], "start_minute": start, "end_minute": end,
        "checkpoint_hash": checkpoint_hash, "executable_blake3": storage::code_identity()?,
        "content_fingerprint": a2_sim::world::hex(&world.content_fp),
        "battle_fingerprint": a2_sim::world::hex(&world.battle_fp),
        "initial_invariants": "ok", "daily": daily,
        "cohort_rule": "all living actors with current hunter or frontliner career at day 30; fixed including later deaths",
        "cohort_size": cohort.len(),
        "limitations": "The intention method is read at episode start; the selection between methods is not the step binding. Zone material truth is computed per belief at start time. Encounter XP is encounter-reported XP; hunt XP in the episode row is episode capture."
    }))?;
    out.flush()?;
    if final_hash != expected { return Err("day-32 hash differs from saved control".into()); }
    Ok(())
}
