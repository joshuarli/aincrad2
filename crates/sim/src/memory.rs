//! Resident allocation accounting for the simulation's memory gate.

use std::collections::{BTreeMap, BTreeSet};
use std::mem::{align_of, size_of};
use a2_content::Content;
use a2_protocol::{Action, ActionOutcome, Act, BoundStep, Bundle, Proposal, Reason, ReasonRef, Turn};
use crate::state::{Duty, Player};
use crate::World;

#[cfg(feature = "memory-audit")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemoryAudit { pub peak_bytes: u64, pub checkpoints: u64 }

#[cfg(feature = "memory-audit")]
std::thread_local! {
    static AUDIT: std::cell::Cell<Option<MemoryAudit>> = const { std::cell::Cell::new(None) };
}

/// Observe simulation-owned state on the calling thread without entering saved state.
/// Resolver hooks capture before every possible allocation-bound decrease, and at
/// initial/final boundaries. Between those points the bound cannot decrease, so its
/// peak is covered even inside a resolver. Direct caller mutations need their own
/// captures. This measures allocation requests, with the same exclusions as the bound.
#[cfg(feature = "memory-audit")]
pub fn audit<T>(operation: impl FnOnce() -> T) -> (T, MemoryAudit) {
    struct Scope;
    impl Drop for Scope { fn drop(&mut self) { AUDIT.set(None); } }
    assert!(AUDIT.get().is_none(), "memory audits cannot nest");
    AUDIT.set(Some(MemoryAudit::default()));
    let scope = Scope;
    let result = operation();
    let report = AUDIT.get().expect("memory audit remains active");
    drop(scope);
    (result, report)
}

/// Capture immediately before a release or replacement, after preceding growth.
/// Each iteration needs a capture when a loop can release nested allocations.
#[cfg(feature = "memory-audit")]
pub fn capture(world: &World) {
    let Some(mut report) = AUDIT.get() else { return };
    let extra = world.standing.commitments.take_decoded_cache_extra();
    report.peak_bytes = report.peak_bytes.max(state_allocation_bound(world).saturating_add(extra));
    report.checkpoints = report.checkpoints.checked_add(1).expect("memory checkpoint count overflow");
    AUDIT.set(Some(report));
}

/// Conservative upper bound on the World's live allocation requests, including its
/// inline storage, spare collection capacity, shared packs and tombstones.
/// Shared packs are counted in full for each world, including their Arc headers.
/// Only chronicle backing is excluded. Propagation, inputs and enabled
/// traces remain resident in World and are counted. This is not measured RSS:
/// allocator metadata, fragmentation, stack temporaries and caller-owned copies
/// are outside this accounting. The tree bound assumes the pinned standard
/// library node layout described below; native and WebAssembly sizes differ.
pub fn state_allocation_bound(world: &World) -> u64 {
    let World {
        presence, wanted_board: _, chartered, guild_deed_totals, episode_company, pending_wakes,
        scheduler_minute: _, scheduler_decided: _, scheduler_watched, wallet_debits,
        crimes, violence,
        work, seed: _, content_fp: _, battle_fp: _, time: _, seq: _, players, items, parties, raids, groups,
        standing, marriages, locations, bosses, floors, market, queue, chronicle: _, chronicle_keeping: _, services: _, registries, fame_totals, fame_days, fame_start_days, goal_events, career_events, wedding_events,
        propagation, storylet_cooldowns, ended: _, input_log, pending: _, pending_battle: _, battle_inputs,
        decision_queue, next_episode: _, money_initial: _, money_sources: _,
        money_sinks: _, fights, fight_count: _, expeditions, expedition_count: _, told, outings, tallies, ledger, decision_scratch, live_commitments, replay_checks, waiting_parties, tuning_trace: _, combat_metrics, misinformation_metrics, trace_player: _, traced, traces, content, battle, telling, links,
        moments, waters, game, chests, batches, apprenticeships, songs, dwellings, garden, taverns, weather: _, weather_history: _, weather_day: _, first_made, made_best: _, lots, cook_offs, traps, rooms, patronage,
    } = world;
    let crate::state::CommitmentHistory {commitments, messages} = &**standing;
    bytes(1, size_of::<World>())
        + shared_header(work) + shared_header(crimes) + shared_header(violence) + shared_header(moments) + shared_header(groups) + shared_header(items) + shared_header(parties) + shared_header(raids) + shared_header(standing) + shared_header(marriages) + shared_header(locations) + shared_header(bosses) + shared_header(floors) + shared_header(market) + shared_header(registries) + shared_header(wedding_events) + shared_header(fights) + rows_header(expeditions) + shared_header(told) + shared_header(outings) + shared_header(storylet_cooldowns) + shared_header(live_commitments) + shared_header(chartered) + shared_header(guild_deed_totals) + shared_header(presence) + shared_header(episode_company) + pending_wakes.backing() + shared_header(replay_checks) + shared_header(waiting_parties) + shared_header(combat_metrics) + shared_header(misinformation_metrics) + shared_header(waters) + shared_header(game) + shared_header(chests) + shared_header(batches) + shared_header(dwellings) + shared_header(taverns) + shared_header(apprenticeships) + shared_header(songs) + shared_header(traps) + shared_header(rooms) + shared_header(first_made) + shared_header(lots) + shared_header(garden) + shared_header(cook_offs) + shared_header(patronage) + shared_header(links)
        + table(scheduler_watched, |(_,turn)| turn.as_ref().map_or(0,turn_backing))
        + vec_backing(wallet_debits)
        + table(&work.records,|record|record.setup.heap_bytes()) + vec_backing(&work.attempted)
        + table(&crimes.ledger,|crime|bundle_backing(&crime.goods)+vec_backing(&crime.witnesses)+vec_backing(&crime.recognised))
        + tree_backing(&crimes.attempted)+vec_backing(&crimes.accusations)+table(&crimes.postings,|posting|vec_backing(&posting.accusers))+vec_backing(&crimes.bribes)+vec_backing(&crimes.bounties)
        + table(&violence.fights,|fight|vec_backing(&fight.witnesses))+vec_backing(&violence.guilt)+vec_backing(&violence.strikes)
        + violence.pending.as_ref().map_or(0,|pending|pending.battle.backing()+vec_backing(&pending.witnesses))
        + table(registries, |board| vec_backing(&board.names))
        + vec_backing(fame_totals) + vec_backing(guild_deed_totals) + vec_backing(fame_days) + fame_days.iter().map(vec_backing).sum::<u64>() + vec_backing(fame_start_days)
        + table(moments, |state|state.name.as_ref().map_or(0,string_backing))
        + players_allocation(players)
        + table(groups,|group|vec_backing(&group.members)+vec_backing(&group.loot_due)+vec_backing(&group.store)+vec_backing(&group.ledger)+vec_backing(&group.guild.backing_promises)+vec_backing(&group.guild.combat_commands)+vec_backing(&group.guild.visitors)+vec_backing(&group.guild.deeds)+vec_backing(&group.guild.officers)+vec_backing(&group.guild.halls)+vec_backing(&group.guild.works)+vec_backing(&group.guild.standards)+table(&group.guild.squads,|squad|vec_backing(&squad.members))+vec_backing(&group.guild.pool)+vec_backing(&group.guild.stances)+group.guild.meeting.as_ref().map_or(0,|meeting|vec_backing(&meeting.votes)))
        + table(items, |item| vec_backing(&item.owners) + vec_backing(&item.upgrades) + vec_backing(&item.facts))
        + parties.backing(|party| {
            let crate::state::Party {id: _, leader: _, members, pending_members, active: _, suspended: _, hunts: _, loot_cursor: _} = party;
            vec_backing(members) + vec_backing(pending_members)
        })
        + table(raids, |raid| {
            let crate::state::Raid {id: _, leader: _, members, active: _, muster: _, loot_cursor: _, boss: _} = raid;
            vec_backing(members)
        })
        + commitments_allocation(commitments)
        + tallies.backing()
        + ledger.backing()
        + decision_scratch.backing()
        + live_commitments.backing()
        + replay_checks.backing()
        + waiting_parties.backing()
        + observer_allocation_bound(world)
        + vec_backing(marriages) + messages.backing(|_| 0) + vec_backing(locations) + table(bosses,|boss|vec_backing(&boss.contribution)+vec_backing(&boss.origins)+vec_backing(&boss.injuries)+vec_backing(&boss.gear)+vec_backing(&boss.extracted)+vec_backing(&boss.guards)+boss.guards.iter().map(a2_battle::CombatantSetup::heap_bytes).sum::<u64>()) + vec_backing(floors)
        + crate::life::larder::waters_backing(waters) + vec_backing(game) + crate::life::making::chests_backing(chests) + crate::life::making::batches_backing(batches) + crate::life::making::apprenticeship::terms_backing(apprenticeships) + vec_backing(songs) + vec_backing(first_made) + vec_backing(lots) + table(cook_offs, |cook_off| vec_backing(&cook_off.entries)) + crate::life::home::dwellings_backing(dwellings) + garden.backing() + table(taverns,crate::life::Tavern::backing) + patronage.backing()
        + table(market, vec_backing) + queue.backing() + tree_backing(storylet_cooldowns) + vec_backing(goal_events) + vec_backing(career_events) + vec_backing(wedding_events)
        + propagation.allocation_bytes()
        + table(input_log, |input| turn_backing(&input.turn)) + vec_backing(decision_queue) + vec_backing(battle_inputs)
        + vec_backing(traced)
        + table(traces, |record| {
            let trace = &record.trace;
            table(&trace.careers, |candidate| table(&candidate.terms, reason_backing))
                + table(&trace.methods, |candidate| table(&candidate.terms, reason_backing))
                + table(&trace.proposals, |proposal| table(&proposal.terms, reason_backing))
                + vec_backing(&trace.obligations) + turn_backing(&record.turn)
                + vec_backing(&record.report.act_failures) + vec_backing(&record.beliefs)
        })
        + table(fights, fight_backing)
        + rows(expeditions, crate::expedition::Expedition::backing) + vec_backing(told) + vec_backing(traps) + vec_backing(rooms)
        + combat_metrics_backing(combat_metrics) + misinformation_metrics_backing(misinformation_metrics)
        + content_allocation(content, battle, telling, links)
}

/// What the largest parts of the state outside its people hold, by name; `state_allocation_bound` has the rest.
pub fn world_breakdown(world: &World) -> [(&'static str, u64); 10] {
    let standing = &world.standing;
    [
        ("propagation", world.propagation.allocation_bytes()),
        ("commitments", commitments_allocation(&standing.commitments)),
        ("messages", standing.messages.backing(|_| 0)),
        ("items", table(&world.items, |item| vec_backing(&item.owners) + vec_backing(&item.upgrades) + vec_backing(&item.facts))),
        ("parties", world.parties.backing(|party| vec_backing(&party.members) + vec_backing(&party.pending_members))),
        ("fights", table(&world.fights, fight_backing)),
        ("expeditions", rows(&world.expeditions, crate::expedition::Expedition::backing)),
        ("tallies and ledger", world.tallies.backing() + world.ledger.backing()),
        ("dwellings", vec_backing(&world.dwellings)),
        ("packs", content_allocation(&world.content, &world.battle, &world.telling, &world.links)),
    ]
}

#[cfg(feature = "memory-audit")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StateAllocationBreakdown {
    pub total_bytes: u64,
    pub players_bytes: u64,
    pub content_bytes: u64,
    pub commitments_bytes: u64,
    pub commitment_storage_bytes: u64,
    pub commitment_details_bytes: u64,
    pub fights_bytes: u64,
    pub propagation_bytes: u64,
    pub observer_bytes: u64,
    pub other_bytes: u64,
}

#[cfg(feature = "memory-audit")]
pub fn state_allocation_breakdown(world: &World) -> StateAllocationBreakdown {
    let total_bytes = state_allocation_bound(world);
    let players_bytes = players_allocation(&world.players);
    let content_bytes = content_allocation(&world.content, &world.battle, &world.telling, &world.links);
    let commitment_storage_bytes = world.standing.commitments.storage_backing_bytes();
    let commitment_details_bytes = world.standing.commitments.live_records().map(commitment_details_backing).sum::<u64>();
    let commitments_bytes = commitment_storage_bytes + commitment_details_bytes;
    let fights_bytes = table(&world.fights, fight_backing);
    let propagation_bytes = world.propagation.allocation_bytes();
    let observer_bytes = observer_allocation_bound(world);
    let other_bytes = total_bytes
        .checked_sub(players_bytes + content_bytes + commitments_bytes + fights_bytes + propagation_bytes + observer_bytes)
        .expect("allocation components fit in the total bound");
    StateAllocationBreakdown { total_bytes, players_bytes, content_bytes, commitments_bytes, commitment_storage_bytes, commitment_details_bytes, fights_bytes, propagation_bytes, observer_bytes, other_bytes }
}

fn commitments_allocation(commitments:&crate::social::CommitmentStore)->u64 {
    commitments.storage_backing_bytes()+commitments.live_records().map(commitment_details_backing).sum::<u64>()
}

pub(crate) fn commitment_details_backing(commitment:&crate::state::Commitment)->u64 {
    proposal_backing(&commitment.proposal)+obligations_backing(&commitment.obligations)
}

pub(crate) fn obligations_backing(obligations:&Vec<crate::state::Obligation>)->u64 {
    table(obligations,|obligation|match &obligation.duty {
        Duty::Give(bundle)=>bundle_backing(bundle),
        Duty::GuildBacking {..}|Duty::GuildPact {..}|Duty::Membership(_)|Duty::Dues {..}|Duty::BePresent|Duty::Make {..}|Duty::Deliver|Duty::ReturnItem(_)|Duty::Pay(_)=>0,
    })
}

fn players_allocation(players: &crate::state::PlayerTable) -> u64 {
    vec_backing(players) + players.iter().map(player_backing).sum::<u64>()
}

fn content_allocation(content: &Content, battle: &a2_battle::BattlePack, telling: &a2_content::telling::TellingPack, links: &crate::bridge::Links) -> u64 {
    bytes(1, size_of::<Content>()) + content_backing(content) + bytes(2,size_of::<usize>())
        + battle.memory_bytes() + bytes(2,size_of::<usize>())
        + bytes(1, size_of::<a2_content::telling::TellingPack>()) + table(&telling.words.templates, template_def_backing) + table(&telling.words.sentences, string_backing) + bytes(2,size_of::<usize>())
        + table(&links.boss_patterns, vec_backing) + table(&links.boss_drops, vec_backing) + vec_backing(&links.bosses) + vec_backing(&links.prosthetics) + vec_backing(&links.trap_wounds)
        + vec_backing(&links.cooking_bouts) + vec_backing(&links.fishing_bouts) + vec_backing(&links.game_bouts)
        + vec_backing(&links.monsters) + vec_backing(&links.equipment) + vec_backing(&links.consumables) + table(&links.techniques, vec_backing)
        + vec_backing(&links.conditions) + vec_backing(&links.family_types)
        + vec_backing(&links.knacks) + vec_backing(&links.styles) + table(&links.monster_fears, vec_backing) + table(&links.boss_fears, vec_backing)
}

/// The live passive tuning observer's allocations beyond its wrapper stored inline
/// in World. Includes the boxed buffer, tree nodes and every nested Vec capacity.
/// Saved state omits this observer; attribute a saved run's memory before draining
/// its events or ending capture rather than measuring only a restored snapshot.
pub fn observer_allocation_bound(world:&World)->u64 {
    world.tuning_trace.as_ref().map_or(0,|trace|trace.state_bytes()-bytes(1,size_of::<crate::tuning_trace::TuningTrace>()))
}

fn fight_backing(fight: &crate::bridge::FightRecord) -> u64 {
    let crate::bridge::FightRecord {id: _, started: _, time: _, episode: _, encounter_index: _, location: _, raid: _, expedition: _, monster: _, count: _, boss: _, players, setup, result: _, events, significance: _, digest: _, choices, rewards} = fight;
    vec_backing(players) + setup.heap_bytes() + vec_backing(events) + vec_backing(choices)
        + vec_backing(rewards) + rewards.iter().map(|reward|vec_backing(&reward.loot)).sum::<u64>()
}

fn misinformation_metrics_backing(metrics: &crate::state::MisinformationMetrics) -> u64 {
    let crate::state::MisinformationMetrics {injured_episodes: _, attributed_harms: _, unknown_episodes: _} = metrics;
    0
}

fn combat_metrics_backing(metrics: &crate::state::CombatMetrics) -> u64 {
    let crate::state::CombatMetrics {tempo: _,bands, wins_by_level, injuries: crate::state::InjuryCounts {permanent: _, serious: _, light: _}, flights: _, rescues: _, styles, families, afraid: crate::state::StyleCounts {entered: _, deaths: _, flights: _, wins: _}} = metrics;
    tree_backing(bands) + bands.values().map(encounter_counts_backing).sum::<u64>()
        + tree_backing(wins_by_level) + tree_backing(styles) + tree_backing(families)
}

fn encounter_counts_backing(counts: &crate::state::EncounterCounts) -> u64 {
    let crate::state::EncounterCounts {attempts: _, deaths: _} = counts;
    0
}

fn bytes(count: usize, width: usize) -> u64 {
    u64::try_from(count).expect("allocation count fits u64")
        .checked_mul(u64::try_from(width).expect("allocation width fits u64"))
        .expect("allocation accounting overflow")
}

// Parent object storage already includes Vec/String handles and child objects;
// these helpers count only their separately allocated backing, exactly once.
fn shared_header<T>(_: &crate::shared::Shared<T>) -> u64 { bytes(1, size_of::<T>() + 2 * size_of::<usize>()) }
pub(crate) fn vec_backing<T>(values: &Vec<T>) -> u64 { bytes(values.capacity(), size_of::<T>()) }
fn string_backing(value: &String) -> u64 { bytes(value.capacity(), 1) }
fn optional_string_backing(value: &Option<String>) -> u64 { value.as_ref().map_or(0, string_backing) }
fn rows_header<T>(_: &crate::shared::Rows<T>) -> u64 { bytes(1, size_of::<Vec<crate::shared::Shared<T>>>() + 2 * size_of::<usize>()) }
fn rows<T>(values: &crate::shared::Rows<T>, child: impl Fn(&T) -> u64) -> u64 {
    bytes(values.spine_capacity(), size_of::<crate::shared::Shared<T>>()) + values.iter().map(|row| bytes(1, size_of::<T>() + 2 * size_of::<usize>()) + child(row)).sum::<u64>()
}
fn table<T>(values: &Vec<T>, child: impl Fn(&T) -> u64) -> u64 {
    vec_backing(values) + values.iter().map(child).sum::<u64>()
}

// The pinned Rust 1.100 nightly-2026-09-15 stores at most 11 keys and values per B-tree
// node, with a parent pointer, two u16 header fields and at most 12 child
// pointers. Every non-root node holds at least five entries and a nonempty
// root holds at least one, so n entries permit at most 1 + floor((n - 1) / 5)
// nodes. An empty map can retain one empty leaf root. Charge each possible node
// the full internal layout. Eight pointer widths cover the header;
// eight maximum alignments cover array, header and trailing padding. This
// intentionally overcounts empty/unallocated maps and leaf nodes. Revisit
// these structural constants if the toolchain's B-tree node layout changes.
pub fn tree_backing<K, V>(values: &BTreeMap<K, V>) -> u64 {
    tree_nodes_backing::<K,V>(values.len())
}

pub(crate) fn tree_set_backing<K>(values: &BTreeSet<K>) -> u64 {
    tree_nodes_backing::<K,()>(values.len())
}

fn tree_nodes_backing<K, V>(entries: usize) -> u64 {
    let pointer = size_of::<usize>();
    let alignment = align_of::<K>().max(align_of::<V>()).max(align_of::<usize>());
    let node = 11 * (size_of::<K>() + size_of::<V>()) + 12 * pointer + 8 * pointer + 8 * alignment;
    bytes(tree_node_bound(entries), node)
}

fn tree_node_bound(entries: usize) -> usize {
    if entries == 0 { return 1; }
    let remaining = i64::try_from(entries - 1).expect("tree entry count fits i64");
    1 + usize::try_from(a2_base::fixed::mul_div(remaining, 1, 5)).expect("tree node count fits usize")
}

/// What part of a person that may sleep holds: packed, awake or, read since it was last put to sleep, both.
fn dormant_backing<T: serde::Serialize + serde::de::DeserializeOwned>(part: &crate::pages::Dormant<T>, awake: impl Fn(&T) -> u64) -> u64 {
    part.awake().map_or(0, awake) + u64::try_from(part.packed_bytes()).expect("packed state fits")
}
fn player_backing(player: &Player) -> u64 { player_parts(player).iter().map(|(_, bytes)| bytes).sum() }

fn player_parts(player: &Player) -> [(&'static str, u64); 13] {
    let Player {
        id: _, name: _, gender: _, controller: _, life: _, body: _, activity,
        episode_damage: _, episode_remedies: _, fighting:crate::state::FightingCarry {life:_,blood:_,stabilized_ticks:_,stabilization_checked:_,next_injury:_,injuries,build,equipment}, nerve:crate::life::leisure::Nerve {stress:_,leisure,course},
        wake_gen: _, group: _, party: _, raid: _, settling: _, expedition: _, wallet: _, policy: _, inventory, unique_items,
        weapon: _, armor: _, slots: _, proficiency, traits, base_traits, trait_drift,
        pending_drift, drift_week, drift_week_day: _, wealth_loss_active: _, knowledge_sales, romance, renown, beliefs, incidents, impressions, relations, standing:crate::state::Standing {commitments,inbox}, quests, completed_quests,
        map, rewarded_discoveries, explored_locations, failures, last_inn: _, mind, last_outcome, cognition, wealth_history: _, last_review_day: _, conditions, habits, sheet,
        whimsy, making, larder, home, apothecary, medicine: _, counter, days,
    } = player;
    [
        ("beliefs", dormant_backing(beliefs, |held| vec_backing(held) + held.iter().map(|b| b.evidence.heap_bytes()).sum::<u64>())),
        ("incidents", dormant_backing(incidents, |held| held.backing()) + vec_backing(impressions)),
        ("relationships", dormant_backing(relations, vec_backing)),
        ("relationship memories", relations.awake().into_iter().flatten().map(|relation| vec_backing(&relation.memories) + vec_backing(&relation.presumed)).sum()),
        ("maps", tree_backing(inventory) + tree_backing(proficiency) + tree_backing(traits) + tree_backing(base_traits)
            + tree_backing(trait_drift) + tree_backing(pending_drift) + tree_backing(drift_week) + drift_week.values().map(drift_week_backing).sum::<u64>()),
        ("mind", mind_backing(mind)),
        ("cognition", cognition_backing(cognition)),
        ("days", vec_backing(days)),
        ("places", dormant_backing(map, |held| held.backing()) + vec_backing(rewarded_discoveries) + vec_backing(explored_locations)),
        ("commitments and inbox", vec_backing(commitments) + vec_backing(inbox)),
        ("renown and romance", vec_backing(&romance.history)+vec_backing(&romance.courtships)+vec_backing(&romance.evidence)
            + vec_backing(&renown.deeds)+vec_backing(&renown.named_floors)+vec_backing(&renown.read_boards)),
        ("life", making.backing() + larder.backing() + home.backing() + leisure.backing() + vec_backing(&course.losses)+vec_backing(&course.wakes)+vec_backing(&course.recent)+vec_backing(&course.marks) + apothecary.backing()
            + counter.as_ref().map_or(0, crate::life::Counter::backing) + vec_backing(&whimsy.journal) + vec_backing(&whimsy.ways)),
        ("the rest", activity.as_ref().map_or(0, activity_backing) + vec_backing(unique_items) + knowledge_sales_backing(knowledge_sales)
            + vec_backing(quests) + vec_backing(completed_quests) + vec_backing(failures) + last_outcome.as_ref().map_or(0, outcome_backing)
            + vec_backing(injuries) + build_backing(build) + vec_backing(equipment)
            + vec_backing(conditions) + vec_backing(habits) + sheet_backing(sheet)),
    ]
}

/// What the living and the dead of a world hold, by kind, as `state_allocation_bound` counts it.
pub fn players_breakdown(world: &World) -> Vec<(&'static str, u64)> {
    let mut parts = vec![("inline", vec_backing(&world.players))];
    for player in &world.players {
        for (index, (name, bytes)) in player_parts(player).into_iter().enumerate() {
            if parts.len() <= index + 1 { parts.push((name, 0)); }
            parts[index + 1].1 += bytes;
        }
    }
    parts
}

fn sheet_backing(sheet: &crate::sheet::Sheet) -> u64 {
    let crate::sheet::Sheet {background: _, age: _, comfort_food: _, budget: _, traits} = sheet;
    vec_backing(traits)
}

fn build_backing(build: &a2_battle::Build) -> u64 {
    let a2_battle::Build {nodes, abilities, proficiency} = build;
    vec_backing(nodes) + vec_backing(abilities) + vec_backing(proficiency)
}

fn activity_backing(activity: &crate::state::Activity) -> u64 {
    let crate::state::Activity {id: _, action, started: _, ends: _, attribution, expedition: _} = activity;
    action_backing(action) + episode_attribution_backing(attribution)
}

fn episode_attribution_backing(attribution: &crate::state::EpisodeAttribution) -> u64 {
    let crate::state::EpisodeAttribution {known: _, injured: _, harm: _, wrong_belief_causes} = attribution;
    vec_backing(wrong_belief_causes)
}

fn drift_week_backing(week: &crate::state::DriftWeek) -> u64 {
    let crate::state::DriftWeek {changes: _, above_threshold: _} = week;
    0
}

fn knowledge_sales_backing(sales: &crate::state::KnowledgeSales) -> u64 {
    let crate::state::KnowledgeSales {week: _, count: _} = sales;
    0
}

fn cognition_backing(cognition: &crate::cognition_metrics::CognitionMetrics) -> u64 {
    let crate::cognition_metrics::CognitionMetrics {
        decisions: _, turn_attempts: _, rejected_actions: _, rejected_acts: _, retry_fallbacks: _, voluntary_switches: _, intentions_started: _, intentions_completed: _,
        completed_intention_minutes: _, intention_durations, waking_minutes: _, career_aligned_minutes: _,
        days, current_day: _, current_intentions,
    } = cognition;
    intention_durations.backing_bytes() + vec_backing(days) + vec_backing(current_intentions)
}

fn mind_backing(mind: &crate::mind::Mind) -> u64 {
    let crate::mind::Mind {
        traits, career: _, career_since: _, candidate_career: _, candidate_reviews: _, last_review_day: _,
        recent_shock: _, unproductive_training, goals, intention,
    } = mind;
    vec_backing(traits)
        + vec_backing(unproductive_training)
        + goals.iter().map(goal_backing).sum::<u64>()
        + intention.as_ref().map_or(0, |intention| {
            intention.steps.iter().map(|step| match step {
                    BoundStep::Action(action) => action_backing(action),
                    BoundStep::Repeat {action,until:_,goal:_,target:_} => action_backing(action),
                    BoundStep::Act(act) => act_backing(act),
                    BoundStep::Attend {..} => 0,
                    BoundStep::Pending {..} => 0,
                }).sum::<u64>()
                + intention.reasons.iter().map(reason_backing).sum::<u64>()
        })
}

fn goal_backing(goal: &a2_protocol::GoalStatus) -> u64 {
    let a2_protocol::GoalStatus {
        kind: _, origin: _, target: _, priority: _, progress: _, failures: _, abandonment, created: _,
    } = goal;
    vec_backing(abandonment)
}

fn reason_backing(reason: &Reason) -> u64 {
    match &reason.reference {
        ReasonRef::Consideration {name,..} => string_backing(name),
        ReasonRef::Memory {..} | ReasonRef::Trait(_) | ReasonRef::Belief(_) | ReasonRef::Commitment(_) | ReasonRef::Event(_) | ReasonRef::Appeal(_) | ReasonRef::Condition(_) | ReasonRef::Impression {..} | ReasonRef::ExpectedAnswer {..} => 0,
    }
}

pub fn turn_backing(turn: &Turn) -> u64 { table(&turn.acts, act_backing) + action_backing(&turn.action) }

pub fn action_backing(action: &Action) -> u64 {
    match action {
        Action::WriteGuide {facts} => vec_backing(facts),
        Action::Travel {..} | Action::Rest {..} | Action::Hunt {..} | Action::Explore
        | Action::HangOut {..} | Action::Repair {..}
        | Action::CopyGuide {..} | Action::FightBoss | Action::Wait {..}
        | Action::Treat {..} | Action::Forage {..} | Action::RestToHeal {..}
        | Action::Make {..} | Action::Fish {..} | Action::Relax {..} | Action::Stalk {..} | Action::Garden {..} | Action::KeepCounter {..} => 0,
        Action::Relationship {..}|Action::CareForSpouse|Action::Confide {..}|Action::KeepWake {..}|Action::Picnic {..}=>0,
        Action::BattleMove {aim, ..} => aim.as_ref().map_or(0, |aim| bytes(aim.capacity(), 1)),
    }
}

pub fn act_backing(act: &Act) -> u64 {
    match act {
        Act::Pool {facts}=>vec_backing(facts),
        Act::FormSquad {members,..}|Act::GuildSchism {members}|Act::TavernCredit {patrons:members}=>vec_backing(members),
        Act::GuildBounty {..}|Act::SetGuildCombatOrder {..}|Act::GuildConstitution {..}|Act::GuildAttackOrder {..}|Act::RegisterGuild {..}|Act::RaiseGuildLevel|Act::LetGo {..}|Act::Appoint {..}|Act::GuildPolicy {..}|Act::NameGuildHeir {..}|Act::LeaseHall {..}|Act::ConsultPool|Act::BuildWork {..}|Act::ChooseStandard {..}|Act::SetAim {..}|Act::GuildOrder {..}|Act::CallMeeting {..}|Act::GuildVote {..}|Act::SetStance {..}|Act::CastOut {..}=>0,
        Act::NameMoment {name,..}=>string_backing(name),
        Act::AdmitFabrication {..}|Act::SetSupportAvailability {..}|Act::ForgiveIncident {..}|Act::SetRomanticPreference {..}|Act::Separate|Act::TellAffair {..}|Act::AccuseAffair {..}|Act::AnswerAccusation {..}|Act::GiveKeepsake {..}|Act::GiveGift {..}|Act::ThrowTreat {..}|Act::EnterCookOff {..}=>0,
        Act::AnswerPosting {facts,..} => vec_backing(facts),
        Act::Lift {goods,..}|Act::Steal {goods,..}|Act::Rob {goods,..} => bundle_backing(goods),
        Act::Tell {facts,incidents,..} => vec_backing(facts)+vec_backing(incidents),
        Act::Propose {proposal,..} => proposal_backing(proposal),
        Act::GroupStow {goods} | Act::GroupTake {goods} | Act::Stow {goods} | Act::Take {goods} => bundle_backing(goods),
        Act::Belt {places} => vec_backing(places),
        Act::OpenCounter {menu,..} | Act::PostMenu {menu} => vec_backing(menu),
        Act::CloseCounter | Act::Order {..} | Act::BuyRumour {..} | Act::Review {..} => 0,
        Act::PostRumours {rumours} => vec_backing(rumours),
        Act::MakeSong {..} => 0,
        Act::Buy {..} | Act::Sell {..} | Act::TakeQuest {..} | Act::TurnIn {..}
        | Act::Equip {..} | Act::Use {..} | Act::Read {..} | Act::SetSkillSlot {..}
        | Act::SetPolicy {..} | Act::Reply {..} | Act::Withdraw {..} | Act::LeaveParty
        | Act::AnnounceRaid {..} | Act::NpcService {..}
        | Act::Consume {..} | Act::Rent {..} | Act::MoveOut | Act::KeepTavern | Act::LeaveTavern | Act::RunTab {..} | Act::TavernGuild {..} | Act::Furnish {..} | Act::NameHeir {..} | Act::Collect {..}
        | Act::FoundBand {..} | Act::LeaveGroup {..} | Act::GroupPolicy {..} | Act::GivePurse {..} | Act::PayFromPurse {..} | Act::BuyStock {..} | Act::SellStock {..} | Act::Practise {..}|Act::EndApprenticeship {..}|Act::Light {..}|Act::AskTurnBack | Act::Accuse {..} | Act::AttackPlayer {..} | Act::PostBounty {..} => 0,
    }
}

fn bundle_backing(bundle: &Bundle) -> u64 { vec_backing(&bundle.goods) }

pub(crate) fn proposal_backing(proposal: &Proposal) -> u64 {
    match proposal {
        Proposal::Exchange {give,want,..} => bundle_backing(give) + bundle_backing(want),
        Proposal::Commission {materials,payment,..} => bundle_backing(materials) + bundle_backing(payment),
        Proposal::Escort {payment,..} => bundle_backing(payment),
        Proposal::GuildAttackOrder {..}|Proposal::GuildBacking {..}|Proposal::GuildPact {..}|Proposal::GuildMerger {..}|Proposal::GuildOrder {..}|Proposal::Membership | Proposal::Pay {..} | Proposal::Meet {..} | Proposal::PartyInvite | Proposal::Friend
        | Proposal::RaidSignup {..} | Proposal::Duel {..} | Proposal::Bribe {..}
        | Proposal::Date {..}|Proposal::Marriage {..}|Proposal::Intimacy {..}|Proposal::Reconcile {..}| Proposal::Lesson {..} | Proposal::Apprenticeship {..} | Proposal::Outing {..} | Proposal::Spar {..} | Proposal::Tenancy {..} | Proposal::Loan {..} | Proposal::Meal {..} => 0,
    }
}

fn outcome_backing(outcome: &ActionOutcome) -> u64 {
    action_backing(&outcome.action)
        + vec_backing(&outcome.loot)
        + vec_backing(&outcome.learned) + table(&outcome.events, string_backing)
}

// Exhaustive child destructures make added content fields a compile-time audit:
// each field must be classified as inline storage or separately owned backing.
fn content_backing(content: &Content) -> u64 {
    let Content {
        retired, meta, tuning, agent_scoring: _, world_physics: _, encounter_frequency: _, remedy_grade_floor: _, population, locations, edges, monsters, encounter_tables,
        patterns, bosses, items, vendors, quests, public_briefings, skills, facts,
        traits, drift, curves, considerations, careers, goals, methods, verbs,
        rel_rules, memory_kinds, commitment_kinds, chronicle_kinds, chance_rules, deeds, incidents, impressions, fortunes, renown:_, crime, violence:_, storylets, names,
        registry_refs, runtime, conditions, habits, scales, weapon_types, backgrounds, comfort_foods, cast,
        materials, keys, ingredients, hazards, recipe_steps, soothing, fish, waters, game, recipes, dishes, drinks, tools, furnishings, books,
        chests, dwellings, vistas, towns, floor_lives, feast_days, errands, pastimes, remedies, apothecary, labyrinths, grounds, medicine,
        fighting: a2_content::FightingDef {afraid: _, feared_danger_per_level: _}, styles,
        // How much of its outings a run keeps: counts and weights, all inline.
        expeditions: _, trap_kinds, traps, hidden_rooms, chances, chance_places,
        // What traps and rooms run on: all inline.
        dungeon: _,
        // What fishing is, in numbers: all of it inline.
        angling: _, stalking: _, fare,
        stock_markets, materials_rules: _, household, crafting, counters: _, bar: _,
        // What brewing runs by is inline; what a cellar says is its own.
        brewing: _, cellars,
        moments, ways_of_life, whimsy: _, countryside, leisure, pastime_tastes, lifestyles, floors, bands, guilds, relationships: _, stress_causes, nerve, nerve_entries, garden,
        // What a house's dealings beyond its menu run by: numbers, all inline.
        patronage: _,
        in_season,
    } = content;
    vec_backing(&crime.accusation_deeds)+vec_backing(&guilds.levels)+table(&guilds.works,|work|string_backing(&work.name))+table(&guilds.standards,|standard|string_backing(&standard.name))+table(&bands.names,string_backing)+table(&bands.epithets,string_backing)+table(stress_causes,|cause|string_backing(&cause.name)+string_backing(&cause.title))+table(nerve_entries,|entry|string_backing(&entry.name)+string_backing(&entry.title)+vec_backing(&entry.leans))+table(&nerve.levels,|level|string_backing(&level.title)+vec_backing(&level.modifiers))+vec_backing(retired)
        + vec_backing(remedies)
        + table(labyrinths, labyrinth_def_backing)
        + table(grounds, |def| { let a2_content::GroundDef {location: _, ground, note} = def; vec_backing(ground) + string_backing(note) })
        + vec_backing(&apothecary.carries) + vec_backing(&apothecary.against_venom) + apothecary.aid_node.as_ref().map_or(0, string_backing)
        + vec_backing(&medicine.dressings) + table(&medicine.fouls, |foul| foul.creature.as_ref().map_or(0, string_backing) + string_backing(&foul.word))
        + vec_backing(&medicine.stages) + vec_backing(&medicine.throws_off) + vec_backing(&medicine.cures_at) + vec_backing(&medicine.cure_fees)
        + pack_meta_backing(meta)
        + tuning_def_backing(tuning)
        + population_def_backing(population)
        + table(locations, location_def_backing)
        + table(edges, edge_def_backing)
        + table(monsters, monster_def_backing)
        + table(encounter_tables, encounter_table_def_backing)
        + table(patterns, pattern_def_backing)
        + table(bosses, boss_def_backing)
        + table(floors, floor_def_backing)
        + table(items, item_kind_def_backing)
        + vec_backing(&crafting.stations)
        + table(cellars, |cellar| string_backing(&cellar.says))
        + table(in_season, |row| vec_backing(&row.seasons))
        + table(vendors, vendor_def_backing)
        + table(quests, quest_def_backing)
        + table(public_briefings, |briefing| vec_backing(&briefing.teaches))
        + table(skills, skill_def_backing)
        + table(facts, fact_kind_def_backing)
        + table(traits, trait_def_backing)
        + table(drift, drift_rule_def_backing)
        + table(curves, curve_def_backing)
        + table(considerations, consideration_def_backing)
        + table(careers, career_def_backing)
        + table(goals, goal_def_backing)
        + table(methods, method_def_backing)
        + table(verbs, verb_def_backing)
        + table(rel_rules, rel_rule_def_backing)
        + table(memory_kinds, memory_kind_def_backing)
        + table(commitment_kinds, commitment_kind_def_backing)
        + table(chronicle_kinds, chronicle_kind_def_backing)
        + vec_backing(chance_rules)
        + table(fortunes, |fortune| string_backing(&fortune.name)+string_backing(&fortune.describe))
        + table(deeds, |deed| string_backing(&deed.name)+string_backing(&deed.describe))
        + table(incidents, |incident| string_backing(&incident.name))
        + table(impressions, |impression| string_backing(&impression.name) + string_backing(&impression.says) + vec_backing(&impression.weighs)
            + impression.clauses().map(|clause| vec_backing(&clause.kinds)).sum::<u64>())
        + table(storylets, storylet_def_backing)
        + table(conditions, condition_def_backing)
        + table(habits, habit_def_backing)
        + table(scales, scale_def_backing)
        + table(weapon_types, weapon_type_def_backing)
        + table(backgrounds, background_def_backing)
        + table(comfort_foods, string_backing)
        + table(cast, cast_def_backing)
        + table(materials, material_def_backing)
        + table(keys, key_def_backing)
        + table(ingredients, ingredient_def_backing)
        + table(hazards, |_| 0)
        + table(recipe_steps, |_| 0)
        + table(soothing, |_| 0)
        + table(fish, fish_def_backing)
        + table(waters, water_def_backing)
        + table(game, |def| string_backing(&def.name) + vec_backing(&def.seasons))
        + table(recipes, recipe_def_backing)
        + table(dishes, dish_def_backing)
        + table(drinks, drink_def_backing)
        + table(tools, tool_def_backing)
        + table(furnishings, furnishing_def_backing)
        + table(books, book_def_backing)
        + table(chests, chest_def_backing)
        + table(trap_kinds, |def| string_backing(&def.title) + string_backing(&def.describe) + def.wound.as_ref().map_or(0, |(part, wound)| string_backing(part) + string_backing(wound)))
        + table(traps, |def| string_backing(&def.name) + string_backing(&def.describe))
        + table(hidden_rooms, |def| string_backing(&def.name) + string_backing(&def.describe))
        + table(chances, |def| string_backing(&def.describe)) + vec_backing(chance_places)
        + table(dwellings, dwelling_def_backing)
        + table(vistas, vista_def_backing)
        + table(towns, town_def_backing)
        + table(floor_lives, floor_life_def_backing)
        + table(feast_days, feast_day_def_backing)
        + table(errands, errand_def_backing)
        + table(pastimes, pastime_def_backing)
        + table(styles, style_def_backing)
        + fare.as_ref().map_or(0, |fare| vec_backing(&fare.savours))
        + vec_backing(stock_markets)
        + household_def_backing(household)
        + leisure_def_backing(leisure)
        + table(pastime_tastes, |taste| vec_backing(&taste.temperament) + vec_backing(&taste.wants))
        + table(moments,|row|string_backing(&row.name)+string_backing(&row.title)+string_backing(&row.describe)) + vec_backing(ways_of_life)
        + table(&countryside.finds,|find|find.lookalike.as_ref().map_or(0,|double|string_backing(&double.trained)))
        + vec_backing(&countryside.rules)
        + table(&countryside.tastes,|taste|string_backing(&taste.note))
        + table(&countryside.gifts,|gift|vec_backing(&gift.welcomes)+vec_backing(&gift.slights))
        + vec_backing(lifestyles)
        + vec_backing(&garden.dry) + vec_backing(&garden.wet) + vec_backing(&garden.blight) + vec_backing(&garden.frost) + vec_backing(&garden.seasons)
        + table(&garden.soils,|soil|string_backing(&soil.name)) + table(&garden.crops,|crop|vec_backing(&crop.seasons)) + table(&garden.plots,|plot|string_backing(&plot.name))
        + table(names, string_backing)
        + registry_refs_backing(registry_refs)
        + runtime.heap_bytes()
}

fn tuning_def_backing(value: &a2_content::TuningDef) -> u64 {
    let a2_content::TuningDef {
        hp_base: _, hp_per_level: _, xp_first_level: _, xp_growth: _, encounter_xp: _, fled_xp_share: _,
        discovery_xp: _, xp_danger, party_xp,
        hunt_fatigue: _, explore_fatigue: _, travel_fatigue: _, fatigue_penalty_at: _,
        rest_fatigue_per_hour: _, rest_full_hp_minutes: _, explore_minutes: _, dungeon_explore_minutes: _, repair_minutes: _,
        write_guide_minutes: _, copy_guide_minutes: _, max_episode_minutes: _, npc_success_multiplier: _, npc_upgrade_fee: _,
        npc_repair_fee: _, prosthetic_fee: _, player_repair_fee: _, combat_skill_gain: _, searching_skill_gain: _, smithing_skill_gain: _,
        boss_reset_minutes: _, career_margin: _, method_margin: _, trait_drift_limit: _, confidence_tell: _, belief_limit: _,
        relationship_limit: _, gossip_facts: _, default_retreat_below: _, default_potion_below: _, stall_days_first: _, stall_days: _, final_boss_ends_run: _, withhold_muster_briefing: _, withhold_combat_support: _, withhold_reply_deeds: _, withhold_reply_reliability: _, withhold_gossip: _, withhold_roster: _, incident_limit: _, gossip_incidents: _, presumed_limit: _, pooled_muster_briefing: _, settle_full_every: _, answer_prior: _, approach_floor: _, expect_weight: _, impression_limit: _, gate_fee: _,
        career_reviews: _, assumption_confidence: _, emergency_hp: _, emergency_fatigue: _, offer_threshold: _, proposal_threshold: _,
        obligation_base: _, obligation_loyalty_weight: _, obligation_relationship_weight: _, offer_trait_threshold: _, raid_grace_minutes: _, raid_notice_minutes: _,
        hop_decay: _, relationship_familiarity_decay: _, relationship_trust_decay: _, relationship_affinity_decay: _, last_attack_envy_divisor: _,
        significance_rarity_bonus: _, significance_participant_weight: _, significance_reversal_bonus: _,
        narrow_survival_hp_threshold: _, wealth_loss_threshold: _, trait_drift_significance: _,
        knowledge_sales_week_target: _,
        player_upgrade_success_base: _, player_upgrade_skill_divisor: _, smithing_success_gain_multiplier: _,
        conflicting_evidence_divisor: _, misinformation_trust_divisor: _, encounter_group_danger_after: _, encounter_group_danger_cap: _,
        belief_capacity_step: _, haggle_step: _, persuasion_weight: _, weapon_type_margin: _,
    } = value;
    vec_backing(xp_danger)
        + vec_backing(party_xp)
}

fn population_def_backing(value: &a2_content::PopulationDef) -> u64 {
    let a2_content::PopulationDef {
        gender_weights, count: _, start: _, start_minute: _, wallet: _, weapon: _,
        kit, combat_skill: _, friend_count: _, friend_min: _, friend_max: _,
        trait_ranges, sheet_budget: _, refund_cap: _, flaw_chance: _, flaw_level_two: _, backgrounds, weapon_types, starting_weapons, buys,
        cast: _, cast_extended_from: _,
    } = value;
    vec_backing(gender_weights) + vec_backing(trait_ranges) + vec_backing(backgrounds) + vec_backing(weapon_types) + vec_backing(starting_weapons) + vec_backing(buys) + vec_backing(kit)
}

fn location_def_backing(value: &a2_content::LocationDef) -> u64 {
    let a2_content::LocationDef {
        id: _, name, kind: _, safe: _, level_min: _, level_max: _,
        hidden: _, difficulty: _, inn_price: _, encounter_table: _, encounters_per_hour: _, spawn_pool: _,
        respawn_per_hour: _, tavern_sessions, monument: _,
    } = value;
    string_backing(name)
        + vec_backing(tavern_sessions)
}

fn edge_def_backing(value: &a2_content::EdgeDef) -> u64 {
    let a2_content::EdgeDef {
        id: _, from: _, to: _, minutes: _, hidden: _, encounter_rate: _, difficulty: _, opens: _,
    } = value;
    0
}

fn drop_def_backing(value: &a2_content::DropDef) -> u64 {
    let a2_content::DropDef {
        item: _, chance: _, quantity: _,
    } = value;
    0
}

fn monster_def_backing(value: &a2_content::MonsterDef) -> u64 {
    let a2_content::MonsterDef {
        id: _, name, level: _,
        col_min: _, col_max: _, drops,
    } = value;
    string_backing(name)
        + table(drops, drop_def_backing)
}

fn encounter_group_def_backing(value: &a2_content::EncounterGroupDef) -> u64 {
    let a2_content::EncounterGroupDef {
        monster: _, count: _, weight: _,
    } = value;
    0
}

fn encounter_table_def_backing(value: &a2_content::EncounterTableDef) -> u64 {
    let a2_content::EncounterTableDef {
        id: _, name, groups,
    } = value;
    string_backing(name)
        + table(groups, encounter_group_def_backing)
}

fn pattern_def_backing(value: &a2_content::PatternDef) -> u64 {
    let a2_content::PatternDef {
        id: _, name,
    } = value;
    string_backing(name)
}

fn boss_phase_def_backing(value: &a2_content::BossPhaseDef) -> u64 {
    let a2_content::BossPhaseDef {
        below_hp: _, pattern: _, hp: _,
    } = value;
    0
}

fn boss_def_backing(value: &a2_content::BossDef) -> u64 {
    let a2_content::BossDef {
        id: _, name, location: _, phases, sentinel: _, reward: _,
        recommended_power: _, xp: _, col: _, field: _, raid_min_level: _, raid_min_size: _,
    } = value;
    string_backing(name)
        + table(phases, boss_phase_def_backing)
}

fn item_kind_def_backing(value: &a2_content::ItemKindDef) -> u64 {
    let a2_content::ItemKindDef {
        id: _, name, kind: _, rarity: _, attack: _, defense: _, per_plus: _,
        max_plus: _, durability: _, heal: _, buy_price: _, sell_price: _, weapon_type: _, armor_slot: _,
    } = value;
    string_backing(name)
}

fn weapon_type_def_backing(value: &a2_content::WeaponTypeDef) -> u64 {
    let a2_content::WeaponTypeDef {id: _, name, title} = value;
    string_backing(name) + string_backing(title)
}

fn background_def_backing(value: &a2_content::BackgroundDef) -> u64 {
    let a2_content::BackgroundDef {id: _, name, title, age_min: _, age_max: _, cost: _, grants, comfort_foods, first_line} = value;
    string_backing(name) + string_backing(title) + vec_backing(grants) + vec_backing(comfort_foods) + string_backing(first_line)
}

fn cast_def_backing(value: &a2_content::CastDef) -> u64 {
    let a2_content::CastDef {id: _, gender: _, name, handle: _, real_name, tier: _, sheet, temperament, weapon_type: _, friends, combat_multiplier: _, affinities, starts, starts_with} = value;
    string_backing(name) + string_backing(real_name) + sheet_backing(sheet) + vec_backing(temperament) + vec_backing(friends) + vec_backing(affinities) + string_backing(starts) + vec_backing(starts_with)
}

fn material_def_backing(value: &a2_content::MaterialDef) -> u64 {
    let a2_content::MaterialDef {item: _, stock: _, worth: _} = value;
    0
}

fn key_def_backing(value: &a2_content::KeyDef) -> u64 {
    let a2_content::KeyDef {item: _, from: _, harvest, chance: _} = value;
    harvest.as_ref().map_or(0, |a2_content::HarvestDef {part, state: _}| string_backing(part))
}

fn ingredient_def_backing(value: &a2_content::IngredientDef) -> u64 {
    // An ingredient holds nothing of its own on the heap.
    let a2_content::IngredientDef {item: _, group: _, from: _} = value;
    0
}

fn fish_def_backing(value: &a2_content::FishDef) -> u64 {
    let a2_content::FishDef {item: _, named: _, strength: _, lore} = value;
    optional_string_backing(lore)
}

fn water_def_backing(value: &a2_content::WaterDef) -> u64 {
    let a2_content::WaterDef {id: _, name, location: _, hidden: _, describe, stock_per_day: _, named_fish: _, catches} = value;
    // A catch line holds nothing of its own on the heap.
    string_backing(name) + string_backing(describe) + vec_backing(catches)
}

fn recipe_def_backing(value: &a2_content::RecipeDef) -> u64 {
    let a2_content::RecipeDef {
        id: _, name, craft: _, station: _, tier: _, makes: _, quantity: _, difficulty: _, minutes: _,
        fuel, parts, keys, ingredients, servings: _, batch_days: _, ages: _, needs_cask: _,
    } = value;
    string_backing(name) + vec_backing(fuel) + vec_backing(parts) + vec_backing(keys) + vec_backing(ingredients)
}

fn dish_def_backing(value: &a2_content::DishDef) -> u64 {
    // A dish holds nothing of its own on the heap.
    let a2_content::DishDef {item: _, savour: _, price: _, home_food: _, genuine: _, keeps: _} = value;
    0
}

fn drink_def_backing(value: &a2_content::DrinkDef) -> u64 {
    // A drink holds nothing of its own on the heap.
    let a2_content::DrinkDef {item: _, kind: _, strength: _, heals: _} = value;
    0
}

fn tool_def_backing(value: &a2_content::ToolDef) -> u64 {
    let a2_content::ToolDef {fuel:_,burn_minutes:_,item: _, kind: _, grade_shift: _, opens} = value;
    vec_backing(opens)
}

fn furnishing_def_backing(value: &a2_content::FurnishingDef) -> u64 {
    // A furnishing holds nothing of its own on the heap.
    let a2_content::FurnishingDef {item: _, kind: _, comfort: _} = value;
    0
}

fn book_def_backing(value: &a2_content::BookDef) -> u64 {
    let a2_content::BookDef {item: _, craft: _, teaches, facts, min_proficiency: _, from: _, copies: _, price: _} = value;
    vec_backing(teaches) + table(facts, string_backing)
}

fn chest_def_backing(value: &a2_content::ChestDef) -> u64 {
    let a2_content::ChestDef {id: _, name, location: _, describe, searching_min: _, book: _, key: _, gear: _, items, col: _} = value;
    string_backing(name) + string_backing(describe) + vec_backing(items)
}

fn dwelling_def_backing(value: &a2_content::DwellingDef) -> u64 {
    let a2_content::DwellingDef {
        id: _, name, location: _, rung: _, rent_weekly: _, price: _, beds: _, comfort: _, features,
        furnish_slots: _, describe, drawback,
    } = value;
    string_backing(name) + vec_backing(features) + string_backing(describe) + string_backing(drawback)
}

fn vista_def_backing(value: &a2_content::VistaDef) -> u64 {
    let a2_content::VistaDef {id: _, name, location: _, describe, best_at} = value;
    string_backing(name) + string_backing(describe) + string_backing(best_at)
}

fn town_def_backing(value: &a2_content::TownDef) -> u64 {
    let a2_content::TownDef {
        location: _, tavern, describe, house_dish: _, house_drink: _, bathhouse_fee: _, brewhouse: _,
        kitchen_fee: _, market_day: _, grocer_lacks, rooms: _,
    } = value;
    string_backing(tavern) + string_backing(describe) + vec_backing(grocer_lacks)
}

fn household_def_backing(value: &a2_content::HouseholdDef) -> u64 {
    let a2_content::HouseholdDef {
        beds, tenures, comfort_need: _, badly_short: _, night_minutes: _, slept_well: _, slept_badly: _, evict_after: _, estate_markdown: _, estate_days: _,
        station_shift: _, warm: _, grates, census_day: _, places: _, storing, keeps, reserve_weeks: _, room_nights: _, bedtime_fatigue: _, leave_after_nights: _, heir_affinity: _,
    } = value;
    vec_backing(beds) + vec_backing(tenures) + vec_backing(grates) + vec_backing(storing) + vec_backing(keeps)
}

fn floor_life_def_backing(value: &a2_content::FloorLifeDef) -> u64 {
    let a2_content::FloorLifeDef {floor: _, weather, weather_note, scarce: _, tempering_keys} = value;
    vec_backing(weather) + string_backing(weather_note) + vec_backing(tempering_keys)
}

fn floor_def_backing(value: &a2_content::FloorDef) -> u64 {
    let a2_content::FloorDef {number: _, locations, monsters, boss: _, items, vendors, quests} = value;
    vec_backing(locations) + vec_backing(monsters) + vec_backing(items) + vec_backing(vendors) + vec_backing(quests)
}

fn feast_day_def_backing(value: &a2_content::FeastDayDef) -> u64 {
    let a2_content::FeastDayDef {id: _, name, title, day_of_year: _, describe, served: _, cook_off: _} = value;
    string_backing(name) + string_backing(title) + string_backing(describe)
}

fn errand_def_backing(value: &a2_content::ErrandDef) -> u64 {
    let a2_content::ErrandDef {
        id: _, name, title, giver: _, summary, needs, reward_book: _, reward_ingredient: _, reward_key: _, reward_col: _,
    } = value;
    string_backing(name) + string_backing(title) + string_backing(summary) + vec_backing(needs)
}

fn leisure_def_backing(value: &a2_content::LeisureDef) -> u64 {
    let a2_content::LeisureDef {
        strain, daily, grief: _, homesick: _, good_spirits: _, worn_down: _, broken: _, unfed, unrested,
        stale_per_repeat: _, fresh_days: _, stale_floor: _, company_from: _, company_bonus: _, comfort_step: _, town_comfort: _, feast_bonus: _, practice_per_hour: _,
        daylight: _, clear_eases: _, rain_indoors: _, fog_danger: _, lifestyle_fade_days: _,
        relax_from: _, urge_per_stress: _, evening_from: _, evening_urge: _, session_hours: _, daily_minutes: _, travel_from: _, walk_minutes: _,
        outing_notice_minutes: _, outing_window_minutes: _, spar_below: _, returns_days: _, day: _,
    } = value;
    vec_backing(strain) + vec_backing(daily) + vec_backing(unfed) + vec_backing(unrested)
}

fn pastime_def_backing(value: &a2_content::PastimeDef) -> u64 {
    let a2_content::PastimeDef {
        id: _, name, title, describe, needs: _, fee: _, eases_per_hour: _, leaves: _, company: _, liked_by, also_gives: _,
    } = value;
    string_backing(name) + string_backing(title) + string_backing(describe) + vec_backing(liked_by)
}

fn style_def_backing(value: &a2_content::StyleDef) -> u64 {
    let a2_content::StyleDef {name, fights_as, needs, carries} = value;
    string_backing(name) + string_backing(fights_as) + vec_backing(carries) + table(needs, |need| match need {
        a2_content::StyleNeed::Holds {any, level: _} => vec_backing(any),
        a2_content::StyleNeed::Temperament {axis: _, end: _, level: _} | a2_content::StyleNeed::Proficiency(_) | a2_content::StyleNeed::Slotted(_) => 0,
    })
}

fn vendor_stock_def_backing(value: &a2_content::VendorStockDef) -> u64 {
    let a2_content::VendorStockDef {
        item: _, price: _,
    } = value;
    0
}

fn vendor_def_backing(value: &a2_content::VendorDef) -> u64 {
    let a2_content::VendorDef {
        id: _, name, location: _, smith: _, stock,
    } = value;
    string_backing(name)
        + table(stock, vendor_stock_def_backing)
}

fn quest_fact_def_backing(value: &a2_content::QuestFactDef) -> u64 {
    let a2_content::QuestFactDef {
        kind: _, a: _, b: _,
    } = value;
    0
}

fn quest_def_backing(value: &a2_content::QuestDef) -> u64 {
    let a2_content::QuestDef {
        id: _, name, location: _, needs: _, quantity: _, reward: _,
        teaches,
    } = value;
    string_backing(name)
        + table(teaches, quest_fact_def_backing)
}

fn skill_def_backing(value: &a2_content::SkillDef) -> u64 {
    let a2_content::SkillDef {
        id: _, name,
    } = value;
    string_backing(name)
}

fn fact_kind_def_backing(value: &a2_content::FactKindDef) -> u64 {
    let a2_content::FactKindDef {
        id: _, name, args, value: _, secrecy: _, news: _,
        decay_per_day: _, price: _, lie_allowed: _, truth, track: _, floor: _,
        cap: _,
    } = value;
    string_backing(name)
        + vec_backing(args)
        + optional_string_backing(truth)
}

fn trait_def_backing(value: &a2_content::TraitDef) -> u64 {
    let a2_content::TraitDef {
        id: _, name, title, family: _, low, levels, weight: _, describe, modifiers, opposite: _, about, earned_by,
    } = value;
    string_backing(name) + string_backing(title) + table(low, string_backing) + table(levels, string_backing) + string_backing(describe) + vec_backing(modifiers) + optional_string_backing(earned_by)
        + match about {
            a2_content::TraitAbout::Knack(node) => string_backing(node),
            a2_content::TraitAbout::Feared(a2_content::FearedDef {what, creatures, places, ground}) => string_backing(what) + table(creatures, string_backing) + vec_backing(places) + vec_backing(ground),
            a2_content::TraitAbout::Nothing | a2_content::TraitAbout::Weapon(_) | a2_content::TraitAbout::Skill(_) => 0,
        }
}

fn labyrinth_def_backing(value: &a2_content::LabyrinthDef) -> u64 {
    let a2_content::LabyrinthDef {
        name, floor: _, entrance: _, levels,
    } = value;
    string_backing(name) + table(levels, |level| {
        let a2_content::LevelDef {location: _, stair: _, stair_difficulty: _, barred_by: _, describe, holds} = level;
        string_backing(describe) + string_backing(holds)
    })
}

fn drift_rule_def_backing(value: &a2_content::DriftRuleDef) -> u64 {
    let a2_content::DriftRuleDef {
        id: _, name, changes,
    } = value;
    string_backing(name)
        + vec_backing(changes)
}

fn curve_def_backing(value: &a2_content::CurveDef) -> u64 {
    let a2_content::CurveDef {
        id: _, name, curve: _,
    } = value;
    string_backing(name)
}

fn consideration_def_backing(value: &a2_content::ConsiderationDef) -> u64 {
    let a2_content::ConsiderationDef {
        id: _, name, says, input, argument: _, curve: _, weight: _,
    } = value;
    string_backing(name)
        + string_backing(says)
        + string_backing(input)
}

fn weighted_consideration_backing(value: &a2_content::WeightedConsideration) -> u64 {
    let a2_content::WeightedConsideration {
        consideration: _, gate: _,
    } = value;
    0
}

fn career_def_backing(value: &a2_content::CareerDef) -> u64 {
    let a2_content::CareerDef {
        id: _, name, slot: _, goals, considerations, settled: _,
    } = value;
    string_backing(name)
        + vec_backing(goals)
        + table(considerations, weighted_consideration_backing)
}

fn goal_abandon_def_backing(value: &a2_content::GoalAbandonDef) -> u64 {
    let a2_content::GoalAbandonDef {
        condition, days: _,
    } = value;
    string_backing(condition)
}

fn goal_def_backing(value: &a2_content::GoalDef) -> u64 {
    let a2_content::GoalDef {
        id: _, name, complete, abandon_after_failures: _, abandon_if, methods,
    } = value;
    string_backing(name)
        + string_backing(complete)
        + table(abandon_if, goal_abandon_def_backing)
        + vec_backing(methods)
}

fn step_def_backing(value: &a2_content::StepDef) -> u64 {
    let a2_content::StepDef {
        operator, selector, argument, until,
    } = value;
    let operator_backing = match operator {
        a2_content::StepOperator::Verb(_) | a2_content::StepOperator::Subgoal(_) | a2_content::StepOperator::Attend => 0,
    };
    operator_backing + optional_string_backing(selector)
        + optional_string_backing(argument)
        + optional_string_backing(until)
}

fn method_def_backing(value: &a2_content::MethodDef) -> u64 {
    let a2_content::MethodDef {
        id: _, name, says, goal: _, min_minutes: _, considerations, steps,
    } = value;
    string_backing(name)
        + string_backing(says)
        + table(considerations, weighted_consideration_backing)
        + table(steps, step_def_backing)
}

fn verb_def_backing(value: &a2_content::VerbDef) -> u64 {
    let a2_content::VerbDef {
        id: _, name, kind: _, resolver, describe, min_minutes: _,
        max_minutes: _, fatigue_per_hour: _, learns, chronicles,
    } = value;
    string_backing(name)
        + string_backing(resolver)
        + string_backing(describe)
        + vec_backing(learns)
        + vec_backing(chronicles)
}

fn rel_rule_def_backing(value: &a2_content::RelRuleDef) -> u64 {
    let a2_content::RelRuleDef {
        id: _, name, trust: _, affinity: _, respect: _, familiarity: _,
        memory: _,
    } = value;
    string_backing(name)
}

fn memory_kind_def_backing(value: &a2_content::MemoryKindDef) -> u64 {
    let a2_content::MemoryKindDef {
        id: _, name,
    } = value;
    string_backing(name)
}

fn commitment_kind_def_backing(value: &a2_content::CommitmentKindDef) -> u64 {
    let a2_content::CommitmentKindDef {
        name, grace_minutes: _,
    } = value;
    string_backing(name)
}

fn chronicle_kind_def_backing(value: &a2_content::ChronicleKindDef) -> u64 {
    let a2_content::ChronicleKindDef {
        id: _, name, significance: _, magnitude_curve: _, schema: _, consequences,
    } = value;
    string_backing(name)
        + vec_backing(consequences)
}

fn storylet_role_def_backing(value: &a2_content::StoryletRoleDef) -> u64 {
    let a2_content::StoryletRoleDef {
        name, selector, requires,
    } = value;
    string_backing(name)
        + string_backing(selector)
        + table(requires, string_backing)
}

fn storylet_def_backing(value: &a2_content::StoryletDef) -> u64 {
    let a2_content::StoryletDef {
        id: _, name, roles, requires,
        considerations, verb: _, offer: _, window_minutes: _, quantity: _, price_multiplier: _,
        base_price: _, weight: _, cooldown_minutes: _, present,
    } = value;
    string_backing(name)
        + table(roles, storylet_role_def_backing)
        + table(requires, string_backing)
        + table(considerations, weighted_consideration_backing)
        + string_backing(present)
}

fn condition_def_backing(value: &a2_content::ConditionDef) -> u64 {
    let a2_content::ConditionDef {
        id: _, name, title, slot: _, describe, lasts_minutes: _, graded: _, modifiers,
        in_a_fight, then: _,
    } = value;
    string_backing(name)
        + string_backing(title)
        + string_backing(describe)
        + vec_backing(modifiers)
        + optional_string_backing(in_a_fight)
}

fn habit_def_backing(value: &a2_content::HabitDef) -> u64 {
    let a2_content::HabitDef {
        id: _, name, title, describe, gain_per_use: _, fade_per_day: _, tolerance_at: _,
        dependence_at: _, without: _, dry_days_to_clear: _,
    } = value;
    string_backing(name)
        + string_backing(title)
        + string_backing(describe)
}

fn scale_rung_backing(value: &a2_content::ScaleRung) -> u64 {
    let a2_content::ScaleRung {
        at: _, rank, word,
    } = value;
    optional_string_backing(rank)
        + string_backing(word)
}

fn scale_def_backing(value: &a2_content::ScaleDef) -> u64 {
    let a2_content::ScaleDef {
        id: _, name, quantity, describe, below, better: _, rungs,
    } = value;
    string_backing(name)
        + string_backing(quantity)
        + string_backing(describe)
        + string_backing(below)
        + table(rungs, scale_rung_backing)
}

fn template_def_backing(value: &a2_content::TemplateDef) -> u64 {
    let a2_content::TemplateDef {
        name, text, many,
    } = value;
    string_backing(name)
        + string_backing(text)
        + optional_string_backing(many)
}

fn registry_refs_backing(value: &a2_content::RegistryRefs) -> u64 {
    let a2_content::RegistryRefs {
        inputs, selectors, conditions, predicates, resolvers, truths,
    } = value;
    table(inputs, string_backing)
        + table(selectors, string_backing)
        + table(conditions, string_backing)
        + table(predicates, string_backing)
        + table(resolvers, string_backing)
        + table(truths, string_backing)
}

fn source_file_backing(value: &a2_content::SourceFile) -> u64 {
    let a2_content::SourceFile {
        path, blake3: _,
    } = value;
    string_backing(path)
}

fn pack_meta_backing(value: &a2_content::PackMeta) -> u64 {
    let a2_content::PackMeta {
        name, format: _, sources,
    } = value;
    string_backing(name)
        + table(sources, source_file_backing)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::*;
    use crate::social::{COMMITMENT_DECODED_PAGE_CACHE,COMMITMENT_PAGE_RECORDS};
    use a2_base::ids::*;
    use a2_base::{Permille, SimTime, Signed};
    use a2_protocol::*;

    fn world() -> World { World::new(&crate::tests::fixture(), &a2_battle::BattlePack::default(), 7) }

    #[cfg(feature = "memory-audit")]
    #[test]
    fn audit_captures_growth_before_an_episode_replaces_its_old_outcome() {
        let mut world = world();world.queue.clear();world.time=SimTime(10);
        world.players[1].activity=Some(Activity {id:EpisodeId(0),action:Action::Wait {minutes:60},started:SimTime::ZERO,ends:SimTime(60),attribution:Default::default(),expedition:None});
        world.players[1].last_outcome=Some(ActionOutcome {action:Action::Wait {minutes:1},minutes:1,encounters_won:0,damage_taken:0,remedies_used:0,col:0,xp:0,loot:Vec::new(),learned:Vec::new(),events:Vec::with_capacity(1024)});
        let before=state_allocation_bound(&world);
        let (_,report)=audit(||{capture(&world);world.join_party(PlayerId(0),PlayerId(1)).unwrap();capture(&world);});
        let after=state_allocation_bound(&world);
        assert!(report.peak_bytes>before&&report.peak_bytes>after);
        let new_party=world.parties.backing(|_|0)+bytes(1,size_of::<PlayerId>());
        let new_days=vec_backing(&world.players[1].cognition.days);
        assert_eq!(report.peak_bytes,before+new_party+new_days);
        assert_eq!(world.players[1].cognition.waking_minutes,10);
        assert_eq!(world.players[1].last_outcome.as_ref().unwrap().minutes,10);
    }

    #[cfg(feature = "memory-audit")]
    #[test]
    fn audit_captures_evicted_relationship_memory_before_it_is_dropped() {
        let mut content=crate::tests::fixture();content.population.count=3;content.names.push("Three".into());content.tuning.relationship_limit=1;
        content.rel_rules[0].affinity=0;content.rel_rules[0].familiarity=0;
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);
        world.players[0].relations=vec![Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:PlayerId(1),familiarity:Permille::ZERO,trust:Signed::new(0),affinity:Signed::new(0),respect:Permille::ZERO,friend:false,last_contact:0,memories:Vec::with_capacity(1024),seen:None,dead:false,occupation:None}].into();
        let before=state_allocation_bound(&world);
        let (_,report)=audit(||{world.relation_effect(PlayerId(0),PlayerId(2),a2_content::runtime::RelRuleName::Conversation,EventId(0),None);capture(&world);});
        assert_eq!(report.peak_bytes,before);assert!(state_allocation_bound(&world)<before);
        assert_eq!(world.players[0].relations[0].to,PlayerId(2));
    }

    #[cfg(feature = "memory-audit")]
    #[test]
    fn audit_covers_scheduler_removal_and_expired_cooldown_pruning() {
        let mut world=world();world.queue.clear();
        for raw in 0..6 {world.schedule(SimTime(raw+1),EventKind::Wake {player:PlayerId(0),generation:u32::MAX});world.storylet_cooldowns.insert((StoryletId(0),[raw,u32::MAX,u32::MAX,u32::MAX]),SimTime::ZERO);}
        world.schedule(SimTime(7),EventKind::DayStart);
        let before=state_allocation_bound(&world);
        let (_,report)=audit(||world.run_until(SimTime(7)));
        assert!(report.peak_bytes>=before);assert!(state_allocation_bound(&world)<before);
        assert!(world.storylet_cooldowns.is_empty());assert_eq!(world.queue.len(),1);
    }

    #[cfg(feature = "memory-audit")]
    #[test]
    fn audit_scope_cleans_up_after_success_and_panic_and_rejects_nesting() {
        let world=world();let bound=state_allocation_bound(&world);
        let (value,report)=audit(||{capture(&world);7});assert_eq!(value,7);assert_eq!(report,MemoryAudit {peak_bytes:bound,checkpoints:1});
        assert!(std::panic::catch_unwind(||audit(||panic!("abort diagnostic"))).is_err());
        assert!(std::panic::catch_unwind(||audit(||audit(||()))).is_err());
        let (_,report)=audit(||capture(&world));assert_eq!(report,MemoryAudit {peak_bytes:bound,checkpoints:1});
    }

    #[cfg(feature = "memory-audit")]
    #[test]
    fn audited_external_input_run_preserves_the_uninstrumented_snapshot_hash() {
        fn run()->World {
            let mut world=world();world.queue.clear();world.setup_external(PlayerId(0),0).unwrap();
            world.schedule(SimTime::ZERO,EventKind::Wake {player:PlayerId(0),generation:0});world.run_until(SimTime::ZERO);
            let report=world.submit_external(PlayerId(0),Turn {acts:Vec::new(),action:Action::Wait {minutes:10}});assert!(report.action_failure.is_none());
            world.run_until(SimTime(9));world.finish_stalled();world
        }
        let normal=run();let (observed,report)=audit(run);
        assert_eq!(observed.hash(),normal.hash());assert!(report.checkpoints>1);
        assert!(report.peak_bytes>=state_allocation_bound(&observed));
    }

    #[test]
    fn spare_capacity_and_beliefs_are_resident() {
        let mut world = world();
        let before = state_allocation_bound(&world);
        let capacity = world.players[0].beliefs.capacity();
        world.players[0].beliefs.reserve_exact(capacity + 10);
        let reserved = state_allocation_bound(&world);
        assert_eq!(reserved - before, u64::try_from(world.players[0].beliefs.capacity() - capacity).unwrap() * u64::try_from(std::mem::size_of::<Belief>()).unwrap());
        world.players[0].beliefs.push(Belief {learned_event:None,evidence:Default::default(), key: FactKey {kind:FactKindId(0),a:0,b:0},value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:SimTime::ZERO,contested:false });
        assert_eq!(state_allocation_bound(&world), reserved);
        let before = state_allocation_bound(&world);
        let capacity = world.players[0].rewarded_discoveries.capacity();
        world.players[0].rewarded_discoveries.reserve_exact(capacity + 10);
        assert_eq!(state_allocation_bound(&world) - before,
            u64::try_from((world.players[0].rewarded_discoveries.capacity() - capacity) * std::mem::size_of::<LocationId>()).unwrap());
        let before = state_allocation_bound(&world);
        let capacity = world.players[0].explored_locations.capacity();
        world.players[0].explored_locations.reserve_exact(capacity + 10);
        assert_eq!(state_allocation_bound(&world) - before,
            u64::try_from((world.players[0].explored_locations.capacity() - capacity) * std::mem::size_of::<LocationId>()).unwrap());
    }

    #[test]
    fn relationships_include_memory_backing() {
        let mut world = world();
        let before = state_allocation_bound(&world);
        world.players[0].relations.push(Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:PlayerId(1),familiarity:Permille::ONE,trust:Signed::new(1),affinity:Signed::new(1),respect:Permille::ZERO,friend:false,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});
        let relation = state_allocation_bound(&world);
        assert!(relation > before);
        world.players[0].relations[0].memories.reserve_exact(8);
        assert_eq!(state_allocation_bound(&world) - relation, u64::try_from(world.players[0].relations[0].memories.capacity() * std::mem::size_of::<Memory>()).unwrap());
    }

    #[test]
    fn a_map_and_what_is_known_of_a_person_are_counted_at_their_size() {
        let mut world = world();
        let (places, ways) = (world.content.locations.len(), world.content.edges.len());
        assert_eq!(crate::map::Map::new(&world.content).backing(), u64::try_from((places.div_ceil(32) + ways.div_ceil(32)) * size_of::<u64>()).unwrap());
        let before = state_allocation_bound(&world);
        for place in 0..places { world.players[0].map.stand_in(LocationId(u16::try_from(place).unwrap())); }
        assert_eq!(state_allocation_bound(&world), before, "a map walked in full is no larger than one just begun");
        assert_eq!((size_of::<crate::map::Map>(), size_of::<Relationship>(), size_of::<Option<a2_protocol::Sighting>>(), size_of::<Option<CareerId>>()), (48, 128, 12, 4),
            "a map is 48 B in the person and 8 B for every 32 places and every 32 ways of the pack, whatever has been walked; a relationship is 128 B, 72 B before what is presumed and answered, 16 of the 72 being what is known of the person: where and when they were last seen, that they are dead, and what they do");
    }

    #[test]
    fn content_clone_and_nested_names_are_counted() {
        let mut world = world();
        let before = state_allocation_bound(&world);
        let capacity = world.content.names[0].capacity();
        std::sync::Arc::make_mut(&mut world.content).names[0].reserve_exact(capacity + 100);
        assert_eq!(state_allocation_bound(&world) - before, u64::try_from(world.content.names[0].capacity() - capacity).unwrap());
        std::sync::Arc::make_mut(&mut world.content).quests.push(a2_content::QuestDef {id:QuestId(0),name:"quest".into(),location:LocationId(0),needs:ItemKindId(0),quantity:1,reward:ItemKindId(1),teaches:Vec::new()});
        let before = state_allocation_bound(&world);
        std::sync::Arc::make_mut(&mut world.content).quests.last_mut().unwrap().teaches.reserve_exact(8);
        assert_eq!(state_allocation_bound(&world) - before,
            u64::try_from(world.content.quests.last().unwrap().teaches.capacity() * std::mem::size_of::<a2_content::QuestFactDef>()).unwrap());
    }

    #[test]
    fn held_incidents_count_their_backing_and_an_incident_has_its_stated_size() {
        use a2_protocol::{Incident,IncidentSource,IncidentStatus};
        let mut world=world();
        {let content=std::sync::Arc::make_mut(&mut world.content);content.tuning.incident_limit=4;content.incidents.push(a2_content::IncidentDef {id:IncidentKindId(0),name:String::new(),deed:None,weight:500,cap:None,lie_allowed:false});}
        let before=state_allocation_bound(&world);
        for doer in 1..=6 {world.hold_incident(PlayerId(0),Incident {kind:IncidentKindId(0),doer:PlayerId(doer),target:None,day:0,place:None,source:IncidentSource::Saw,evidence:Default::default(),confidence:Permille::ONE,hops:0,learned:SimTime::ZERO,status:IncidentStatus::Held},None);}
        let store=&world.players[0].incidents;
        assert_eq!(store.len(),4,"the store is held to its bound");
        assert_eq!(state_allocation_bound(&world)-before,store.backing());
        assert_eq!(store.backing(),u64::try_from(4*(size_of::<Incident>()+size_of::<Option<EventId>>())).unwrap(),"a full store's backing is exactly its bound");
        assert_eq!((size_of::<Incident>(),size_of::<Option<EventId>>(),size_of::<a2_model::incident::IncidentStore>()),(64,8,48),"an incident held is 64 B, 24 B of it evidence, and the event it was learned at 8 B");
        let mut heard=store.held()[0].clone();
        heard.evidence=a2_protocol::EvidenceStatus {support:[Some(a2_protocol::EvidenceId {actor:PlayerId(3),at:SimTime(9)}),None,None,None],..Default::default()}.into();
        let trail=heard.evidence.heap_bytes();assert!(trail>0,"who else said it is kept apart from the incident");
        let mut store=a2_model::incident::IncidentStore::default();
        store.take_in(heard,None,&a2_model::incident::Keeping {limit:4,kinds:&world.content.incidents,today:0,holder:PlayerId(0),relations:&[]});
        assert_eq!(store.backing(),store.held().iter().map(|incident|incident.evidence.heap_bytes()).sum::<u64>()+u64::try_from(4*(size_of::<Incident>()+size_of::<Option<EventId>>())).unwrap());
        assert_eq!(store.held()[0].evidence.heap_bytes(),trail);
    }

    #[test]
    fn held_impressions_count_their_backing_and_stay_within_the_bound() {
        use a2_content::{ImpressionAbout,ImpressionCount,ImpressionDef,ImpressionHook,ImpressionTarget};
        use a2_protocol::{Impression,Incident,IncidentSource,IncidentStatus};
        let mut world=world();
        {let content=std::sync::Arc::make_mut(&mut world.content);content.tuning.incident_limit=8;content.tuning.impression_limit=3;
            content.incidents.push(a2_content::IncidentDef {id:IncidentKindId(0),name:String::new(),deed:None,weight:500,cap:None,lie_allowed:false});
            content.impressions.push(ImpressionDef {id:ImpressionId(0),name:String::new(),says:String::new(),about:ImpressionAbout::Doer,count:ImpressionCount {kinds:vec![IncidentKindId(0)],target:ImpressionTarget::Any,sources:0b11111,at_least:1,within_days:30,min_confidence:0,roots:1},then:None,requires:None,unless:None,unless_after:false,weighs:vec![(ImpressionHook::Reply,-1)]});}
        let before=state_allocation_bound(&world);
        // Five people each did something the holder saw: five impressions could be made, and three are held.
        for doer in 1..=5 {world.hold_incident(PlayerId(0),Incident {kind:IncidentKindId(0),doer:PlayerId(doer),target:None,day:0,place:None,source:IncidentSource::Saw,evidence:Default::default(),confidence:Permille::ONE,hops:0,learned:SimTime(doer),status:IncidentStatus::Held},None);}
        let held=&world.players[0].impressions;
        assert_eq!(held.iter().map(|held|held.about.0).collect::<Vec<_>>(),[3,4,5],"the three whose support is newest");
        assert_eq!(state_allocation_bound(&world)-before,world.players[0].incidents.backing()+vec_backing(held));
        assert_eq!(vec_backing(held),u64::try_from(3*size_of::<Impression>()).unwrap(),"the list never takes more than its bound");
        assert_eq!((size_of::<Impression>(),size_of::<Vec<Impression>>()),(88,24),"an impression held is 88 B: two ids and four incident keys of 20 B, no copy of an incident");
        // At the shipped bound a person's impressions take at most 1,408 B beside the list itself.
        assert_eq!(16*size_of::<Impression>(),1408);
    }

    #[test]
    fn presumed_entries_count_their_backing_and_stay_within_the_bound() {
        use a2_protocol::{Presumed,PresumedWhat};
        let mut world=world();
        std::sync::Arc::make_mut(&mut world.content).tuning.presumed_limit=4;
        let (holder,other)=(PlayerId(0),PlayerId(1));
        world.ensure_relationship(holder,other);world.ensure_relationship(other,holder);
        let before=state_allocation_bound(&world);
        // Six facts said between the two: each holds the newest four, the lower keys going first among equals.
        for a in 0..6 {world.presume_told_fact(holder,other,FactKey {kind:FactKindId(0),a,b:0},a as i32);}
        let held=|person:PlayerId|world.players[person.index()].relations[0].presumed.iter().map(|entry|match &entry.what {PresumedWhat::Fact {fact,..}=>fact.a,PresumedWhat::Incident {..}=>unreachable!()}).collect::<Vec<_>>();
        assert_eq!((held(holder),held(other)),(vec![2,3,4,5],vec![2,3,4,5]));
        let backing=|person:PlayerId|vec_backing(&world.players[person.index()].relations[0].presumed);
        assert_eq!(state_allocation_bound(&world)-before,backing(holder)+backing(other));
        assert_eq!(backing(holder),u64::try_from(4*size_of::<Presumed>()).unwrap(),"a ring never takes more than its bound");
        assert_eq!((size_of::<Presumed>(),size_of::<a2_protocol::Answers>(),size_of::<Relationship>()),(24,30,128),
            "an entry presumed is 24 B, a relationship's answers are fifteen counts of two bytes, and a relationship grows by the ring's header and the answers to 128 B");
        // At the shipped bound a person's rings take at most 6,144 B beside the 3,584 B the edges grew by.
        assert_eq!((64*4*size_of::<Presumed>(),64*(size_of::<Relationship>()-72)),(6144,3584));
    }

    #[test]
    fn subjective_training_and_public_briefing_rows_count_their_reserved_backing() {
        let mut world=world();
        let before=state_allocation_bound(&world);
        world.players[0].mind.unproductive_training.reserve_exact(5);
        assert_eq!(state_allocation_bound(&world)-before,u64::try_from(world.players[0].mind.unproductive_training.capacity()*size_of::<a2_protocol::UnproductiveTrainingStatus>()).unwrap());
        std::sync::Arc::make_mut(&mut world.content).public_briefings.push(a2_content::PublicBriefingDef {location:LocationId(0),teaches:Vec::new()});
        let before=state_allocation_bound(&world);
        std::sync::Arc::make_mut(&mut world.content).public_briefings[0].teaches.reserve_exact(3);
        assert_eq!(state_allocation_bound(&world)-before,u64::try_from(world.content.public_briefings[0].teaches.capacity()*size_of::<a2_content::QuestFactDef>()).unwrap());
        assert_eq!((size_of::<crate::mind::Mind>(),size_of::<a2_protocol::MindStatus>(),size_of::<a2_protocol::UnproductiveTrainingStatus>()),(1176,1168,8));
    }

    #[test]
    fn kept_fights_include_record_setup_and_nested_backing() {
        use a2_battle::{ActorId,Arena,Build,CombatantSetup,Limits,Placement,Setup,SideId};
        let mut world=world();let before=state_allocation_bound(&world);
        let combatant=CombatantSetup {initial_life:None,secondary_doctrine: None,stabilized_ticks:0,damage_origin:None,origins:Vec::new(),next_injury:0,order_scope:a2_battle::OrderScope::Side,orders:Vec::with_capacity(3),company:None,id:ActorId(0),side:SideId(0),species:a2_battle::SpeciesId(0),body:a2_battle::BodyPlanId(0),attributes:Vec::with_capacity(6),build:Build::default(),
            equipment:Vec::with_capacity(2),consumables:Vec::new(),qualities:Vec::new(),injuries:Vec::with_capacity(3),start_shares:Vec::with_capacity(2),start_gauges:Vec::new(),start_statuses:Vec::new(),knowledge:Vec::new(),bonds:Vec::new(),nerve:None,
            doctrine:a2_battle::DoctrineId(0),placement:Placement::default(),leader:false,retreat_below:0,potion_below:0};
        let mut combatants=Vec::with_capacity(4);combatants.push(combatant);
        world.fights.push(crate::bridge::FightRecord {id:FightId(0),started:SimTime::ZERO,time:SimTime::ZERO,episode:EpisodeId(0),encounter_index:0,location:LocationId(0),raid:None,expedition:None,boss:None,monster:MonsterId(0),count:1,
            players:Vec::with_capacity(2),setup:Setup { opening: None,seed:0,limits:Limits {max_events:1,max_ticks:1},arena:Arena::default(),sides:Vec::with_capacity(2),combatants,script:Vec::new()},
            result:crate::bridge::FightResult::Defeated,events:Vec::with_capacity(4),significance:1,digest:[0;32],choices:Vec::new(),rewards:vec![crate::bridge::FightReward {player:PlayerId(0),xp:20,col:15,loot:Vec::with_capacity(3)}]});
        let fight=&world.fights[0];let entered=&fight.setup.combatants[0];
        let expected=world.fights.capacity()*size_of::<crate::bridge::FightRecord>()+fight.players.capacity()*size_of::<PlayerId>()+fight.events.capacity()*size_of::<EventId>()
            +fight.rewards.capacity()*size_of::<crate::bridge::FightReward>()+fight.rewards.iter().map(|reward|reward.loot.capacity()*size_of::<crate::bridge::FightLoot>()).sum::<usize>()
            +fight.setup.sides.capacity()*size_of::<a2_battle::SideSetup>()+fight.setup.combatants.capacity()*size_of::<CombatantSetup>()
            +entered.orders.capacity()*size_of::<a2_battle::ScopedOrder>()+entered.attributes.capacity()*size_of::<(a2_battle::AttributeId,i32)>()+entered.equipment.capacity()*size_of::<a2_battle::Equipped>()
            +entered.injuries.capacity()*size_of::<a2_battle::Injury>()+entered.start_shares.capacity()*size_of::<(a2_battle::GaugeId,i32)>();
        assert_eq!(state_allocation_bound(&world)-before,u64::try_from(expected).unwrap());
    }

    #[test]
    fn carried_injuries_and_build_count_toward_a_player() {
        let mut world=world();let before=state_allocation_bound(&world);
        world.players[0].fighting.injuries.reserve_exact(5);world.players[0].fighting.build.proficiency.reserve_exact(3);
        let expected=world.players[0].fighting.injuries.capacity()*size_of::<crate::bridge::Wounding>()+world.players[0].fighting.build.proficiency.capacity()*size_of::<(a2_battle::FamilyId,i32)>();
        assert_eq!(state_allocation_bound(&world)-before,u64::try_from(expected).unwrap());
    }

    #[test]
    fn held_conditions_and_habits_count_toward_a_player_and_their_definitions_toward_the_pack() {
        let mut world=world();let before=state_allocation_bound(&world);
        world.players[0].conditions.reserve_exact(MAX_CONDITIONS);world.players[0].habits.reserve_exact(MAX_HABITS);
        let expected=world.players[0].conditions.capacity()*size_of::<ActiveCondition>()+world.players[0].habits.capacity()*size_of::<HabitState>();
        assert_eq!(state_allocation_bound(&world)-before,u64::try_from(expected).unwrap());
        assert_eq!((size_of::<ActiveCondition>(),size_of::<HabitState>()),(8,8),"at their bounds a person's conditions are 80 B of backing and their habits 32 B");
        let before=state_allocation_bound(&world);
        let content=std::sync::Arc::make_mut(&mut world.content);
        content.conditions.push(a2_content::ConditionDef {id:ConditionId(0),name:String::with_capacity(3),title:String::with_capacity(5),slot:None,describe:String::with_capacity(7),lasts_minutes:1,graded:false,modifiers:Vec::with_capacity(4),in_a_fight:Some(String::with_capacity(11)),then:None});
        content.habits.push(a2_content::HabitDef {id:HabitId(0),name:String::with_capacity(13),title:String::with_capacity(17),describe:String::with_capacity(19),gain_per_use:1,fade_per_day:1,tolerance_at:1,dependence_at:2,without:ConditionId(0),dry_days_to_clear:1});
        content.scales.push(a2_content::ScaleDef {better: a2_content::ScaleBetter::Neither, id:ScaleId(0),name:String::with_capacity(23),quantity:String::with_capacity(29),describe:String::with_capacity(31),below:String::with_capacity(37),rungs:vec![a2_content::ScaleRung {at:1,rank:Some(String::with_capacity(41)),word:String::with_capacity(43)}]});
        let (conditions,habits,scales,rungs)=(content.conditions.capacity(),content.habits.capacity(),content.scales.capacity(),content.scales[0].rungs.capacity());
        let (condition,habit,scale)=(&content.conditions[0],&content.habits[0],&content.scales[0]);
        let strings:usize=[&condition.name,&condition.title,&condition.describe,condition.in_a_fight.as_ref().unwrap(),&habit.name,&habit.title,&habit.describe,&scale.name,&scale.quantity,&scale.describe,&scale.below,scale.rungs[0].rank.as_ref().unwrap(),&scale.rungs[0].word].iter().map(|text|text.capacity()).sum();
        assert!(strings>=3+5+7+11+13+17+19+23+29+31+37+41+43);
        let modifiers=condition.modifiers.capacity();
        let expected=conditions*size_of::<a2_content::ConditionDef>()+habits*size_of::<a2_content::HabitDef>()+scales*size_of::<a2_content::ScaleDef>()+rungs*size_of::<a2_content::ScaleRung>()
            +modifiers*size_of::<a2_content::stats::ModifierDef>()+strings;
        assert_eq!(state_allocation_bound(&world)-before,u64::try_from(expected).unwrap());
    }

    #[test]
    fn a_sheet_counts_toward_its_person_and_what_it_is_dealt_from_toward_the_pack() {
        let mut world=world();let before=state_allocation_bound(&world);
        world.players[0].sheet.traits.reserve_exact(12);
        assert_eq!(state_allocation_bound(&world)-before,u64::try_from(world.players[0].sheet.traits.capacity()*size_of::<(TraitId,u8)>()).unwrap());
        assert_eq!((size_of::<crate::sheet::Sheet>(),size_of::<(TraitId,u8)>()),(32,4),"a sheet is 32 B in the person and 4 B for each trait held");
        let before=state_allocation_bound(&world);
        let content=std::sync::Arc::make_mut(&mut world.content);
        content.traits.push(a2_content::TraitDef {title:String::with_capacity(3),low:vec![String::with_capacity(5)],levels:vec![String::with_capacity(7)],describe:String::with_capacity(11),modifiers:Vec::with_capacity(2),about:a2_content::TraitAbout::Feared(a2_content::FearedDef {what:String::with_capacity(13),creatures:Vec::new(),places:Vec::new(),ground:Vec::new()}),..a2_content::TraitDef::axis(TraitId(0),"")});
        content.weapon_types.push(a2_content::WeaponTypeDef {id:WeaponTypeId(0),name:String::with_capacity(17),title:String::with_capacity(19)});
        content.backgrounds.push(a2_content::BackgroundDef {id:BackgroundId(1),name:String::with_capacity(23),title:String::with_capacity(29),age_min:1,age_max:2,cost:0,grants:Vec::with_capacity(3),comfort_foods:Vec::with_capacity(4),first_line:String::with_capacity(31)});
        content.comfort_foods.push(String::with_capacity(37));
        content.population.weapon_types.reserve_exact(5);content.population.buys.reserve_exact(6);
        let def=&content.traits[0];
        let strings=def.title.capacity()+def.low[0].capacity()+def.levels[0].capacity()+def.describe.capacity()+match &def.about {a2_content::TraitAbout::Feared(feared)=>feared.what.capacity(),_=>0}
            +content.weapon_types[0].name.capacity()+content.weapon_types[0].title.capacity()+content.backgrounds[1].name.capacity()+content.backgrounds[1].title.capacity()+content.backgrounds[1].first_line.capacity()+content.comfort_foods.last().unwrap().capacity();
        assert!(strings>=3+5+7+11+13+17+19+23+29+31+37);
        // The fixture already has one background and one dish, so those two tables grew from one entry.
        let expected=content.traits.capacity()*size_of::<a2_content::TraitDef>()+(def.low.capacity()+def.levels.capacity())*size_of::<String>()+def.modifiers.capacity()*size_of::<a2_content::stats::ModifierDef>()
            +content.weapon_types.capacity()*size_of::<a2_content::WeaponTypeDef>()+(content.backgrounds.capacity()-1)*size_of::<a2_content::BackgroundDef>()+(content.comfort_foods.capacity()-1)*size_of::<String>()
            +content.backgrounds[1].grants.capacity()*size_of::<(TraitId,u8)>()+content.backgrounds[1].comfort_foods.capacity()*size_of::<ComfortFoodId>()
            +content.population.weapon_types.capacity()*size_of::<(WeaponTypeId,u16)>()+content.population.buys.capacity()*size_of::<(a2_content::Purchase,u16)>()+strings;
        assert_eq!(state_allocation_bound(&world)-before,u64::try_from(expected).unwrap());
    }

    #[test]
    fn the_tables_of_a_floors_life_count_toward_the_pack_with_what_each_holds() {
        use a2_base::ids::{ItemKindId,LocationId,RecipeId,WaterId};
        use a2_content::{BookDef,CatchDef,IngredientNeed,Made,Origin,RecipeDef,Stock,WaterDef};
        let mut world=world();let before=state_allocation_bound(&world);
        let content=std::sync::Arc::make_mut(&mut world.content);
        content.waters.push(WaterDef {id:WaterId(0),name:String::with_capacity(3),location:LocationId(0),hidden:false,describe:String::with_capacity(5),stock_per_day:1,named_fish:None,catches:Vec::with_capacity(4)});
        content.recipes.push(RecipeDef {id:RecipeId(0),name:String::with_capacity(7),craft:SkillId(0),station:a2_content::Station::Forge,tier:a2_content::ItemRarity::Common,makes:Made::Item(ItemKindId(0)),quantity:1,difficulty:0,minutes:1,
            fuel:Vec::with_capacity(2),parts:Vec::with_capacity(3),keys:Vec::with_capacity(5),ingredients:Vec::with_capacity(6),servings:None,batch_days:0,ages:false,needs_cask:false});
        content.books.push(BookDef {item:ItemKindId(0),craft:None,teaches:Vec::with_capacity(7),facts:vec![String::with_capacity(13)],min_proficiency:0,from:Origin::Shop(None),copies:None,price:None});
        let (water,recipe,book)=(&content.waters[0],&content.recipes[0],&content.books[0]);
        let strings=water.name.capacity()+water.describe.capacity()+recipe.name.capacity()+book.facts[0].capacity();
        assert!(strings>=3+5+7+13);
        let expected=content.waters.capacity()*size_of::<WaterDef>()+water.catches.capacity()*size_of::<CatchDef>()
            +content.recipes.capacity()*size_of::<RecipeDef>()+recipe.fuel.capacity()*size_of::<(Stock,u16)>()+recipe.parts.capacity()*size_of::<(a2_content::Part,u16)>()+recipe.keys.capacity()*size_of::<(ItemKindId,u16)>()+recipe.ingredients.capacity()*size_of::<(IngredientNeed,u16)>()
            +content.books.capacity()*size_of::<BookDef>()+book.teaches.capacity()*size_of::<RecipeId>()+book.facts.capacity()*size_of::<String>()+strings;
        assert_eq!(state_allocation_bound(&world)-before,u64::try_from(expected).unwrap());
    }

    #[test]
    fn daily_life_counts_what_each_person_and_the_world_keep_for_it() {
        use a2_base::ids::{ItemId,PlayerId,RecipeId};
        use crate::life::{Batch,ChestState,DwellingState,Graded,Home,Larder,Leisure,Lot,LotHeld,Making,Record,WaterState,MAX_LOTS_HELD,MAX_PANTRY,MAX_RECORDS};
        let mut world=world();let before=state_allocation_bound(&world);
        world.players[0].making.recipes.reserve_exact(6);world.players[0].making.taken.reserve_exact(3);world.players[0].larder.pantry.reserve_exact(MAX_PANTRY);world.players[0].larder.angling.records.reserve_exact(MAX_RECORDS);world.players[0].larder.lots.reserve_exact(MAX_LOTS_HELD);
        world.waters.reserve_exact(3);world.chests.reserve_exact(4);world.batches.reserve_exact(2);world.lots.reserve_exact(5);
        world.dwellings.push(DwellingState {tenants:Vec::with_capacity(3),paid_through_day:0,furnishings:Vec::with_capacity(5),..DwellingState::default()});
        let (player,dwelling)=(&world.players[0],&world.dwellings[0]);
        let expected=player.making.recipes.capacity()*size_of::<RecipeId>()+player.making.taken.capacity()*size_of::<(a2_base::ids::ItemKindId,u16)>()+player.larder.pantry.capacity()*size_of::<Graded>()+player.larder.angling.records.capacity()*size_of::<Record>()+player.larder.lots.capacity()*size_of::<LotHeld>()
            +world.lots.capacity()*size_of::<Lot>()+world.waters.capacity()*size_of::<WaterState>()+world.chests.capacity()*size_of::<ChestState>()+world.batches.capacity()*size_of::<Batch>()
            +world.dwellings.capacity()*size_of::<DwellingState>()+dwelling.tenants.capacity()*size_of::<PlayerId>()+dwelling.furnishings.capacity()*size_of::<ItemId>();
        assert_eq!(state_allocation_bound(&world)-before,u64::try_from(expected).unwrap());
        assert_eq!((size_of::<Player>(),size_of::<Making>(),size_of::<Larder>(),size_of::<Home>(),size_of::<Leisure>(),size_of::<crate::life::Apothecary>(),size_of::<RecipeId>(),size_of::<Graded>(),size_of::<Record>(),size_of::<LotHeld>(),size_of::<Lot>()),(4320,272,376,36,144,120,2,6,4,8,20),"a native player is 4,256 B inline, including the 16 B of settled-day times, the 48 B incident store and the 24 B list of impressions, including 68 B of optional membership, 112 B of romance, 40 B of armor slots, the 144 B fighting carry, the 104 B activity, the 136 B last outcome and the 320 B larder with 64 B of countryside state, 20 B of stalking tally, 8 B of sitting, the named dish and the praise, houses and bad-serving handles, and the shelves count ammunition kinds beside remedies; gender and field repacking use existing padding. Recipe, pantry, catch and followed-lot backing retain their separately counted 2, 6, 4 and 8 B entries; the world keeps 20 B per followed lot");
    }

    #[test]
    fn nerve_counts_reserved_ledger_and_mark_provenance() {
        use crate::life::nerve::{Course,LedgerLine,MarkGrade};
        let mut world=world();let before=state_allocation_bound(&world);
        world.players[0].nerve.course.recent.reserve_exact(16);world.players[0].nerve.course.marks.reserve_exact(6);
        assert_eq!(state_allocation_bound(&world)-before,u64::try_from(16*size_of::<LedgerLine>()+6*size_of::<MarkGrade>()).unwrap());
        eprintln!("campaign sizes: belief={} evidence={} loss={} relationship={} player={} course={} nerve={} mark={}",size_of::<crate::Belief>(),size_of::<a2_protocol::EvidenceStatus>(),size_of::<a2_protocol::LossStatus>(),size_of::<crate::state::Relationship>(),size_of::<Player>(),size_of::<Course>(),size_of::<crate::life::leisure::Nerve>(),size_of::<MarkGrade>());
        assert_eq!((size_of::<Course>(),size_of::<crate::life::leisure::Nerve>(),size_of::<LedgerLine>(),size_of::<MarkGrade>(),size_of::<crate::expedition::MemberNerve>(),size_of::<crate::expedition::NerveStage>()),(192,344,12,28,16,12));
        // A belief is the largest thing a person holds many of; it keeps the evidence most beliefs lack packed behind one pointer.
        assert_eq!((size_of::<crate::Belief>(),size_of::<a2_protocol::EvidenceStatus>(),size_of::<Option<EventId>>()),(64,136,8));
    }

    #[test]
    fn a_person_keeps_eight_bytes_for_each_day_they_were_asked_what_to_do_on() {
        use crate::state::DayMark;
        let mut world=world();let before=state_allocation_bound(&world);
        world.players[0].days.reserve_exact(365);
        assert_eq!(size_of::<DayMark>(),8,"a day, a level, what was held and a purse");
        assert_eq!(state_allocation_bound(&world)-before,365*8,"a year of days is 2,920 B a person");
    }

    #[test]
    fn an_expedition_counts_its_people_and_while_it_is_told_its_path_and_log() {
        use crate::expedition::{Band,Detail,Ending,Expedition,LogEntry,Tally};
        let mut world=world();let before=state_allocation_bound(&world);
        let outing=|detail|Expedition {nerve:Vec::new(),id:ExpeditionId(0),started:SimTime::ZERO,ended:Some(SimTime(60)),origin:LocationId(0),deepest:LocationId(0),depth:0,leader:PlayerId(0),purpose:None,company:Band::Alone,members:Vec::with_capacity(3),lost:Vec::with_capacity(1),ending:Ending::Home,tally:Tally::default(),significance:0,detail};
        world.expeditions.reserve_exact(2);
        world.expeditions.push(outing(None));
        world.expeditions.push(outing(Some(Box::new(Detail {nerve:Vec::new(),path:Vec::with_capacity(5),log:Vec::with_capacity(7),unlogged:0}))));
        world.told.reserve_exact(4);
        let expected=2*(size_of::<usize>()+size_of::<Expedition>()+2*size_of::<usize>())+2*4*size_of::<PlayerId>()+size_of::<Detail>()+5*size_of::<(SimTime,LocationId)>()+7*size_of::<LogEntry>()+4*size_of::<ExpeditionId>();
        assert_eq!(state_allocation_bound(&world)-before,u64::try_from(expected).unwrap());
        assert_eq!(size_of::<crate::expedition::OutingCounts>(),88,"every ended outing is counted in 88 B the world holds once");
        // What the world keeps of a dungeon: one entry for each trap and each hidden room of the pack.
        let dungeon=state_allocation_bound(&world);
        world.traps.reserve_exact(5);world.rooms.reserve_exact(3);
        assert_eq!(state_allocation_bound(&world)-dungeon,u64::try_from(5*size_of::<crate::dungeon::TrapState>()+3*size_of::<crate::dungeon::RoomState>()).unwrap());
        assert_eq!((size_of::<crate::dungeon::TrapState>(),size_of::<crate::dungeon::RoomState>()),(12,16),"a trap is 12 B of state and a hidden room 16 B");
        assert_eq!((size_of::<Expedition>(),size_of::<Tally>(),size_of::<Detail>(),size_of::<LogEntry>(),size_of::<(SimTime,LocationId)>(),size_of::<ChronicleEvent>(),size_of::<Activity>()),(168,36,80,36,8,112,104),
            "an expedition that is over, weighed something and is not told is 168 B, 36 B of it its tally, and 4 B for each of its people and again for each it lost; one that is out or told keeps 80 B more, 8 B for each place it came to and 36 B for each line of its log; a chronicle event is 112 B with its typed fact and second-number slots, and an action is 104 B, 8 B of each the expedition it belongs to");
    }

    #[test]
    fn only_chronicle_backing_is_excluded() {
        let mut world = world();
        let before = state_allocation_bound(&world);
        world.chronicle.push(ChronicleEvent {id:EventId(0),time:SimTime::ZERO,kind:ChronicleKindId(0),actors:vec![PlayerId(0);100],location:LocationId(0),reasons:Vec::with_capacity(100),item:None,commitment:None,value:0,expedition:None,fact:None,second:None});
        world.chronicle.reserve_exact(100);
        assert_eq!(state_allocation_bound(&world), before);
        let propagation_before=world.propagation.allocation_bytes();
        world.propagation.push(PropagationRecord::new(SimTime::ZERO,PlayerId(0),FactKey {kind:FactKindId(0),a:0,b:0},0,Permille::ZERO,Source::Observed,0));
        let propagation = state_allocation_bound(&world);
        assert_eq!(propagation - before, world.propagation.allocation_bytes()-propagation_before);
        world.input_log.reserve_exact(5);
        let inputs = state_allocation_bound(&world);
        assert_eq!(inputs - propagation, u64::try_from(world.input_log.capacity() * std::mem::size_of::<InputRecord>()).unwrap());
        world.traces.reserve_exact(5);
        assert_eq!(state_allocation_bound(&world) - inputs, u64::try_from(world.traces.capacity() * std::mem::size_of::<DecisionRecord>()).unwrap());
    }

    #[test]
    fn tree_entries_and_cognition_backing_are_resident() {
        let mut world = world();
        let before = state_allocation_bound(&world);
        for raw in 1..7 { world.players[0].inventory.insert(ItemKindId(raw), 1); }
        assert!(state_allocation_bound(&world) > before);
        let before = state_allocation_bound(&world);
        for raw in 0..6 { world.players[0].drift_week.insert(TraitId(raw), DriftWeek::default()); }
        assert!(state_allocation_bound(&world) > before);
        let before = state_allocation_bound(&world);
        world.players[0].mind.recent_shock = Some(ShockStatus {event:EventId(0),time:SimTime::ZERO});
        assert_eq!(state_allocation_bound(&world), before);
        let tree = state_allocation_bound(&world);
        world.players[0].cognition.days.reserve_exact(20);
        world.players[0].cognition.current_intentions.reserve_exact(4);
        let cognition = &world.players[0].cognition;
        assert_eq!(state_allocation_bound(&world) - tree,
            u64::try_from(cognition.days.capacity() * std::mem::size_of::<crate::cognition_metrics::DayPersistence>()
                + cognition.current_intentions.capacity() * std::mem::size_of::<(MethodId,SimTime,u32)>()).unwrap());
        let buffers = state_allocation_bound(&world);
        for raw in 1..7 { world.players[0].cognition.intention_durations.record_completed_intention(raw * 30); }
        assert!(state_allocation_bound(&world) > buffers);
    }

    #[test]
    fn tree_node_bound_covers_empty_root_and_minimum_occupancy_boundaries() {
        assert_eq!(tree_node_bound(0), 1);
        assert_eq!(tree_node_bound(1), 1);
        assert_eq!(tree_node_bound(5), 1);
        assert_eq!(tree_node_bound(6), 2);
        assert_eq!(tree_node_bound(10), 2);
        assert_eq!(tree_node_bound(11), 3);
        assert_eq!(tree_node_bound(100), 20);
        assert_eq!(tree_node_bound(101), 21);
    }

    #[test]
    fn tree_map_and_set_bounds_cover_the_pinned_node_layout_after_insertion_and_deletion() {
        use std::mem::MaybeUninit;
        use std::ptr::NonNull;
        // The pinned tree stores the header and eleven key/value slots in every
        // leaf, with twelve additional child pointers in an internal node.
        #[repr(C)]
        struct Leaf<K,V> {parent:Option<NonNull<()>>,parent_idx:MaybeUninit<u16>,len:u16,keys:[MaybeUninit<K>;11],values:[MaybeUninit<V>;11]}
        #[repr(C)]
        struct Internal<K,V> {leaf:Leaf<K,V>,edges:[MaybeUninit<NonNull<()>>;12]}
        fn check<K,V>() {
            assert!(tree_nodes_backing::<K,V>(1)>=bytes(1,size_of::<Leaf<K,V>>()));
            assert!(tree_nodes_backing::<K,V>(1)>=bytes(1,size_of::<Internal<K,V>>()));
        }
        #[repr(align(64))]
        struct Aligned {_padding:[u8;65]}
        check::<u8,()>();check::<u32,u16>();check::<u64,Vec<u8>>();check::<Aligned,Aligned>();
        let mut map=BTreeMap::new();let mut set=BTreeSet::new();
        for key in 0..257u32 {
            map.insert(key,());set.insert(key);
            assert_eq!(tree_backing(&map),tree_set_backing(&set));
            assert!(tree_set_backing(&set)>=bytes(tree_node_bound(set.len()),size_of::<Internal<u32,()>>()));
        }
        for key in (0..257u32).step_by(2).chain((1..257u32).step_by(2)) {
            map.remove(&key);set.remove(&key);
            assert_eq!(tree_backing(&map),tree_set_backing(&set));
            assert!(tree_set_backing(&set)>=bytes(tree_node_bound(set.len()),size_of::<Internal<u32,()>>()));
        }
        assert!(map.is_empty()&&set.is_empty());
        assert!(tree_set_backing(&set)>=bytes(1,size_of::<Leaf<u32,()>>()));
    }

    #[test]
    fn episode_attribution_counts_reserved_causes_and_fixed_metrics_inline() {
        let mut world = world();
        world.players[0].activity = Some(Activity {
            id: EpisodeId(0), action: Action::Wait {minutes:1}, started: SimTime::ZERO,
            ends: SimTime(1), attribution: EpisodeAttribution::default(), expedition: None,
        });
        let before = state_allocation_bound(&world);
        let attribution = &mut world.players[0].activity.as_mut().unwrap().attribution;
        attribution.wrong_belief_causes.reserve_exact(4);
        let capacity = attribution.wrong_belief_causes.capacity();
        let reserved = state_allocation_bound(&world);
        assert_eq!(reserved - before, bytes(capacity, size_of::<EventId>()));
        let attribution = &mut world.players[0].activity.as_mut().unwrap().attribution;
        attribution.wrong_belief_causes.push(EventId(0));
        attribution.known = true;
        attribution.injured = true;
        attribution.harm = Some(EventId(0));
        world.misinformation_metrics = crate::shared::Shared::from(MisinformationMetrics {
            injured_episodes:100, attributed_harms:50, unknown_episodes:25,
        });
        assert_eq!(state_allocation_bound(&world), reserved);
    }

    #[test]
    fn global_combat_metric_maps_count_backing_but_not_counter_magnitude() {
        let mut world = world();
        let before = state_allocation_bound(&world);
        for difference in -1..5 { world.combat_metrics.bands.insert((difference, 1), EncounterCounts {attempts:1,deaths:0}); }
        let bands = state_allocation_bound(&world);
        assert!(bands > before);
        for level in 1..7 { world.combat_metrics.wins_by_level.insert(level, 1); }
        let wins = state_allocation_bound(&world);
        assert!(wins > bands);
        let counts = world.combat_metrics.bands.get_mut(&(-1, 1)).unwrap();
        counts.attempts = 100;
        counts.deaths = 10;
        *world.combat_metrics.wins_by_level.get_mut(&1).unwrap() = 100;
        assert_eq!(state_allocation_bound(&world), wins);
    }

    #[test]
    fn a_goal_counts_what_its_abandonment_record_holds() {
        let mut world = world();
        world.players[0].mind.goals.push(GoalStatus {kind:GoalKindId(0),origin:GoalOrigin::Career(CareerId(0)),target:0,priority:0,progress:Permille::ZERO,failures:0,abandonment:Vec::new(),created:SimTime::ZERO});
        let before = state_allocation_bound(&world);
        world.players[0].mind.goals[0].abandonment.reserve_exact(4);
        assert_eq!(state_allocation_bound(&world) - before,
            u64::try_from(world.players[0].mind.goals[0].abandonment.capacity() * std::mem::size_of::<GoalAbandonStatus>()).unwrap());
    }

    #[test]
    fn intention_steps_count_nested_acts_proposals_and_strings() {
        let mut world = world();
        let before = state_allocation_bound(&world);
        world.players[0].mind.intention = Some(IntentionStatus {goal:0,method:MethodId(0),step:0,steps:vec![BoundStep::Act(Act::Propose {to:PlayerId(1),proposal:Proposal::Exchange {give:Bundle {goods:Vec::with_capacity(8)},want:Bundle {goods:Vec::with_capacity(9)},at:LocationId(0),window:Window {start:SimTime::ZERO,end:SimTime(60)}},via:None}),BoundStep::Action(Action::WriteGuide {facts:Vec::with_capacity(10)})].into_iter().collect(),last_step_at:SimTime::ZERO,assumptions:Default::default(),utility:0,started:SimTime::ZERO,protected_until:SimTime::ZERO,failures:0,reasons:vec![Reason {reference:ReasonRef::Consideration {id:ConsiderationId(0),name:"reason".into()},weight:1}].into_iter().collect()}).into();
        let mut intention=std::mem::take(&mut world.players[0].mind.intention).into_status().unwrap();
        intention.steps.push(BoundStep::Repeat {action:Action::WriteGuide {facts:Vec::with_capacity(12)},until:a2_base::Condition::Ongoing,goal:GoalKindId(0),target:0});
        intention.steps.push(BoundStep::Pending {method:MethodId(0),step:0,goal:GoalKindId(0),target:0});
        world.players[0].mind.intention=Some(intention).into();
        let nested = state_allocation_bound(&world);
        assert!(nested > before);
        let mut intention=std::mem::take(&mut world.players[0].mind.intention).into_status().unwrap();
        let BoundStep::Act(Act::Propose {proposal:Proposal::Exchange {give,..},..}) = &mut intention.steps[0] else {panic!("proposal step")};
        let capacity = give.goods.capacity();
        give.goods.reserve_exact(capacity + 10);
        let increase = (give.goods.capacity() - capacity) * std::mem::size_of::<Good>();
        world.players[0].mind.intention=Some(intention).into();
        assert_eq!(state_allocation_bound(&world) - nested, u64::try_from(increase).unwrap());
        let nested = state_allocation_bound(&world);
        let mut intention=std::mem::take(&mut world.players[0].mind.intention).into_status().unwrap();
        let BoundStep::Repeat {action:Action::WriteGuide {facts},until,goal:_,target:_} = &mut intention.steps[2] else {panic!("repeat step")};
        let capacity = facts.capacity();
        facts.reserve_exact(capacity + 10);
        let fact_bytes = (facts.capacity() - capacity) * std::mem::size_of::<FactRef>();
        *until = a2_base::Condition::FatigueHigh;
        world.players[0].mind.intention=Some(intention).into();
        assert_eq!(state_allocation_bound(&world) - nested, u64::try_from(fact_bytes).unwrap());
    }

    #[cfg(feature = "memory-audit")]
    #[test]
    fn validation_decoded_page_peak_is_folded_after_the_worker_joins() {
        let mut world = world();
        let base = world.standing.commitments.len();
        let events = u32::try_from(world.chronicle.len()).unwrap();
        let count = (COMMITMENT_DECODED_PAGE_CACHE + 1) * COMMITMENT_PAGE_RECORDS;
        let kind = world.content.chronicle_kinds.iter().find(|kind| kind.name == "commitment-kept").expect("fixture declares commitment-kept").id;
        for offset in 0..count {
            let id = u32::try_from(base + offset).unwrap();
            world.standing.commitments.push(Commitment {
                id: CommitmentId(id), created: SimTime::ZERO, created_by: PlayerId(0), recipient: PlayerId(0),
                proposal: Proposal::Meet { at: LocationId(0), window: Window { start: SimTime::ZERO, end: SimTime(1) } },
                window: Window { start: SimTime::ZERO, end: SimTime(1) }, location: None, obligations: Vec::new(),
                phase: CPhase::Closed, via: None, receipt: Some(EventId(events + u32::try_from(offset).unwrap())),
            });
        }
        for offset in 0..count {
            let id = events + u32::try_from(offset).unwrap();
            world.chronicle.push(ChronicleEvent {
                id: EventId(id), time: SimTime::ZERO, kind, actors: vec![PlayerId(0)], location: LocationId(0),
                reasons: Vec::new(), item: None, commitment: Some(CommitmentId(u32::try_from(base + offset).unwrap())),
                value: 0, expedition: None, fact: None, second: None,
            });
        }
        world.standing.commitments.seal_all_terminal();
        let (valid, audit) = audit(|| {
            let valid = std::thread::scope(|scope| scope.spawn(|| world.validate_invariants()).join().expect("validation worker panicked"));
            capture(&world);
            valid
        });
        let settled = state_allocation_bound(&world);
        let page = u64::try_from(size_of::<Commitment>() * COMMITMENT_PAGE_RECORDS).unwrap();
        assert!(audit.peak_bytes.saturating_sub(settled) >= page, "peak {} settled {settled} page {page} validation {valid:?}", audit.peak_bytes);
    }

    #[test]
    #[ignore]
    fn memory_architecture_audit() {
        use a2_model::state::{Belief, Relationship};
        use a2_protocol::{EvidenceId, EvidenceStatus, Incident};
        use crate::state::{Commitment, ChronicleEvent};
        println!("=== STRUCT SIZES (bytes) ===");
        println!("  Player={} Belief={} EvidenceStatus={} Option<EvidenceId>={} Incident={} Relationship={} Commitment={} ChronicleEvent={}",
            size_of::<Player>(), size_of::<Belief>(), size_of::<EvidenceStatus>(), size_of::<Option<EvidenceId>>(),
            size_of::<Incident>(), size_of::<Relationship>(), size_of::<Commitment>(), size_of::<ChronicleEvent>());
        let dir = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../content"));
        let release = a2_cardinal::release::compile_release(a2_cardinal::release::BuildOptions {
            world: dir.clone(), battle: dir.clone(), narration: dir, overlays: Vec::new(),
            players: Some(100), floors: Some(10), calibration: None,
        }, &a2_release::EngineDescriptor::current()).unwrap();
        let packs = release.packs();
        let mut world = World::new_shared(packs.content().clone(), packs.battle().clone(), 1);
        world.run_until(a2_base::SimTime(10 * a2_base::time::MINUTES_PER_DAY));
        let n = world.players.len() as u64;
        let inline_players = vec_backing(&world.players);
        let mut beliefs_b = 0u64; let mut beliefs_cnt = 0u64; let mut beliefs_empty_trail = 0u64;
        let mut incidents_b = 0u64; let mut incidents_cnt = 0u64; let mut incidents_empty_trail = 0u64;
        let mut rels_b = 0u64; let mut rels_cnt = 0u64; let mut rels_mem_b = 0u64; let mut rels_pres_b = 0u64;
        let mut btrees_b = 0u64; let mut mind_b = 0u64; let mut cog_b = 0u64; let mut map_b = 0u64; let mut life_b = 0u64; let mut days_b = 0u64;
        for p in &world.players {
            beliefs_b += vec_backing(&p.beliefs) + p.beliefs.iter().map(|b| b.evidence.heap_bytes()).sum::<u64>();
            beliefs_cnt += p.beliefs.len() as u64;
            beliefs_empty_trail += p.beliefs.iter().filter(|b| !b.evidence.has_trail()).count() as u64;
            incidents_b += p.incidents.backing();
            incidents_cnt += p.incidents.held().len() as u64;
            incidents_empty_trail += p.incidents.held().iter().filter(|i| !i.evidence.has_trail()).count() as u64;
            rels_b += vec_backing(&p.relations);
            rels_cnt += p.relations.len() as u64;
            for r in &p.relations { rels_mem_b += vec_backing(&r.memories); rels_pres_b += vec_backing(&r.presumed); }
            btrees_b += tree_backing(&p.inventory) + tree_backing(&p.proficiency) + tree_backing(&p.traits)
                + tree_backing(&p.base_traits) + tree_backing(&p.trait_drift) + tree_backing(&p.pending_drift) + tree_backing(&p.drift_week);
            mind_b += mind_backing(&p.mind);
            cog_b += cognition_backing(&p.cognition);
            map_b += p.map.backing();
            life_b += p.making.backing() + p.larder.backing() + p.home.backing() + p.nerve.leisure.backing() + p.apothecary.backing();
            days_b += vec_backing(&p.days);
        }
        let players_total = players_allocation(&world.players);
        let accounted = inline_players + beliefs_b + incidents_b + rels_b + rels_mem_b + rels_pres_b + btrees_b + mind_b + cog_b + map_b + life_b + days_b;
        println!("=== FIXTURE {}p 10d PLAYER BREAKDOWN (bytes/player) ===", n);
        println!("  players_total={} ({}/p)", players_total, players_total / n);
        println!("  inline_Player={} ({}/p)", inline_players, inline_players / n);
        println!("  beliefs={} ({}/p, avg_cnt={}, empty_trail={}%)", beliefs_b, beliefs_b / n, beliefs_cnt / n, if beliefs_cnt > 0 { beliefs_empty_trail * 100 / beliefs_cnt } else { 100 });
        println!("  incidents={} ({}/p, avg_cnt={}, empty_trail={}%)", incidents_b, incidents_b / n, incidents_cnt / n, if incidents_cnt > 0 { incidents_empty_trail * 100 / incidents_cnt } else { 100 });
        println!("  relations_vec={} ({}/p, avg_cnt={}) memories={} ({}/p) presumed={} ({}/p)", rels_b, rels_b / n, rels_cnt / n, rels_mem_b, rels_mem_b / n, rels_pres_b, rels_pres_b / n);
        println!("  7_btrees_bound={} ({}/p)", btrees_b, btrees_b / n);
        println!("  mind={} ({}/p) cognition={} ({}/p) map={} ({}/p) life={} ({}/p) days={} ({}/p)", mind_b, mind_b / n, cog_b, cog_b / n, map_b, map_b / n, life_b, life_b / n, days_b, days_b / n);
        println!("  rest_of_player={} ({}/p)", players_total.saturating_sub(accounted), players_total.saturating_sub(accounted) / n);
    }
}
