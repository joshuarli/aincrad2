import Aincrad.Content.PackBodies
import Aincrad.Content.Release

open Aincrad.Content

namespace PackBodiesTests

private def hexDigit (character : Char) : Nat :=
  let value := character.toNat
  if value ≥ 48 && value ≤ 57 then value - 48
  else if value ≥ 97 && value ≤ 102 then value - 87
  else 0

private def fromHex (hex : String) : ByteArray := Id.run do
  let mut bytes := ByteArray.mk #[]
  let mut high : Option Nat := none
  for character in hex.toList do
    match high with
    | none => high := some (hexDigit character)
    | some first =>
      bytes := bytes.push ((first * 16 + hexDigit character).toUInt8)
      high := none
  bytes

private def worldPack : ByteArray := fromHex <| String.join [
  "4132504b5500000000047465737455000000000000000000000000000000000000000000000000000000000000000000",
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
  "000000000000000000000000f403f403f40302040202ee050704040204080202f403880ea40dc00cf80ab009cc08e008",
  "f805e8078407c806a006bc05a006f4038c01786e5a50463c2814a0017c7448444034302c8c013c3828880ea006a006c0",
  "0ce807cf0fe807d00fcf0ff403f403c801f40304cf0fe807a805d00fb0096432038c06e807d804c00cb009e012d00fb0",
  "09d00f80c2d72fa08d06c03edc0bc801a038d00f07f403640202030202f4030302020164d804a006a00600ac02f40303",
  "1e0a90033cc801fa01c8010a030802070403028a05d804e807f403640000000000000000000000000000000000000000",
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
  "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000e8070000",
  "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
  "0000000000000000"
]

private def battlePack : ByteArray := ByteArray.mk <|
  #[65, 50, 66, 80, 17, 0, 0, 0, 2, 244, 3, 100, 100, 216, 4, 250, 1, 2, 2, 2, 100, 208, 15,
    216, 4, 160, 6, 172, 2, 3, 200, 1, 232, 7, 200, 1, 5, 144, 3, 136, 14, 240, 21, 244, 3,
    244, 3, 4, 136, 39, 176, 9, 200, 1, 224, 18, 192, 62, 250, 1, 136, 39, 248, 10, 152, 17,
    144, 3, 200, 1, 220, 11, 2, 238, 5] ++ Array.replicate 218 0

private def narrationPack : ByteArray := fromHex <| String.join [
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
  "040808097465726d2d382dc3a9000000000909097465726d2d392dc3a901076b6e6f74652d390001076e6f74652d3130",
  "0500010203040a0a0a7465726d2d31302dc3a9000109706c7572616c2d313000000b0b0a7465726d2d31312dc3a90000",
  "01076e6f74652d31320500010203040c0c0a7465726d2d31322dc3a901086b6e6f776e2d31320000000d0d0a7465726d",
  "2d31332dc3a9000109706c7572616c2d3133010873746f72792dcea900ff010601ffff030a06726f6c652d300006726f",
  "6c652d310106726f6c652d320206726f6c652d33030006726f6c652d3403ff06726f6c652d35040106726f6c652d3604",
  "ff06726f6c652d370506726f6c652d380606726f6c652d390720000100ff02010203030404050506060707080809090a",
  "0a0b0b0c0c0d0d00030e0e0fff0f101011ffff03111212131314141515161617181719181a191b1a1c1d1b001b011c1e",
  "1dffff031e06040001ffffffff0f00010001ffff0301ff0100ffff03010100010000000000000201ffffffff0f020102",
  "01ffff0301ff0100ffff0301030003000000000000ffffffff0fffff030200ffff03010001010001ffff03"
]

private def storyPack : ByteArray := fromHex
  "41325354090000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000"

private def codexPack : ByteArray := ByteArray.mk #[
  0x41, 0x32, 0x43, 0x58, 0x04, 0x00, 0x00, 0x00,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0
]

private def tellingPack : ByteArray := ByteArray.mk #[
  0x41, 0x32, 0x54, 0x4c, 0x05, 0x00, 0x00, 0x00,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0
]

private def bytesOf : Role → ByteArray
  | .world => worldPack
  | .battle => battlePack
  | .narration => narrationPack
  | .story => storyPack
  | .codex => codexPack
  | .telling => tellingPack
  | _ => ByteArray.empty

private def limits (total strings : Nat) : Decode.Limits :=
  { Decode.releaseLimits with total, strings }

private def succeeds {α ε : Type} (result : Except ε α) : Bool :=
  match result with
  | .ok _ => true
  | .error _ => false

private def errorIs {α : Type} (result : Except Err α) (expected : Err) : Bool :=
  match result with
  | .error actual => actual == expected
  | .ok _ => false

private def withPack (role : Role) (replacement : ByteArray) : Role → ByteArray :=
  fun requested => if requested == role then replacement else bytesOf requested

private def withWorldAndBattle (world battle : ByteArray) : Role → ByteArray :=
  fun requested =>
    if requested == .world then world
    else if requested == .battle then battle
    else bytesOf requested

private def mutate (bytes : ByteArray) (index value : Nat) : ByteArray :=
  bytes.set! index value.toUInt8

private def packLimits : Decode.Limits := limits 1806 393

private def fixtureFingerprint (bytes : ByteArray) (first : Nat) : ByteArray := Id.run do
  let mut result := bytes
  for index in List.range 32 do
    result := mutate result (8 + index) (first + index)
  return result

private def preservationBytesOf : Role → ByteArray
  | .world => worldPack
  | .battle => battlePack
  | .narration => narrationPack
  | .story => fixtureFingerprint storyPack 1
  | .codex => fixtureFingerprint codexPack 33
  | .telling => fixtureFingerprint tellingPack 65
  | _ => ByteArray.empty

private def asOption {α ε : Type} (result : Except ε α) : Option α :=
  match result with
  | .ok value => some value
  | .error _ => none

private abbrev FixtureViews :=
  WorldPackReader.View × BattlePackReader.View × Narration.View × Story.View × Codex.View × Telling.View

private def freshFixtureViews : Option FixtureViews := do
  let world ← asOption (WorldPackReader.read (preservationBytesOf .world) packLimits {})
  let battle ← asOption (BattlePackReader.read (preservationBytesOf .battle) packLimits {})
  let narration ← asOption (Narration.read (preservationBytesOf .narration) packLimits {})
  let story ← asOption (Story.read (preservationBytesOf .story) packLimits {})
  let codex ← asOption (Codex.read (preservationBytesOf .codex) packLimits {})
  let telling ← asOption (Telling.read (preservationBytesOf .telling) packLimits {})
  return (world, battle, narration, story, codex, telling)

private def prefixFixtureViews : Option FixtureViews := do
  let world ← asOption (WorldPackReader.read (preservationBytesOf .world) packLimits {})
  let battle ← asOption (BattlePackReader.read (preservationBytesOf .battle) packLimits world.budget)
  let narration ← asOption (Narration.read (preservationBytesOf .narration) packLimits battle.budget)
  let story ← asOption (Story.read (preservationBytesOf .story) packLimits narration.budget)
  let codex ← asOption (Codex.read (preservationBytesOf .codex) packLimits story.budget)
  let telling ← asOption (Telling.read (preservationBytesOf .telling) packLimits codex.budget)
  return (world, battle, narration, story, codex, telling)

private def stagedRemaining (limits : Decode.Limits) (initial : Decode.St) : Except Err PackBodies.RemainingViews := do
  let world ← PackBodies.readWorld worldPack limits initial
  PackBodies.readRemaining bytesOf limits world

private def stageMatchesReader (world : PackBodies.WorldStage) : Bool :=
  match WorldPackReader.read world.sourceBytes packLimits {} with
  | .ok decoded =>
    decoded.content == world.view.content && decide (decoded.budget = world.view.budget)
  | .error _ => false

-- Construction tactics can bypass private names; the stored reader witness must
-- still exclude an empty source, regardless of the stage's other storage fields.
example (stage : PackBodies.WorldStage) : stage.sourceBytes ≠ ByteArray.empty := by
  have emptyRefusal (limits : Decode.Limits) (initial : Decode.St) :
      WorldPackReader.read ByteArray.empty limits initial = .error .notAPack := by
    rfl
  cases stage
  simp only [PackBodies.WorldStage.sourceBytes]
  intro emptySource
  subst_vars
  try simp_all

private def canonicalValuesMatch (left right : Json.JV) : Bool :=
  match Json.canonical left, Json.canonical right with
  | some leftBytes, some rightBytes => leftBytes == rightBytes
  | _, _ => false

private def payloadsMatchFreshReaders (views : PackBodies.Views) (fresh : FixtureViews) : Bool :=
  let (world, battle, narration, story, codex, telling) := fresh
  views.world.content == world.content &&
  canonicalValuesMatch views.battle.pack battle.pack &&
  views.narration.pack == narration.pack &&
  views.story.worldFingerprint == story.worldFingerprint &&
  views.story.definition == story.definition &&
  views.codex.worldFingerprint == codex.worldFingerprint &&
  views.codex.lore == codex.lore &&
  views.telling.worldFingerprint == telling.worldFingerprint &&
  views.telling.words == telling.words

private def detectsWorldPayloadErasure (views : PackBodies.Views) (fresh : FixtureViews) : Bool :=
  let erasedWorld := { views.world with content := .text "discarded" }
  !payloadsMatchFreshReaders { views with world := erasedWorld } fresh

private def budgetsMatchCumulativeReaders (views : PackBodies.Views) (cumulative : FixtureViews) : Bool :=
  let (world, battle, narration, story, codex, telling) := cumulative
  decide (views.world.budget = world.budget) &&
  decide (views.battle.budget = battle.budget) &&
  decide (views.narration.budget = narration.budget) &&
  decide (views.story.budget = story.budget) &&
  decide (views.codex.budget = codex.budget) &&
  decide (views.telling.budget = telling.budget)

private def nonWorldPackRoles : List Role := [.battle, .narration, .story, .codex, .telling]
private def localHelperRoles : List Role := [.battle, .narration, .story, .telling]

private def releaseRoleFault (role : Role) (bytes : ByteArray)
    (limits : Decode.Limits) (initial : Decode.St) : Option Err :=
  if role == .battle then battlePackFault bytes limits initial
  else if role == .narration then narrationPackFault bytes limits initial
  else if role == .story then storyPackFault bytes limits initial
  else if role == .telling then tellingPackFault bytes limits initial
  else none

private def prefixBudget (role : Role) (views : PackBodies.Views) : Decode.St :=
  if role == .battle then views.world.budget
  else if role == .narration then views.battle.budget
  else if role == .story then views.narration.budget
  else if role == .telling then views.codex.budget
  else {}

private def releaseParity (role : Role) (replacement : ByteArray) (expected : Err) : Bool :=
  let completePrefix := withPack role replacement
  errorIs (PackBodies.read completePrefix Decode.releaseLimits {}) expected &&
    decide (headerFault completePrefix Decode.releaseLimits {} = some expected)

private def truncatedPack (role : Role) : ByteArray :=
  (bytesOf role).extract 0 (Pack.headerLen role - 1)

private def badMagicPack (role : Role) : ByteArray :=
  mutate (bytesOf role) 0 0

private def wrongFormatAndBadMagicPack (role : Role) : ByteArray :=
  mutate (badMagicPack role) 4 (Role.format role - 1)

private def lowLimitParity (role : Role) : Bool :=
  match PackBodies.read bytesOf packLimits {} with
  | .error _ => false
  | .ok views =>
    let initial := prefixBudget role views
    let lowLimits := { Decode.releaseLimits with total := initial.total }
    let expected := .decodeLimitExceeded role
    errorIs (PackBodies.read bytesOf lowLimits {}) expected &&
      decide (releaseRoleFault role (bytesOf role) lowLimits initial = some expected)

private def invalidPriorMapsToRole (role : Role) : Bool :=
  let invalidPrior : Decode.St := { depth := 1 }
  errorIs (PackBodies.read bytesOf packLimits invalidPrior) (.packDecode .world) &&
    decide (releaseRoleFault role (bytesOf role) packLimits invalidPrior = some (.packDecode role))

#guard Role.packs == [.world, .battle, .narration, .story, .codex, .telling]
#guard worldPack.size == 872
#guard battlePack.size == 293
#guard narrationPack.size == 1387

#guard succeeds (WorldPackReader.read worldPack packLimits {})
#guard succeeds (BattlePackReader.read battlePack packLimits {})
#guard succeeds (Narration.read narrationPack packLimits {})
#guard succeeds (Story.read storyPack packLimits {})
#guard succeeds (Codex.read codexPack packLimits {})
#guard succeeds (Telling.read tellingPack packLimits {})

#guard match PackBodies.readWorld worldPack packLimits {} with
  | .ok world => world.sourceBytes == worldPack && stageMatchesReader world &&
      world.view.budget.total == 828 && world.view.budget.strings == 4
  | .error _ => false

#guard match stagedRemaining packLimits {} with
  | .ok remaining =>
    remaining.battle.budget.total == 1091 && remaining.battle.budget.strings == 4 &&
    remaining.narration.budget.total == 1777 && remaining.narration.budget.strings == 393 &&
    remaining.story.budget.total == 1793 && remaining.story.budget.strings == 393 &&
    remaining.codex.budget.total == 1801 && remaining.codex.budget.strings == 393 &&
    remaining.telling.budget.total == 1806 && remaining.telling.budget.strings == 393
  | .error _ => false

#guard match PackBodies.read bytesOf packLimits {} with
  | .error _ => false
  | .ok views =>
    views.world.budget.total == 828 && views.world.budget.strings == 4 &&
    views.battle.budget.total == 1091 && views.battle.budget.strings == 4 &&
    views.narration.budget.total == 1777 && views.narration.budget.strings == 393 &&
    views.story.budget.total == 1793 && views.story.budget.strings == 393 &&
    views.codex.budget.total == 1801 && views.codex.budget.strings == 393 &&
    views.telling.budget.total == 1806 && views.telling.budget.strings == 393 &&
    views.budget == views.telling.budget && views.budget.depth == 0 && views.budget.counts == []

-- Payload projections are checked against fresh reads; budgets use independent reads
-- chained through the same cumulative prefixes.
#guard match PackBodies.read preservationBytesOf packLimits {}, freshFixtureViews, prefixFixtureViews with
  | .ok views, some fresh, some cumulative =>
    payloadsMatchFreshReaders views fresh && detectsWorldPayloadErasure views fresh &&
      budgetsMatchCumulativeReaders views cumulative
  | _, _, _ => false

-- Each body fits alone at these limits. Cumulatively, total 1,805 rejects Telling while
-- string bytes 392 rejects Narration earlier.
#guard succeeds (WorldPackReader.read worldPack (limits 1805 392) {})
#guard succeeds (BattlePackReader.read battlePack (limits 1805 392) {})
#guard succeeds (Narration.read narrationPack (limits 1805 392) {})
#guard succeeds (Story.read storyPack (limits 1805 392) {})
#guard succeeds (Codex.read codexPack (limits 1805 392) {})
#guard succeeds (Telling.read tellingPack (limits 1805 392) {})
#guard errorIs (PackBodies.read bytesOf (limits 1805 393) {}) (.decodeLimitExceeded .telling)
#guard errorIs (PackBodies.read bytesOf (limits 1806 392) {}) (.decodeLimitExceeded .narration)
#guard headerFault bytesOf (limits 1805 393) {} == some (.decodeLimitExceeded .telling)
#guard headerFault bytesOf (limits 1806 392) {} == some (.decodeLimitExceeded .narration)
#guard headerFault bytesOf (limits 1817 406) { total := 11, strings := 13 } == none

#guard match PackBodies.read bytesOf (limits 1817 406) { total := 11, strings := 13 } with
  | .error _ => false
  | .ok views => views.budget.total == 1817 && views.budget.strings == 406 &&
      views.world.budget.total == 839 && views.world.budget.strings == 17

#guard errorIs (PackBodies.read bytesOf packLimits { depth := 1 }) (.packDecode .world)
#guard errorIs (PackBodies.read bytesOf packLimits { counts := [0] }) (.packDecode .world)
#guard errorIs (PackBodies.read bytesOf (limits 1806 393) { total := 1807 }) (.packDecode .world)
#guard errorIs (PackBodies.read bytesOf (limits 1806 393) { strings := 394 }) (.packDecode .world)

-- An earlier body error wins before any later role is inspected.
#guard errorIs
  (PackBodies.read
    (withWorldAndBattle (worldPack.push 0) (mutate (mutate battlePack 0 0) 4 16))
    packLimits {})
  (.trailingPackData .world)

-- The world reader is magic-first; the five release-prefixed readers are format-first.
#guard errorIs (PackBodies.read (withPack .world (mutate (mutate worldPack 0 0) 4 84)) packLimits {})
  (.packDecode .world)
#guard errorIs (PackBodies.read (withPack .battle (mutate (mutate battlePack 0 0) 4 16)) packLimits {})
  (.unsupportedPackFormat .battle)
#guard errorIs (PackBodies.read (withPack .world (mutate worldPack 14 84)) packLimits {})
  (.unsupportedPackFormat .world)

-- The five non-world routes are format-first. Each mutation is isolated behind complete
-- earlier fixtures so both routes must report the targeted role's actual refusal.
#guard nonWorldPackRoles.all fun role =>
  releaseParity role ByteArray.empty (.packDecode role) &&
  releaseParity role (truncatedPack role) (.packDecode role) &&
  releaseParity role (badMagicPack role) (.packDecode role) &&
  releaseParity role (wrongFormatAndBadMagicPack role) (.unsupportedPackFormat role) &&
  releaseParity role ((bytesOf role).push 0) (.trailingPackData role)

-- With the preceding budget carried in, both the aggregate and local release route fail
-- at the selected role. An invalid starting budget is rejected at World by the aggregate;
-- each local helper attributes its own refusal to the role it reads.
#guard localHelperRoles.all lowLimitParity
#guard localHelperRoles.all invalidPriorMapsToRole

end PackBodiesTests
