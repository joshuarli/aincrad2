import Aincrad.Content.Release

open Aincrad.Content

namespace TellingReaderTests

private def limits (container total strings depth : Nat) : Decode.Limits :=
  ⟨container, total, strings, depth⟩

private def sample : ByteArray := ByteArray.mk #[
  0x41, 0x32, 0x54, 0x4c, 0x05, 0x00, 0x00, 0x00,
  0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20,
  0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20,
  0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20,
  0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20,
  0x02, 0x03, 0x6f, 0x6e, 0x65, 0x0e, 0x7b, 0x77,
  0x68, 0x6f, 0x7d, 0x20, 0x72, 0x65, 0x73, 0x74,
  0x73, 0x20, 0xc3, 0x89, 0x00, 0x04, 0x6d, 0x61,
  0x6e, 0x79, 0x0a,
  0x7b, 0x77, 0x68, 0x6f, 0x7d, 0x20, 0x72, 0x65,
  0x73, 0x74, 0x01, 0x08, 0x65, 0x76, 0x65, 0x72,
  0x79, 0x6f, 0x6e, 0x65, 0x01, 0x0b, 0x7b, 0x77,
  0x68, 0x6f, 0x7d, 0x20, 0x66, 0x65, 0x6c, 0x6c,
  0x2e, 0x01, 0xdc, 0x0b, 0x01, 0x06, 0x65, 0x6e,
  0x64, 0x69, 0x6e, 0x67, 0x06, 0x00, 0x01, 0x02,
  0x03, 0x04, 0x05
]

private def expectedWords : Telling.Words := {
  templates := [
    { name := "one", text := "{who} rests É", many := none },
    { name := "many", text := "{who} rest", many := some "everyone" }
  ],
  sentences := ["{who} fell."],
  stakes := [1500],
  families := ["ending"],
  frames := [.chose, .acted, .answered, .reacted, .befell, .settled]
}

private def emptyPack : ByteArray := ByteArray.mk #[
  0x41, 0x32, 0x54, 0x4c, 0x05, 0x00, 0x00, 0x00,
  0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
  0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
  0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
  0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
  0x00, 0x00, 0x00, 0x00, 0x00
]

private def framesOnly : ByteArray := ByteArray.mk #[
  0x41, 0x32, 0x54, 0x4c, 0x05, 0x00, 0x00, 0x00,
  0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
  0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
  0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
  0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
  0x00, 0x00, 0x00, 0x00, 0x06, 0x00, 0x01, 0x02,
  0x03, 0x04, 0x05
]

private def tellingHeader : Array UInt8 :=
  #[0x41, 0x32, 0x54, 0x4c, 0x05, 0x00, 0x00, 0x00] ++ Array.replicate 32 0

private def unknownFrameMinimal : ByteArray :=
  ByteArray.mk (tellingHeader ++ #[0x00, 0x00, 0x00, 0x00, 0x01, 0x06])

private def knownFrameMinimal : ByteArray :=
  ByteArray.mk (tellingHeader ++ #[0x00, 0x00, 0x00, 0x00, 0x01, 0x00])

private def unknownFrameU32Max : ByteArray :=
  ByteArray.mk (tellingHeader ++ #[0x00, 0x00, 0x00, 0x00, 0x01, 0xff, 0xff, 0xff, 0xff, 0x0f])

private def malformedFrameU32 : ByteArray :=
  ByteArray.mk (tellingHeader ++ #[0x00, 0x00, 0x00, 0x00, 0x01, 0xff, 0xff, 0xff, 0xff, 0x10])

private def mutate (bytes : ByteArray) (index value : Nat) : ByteArray :=
  bytes.set! index value.toUInt8

private def replaceRange (bytes : ByteArray) (start stop : Nat) (replacement : ByteArray) : ByteArray :=
  (bytes.extract 0 start ++ replacement) ++ bytes.extract stop bytes.size

private def errorIs (result : Except Telling.ReadError Telling.View) (expected : Telling.ReadError) : Bool :=
  match result with
  | .error actual => actual == expected
  | .ok _ => false

private def successIs (result : Except Telling.ReadError Telling.View)
    (expected : ByteArray × Telling.Words × Nat × Nat × Nat × List Nat) : Bool :=
  match result with
  | .ok view =>
    (view.worldFingerprint, view.words, view.budget.total, view.budget.strings,
      view.budget.depth, view.budget.counts) == expected
  | .error _ => false

private def fingerprint : ByteArray := ByteArray.mk (Array.replicate 32 0x20)

#guard successIs (Telling.read sample (limits 6 22 56 5) {})
  (fingerprint, expectedWords, 22, 56, 0, [])

#guard successIs (Telling.read emptyPack (limits 6 5 0 5) {})
  (ByteArray.mk (Array.replicate 32 0), {
    templates := [], sentences := [], stakes := [], families := [], frames := []
  }, 5, 0, 0, [])

#guard successIs (Telling.read sample (limits 6 44 112 5) { total := 22, strings := 56 })
  (fingerprint, expectedWords, 44, 112, 0, [])

#guard errorIs (Telling.read sample (limits 6 43 112 5) { total := 22, strings := 56 })
  (.limit .totalItems 43)

#guard errorIs (Telling.read sample (limits 6 44 111 5) { total := 22, strings := 56 })
  (.limit .stringBytes 111)

#guard errorIs (Telling.read sample (limits 5 22 56 5) {}) (.limit .containerItems 5)
#guard errorIs (Telling.read sample (limits 6 21 56 5) {}) (.limit .totalItems 21)
#guard errorIs (Telling.read sample (limits 6 22 55 5) {}) (.limit .stringBytes 55)
#guard errorIs (Telling.read sample (limits 6 22 56 4) {}) (.limit .depth 4)

#guard successIs (Telling.read framesOnly (limits 6 11 0 4) {})
  (ByteArray.mk (Array.replicate 32 0), {
    templates := [], sentences := [], stakes := [], families := [],
    frames := [.chose, .acted, .answered, .reacted, .befell, .settled]
  }, 11, 0, 0, [])
#guard successIs (Telling.read knownFrameMinimal (limits 6 6 0 4) {})
  (ByteArray.mk (Array.replicate 32 0), {
    templates := [], sentences := [], stakes := [], families := [], frames := [.chose]
  }, 6, 0, 0, [])
#guard errorIs (Telling.read framesOnly (limits 6 11 0 3) {}) (.limit .depth 3)
#guard errorIs (Telling.read (mutate framesOnly 45 6) (limits 6 11 0 4) {}) .decode
#guard errorIs (Telling.read (mutate framesOnly 45 6) (limits 6 11 0 5) {}) .decode
#guard errorIs (Telling.read unknownFrameMinimal (limits 6 100 100 4) {}) .decode
#guard errorIs (Telling.read unknownFrameU32Max (limits 6 100 100 4) {}) .decode
#guard errorIs (Telling.read malformedFrameU32 (limits 6 100 100 3) {}) .decode
#guard errorIs (Telling.read (replaceRange framesOnly 45 46 (ByteArray.mk #[0x80, 0x80, 0x80, 0x80, 0x10]))
  (limits 6 11 0 4) {}) .decode

#guard errorIs (Telling.read (sample.extract 0 (sample.size - 1)) (limits 6 100 100 128) {}) .decode
#guard errorIs (Telling.read (sample.push 0) (limits 6 100 100 128) {}) (.trailing 1)
#guard errorIs (Telling.read (sample.extract 0 7) (limits 6 100 100 128) {}) .decode
#guard errorIs (Telling.read (sample.extract 0 8) (limits 6 100 100 128) {}) .decode
#guard errorIs (Telling.read (mutate sample 4 6) (limits 6 100 100 128) {}) (.unsupportedFormat 6)
#guard errorIs (Telling.read (mutate (sample.extract 0 8) 4 6) (limits 6 100 100 128) {}) (.unsupportedFormat 6)
#guard errorIs (Telling.read (mutate (mutate sample 0 0) 4 6) (limits 6 100 100 128) {}) .decode
#guard errorIs (Telling.read (mutate sample 42 0xff) (limits 6 100 100 128) {}) .decode
#guard errorIs (Telling.read (mutate sample 77 2) (limits 6 100 100 128) {}) .decode
#guard errorIs (Telling.read (mutate sample 77 2) (limits 6 100 100 3) {}) (.limit .depth 3)
#guard errorIs (Telling.read (mutate sample 77 2) (limits 6 100 100 4) {}) .decode
#guard errorIs (Telling.read (mutate sample 112 6) (limits 6 100 100 128) {}) .decode
#guard errorIs (Telling.read (replaceRange sample 101 103 (ByteArray.mk #[0x80, 0x80, 0x04]))
  (limits 6 100 100 128) {}) .decode
#guard errorIs (Telling.read (replaceRange sample 112 113 (ByteArray.mk #[0x80, 0x80, 0x80, 0x80, 0x10]))
  (limits 6 100 100 128) {}) .decode
#guard errorIs (Telling.read (replaceRange sample 40 41 (ByteArray.mk #[0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x02]))
  (limits 6 100 100 128) {}) .decode
#guard errorIs (Telling.read (mutate sample 0 0) (limits 6 100 100 128) {}) .decode
#guard errorIs (Telling.read sample (limits 6 100 100 128) { depth := 1 }) .invalidBudget
#guard errorIs (Telling.read sample (limits 6 100 100 128) { counts := [0] }) .invalidBudget
#guard errorIs (Telling.read sample (limits 6 100 100 128) { total := 101 }) .invalidBudget
#guard errorIs (Telling.read sample (limits 6 100 100 128) { strings := 101 }) .invalidBudget

/- The Telling role route checks its release-level format/header before decoding the body,
then maps body failures to the native role-specific refusal classes. -/
#guard tellingPackFault sample (limits 6 22 56 5) {} == none
#guard tellingPackFault (sample.extract 0 (sample.size - 1)) (limits 6 100 100 128) {} ==
  some (.packDecode .telling)
#guard tellingPackFault (sample.push 0) (limits 6 100 100 128) {} ==
  some (.trailingPackData .telling)
#guard tellingPackFault sample (limits 0 100 100 128) {} ==
  some (.decodeLimitExceeded .telling)
#guard tellingPackFault sample (limits 6 100 100 128) { depth := 1 } ==
  some (.packDecode .telling)
#guard tellingPackFault (mutate sample 4 6) (limits 6 100 100 128) {} ==
  some (.unsupportedPackFormat .telling)
#guard tellingPackFault (mutate (mutate sample 0 0) 4 6) (limits 6 100 100 128) {} ==
  some (.unsupportedPackFormat .telling)
#guard Pack.headerError .telling (mutate (mutate sample 0 0) 4 6) ==
  some (.unsupportedPackFormat .telling)

end TellingReaderTests
