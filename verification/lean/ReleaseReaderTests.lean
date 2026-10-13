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

private def worldOpaque : ByteArray := ByteArray.mk #[
  0x41, 0x32, 0x50, 0x4b, 0x55, 0x00, 0x00, 0x00, 0x01
]

private def withBattle (battle : ByteArray) : Role → ByteArray
  | .world => worldOpaque
  | .battle => battle
  | _ => ByteArray.empty

private def withTrailingBattle (tail : UInt8) : Role → ByteArray
  | .world => worldOpaque
  | .battle => fullBattleFrame.push tail
  | .narration => badFormatBadMagic
  | _ => ByteArray.empty

private def withTrailingControl : Role → ByteArray
  | .world => worldOpaque
  | .battle => trailingControlBattleFrame
  | .narration => badFormatBadMagic
  | _ => ByteArray.empty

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

/- The route checks an opaque-but-accepted earlier World body, then refuses the
Battle body before visiting later packs. -/
#guard (match Body.read worldOpaque (Pack.headerLen .world) with
  | .opaque => true
  | _ => false)
#guard headerFault (withBattle battleFrame) == some (.packDecode .battle)
#guard headerFault (withBattle badFormatBadMagic) ==
  some (.unsupportedPackFormat .battle)

end ReleaseReaderTests
