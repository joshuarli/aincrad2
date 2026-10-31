//! Everything that enters a battle (`Setup`) and everything that leaves it (`Outcome`).
//! The engine never sees the world: the bridge builds one and consumes the other.

use serde::{Deserialize, Serialize};

use crate::expr::Predicate;
use crate::ids::*;
use crate::pack::Effect;
use crate::record::{Log, Trace};

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Setup {
    pub seed: u64,
    pub limits: Limits,
    pub arena: Arena,
    pub sides: Vec<SideSetup>,
    pub combatants: Vec<CombatantSetup>,
    /// Authored interventions by the game layer, recorded in the log as their own causes.
    pub script: Vec<ScriptStep>,
    /// Absent in legacy duel fixtures, preserving their ready, close opening.
    pub opening: Option<crate::tempo::Opening>,
}

impl Setup {pub fn validate(&self,pack:&crate::pack::BattlePack)->Result<(),String> {crate::boundary::validate_setup(pack,self)}}

/// Structural bounds that end a stuck fight as a recorded stalemate. Never tuning knobs.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Limits {
    pub max_events: u32,
    pub max_ticks: u32,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Arena {
    pub zones: Vec<ZoneDef>,
    /// Length of the line of range bands combatants stand on.
    pub bands: u8,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ZoneDef {
    pub id: ZoneId,
    /// Bands the zone spans, inclusive.
    pub from: u8,
    pub to: u8,
    pub features: Vec<TagId>,
    /// Environment states (indices into the pack's zone tags) present at the start.
    pub states: Vec<u8>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SideSetup {
    pub id: SideId,
    pub objective: Objective,
    pub orders: Vec<Order>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Objective {
    Kill,
    Incapacitate,
    Rout,
    Escape,
    Protect(ActorId),
    Capture,
    Seize(ZoneId),
    BreakPart(ActorId, PartId),
    Survive(u32),
    Stall,
    /// The first completed blow that costs an enemy any starting vitality ends the contest.
    FirstBlood,
    /// The contest ends when an enemy is left at or below half their maximum vitality.
    Half,
}

/// A leader's intent. Orders shift what allies prefer; they never choose for them.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Order {
    FocusTarget(ActorId),
    FocusPart(PartTag),
    /// Retreat once this share of the side is out of the fight, permille.
    RetreatAt(i32),
    HoldRear,
}

/// A command delivered to one recipient, with that recipient's frozen regard.
/// A command with no authority remains observable and contributes no utility.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ScopedOrder {
    pub by: ActorId,
    pub order: Order,
    pub authority: i32,
}

/// Party leadership and assigned command recipients are separate authorities.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum OrderScope {
    #[default]
    Side,
    Recipients,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct CombatantSetup {
    /// Absent for a fresh authored body; retained bodies keep their exact physiological life.
    pub initial_life:Option<LifeState>,
    pub stabilized_ticks:u32,
    /// Opaque persistent attribution keys are associated with current encounter actors separately.
    pub damage_origin:Option<DamageOriginId>,
    pub origins:Vec<(DamageOriginId,Option<ActorId>)>,
    pub next_injury:u32,
    pub order_scope:OrderScope,
    pub orders: Vec<ScopedOrder>,
    pub company: Option<CompanyId>,
    pub id: ActorId,
    pub side: SideId,
    pub species: SpeciesId,
    pub body: BodyPlanId,
    /// Overrides of the species' attribute values.
    pub attributes: Vec<(AttributeId, i32)>,
    pub build: Build,
    pub equipment: Vec<Equipped>,
    pub consumables: Vec<(ItemRef, u16)>,
    /// How good each carried consumable is: the share of what a plain one does, permille.
    /// One not listed here is plain.
    pub qualities: Vec<(ItemRef, i32)>,
    pub injuries: Vec<Injury>,
    /// Gauges to start at this share of their maximum, permille, instead of the authored one.
    pub start_shares: Vec<(GaugeId, i32)>,
    /// Gauge values to start at; these win over any share.
    pub start_gauges: Vec<(GaugeId, i32)>,
    /// Statuses the combatant walks in with, and at how many stacks. Each lasts its
    /// authored duration (for the whole fight when that is 0) and is nobody's doing but
    /// the bearer's.
    pub start_statuses: Vec<(StatusId, u8)>,
    pub knowledge: Vec<KnowledgeFact>,
    pub bonds: Vec<Bond>,
    pub nerve: Option<NerveSetup>,
    pub doctrine: DoctrineId,
    pub secondary_doctrine: Option<DoctrineId>,
    pub placement: Placement,
    /// The side's leader: their fall and their rallying weigh on everyone.
    pub leader: bool,
    /// Doctrine thresholds carried by the individual rather than the doctrine, permille; 0 defers.
    pub retreat_below: i32,
    pub potion_below: i32,
}

/// One fighter's own attachment and experience beside a companion.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Bond { pub other: ActorId, pub strength: i32, pub fights: u16 }

/// Full world minute and tick-rate domains require a wide reprieve duration.
/// Adding any native u32 clock to their largest product remains within u64.
pub(crate) const MAX_NERVE_REPRIEVE_TICKS:u64=(u32::MAX as u64)*(u32::MAX as u64);

/// Opaque world table identities accompany only the fight effects the engine reads.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct NerveSetup {
    pub armed: u8,
    pub strain_share: i32,
    pub levels: Vec<NerveLevel>,
    pub reprieve_ticks: u64,
    pub reprieve_remaining: u64,
}
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct NerveLevel {
    pub level: u8, pub threshold: i32, pub rearm_below: i32,
    pub hold_permille: u16, pub entries: Vec<NerveEntry>,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct NerveEntry {
    pub entry: u16, pub mark: u16, pub weight: u32, pub held: bool, pub effect: NerveEffect,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum NerveEffect { Hold, Freeze { ticks: u32 }, Run, Berserk { status: StatusId, ticks: u32 }, Drop }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct NerveTest {
    pub actor: ActorId, pub level: u8, pub entry: u16, pub mark: u16,
    pub held: bool, pub cause: EventId, pub tick: u32,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct StressChange { pub actor: ActorId, pub delta: i32, pub cause: EventId, pub tick: u32 }

/// A spec node a combatant holds and how far they have taken it: 1 up to the node's
/// authored `levels`. A combatant holds a node at most once.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub struct HeldNode {
    pub node: SpecNodeId,
    pub level: u8,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Build {
    pub nodes: Vec<HeldNode>,
    pub abilities: Vec<AbilityId>,
    /// Proficiency per weapon family, permille.
    pub proficiency: Vec<(FamilyId, i32)>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Equipped {
    pub visor_open:bool,
    /// Explicit anatomical mount; absent selects the first compatible slot.
    pub part:Option<PartId>,
    pub slot: EquipSlot,
    pub equipment: EquipmentId,
    pub integrity: i32,
    /// How well made the piece is against its authored kind, permille: scales a weapon's
    /// power and block and an armor's protection.
    pub quality: i32,
    /// Opaque key the dossier resolves to maker, material and history.
    pub provenance: u32,
}

/// A structural injury. `wound` is `None` for a part that is gone.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub struct Injury {
    pub id:InjuryInstanceId,
    pub origin:Option<DamageOriginId>,
    /// This event belongs to the originating receipt, never to the new encounter log.
    pub origin_event:Option<EventId>,
    pub bled:u16,
    /// Structural state survives encounter boundaries until explicit recovery.
    pub condition: crate::record::Condition,
    pub damage: i32,
    pub detached: bool,
    /// One bit per authored treatment dimension on this wound.
    pub care: u64,
    pub part: PartId,
    pub wound: Option<WoundId>,
    pub severity: u8,
    pub permanent: bool,
    /// Bleeding stopped or bone set; the function penalty remains until it mends.
    pub treated: bool,
    /// What is worn in place of a part that is gone. Comes back `None` if it was knocked off.
    pub prosthetic: Option<ProstheticId>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Placement {
    pub band: u8,
    /// Formation slot: 0 front, 1 support, 2 rear.
    pub slot: u8,
    pub zone: Option<ZoneId>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Subject {
    None,
    Species(SpeciesId),
    Actor(ActorId),
    Ability(AbilityId),
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Provenance {
    Observed,
    Trained,
    Briefed,
    Rumor,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct KnowledgeFact {
    pub key: FactKey,
    pub subject: Subject,
    pub value: i32,
    pub confidence: u8,
    pub provenance: Provenance,
    pub last_confirmed: u32,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ScriptStep {
    pub when: ScriptWhen,
    pub action: ScriptAction,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ScriptWhen {
    At(u32),
    /// The first upkeep of `actor` at which the predicate holds of them.
    Once(ActorId, Predicate),
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ScriptAction {
    /// The game layer takes a combatant out of the fight.
    Remove(ActorId),
    /// A new combatant enters.
    Spawn(Box<CombatantSetup>),
    /// A game-layer effect on a combatant (a hazard, an enrage).
    Effect(ActorId, Effect),
    /// Replaces the combatant's doctrine (a boss phase).
    Doctrine(ActorId, DoctrineId),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Recorder {
    /// No Log, no Trace.
    Off,
    Log,
    /// Log and Trace.
    Full,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum LifeState {
    Active,
    /// Unconscious or bled out; alive while the rescue window lasts.
    Downed,
    Dead,
    Fled,
    Surrendered,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum SideResult {
    Won,
    Lost,
    Fled,
    Surrendered,
    Stalemate,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Carryover {
    pub lost_equipment:Vec<Equipped>,
    pub stabilized_ticks:u32,
    pub next_injury:u32,
    pub equipment: Vec<Equipped>,
    pub nerve_armed: u8,
    pub nerve_reprieve_ticks: u64,
    pub actor: ActorId,
    pub vitality: i32,
    /// What vitality could have been and what it was on entering, so whoever keeps the
    /// combatant can carry the change over in its own units.
    pub vitality_max: i32,
    pub vitality_start: i32,
    pub blood: i32,
    pub gauges: Vec<(GaugeId, i32)>,
    pub injuries: Vec<Injury>,
    /// Legacy slot summary for diagnostics; unique ownership and wear use equipment provenance.
    pub integrity: Vec<(EquipSlot, i32)>,
    /// Pieces that ended the fight out of their owner's hands or off their body.
    pub dropped: Vec<EquipSlot>,
    /// Parts that ended the fight crippled or gone, ascending.
    pub broken: Vec<PartId>,
    pub consumed: Vec<(ItemRef, u16)>,
    pub proficiency: Vec<(FamilyId, i32)>,
    pub alive: bool,
    pub status: LifeState,
    pub statuses: Vec<StatusId>,
    pub kills: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum SocialKind {
    AllyRescued,
    AllyAbandoned,
    FriendlyFire,
    MercyShown,
    Surrendered,
    TurnedFight,
    Heartened,
    LostHeartFirst,
}

/// A rule-level fact about how combatants treated each other. `subject` did it to `object`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SocialEvent {
    pub kind: SocialKind,
    pub subject: ActorId,
    pub object: Option<ActorId>,
    pub cause: EventId,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Contribution {
    pub actor: ActorId,
    /// Share of all damage this combatant's side dealt, permille.
    pub damage_share: u16,
    /// Share of everything this combatant's side did, permille: damage dealt and
    /// vitality given back to others of the side, counted alike.
    pub effort_share: u16,
    pub assists: u16,
    pub rescues: u16,
    pub last_hit: bool,
    /// Vitality this combatant gave back to others of their side, as the fight counted it
    /// for `effort_share`.
    pub mended: i32,
    /// Things this combatant set right on someone else: a wound closed, a poison ended,
    /// a fallen companion steadied or brought round, each counted once.
    pub tended: u16,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Outcome {
    pub impacts:Vec<crate::record::ImpactRecord>,
    pub deaths: Vec<DeathRecord>,
    pub phases: Vec<PhaseRecord>,
    pub nerve_tests: Vec<NerveTest>,
    pub stress: Vec<StressChange>,
    pub tempo: crate::tempo::Tempo,
    pub results: Vec<(SideId, SideResult)>,
    pub duration: u32,
    pub carryover: Vec<Carryover>,
    pub social: Vec<SocialEvent>,
    pub contribution: Vec<Contribution>,
    pub learned: Vec<(ActorId, KnowledgeFact)>,
    pub log: Log,
    pub trace: Option<Trace>,
    /// blake3 of the canonical final state; identical under every recorder.
    pub state_digest: [u8; 32],
    /// blake3 of the canonical Log; `None` under `Recorder::Off`.
    pub log_digest: Option<[u8; 32]>,
    /// The fight hit a structural limit instead of reaching a result.
    pub stalled: bool,
}

#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct DeathRecord {pub target:ActorId,pub by:Option<ActorId>,pub origin:Option<DamageOriginId>,pub cause:EventId}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct PhaseRecord {pub actor:ActorId,pub doctrine:DoctrineId,pub cause:EventId,pub observers:Vec<ActorId>}
