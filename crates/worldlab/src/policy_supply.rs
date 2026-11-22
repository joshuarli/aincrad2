use std::{collections::BTreeMap, fs, path::Path};

use a2_base::{ids::LocationId, time::MINUTES_PER_DAY};
use a2_content::runtime::ChronicleName;
use a2_protocol::Action;
use a2_sim::{World, state::Life, tuning_trace::TuningEvent, world::hex};
use serde_json::{Value, json};

use crate::{Result, storage, tuning};

fn band(level: u16, gate: u16) -> usize {
    usize::from(gate.saturating_sub(level).min(4))
}

fn action_class(action: Option<&Action>) -> &'static str {
    match action {
        Some(Action::Travel { .. }) => "travel",
        Some(Action::Rest { .. } | Action::RestToHeal { .. } | Action::Treat { .. }) => "recovery",
        Some(Action::Hunt { .. }) => "grinding",
        Some(Action::Explore | Action::FightBoss | Action::BattleMove { .. }) => "exploration-or-battle",
        Some(Action::Wait { .. } | Action::HangOut { .. }) | None => "idle-or-social",
        _ => "private-work-or-leisure",
    }
}

struct Episode {
    from: u32,
    until: u32,
    action: Action,
}

struct History {
    initial_level: u8,
    initial_location: LocationId,
    levels: Vec<(u32, u8, u8)>,
    arrivals: Vec<(u32, LocationId)>,
    episodes: Vec<Episode>,
}

impl History {
    fn level_at(&self, minute: u32) -> u8 {
        let count = self.levels.partition_point(|&(at, _, _)| at <= minute);
        count.checked_sub(1).map_or(self.initial_level, |i| self.levels[i].2)
    }

    fn episode_at(&self, minute: u32) -> Option<&Episode> {
        let count = self.episodes.partition_point(|e| e.from <= minute);
        count.checked_sub(1).map(|i| &self.episodes[i]).filter(|e| minute < e.until)
    }

    fn location_at(&self, minute: u32) -> LocationId {
        let count = self.arrivals.partition_point(|&(at, _)| at <= minute);
        count.checked_sub(1).map_or(self.initial_location, |i| self.arrivals[i].1)
    }
}

fn histories(root: &Path, meta: &storage::RunMeta, world: &World, gate: u16, start: u32, end: u32) -> Result<BTreeMap<usize, History>> {
    let mut people: BTreeMap<_, History> = world.players.iter().filter(|p| band(u16::from(p.body.level), gate) < 4)
        .map(|p| (p.id.index(), History {initial_level:p.body.level,initial_location:p.body.location,
            levels:Vec::new(),arrivals:Vec::new(),episodes:Vec::new()})).collect();
    let (header, _) = tuning::read_samples(root, meta, world, |events| {
        for event in events {
            match event {
                TuningEvent::XpGain { time, player, level_before, level_after, .. } if level_before != level_after => {
                    if let Some(history) = people.get_mut(&player.index()) {
                        history.levels.push((time.0, level_before, level_after));
                    }
                }
                TuningEvent::Episode { player, observed_from, end: until, action, .. }
                    if observed_from < until && until.0 > start && observed_from.0 <= end => {
                    if let Some(history) = people.get_mut(&player.index()) {
                        history.episodes.push(Episode {from:observed_from.0,until:until.0,action});
                    }
                }
                _ => {}
            }
        }
    })?.ok_or("retained supply requires a complete tuning trace")?;
    if header.initial_minute > start { return Err("retained tuning trace starts after floor 20 opened".into()); }
    let arrivals = world.content.runtime.chronicle(ChronicleName::TravelArrived).ok_or("travel arrival receipt missing")?;
    for event in world.chronicle.iter().filter(|e| e.kind == arrivals && e.time.0 >= header.initial_minute) {
        for player in &event.actors {
            if let Some(history) = people.get_mut(&player.index()) {
                history.arrivals.push((event.time.0, event.location));
            }
        }
    }
    for (&id, history) in &mut people {
        history.initial_level = header.players[id].level;
        history.initial_location = header.players[id].location;
        history.levels.sort_by_key(|&(at, _, _)| at);
        history.episodes.sort_by_key(|e| e.from);
        let mut last = history.initial_level;
        for &(_, before, after) in &history.levels {
            if before != last || after <= before { return Err("retained XP trace has a level gap".into()); }
            last = after;
        }
        if last != world.players[id].body.level || history.location_at(world.time.0) != world.players[id].body.location ||
            history.episodes.windows(2).any(|es| es[0].until > es[1].from) {
            return Err("retained supply history has inconsistent levels, locations or overlapping activities".into());
        }
    }
    Ok(people)
}

fn day_row(world: &World, histories: &BTreeMap<usize, History>, minute: u32, gate: u16, frontier: u8) -> Value {
    let mut live = [0; 4];
    let mut on_frontier = [0; 4];
    let mut unknown_activity = [0; 4];
    let mut people = Vec::new();
    for (&id, history) in histories {
        let p = &world.players[id];
        if matches!(p.life, Life::Dead { at, .. } if at.0 <= minute) { continue; }
        let level = history.level_at(minute);
        let b = band(u16::from(level), gate);
        if b == 4 { continue; }
        live[b] += 1;
        let episode = history.episode_at(minute);
        let location = history.location_at(minute);
        let floor = world.content.runtime.floor_of(location);
        on_frontier[b] += usize::from(floor == frontier);
        unknown_activity[b] += usize::from(episode.is_none());
        let destination = episode.and_then(|e| match e.action {
            Action::Travel { to } => Some(world.content.runtime.floor_of(to)),
            _ => None,
        });
        people.push(json!([p.id,level,floor,location,episode.map(|e|action_class(Some(&e.action))),destination]));
    }
    json!({"minute":minute,"day":minute/MINUTES_PER_DAY,"frontier":frontier,"world_live":live,
        "on_frontier":on_frontier,"unknown_activity":unknown_activity,"people":people})
}

fn point(world: &World, gate: u16, frontier: u8) -> Value {
    let mut people = Vec::new();
    let mut live = [0; 4];
    let mut on_frontier = [0; 4];
    let mut settled_frontier = [0; 4];
    let mut dead = [0; 4];
    for p in &world.players {
        let b = band(u16::from(p.body.level), gate);
        if b == 4 { continue; }
        if !p.is_alive() { dead[b] += 1; continue; }
        live[b] += 1;
        let floor = world.content.runtime.floor_of(p.body.location);
        let action = p.activity.as_ref().map(|a| &a.action);
        let destination_floor = match action {
            Some(Action::Travel { to }) => Some(world.content.runtime.floor_of(*to)),
            _ => None,
        };
        if floor == frontier {
            on_frontier[b] += 1;
            settled_frontier[b] += usize::from(destination_floor.is_none());
        }
        let method = p.mind.intention.as_ref().map(|i| world.content.methods[i.method.index()].name.as_str());
        let injured = p.fighting.injuries.iter().any(|i| i.mends.is_none_or(|until| until > world.time));
        people.push(json!([p.id, p.body.level, p.body.xp, floor, p.body.location, action_class(action), action,
            method, destination_floor, injured]));
    }
    json!({"minute":world.time,"frontier":frontier,"live":live,"on_frontier":on_frontier,
        "settled_frontier":settled_frontier,"dead":dead,"people":people})
}

pub(super) fn run(root: &Path) -> Result<()> {
    let meta = storage::retained_meta(root)?;
    let start = meta.floors.iter().find(|f| f.floor == 19).ok_or("run never reached floor 20")?.minute;
    let clear = meta.floors.iter().find(|f| f.floor == 22).map(|f| f.minute);
    let mut paths = BTreeMap::new();
    for entry in fs::read_dir(root.join("snapshots"))? {
        let entry = entry?;
        let Some(day) = entry.file_name().to_str().and_then(|name| name.strip_prefix('d')?.strip_suffix(".bin")?.parse::<u32>().ok()) else { continue; };
        let Some(minute) = day.checked_mul(MINUTES_PER_DAY) else { continue; };
        if minute >= start && clear.is_none_or(|end| minute < end) { paths.insert(entry.path(), (minute, None)); }
    }
    for f in meta.floors.iter().filter(|f| (19..=21).contains(&f.floor)) {
        paths.insert(storage::floor_path(root, f.floor), (f.minute, Some(f.hash.as_str())));
    }
    let final_path = root.join("snapshots/final.bin");
    let checkpoints: Vec<_> = paths.keys().cloned().chain([final_path.clone()]).collect();
    let frontier = |minute| meta.floors.iter().filter(|f| f.minute <= minute).map(|f| f.floor).max().unwrap_or(0) + 1;
    let (mut daily, mut deaths, mut threshold) = (Vec::new(), Vec::new(), 0);
    let mut points: Vec<_> = storage::read_retained_checkpoints(root, &checkpoints, |path, world| {
        if world.seed != meta.seed || world.players.len() != meta.players as usize ||
            hex(&world.content_fp) != meta.content_fingerprint || hex(&world.battle_fp) != meta.battle_fingerprint {
            return Err("supply checkpoint does not match run metadata".into());
        }
        let boss = world.content.floors.iter().find(|f| f.number == 22).and_then(|f| f.boss).ok_or("floor 22 boss missing")?;
        let gate = world.content.bosses[boss.index()].raid_min_level;
        threshold = gate;
        if path != final_path {
            let (minute, hash) = paths[path];
            if world.time.0 != minute || hash.is_some_and(|expected| hex(&world.hash()) != expected) {
                return Err("retained supply checkpoint time or floor hash differs".into());
            }
            return Ok(Some(point(world, gate, frontier(minute))));
        }
        if hex(&world.hash()) != meta.final_hash { return Err("retained final world hash differs".into()); }
        let end = clear.map_or(world.time.0, |clear| clear - 1);
        let histories = histories(root, &meta, world, gate, start, end)?;
        for day in start.div_ceil(MINUTES_PER_DAY)..=end / MINUTES_PER_DAY {
            let minute = day * MINUTES_PER_DAY;
            daily.push(day_row(world, &histories, minute, gate, frontier(minute)));
        }
        for p in &world.players {
            if let Life::Dead { at, .. } = p.life && (start..=end).contains(&at.0) && band(u16::from(p.body.level), gate) < 4 {
                deaths.push(json!([p.id, at, p.body.level]));
            }
        }
        Ok(clear.is_none().then(|| point(world, gate, frontier(world.time.0))))
    })?.into_iter().flatten().collect();
    points.sort_by_key(|row| row["minute"].as_u64());
    println!("{}", json!({"seed":meta.seed,"saved_executable":meta.code,"gate":threshold,"start_minute":start,"clear_minute":clear,
        "bands":["qualified","one-short","two-short","three-short"],
        "person_columns":["player","level","xp","body_floor","body_location","activity_category","activity","held_method","travel_destination_floor","has_current_injury"],
        "death_columns":["player","minute","level"],
        "daily_person_columns":["player","level","body_floor","body_location","activity_category","travel_destination_floor"],
        "scope":"Midnight levels and body locations reconstructed from initial state, XP, death and travel arrivals; intervals of timed activity from the tuning trace. A missing interval is unknown activity, not an inferred plan. Body location may be the origin of a trip. Points give restored current injury and held plan.",
        "daily":daily,"points":points,"deaths_in_window":deaths}));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn daily_supply_uses_level_at_boundary_and_does_not_extend_a_finished_episode() {
        let history = History {initial_level:24,initial_location:LocationId(0),levels:vec![(1440,24,25)],arrivals:vec![(1440,LocationId(1))],episodes:vec![
            Episode {from:1400,until:1440,action:Action::Hunt {hours:1}},
            Episode {from:1441,until:1460,action:Action::RestToHeal {hours:1}},
        ]};
        assert_eq!(band(u16::from(history.level_at(1439)),25),1);
        assert_eq!(band(u16::from(history.level_at(1440)),25),0);
        assert_eq!(history.episode_at(1439).map(|e| action_class(Some(&e.action))),Some("grinding"));
        assert!(history.episode_at(1440).is_none());
        assert_eq!(history.location_at(1439),LocationId(0));
        assert_eq!(history.location_at(1440),LocationId(1));
        assert_eq!(history.episode_at(1441).map(|e| action_class(Some(&e.action))),Some("recovery"));
    }
}
