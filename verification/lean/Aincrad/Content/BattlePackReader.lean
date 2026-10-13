import Aincrad.Content.Decode
import Aincrad.Content.Json
import Aincrad.Content.Pack

/-!
The frozen BattlePack format-17 reader. It decodes the entire postcard value and
projects every field to the corresponding serde_json value. The projection is data,
not a runtime-valid pack; execution still requires the Rust pack-set validator.
-/

namespace Aincrad.Content.BattlePackReader

open Aincrad.Content
open Aincrad.Content.Json

private def frozenMagic : ByteArray := "A2BP".toUTF8
private def frozenFormat : Nat := 17
private def frozenHeaderLen : Nat := 8

#guard Pack.magic .battle == "A2BP"
#guard Role.format .battle == frozenFormat
#guard Pack.headerLen .battle == frozenHeaderLen

inductive ReadError where
  | magic
  | format (found expected : Nat)
  | decode
  | trailing (remaining : Nat)
  | limit (kind : Decode.LimitKind) (maximum : Nat)
  | invalidBudget
  deriving BEq, DecidableEq, Repr

structure View where
  pack : JV
  budget : Decode.St
  deriving Repr

private structure Cursor where
  bytes : ByteArray
  position : Nat
  limits : Decode.Limits
  budget : Decode.St

private abbrev Parser (α : Type) := StateT Cursor (Except ReadError) α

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

private def withContainer (parser : Parser α) : Parser α := withCall do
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

private def u8 : Parser JV := withCall do return .int (← rawByte)
private def u16 : Parser JV := withCall do return .int (← rawVarint 16)
private def u32 : Parser JV := withCall do return .int (← rawVarint 32)
private def u64 : Parser JV := withCall do return .int (← rawVarint 64)

private def signed (bits : Nat) : Parser JV := withCall do
  let encoded ← rawVarint bits
  let value : Int := if encoded % 2 == 0 then Int.ofNat (encoded / 2)
    else -(Int.ofNat (encoded / 2 + 1))
  return .int value

private def i8 : Parser JV := withCall do
  let encoded ← rawByte
  let value : Int := if encoded < 128 then Int.ofNat encoded else Int.ofNat encoded - 256
  return .int value
private def i32 : Parser JV := signed 32

private def boolean : Parser JV := withCall do
  match ← rawByte with
  | 0 => return .bool false
  | 1 => return .bool true
  | _ => throw .decode

private def text : Parser JV := withCall do
  let state ← get
  match Pack.string state.bytes state.position with
  | none => throw .decode
  | some (length, start, next) =>
    let some value := String.fromUTF8? (state.bytes.extract start next) | throw .decode
    set { state with position := next }
    charge (.bytes length)
    return .str value

private def option (value : Parser JV) : Parser JV := withCall do
  match ← rawByte with
  | 0 => return .null
  | 1 => value
  | _ => throw .decode

private partial def readElements (element : Parser JV) : Nat → Array JV → Parser (Array JV)
  | 0, values => pure values
  | remaining + 1, values => do
    charge .item
    let value ← element
    readElements element remaining (values.push value)

private def vector (element : Parser JV) : Parser JV := withCall do
  let count ← rawVarint 64
  charge .open_
  let values ← readElements element count #[]
  charge .close
  return .arr values.toList

private partial def readFixed (element : Parser JV) : Nat → Array JV → Parser (Array JV)
  | 0, values => pure values
  | remaining + 1, values => do
    charge .item
    let value ← element
    readFixed element remaining (values.push value)

private def fixedArray (count : Nat) (element : Parser JV) : Parser JV := withContainer do
  let values ← readFixed element count #[]
  return .arr values.toList

private def fields (values : Array (String × Parser JV)) : Parser JV := do
  let mut members := #[]
  for (name, parser) in values do
    charge .item
    let value ← parser
    members := members.push (name, value)
  return .obj members.toList

private def record (values : Array (String × Parser JV)) : Parser JV :=
  withContainer (fields values)

private def tupleFields (values : Array (Parser JV)) : Parser JV := do
  let mut items := #[]
  for parser in values do
    charge .item
    items := items.push (← parser)
  return .arr items.toList

private def tuple (values : Array (Parser JV)) : Parser JV :=
  withContainer (tupleFields values)

private def pair (first second : Parser JV) : Parser JV :=
  tuple #[first, second]

private def triple (first second third : Parser JV) : Parser JV :=
  tuple #[first, second, third]

private def field (name : String) (parser : Parser JV) : String × Parser JV := (name, parser)

private def enumIndex : Parser Nat := do
  let tag ← rawVarint 32
  let _ ← withCall (pure tag)
  pure tag

private def unitValue (name : String) : Parser JV := pure (.str name)

private def newtypeValue (name : String) (parser : Parser JV) : Parser JV := do
  return .obj [(name, ← parser)]

private def tupleValue (name : String) (parsers : Array (Parser JV)) : Parser JV := do
  charge .open_
  let value ← tupleFields parsers
  charge .close
  return .obj [(name, value)]

private def structValue (name : String) (members : Array (String × Parser JV)) : Parser JV := do
  charge .open_
  let value ← fields members
  charge .close
  return .obj [(name, value)]

private def enumUnit (variants : Array String) : Parser JV := withCall do
  let tag ← enumIndex
  match variants[tag]? with
  | some name => return .str name
  | none => throw .decode

private def enumNewtype (variants : Array (String × Parser JV)) : Parser JV := withCall do
  let tag ← enumIndex
  match variants[tag]? with
  | some (name, parser) =>
    let value ← parser
    return .obj [(name, value)]
  | none => throw .decode

private def enumTuple (variants : Array (String × Array (Parser JV))) : Parser JV := withCall do
  let tag ← enumIndex
  match variants[tag]? with
  | some (name, parsers) =>
    charge .open_
    let value ← tupleFields parsers
    charge .close
    return .obj [(name, value)]
  | none => throw .decode

private def enumStruct (variants : Array (String × Array (String × Parser JV))) : Parser JV := withCall do
  let tag ← enumIndex
  match variants[tag]? with
  | some (name, members) =>
    charge .open_
    let value ← fields members
    charge .close
    return .obj [(name, value)]
  | none => throw .decode

/-! Transparent identifiers retain their wire width; the field parser names the ID kind. -/

private def attributeId := u8
private def capacityId := u8
private def statId := u8
private def gaugeId := u8
private def channelId := u8
private def bodyPlanId := u16
private def partId := u8
private def woundId := u8
private def prostheticId := u8
private def equipSlot := u8
private def familyId := u8
private def equipmentId := u16
private def abilityId := u16
private def statusId := u16
private def stanceId := u8
private def cueId := u16
private def factKey := u16
private def doctrineId := u16
private def speciesId := u16
private def workProfileId := u16
private def tagId := u16
private def zoneId := u8
private def specNodeId := u16

private def readBattlePhysics : Parser JV := record #[
  field "narrow_melee_capacity" u8,
  field "armor_worn_protection_floor" u16,
  field "flee_fleet_weight" u16,
  field "pressed_stress_vitality_below" u16,
  field "wounded_integrity_estimate" u16,
  field "crippled_integrity_estimate" u16
]

private def readDoctrineScoring : Parser JV := record #[
  field "heartened_damage_startup_weight" i32,
  field "tide_damage_startup_weight" i32,
  field "tide_defense_weight" i32,
  field "fallen_target_damage" i32,
  field "active_target_damage" i32,
  field "injured_target_damage_bonus" i32,
  field "exposed_target_damage_bonus" i32,
  field "focused_companion_damage_bonus" i32,
  field "focused_companion_cap" u8,
  field "engaged_target_damage_bonus" i32,
  field "ordered_focus_damage_bonus" i32,
  field "threat_damage_bonus" i32,
  field "threat_damage_cap" u8,
  field "guarded_target_damage_penalty" i32,
  field "active_target_control" i32,
  field "incoming_threat_defense" i32,
  field "unthreatened_defense" i32,
  field "defense_injury_share" u16,
  field "healing_injury_weight" i32,
  field "downed_ally_treatment" i32,
  field "standing_ally_treatment" i32,
  field "engaged_mobility" i32,
  field "unengaged_mobility" i32,
  field "broken_morale_escape" i32,
  field "escape_injury_share" u16,
  field "ordered_retreat_escape_bonus" i32,
  field "active_ally_support" i32,
  field "unsteady_ally_speech" i32,
  field "steady_ally_speech" i32,
  field "idle_work" i32,
  field "cautious_defense_baseline" u16,
  field "low_resource_cost_multiple" u16,
  field "low_resource_utility_share" u16
]

private def readRules : Parser JV := record #[
  field "guild_scouts_watch" i32,
  field "guild_cover_share" i32,
  field "guild_rescue_upkeeps" u16,
  field "guild_discipline_strain_share" i32,
  field "guild_abandon_strain" i32,
  field "tempo_bond_share" i32,
  field "tempo_switch_delay" u32,
  field "tempo_switch_history_ticks" u32,
  field "tempo_switch_history_cap" u32,
  field "nerve_ticks_per_minute" u32,
  field "nerve_freeze_ticks" u32,
  field "nerve_berserk_ticks" u32,
  field "nerve_deed_ease" i32,
  field "nerve_held_ease" i32,
  field "nerve_pressed_strain" i32,
  field "nerve_routed_strain" i32,
  field "nerve_terrible_strain" i32,
  field "nerve_win_ease_share" i32,
  field "nerve_comeback_ease_share" i32,
  field "nerve_dreadful_strain" i32,
  field "nerve_dreadful_unknown_share" i32,
  field "tempo_heartened_retreat_share" i32,
  field "tempo_first_ticks" i32,
  field "tempo_experience_delay" i32,
  field "tempo_open_distance" i32,
  field "tempo_wooded_distance" i32,
  field "tempo_close_distance" i32,
  field "tempo_tide_pressing" i32,
  field "tempo_tide_surging" i32,
  field "tempo_fallen_leader_share" i32,
  field "tempo_fatigue_watch" i32,
  field "tempo_stress_watch" i32,
  field "tempo_surprise_stress" i32,
  field "tempo_heartened_stress" i32,
  field "tempo_winded_share" i32,
  field "tempo_hunting_watch" i32,
  field "tempo_arrayed_watch" i32,
  field "tempo_occupied_watch" i32,
  field "tempo_roused_watch" i32,
  field "tempo_waiting_stealth" i32,
  field "tempo_party_noise" i32,
  field "tempo_ground_obscurity" i32,
  field "tempo_soft_toll" i32,
  field "tempo_broken_flee" i32,
  field "tempo_high_guard" i32,
  field "tempo_notice_drop" i32,
  field "tempo_notice_ambush" i32,
  field "tempo_notice_blunder" i32,
  field "tempo_notice_spread" i32,
  field "tempo_surprise_ticks" i32,
  field "tempo_surprise_morale" i32,
  field "tempo_first_blood" i32,
  field "tempo_first_blood_personal_share" i32,
  field "tempo_telling_deed" i32,
  field "tempo_fell_deed" i32,
  field "tempo_part_deed" i32,
  field "tempo_guard_deed" i32,
  field "tempo_rescue_deed" i32,
  field "tempo_telling_share" i32,
  field "tempo_tide_step" i32,
  field "tempo_tide_bound" i32,
  field "tempo_tide_settle" i32,
  field "tempo_tide_drift" i32,
  field "tempo_heartened_share" i32,
  field "tempo_exultant_share" i32,
  field "tempo_second_wind_share" i32,
  field "tempo_cornered_share" i32,
  field "tempo_leader_deed_share" i32,
  field "tempo_underdog_deed_share" i32,
  field "tempo_favourite_deed_share" i32,
  field "tempo_witness_watch" i32,
  field "tempo_company_deed_share" i32,
  field "tempo_company_deed_cap" i32,
  field "tempo_company_momentum" i32,
  field "tempo_first_quickness" i32,
  field "tempo_first_weight" i32,
  field "tempo_surprise_knowledge_share" i32,
  field "upkeep_ticks" u32,
  field "rate_min" i32,
  field "rate_max" i32,
  field "recovery_floor" u32,
  field "weapon_wear" i32,
  field "worn_power" i32,
  field "read_evasion" i32,
  field "misread_evasion" i32,
  field "read_slack" u32,
  field "read_lead" u32,
  field "pattern_read" i32,
  field "pattern_cap" i32,
  field "pattern_habit" u32,
  field "resist_share" i32,
  field "resist_gain" u8,
  field "tempo_credits" boolean,
  field "margin_spread" i32,
  field "graze_band" i32,
  field "crit_margin" i32,
  field "graze_damage" i32,
  field "crit_coverage" i32,
  field "open_crit_shift" i32,
  field "evasion_startup" i32,
  field "evasion_recovery" i32,
  field "aim_focus" i32,
  field "aim_penalty" i32,
  field "capacity_wounded" i32,
  field "capacity_crippled" i32,
  field "debt_ticks" i32,
  field "health_bands" u8,
  field "shock_per_damage" i32,
  field "poise_reset" i32,
  field "downed_upkeeps" u16,
  field "read_thresholds" (vector i32),
  field "flee_edge" i32,
  field "known_confidence" u8,
  field "opening_ticks" u32,
  field "morale_ally_fell" i32,
  field "morale_leader_fell" i32,
  field "morale_ally_fled" i32,
  field "morale_hurt" i32,
  field "momentum_gain" i32,
  field "momentum_loss" i32,
  field "rage_hurt" i32,
  field "rage_ally_fell" i32,
  field "stress_hurt" i32,
  field "stress_ally_fell" i32,
  field "precise_depth" i32,
  field "signature_gain" u8,
  field "signature_read" i32,
  field "unread_eta" u32,
  field "threshold_slack" i32,
  field "collision_poise" i32,
  field "threat_step" i32
]

private def readRetainWeights : Parser JV := record #[
  field "death" u32,
  field "maimed" u32,
  field "raid" u32,
  field "social" u32
]

private def readBossPhase : Parser JV := record #[
  field "draw" (option equipmentId),
  field "below" i32,
  field "doctrine" doctrineId,
  field "adds" u16,
  field "adds_per" u16,
  field "status" (option statusId)
]

private def readBossBridge : Parser JV := record #[
  field "mirrors" text,
  field "species" speciesId,
  field "sentinel" (option speciesId),
  field "phases" (vector readBossPhase),
  field "patterns" (vector (pair text tagId)),
  field "drops" (vector (pair tagId text))
]

private def readBridge : Parser JV := record #[
  field "player_species" speciesId,
  field "player_doctrine" doctrineId,
  field "attributes" (vector (triple attributeId i32 i32)),
  field "proficiency" i32,
  field "searching" (option (pair attributeId i32)),
  field "use_gain" i32,
  field "flee_share" i32,
  field "fatigue_stamina" i32,
  field "wear" i32,
  field "stress_fade" i32,
  field "untreated_heal" i32,
  field "convalesce" i32,
  field "convalesce_stress" i32,
  field "stress_shaken" i32,
  field "shaken_retreat" i32,
  field "repair_base" i32,
  field "repair_skill" i32,
  field "repair_npc" i32,
  field "loot_claim" i32,
  field "retained_fights" u16,
  field "retain" readRetainWeights,
  field "bosses" (vector readBossBridge)
]

private def readCore : Parser JV := record #[
  field "guild_standards" (fixedArray 8 (option tagId)),
  field "dreadful" (option tagId),
  field "inspired_resolve" (option statusId),
  field "experience" (option attributeId),
  field "ground" (fixedArray 5 (option u8)),
  field "surprised" (option statusId),
  field "heartened" (option statusId),
  field "exultant" (option statusId),
  field "cornered" (option statusId),
  field "vitality" gaugeId,
  field "blood" (option gaugeId),
  field "stamina" (option gaugeId),
  field "shock" (option gaugeId),
  field "poise" (option gaugeId),
  field "morale" (option gaugeId),
  field "momentum" (option gaugeId),
  field "barrier" (option gaugeId),
  field "control" (option gaugeId),
  field "rage" (option gaugeId),
  field "stress" (option gaugeId),
  field "rate" statId,
  field "accuracy" (option statId),
  field "evasion" (option statId),
  field "guard" (option statId),
  field "power" (option statId),
  field "perception" (option statId),
  field "resolve" (option statId),
  field "leadership" (option statId),
  field "resists" (option factKey),
  field "fleet" (option statId),
  field "frame" (option statId),
  field "wait" abilityId,
  field "flee" (option abilityId),
  field "surrender" (option abilityId),
  field "tag_vital" (option tagId),
  field "tag_limb" (option tagId),
  field "tag_head" (option tagId),
  field "tag_bleeding" (option tagId),
  field "staggered" (option statusId),
  field "downed" (option statusId),
  field "shaken" (option statusId),
  field "broken" (option statusId),
  field "disarmed" (option statusId),
  field "stabilized" (option statusId),
  field "grip" (option capacityId),
  field "mobility" (option capacityId),
  field "signature" (option factKey),
  field "defeat" (option factKey)
]

private def readStatSource : Parser JV := enumNewtype #[
  ("Attribute", attributeId),
  ("Stat", statId)
]

private def readModKind : Parser JV := enumUnit #["Flat", "Stage", "Permille"]

private def readModifier : Parser JV := record #[
  field "stat" statId,
  field "kind" readModKind,
  field "amount" i32,
  field "category" u16,
  field "per_stack" boolean
]

private def readStatTerm : Parser JV := record #[
  field "source" readStatSource,
  field "permille" i32
]

private def readStatDef : Parser JV := record #[
  field "name" text,
  field "base" i32,
  field "terms" (vector readStatTerm),
  field "scale_by" (vector capacityId),
  field "min" i32,
  field "max" i32,
  field "stage_step" i32,
  field "stage_cap" i8
]

private def readVisibility : Parser JV := enumUnit #["Banded", "Hidden"]

private def readGaugeThreshold : Parser JV := record #[
  field "share" i32,
  field "below" boolean,
  field "status" statusId
]

private def readGaugeDef : Parser JV := record #[
  field "name" text,
  field "max_base" i32,
  field "max_stat" (option statId),
  field "start" i32,
  field "regen" i32,
  field "regen_stat" (option statId),
  field "rest" i32,
  field "visibility" readVisibility,
  field "persistent" boolean,
  field "thresholds" (vector readGaugeThreshold)
]

private def readBodySide : Parser JV := enumUnit #["Center", "Left", "Right"]

private def readCapacityShare : Parser JV := pair capacityId i32

private def readPartDef : Parser JV := record #[
  field "inherit_protection" boolean,
  field "tissues" (vector tagId),
  field "survival" (option tagId),
  field "height" u8,
  field "name" text,
  field "name_tag" tagId,
  field "parent" (option partId),
  field "weight" u16,
  field "integrity" i32,
  field "tags" (vector tagId),
  field "severable" boolean,
  field "vital_share" i32,
  field "capacities" (vector readCapacityShare),
  field "slots" (vector equipSlot),
  field "side" readBodySide,
  field "source" (option u8)
]

private def readBodyPlanDef : Parser JV := record #[
  field "name" text,
  field "parts" (vector readPartDef),
  field "wounded_at" i32,
  field "crippled_at" i32,
  field "capacity_full" (vector i32),
  field "engage" u8,
  field "stump_bleed" i32,
  field "stump_treat" (option tagId)
]

private def readWoundDef : Parser JV := record #[
  field "tissues" (vector tagId),
  field "impairs" (vector capacityId),
  field "destroys" boolean,
  field "name" text,
  field "channels" (vector channelId),
  field "depth_min" i32,
  field "depth_max" i32,
  field "part_tags" (vector tagId),
  field "severity" u8,
  field "bleed" i32,
  field "clots" u16,
  field "penalty" i32,
  field "shock" i32,
  field "permanent" boolean,
  field "heal_days" u16,
  field "needs_treatment" boolean,
  field "treat_tags" (vector tagId),
  field "weight" u16,
  field "cripples" boolean
]

private def readProstheticDef : Parser JV := record #[
  field "name" text,
  field "part_tags" (vector tagId),
  field "capacities" (vector readCapacityShare),
  field "integrity" i32,
  field "mirrors" (option text)
]

private def readFamilyDef : Parser JV := record #[
  field "name" text,
  field "abilities" (vector abilityId)
]

private def readEquipKind : Parser JV := enumNewtype #[
  ("Weapon", record #[
    field "family" familyId,
    field "power" i32,
    field "channel" channelId,
    field "penetration" i32,
    field "reach" u8,
    field "hands" u8,
    field "block" i32
  ]),
  ("Armor", record #[
    field "occludes" (vector tagId),
    field "covers" (vector (pair tagId i32)),
    field "protection" (vector (pair channelId i32)),
    field "layer" u8
  ])
]

private def readEquipmentDef : Parser JV := record #[
  field "name" text,
  field "slot" equipSlot,
  field "kind" readEquipKind,
  field "integrity" i32,
  field "encumbrance" i32,
  field "abilities" (vector abilityId),
  field "modifiers" (vector readModifier),
  field "tags" (vector tagId),
  field "natural" boolean,
  field "mirrors" (option text)
]

private def readItemDef : Parser JV := record #[
  field "name" text,
  field "ability" abilityId,
  field "mirrors" (option text)
]

private def readMoment : Parser JV := enumUnit #[
  "HitTaken", "HitDealt", "Missed", "Guarded", "Acted", "Wounded", "AllyFell", "BattleStart"
]

private def readOp : Parser JV := enumUnit #["Lt", "Le", "Eq", "Ge", "Gt"]

mutual
private partial def readQuantity : Parser JV := withCall do
  let tag ← enumIndex
  match tag with
  | 0 => newtypeValue "Const" i32
  | 1 => newtypeValue "Stat" statId
  | 2 => newtypeValue "Gauge" gaugeId
  | 3 => newtypeValue "GaugeShare" gaugeId
  | 4 => newtypeValue "StatusStacks" statusId
  | 5 => newtypeValue "PartCondition" tagId
  | 6 => newtypeValue "PartIntegrityShare" tagId
  | 7 => newtypeValue "Capacity" capacityId
  | 8 => newtypeValue "Count" readSelector
  | 9 => newtypeValue "TicksSince" readMoment
  | 10 => newtypeValue "KnownConfidence" factKey
  | 11 => unitValue "ThreatEta"
  | 12 => newtypeValue "OfActor" readQuantity
  | 13 => unitValue "Proficiency"
  | 14 => unitValue "RetreatThreshold"
  | 15 => unitValue "PotionThreshold"
  | 16 => unitValue "Threat"
  | 17 => unitValue "Distance"
  | 18 => unitValue "ThreatRead"
  | 19 => unitValue "WatchedRead"
  | 20 => unitValue "Tide"
  | _ => throw .decode

private partial def readPredicate : Parser JV := withCall do
  let tag ← enumIndex
  match tag with
  | 0 => unitValue "True"
  | 1 => tupleValue "Cmp" #[readQuantity, readOp, readQuantity]
  | 2 => newtypeValue "HasTag" tagId
  | 3 => newtypeValue "Not" readPredicate
  | 4 => newtypeValue "And" (vector readPredicate)
  | 5 => newtypeValue "Or" (vector readPredicate)
  | 6 => newtypeValue "Known" factKey
  | 7 => newtypeValue "Exposed" (option tagId)
  | 8 => newtypeValue "InRange" u8
  | 9 => newtypeValue "AbilityReady" abilityId
  | 10 => newtypeValue "Opening" u8
  | 11 => tupleValue "Believes" #[factKey, i32]
  | 12 => newtypeValue "Expects" tagId
  | 13 => unitValue "Leads"
  | 14 => unitValue "AllyShaken"
  | 15 => unitValue "AwaitingSwitch"
  | 16 => unitValue "SwitchOpening"
  | _ => throw .decode

private partial def readSelector : Parser JV := withCall do
  let tag ← enumIndex
  match tag with
  | 0 => unitValue "Own"
  | 1 => unitValue "Ally"
  | 2 => unitValue "Enemy"
  | 3 => unitValue "Allies"
  | 4 => unitValue "Enemies"
  | 5 => newtypeValue "Lowest" readQuantity
  | 6 => newtypeValue "Highest" readQuantity
  | 7 => unitValue "Nearest"
  | 8 => newtypeValue "Part" (option tagId)
  | 9 => newtypeValue "Row" u8
  | 10 => newtypeValue "Lane" u8
  | 11 => newtypeValue "Cone" u8
  | 12 => unitValue "Line"
  | 13 => newtypeValue "Chain" u8
  | 14 => newtypeValue "Zone" zoneId
  | _ => throw .decode
end

private def readChannelDef : Parser JV := record #[
  field "name" text,
  field "ablation" i32,
  field "transfer" i32,
  field "poise" i32,
  field "sever_at" i32,
  field "shock" i32,
  field "elemental" boolean
]

private def readWorkKind : Parser JV := enumUnit #["Cooking", "Line", "Stalk"]

private def readWorkPhase : Parser JV := record #[
  field "name" text,
  field "ability" abilityId,
  field "response" abilityId,
  field "cue" cueId,
  field "mishap" statusId
]

private def readWorkProfile : Parser JV := record #[
  field "name" text,
  field "kind" readWorkKind,
  field "title" text,
  field "worker" speciesId,
  field "challenge" speciesId,
  field "phases" (vector readWorkPhase),
  field "quality" gaugeId,
  field "grades" (vector i32),
  field "finish_ticks" u32,
  field "read_attribute" attributeId,
  field "read_base" i32,
  field "read_skill" i32,
  field "trained_at" u16,
  field "recipes" (vector text),
  field "fish" (option text),
  field "default" boolean,
  field "game" (vector text)
]

private def readTargetKind : Parser JV := enumUnit #["Enemy", "Ally", "Own", "Zone"]
private def readIntentKind : Parser JV := enumUnit #[
  "Damage", "Control", "Defense", "Heal", "Treat", "Mobility", "Escape", "Support", "Speech", "Idle", "Work"
]

private def readDelivery : Parser JV := withCall do
  let tag ← enumIndex
  match tag with
  | 0 => unitValue "Contact"
  | 1 => structValue "Projectile" #[field "travel_ticks" u32]
  | 2 => structValue "Sustained" #[field "interval_ticks" u32]
  | _ => throw .decode

private def readStatusScope : Parser JV := enumUnit #["Body", "Contact"]

private def readTelegraph : Parser JV := record #[
  field "at" u32,
  field "cue" cueId,
  field "specificity" u8
]

private def readInterrupt : Parser JV := record #[
  field "by_stagger" boolean,
  field "by_damage" boolean,
  field "refund" boolean
]

private def readTriggerKind : Parser JV := enumUnit #[
  "Attacked", "AllyAttacked", "LeavesReach", "ActionBegun", "HitTaken", "HitDealt",
  "PartLost", "Kill", "AllyDown", "Applied", "Expired", "Parried"
]

private def readReaction : Parser JV := record #[
  field "on" readTriggerKind,
  field "tag" (option tagId),
  field "delay" u32
]

private def readWho : Parser JV := enumUnit #["Target", "Actor"]

private def readPower : Parser JV := withCall do
  let tag ← enumIndex
  match tag with
  | 0 => unitValue "Weapon"
  | 1 => newtypeValue "Fixed" i32
  | _ => throw .decode

private def readMoveDir : Parser JV := enumUnit #["Toward", "Away"]
private def readLeave : Parser JV := enumUnit #["Flee", "Surrender"]

mutual
private partial def readDamageSpec : Parser JV := record #[
  field "guard_damage" i32,
  field "local_tags" (vector tagId),
  field "local_tissues" (vector tagId),
  field "on_contact" (vector readEffect),
  field "on_guard" (vector readEffect),
  field "power" readPower,
  field "scale" i32,
  field "channel" (option channelId),
  field "accuracy" i32,
  field "penetration" i32,
  field "unavoidable" boolean,
  field "on_hit" (vector readEffect)
]

private partial def readEffect : Parser JV := withCall do
  let tag ← enumIndex
  match tag with
  | 0 => structValue "Strain" #[field "amount" i32, field "who" readWho]
  | 1 => structValue "Ease" #[field "amount" i32, field "who" readWho]
  | 2 => unitValue "Switch"
  | 3 => structValue "Cover" #[field "ticks" u32]
  | 4 => newtypeValue "Damage" readDamageSpec
  | 5 => structValue "Gauge" #[
      field "gauge" gaugeId, field "amount" readQuantity, field "share" boolean, field "who" readWho]
  | 6 => structValue "Treat" #[field "class" tagId, field "who" readWho]
  | 7 => structValue "ApplyStatus" #[
      field "status" statusId, field "ticks" u32, field "stacks" u8,
      field "who" readWho, field "scope" readStatusScope]
  | 8 => structValue "RemoveStatus" #[field "tag" tagId, field "who" readWho]
  | 9 => structValue "Wound" #[field "wound" woundId, field "part" tagId]
  | 10 => structValue "Sever" #[field "part" tagId]
  | 11 => structValue "ShiftTime" #[field "ticks" i32, field "who" readWho]
  | 12 => structValue "Move" #[field "dir" readMoveDir, field "bands" u8, field "careful" boolean]
  | 13 => structValue "Push" #[field "bands" u8]
  | 14 => structValue "Pull" #[field "bands" u8]
  | 15 => structValue "Summon" #[field "species" speciesId, field "count" u8]
  | 16 => structValue "Reveal" #[field "fact" factKey, field "value" i32]
  | 17 => structValue "Trigger" #[field "ability" abilityId]
  | 18 => structValue "If" #[
      field "when" readPredicate, field "then" (vector readEffect), field "otherwise" (vector readEffect)]
  | 19 => structValue "Repeat" #[field "times" u8, field "effects" (vector readEffect)]
  | 20 => newtypeValue "Leave" readLeave
  | 21 => unitValue "Stabilize"
  | 22 => structValue "Protect" #[field "status" statusId, field "ticks" u32]
  | 23 => unitValue "Tempo"
  | 24 => unitValue "Rearm"
  | 25 => structValue "Rouse" #[field "vitality" i32]
  | 26 => structValue "Zone" #[field "state" u8, field "present" boolean]
  | 27 => unitValue "Swap"
  | 28 => structValue "Draw" #[field "equipment" equipmentId]
  | 29 => structValue "Visor" #[field "open" boolean]
  | 30 => unitValue "Warn"
  | 31 => structValue "Tell" #[field "share" i32]
  | 32 => structValue "ReportDefeat" #[field "share" i32]
  | 33 => structValue "Order" #[field "part" (option tagId)]
  | _ => throw .decode
end

private def readStacking : Parser JV := enumUnit #["Refresh", "Add", "Replace"]
private def readGuardKind : Parser JV := enumUnit #["Block", "Parry"]

private def readDefend : Parser JV := record #[
  field "kind" readGuardKind,
  field "bonus" i32,
  field "stamina" i32,
  field "poise" i32
]

private def readBias : Parser JV := withCall do
  let tag ← enumIndex
  match tag with
  | 0 => newtypeValue "Compel" readIntentKind
  | 1 => newtypeValue "Forbid" readIntentKind
  | 2 => unitValue "Fixate"
  | 3 => unitValue "Confuse"
  | _ => throw .decode

private def readStatusDef : Parser JV := record #[
  field "impairs" (vector (pair capacityId i32)),
  field "name" text,
  field "tags" (vector tagId),
  field "stacking" readStacking,
  field "max_stacks" u8,
  field "duration" u32,
  field "modifiers" (vector readModifier),
  field "helpless" boolean,
  field "no_act" boolean,
  field "no_move" boolean,
  field "seals" (vector tagId),
  field "defend" (option readDefend),
  field "interval" u32,
  field "periodic" (vector readEffect),
  field "triggers" (vector (pair readTriggerKind (vector readEffect))),
  field "control" boolean,
  field "immunity" u32,
  field "bias" (vector readBias),
  field "treat_tags" (vector tagId),
  field "open" boolean,
  field "lasting" boolean,
  field "mirrors" (option text)
]

private def readStanceDef : Parser JV := record #[
  field "name" text,
  field "modifiers" (vector readModifier)
]

private def readCueDef : Parser JV := record #[field "name" text]

private def readFactDef : Parser JV := record #[
  field "name" text,
  field "salience" u16,
  field "contradicts" (option factKey)
]

private def readAbilityRef : Parser JV := enumNewtype #[
  ("Id", abilityId),
  ("Tag", tagId)
]

private def readRule : Parser JV := record #[
  field "when" readPredicate,
  field "ability" readAbilityRef,
  field "target" readSelector,
  field "aim" (option tagId)
]

private def readDoctrineDef : Parser JV := record #[
  field "name" text,
  field "rules" (vector readRule),
  field "utility" (vector (pair readIntentKind i32)),
  field "retreat_below" i32,
  field "potion_below" i32,
  field "boldness" i32,
  field "mercy" boolean,
  field "focus" boolean
]

private def readNerveProfile : Parser JV := enumUnit #["Ordinary", "Undaunted", "EnragedByParts", "Sentinel"]

private def readSpeciesDef : Parser JV := record #[
  field "decisive" boolean,
  field "commander" boolean,
  field "damage_scale" i32,
  field "modifiers" (vector readModifier),
  field "watch" i32,
  field "stealth" i32,
  field "nerve" readNerveProfile,
  field "name" text,
  field "body" bodyPlanId,
  field "attributes" (vector i32),
  field "gauges" (vector gaugeId),
  field "equipment" (vector equipmentId),
  field "abilities" (vector abilityId),
  field "doctrine" doctrineId,
  field "tags" (vector tagId),
  field "downed" boolean,
  field "bulk" i32,
  field "sources" (vector text),
  field "scales" (vector (pair gaugeId i32)),
  field "mirrors" (option text),
  field "loadout" (vector equipmentId)
]

private def readTuned : Parser JV := enumUnit #["Accuracy", "Power", "Guard", "Evasion", "Toll", "Startup", "Care"]

private def readTune : Parser JV := record #[
  field "tag" tagId,
  field "when" readPredicate,
  field "what" readTuned,
  field "amount" i32,
  field "per_level" boolean
]

private def readSpecNodeDef : Parser JV := record #[
  field "name" text,
  field "abilities" (vector abilityId),
  field "modifiers" (vector readModifier),
  field "tunes" (vector readTune),
  field "requires_family" (option familyId),
  field "levels" u8
]

private def readZoneTagDef : Parser JV := record #[
  field "name" text,
  field "status" (option statusId)
]

private def readEnvReactionDef : Parser JV := record #[
  field "state" u8,
  field "channel" channelId,
  field "becomes" (option u8),
  field "effects" (vector readEffect)
]

private def readAbilityDef : Parser JV := record #[
  field "delivery" readDelivery,
  field "restricted" (option tagId),
  field "height" (option u8),
  field "name" text,
  field "tags" (vector tagId),
  field "intents" (vector readIntentKind),
  field "costs" (vector (pair gaugeId i32)),
  field "overdraw" boolean,
  field "startup" u32,
  field "active" u32,
  field "recovery" u32,
  field "requires" readPredicate,
  field "target_requires" readPredicate,
  field "target" readTargetKind,
  field "shape" readSelector,
  field "reach" (option u8),
  field "effects" (vector readEffect),
  field "telegraph" (vector readTelegraph),
  field "interrupt" readInterrupt,
  field "cooldown" u32,
  field "charges" u8,
  field "hands" u8,
  field "proficiency" i32,
  field "reaction" (option readReaction),
  field "aimable" boolean,
  field "stance" (option stanceId)
]

private def readPackCore : Parser JV := record #[
  field "battle_physics" readBattlePhysics,
  field "doctrine_scoring" readDoctrineScoring,
  field "work" (vector readWorkProfile),
  field "name" text,
  field "sources" (vector (pair text (fixedArray 32 u8))),
  field "rules" readRules,
  field "core" readCore,
  field "tags" (vector text),
  field "attributes" (vector text),
  field "capacities" (vector text),
  field "stats" (vector readStatDef),
  field "stat_order" (vector statId),
  field "channels" (vector readChannelDef),
  field "gauges" (vector readGaugeDef),
  field "bodies" (vector readBodyPlanDef),
  field "wounds" (vector readWoundDef),
  field "prosthetics" (vector readProstheticDef),
  field "slots" (vector text),
  field "families" (vector readFamilyDef),
  field "equipment" (vector readEquipmentDef),
  field "items" (vector readItemDef),
  field "abilities" (vector readAbilityDef),
  field "statuses" (vector readStatusDef),
  field "stances" (vector readStanceDef),
  field "cues" (vector readCueDef),
  field "facts" (vector readFactDef),
  field "doctrines" (vector readDoctrineDef),
  field "species" (vector readSpeciesDef),
  field "spec_nodes" (vector readSpecNodeDef),
  field "zone_tags" (vector readZoneTagDef),
  field "reactions" (vector readEnvReactionDef),
  field "bridge" (option readBridge)
]

/-- Decode one complete format-17 battle frame, retaining the caller's accumulated budget. -/
def read (bytes : ByteArray) (limits : Decode.Limits) (initial : Decode.St := {}) : Except ReadError View := do
  if initial.depth != 0 || !initial.counts.isEmpty || initial.total > limits.total ||
      initial.strings > limits.strings || initial.counts.any (· > limits.container) then
    throw .invalidBudget
  if bytes.size < frozenHeaderLen || bytes.extract 0 4 != frozenMagic then
    throw .magic
  let found := (Pack.formatOf bytes).getD 0
  if found != frozenFormat then
    throw (.format found frozenFormat)
  let body := bytes.extract frozenHeaderLen bytes.size
  let cursor : Cursor := { bytes := body, position := 0, limits, budget := initial }
  let (pack, final) ← (readPackCore.run cursor)
  if final.budget.depth != 0 || !final.budget.counts.isEmpty then
    throw .invalidBudget
  if final.position != body.size then
    throw (.trailing (body.size - final.position))
  pure { pack, budget := final.budget }

end Aincrad.Content.BattlePackReader
