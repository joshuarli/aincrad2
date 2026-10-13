import Aincrad.Content.Schema

/-!
The frame around a serialized world snapshot. The body is postcard state and remains
opaque here; this reader checks only the exact magic and supported save version, then
retains the state bytes without rewriting them.
-/

namespace Aincrad.Content.WorldSave

def magic : ByteArray := "A2SV".toUTF8
/-- Independent reader copy of `a2_sim::SAVE_FORMAT`, pinned by the Rust format test. -/
def format : Nat := 77
def headerLength : Nat := 8

inductive Refusal where
  | truncatedHeader
  | wrongMagic
  | unsupportedFormat (found : Nat)
  deriving DecidableEq, Repr

structure Frame where
  format : Nat
  state : ByteArray
  deriving DecidableEq

def versionOf (bytes : ByteArray) : Option Nat :=
  if bytes.size < headerLength then none
  else some ((bytes.get! 4).toNat + 256 * (bytes.get! 5).toNat +
    65536 * (bytes.get! 6).toNat + 16777216 * (bytes.get! 7).toNat)

/-- Read the world-save envelope without interpreting or normalizing postcard state. -/
def parse (bytes : ByteArray) : Except Refusal Frame :=
  if bytes.size < headerLength then .error .truncatedHeader
  else if bytes.extract 0 4 = magic then
    match versionOf bytes with
    | none => .error .truncatedHeader
    | some found =>
      if found = format then .ok { format := found, state := bytes.extract headerLength bytes.size }
      else .error (.unsupportedFormat found)
  else .error .wrongMagic

theorem truncated_header_is_refused : parse ByteArray.empty = .error .truncatedHeader := by
  rfl

theorem format_is_the_supported_world_save_version : format = 77 := by
  rfl

theorem parse_preserves_state_slice (bytes : ByteArray) (frame : Frame)
    (sizeOk : headerLength ≤ bytes.size)
    (magicOk : bytes.extract 0 4 = magic)
    (versionOk : versionOf bytes = some format)
    (accepted : parse bytes = .ok frame) :
    frame.state = bytes.extract headerLength bytes.size := by
  have headerPresent : ¬ bytes.size < headerLength := Nat.not_lt.mpr sizeOk
  simp [parse, headerPresent, magicOk, versionOk] at accepted
  cases accepted
  rfl

theorem parse_rejects_unsupported_version (bytes : ByteArray) (found : Nat)
    (sizeOk : headerLength ≤ bytes.size)
    (magicOk : bytes.extract 0 4 = magic)
    (versionOk : versionOf bytes = some found)
    (unsupported : found ≠ format) :
    parse bytes = .error (.unsupportedFormat found) := by
  simp [parse, Nat.not_lt.mpr sizeOk, magicOk, versionOk, unsupported]

end Aincrad.Content.WorldSave
