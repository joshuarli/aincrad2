import Aincrad.Information.Projection

/-!
Disclosure events, belief projection and the rules for claims.

An outcome may legitimately reveal what a hidden fact did (a trap damages an actor). Such an
outcome is a disclosure event: authorized-state equivalence is proved only until the first
event that distinguishes the two worlds for the observer. A belief or a claim is what its
holder holds, recalled at the holder's retrieval share; no projection replaces it with the
truth, and copies of one root of evidence are one piece of it, up to the cap production keeps.
-/

namespace Aincrad.Information

/-! ### Disclosure events -/

inductive Event where
  /-- An event writes the same value to a datum in every world. -/
  | set (i : Nat) (v : Int)
  /-- A hidden cause lands on a target: the target takes the value of the cause (a trap's
  damage on the actor). -/
  | consequence (target cause : Nat)
  /-- A disclosure makes a datum's consequence known to its holder. -/
  | disclose (i : Nat)

def World.setValue (w : World) (i : Nat) (v : Int) : World :=
  { w with value := fun j => if j = i then v else w.value j }

def World.setDisclosed (w : World) (i : Nat) : World :=
  { w with disclosed := fun j => if j = i then true else w.disclosed j }

def step (w : World) : Event → World
  | .set i v => w.setValue i v
  | .consequence t c => w.setValue t (w.value c)
  | .disclose i => w.setDisclosed i

/-- The event tells the two worlds apart for the observer: it carries a difference in a hidden
cause into a datum, or discloses a datum the observer stands differently to or whose state
differs. -/
def Distinguishing (a : Observer) (w1 w2 : World) : Event → Prop
  | .set _ _ => False
  | .consequence _ c => w1.value c ≠ w2.value c
  | .disclose j => w1.rel a j ≠ w2.rel a j ∨ w1.value j ≠ w2.value j ∨
      w1.present j ≠ w2.present j ∨ w1.count j ≠ w2.count j

/-- Writing a value that is equal in both worlds, with everything else carried over, keeps
authorized-state equivalence. -/
theorem lowEquivalent_update_value (fs : List Field) (b : BandWidth) (a : Observer)
    (w1 w2 w1' w2' : World) (j : Nat) (h : LowEquivalent fs b a w1 w2)
    (hp1 : w1'.present = w1.present) (hc1 : w1'.count = w1.count)
    (hr1 : w1'.rel = w1.rel) (hd1 : w1'.disclosed = w1.disclosed)
    (hp2 : w2'.present = w2.present) (hc2 : w2'.count = w2.count)
    (hr2 : w2'.rel = w2.rel) (hd2 : w2'.disclosed = w2.disclosed)
    (hv1 : ∀ i, i ≠ j → w1'.value i = w1.value i) (hv2 : ∀ i, i ≠ j → w2'.value i = w2.value i)
    (hj : w1'.value j = w2'.value j) : LowEquivalent fs b a w1' w2' := by
  intro i f hf
  obtain ⟨hiff, hag⟩ := h i f hf
  simp only [hr1, hd1, hr2, hd2]
  refine ⟨hiff, fun hA => ?_⟩
  have hg := hag hA
  have hv : w1'.value i = w2'.value i ∨ (w1'.value i = w1.value i ∧ w2'.value i = w2.value i) := by
    by_cases hij : i = j
    · subst hij; exact Or.inl hj
    · exact Or.inr ⟨hv1 i hij, hv2 i hij⟩
  cases hq : f.precision <;> rw [hq] at hg <;> simp only [AgreeAt, hp1, hp2, hc1, hc2] at hg ⊢
  · obtain ⟨g1, g2, g3⟩ := hg
    refine ⟨g1, g2, ?_⟩
    rcases hv with h' | ⟨h1, h2⟩
    · exact h'
    · rw [h1, h2]; exact g3
  · obtain ⟨g1, g2, g3⟩ := hg
    refine ⟨g1, g2, ?_⟩
    rcases hv with h' | ⟨h1, h2⟩
    · rw [h']
    · rw [h1, h2]; exact g3
  · exact hg
  · exact hg

/-- Equivalence is preserved by every event that does not distinguish the worlds. -/
theorem step_preserves (fs : List Field) (b : BandWidth) (a : Observer) (w1 w2 : World)
    (e : Event) (h : LowEquivalent fs b a w1 w2) (hq : ¬ Distinguishing a w1 w2 e) :
    LowEquivalent fs b a (step w1 e) (step w2 e) := by
  cases e with
  | set j v =>
    exact lowEquivalent_update_value fs b a w1 w2 _ _ j h rfl rfl rfl rfl rfl rfl rfl rfl
      (fun i hi => by simp [step, World.setValue, hi]) (fun i hi => by simp [step, World.setValue, hi])
      (by simp [step, World.setValue])
  | consequence t c =>
    have hc : w1.value c = w2.value c := by
      simp only [Distinguishing, ne_eq, Decidable.not_not] at hq; exact hq
    exact lowEquivalent_update_value fs b a w1 w2 _ _ t h rfl rfl rfl rfl rfl rfl rfl rfl
      (fun i hi => by simp [step, World.setValue, hi]) (fun i hi => by simp [step, World.setValue, hi])
      (by simp [step, World.setValue, hc])
  | disclose j =>
    simp only [Distinguishing, not_or, ne_eq, Decidable.not_not] at hq
    obtain ⟨hr, hv, hpr, hcn⟩ := hq
    intro i f hf
    obtain ⟨hiff, hag⟩ := h i f hf
    by_cases hij : i = j
    · subst hij
      simp only [step, World.setDisclosed, ite_true, hr]
      refine ⟨trivial, fun _ => ?_⟩
      cases f.precision <;> simp [AgreeAt, hv, hpr, hcn]
    · simp only [step, World.setDisclosed, hij, ite_false]
      exact ⟨hiff, hag⟩

/-- A trace is quiet for the pair of worlds while none of its events distinguishes them. -/
def Quiet (a : Observer) : World → World → List Event → Prop
  | _, _, [] => True
  | w1, w2, e :: es => ¬ Distinguishing a w1 w2 e ∧ Quiet a (step w1 e) (step w2 e) es

def run : World → List Event → World
  | w, [] => w
  | w, e :: es => run (step w e) es

/-- Equivalence holds along a trace until an authorized distinguishing event. -/
theorem trace_preserves (fs : List Field) (b : BandWidth) (a : Observer) :
    ∀ (es : List Event) (w1 w2 : World), LowEquivalent fs b a w1 w2 → Quiet a w1 w2 es →
      LowEquivalent fs b a (run w1 es) (run w2 es)
  | [], _, _, h, _ => h
  | e :: es, w1, w2, h, ⟨hq, hrest⟩ =>
    trace_preserves fs b a es (step w1 e) (step w2 e) (step_preserves fs b a w1 w2 e h hq) hrest

/-- The disclosure itself: a hidden cause lands on the observer's own exact datum. The event
distinguishes the worlds and the observation differs after it. -/
theorem consequence_discloses (fs : List Field) (b : BandWidth) (a : Observer) (w1 w2 : World)
    (t c : Nat) (f : Field) (hf : fs[t]? = some f)
    (hauth : authorizes f.cls (w1.rel a t) (w1.disclosed t) = true)
    (hr : w1.rel a t = w2.rel a t) (hd : w1.disclosed t = w2.disclosed t)
    (hp : f.precision = .exact) (hcause : w1.value c ≠ w2.value c) :
    Distinguishing a w1 w2 (.consequence t c) ∧
    observe fs b a (step w1 (.consequence t c)) ≠ observe fs b a (step w2 (.consequence t c)) := by
  refine ⟨hcause, ?_⟩
  exact exact_change_moves_observation fs b a _ _ t f hf
    (by simpa [step, World.setValue] using hauth) (by simpa [step, World.setValue] using hr)
    (by simpa [step, World.setValue] using hd) hp (by simpa [step, World.setValue] using hcause)

/-! ### Belief projection (INF-04) -/

/-- The provenance attached to a stored claim. A book source needs the item table to identify
its guide; an absent author is projected as observed, matching the view layer. -/
inductive StoredSource where
  | observed
  | registry (location : Nat)
  | told (person : Observer)
  | book (item : Nat)
  deriving DecidableEq, Repr

inductive ProjectedSource where
  | observed
  | registry (location : Nat)
  | told (person : Observer)
  | guide (author item : Nat)
  deriving DecidableEq, Repr

def projectSource (author : Nat → Option Nat) : StoredSource → ProjectedSource
  | .observed => .observed
  | .registry location => .registry location
  | .told person => .told person
  | .book item => match author item with
    | none => .observed
    | some person => .guide person item

/-- What a holder holds of a fact: the value they believe, how surely (permille), the root
of the evidence it rests on, and its stored provenance. -/
structure Claim where
  value : Int
  confidence : Nat
  root : Nat
  source : StoredSource
  deriving DecidableEq, Repr

structure BeliefWorld where
  /-- What is true. Never consulted by a projection of belief. -/
  truth : Nat → Int
  held : Observer → Nat → Option Claim
  /-- The share of what a mind holds that it retrieves, in permille. -/
  share : Observer → Nat
  /-- The author lookup used when a stored book source is projected to a controller. -/
  itemAuthor : Nat → Option Nat

/-- What a controller is shown of a belief: the value as held, the stored confidence retained,
and the confidence as recalled at the holder's retrieval share, rounded down. -/
structure BeliefView where
  value : Int
  retained : Nat
  confidence : Nat
  source : ProjectedSource
  deriving DecidableEq, Repr

def recalled (confidence share : Nat) : Nat := confidence * share / 1000

def projectBelief (w : BeliefWorld) (a : Observer) (k : Nat) : Option BeliefView :=
  (w.held a k).map fun c =>
    ⟨c.value, c.confidence, recalled c.confidence (w.share a), projectSource w.itemAuthor c.source⟩

/-- Faithfulness states the observable fields independently of the projector definition: a
missing claim stays absent, and a held claim keeps its value, retained confidence, recalled
confidence, and projected source. -/
abbrev BeliefProjector := BeliefWorld → Observer → Nat → Option BeliefView

def BeliefFaithful (project : BeliefProjector) : Prop :=
  ∀ w a k, match w.held a k, project w a k with
    | none, none => True
    | some c, some v => v.value = c.value ∧ v.retained = c.confidence ∧
        v.confidence = recalled c.confidence (w.share a) ∧
        v.source = projectSource w.itemAuthor c.source
    | _, _ => False

/-- Communicated knowledge supplies a claim; it does not repair that claim from truth. The
truth-change event models a change to the underlying fact without changing what anyone holds. -/
inductive BeliefEvent where
  | learn (who key : Nat) (claim : Claim)
  | truthChanges (key : Nat) (value : Int)

def stepBelief (w : BeliefWorld) : BeliefEvent → BeliefWorld
  | .learn who key claim =>
      { w with held := fun a k => if a = who ∧ k = key then some claim else w.held a k }
  | .truthChanges key value =>
      { w with truth := fun k => if k = key then value else w.truth k }

/-- The real projector meets each field-level faithfulness clause, including absence. -/
theorem projectBelief_faithful : BeliefFaithful projectBelief := by
  intro w a k
  cases h : w.held a k <;> simp [projectBelief, h]

/-- Applying the same communicated claim or truth-change event to worlds with the same held
claims, retrieval shares and item-author lookup produces the same projected belief. Truth may
differ before the event; only the supplied claim is learned. -/
theorem belief_event_independent_of_truth (w1 w2 : BeliefWorld) (e : BeliefEvent)
    (hheld : w1.held = w2.held) (hshare : w1.share = w2.share)
    (hauthor : w1.itemAuthor = w2.itemAuthor) (a k : Nat) :
    projectBelief (stepBelief w1 e) a k = projectBelief (stepBelief w2 e) a k := by
  cases e <;> simp [projectBelief, stepBelief, hheld, hshare, hauthor]

/-- The value shown is the value held: never the truth's. -/
theorem belief_value_preserved (w : BeliefWorld) (a : Observer) (k : Nat) :
    (projectBelief w a k).map (·.value) = (w.held a k).map (·.value) := by
  simp [projectBelief, Option.map_map, Function.comp_def]

/-- The retained confidence is the stored one; the recalled one is scaled by the retrieval
share and never exceeds it when the share is at most a thousand permille. -/
theorem belief_confidence_scaled (w : BeliefWorld) (a : Observer) (k : Nat) (c : Claim)
    (h : w.held a k = some c) (hs : w.share a ≤ 1000) :
    ∃ v, projectBelief w a k = some v ∧ v.retained = c.confidence ∧
      v.confidence = c.confidence * w.share a / 1000 ∧ v.confidence ≤ c.confidence := by
  refine ⟨⟨c.value, c.confidence, recalled c.confidence (w.share a),
      projectSource w.itemAuthor c.source⟩, by simp [projectBelief, h], rfl, rfl, ?_⟩
  show c.confidence * w.share a / 1000 ≤ c.confidence
  exact Nat.div_le_of_le_mul (by
    have := Nat.mul_le_mul_left c.confidence hs
    omega)

/-- Changing the truth, with everything held the same, moves no belief. -/
theorem belief_independent_of_truth (w1 w2 : BeliefWorld) (hheld : w1.held = w2.held)
    (hshare : w1.share = w2.share) (hauthor : w1.itemAuthor = w2.itemAuthor)
    (a : Observer) (k : Nat) :
    projectBelief w1 a k = projectBelief w2 a k := by
  simp [projectBelief, hheld, hshare, hauthor]

/-- A false belief is shown as the falsehood held. -/
theorem false_belief_stays_false :
    ∃ (w : BeliefWorld) (a : Observer) (k : Nat) (v : BeliefView),
      projectBelief w a k = some v ∧ v.value ≠ w.truth k := by
  let w : BeliefWorld :=
    { truth := (fun _ => 1),
      held := (fun _ _ => some ⟨2, 700, 0, .observed⟩),
      share := (fun _ => 500), itemAuthor := (fun _ => none) }
  refine ⟨w, 0, 0, ⟨2, 700, 350, .observed⟩, ?_, ?_⟩
  · simp [w, projectBelief, recalled, projectSource]
  · simp [w]

/-! ### Evidence: copies of one root are one piece (INF-13) -/

/-- The evidence behind an incident: the root of the first account and the further distinct
roots that support it, as production keeps them. -/
structure Evidence where
  origin : Option Nat
  support : List Nat
  deriving DecidableEq, Repr

/-- Production keeps at most four supporting roots. -/
def supportCap : Nat := 4

/-- One account of the act arrives, resting on `root`, from any teller. A root already held, or
one that finds the supporting roots full, adds nothing. -/
def arrive (e : Evidence) (root : Nat) : Evidence :=
  match e.origin with
  | none => { e with origin := some root }
  | some o =>
    if root = o ∨ root ∈ e.support ∨ supportCap ≤ e.support.length then e
    else { e with support := e.support ++ [root] }

def pieces (e : Evidence) : Nat := (if e.origin.isSome then 1 else 0) + e.support.length

def gather (roots : List Nat) : Evidence := roots.foldl arrive ⟨none, []⟩

/-- A further copy of a root already held is not further evidence. -/
theorem copy_of_a_held_root_adds_nothing (e : Evidence) (r : Nat)
    (hwf : e.origin = none → e.support = []) (h : e.origin = some r ∨ r ∈ e.support) :
    arrive e r = e := by
  unfold arrive
  cases ho : e.origin with
  | none =>
    rw [ho] at h
    rcases h with h | h
    · simp at h
    · rw [hwf ho] at h; simp at h
  | some o =>
    rw [ho] at h
    have : r = o ∨ r ∈ e.support := by
      rcases h with h | h
      · exact Or.inl (Option.some.inj h).symm
      · exact Or.inr h
    show (if r = o ∨ r ∈ e.support ∨ supportCap ≤ e.support.length then e else _) = e
    exact if_pos (by rcases this with h | h; exact Or.inl h; exact Or.inr (Or.inl h))

/-- A new root below the cap is one more piece. -/
theorem a_new_root_adds_one (e : Evidence) (o r : Nat) (ho : e.origin = some o) (hne : r ≠ o)
    (hnot : r ∉ e.support) (hcap : e.support.length < supportCap) :
    pieces (arrive e r) = pieces e + 1 := by
  unfold arrive pieces
  simp [ho, hne, hnot, Nat.not_le.mpr hcap]
  omega

/-- No set of accounts is ever more than five pieces. -/
theorem pieces_at_most_five (roots : List Nat) : pieces (gather roots) ≤ 5 := by
  have key : ∀ (rs : List Nat) (e : Evidence), e.support.length ≤ supportCap →
      (rs.foldl arrive e).support.length ≤ supportCap := by
    intro rs
    induction rs with
    | nil => intro e h; exact h
    | cons r rs ih =>
      intro e h
      apply ih
      unfold arrive
      cases e.origin with
      | none => simpa using h
      | some o =>
        by_cases hc : r = o ∨ r ∈ e.support ∨ supportCap ≤ e.support.length
        · simpa [hc] using h
        · have : e.support.length < supportCap := by
            simp only [not_or, Nat.not_le] at hc; exact hc.2.2
          simp only [hc, if_false, List.length_append, List.length_singleton]
          omega
  have := key roots ⟨none, []⟩ (by simp [supportCap])
  unfold pieces
  have h2 : (if (gather roots).origin.isSome then 1 else 0) ≤ 1 := by split <;> omega
  simp only [supportCap] at this
  unfold gather at *
  omega

/-- Told twice from one root, then once by a second: one piece, then two; and six distinct
roots stop at the cap of five. -/
theorem told_twice_then_second_root :
    pieces (gather [7]) = 1 ∧ pieces (gather [7, 7]) = 1 ∧ pieces (gather [9, 7, 7]) = 2 ∧
    pieces (gather [1, 2, 3, 4, 5, 6]) = 5 := by
  decide

/-! ### Claims about acts, impressions and presumptions (INF-13) -/

/-- How the holder came by an incident. A told incident is a claim of the teller. -/
inductive Basis where
  | tookPart
  | saw
  | told (by_ : Observer)
  | read
  | board
  deriving DecidableEq, Repr

structure Incident where
  key : Nat
  doer : Observer
  basis : Basis
  root : Nat
  deriving DecidableEq, Repr

def Incident.heldAsAct (i : Incident) : Bool :=
  match i.basis with
  | .tookPart => true
  | .saw => true
  | .told _ => false
  | .read => false
  | .board => false

/-- Production's cap on the incidents an impression rests on. -/
def impressionSupport : Nat := 4

/-- What a holder makes of a person: the incidents they hold of them, newest first, at most
`impressionSupport` of them. -/
def impressionOf (held : List Incident) (about : Observer) : List Nat :=
  ((held.filter (fun i => i.doer = about)).map (·.key)).take impressionSupport

structure ClaimWorld where
  /-- The true doer of each act, by act key. -/
  actDoer : Nat → Observer
  /-- What each holder holds of each act, newest first. -/
  held : Observer → List Incident
  /-- What each holder presumes another knows of each fact: their claim, not the other's. -/
  presumed : Observer → Observer → Nat → Option Int
  /-- What each person really knows of each fact. -/
  knows : Observer → Nat → Option Int
  /-- Accepted and refused counts of the answers `to` gave `from`. -/
  answers : Observer → Observer → Nat × Nat

inductive ClaimEvent where
  /-- The truth about who did an act. -/
  | actDoneBy (act doer : Nat)
  /-- Someone's real knowledge of a fact changes. -/
  | otherLearns (who k : Nat) (v : Int)
  /-- A teller says an incident to a hearer, who holds it as told. -/
  | told (teller hearer : Observer) (i : Incident)
  /-- A holder presumes what another knows. -/
  | presumes (holder other k : Nat) (v : Int)
  /-- `to` answered `from`. -/
  | answered (from_ to : Observer) (accepted : Bool)

def applyClaim (w : ClaimWorld) : ClaimEvent → ClaimWorld
  | .actDoneBy act doer => { w with actDoer := fun j => if j = act then doer else w.actDoer j }
  | .otherLearns who k v => { w with knows := fun p j => if p = who ∧ j = k then some v else w.knows p j }
  | .told teller hearer i =>
    { w with held := fun h => if h = hearer then { i with basis := .told teller } :: w.held h else w.held h }
  | .presumes holder other k v =>
    { w with presumed := fun h o j =>
        if h = holder ∧ o = other ∧ j = k then some v else w.presumed h o j }
  | .answered f t accepted =>
    { w with answers := fun p q =>
        if p = f ∧ q = t then
          (if accepted then ((w.answers p q).1 + 1, (w.answers p q).2)
           else ((w.answers p q).1, (w.answers p q).2 + 1))
        else w.answers p q }

/-- The public claim stores shared by two holders under comparison. Truth (`actDoer`) and another
person's actual knowledge (`knows`) are deliberately excluded. -/
def ClaimStoresEqual (w1 w2 : ClaimWorld) : Prop :=
  w1.held = w2.held ∧ w1.presumed = w2.presumed ∧ w1.answers = w2.answers

/-- The same supplied event updates equal claim stores equally, even if the worlds disagree on
the true doer or on what another person actually knows. In particular, told and presumed
values come from the event, never from those truth stores. -/
theorem same_event_preserves_claim_stores (w1 w2 : ClaimWorld) (e : ClaimEvent)
    (h : ClaimStoresEqual w1 w2) :
    ClaimStoresEqual (applyClaim w1 e) (applyClaim w2 e) := by
  cases e <;> simp [ClaimStoresEqual, applyClaim, h.1, h.2.1, h.2.2]

/-- A change of the truth moves no claim anyone holds: not an incident, not an impression, not
a presumption, not an answer count. The truth about an act and another's real knowledge never
correct a holder. -/
theorem truth_changes_leave_claims (w : ClaimWorld) (e : ClaimEvent)
    (he : (∃ act doer, e = .actDoneBy act doer) ∨ (∃ who k v, e = .otherLearns who k v)) :
    (applyClaim w e).held = w.held ∧ (applyClaim w e).presumed = w.presumed ∧
    (applyClaim w e).answers = w.answers := by
  rcases he with ⟨act, doer, rfl⟩ | ⟨who, k, v, rfl⟩ <;> simp [applyClaim]

/-- A telling makes the hearer hold the incident as the teller's claim: not as the act. -/
theorem told_is_held_as_a_claim (w : ClaimWorld) (teller hearer : Observer) (i : Incident) :
    ∃ held, (applyClaim w (.told teller hearer i)).held hearer = held :: w.held hearer ∧
      held.basis = .told teller ∧ held.heldAsAct = false := by
  refine ⟨{ i with basis := .told teller }, by simp [applyClaim], rfl, rfl⟩

/-- An impression is read from the holder's own incidents and from nothing else: two worlds
in which the holder holds the same incidents give the same impression, whatever else differs. -/
theorem impression_depends_only_on_held (w1 w2 : ClaimWorld) (holder about : Observer)
    (h : w1.held holder = w2.held holder) :
    impressionOf (w1.held holder) about = impressionOf (w2.held holder) about := by
  rw [h]

/-- An impression rests on at most `impressionSupport` incidents, all of the person it is of. -/
theorem impression_support_bounded (held : List Incident) (about : Observer) :
    (impressionOf held about).length ≤ impressionSupport := by
  unfold impressionOf
  rw [List.length_take, List.length_map]
  exact Nat.min_le_left _ _

/-- Another pair's answer moves no count of the proposer's: the expectation a proposer holds
of an addressee reads the answers that addressee gave that proposer. -/
theorem another_answer_leaves_the_pair (w : ClaimWorld) (f t p q : Observer) (accepted : Bool)
    (h : ¬ (p = f ∧ q = t)) : (applyClaim w (.answered f t accepted)).answers p q = w.answers p q := by
  simp [applyClaim, h]

end Aincrad.Information
