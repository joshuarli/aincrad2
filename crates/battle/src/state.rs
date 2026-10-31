//! Runtime state of a battle. Everything here is plain serializable data so a battle can
//! be snapshotted mid-fight and resumed to the identical result.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use serde::{Deserialize, Serialize};

use crate::expr::MOMENTS;
use crate::ids::*;
use crate::pack::BattlePack;
use crate::perception::TrackedIntent;
use crate::record::{Condition, Log, MoraleState, Trace};
use crate::setup::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct PartState {
    pub injury:Option<InjuryInstanceId>,
    pub origin:Option<DamageOriginId>,
    pub origin_event:Option<EventId>,
    pub by:Option<u16>,
    pub cause:Option<EventId>,
    /// Gone can mean destroyed in place or physically detached.
    pub detached: bool,
    /// Accumulated structural damage.
    pub damage: i32,
    pub condition: Condition,
    /// The part is a made one: it works as far as it was built to, and has no flesh to wound.
    pub prosthetic: Option<ProstheticId>,
    /// The part is gone and its stump has been bound: it no longer bleeds.
    pub bound: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct WoundState {
    pub id:InjuryInstanceId,
    pub origin:Option<DamageOriginId>,
    pub origin_event:Option<EventId>,
    pub cause:Option<EventId>,
    pub care: u64,
    pub by: Option<u16>,
    pub part: PartId,
    pub wound: WoundId,
    pub severity: u8,
    pub treated: bool,
    /// Elapsed upkeep time for natural clotting, retained across stabilization and encounters.
    pub bled: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct GaugeState {
    pub cur: i32,
    pub max: i32,
    pub present: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct StatusState {
    pub scope: ControlScope,
    pub owner:Option<u32>,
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

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default, Serialize, Deserialize)]
pub enum ControlScope {
    #[default]
    Body,
    Part(PartId),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Gear {
    pub visor_open:bool,
    pub grips:u64,
    pub dropped_at: Option<u8>,
    pub slot: EquipSlot,
    pub def: EquipmentId,
    pub integrity: i32,
    pub quality: i32,
    /// The part it is mounted on or held by.
    pub part: Option<PartId>,
    /// Dropped, or gone with its part.
    pub lost: bool,
    /// In a state to be used: for a weapon, in a hand that can close (or, if natural, on a
    /// part that is still there); kept current whenever the body or gear changes.
    pub usable: bool,
    pub provenance: u32,
}

/// An ability a combatant can use, and what grants it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Known {
    pub generation: SourceGeneration,
    pub ability: AbilityId,
    /// Index of the gear that grants it and supplies its power.
    pub via: Option<u8>,
    pub item: Option<ItemRef>,
    /// The action clock that may use it; any when `None`.
    pub clock: Option<u8>,
    pub ready_at: u32,
    pub uses: u8,
}

impl Known {
    /// Grant order assigns immutable instance slots. Retained gear keeps this key
    /// unchanged when it is dropped, broken or moved to another hand.
    pub(crate) fn slot_key(&self,pack:&BattlePack,gear:&[Gear])->(u8,AbilityId,Option<u8>,Option<ItemRef>) {
        let order=self.via.map_or(2,|piece|u8::from(pack.equipment[gear[usize::from(piece)].def.index()].natural));
        (order,self.ability,self.via,self.item)
    }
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

/// Most gauges one action can draw on.
pub const MAX_COSTS: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Action {
    pub hands: u8,
    pub grips:u64,
    pub source_part: Option<PartId>,
    pub instance: AbilityInstanceId,
    pub generation: SourceGeneration,
    pub released:bool,
    pub offense:Option<FrozenOffense>,
    pub part: Option<PartId>,
    pub ability: AbilityId,
    pub via: Option<u8>,
    pub item: Option<ItemRef>,
    /// Index of the primary target; area shapes spread from it when the action resolves.
    pub target: Option<u16>,
    pub aim: Option<PartTag>,
    pub started: u32,
    pub resolve_at: u32,
    pub event: EventId,
    /// What was actually paid, for refunds: the first `costs` entries are meaningful.
    pub paid: [(GaugeId, i32); MAX_COSTS],
    pub costs: u8,
    /// Stamina the action could not pay, owed as recovery time.
    pub debt: i32,
    /// The actor's draw counter when the action began: keys its random streams.
    pub counter: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct FrozenOffense {
    pub gear: Option<Gear>,
    pub worth: i32,
    pub power: i32,
    pub accuracy: i32,
    pub tuned_power: i32,
    pub tuned_accuracy: i32,
    pub damage_scale: i32,
    pub quality: i32,
    pub reach: u8,
    pub height: u8,
    pub band: u8,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ReleasedWork {
    pub actor: u16,
    pub clock: u8,
    pub action: Action,
    pub until: u32,
    pub source_generation: u32,
}

/// An independent action clock: the combatant itself, or one acting part of a large body.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Clock {
    pub reaction_delay:u32,
    /// Bumped whenever queued occurrences for this clock become stale.
    pub generation: u32,
    pub phase: Phase,
    pub ready_at: u32,
    pub action: Option<Action>,
    pub part: Option<PartId>,
}

/// Habits of opponents one combatant keeps track of at a time.
pub const PATTERNS: usize = 8;

/// One thing a combatant has watched one opponent do: how often, and when last.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Pattern {
    pub source: Subject,
    pub ability: AbilityId,
    pub seen: u16,
    pub last: u32,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Fighter {
    pub anatomy_ready:bool,
    pub next_injury:u32,
    pub damage_origin:Option<DamageOriginId>,
    pub last_origin:Option<DamageOriginId>,
    pub order_scope:crate::setup::OrderScope,
    pub orders: Vec<crate::setup::ScopedOrder>,
    pub company: Option<CompanyId>,
    pub bonds: Vec<Bond>,
    pub nerve: Option<NerveSetup>,
    pub nerve_reprieve_until: u64,
    pub nerve_counter: u32,
    pub frozen_until: u32,
    pub nerve_running: bool,
    pub nerve_berserk_until: u32,
    pub incoming_switch: Option<(ActorId,u32)>,
    pub switching: Option<(ActorId, ActorId, u32, bool, EventId)>,
    pub covering: bool,
    pub id: ActorId,
    pub side: u8,
    pub species: SpeciesId,
    pub body: BodyPlanId,
    /// Part integrity relative to the body plan's, permille.
    pub bulk: i32,
    /// Vitality on entering the fight.
    pub vitality_start: i32,
    pub life: LifeState,
    pub leader: bool,
    pub attributes: Vec<i32>,
    /// Effective stat values, valid unless `dirty`.
    pub stats: Vec<i32>,
    /// Body or wounds changed: capacities, and whatever reads them, must be recomputed.
    pub dirty: bool,
    /// Statuses, stance or gear changed: every stat must be recomputed.
    pub mods_dirty: bool,
    /// Hands that can still close around a grip.
    pub hands: u8,
    /// One bit per part that working armor covers.
    pub covered: u64,
    /// A vital part is gone: death follows at the next state-based check.
    pub vital_lost: bool,
    /// Raw capacity sums over working parts.
    pub capacities: Vec<i32>,
    pub parts: Vec<PartState>,
    pub anatomy: Option<(u8,u8,u8,u8,bool)>,
    pub wounds: Vec<WoundState>,
    pub gauges: Vec<GaugeState>,
    /// Gauges this combatant has that move by themselves each upkeep.
    pub drifting: Vec<GaugeId>,
    pub statuses: Vec<StatusState>,
    pub gear: Vec<Gear>,
    pub abilities: Vec<Known>,
    /// `(item, carried, used)`.
    pub items: Vec<(ItemRef, u16, u16)>,
    /// The quality of each carried item that is not plain, permille.
    pub qualities: Vec<(ItemRef, i32)>,
    pub clocks: Vec<Clock>,
    pub band: u8,
    pub slot: u8,
    /// Indices of the enemies this combatant is locked in melee with, ascending.
    pub engaged: Vec<u16>,
    pub stance: Option<StanceId>,
    pub doctrine: DoctrineId,
    pub secondary_doctrine: Option<DoctrineId>,
    pub retreat_below: i32,
    pub potion_below: i32,
    pub nodes: Vec<HeldNode>,
    pub proficiency: Vec<(FamilyId, i32)>,
    /// Actions resolved per weapon family: proficiency grows by use.
    pub family_uses: Vec<(FamilyId, u16)>,
    pub facts: Vec<KnowledgeFact>,
    pub fact_capacity: u16,
    pub intents: Vec<TrackedIntent>,
    pub patterns: Vec<Pattern>,
    /// Tick + 1 of each `Moment`; 0 is never.
    pub moments: [u32; MOMENTS],
    /// Draws are keyed by this; it advances once per action or reaction.
    pub counter: u32,
    pub dealt: i32,
    /// Vitality given back to others of their side by this fighter.
    pub mended: i32,
    pub kills: u16,
    pub assists: u16,
    pub rescues: u16,
    /// Things set right on others: a wound closed, a poison ended, someone steadied or brought round.
    pub tended: u16,
    pub last_hit: bool,
    pub morale: MoraleState,
    /// Upkeeps spent downed without stabilization.
    pub downed_for: u16,
    pub stable: bool,
    /// Control effects cannot be applied before this tick.
    pub immune_until: u32,
    pub part_immunity: Vec<(PartId, u32)>,
    /// Index of the combatant whose blows this one steps in front of, and until when.
    pub protecting: Option<(u16, u32)>,
    /// Who last hurt this combatant, for kill and rescue accounting.
    pub last_attacker: Option<u16>,
    /// Combatants that damaged this one, ascending, for assists.
    pub attackers: Vec<u16>,
    /// Vitality each enemy has cost this combatant, by enemy index: who it has reason to fear.
    pub threat: Vec<(u16, i32)>,
    pub reactions_this_tick: (u32, u8),
    pub joined: u32,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Side {
    pub id: SideId,
    pub objective: Objective,
    pub orders: Vec<Order>,
    /// Which end of the line the side started nearer: -1 the low bands, 1 the high, 0 neither.
    pub home: i8,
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
    Work(u32),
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

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct State {
    pub origins:Vec<(DamageOriginId,Option<ActorId>)>,
    pub work:Vec<Option<ReleasedWork>>,
    pub active_work:Vec<u32>,    pub impacts:Vec<crate::record::ImpactRecord>,
    pub deaths: Vec<DeathRecord>,
    pub phases: Vec<PhaseRecord>,
    pub tempo: crate::tempo::Tempo,
    pub seed: u64,
    pub now: u32,
    pub limits: Limits,
    pub bands: u8,
    pub zones: Vec<ZoneState>,
    pub sides: Vec<Side>,
    pub actors: Vec<Fighter>,
    pub queue: BinaryHeap<Reverse<Occ>>,
    pub seq: u32,
    pub next_event: u32,
    pub next_uid: u32,
    /// The combatant and clock a decision is awaited from.
    pub pending: Option<(u16, u8)>,
    pub over: bool,
    pub stalled: bool,
    /// Someone's standing changed since the ending was last weighed.
    pub recount: bool,
    /// Some side's objective can be met by time passing or a part breaking, not only by who is left standing.
    pub timed_objectives: bool,
    pub script: Vec<(ScriptStep, bool)>,
    pub social: Vec<SocialEvent>,
    pub nerve_tests: Vec<NerveTest>,
    pub stress: Vec<StressChange>,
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
            let mut queue = BinaryHeap::new();
            // The sequence number records insertion order; it must never outrank the source id.
            for (seq, (tick, phase, source)) in order.into_iter().enumerate() {
                queue.push(Reverse(Occ { tick, phase, source, seq: seq as u32, what: What::Upkeep { actor: 0 } }));
            }
            let popped: Vec<(u32, OccPhase, u32)> = std::iter::from_fn(|| queue.pop()).map(|Reverse(occ)| (occ.tick, occ.phase, occ.source)).collect();
            assert_eq!(popped, wanted);
            match &reference { Some(first) => assert_eq!(first, &popped), None => reference = Some(popped) }
        }
    }

    #[test]
    fn occurrences_from_one_source_on_one_tick_keep_their_causal_order() {
        let mut queue = BinaryHeap::new();
        for seq in [2u32, 0, 1] { queue.push(Reverse(Occ { tick: 4, phase: OccPhase::Resolve, source: 7, seq, what: What::Script(seq as u16) })); }
        let popped: Vec<u32> = std::iter::from_fn(|| queue.pop()).map(|Reverse(occ)| occ.seq).collect();
        assert_eq!(popped, [0, 1, 2]);
    }
}
