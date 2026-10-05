//! Runtime state of a battle. Everything here is plain serializable data so a battle can
//! be snapshotted mid-fight and resumed to the identical result.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::expr::MOMENTS;
use crate::ids::*;
use crate::perception::ObservedIntent;
use crate::record::{Condition, Log, MoraleState, Trace};
use crate::setup::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct PartState {
    /// Accumulated structural damage.
    pub damage: i32,
    pub condition: Condition,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct WoundState {
    pub part: PartId,
    pub wound: WoundId,
    pub severity: u8,
    pub treated: bool,
    /// Carried in from an earlier fight rather than taken in this one.
    pub old: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct GaugeState {
    pub cur: i32,
    pub max: i32,
    pub present: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct StatusState {
    pub status: StatusId,
    pub stacks: u8,
    /// Tick it ends at; 0 lasts until removed.
    pub until: u32,
    /// Index of the combatant that applied it.
    pub by: Option<u16>,
    pub next_tick: u32,
    /// Distinguishes this application from later ones for scheduled expiry.
    pub uid: u32,
    /// Held by a gauge threshold rather than a duration.
    pub held: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Gear {
    pub slot: EquipSlot,
    pub def: EquipmentId,
    pub integrity: i32,
    /// The part it is mounted on or held by.
    pub part: Option<PartId>,
    /// Dropped, or gone with its part.
    pub lost: bool,
    pub provenance: u32,
}

/// An ability a combatant can use, and what grants it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Known {
    pub ability: AbilityId,
    /// Index of the gear that grants it and supplies its power.
    pub via: Option<u8>,
    pub item: Option<ItemRef>,
    /// The action clock that may use it; any when `None`.
    pub clock: Option<u8>,
    pub ready_at: u32,
    pub uses: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Phase {
    /// Between actions, waiting for the next decision.
    #[default]
    Idle,
    Startup,
    Active,
    Recovery,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Action {
    pub ability: AbilityId,
    pub via: Option<u8>,
    pub item: Option<ItemRef>,
    /// Indices of the targeted combatants; the first is the primary target.
    pub targets: Vec<u16>,
    pub aim: Option<PartTag>,
    pub started: u32,
    pub resolve_at: u32,
    pub event: EventId,
    pub paid: Vec<(GaugeId, i32)>,
    /// Stamina the action could not pay, owed as recovery time.
    pub debt: i32,
    /// The actor's draw counter when the action began: keys its random streams.
    pub counter: u32,
}

/// An independent action clock: the combatant itself, or one acting part of a large body.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Clock {
    /// Bumped whenever queued occurrences for this clock become stale.
    pub generation: u32,
    pub phase: Phase,
    pub ready_at: u32,
    pub action: Option<Action>,
    pub part: Option<PartId>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Pattern {
    pub source: Subject,
    pub ability: AbilityId,
    pub seen: u16,
    pub last: u32,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Fighter {
    pub id: ActorId,
    pub side: u8,
    pub species: SpeciesId,
    pub body: BodyPlanId,
    pub life: LifeState,
    pub leader: bool,
    pub attributes: Vec<i32>,
    /// Effective stat values, valid unless `dirty`.
    pub stats: Vec<i32>,
    pub dirty: bool,
    /// Raw capacity sums over working parts.
    pub capacities: Vec<i32>,
    pub parts: Vec<PartState>,
    pub wounds: Vec<WoundState>,
    pub gauges: Vec<GaugeState>,
    pub statuses: Vec<StatusState>,
    pub gear: Vec<Gear>,
    pub abilities: Vec<Known>,
    /// `(item, carried, used)`.
    pub items: Vec<(ItemRef, u16, u16)>,
    pub clocks: Vec<Clock>,
    pub band: u8,
    pub slot: u8,
    /// Indices of the enemies this combatant is locked in melee with, ascending.
    pub engaged: Vec<u16>,
    pub stance: Option<StanceId>,
    pub doctrine: DoctrineId,
    pub retreat_below: i32,
    pub potion_below: i32,
    pub nodes: Vec<SpecNodeId>,
    pub proficiency: Vec<(FamilyId, i32)>,
    /// Actions resolved per weapon family: proficiency grows by use.
    pub family_uses: Vec<(FamilyId, u16)>,
    pub facts: Vec<KnowledgeFact>,
    pub fact_capacity: u16,
    pub intents: Vec<ObservedIntent>,
    pub patterns: Vec<Pattern>,
    /// Tick + 1 of each `Moment`; 0 is never.
    pub moments: [u32; MOMENTS],
    /// Draws are keyed by this; it advances once per action or reaction.
    pub counter: u32,
    pub dealt: i32,
    pub kills: u16,
    pub assists: u16,
    pub rescues: u16,
    pub last_hit: bool,
    pub morale: MoraleState,
    /// Upkeeps spent downed without stabilization.
    pub downed_for: u16,
    pub stable: bool,
    /// Control effects cannot be applied before this tick.
    pub immune_until: u32,
    /// Index of the combatant whose blows this one steps in front of, and until when.
    pub protecting: Option<(u16, u32)>,
    /// Who last hurt this combatant, for kill and rescue accounting.
    pub last_attacker: Option<u16>,
    /// Combatants that damaged this one, ascending, for assists.
    pub attackers: Vec<u16>,
    pub reactions_this_tick: (u32, u8),
    pub joined: u32,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Side {
    pub id: SideId,
    pub objective: Objective,
    pub orders: Vec<Order>,
    /// Shared nerve of the side, permille.
    pub cohesion: i32,
    pub result: Option<SideResult>,
}

/// Same-tick ordering of occurrences. Authored causes first, then expiries, upkeep,
/// telegraphs, resolutions, and decisions last so a decision sees everything that
/// happened on its tick.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum OccPhase {
    Script,
    Expire,
    Upkeep,
    Cue,
    Resolve,
    Finish,
    Ready,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum What {
    Script(u16),
    Expire { actor: u16, uid: u32 },
    Upkeep { actor: u16 },
    Cue { actor: u16, clock: u8, generation: u32, index: u8 },
    Resolve { actor: u16, clock: u8, generation: u32 },
    /// The active interval of an action ends and recovery begins.
    Finish { actor: u16, clock: u8, generation: u32 },
    Ready { actor: u16, clock: u8, generation: u32 },
}

/// A scheduled occurrence. The derived order is the scheduler's total order:
/// `(tick, phase, source, sequence)`, so ties always end in ascending id.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub struct Occ {
    pub tick: u32,
    pub phase: OccPhase,
    pub source: u32,
    pub seq: u32,
    pub what: What,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ZoneState {
    pub def: ZoneDef,
    pub states: Vec<u8>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct State {
    pub seed: u64,
    pub now: u32,
    pub limits: Limits,
    pub bands: u8,
    pub zones: Vec<ZoneState>,
    pub sides: Vec<Side>,
    pub actors: Vec<Fighter>,
    pub queue: BTreeSet<Occ>,
    pub seq: u32,
    pub next_event: u32,
    pub next_uid: u32,
    /// The combatant and clock a decision is awaited from.
    pub pending: Option<(u16, u8)>,
    pub over: bool,
    pub stalled: bool,
    pub script: Vec<(ScriptStep, bool)>,
    pub social: Vec<SocialEvent>,
    pub recorder: Recorder,
    pub log: Log,
    pub trace: Trace,
    /// The `BattleStarted` event: root cause of whatever has no nearer one.
    pub root: EventId,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn occurrences_order_by_tick_phase_then_ascending_source_whatever_the_insertion_order() {
        let phases = [OccPhase::Script, OccPhase::Expire, OccPhase::Upkeep, OccPhase::Cue, OccPhase::Resolve, OccPhase::Finish, OccPhase::Ready];
        let mut wanted = Vec::new();
        for tick in [5u32, 5, 9] { for (index, phase) in phases.iter().enumerate() { for source in [3u32 << 8, 1 << 8, 2 << 8] { wanted.push((tick, *phase, source + index as u32 % 2)); } } }
        wanted.sort();
        wanted.dedup();
        let mut reference: Option<Vec<(u32, OccPhase, u32)>> = None;
        let mut rng = a2_base::rng::stream(7, 99, 0, 0);
        for _ in 0..200 {
            let mut order = wanted.clone();
            for index in (1..order.len()).rev() { order.swap(index, rng.range(0, index as u32 + 1) as usize); }
            let mut queue = BTreeSet::new();
            // The sequence number records insertion order; it must never outrank the source id.
            for (seq, (tick, phase, source)) in order.into_iter().enumerate() {
                queue.insert(Occ { tick, phase, source, seq: seq as u32, what: What::Upkeep { actor: 0 } });
            }
            let popped: Vec<(u32, OccPhase, u32)> = std::iter::from_fn(|| queue.pop_first()).map(|occ| (occ.tick, occ.phase, occ.source)).collect();
            assert_eq!(popped, wanted);
            match &reference { Some(first) => assert_eq!(first, &popped), None => reference = Some(popped) }
        }
    }

    #[test]
    fn occurrences_from_one_source_on_one_tick_keep_their_causal_order() {
        let mut queue = BTreeSet::new();
        for seq in [2u32, 0, 1] { queue.insert(Occ { tick: 4, phase: OccPhase::Resolve, source: 7, seq, what: What::Script(seq as u16) }); }
        let popped: Vec<u32> = std::iter::from_fn(|| queue.pop_first()).map(|occ| occ.seq).collect();
        assert_eq!(popped, [0, 1, 2]);
    }
}
