import Aincrad.Information.Projection

/-!
Disclosure events, belief projection and the rules for claims.

An outcome may legitimately reveal what a hidden fact did (a trap damages an actor). Such an
outcome is a disclosure event: authorized-state equivalence is proved only until the first
event that distinguishes the two worlds for the observer. A belief or a claim is what its
holder holds; no projection replaces it with the truth, and copies of one root are one piece
of evidence (INF-04, INF-08, INF-13).
-/

namespace Aincrad.Information

/-! ### Disclosure events (INF-02, INF-12 scope) -/

inductive Event where
  /-- An event writes the same value to a datum in every world. -/
  | set (k : Key) (v : Int)
  /-- A hidden cause lands on a target: the target takes the value of the cause (a trap's
  damage on the actor). -/
  | consequence (target cause : Key)
  /-- A disclosure makes a datum's consequence known to its holder. -/
  | disclose (k : Key)

def World.setValue (w : World) (k : Key) (v : Int) : World :=
  { w with value := fun j => if j = k then v else w.value j }

def World.setDisclosed (w : World) (k : Key) : World :=
  { w with disclosed := fun j => if j = k then true else w.disclosed j }

def step (w : World) : Event → World
  | .set k v => w.setValue k v
  | .consequence t c => w.setValue t (w.value c)
  | .disclose k => w.setDisclosed k

/-- The event tells the two worlds apart: it carries a difference in a hidden cause into a
datum, or discloses a datum whose values differ. -/
def Distinguishing (w1 w2 : World) : Event → Prop
  | .set _ _ => False
  | .consequence _ c => w1.value c ≠ w2.value c
  | .disclose k => w1.value k ≠ w2.value k

theorem agrees_of_equal (p : Precision) (l : Layout) (a : Observer) (w1 w2 : World) (k : Key)
    (h : w1.value k = w2.value k) : Agrees p l a w1 w2 k := by
  unfold Agrees
  cases visibility (l.cls k) (w1.rel a k) (w1.disclosed k) <;> simp [h]

theorem agrees_transport (p : Precision) (l : Layout) (a : Observer) (w1 w2 w1' w2' : World)
    (k : Key) (r1 : w1'.rel a k = w1.rel a k) (d1 : w1'.disclosed k = w1.disclosed k)
    (v1 : w1'.value k = w1.value k) (v2 : w2'.value k = w2.value k)
    (h : Agrees p l a w1 w2 k) : Agrees p l a w1' w2' k := by
  unfold Agrees at h ⊢
  rw [r1, d1, v1, v2]
  exact h

/-- Equivalence is preserved by every event that does not distinguish the worlds. -/
theorem step_preserves (p : Precision) (l : Layout) (a : Observer) (w1 w2 : World)
    (e : Event) (h : LowEquivalent p l a w1 w2) (hq : ¬ Distinguishing w1 w2 e) :
    LowEquivalent p l a (step w1 e) (step w2 e) := by
  intro k hk
  obtain ⟨hr, hd, hg⟩ := h k hk
  cases e with
  | set j v =>
    by_cases hkj : k = j
    · subst hkj
      refine ⟨hr, hd, agrees_of_equal _ _ _ _ _ _ ?_⟩
      simp [step, World.setValue]
    · refine ⟨hr, hd, agrees_transport p l a w1 w2 _ _ k rfl rfl ?_ ?_ hg⟩ <;>
        simp [step, World.setValue, hkj]
  | consequence t c =>
    have hc : w1.value c = w2.value c := by
      simp only [Distinguishing, ne_eq, Decidable.not_not] at hq; exact hq
    by_cases hkt : k = t
    · subst hkt
      refine ⟨hr, hd, agrees_of_equal _ _ _ _ _ _ ?_⟩
      simp [step, World.setValue, hc]
    · refine ⟨hr, hd, agrees_transport p l a w1 w2 _ _ k rfl rfl ?_ ?_ hg⟩ <;>
        simp [step, World.setValue, hkt]
  | disclose j =>
    have hv : w1.value j = w2.value j := by
      simp only [Distinguishing, ne_eq, Decidable.not_not] at hq; exact hq
    by_cases hkj : k = j
    · subst hkj
      refine ⟨hr, ?_, agrees_of_equal _ _ _ _ _ _ ?_⟩
      · simp [step, World.setDisclosed]
      · simpa [step, World.setDisclosed] using hv
    · refine ⟨hr, ?_, agrees_transport p l a w1 w2 _ _ k ?_ ?_ rfl rfl hg⟩
      · simp [step, World.setDisclosed, hkj, hd]
      · simp [step, World.setDisclosed]
      · simp [step, World.setDisclosed, hkj]

/-- A trace is quiet for the pair of worlds while none of its events distinguishes them. -/
def Quiet : World → World → List Event → Prop
  | _, _, [] => True
  | w1, w2, e :: es => ¬ Distinguishing w1 w2 e ∧ Quiet (step w1 e) (step w2 e) es

def run : World → List Event → World
  | w, [] => w
  | w, e :: es => run (step w e) es

/-- Equivalence holds along a trace until an authorized distinguishing event. -/
theorem trace_preserves (p : Precision) (l : Layout) (a : Observer) :
    ∀ (es : List Event) (w1 w2 : World), LowEquivalent p l a w1 w2 → Quiet w1 w2 es →
      LowEquivalent p l a (run w1 es) (run w2 es)
  | [], _, _, h, _ => h
  | e :: es, w1, w2, h, ⟨hq, hrest⟩ =>
    trace_preserves p l a es (step w1 e) (step w2 e) (step_preserves p l a w1 w2 e h hq) hrest

/-- The disclosure itself: a hidden cause lands on the observer's own datum. The worlds were
equivalent before the event, and after it the observation differs exactly because the
cause did. -/
theorem consequence_discloses (p : Precision) (l : Layout) (a : Observer) (w1 w2 : World)
    (t c : Key) (ht : t ∈ l.keys)
    (hpre : LowEquivalent p l a w1 w2)
    (hvis : visibility (l.cls t) (w1.rel a t) (w1.disclosed t) = .exact)
    (hcause : w1.value c ≠ w2.value c) :
    Distinguishing w1 w2 (.consequence t c) ∧
    observe p l a (step w1 (.consequence t c)) ≠ observe p l a (step w2 (.consequence t c)) := by
  refine ⟨hcause, ?_⟩
  obtain ⟨hr, hd, _⟩ := hpre t ht
  apply exact_change_moves_observation p l a _ _ t ht
  · simpa [step, World.setValue] using hr
  · simpa [step, World.setValue] using hd
  · simpa [step, World.setValue] using hvis
  · simpa [step, World.setValue] using hcause

/-! ### Belief projection (INF-04) -/

/-- What a holder holds of a fact: the value they believe and how firmly, and the root of
the evidence it rests on. -/
structure Claim where
  value : Int
  confidence : Nat
  root : Nat
  deriving DecidableEq, Repr

structure BeliefWorld where
  /-- What is true. Never consulted by a projection of belief. -/
  truth : Key → Int
  held : Observer → Key → Option Claim

/-- The projection of a person's belief about a fact is the claim they hold. -/
def projectBelief (w : BeliefWorld) (a : Observer) (k : Key) : Option Claim := w.held a k

/-- Belief projection preserves belief. -/
theorem projectBelief_preserves (w : BeliefWorld) (a : Observer) (k : Key) :
    projectBelief w a k = w.held a k := rfl

/-- Changing the truth, with everything held the same, moves no belief. -/
theorem projectBelief_independent_of_truth (w1 w2 : BeliefWorld)
    (hheld : w1.held = w2.held) (a : Observer) (k : Key) :
    projectBelief w1 a k = projectBelief w2 a k := by
  simp [projectBelief, hheld]

/-- A false belief is shown as the falsehood held: a world where the held value is not the
true one projects the held value. -/
theorem false_belief_stays_false :
    ∃ (w : BeliefWorld) (a : Observer) (k : Key) (c : Claim),
      projectBelief w a k = some c ∧ c.value ≠ w.truth k := by
  refine ⟨{ truth := fun _ => 1, held := fun _ _ => some ⟨2, 700, 0⟩ }, 0, 0, ⟨2, 700, 0⟩, ?_, ?_⟩
  · rfl
  · simp

/-! ### Claims about acts: incidents, impressions, presumptions (INF-13) -/

/-- A holder's incident: what they hold of an act, whose root of evidence they hold it on,
and how. An act has one true doer; no holder is shown it. -/
inductive Basis where
  | tookPart
  | saw
  | told (by_ : Observer)
  | read
  | board
  deriving DecidableEq, Repr

structure Incident where
  doer : Observer
  basis : Basis
  root : Nat
  deriving DecidableEq, Repr

structure ClaimWorld where
  /-- The true doer of each act, by act. -/
  actDoer : Nat → Observer
  /-- What each holder holds of each act. -/
  heldIncident : Observer → Nat → Option Incident
  /-- What each holder presumes another knows of each fact: their claim, not the other's. -/
  presumed : Observer → Observer → Key → Option Int
  /-- What each person really knows of each fact. -/
  knows : Observer → Key → Option Int

def projectIncident (w : ClaimWorld) (holder : Observer) (act : Nat) : Option Incident :=
  w.heldIncident holder act

def projectPresumed (w : ClaimWorld) (holder other : Observer) (k : Key) : Option Int :=
  w.presumed holder other k

/-- A told incident is the holder's claim: the act's true doer changes nothing a holder
holds or is shown of it. -/
theorem incident_claim_independent_of_act (w1 w2 : ClaimWorld)
    (hheld : w1.heldIncident = w2.heldIncident) (holder : Observer) (act : Nat) :
    projectIncident w1 holder act = projectIncident w2 holder act := by
  simp [projectIncident, hheld]

/-- A presumed entry is the holder's presumption: what the other person really knows,
changed, moves it not. -/
theorem presumed_independent_of_real_knowledge (w1 w2 : ClaimWorld)
    (hp : w1.presumed = w2.presumed) (holder other : Observer) (k : Key) :
    projectPresumed w1 holder other k = projectPresumed w2 holder other k := by
  simp [projectPresumed, hp]

/-- A told incident is not the act: holding it on another's word is a different standing
from having seen it, and it names the teller. -/
def Incident.heldAsAct (i : Incident) : Bool :=
  match i.basis with
  | .tookPart => true
  | .saw => true
  | .told _ => false
  | .read => false
  | .board => false

/-- Only what the holder took part in or saw is held as the act; what was told, read or
posted is a claim of whoever said it. -/
theorem told_incident_is_not_the_act (doer by_ root : Nat) :
    (Incident.mk doer (.told by_) root).heldAsAct = false := rfl

theorem read_and_posted_incidents_are_not_the_act (doer root : Nat) :
    (Incident.mk doer .read root).heldAsAct = false ∧
    (Incident.mk doer .board root).heldAsAct = false := ⟨rfl, rfl⟩

/-- The number of independent pieces of evidence behind a set of claims: one for each
distinct root, however many copies were heard. -/
def evidenceCount : List Nat → Nat
  | [] => 0
  | r :: rs => if r ∈ rs then evidenceCount rs else evidenceCount rs + 1

/-- A further copy of a root already held is not further evidence. -/
theorem copy_of_one_root_adds_no_evidence (r : Nat) (rs : List Nat) (h : r ∈ rs) :
    evidenceCount (r :: rs) = evidenceCount rs := by
  simp [evidenceCount, h]

/-- A second root is a second piece of evidence. -/
theorem second_root_adds_one (r : Nat) (rs : List Nat) (h : r ∉ rs) :
    evidenceCount (r :: rs) = evidenceCount rs + 1 := by
  simp [evidenceCount, h]

/-- Told twice from one root, then once by a second: one piece, then two. -/
theorem told_twice_then_second_root :
    evidenceCount [7] = 1 ∧ evidenceCount [7, 7] = 1 ∧ evidenceCount [9, 7, 7] = 2 := by
  decide

/-! ### Answers: whose answer counts toward whom (INF-02/13) -/

structure AnswerWorld where
  /-- Accepted and refused counts of answers `to` gave `from`. -/
  answers : Observer → Observer → Nat × Nat

/-- What the proposer expects of an addressee is read from the answers that addressee gave
that proposer, and nothing else. -/
def expectedAnswer (w : AnswerWorld) (proposer addressee : Observer) : Nat × Nat :=
  w.answers proposer addressee

/-- Another person's answer counts toward a third party: changing the answers of any other
pair moves the proposer's expectation of nobody. -/
theorem expectation_ignores_other_pairs (w1 w2 : AnswerWorld) (proposer addressee : Observer)
    (h : w1.answers proposer addressee = w2.answers proposer addressee) :
    expectedAnswer w1 proposer addressee = expectedAnswer w2 proposer addressee := h

end Aincrad.Information
