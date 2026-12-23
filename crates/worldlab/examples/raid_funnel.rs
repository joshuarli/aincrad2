//! The announce -> accept -> muster -> attempt funnel of announced floor boss raids across a whole
//! recorded run, joined from the frozen chronicle and the saved world's own commitment history.
//! Read-only: it restores the saved world at the requested day, reads, and never advances or writes.
//!
//! usage: raid_funnel RUN_DIR DAY

use std::collections::BTreeMap;
use std::path::Path;
use a2_base::ids::{BossId, CommitmentId, PlayerId};
use a2_base::time::{MINUTES_PER_DAY, SimTime};
use a2_content::runtime::ChronicleName;
use a2_protocol::Proposal;
use a2_sim::World;
use a2_sim::state::{BreakReason, CPhase, OStatus};
use a2_worldlab::{storage, Result};
use serde_json::{json, Value};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

struct Call {
    id: u32,
    minute: u32,
    boss: BossId,
    phase: Option<CPhase>,
    start: Option<a2_base::SimTime>,
    signed: usize,
    met: usize,
    noshow: usize,
    pending: usize,
}

struct Formed {
    id: u32,
    minute: u32,
    boss: BossId,
    size: usize,
}

fn boss_of_commitment(world: &World, cache: &mut BTreeMap<u32, Option<BossId>>, id: CommitmentId) -> Option<BossId> {
    if let Some(hit) = cache.get(&id.0) { return *hit; }
    let answer = world.standing.commitments.get(id.index()).and_then(|commitment| match &commitment.proposal {
        Proposal::RaidSignup { boss } => Some(*boss),
        _ => None,
    });
    cache.insert(id.0, answer);
    answer
}

fn trace_player(root: &Path, day: u32, player: PlayerId, minute: SimTime) -> Result<()> {
    let next = day.checked_add(1).and_then(|d| d.checked_mul(MINUTES_PER_DAY)).ok_or("trace day overflows")?;
    if !(next - MINUTES_PER_DAY..next).contains(&minute.0) { return Err("trace minute is outside DAY".into()); }
    let expected = storage::restore_day_for_timing(root, day + 1)?.hash();
    let mut world = storage::restore_day_for_timing(root, day)?;
    if player.index() >= world.players.len() { return Err("trace needs a valid player in a serial run".into()); }
    world.validate_invariants()?;
    world.trace_player = Some(player);
    world.run_until(SimTime(next));
    world.validate_invariants()?;
    if world.hash() != expected { return Err("trace does not reproduce the saved next day".into()); }
    let rows: Vec<_> = world.traces.iter().filter(|record| record.time == minute).map(|record| json!({
        "scoring": record.trace, "turn": record.turn, "report": record.report,
    })).collect();
    println!("{}", json!({"day": day, "minute": minute, "player": player, "validated_next_day": true,
        "next_day_hash": a2_sim::world::hex(&expected), "proposal_threshold": world.content.tuning.proposal_threshold, "rows": rows}));
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if !matches!(args.len(), 3 | 6) { return Err("usage: raid_funnel RUN_DIR DAY [--trace-player PLAYER MINUTE]".into()); }
    let root = Path::new(&args[1]);
    let day: u32 = args[2].parse().map_err(|_| "day must be a number")?;
    if args.len() == 6 {
        if args[3] != "--trace-player" { return Err("expected --trace-player PLAYER MINUTE".into()); }
        return trace_player(root, day, PlayerId(args[4].parse()?), SimTime(args[5].parse()?));
    }
    let world = storage::restore_day_for_timing(root, day)?;
    world.validate_invariants()?;
    let content = &world.content;
    let boss_floor: BTreeMap<u16, u8> = content.floors.iter().filter_map(|floor| floor.boss.map(|boss| (boss.0, floor.number))).collect();
    let boss_name: BTreeMap<u16, &str> = content.bosses.iter().map(|boss| (boss.id.0, boss.name.as_str())).collect();
    let boss_ask: BTreeMap<u16, (u16, u16)> = content.bosses.iter().map(|boss| (boss.id.0, (boss.raid_min_level, boss.raid_min_size))).collect();
    let boss_field: BTreeMap<u16, bool> = content.bosses.iter().map(|boss| (boss.id.0, boss.field)).collect();
    let name_of = |boss: &BossId| boss_name.get(&boss.0).copied().unwrap_or("unknown").to_string();
    let floor_of = |boss: &BossId| boss_floor.get(&boss.0).copied();
    let new_row = |boss: &BossId| json!({"boss": name_of(boss), "boss_id": boss.0, "field": boss_field.get(&boss.0).copied().unwrap_or(false), "ask_level": boss_ask.get(&boss.0).map(|(level, _)| level), "ask_size": boss_ask.get(&boss.0).map(|(_, size)| size), "announced": 0, "formed": 0, "attempts": 0, "cleared": 0, "calls": []});

    let mut visitors: BTreeMap<u16, std::collections::BTreeSet<u32>> = BTreeMap::new();
    let wanted: BTreeMap<u16, (&str, u8)> = content.locations.iter().filter(|place|{
        let floor=content.runtime.floor_of(place.id); floor>=18 && floor<=26 && place.safe
    }).map(|place|(place.id.0, (place.name.as_str(), content.runtime.floor_of(place.id)))).collect();
    let mut announced: Vec<Call> = Vec::new();
    let mut formed: Vec<Formed> = Vec::new();
    let mut attempts: Vec<(u32, BossId)> = Vec::new();
    let mut cleared: Vec<(u32, BossId)> = Vec::new();
    let mut left: BTreeMap<u32, usize> = BTreeMap::new();
    let mut refusals = BTreeMap::new();
    let mut cache: BTreeMap<u32, Option<BossId>> = BTreeMap::new();

    for event in world.chronicle.held(..) {
        let Some(name) = content.runtime.chronicle_name(event.kind) else { continue };
        match name {
            ChronicleName::RaidAnnounced => {
                let Some(commitment) = event.commitment else { continue };
                let Some(boss) = boss_of_commitment(&world, &mut cache, commitment) else { continue };
                let detail = world.standing.commitments.get(commitment.index()).map(|commitment| (
                    commitment.phase,
                    commitment.window.start,
                    commitment.obligations.len(),
                    commitment.obligations.iter().filter(|o| o.status == OStatus::Met).count(),
                    commitment.obligations.iter().filter(|o| matches!(o.status, OStatus::Broken(BreakReason::NoShow))).count(),
                    commitment.obligations.iter().filter(|o| o.status == OStatus::Pending).count(),
                ));
                let (phase, start, signed, met, noshow, pending) = match detail {
                    Some(d) => (Some(d.0), Some(d.1), d.2, d.3, d.4, d.5),
                    None => (None, None, 0, 0, 0, 0),
                };
                announced.push(Call { id: commitment.0, minute: event.time.0, boss, phase, start, signed, met, noshow, pending });
            }
            ChronicleName::RaidFormed => {
                let Some(commitment) = event.commitment else { continue };
                let Some(boss) = boss_of_commitment(&world, &mut cache, commitment) else { continue };
                formed.push(Formed { id: commitment.0, minute: event.time.0, boss, size: usize::try_from(event.value).unwrap_or(0) });
            }
            ChronicleName::BossAttempt => {
                let Ok(boss) = u16::try_from(event.value) else { continue };
                attempts.push((event.time.0, BossId(boss)));
            }
            ChronicleName::BossCleared => {
                let Ok(boss) = u16::try_from(event.value) else { continue };
                cleared.push((event.time.0, BossId(boss)));
            }
            ChronicleName::RaidLeft => {
                let Some(commitment) = event.commitment else { continue };
                *left.entry(commitment.0).or_default() += 1;
            }
            ChronicleName::CommitmentRefused => {
                let (Some(call), [_, applicant, ..]) = (event.commitment, event.actors.as_slice()) else { continue };
                if boss_of_commitment(&world, &mut cache, call).is_some() {
                    refusals.insert((call, *applicant), event.time.0);
                }
            }
            ChronicleName::TravelArrived => {
                if let Some(actor) = event.actors.first() {
                    if wanted.contains_key(&event.location.0) { visitors.entry(event.location.0).or_default().insert(actor.0); }
                }
            }
            _ => {}
        }
    }

    let mut floors: BTreeMap<u8, Value> = BTreeMap::new();
    let mut requests = BTreeMap::<_, Vec<_>>::new();
    for message in &world.standing.messages {
        if cache.get(&message.commitment.0).is_none_or(Option::is_none) { continue; }
        requests.entry(message.commitment).or_default().push(message);
    }
    for row in &announced {
        let floor = floor_of(&row.boss).unwrap_or(0);
        let entry = floors.entry(floor).or_insert_with(|| new_row(&row.boss));
        entry["announced"] = json!(entry["announced"].as_u64().unwrap_or(0) + 1);
        let call = world.standing.commitments.get(row.id as usize);
        let signup_requests: Vec<_> = requests.remove(&CommitmentId(row.id)).unwrap_or_default().into_iter().map(|message| {
            json!({
                "applicant": message.from,
                "minute": message.created.0,
                "refused_at": refusals.get(&(message.commitment, message.from)),
                "signed": call.as_ref().is_some_and(|call| call.obligations.iter().any(|o| o.who == message.from)),
                "read": message.read,
            })
        }).collect();
        entry["calls"].as_array_mut().unwrap().push(json!({
            "commitment": row.id,
            "minute": row.minute,
            "start": row.start.as_ref().map(|window| window.0),
            "phase": row.phase.as_ref().map(|phase| format!("{:?}", phase)),
            "organizer": call.as_ref().map(|call|call.created_by),
            "at": call.as_ref().and_then(|call| call.location).map(|at| content.locations[at.index()].name.as_str()),
            "obligations": row.signed,
            "met": row.met,
            "noshow": row.noshow,
            "pending": row.pending,
            "signup_requests": signup_requests,
        }));
    }
    for row in &formed {
        let floor = floor_of(&row.boss).unwrap_or(0);
        let entry = floors.entry(floor).or_insert_with(|| new_row(&row.boss));
        entry["formed"] = json!(entry["formed"].as_u64().unwrap_or(0) + 1);
        entry["calls"].as_array_mut().unwrap().push(json!({"formed": {"commitment": row.id, "minute": row.minute, "size": row.size}}));
    }
    for (_, boss) in &attempts {
        let floor = floor_of(boss).unwrap_or(0);
        let entry = floors.entry(floor).or_insert_with(|| new_row(boss));
        entry["attempts"] = json!(entry["attempts"].as_u64().unwrap_or(0) + 1);
    }
    for (_, boss) in &cleared {
        let floor = floor_of(boss).unwrap_or(0);
        let entry = floors.entry(floor).or_insert_with(|| new_row(boss));
        entry["cleared"] = json!(entry["cleared"].as_u64().unwrap_or(0) + 1);
    }

    // Where each floor's days went: the first call, muster and attempt of every boss, field bosses by the floor they stand on.
    let mut timeline: Vec<_> = content.bosses.iter().filter_map(|boss| {
        let first = |minutes: &mut dyn Iterator<Item = u32>| minutes.min();
        let call = first(&mut announced.iter().filter(|row| row.boss == boss.id).map(|row| row.minute))?;
        Some((content.runtime.floor_of(boss.location), !boss.field, json!({
            "floor": content.runtime.floor_of(boss.location), "boss": boss.name, "field": boss.field, "call": call,
            "calls": announced.iter().filter(|row| row.boss == boss.id).count(),
            "muster": first(&mut formed.iter().filter(|row| row.boss == boss.id).map(|row| row.minute)),
            "musters": formed.iter().filter(|row| row.boss == boss.id).count(),
            "attempt": first(&mut attempts.iter().filter(|row| row.1 == boss.id).map(|row| row.0)),
            "attempts": attempts.iter().filter(|row| row.1 == boss.id).count(),
            "clear": first(&mut cleared.iter().filter(|row| row.1 == boss.id).map(|row| row.0)),
        })))
    }).collect();
    timeline.sort_by_key(|(floor, lord, _)| (*floor, *lord));
    let timeline: Vec<_> = timeline.into_iter().map(|(_, _, row)| row).collect();

    // Who could go for the boss that stands: the living by level, and of those at its ask, who is where, who believes in it and who wants it.
    let standing = content.runtime.boss_order().iter().map(|id| &content.bosses[id.index()]).find(|boss| world.bosses[boss.id.index()].fallen.is_none());
    let mut levels: BTreeMap<u8, u32> = BTreeMap::new();
    for player in world.players.iter().filter(|player| player.is_alive()) { *levels.entry(player.body.level).or_default() += 1; }
    let front = standing.map(|boss| {
        let floor = content.runtime.floor_of(boss.location);
        let clear = |goal: &a2_protocol::GoalStatus| content.runtime.goal_name(goal.kind) == Some(a2_content::runtime::GoalName::ClearBoss);
        let mut count: BTreeMap<&str, u32> = BTreeMap::new();
        let mut careers: BTreeMap<&str, u32> = BTreeMap::new();
        for player in world.players.iter().filter(|player| player.is_alive() && u16::from(player.body.level) >= boss.raid_min_level) {
            let wants = player.mind.goals.iter().any(clear);
            let here = content.runtime.floor_of(player.body.location) == floor;
            let believes = a2_sim::agent::believed_standing_boss(&world.observe(player.id), content).is_some_and(|(held, _)| held == boss.id);
            for (name, holds) in [("ready", true), ("ready_on_floor", here), ("ready_wants", wants), ("ready_believes", believes), ("ready_wants_believes", wants && believes),
                ("ready_wants_believes_on_floor", wants && believes && here)] {
                if holds { *count.entry(name).or_default() += 1; }
            }
            *careers.entry(player.mind.career.map_or("none", |career| content.careers[career.index()].name.as_str())).or_default() += 1;
        }
        json!({"boss": boss.name, "floor": floor, "field": boss.field, "ask_level": boss.raid_min_level, "counts": count, "careers": careers})
    });

    let formed_at: BTreeMap<u32, usize> = formed.iter().map(|row| (row.id, row.size)).collect();
    let unmustered: Vec<Value> = announced
        .iter()
        .filter(|row| !formed_at.contains_key(&row.id))
        .map(|row| json!({
            "commitment": row.id,
            "minute": row.minute,
            "boss": name_of(&row.boss),
            "floor": floor_of(&row.boss),
            "ask_size": boss_ask.get(&row.boss.0).map(|(_, size)| size),
            "obligations": row.signed,
            "met": row.met,
            "noshow": row.noshow,
            "pending": row.pending,
            "phase": row.phase.as_ref().map(|phase| format!("{:?}", phase)),
        }))
        .collect();
    let mut sizes: Vec<usize> = formed.iter().map(|row| row.size).collect();
    sizes.sort_unstable();
    let size_summary = if sizes.is_empty() {
        json!({"count": 0})
    } else {
        json!({"count": sizes.len(), "min": sizes[0], "median": sizes[sizes.len() / 2], "max": sizes[sizes.len() - 1], "mean": (sizes.iter().sum::<usize>()) as f64 / sizes.len() as f64})
    };

    let traffic: Vec<Value> = wanted.iter().map(|(id, (name, floor))| json!({"location": name, "floor": floor, "distinct_arrivals": visitors.get(id).map(|set| set.len()).unwrap_or(0)})).collect();
    let report = json!({
        "day": day,
        "time": world.time.0,
        "run": args.get(1),
        "traffic": traffic,
        "totals": {
            "announced": announced.len(),
            "formed": formed.len(),
            "unmustered": unmustered.len(),
            "attempts": attempts.len(),
            "cleared": cleared.len(),
            "left": left.values().sum::<usize>(),
            "muster_rate_permille": if announced.is_empty() { 0 } else { (formed.len() as u64 * 1000) / announced.len() as u64 },
        },
        "front": front,
        "levels": levels,
        "timeline": timeline,
        "size": size_summary,
        "floors": floors,
        "unmustered": unmustered,
    });
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
