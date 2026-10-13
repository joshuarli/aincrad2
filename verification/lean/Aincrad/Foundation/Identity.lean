import Aincrad.Foundation.Integer

/-!
Identity and counter allocation: runtime IDs and generations are issued from monotonic
counters and never reused, and exhausting one is an integrity failure, never a wrap.

Production has two shapes of counter bump. Most use `checked_add(1).expect(msg)`;
others use `+= 1`, which panics only because every profile enables overflow checks. The
model gives both the same arithmetic and different failure classes, so a reader can
see that the sites differ only in the message and in depending on the build profile.
-/

set_option linter.unusedVariables false

namespace Aincrad.Foundation

open Aincrad.Semantics

inductive BumpKind where
  /-- `checked_add(1).expect("... exhausted")`: a named failure at every profile. -/
  | checkedNamed
  /-- `+= 1`: a generic arithmetic-overflow panic, present only while overflow checks
  are enabled. -/
  | uncheckedPlusOne
  deriving Repr, DecidableEq

inductive CounterFailure where
  | exhaustedNamed
  | overflowGeneric
  deriving Repr, DecidableEq

/-- One allocation from a counter whose largest representable value is `maxValue`:
the issued identity and the counter after it. -/
abbrev Allocation := Outcome (Int × Int) Empty CounterFailure

/-- Shape A, read then bump: `let id = Id(self.next); self.next = self.next.checked_add(1)`
(episodes, injuries) or `+= 1` (battle event, sequence and status counters). The counter
value is the identity, so the identity `maxValue` is never issued. -/
def allocCounter (kind : BumpKind) (maxValue n : Int) : Allocation :=
  if n + 1 ≤ maxValue then .applied (n, n + 1)
  else match kind with
    | .checkedNamed => .integrityFailure .exhaustedNamed
    | .uncheckedPlusOne => .integrityFailure .overflowGeneric

/-- Shape B, bump then use the new value: `self.seq = self.seq.checked_add(1)...` and the
key `(time, self.seq)` (`World::schedule`), `wake_gen = wake_gen.checked_add(1)` and the
event's generation. The identity is the bumped value, so `maxValue` is issued; the bump
that would pass it fails. -/
def allocPreBump (kind : BumpKind) (maxValue n : Int) : Allocation :=
  if n + 1 ≤ maxValue then .applied (n + 1, n + 1)
  else match kind with
    | .checkedNamed => .integrityFailure .exhaustedNamed
    | .uncheckedPlusOne => .integrityFailure .overflowGeneric

/-- `ItemId(u32::try_from(self.items.len()))`: the identity is the vector length, so
every representable identity, the maximum included, is issuable. -/
def allocByLength (maxValue len : Int) : Allocation :=
  if len ≤ maxValue then .applied (len, len + 1) else .integrityFailure .exhaustedNamed

theorem allocCounter_applied (kind : BumpKind) (maxValue n id next : Int)
    (h : allocCounter kind maxValue n = .applied (id, next)) :
    id = n ∧ next = n + 1 ∧ n < next ∧ next ≤ maxValue := by
  unfold allocCounter at h
  split at h
  · cases h; omega
  · split at h <;> cases h

theorem allocCounter_fails_iff (kind : BumpKind) (maxValue n : Int) :
    (∃ f, allocCounter kind maxValue n = .integrityFailure f) ↔ maxValue < n + 1 := by
  unfold allocCounter
  split
  · constructor
    · rintro ⟨f, hf⟩; cases hf
    · intro h; omega
  · constructor
    · intro _; omega
    · intro _; split
      · exact ⟨_, rfl⟩
      · exact ⟨_, rfl⟩

theorem allocCounter_never_issues_maximum (kind : BumpKind) (maxValue n id next : Int)
    (h : allocCounter kind maxValue n = .applied (id, next)) : id < maxValue := by
  have := allocCounter_applied kind maxValue n id next h
  omega

theorem allocPreBump_applied (kind : BumpKind) (maxValue n id next : Int)
    (h : allocPreBump kind maxValue n = .applied (id, next)) :
    id = n + 1 ∧ next = id ∧ id ≤ maxValue := by
  unfold allocPreBump at h
  split at h
  · cases h; omega
  · split at h <;> cases h

theorem allocPreBump_fails_iff (kind : BumpKind) (maxValue n : Int) :
    (∃ f, allocPreBump kind maxValue n = .integrityFailure f) ↔ maxValue < n + 1 := by
  unfold allocPreBump
  split
  · constructor
    · rintro ⟨f, hf⟩; cases hf
    · intro h; omega
  · constructor
    · intro _; omega
    · intro _; split
      · exact ⟨_, rfl⟩
      · exact ⟨_, rfl⟩

/-- Under shape B the maximum is issued, and only the next bump fails; consecutive
allocations are strictly increasing. -/
theorem allocPreBump_issues_maximum (kind : BumpKind) (maxValue : Int) :
    allocPreBump kind maxValue (maxValue - 1) = .applied (maxValue, maxValue) := by
  unfold allocPreBump
  simp

theorem allocPreBump_strictly_increasing (kind : BumpKind) (maxValue n i1 n1 i2 n2 : Int)
    (h1 : allocPreBump kind maxValue n = .applied (i1, n1))
    (h2 : allocPreBump kind maxValue n1 = .applied (i2, n2)) : i1 < i2 := by
  have a := allocPreBump_applied kind maxValue n i1 n1 h1
  have b := allocPreBump_applied kind maxValue n1 i2 n2 h2
  omega

/-- The scheduler sequence is a `u64`: its last usable value is the maximum, reached by
the bump from `max - 1`, and the following bump fails (the production test asserts
`seq == u64::MAX` and then the panic). -/
theorem scheduler_sequence_last_values :
    allocPreBump .checkedNamed u64Max (u64Max - 1) = .applied (u64Max, u64Max) ∧
    allocPreBump .checkedNamed u64Max u64Max = .integrityFailure .exhaustedNamed := by decide

/-- Both bump kinds issue the same identities in the same states; only the failure
class differs. -/
theorem bump_kinds_agree (maxValue n : Int) :
    (∃ r, allocCounter .checkedNamed maxValue n = .applied r ∧
      allocCounter .uncheckedPlusOne maxValue n = .applied r) ∨
    (allocCounter .checkedNamed maxValue n = .integrityFailure .exhaustedNamed ∧
      allocCounter .uncheckedPlusOne maxValue n = .integrityFailure .overflowGeneric) := by
  unfold allocCounter
  split
  · exact Or.inl ⟨_, rfl, rfl⟩
  · exact Or.inr ⟨rfl, rfl⟩

/-- A run of allocations: `k` identities from counter `n`. -/
def allocRun (kind : BumpKind) (maxValue : Int) : Nat → Int → Option (List Int × Int)
  | 0, n => some ([], n)
  | k + 1, n =>
    match allocCounter kind maxValue n with
    | .applied (id, next) =>
      match allocRun kind maxValue k next with
      | some (ids, last) => some (id :: ids, last)
      | none => none
    | _ => none

/-- The identities `n, n + 1, …, n + k - 1`. -/
def idsFrom : Nat → Int → List Int
  | 0, _ => []
  | k + 1, n => n :: idsFrom k (n + 1)

theorem idsFrom_ge (k : Nat) (n x : Int) (h : x ∈ idsFrom k n) : n ≤ x := by
  induction k generalizing n with
  | zero => simp [idsFrom] at h
  | succ k ih =>
    simp only [idsFrom, List.mem_cons] at h
    rcases h with h | h
    · omega
    · have := ih (n + 1) h; omega

theorem idsFrom_nodup (k : Nat) (n : Int) : (idsFrom k n).Nodup := by
  induction k generalizing n with
  | zero => simp [idsFrom]
  | succ k ih =>
    simp only [idsFrom]
    refine List.nodup_cons.2 ⟨fun hm => ?_, ih (n + 1)⟩
    have := idsFrom_ge k (n + 1) n hm
    omega

/-- `k` successive allocations issue `n, n+1, …, n+k-1`: strictly increasing, hence
pairwise distinct (fresh within the counter's lifetime); the counter ends at `n + k`,
which is representable: nothing wraps. -/
theorem allocRun_issues_consecutive (kind : BumpKind) (maxValue : Int) (k : Nat) (n : Int)
    (ids : List Int) (last : Int) (h : allocRun kind maxValue k n = some (ids, last)) :
    last = n + k ∧ ids = idsFrom k n ∧ ids.Nodup ∧ (0 < k → last ≤ maxValue) := by
  induction k generalizing n ids last with
  | zero =>
    simp only [allocRun] at h
    cases h
    simp [idsFrom]
  | succ k ih =>
    simp only [allocRun] at h
    cases hA : allocCounter kind maxValue n with
    | applied p =>
      obtain ⟨id, next⟩ := p
      obtain ⟨h1, h2, h3, h4⟩ := allocCounter_applied kind maxValue n id next hA
      rw [hA] at h
      simp only at h
      cases hR : allocRun kind maxValue k next with
      | none => rw [hR] at h; simp at h
      | some q =>
        obtain ⟨ids', last'⟩ := q
        rw [hR] at h
        simp only [Option.some.injEq, Prod.mk.injEq] at h
        obtain ⟨hi, hl⟩ := h
        obtain ⟨r1, r2, r4, r5⟩ := ih next ids' last' hR
        have hid : (id :: ids') = idsFrom (k + 1) n := by
          simp only [idsFrom]; rw [r2, h1, h2]
        subst hi; subst hl
        refine ⟨by omega, hid, by rw [hid]; exact idsFrom_nodup _ _, fun _ => ?_⟩
        by_cases hk : 0 < k
        · exact r5 hk
        · have : k = 0 := by omega
          subst this; omega
    | refused r => cases r
    | yielded => rw [hA] at h; simp at h
    | ended => rw [hA] at h; simp at h
    | integrityFailure f => rw [hA] at h; simp at h

/-- An exhausted counter fails the run instead of wrapping to a smaller identity. -/
theorem allocRun_fails_when_exhausted (kind : BumpKind) (maxValue n : Int) (k : Nat)
    (h : maxValue < n + 1) (hk : 0 < k) : allocRun kind maxValue k n = none := by
  obtain ⟨k', rfl⟩ : ∃ k', k = k' + 1 := ⟨k - 1, by omega⟩
  obtain ⟨f, hf⟩ := (allocCounter_fails_iff kind maxValue n).2 h
  simp only [allocRun, hf]

/-- The last counter value is never issued: `u32::MAX - 1` is the last usable episode,
generation or injury identity under the counter shape, and the next allocation fails. -/
theorem last_counter_identity :
    allocCounter .checkedNamed u32Max (u32Max - 2) = .applied (u32Max - 2, u32Max - 1) ∧
    allocCounter .checkedNamed u32Max (u32Max - 1) = .applied (u32Max - 1, u32Max) ∧
    allocCounter .checkedNamed u32Max u32Max = .integrityFailure .exhaustedNamed ∧
    allocCounter .uncheckedPlusOne u32Max u32Max = .integrityFailure .overflowGeneric := by
  decide

/-- Under the length shape the representable maximum is issued, then the next fails. -/
theorem last_length_identity :
    allocByLength u32Max u32Max = .applied (u32Max, u32Max + 1) ∧
    allocByLength u32Max (u32Max + 1) = .integrityFailure .exhaustedNamed := by decide

/-! ### Generations -/

/-- A scheduled wake or clock event is live only while its generation is the owner's. -/
def eventLive (eventGeneration ownerGeneration : Int) : Prop := eventGeneration = ownerGeneration

instance (a b : Int) : Decidable (eventLive a b) := by unfold eventLive; infer_instance

/-- Bumping a generation invalidates every event scheduled under an earlier one, and
there is no value to wrap to: a bump at the maximum is an integrity failure. -/
theorem bump_invalidates_old_events (kind : BumpKind) (maxValue g g' next : Int)
    (h : allocCounter kind maxValue g = .applied (g', next)) (old : Int) (hold : old ≤ g) :
    ¬ eventLive old next := by
  have ⟨h1, h2, h3, h4⟩ := allocCounter_applied kind maxValue g g' next h
  unfold eventLive; omega

theorem bump_at_maximum_fails (kind : BumpKind) :
    ∃ f, allocCounter kind u32Max u32Max = .integrityFailure f := by
  cases kind
  · exact ⟨.exhaustedNamed, by decide⟩
  · exact ⟨.overflowGeneric, by decide⟩

/-! ### Narrowing casts of part identities -/

/-- `part as u8`: the unchecked truncating cast. -/
def castU8 (n : Int) : Int := n % 256

/-- A body has `1..=64` parts (the pack validator's bound), so the cast is the
identity and injective on every part index of a validated body. -/
theorem castU8_identity_on_validated_bodies (len i : Int) (hlen : 1 ≤ len ∧ len ≤ 64)
    (hi : 0 ≤ i ∧ i < len) : castU8 i = i := by
  unfold castU8; omega

theorem castU8_injective_below_256 (i j : Int) (hi : 0 ≤ i ∧ i < 256) (hj : 0 ≤ j ∧ j < 256)
    (h : castU8 i = castU8 j) : i = j := by
  unfold castU8 at h; omega

/-- Without the validator's bound the cast would alias: part 256 is part 0. -/
theorem castU8_aliases_at_256 : castU8 256 = castU8 0 ∧ (256 : Int) ≠ 0 := by decide

end Aincrad.Foundation
