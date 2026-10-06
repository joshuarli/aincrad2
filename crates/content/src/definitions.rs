//! Typed, direct-indexed content tables shared by native and WebAssembly runs.

use a2_base::fixed::{Curve, Permille};
use a2_base::ids::*;
use serde::{Deserialize, Serialize};
use crate::stats::{ConditionSlot, ModifierDef};
use crate::runtime::ScaleName;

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
pub enum ItemKind { Material, Weapon, Armor, Consumable, Page, Guide, Prosthetic }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ItemRarity { Poor, Common, Uncommon, Rare, Epic, Legendary }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum VerbKind { Action, Act }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum FactType { Location, Item, Boss, Player, Skill, Quest, Phase, Aspect, Bool, Minutes, Level, Yield, Col, Pattern, Time, Occupation, Opinion, Power, Proficiency, Monster }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum StoryletKind { Offer, Observe }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum OfferKind { InviteParty, ShareFacts, SellFact, SellMaterials, AskMaterials, Meet, AskEscort, Commission, RaidSignup, Friend, AnnounceRaid }

// Zero tuning denotes a kernel-only pack. Playable packs must populate every field.
definition!(#[derive(Default)] TuningDef {
    hp_base: u16, hp_per_level: u16, xp_per_level: u16, discovery_xp: u16,
    xp_danger: Vec<(i16, u16)>, party_xp: Vec<u16>,

    hunt_fatigue: u16, explore_fatigue: u16, travel_fatigue: u16,
    fatigue_penalty_at: u16,
    rest_fatigue_per_hour: u16, rest_full_hp_minutes: u16, inn_stay_minutes: u16,
    explore_minutes: u16, upgrade_minutes: u16, repair_minutes: u16,
    write_guide_minutes: u16, copy_guide_minutes: u16, max_episode_minutes: u16,
    npc_success_multiplier: u16, npc_upgrade_fee: u16, npc_repair_fee: u16, prosthetic_fee: u16,
    player_repair_fee: u16, combat_skill_gain: u16, searching_skill_gain: u16,
    smithing_skill_gain: u16, boss_reset_minutes: u16,
    career_margin: u16, method_margin: u16,
    trait_drift_limit: u16, confidence_tell: u16, belief_limit: u16, relationship_limit: u16,
    gossip_facts: u16, default_retreat_below: u16, default_potion_below: u16,
    raid_min_level: u16, raid_min_size: u16,
    career_reviews:u8, assumption_confidence:u16, emergency_hp:u16, emergency_fatigue:u16,
    offer_threshold:u16, proposal_threshold:u16, obligation_base:u16, obligation_loyalty_weight:u16,
    obligation_relationship_weight:u16, offer_trait_threshold:u16, raid_grace_minutes:u16, raid_notice_minutes:u16, hop_decay:u16, relationship_familiarity_decay:u16, relationship_trust_decay:u16, relationship_affinity_decay:u16, last_attack_envy_divisor:u16,
    significance_rarity_bonus:u16, significance_participant_weight:u16, significance_reversal_bonus:u16,
    narrow_survival_hp_threshold:u16, wealth_loss_threshold:u16, trait_drift_significance:u16, knowledge_sales_week_target:u16,
    player_upgrade_success_base:u16, player_upgrade_skill_divisor:u16, smithing_success_gain_multiplier:u16, conflicting_evidence_divisor:u16, misinformation_trust_divisor:u16, encounter_group_danger_after:u16, encounter_group_danger_cap:u16,
    carry_kinds_per_point:u16, belief_capacity_step:u16, haggle_step:u16, persuasion_weight:u16,
    // How much more attack, permille, a weapon of another type must have before a person takes it over one of their own.
    weapon_type_margin:u16
});
/// What a point of a sheet's budget may go on: a trait of a family not yet held, at its
/// first level, or one more level of a trait already held.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Purchase { New(TraitFamily), Raise }
definition!(
    /// `trait_ranges` are the temperament axes, each drawn from its triangle. The rest is
    /// how a sheet is dealt: the points everyone is built from, the permille of them flaws
    /// may give back, the chance of a flaw and of its second level, and the shares by which
    /// a background, a weapon aptitude and each purchase are drawn. `starting_weapons` is
    /// the practice weapon a person of each handed-out weapon type arrives with; `weapon`
    /// is what anyone else arrives with. `cast` puts the authored
    /// people among the population, and `cast_extended_from` is the population from which
    /// the extended ones are among them too.
    PopulationDef { count:u16, start:LocationId, start_minute:u32,
    wallet:u32, weapon:ItemKindId, potion:ItemKindId, potion_count:u16, combat_skill:SkillId,
    friend_count:u16, friend_min:u16, friend_max:u16, trait_ranges:Vec<(TraitId,u16,u16,u16)>,
    sheet_budget:u8, refund_cap:u16, flaw_chance:u16, flaw_level_two:u16,
    backgrounds:Vec<(BackgroundId,u16)>, weapon_types:Vec<(WeaponTypeId,u16)>, starting_weapons:Vec<(WeaponTypeId,ItemKindId)>, buys:Vec<(Purchase,u16)>,
    cast:bool, cast_extended_from:u16 });
impl Default for PopulationDef {
    fn default() -> Self { Self { count:0,start:LocationId(0),start_minute:0,wallet:0,
        weapon:ItemKindId(0),potion:ItemKindId(0),potion_count:0,combat_skill:SkillId(0),friend_count:0,
        friend_min:0,friend_max:0,trait_ranges:Vec::new(),sheet_budget:0,refund_cap:0,flaw_chance:0,flaw_level_two:0,
        backgrounds:Vec::new(),weapon_types:Vec::new(),starting_weapons:Vec::new(),buys:Vec::new(),cast:false,cast_extended_from:0 } }
}
definition!(LocationDef { id:LocationId, name:String, kind:LocationKind, safe:bool,
    level_min:u16, level_max:u16, hidden:bool, difficulty:u16, inn_price:u16,
    encounter_table:Option<EncounterTableId>, encounters_per_hour:u16, spawn_pool:u16, respawn_per_hour:u16,
    tavern_sessions:Vec<(u16,u16)>, monument:bool });
definition!(EdgeDef { id:EdgeId, from:LocationId, to:LocationId, minutes:u16, hidden:bool, encounter_rate:u16 });
definition!(DropDef { item:ItemKindId, chance:Permille, quantity:u16 });
definition!(MonsterDef { id:MonsterId, name:String, level:u16, col_min:u16, col_max:u16, drops:Vec<DropDef> });
definition!(EncounterGroupDef { monster:MonsterId, count:u16, weight:u16 });
definition!(EncounterTableDef { id:EncounterTableId, name:String, groups:Vec<EncounterGroupDef> });
definition!(PatternDef { id:PatternId, name:String });
definition!(BossPhaseDef { below_hp:Permille, pattern:PatternId, hp:u32 });
definition!(BossDef { id:BossId, name:String, location:LocationId, phases:Vec<BossPhaseDef>, sentinel:MonsterId, reward:ItemKindId, recommended_power:u32 });
definition!(
    /// `weapon_type` is what kind of weapon a weapon is, where it says; nothing else has one.
    ItemKindDef { id:ItemKindId, name:String, kind:ItemKind, rarity:ItemRarity, attack:u16, defense:u16, per_plus:u16, max_plus:u16, durability:u16, heal:u16, buy_price:u16, sell_price:u16, weapon_type:Option<WeaponTypeId> });
definition!(
    /// A kind of weapon the world knows: what an aptitude is for and what a weapon is one of.
    WeaponTypeDef { id:WeaponTypeId, name:String, title:String });
definition!(UpgradeDef { plus:u16, needs:Vec<(ItemKindId,u16)>, base_success:Permille });
definition!(VendorStockDef { item:ItemKindId, price:u16 });
definition!(VendorDef { id:VendorId, name:String, location:LocationId, smith:bool, stock:Vec<VendorStockDef> });
definition!(QuestFactDef { kind:FactKindId, a:u32, b:u32 });
definition!(QuestDef { id:QuestId, name:String, location:LocationId, needs:ItemKindId, quantity:u16, reward:ItemKindId, teaches:Vec<QuestFactDef> });
definition!(SkillDef { id:SkillId, name:String });
definition!(FactKindDef { id:FactKindId, name:String, args:Vec<FactType>, value:FactType,
    secrecy:Permille, news:Permille, decay_per_day:u16, price:u16, lie_allowed:bool,
    truth:Option<String>, track:bool, floor:u16, cap:u16 });
spelled!(
    /// What kind of thing a trait is. A temperament axis is a permille value every person
    /// has; everything else is held at a level from 1 to 5 or not at all.
    TraitFamily { Temperament => "temperament", Gift => "gift", Flaw => "flaw", Fear => "fear", Aptitude => "aptitude", Knack => "knack", Appetite => "appetite", Keeping => "keeping", Lifestyle => "lifestyle" }
);
/// What a trait is a trait about, where it is about one thing.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum TraitAbout { Nothing, Weapon(WeaponTypeId), Skill(SkillId), Technique(String), Feared(String) }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TemperamentEnd { Low, High }
/// What the levels of a trait cost in all, one to five, for each point of its weight.
pub const LEVEL_COST:[i32;5]=[1,3,6,10,15];
definition!(
    /// `levels` names the levels one to five, or is one name used at every level; `low`
    /// names the other end of a temperament axis and is empty on everything else. `weight`
    /// is the points a level costs for each unit of [`LEVEL_COST`], negative for what
    /// gives points back.
    TraitDef { id:TraitId, name:String, title:String, family:TraitFamily, low:Vec<String>, levels:Vec<String>, weight:i8, describe:String, modifiers:Vec<ModifierDef>, opposite:Option<TraitId>, about:TraitAbout });
impl TraitDef {
    /// A temperament axis known by its name alone, as decision code knows it.
    pub fn axis(id:TraitId,name:&str)->Self { Self {id,name:name.into(),title:name.into(),family:TraitFamily::Temperament,low:Vec::new(),levels:Vec::new(),weight:0,describe:String::new(),modifiers:Vec::new(),opposite:None,about:TraitAbout::Nothing} }
    /// The points holding this trait at `level` costs in all; negative for a flaw. Level 0 is not holding it.
    pub fn cost(&self,level:u8)->i32 { if level==0 {0} else {i32::from(self.weight)*LEVEL_COST[usize::from(level)-1]} }
    /// What someone at `level` of this trait is called; `end` chooses the side of a temperament axis.
    pub fn word(&self,end:TemperamentEnd,level:u8)->Option<&str> {
        let names=if end==TemperamentEnd::Low&&self.family==TraitFamily::Temperament {&self.low} else {&self.levels};
        let at=usize::from(level).checked_sub(1)?;
        names.get(if names.len()==1 {0} else {at}).map(String::as_str)
    }
}
definition!(
    /// A life someone had outside: an age range, the traits it comes with at their levels,
    /// what it costs of the budget, the dishes one of which is home, and the first line of
    /// a biography, in which `{age}` stands for the age.
    BackgroundDef { id:BackgroundId, name:String, title:String, age_min:u8, age_max:u8, cost:u8, grants:Vec<(TraitId,u8)>, comfort_foods:Vec<ComfortFoodId>, first_line:String });
spelled!(
    /// Which worlds an authored person is in: the core and those tied to them in every
    /// world with a cast, the extended only in a world large enough to hold them.
    CastTier { Core => "core", Tied => "tied", Extended => "extended" }
);
definition!(
    /// An authored person: the name they go by and the one they had outside, a sheet,
    /// where they stand on the temperament axes their author chose (every other axis is
    /// drawn as anyone's is), the kind of weapon they carry, who their friends were on the
    /// first day, their first evening in words, and the conditions they begin it with.
    /// All of it is read once, when the person is made; after that they are anyone.
    CastDef { id:CastId, name:String, handle:NameId, real_name:String, tier:CastTier, sheet:crate::sheet::Sheet, temperament:Vec<(TraitId,Permille)>, weapon_type:WeaponTypeId, friends:Vec<CastId>, starts:String, starts_with:Vec<ConditionId> });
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
definition!(CommitmentKindDef { name:String, grace_minutes:u16 });
definition!(ChronicleKindDef { id:ChronicleKindId, name:String, significance:u16, template:String, magnitude_curve:Option<CurveId> });
definition!(StoryletRoleDef { name:String, selector:String, requires:Vec<String> });
definition!(StoryletDef { id:StoryletId, name:String, kind:StoryletKind, anchor:String,
    roles:Vec<StoryletRoleDef>, requires:Vec<String>, considerations:Vec<WeightedConsideration>,
    verb:Option<VerbId>, offer:Option<OfferKind>, window_minutes:u16, quantity:u16, price_multiplier:u16,
    base_price:u16, weight:u16, cooldown_minutes:u16, present:String });
definition!(TemplateDef { name:String, text:String });
definition!(
    /// A named, timed state on a person. `graded` means it is held at a grade from 1 to 5,
    /// which is the level its per-level modifiers count; otherwise it is always grade 1.
    /// `then` is the condition it becomes when it runs out.
    ConditionDef { id:ConditionId, name:String, title:String, slot:Option<ConditionSlot>, describe:String, lasts_minutes:u16, graded:bool, modifiers:Vec<ModifierDef>, in_a_fight:Option<String>, then:Option<ConditionId> });
definition!(
    /// Something a person can come to depend on. Its level runs 0..=1000: use raises it, each
    /// day lowers it, and at or above `dependence_at` a day without it brings on `without`.
    HabitDef { id:HabitId, name:String, title:String, describe:String, gain_per_use:u16, fade_per_day:u16, tolerance_at:u16, dependence_at:u16, without:ConditionId, dry_days_to_clear:u16 });
definition!(ScaleRung { at:i32, rank:Option<String>, word:String });
definition!(
    /// The words for a number: each rung names every value from its `at` up to the next
    /// rung's, and `below` names whatever lies under the first.
    ScaleDef { id:ScaleId, name:String, quantity:String, describe:String, below:String, rungs:Vec<ScaleRung> });
impl ScaleDef {
    fn rung(&self, value:i32)->Option<usize> { self.rungs.iter().rposition(|rung|rung.at<=value) }
    /// The rank, where the scale has them, and the word for `value`.
    pub fn read(&self, value:i32)->(Option<&str>,&str) {
        match self.rung(value) { Some(index)=>(self.rungs[index].rank.as_deref(),&self.rungs[index].word), None=>(None,&self.below) }
    }
    /// The values that read as `value` does: from the first bound up to but not including
    /// the second. A side with no bound runs on without end.
    pub fn bounds(&self, value:i32)->(Option<i32>,Option<i32>) {
        match self.rung(value) { Some(index)=>(Some(self.rungs[index].at),self.rungs.get(index+1).map(|rung|rung.at)), None=>(None,self.rungs.first().map(|rung|rung.at)) }
    }
}
impl crate::Content {
    /// The authored people who are in a world of this pack, in the order they take its
    /// first places: nobody with the cast off, and never more than the population.
    pub fn cast_present(&self)->impl Iterator<Item=&CastDef> {
        let population=&self.population;
        self.cast.iter().filter(move |member|population.cast&&(member.tier!=CastTier::Extended||population.count>=population.cast_extended_from)).take(usize::from(population.count))
    }
    /// Where a temperament value stands on its axis: the end it leans to and how far, from
    /// 0 at the middle to 5. The level is the rung of the `temperament-level` scale that
    /// the value's distance from the middle has reached.
    pub fn temperament_level(&self,value:Permille)->(TemperamentEnd,u8) {
        let scale=&self.scales[self.runtime.scale(ScaleName::TemperamentLevel).expect("the pack has a temperament-level scale").index()];
        let lean=i32::from(value.get())-500;
        let level=scale.rung(lean.abs()).map_or(0,|rung|u8::try_from(rung+1).expect("a scale has few rungs"));
        (if lean<0 {TemperamentEnd::Low} else {TemperamentEnd::High},level)
    }
}
definition!(#[derive(Default)] RegistryRefs { inputs:Vec<String>, selectors:Vec<String>, conditions:Vec<String>, predicates:Vec<String>, resolvers:Vec<String>, truths:Vec<String> });
/// Legacy packs retain retired table slots; normal compilation leaves this list empty.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum RetiredId {
    Location(LocationId),
    Edge(EdgeId),
    Monster(MonsterId),
    EncounterTable(EncounterTableId),
    Pattern(PatternId),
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
    Condition(ConditionId),
    Habit(HabitId),
    Scale(ScaleId),
    Background(BackgroundId),
    WeaponType(WeaponTypeId),
}
impl From<LocationId> for RetiredId { fn from(id:LocationId)->Self { Self::Location(id) } }
impl From<EdgeId> for RetiredId { fn from(id:EdgeId)->Self { Self::Edge(id) } }
impl From<MonsterId> for RetiredId { fn from(id:MonsterId)->Self { Self::Monster(id) } }
impl From<EncounterTableId> for RetiredId { fn from(id:EncounterTableId)->Self { Self::EncounterTable(id) } }
impl From<PatternId> for RetiredId { fn from(id:PatternId)->Self { Self::Pattern(id) } }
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
impl From<ConditionId> for RetiredId { fn from(id:ConditionId)->Self { Self::Condition(id) } }
impl From<HabitId> for RetiredId { fn from(id:HabitId)->Self { Self::Habit(id) } }
impl From<ScaleId> for RetiredId { fn from(id:ScaleId)->Self { Self::Scale(id) } }
impl From<BackgroundId> for RetiredId { fn from(id:BackgroundId)->Self { Self::Background(id) } }
impl From<WeaponTypeId> for RetiredId { fn from(id:WeaponTypeId)->Self { Self::WeaponType(id) } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scale_reads_each_value_as_the_highest_rung_it_has_reached() {
        let rung=|at:i32,rank:Option<&str>,word:&str|ScaleRung {at,rank:rank.map(str::to_owned),word:word.into()};
        let scale=ScaleDef {id:ScaleId(0),name:"skill-proficiency".into(),quantity:"skill proficiency".into(),describe:String::new(),below:"Untrained".into(),rungs:vec![rung(1,Some("I"),"Novice"),rung(200,Some("II"),"Journeyman"),rung(400,None,"Adept")]};
        for (value,rank,word,bounds) in [(i32::MIN,None,"Untrained",(None,Some(1))),(0,None,"Untrained",(None,Some(1))),(1,Some("I"),"Novice",(Some(1),Some(200))),(199,Some("I"),"Novice",(Some(1),Some(200))),(200,Some("II"),"Journeyman",(Some(200),Some(400))),(399,Some("II"),"Journeyman",(Some(200),Some(400))),(400,None,"Adept",(Some(400),None)),(i32::MAX,None,"Adept",(Some(400),None))] {
            assert_eq!(scale.read(value),(rank,word),"{value}");assert_eq!(scale.bounds(value),bounds,"{value}");
        }
        let bare=ScaleDef {rungs:Vec::new(),..scale};
        assert_eq!(bare.read(5),(None,"Untrained"));assert_eq!(bare.bounds(5),(None,None));
    }

    #[test]
    fn a_level_costs_its_weight_times_the_triangular_numbers_and_a_flaw_gives_back() {
        assert_eq!(LEVEL_COST,[1,3,6,10,15]);
        for (level,cost) in LEVEL_COST.iter().enumerate() {assert_eq!(*cost,i32::try_from((level+1)*(level+2)/2).unwrap());}
        let held=|weight:i8|TraitDef {family:TraitFamily::Gift,weight,..TraitDef::axis(TraitId(0),"held")};
        assert_eq!((0..=5).map(|level|held(1).cost(level)).collect::<Vec<_>>(),[0,1,3,6,10,15]);
        assert_eq!((0..=5).map(|level|held(3).cost(level)).collect::<Vec<_>>(),[0,3,9,18,30,45]);
        assert_eq!((0..=5).map(|level|held(-2).cost(level)).collect::<Vec<_>>(),[0,-2,-6,-12,-20,-30]);
        assert_eq!(held(0).cost(5),0);
        // One more level costs the weight times the level reached.
        for level in 1..=5u8 {assert_eq!(held(2).cost(level)-held(2).cost(level-1),2*i32::from(level));}
    }

    #[test]
    fn a_temperament_value_reads_as_an_end_and_a_level_by_its_distance_from_the_middle() {
        let mut content=crate::Content::empty("levels");
        content.scales.push(ScaleDef {id:ScaleId(0),name:"temperament-level".into(),quantity:"temperament".into(),describe:String::new(),below:String::new(),rungs:[(50,"I"),(150,"II"),(250,"III"),(350,"IV"),(450,"V")].into_iter().map(|(at,word)|ScaleRung {at,rank:None,word:word.into()}).collect()});
        content.resolve_runtime().unwrap();
        let read=|value:i32|content.temperament_level(Permille::new(value));
        for (value,end,level) in [(500,TemperamentEnd::High,0),(549,TemperamentEnd::High,0),(550,TemperamentEnd::High,1),(649,TemperamentEnd::High,1),(650,TemperamentEnd::High,2),(750,TemperamentEnd::High,3),(849,TemperamentEnd::High,3),(850,TemperamentEnd::High,4),(949,TemperamentEnd::High,4),(950,TemperamentEnd::High,5),(1000,TemperamentEnd::High,5),
            (499,TemperamentEnd::Low,0),(451,TemperamentEnd::Low,0),(450,TemperamentEnd::Low,1),(351,TemperamentEnd::Low,1),(350,TemperamentEnd::Low,2),(250,TemperamentEnd::Low,3),(150,TemperamentEnd::Low,4),(51,TemperamentEnd::Low,4),(50,TemperamentEnd::Low,5),(0,TemperamentEnd::Low,5)] {
            assert_eq!(read(value),(end,level),"{value}");
        }
        let axis=TraitDef {low:["Wary","Cautious","Timid","Fearful","Craven"].map(String::from).to_vec(),levels:["Bold","Brave","Daring","Fearless","Audacious"].map(String::from).to_vec(),..TraitDef::axis(TraitId(0),"boldness")};
        let word=|value:i32|{let (end,level)=read(value);axis.word(end,level)};
        assert_eq!((word(500),word(450),word(0),word(550),word(770),word(1000)),(None,Some("Wary"),Some("Craven"),Some("Bold"),Some("Daring"),Some("Audacious")));
        // Anything else is called by its own levels whichever end is asked for, and one name serves every level.
        let gift=TraitDef {family:TraitFamily::Gift,levels:vec!["Hardy".into()],..TraitDef::axis(TraitId(1),"hardy")};
        assert_eq!((gift.word(TemperamentEnd::Low,1),gift.word(TemperamentEnd::High,5),gift.word(TemperamentEnd::High,0)),(Some("Hardy"),Some("Hardy"),None));
        for &family in TraitFamily::ALL {assert_eq!(TraitFamily::parse(family.name()),Some(family));}
        assert_eq!(TraitFamily::parse("virtue"),None);
    }
}
