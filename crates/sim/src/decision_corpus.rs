use std::{cell::RefCell, collections::{BTreeMap, BTreeSet}};

use a2_base::{SimTime, ids::{CommitmentId, EventId, PlayerId}};
use a2_protocol::{Observation, Proposal, Turn, TurnReport};
use serde::{Deserialize, Serialize};

use crate::{World, view::AgentView};

#[derive(Default)]
pub struct ReplayInputs {
    pub open_calls: Vec<CommitmentId>,
    pub decisions: Vec<DecisionInput>,
    pub muster: BTreeMap<CommitmentId, (SimTime, Vec<(PlayerId, Option<&'static str>)>)>,
    pub attempts: BTreeMap<EventId, EventId>,
}

#[derive(Serialize, Deserialize)]
pub struct DecisionInput {
    pub minute: SimTime,
    pub before_review: Observation,
    pub before_decide: Observation,
    pub chosen: Turn,
    pub applied: TurnReport,
    pub next_free: Option<SimTime>,
}

struct Capture {
    floor: u8,
    min_level: u8,
    from: SimTime,
    cap: usize,
    per_player: usize,
    per_hour: usize,
    focus: BTreeSet<PlayerId>,
    hours: BTreeMap<u32, usize>,
    counts: BTreeMap<PlayerId, usize>,
    observed: ReplayInputs,
}

thread_local! {
    static ACTIVE: RefCell<Option<Capture>> = const { RefCell::new(None) };
}

struct ClearCapture;

impl Drop for ClearCapture {
    fn drop(&mut self) { ACTIVE.with(|active| { active.borrow_mut().take(); }); }
}

pub fn capture(world: &mut World, from: SimTime, until: SimTime, floor: u8, min_level: u8, cap: usize, per_player: usize, focus: BTreeSet<PlayerId>) -> Result<ReplayInputs, &'static str> {
    if world.barrier_enabled() || world.pending_decision().is_some() { return Err("decision capture requires a native serial world"); }
    if world.time > from || from >= until || cap == 0 || per_player == 0 { return Err("invalid capture bounds"); }
    ACTIVE.with(|active| {
        let mut active = active.borrow_mut();
        if active.is_some() { return Err("nested decision capture"); }
        let buckets = (until.0 - from.0).div_ceil(60) as usize;
        let open_calls = world.live_commitments.raid_calls(&world.standing.commitments).filter_map(|call| {
            let Proposal::RaidSignup { boss } = call.proposal else { return None; };
            (world.content.runtime.floor_of(world.content.bosses[boss.index()].location)==floor).then_some(call.id)
        }).collect();
        *active = Some(Capture { floor, min_level, from, cap, per_player, per_hour: cap.div_ceil(buckets), focus, hours: BTreeMap::new(),
            counts: BTreeMap::new(), observed: ReplayInputs {open_calls, ..ReplayInputs::default()} });
        Ok(())
    })?;
    let clear = ClearCapture;
    world.run_until(until);
    let results = ACTIVE.with(|active| active.borrow_mut().take().expect("capture active").observed);
    drop(clear);
    Ok(results)
}

pub(crate) fn watching(world: &World, player: PlayerId) -> bool {
    ACTIVE.with(|active| active.borrow().as_ref().is_some_and(|capture| {
        let person = &world.players[player.index()];
        if world.time < capture.from || capture.observed.decisions.len() >= capture.cap { return false; }
        if capture.counts.get(&player).copied().unwrap_or(0) >= capture.per_player { return false; }
        if !capture.focus.is_empty() { return capture.focus.contains(&player); }
        let hour = (world.time.0 - capture.from.0) / 60;
        let floor = world.content.runtime.floor_of(person.body.location);
        capture.hours.get(&hour).copied().unwrap_or(0) < capture.per_hour &&
            (floor == capture.floor || (floor.abs_diff(capture.floor) <= 1 && person.body.level >= capture.min_level))
    }))
}

pub(crate) fn materialize(view: &AgentView<'_>) -> Observation { view.clone().into_observation() }

pub(crate) fn record(world: &World, views: (Observation, Observation), chosen: &Turn, applied: &TurnReport) {
    ACTIVE.with(|active| {
        let mut active = active.borrow_mut();
        let capture = active.as_mut().expect("observed decision belongs to capture");
        let (before_review, before_decide) = views;
        *capture.hours.entry((world.time.0 - capture.from.0) / 60).or_default() += 1;
        *capture.counts.entry(before_decide.me.id).or_default() += 1;
        let next_free = world.players[before_decide.me.id.index()].activity.as_ref().map(|a| a.ends);
        capture.observed.decisions.push(DecisionInput { minute: world.time, before_review, before_decide, chosen: chosen.clone(), applied: applied.clone(), next_free });
    });
}

pub(crate) fn muster(minute: SimTime, id: CommitmentId, player: PlayerId, refusal: Option<crate::instrumentation::Reason>) {
    ACTIVE.with(|active| {
        if let Some(capture) = active.borrow_mut().as_mut() {
            capture.observed.muster.entry(id).or_insert_with(|| (minute, Vec::new())).1.push((player, refusal.map(|r| r.name())));
        }
    });
}

pub(crate) fn attempt(muster: Option<EventId>, event: EventId) {
    if let Some(muster) = muster {
        ACTIVE.with(|active| {
            if let Some(capture) = active.borrow_mut().as_mut() {
                capture.observed.attempts.entry(muster).or_insert(event);
            }
        });
    }
}
