import Aincrad.Content.Narration
import Aincrad.Content.Release

open Aincrad.Content

namespace NarrationReaderTests

private def fixtureHex : String := String.join [
  "4132424e100000000c6e6172726174696f6e2dcea90109736f757263652dc389000102030405060708090a0b0c0d0e0f",
  "101112131415161718191a1b1c1d1e1ffffefdfcfbfaf9f8f7f6f5f4f3f2f1f0efeeedecebeae9e8e7e6e5e4e3e2e1e0",
  "ffffffff0ffeffffff0f05ffffffff0f010002feffffff0f0200066b65792dceb201ffff038a01000000010002000300",
  "0400050006000700080009000a000b000c000d0100010101020103010403000301030203030304030503060500050105",
  "020503050406000601060206030d000d010d020d0319001901190219032a002a012a022a031a001a0129002901290229",
  "032904290530003001300200300201ff3003020002010400040107000701120012011300130114001401150015011600",
  "160117001701180018011b001b011c001c011d001d011e001e011f001f01200020012100210122002201240024012600",
  "260127002701280028012b002b012c002c012e002e012f002f01310031010e000eff2d002dff230023ffff03080008ff",
  "090109ff0a020affff030b030bffff030c040cffff030f000fff100510ffff03110611ffff03250725ffff03014f0100",
  "000001000001010000020100000301000004010000050100000601000100010001010100010201000103010001040100",
  "010501000106010002000100020101000202010002030100020401000205010002060100030001000301010003020100",
  "0303010003040100030501000306010101020103010401050106010701080109010a010b010c010d010e010f01100111",
  "01120113011401150116011701180119011a011b011c011d011e011f0120012101220123012401250126012701280129",
  "012a012b012c012d012e012f013001310132000870696563652dceb20500010203040107766572622dc39f0200ff0201",
  "ff0202ffff030106746965722d3001000109746965722d322dc3b80106746965722d33020666696e697368000204000e",
  "01066e6f74652d300500010203040000097465726d2d302dc3a901076b6e6f776e2d300000000101097465726d2d312d",
  "c3a9000108706c7572616c2d3101066e6f74652d320500010203040202097465726d2d322dc3a9000000000303097465",
  "726d2d332dc3a901076b6e6f776e2d330001066e6f74652d340500010203040404097465726d2d342dc3a9000108706c",
  "7572616c2d3400000505097465726d2d352dc3a9000001066e6f74652d360500010203040606097465726d2d362dc3a9",
  "01076b6e6f776e2d360000000707097465726d2d372dc3a9000108706c7572616c2d3701066e6f74652d380500010203",
  "040808097465726d2d382dc3a9000000000909097465726d2d392dc3a901076b6e6f776e2d390001076e6f74652d3130",
  "0500010203040a0a0a7465726d2d31302dc3a9000109706c7572616c2d313000000b0b0a7465726d2d31312dc3a90000",
  "01076e6f74652d31320500010203040c0c0a7465726d2d31322dc3a901086b6e6f776e2d31320000000d0d0a7465726d",
  "2d31332dc3a9000109706c7572616c2d3133010873746f72792dcea900ff010601ffff030a06726f6c652d300006726f",
  "6c652d310106726f6c652d320206726f6c652d33030006726f6c652d3403ff06726f6c652d35040106726f6c652d3604",
  "ff06726f6c652d370506726f6c652d380606726f6c652d390720000100ff02010203030404050506060707080809090a",
  "0a0b0b0c0c0d0d00030e0e0fff0f101011ffff03111212131314141515161617181719181a191b1a1c1d1b001b011c1e",
  "1dffff031e06040001ffffffff0f00010001ffff0301ff0100ffff03010100010000000000000201ffffffff0f020102",
  "01ffff0301ff0100ffff0301030003000000000000ffffffff0fffff030200ffff03010001010001ffff03"
]

private def hexValue (character : Char) : Nat :=
  let value := character.toNat
  if value ≥ 48 && value ≤ 57 then value - 48
  else if value ≥ 97 && value ≤ 102 then value - 87
  else 0

private def bytesFromHex (hex : String) : ByteArray := Id.run do
  let mut bytes := ByteArray.mk #[]
  let mut high : Option Nat := none
  for character in hex.toList do
    let value := character.toNat
    if value == 10 || value == 13 || value == 32 then continue
    match high with
    | none => high := some (hexValue character)
    | some first =>
      bytes := bytes.push ((first * 16 + hexValue character).toUInt8)
      high := none
  bytes

private def fixture : ByteArray := bytesFromHex fixtureHex

private def truncatedCondTag : ByteArray := bytesFromHex
  "4132424e100000000000000000000000000000000000000000000000000000000000000000000000000000000000010001"

private def limits (container total strings depth : Nat) : Decode.Limits :=
  ⟨container, total, strings, depth⟩

private def allFin (size : Nat) : List (Fin size) :=
  List.finRange size

private def asU8 (value : Nat) : Narration.U8 := Fin.ofNat 256 value
private def asU16 (value : Nat) : Narration.U16 := Fin.ofNat 65536 value
private def asU32 (value : Nat) : Narration.U32 := Fin.ofNat 4294967296 value
private def keyId (value : Nat) : Narration.KeyId := ⟨asU16 value⟩
private def channelId (value : Nat) : Narration.ChannelId := ⟨asU8 value⟩
private def familyId (value : Nat) : Narration.FamilyId := ⟨asU8 value⟩
private def abilityId (value : Nat) : Narration.AbilityId := ⟨asU16 value⟩
private def tagId (value : Nat) : Narration.TagId := ⟨asU16 value⟩
private def woundId (value : Nat) : Narration.WoundId := ⟨asU8 value⟩
private def statusId (value : Nat) : Narration.StatusId := ⟨asU16 value⟩
private def speciesId (value : Nat) : Narration.SpeciesId := ⟨asU16 value⟩
private def partId (value : Nat) : Narration.PartId := ⟨asU8 value⟩

private def both (make : Bool → Narration.Cond) : List Narration.Cond :=
  [make false, make true]

private def allConditions : List Narration.Cond :=
  ((allFin 14).map .deed) ++ ((allFin 5).map .tide) ++ ((allFin 7).map .shape) ++
  ((allFin 5).map .nerveBreak) ++ ((allFin 4).map .opening) ++ ((allFin 4).map .degree) ++
  ((allFin 4).map .condition) ++ ((allFin 4).map .partWas) ++ ((allFin 2).map .guard) ++
  ((allFin 6).map .ending) ++
  [.interruption .sourceLost, .interruption .targetLost, .interruption (.control .body),
    .interruption (.control (.part (partId 255))), .interruption .interrupted] ++
  both .turn ++ both .nerveHeld ++ both .timely ++ both .heartening ++ both .unnerving ++
  both .mutual ++ both .bleeding ++ both .blow ++ both .casualties ++ both .ahead ++
  both .held ++ both .stopped ++ both .finisher ++ both .severed ++ both .made ++ both .knows ++
  both .person ++ both .participant ++ both .duel ++ both .desperate ++ both .killed ++
  both .dropped ++ both .destroyed ++ both .sight ++ both .sourceKnown ++ both .anatomyChange ++
  both .itemWeapon ++ [.severity (asU8 0), .severity (asU8 255),
    .sourceHandsAtLeast (asU8 0), .sourceHandsAtLeast (asU8 255),
    .countAtLeast (asU16 0), .countAtLeast (asU16 65535), .channel (channelId 0),
    .channel (channelId 255), .family (familyId 1), .family (familyId 255),
    .abilityTag (tagId 2), .abilityTag (tagId 65535), .ability (abilityId 3),
    .ability (abilityId 65535), .partTag (tagId 4), .partTag (tagId 65535),
    .wound (woundId 0), .wound (woundId 255), .status (statusId 5),
    .status (statusId 65535), .stance (statusId 6), .stance (statusId 65535),
    .species (speciesId 7), .species (speciesId 65535)]

private def allHoles : List Narration.Hole :=
  ((allFin 4).flatMap fun role => (allFin 7).map (Narration.Hole.person role)) ++
  (allFin 50).map Narration.Hole.other

private def allRequires : List Narration.Require :=
  [.firstOfKind, .sameSide (asU8 0) (asU8 255), .differentSide (asU8 1) (asU8 2),
   .distinct (asU8 3) (asU8 4), .desperate (asU8 5), .lastStanding (asU8 6),
   .outnumbered (asU8 7), .outOfFight (asU8 8), .sideWon (asU8 9), .sideLost (asU8 10),
   .wasEndangered (asU8 11), .survived (asU8 12), .fell (asU8 13),
   .degree ⟨0, by omega⟩ ⟨3, by omega⟩, .trailed (asU8 14) (asU8 15) (asU8 255),
   .knew (asU8 16), .tagged (asU8 17) (tagId 65535), .surprised (asU8 18),
   .hadDrop (asU8 19), .neverRecovered (asU8 20), .firstStrike (asU8 21),
   .sustainedTurn (asU8 22), .largestLift (asU8 23) (asU8 24), .heartenedBlow (asU8 25),
   .wasExultant (asU8 26), .corneredReturned (asU8 27), .coveredToEnd (asU8 28) (asU8 29),
   .switchFinish false, .switchFinish true, .nerveFirst (asU8 30), .turnsAtLeast (asU16 65535),
   .shape ⟨6, by omega⟩]

private def roles : List Narration.CastRole := [
  { name := "role-0", source := .eventActor },
  { name := "role-1", source := .eventTarget },
  { name := "role-2", source := .eventOther },
  { name := "role-3", source := .allyOf (asU8 0) },
  { name := "role-4", source := .allyOf (asU8 255) },
  { name := "role-5", source := .enemyOf (asU8 1) },
  { name := "role-6", source := .enemyOf (asU8 255) },
  { name := "role-7", source := .winningSide },
  { name := "role-8", source := .losingSide },
  { name := "role-9", source := .openingAdvantage }
]

private def temporals : List Narration.Temporal :=
  (allFin 4).map fun relation => {
    relation,
    ticks := if relation.val % 2 == 0 then some (asU32 4294967295) else none,
    pattern := {
      kind := asU8 relation.val,
      qualifier := if relation.val % 2 == 0 then some ⟨relation.val, by omega⟩ else none,
      tagged := if relation.val % 2 == 0 then some (tagId 65535) else none
    },
    onRole := if relation.val % 2 == 0 then some (asU8 255) else none,
    byRole := if relation.val % 2 == 0 then some (asU8 0) else none,
    count := if relation.val % 2 == 0 then asU16 65535 else asU16 0,
    sameTechnique := relation.val % 2 == 0
  }

private def claims : List Narration.MechanicalClaim := allFin 5

private def expectedTerm (index : Fin 14) : Narration.Term := {
  note := if index.val % 2 == 0 then some s!"note-{index.val}" else none,
  claims := if index.val % 2 == 0 then claims else [],
  kind := index,
  id := asU16 index.val,
  text := s!"term-{index.val}-é",
  known := if index.val % 3 == 0 then some s!"known-{index.val}" else none,
  plural := if index.val % 3 == 1 then some s!"plural-{index.val}" else none
}

private def expectedPack : Narration.Pack := {
  name := "narration-Ω",
  sources := [{ name := "source-É", fingerprint := ⟨((List.range 32).map Nat.toUInt8).toArray, by simp⟩ }],
  battle := ⟨((List.range 32).map (fun i => (255 - i).toUInt8)).toArray, by simp⟩,
  lineThreshold := -2147483648,
  promoteThreshold := 2147483647,
  weights := [-2147483648, -1, 0, 1, 2147483647],
  keys := ["", "key-β"],
  phrases := [{
    key := keyId 65535,
    when := allConditions,
    texts := [{ pieces := (allHoles.map Narration.Piece.hole) ++ [.text "piece-β"] }],
    claims := claims
  }],
  verbs := [{
    name := "verb-ß", families := [familyId 0, familyId 255],
    channels := [channelId 1, channelId 255], abilities := [abilityId 2, abilityId 65535],
    tiers := ⟨#[["tier-0"], [""], ["tier-2-ø"], ["tier-3"]], by rfl⟩,
    finishers := ["finish", ""],
    claims := [⟨4, by omega⟩, ⟨0, by omega⟩]
  }],
  terms := (allFin 14).map expectedTerm,
  storylets := [{
    name := "story-Ω", kind := ⟨0, by omega⟩,
    anchor := { kind := asU8 255, qualifier := some ⟨6, by omega⟩, tagged := some (tagId 65535) },
    roles := roles, requires := allRequires, temporal := temporals,
    weight := -2147483648, present := keyId 65535,
    supersedes := [asU16 0, asU16 65535]
  }],
  ranks := Narration.Ranks.mk (some (tagId 0)) (some (tagId 1)) none (some (tagId 65535))
}

private def mutate (bytes : ByteArray) (index value : Nat) : ByteArray :=
  bytes.set! index value.toUInt8

private def errorIs (result : Except Narration.ReadError Narration.View)
    (expected : Narration.ReadError) : Bool :=
  match result with
  | .error actual => actual == expected
  | .ok _ => false

private def viewIs (result : Except Narration.ReadError Narration.View)
    (pack : Narration.Pack) (total strings : Nat) : Bool :=
  match result with
  | .error _ => false
  | .ok view => view.pack == pack && view.budget.total == total &&
      view.budget.strings == strings && view.budget.depth == 0 && view.budget.counts == []

#guard fixture.size == 1387
#guard viewIs (Narration.read fixture (limits 138 686 389 10) {}) expectedPack 686 389
#guard viewIs (Narration.read fixture (limits 138 696 400 10) { total := 10, strings := 11 })
  expectedPack 696 400
#guard errorIs (Narration.read fixture (limits 138 686 389 9) {}) (.limit .depth 9)
#guard errorIs (Narration.read fixture (limits 137 686 389 10) {}) (.limit .containerItems 137)
#guard errorIs (Narration.read fixture (limits 138 685 389 10) {}) (.limit .totalItems 685)
#guard errorIs (Narration.read fixture (limits 138 686 388 10) {}) (.limit .stringBytes 388)

#guard errorIs (Narration.read (fixture.extract 0 (fixture.size - 1)) (limits 200 1000 1000 20) {}) .decode
#guard errorIs (Narration.read (fixture.push 0) (limits 200 1000 1000 20) {}) (.trailing 1)
#guard errorIs (Narration.read (mutate fixture 0 0) (limits 200 1000 1000 20) {}) .decode
#guard errorIs (Narration.read (mutate fixture 4 17) (limits 200 1000 1000 20) {}) (.unsupportedFormat 17)
#guard errorIs (Narration.read (mutate (mutate fixture 0 0) 4 17) (limits 200 1000 1000 20) {}) .decode
#guard errorIs (Narration.read (mutate fixture 9 255) (limits 200 1000 1000 20) {}) .decode
#guard errorIs (Narration.read (mutate fixture 135 50) (limits 200 1000 1000 20) {}) .decode
#guard errorIs (Narration.read (mutate fixture 132 4) (limits 200 1000 1000 20) {}) .decode
#guard errorIs (Narration.read fixture (limits 200 1000 1000 20) { depth := 1 }) .invalidBudget
#guard truncatedCondTag.size == 49
#guard errorIs (Narration.read truncatedCondTag (limits 100 1000 1000 5) {}) .decode

/- The release route checks its format-first framing result before mapping body failures. -/
#guard narrationPackFault fixture (limits 138 686 389 10) {} == none
#guard narrationPackFault (fixture.push 0) Decode.releaseLimits {} ==
  some (.trailingPackData .narration)
#guard narrationPackFault fixture (limits 0 1000 1000 20) {} ==
  some (.decodeLimitExceeded .narration)
#guard narrationPackFault (mutate (mutate fixture 0 0) 4 17) Decode.releaseLimits {} ==
  some (.unsupportedPackFormat .narration)
#guard narrationPackFault (mutate fixture 0 0) Decode.releaseLimits {} ==
  some (.packDecode .narration)
#guard narrationPackFault fixture Decode.releaseLimits { depth := 1 } ==
  some (.packDecode .narration)

end NarrationReaderTests
