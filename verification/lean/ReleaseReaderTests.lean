import Aincrad.Content.Release

open Aincrad.Content
open Aincrad.Content.Json

namespace ReleaseReaderTests

private def hexNibble (c : Char) : Nat :=
  if 48 ≤ c.toNat && c.toNat ≤ 57 then c.toNat - 48
  else if 97 ≤ c.toNat && c.toNat ≤ 102 then c.toNat - 87
  else c.toNat - 55

private def bytesFromHexPairs : List Char → ByteArray → ByteArray
  | high :: low :: rest, bytes =>
      bytesFromHexPairs rest (bytes.push ((16 * hexNibble high + hexNibble low).toUInt8))
  | _, bytes => bytes

private def bytesFromHex (hex : String) : ByteArray :=
  bytesFromHexPairs hex.toList ByteArray.empty

private def emptyBattleFrame : ByteArray := bytesFromHex (
    "413242501100000002f4036464d804fa0102020264d00fd804a006ac0203c801e807c801059003880ef015f403f403048827b009c801e012c03efa01" ++
    "8827f80a98119003c801dc0b02ee05000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000"
  )

private def fullBattleFrame : ByteArray := bytesFromHex (
    "413242501100000002f4036464d804fa0102020264d00fd804a006ac0203c801e807c801059003880ef015f403f403048827b009c801e012c03efa01" ++
    "8827f80a98119003c801dc0b02ee050104776f726b02057469746c65ffff03800101057068617365ffff0380017f01ff02ffffffff0ffeffffff0fff" ++
    "ffffff0fff0102ffff030101720101660101016709c3a9e59cb0f09f90be02017affffffffffffffffffffffffffffffffffffffffffffffffffffff" ++
    "ffffffffff01610000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000003000473616d650473616d" ++
    "6501046174747201036361700100000200ffffffffff0f01fffeffffff0f000000008001ff010000000000000001000000000000000100010101ffff" ++
    "030100020000000000000000000000000000010000000000000000000000000000000200000000000000010000000000000000000000000000000000" ++
    "0000010000000001000104736c6f74010000020177ff00ff01ff02ffff03050801ffff0301ff0207ffff030101ffff03010101770161ff0101ffff03" ++
    "01ffff030101fffeffffff0fff0204000000000001000001046974656d0102ffffffff0f000000000000000000000100ffffffff0f030c0806140000" ++
    "02000112030701ffff030113ff012101ffff03010200000000000000000000000101ff01017301ffff0301ffffffffff0f0001010101ffff03010101" ++
    "040680010117010b0118017f04000a0109020301ffff03010101016d0100000100010000000101640104020bffff03011001ffff030801ffff0301ff" ++
    "ff03010a010306080101010000d00f0000000000000000000000000000000000000100000000000001000001ffff01ff011d0101ffff03800101ffff" ++
    "ffffff0ffeffffff0f0201ff010406080a0c0e10121416181a1c1effff03ffffffff0f80017f000104626f7373ffff030180010101ffff03018001ff" ++
    "ff03800101ffff030103706174ffff0301ffff030464726f70"
  )

private def trailingControlBattleFrame : ByteArray :=
  ((fullBattleFrame.push 0).push 128).push 255

private def emptyWorldFrame : ByteArray := bytesFromHex (
    "4132504b55000000000474657374550000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000f403f403" ++
    "f40302040202ee050704040204080202f403880ea40dc00cf80ab009cc08e008f805e8078407c806a006bc05a006f4038c01786e5a50463c" ++
    "2814a0017c7448444034302c8c013c3828880ea006a006c00ce807cf0fe807d00fcf0ff403f403c801f40304cf0fe807a805d00fb0096432" ++
    "038c06e807d804c00cb009e012d00fb009d00f80c2d72fa08d06c03edc0bc801a038d00f07f403640202030202f4030302020164d804a006" ++
    "a00600ac02f403031e0a90033cc801fa01c8010a030802070403028a05d804e807f403640000000000000000000000000000000000000000" ++
    "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "00000000000000000000000000000000000000000000000000000000e8070000000000000000000000000000000000000000000000000000" ++
    "0000000000000000000000000000000000000000000000000000000000000000"
  )

private def populatedWorldFrame : ByteArray := bytesFromHex (
    "4132504b55000000000474657374550000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000f403f403" ++
    "f40302040202ee050704040204080202f403880ea40dc00cf80ab009cc08e008f805e8078407c806a006bc05a006f4038c01786e5a50463c" ++
    "2814a0017c7448444034302c8c013c3828880ea006a006c00ce807cf0fe807d00fcf0ff403f403c801f40304cf0fe807a805d00fb0096432" ++
    "038c06e807d804c00cb009e012d00fb009d00f80c2d72fa08d06c03edc0bc801a038d00f07f403640202030202f4030302020164d804a006" ++
    "a00600ac02f403031e0a90033cc801fa01c8010a030802070403028a05d804e807f403640000000000000000000000000000000001000100" ++
    "00000000000000000000000000000000000100047761727904776172790200010457617279f9000000000106e5a495e8b7af000100056375" ++
    "7276650000081200000000000000000000000002000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000100" ++
    "0b73686f727420626c6164650b53686f727420426c6164650100066e6f626f6479064e6f626f6479141400000100057b6167657d01047269" ++
    "636501000106e998bfe5b29a0006e998bfe5b590000014000000000000030100910c06e5889de5a49c000000000000000000000000000000" ++
    "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000" ++
    "0000000000000000000000000000c1020000000000000000000000000000000000000106e998bfe5b29a0000000000000000000000000000" ++
    "00000000000000000000000000000000000000000000000000"
  )

private def member (value : Json.JV) (key : String) : Option Json.JV :=
  match value with
  | .obj fields => (fields.find? (fun entry => entry.1 == key)).map Prod.snd
  | _ => none

private def fieldIsText (value : Json.JV) (key expected : String) : Bool :=
  match member value key with
  | some (.str actual) => actual == expected
  | _ => false

private def fieldIsInt (value : Json.JV) (key : String) (expected : Int) : Bool :=
  match member value key with
  | some (.int actual) => actual == expected
  | _ => false

private def textList : List Json.JV → Option (List String)
  | [] => some []
  | .str value :: rest => (textList rest).map (value :: ·)
  | _ => none

private def fieldIsTexts (value : Json.JV) (key : String) (expected : List String) : Bool :=
  match member value key with
  | some (.arr values) => textList values == some expected
  | _ => false

private def fullProjectionMatches (pack : Json.JV) : Bool :=
  fieldIsText pack "name" "é地🐾" &&
  fieldIsTexts pack "attributes" ["attr"] &&
  fieldIsTexts pack "capacities" ["cap"] &&
  fieldIsTexts pack "slots" ["slot"] &&
  match member pack "abilities", member pack "work", member pack "bodies" with
  | some (.arr [ability]), some (.arr [work]), some (.arr [body]) =>
      fieldIsText ability "shape" "Enemy" &&
      fieldIsText ability "target" "Enemy" &&
      fieldIsText work "name" "work" &&
      fieldIsText work "kind" "Stalk" &&
      fieldIsInt work "challenge" 128 &&
      match member body "parts" with
      | some (.arr [left, right]) =>
          fieldIsText left "side" "Left" && fieldIsText right "side" "Right"
      | _ => false
  | _, _, _ => false

private def limits (container total strings depth : Nat) : Decode.Limits :=
  ⟨container, total, strings, depth⟩

private def battleFrame : ByteArray := ByteArray.mk #[
  0x41, 0x32, 0x42, 0x50, 0x11, 0x00, 0x00, 0x00
]

private def badFormatBadMagic : ByteArray := ByteArray.mk #[
  0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00
]

private def badMagicCorrectFormat : ByteArray := ByteArray.mk #[
  0x00, 0x00, 0x00, 0x00, 0x11, 0x00, 0x00, 0x00
]

private def withBattle (battle : ByteArray) : Role → ByteArray
  | .world => emptyWorldFrame
  | .battle => battle
  | _ => ByteArray.empty

private def withTrailingBattle (tail : UInt8) : Role → ByteArray
  | .world => emptyWorldFrame
  | .battle => fullBattleFrame.push tail
  | .narration => badFormatBadMagic
  | _ => ByteArray.empty

private def withTrailingControl : Role → ByteArray
  | .world => emptyWorldFrame
  | .battle => trailingControlBattleFrame
  | .narration => badFormatBadMagic
  | _ => ByteArray.empty

private def withWorldAndBattle (world battle : ByteArray) : Role → ByteArray
  | .world => world
  | .battle => battle
  | _ => ByteArray.empty

private def mutate (bytes : ByteArray) (index value : Nat) : ByteArray :=
  bytes.set! index value.toUInt8

private def badWorldMagicWrongFormat : ByteArray := ByteArray.mk #[
  0x00, 0x00, 0x00, 0x00, 0x56, 0x00, 0x00, 0x00
]

private def goodWorldMagicWrongFormat : ByteArray := ByteArray.mk #[
  0x41, 0x32, 0x50, 0x4b, 0x56, 0x00, 0x00, 0x00
]

/- Native World loading checks magic before the frame format, unlike the other
release pack routes. Complete body decoding then checks EOF before meta.format. -/
#guard worldPackFault badWorldMagicWrongFormat Decode.releaseLimits {} == some (.packDecode .world)
#guard worldPackFault goodWorldMagicWrongFormat Decode.releaseLimits {} == some (.unsupportedPackFormat .world)
#guard emptyWorldFrame.size == 872
#guard populatedWorldFrame.size == 1033
#guard worldPackFault emptyWorldFrame Decode.releaseLimits {} == none
#guard worldPackFault populatedWorldFrame Decode.releaseLimits {} == none
#guard (match WorldPackReader.read emptyWorldFrame Decode.releaseLimits {} with
  | .ok view => view.budget.total == 828 && view.budget.strings == 4
  | .error _ => false)
#guard (match WorldPackReader.read populatedWorldFrame Decode.releaseLimits {} with
  | .ok view => view.budget.total == 915 && view.budget.strings == 94
  | .error _ => false)
#guard worldPackFault (mutate emptyWorldFrame 14 84) Decode.releaseLimits {} ==
  some (.unsupportedPackFormat .world)
#guard worldPackFault ((mutate emptyWorldFrame 14 84).push 0) Decode.releaseLimits {} ==
  some (.trailingPackData .world)
#guard worldPackFault (emptyWorldFrame.push 0) Decode.releaseLimits {} ==
  some (.trailingPackData .world)
#guard worldPackFault (emptyWorldFrame.extract 0 (emptyWorldFrame.size - 1)) Decode.releaseLimits {} ==
  some (.packDecode .world)

/- The route accounts the whole body with the supplied local budget and keeps
prior counters. -/
#guard worldPackFault emptyWorldFrame { Decode.releaseLimits with total := 828, strings := 4 } {} == none
#guard worldPackFault emptyWorldFrame { Decode.releaseLimits with total := 827, strings := 4 } {} ==
  some (.decodeLimitExceeded .world)
#guard worldPackFault emptyWorldFrame Decode.releaseLimits { total := 17, strings := 3 } == none
#guard (match WorldPackReader.read emptyWorldFrame Decode.releaseLimits { total := 17, strings := 3 } with
  | .ok view => view.budget.total == 845 && view.budget.strings == 7
  | .error _ => false)
#guard worldPackFault emptyWorldFrame Decode.releaseLimits { depth := 1 } == some (.packDecode .world)

/- A complete World body is routed before Battle; malformed World bytes win
over a simultaneous Battle refusal, while a valid World lets that refusal through. -/
#guard headerFault (withWorldAndBattle badWorldMagicWrongFormat battleFrame) == some (.packDecode .world)
#guard headerFault (withWorldAndBattle (emptyWorldFrame.extract 0 (emptyWorldFrame.size - 1)) battleFrame) ==
  some (.packDecode .world)
#guard headerFault (withWorldAndBattle (emptyWorldFrame.push 0) battleFrame) ==
  some (.trailingPackData .world)
#guard headerFault (withWorldAndBattle emptyWorldFrame battleFrame) == some (.packDecode .battle)
#guard headerFault (withWorldAndBattle populatedWorldFrame battleFrame) == some (.packDecode .battle)

/- The frozen controls retain both a small body and a nonempty body. The decoded
projection checks UTF-8, vectors, nested ability fields, work data, and body parts. -/
#guard (match BattlePackReader.read emptyBattleFrame Decode.releaseLimits {} with
  | .ok view => view.budget.total == 263 && view.budget.strings == 0 &&
      fieldIsText view.pack "name" "" && fieldIsTexts view.pack "attributes" [] &&
      fieldIsTexts view.pack "abilities" []
  | .error _ => false)
#guard (match BattlePackReader.read fullBattleFrame Decode.releaseLimits {} with
  | .ok view => view.budget.total == 737 && view.budget.strings == 68 &&
      fullProjectionMatches view.pack
  | .error _ => false)

/- Both accepted bodies also pass the release wrapper and header route. The
route then reaches the next listed pack, whose empty bytes are a known refusal. -/
#guard battlePackFault emptyBattleFrame Decode.releaseLimits {} == none
#guard battlePackFault fullBattleFrame Decode.releaseLimits {} == none
#guard headerFault (withBattle emptyBattleFrame) == some (.packDecode .narration)
#guard headerFault (withBattle fullBattleFrame) == some (.packDecode .narration)

/- Every one-byte tail value retained by the trailing control remains a Battle
body refusal, ahead of a malformed later narration pack. -/
#guard headerFault (withTrailingBattle 0) == some (.trailingPackData .battle)
#guard headerFault (withTrailingBattle 128) == some (.trailingPackData .battle)
#guard headerFault (withTrailingBattle 255) == some (.trailingPackData .battle)
#guard headerFault withTrailingControl == some (.trailingPackData .battle)

/- The wrapper preserves release format-first precedence before the standalone
BattlePack reader checks magic and parses the full body. -/
#guard battlePackFault badFormatBadMagic Decode.releaseLimits {} ==
  some (.unsupportedPackFormat .battle)
#guard battlePackFault badMagicCorrectFormat Decode.releaseLimits {} ==
  some (.packDecode .battle)
#guard battlePackFault battleFrame Decode.releaseLimits {} ==
  some (.packDecode .battle)

/- Full-body limits and invalid model-only budget state remain distinct at the
release boundary. -/
#guard battlePackFault battleFrame (limits 65536 2000000 67108864 0) {} ==
  some (.decodeLimitExceeded .battle)
#guard battlePackFault battleFrame Decode.releaseLimits { depth := 1 } ==
  some (.packDecode .battle)

/- The complete World route retains the selected graph check before Battle. -/
#guard (match Body.read emptyWorldFrame (Pack.headerLen .world) with
  | .graph graph => Body.graphFault graph == none
  | _ => false)
#guard headerFault (withBattle battleFrame) == some (.packDecode .battle)
#guard headerFault (withBattle badFormatBadMagic) ==
  some (.unsupportedPackFormat .battle)

end ReleaseReaderTests
