use std::collections::BTreeSet;
use std::path::Path;

use a2_base::{ids::PlayerId, SimTime};
use a2_sim::World;
use a2_worldlab::{storage, Result};
use serde_json::{json, Value};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn actor(world: &World, id: usize) -> Value {
    let p = &world.players[id];
    let party = p.party.map(|id| {
        let party = &world.parties[id.index()];
        json!({"id": id.0, "members": party.members, "pending_members": party.pending_members,
            "capacity": 6, "occupied_and_pending": party.members.len() + party.pending_members.len(),
            "active": party.active, "suspended": party.suspended})
    });
    let pending_in: Vec<_> = world.parties.iter().filter(|party| party.pending_members.iter().any(|p| p.index() == id))
        .map(|party| json!({"id": party.id.0, "members": party.members, "pending_members": party.pending_members,
            "capacity": 6, "occupied_and_pending": party.members.len() + party.pending_members.len(),
            "active": party.active, "suspended": party.suspended})).collect();
    json!({"id": id, "alive": p.is_alive(), "location": p.body.location.0, "party": party, "pending_in": pending_in})
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 4 { return Err("usage: party_cause RUN SEED SELECTED_JSON".into()); }
    let expected = match args[2].as_str() {
        "603" => "27edf7a8ac8bf43589101d8cd3dbf89a7e52f37a9b995bdc5e3fdb4a08d1d2c6",
        "606" => "d14cf5f44c2bbdb8d40240075d1eb6938ba2f9cf49b5d7c857eb350f7a0bb72c",
        _ => return Err("seed must be 603 or 606".into()),
    };
    let rows: Vec<Value> = serde_json::from_slice(&std::fs::read(&args[3])?)?;
    if rows.len() != 12 { return Err("selection must contain 12 rows".into()); }
    let fields = |row: &Value| -> Result<(u32, u32, u32)> {
        Ok((u32::try_from(row["player"].as_u64().ok_or("missing player")?)?,
            u32::try_from(row["time"].as_u64().ok_or("missing time")?)?,
            u32::try_from(row["target"].as_u64().ok_or("missing target")?)?))
    };
    let events: Vec<_> = rows.iter().map(fields).collect::<Result<_>>()?;
    let cohort: BTreeSet<_> = events.iter().map(|(p, _, _)| PlayerId(*p)).collect();
    if cohort.len() != 12 || events.windows(2).any(|w| w[0].1 > w[1].1)
        || events.iter().any(|(_, t, _)| *t <= 43200 || *t > 46080) { return Err("invalid selection".into()); }
    let expected_checkpoint = if args[2] == "603" { "c850302e43ebaf601de8fba6252d56c2254ead643c283d3d916286678b52b541" } else { "ac868ca6e9dc863766a30caf90c4527dbea7219f21ba8f12ed350ce2b46fac7c" };
    let mut world = storage::restore_day_for_timing(Path::new(&args[1]), 30)?;
    world.validate_invariants()?;
    if world.seed.to_string() != args[2] || world.time != SimTime(43200) { return Err("checkpoint seed or time mismatch".into()); }
    if events.iter().any(|(p, _, t)| *p as usize >= world.players.len() || *t as usize >= world.players.len()) { return Err("selection player out of bounds".into()); }
    let checkpoint_hash = a2_sim::world::hex(&world.hash());
    let content_fingerprint = a2_sim::world::hex(&world.content_fp);
    let battle_fingerprint = a2_sim::world::hex(&world.battle_fp);
    if checkpoint_hash != expected_checkpoint { return Err(format!("checkpoint identity mismatch: {checkpoint_hash}").into()); }
    if content_fingerprint != "b3c6acd3fcc136abf39f39f89eb08972a1e07c6230010cd05372807803684c6b" { return Err(format!("content fingerprint mismatch: {content_fingerprint}").into()); }
    if battle_fingerprint != "0173d4e62f4cabc5fbbb630552b8301d7e3ae97ab9ab8793927092b8c0e52084" { return Err(format!("battle fingerprint mismatch: {battle_fingerprint}").into()); }
    world.traced = cohort.into_iter().collect();
    let mut observations = vec![Value::Null; rows.len()];
    let mut matches: Vec<Vec<Value>> = vec![Vec::new(); rows.len()];
    let mut daily = Vec::new();
    for minute in 43201..=46080 {
        for (i, (player, time, target)) in events.iter().enumerate() {
            if *time == minute { observations[i] = json!({"minute": minute - 1, "inviter": actor(&world, *player as usize), "target": actor(&world, *target as usize)}); }
        }
        world.run_until(SimTime(minute));
        if world.time != SimTime(minute) { return Err("continuation stopped before boundary".into()); }
        for record in std::mem::take(&mut world.traces) {
            let record = serde_json::to_value(record)?;
            for (i, (player, time, target)) in events.iter().enumerate() {
                if record["player"].as_u64() != Some(u64::from(*player)) || record["time"].as_u64() != Some(u64::from(*time)) { continue; }
                if let Some(failures) = record["report"]["act_failures"].as_array() {
                    for failure in failures {
                        if failure.get(1).and_then(Value::as_str) != Some("party-full") { continue; }
                        if let Some(index) = failure.get(0).and_then(Value::as_u64) {
                            let act = record["turn"]["acts"].get(index as usize).unwrap_or(&Value::Null);
                            if act["propose"]["proposal"] == "party-invite" && act["propose"]["to"].as_u64() == Some(u64::from(*target)) {
                                matches[i].push(json!({"act_index": index, "decision": record}));
                            }
                        }
                    }
                }
            }
        }
        if minute % 1440 == 0 {
            world.validate_invariants()?;
            daily.push(json!({"minute": minute, "hash": a2_sim::world::hex(&world.hash()), "invariants": "ok"}));
        }
    }
    let final_hash = a2_sim::world::hex(&world.hash());
    let results: Vec<_> = rows.iter().enumerate().map(|(i, row)| json!({"selected": row, "preceding_minute": observations[i], "match_count": matches[i].len(), "matches": matches[i], "status": if matches[i].len() == 1 {"matched"} else if matches[i].is_empty() {"missing_or_mismatch"} else {"ambiguous"}})).collect();
    let valid = final_hash == expected && results.iter().all(|r| r["status"] == "matched" && !r["preceding_minute"].is_null());
    println!("{}", serde_json::to_string(&json!({"seed": args[2], "checkpoint_hash": checkpoint_hash,
        "content_fingerprint": content_fingerprint, "battle_fingerprint": battle_fingerprint,
        "executable_blake3": storage::code_identity()?, "initial_invariants": "ok", "daily": daily,
        "expected_day32_hash": expected, "day32_hash": final_hash, "endpoint_parity": final_hash == expected,
        "results": results, "valid": valid,
        "limitations": "The preceding-minute state may change before the decision. It cannot establish the actual resolver cause; the indexed failed act establishes only the reported PartyFull failure."}))?);
    if !valid { return Err("missing, ambiguous, or mismatched replay evidence".into()); }
    Ok(())
}
