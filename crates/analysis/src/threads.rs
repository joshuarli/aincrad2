//! The most notable connected stories of a stretch of history.
//!
//! A thread is a connected component of notable events: two events are joined when one
//! recorded cause of the other, when they rest on one promise or one outing, or when the
//! same few people were at both within a couple of days. Threads are ranked by what their
//! events are worth. The events outside every chosen thread are the loose ones.

use hashbrown::HashMap;
use a2_base::SimTime;
use a2_base::ids::{CommitmentId, EventId, ExpeditionId, PlayerId};
use a2_content::Content;
use a2_sim::World;
use crate::history::Causes;
use crate::notability::Reckoning;

/// How many of a stretch's events are weighed for threads at all: the most notable of them.
const CANDIDATES: usize = 900;
/// Events of a crowd, or of one person's every day, join no thread by company alone.
const COMPANY_LIMIT: usize = 4;
/// The days within which the same people at two events make one story.
const COMPANY_DAYS: u32 = 2;
/// A thread is told through at most this many of its events, the most notable, in the order they happened.
pub const STAGES: usize = 10;
/// Most events one thread may gather before the rest of what would join it is left loose.
const MOST_GATHERED: usize = 40;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thread {
    /// Its events, in the order they happened.
    pub events: Vec<EventId>,
    pub score: i64,
    /// The people it is about: those its lead event names first, in the order of the event's roles, then the rest by how often they are named.
    pub cast: Vec<PlayerId>,
    /// The most notable of its events.
    pub lead: EventId,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Threads {
    pub threads: Vec<Thread>,
    /// Notable events no chosen thread holds, most notable first.
    pub loose: Vec<EventId>,
}

struct Union { parent: Vec<usize>, size: Vec<usize> }
impl Union {
    fn new(count: usize) -> Self { Self { parent: (0..count).collect(), size: vec![1; count] } }
    fn find(&mut self, mut at: usize) -> usize {
        while self.parent[at] != at { self.parent[at] = self.parent[self.parent[at]]; at = self.parent[at]; }
        at
    }
    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        if a == b || self.size[a] + self.size[b] > MOST_GATHERED { return; }
        let (big, small) = if self.size[a] >= self.size[b] { (a, b) } else { (b, a) };
        self.parent[small] = big;
        self.size[big] += self.size[small];
    }
}

/// The threads of the events `tells` accepts, at most `limit` of them.
pub fn threads(world: &World, content: &Content, reckoning: &Reckoning, tells: impl Fn(SimTime) -> bool, limit: usize) -> Threads {
    let mut order: Vec<usize> = (0..world.chronicle.len()).filter(|at| tells(world.chronicle[*at].time) && reckoning.parts(*at).total() > 0).collect();
    order.sort_by_key(|at| (std::cmp::Reverse(reckoning.parts(*at).total()), *at));
    order.truncate(CANDIDATES);
    order.sort_unstable();
    let index: HashMap<usize, usize> = order.iter().enumerate().map(|(slot, at)| (*at, slot)).collect();
    let mut union = Union::new(order.len());
    let causes = Causes::new(world);
    let mut by_commitment = HashMap::<CommitmentId, usize>::new();
    let mut by_outing = HashMap::<ExpeditionId, usize>::new();
    let mut by_day_actor = HashMap::<(u32, PlayerId), Vec<usize>>::new();
    for (slot, at) in order.iter().enumerate() {
        let event = &world.chronicle[*at];
        for cause in causes.direct(event) {
            if let Some(cause_slot) = causes.position_of(cause).and_then(|position| index.get(&position)) { union.join(slot, *cause_slot); }
        }
        if let Some(commitment) = event.commitment { match by_commitment.get(&commitment) { Some(first) => union.join(slot, *first), None => { by_commitment.insert(commitment, slot); } } }
        if let Some(outing) = event.expedition { match by_outing.get(&outing) { Some(first) => union.join(slot, *first), None => { by_outing.insert(outing, slot); } } }
        if event.actors.len() <= COMPANY_LIMIT {
            let day = event.time.day();
            let mut shared = HashMap::<usize, usize>::new();
            for actor in &event.actors {
                for near in day.saturating_sub(COMPANY_DAYS)..=day {
                    for other in by_day_actor.get(&(near, *actor)).into_iter().flatten() { *shared.entry(*other).or_default() += 1; }
                }
            }
            let mut joined: Vec<usize> = shared.into_iter().filter(|(other, count)| *count >= 2 && world.chronicle[order[*other]].actors.len() <= COMPANY_LIMIT).map(|(other, _)| other).collect();
            joined.sort_unstable();
            for other in joined { union.join(slot, other); }
            for actor in &event.actors { let held = by_day_actor.entry((day, *actor)).or_default(); if held.len() < 50 { held.push(slot); } }
        }
    }
    let mut parts = HashMap::<usize, Vec<usize>>::new();
    for slot in 0..order.len() { let root = union.find(slot); parts.entry(root).or_default().push(slot); }
    let mut made: Vec<Thread> = parts.into_values().filter(|members| members.len() >= 2).map(|members| {
        let mut ranked: Vec<(i64, usize)> = members.iter().map(|slot| (reckoning.parts(order[*slot]).total(), *slot)).collect();
        ranked.sort_by_key(|(score, slot)| (std::cmp::Reverse(*score), *slot));
        // What a story is worth: its best events in full and the rest by a quarter.
        let score = ranked.iter().enumerate().map(|(rank, (score, _))| if rank < 6 { *score } else { *score / 4 }).sum();
        let lead = world.chronicle[order[ranked[0].1]].id;
        let mut events: Vec<EventId> = members.iter().map(|slot| world.chronicle[order[*slot]].id).collect();
        events.sort_unstable();
        let mut named = HashMap::<PlayerId, usize>::new();
        for slot in &members { for actor in &world.chronicle[order[*slot]].actors { *named.entry(*actor).or_default() += 1; } }
        // The people the lead event is about come first, in the order its roles name them; the rest follow by how often they are named.
        let lead_actors = &world.chronicle[lead.index()].actors;
        let mut cast: Vec<(usize, usize, PlayerId)> = named.into_iter().map(|(player, count)| (lead_actors.iter().position(|actor| *actor == player).unwrap_or(usize::MAX), count, player)).collect();
        cast.sort_by_key(|(role, count, player)| (*role, std::cmp::Reverse(*count), *player));
        Thread { events, score, cast: cast.into_iter().take(4).map(|(_, _, player)| player).collect(), lead }
    }).collect();
    made.sort_by_key(|thread| (std::cmp::Reverse(thread.score), thread.events[0]));
    made.truncate(limit);
    let held: hashbrown::HashSet<EventId> = made.iter().flat_map(|thread| thread.events.iter().copied()).collect();
    let mut loose: Vec<EventId> = order.iter().map(|at| world.chronicle[*at].id).filter(|id| !held.contains(id)).collect();
    loose.sort_by_key(|id| (std::cmp::Reverse(reckoning.parts(id.index()).total()), *id));
    let _ = content;
    Threads { threads: made, loose }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_real_runs_threads_are_ranked_connected_and_held_to_their_size() {
        let (content, world) = crate::test_run::twelve_days();
        let reckoning = Reckoning::new(world, content);
        let found = threads(world, content, &reckoning, |_| true, 8);
        assert!(!found.threads.is_empty(), "twelve days of a world hold a story");
        assert!(found.threads.len() <= 8);
        assert!(found.threads.windows(2).all(|pair| pair[0].score >= pair[1].score), "the best first");
        for thread in &found.threads {
            assert!(thread.events.len() >= 2 && thread.events.len() <= MOST_GATHERED);
            assert!(thread.events.windows(2).all(|pair| pair[0] < pair[1]), "in the order they happened");
            assert!(thread.events.contains(&thread.lead) && !thread.cast.is_empty());
        }
        let held: std::collections::BTreeSet<_> = found.threads.iter().flat_map(|thread| thread.events.iter().copied()).collect();
        assert!(found.loose.iter().all(|id| !held.contains(id)), "an event is in a thread or loose, never both");
        assert_eq!(found, threads(world, content, &reckoning, |_| true, 8), "the same run always gives the same threads");
        assert!(threads(world, content, &reckoning, |time| time.day() > 1000, 8).threads.is_empty(), "a stretch with nothing in it has no threads");
    }
}
