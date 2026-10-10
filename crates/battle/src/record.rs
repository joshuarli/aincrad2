//! The battle's record: typed semantic events with causal parents (the Log) and the
//! optional calculation breakdowns behind them (the Trace). Narration, explanation
//! and replay all read these; the engine never emits prose.

use serde::{Deserialize, Serialize};

use crate::ids::*;
use crate::pack::{GuardKind, Leave, Tuned};
use crate::setup::SideResult;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Degree {
    Miss,
    Graze,
    Hit,
    /// A high-margin hit or one into an opening: finds gaps in armor and wounds deeper.
    Precise,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default, Serialize, Deserialize)]
pub enum Condition {
    #[default]
    Sound,
    Wounded,
    Crippled,
    /// Severed, or ruined beyond any use.
    Gone,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default, Serialize, Deserialize)]
pub enum MoraleState {
    #[default]
    Steady,
    Shaken,
    Broken,
    Heartened,
    Exultant,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Event {
    pub id: EventId,
    pub tick: u32,
    pub cause: Option<EventId>,
    pub kind: EventKind,
}

/// A private observation or a shared fact addressed to an immutable recorded cohort.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ObservationAudience {One(ActorId),Set(ObservationAudienceId)}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ContactSurface {None,Body,Armor(EquipmentId),Guard(EquipmentId),Barrier}
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ImpactRecord {
    pub cause:EventId,pub attacker:ActorId,pub ability:Option<AbilityId>,pub source:Option<PartId>,pub equipment:Option<EquipmentId>,
    pub intended:ActorId,pub intended_part:Option<PartId>,pub target:ActorId,pub part:Option<PartId>,pub surface:ContactSurface,
    pub degree:Degree,pub force:i32,pub penetration:i32,pub transfer:i32,pub structural:i32,pub vitality:i32,pub guarded:bool,
}

/// The exact ability instance and anatomical source that committed an action.
/// Grip occupancy records the allocation at commitment, including a second hand.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub struct ActionSource {
    pub instance: AbilityInstanceId,
    pub generation: SourceGeneration,
    pub clock: u8,
    pub part: Option<PartId>,
    pub hands: u8,
}

/// Physical source facts a watcher distinguished. Ability slots belong to the
/// actor's private inventory and cannot identify another combatant's gesture.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub struct ObservedActionSource {
    pub clock:u8,
    pub part:Option<PartId>,
    pub hands:u8,
}

impl ActionSource {
    pub fn observed(self)->ObservedActionSource {ObservedActionSource {clock:self.clock,part:self.part,hands:self.hands}}
}

/// The contract that invalidated a committed action.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum InterruptionReason {
    SourceLost,
    TargetLost,
    Control(crate::state::ControlScope),
    Interrupted,
}

/// Append-only: new kinds go at the end so recorded logs keep their meaning.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum EventKind {
    BattleStarted,
    /// What `observer` could make of `source`'s telegraph. Distinct from the action's start:
    /// `ability` and `eta` are present only when the reading was specific enough.
    ActionIntentObserved { observer: ActorId, source: ActorId, cue: CueId, specificity: u8, ability: Option<AbilityId>, eta: Option<u32>, detail: Option<ObservedActionSource>, started: EventId },
    ActionStarted { actor: ActorId, ability: AbilityId, target: Option<ActorId>, aim: Option<PartTag>, source: ActionSource },
    ActionInterrupted { actor: ActorId, ability: AbilityId, by: Option<ActorId>, refund: bool, source: ActionSource, started: EventId, reason: InterruptionReason },
    ActionResolved { actor: ActorId, ability: AbilityId, source: ActionSource },
    AttackResolved { attacker: ActorId, target: ActorId, ability: AbilityId, location: Option<PartId>, margin: i32, degree: Degree },
    GuardResolved { defender: ActorId, attacker: ActorId, kind: GuardKind, held: bool, absorbed: i32 },
    ArmorDamaged { actor: ActorId, piece: EquipSlot, equipment: EquipmentId, amount: i32, broken: bool },
    DamageApplied { target: ActorId, by: Option<ActorId>, part: Option<PartId>, channel: ChannelId, amount: i32, vitality: i32 },
    WoundCreated { target: ActorId, part: PartId, kind: WoundId, severity: u8 },
    PartConditionChanged { actor: ActorId, part: PartId, from: Condition, to: Condition },
    PartSevered { actor: ActorId, part: PartId, by: Option<ActorId> },
    ItemDropped { actor: ActorId, equipment: EquipmentId, slot: EquipSlot },
    StatusApplied { actor: ActorId, status: StatusId, stacks: u8, by: Option<ActorId>, scope: crate::state::ControlScope, until: u32 },
    StatusExpired { actor: ActorId, status: StatusId, scope: crate::state::ControlScope },
    GaugeChanged { actor: ActorId, gauge: GaugeId, from: i32, to: i32 },
    MoraleStateChanged { actor: ActorId, state: MoraleState },
    Moved { actor: ActorId, from: u8, to: u8, forced: bool },
    Intercepted { protector: ActorId, protected: ActorId, attacker: ActorId },
    SpeechAct { actor: ActorId, ability: AbilityId, target: Option<ActorId> },
    Downed { actor: ActorId, by: Option<ActorId> },
    Stabilized { actor: ActorId, by: ActorId },
    Died { actor: ActorId, by: Option<ActorId> },
    Fled { actor: ActorId },
    Routed { actor: ActorId },
    Surrendered { actor: ActorId },
    ObjectiveMet { side: SideId },
    /// An authored cause: the game layer acted.
    ScriptEvent { step: u16, actor: Option<ActorId> },
    TriggerCapped { actor: ActorId },
    BattleEnded { stalled: bool },
    Engaged { actor: ActorId, with: ActorId },
    Disengaged { actor: ActorId, from: ActorId },
    ItemUsed { actor: ActorId, item: ItemRef },
    Treated { actor: ActorId, by: ActorId, part: Option<PartId>, wound: Option<WoundId> },
    Reacted { actor: ActorId, ability: AbilityId, against: ActorId, source: ActionSource },
    IntentRejected { actor: ActorId, ability: AbilityId },
    Summoned { actor: ActorId, by: Option<ActorId> },
    /// `overturned` is the fact held on someone's word that this one, seen firsthand, replaced.
    FactLearned { actor: ActorId, fact: FactKey, subject: crate::setup::Subject, value: i32, overturned: Option<FactKey> },
    Left { actor: ActorId, how: Leave },
    SideResolved { side: SideId, result: SideResult },
    ZoneChanged { zone: ZoneId, state: u8, present: bool },
    TempoGranted { actor: ActorId, by: ActorId },
    MercyShown { actor: ActorId, to: ActorId },
    SurrenderRefused { actor: ActorId, by: ActorId },
    /// A fleeing combatant was run down before it could break away.
    Caught { actor: ActorId, by: ActorId },
    ItemRecovered { actor: ActorId, equipment: EquipmentId, part: PartId },
    /// A weapon's integrity ran out: it goes on working, badly.
    WeaponWorn { actor: ActorId, equipment: EquipmentId },
    /// A combatant came into the fight with an injury from before it: a wound on a part, or the part gone.
    /// `prosthetic` is what is worn in place of a part that is gone.
    EnteredHurt { actor: ActorId, part: PartId, wound: Option<WoundId>, prosthetic: Option<ProstheticId> },
    Opening { kind: crate::tempo::Meeting, distance: u8, notice: [i32; 2], parts:[crate::tempo::NoticeParts;2], approaches:[crate::tempo::Approach;2] },
    FirstMove { actor: ActorId, approach: crate::tempo::Approach, quickness: i32, in_hand: i32, surprise: u32, at: u32 },
    Deed { actor: ActorId, target: ActorId, kind: crate::tempo::Deed },
    TideChanged { from: i32, to: i32, by: Option<ActorId> },
    SecondWind { actor: ActorId, amount: i32 },
    NerveTest { actor: ActorId, level: u8, entry: u16, mark: u16, held: bool },
    Switched { actor: ActorId, partner: ActorId, enemy: ActorId, until: u32, timely: bool },
    Covered { actor: ActorId, target: ActorId, until: u32 },
    BossDefeated {actor:ActorId,by:Option<ActorId>,side:SideId},
    PhaseEntered {actor:ActorId,doctrine:DoctrineId},
    PartDestroyed {actor:ActorId,part:PartId,by:Option<ActorId>},
    WeaponDrawn {actor:ActorId,equipment:EquipmentId,part:PartId},
    /// Actual structural and functional anatomy after a causal change.
    AnatomyChanged { actor: ActorId, live_heads: u8, working_heads: u8, live_eyes: u8, working_eyes: u8, sight: bool },
    /// Anatomy learned by this observer. Visible structure alone cannot establish function.
    AnatomyObserved { audience: ObservationAudience, actor: ActorId, live_heads: Option<u8>, working_heads: Option<u8>, live_eyes: Option<u8>, working_eyes: Option<u8>, sight: Option<bool> },
    /// The projectile has left its source; later source loss cannot recall it.
    ActionLaunched { actor: ActorId, ability: AbilityId, source: ActionSource, impact_at: u32 },
    /// The call cites an actual death; its audience heard the account, not necessarily the death.
    DefeatReported { actor:ActorId, defeated:ActorId, defeat:EventId, audience:ObservationAudience, confidence:u8 },
}

/// Number of `EventKind` variants, for tables keyed by kind.
pub const EVENT_KINDS: usize = 64;

impl EventKind {
    /// Dense index of the variant, in declaration order.
    pub fn index(&self) -> usize {
        use EventKind::*;
        match self {
            BattleStarted => 0, ActionIntentObserved { .. } => 1, ActionStarted { .. } => 2, ActionInterrupted { .. } => 3,
            ActionResolved { .. } => 4, AttackResolved { .. } => 5, GuardResolved { .. } => 6, ArmorDamaged { .. } => 7,
            DamageApplied { .. } => 8, WoundCreated { .. } => 9, PartConditionChanged { .. } => 10, PartSevered { .. } => 11,
            ItemDropped { .. } => 12, StatusApplied { .. } => 13, StatusExpired { .. } => 14, GaugeChanged { .. } => 15,
            MoraleStateChanged { .. } => 16, Moved { .. } => 17, Intercepted { .. } => 18, SpeechAct { .. } => 19,
            Downed { .. } => 20, Stabilized { .. } => 21, Died { .. } => 22, Fled { .. } => 23, Routed { .. } => 24,
            Surrendered { .. } => 25, ObjectiveMet { .. } => 26, ScriptEvent { .. } => 27, TriggerCapped { .. } => 28,
            BattleEnded { .. } => 29, Engaged { .. } => 30, Disengaged { .. } => 31, ItemUsed { .. } => 32, Treated { .. } => 33,
            Reacted { .. } => 34, IntentRejected { .. } => 35, Summoned { .. } => 36, FactLearned { .. } => 37, Left { .. } => 38,
            SideResolved { .. } => 39, ZoneChanged { .. } => 40, TempoGranted { .. } => 41, MercyShown { .. } => 42,
            SurrenderRefused { .. } => 43, Caught { .. } => 44, ItemRecovered { .. } => 45, WeaponWorn { .. } => 46, EnteredHurt { .. } => 47,
            Opening { .. } => 48, FirstMove { .. } => 49, Deed { .. } => 50, TideChanged { .. } => 51, SecondWind {..}=>52, NerveTest {..}=>53, Switched {..}=>54, Covered {..}=>55,BossDefeated {..}=>56,PhaseEntered {..}=>57,PartDestroyed {..}=>58,WeaponDrawn {..}=>59,AnatomyChanged {..}=>60,AnatomyObserved {..}=>61,ActionLaunched {..}=>62,DefeatReported {..}=>63,
        }
    }

    /// Kebab-case key of the variant: what narration content and tools name it by.
    pub fn key(&self) -> &'static str { EVENT_KEYS[self.index()] }
}

pub const EVENT_KEYS: [&str; EVENT_KINDS] = [
    "battle-started", "action-intent-observed", "action-started", "action-interrupted", "action-resolved",
    "attack-resolved", "guard-resolved", "armor-damaged", "damage-applied", "wound-created",
    "part-condition-changed", "part-severed", "item-dropped", "status-applied", "status-expired", "gauge-changed",
    "morale-state-changed", "moved", "intercepted", "speech-act", "downed", "stabilized", "died", "fled", "routed",
    "surrendered", "objective-met", "script-event", "trigger-capped", "battle-ended", "engaged", "disengaged",
    "item-used", "treated", "reacted", "intent-rejected", "summoned", "fact-learned", "left", "side-resolved",
    "zone-changed", "tempo-granted", "mercy-shown", "surrender-refused", "caught", "item-recovered", "weapon-worn", "entered-hurt", "opening", "first-move", "deed", "tide-changed", "second-wind", "nerve-test", "switched", "covered", "boss-defeated", "phase-entered", "part-destroyed", "weapon-drawn", "anatomy-changed", "anatomy-observed", "action-launched", "defeat-reported",
];

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Log {
    pub events: Vec<Event>,
    /// Sorted immutable viewer ids, shared by facts with the same audience.
    pub audiences: Vec<Vec<ActorId>>,
}

impl Log {
    pub fn observes(&self,audience:ObservationAudience,observer:ActorId)->bool {
        match audience {
            ObservationAudience::One(known)=>known==observer,
            ObservationAudience::Set(set)=>self.audiences.get(set.index()).expect("an observation audience must name a recorded set").binary_search(&observer).is_ok(),
        }
    }
    /// The event with this id. Ids are dense and ascending, but a Log may have been trimmed.
    pub fn get(&self, id: EventId) -> Option<&Event> {
        self.events.binary_search_by_key(&id, |event| event.id).ok().map(|index| &self.events[index])
    }
}

/// One contribution to a stat value, for the trace.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum StatPart {
    Base(i32),
    Attribute(AttributeId, i32),
    Stat(StatId, i32),
    Capacity(CapacityId, i32),
    Status(StatusId, i32),
    Equipment(EquipmentId, i32),
    Stance(StanceId, i32),
    /// A spec node the combatant holds, at the level they hold it.
    Node(SpecNodeId, i32),
    Wound(i32),
    Stages(i32, i32),
    Clamp(i32),
    Species(SpeciesId, i32),
}

/// Calculation breakdowns. Each is attached to the event it explains.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Detail {
    Nerve { actor: ActorId, deed:crate::tempo::Deed, weight:i32, run_scale:i32, leader_scale:i32, feeling_scale:i32, company_scale:i32, bond_scale:i32, delta:i32 },
    /// A stat value and what made it.
    Stat { actor: ActorId, stat: StatId, value: i32, parts: Vec<StatPart> },
    /// The margin ladder: scores, the named perturbation and the bands it fell between.
    /// What having timed the blow (or mistimed it) did to the watcher's evasion.
    Reading { watcher: ActorId, shift: i32 },
    Margin { attack: i32, defense: i32, posture: i32, aim: i32, perturbation: i32, stream: (u8, u16, u64), margin: i32, graze_band: i32, precise_at: i32, helpless: bool },
    /// Hit location: the weighted draw over parts.
    Location { roll: u32, total: u32, part: PartId, aimed: Option<PartTag> },
    /// A guard layer: its score against the blow and what it took.
    Guard { kind: GuardKind, guard: i32, attack: i32, absorbed: i32, stamina: i32, poise: i32 },
    /// One armor piece: whether it covered the spot, what it stopped and what it cost the piece.
    Armor { equipment: EquipmentId, coverage: i32, roll: u32, covered: bool, protection: i32, absorbed: i32, through: i32, ablated: i32 },
    Barrier { absorbed: i32 },
    /// The damage packet that reached the body.
    Penetration { power: i32, delivered: i32, part_damage: i32, vitality: i32, transfer: i32 },
    /// Wound selection: depth into the part and how many variants were eligible.
    Wound { depth: i32, candidates: u16, roll: Option<u32> },
    /// A threshold crossing that changed a part's condition.
    Threshold { part: PartId, share: i32, threshold: i32 },
    /// A capacity before and after.
    Capacity { capacity: CapacityId, from: i32, to: i32 },
    /// A duration and the rate that scaled it.
    Timing { base: u32, rate: i32, debt: u32, ticks: u32 },
    /// What a held spec node added to one number of its holder's technique.
    Tuned { actor: ActorId, node: SpecNodeId, what: Tuned, amount: i32 },
    /// Why a decision came out as it did: the rule that fired, or the utility of the choice.
    Choice { rule: Option<u16>, score: i32, candidates: u16 },
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct TraceRecord {
    pub event: EventId,
    pub detail: Detail,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Trace {
    pub records: Vec<TraceRecord>,
}

impl Trace {
    pub fn for_event(&self, id: EventId) -> impl Iterator<Item = &Detail> {
        self.records.iter().filter(move |record| record.event == id).map(|record| &record.detail)
    }
}
