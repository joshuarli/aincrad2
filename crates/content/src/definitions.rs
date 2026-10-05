//! Typed, direct-indexed content tables shared by native and WebAssembly runs.

use a2_base::fixed::{Curve, Permille};
use a2_base::ids::*;
use serde::{Deserialize, Serialize};

macro_rules! definition {
    ($(#[$meta:meta])* $name:ident { $($field:ident : $ty:ty),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
        pub struct $name { $(pub $field: $ty),* }
    };
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum LocationKind { Town, Village, Field, Labyrinth, Boss }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ItemKind { Material, Weapon, Armor, Consumable, Page, Guide }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ItemRarity { Poor, Common, Uncommon, Rare, Epic, Legendary }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum VerbKind { Action, Act }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum FactType { Location, Item, Boss, Player, Skill, Quest, Phase, Aspect, Bool, Minutes, Level, Yield, Col, Pattern, Time, Occupation, Opinion, Power, Proficiency }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum StoryletKind { Offer, Observe }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum OfferKind { InviteParty, ShareFacts, SellFact, SellMaterials, AskMaterials, Meet, AskEscort, Commission, RaidSignup, Friend, AnnounceRaid }

// Zero tuning denotes a kernel-only pack. Playable packs must populate every field.
definition!(#[derive(Default)] TuningDef {
    hp_base: u16, hp_per_level: u16, attack_per_level: u16, defense_per_level: u16,
    proficiency_attack_divisor: u16, xp_per_level: u16, discovery_xp: u16,
    xp_danger: Vec<(i16, u16)>, party_xp: Vec<u16>, combat_exchanges: u16,
    variance_min: u16, variance_max: u16, durability_per_encounter: u16,
    hunt_fatigue: u16, explore_fatigue: u16, travel_fatigue: u16,
    fatigue_penalty_at: u16, fatigue_attack_multiplier: u16,
    rest_fatigue_per_hour: u16, rest_full_hp_minutes: u16, inn_stay_minutes: u16,
    explore_minutes: u16, upgrade_minutes: u16, repair_minutes: u16,
    write_guide_minutes: u16, copy_guide_minutes: u16, max_episode_minutes: u16,
    potion_heal: u16, npc_success_multiplier: u16, npc_upgrade_fee: u16, npc_repair_fee: u16,
    player_repair_fee: u16, combat_skill_gain: u16, searching_skill_gain: u16,
    smithing_skill_gain: u16, boss_surprise_multiplier: u16, boss_reset_minutes: u16,
    career_margin: u16, method_margin: u16,
    trait_drift_limit: u16, confidence_tell: u16, belief_limit: u16, relationship_limit: u16,
    gossip_facts: u16, default_retreat_below: u16, default_potion_below: u16,
    raid_min_level: u16, raid_min_size: u16,
    career_reviews:u8, assumption_confidence:u16, emergency_hp:u16, emergency_fatigue:u16,
    offer_threshold:u16, proposal_threshold:u16, obligation_base:u16, obligation_loyalty_weight:u16,
    obligation_relationship_weight:u16, offer_trait_threshold:u16, raid_grace_minutes:u16, boss_surprise_exchanges:u16, hop_decay:u16, relationship_familiarity_decay:u16, relationship_trust_decay:u16, relationship_affinity_decay:u16, saved_hp_threshold:u16, last_attack_envy_divisor:u16,
    significance_rarity_bonus:u16, significance_participant_weight:u16, significance_reversal_bonus:u16,
    narrow_survival_hp_threshold:u16, wealth_loss_threshold:u16, trait_drift_significance:u16, knowledge_sales_week_target:u16,
    player_upgrade_success_base:u16, player_upgrade_skill_divisor:u16, smithing_success_gain_multiplier:u16, conflicting_evidence_divisor:u16, misinformation_trust_divisor:u16, encounter_group_danger_after:u16, encounter_group_danger_cap:u16
});
definition!(PopulationDef { count:u16, beta_count:u16, start:LocationId, start_minute:u32,
    wallet:u32, weapon:ItemKindId, potion:ItemKindId, potion_count:u16, combat_skill:SkillId,
    friend_count:u16, friend_min:u16, friend_max:u16, trait_ranges:Vec<(TraitId,u16,u16,u16)>,
    beta_trait_ranges:Vec<(TraitId,u16,u16,u16)> });
impl Default for PopulationDef {
    fn default() -> Self { Self { count:0,beta_count:0,start:LocationId(0),start_minute:0,wallet:0,
        weapon:ItemKindId(0),potion:ItemKindId(0),potion_count:0,combat_skill:SkillId(0),friend_count:0,
        friend_min:0,friend_max:0,trait_ranges:Vec::new(),beta_trait_ranges:Vec::new() } }
}
definition!(LocationDef { id:LocationId, name:String, kind:LocationKind, safe:bool,
    level_min:u16, level_max:u16, hidden:bool, difficulty:u16, inn_price:u16,
    encounter_table:Option<EncounterTableId>, encounters_per_hour:u16, spawn_pool:u16, respawn_per_hour:u16,
    tavern_sessions:Vec<(u16,u16)>, monument:bool });
definition!(EdgeDef { id:EdgeId, from:LocationId, to:LocationId, minutes:u16, hidden:bool, encounter_rate:u16 });
definition!(DropDef { item:ItemKindId, chance:Permille, quantity:u16 });
definition!(MonsterDef { id:MonsterId, name:String, level:u16, hp:u16, attack:u16, defense:u16, col_min:u16, col_max:u16, drops:Vec<DropDef> });
definition!(EncounterGroupDef { monster:MonsterId, count:u16, weight:u16 });
definition!(EncounterTableDef { id:EncounterTableId, name:String, groups:Vec<EncounterGroupDef> });
definition!(PatternDef { id:PatternId, name:String });
// How blows read in a battle record. A strike groups the weapons, monsters and boss
// patterns that share a combat idiom, so a hit names its verb from who landed it
// and how much of the target's health it took. Presentation only: no strike changes
// how a fight resolves.
definition!(StrikeDef { id:StrikeId, name:String, weapons:Vec<ItemKindId>, monsters:Vec<MonsterId>,
    patterns:Vec<StrikePatternDef>, tiers:Vec<StrikeTierDef>, finishers:Vec<String> });
// A boss pattern in this idiom and the clause that announces it, e.g. "raises a heavy axe".
definition!(StrikePatternDef { pattern:PatternId, intro:String });
// Verbs for blows that take up to `up_to` of the target's health (the last tier is
// open-ended, `None`). Several verbs in a tier are interchangeable synonyms.
definition!(StrikeTierDef { up_to:Option<Permille>, verbs:Vec<String> });
definition!(BossPhaseDef { below_hp:Permille, pattern:PatternId, hp:u32, attack:u16, targets:u16 });
definition!(BossDef { id:BossId, name:String, location:LocationId, phases:Vec<BossPhaseDef>, sentinel:MonsterId, reward:ItemKindId, recommended_power:u32 });
definition!(ItemKindDef { id:ItemKindId, name:String, kind:ItemKind, rarity:ItemRarity, attack:u16, defense:u16, per_plus:u16, max_plus:u16, durability:u16, heal:u16, buy_price:u16, sell_price:u16 });
definition!(UpgradeDef { plus:u16, needs:Vec<(ItemKindId,u16)>, base_success:Permille });
definition!(VendorStockDef { item:ItemKindId, price:u16 });
definition!(VendorDef { id:VendorId, name:String, location:LocationId, smith:bool, stock:Vec<VendorStockDef> });
definition!(QuestFactDef { kind:FactKindId, a:u32, b:u32 });
definition!(QuestDef { id:QuestId, name:String, location:LocationId, needs:ItemKindId, quantity:u16, reward:ItemKindId, teaches:Vec<QuestFactDef> });
definition!(SkillDef { id:SkillId, name:String });
definition!(FactKindDef { id:FactKindId, name:String, args:Vec<FactType>, value:FactType,
    secrecy:Permille, news:Permille, decay_per_day:u16, price:u16, lie_allowed:bool,
    truth:Option<String>, track:bool, floor:u16, cap:u16 });
definition!(TraitDef { id:TraitId, name:String });
definition!(DriftRuleDef { id:DriftRuleId, name:String, changes:Vec<(TraitId,i16)> });
definition!(CurveDef { id:CurveId, name:String, curve:Curve });
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ConsiderationArgument { Trait(TraitId), Skill(SkillId), Location(LocationId), Career(CareerId) }
definition!(ConsiderationDef { id:ConsiderationId, name:String, input:String, argument:Option<ConsiderationArgument>, curve:CurveId, weight:u16 });
definition!(WeightedConsideration { consideration:ConsiderationId, gate:bool });
definition!(CareerDef { id:CareerId, name:String, slot:Option<SkillId>, goals:Vec<(GoalKindId,u16)>, considerations:Vec<WeightedConsideration> });
definition!(GoalAbandonDef { condition:String, days:u16 });
definition!(GoalDef { id:GoalKindId, name:String, complete:String, abandon_after_failures:u16, abandon_if:Vec<GoalAbandonDef>, methods:Vec<MethodId> });
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum StepOperator { Verb(VerbId), Subgoal(GoalKindId), Attend }
definition!(StepDef { operator:StepOperator, selector:Option<String>, argument:Option<String>, until:Option<String> });
definition!(MethodDef { id:MethodId, name:String, goal:GoalKindId, min_minutes:u16, considerations:Vec<WeightedConsideration>, steps:Vec<StepDef> });
definition!(VerbDef { id:VerbId, name:String, kind:VerbKind, resolver:String, describe:String,
    min_minutes:u16, max_minutes:u16, fatigue_per_hour:u16, learns:Vec<FactKindId>, chronicles:Vec<ChronicleKindId> });
definition!(RelRuleDef { id:RelRuleId, name:String, trust:i16, affinity:i16, respect:i16, familiarity:i16, memory:bool });
definition!(MemoryKindDef { id:MemoryKindId, name:String });
definition!(CommitmentKindDef { name:String, grace_minutes:u16, significance:u16 });
definition!(ChronicleKindDef { id:ChronicleKindId, name:String, significance:u16, template:String, magnitude_curve:Option<CurveId> });
definition!(StoryletRoleDef { name:String, selector:String, requires:Vec<String> });
definition!(StoryletDef { id:StoryletId, name:String, kind:StoryletKind, anchor:String,
    roles:Vec<StoryletRoleDef>, requires:Vec<String>, considerations:Vec<WeightedConsideration>,
    verb:Option<VerbId>, offer:Option<OfferKind>, window_minutes:u16, quantity:u16, price_multiplier:u16,
    base_price:u16, weight:u16, cooldown_minutes:u16, present:String });
definition!(TemplateDef { name:String, text:String });
definition!(BetaFactDef { kind:FactKindId, a:u32, b:u32, value:i32, confidence:Permille, stale:bool });
definition!(#[derive(Default)] RegistryRefs { inputs:Vec<String>, selectors:Vec<String>, conditions:Vec<String>, predicates:Vec<String>, resolvers:Vec<String>, truths:Vec<String> });
/// Legacy packs retain retired table slots; normal compilation leaves this list empty.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum RetiredId {
    Location(LocationId),
    Edge(EdgeId),
    Monster(MonsterId),
    EncounterTable(EncounterTableId),
    Pattern(PatternId),
    Strike(StrikeId),
    Boss(BossId),
    Item(ItemKindId),
    Vendor(VendorId),
    Quest(QuestId),
    Skill(SkillId),
    Fact(FactKindId),
    Trait(TraitId),
    Drift(DriftRuleId),
    Curve(CurveId),
    Consideration(ConsiderationId),
    Career(CareerId),
    Goal(GoalKindId),
    Method(MethodId),
    Verb(VerbId),
    RelRule(RelRuleId),
    Memory(MemoryKindId),
    Chronicle(ChronicleKindId),
    Storylet(StoryletId),
    Name(NameId),
}
impl From<LocationId> for RetiredId { fn from(id:LocationId)->Self { Self::Location(id) } }
impl From<EdgeId> for RetiredId { fn from(id:EdgeId)->Self { Self::Edge(id) } }
impl From<MonsterId> for RetiredId { fn from(id:MonsterId)->Self { Self::Monster(id) } }
impl From<EncounterTableId> for RetiredId { fn from(id:EncounterTableId)->Self { Self::EncounterTable(id) } }
impl From<PatternId> for RetiredId { fn from(id:PatternId)->Self { Self::Pattern(id) } }
impl From<StrikeId> for RetiredId { fn from(id:StrikeId)->Self { Self::Strike(id) } }
impl From<BossId> for RetiredId { fn from(id:BossId)->Self { Self::Boss(id) } }
impl From<ItemKindId> for RetiredId { fn from(id:ItemKindId)->Self { Self::Item(id) } }
impl From<VendorId> for RetiredId { fn from(id:VendorId)->Self { Self::Vendor(id) } }
impl From<QuestId> for RetiredId { fn from(id:QuestId)->Self { Self::Quest(id) } }
impl From<SkillId> for RetiredId { fn from(id:SkillId)->Self { Self::Skill(id) } }
impl From<FactKindId> for RetiredId { fn from(id:FactKindId)->Self { Self::Fact(id) } }
impl From<TraitId> for RetiredId { fn from(id:TraitId)->Self { Self::Trait(id) } }
impl From<DriftRuleId> for RetiredId { fn from(id:DriftRuleId)->Self { Self::Drift(id) } }
impl From<CurveId> for RetiredId { fn from(id:CurveId)->Self { Self::Curve(id) } }
impl From<ConsiderationId> for RetiredId { fn from(id:ConsiderationId)->Self { Self::Consideration(id) } }
impl From<CareerId> for RetiredId { fn from(id:CareerId)->Self { Self::Career(id) } }
impl From<GoalKindId> for RetiredId { fn from(id:GoalKindId)->Self { Self::Goal(id) } }
impl From<MethodId> for RetiredId { fn from(id:MethodId)->Self { Self::Method(id) } }
impl From<VerbId> for RetiredId { fn from(id:VerbId)->Self { Self::Verb(id) } }
impl From<RelRuleId> for RetiredId { fn from(id:RelRuleId)->Self { Self::RelRule(id) } }
impl From<MemoryKindId> for RetiredId { fn from(id:MemoryKindId)->Self { Self::Memory(id) } }
impl From<ChronicleKindId> for RetiredId { fn from(id:ChronicleKindId)->Self { Self::Chronicle(id) } }
impl From<StoryletId> for RetiredId { fn from(id:StoryletId)->Self { Self::Storylet(id) } }
impl From<NameId> for RetiredId { fn from(id:NameId)->Self { Self::Name(id) } }
