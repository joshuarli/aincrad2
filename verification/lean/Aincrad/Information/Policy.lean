/-!
The information-boundary policy: what an observer may be shown, stated before and apart
from any projector.

A datum belongs to one of eight classes. How one observer stands to it (`Relation`) and
whether a disclosure event has made its consequence known decide how much of it the policy
authorizes: nothing, its public band, or exactly. `LowEquivalent` is written from those
authorizations alone. It never mentions a projection; the projector in `Projection.lean` is
what is proved against it.

Excluded side channels (every information report lists them): wall-clock and scheduling
latency, panics and their text, allocation and memory counters, non-causal decision
tallies, the order random streams are consumed in, encoded size, database timing and the
unhashed prose of the telling pack.
-/

namespace Aincrad.Information

abbrev Observer := Nat
abbrev Key := Nat

/-- The classes of controller-visible state. The match in `visibility` is total, so a
class added here is not accepted until the policy says what it shows. -/
inductive InfoClass where
  | publicRules
  | ownState
  | authorizedPerception
  | rememberedObservation
  | sourcedBelief
  | explicitlyShared
  | consequenceDisclosure
  | privilegedDiagnostic
  deriving DecidableEq, Repr

/-- How one observer stands to one datum. -/
inductive Relation where
  /-- The datum is the observer's own state, memory, belief or claim. -/
  | holder
  /-- The observer's senses reach the datum now. -/
  | perceiver
  /-- The observer was told or shown it by the one who held it. -/
  | recipient
  /-- None of the above. -/
  | stranger
  deriving DecidableEq, Repr

/-- What the policy authorizes the observer to learn of a datum. -/
inductive Visibility where
  | hidden
  | banded
  | exact
  deriving DecidableEq, Repr

/-- The policy table. `disclosed` says a disclosure event has made a consequence known to
the one it fell on. -/
def visibility (c : InfoClass) (r : Relation) (disclosed : Bool) : Visibility :=
  match c, r with
  | .publicRules, _ => .exact
  | .ownState, .holder => .exact
  | .ownState, _ => .hidden
  | .authorizedPerception, .perceiver => .banded
  | .authorizedPerception, _ => .hidden
  | .rememberedObservation, .holder => .exact
  | .rememberedObservation, _ => .hidden
  | .sourcedBelief, .holder => .exact
  | .sourcedBelief, _ => .hidden
  | .explicitlyShared, .holder => .exact
  | .explicitlyShared, .recipient => .exact
  | .explicitlyShared, _ => .hidden
  | .consequenceDisclosure, .holder => if disclosed then .exact else .hidden
  | .consequenceDisclosure, _ => .hidden
  | .privilegedDiagnostic, _ => .hidden

/-- The public precision: values in one band are one thing to an observer who is only
authorized to see the band. -/
structure Precision where
  width : Nat
  deriving Repr

def Precision.band (p : Precision) (v : Int) : Int := v / (Int.ofNat p.width)

/-- The static classification of the state: which keys exist and the class of each. Equal
in the two worlds of a comparison. -/
structure Layout where
  keys : List Key
  cls : Key → InfoClass

/-- A world as the policy sees it: every datum's true value, how each observer stands to
each datum, and which consequences have been disclosed. -/
structure World where
  value : Key → Int
  rel : Observer → Key → Relation
  disclosed : Key → Bool

/-- What the policy lets observer `a` hold of datum `k` in `w` to agree on. -/
def Agrees (p : Precision) (l : Layout) (a : Observer) (w1 w2 : World) (k : Key) : Prop :=
  match visibility (l.cls k) (w1.rel a k) (w1.disclosed k) with
  | .hidden => True
  | .banded => p.band (w1.value k) = p.band (w2.value k)
  | .exact => w1.value k = w2.value k

/-- Authorized-state equivalence: the observer stands the same way to every datum, the same
disclosures have happened, and every datum the policy authorizes them agrees at the
authorized precision. Written from the classification only. -/
def LowEquivalent (p : Precision) (l : Layout) (a : Observer) (w1 w2 : World) : Prop :=
  ∀ k, k ∈ l.keys →
    w1.rel a k = w2.rel a k ∧ w1.disclosed k = w2.disclosed k ∧ Agrees p l a w1 w2 k

theorem lowEquivalent_refl (p : Precision) (l : Layout) (a : Observer) (w : World) :
    LowEquivalent p l a w w := by
  intro k _
  refine ⟨rfl, rfl, ?_⟩
  unfold Agrees
  cases visibility (l.cls k) (w.rel a k) (w.disclosed k) <;> simp

theorem lowEquivalent_symm (p : Precision) (l : Layout) (a : Observer) (w1 w2 : World)
    (h : LowEquivalent p l a w1 w2) : LowEquivalent p l a w2 w1 := by
  intro k hk
  obtain ⟨hr, hd, hg⟩ := h k hk
  refine ⟨hr.symm, hd.symm, ?_⟩
  unfold Agrees at hg ⊢
  rw [← hr, ← hd]
  revert hg
  cases visibility (l.cls k) (w1.rel a k) (w1.disclosed k) <;> intro hg <;>
    first | trivial | exact hg.symm

/-- How a datum differs between the two worlds of a comparison. -/
inductive Change where
  | withinBand
  | beyondBand
  deriving DecidableEq, Repr

/-- The model's expectation for one nominated secret: must the two views agree? Computed
from the class of the datum, how the observer stands to it, whether it is disclosed and how
far it changed. A datum that is authorized at its exact value "may differ": whether the
production view shows it is what the positive control measures. -/
def mustAgree (c : InfoClass) (r : Relation) (disclosed : Bool) (ch : Change) : Bool :=
  match visibility c r disclosed with
  | .hidden => true
  | .banded => ch == .withinBand
  | .exact => false

end Aincrad.Information
