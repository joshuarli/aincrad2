import Aincrad.Content.Decode
import Aincrad.Content.Pack

/-!
An independent reader for the frozen WorldPack85 postcard value. The schema below is
written in Lean and projects every decoded constructor into a typed value; it does not
call the Rust decoder or consult the generated layout table.
-/

namespace Aincrad.Content.WorldPackReader

open Aincrad.Content

mutual
  private inductive Shape where
    | unsigned (bits : Nat)
    | signed (bits : Nat)
    | boundedUnsigned (bits maximum : Nat)
    | boundedSigned (bits : Nat) (minimum maximum : Int)
    | nonzeroUnsigned (bits : Nat)
    | curve
    | boolean
    | text
    | array (length : Nat) (element : Shape)
    | option (element : Shape)
    | vector (element : Shape)
    | tuple (elements : List Shape)
    | record (name : String) (fields : List (String × Shape))
    | enumeration (name : String) (variants : List Variant)
    | newtype (name : String) (inner : Shape)
    | ref (name : String)

  private inductive Variant where
    | mk (name : String) (payload : Payload)

  private inductive Payload where
    | unit
    | newtype (value : Shape)
    | tuple (values : List Shape)
    | record (values : List (String × Shape))
end

inductive Value where
  | unsigned (bits : Nat) (value : Nat)
  | signed (bits : Nat) (value : Int)
  | boolean (value : Bool)
  | text (value : String)
  | array (values : List Value)
  | option (value : Option Value)
  | vector (values : List Value)
  | tuple (values : List Value)
  | record (name : String) (fields : List (String × Value))
  | enumeration (name : String) (tag : Nat) (variant : String) (payload : Value)
  | newtype (name : String) (value : Value)
  deriving Repr, Nonempty, BEq

structure View where
  content : Value
  budget : Decode.St

inductive ReadError where
  | notAPack
  | unsupportedFormat (found : Nat)
  | decode
  | trailing (remaining : Nat)
  | embeddedFormat (found : Nat)
  | limit (kind : Decode.LimitKind) (maximum : Nat)
  | invalidBudget
  deriving DecidableEq, Repr

private structure Cursor where
  bytes : ByteArray
  position : Nat
  limits : Decode.Limits
  budget : Decode.St

instance : Nonempty Decode.Limits := ⟨Decode.releaseLimits⟩
instance : Nonempty Decode.St := ⟨{}⟩
instance : Nonempty Cursor := ⟨{
  bytes := ByteArray.empty
  position := 0
  limits := Decode.releaseLimits
  budget := {}
}⟩

private abbrev Parser (α : Type) := StateT Cursor (Except ReadError) α

private def u8 : Shape := .unsigned 8
private def u16 : Shape := .unsigned 16
private def u32 : Shape := .unsigned 32
private def i8 : Shape := .signed 8
private def i16 : Shape := .signed 16
private def i32 : Shape := .signed 32
private def bool : Shape := .boolean
private def str : Shape := .text
private def ref (name : String) : Shape := .ref name
private def vec (element : Shape) : Shape := .vector element
private def opt (element : Shape) : Shape := .option element
private def tup (elements : List Shape) : Shape := .tuple elements
private def id16 (_name : String) : Shape := u16
private def rec (name : String) (fields : List (String × Shape)) : Shape := .record name fields

private def contentFields : List (String × Shape) := [
  ("retired", vec (ref "RetiredId")), ("meta", ref "PackMeta"),
  ("tuning", ref "TuningDef"), ("agent_scoring", ref "AgentScoring"),
  ("world_physics", ref "WorldPhysics"), ("encounter_frequency", u32),
  ("remedy_grade_floor", u16), ("population", ref "PopulationDef"),
  ("locations", vec (ref "LocationDef")), ("edges", vec (ref "EdgeDef")),
  ("monsters", vec (ref "MonsterDef")), ("encounter_tables", vec (ref "EncounterTableDef")),
  ("patterns", vec (ref "PatternDef")), ("bosses", vec (ref "BossDef")),
  ("floors", vec (ref "FloorDef")), ("items", vec (ref "ItemKindDef")),
  ("vendors", vec (ref "VendorDef")), ("quests", vec (ref "QuestDef")),
  ("public_briefings", vec (ref "PublicBriefingDef")), ("skills", vec (ref "SkillDef")),
  ("facts", vec (ref "FactKindDef")), ("traits", vec (ref "TraitDef")),
  ("drift", vec (ref "DriftRuleDef")), ("curves", vec (ref "CurveDef")),
  ("considerations", vec (ref "ConsiderationDef")), ("careers", vec (ref "CareerDef")),
  ("goals", vec (ref "GoalDef")), ("methods", vec (ref "MethodDef")),
  ("verbs", vec (ref "VerbDef")), ("rel_rules", vec (ref "RelRuleDef")),
  ("memory_kinds", vec (ref "MemoryKindDef")), ("commitment_kinds", vec (ref "CommitmentKindDef")),
  ("chronicle_kinds", vec (ref "ChronicleKindDef")), ("chance_rules", vec (ref "ChanceRuleDef")),
  ("deeds", vec (ref "DeedDef")), ("incidents", vec (ref "IncidentDef")),
  ("impressions", vec (ref "ImpressionDef")), ("fortunes", vec (ref "FortuneDef")),
  ("renown", ref "RenownDef"), ("crime", ref "RenownCrimeRules"),
  ("violence", ref "ViolenceRules"), ("storylets", vec (ref "StoryletDef")),
  ("moments", vec (ref "MomentDef")), ("ways_of_life", vec (ref "WayDef")),
  ("whimsy", ref "WhimsyDef"), ("countryside", ref "CountrysideDef"),
  ("conditions", vec (ref "ConditionDef")), ("habits", vec (ref "HabitDef")),
  ("scales", vec (ref "ScaleDef")), ("weapon_types", vec (ref "WeaponTypeDef")),
  ("backgrounds", vec (ref "BackgroundDef")), ("comfort_foods", vec str),
  ("cast", vec (ref "CastDef")), ("materials", vec (ref "MaterialDef")),
  ("keys", vec (ref "KeyDef")), ("ingredients", vec (ref "IngredientDef")),
  ("hazards", vec (ref "HazardDef")), ("recipe_steps", vec (ref "RecipeStepDef")),
  ("soothing", vec (ref "SoothingDef")), ("fish", vec (ref "FishDef")),
  ("waters", vec (ref "WaterDef")), ("game", vec (ref "GameDef")),
  ("recipes", vec (ref "RecipeDef")), ("dishes", vec (ref "DishDef")),
  ("drinks", vec (ref "DrinkDef")), ("tools", vec (ref "ToolDef")),
  ("furnishings", vec (ref "FurnishingDef")), ("books", vec (ref "BookDef")),
  ("chests", vec (ref "ChestDef")), ("dwellings", vec (ref "DwellingDef")),
  ("vistas", vec (ref "VistaDef")), ("towns", vec (ref "TownDef")),
  ("floor_lives", vec (ref "FloorLifeDef")), ("feast_days", vec (ref "FeastDayDef")),
  ("errands", vec (ref "ErrandDef")), ("pastimes", vec (ref "PastimeDef")),
  ("remedies", vec (ref "RemedyDef")), ("apothecary", ref "ApothecaryDef"),
  ("labyrinths", vec (ref "LabyrinthDef")), ("grounds", vec (ref "GroundDef")),
  ("medicine", ref "MedicineDef"), ("expeditions", ref "ExpeditionRules"),
  ("trap_kinds", vec (ref "TrapKindDef")), ("traps", vec (ref "TrapDef")),
  ("hidden_rooms", vec (ref "HiddenRoomDef")), ("chances", vec (ref "ChanceDef")),
  ("chance_places", vec (ref "ChanceAt")), ("dungeon", ref "DungeonRules"),
  ("fighting", ref "FightingDef"), ("styles", vec (ref "StyleDef")),
  ("angling", ref "AnglingDef"), ("stalking", ref "StalkingDef"),
  ("fare", opt (ref "FareDef")), ("stock_markets", vec (ref "StockMarketDef")),
  ("materials_rules", ref "MaterialsDef"), ("bands", ref "BandRules"),
  ("guilds", ref "GuildRules"), ("household", ref "HouseholdDef"),
  ("crafting", ref "CraftingDef"), ("counters", ref "CounterDef"),
  ("bar", ref "BarDef"), ("brewing", ref "BrewingDef"),
  ("cellars", vec (ref "CellarDef")), ("leisure", ref "LeisureDef"),
  ("stress_causes", vec (ref "StressCauseDef")), ("relationships", ref "RelationshipRules"),
  ("nerve", ref "NerveRules"), ("nerve_entries", vec (ref "NerveEntryDef")),
  ("pastime_tastes", vec (ref "PastimeTasteDef")), ("lifestyles", vec (ref "LifestyleDef")),
  ("names", vec str), ("registry_refs", ref "RegistryRefs"),
  ("garden", ref "GardenDef"), ("patronage", ref "PatronageDef"),
  ("in_season", vec (ref "SeasonalDef"))
]

-- This closed table follows the serialized Content graph, including fields no current pack uses.
private def schemaDefsA : String → Option Shape
  | "LocationKind" => some (Shape.enumeration "LocationKind" [Variant.mk "Town" Payload.unit, Variant.mk "Village" Payload.unit, Variant.mk "Field" Payload.unit, Variant.mk "Labyrinth" Payload.unit, Variant.mk "Boss" Payload.unit])
  | "ItemKind" => some (Shape.enumeration "ItemKind" [Variant.mk "Material" Payload.unit, Variant.mk "Weapon" Payload.unit, Variant.mk "Armor" Payload.unit, Variant.mk "Consumable" Payload.unit, Variant.mk "Page" Payload.unit, Variant.mk "Guide" Payload.unit, Variant.mk "Prosthetic" Payload.unit, Variant.mk "Key" Payload.unit, Variant.mk "Ingredient" Payload.unit, Variant.mk "Food" Payload.unit, Variant.mk "Drink" Payload.unit, Variant.mk "Tool" Payload.unit, Variant.mk "Book" Payload.unit, Variant.mk "Furnishing" Payload.unit, Variant.mk "Keepsake" Payload.unit, Variant.mk "Seed" Payload.unit])
  | "ItemRarity" => some (Shape.enumeration "ItemRarity" [Variant.mk "Poor" Payload.unit, Variant.mk "Common" Payload.unit, Variant.mk "Uncommon" Payload.unit, Variant.mk "Rare" Payload.unit, Variant.mk "Epic" Payload.unit, Variant.mk "Legendary" Payload.unit])
  | "VerbKind" => some (Shape.enumeration "VerbKind" [Variant.mk "Action" Payload.unit, Variant.mk "Act" Payload.unit])
  | "FactType" => some (Shape.enumeration "FactType" [Variant.mk "Location" Payload.unit, Variant.mk "Item" Payload.unit, Variant.mk "Boss" Payload.unit, Variant.mk "Player" Payload.unit, Variant.mk "Skill" Payload.unit, Variant.mk "Quest" Payload.unit, Variant.mk "Phase" Payload.unit, Variant.mk "Aspect" Payload.unit, Variant.mk "Bool" Payload.unit, Variant.mk "Minutes" Payload.unit, Variant.mk "Level" Payload.unit, Variant.mk "Yield" Payload.unit, Variant.mk "Col" Payload.unit, Variant.mk "Pattern" Payload.unit, Variant.mk "Time" Payload.unit, Variant.mk "Occupation" Payload.unit, Variant.mk "Opinion" Payload.unit, Variant.mk "Power" Payload.unit, Variant.mk "Proficiency" Payload.unit, Variant.mk "Monster" Payload.unit, Variant.mk "Water" Payload.unit, Variant.mk "Stock" Payload.unit, Variant.mk "Chest" Payload.unit, Variant.mk "Dwelling" Payload.unit, Variant.mk "Trap" Payload.unit, Variant.mk "Room" Payload.unit, Variant.mk "Deed" Payload.unit, Variant.mk "Moment" Payload.unit, Variant.mk "Group" Payload.unit])
  | "OfferKind" => some (Shape.enumeration "OfferKind" [Variant.mk "InviteParty" Payload.unit, Variant.mk "ShareFacts" Payload.unit, Variant.mk "SellFact" Payload.unit, Variant.mk "SellMaterials" Payload.unit, Variant.mk "AskMaterials" Payload.unit, Variant.mk "Meet" Payload.unit, Variant.mk "AskEscort" Payload.unit, Variant.mk "Commission" Payload.unit, Variant.mk "RaidSignup" Payload.unit, Variant.mk "Friend" Payload.unit, Variant.mk "AnnounceRaid" Payload.unit, Variant.mk "WarnFriend" Payload.unit])
  | "TuningDef" => some (rec "TuningDef" [("hp_base", u16), ("hp_per_level", u16), ("xp_first_level", u16), ("xp_growth", u16), ("encounter_xp", u16), ("discovery_xp", u16), ("xp_danger", vec (tup [i16, u16])), ("party_xp", vec u16), ("fled_xp_share", u16), ("hunt_fatigue", u16), ("explore_fatigue", u16), ("travel_fatigue", u16), ("fatigue_penalty_at", u16), ("rest_fatigue_per_hour", u16), ("rest_full_hp_minutes", u16), ("explore_minutes", u16), ("dungeon_explore_minutes", u16), ("repair_minutes", u16), ("write_guide_minutes", u16), ("copy_guide_minutes", u16), ("max_episode_minutes", u16), ("npc_success_multiplier", u16), ("npc_upgrade_fee", u16), ("npc_repair_fee", u16), ("prosthetic_fee", u16), ("player_repair_fee", u16), ("combat_skill_gain", u16), ("searching_skill_gain", u16), ("smithing_skill_gain", u16), ("boss_reset_minutes", u16), ("career_margin", u16), ("method_margin", u16), ("trait_drift_limit", u16), ("confidence_tell", u16), ("belief_limit", u16), ("relationship_limit", u16), ("gossip_facts", u16), ("default_retreat_below", u16), ("default_potion_below", u16), ("stall_days_first", u16), ("stall_days", u16), ("final_boss_ends_run", u16), ("withhold_muster_briefing", u16), ("withhold_combat_support", u16), ("withhold_reply_deeds", u16), ("withhold_reply_reliability", u16), ("withhold_gossip", u16), ("withhold_roster", u16), ("incident_limit", u16), ("gossip_incidents", u16), ("impression_limit", u16), ("presumed_limit", u16), ("answer_prior", u16), ("approach_floor", u16), ("expect_weight", u16), ("pooled_muster_briefing", u16), ("gate_fee", u16), ("career_reviews", u8), ("assumption_confidence", u16), ("emergency_hp", u16), ("emergency_fatigue", u16), ("offer_threshold", u16), ("proposal_threshold", u16), ("obligation_base", u16), ("obligation_loyalty_weight", u16), ("obligation_relationship_weight", u16), ("offer_trait_threshold", u16), ("raid_grace_minutes", u16), ("raid_notice_minutes", u16), ("hop_decay", u16), ("relationship_familiarity_decay", u16), ("relationship_trust_decay", u16), ("relationship_affinity_decay", u16), ("last_attack_envy_divisor", u16), ("significance_rarity_bonus", u16), ("significance_participant_weight", u16), ("significance_reversal_bonus", u16), ("narrow_survival_hp_threshold", u16), ("wealth_loss_threshold", u16), ("trait_drift_significance", u16), ("knowledge_sales_week_target", u16), ("player_upgrade_success_base", u16), ("player_upgrade_skill_divisor", u16), ("smithing_success_gain_multiplier", u16), ("conflicting_evidence_divisor", u16), ("misinformation_trust_divisor", u16), ("encounter_group_danger_after", u16), ("encounter_group_danger_cap", u16), ("belief_capacity_step", u16), ("haggle_step", u16), ("persuasion_weight", u16), ("weapon_type_margin", u16)])
  | "Purchase" => some (Shape.enumeration "Purchase" [Variant.mk "New" (.newtype (ref "TraitFamily")), Variant.mk "Raise" Payload.unit])
  | "PopulationDef" => some (rec "PopulationDef" [("gender_weights", vec (tup [ref "Gender", u16])), ("count", u16), ("start", id16 "LocationId"), ("start_minute", u32), ("wallet", u32), ("weapon", id16 "ItemKindId"), ("kit", vec (tup [id16 "ItemKindId", u16])), ("combat_skill", id16 "SkillId"), ("friend_count", u16), ("friend_min", u16), ("friend_max", u16), ("trait_ranges", vec (tup [id16 "TraitId", u16, u16, u16])), ("sheet_budget", u8), ("refund_cap", u16), ("flaw_chance", u16), ("flaw_level_two", u16), ("backgrounds", vec (tup [id16 "BackgroundId", u16])), ("weapon_types", vec (tup [id16 "WeaponTypeId", u16])), ("starting_weapons", vec (tup [id16 "WeaponTypeId", id16 "ItemKindId"])), ("buys", vec (tup [ref "Purchase", u16])), ("cast", bool), ("cast_extended_from", u16)])
  | "LocationDef" => some (rec "LocationDef" [("id", id16 "LocationId"), ("name", str), ("kind", ref "LocationKind"), ("safe", bool), ("level_min", u16), ("level_max", u16), ("hidden", bool), ("difficulty", u16), ("inn_price", u16), ("encounter_table", opt (id16 "EncounterTableId")), ("encounters_per_hour", u16), ("spawn_pool", u16), ("respawn_per_hour", u16), ("tavern_sessions", vec (tup [u16, u16])), ("monument", bool)])
  | "Opens" => some (Shape.enumeration "Opens" [Variant.mk "Always" Payload.unit, Variant.mk "Fallen" (.newtype (id16 "BossId")), Variant.mk "Reached" (.newtype u8)])
  | "EdgeDef" => some (rec "EdgeDef" [("id", id16 "EdgeId"), ("from", id16 "LocationId"), ("to", id16 "LocationId"), ("minutes", u16), ("hidden", bool), ("encounter_rate", u16), ("difficulty", u16), ("opens", ref "Opens")])
  | "DropDef" => some (rec "DropDef" [("item", id16 "ItemKindId"), ("chance", ref "Permille"), ("quantity", u16)])
  | "MonsterDef" => some (rec "MonsterDef" [("id", id16 "MonsterId"), ("name", str), ("level", u16), ("col_min", u16), ("col_max", u16), ("drops", vec (ref "DropDef"))])
  | "EncounterGroupDef" => some (rec "EncounterGroupDef" [("monster", id16 "MonsterId"), ("count", u16), ("weight", u16)])
  | "EncounterTableDef" => some (rec "EncounterTableDef" [("id", id16 "EncounterTableId"), ("name", str), ("groups", vec (ref "EncounterGroupDef"))])
  | "PatternDef" => some (rec "PatternDef" [("id", id16 "PatternId"), ("name", str)])
  | "BossPhaseDef" => some (rec "BossPhaseDef" [("below_hp", ref "Permille"), ("pattern", id16 "PatternId"), ("hp", u32)])
  | "BossDef" => some (rec "BossDef" [("id", id16 "BossId"), ("name", str), ("location", id16 "LocationId"), ("phases", vec (ref "BossPhaseDef")), ("sentinel", id16 "MonsterId"), ("reward", id16 "ItemKindId"), ("recommended_power", u32), ("xp", u32), ("col", u32), ("field", bool), ("raid_min_level", u16), ("raid_min_size", u16)])
  | "FloorDef" => some (rec "FloorDef" [("number", u8), ("locations", vec (id16 "LocationId")), ("monsters", vec (id16 "MonsterId")), ("boss", opt (id16 "BossId")), ("items", vec (id16 "ItemKindId")), ("vendors", vec (id16 "VendorId")), ("quests", vec (id16 "QuestId"))])
  | "ItemKindDef" => some (rec "ItemKindDef" [("id", id16 "ItemKindId"), ("name", str), ("kind", ref "ItemKind"), ("rarity", ref "ItemRarity"), ("attack", u16), ("defense", u16), ("per_plus", u16), ("max_plus", u16), ("durability", u16), ("heal", u16), ("buy_price", u16), ("sell_price", u16), ("weapon_type", opt (id16 "WeaponTypeId")), ("armor_slot", opt (ref "ArmorSlot"))])
  | "WeaponTypeDef" => some (rec "WeaponTypeDef" [("id", id16 "WeaponTypeId"), ("name", str), ("title", str)])
  | "VendorStockDef" => some (rec "VendorStockDef" [("item", id16 "ItemKindId"), ("price", u16)])
  | "VendorDef" => some (rec "VendorDef" [("id", id16 "VendorId"), ("name", str), ("location", id16 "LocationId"), ("smith", bool), ("stock", vec (ref "VendorStockDef"))])
  | "QuestFactDef" => some (rec "QuestFactDef" [("kind", id16 "FactKindId"), ("a", u32), ("b", u32)])
  | "PublicBriefingDef" => some (rec "PublicBriefingDef" [("location", id16 "LocationId"), ("teaches", vec (ref "QuestFactDef"))])
  | "QuestDef" => some (rec "QuestDef" [("id", id16 "QuestId"), ("name", str), ("location", id16 "LocationId"), ("needs", id16 "ItemKindId"), ("quantity", u16), ("reward", id16 "ItemKindId"), ("teaches", vec (ref "QuestFactDef"))])
  | "SkillDef" => some (rec "SkillDef" [("id", id16 "SkillId"), ("name", str)])
  | "FactKindDef" => some (rec "FactKindDef" [("id", id16 "FactKindId"), ("name", str), ("args", vec (ref "FactType")), ("value", ref "FactType"), ("secrecy", ref "Permille"), ("news", ref "Permille"), ("decay_per_day", u16), ("price", u16), ("lie_allowed", bool), ("truth", opt str), ("track", bool), ("floor", u16), ("cap", u16)])
  | "TraitFamily" => some (Shape.enumeration "TraitFamily" [Variant.mk "Temperament" Payload.unit, Variant.mk "Gift" Payload.unit, Variant.mk "Flaw" Payload.unit, Variant.mk "Fear" Payload.unit, Variant.mk "Aptitude" Payload.unit, Variant.mk "Knack" Payload.unit, Variant.mk "Appetite" Payload.unit, Variant.mk "Keeping" Payload.unit, Variant.mk "Lifestyle" Payload.unit, Variant.mk "Innate" Payload.unit])
  | "FearedDef" => some (rec "FearedDef" [("what", str), ("creatures", vec str), ("places", vec (ref "LocationKind")), ("ground", vec (ref "Ground"))])
  | "TraitAbout" => some (Shape.enumeration "TraitAbout" [Variant.mk "Nothing" Payload.unit, Variant.mk "Weapon" (.newtype (id16 "WeaponTypeId")), Variant.mk "Skill" (.newtype (id16 "SkillId")), Variant.mk "Knack" (.newtype str), Variant.mk "Feared" (.newtype (ref "FearedDef"))])
  | "TemperamentEnd" => some (Shape.enumeration "TemperamentEnd" [Variant.mk "Low" Payload.unit, Variant.mk "High" Payload.unit])
  | "TraitDef" => some (rec "TraitDef" [("id", id16 "TraitId"), ("name", str), ("title", str), ("family", ref "TraitFamily"), ("low", vec str), ("levels", vec str), ("weight", i8), ("describe", str), ("modifiers", vec (ref "ModifierDef")), ("opposite", opt (id16 "TraitId")), ("about", ref "TraitAbout"), ("earned_by", opt str)])
  | "BackgroundDef" => some (rec "BackgroundDef" [("id", id16 "BackgroundId"), ("name", str), ("title", str), ("age_min", u8), ("age_max", u8), ("cost", u8), ("grants", vec (tup [id16 "TraitId", u8])), ("comfort_foods", vec (id16 "ComfortFoodId")), ("first_line", str)])
  | "CastTier" => some (Shape.enumeration "CastTier" [Variant.mk "Core" Payload.unit, Variant.mk "Tied" Payload.unit, Variant.mk "Extended" Payload.unit])
  | "CastDef" => some (rec "CastDef" [("id", id16 "CastId"), ("gender", ref "Gender"), ("name", str), ("handle", id16 "NameId"), ("real_name", str), ("tier", ref "CastTier"), ("sheet", ref "Sheet"), ("temperament", vec (tup [id16 "TraitId", ref "Permille"])), ("weapon_type", id16 "WeaponTypeId"), ("friends", vec (id16 "CastId")), ("combat_multiplier", ref "NonZeroU16"), ("affinities", vec (tup [id16 "CastId", ref "Signed"])), ("starts", str), ("starts_with", vec (id16 "ConditionId"))])
  | "StyleNeed" => some (Shape.enumeration "StyleNeed" [Variant.mk "Temperament" (.record [("axis", id16 "TraitId"), ("end", ref "TemperamentEnd"), ("level", u8)]), Variant.mk "Holds" (.record [("any", vec (id16 "TraitId")), ("level", u8)]), Variant.mk "Proficiency" (.newtype u16), Variant.mk "Slotted" (.newtype (id16 "SkillId"))])
  | "StyleDef" => some (rec "StyleDef" [("name", str), ("fights_as", str), ("needs", vec (ref "StyleNeed")), ("carries", vec (ref "RemedyKind"))])
  | "FightingDef" => some (rec "FightingDef" [("afraid", opt (id16 "ConditionId")), ("feared_danger_per_level", u16)])
  | "DriftRuleDef" => some (rec "DriftRuleDef" [("id", id16 "DriftRuleId"), ("name", str), ("changes", vec (tup [id16 "TraitId", i16]))])
  | "CurveDef" => some (rec "CurveDef" [("id", id16 "CurveId"), ("name", str), ("curve", ref "Curve")])
  | "ConsiderationArgument" => some (Shape.enumeration "ConsiderationArgument" [Variant.mk "Trait" (.newtype (id16 "TraitId")), Variant.mk "Skill" (.newtype (id16 "SkillId")), Variant.mk "Location" (.newtype (id16 "LocationId")), Variant.mk "Career" (.newtype (id16 "CareerId"))])
  | "ConsiderationDef" => some (rec "ConsiderationDef" [("id", id16 "ConsiderationId"), ("name", str), ("says", str), ("input", str), ("argument", opt (ref "ConsiderationArgument")), ("curve", id16 "CurveId"), ("weight", u16)])
  | "WeightedConsideration" => some (rec "WeightedConsideration" [("consideration", id16 "ConsiderationId"), ("gate", bool)])
  | "CareerDef" => some (rec "CareerDef" [("id", id16 "CareerId"), ("name", str), ("slot", opt (id16 "SkillId")), ("goals", vec (tup [id16 "GoalKindId", u16])), ("considerations", vec (ref "WeightedConsideration"))])
  | "GoalAbandonDef" => some (rec "GoalAbandonDef" [("condition", str), ("days", u16)])
  | "GoalDef" => some (rec "GoalDef" [("id", id16 "GoalKindId"), ("name", str), ("complete", str), ("abandon_after_failures", u16), ("abandon_if", vec (ref "GoalAbandonDef")), ("methods", vec (id16 "MethodId"))])
  | "StepOperator" => some (Shape.enumeration "StepOperator" [Variant.mk "Verb" (.newtype (id16 "VerbId")), Variant.mk "Subgoal" (.newtype (id16 "GoalKindId")), Variant.mk "Attend" Payload.unit])
  | "StepDef" => some (rec "StepDef" [("operator", ref "StepOperator"), ("selector", opt str), ("argument", opt str), ("until", opt str)])
  | "MethodDef" => some (rec "MethodDef" [("id", id16 "MethodId"), ("name", str), ("says", str), ("goal", id16 "GoalKindId"), ("min_minutes", u16), ("considerations", vec (ref "WeightedConsideration")), ("steps", vec (ref "StepDef"))])
  | "VerbDef" => some (rec "VerbDef" [("id", id16 "VerbId"), ("name", str), ("kind", ref "VerbKind"), ("resolver", str), ("describe", str), ("min_minutes", u16), ("max_minutes", u16), ("fatigue_per_hour", u16), ("learns", vec (id16 "FactKindId")), ("chronicles", vec (id16 "ChronicleKindId"))])
  | "RelRuleDef" => some (rec "RelRuleDef" [("id", id16 "RelRuleId"), ("name", str), ("trust", i16), ("affinity", i16), ("respect", i16), ("familiarity", i16), ("memory", bool)])
  | "MemoryKindDef" => some (rec "MemoryKindDef" [("id", id16 "MemoryKindId"), ("name", str)])
  | "CommitmentKindDef" => some (rec "CommitmentKindDef" [("name", str), ("grace_minutes", u16)])
  | "ChronicleDomain" => some (Shape.enumeration "ChronicleDomain" [Variant.mk "Location" Payload.unit, Variant.mk "Person" Payload.unit, Variant.mk "Item" Payload.unit, Variant.mk "ItemKind" Payload.unit, Variant.mk "Commitment" Payload.unit, Variant.mk "Fact" Payload.unit, Variant.mk "Monster" Payload.unit, Variant.mk "Boss" Payload.unit, Variant.mk "Combatant" Payload.unit, Variant.mk "DeathCause" Payload.unit, Variant.mk "Career" Payload.unit, Variant.mk "Goal" Payload.unit, Variant.mk "Condition" Payload.unit, Variant.mk "Pastime" Payload.unit, Variant.mk "Trait" Payload.unit, Variant.mk "Role" Payload.unit, Variant.mk "Quest" Payload.unit, Variant.mk "Skill" Payload.unit, Variant.mk "Water" Payload.unit, Variant.mk "Chest" Payload.unit, Variant.mk "Dwelling" Payload.unit, Variant.mk "Trap" Payload.unit, Variant.mk "HiddenRoom" Payload.unit, Variant.mk "Pattern" Payload.unit, Variant.mk "Method" Payload.unit, Variant.mk "Recipe" Payload.unit, Variant.mk "Habit" Payload.unit, Variant.mk "Feast" Payload.unit, Variant.mk "Expedition" Payload.unit, Variant.mk "Storylet" Payload.unit, Variant.mk "StressCause" Payload.unit, Variant.mk "NerveEntry" Payload.unit, Variant.mk "Deed" Payload.unit, Variant.mk "Fortune" Payload.unit, Variant.mk "Moment" Payload.unit, Variant.mk "Group" Payload.unit, Variant.mk "Marriage" Payload.unit, Variant.mk "Incident" Payload.unit])
  | "ChronicleValueType" => some (Shape.enumeration "ChronicleValueType" [Variant.mk "Number" Payload.unit, Variant.mk "Id" (.newtype (ref "ChronicleDomain")), Variant.mk "Fact" Payload.unit, Variant.mk "Group" (.record [("max", u16)])])
  | "ChronicleFieldSlot" => some (Shape.enumeration "ChronicleFieldSlot" [Variant.mk "Item" Payload.unit, Variant.mk "ItemKind" Payload.unit, Variant.mk "Commitment" Payload.unit, Variant.mk "Fact" Payload.unit, Variant.mk "Value" Payload.unit, Variant.mk "Second" Payload.unit])
  | "ChronicleRoleDef" => some (rec "ChronicleRoleDef" [("name", str), ("value_type", ref "ChronicleValueType"), ("optional", bool)])
  | "ChronicleFieldDef" => some (rec "ChronicleFieldDef" [("name", str), ("value_type", ref "ChronicleValueType"), ("optional", bool), ("slot", ref "ChronicleFieldSlot")])
  | "ChronicleSchemaDef" => some (rec "ChronicleSchemaDef" [("roles", vec (ref "ChronicleRoleDef")), ("fields", vec (ref "ChronicleFieldDef")), ("caused", bool), ("decided_by", opt str)])
  | "StrainWhen" => some (Shape.enumeration "StrainWhen" [Variant.mk "Always" Payload.unit, Variant.mk "BrokenWord" Payload.unit, Variant.mk "Debt" Payload.unit, Variant.mk "LetDown" Payload.unit])
  | "StrainAmount" => some (Shape.enumeration "StrainAmount" [Variant.mk "Rule" Payload.unit, Variant.mk "Value" Payload.unit])
  | "ChronicleConsequence" => some (Shape.enumeration "ChronicleConsequence" [Variant.mk "Luck" (.record [("role", u8), ("amount", i16)]), Variant.mk "Deed" (.record [("role", u8), ("kind", id16 "DeedKindId")]), Variant.mk "Karma" (.record [("role", u8), ("amount", i16)]), Variant.mk "Ease" (.record [("role", u8), ("amount", u16), ("cause", opt (id16 "StressCauseId"))]), Variant.mk "Strain" (.record [("role", u8), ("cause", id16 "StressCauseId"), ("amount", ref "StrainAmount"), ("when", ref "StrainWhen")]), Variant.mk "Incident" (.record [("kind", id16 "IncidentKindId"), ("doer", u8), ("target", opt u8)])])
  | "ChronicleKindDef" => some (rec "ChronicleKindDef" [("id", id16 "ChronicleKindId"), ("name", str), ("significance", u16), ("magnitude_curve", opt (id16 "CurveId")), ("schema", ref "ChronicleSchemaDef"), ("consequences", vec (ref "ChronicleConsequence"))])
  | "StoryletRoleDef" => some (rec "StoryletRoleDef" [("name", str), ("selector", str), ("requires", vec str)])
  | "StoryletDef" => some (rec "StoryletDef" [("id", id16 "StoryletId"), ("name", str), ("roles", vec (ref "StoryletRoleDef")), ("requires", vec str), ("considerations", vec (ref "WeightedConsideration")), ("verb", opt (id16 "VerbId")), ("offer", opt (ref "OfferKind")), ("window_minutes", u16), ("quantity", u16), ("price_multiplier", u16), ("base_price", u16), ("weight", u16), ("cooldown_minutes", u16), ("present", str)])
  | "ConditionDef" => some (rec "ConditionDef" [("id", id16 "ConditionId"), ("name", str), ("title", str), ("slot", opt (ref "ConditionSlot")), ("describe", str), ("lasts_minutes", u16), ("graded", bool), ("modifiers", vec (ref "ModifierDef")), ("in_a_fight", opt str), ("then", opt (id16 "ConditionId"))])
  | "HabitDef" => some (rec "HabitDef" [("id", id16 "HabitId"), ("name", str), ("title", str), ("describe", str), ("gain_per_use", u16), ("fade_per_day", u16), ("tolerance_at", u16), ("dependence_at", u16), ("without", id16 "ConditionId"), ("dry_days_to_clear", u16)])
  | "ScaleRung" => some (rec "ScaleRung" [("at", i32), ("rank", opt str), ("word", str)])
  | "ScaleDef" => some (rec "ScaleDef" [("id", id16 "ScaleId"), ("name", str), ("quantity", str), ("describe", str), ("below", str), ("better", ref "ScaleBetter"), ("rungs", vec (ref "ScaleRung"))])
  | "ScaleBetter" => some (Shape.enumeration "ScaleBetter" [Variant.mk "Higher" Payload.unit, Variant.mk "Lower" Payload.unit, Variant.mk "Neither" Payload.unit])
  | "FoodGroup" => some (Shape.enumeration "FoodGroup" [Variant.mk "Fish" Payload.unit, Variant.mk "RedMeat" Payload.unit, Variant.mk "Fowl" Payload.unit, Variant.mk "Greens" Payload.unit, Variant.mk "Mushroom" Payload.unit, Variant.mk "Grain" Payload.unit, Variant.mk "Dairy" Payload.unit, Variant.mk "Sweet" Payload.unit, Variant.mk "Fruit" Payload.unit, Variant.mk "Spice" Payload.unit, Variant.mk "Bait" Payload.unit, Variant.mk "Game" Payload.unit])
  | "HarvestState" => some (Shape.enumeration "HarvestState" [Variant.mk "Intact" Payload.unit, Variant.mk "Broken" Payload.unit, Variant.mk "Severed" Payload.unit])
  | "DwellingFeature" => some (Shape.enumeration "DwellingFeature" [Variant.mk "Bath" Payload.unit, Variant.mk "Kitchen" Payload.unit, Variant.mk "Larder" Payload.unit, Variant.mk "Cellar" Payload.unit, Variant.mk "Forge" Payload.unit, Variant.mk "Bench" Payload.unit, Variant.mk "Loom" Payload.unit, Variant.mk "Still" Payload.unit, Variant.mk "CuringRack" Payload.unit, Variant.mk "Garden" Payload.unit, Variant.mk "Shopfront" Payload.unit, Variant.mk "Dock" Payload.unit, Variant.mk "View" Payload.unit, Variant.mk "Stable" Payload.unit])
  | "FurnishingKind" => some (Shape.enumeration "FurnishingKind" [Variant.mk "Bed" Payload.unit, Variant.mk "Bedding" Payload.unit, Variant.mk "Table" Payload.unit, Variant.mk "Chairs" Payload.unit, Variant.mk "Lamp" Payload.unit, Variant.mk "Rug" Payload.unit, Variant.mk "Shelf" Payload.unit, Variant.mk "Stove" Payload.unit, Variant.mk "Tub" Payload.unit, Variant.mk "Curtains" Payload.unit, Variant.mk "Chest" Payload.unit, Variant.mk "MantelPiece" Payload.unit])
  | "DwellingRung" => some (Shape.enumeration "DwellingRung" [Variant.mk "LetRoom" Payload.unit, Variant.mk "Lease" Payload.unit, Variant.mk "Deed" Payload.unit])
  | "DrinkKind" => some (Shape.enumeration "DrinkKind" [Variant.mk "Soft" Payload.unit, Variant.mk "Stimulant" Payload.unit, Variant.mk "Ale" Payload.unit, Variant.mk "Cider" Payload.unit, Variant.mk "Wine" Payload.unit, Variant.mk "Mead" Payload.unit, Variant.mk "Spirit" Payload.unit, Variant.mk "Draught" Payload.unit])
  | "ToolKind" => some (Shape.enumeration "ToolKind" [Variant.mk "Rod" Payload.unit, Variant.mk "Light" Payload.unit, Variant.mk "Game" Payload.unit])
  | "Company" => some (Shape.enumeration "Company" [Variant.mk "Alone" Payload.unit, Variant.mk "Together" Payload.unit, Variant.mk "Either" Payload.unit])
  | "PastimeNeed" => some (Shape.enumeration "PastimeNeed" [Variant.mk "Feature" (.newtype (ref "DwellingFeature")), Variant.mk "Water" Payload.unit, Variant.mk "Tavern" Payload.unit, Variant.mk "Vista" Payload.unit, Variant.mk "Partner" Payload.unit, Variant.mk "HouseEvent" Payload.unit])
  | "PastimeGift" => some (Shape.enumeration "PastimeGift" [Variant.mk "Skill" (.newtype (id16 "SkillId")), Variant.mk "Habit" (.newtype (id16 "HabitId"))])
  | "Origin" => some (Shape.enumeration "Origin" [Variant.mk "Drop" (.newtype (id16 "MonsterId")), Variant.mk "Forage" (.newtype (id16 "LocationId")), Variant.mk "Shop" (.newtype (opt (id16 "VendorId"))), Variant.mk "Fish" (.newtype (id16 "WaterId")), Variant.mk "Find" (.newtype (id16 "LocationId")), Variant.mk "BossPart" (.newtype (id16 "BossId")), Variant.mk "Quest" (.newtype (id16 "ErrandId")), Variant.mk "Chest" (.newtype (id16 "ChestId")), Variant.mk "Game" (.newtype (id16 "GameId")), Variant.mk "Garden" Payload.unit])
  | "Made" => some (Shape.enumeration "Made" [Variant.mk "Item" (.newtype (id16 "ItemKindId")), Variant.mk "Part" (.newtype (ref "Part")), Variant.mk "Tempering" (.record [("plus", u8), ("success", ref "Permille")])])
  | "IngredientNeed" => some (Shape.enumeration "IngredientNeed" [Variant.mk "Item" (.newtype (id16 "ItemKindId")), Variant.mk "AnyOf" (.newtype (ref "FoodGroup"))])
  | _ => none

private def schemaDefsB : String → Option Shape
  | "MaterialDef" => some (rec "MaterialDef" [("item", id16 "ItemKind"), ("stock", ref "Stock"), ("worth", u16)])
  | "HarvestDef" => some (rec "HarvestDef" [("part", str), ("state", ref "HarvestState")])
  | "KeyDef" => some (rec "KeyDef" [("item", id16 "ItemKind"), ("from", ref "Origin"), ("harvest", opt (ref "HarvestDef")), ("chance", ref "Permille")])
  | "IngredientDef" => some (rec "IngredientDef" [("item", id16 "ItemKind"), ("group", ref "FoodGroup"), ("from", ref "Origin")])
  | "Preparation" => some (.enumeration "Preparation" [Variant.mk "Soak" Payload.unit, Variant.mk "Boil" Payload.unit, Variant.mk "Dress" Payload.unit])
  | "HazardDef" => some (rec "HazardDef" [("item", id16 "ItemKind"), ("condition", id16 "Condition"), ("chance", opt u16), ("prepare", opt (ref "Preparation"))])
  | "RecipeStepDef" => some (rec "RecipeStepDef" [("recipe", id16 "Recipe"), ("step", ref "Preparation")])
  | "SoothingDef" => some (rec "SoothingDef" [("dish", id16 "ItemKind"), ("mark", id16 "Trait"), ("eases", u16)])
  | "FishDef" => some (rec "FishDef" [("item", id16 "ItemKind"), ("named", bool), ("strength", opt u16), ("lore", opt str)])
  | "CatchDef" => some (rec "CatchDef" [("fish", id16 "ItemKind"), ("weight", u16), ("min_proficiency", u16), ("hours", opt (tup [u8, u8])), ("weather", opt (ref "Weather")), ("bait", opt (id16 "ItemKind"))])
  | "WaterDef" => some (rec "WaterDef" [("id", id16 "Water"), ("name", str), ("location", id16 "Location"), ("hidden", bool), ("describe", str), ("stock_per_day", u16), ("named_fish", opt (id16 "ItemKind")), ("catches", vec (ref "CatchDef"))])
  | "AnglingDef" => some (rec "AnglingDef" [("skill_gain", u16), ("empty_at_novice", u16), ("empty_at_master", u16), ("rare_shift", u16), ("grade_step", u16), ("grade_luck", u16), ("contest_rounds", u8), ("contest_even", u16), ("contest_floor", u16), ("contest_cap", u16), ("rod_pull", u16), ("find_base", u16), ("worth_by_grade", .array 5 u16), ("cook_premium", u16), ("ask_premium", u16), ("bait_stock", u16), ("creel", u16)])
  | "GameDef" => some (rec "GameDef" [("id", id16 "Game"), ("name", str), ("location", id16 "Location"), ("meat", id16 "ItemKind"), ("stock", u16), ("regrow", u16), ("wariness", u16), ("hide", u16), ("bone", u16), ("hours", opt (tup [u8, u8])), ("weather", opt (ref "Weather")), ("seasons", vec (ref "Season"))])
  | "StalkingDef" => some (rec "StalkingDef" [("find_at_novice", u16), ("find_at_master", u16), ("notice_step", u16), ("spoiled_below", u8), ("tool_pull", u16), ("notice_pull", u16), ("contest_even", u16), ("skill_gain", u16), ("encounters", u16), ("hunted_out", u16), ("bag", u16)])
  | "RecipeDef" => some (rec "RecipeDef" [("id", id16 "Recipe"), ("name", str), ("craft", id16 "Skill"), ("station", ref "Station"), ("tier", ref "ItemRarity"), ("makes", ref "Made"), ("quantity", u16), ("difficulty", u16), ("minutes", u16), ("fuel", vec (tup [ref "Stock", u16])), ("parts", vec (tup [ref "Part", u16])), ("keys", vec (tup [id16 "ItemKind", u16])), ("ingredients", vec (tup [ref "IngredientNeed", u16])), ("servings", opt u8), ("batch_days", u8), ("ages", bool), ("needs_cask", bool)])
  | "DishDef" => some (rec "DishDef" [("item", id16 "ItemKind"), ("savour", ref "FoodGroup"), ("price", opt u16), ("home_food", opt (id16 "ComfortFood")), ("genuine", bool), ("keeps", bool)])
  | "DrinkDef" => some (rec "DrinkDef" [("item", id16 "ItemKind"), ("kind", ref "DrinkKind"), ("strength", u16), ("heals", opt u16)])
  | "ToolDef" => some (rec "ToolDef" [("item", id16 "ItemKind"), ("fuel", opt (id16 "ItemKind")), ("burn_minutes", u16), ("kind", ref "ToolKind"), ("grade_shift", u8), ("opens", vec (id16 "ItemKind"))])
  | "FurnishingDef" => some (rec "FurnishingDef" [("item", id16 "ItemKind"), ("kind", ref "FurnishingKind"), ("comfort", u8)])
  | "BookDef" => some (rec "BookDef" [("item", id16 "ItemKind"), ("craft", opt (id16 "Skill")), ("teaches", vec (id16 "Recipe")), ("facts", vec str), ("min_proficiency", u16), ("from", ref "Origin"), ("copies", opt u8), ("price", opt u16)])
  | "ChestDef" => some (rec "ChestDef" [("id", id16 "Chest"), ("name", str), ("location", id16 "Location"), ("describe", str), ("searching_min", u16), ("book", opt (id16 "ItemKind")), ("key", opt (id16 "ItemKind")), ("gear", opt (id16 "ItemKind")), ("col", u32)])
  | "DwellingDef" => some (rec "DwellingDef" [("id", id16 "Dwelling"), ("name", str), ("location", id16 "Location"), ("rung", ref "DwellingRung"), ("rent_weekly", opt u32), ("price", opt u32), ("beds", u8), ("comfort", u8), ("features", vec (ref "DwellingFeature")), ("furnish_slots", u8), ("describe", str), ("drawback", str)])
  | "VistaDef" => some (rec "VistaDef" [("id", id16 "Vista"), ("name", str), ("location", id16 "Location"), ("describe", str), ("best_at", str)])
  | "TownDef" => some (rec "TownDef" [("location", id16 "Location"), ("tavern", str), ("describe", str), ("house_dish", id16 "ItemKind"), ("house_drink", id16 "ItemKind"), ("bathhouse_fee", opt u16), ("brewhouse", bool), ("kitchen_fee", u16), ("market_day", opt u8), ("grocer_lacks", vec (id16 "ItemKind")), ("rooms", u8)])
  | "BrewingDef" => some (rec "BrewingDef" [("cask_cups", u8), ("cask_hire", u16), ("bad_cask", u16), ("spoil", u16), ("stuck", u16), ("keeps_days", u8)])
  | "CellarDef" => some (rec "CellarDef" [("town", id16 "Location"), ("favours", ref "DrinkKind"), ("grade", i8), ("says", str)])
  | "FloorLifeDef" => some (rec "FloorLifeDef" [("floor", u8), ("weather", vec (tup [ref "Weather", u16])), ("weather_note", str), ("scarce", opt (ref "Stock")), ("tempering_keys", vec (id16 "ItemKind"))])
  | "FeastDayDef" => some (rec "FeastDayDef" [("id", id16 "FeastDay"), ("name", str), ("title", str), ("day_of_year", u16), ("describe", str), ("served", id16 "ItemKind"), ("cook_off", opt u16)])
  | "ErrandDef" => some (rec "ErrandDef" [("id", id16 "Errand"), ("name", str), ("title", str), ("giver", id16 "Location"), ("summary", str), ("needs", vec (tup [id16 "ItemKind", u16])), ("reward_book", opt (id16 "ItemKind")), ("reward_ingredient", opt (id16 "ItemKind")), ("reward_key", opt (id16 "ItemKind")), ("reward_col", u32)])
  | "PastimeDef" => some (rec "PastimeDef" [("id", id16 "Pastime"), ("name", str), ("title", str), ("describe", str), ("needs", opt (ref "PastimeNeed")), ("fee", u16), ("eases_per_hour", u16), ("leaves", opt (id16 "Condition")), ("company", ref "Company"), ("liked_by", vec (tup [id16 "Trait", u16])), ("also_gives", opt (ref "PastimeGift"))])
  | "Dues" => some (.enumeration "Dues" [Variant.mk "Each" Payload.unit, Variant.mk "Shared" Payload.unit, Variant.mk "Once" Payload.unit])
  | "Entry" => some (.enumeration "Entry" [Variant.mk "Open" Payload.unit, Variant.mk "Invited" Payload.unit])
  | "BedDef" => some (rec "BedDef" [("bed", ref "Lodging"), ("comfort", u8), ("price", u16), ("rest", u16), ("leaves", opt (id16 "Condition"))])
  | "TenureDef" => some (rec "TenureDef" [("rung", ref "DwellingRung"), ("comfort_cap", u8), ("dues", ref "Dues"), ("entry", ref "Entry"), ("places", u16)])
  | "PlacesDef" => some (rec "PlacesDef" [("stack", u16), ("stock", u16), ("parts", u8), ("remedy", u8)])
  | "StoringDef" => some (rec "StoringDef" [("kind", ref "FurnishingKind"), ("places", u16), ("per_grade", u16)])
  | "KeepsDef" => some (rec "KeepsDef" [("feature", ref "DwellingFeature"), ("places", u16)])
  | "Bearing" => some (.enumeration "Bearing" [Variant.mk "Anyone" Payload.unit, Variant.mk "Trait" (Payload.newtype (id16 "Trait")), Variant.mk "Habit" (Payload.tuple [id16 "Habit", u16]), Variant.mk "NoHabit" (Payload.newtype (id16 "Habit"))])
  | "GrateDef" => some (rec "GrateDef" [("rule", id16 "RelRule"), ("by", ref "Bearing"), ("on", ref "Bearing")])
  | "HouseholdDef" => some (rec "HouseholdDef" [("beds", vec (ref "BedDef")), ("tenures", vec (ref "TenureDef")), ("comfort_need", u8), ("badly_short", u8), ("night_minutes", u16), ("slept_well", opt (id16 "Condition")), ("slept_badly", opt (id16 "Condition")), ("evict_after", u8), ("estate_markdown", u16), ("estate_days", u8), ("station_shift", i8), ("warm", opt (id16 "RelRule")), ("grates", vec (ref "GrateDef")), ("census_day", u16), ("places", ref "PlacesDef"), ("storing", vec (ref "StoringDef")), ("keeps", vec (ref "KeepsDef")), ("reserve_weeks", u8), ("room_nights", u16), ("bedtime_fatigue", u16), ("leave_after_nights", u8), ("heir_affinity", i16)])
  | "SeatPlace" => some (.enumeration "SeatPlace" [Variant.mk "Town" Payload.unit, Variant.mk "Home" Payload.unit, Variant.mk "Wild" Payload.unit])
  | "StationPlace" => some (.enumeration "StationPlace" [Variant.mk "Town" Payload.unit, Variant.mk "Brewhouse" Payload.unit, Variant.mk "Wild" Payload.unit])
  | "StationRule" => some (rec "StationRule" [("station", ref "Station"), ("place", ref "StationPlace"), ("fee", opt u16)])
  | "CraftingDef" => some (rec "CraftingDef" [("grade_step", u16), ("input_bonus", u8), ("quality_per_grade", u16), ("practice_gain", u16), ("age_days", u8), ("age_cap", u8), ("work_out_margin", u16), ("work_out_minutes", u16), ("take_apart_base", u16), ("take_apart_floor", u16), ("npc_tier", opt (ref "ItemRarity")), ("maker_discount", u16), ("stock_pieces", u8), ("collect_urgency", u16), ("cook_urgency", u16), ("campfire_cap", u8), ("public_kitchen_cap", u8), ("home_kitchen_cap", u8), ("stations", vec (ref "StationRule"))])
  | "CounterDef" => some (rec "CounterDef" [("diners_per_hour", u16), ("menu_lines", u8), ("stall_grade", u8), ("stall_price", u16), ("stall_fee", u16), ("restaurant_kitchen_cap", u8), ("markup", u16), ("signature_grade", u8), ("signature_praise", u16), ("regular_visits", u16)])
  | "BarDef" => some (rec "BarDef" [("rumour_lines", u8), ("rumour_resale", u16), ("songs_per_town", u8), ("song_weight", u16), ("song_confidence", u16), ("song_days", u16), ("regular_familiarity", u16), ("confide_drunk", u16), ("confide_sober", u16), ("bar_talk", u8)])
  | "PastimeWant" => some (.enumeration "PastimeWant" [Variant.mk "Home" Payload.unit, Variant.mk "Field" Payload.unit, Variant.mk "Daylight" Payload.unit, Variant.mk "MarketDay" Payload.unit, Variant.mk "Book" Payload.unit])
  | "LifestyleUnit" => some (.enumeration "LifestyleUnit" [Variant.mk "Hours" Payload.unit, Variant.mk "Times" Payload.unit, Variant.mk "Days" Payload.unit])
  | "PastimeTasteDef" => some (rec "PastimeTasteDef" [("pastime", id16 "Pastime"), ("temperament", vec (tup [id16 "Trait", bool, u16])), ("wants", vec (ref "PastimeWant")), ("outdoors", bool), ("rests", bool), ("feast", bool), ("min_age", u8), ("house_night", opt u8), ("gathering", bool)])
  | "LifestyleSource" => some (.enumeration "LifestyleSource" [Variant.mk "Pastime" (Payload.newtype (id16 "Pastime")), Variant.mk "Event" (Payload.newtype (id16 "ChronicleKind"))])
  | "LifestyleDef" => some (rec "LifestyleDef" [("earns", id16 "Trait"), ("source", ref "LifestyleSource"), ("unit", ref "LifestyleUnit"), ("first", u16), ("each", u16), ("fades", bool), ("lost_by", opt (id16 "ChronicleKind"))])
  | "GriefDef" => some (rec "GriefDef" [("condition", id16 "Condition"), ("from", i16), ("days", u8), ("warmest", u16)])
  | "HomesickDef" => some (rec "HomesickDef" [("condition", id16 "Condition"), ("first_day", u16), ("every_days", u16), ("from", u16)])
  | "NerveStateDef" => some (rec "NerveStateDef" [("condition", id16 "Condition"), ("at", u16), ("days", u8)])
  | "DayDef" => some (rec "DayDef" [("wake", u16), ("night_from", u16), ("late_per_level", u16), ("night_urge", u16), ("work_urge", u16), ("keep_days", u8), ("meals_a_day", u8)])
  | "LeisureDef" => some (rec "LeisureDef" [("strain", vec (tup [id16 "StressCause", u16])), ("daily", vec (tup [id16 "Condition", id16 "StressCause"])), ("grief", opt (ref "GriefDef")), ("homesick", opt (ref "HomesickDef")), ("good_spirits", opt (ref "NerveStateDef")), ("worn_down", opt (ref "NerveStateDef")), ("broken", opt (ref "NerveStateDef")), ("unfed", vec (id16 "Condition")), ("unrested", vec (id16 "Condition")), ("stale_per_repeat", u16), ("fresh_days", u8), ("stale_floor", u16), ("company_from", i16), ("company_bonus", u16), ("comfort_step", u16), ("town_comfort", u8), ("feast_bonus", u16), ("practice_per_hour", u16), ("daylight", tup [u16, u16]), ("clear_eases", u16), ("rain_indoors", u16), ("fog_danger", u16), ("lifestyle_fade_days", u16), ("relax_from", u16), ("urge_per_stress", u16), ("evening_from", u16), ("evening_urge", u16), ("session_hours", u8), ("daily_minutes", u16), ("travel_from", u16), ("walk_minutes", u16), ("outing_notice_minutes", u16), ("outing_window_minutes", u16), ("spar_below", u16), ("returns_days", u8), ("day", ref "DayDef")])
  | "RegistryRefs" => some (rec "RegistryRefs" [("inputs", vec str), ("selectors", vec str), ("conditions", vec str), ("predicates", vec str), ("resolvers", vec str), ("truths", vec str)])
  | "RetiredId" => some (.enumeration "RetiredId" [Variant.mk "Location" (Payload.newtype (id16 "Location")), Variant.mk "Edge" (Payload.newtype (id16 "Edge")), Variant.mk "Monster" (Payload.newtype (id16 "Monster")), Variant.mk "EncounterTable" (Payload.newtype (id16 "EncounterTable")), Variant.mk "Pattern" (Payload.newtype (id16 "Pattern")), Variant.mk "Boss" (Payload.newtype (id16 "Boss")), Variant.mk "Item" (Payload.newtype (id16 "ItemKind")), Variant.mk "Vendor" (Payload.newtype (id16 "Vendor")), Variant.mk "Quest" (Payload.newtype (id16 "Quest")), Variant.mk "Skill" (Payload.newtype (id16 "Skill")), Variant.mk "Fact" (Payload.newtype (id16 "FactKind")), Variant.mk "Trait" (Payload.newtype (id16 "Trait")), Variant.mk "Drift" (Payload.newtype (id16 "DriftRule")), Variant.mk "Curve" (Payload.newtype (id16 "Curve")), Variant.mk "Consideration" (Payload.newtype (id16 "Consideration")), Variant.mk "Career" (Payload.newtype (id16 "Career")), Variant.mk "Goal" (Payload.newtype (id16 "GoalKind")), Variant.mk "Method" (Payload.newtype (id16 "Method")), Variant.mk "Verb" (Payload.newtype (id16 "Verb")), Variant.mk "RelRule" (Payload.newtype (id16 "RelRule")), Variant.mk "Memory" (Payload.newtype (id16 "MemoryKind")), Variant.mk "Chronicle" (Payload.newtype (id16 "ChronicleKind")), Variant.mk "Storylet" (Payload.newtype (id16 "Storylet")), Variant.mk "Name" (Payload.newtype (id16 "Name")), Variant.mk "Condition" (Payload.newtype (id16 "Condition")), Variant.mk "Habit" (Payload.newtype (id16 "Habit")), Variant.mk "Scale" (Payload.newtype (id16 "Scale")), Variant.mk "Background" (Payload.newtype (id16 "Background")), Variant.mk "WeaponType" (Payload.newtype (id16 "WeaponType"))])
  | "DeedDef" => some (rec "DeedDef" [("id", id16 "DeedKind"), ("name", str), ("describe", str), ("witness", ref "DeedWitness"), ("unit", ref "DeedUnit"), ("every", u16), ("weight", u16), ("regard", i16), ("news", ref "Permille"), ("decay_per_day", u16)])
  | "IncidentDef" => some (rec "IncidentDef" [("id", id16 "IncidentKind"), ("name", str), ("deed", opt (id16 "DeedKind")), ("weight", u16), ("cap", opt u16), ("lie_allowed", bool)])
  | "ImpressionAbout" => some (.enumeration "ImpressionAbout" [Variant.mk "Doer" Payload.unit, Variant.mk "Target" Payload.unit])
  | "ImpressionTarget" => some (.enumeration "ImpressionTarget" [Variant.mk "Any" Payload.unit, Variant.mk "Holder" Payload.unit, Variant.mk "Friend" Payload.unit])
  | "ImpressionHook" => some (.enumeration "ImpressionHook" [Variant.mk "Reply" Payload.unit, Variant.mk "Approach" Payload.unit])
  | "ImpressionCount" => some (rec "ImpressionCount" [("kinds", vec (id16 "IncidentKind")), ("target", ref "ImpressionTarget"), ("sources", u8), ("at_least", u16), ("within_days", u16), ("min_confidence", u16), ("roots", u8)])
  | "ImpressionDef" => some (rec "ImpressionDef" [("id", id16 "Impression"), ("name", str), ("says", str), ("about", ref "ImpressionAbout"), ("count", ref "ImpressionCount"), ("then", opt (ref "ImpressionCount")), ("requires", opt (id16 "Impression")), ("unless", opt (ref "ImpressionCount")), ("unless_after", bool), ("weighs", vec (tup [ref "ImpressionHook", i16]))])
  | "RenownDef" => some (rec "RenownDef" [("karma_limit", i16), ("karma_settle", u16), ("board_days", u16), ("board_size", u16), ("board_confidence", u16), ("brag_confidence", u16), ("proposal_weight", u16), ("cost_threshold", u32), ("envy", u16), ("failure_strain", u16), ("refusal_deed", opt (id16 "DeedKind")), ("fortune_odds", u16)])
  | "FortuneDef" => some (rec "FortuneDef" [("id", id16 "FortuneKind"), ("name", str), ("describe", str), ("good", bool), ("weight", u16), ("col", u16), ("strain", i16), ("luck", i16)])
  | "DeedWitness" => some (.enumeration "DeedWitness" [Variant.mk "AllPresent" Payload.unit, Variant.mk "Actors" Payload.unit, Variant.mk "LocalAudience" Payload.unit])
  | "DeedUnit" => some (.enumeration "DeedUnit" [Variant.mk "Event" Payload.unit, Variant.mk "Value" Payload.unit])
  | "RenownCrimeRules" => some (rec "RenownCrimeRules" [("theft_strain", u16), ("bribe_strain", u16), ("lie_strain", u16), ("stolen_sale_share", u16), ("accusation_deeds", vec (id16 "DeedKind")), ("theft_col", u16), ("lift_notice", u16), ("take_notice", u16), ("accusation_threshold", u16), ("accusation_base", u16), ("accusation_name_weight", u16), ("penance_days", u16), ("bribe_break_odds", u16), ("bribe_price", u16), ("robbery_fear", u16), ("restitution", u32), ("evil_chance", u16), ("selfless_chance", u16), ("vain_chance", u16), ("light_fingered_chance", u16), ("theft_weight_resentment", u16), ("theft_weight_purse", u16), ("theft_weight_unnoticed", u16), ("theft_weight_alone", u16), ("theft_purse_per_level", u16), ("theft_purse_kit_share", u16), ("theft_purse_scale", u16), ("theft_level_edge", u16), ("theft_take_share", u16), ("theft_need_share", u16), ("theft_need_col", u16), ("theft_take_cap", u16)])
  | "ViolenceRules" => some (rec "ViolenceRules" [("passing_strain", u16), ("harm_strain", u16), ("kill_strain", u16), ("duel_kill_strain", u16), ("righteous_kill_strain", u16), ("evil_kill_ease", u16), ("kill_ceiling", i16), ("unseen_kill_karma", i16), ("righteousness_karma", i16), ("vengeance_days", u16), ("equal_strength", u16), ("callous_strain", u16), ("duel_kill_karma", i16), ("duel_fame_divisor", u16)])
  | _ => none

private def schemaSupport : String → Option Shape
  | "SourceFile" => some (rec "SourceFile" [("path", str), ("blake3", .array 32 u8)])
  | "PackMeta" => some (rec "PackMeta" [("name", str), ("format", u32), ("sources", vec (ref "SourceFile"))])
  | "Sheet" => some (rec "Sheet" [("background", id16 "BackgroundId"), ("age", u8), ("comfort_food", id16 "ComfortFoodId"), ("budget", u8), ("traits", vec (tup [id16 "TraitId", u8]))])
  | "ConditionSlot" => some (.enumeration "ConditionSlot" [Variant.mk "Meal" Payload.unit, Variant.mk "Drink" Payload.unit, Variant.mk "Stimulant" Payload.unit, Variant.mk "Mood" Payload.unit, Variant.mk "Sleep" Payload.unit, Variant.mk "Bleeding" Payload.unit, Variant.mk "Infection" Payload.unit])
  | "MomentDef" => some (rec "MomentDef" [("id", id16 "MomentId"), ("name", str), ("title", str), ("describe", str), ("location", id16 "LocationId"), ("occasion", ref "MomentOccasion"), ("flavour", ref "Inspiration"), ("condition", id16 "ConditionId"), ("weather", opt (ref "Weather")), ("hours", tup [u8, u8]), ("days", tup [u16, u16]), ("song", bool), ("notice", u16), ("temperament", opt (tup [id16 "TraitId", u16])), ("keepsake", opt (id16 "ItemKindId"))])
  | "WayDef" => some (rec "WayDef" [("way", ref "Way"), ("trait_kind", id16 "TraitId"), ("first", u16), ("step", u16), ("fade_days", u16)])
  | "WhimsyDef" => some (rec "WhimsyDef" [("notice", u16), ("chance", u16), ("echo_chance", u16), ("cooldown_minutes", u16), ("first_grade", u8), ("picnic_grade", u8), ("echo_grade", u8), ("keepsake_comfort", u16)])
  | "ItemRuleDef" => some (rec "ItemRuleDef" [("item", id16 "ItemKindId"), ("kind", ref "SmallRuleKind"), ("amount", u16), ("condition", opt (id16 "ConditionId"))])
  | "LookAlikeDef" => some (rec "LookAlikeDef" [("item", id16 "ItemKindId"), ("difficulty", u16), ("chance", u16), ("harm", opt (id16 "ConditionId")), ("cooked_as", id16 "ItemKindId"), ("trained", str)])
  | "FindDef" => some (rec "FindDef" [("item", id16 "ItemKindId"), ("location", id16 "LocationId"), ("weather", opt (ref "Weather")), ("after", opt (ref "AfterWeather")), ("hours", tup [u8, u8]), ("lookalike", opt (ref "LookAlikeDef"))])
  | "CreatureTasteDef" => some (rec "CreatureTasteDef" [("monster", id16 "MonsterId"), ("loves", id16 "ItemKindId"), ("loved_response", ref "CreatureResponse"), ("hates", id16 "ItemKindId"), ("hated_response", ref "CreatureResponse"), ("note", str)])
  | "GiftRule" => some (rec "GiftRule" [("item", id16 "ItemKindId"), ("welcomes", vec (tup [id16 "TraitId", u16])), ("slights", vec (tup [id16 "TraitId", u16]))])
  | "CountrysideDef" => some (rec "CountrysideDef" [("finds", vec (ref "FindDef")), ("rules", vec (ref "ItemRuleDef")), ("tastes", vec (ref "CreatureTasteDef")), ("gifts", vec (ref "GiftRule"))])
  | "MomentOccasion" => some (.enumeration "MomentOccasion" [Variant.mk "Walk" .unit, Variant.mk "Forage" .unit, Variant.mk "Fish" .unit, Variant.mk "Vista" .unit, Variant.mk "Evening" .unit])
  | "Inspiration" => some (.enumeration "Inspiration" [Variant.mk "Wonder" .unit, Variant.mk "Stillness" .unit, Variant.mk "Delight" .unit, Variant.mk "Appetite" .unit, Variant.mk "Craft" .unit, Variant.mk "Resolve" .unit])
  | "Way" => some (.enumeration "Way" [Variant.mk "Cultured" .unit, Variant.mk "Naturalist" .unit, Variant.mk "Gourmand" .unit, Variant.mk "Rambler" .unit, Variant.mk "Collector" .unit])
  | "SmallRuleKind" => some (.enumeration "SmallRuleKind" [Variant.mk "FillsMore" .unit, Variant.mk "NoKitchen" .unit, Variant.mk "SoundSleep" .unit, Variant.mk "EndsHangover" .unit, Variant.mk "GivesLight" .unit, Variant.mk "SteadiesNerve" .unit, Variant.mk "LiftsTable" .unit, Variant.mk "GradeGentler" .unit, Variant.mk "Warms" .unit, Variant.mk "Wakes" .unit, Variant.mk "EasesHomesick" .unit, Variant.mk "SettlesStomach" .unit, Variant.mk "SharpensNotice" .unit, Variant.mk "LoosensTongue" .unit, Variant.mk "KeepsWalking" .unit])
  | "AfterWeather" => some (.enumeration "AfterWeather" [Variant.mk "Rain" .unit, Variant.mk "Fog" .unit, Variant.mk "Snow" .unit, Variant.mk "Heat" .unit, Variant.mk "Storm" .unit])
  | "CreatureResponse" => some (.enumeration "CreatureResponse" [Variant.mk "LeavesFight" .unit, Variant.mk "StopsToEat" .unit, Variant.mk "DrivenOff" .unit, Variant.mk "Enraged" .unit])
  | "GuildLevel" => some (rec "GuildLevel" [("members", u8), ("officers", u8), ("standards", u8), ("works", u8), ("prestige", u32), ("fee", u32), ("weekly", u32)])
  | "GuildWorkDef" => some (rec "GuildWorkDef" [("name", str), ("cost", u32), ("upkeep", u32), ("effect", i16), ("station", opt (ref "Station"))])
  | "GuildStandardDef" => some (rec "GuildStandardDef" [("name", str), ("cost", u32), ("cooldown_days", u16), ("condition", opt (id16 "ConditionId")), ("effect", i16)])
  | "GuildRules" => some (rec "GuildRules" [("dismissal_cost", u32), ("registration_members", u8), ("registration_fame", u32), ("registration_fee", u32), ("probation_days", u16), ("levels", vec (ref "GuildLevel")), ("works", vec (ref "GuildWorkDef")), ("standards", vec (ref "GuildStandardDef")), ("mess_minute", u16), ("aim_weight", u16), ("member_weight", i16), ("standing_benefit", i16), ("standing_cost", i16), ("grievance_weight", i16), ("leave_standing", i16), ("meeting_minutes", u16), ("backing_threshold", i16), ("prestige_shelter_penalty", u32), ("pool_capacity", u8)])
  | "BandRules" => some (rec "BandRules" [("loot", ref "GroupLoot"), ("names", vec str), ("epithets", vec str), ("dues", u8), ("store_places", u16), ("invitation_affinity", i16), ("leave_affinity", i16), ("reserve_col", u32)])
  | "RelationshipRules" => some (rec "RelationshipRules" [("date_minutes", u16), ("wedding_minutes", u16), ("intimacy_minutes", u16), ("reconcile_minutes", u16), ("care_minutes", u16), ("care_eases", u16), ("care_recovers", u16), ("faithfulness", u16), ("affair_interest", u16), ("accusation_confidence", u16), ("grief_strain", u16), ("guilt_strain", u16), ("date_affinity", i16), ("marriage_affinity", i16), ("marriage_trust", i16), ("intimacy_affinity", i16), ("company_affinity", i16), ("company_trust", i16), ("betrayal_trust", i16), ("separation_trust", i16), ("forgive_trust", i16), ("recovery_trust", i16), ("familiarity", u16), ("dates_before_marriage", u8), ("evidence_cap", u8), ("courtship_cap", u8), ("invitation_days", u8), ("cooldown_days", u8), ("date_cost", u32), ("wedding_cost", u32)])
  | "StressCauseDef" => some (rec "StressCauseDef" [("id", id16 "StressCauseId"), ("name", str), ("title", str)])
  | "NerveEntryDef" => some (rec "NerveEntryDef" [("persistent", bool), ("id", id16 "NerveEntryId"), ("fight", opt (ref "NerveFightEffect")), ("name", str), ("title", str), ("level", u8), ("held", bool), ("weight", u16), ("need", ref "NerveNeed"), ("effect", ref "NerveEffect"), ("mark", id16 "TraitId"), ("amount", u16), ("days", u8), ("relation", opt (id16 "RelRuleId")), ("leans", vec (tup [id16 "TraitId", i16]))])
  | "NerveLevelDef" => some (rec "NerveLevelDef" [("at", u16), ("title", str), ("modifiers", vec (ref "ModifierDef"))])
  | "NerveRules" => some (rec "NerveRules" [("support_fatigue", u16), ("gain_share", ref "Permille"), ("levels", vec (ref "NerveLevelDef")), ("shaken_morale", u16), ("hold_odds", u16), ("resolve_step", u16), ("reprieve_minutes", u16), ("comfort_eases", u16), ("bath_share", u16), ("drink_return", u16), ("confide_eases", u16), ("wake_cost", u16), ("confide_days", u8), ("trust_from", i16), ("witness_strain", u16), ("quiet_eases", u16), ("camp_eases", u16)])
  | "NerveEffect" => some (.enumeration "NerveEffect" [Variant.mk "BadNight" .unit, Variant.mk "Snap" .unit, Variant.mk "OffFood" .unit, Variant.mk "ShakingHand" .unit, Variant.mk "Quarrel" .unit, Variant.mk "Drink" .unit, Variant.mk "LetDown" .unit, Variant.mk "Dreams" .unit, Variant.mk "Fear" .unit, Variant.mk "Gamble" .unit, Variant.mk "WalkOut" .unit, Variant.mk "Accuse" .unit, Variant.mk "LoseSkill" .unit, Variant.mk "Cling" .unit, Variant.mk "Solitary" .unit, Variant.mk "Strike" .unit, Variant.mk "Collapse" .unit, Variant.mk "NeverDungeon" .unit, Variant.mk "Wander" .unit, Variant.mk "Cold" .unit, Variant.mk "Hold" .unit])
  | "NerveNeed" => some (.enumeration "NerveNeed" [Variant.mk "Any" .unit, Variant.mk "Company" .unit, Variant.mk "Warm" .unit, Variant.mk "Purse" .unit, Variant.mk "Tavern" .unit, Variant.mk "Exit" .unit, Variant.mk "Owed" .unit, Variant.mk "Party" .unit, Variant.mk "Skill" .unit, Variant.mk "HardHeart" .unit, Variant.mk "Wild" .unit])
  | "NerveFightEffect" => some (.enumeration "NerveFightEffect" [Variant.mk "Freeze" .unit, Variant.mk "Run" .unit, Variant.mk "Berserk" .unit, Variant.mk "Drop" .unit])
  | "DrawKind" => some (.enumeration "DrawKind" [Variant.mk "EncounterCount" .unit, Variant.mk "EncounterKind" .unit, Variant.mk "DropCol" .unit, Variant.mk "DropItem" .unit, Variant.mk "GameGrade" .unit, Variant.mk "Upgrade" .unit, Variant.mk "Making" .unit, Variant.mk "RawRisk" .unit, Variant.mk "SecretSlip" .unit, Variant.mk "SlippedSecret" .unit, Variant.mk "Infection" .unit, Variant.mk "RotLimb" .unit, Variant.mk "ForageYield" .unit, Variant.mk "ForageKind" .unit, Variant.mk "ForageGrade" .unit, Variant.mk "ForageKey" .unit, Variant.mk "ForageRoute" .unit, Variant.mk "Route" .unit, Variant.mk "HiddenWater" .unit, Variant.mk "Bite" .unit, Variant.mk "FishKind" .unit, Variant.mk "FishContest" .unit, Variant.mk "FishGrade" .unit, Variant.mk "FishKey" .unit, Variant.mk "FindKey" .unit, Variant.mk "BookNotice" .unit, Variant.mk "ChestNotice" .unit, Variant.mk "ChestFavourite" .unit, Variant.mk "TrapNotice" .unit, Variant.mk "TrapTarget" .unit, Variant.mk "TrapEncounter" .unit, Variant.mk "HiddenRoom" .unit, Variant.mk "Spring" .unit, Variant.mk "Cache" .unit, Variant.mk "Collapse" .unit, Variant.mk "Stranger" .unit, Variant.mk "Meeting" .unit, Variant.mk "Gossip" .unit, Variant.mk "Fortune" .unit, Variant.mk "FortuneKind" .unit, Variant.mk "FortuneChoice" .unit, Variant.mk "Moment" .unit, Variant.mk "NerveHold" .unit, Variant.mk "NerveEntry" .unit, Variant.mk "CrimeNotice" .unit, Variant.mk "BribeSilence" .unit, Variant.mk "StalkFind" .unit, Variant.mk "StalkKind" .unit, Variant.mk "StalkGrade" .unit])
  | "GoodDraw" => some (.enumeration "GoodDraw" [Variant.mk "Success" .unit, Variant.mk "Failure" .unit, Variant.mk "Higher" .unit, Variant.mk "Lower" .unit, Variant.mk "Choice" .unit])
  | "ChanceRuleDef" => some (rec "ChanceRuleDef" [("kind", ref "DrawKind"), ("tag", ref "RngTag"), ("good", ref "GoodDraw"), ("lean", u16)])
  | "TrapKind" => some (.enumeration "TrapKind" [Variant.mk "Pit" .unit, Variant.mk "Dart" .unit, Variant.mk "Snare" .unit, Variant.mk "Alarm" .unit, Variant.mk "Gas" .unit, Variant.mk "Charnel" .unit, Variant.mk "Idol" .unit, Variant.mk "Snuffer" .unit])
  | "ChanceKind" => some (.enumeration "ChanceKind" [Variant.mk "Stranger" .unit, Variant.mk "Collapse" .unit, Variant.mk "Spring" .unit, Variant.mk "Cache" .unit, Variant.mk "Meeting" .unit])
  | "TrapKindDef" => some (rec "TrapKindDef" [("kind", ref "TrapKind"), ("title", str), ("describe", str), ("disarm", u16), ("harm", u16), ("fatigue", u16), ("condition", opt (id16 "ConditionId")), ("wound", opt (tup [str, str])), ("brings", u8)])
  | "TrapDef" => some (rec "TrapDef" [("id", id16 "TrapId"), ("name", str), ("location", id16 "LocationId"), ("kind", ref "TrapKind"), ("difficulty", u16), ("describe", str)])
  | "RoomHolds" => some (.enumeration "RoomHolds" [Variant.mk "Quiet" .unit, Variant.mk "Nothing" .unit, Variant.mk "Cache" (.record [("col", u32), ("item", opt (id16 "ItemKindId"))]), Variant.mk "Rest" .unit, Variant.mk "Lair" (.record [("monster", id16 "MonsterId"), ("count", u16)])])
  | "HiddenRoomDef" => some (rec "HiddenRoomDef" [("id", id16 "RoomId"), ("name", str), ("location", id16 "LocationId"), ("difficulty", u16), ("holds", ref "RoomHolds"), ("describe", str)])
  | "ChanceDef" => some (rec "ChanceDef" [("kind", ref "ChanceKind"), ("describe", str), ("amount", u32)])
  | "ChanceAt" => some (rec "ChanceAt" [("location", id16 "LocationId"), ("kind", ref "ChanceKind"), ("odds", u16)])
  | "DungeonRules" => some (rec "DungeonRules" [("notice_walking", u16), ("notice_searching", u16), ("rearm_minutes", u32), ("rest_heals", u16), ("rest_eases", u16), ("practice", u16)])
  | "ExpeditionRules" => some (rec "ExpeditionRules" [("kept", u16), ("told", u16), ("log_entries", u16), ("weigh", ref "ExpeditionWeights")])
  | "ExpeditionWeights" => some (rec "ExpeditionWeights" [("death", u32), ("raid", u32), ("boss", u32), ("fight", u32), ("find", u32), ("trap", u32), ("chance", u32), ("chest", u32), ("depth", u32)])
  | "Ground" => some (.enumeration "Ground" [Variant.mk "Open" .unit, Variant.mk "Wooded" .unit, Variant.mk "Narrow" .unit, Variant.mk "Overlooked" .unit, Variant.mk "LooseFooting" .unit, Variant.mk "Dark" .unit, Variant.mk "DeepWater" .unit, Variant.mk "Heights" .unit])
  | "GroundDef" => some (rec "GroundDef" [("location", id16 "LocationId"), ("ground", vec (ref "Ground")), ("note", str)])
  | "LevelDef" => some (rec "LevelDef" [("location", id16 "LocationId"), ("stair", id16 "EdgeId"), ("stair_difficulty", u16), ("barred_by", opt (id16 "BossId")), ("describe", str), ("holds", str)])
  | "LabyrinthDef" => some (rec "LabyrinthDef" [("name", str), ("floor", u8), ("entrance", id16 "EdgeId"), ("levels", vec (ref "LevelDef"))])
  | "StockMarketDef" => some (rec "StockMarketDef" [("location", id16 "LocationId"), ("prices", .array 5 u16)])
  | "MaterialsDef" => some (rec "MaterialsDef" [("stock_spread", u16), ("stock_swing", u16), ("game_grades", .array 5 u16), ("third_slot_level", u8), ("chest_notice", u16), ("lesson_minutes", u16), ("lesson_fee", u16), ("loan_minutes", u16), ("order_days", u8), ("order_markup", u16), ("order_offer", u16), ("book_resale", u16), ("purchase_share", u16), ("hunt_hours", u8), ("leaning", u16), ("errand_grade", u8), ("apprenticeship", ref "ApprenticeshipDef")])
  | "ApprenticeshipDef" => some (rec "ApprenticeshipDef" [("fee", u16), ("days", u16), ("max_days", u16), ("labour", u16), ("lesson_gain", u16), ("graduation_lessons", u16), ("pupils_for_name", u16), ("crafts", vec (id16 "SkillId"))])
  | "GardenDef" => some (rec "GardenDef" [("sow_minutes", u16), ("tend_minutes", u16), ("harvest_minutes", u16), ("tend_every", u8), ("neglect", u16), ("lost_below", u16), ("ripe_days", u8), ("dry", vec (ref "Weather")), ("wet", vec (ref "Weather")), ("blight", vec (ref "Weather")), ("frost", vec (ref "Weather")), ("seed_back_grade", u8), ("seed_back", u8), ("care_grade", u16), ("skill_gain", u16), ("urgency", u16), ("seasons", vec (tup [u16, ref "Season"])), ("soils", vec (ref "SoilDef")), ("crops", vec (ref "CropDef")), ("plots", vec (ref "PlotDef"))])
  | "Season" => some (.enumeration "Season" [Variant.mk "Winter" .unit, Variant.mk "Spring" .unit, Variant.mk "Summer" .unit, Variant.mk "Autumn" .unit])
  | "SoilDef" => some (rec "SoilDef" [("id", id16 "SoilId"), ("name", str), ("yield_share", u16), ("grade", i8), ("holds", u8)])
  | "CropDef" => some (rec "CropDef" [("id", id16 "CropId"), ("item", id16 "ItemKindId"), ("seed", id16 "ItemKindId"), ("days", u8), ("per_bed", u8), ("seasons", vec (tup [ref "Season", u16])), ("hardy", bool), ("thirst", u8), ("blight", u16), ("stray", opt (ref "StrayDef"))])
  | "StrayDef" => some (rec "StrayDef" [("item", id16 "ItemKindId"), ("chance", u16)])
  | "PlotHolder" => some (.enumeration "PlotHolder" [Variant.mk "Dwelling" (.newtype (id16 "DwellingId")), Variant.mk "Town" (.record [("rent", u16)])])
  | "PlotDef" => some (rec "PlotDef" [("id", id16 "PlotId"), ("name", str), ("location", id16 "LocationId"), ("holder", ref "PlotHolder"), ("area", u8), ("soil", id16 "SoilId")])
  | "PatronageDef" => some (rec "PatronageDef" [("want_days", u8), ("want_markup", u16), ("alms_below", u16), ("alms_wait", u16), ("out_of_season", u16), ("review_days", u8), ("review_stands", u16), ("praise_stars", u8), ("pan_stars", u8), ("praise_deed", opt (id16 "DeedKindId")), ("pan_deed", opt (id16 "DeedKindId")), ("critic_curiosity", u16)])
  | "SeasonalDef" => some (rec "SeasonalDef" [("item", id16 "ItemKindId"), ("seasons", vec (ref "Season"))])
  | "RemedyKind" => some (.enumeration "RemedyKind" [Variant.mk "QuickDraught" .unit, Variant.mk "SlowDraught" .unit, Variant.mk "Bandage" .unit, Variant.mk "Antidote" .unit, Variant.mk "Tonic" .unit, Variant.mk "NerveDraught" .unit, Variant.mk "Salve" .unit, Variant.mk "Poultice" .unit, Variant.mk "SleepingDraught" .unit, Variant.mk "SmokePot" .unit, Variant.mk "Net" .unit, Variant.mk "FireFlask" .unit, Variant.mk "VenomPhial" .unit, Variant.mk "Medkit" .unit])
  | "RemedyDef" => some (rec "RemedyDef" [("item", id16 "ItemKindId"), ("kind", ref "RemedyKind"), ("potency", u16), ("heals", u16), ("eases", u16), ("condition", opt (id16 "ConditionId"))])
  | "ApothecaryDef" => some (rec "ApothecaryDef" [("pack_places", u16), ("pack_per_carry", u16), ("belt_places", u8), ("draught_sick", opt (id16 "ConditionId")), ("sick_share", u16), ("sleep_habit", opt (id16 "HabitId")), ("per_grade", u16), ("kit_places", u8), ("kit_units", u8), ("units_per_danger", u8), ("far_minutes", u16), ("loot_room", u8), ("spend_share", u16), ("carries", vec (ref "RemedyKind")), ("against_venom", vec (ref "RemedyKind")), ("drink_below", u16), ("shelf_stock", u16), ("saved_below", u16), ("aid_node", opt str), ("aid_step", u16), ("aid_care", u16), ("aid_mends", u16), ("aid_speed", u16), ("aid_gain", u16), ("aid_devotion", u8)])
  | "DressingDef" => some (rec "DressingDef" [("item", id16 "ItemKindId"), ("points", u8), ("uses", u8)])
  | "FoulDef" => some (rec "FoulDef" [("creature", opt str), ("place", opt (id16 "LocationId")), ("share", u16), ("word", str)])
  | "MedicineDef" => some (rec "MedicineDef" [("hand_points", u8), ("place_points", .array 4 i8), ("quality_step", u8), ("kit_per_grade", u8), ("dressings", vec (ref "DressingDef")), ("mend_share", .array 6 u16), ("close_days", u8), ("chance", .array 6 u16), ("rise", .array 6 u16), ("severity_share", .array 3 u16), ("fouls", vec (ref "FoulDef")), ("stages", vec (id16 "ConditionId")), ("throws_off", vec u16), ("cures_at", vec u8), ("poultice_cures", u8), ("rot_limb", u16), ("bleeding_out", opt (id16 "ConditionId")), ("bleed_minutes", u16), ("bleed_floor", u16), ("heavy_bleed", u8), ("town_quality", u8), ("visit_fee", u16), ("staunch_fee", u16), ("cure_fees", vec u16), ("practice_share", u16), ("practice_level", u8), ("forage_per_hour", u16), ("forage_skill", u16), ("forage_aid", u16), ("forage_gain", u16), ("forage_encounters", u16), ("forage_discovery", u16)])
  | "FareDef" => some (rec "FareDef" [("fed", id16 "ConditionId"), ("arrive_grade", u8), ("ration_fed", u16), ("ration_grade", u8), ("ration_savour", u16), ("plain_difficulty", u16), ("seats", vec (ref "SeatPlace")), ("floor", id16 "ConditionId"), ("raw", id16 "ConditionId"), ("savours", vec (tup [ref "FoodGroup", id16 "ConditionId"])), ("last_meals", u8), ("repeat_savour", u16), ("raw_risk", u16), ("game_chance", u16), ("shop_grade", u8), ("house_grade", u8), ("homesick", id16 "ConditionId"), ("comfort_grade", u8), ("fine_grade", u8), ("favourite_multiple", u16), ("favourite_odds", u16), ("alert", id16 "ConditionId"), ("jittery", id16 "ConditionId"), ("caffeine", id16 "HabitId"), ("tipsy", id16 "ConditionId"), ("drunk", id16 "ConditionId"), ("alcohol", id16 "HabitId"), ("drinking_age", u8), ("tolerance", u16), ("tipsy_share", u16), ("habit_tolerance", u16), ("slip_chance", u16), ("loose_proposals", u16), ("eat_score", u16), ("cup_score", u16), ("drink_score", u16), ("fed_margin", u16), ("departure_margin", u16), ("meal_budget", u16), ("cup_budget", u16), ("drink_budget", u16), ("reserve_meals", u8), ("cup_from", u16), ("cup_until", u16), ("cup_habit", u16), ("cup_ambition", u16), ("evening_from", u16), ("drink_sociability", u16), ("drink_stress", u16)])
  | "ModifierKind" => some (.enumeration "ModifierKind" [Variant.mk "Flat" .unit, Variant.mk "Scale" .unit])
  | "ModifierDef" => some (rec "ModifierDef" [("stat", ref "Stat"), ("kind", ref "ModifierKind"), ("amount", i16), ("per_level", bool)])
  | "Stat" => some (.enumeration "Stat" [Variant.mk "FatigueRate" .unit, Variant.mk "RestRate" .unit, Variant.mk "MendingRate" .unit, Variant.mk "HpRecovery" .unit, Variant.mk "StressGain" .unit, Variant.mk "StressGainFrom" (.newtype (id16 "StressCauseId")), Variant.mk "StressFade" .unit, Variant.mk "ShakenAt" .unit, Variant.mk "Steadiness" .unit, Variant.mk "LeisureNeed" .unit, Variant.mk "WarmthGain" .unit, Variant.mk "TrustGain" .unit, Variant.mk "ProposalValue" .unit, Variant.mk "DutyWeight" .unit, Variant.mk "PlainFood" .unit, Variant.mk "Persuasion" .unit, Variant.mk "ComfortNeed" .unit, Variant.mk "Speed" (.newtype (id16 "SkillId")), Variant.mk "HabitGain" (.newtype (id16 "HabitId")), Variant.mk "Fight" (.newtype (ref "FightAttribute")), Variant.mk "XpGain" .unit, Variant.mk "ProficiencyGain" (.newtype (id16 "SkillId")), Variant.mk "FamilyGain" (.newtype (id16 "WeaponTypeId")), Variant.mk "Carry" .unit, Variant.mk "BeliefCapacity" .unit, Variant.mk "Haggle" .unit, Variant.mk "Reach" (.newtype (id16 "SkillId")), Variant.mk "Yield" (.newtype (id16 "SkillId")), Variant.mk "Enjoys" (.newtype (id16 "PastimeId")), Variant.mk "EnjoysFood" (.newtype (ref "FoodGroup")), Variant.mk "AlcoholTolerance" .unit, Variant.mk "Notice" .unit])
  | "FightAttribute" => some (.enumeration "FightAttribute" [Variant.mk "Might" .unit, Variant.mk "Agility" .unit, Variant.mk "Endurance" .unit, Variant.mk "Perception" .unit, Variant.mk "Will" .unit])
  | "Permille" => some (.boundedUnsigned 16 1000)
  | "Signed" => some (.boundedSigned 16 (-1000) 1000)
  | "Score" => some (.newtype "Score" (.signed 32))
  | "Curve" => some (rec "Curve" [("points", .array 8 (tup [(.signed 32), (.signed 32)])), ("len", u8)])
  | "SimTime" => some (.newtype "SimTime" u32)
  | "SimInstant" => some (rec "SimInstant" [("minute", ref "SimTime"), ("subminute_millis", u16)])
  | "Condition" => some (.enumeration "Condition" [Variant.mk "BossDefeated" .unit, Variant.mk "CraftUnslotted" .unit, Variant.mk "CreelFull" .unit, Variant.mk "FatigueHigh" .unit, Variant.mk "FriendUnavailable" .unit, Variant.mk "KnowledgeSalesAtLeast" .unit, Variant.mk "KnownLocationsAtLeast" .unit, Variant.mk "LevelAtLeast" .unit, Variant.mk "LocationKnown" .unit, Variant.mk "NoProfitableTrade" .unit, Variant.mk "NoSafeHuntingZone" .unit, Variant.mk "NoUpgradePath" .unit, Variant.mk "NothingSellable" .unit, Variant.mk "Ongoing" .unit, Variant.mk "OwnsTargetItem" .unit, Variant.mk "ProficiencyAtLeast" .unit, Variant.mk "QuestItemsOwned" .unit, Variant.mk "RaidLevelReady" .unit, Variant.mk "SourceExhausted" .unit, Variant.mk "UpgradeMaterialsOwned" .unit, Variant.mk "WalletAtLeast" .unit, Variant.mk "WeaponPlusAtLeast" .unit, Variant.mk "GameBagFull" .unit])
  | "Gender" => some (.enumeration "Gender" [Variant.mk "Man" .unit, Variant.mk "Woman" .unit])
  | "ArmorSlot" => some (.enumeration "ArmorSlot" [Variant.mk "Head" .unit, Variant.mk "Torso" .unit, Variant.mk "Arms" .unit, Variant.mk "Legs" .unit, Variant.mk "Shield" .unit])
  | "GroupLoot" => some (.enumeration "GroupLoot" [Variant.mk "ByTurn" .unit, Variant.mk "ByClaim" .unit, Variant.mk "ToTheStore" .unit])
  | "Stock" => some (.enumeration "Stock" [Variant.mk "Hide" .unit, Variant.mk "Metal" .unit, Variant.mk "Wood" .unit, Variant.mk "Fibre" .unit, Variant.mk "Bone" .unit])
  | "Part" => some (.enumeration "Part" [Variant.mk "Haft" .unit, Variant.mk "Grip" .unit, Variant.mk "Fittings" .unit, Variant.mk "Cask" .unit, Variant.mk "Pot" .unit])
  | "Station" => some (.enumeration "Station" [Variant.mk "Forge" .unit, Variant.mk "Bench" .unit, Variant.mk "Loom" .unit, Variant.mk "CuringRack" .unit, Variant.mk "Kitchen" .unit, Variant.mk "Campfire" .unit, Variant.mk "Still" .unit, Variant.mk "Cellar" .unit])
  | "Weather" => some (.enumeration "Weather" [Variant.mk "Clear" .unit, Variant.mk "Overcast" .unit, Variant.mk "Rain" .unit, Variant.mk "Fog" .unit, Variant.mk "Snow" .unit, Variant.mk "Wind" .unit, Variant.mk "Heat" .unit])
  | "Lodging" => some (.enumeration "Lodging" [Variant.mk "Rough" .unit, Variant.mk "Bunk" .unit, Variant.mk "Room" .unit])
  | "RngTag" => some (.enumeration "RngTag" [Variant.mk "Spawn" .unit, Variant.mk "Traits" .unit, Variant.mk "Names" .unit, Variant.mk "Encounter" .unit, Variant.mk "Combat" .unit, Variant.mk "Drop" .unit, Variant.mk "Upgrade" .unit, Variant.mk "Gossip" .unit, Variant.mk "Boss" .unit, Variant.mk "LastAttack" .unit, Variant.mk "Storylet" .unit, Variant.mk "BattleSeed" .unit, Variant.mk "Character" .unit, Variant.mk "Fishing" .unit, Variant.mk "Making" .unit, Variant.mk "Chest" .unit, Variant.mk "Weather" .unit, Variant.mk "Fare" .unit, Variant.mk "Market" .unit, Variant.mk "Infection" .unit, Variant.mk "Forage" .unit, Variant.mk "Trap" .unit, Variant.mk "Room" .unit, Variant.mk "Chance" .unit, Variant.mk "Fortune" .unit, Variant.mk "Moment" .unit, Variant.mk "GroupNames" .unit, Variant.mk "Break" .unit, Variant.mk "LocalAttention" .unit, Variant.mk "Crime" .unit, Variant.mk "Gender" .unit, Variant.mk "Stalking" .unit, Variant.mk "Garden" .unit])
  | "GuildCohesionScoring" => some (rec "GuildCohesionScoring" [("loyalty_weight", (.signed 32)), ("sociability_weight", (.signed 32)), ("pride_weight", (.signed 32)), ("leadership_weight", (.signed 32)), ("leader_fame_weight", (.signed 32)), ("standing_weight", (.signed 32)), ("prestige_scale", u32), ("leader_fame_scale", u32), ("maximum", (.signed 32)), ("leader_resolve_multiplier", u16), ("contribution_share", u16), ("prestige_ambition_weight", (.signed 32))])
  | "AgentScoring" => some (rec "AgentScoring" [("broken_weapon_attack_share", u16), ("career_shock_margin_share", u16), ("career_shock_reviews_share", u16), ("maker_spare_stock", u16), ("home_trade_weight", (.signed 32)), ("home_quiet_weight", (.signed 32)), ("home_company_weight", (.signed 32)), ("sleep_purchase_stress_share", u16), ("guild_offer_days", u16), ("fish_sale_lots", u16), ("herb_sale_lots", u16), ("storylet_offer_limit", u16), ("raid_call_route_limit", u16), ("evening_drink_servings", u16), ("medic_herb_stock_multiple", u16), ("spare_bandage_minimum", u16), ("herb_refill_share", u16), ("read_book_priority", (.signed 32)), ("third_skill_slot_priority", (.signed 32)), ("withdraw_materials_priority", (.signed 32)), ("take_errand_priority", (.signed 32)), ("buy_book_priority", (.signed 32)), ("buy_stock_priority", (.signed 32)), ("ask_stock_dealer_priority", (.signed 32)), ("sell_bulk_stock_priority", (.signed 32)), ("fill_key_order_priority", (.signed 32)), ("open_chest_priority", (.signed 32)), ("seek_key_priority", (.signed 32)), ("place_key_order_priority", (.signed 32)), ("teach_recipe_priority", (.signed 32)), ("enter_cook_off_priority", (.signed 32)), ("pass_on_book_priority", (.signed 32)), ("leave_home_priority", (.signed 32)), ("rent_home_priority", (.signed 32)), ("claim_bequest_priority", (.signed 32)), ("retrieve_weapon_priority", (.signed 32)), ("furnish_home_priority", (.signed 32)), ("buy_home_storage_priority", (.signed 32)), ("invite_tenant_priority", (.signed 32)), ("name_heir_priority", (.signed 32)), ("stow_home_goods_priority", (.signed 32)), ("drink_remedy_priority", (.signed 32)), ("set_wound_priority", (.signed 32)), ("unload_full_pack_priority", (.signed 32)), ("brew_remedy_priority", (.signed 32)), ("steady_nerve_priority", (.signed 32)), ("salve_wound_priority", (.signed 32)), ("buy_home_remedy_priority", (.signed 32)), ("slot_remedy_skill_priority", (.signed 32)), ("sleeping_remedy_priority", (.signed 32)), ("poultice_priority", (.signed 32)), ("open_medic_practice_priority", (.signed 32)), ("forage_herbs_priority", (.signed 32)), ("sell_herbs_priority", (.signed 32)), ("sell_catch_priority", (.signed 32)), ("sell_drink_priority", (.signed 32)), ("sell_makings_priority", (.signed 32)), ("buy_fishing_bait_priority", (.signed 32)), ("lesson_surplus_bonus", (.signed 32)), ("lesson_refused_value", (.signed 32)), ("lesson_surplus_limit", u16), ("useful_book_loan_value", (.signed 32)), ("unwanted_book_loan_value", (.signed 32)), ("quiet_home_boldness", u16), ("information_reliability_midpoint", u16), ("danger_level_weight", (.signed 32)), ("sleeping_remedy_stress_share", u16), ("vengeance_nerve_level", u8), ("guild_attack_without_oath_value", (.signed 32)), ("tenancy_refusal_margin", u16), ("offer_apprenticeship_priority", (.signed 32)), ("apprentice_work_priority", (.signed 32)), ("apprenticeship_value", (.signed 32)), ("master_proficiency", u16), ("master_lead", u16), ("table_friend_meals", u8), ("place_ingredient_order_priority", (.signed 32)), ("fill_ingredient_order_priority", (.signed 32)), ("critic_review_priority", (.signed 32)), ("guild_cohesion", ref "GuildCohesionScoring")])
  | "WorldPhysics" => some (rec "WorldPhysics" [("fallback_retail_share", u16), ("guild_combat_order_days", u16), ("lifestyle_demotion_share", u16), ("treatment_min_time_share", u16), ("forage_grade_skill_divisor", u16), ("forage_grade_jitter_span", u16), ("cultured_domains", u8), ("birth_flaw_draws", u8), ("guild_missed_fee_downgrade", u8), ("affair_denial_confidence_share", u16), ("rare_fish_success_grade", u8), ("fight_attribute_step", u16), ("withdrawal_hold_after_days", u32), ("starting_tavern_talk", u8), ("gossip_partner_jitter_span", u16), ("prior_friend_familiarity", u16), ("prior_friend_trust", i16), ("prior_friend_affinity", i16), ("prior_friend_respect", u16), ("guarded_sharing_secrecy", u16), ("tool_turn_vitality_below", u16), ("tool_turn_min_foes", u16), ("rejected_turn_wait_minutes", u16), ("tavern_rent_nights", u16), ("tavern_standing_start", u16), ("tavern_standing_patron", u16), ("tavern_standing_keeper", u16), ("tavern_standing_event", u16), ("tavern_standing_weight", u16), ("tavern_walk_per_standing", u16), ("tavern_regular_evenings", u8), ("tavern_regulars", u8), ("tab_nights", u8), ("tab_days", u8), ("tab_patrons", u8), ("keep_reserve_weeks", u8), ("keep_loss_weeks", u8), ("keep_sociability", u16), ("keep_guild_loyalty", u16), ("battle_tick_millis", u16)])
  | "LocationId" => some (id16 "LocationId")
  | "EdgeId" => some (id16 "EdgeId")
  | "MonsterId" => some (id16 "MonsterId")
  | "EncounterTableId" => some (id16 "EncounterTableId")
  | "BossId" => some (id16 "BossId")
  | "ItemKindId" => some (id16 "ItemKindId")
  | "VerbId" => some (id16 "VerbId")
  | "QuestId" => some (id16 "QuestId")
  | "SkillId" => some (id16 "SkillId")
  | "FactKindId" => some (id16 "FactKindId")
  | "DeedKindId" => some (id16 "DeedKindId")
  | "IncidentKindId" => some (id16 "IncidentKindId")
  | "ImpressionId" => some (id16 "ImpressionId")
  | "FortuneKindId" => some (id16 "FortuneKindId")
  | "GoalKindId" => some (id16 "GoalKindId")
  | "CareerId" => some (id16 "CareerId")
  | "MethodId" => some (id16 "MethodId")
  | "ConsiderationId" => some (id16 "ConsiderationId")
  | "CurveId" => some (id16 "CurveId")
  | "ChronicleKindId" => some (id16 "ChronicleKindId")
  | "NameId" => some (id16 "NameId")
  | "TraitId" => some (id16 "TraitId")
  | "MemoryKindId" => some (id16 "MemoryKindId")
  | "PatternId" => some (id16 "PatternId")
  | "VendorId" => some (id16 "VendorId")
  | "TavernId" => some (id16 "TavernId")
  | "RelRuleId" => some (id16 "RelRuleId")
  | "DriftRuleId" => some (id16 "DriftRuleId")
  | "StoryletId" => some (id16 "StoryletId")
  | "MomentId" => some (id16 "MomentId")
  | "ConditionId" => some (id16 "ConditionId")
  | "HabitId" => some (id16 "HabitId")
  | "ScaleId" => some (id16 "ScaleId")
  | "BackgroundId" => some (id16 "BackgroundId")
  | "WeaponTypeId" => some (id16 "WeaponTypeId")
  | "ComfortFoodId" => some (id16 "ComfortFoodId")
  | "CastId" => some (id16 "CastId")
  | "WaterId" => some (id16 "WaterId")
  | "GameId" => some (id16 "GameId")
  | "RecipeId" => some (id16 "RecipeId")
  | "ChestId" => some (id16 "ChestId")
  | "TrapId" => some (id16 "TrapId")
  | "RoomId" => some (id16 "RoomId")
  | "DwellingId" => some (id16 "DwellingId")
  | "VistaId" => some (id16 "VistaId")
  | "FeastDayId" => some (id16 "FeastDayId")
  | "ErrandId" => some (id16 "ErrandId")
  | "PastimeId" => some (id16 "PastimeId")
  | "GroupNameId" => some (id16 "GroupNameId")
  | "StressCauseId" => some (id16 "StressCauseId")
  | "NerveEntryId" => some (id16 "NerveEntryId")
  | "CropId" => some (id16 "CropId")
  | "PlotId" => some (id16 "PlotId")
  | "SoilId" => some (id16 "SoilId")
  | _ => none

private def transparentIdNames : List String := [
  "LocationId", "EdgeId", "MonsterId", "EncounterTableId", "BossId", "ItemKindId",
  "VendorId", "QuestId", "SkillId", "FactKindId", "TraitId", "DriftRuleId", "CurveId",
  "ConsiderationId", "CareerId", "GoalKindId", "MethodId", "VerbId", "RelRuleId",
  "MemoryKindId", "ChronicleKindId", "DeedKindId", "IncidentKindId", "ImpressionId",
  "FortuneKindId", "StoryletId", "NameId", "ConditionId", "HabitId", "ScaleId",
  "BackgroundId", "WeaponTypeId", "CastId", "ComfortFoodId", "WaterId", "GameId",
  "RecipeId", "ChestId", "TrapId", "RoomId", "DwellingId", "VistaId", "FeastDayId",
  "ErrandId", "PastimeId", "GroupNameId", "StressCauseId", "NerveEntryId", "CropId",
  "PlotId", "SoilId", "TavernId", "MomentId"
]

private def resolveShape (name : String) : Option Shape :=
  if transparentIdNames.contains name then some u16
  else if name == "Permille" then some (.boundedUnsigned 16 1000)
  else if name == "Signed" then some (.boundedSigned 16 (-1000) 1000)
  else if name == "NonZeroU16" then some (.nonzeroUnsigned 16)
  else if name == "Curve" then some .curve
  else schemaDefsA name <|> schemaDefsB name <|> schemaSupport name

private def rootShape : Shape := .record "Content" contentFields

mutual
  private partial def referencedNames : Shape → List String
    | .unsigned _ | .signed _ | .boundedUnsigned _ _ | .boundedSigned _ _ _ |
        .nonzeroUnsigned _ | .curve | .boolean | .text => []
    | .array _ element | .option element | .vector element | .newtype _ element =>
      referencedNames element
    | .tuple elements => elements.flatMap referencedNames
    | .record _ fields => fields.flatMap (fun (_, shape) => referencedNames shape)
    | .enumeration _ variants =>
      variants.flatMap fun
        | .mk _ .unit => []
        | .mk _ (.newtype shape) => referencedNames shape
        | .mk _ (.tuple shapes) => shapes.flatMap referencedNames
        | .mk _ (.record fields) => fields.flatMap (fun (_, shape) => referencedNames shape)
    | .ref name => [name]
end

private partial def allNamesResolve (pending seen : List String) : Bool :=
  match pending with
  | [] => true
  | name :: rest =>
    if seen.contains name then allNamesResolve rest seen
    else
      match resolveShape name with
      | some shape => allNamesResolve (referencedNames shape ++ rest) (name :: seen)
      | none => false

#guard allNamesResolve (referencedNames rootShape) []

private def maximumFor (limits : Decode.Limits) : Decode.LimitKind → Nat
  | .containerItems => limits.container
  | .totalItems => limits.total
  | .stringBytes => limits.strings
  | .depth => limits.depth

private def charge (event : Decode.Ev) : Parser Unit := do
  let state ← get
  match Decode.step state.limits state.budget event with
  | .ok budget => set { state with budget }
  | .error kind => throw (.limit kind (maximumFor state.limits kind))

private def withCall (parser : Parser α) : Parser α := do
  charge .enter
  let value ← parser
  charge .leave
  pure value

private def withContainer (parser : Parser α) : Parser α := do
  charge .open_
  let value ← parser
  charge .close
  pure value

private def rawByte : Parser Nat := do
  let state ← get
  if state.position ≥ state.bytes.size then throw .decode
  let value := (state.bytes.get! state.position).toNat
  set { state with position := state.position + 1 }
  pure value

private def rawVarint (bits : Nat) : Parser Nat := do
  let state ← get
  match Pack.varint state.bytes state.position bits with
  | none => throw .decode
  | some (value, next) =>
    set { state with position := next }
    pure value

private partial def readMany (parser : Parser α) : Nat → List α → Parser (List α)
  | 0, values => pure values.reverse
  | remaining + 1, values => do
    charge .item
    let value ← parser
    readMany parser remaining (value :: values)

private def signedValue (value : Nat) : Int :=
  let magnitude := value / 2
  if value % 2 = 0 then Int.ofNat magnitude else -(Int.ofNat magnitude) - 1

private def signedByteValue (value : Nat) : Int :=
  if value < 128 then Int.ofNat value else Int.ofNat value - 256

private def integerValue : Value → Option Int
  | .unsigned _ value => some (Int.ofNat value)
  | .signed _ value => some value
  | _ => none

private def curvePoint : Value → Option (Int × Int)
  | .tuple [x, y] => do
    let x ← integerValue x
    let y ← integerValue y
    pure (x, y)
  | _ => none

private def curvePointsValid : List (Int × Int) → Bool
  | [] | [_] => true
  | (x₀, y₀) :: ((x₁, y₁) :: rest) =>
    let span := x₁ - x₀
    let rise := y₁ - y₀
    let product := rise * (span - 1)
    let minimum := -(Int.ofNat (2 ^ 63))
    let maximum := Int.ofNat (2 ^ 63) - 1
    decide (span > 0 ∧ minimum ≤ product ∧ product ≤ maximum) &&
      curvePointsValid ((x₁, y₁) :: rest)

private def curveValueValid : Value → Bool
  | .record "Curve" fields =>
    match fields.find? (fun (name, _) => name == "points"),
        fields.find? (fun (name, _) => name == "len") with
    | some (_, .array encoded), some (_, .unsigned 8 length) =>
      if length < 2 then false
      else if length > 8 then false
      else
        match encoded.mapM curvePoint with
        | some points => curvePointsValid (points.take length)
        | none => false
    | _, _ => false
  | _ => false

private def rawScalar (bits : Nat) : Parser Value := do
  let value ← if bits = 8 then rawByte else rawVarint bits
  if bits = 8 then pure (.unsigned bits value)
  else pure (.unsigned bits value)

private partial def readShape (resolve : String → Option Shape) (shape : Shape) : Parser Value := do
  match shape with
  | .ref name =>
    match resolve name with
    | some target => readShape resolve target
    | none => throw .decode
  | _ => withCall do
    match shape with
    | .unsigned bits => rawScalar bits
    | .signed bits =>
      let value ← if bits = 8 then rawByte else rawVarint bits
      pure (.signed bits (if bits = 8 then signedByteValue value else signedValue value))
    | .boundedUnsigned bits maximum => do
      let value ← if bits = 8 then rawByte else rawVarint bits
      if value > maximum then throw .decode
      pure (.unsigned bits value)
    | .boundedSigned bits minimum maximum => do
      let encoded ← if bits = 8 then rawByte else rawVarint bits
      let value := if bits = 8 then signedByteValue encoded else signedValue encoded
      if value < minimum || value > maximum then throw .decode
      pure (.signed bits value)
    | .nonzeroUnsigned bits => do
      let value ← if bits = 8 then rawByte else rawVarint bits
      if value = 0 then throw .decode
      pure (.unsigned bits value)
    | .curve => withContainer do
      let fields ← readFieldList resolve [
        ("points", .array 8 (tup [.signed 32, .signed 32])), ("len", u8)
      ]
      let value := .record "Curve" fields
      if curveValueValid value then pure value else throw .decode
    | .boolean =>
      match ← rawByte with
      | 0 => pure (.boolean false)
      | 1 => pure (.boolean true)
      | _ => throw .decode
    | .text => do
      let state ← get
      match Pack.string state.bytes state.position with
      | none => throw .decode
      | some (length, start, next) =>
        let some value := String.fromUTF8? (state.bytes.extract start next) | throw .decode
        set { state with position := next }
        charge (.bytes length)
        pure (.text value)
    | .array length element => withContainer do
      let values ← readMany (readShape resolve element) length []
      pure (.array values)
    | .option element =>
      match ← rawByte with
      | 0 => pure (.option none)
      | 1 => pure (.option (some (← readShape resolve element)))
      | _ => throw .decode
    | .vector element => do
      let length ← rawVarint 64
      charge .open_
      let values ← readMany (readShape resolve element) length []
      charge .close
      pure (.vector values)
    | .tuple elements => withContainer do
      let values ← readShapeList resolve elements
      pure (.tuple values)
    | .record name fields => withContainer do
      let values ← readFieldList resolve fields
      pure (.record name values)
    | .enumeration name variants => do
      let tag ← rawVarint 32
      let tag ← withCall (pure tag)
      match variants[tag]? with
      | none => throw .decode
      | some (.mk variant payload) =>
        let value ← readPayload resolve variant payload
        pure (.enumeration name tag variant value)
    | .newtype name inner =>
      pure (.newtype name (← readShape resolve inner))
    | .ref _ => throw .decode

where
  readShapeList (resolve : String → Option Shape) : List Shape → Parser (List Value)
    | [] => pure []
    | shape :: rest => do
      charge .item
      let value ← readShape resolve shape
      return value :: (← readShapeList resolve rest)
  readFieldList (resolve : String → Option Shape) : List (String × Shape) → Parser (List (String × Value))
    | [] => pure []
    | (name, shape) :: rest => do
      charge .item
      let value ← readShape resolve shape
      return (name, value) :: (← readFieldList resolve rest)
  readPayload (resolve : String → Option Shape) (variant : String) : Payload → Parser Value
    | .unit => pure (.tuple [])
    | .newtype shape => readShape resolve shape
    | .tuple shapes => do
      charge .open_
      let values ← readShapeList resolve shapes
      charge .close
      pure (.tuple values)
    | .record fields => do
      charge .open_
      let values ← readFieldList resolve fields
      charge .close
      pure (.record variant values)

private def contentEmbeddedFormat : Value → Option Nat
  | .record "Content" fields => do
    let (_, .record "PackMeta" metadata) ← fields.find? (fun (name, _) => name == "meta") | none
    let (_, .unsigned 32 format) ← metadata.find? (fun (name, _) => name == "format") | none
    pure format
  | _ => none

private def readBody (body : ByteArray) (limits : Decode.Limits) (initial : Decode.St) : Except ReadError View := do
  let cursor : Cursor := {
    bytes := body
    position := 0
    limits := limits
    budget := initial
  }
  let (content, final) ← (readShape resolveShape rootShape).run cursor
  if final.position != body.size then
    throw (.trailing (body.size - final.position))
  if final.budget.depth != 0 || !final.budget.counts.isEmpty then
    throw .decode
  match contentEmbeddedFormat content with
  | some format =>
    if format != Role.format .world then throw (.embeddedFormat format)
    else pure { content, budget := final.budget }
  | none => throw .decode

private def worldHeader (bytes : ByteArray) : Except ReadError Nat := do
  if bytes.size < 4 || bytes.extract 0 4 != "A2PK".toUTF8 then
    throw .notAPack
  if bytes.size < 8 then throw .notAPack
  let format := (bytes.get! 4).toNat + 256 * (bytes.get! 5).toNat +
    65536 * (bytes.get! 6).toNat + 16777216 * (bytes.get! 7).toNat
  if format != Role.format .world then throw (.unsupportedFormat format)
  pure 8

/-- Read one complete WorldPack85 body with the caller's shared bounded-decode budget. -/
def read (bytes : ByteArray) (limits : Decode.Limits) (initial : Decode.St) : Except ReadError View := do
  let bodyStart ← worldHeader bytes
  if initial.depth != 0 || !initial.counts.isEmpty || initial.total > limits.total ||
      initial.strings > limits.strings then
    throw .invalidBudget
  readBody (bytes.extract bodyStart bytes.size) limits initial

end Aincrad.Content.WorldPackReader

