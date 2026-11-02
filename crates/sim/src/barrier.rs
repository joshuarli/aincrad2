use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::world::World;

/// What a serial run's company units wrote: for each `World` field, how many units changed it,
/// and how many people outside the acting company a unit changed.
#[derive(Clone, Debug, Default)]
pub struct Census {
    pub units: u64,
    pub fields: BTreeMap<&'static str, u64>,
    pub units_writing_outsiders: u64,
    pub outsiders_written: u64,
    pub units_changing_company: u64,
    pub outsider_fields: BTreeMap<&'static str, u64>,
}

thread_local! {
    static CENSUS: RefCell<Option<Census>> = const { RefCell::new(None) };
}

/// Runs `operation` with every company unit compared against a copy of the world taken before it.
pub fn take_census<R>(operation: impl FnOnce() -> R) -> (R, Census) {
    CENSUS.with(|cell| {
        let mut slot = cell.borrow_mut();
        assert!(slot.is_none(), "censuses cannot nest");
        *slot = Some(Census::default());
    });
    let result = operation();
    let census = CENSUS.with(|cell| cell.borrow_mut().take().expect("the census is still installed"));
    (result, census)
}

pub(crate) struct Before {world: Box<World>, members: Vec<u32>, company: a2_base::ids::PlayerId}

pub(crate) fn before(world: &World, actor: a2_base::ids::PlayerId) -> Option<Before> {
    CENSUS.with(|cell| cell.borrow().is_some()).then(|| Before {world: Box::new(world.clone()), members: world.company_members(actor), company: world.acting_company(actor)})
}

pub(crate) fn after(before: Option<Before>, world: &World) {
    let Some(Before {world: before, members, company}) = before else { return };
    let changed = changed_fields(&before, world);
    let written: Vec<(&crate::state::Player, &crate::state::Player)> = before.players.as_slice().iter().zip(world.players.as_slice()).enumerate()
        .filter(|(index, (was, is))| was != is && !members.contains(&u32::try_from(*index).expect("ids fit")))
        .map(|(_, pair)| pair).collect();
    let outsiders = written.len() as u64;
    let outsider_fields: Vec<&'static str> = written.iter().flat_map(|(was, is)| changed_player_fields(was, is)).collect();
    let moved = members.iter().any(|member| world.acting_company(a2_base::ids::PlayerId(*member)) != company);
    CENSUS.with(|cell| {
        let mut slot = cell.borrow_mut();
        let census = slot.as_mut().expect("a census is installed");
        census.units += 1;
        for field in changed { *census.fields.entry(field).or_default() += 1; }
        if outsiders > 0 { census.units_writing_outsiders += 1; census.outsiders_written += outsiders; }
        if moved { census.units_changing_company += 1; }
        for field in outsider_fields { *census.outsider_fields.entry(field).or_default() += 1; }
    });
}

macro_rules! changed {
    ($kind:path; $before:ident, $after:ident; $($field:ident),* $(,)?) => {{
        let $kind {$($field: _),*} = $before;
        let mut changed = Vec::new();
        $(if $before.$field != $after.$field { changed.push(stringify!($field)); })*
        changed
    }};
}

fn changed_fields(before: &World, after: &World) -> Vec<&'static str> {
    changed!(World; before, after;
        battle_snapshots, encounter_reads, work, active_encounters, live_episodes, episode_transitions, lifecycle_capture,
        live_encounters, battle_tick_millis, scheduler_minute, scheduler_decided, scheduler_watched, wallet_debits,
        external_consent, encounter_owners, encounter_boundaries, crimes, violence, moments, seed, content_fp, battle_fp,
        time, seq, groups, players, items, parties, raids, standing, marriages, locations, bosses, floors, market, queue,
        chronicle, chronicle_keeping, services, registries, fame_totals, fame_days, fame_start_days, goal_events,
        career_events, wedding_events, fights, fight_count, expeditions, expedition_count, told, outings, propagation,
        storylet_cooldowns, ended, input_log, pending, pending_battle, battle_inputs, decision_queue, next_episode,
        money_initial, money_sources, money_sinks, tallies, ledger, tuning_trace, decision_scratch, live_commitments,
        chartered, guild_deed_totals, presence, wanted_board, episode_company, pending_wakes, replay_checks,
        waiting_parties, combat_metrics, misinformation_metrics, waters, game, chests, batches, dwellings, taverns,
        weather, apprenticeships, songs, weather_history, weather_day, traps, rooms, first_made, made_best, lots, garden,
        cook_offs, patronage, trace_player, traced, traces, content, battle, telling, links,
    )
}

fn changed_player_fields(before: &crate::state::Player, after: &crate::state::Player) -> Vec<&'static str> {
    changed!(crate::state::Player; before, after;
        id, name, gender, controller, life, body, activity, wake_gen, group, party, raid, settling, expedition, wallet, policy,
        inventory, unique_items, weapon, armor, slots, proficiency, traits, base_traits, trait_drift, pending_drift, drift_week,
        drift_week_day, wealth_loss_active, knowledge_sales, renown, romance, beliefs, incidents, impressions, relations,
        standing, quests, completed_quests, map, explored_locations, rewarded_discoveries, failures, last_inn, episode_damage,
        episode_remedies, whimsy, fighting, nerve, mind, last_outcome, cognition, wealth_history, last_review_day, conditions,
        habits, sheet, making, larder, home, apothecary, medicine, counter, days, scene,
    )
}
