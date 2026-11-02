use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::world::World;

macro_rules! world_fields {
    ($callback:ident!($($head:tt)*)) => { $callback!($($head)*
        continuations, company_work, battle_snapshots, encounter_reads, work, active_encounters, live_episodes, episode_transitions, lifecycle_capture,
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
    ) };
}

macro_rules! changed {
    ($kind:path; $before:ident, $after:ident; $($field:ident),* $(,)?) => {{
        let $kind {$($field: _),*} = $before;
        let mut changed = Vec::new();
        $(if $before.$field != $after.$field { changed.push(stringify!($field)); })*
        changed
    }};
}

macro_rules! clone_times {
    ($world:ident, $times:ident; $($field:ident),* $(,)?) => {{
        $(let started = std::time::Instant::now(); let copy = $world.$field.clone(); let took = started.elapsed(); let _ = std::hint::black_box(copy);
        *$times.entry(stringify!($field)).or_default() += u64::try_from(took.as_nanos()).expect("a clone's time fits");)*
    }};
}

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
    pub rehearsal: Rehearsal,
}
/// Each company unit run first on a company's copy of the world, then on the world itself.
#[derive(Clone, Debug, Default)]
pub struct Rehearsal {
    pub units: u64,
    pub copy_nanos: u64,
    pub copied_run_nanos: u64,
    pub run_nanos: u64,
    /// What cloning each field whole took, summed over the units.
    pub clone_nanos: BTreeMap<&'static str, u64>,
    /// The fields a copy ended with other than the world did, by how many units.
    pub differed: BTreeMap<&'static str, u64>,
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

pub(crate) struct Before {world: Box<World>, members: Vec<u32>, company: a2_base::ids::PlayerId, rehearsed: Option<Rehearsed>}
struct Rehearsed {world: Box<World>, copy: std::time::Duration, run: std::time::Duration, started: std::time::Instant}

pub(crate) fn before(world: &mut World, actor: a2_base::ids::PlayerId, rehearse: Option<&dyn Fn(&mut World)>) -> Option<Before> {
    if !CENSUS.with(|cell| cell.borrow().is_some()) { return None; }
    let rehearsed = rehearse.map(|unit| {
        let started = std::time::Instant::now();
        let mut copy = world.company_copy();
        let copied = started.elapsed();
        unit(&mut copy);
        let run = started.elapsed() - copied;
        let world_after = detached(copy);
        world.settle_copies();
        Rehearsed {world: Box::new(world_after), copy: copied, run, started: std::time::Instant::now()}
    });
    if rehearsed.is_some() { CENSUS.with(|cell| { let mut slot = cell.borrow_mut(); let times = &mut slot.as_mut().expect("a census is installed").rehearsal.clone_nanos; world_fields!(clone_times!(world, times;)); }); }
    let snapshot = Box::new(world.clone());
    let mut rehearsed = rehearsed;
    if let Some(rehearsed) = &mut rehearsed { rehearsed.started = std::time::Instant::now(); }
    Some(Before {world: snapshot, members: world.company_members(actor), company: world.acting_company(actor), rehearsed})
}

fn detached(mut copy: World) -> World {
    macro_rules! own { ($($field:ident),*) => { $(copy.$field = copy.$field.iter().cloned().collect();)* } }
    own!(continuations, players, wallet_debits, external_consent, encounter_owners, fame_totals, fame_days, fame_start_days, goal_events, career_events);
    copy.chronicle = copy.chronicle.detached();
    copy.queue = copy.queue.iter().map(|(due, event)| (*due, event.clone())).collect();
    copy.services = copy.services.detached();
    copy
}

pub(crate) fn after(before: Option<Before>, world: &World) {
    let Some(Before {world: before, members, company, rehearsed}) = before else { return };
    let rehearsal = rehearsed.map(|rehearsed| {
        let real = rehearsed.started.elapsed();
        (changed_fields(&rehearsed.world, world), rehearsed.copy, rehearsed.run, real)
    });
    let changed = changed_fields(&before, world);
    let written: Vec<(&crate::state::Player, &crate::state::Player)> = before.players.iter().zip(world.players.iter()).enumerate()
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
        if let Some((differed, copy, run, real)) = rehearsal {
            let nanos = |time: std::time::Duration| u64::try_from(time.as_nanos()).expect("a unit's time fits");
            let rehearsal = &mut census.rehearsal;
            rehearsal.units += 1;
            rehearsal.copy_nanos += nanos(copy);
            rehearsal.copied_run_nanos += nanos(run);
            rehearsal.run_nanos += nanos(real);
            for field in differed { *rehearsal.differed.entry(field).or_default() += 1; }
        }
    });
}

fn changed_fields(before: &World, after: &World) -> Vec<&'static str> {
    world_fields!(changed!(World; before, after;))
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
