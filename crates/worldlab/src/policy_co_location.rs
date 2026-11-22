use std::{collections::{BTreeMap, BTreeSet}, fs, path::Path};

use a2_base::ids::{BossId, LocationId, PlayerId};
use a2_base::time::MINUTES_PER_DAY;
use a2_content::{FloorDef, runtime::{CareerName, ChronicleName}};
use a2_protocol::{Action, Proposal};
use a2_sim::{World, state::{CPhase, Player}};
use serde_json::{Value, json};

use crate::{Result, storage};

fn settled(player: &Player) -> bool {
    player.is_alive() && !player.activity.as_ref().is_some_and(|active| matches!(active.action, Action::Travel { .. }))
}

fn company<'a>(organizer: &Player, eligible: &'a [&Player]) -> impl Iterator<Item = &'a Player> {
    let at = organizer.body.location;
    let (present, caller) = (settled(organizer), organizer.id);
    eligible.iter().copied().filter(move |p| present && p.id != caller && p.body.location == at && settled(p))
}

fn occupation_census(world: &World, floor: &FloorDef) -> Vec<Value> {
    let content = &world.content;
    let frontliner = content.runtime.career(CareerName::Frontliner);
    let join = content.methods.iter().find(|method| method.name == "join-raid" && !content.is_retired(method.id)).map(|method| method.id);
    let mut views = BTreeMap::new();
    world.standing.commitments.iter().filter_map(|call| {
        let Proposal::RaidSignup { boss } = call.proposal else { return None; };
        if call.phase != CPhase::Open || call.created > world.time || world.time >= call.window.start ||
            content.runtime.floor_of(content.bosses[boss.index()].location) != floor.number { return None; }
        let entry = super::Call {
            id: call.id, boss, caller: call.created_by, location: call.location?,
            opened: call.created, meeting: call.window.clone(), duties: Vec::new(), requests: Vec::new(),
            formed: None, active_at_end: None, attempt: None, muster: None,
        };
        let ask = content.bosses[boss.index()].raid_min_level;
        let players = world.players.iter().filter(|player| player.id != entry.caller && player.is_alive() &&
            content.runtime.floor_of(player.body.location) == floor.number && u16::from(player.body.level) >= ask)
            .map(|player| {
                let view = views.entry(player.id).or_insert_with(|| world.observe(player.id));
                let method = join.is_some_and(|id| view.mind.goals.iter().any(|goal|
                    !content.is_retired(goal.kind) && content.goals[goal.kind.index()].methods.contains(&id)));
                json!({"player":player.id,"career":view.mind.career,
                    "frontliner":frontliner.is_some() && view.mind.career == frontliner,"join_method_goal":method,
                    "held_meeting":super::knows_call(view,content,&entry),"contact":super::contact(view,&entry),
                    "signed":super::signed(view,&entry),"settled":settled(player),"grouped":view.me.raid.is_some()})
            }).collect::<Vec<_>>();
        Some(json!({"call":call.id,"boss":boss,"caller":call.created_by,"ask":ask,"qualified_prospects":players}))
    }).collect()
}

pub(super) fn floor_row(world: &World, floor: &FloorDef, boss: BossId) -> Value {
    let content = &world.content;
    let asked = content.bosses[boss.index()].raid_min_level;
    let eligible: Vec<_> = world.players.iter().filter(|p| p.is_alive() && u16::from(p.body.level) >= asked).collect();
    let mut counts = BTreeMap::<LocationId, [usize; 2]>::new();
    let mut qualified_by_career = BTreeMap::<_, usize>::new();
    let mut injured = 0;
    for p in &eligible {
        let count = counts.entry(p.body.location).or_default();
        count[0] += 1;
        count[1] += usize::from(settled(p));
        if content.runtime.floor_of(p.body.location) == floor.number {
            let career = p.mind.career.and_then(|id| content.careers.get(id.index()))
                .map_or("unassigned", |career| career.name.as_str());
            *qualified_by_career.entry(career).or_default() += 1;
            injured += usize::from(p.fighting.injuries.iter().any(|injury| injury.mends.is_none_or(|until| until > world.time)));
        }
    }
    let hubs: Vec<_> = floor.locations.iter().filter_map(|&id| {
        let location = &content.locations[id.index()];
        (location.safe && !content.is_retired(id))
            .then(|| (id, &location.name, counts.get(&id).copied().unwrap_or_default()))
    }).collect();
    let mut co_present = BTreeSet::new();
    let mut mutual = BTreeSet::new();
    let calls: Vec<_> = world.standing.commitments.iter().filter_map(|call| {
        if call.phase != CPhase::Open || call.created > world.time || world.time >= call.window.start ||
            call.proposal != (Proposal::RaidSignup { boss }) { return None; }
        let organizer = &world.players[call.created_by.index()];
        let people: Vec<_> = company(organizer, &eligible).filter(|p| content.runtime.floor_of(p.body.location) == floor.number)
            .map(|p| p.id).collect();
        let seen = |who: PlayerId| world.observe(who).here.players.into_iter().map(|p| p.player).collect::<BTreeSet<_>>();
        let reciprocal: Vec<_> = if people.is_empty() { Vec::new() } else {
            let caller_sees = seen(organizer.id);
            people.iter().copied().filter(|p| caller_sees.contains(p) && seen(*p).contains(&organizer.id)).collect()
        };
        co_present.extend(people.iter().copied());
        mutual.extend(reciprocal.iter().copied());
        Some(json!({"call":call.id,"caller":organizer.id,"caller_location":organizer.body.location,
            "meeting_hub":call.location,"open":call.created,"meeting_start":call.window.start,
            "present":people,"mutual":reciprocal}))
    }).collect();
    json!({"floor":floor.number,"boss":boss,"level_asked":asked,
        "floor_count":floor.locations.iter().map(|id| counts.get(id).map_or(0, |n| n[0])).sum::<usize>(),
        "floor_settled":floor.locations.iter().map(|id| counts.get(id).map_or(0, |n| n[1])).sum::<usize>(),
        "qualified_by_career":qualified_by_career,"qualified_injured":injured,
        "world_count":eligible.len(),"hubs":hubs,"co_present_people":co_present.len(),"mutual_people":mutual.len(),"calls":calls,
        "occupation_census":occupation_census(world,floor)})
}

fn snapshot(label: &str, world: &World) -> Value {
    let frontier = world.content.floors.iter().find(|floor| floor.boss.is_some_and(|b| world.bosses[b.index()].fallen.is_none()))
        .map(|floor| floor.number);
    let floors: Vec<_> = world.content.floors.iter().filter(|f| Some(f.number) == frontier && (20..=22).contains(&f.number))
        .filter_map(|floor| floor.boss.map(|boss| floor_row(world, floor, boss))).collect();
    json!({"checkpoint":label,"minute":world.time,"calendar_day":world.time.day(),"frontier":frontier,"floors":floors})
}

pub(super) fn run(root: &Path) -> Result<()> {
    let meta = storage::retained_meta(root)?;
    let from = meta.floors.iter().find(|floor| floor.floor == 19).ok_or("run never reached floor 20")?.minute;
    let until = meta.floors.iter().find(|floor| floor.floor == 22).map_or(u32::MAX, |floor| floor.minute);
    let mut checkpoints: Vec<_> = fs::read_dir(root.join("snapshots"))?.collect::<std::io::Result<Vec<_>>>()?.into_iter()
        .filter_map(|entry| {
            let day: u32 = entry.file_name().to_str()?.strip_prefix('d')?.strip_suffix(".bin")?.parse().ok()?;
            let minute = day.checked_mul(MINUTES_PER_DAY)?;
            (from..=until).contains(&minute).then(|| (minute, entry.path(), format!("day:{day}")))
        }).collect();
    checkpoints.extend(meta.floors.iter().filter(|floor| (19..=21).contains(&floor.floor)).map(|floor|
        (floor.minute, storage::floor_path(root, floor.floor), format!("floor:{}", floor.floor))));
    checkpoints.sort_by_key(|row| row.0);
    let final_path = root.join("snapshots/final.bin");
    let paths: Vec<_> = checkpoints.iter().map(|(_, path, _)| path.clone()).chain([final_path.clone()]).collect();
    let mut events = Vec::new();
    let mut final_minute = None;
    let mut index = 0;
    let snapshots = storage::read_retained_checkpoints(root, &paths, |path, world| {
        if world.seed != meta.seed || world.players.len() != meta.players as usize ||
            a2_sim::world::hex(&world.content_fp) != meta.content_fingerprint ||
            a2_sim::world::hex(&world.battle_fp) != meta.battle_fingerprint {
            return Err("retained checkpoint does not match run metadata".into());
        }
        if path == final_path {
            if a2_sim::world::hex(&world.hash()) != meta.final_hash { return Err("retained final world hash differs".into()); }
            final_minute = Some(world.time.0);
            events = outcomes(world);
            return Ok(None);
        }
        let (minute, _, label) = &checkpoints[index];
        index += 1;
        if world.time.0 != *minute { return Err("retained checkpoint time differs".into()); }
        Ok(Some(snapshot(label, world)))
    })?;
    let clears: BTreeMap<_, _> = meta.floors.iter().filter(|f| (20..=22).contains(&f.floor))
        .map(|f| (f.floor, f.minute)).collect();
    println!("{}", json!({"seed":meta.seed,"saved_executable":meta.code,"final_hash":meta.final_hash,
        "final_minute":final_minute,"floor_clears":clears,
        "scope":"retained instants only; hub counts are [level eligible at body location, settled eligible]; mutual is physical presence and both same-instant observation company lists, not an observed mutual wake",
        "snapshots":snapshots.into_iter().flatten().collect::<Vec<_>>(),"events":events}));
    Ok(())
}

fn outcomes(world: &World) -> Vec<Value> {
    world.chronicle.held(..).filter_map(|event| {
        let (stage, boss) = match world.content.runtime.chronicle_name(event.kind) {
            Some(ChronicleName::RaidFormed) => {
                let call = world.standing.commitments.get(event.commitment?.index())?;
                let Proposal::RaidSignup { boss } = call.proposal else { return None; };
                ("muster", boss)
            }
            Some(ChronicleName::BossAttempt) => ("attempt", BossId(u16::try_from(event.value).ok()?)),
            _ => return None,
        };
        let floor = world.content.floors.iter().find(|f| f.boss == Some(boss) && (20..=22).contains(&f.number))?;
        Some(json!({"event":event.id,"stage":stage,"floor":floor.number,"minute":event.time,"calendar_day":event.time.day(),
            "location":event.location,"actors":event.actors,"call":event.commitment}))
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::{SimTime, ids::CommitmentId};
    use a2_protocol::Window;
    use a2_sim::state::Commitment;

    #[test]
    fn co_location_counts_only_eligible_company_of_live_calls() {
        let mut content = crate::test_support::content().clone();
        content.population.count = 4;
        let floor = content.floors[0].clone();
        let boss = floor.boss.unwrap();
        let town = floor.locations.iter().copied().find(|id| content.locations[id.index()].safe).unwrap();
        let away = floor.locations.iter().copied().find(|id| *id != town).unwrap();
        let mut world = World::new(&content, &a2_battle::BattlePack::default(), 1);
        let ask = content.bosses[boss.index()].raid_min_level as u8;
        for player in &mut world.players {
            player.body.location = if player.id == PlayerId(3) { away } else { town };
            player.body.level = if player.id == PlayerId(2) { ask - 1 } else { ask };
        }
        world.standing.commitments.push(Commitment {id:CommitmentId(0), receipt:None, created:SimTime(0),
            created_by:PlayerId(0), recipient:PlayerId(0), proposal:Proposal::RaidSignup {boss},
            window:Window {start:SimTime(120), end:SimTime(480)}, location:Some(town),
            obligations:Vec::new(), phase:CPhase::Open, via:None});
        let before = floor_row(&world, &floor, boss);
        assert_eq!(before["floor_count"], 3);
        assert_eq!(before["qualified_by_career"], json!({"unassigned": 3}));
        assert_eq!(before["qualified_injured"], 0);
        assert_eq!(before["calls"][0]["present"], json!([1]));
        assert_eq!(before["calls"][0]["mutual"], json!([1]));
        let qualified = before["occupation_census"][0]["qualified_prospects"].as_array().unwrap();
        assert_eq!(qualified.iter().map(|row| row["player"].as_u64().unwrap()).collect::<Vec<_>>(), [1,3]);
        assert!(qualified.iter().all(|row| row["frontliner"] == false && row["join_method_goal"] == false));
        world.time = SimTime(120);
        assert_eq!(floor_row(&world, &floor, boss)["calls"], json!([]));
        assert_eq!(floor_row(&world, &floor, boss)["occupation_census"], json!([]));
    }
}
