import Aincrad.Content.Codex

open Aincrad.Content

namespace CodexReaderTests

private def limits (container total strings depth : Nat) : Decode.Limits :=
  ⟨container, total, strings, depth⟩

private def sample : ByteArray := ByteArray.mk #[
  0x41, 0x32, 0x43, 0x58, 0x04, 0x00, 0x00, 0x00,
  0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07,
  0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
  0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17,
  0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f,
  0x01, 0x07, 0x05, 0x73, 0x77, 0x6f, 0x72, 0x64,
  0x01, 0x09, 0x05, 0xc3, 0x89, 0x69, 0x72, 0x65,
  0x02, 0x0c, 0x04, 0x77, 0x69, 0x73, 0x70, 0x01,
  0x04, 0x67, 0x6c, 0x6f, 0x77, 0x03, 0x00, 0x02,
  0x01, 0x07, 0x02, 0x00, 0x00, 0x0d, 0x04, 0x6d,
  0x6f, 0x74, 0x68, 0x00, 0x00, 0x01, 0x01, 0x04,
  0x72, 0x65, 0x65, 0x64, 0x04, 0x73, 0x6f, 0x66,
  0x74, 0x01, 0x06, 0x52, 0x49, 0x46, 0x46, 0x00,
  0xff, 0x01, 0x07, 0x00, 0x01, 0x0c, 0x00
]

private def packWithBody (body : Array UInt8) : ByteArray :=
  sample.extract 0 40 ++ ByteArray.mk body

private def emptyCodex : ByteArray := packWithBody #[0, 0, 0, 0, 0, 0, 0]

private def codexWithoutEatenTag : ByteArray := packWithBody #[0, 0, 1, 0, 0, 0, 1]

private def expectedLore : Codex.Lore := {
  items := [(7, "sword")],
  places := [(9, "Éire")],
  creatures := [
    { monster := 12, says := "wisp", sign := some "glow",
      eats := [.creature 2, .item 7, .fodder 0], eatsNothing := false },
    { monster := 13, says := "moth", sign := none, eats := [], eatsNothing := true }
  ],
  fodder := [{ name := "reed", says := "soft" }],
  icons := {
    images := [{ webp := ByteArray.mk #[0x52, 0x49, 0x46, 0x46, 0x00, 0xff] }],
    items := [(7, 0)],
    creatures := [(12, 0)]
  }
}

private def emptyLore : Codex.Lore := {
  items := [], places := [], creatures := [], fodder := [],
  icons := { images := [], items := [], creatures := [] }
}

private def expectedFingerprint : ByteArray := ByteArray.mk #[
  0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07,
  0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
  0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17,
  0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f
]

private def mutate (bytes : ByteArray) (index value : Nat) : ByteArray := bytes.set! index value.toUInt8

private def badMagicAndFormat : ByteArray := mutate (mutate emptyCodex 0 0) 4 5

private def replaceRange (bytes : ByteArray) (start stop : Nat) (replacement : ByteArray) : ByteArray :=
  (bytes.extract 0 start ++ replacement) ++ bytes.extract stop bytes.size

private def summary (view : Codex.View) :=
  (view.worldFingerprint, view.lore, view.budget.total, view.budget.strings,
    view.budget.depth, view.budget.counts)

private def errorIs (result : Except Codex.ReadError Codex.View) (expected : Codex.ReadError) : Bool :=
  match result with
  | .error actual => actual == expected
  | .ok _ => false

private def successIs (result : Except Codex.ReadError Codex.View)
    (expected : ByteArray × Codex.Lore × Nat × Nat × Nat × List Nat) : Bool :=
  match result with
  | .ok view => summary view == expected
  | .error _ => false

#guard successIs (Codex.read sample (limits 100 1000 1000 128) {})
  (expectedFingerprint, expectedLore, 40, 36, 0, [])

#guard successIs (Codex.read emptyCodex (limits 100 1000 1000 128) {})
  (expectedFingerprint, emptyLore, 8, 0, 0, [])

#guard successIs (Codex.read sample (limits 100 1000 36 128) {})
  (expectedFingerprint, expectedLore, 40, 36, 0, [])

#guard errorIs (Codex.read sample (limits 100 1000 35 128) {}) (.limit .stringBytes 35)
#guard errorIs (Codex.read sample (limits 4 1000 1000 128) {}) (.limit .containerItems 4)
#guard errorIs (Codex.read sample (limits 100 4 1000 128) {}) (.limit .totalItems 4)
#guard errorIs (Codex.read sample (limits 100 1000 1000 1) {}) (.limit .depth 1)
#guard errorIs (Codex.read sample (limits 100 1000 1000 5) {}) (.limit .depth 5)
#guard successIs (Codex.read sample (limits 5 40 36 6) {})
  (expectedFingerprint, expectedLore, 40, 36, 0, [])
#guard errorIs (Codex.read sample (limits 5 39 36 6) {}) (.limit .totalItems 39)

#guard errorIs (Codex.read (sample.extract 0 (sample.size - 1)) (limits 100 1000 1000 128) {}) .decode
#guard errorIs (Codex.read (sample.push 0) (limits 100 1000 1000 128) {}) (.trailing 1)
#guard errorIs (Codex.read (mutate sample 4 5) (limits 100 1000 1000 128) {}) (.unsupportedFormat 5)
#guard errorIs (Codex.read (mutate (mutate sample 0 0) 4 5) (limits 100 1000 1000 128) {}) .decode
#guard errorIs (Codex.read badMagicAndFormat (limits 100 1000 1000 128) {}) .decode
-- The release precheck precedes the standalone reader and intentionally stays format-first.
#guard Pack.headerError .codex badMagicAndFormat == some (.unsupportedPackFormat .codex)
#guard errorIs (Codex.read (mutate sample 0 0) (limits 100 1000 1000 128) {}) .decode
#guard errorIs (Codex.read (sample.extract 0 39) (limits 100 1000 1000 128) {}) .decode
#guard errorIs (Codex.read (mutate sample 70 3) (limits 100 1000 1000 128) {}) .decode
#guard errorIs (Codex.read (mutate sample 76 2) (limits 100 1000 1000 128) {}) .decode
#guard errorIs (Codex.read (mutate sample 63 2) (limits 100 1000 1000 128) {}) .decode
#guard errorIs (Codex.read (mutate sample 51 0xff) (limits 100 1000 1000 128) {}) .decode
#guard errorIs (Codex.read (replaceRange sample 41 42 (ByteArray.mk #[0x80, 0x80, 0x04]))
  (limits 100 1000 1000 128) {}) .decode
#guard errorIs (Codex.read (replaceRange sample 70 71 (ByteArray.mk #[0x80, 0x80, 0x80, 0x80, 0x10]))
  (limits 100 1000 1000 128) {}) .decode
#guard errorIs (Codex.read codexWithoutEatenTag (limits 100 1000 1000 4) {}) (.limit .depth 4)
#guard errorIs (Codex.read codexWithoutEatenTag (limits 100 1000 1000 5) {}) .decode
#guard errorIs (Codex.read codexWithoutEatenTag (limits 100 1000 1000 6) {}) .decode
#guard errorIs (Codex.read (mutate sample 70 3) (limits 100 1000 1000 5) {}) (.limit .depth 5)
#guard errorIs (Codex.read (replaceRange sample 70 71 (ByteArray.mk #[0x80, 0x80, 0x80, 0x80, 0x10]))
  (limits 100 1000 1000 5) {}) .decode
#guard errorIs (Codex.read sample (limits 100 1000 1000 128) { depth := 1 }) .invalidBudget

#guard successIs (Codex.read sample (limits 100 1000 1000 128) { total := 960, strings := 964 })
  (expectedFingerprint, expectedLore, 1000, 1000, 0, [])

#guard errorIs (Codex.read sample (limits 100 1000 999 128) { total := 960, strings := 964 })
  (.limit .stringBytes 999)

#guard Err.token (.trailingPackData .codex) == "trailing-pack-data-codex"
#guard Err.token (.decodeLimitExceeded .codex) == "decode-limit-exceeded-codex"

end CodexReaderTests
