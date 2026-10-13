import Aincrad.Foundation.Rng

/-!
Rust's `u64` stream coordinates and tag discriminants are authoritative. The input
is kept as a natural number until width admission, so the Lean model cannot silently
wrap a value before the same `u64` boundary the production wire decoder enforces.
-/

namespace Aincrad.Foundation

def u64InputLimit : Nat := 2 ^ 64

/-- Admit exactly values representable by the Rust `u64` stream interface. -/
def admitU64Input (value : Nat) : Option UInt64 :=
  if value < u64InputLimit then some (UInt64.ofNat value) else none

structure StreamInputs where
  seed : UInt64
  tag : UInt64
  a : UInt64
  b : UInt64
  deriving DecidableEq

def admitStreamInputs (seed tag a b : Nat) : Option StreamInputs := do
  let seed ← admitU64Input seed
  let tag ← admitU64Input tag
  let a ← admitU64Input a
  let b ← admitU64Input b
  pure ⟨seed, tag, a, b⟩

def admitTagEntry (name : String × Nat) : Option (String × UInt64) := do
  let discriminant ← admitU64Input name.2
  pure (name.1, discriminant)

def admitTagTable (entries : List (String × Nat)) : Option (List (String × UInt64)) :=
  entries.mapM admitTagEntry

def runtimeTagTableAppendOnly (old new : List (String × UInt64)) : Prop :=
  AppendOnly (old.map fun (name, tag) => (name, tag.toNat))
    (new.map fun (name, tag) => (name, tag.toNat))

theorem u64_input_admits_maximum_and_rejects_one_past :
    admitU64Input (2 ^ 64 - 1) = some (UInt64.ofNat (2 ^ 64 - 1)) ∧
    admitU64Input (2 ^ 64) = none := by
  decide

theorem stream_inputs_admit_all_full_width_maxima :
    ∃ inputs,
      admitStreamInputs (2 ^ 64 - 1) (2 ^ 64 - 1) (2 ^ 64 - 1) (2 ^ 64 - 1) =
        some inputs ∧
      inputs.seed = UInt64.ofNat (2 ^ 64 - 1) ∧
      inputs.tag = UInt64.ofNat (2 ^ 64 - 1) ∧
      inputs.a = UInt64.ofNat (2 ^ 64 - 1) ∧
      inputs.b = UInt64.ofNat (2 ^ 64 - 1) := by
  refine ⟨⟨UInt64.ofNat (2 ^ 64 - 1), UInt64.ofNat (2 ^ 64 - 1),
    UInt64.ofNat (2 ^ 64 - 1), UInt64.ofNat (2 ^ 64 - 1)⟩, ?_, rfl, rfl, rfl, rfl⟩
  decide

theorem stream_inputs_reject_one_past_each_coordinate :
    admitStreamInputs (2 ^ 64) 0 0 0 = none ∧
    admitStreamInputs 0 (2 ^ 64) 0 0 = none ∧
    admitStreamInputs 0 0 (2 ^ 64) 0 = none ∧
    admitStreamInputs 0 0 0 (2 ^ 64) = none := by
  decide

theorem tag_discriminant_overflow_cannot_alias_one :
    admitU64Input (2 ^ 64 + 1) = none ∧
    (UInt64.ofNat (2 ^ 64 + 1)).toNat = 1 ∧
    admitTagTable [("spawn", 1), ("oversized", 2 ^ 64 + 1)] = none := by
  decide

theorem nat_append_only_accepts_oversized_tag_before_width_admission :
    AppendOnly [("spawn", 1)] [("spawn", 1), ("oversized", 2 ^ 64 + 1)] ∧
    admitTagTable [("spawn", 1), ("oversized", 2 ^ 64 + 1)] = none := by
  decide

theorem bounded_tag_table_extension_is_admitted :
    admitTagTable [("spawn", 1), ("new-purpose", 34)] =
      some [("spawn", UInt64.ofNat 1), ("new-purpose", UInt64.ofNat 34)] := by
  decide

end Aincrad.Foundation
