import Aincrad.Content.Release

open Aincrad.Content

namespace ReleaseReaderTests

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
