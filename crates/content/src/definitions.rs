//! Typed, direct-indexed content tables shared by native and WebAssembly runs.

use a2_base::fixed::{mul_div, Curve, Permille};
use a2_base::ids::*;
use serde::{Deserialize, Serialize};
use crate::stats::{ConditionSlot, ModifierDef};
use crate::runtime::ScaleName;
use crate::garden::Season;

macro_rules! definition {
    ($(#[$meta:meta])* $name:ident { $($field:ident : $ty:ty),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
        pub struct $name { $(pub $field: $ty),* }
    };
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum LocationKind { Town, Village, Field, Labyrinth, Boss }
spelled!(
    /// What an item is. A key, an ingredient, a food, a drink, a tool, a book and a
    /// furnishing each have a table of their own, keyed by the item, that says the rest.
    ItemKind { Material => "material", Weapon => "weapon", Armor => "armor", Consumable => "consumable", Page => "page", Guide => "guide", Prosthetic => "prosthetic",
        Key => "key", Ingredient => "ingredient", Food => "food", Drink => "drink", Tool => "tool", Book => "book", Furnishing => "furnishing", Keepsake => "keepsake", Seed => "seed" }
);
spelled!(ItemRarity { Poor => "poor", Common => "common", Uncommon => "uncommon", Rare => "rare", Epic => "epic", Legendary => "legendary" });
impl ItemRarity {
    /// Whether things and counts of a kind this rare have their provenance followed: who made,
    /// carried, handed on and used them. A plainer kind is only counted, however much happened
    /// to its pieces, because following them costs more than anyone reads.
    pub fn is_followed(self)->bool {self>=Self::Rare}
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum VerbKind { Action, Act }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum FactType { Location, Item, Boss, Player, Skill, Quest, Phase, Aspect, Bool, Minutes, Level, Yield, Col, Pattern, Time, Occupation, Opinion, Power, Proficiency, Monster, Water, Stock, Chest, Dwelling, Trap, Room, Deed, Moment, Group }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum OfferKind { InviteParty, ShareFacts, SellFact, SellMaterials, AskMaterials, Meet, AskEscort, Commission, RaidSignup, Friend, AnnounceRaid,
    /// Telling a friend the incidents behind an impression the person holds of someone else.
    WarnFriend }

// Zero tuning denotes a kernel-only pack. Playable packs must populate every field.
// `fled_xp_share` is what someone who left a fight their party went on to win has of
// the experience their part in it earned, permille.
definition!(#[derive(Default)] TuningDef {
    hp_base: u16, hp_per_level: u16,
    xp_first_level: u16, xp_growth: u16, encounter_xp: u16, discovery_xp: u16,
    xp_danger: Vec<(i16, u16)>, party_xp: Vec<u16>, fled_xp_share: u16,

    hunt_fatigue: u16, explore_fatigue: u16, travel_fatigue: u16,
    fatigue_penalty_at: u16,
    rest_fatigue_per_hour: u16, rest_full_hp_minutes: u16,
    explore_minutes: u16, dungeon_explore_minutes: u16, repair_minutes: u16,
    write_guide_minutes: u16, copy_guide_minutes: u16, max_episode_minutes: u16,
    npc_success_multiplier: u16, npc_upgrade_fee: u16, npc_repair_fee: u16, prosthetic_fee: u16,
    player_repair_fee: u16, combat_skill_gain: u16, searching_skill_gain: u16,
    smithing_skill_gain: u16, boss_reset_minutes: u16,
    career_margin: u16, method_margin: u16,
    trait_drift_limit: u16, confidence_tell: u16, belief_limit: u16, relationship_limit: u16,
    gossip_facts: u16, default_retreat_below: u16, default_potion_below: u16,
    // A run ends as stalled when the first floor has stood uncleared this many days, or a
    // later one this many since the way up to it opened. Zero never ends a run.
    stall_days_first: u16, stall_days: u16,
    // One lets the fall of the highest floor's boss end the run; zero keeps the world going to
    // its day cap, to observe a settled economy.
    final_boss_ends_run: u16,
    // Switches that take one link of the society's causal chain out, so that an experiment can
    // measure what the link carries. Each is zero as shipped, and zero leaves the link in place;
    // a kernel pack therefore keeps every link. One withholds the boss patterns a raid's members
    // tell one another at muster and the plan it freezes from them; the guild's combat orders and
    // standards from fights; deed terms or reliability from the score of a proposal's answer; the
    // facts people pass on when they talk in a tavern. Gossip has a switch of its own because
    // `gossip-facts` is a calibrated number, which calibration sets after any overlay.
    withhold_muster_briefing: u16, withhold_combat_support: u16, withhold_reply_deeds: u16, withhold_reply_reliability: u16, withhold_gossip: u16, withhold_roster: u16,
    // How many incidents a person keeps. Zero keeps none for anyone, which is how the whole of it
    // is switched off; a kernel pack therefore has none. It is a bound and not a calibrated
    // number, so that an overlay can set it.
    incident_limit: u16,
    // How many incidents one person passes to another in a tavern conversation, each way. Zero keeps
    // incidents out of tavern talk and is that capability's switch; like the bound above it is not
    // calibrated, so that an overlay can set it.
    gossip_incidents: u16,
    // How many impressions (readings of a person from the holder's own incidents) a person holds.
    // Zero holds none for anyone: nothing weighs on a reply or an approach and no offer asks for
    // one, which is how impressions are switched off. A bound, not calibrated, as the two above.
    impression_limit: u16,
    // How many things a person presumes one other to know, per relationship. Zero presumes
    // nothing of anyone. A bound, not calibrated, as the three above: memory is its constraint.
    presumed_limit: u16,
    // What a person expects of how another will answer, from the answers on record in one class of
    // proposal: the weight, in answers, of an even chance (500 per mille) laid beside them. Not
    // calibrated, so that an overlay can set it.
    answer_prior: u16,
    // The expected answer, per mille, under which a person does not put a proposal to another.
    // Zero is the minimum and never refuses, with `expect_weight` zero the expected answer is off.
    approach_floor: u16,
    // How many per mille of its distance from an even chance the expected answer adds to the key
    // that ranks the people a person might turn to. Zero adds nothing.
    expect_weight: u16,
    // Zero, as shipped: a raid's leader tells those present what they hold of the boss's patterns, an
    // ordinary telling, and each fighter goes in knowing only what they themselves hold. One restores
    // the earlier muster: every raider's pattern beliefs are told to all of them when the raid forms,
    // and every fighter of a raid or a party goes in with the surest belief any of them holds. Not
    // calibrated, so that an overlay can set it.
    pooled_muster_briefing: u16,
    settle_full_every: u16,
    // The col each traveler pays for instant travel between unlocked floor hubs.
    // Zero is a kernel pack without gates.
    gate_fee: u16,
    career_reviews:u8, assumption_confidence:u16, emergency_hp:u16, emergency_fatigue:u16,
    offer_threshold:u16, proposal_threshold:u16, obligation_base:u16, obligation_loyalty_weight:u16,
    obligation_relationship_weight:u16, offer_trait_threshold:u16, raid_grace_minutes:u16, raid_notice_minutes:u16, hop_decay:u16, relationship_familiarity_decay:u16, relationship_trust_decay:u16, relationship_affinity_decay:u16, last_attack_envy_divisor:u16,
    significance_rarity_bonus:u16, significance_participant_weight:u16, significance_reversal_bonus:u16,
    narrow_survival_hp_threshold:u16, wealth_loss_threshold:u16, trait_drift_significance:u16, knowledge_sales_week_target:u16,
    player_upgrade_success_base:u16, player_upgrade_skill_divisor:u16, smithing_success_gain_multiplier:u16, conflicting_evidence_divisor:u16, misinformation_trust_divisor:u16, encounter_group_danger_after:u16, encounter_group_danger_cap:u16,
    belief_capacity_step:u16, haggle_step:u16, persuasion_weight:u16,
    // How much more attack, permille, a weapon of another type must have before a person takes it over one of their own.
    weapon_type_margin:u16,
    // Minutes of rest in which a body makes all its blood again. Zero is a kernel pack where what is bled stays lost.
    rest_full_blood_minutes:u16,
    // Of each companion's searching, the permille that adds to what everyone they explore with can find: more eyes, and somebody to compare notes with.
    searching_company_share:u16,
    // How many permille of chance an hour's search has at a way asking for skill, for each point the searcher stands over what it asks.
    searching_certainty:u16,
    // How many more levels of danger a labyrinth holds, entered alone, to somebody who knows a person that has died.
    lone_caution_after_loss:u16
});
impl TuningDef {
    /// Labyrinth exploration has its own pace. Other places retain the general
    /// estimate because planners can time an action before checking its availability;
    /// the resolver alone restricts exploration to fields and labyrinths.
    pub fn exploration_minutes(&self,kind:LocationKind)->u16 {
        if kind==LocationKind::Labyrinth {self.dungeon_explore_minutes}else{self.explore_minutes}
    }

    /// HP is the authored base plus one increment for every attained level.
    pub fn hp_at_level(&self,level:u8)->u32 {
        assert!(level>=1,"player level must be positive");
        u32::from(self.hp_base).checked_add(u32::from(self.hp_per_level).checked_mul(u32::from(level)).expect("level HP exceeds u32")).expect("level HP exceeds u32")
    }

    /// The cost to advance from this level. Every growth step floors independently,
    /// so the same integer recurrence applies when granting XP and reconstructing totals.
    /// Kernel packs have no progression curve and cannot calculate a playable cost.
    pub fn xp_to_next(&self,level:u8)->u32 {
        assert!(level>=1,"player level must be positive");
        assert!(self.xp_first_level>0 && self.xp_growth>1000,"playable XP curve is required");
        let mut cost=u32::from(self.xp_first_level);
        for _ in 1..level {cost=self.grow_xp_cost(cost);}
        cost
    }

    /// Lifetime XP includes every completed level's cost and the current remainder.
    /// A wider total preserves progression order once completed costs exceed stored XP.
    pub fn total_xp(&self,level:u8,remainder:u32)->u64 {
        assert!(level>=1,"player level must be positive");
        assert!(self.xp_first_level>0 && self.xp_growth>1000,"playable XP curve is required");
        let mut total=u64::from(remainder);
        let mut cost=u32::from(self.xp_first_level);
        for completed in 1..level {
            total=total.checked_add(u64::from(cost)).expect("total XP exceeds u64");
            if completed<level-1 {cost=self.grow_xp_cost(cost);}
        }
        total
    }

    fn grow_xp_cost(&self,cost:u32)->u32 {
        let next=u32::try_from(mul_div(i64::from(cost),i64::from(self.xp_growth),1000)).expect("level XP cost exceeds u32");
        assert!(next>cost,"level XP cost must grow each level");
        next
    }
}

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
    /// is what anyone else arrives with, and `kit` what everyone arrives carrying beside it,
    /// each thing and how many. `cast` puts the authored
    /// people among the population, and `cast_extended_from` is the population from which
    /// the extended ones are among them too.
    PopulationDef { gender_weights:Vec<(a2_base::Gender,u16)>, count:u16, start:LocationId, start_minute:u32,
    wallet:u32, weapon:ItemKindId, kit:Vec<(ItemKindId,u16)>, combat_skill:SkillId,
    friend_count:u16, friend_min:u16, friend_max:u16, trait_ranges:Vec<(TraitId,u16,u16,u16)>,
    sheet_budget:u8, refund_cap:u16, flaw_chance:u16, flaw_level_two:u16,
    backgrounds:Vec<(BackgroundId,u16)>, weapon_types:Vec<(WeaponTypeId,u16)>, starting_weapons:Vec<(WeaponTypeId,ItemKindId)>, buys:Vec<(Purchase,u16)>,
    cast:bool, cast_extended_from:u16 });
impl Default for PopulationDef {
    fn default() -> Self { Self { gender_weights:Vec::new(),count:0,start:LocationId(0),start_minute:0,wallet:0,
        weapon:ItemKindId(0),kit:Vec::new(),combat_skill:SkillId(0),friend_count:0,
        friend_min:0,friend_max:0,trait_ranges:Vec::new(),sheet_budget:0,refund_cap:0,flaw_chance:0,flaw_level_two:0,
        backgrounds:Vec::new(),weapon_types:Vec::new(),starting_weapons:Vec::new(),buys:Vec::new(),cast:false,cast_extended_from:0 } }
}
definition!(LocationDef { id:LocationId, name:String, kind:LocationKind, safe:bool,
    level_min:u16, level_max:u16, hidden:bool, difficulty:u16, inn_price:u32,
    encounter_table:Option<EncounterTableId>, encounters_per_hour:u16, spawn_pool:u16, respawn_per_hour:u16,
    tavern_sessions:Vec<(u16,u16)>, monument:bool });
/// When a route can first be walked: from the start, once a boss has fallen, or once
/// anyone has stood on a floor. Instant hub gates additionally require both floors
/// to be globally unlocked, independently of first arrival.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Opens { #[default] Always, Fallen(BossId), Reached(u8) }
definition!(
    /// `difficulty` is how hard a hidden route is to find, against the finder's Searching.
    EdgeDef { id:EdgeId, from:LocationId, to:LocationId, minutes:u16, hidden:bool, encounter_rate:u16, difficulty:u16, opens:Opens });
definition!(DropDef { item:ItemKindId, chance:Permille, quantity:u16 });
definition!(MonsterDef { id:MonsterId, name:String, level:u16, col_min:u32, col_max:u32, drops:Vec<DropDef> });
definition!(EncounterGroupDef { monster:MonsterId, count:u16, weight:u16 });
definition!(EncounterTableDef { id:EncounterTableId, name:String, groups:Vec<EncounterGroupDef> });
definition!(PatternDef { id:PatternId, name:String });
definition!(BossPhaseDef { below_hp:Permille, pattern:PatternId, hp:u32 });
definition!(
    /// `xp` is the experience its fall is worth to each who saw the fight through, and
    /// `col` what it leaves, shared among them. A `field` boss stands in the way to
    /// somewhere and its fall completes no floor. `raid_min_level` and `raid_min_size`
    /// are what it asks of a raid: the least level worth bringing and the fewest who go in.
    BossDef { id:BossId, name:String, location:LocationId, phases:Vec<BossPhaseDef>, sentinel:MonsterId, reward:ItemKindId, recommended_power:u32, xp:u32, col:u32, field:bool, raid_min_level:u16, raid_min_size:u16 });
definition!(
    /// One built floor and what was written under it, each list in source order. What is
    /// written outside every floor (a rule, a weapon type, a person) is in no floor's lists.
    /// `boss` is the one whose fall completes the floor.
    FloorDef { number:u8, locations:Vec<LocationId>, monsters:Vec<MonsterId>, boss:Option<BossId>, items:Vec<ItemKindId>, vendors:Vec<VendorId>, quests:Vec<QuestId> });
definition!(
    /// `weapon_type` belongs only to weapons; `armor_slot` belongs to every armor item.
    ItemKindDef { id:ItemKindId, name:String, kind:ItemKind, rarity:ItemRarity, attack:u16, defense:u16, per_plus:u16, max_plus:u16, durability:u16, heal:u16, buy_price:u32, sell_price:u32, weapon_type:Option<WeaponTypeId>, armor_slot:Option<a2_base::ArmorSlot> });
definition!(
    /// A kind of weapon the world knows: what an aptitude is for and what a weapon is one of.
    WeaponTypeDef { id:WeaponTypeId, name:String, title:String });
definition!(VendorStockDef { item:ItemKindId, price:u32 });
definition!(VendorDef { id:VendorId, name:String, location:LocationId, smith:bool, stock:Vec<VendorStockDef> });
definition!(QuestFactDef { kind:FactKindId, a:u32, b:u32 });
definition!(
    /// Truthful geography posted at a safe hub, read equally by everybody there.
    PublicBriefingDef { location:LocationId, teaches:Vec<QuestFactDef> });
definition!(QuestDef { id:QuestId, name:String, location:LocationId, needs:ItemKindId, quantity:u16, reward:ItemKindId, teaches:Vec<QuestFactDef> });
definition!(SkillDef { id:SkillId, name:String });
definition!(FactKindDef { id:FactKindId, name:String, args:Vec<FactType>, value:FactType,
    secrecy:Permille, news:Permille, decay_per_day:u16, price:u16, lie_allowed:bool,
    truth:Option<String>, track:bool, floor:u16, cap:u16 });
spelled!(
    /// What kind of thing a trait is. A temperament axis is a permille value every person
    /// has; an innate nature is present or absent, and other traits have levels 1 to 5.
    TraitFamily { Temperament => "temperament", Gift => "gift", Flaw => "flaw", Fear => "fear", Aptitude => "aptitude", Knack => "knack", Appetite => "appetite", Keeping => "keeping", Lifestyle => "lifestyle", Innate => "innate" }
);
definition!(
    /// What a fear is of: `what` says it in words, and the rest is what in a world sets it
    /// off. `creatures` are tags a kind of creature carries in a fight; `places` are kinds
    /// of place and `ground` what the ground of a place may be. A fear with none of the
    /// three is of something no world holds yet.
    FearedDef { what:String, creatures:Vec<String>, places:Vec<LocationKind>, ground:Vec<crate::Ground> });
/// What a trait is a trait about, where it is about one thing. A knack names the build
/// node of the battle pack its holder fights with, at the level the knack is held.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum TraitAbout { Nothing, Weapon(WeaponTypeId), Skill(SkillId), Knack(String), Feared(FearedDef) }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum TemperamentEnd { Low, High }
/// What the levels of a trait cost in all, one to five, for each point of its weight.
pub const LEVEL_COST:[i32;5]=[1,3,6,10,15];
definition!(
    /// `levels` names the levels one to five, or is one name used at every level; `low`
    /// names the other end of a temperament axis and is empty on everything else. `weight`
    /// is the points a level costs for each unit of [`LEVEL_COST`], negative for what
    /// gives points back.
    /// `earned_by` says what a person must have done to come by a lifestyle trait.
    TraitDef { id:TraitId, name:String, title:String, family:TraitFamily, low:Vec<String>, levels:Vec<String>, weight:i8, describe:String, modifiers:Vec<ModifierDef>, opposite:Option<TraitId>, about:TraitAbout, earned_by:Option<String> });
impl TraitDef {
    /// A temperament axis known by its name alone, as decision code knows it.
    pub fn axis(id:TraitId,name:&str)->Self { Self {id,name:name.into(),title:name.into(),family:TraitFamily::Temperament,low:Vec::new(),levels:Vec::new(),weight:0,describe:String::new(),modifiers:Vec::new(),opposite:None,about:TraitAbout::Nothing,earned_by:None} }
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
    /// Affinities seed ordinary directed ties; the positive combat multiplier scales
    /// maximum HP and the five battle attributes as the person grows.
    CastDef { id:CastId, gender:a2_base::Gender, name:String, handle:NameId, real_name:String, tier:CastTier, sheet:crate::sheet::Sheet, temperament:Vec<(TraitId,Permille)>, weapon_type:WeaponTypeId, friends:Vec<CastId>, combat_multiplier:core::num::NonZeroU16, affinities:Vec<(CastId,a2_base::Signed)>, starts:String, starts_with:Vec<ConditionId> });
/// One thing a fighting style asks of a person before it is theirs.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum StyleNeed {
    /// Leans toward `end` of a temperament axis by `level` or more.
    Temperament { axis:TraitId, end:TemperamentEnd, level:u8 },
    /// Holds any one of these traits at `level` or above.
    Holds { any:Vec<TraitId>, level:u8 },
    /// Knows the kind of weapon in hand this well or better, permille.
    Proficiency(u16),
    /// Has this skill in one of their slots.
    Slotted(SkillId),
}
definition!(
    /// A way of fighting and who fights that way. `fights_as` names a doctrine of the
    /// battle pack; a person fights by the first style, in the pack's order, whose every
    /// need they meet. `carries` is what someone who fights this way hangs on their belt,
    /// in the order they reach for it.
    StyleDef { name:String, fights_as:String, needs:Vec<StyleNeed>, carries:Vec<crate::RemedyKind> });
definition!(
    /// What meeting a fear does. `afraid` is the condition someone takes on, at the
    /// fear's level, when a fight begins with what they fear; `feared_danger_per_level`
    /// is how many levels more dangerous than it is believed to be a place of a feared
    /// kind seems to them, for each level of the fear.
    #[derive(Default)] FightingDef { afraid:Option<ConditionId>, feared_danger_per_level:u16 });
definition!(DriftRuleDef { id:DriftRuleId, name:String, changes:Vec<(TraitId,i16)> });
definition!(CurveDef { id:CurveId, name:String, curve:Curve });
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ConsiderationArgument { Trait(TraitId), Skill(SkillId), Location(LocationId), Career(CareerId) }
definition!(
    /// `says` is the consideration as a reader meets it: a noun phrase that can end "what
    /// decided it most was" and begin "weighed for it". Nothing in the simulation reads it.
    ConsiderationDef { id:ConsiderationId, name:String, says:String, input:String, argument:Option<ConsiderationArgument>, curve:CurveId, weight:u16 });
definition!(WeightedConsideration { consideration:ConsiderationId, gate:bool });
definition!(CareerDef { id:CareerId, name:String, slot:Option<SkillId>, goals:Vec<(GoalKindId,u16)>, considerations:Vec<WeightedConsideration>, settled:Option<SettledDay> });
definition!(SettledDay { xp:u16, col:u16, skill:u16, at_the_front:bool });
definition!(GoalAbandonDef { condition:String, days:u16 });
definition!(GoalDef { id:GoalKindId, name:String, complete:String, abandon_after_failures:u16, abandon_if:Vec<GoalAbandonDef>, methods:Vec<MethodId> });
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum StepOperator { Verb(VerbId), Subgoal(GoalKindId), Attend }
definition!(StepDef { operator:StepOperator, selector:Option<String>, argument:Option<String>, until:Option<String> });
definition!(
    /// `says` is the method as a reader meets it: what someone "chose to" do, as the words
    /// that follow "to". Nothing in the simulation reads it.
    MethodDef { id:MethodId, name:String, says:String, goal:GoalKindId, min_minutes:u16, considerations:Vec<WeightedConsideration>, steps:Vec<StepDef> });
definition!(VerbDef { id:VerbId, name:String, kind:VerbKind, resolver:String, describe:String,
    min_minutes:u16, max_minutes:u16, fatigue_per_hour:u16, learns:Vec<FactKindId>, chronicles:Vec<ChronicleKindId> });
definition!(RelRuleDef { id:RelRuleId, name:String, trust:i16, affinity:i16, respect:i16, familiarity:i16, memory:bool });
definition!(MemoryKindDef { id:MemoryKindId, name:String });
definition!(CommitmentKindDef { name:String, grace_minutes:u16 });
/// What an id carried by a chronicle event names. This one list serves the schema
/// compiler, the recorder's range check, the words a reader gives an id, and the value
/// domains of the story pack, whose domain ids are positions in `ALL`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum ChronicleDomain {
    Location, Person, Item, ItemKind, Commitment, Fact, Monster, Boss, Combatant, DeathCause, Career, Goal, Condition, Pastime, Trait,
    Role, Quest, Skill, Water, Chest, Dwelling, Trap, HiddenRoom, Pattern, Method, Recipe, Habit, Feast, Expedition, Storylet, StressCause, NerveEntry, Deed, Fortune, Moment, Group, Marriage,
    // What kind of particular act a person holds of another.
    Incident,
}
impl ChronicleDomain {
    pub const ALL: &'static [(Self, &'static str)] = &[
        (Self::Location, "location"), (Self::Person, "person"), (Self::Item, "item"), (Self::ItemKind, "item-kind"), (Self::Commitment, "commitment"), (Self::Fact, "fact"),
        (Self::Monster, "monster"), (Self::Boss, "boss"), (Self::Combatant, "combatant"), (Self::DeathCause, "death-cause"), (Self::Career, "career"), (Self::Goal, "goal"),
        (Self::Condition, "condition"), (Self::Pastime, "pastime"), (Self::Trait, "trait"), (Self::Role, "role"), (Self::Quest, "quest"), (Self::Skill, "skill"), (Self::Water, "water"),
        (Self::Chest, "chest"), (Self::Dwelling, "dwelling"), (Self::Trap, "trap"), (Self::HiddenRoom, "hidden-room"), (Self::Pattern, "pattern"), (Self::Method, "method"),
        (Self::Recipe, "recipe"), (Self::Habit, "habit"), (Self::Feast, "feast"), (Self::Expedition, "expedition"), (Self::Storylet, "storylet"), (Self::StressCause,"stress-cause"), (Self::NerveEntry,"nerve-entry"), (Self::Deed,"deed"), (Self::Fortune,"fortune"), (Self::Moment, "moment"), (Self::Group, "group"), (Self::Marriage, "marriage"), (Self::Incident, "incident"),
    ];
    pub fn name(self) -> &'static str { Self::ALL[self as usize].1 }
    pub fn parse(name: &str) -> Option<Self> { Self::ALL.iter().find(|(_, known)| *known == name).map(|(domain, _)| *domain) }
}
impl FactType {
    /// What an argument or value of this type names, or nothing where it is a number or a truth.
    pub fn domain(self) -> Option<ChronicleDomain> {
        Some(match self {
            Self::Group=>ChronicleDomain::Group, Self::Deed=>ChronicleDomain::Deed, Self::Location => ChronicleDomain::Location, Self::Item => ChronicleDomain::ItemKind, Self::Boss => ChronicleDomain::Boss, Self::Player => ChronicleDomain::Person,
            Self::Skill => ChronicleDomain::Skill, Self::Quest => ChronicleDomain::Quest, Self::Pattern => ChronicleDomain::Pattern, Self::Monster => ChronicleDomain::Monster,
            Self::Water => ChronicleDomain::Water, Self::Chest => ChronicleDomain::Chest, Self::Dwelling => ChronicleDomain::Dwelling, Self::Trap => ChronicleDomain::Trap,
            Self::Moment => ChronicleDomain::Moment, Self::Room => ChronicleDomain::HiddenRoom, Self::Occupation => ChronicleDomain::Career,
            Self::Phase | Self::Aspect | Self::Bool | Self::Minutes | Self::Level | Self::Yield | Self::Col | Self::Time | Self::Opinion | Self::Power | Self::Proficiency | Self::Stock => return None,
        })
    }
}
/// A group is always of people, and holds at most `max` of them.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ChronicleValueType {
    Number,
    Id(ChronicleDomain),
    Fact,
    Group { max:u16 },
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum ChronicleFieldSlot { Item, ItemKind, Commitment, Fact, Value, Second }
definition!(ChronicleRoleDef { name:String, value_type:ChronicleValueType, optional:bool });
definition!(ChronicleFieldDef { name:String, value_type:ChronicleValueType, optional:bool, slot:ChronicleFieldSlot });
definition!(ChronicleSchemaDef {
    roles:Vec<ChronicleRoleDef>, fields:Vec<ChronicleFieldDef>, caused:bool, decided_by:Option<String>
});
/// Existing promise strain depends on who failed and who actually waited.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum StrainWhen { Always, BrokenWord, Debt, LetDown }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum StrainAmount { Rule, Value }
/// Roles are compiled to their schema indices; no role name is resolved at runtime.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ChronicleConsequence { Luck { role:u8, amount:i16 }, Deed { role:u8, kind:DeedKindId }, Karma { role:u8, amount:i16 }, Ease {role:u8,amount:u16,cause:Option<StressCauseId>}, Strain { role:u8, cause:StressCauseId, amount:StrainAmount, when:StrainWhen },
    /// The act this kind records, as the people who come to know of the event hold it: who did
    /// it and to whom. A group role as the target stands for whichever of its people the holder is,
    /// or the first of them.
    Incident { kind:IncidentKindId, doer:u8, target:Option<u8> } }
definition!(ChronicleKindDef { id:ChronicleKindId, name:String, significance:u16, magnitude_curve:Option<CurveId>, schema:ChronicleSchemaDef, consequences:Vec<ChronicleConsequence> });
definition!(StoryletRoleDef { name:String, selector:String, requires:Vec<String> });
definition!(StoryletDef { id:StoryletId, name:String,
    roles:Vec<StoryletRoleDef>, requires:Vec<String>, considerations:Vec<WeightedConsideration>,
    verb:Option<VerbId>, offer:Option<OfferKind>, window_minutes:u16, quantity:u16, price_multiplier:u16,
    base_price:u16, weight:u16, cooldown_minutes:u16, present:String });
definition!(
    /// `many` is how several of the thing `text` tells are told at once, where they can be.
    TemplateDef { name:String, text:String, many:Option<String> }
);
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
    ///
    /// `better` says which end of it is to a person's good, for a reader's eye only.
    ScaleDef { id:ScaleId, name:String, quantity:String, describe:String, below:String, better:ScaleBetter, rungs:Vec<ScaleRung> });
spelled!(
    /// Which end of a scale is the good one: its higher readings, its lower, or neither.
    ScaleBetter { Higher => "higher", Lower => "lower", Neither => "neither" }
);
impl ScaleDef {
    /// Whether `value` reads in the good third of the scale (`Some(true)`), the bad third
    /// (`Some(false)`) or between them, counting `below` and each rung as one step. A
    /// scale with no better end leans nowhere.
    pub fn leaning(&self, value:i32)->Option<bool> {
        let steps=self.rungs.len()+1;
        let step=self.rung(value).map_or(0,|index|index+1);
        let high=3*(steps-1-step)<steps;let low=3*step<steps;
        match self.better {
            ScaleBetter::Neither=>None,
            ScaleBetter::Higher=>if high {Some(true)} else if low {Some(false)} else {None},
            ScaleBetter::Lower=>if low {Some(true)} else if high {Some(false)} else {None},
        }
    }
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
    /// Authored people occupy their selected spawn slots for the entire run. Filtering
    /// the extended cast must match birth; generated slots have the ordinary baseline.
    pub fn cast_combat_multiplier(&self,player:PlayerId)->core::num::NonZeroU16 {
        if player.index()>=self.cast.len() {return core::num::NonZeroU16::MIN;}
        self.cast_present().nth(player.index()).map_or(core::num::NonZeroU16::MIN,|member|member.combat_multiplier)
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
// ── The life of a floor: what is gathered, made, eaten, drunk and lived in ───
// Every holdable thing here is an ordinary item, and the table for its kind is keyed by
// that item. Nothing reads these tables but the compiler that fills them.

// A person's holdings, the stations of a place and the weather of the day are told to
// controllers, so these are defined where the controller contract can name them.
pub use a2_base::lists::{Lodging, Part, Station, Stock, Weather};
spelled!(FoodGroup { Fish => "fish", RedMeat => "red-meat", Fowl => "fowl", Greens => "greens", Mushroom => "mushroom", Grain => "grain", Dairy => "dairy", Sweet => "sweet", Fruit => "fruit", Spice => "spice", Bait => "bait", Game => "game", Nut => "nut" });
impl FoodGroup {
    /// Whether a dish may take its savour from this group: the six that do something to
    /// whoever eats them.
    pub const fn is_savour(self)->bool { matches!(self,FoodGroup::Fish|FoodGroup::RedMeat|FoodGroup::Greens|FoodGroup::Sweet|FoodGroup::Grain|FoodGroup::Dairy) }
}
spelled!(
    /// What a fight left of a body part, which a harvest asks about.
    HarvestState { Intact => "intact", Broken => "broken", Severed => "severed" }
);
spelled!(DwellingFeature { Bath => "bath", Kitchen => "kitchen", Larder => "larder", Cellar => "cellar", Forge => "forge", Bench => "bench", Loom => "loom", Still => "still", CuringRack => "curing-rack", Garden => "garden", Shopfront => "shopfront", Dock => "dock", View => "view", Stable => "stable" });
spelled!(FurnishingKind { Bed => "bed", Bedding => "bedding", Table => "table", Chairs => "chairs", Lamp => "lamp", Rug => "rug", Shelf => "shelf", Stove => "stove", Tub => "tub", Curtains => "curtains", Chest => "chest", MantelPiece => "mantel-piece" });
spelled!(DwellingRung { LetRoom => "let-room", Lease => "lease", Deed => "deed" });
spelled!(DrinkKind { Soft => "soft", Stimulant => "stimulant", Ale => "ale", Cider => "cider", Wine => "wine", Mead => "mead", Spirit => "spirit", Draught => "draught" });
spelled!(ToolKind { Rod => "rod", Light=>"light", Game => "game" });
spelled!(Company { Alone => "alone", Together => "together", Either => "either" });
spelled!(OriginHow { Drop => "drop", Forage => "forage", Shop => "shop", Fish => "fish", Find => "find", BossPart => "boss-part", Quest => "quest", Chest => "chest", Game => "game", Garden => "garden", BossReward => "boss-reward" });

/// What a pastime cannot be had without: a feature of the home it is had in, or one of
/// four things found outside one.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum PastimeNeed { Feature(DwellingFeature), Water, Tavern, Vista, Partner,
    /// Had only as a tavern's house event, at the session its keeper holds it.
    HouseEvent }
impl PastimeNeed {
    pub const fn name(self)->&'static str { match self {PastimeNeed::Feature(feature)=>feature.name(),PastimeNeed::Water=>"water",PastimeNeed::Tavern=>"tavern",PastimeNeed::Vista=>"vista",PastimeNeed::Partner=>"partner",PastimeNeed::HouseEvent=>"house-event"} }
    pub fn parse(name:&str)->Option<Self> { match name {"water"=>Some(PastimeNeed::Water),"tavern"=>Some(PastimeNeed::Tavern),"vista"=>Some(PastimeNeed::Vista),"partner"=>Some(PastimeNeed::Partner),"house-event"=>Some(PastimeNeed::HouseEvent),feature=>DwellingFeature::parse(feature).map(PastimeNeed::Feature)} }
}
/// What an hour of a pastime leaves behind besides ease: practice at a skill, or a step
/// along a habit.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum PastimeGift { Skill(SkillId), Habit(HabitId) }

/// The one way a thing comes into the world, with what it comes from. Only a shop may
/// name nothing: a staple is on every grocer's shelf.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Origin { Drop(MonsterId), Forage(LocationId), Shop(Option<VendorId>), Fish(WaterId), Find(LocationId), BossPart(BossId), Quest(ErrandId), Chest(ChestId), Game(GameId), Garden, BossReward(BossId) }
impl Origin {
    pub const fn how(&self)->OriginHow { match self {Origin::Drop(_)=>OriginHow::Drop,Origin::Forage(_)=>OriginHow::Forage,Origin::Shop(_)=>OriginHow::Shop,Origin::Fish(_)=>OriginHow::Fish,Origin::Find(_)=>OriginHow::Find,Origin::BossPart(_)=>OriginHow::BossPart,Origin::Quest(_)=>OriginHow::Quest,Origin::Chest(_)=>OriginHow::Chest,Origin::Game(_)=>OriginHow::Game,Origin::Garden=>OriginHow::Garden,Origin::BossReward(_)=>OriginHow::BossReward} }
}
/// What a recipe is for: a thing to hold, a part another recipe asks for, or one more
/// plus on a weapon that is worked on. Tempering is the one work that can fail:
/// `success` is its chance before the worker's own hand is counted, and a failure
/// spends what was put in and leaves the weapon as it was.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Made { Item(ItemKindId), Part(Part), Tempering { plus:u8, success:Permille } }
/// Something a recipe is cooked or mixed from: this thing and no other, or anything of
/// a food group.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum IngredientNeed { Item(ItemKindId), AnyOf(FoodGroup) }

definition!(
    /// A bulk drop: the stock it feeds and how much of it one is worth.
    MaterialDef { item:ItemKindId, stock:Stock, worth:u16 });
definition!(
    /// The body part a key is taken from, named as its creature's body names it, and the
    /// state the fight must have left it in.
    HarvestDef { part:String, state:HarvestState });
definition!(
    /// A thing asked for by name, with no substitute. `chance` is of getting one once its
    /// harvest condition is met.
    KeyDef { item:ItemKindId, from:Origin, harvest:Option<HarvestDef>, chance:Permille });
definition!(
    /// The food group of an edible ingredient; `None` marks a non-food ingredient such as a poisonous look-alike.
    IngredientDef { item:ItemKindId, group:Option<FoodGroup>, from:Origin });
spelled!(
    /// A step that a recipe must perform to take an authored hazard out of food.
    Preparation { Soak => "soak", Boil => "boil", Dress => "dress", CookThrough => "cook-through" });
definition!(
    /// What eating an ingredient or a fish raw may bring on: the `condition`, with the chance
    /// of it for each serving in permille (the pack's shared raw-risk chance where absent).
    /// A thing that is `prepare`d stays dangerous even cooked, unless a recipe performs that
    /// step on it; a thing with no step is made safe by cooking alone.
    HazardDef { item:ItemKindId, condition:ConditionId, chance:Option<u16>, prepare:Option<Preparation> });
definition!(
    /// A recipe performs this step on the ingredients that need it.
    RecipeStepDef { recipe:RecipeId, step:Preparation });
definition!(
    /// A cooked dish that is a comfort for one acute nerve response: eaten at a town's table by
    /// someone holding `mark`, it ends the response and eases stress by `eases`.
    SoothingDef { dish:ItemKindId, mark:TraitId, eases:u16 });
definition!(
    /// A fish is an ingredient of the fish group that comes from the waters whose catch
    /// tables list it. A named one is the single legend of its water.
    FishDef { item:ItemKindId, named:bool, strength:Option<u16>, lore:Option<String> });
definition!(
    /// One line of a water's catch table. `weight` is its share of the table in permille,
    /// `hours` the hours of the day it bites between (the first may be the later, across
    /// midnight), and `bait` an ingredient it will not take a hook without.
    CatchDef { fish:ItemKindId, weight:u16, min_proficiency:u16, hours:Option<(u8,u8)>, weather:Option<Weather>, bait:Option<ItemKindId> });
definition!(WaterDef { id:WaterId, name:String, location:LocationId, hidden:bool, describe:String, stock_per_day:u16, named_fish:Option<ItemKindId>, catches:Vec<CatchDef> });
definition!(
    /// What fishing is, in numbers; all zero in a pack with no waters. Shares and chances
    /// are permille. `skill_gain` is the proficiency an hour with a line gives someone who
    /// knows nothing, counted bout by bout. An hour with a line brings nothing with a chance that falls from
    /// `empty_at_novice` to `empty_at_master` as proficiency rises, and rises as the water's
    /// stock for the day is fished down. `rare_shift` is what full proficiency adds to a
    /// catch line's weight for each step of its fish's rarity above poor. A catch is a grade
    /// better for each `grade_step` of proficiency past the line's least, and with chance
    /// `grade_luck` one better again. A named fish is fought over `contest_rounds` draws,
    /// each held with chance `contest_even` moved by the angler's pull less the fish's
    /// strength and kept within `contest_floor` and `contest_cap`; `rod_pull` is what each
    /// point of a rod's grade shift adds to the pull. `find_base` is the chance that a
    /// search with no skill turns up a hidden water. `worth_by_grade` is what a vendor
    /// pays for a graded thing of each grade against its listed price. A cook values an
    /// ingredient at `cook_premium` of that, as an angler does bait, and an angler asks
    /// `ask_premium` of it. `bait_stock` is how many of a bait an angler keeps by them, and
    /// `creel` how many fish an angler carries before taking them to be sold. A catch
    /// better than skill and rod bring by `grade_luck` is the only way to a trophy.
    #[derive(Default)] AnglingDef { skill_gain:u16, empty_at_novice:u16, empty_at_master:u16, rare_shift:u16, grade_step:u16, grade_luck:u16,
    contest_rounds:u8, contest_even:u16, contest_floor:u16, contest_cap:u16, rod_pull:u16, find_base:u16,
    worth_by_grade:[u16;5], cook_premium:u16, ask_premium:u16, bait_stock:u16, creel:u16 });
definition!(
    /// Wild animals of a field, taken by stalking and not fought: what the place holds at
    /// most (`stock`) and how many come back a day (`regrow`), how hard one is to come on
    /// and take (`wariness`, read against the stalker's reach and notice as a fish's
    /// strength is), and the hide and bone a dressed kill gives, as units of those stocks.
    /// `hours` are the hours of the day it is about (the first may be the later, across
    /// midnight); `weather` the one sky it is out under; `seasons` the seasons it is in the
    /// place at all, every season where none is written. `meat` is the ingredient a dressed
    /// kill gives: several game may give the same meat, as every deer gives venison.
    GameDef { id:GameId, name:String, location:LocationId, meat:ItemKindId, stock:u16, regrow:u16, wariness:u16, hide:u16, bone:u16,
    hours:Option<(u8,u8)>, weather:Option<Weather>, seasons:Vec<Season> });
definition!(
    /// What stalking is, in numbers; all zero in a pack with no game. Shares and chances are
    /// permille. An hour of stalking comes on game with a chance that rises from
    /// `find_at_novice` to `find_at_master` as stalking reach does, by `notice_step` for each
    /// point of the stalker's notice, and falls as the place is hunted down (the head left
    /// against its stock). A kill's grade is the bout's; under `spoiled_below` the meat is
    /// spoiled and only the hide and bone are kept. The bout is read at the stalker's reach,
    /// `tool_pull` for each point of their best tool's grade shift and `notice_pull` for each
    /// point of notice, against the game's wariness, from `contest_even`. `skill_gain` is
    /// what an hour teaches someone who knows nothing; `encounters` the share of the place's
    /// creatures a stalker meets, against a hunter. A game counts a day hunted out when the
    /// day turns with less than `hunted_out` of its stock left. `bag` is how many kills'
    /// meat a stalker carries before taking it to be sold.
    #[derive(Default)] StalkingDef { find_at_novice:u16, find_at_master:u16, notice_step:u16, spoiled_below:u8, tool_pull:u16, notice_pull:u16,
    contest_even:u16, skill_gain:u16, encounters:u16, hunted_out:u16, bag:u16 });
definition!(
    /// The one way anything is made: gear, a part, a furnishing, a tool, a dish, a drink.
    /// `tier` is the rarity of what it makes. `servings` is what a dish feeds, absent on
    /// what is not served out; `batch_days` is how long a drink or cured thing stands
    /// before it is ready, 0 for what is made at once; `ages` says it gains by being left.
    RecipeDef { id:RecipeId, name:String, craft:SkillId, station:Station, tier:ItemRarity, makes:Made, quantity:u16, difficulty:u16, minutes:u16,
    fuel:Vec<(Stock,u16)>, parts:Vec<(Part,u16)>, keys:Vec<(ItemKindId,u16)>, ingredients:Vec<(IngredientNeed,u16)>, servings:Option<u8>, batch_days:u8, ages:bool, needs_cask:bool });
impl RecipeDef {
    /// Whether whoever follows the recipe has to bring a cask of their own. What is laid
    /// down to stand can stand in a cellar's cask where its station is (a brewhouse lets
    /// one, a cellar of one's own has one), so only what asks for a cask and is made at
    /// once asks the maker for one.
    pub fn brings_cask(&self)->bool {self.needs_cask&&self.batch_days==0}
}
definition!(
    /// `price` is what a tavern that serves it charges; `home_food` the dish of home it is
    /// an attempt at, or, where `genuine`, the dish of home itself: whoever it is the favourite
    /// of gets far more from it than from an attempt. The recipe whose `makes` is this item is
    /// how it is cooked; a genuine dish has none, and is only ever found. A dish that
    /// `keeps` is cured, dried, smoked or baked hard: it travels, and feeds for less than a
    /// meal cooked to be eaten at once.
    DishDef { item:ItemKindId, savour:FoodGroup, price:Option<u32>, home_food:Option<ComfortFoodId>, genuine:bool, keeps:bool });
definition!(DrinkDef { item:ItemKindId, kind:DrinkKind, strength:u16, heals:Option<u16> });
definition!(
    /// `opens` are the fish nothing weaker than this can hold, or for a tool of game, the
    /// game nothing less than it takes.
    ToolDef { item:ItemKindId, fuel:Option<ItemKindId>, burn_minutes:u16, kind:ToolKind, grade_shift:u8, opens:Vec<ItemKindId> });
definition!(FurnishingDef { item:ItemKindId, kind:FurnishingKind, comfort:u8 });
definition!(
    /// The only record of which recipes a book teaches: a recipe does not say its book.
    /// `craft` is absent on a book of facts, `copies` on one of which any number exist.
    BookDef { item:ItemKindId, craft:Option<SkillId>, teaches:Vec<RecipeId>, facts:Vec<String>, min_proficiency:u16, from:Origin, copies:Option<u8>, price:Option<u32> });
definition!(ChestItem { item:ItemKindId, quantity:u16 });
definition!(ChestDef { id:ChestId, name:String, location:LocationId, describe:String, searching_min:u16, book:Option<ItemKindId>, key:Option<ItemKindId>, gear:Option<ItemKindId>, items:Vec<ChestItem>, col:u32 });
definition!(DwellingDef { id:DwellingId, name:String, location:LocationId, rung:DwellingRung, rent_weekly:Option<u32>, price:Option<u32>, beds:u8, comfort:u8, features:Vec<DwellingFeature>, furnish_slots:u8, describe:String, drawback:String });
impl DwellingDef {
    /// Every occupied bed must fit the native receipt's joining tenant and housemates.
    /// Derive the limit from its roles so authoring and recording share one capacity.
    pub fn validate_beds(&self)->Result<(),String> {
        let capacity=crate::runtime::ChronicleName::HouseholdFormed.native_schema().roles.iter().map(|role|match role.value_type {
            ChronicleValueType::Id(ChronicleDomain::Person)=>1,
            ChronicleValueType::Group {max}=>u16::from(max),
            _=>0,
        }).sum::<u16>();
        if u16::from(self.beds)>capacity {return Err(format!("dwelling {} has {} beds; household-formed supports at most {capacity}",self.name,self.beds));}
        Ok(())
    }
}
definition!(VistaDef { id:VistaId, name:String, location:LocationId, describe:String, best_at:String });
definition!(
    /// What a town or village has for those who live in it. `market_day` is a day of the
    /// week, 0..=6; `grocer_lacks` are the staples its grocer never has. `rooms` are the
    /// beds its tavern lets by the night: a tavern with rooms is the town's inn, and whoever
    /// keeps it takes what its beds are paid.
    TownDef { location:LocationId, tavern:String, describe:String, house_dish:ItemKindId, house_drink:ItemKindId, bathhouse_fee:Option<u32>, brewhouse:bool, kitchen_fee:u16, market_day:Option<u8>, grocer_lacks:Vec<ItemKindId>, rooms:u8 });
definition!(
    /// What brewing asks and gives beyond what one recipe says. A drink that stands in a
    /// cask is drawn off by the cup: `cask_cups` of it for each the recipe makes. A
    /// brewhouse lets a cask to whoever has none of their own for `cask_hire` col a day of
    /// standing. When a batch is opened it may have gone wrong, each way with its own
    /// chance in permille for someone whose craft reaches nowhere, less as far as it
    /// reaches and never for a master: `bad_cask` (the cask tainted it and is lost with
    /// it), `spoil` (it turned sour and nothing of it is fit) and `stuck` (the ferment
    /// stuck: it comes out at the lowest grade and half the cups). A drink that does not
    /// age keeps `keeps_days` once ready and then loses a grade every `age-days` it is
    /// left, down to the lowest.
    #[derive(Default)] BrewingDef { cask_cups:u8, cask_hire:u16, bad_cask:u16, spoil:u16, stuck:u16, keeps_days:u8 });
definition!(
    /// What a town's water, grain and fruit do to a drink of one kind laid down in its
    /// cellars: `grade` more or less than the brewer's hand alone would make it, and
    /// `says` how it is told.
    CellarDef { town:LocationId, favours:DrinkKind, grade:i8, says:String });
definition!(
    /// A floor's climate and what it is short of. `weather` shares a day's draw in
    /// permille; `tempering_keys` are the keys tempering may ask for there.
    FloorLifeDef { floor:u8, weather:Vec<(Weather,u16)>, weather_note:String, scarce:Option<Stock>, tempering_keys:Vec<ItemKindId> });
definition!(
    /// `served` is the dish or drink every tavern has that day. `cook_off`, where there is one, is
    /// the minute of the day each town's cook-off is judged and its feast shared. `hunt`, where there
    /// is one, opens that day and closes by itself.
    FeastDayDef { id:FeastDayId, name:String, title:String, day_of_year:u16, describe:String, served:ItemKindId, cook_off:Option<u16>, hunt:Option<FeastHuntDef> });
definition!(
    /// A hunt the world holds for `days` days from a feast on: open country fills at `spawns` permille of
    /// its usual rate, to `spawns` permille of what it usually holds, and a creature beaten there is worth
    /// `experience` permille of its usual experience. On any other day nothing of it is left.
    FeastHuntDef { days:u8, spawns:u16, experience:u16 });
definition!(ErrandDef { id:ErrandId, name:String, title:String, giver:LocationId, summary:String, needs:Vec<(ItemKindId,u16)>, reward_book:Option<ItemKindId>, reward_ingredient:Option<ItemKindId>, reward_key:Option<ItemKindId>, reward_col:u32 });
definition!(
    /// A way to spend an hour that eases stress. `liked_by` is how much more, in permille
    /// for each level, whoever holds the trait enjoys it.
    PastimeDef { id:PastimeId, name:String, title:String, describe:String, needs:Option<PastimeNeed>, fee:u16, eases_per_hour:u16, leaves:Option<ConditionId>, company:Company, liked_by:Vec<(TraitId,u16)>, also_gives:Option<PastimeGift> });
spelled!(
    /// How the people of a place answer for its rent: each for a bed of their own, all of
    /// them for the one rent between them, or nobody once the place is bought.
    Dues { Each => "each", Shared => "shared", Once => "once" }
);
spelled!(
    /// Who may take a free bed of a place someone already lives in: anyone, or only
    /// someone a person living there has asked.
    Entry { Open => "open", Invited => "invited" }
);
definition!(
    /// A bed for someone away from a home of their own. `price` is permille of the place's
    /// inn price for a stay, `rest` permille of what sleep restores in it, and `leaves`
    /// the condition a night in it leaves whatever the sleeper needs.
    BedDef { bed:Lodging, comfort:u8, price:u16, rest:u16, leaves:Option<ConditionId> });
definition!(
    /// The terms a dwelling of a rung is held on, the most comfort it can be brought to,
    /// and the places its store has before anything is stood in it to keep more.
    TenureDef { rung:DwellingRung, comfort_cap:u8, dues:Dues, entry:Entry, places:u16 });
definition!(
    /// How much room things take where they are kept, in places. One of a kind is one
    /// place. A stack of one kind and grade is a place for each `stack` of it or part of
    /// that; bulk a place for each `stock` units; made parts a place for each `parts`. A
    /// remedy or a field tool is a place for each `remedy` of one kind and grade; with
    /// none written it stacks as anything else does.
    #[derive(Default)] PlacesDef { stack:u16, stock:u16, parts:u8, remedy:u8 });
impl PlacesDef {
    /// The places `many` things take that go `per` to a place; none where no rule is written.
    const fn at(many:u32,per:u32)->u32 { if per==0 {0} else {many.div_ceil(per)} }
    pub const fn stacked(&self,qty:u16)->u32 { Self::at(qty as u32,self.stack as u32) }
    pub const fn bulk(&self,amount:u16)->u32 { Self::at(amount as u32,self.stock as u32) }
    pub const fn made(&self,qty:u8)->u32 { Self::at(qty as u32,self.parts as u32) }
}
definition!(
    /// A kind of furnishing that keeps things: the places one adds to a store, and how many
    /// more for each grade it has above the first.
    StoringDef { kind:FurnishingKind, places:u16, per_grade:u16 });
definition!(
    /// A feature of a dwelling that keeps one sort of thing and nothing else: a larder
    /// food, a cellar drink and casks. `places` of that sort take none of the store's own.
    KeepsDef { feature:DwellingFeature, places:u16 });
/// Something about a person that wears on whoever they live with, or that is worn on. A
/// habit bears at or above the level given.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Bearing { Anyone, Trait(TraitId), Habit(HabitId,u16), NoHabit(HabitId) }
definition!(
    /// Each week under one roof, whoever is `by` grates on whoever is `on`: the second
    /// thinks of the first as the relationship rule says.
    GrateDef { rule:RelRuleId, by:Bearing, on:Bearing });
definition!(
    /// The rules of lodging and of keeping house together.
    ///
    /// `comfort_need` is what an ordinary person needs of a bed to sleep well in it, and a
    /// bed `badly_short` of a person's need gives them a bad night; a rest shorter than
    /// `night_minutes` is not a night. A tenant `evict_after` weeks behind is put out.
    /// What a cleared home held is sold at `estate_markdown` permille of its price for
    /// `estate_days`. A station of one's home shifts what is made there by `station_shift`.
    /// `warm` is what a week under one roof does between two housemates. `census_day` is
    /// the day on which who lives where is counted, 0 for never. `places` measures what
    /// is kept in a store, `storing` are the furnishings that add to one, and `keeps` the
    /// features that take one sort of thing off its hands.
    ///
    /// The rest is how people choose: they take a place once their purse covers
    /// `reserve_weeks` of it and an inn room once it covers `room_nights`; they go to bed
    /// at home at `bedtime_fatigue`; they give up a home they have slept away from for
    /// `leave_after_nights` in a row, 0 for never; and they name as heir a friend they like
    /// at least `heir_affinity`.
    #[derive(Default)] HouseholdDef { beds:Vec<BedDef>, tenures:Vec<TenureDef>, comfort_need:u8, badly_short:u8, night_minutes:u16, slept_well:Option<ConditionId>, slept_badly:Option<ConditionId>,
    evict_after:u8, estate_markdown:u16, estate_days:u8, station_shift:i8, warm:Option<RelRuleId>, grates:Vec<GrateDef>, census_day:u16,
    places:PlacesDef, storing:Vec<StoringDef>, keeps:Vec<KeepsDef>,
    reserve_weeks:u8, room_nights:u16, bedtime_fatigue:u16, leave_after_nights:u8, heir_affinity:i16 });
impl HouseholdDef {
    pub fn bed(&self,bed:Lodging)->Option<&BedDef> { self.beds.iter().find(|def|def.bed==bed) }
    pub fn tenure(&self,rung:DwellingRung)->Option<&TenureDef> { self.tenures.iter().find(|def|def.rung==rung) }
}
impl DwellingFeature {
    /// The station a dwelling with this feature gives those who live in it.
    pub const fn station(self)->Option<Station> { match self {DwellingFeature::Kitchen=>Some(Station::Kitchen),DwellingFeature::Cellar=>Some(Station::Cellar),DwellingFeature::Forge=>Some(Station::Forge),DwellingFeature::Bench=>Some(Station::Bench),DwellingFeature::Loom=>Some(Station::Loom),DwellingFeature::Still=>Some(Station::Still),DwellingFeature::CuringRack=>Some(Station::CuringRack),_=>None} }
}
spelled!(
    /// Where a cooked meal may be eaten, which is not the same as where it may be cooked: at
    /// the long table by a town's public kitchen and the tavern's tables, at a table in
    /// a home, or at the fire it was cooked on wherever there is no town.
    SeatPlace { Town => "town", Home => "home", Wild => "wild" }
);
spelled!(
    /// Where a station stands for anyone to use: in every town, in a town that has a
    /// brewhouse, or wherever there is no town.
    StationPlace { Town => "town", Brewhouse => "brewhouse", Wild => "wild" }
);
definition!(
    /// A station that is nobody's own. `fee` is what an hour at it costs; a town's
    /// kitchen has none here because each town says its own.
    StationRule { station:Station, place:StationPlace, fee:Option<u16> });
definition!(
    /// What making asks and gives that no one recipe says.
    ///
    /// `grade_step` is the proficiency over a recipe's difficulty that is worth one more
    /// grade, and `input_bonus` how many grades a made thing may stand above its main
    /// ingredient. `quality_per_grade` is the permille of fighting quality one grade above
    /// or below plain is worth. `practice_gain` is what an hour's making teaches.
    /// A batch that ages gains a grade for each `age_days` it is left once ready, up to
    /// `age_cap`. Someone `work_out_margin` above a recipe's difficulty may make it
    /// unknown, taking `work_out_minutes` permille of its time. Taking a made thing apart
    /// teaches its recipe with a chance of `take_apart_base` permille, more or less by the
    /// proficiency over the difficulty, never under `take_apart_floor`.
    /// The system smith works only below `npc_tier`. `maker_discount` is the permille of a
    /// shop's price a maker asks for their own work, and `stock_pieces` how many made
    /// things a maker keeps to sell before making no more. `collect_urgency` and
    /// `cook_urgency` are how much it matters to someone, among the small things of a
    /// day, to take a ready batch where they stand and to cook when they have nothing cooked.
    /// A kitchen caps the grade of the meal it turns out, however good the cook: the open
    /// fire at `campfire_cap`, a town's public kitchen at `public_kitchen_cap` and a
    /// kitchen of a home or a guild hall at `home_kitchen_cap`.
    #[derive(Default)] CraftingDef { grade_step:u16, input_bonus:u8, quality_per_grade:u16, practice_gain:u16, age_days:u8, age_cap:u8,
    work_out_margin:u16, work_out_minutes:u16, take_apart_base:u16, take_apart_floor:u16, npc_tier:Option<ItemRarity>,
    maker_discount:u16, stock_pieces:u8, collect_urgency:u16, cook_urgency:u16, campfire_cap:u8, public_kitchen_cap:u8, home_kitchen_cap:u8, stations:Vec<StationRule> });
definition!(
    /// What counters run on: a restaurant, a street stall and a bar. One keeper serves
    /// `diners_per_hour` diners for each hour they keep the counter, from a menu of at most
    /// `menu_lines` lines. A stall serves cooked dishes no better than `stall_grade` and
    /// asks no more than `stall_price` for one, and pitching it costs `stall_fee` col for
    /// each day it stands. A restaurant's kitchen turns out meals up to
    /// `restaurant_kitchen_cap`. A keeper prices a serving at what its makings and its
    /// hours at the kitchen cost, and `markup` permille more for the work. All zero, a pack
    /// has no counters.
    /// A serving of at least `signature_grade` that a cook serves another and that does them
    /// no harm is praise of that dish; the dish praised `signature_praise` times, and more
    /// than any other of theirs, is called by the cook's name. A diner served at one keeper's
    /// counter `regular_visits` times is that house's regular.
    #[derive(Default)] CounterDef { diners_per_hour:u16, menu_lines:u8, stall_grade:u8, stall_price:u16, stall_fee:u16, restaurant_kitchen_cap:u8, markup:u16,
    signature_grade:u8, signature_praise:u16, regular_visits:u16 });
definition!(
    /// What a bar runs on beyond what every counter does. It posts at most `rumour_lines`
    /// rumours for sale, and its keeper weighs a piece of news they lack at `rumour_resale`
    /// permille of its worth to themself, since it sells again over the counter. A town's
    /// tavern sings at most `songs_per_town` songs, each of a deed weighing at least
    /// `song_weight`, which everyone at a session hears at `song_confidence`; nobody makes a
    /// second song within `song_days` of their last. A drinker whose familiarity with the
    /// bartender is at least `regular_familiarity` is a regular, who lets a secret slip to them
    /// with `confide_drunk` permille a drink when drunk and `confide_sober` otherwise; and the
    /// bartender passes `bar_talk` of what they hold to each drinker they serve. All zero, a
    /// pack's bars deal in no rumours, its taverns sing nothing and its bartenders hear nothing.
    #[derive(Default)] BarDef { rumour_lines:u8, rumour_resale:u16, songs_per_town:u8, song_weight:u16, song_confidence:u16, song_days:u16,
    regular_familiarity:u16, confide_drunk:u16, confide_sober:u16, bar_talk:u8 });
// ── Nerve and leisure: what stress costs, what eases it, and what a person comes to be known for ──
spelled!(
    /// Something a pastime cannot be had without that is not a thing found at a place:
    /// being at one's own address, in a field one has outgrown, by day, on a market day
    /// where one is held, or with a book to hand.
    PastimeWant { Home => "home", Field => "field", Daylight => "daylight", MarketDay => "market-day", Book => "book" }
);
spelled!(
    /// What an earning rule counts of what it watches: the hours spent at it, the times
    /// it was done or happened, or the days it was done on.
    LifestyleUnit { Hours => "hours", Times => "times", Days => "days" }
);
definition!(
    /// What a pastime is to a person beyond its card. `temperament` is how much more, in
    /// permille for each level, someone leaning to an end of an axis enjoys it (`true` is
    /// the high end). `wants` is what it needs besides its place. `outdoors` is had under
    /// the sky, `rests` gives back fatigue as resting does, and `feast` is worth more on a
    /// feast day. Nobody younger than `min_age` has it. A tavern whose keeper sits in on
    /// its evening session holds the pastime as its house event on `house_night` (a day of
    /// the week, 0..=6), and on every feast day the one marked `gathering`.
    PastimeTasteDef { pastime:PastimeId, temperament:Vec<(TraitId,bool,u16)>, wants:Vec<PastimeWant>, outdoors:bool, rests:bool, feast:bool, min_age:u8, house_night:Option<u8>, gathering:bool });
/// What a lifestyle trait is recognised from: time at a pastime, or a kind of thing the
/// chronicle says happened to the person.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum LifestyleSource { Pastime(PastimeId), Event(ChronicleKindId) }
definition!(
    /// How a lifestyle trait is earned: `first` of the unit brings its first level and
    /// every `each` more the next. One that `fades` loses a level when the person has
    /// left it alone too long; `lost_by` is a kind of chronicle event that undoes it.
    LifestyleDef { earns:TraitId, source:LifestyleSource, unit:LifestyleUnit, first:u16, each:u16, fades:bool, lost_by:Option<ChronicleKindId> });
definition!(
    /// Mourning: the condition a friend's death leaves, the warmth from which a tie is
    /// mourned, the days stress does not fade for, and the stress of losing the warmest tie
    /// there can be (the cause's own amount is for a tie only just warm enough).
    GriefDef { condition:ConditionId, from:i16, days:u8, warmest:u16 });
definition!(
    /// Homesickness: its condition, the day of the world it first comes on, how many days
    /// pass between its returns, and the longing from which a person feels it.
    HomesickDef { condition:ConditionId, first_day:u16, every_days:u16, from:u16 });
definition!(
    /// A mood stress brings on: its condition and the stress it comes at. In good spirits
    /// comes below its level and the others at or above theirs; `days` is how long a
    /// broken nerve keeps a person in town.
    NerveStateDef { condition:ConditionId, at:u16, days:u8 });
definition!(
    /// The shape of a day and of a purse, for someone deciding what to do with the hour
    /// they are in. The working day ends at the rules' `evening_from` and the night runs
    /// from `night_from` to `wake`, minutes of the day; each level a person leans toward
    /// the driven end of ambition moves their evening and their bedtime `late_per_level`
    /// minutes later, and each toward the easygoing end as much earlier. A night's sleep
    /// matters `night_urge` on the scale plans are weighed on, and more by how tired the
    /// person is; earning their keep matters `work_urge` to someone whose plan earns
    /// nothing and whose purse is short. A purse is short when it does not cover
    /// `keep_days` of bed and `meals_a_day` plain meals; only what is beyond that is
    /// spent on comfort. A pack with no night has no day shape.
    #[derive(Default)]
    DayDef { wake:u16, night_from:u16, late_per_level:u16, night_urge:u16, work_urge:u16, keep_days:u8, meals_a_day:u8 });
definition!(
    /// The rules of nerve and leisure. All of it is zero and empty in a kernel pack, which
    /// then has no stress but a fight's and no pastimes.
    ///
    /// Stress in: `strain` is what each cause puts on someone; `daily` are the conditions
    /// that put their cause on whoever holds them as a day begins. Stress out: the three
    /// moods and what counts against being fed and rested.
    ///
    /// An hour of a pastime: `stale_per_repeat` comes off its freshness for each time it
    /// was done in the last `fresh_days`, down to `stale_floor`; `company_bonus` is added
    /// when someone at least `company_from` warm is at the same thing; each point of a
    /// place's comfort adds `comfort_step`, and a town's own places have `town_comfort`;
    /// `feast_bonus` is added on a feast day to what is kept with one; `practice_per_hour`
    /// is the practice an hour gives of the skill a pastime teaches.
    ///
    /// The day: `daylight` is the minutes of the day it lasts between; `clear_eases` is the
    /// stress a clear day takes off whoever is outdoors as it begins; rain adds
    /// `rain_indoors` to what a pastime under a roof is worth to someone choosing and takes
    /// as much off one under the sky; fog adds `fog_danger` thousandths of a level to how
    /// dangerous a field looks to someone judging it. A lifestyle trait left alone for
    /// `lifestyle_fade_days` loses a level.
    ///
    /// Choosing: leisure is sought from `relax_from` stress, mattering `urge_per_stress`
    /// for each point of it, or with `evening_urge` once the day's work is done (from
    /// `evening_from`, a minute of the day), `session_hours` at a time and no more than
    /// `daily_minutes` a day unless nerve is shaken; from `travel_from` stress a person
    /// will walk to a town for it, and anyone will walk `walk_minutes` to a view they know
    /// of when it would be worth more than what is to hand. An outing is proposed to begin `outing_notice_minutes`
    /// on and waits `outing_window_minutes`; a spar is proposed below `spar_below` stress.
    ///
    /// Telling: a pastime had on `returns_days` days or more is one the person returns to.
    #[derive(Default)]
    LeisureDef { strain:Vec<(StressCauseId,u16)>, daily:Vec<(ConditionId,StressCauseId)>, grief:Option<GriefDef>, homesick:Option<HomesickDef>,
    good_spirits:Option<NerveStateDef>, worn_down:Option<NerveStateDef>, broken:Option<NerveStateDef>, unfed:Vec<ConditionId>, unrested:Vec<ConditionId>,
    stale_per_repeat:u16, fresh_days:u8, stale_floor:u16, company_from:i16, company_bonus:u16, comfort_step:u16, town_comfort:u8, feast_bonus:u16, practice_per_hour:u16,
    daylight:(u16,u16), clear_eases:u16, rain_indoors:u16, fog_danger:u16, lifestyle_fade_days:u16,
    relax_from:u16, urge_per_stress:u16, evening_from:u16, evening_urge:u16, session_hours:u8, daily_minutes:u16, travel_from:u16, walk_minutes:u16,
    outing_notice_minutes:u16, outing_window_minutes:u16, spar_below:u16, returns_days:u8, day:DayDef });
impl LeisureDef {
    /// What `cause` puts on someone before their own stats scale it; nothing for a cause the pack does not weigh.
    pub fn strain_of(&self,cause:StressCauseId)->u16 { self.strain.iter().find(|(known,_)|*known==cause).map_or(0,|(_,amount)|*amount) }
}
impl crate::Content {
    /// What a pastime is to a person beyond its card, where the pack says.
    pub fn taste(&self,pastime:PastimeId)->Option<&PastimeTasteDef> { self.pastime_tastes.binary_search_by_key(&pastime,|taste|taste.pastime).ok().map(|at|&self.pastime_tastes[at]) }
    /// The feast day kept on a day of the world, which is a day of the year counted from the day the world began.
    pub fn feast_on(&self,day:u32)->Option<&FeastDayDef> { let of_year=day%DAYS_PER_YEAR; self.feast_days.iter().find(|feast|u32::from(feast.day_of_year)==of_year) }
    /// The hunt open on a day of the world, with the feast it began on: the latest begun, where two run at once.
    pub fn hunt_on(&self,day:u32)->Option<(&FeastDayDef,&FeastHuntDef)> {
        self.feast_days.iter().filter_map(|feast|{
            let since=(day%DAYS_PER_YEAR+DAYS_PER_YEAR-u32::from(feast.day_of_year))%DAYS_PER_YEAR;
            // A year that has not come round yet has had no feast to begin one.
            feast.hunt.as_ref().filter(|hunt|since<u32::from(hunt.days)&&since<=day).map(|hunt|(since,feast,hunt))
        }).min_by_key(|(since,feast,_)|(*since,feast.id)).map(|(_,feast,hunt)|(feast,hunt))
    }
    /// The town or village a place is, where the pack says what it has.
    pub fn town(&self,location:LocationId)->Option<&TownDef> { self.towns.iter().find(|town|town.location==location) }
    /// What a bunk at a place costs a stay not yet paid for.
    pub fn bunk_price(&self,location:LocationId)->u32 {
        let price=u32::from(self.locations[location.index()].inn_price);
        self.household.bed(a2_base::Lodging::Bunk).map_or(price,|bed|u32::try_from(mul_div(i64::from(price),i64::from(bed.price),1000)).expect("a bed's price fits"))
    }
    /// The grades a town's cellars add to or take from a drink a recipe makes when it is
    /// laid down there: the sum of what the town's cellars say of that kind of drink, and
    /// nothing for anything that is not a drink.
    pub fn cellar_character(&self,location:LocationId,recipe:&RecipeDef)->i8 {
        let Made::Item(kind)=recipe.makes else {return 0;};
        let Some(drink)=self.drinks.iter().find(|drink|drink.item==kind) else {return 0;};
        self.cellars.iter().filter(|cellar|cellar.town==location&&cellar.favours==drink.kind).map(|cellar|cellar.grade).fold(0i8,|sum,grade|sum.saturating_add(grade))
    }
}
/// The days of a year. The calendar is the real one, so this is a fact about it.
pub const DAYS_PER_YEAR:u32=365;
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
    fn nut_is_a_food_group() {
        assert_eq!(FoodGroup::parse("nut"), Some(FoodGroup::Nut));
        assert_eq!(FoodGroup::Nut.name(), "nut");
        assert!(!FoodGroup::Nut.is_savour());
        assert_eq!(postcard::to_allocvec(&FoodGroup::Game).unwrap(), [11]);
        assert_eq!(postcard::to_allocvec(&FoodGroup::Nut).unwrap(), [12]);
    }

    fn progression_tuning()->TuningDef {
        TuningDef {xp_first_level:1000,xp_growth:1150,encounter_xp:200,..TuningDef::default()}
    }

    #[test]
    fn progression_hp_uses_every_attained_level() {
        let tuning=TuningDef {hp_base:160,hp_per_level:320,..TuningDef::default()};
        assert_eq!((tuning.hp_at_level(1),tuning.hp_at_level(100)),(480,32160));
    }

    #[test]
    #[should_panic(expected="level XP cost must grow each level")]
    fn progression_rejects_growth_lost_to_rounding() {
        TuningDef {xp_first_level:1,xp_growth:1001,..TuningDef::default()}.xp_to_next(2);
    }

    #[test]
    fn progression_costs_floor_each_exponential_step() {
        let tuning=progression_tuning();
        assert_eq!((1..=5).map(|level|tuning.xp_to_next(level)).collect::<Vec<_>>(),vec![1000,1150,1322,1520,1748]);
        assert_eq!(tuning.total_xp(1,999),999);
        assert_eq!(tuning.total_xp(2,0),1000);
        assert_eq!(tuning.total_xp(3,0),2150);
        assert_eq!(tuning.total_xp(4,17),3489);
    }

    #[test]
    fn progression_total_is_monotonic_through_level_one_hundred() {
        let tuning=progression_tuning();
        for level in 1..100 {
            let cost=tuning.xp_to_next(level);
            assert!(cost<tuning.xp_to_next(level+1));
            assert_eq!(tuning.total_xp(level,cost-1)+1,tuning.total_xp(level+1,0));
        }
        assert_eq!(tuning.xp_to_next(100),1_018_737_347);
        assert!(tuning.total_xp(100,0)>u64::from(u32::MAX));
    }

    #[test]
    #[should_panic(expected="playable XP curve is required")]
    fn progression_kernel_has_no_implicit_cost() { TuningDef::default().xp_to_next(1); }

    #[test]
    #[should_panic(expected="playable XP curve is required")]
    fn progression_kernel_cannot_reconstruct_total() { TuningDef::default().total_xp(1,7); }

    #[test]
    #[should_panic(expected="player level must be positive")]
    fn progression_rejects_level_zero() { progression_tuning().xp_to_next(0); }

    #[test]
    #[should_panic(expected="level XP cost exceeds u32")]
    fn progression_rejects_an_unrepresentable_level_cost() { progression_tuning().xp_to_next(120); }

    #[test]
    fn a_scale_reads_each_value_as_the_highest_rung_it_has_reached() {
        let rung=|at:i32,rank:Option<&str>,word:&str|ScaleRung {at,rank:rank.map(str::to_owned),word:word.into()};
        let scale=ScaleDef {better: crate::ScaleBetter::Neither, id:ScaleId(0),name:"skill-proficiency".into(),quantity:"skill proficiency".into(),describe:String::new(),below:"Untrained".into(),rungs:vec![rung(1,Some("I"),"Novice"),rung(200,Some("II"),"Journeyman"),rung(400,None,"Adept")]};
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
        content.scales.push(ScaleDef {better: crate::ScaleBetter::Neither, id:ScaleId(0),name:"temperament-level".into(),quantity:"temperament".into(),describe:String::new(),below:String::new(),rungs:[(50,"I"),(150,"II"),(250,"III"),(350,"IV"),(450,"V")].into_iter().map(|(at,word)|ScaleRung {at,rank:None,word:word.into()}).collect()});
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

definition!(
    /// A witnessed act: loudness and moral regard are independent.
    DeedDef { id:DeedKindId, name:String, describe:String, witness:DeedWitness, unit:DeedUnit, every:u16, weight:u16, regard:i16, news:Permille, decay_per_day:u16 });
// One kind of particular act a person can hold against or for another. `deed` is the name it
// would add to where there is one; `weight` is how much one of them counts when the store must
// drop something, in permille; `cap` bounds how many of this kind one person keeps. `lie_allowed`
// lets a teller name someone else as its doer, which is how one person is smeared with another's act.
definition!(IncidentDef { id:IncidentKindId, name:String, deed:Option<DeedKindId>, weight:u16, cap:Option<u16>, lie_allowed:bool });
spelled!(
    /// Whom an impression is of: the one an incident says did the act, or the one it was done to.
    ImpressionAbout { Doer => "doer", Target => "target" }
);
spelled!(
    /// Whom a counted incident must have been done to: the holder, a friend of the holder, or anyone.
    ImpressionTarget { Any => "any", Holder => "self", Friend => "friend" }
);
spelled!(
    /// Where an impression weighs: on the answer to a proposal from its subject, or on the holder's
    /// willingness to depend on its subject.
    ImpressionHook { Reply => "reply", Approach => "approach" }
);
/// How an incident reached its holder, as a clause names it, nearest the act first. A clause keeps
/// the ones it admits as bits at these places.
pub const IMPRESSION_SOURCES: [&str; 5] = ["took-part", "saw", "told", "read", "board"];
// One count over the holder's incidents of one person. `sources` has a bit for each way of coming
// by an incident that is admitted. `within_days` is how old the act may be; `min_confidence` how
// sure the holder must be of it, in permille; `roots` how many different people the counted
// incidents must go back to, which is how hearsay is asked for independent sources.
definition!(ImpressionCount { kinds:Vec<IncidentKindId>, target:ImpressionTarget, sources:u8, at_least:u16, within_days:u16, min_confidence:u16, roots:u8 });
impl ImpressionCount {
    pub fn admits_source(&self,distance:u8)->bool {self.sources&(1<<distance)!=0}
}
// A reading of one person from the holder's own incidents of them. `count` must be met; `then` is
// a second count over incidents the holder came by after the earliest the first counted; `requires`
// is another impression the holder must hold of the same person; `unless` is a count that stops it
// when met, over incidents come by after the latest the first counted when `unless_after` is set.
// `weighs` are the terms it adds where it is read.
definition!(ImpressionDef { id:ImpressionId, name:String, says:String, about:ImpressionAbout, count:ImpressionCount, then:Option<ImpressionCount>, requires:Option<ImpressionId>, unless:Option<ImpressionCount>, unless_after:bool, weighs:Vec<(ImpressionHook,i16)> });
impl ImpressionDef {
    /// What the impression adds at a hook, for or against.
    pub fn weight(&self,hook:ImpressionHook)->i32 {self.weighs.iter().filter(|(at,_)|*at==hook).map(|(_,weight)|i32::from(*weight)).sum()}
    /// Its counting clauses in the order they are read.
    pub fn clauses(&self)->impl Iterator<Item=&ImpressionCount> {std::iter::once(&self.count).chain(&self.then).chain(&self.unless)}
}
definition!(#[derive(Default)] RenownDef { karma_limit:i16, karma_settle:u16, board_days:u16, board_size:u16, board_confidence:u16, brag_confidence:u16, proposal_weight:u16, cost_threshold:u32, envy:u16, failure_strain:u16, refusal_deed:Option<DeedKindId>, fortune_odds:u16 });

definition!(FortuneDef { id:FortuneKindId, name:String, describe:String, good:bool, weight:u16, col:u16, strain:i16, luck:i16 });

#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub enum DeedWitness {AllPresent,Actors,LocalAudience}

#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub enum DeedUnit {Event,Value}

// These authored tables govern harm and its social consequences independently of controllers.
definition!(#[derive(Default)] RenownCrimeRules {theft_strain:u16,bribe_strain:u16,lie_strain:u16,stolen_sale_share:u16,accusation_deeds:Vec<DeedKindId>,theft_col:u16,lift_notice:u16, take_notice:u16, accusation_threshold:u16, accusation_base:u16, accusation_name_weight:u16, penance_days:u16, bribe_break_odds:u16, bribe_price:u16, robbery_fear:u16, restitution:u32,evil_chance:u16,selfless_chance:u16,vain_chance:u16,light_fingered_chance:u16,theft_weight_resentment:u16,theft_weight_purse:u16,theft_weight_unnoticed:u16,theft_weight_alone:u16,theft_purse_per_level:u16,theft_purse_kit_share:u16,theft_purse_scale:u16,theft_level_edge:u16,theft_take_share:u16,theft_need_share:u16,theft_need_col:u16,theft_take_cap:u16});
definition!(#[derive(Default)] ViolenceRules {passing_strain:u16,harm_strain:u16,kill_strain:u16,duel_kill_strain:u16,righteous_kill_strain:u16,evil_kill_ease:u16,kill_ceiling:i16,unseen_kill_karma:i16,righteousness_karma:i16,vengeance_days:u16,equal_strength:u16,callous_strain:u16,duel_kill_karma:i16,duel_fame_divisor:u16});
