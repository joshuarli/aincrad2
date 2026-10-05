//! Subjective information available to a player at a decision point.

use a2_base::ids::*;
use a2_base::{Permille, SimTime};
use serde::{Deserialize, Serialize};

use crate::turn::{Act, Action, FactRef, Failure, Policy, Proposal, Window};

macro_rules! contract {
    ($($item:item)*) => {$(
        #[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
        #[cfg_attr(feature = "codegen", derive(ts_rs::TS, schemars::JsonSchema))]
        $item
    )*};
}

macro_rules! named {
    ($($name:ident($id:ty)),* $(,)?) => {$(contract! {
        pub struct $name { pub id: $id, pub name: String }
    })*};
}

named! {
    NamedLocation(LocationId), NamedPlayer(PlayerId), NamedItemKind(ItemKindId),
    NamedSkill(SkillId), NamedCareer(CareerId), NamedGoal(GoalKindId),
    NamedMethod(MethodId), NamedTrait(TraitId), NamedVendor(VendorId), NamedBoss(BossId),
    NamedQuest(QuestId), NamedStorylet(StoryletId), NamedChronicleKind(ChronicleKindId),
}

contract! {
    pub struct Clock { pub day: u32, pub minute_of_day: u32 }

    pub struct EquipmentStatus {
        pub item: ItemId,
        pub kind: NamedItemKind,
        pub plus: u8,
        pub durability: u16,
    }

    /// Something a fight left on the body. `wound` is absent for a part that is gone.
    pub struct InjuryStatus {
        /// The part, as `craft-prosthetic` names it.
        pub part: u8,
        pub part_name: String,
        pub wound: Option<String>,
        /// 1 light, 2 serious, 3 grave.
        pub severity: u8,
        pub permanent: bool,
        /// It will not mend rightly until someone treats it.
        pub needs_treatment: bool,
        pub treated: bool,
        /// The made part worn in place of one that is gone.
        pub prosthetic: Option<ItemId>,
        pub mends: Option<SimTime>,
    }

    pub struct InventoryEntry {
        pub item: Option<ItemId>,
        pub kind: NamedItemKind,
        pub qty: u16,
        pub plus: u8,
        pub durability: u16,
    }

    pub struct SkillStatus { pub slot: u8, pub skill: NamedSkill, pub proficiency: Permille }

    pub struct PartyStatus {
        pub id: PartyId,
        pub suspended: bool,
        pub leader: NamedPlayer,
        pub members: Vec<NamedPlayer>,
        pub next_action: Option<Action>,
    }

    pub struct RaidStatus {
        pub id: RaidId,
        pub boss: NamedBoss,
        pub leader: NamedPlayer,
        pub members: Vec<NamedPlayer>,
        pub next_action: Option<Action>,
    }

    pub struct SelfStatus {
        pub id: PlayerId,
        pub name: String,
        pub alive: bool,
        pub level: u8,
        pub xp: u32,
        pub xp_next: u32,
        pub hp: u32,
        pub hp_max: u32,
        pub fatigue: u16,
        pub col: u32,
        pub knowledge_sales_this_week: u32,
        pub location: NamedLocation,
        pub visited_locations: Vec<NamedLocation>,
        pub explored_locations: Vec<NamedLocation>,
        pub weapon: Option<EquipmentStatus>,
        pub armor: Option<EquipmentStatus>,
        pub injuries: Vec<InjuryStatus>,
        /// What fights have left on the nerves; it eases with days and with bed rest.
        pub stress: u16,
        /// At or above this, nerve is shaken and the body retreats sooner.
        pub stress_shaken: u16,
        pub skills: Vec<SkillStatus>,
        pub inventory: Vec<InventoryEntry>,
        pub quests: Vec<QuestStatus>,
        pub party: Option<PartyStatus>,
        pub raid: Option<RaidStatus>,
        pub policy: Policy,
    }

    pub struct TraitStatus { pub kind: NamedTrait, pub value: Permille }

    #[serde(rename_all = "kebab-case")]
    pub enum GoalOrigin {
        Career(NamedCareer),
        Event(EventId),
        Commitment(CommitmentId),
        Relationship(NamedPlayer),
    }

    pub struct GoalAbandonStatus { pub condition: u8, pub since: SimTime }

    pub struct GoalStatus {
        pub kind: NamedGoal,
        pub origin: GoalOrigin,
        pub target: i32,
        pub priority: i32,
        pub progress: Permille,
        pub failures: u8,
        pub abandonment: Vec<GoalAbandonStatus>,
        pub created: SimTime,
    }

    #[serde(rename_all = "kebab-case")]
    pub enum ReasonRef {
        Consideration { id: ConsiderationId, name: String },
        Belief(FactRef),
        Memory { about: NamedPlayer, slot: u8 },
        Commitment(CommitmentId),
        Event(EventId),
        Trait(NamedTrait),
    }

    pub struct Reason {
        #[serde(rename = "ref")]
        pub reference: ReasonRef,
        pub weight: i32,
    }

    pub struct AssumptionStatus {
        pub fact: FactRef,
        pub value: i32,
        pub confidence_min: Permille,
    }

    #[serde(rename_all = "kebab-case")]
    pub enum BoundStep {
        Action(Action),
        Repeat { action: Action, until: String, goal: NamedGoal, target: i32 },
        Act(Act),
        Attend { commitment: CommitmentId },
        Pending { method: NamedMethod, step: u8, goal: NamedGoal, target: i32 },
    }

    pub struct IntentionStatus {
        pub goal: u8,
        pub method: NamedMethod,
        pub step: u8,
        pub steps: Vec<BoundStep>,
        pub last_step_at: SimTime,
        pub assumptions: Vec<AssumptionStatus>,
        pub utility: i32,
        pub started: SimTime,
        pub protected_until: SimTime,
        pub failures: u8,
        pub reasons: Vec<Reason>,
    }

    pub struct ShockStatus { pub event: EventId, pub time: SimTime }

    pub struct MindStatus {
        pub traits: Vec<TraitStatus>,
        pub career: Option<NamedCareer>,
        pub career_since: SimTime,
        pub candidate_career: Option<NamedCareer>,
        pub candidate_reviews: u8,
        pub last_review_day: Option<u32>,
        pub recent_shock: Option<ShockStatus>,
        pub goals: Vec<GoalStatus>,
        pub intention: Option<IntentionStatus>,
    }

    #[serde(rename_all = "kebab-case")]
    pub enum BeliefSource {
        Observed,
        Told { source: NamedPlayer },
        Guide { author: NamedPlayer, item: ItemId },
        Beta,
        Inferred,
    }

    pub struct BeliefStatus {
        pub fact: FactRef,
        pub text: String,
        pub value: i32,
        pub confidence: Permille,
        pub source: BeliefSource,
        pub learned: SimTime,
        pub last_confirmed: SimTime,
        pub hops: u8,
    }

    pub struct MemoryStatus {
        pub kind: String,
        pub event: EventId,
        pub time: SimTime,
        pub weight: i16,
        pub text: String,
    }

    pub struct RelationshipStatus {
        pub player: NamedPlayer,
        pub affinity: i16,
        pub trust: i16,
        pub respect: i16,
        pub familiarity: Permille,
        pub friend: bool,
        pub memories: Vec<MemoryStatus>,
    }

    pub struct PerceivedPlayer {
        pub player: NamedPlayer,
        pub level: u8,
        pub weapon: Option<EquipmentStatus>,
        /// Parts plainly gone with nothing worn in their place, as `craft-prosthetic` names them.
        pub missing_parts: Vec<u8>,
        pub party: Option<PartyId>,
        pub raid: Option<RaidId>,
    }

    pub struct RouteStatus { pub to: NamedLocation, pub minutes: u16 }

    pub struct VendorStock {
        pub kind: NamedItemKind,
        pub buy_price: u32,
        pub sell_price: u32,
    }

    pub struct BuybackQuote { pub kind: NamedItemKind, pub unit_price: u32 }
    pub struct ItemRequirement { pub kind: NamedItemKind, pub qty: u16 }

    #[serde(rename_all = "kebab-case")]
    pub enum NpcServiceQuote {
        Repair { item: ItemId, fee: u32 },
        Upgrade { item: ItemId, plus: u8, fee: u32, needs: Vec<ItemRequirement>, success: Permille },
    }

    pub struct VendorStatus {
        pub vendor: NamedVendor,
        pub stock: Vec<VendorStock>,
        pub buyback: Vec<BuybackQuote>,
        pub services: Vec<NpcServiceQuote>,
    }

    pub struct InnQuote { pub fee: u32, pub minutes: u16 }

    pub struct QuestStatus {
        pub quest: NamedQuest,
        pub description: String,
        pub location: NamedLocation,
        pub needs: ItemRequirement,
        pub reward: NamedItemKind,
        pub accepted: bool,
        pub completed: bool,
    }

    pub struct LocalPerception {
        pub location: NamedLocation,
        pub inn: Option<InnQuote>,
        pub players: Vec<PerceivedPlayer>,
        pub vendors: Vec<VendorStatus>,
        pub quest_givers: Vec<QuestStatus>,
        pub landmarks: Vec<String>,
        pub routes: Vec<RouteStatus>,
    }

    #[serde(rename_all = "kebab-case")]
    pub enum MessageContent {
        Proposal(Proposal),
        Information(Vec<BeliefStatus>),
        Reply { message: MessageId, accept: bool },
    }

    pub struct InboxMessage {
        pub id: MessageId,
        pub from: NamedPlayer,
        pub time: SimTime,
        pub content: MessageContent,
        pub via: Option<NamedStorylet>,
    }

    #[serde(rename_all = "kebab-case")]
    pub enum CommitmentState { Proposed, Accepted, Active, Kept, Broken, Withdrawn, Refused, Expired }

    #[serde(rename_all = "kebab-case")]
    pub enum ObligationDuty {
        Attend,
        Give { goods: crate::Bundle },
        Upgrade { item: ItemId, plus: u8 },
        Return { item: ItemId },
        Escort { to: NamedLocation },
        RaidSignup,
    }

    #[serde(rename_all = "kebab-case")]
    pub enum ObligationState { Pending, Kept, Broken, Withdrawn, Cancelled }

    pub struct ObligationStatus {
        pub player: NamedPlayer,
        pub duty: ObligationDuty,
        pub state: ObligationState,
    }

    pub struct OfferedItem {
        pub item: ItemId,
        pub kind: NamedItemKind,
        pub plus: u8,
        pub durability: u16,
        pub facts: Vec<FactRef>,
        pub author: Option<NamedPlayer>,
    }

    pub struct CommitmentStatus {
        pub id: CommitmentId,
        pub proposer: NamedPlayer,
        pub recipient: NamedPlayer,
        pub proposal: Proposal,
        pub state: CommitmentState,
        pub obligations: Vec<ObligationStatus>,
        pub offered_items: Vec<OfferedItem>,
        pub window: Option<Window>,
        pub location: Option<NamedLocation>,
    }

    pub struct Opportunity {
        pub storylet: NamedStorylet,
        pub description: String,
        pub cast: Vec<NamedPlayer>,
        pub act: Act,
    }

    pub struct ActionOutcome {
        pub action: Action,
        pub minutes: u32,
        pub encounters_won: u16,
        pub damage_taken: u32,
        pub potions_used: u16,
        pub col: i32,
        pub xp: u32,
        pub loot: Vec<InventoryEntry>,
        pub learned: Vec<BeliefStatus>,
        pub events: Vec<String>,
    }

    pub struct JournalEntry {
        pub event: EventId,
        pub time: SimTime,
        pub kind: NamedChronicleKind,
        pub text: String,
        pub participants: Vec<NamedPlayer>,
        pub reasons: Vec<Reason>,
    }

    #[serde(rename_all = "kebab-case")]
    pub enum RunEnd { FloorCleared, AllDead, Stalled }

    /// Includes self-state, subjective knowledge and public terminal notifications.
    pub struct Observation {
        pub protocol: u32,
        pub run_end: Option<RunEnd>,
        pub time: Clock,
        #[serde(rename = "self")]
        pub me: SelfStatus,
        pub mind: MindStatus,
        pub here: LocalPerception,
        pub last_outcome: Option<ActionOutcome>,
        pub beliefs: Vec<BeliefStatus>,
        pub relationships: Vec<RelationshipStatus>,
        pub inbox: Vec<InboxMessage>,
        pub commitments: Vec<CommitmentStatus>,
        pub opportunities: Vec<Opportunity>,
        pub failures: Vec<Failure>,
    }
}
