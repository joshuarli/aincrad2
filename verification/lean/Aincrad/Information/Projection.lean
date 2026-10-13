import Aincrad.Information.Policy

/-!
The formal projector over a table of fields and what is proved of it against the
`LowEquivalent` of `Policy.lean`: equivalent worlds give equal observations, a change the
policy authorizes at the field's precision is not hidden by the projector (the positive
controls), and presence and count are shown only where the precision shows them.

`LowEquivalent` is not the kernel of `observe`: it asks for equal authorization and equal
state at the declared precision, and says nothing of the relations of fields hidden in both
worlds, so `observe` equal does not give `LowEquivalent`'s relation side nor the reverse
(`lowEquivalent_not_relation_and_observation`).
-/

namespace Aincrad.Information

/-- The observation: for each field index, nothing when the policy does not authorize the
observer, else the cell at the field's precision. -/
def observe (fs : List Field) (b : BandWidth) (a : Observer) (w : World) : Nat → Option Cell :=
  fun i =>
    match fs[i]? with
    | none => none
    | some f =>
      if authorizes f.cls (w.rel a i) (w.disclosed i) = true then some (cell f.precision b w i)
      else none

theorem cell_congr (p : Precision) (b : BandWidth) (w1 w2 : World) (i : Nat)
    (h : AgreeAt p b w1 w2 i) : cell p b w1 i = cell p b w2 i := by
  cases p <;> simp only [AgreeAt, cell] at h ⊢
  · obtain ⟨h1, h2, h3⟩ := h; rw [h1, h2, h3]
  · obtain ⟨h1, h2, h3⟩ := h; rw [h1, h2, h3]
  · rw [h]
  · rw [h]

/-- Authorized-state equivalence implies an equal observation: shape included, since presence
and count are part of what an authorized field shows. -/
theorem observe_noninterference (fs : List Field) (b : BandWidth) (a : Observer) (w1 w2 : World)
    (h : LowEquivalent fs b a w1 w2) : observe fs b a w1 = observe fs b a w2 := by
  funext i
  unfold observe
  cases hf : fs[i]? with
  | none => rfl
  | some f =>
    obtain ⟨hiff, hag⟩ := h i f hf
    by_cases h1 : authorizes f.cls (w1.rel a i) (w1.disclosed i) = true
    · have h2 := hiff.1 h1
      simp only [h1, h2, ite_true]
      rw [cell_congr f.precision b w1 w2 i (hag h1)]
    · have h2 : ¬ authorizes f.cls (w2.rel a i) (w2.disclosed i) = true := fun h' => h1 (hiff.2 h')
      simp [h1, h2]

/-- A datum the policy authorizes at its exact value, changed in one world and nothing else,
moves the observation. A projector that hid it would not satisfy this. -/
theorem exact_change_moves_observation (fs : List Field) (b : BandWidth) (a : Observer)
    (w1 w2 : World) (i : Nat) (f : Field) (hf : fs[i]? = some f)
    (hauth : authorizes f.cls (w1.rel a i) (w1.disclosed i) = true)
    (hr : w1.rel a i = w2.rel a i) (hd : w1.disclosed i = w2.disclosed i)
    (hp : f.precision = .exact) (hne : w1.value i ≠ w2.value i) :
    observe fs b a w1 ≠ observe fs b a w2 := by
  intro h
  have := congrFun h i
  simp only [observe, hf, hauth, ← hr, ← hd, ite_true, hp, cell] at this
  have := Option.some.inj this
  exact hne (Option.some.inj (congrArg Cell.value this))

/-- Shape is observable where the precision shows it: a change of presence of an authorized
field, shown at exact, banded or presence precision, moves the observation. -/
theorem presence_change_moves_observation (fs : List Field) (b : BandWidth) (a : Observer)
    (w1 w2 : World) (i : Nat) (f : Field) (hf : fs[i]? = some f)
    (hauth : authorizes f.cls (w1.rel a i) (w1.disclosed i) = true)
    (hr : w1.rel a i = w2.rel a i) (hd : w1.disclosed i = w2.disclosed i)
    (hp : f.precision ≠ .count) (hne : w1.present i ≠ w2.present i) :
    observe fs b a w1 ≠ observe fs b a w2 := by
  intro h
  have := congrFun h i
  simp only [observe, hf, hauth, ← hr, ← hd, ite_true] at this
  have h' := congrArg Cell.present (Option.some.inj this)
  cases hq : f.precision <;> simp only [hq, cell] at h' <;> first | exact absurd hq hp | exact hne (Option.some.inj h')

/-- And the count of a collection, shown at exact, banded or count precision. -/
theorem count_change_moves_observation (fs : List Field) (b : BandWidth) (a : Observer)
    (w1 w2 : World) (i : Nat) (f : Field) (hf : fs[i]? = some f)
    (hauth : authorizes f.cls (w1.rel a i) (w1.disclosed i) = true)
    (hr : w1.rel a i = w2.rel a i) (hd : w1.disclosed i = w2.disclosed i)
    (hp : f.precision ≠ .presence) (hne : w1.count i ≠ w2.count i) :
    observe fs b a w1 ≠ observe fs b a w2 := by
  intro h
  have := congrFun h i
  simp only [observe, hf, hauth, ← hr, ← hd, ite_true] at this
  have h' := congrArg Cell.count (Option.some.inj this)
  cases hq : f.precision <;> simp only [hq, cell] at h' <;> first | exact absurd hq hp | exact hne (Option.some.inj h')

/-- A field the policy does not authorize shows nothing, whatever its value, presence or
count: hidden shape is not a side channel. -/
theorem unauthorized_field_shows_nothing (fs : List Field) (b : BandWidth) (a : Observer)
    (w : World) (i : Nat) (f : Field) (hf : fs[i]? = some f)
    (h : authorizes f.cls (w.rel a i) (w.disclosed i) = false) : observe fs b a w i = none := by
  simp [observe, hf, h]

/-- A projector is sensitive when every change the policy authorizes at the exact value
moves what it returns. -/
def Sensitive (proj : List Field → BandWidth → Observer → World → Nat → Option Cell) : Prop :=
  ∀ fs b a w1 w2 i f, fs[i]? = some f →
    authorizes f.cls (w1.rel a i) (w1.disclosed i) = true →
    w1.rel a i = w2.rel a i → w1.disclosed i = w2.disclosed i →
    f.precision = .exact → w1.value i ≠ w2.value i → proj fs b a w1 ≠ proj fs b a w2

theorem observe_sensitive : Sensitive observe :=
  fun fs b a w1 w2 i f hf ha hr hd hp hne =>
    exact_change_moves_observation fs b a w1 w2 i f hf ha hr hd hp hne

/-! ### Satisfiable witnesses -/

def witnessField (c : InfoClass) (p : Precision) : Field :=
  { surface := "witness", type := "Witness", name := "f", cls := c, precision := p,
    ordering := "none", provenance := "a witness field", leak := false }

/-- Five fields: the observer's own state (exact), a perceived datum (banded), a privileged
diagnostic, a shared datum shown by presence, a perceived collection shown by count. -/
def witnessFields : List Field :=
  [witnessField .ownState .exact, witnessField .authorizedPerception .banded, witnessField .privilegedDiagnostic .exact,
   witnessField .explicitlyShared .presence, witnessField .authorizedPerception .count]

def witnessBand : BandWidth := { width := 25 }

/-- The observer holds field 0, perceives fields 1 and 4, and is a stranger to 2 and 3. -/
def witnessRel : Observer → Nat → Relation :=
  fun _ i => if i = 0 then .holder else if i = 1 ∨ i = 4 then .perceiver else .stranger

def witnessWorld (own seen secret : Int) (shared : Bool) (n : Nat) : World :=
  { value := fun i => if i = 0 then own else if i = 1 then seen else secret
    present := fun i => if i = 3 then shared else true
    count := fun i => if i = 4 then n else 1
    rel := witnessRel
    disclosed := fun _ => false }

theorem witness_fields_get (i : Nat) (f : Field) (h : witnessFields[i]? = some f) :
    i < 5 := by
  cases Nat.lt_or_ge i 5 with
  | inl h' => exact h'
  | inr h' =>
    have : witnessFields[i]? = none := List.getElem?_eq_none (by simp [witnessFields]; omega)
    rw [this] at h; cases h

/-- Two worlds that differ in a banded datum within its band, in a privileged diagnostic and in
the presence of an unattended shared datum are equivalent, distinct, and give equal
observations. -/
theorem witness_equivalent_but_distinct :
    witnessWorld 7 40 100 true 3 ≠ witnessWorld 7 49 5 false 3 ∧
    LowEquivalent witnessFields witnessBand 0 (witnessWorld 7 40 100 true 3) (witnessWorld 7 49 5 false 3) ∧
    observe witnessFields witnessBand 0 (witnessWorld 7 40 100 true 3)
      = observe witnessFields witnessBand 0 (witnessWorld 7 49 5 false 3) := by
  have hl : LowEquivalent witnessFields witnessBand 0 (witnessWorld 7 40 100 true 3)
      (witnessWorld 7 49 5 false 3) := by
    intro i f hf
    have hi := witness_fields_get i f hf
    obtain _ | _ | _ | _ | _ | i := i
    all_goals first
      | (simp only [witnessFields, witnessField, List.getElem?_cons_zero, List.getElem?_cons_succ,
          Option.some.injEq] at hf
         subst hf
         simp [authorizes, witnessWorld, witnessRel, AgreeAt, BandWidth.band, witnessBand])
      | omega
  refine ⟨?_, hl, observe_noninterference _ _ _ _ _ hl⟩
  intro h
  have := congrArg (fun w => w.value 2) h
  simp [witnessWorld] at this

/-- The controls: changing the authorized exact datum, or the count of an authorized collection,
or the band of the perceived datum, moves the observation. -/
theorem witness_controls :
    observe witnessFields witnessBand 0 (witnessWorld 7 40 100 true 3)
      ≠ observe witnessFields witnessBand 0 (witnessWorld 8 40 100 true 3) ∧
    observe witnessFields witnessBand 0 (witnessWorld 7 40 100 true 3)
      ≠ observe witnessFields witnessBand 0 (witnessWorld 7 40 100 true 4) ∧
    observe witnessFields witnessBand 0 (witnessWorld 7 40 100 true 3)
      ≠ observe witnessFields witnessBand 0 (witnessWorld 7 80 100 true 3) := by
  refine ⟨?_, ?_, ?_⟩ <;> intro h <;> have := congrFun h
  · have := this 0
    simp [observe, witnessFields, witnessField, authorizes, witnessWorld, witnessRel, cell] at this
  · have := this 4
    simp [observe, witnessFields, witnessField, authorizes, witnessWorld, witnessRel, cell] at this
  · have := this 1
    simp [observe, witnessFields, witnessField, authorizes, witnessWorld, witnessRel, cell,
      BandWidth.band, witnessBand] at this

/-- The reduction of the review does not hold: `LowEquivalent` is not "relations equal and
observations equal". Two worlds may stand the observer in different relations to a field that is
hidden in both; they are equivalent and the observations are equal, but the relation differs. -/
theorem lowEquivalent_not_relation_and_observation :
    ¬ ∀ (fs : List Field) (b : BandWidth) (a : Observer) (w1 w2 : World),
      LowEquivalent fs b a w1 w2 ↔
        ((∀ i, i < fs.length → w1.rel a i = w2.rel a i) ∧ observe fs b a w1 = observe fs b a w2) := by
  intro h
  let w1 := witnessWorld 7 40 100 true 3
  let w2 : World := { w1 with rel := fun a i => if i = 2 then .recipient else witnessRel a i }
  have heq : LowEquivalent witnessFields witnessBand 0 w1 w2 := by
    intro i f hf
    have hi := witness_fields_get i f hf
    obtain _ | _ | _ | _ | _ | i := i
    all_goals first
      | (simp only [witnessFields, witnessField, List.getElem?_cons_zero, List.getElem?_cons_succ,
          Option.some.injEq] at hf
         subst hf
         simp [w1, w2, authorizes, witnessWorld, witnessRel, AgreeAt])
      | omega
  have := ((h witnessFields witnessBand 0 w1 w2).1 heq).1 2 (by simp [witnessFields])
  simp [w1, w2, witnessWorld, witnessRel] at this

/-! ### The expectation a driver takes from the policy -/

/-- One datum changed between two worlds, in the stated way, at the stated precision. -/
def ChangedBy (b : BandWidth) (p : Precision) (ch : Change) (v1 v2 : Int) : Prop :=
  match p, ch with
  | .exact, _ => v1 ≠ v2
  | .banded, .withinBand => v1 ≠ v2 ∧ b.band v1 = b.band v2
  | .banded, .beyondBand => b.band v1 ≠ b.band v2
  | _, .withinBand => v1 ≠ v2
  | _, .beyondBand => True

private def oneField (c : InfoClass) (p : Precision) : List Field := [witnessField c p]

private def oneWorld (r : Relation) (d : Bool) (v : Int) : World :=
  { value := fun _ => v, present := fun _ => true, count := fun _ => 1,
    rel := fun _ _ => r, disclosed := fun _ => d }

/-- The expectation is sound: when the policy says the views must agree, the two worlds are
`LowEquivalent` and their observations are equal. A change of value alone is a change that
presence and count precision never show. -/
theorem mustAgree_sound (b : BandWidth) (c : InfoClass) (r : Relation) (d : Bool) (p : Precision)
    (ch : Change) (v1 v2 : Int) (hc : ChangedBy b p ch v1 v2) (h : mustAgree c r d p ch = true)
    (hshape : p = .exact ∨ p = .banded ∨ p = .presence ∨ p = .count) :
    LowEquivalent (oneField c p) b 0 (oneWorld r d v1) (oneWorld r d v2) ∧
    observe (oneField c p) b 0 (oneWorld r d v1) = observe (oneField c p) b 0 (oneWorld r d v2) := by
  have hl : LowEquivalent (oneField c p) b 0 (oneWorld r d v1) (oneWorld r d v2) := by
    intro i f hf
    have hi : i = 0 := by
      cases i with
      | zero => rfl
      | succ n => simp [oneField] at hf
    subst hi
    simp only [oneField, witnessField, List.getElem?_cons_zero, Option.some.injEq] at hf
    subst hf
    refine ⟨Iff.rfl, fun hauth => ?_⟩
    unfold mustAgree at h
    have hauth' : authorizes c r d = true := hauth
    simp only [hauth', ite_true] at h
    cases p <;> simp_all [AgreeAt, ChangedBy, oneWorld]
  exact ⟨hl, observe_noninterference _ _ _ _ _ hl⟩

end Aincrad.Information
