import Aincrad.Content.WorldPackReader

open Aincrad.Content.WorldPackReader

namespace Aincrad.Content.WorldPackReaderTests

private def hexDigit (character : Char) : Nat :=
  let code := character.toNat
  if code ≥ 48 then
    if code ≤ 57 then code - 48
    else if code ≥ 65 then
      if code ≤ 70 then code - 55 else if code ≥ 97 then
        if code ≤ 102 then code - 87 else 0
      else 0
    else if code ≥ 97 then
      if code ≤ 102 then code - 87 else 0
    else 0
  else 0

private partial def decodeHex : List Char → Array UInt8 → Array UInt8
  | high :: low :: rest, bytes =>
    decodeHex rest (bytes.push ((hexDigit high * 16 + hexDigit low).toUInt8))
  | _, bytes => bytes

private def emptyPackHex : String :=
  "4132504b5500000000047465737455000000000000000000000000000000000000000000000000000000000000000000" ++
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
  "000000000000000000000000f403f403f40302040202ee050704040204080202f403880ea40dc00cf80ab009cc08e008" ++
  "f805e8078407c806a006bc05a006f4038c01786e5a50463c2814a0017c7448444034302c8c013c3828880ea006a006c0" ++
  "0ce807cf0fe807d00fcf0ff403f403c801f40304cf0fe807a805d00fb0096432038c06e807d804c00cb009e012d00fb0" ++
  "09d00f80c2d72fa08d06c03edc0bc801a038d00f07f403640202030202f4030302020164d804a006a00600ac02f40303" ++
  "1e0a90033cc801fa01c8010a030802070403028a05d804e807f403640000000000000000000000000000000000000000" ++
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
  "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000e8070000" ++
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
  "0000000000000000"

private def emptyPack : ByteArray := ByteArray.mk (decodeHex emptyPackHex.toList #[])

private def nonemptyPackHex : String :=
  "4132504b5500000000047465737455000000000000000000000000000000000000000000000000000000000000000000" ++
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
  "000000000000000000000000f403f403f40302040202ee050704040204080202f403880ea40dc00cf80ab009cc08e008" ++
  "f805e8078407c806a006bc05a006f4038c01786e5a50463c2814a0017c7448444034302c8c013c3828880ea006a006c0" ++
  "0ce807cf0fe807d00fcf0ff403f403c801f40304cf0fe807a805d00fb0096432038c06e807d804c00cb009e012d00fb0" ++
  "09d00f80c2d72fa08d06c03edc0bc801a038d00f07f403640202030202f4030302020164d804a006a00600ac02f40303" ++
  "1e0a90033cc801fa01c8010a030802070403028a05d804e807f403640000000000000000000000000000000001000100" ++
  "00000000000000000000000000000000000100047761727904776172790200010457617279f9000000000106e5a495e8" ++
  "b7af00010005637572766500000812000000000000000000000000020000000000000000000000000000000000000000" ++
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
  "0000000000000000000000000000000000000000000001000b73686f727420626c6164650b53686f727420426c616465" ++
  "0100066e6f626f6479064e6f626f6479141400000100057b6167657d01047269636501000106e998bfe5b29a0006e998" ++
  "bfe5b590000014000000000000030100910c06e5889de5a49c0000000000000000000000000000000000000000000000" ++
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
  "000000000000c1020000000000000000000000000000000000000106e998bfe5b29a0000000000000000000000000000" ++
  "00000000000000000000000000000000000000000000000000"

private def nonemptyPack : ByteArray := ByteArray.mk (decodeHex nonemptyPackHex.toList #[])

private def expectedFieldNames : List String := [
  "retired",
  "meta",
  "tuning",
  "agent_scoring",
  "world_physics",
  "encounter_frequency",
  "remedy_grade_floor",
  "population",
  "locations",
  "edges",
  "monsters",
  "encounter_tables",
  "patterns",
  "bosses",
  "floors",
  "items",
  "vendors",
  "quests",
  "public_briefings",
  "skills",
  "facts",
  "traits",
  "drift",
  "curves",
  "considerations",
  "careers",
  "goals",
  "methods",
  "verbs",
  "rel_rules",
  "memory_kinds",
  "commitment_kinds",
  "chronicle_kinds",
  "chance_rules",
  "deeds",
  "incidents",
  "impressions",
  "fortunes",
  "renown",
  "crime",
  "violence",
  "storylets",
  "moments",
  "ways_of_life",
  "whimsy",
  "countryside",
  "conditions",
  "habits",
  "scales",
  "weapon_types",
  "backgrounds",
  "comfort_foods",
  "cast",
  "materials",
  "keys",
  "ingredients",
  "hazards",
  "recipe_steps",
  "soothing",
  "fish",
  "waters",
  "game",
  "recipes",
  "dishes",
  "drinks",
  "tools",
  "furnishings",
  "books",
  "chests",
  "dwellings",
  "vistas",
  "towns",
  "floor_lives",
  "feast_days",
  "errands",
  "pastimes",
  "remedies",
  "apothecary",
  "labyrinths",
  "grounds",
  "medicine",
  "expeditions",
  "trap_kinds",
  "traps",
  "hidden_rooms",
  "chances",
  "chance_places",
  "dungeon",
  "fighting",
  "styles",
  "angling",
  "stalking",
  "fare",
  "stock_markets",
  "materials_rules",
  "bands",
  "guilds",
  "household",
  "crafting",
  "counters",
  "bar",
  "brewing",
  "cellars",
  "leisure",
  "stress_causes",
  "relationships",
  "nerve",
  "nerve_entries",
  "pastime_tastes",
  "lifestyles",
  "names",
  "registry_refs",
  "garden",
  "patronage",
  "in_season"
]

private def hasFullContent (result : Except ReadError View) : Bool :=
  match result with
  | .ok view =>
    match view.content with
    | .record "Content" fields =>
      fields.map (fun field => field.1) == expectedFieldNames &&
        view.budget.depth == 0 && view.budget.counts.isEmpty &&
        view.budget.total == 828 && view.budget.strings == 4
    | _ => false
  | .error _ => false

private def errorIs (result : Except ReadError View) (expected : ReadError) : Bool :=
  match result with
  | .error actual => actual == expected
  | .ok _ => false

private def mutate (bytes : ByteArray) (index value : Nat) : ByteArray :=
  bytes.set! index value.toUInt8

private def readPack (bytes : ByteArray) : Except ReadError View :=
  read bytes Decode.releaseLimits {}

private def field (value : Value) (name : String) : Option Value :=
  match value with
  | .record _ fields => (fields.find? (fun (candidate, _) => candidate == name)).map Prod.snd
  | _ => none

private def nonemptyHasExpectedValues (result : Except ReadError View) : Bool :=
  match result with
  | .error _ => false
  | .ok view =>
    if view.budget.depth != 0 || !view.budget.counts.isEmpty ||
        view.budget.total != 915 || view.budget.strings != 94 then
      false
    else
      match field view.content "traits", field view.content "curves",
          field view.content "nerve", field view.content "weapon_types",
          field view.content "names", field view.content "cast" with
      | some (.vector [trait]), some (.vector [curveDef]), some nerve,
          some (.vector [weapon]), some (.vector [.text "阿岚"]), some (.vector [cast]) =>
        let curveValid :=
          match field curveDef "curve" with
          | some (.record "Curve" curveFields) =>
            match (curveFields.find? (fun (name, _) => name == "points")).map Prod.snd,
                (curveFields.find? (fun (name, _) => name == "len")).map Prod.snd with
            | some (.array [
                .tuple [.signed 32 0, .signed 32 0],
                .tuple [.signed 32 4, .signed 32 9],
                .tuple [.signed 32 0, .signed 32 0],
                .tuple [.signed 32 0, .signed 32 0],
                .tuple [.signed 32 0, .signed 32 0],
                .tuple [.signed 32 0, .signed 32 0],
                .tuple [.signed 32 0, .signed 32 0],
                .tuple [.signed 32 0, .signed 32 0]]),
                some (.unsigned 8 2) => true
            | _, _ => false
          | _ => false
        field trait "id" == some (.unsigned 16 0) &&
          field trait "weight" == some (.signed 8 (-7)) &&
          field trait "family" == some (.enumeration "TraitFamily" 2 "Flaw" (.tuple [])) &&
          field trait "earned_by" == some (.option (some (.text "夕路"))) &&
          curveValid &&
          field view.content "fare" == some (.option none) &&
          field nerve "gain_share" == some (.unsigned 16 321) &&
          field weapon "id" == some (.unsigned 16 0) &&
          field weapon "name" == some (.text "short blade") &&
          field cast "gender" == some (.enumeration "Gender" 1 "Woman" (.tuple [])) &&
          field cast "handle" == some (.unsigned 16 0) &&
          field cast "combat_multiplier" == some (.unsigned 16 3) &&
          field cast "affinities" == some (.vector [
            .tuple [.unsigned 16 0, .signed 16 (-777)]]) &&
          field cast "name" == some (.text "阿岚") &&
          field cast "real_name" == some (.text "阿嵐") &&
          field cast "starts" == some (.text "初夜")
      | _, _, _, _, _, _ => false
#guard expectedFieldNames.length == 115
#guard hasFullContent (readPack emptyPack)
#guard errorIs (readPack (mutate emptyPack 0 0)) .notAPack
#guard errorIs (readPack (mutate (mutate emptyPack 0 0) 4 86)) .notAPack
#guard errorIs (readPack (mutate emptyPack 4 86)) (.unsupportedFormat 86)
#guard errorIs (readPack (emptyPack.extract 0 7)) .notAPack
#guard errorIs (readPack (emptyPack.extract 0 (emptyPack.size - 1))) .decode
#guard errorIs (readPack (emptyPack.push 0)) (.trailing 1)
#guard errorIs (readPack (mutate emptyPack 14 84)) (.embeddedFormat 84)
#guard nonemptyHasExpectedValues (readPack nonemptyPack)
#guard match read emptyPack Decode.releaseLimits { total := 17, strings := 3 } with
  | .ok view => view.budget.total == 845 && view.budget.strings == 7
  | .error _ => false
#guard errorIs (read emptyPack { Decode.releaseLimits with depth := 0 } {}) (.limit .depth 0)
#guard errorIs (read emptyPack { Decode.releaseLimits with container := 0, total := 0 } {})
  (.limit .containerItems 0)
#guard errorIs (read emptyPack { Decode.releaseLimits with total := 0 } {})
  (.limit .totalItems 0)
#guard errorIs (read emptyPack { Decode.releaseLimits with strings := 3 } {})
  (.limit .stringBytes 3)
#guard errorIs (read emptyPack Decode.releaseLimits { depth := 1 }) .invalidBudget
#guard errorIs (read emptyPack Decode.releaseLimits { total := Decode.releaseLimits.total + 1 })
  .invalidBudget
#guard errorIs (read emptyPack Decode.releaseLimits { strings := Decode.releaseLimits.strings + 1 })
  .invalidBudget
#guard errorIs (read emptyPack Decode.releaseLimits { counts := [0] }) .invalidBudget
#guard errorIs (read (mutate emptyPack 10 255) { Decode.releaseLimits with strings := 0 } {})
  .decode

end Aincrad.Content.WorldPackReaderTests
