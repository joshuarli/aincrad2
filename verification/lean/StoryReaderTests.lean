import Aincrad.Content.Story
import Aincrad.Content.Release

open Aincrad.Content
open Aincrad.Content.Story

namespace StoryReaderTests

private def limits (container total strings depth : Nat) : Decode.Limits :=
  ⟨container, total, strings, depth⟩

private def nibble (char : Char) : Nat :=
  if char.toNat ≥ 48 && char.toNat ≤ 57 then char.toNat - 48 else char.toNat - 87

private partial def decodeHex : List Char → Array UInt8 → Array UInt8
  | high :: low :: rest, bytes =>
    decodeHex rest (bytes.push ((nibble high * 16 + nibble low).toUInt8))
  | _, bytes => bytes

private def fromHex (hex : String) : ByteArray := ByteArray.mk (decodeHex hex.toList #[])

-- A complete format-9 pack emitted by the production StoryPack::to_bytes path.
private def sampleHex : String :=
  "4132535409000000000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f0208637265617475" ++
  "726505c38969726502086372656174757265056669727374ffffffff0f05c389697265047a65726f0001036d65740405" ++
  "636f756e740000056f776e65720108637265617475726501046661637402000567726f757003086372656174757265ff" ++
  "ff030101010a616c6c2d76616c7565730a00ffffffff0f0001000000feffffff0f0100010102ffff03ffffffff0f03ff" ++
  "ffffff0f040300ffffffff0f040201010300050100000502ffff03ffffffff0f00000407657069736f64650805737461" ++
  "7274020761727269766564036d657401056163746f7202046c656164056f7468657201010776697369626c6504000573" ++
  "7461727400010573746172740002057374617274ffffffff0f03057374617274010100010001046c6566740572696768" ++
  "74046c656164056f746865720101ffffffff0f0361637400000000010100000000000c636f6d706c69636174696f6e00" ++
  "00000001020000000000047475726e00000000010300000000000a7265736f6c7574696f6e0000000001040000000000" ++
  "0961667465726d6174680000000001050000000000076665656c696e67000000000106000000000008756e7068617365" ++
  "64000000000000000000000107616273656e6365000000000000000000000573746172740666696e6973680102046c65" ++
  "6164056f7468657201056f74686572ffffffff0f01ffffffff0f02046c65616401086372656174757265056f74686572" ++
  "00ffff03ffffffff0f010201046c6561640f54686579206d657420c3896972652e010c616e64207b6e7d206d6f726501" ++
  "056f746865720e41207365636f6e64206c696e652e00050007636f6d70616e790104776f726b020c636f6e7365717565" ++
  "6e6365730305726561636804056e657276650100010666616d696c79ffff0302066c6561646572046c6561640001ff06" ++
  "6f7468657273056f74686572010002046c656164056f7468657201ffffffff0f0112412077696e74657227732070726f" ++
  "6d6973652054686579206b6570742069742c2064657370697465207468652073746f726d2e010cc3896972652c206461" ++
  "79203401036163740f54686520666972737420626561742e01076665656c696e670e546865206c61737420626561742e" ++
  "0300010361637408666f72206c6f766501000b616e206f6c6420646562740201047475726e097468652073746f726d01" ++
  "15546865207265636f72642069732073696c656e742e03000a7265736f6c7574696f6e0d5468657920656e6475726564" ++
  "2e01135468652070726f6d697365206c61707365642e021049742072656d61696e73206f70656e2e0568616269740000" ++
  "000000000000000101000000000000066d6f6d656e74000000000000000000010200000000000008696e666572726564" ++
  "000000000000000000000000000000000e6c617465722074686174206461790c746865206e657874206461790e616674" ++
  "6572207b6e7d20646179730d746865206461792061667465720e7b6e7d2064617973206c617465720c616e64207b6e7d" ++
  "206d6f7265022c200520616e64200200076174206461776eff0b6174206d69646e6967687411416c736f207468697320" ++
  "73747265746368"

private def sample : ByteArray := fromHex sampleHex

private def maximum : Nat := 4294967295
private def maximumU16 : Nat := 65535
private def minimumI32 : Int := -2147483648
private def maximumI32 : Int := 2147483647

private def fingerprint : ByteArray := ByteArray.mk #[
  0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
  16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31
]

private def fullStage : StageDef := {
  name := "start",
  kinds := ["arrived", "met"],
  binds := [{ field := "actor", variables := ["lead", "other"], whole := true }],
  filters := ["visible"],
  links := [
    { kind := .because, stage := "start", minutes := 0 },
    { kind := .directlyBecause, stage := "start", minutes := 0 },
    { kind := .after, stage := "start", minutes := maximum },
    { kind := .within, stage := "start", minutes := 1 }
  ],
  phase := some .setup,
  optional := true,
  many := false,
  pairs := [{ fields := ("left", "right"), variables := ("lead", "other") }],
  unordered := true,
  horizonMinutes := some maximum
}

private def simpleStage (name : String) (phase : Option Phase) : StageDef := {
  name, kinds := [], binds := [], filters := [], links := [], phase,
  optional := false, many := false, pairs := [], unordered := false, horizonMinutes := none
}

private def emptyPattern (name : String) (form : Option Form) (episode : Option EpisodeDef) : PatternDef := {
  name, stages := [], negatives := [], tally := none, cast := [], weight := 0, cooldownMinutes := 0,
  required := false, told := [], history := [], form, family := none, stakes := 0, roles := [], identity := [],
  episodeGapMinutes := none, episode
}

private def expectedEpisode : EpisodeDef := {
  title := "A winter's promise",
  lead := "They kept it, despite the storm.",
  dek := some "Éire, day 4",
  beats := [{ stage := "act", text := "The first beat." }],
  feels := [{ stage := "feeling", text := "The last beat." }],
  whys := [
    { kind := .motive, source := some "act", text := "for love" },
    { kind := .precedent, source := none, text := "an old debt" },
    { kind := .circumstance, source := some "turn", text := "the storm" }
  ],
  whyGap := some "The record is silent.",
  outcomes := [
    { when := .stage "resolution", text := "They endured." },
    { when := .lapsed, text := "The promise lapsed." },
    { when := .open_, text := "It remains open." }
  ]
}

private def expectedDetailedPattern : PatternDef := {
  name := "episode",
  stages := [
    fullStage,
    simpleStage "act" (some .act),
    simpleStage "complication" (some .complication),
    simpleStage "turn" (some .turn),
    simpleStage "resolution" (some .resolution),
    simpleStage "aftermath" (some .aftermath),
    simpleStage "feeling" (some .feeling),
    simpleStage "unphased" none
  ],
  negatives := [{ stage := simpleStage "absence" none, between := ("start", "finish") }],
  tally := some { per := ["lead", "other"], distinct := some "other", atLeast := maximum, spanMinutes := some maximum },
  cast := [
    { varName := "lead", asDomain := some "creature" },
    { varName := "other", asDomain := none }
  ],
  weight := maximumU16,
  cooldownMinutes := maximum,
  required := true,
  told := [
    { castVariables := ["lead"], text := "They met Éire.", many := some "and {n} more" },
    { castVariables := ["other"], text := "A second line.", many := none }
  ],
  history := [
    { chapter := .company, text := "company" },
    { chapter := .work, text := "work" },
    { chapter := .consequences, text := "consequences" },
    { chapter := .reach, text := "reach" },
    { chapter := .nerve, text := "nerve" }
  ],
  form := some .episode,
  family := some "family",
  stakes := maximumU16,
  roles := [
    { name := "leader", varName := "lead", optional := false, many := some 255 },
    { name := "others", varName := "other", optional := true, many := none }
  ],
  identity := ["lead", "other"],
  episodeGapMinutes := some maximum,
  episode := some expectedEpisode
}

private def expectedDefinition : ProgramDef := {
  domains := ["creature", "Éire"],
  constants := [
    { domain := "creature", name := "first", id := maximum },
    { domain := "Éire", name := "zero", id := 0 }
  ],
  schemas := [{
    kind := "met",
    fields := [
      { name := "count", valueType := .number, optional := false },
      { name := "owner", valueType := .id "creature", optional := true },
      { name := "fact", valueType := .fact, optional := false },
      { name := "group", valueType := .group "creature" maximumU16, optional := true }
    ],
    caused := true
  }],
  tables := [{
    name := "all-values",
    values := [
      .number minimumI32,
      .number (-1),
      .number 0,
      .number maximumI32,
      .bool false,
      .bool true,
      .entity { domain := maximumU16, id := maximum },
      .event maximum,
      .fact [
        .number minimumI32,
        .fact [.bool true, .event 0],
        .group [{ domain := 0, id := 0 }]
      ],
      .group [{ domain := maximumU16, id := maximum }, { domain := 0, id := 0 }]
    ]
  }],
  patterns := [
    expectedDetailedPattern,
    emptyPattern "habit" (some .habit) none,
    emptyPattern "moment" (some .moment) none,
    emptyPattern "inferred" none none
  ],
  glue := {
    sameDay := "later that day",
    oneDay := "the next day",
    days := "after {n} days",
    dayAfter := "the day after",
    daysAfter := "{n} days later",
    more := "and {n} more",
    separator := ", ",
    lastSeparator := " and ",
    dayParts := [(0, "at dawn"), (255, "at midnight")],
    alsoThisStretch := "Also this stretch"
  }
}

private def emptyPack : ByteArray := fromHex
  "41325354090000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000"

private def emptyGlue : Glue := {
  sameDay := "", oneDay := "", days := "", dayAfter := "", daysAfter := "",
  more := "", separator := "", lastSeparator := "", dayParts := [], alsoThisStretch := ""
}

private def zeroFingerprint : ByteArray := ByteArray.mk (Array.replicate 32 0)

private def eventBody (payload : ByteArray) : ByteArray :=
  emptyPack.extract 0 43 ++ ByteArray.mk #[1, 0, 1, 3] ++ payload

private def eventPack (payload : ByteArray) : ByteArray :=
  eventBody payload ++ ByteArray.mk (Array.replicate 11 0)

private def eventZero : ByteArray := eventPack (ByteArray.mk #[0])
private def eventMaximum : ByteArray := eventPack (ByteArray.mk #[255, 255, 255, 255, 15])
private def eventMissingPayload : ByteArray := eventBody (ByteArray.mk #[])
private def eventOverflowPayload : ByteArray :=
  eventPack (ByteArray.mk #[128, 128, 128, 128, 16])

private def eventDefinition (id : Nat) : ProgramDef := {
  domains := [], constants := [], schemas := [],
  tables := [{ name := "", values := [.event id] }],
  patterns := [], glue := emptyGlue
}

private def mutate (bytes : ByteArray) (index value : Nat) : ByteArray := bytes.set! index value.toUInt8

private def replaceRange (bytes : ByteArray) (start stop : Nat) (replacement : ByteArray) : ByteArray :=
  (bytes.extract 0 start ++ replacement) ++ bytes.extract stop bytes.size

private def badU64Length : ByteArray := replaceRange sample 40 41 (ByteArray.mk #[
  0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x02
])

private def summary (view : Story.View) :=
  (view.worldFingerprint, view.definition, view.budget.total, view.budget.strings,
    view.budget.depth, view.budget.counts)

private def errorIs (result : Except Story.ReadError Story.View) (expected : Story.ReadError) : Bool :=
  match result with
  | .error actual => actual == expected
  | .ok _ => false

private def successIs (result : Except Story.ReadError Story.View)
    (expected : ByteArray × ProgramDef × Nat × Nat × Nat × List Nat) : Bool :=
  match result with
  | .ok view => summary view == expected
  | .error _ => false

#guard successIs (Story.read sample (limits 17 383 740 11) {})
  (fingerprint, expectedDefinition, 383, 740, 0, [])
#guard successIs (Story.read sample Decode.releaseLimits {})
  (fingerprint, expectedDefinition, 383, 740, 0, [])
#guard successIs (Story.read sample (limits 17 399 740 11) { total := 16 })
  (fingerprint, expectedDefinition, 399, 740, 0, [])
#guard errorIs (Story.read sample (limits 16 383 740 11) {}) (.limit .containerItems 16)
#guard errorIs (Story.read sample (limits 17 382 740 11) {}) (.limit .totalItems 382)
#guard errorIs (Story.read sample (limits 17 383 739 11) {}) (.limit .stringBytes 739)
#guard errorIs (Story.read sample (limits 17 383 740 10) {}) (.limit .depth 10)
#guard successIs (Story.read sample (limits 17 399 740 11) { total := 16, strings := 0 })
  (fingerprint, expectedDefinition, 399, 740, 0, [])
#guard errorIs (Story.read sample (limits 17 398 740 11) { total := 16 }) (.limit .totalItems 398)
#guard errorIs (Story.read sample (limits 17 399 739 11) { strings := 0 }) (.limit .stringBytes 739)

#guard successIs (Story.read emptyPack (limits 17 16 0 11) {})
  (ByteArray.mk (Array.replicate 32 0), {
    domains := [], constants := [], schemas := [], tables := [], patterns := [],
    glue := emptyGlue
  }, 16, 0, 0, [])

#guard successIs (Story.read eventZero (limits 10 20 0 6) {})
  (zeroFingerprint, eventDefinition 0, 20, 0, 0, [])
#guard successIs (Story.read eventMaximum (limits 10 20 0 6) {})
  (zeroFingerprint, eventDefinition maximum, 20, 0, 0, [])
#guard successIs (Story.read eventZero (limits 10 20 0 7) {})
  (zeroFingerprint, eventDefinition 0, 20, 0, 0, [])
#guard successIs (Story.read eventMaximum (limits 10 20 0 7) {})
  (zeroFingerprint, eventDefinition maximum, 20, 0, 0, [])
#guard errorIs (Story.read eventZero (limits 10 20 0 5) {}) (.limit .depth 5)
#guard errorIs (Story.read eventMaximum (limits 10 20 0 5) {}) (.limit .depth 5)
#guard errorIs (Story.read eventMissingPayload (limits 10 20 0 6) {}) .decode
#guard errorIs (Story.read eventOverflowPayload (limits 10 20 0 6) {}) .decode

#guard errorIs (Story.read sample (limits 17 1000 1000 128) { depth := 1 }) .invalidBudget
#guard errorIs (Story.read sample (limits 17 1000 1000 128) { counts := [0] }) .invalidBudget
#guard errorIs (Story.read sample (limits 17 1000 1000 128) { total := 1001 }) .invalidBudget
#guard errorIs (Story.read sample (limits 17 1000 1000 128) { strings := 1001 }) .invalidBudget

#guard errorIs (Story.read (sample.extract 0 7) (limits 17 1000 1000 128) {}) .decode
#guard errorIs (Story.read (sample.extract 0 39) (limits 17 1000 1000 128) {}) .decode
#guard errorIs (Story.read (mutate sample 0 0) (limits 17 1000 1000 128) {}) .decode
#guard errorIs (Story.read (mutate sample 4 10) (limits 17 1000 1000 128) {}) (.unsupportedFormat 10)
#guard errorIs (Story.read (mutate (sample.extract 0 7) 4 10) (limits 17 1000 1000 128) {}) .decode
#guard errorIs (Story.read (sample.extract 0 (sample.size - 1)) (limits 17 1000 1000 128) {}) .decode
#guard errorIs (Story.read (sample.push 0) (limits 17 1000 1000 128) {}) (.trailing 1)

#guard errorIs (Story.read (mutate sample 101 4) (limits 17 1000 1000 7) {}) .decode
#guard errorIs (Story.read (mutate sample 101 4) (limits 17 1000 1000 6) {}) (.limit .depth 6)
#guard errorIs (Story.read (mutate sample 161 6) (limits 17 1000 1000 7) {}) .decode
#guard errorIs (Story.read (mutate sample 161 6) (limits 17 1000 1000 6) {}) (.limit .depth 6)
#guard errorIs (Story.read (mutate sample 102 2) (limits 17 1000 1000 128) {}) .decode
#guard errorIs (Story.read (mutate sample 692 2) (limits 17 1000 1000 128) {}) .decode
#guard errorIs (Story.read (mutate sample 145 4) (limits 17 1000 1000 128) {}) .decode
#guard errorIs (Story.read (mutate sample 76 16) (limits 17 1000 1000 128) {}) .decode
#guard errorIs (Story.read badU64Length (limits 17 1000 1000 128) {}) .decode
#guard errorIs (Story.read (mutate sample 42 255) (limits 17 1000 1000 128) {}) .decode

/- The release route checks its format-first framing result before mapping body failures. -/
#guard storyPackFault emptyPack (limits 17 16 0 11) {} == none
#guard storyPackFault (emptyPack.push 0) Decode.releaseLimits {} == some (.trailingPackData .story)
#guard storyPackFault emptyPack (limits 0 16 0 11) {} == some (.decodeLimitExceeded .story)
#guard storyPackFault (mutate (mutate emptyPack 0 0) 4 10) Decode.releaseLimits {} ==
  some (.unsupportedPackFormat .story)
#guard storyPackFault (mutate emptyPack 0 0) Decode.releaseLimits {} == some (.packDecode .story)
#guard storyPackFault emptyPack Decode.releaseLimits { depth := 1 } == some (.packDecode .story)

end StoryReaderTests
