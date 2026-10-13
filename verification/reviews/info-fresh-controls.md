# Independent kernel controls and weakened counterexamples

Reviewed at `8e06a938` on 2026-10-13. The standalone module below was compiled with the pinned Lean toolchain and replayed by `leanchecker --fresh InfoFresh`; both exited 0. It imports only the reviewed model modules and is not imported by `Aincrad`, added to `lakefile.toml`, or registered in the accepted theorem closure. Ordinary kernel `decide` is used; no `native_decide`, new axiom or `sorry` is introduced.

To reproduce, put the fenced module at repository-root `.work/tmp/InfoFresh.lean` after checking `.work/` is ignored through the git-local exclude file. From `verification/lean`, run:

```sh
lake build Aincrad.Information.Disclosure Aincrad.Information.BattlePolicy
lake env lean --root=../../.work/tmp -o ../../.work/tmp/InfoFresh.olean ../../.work/tmp/InfoFresh.lean
lake env sh -c 'LEAN_PATH="$LEAN_PATH:../../.work/tmp" leanchecker --fresh InfoFresh < /dev/null'
```

No production build, suite or performance measurement is part of this check. The controls witness nonempty false books, all source variants, absent claims, necessary author lookup equality, nonempty same-event claim stores, false-doer telling, nonempty impressions, bounded evidence roots, audible blind targets and choices, visual/aural positive controls, and visible/hidden rejection differences. The weakened models demonstrate lost faithfulness and actual truth/choice/rejection leaks; they are successful refutations, not expected compiler failures.

```lean
import Aincrad.Information.Disclosure
import Aincrad.Information.BattlePolicy

namespace InfoFresh
open Aincrad.Information

def heldBook : Claim := ⟨17, 700, 8, .book 4⟩
def bw (truth : Int) (author : Option Nat) : BeliefWorld :=
  { truth := fun _ => truth, held := fun _ _ => some heldBook,
    share := fun _ => 500, itemAuthor := fun _ => author }

theorem belief_nonempty_false_book :
    projectBelief (bw 99 (some 9)) 0 0 = some ⟨17, 700, 350, .guide 9 4⟩ := by
  decide

theorem source_variants :
    projectSource (fun _ => none) .observed = .observed ∧
    projectSource (fun _ => none) (.registry 3) = .registry 3 ∧
    projectSource (fun _ => none) (.told 2) = .told 2 ∧
    projectSource (fun _ => none) (.book 4) = .observed ∧
    projectSource (fun _ => some 9) (.book 4) = .guide 9 4 := by decide

theorem author_equality_is_needed :
    projectBelief (bw 99 (some 9)) 0 0 ≠ projectBelief (bw 99 (some 10)) 0 0 := by decide

theorem truth_pair_control :
    projectBelief (bw 99 (some 9)) 0 0 = projectBelief (bw 100 (some 9)) 0 0 := by decide

theorem absent_control :
    projectBelief { bw 99 (some 9) with held := fun _ _ => none } 0 0 = none := by decide

def emptyBelief : BeliefProjector := fun _ _ _ => none
theorem empty_is_not_faithful : ¬ BeliefFaithful emptyBelief := by
  intro h
  have hh := h (bw 99 (some 9)) 0 0
  simp [bw, emptyBelief] at hh

def truthBelief : BeliefProjector := fun w a k =>
  (w.held a k).map fun c =>
    ⟨w.truth k, c.confidence, recalled c.confidence (w.share a), projectSource w.itemAuthor c.source⟩
theorem truth_replacement_is_not_faithful : ¬ BeliefFaithful truthBelief := by
  intro h
  have hh := h (bw 99 (some 9)) 0 0
  simp [bw, truthBelief, heldBook] at hh

def unscaledBelief : BeliefProjector := fun w a k =>
  (w.held a k).map fun c =>
    ⟨c.value, c.confidence, c.confidence, projectSource w.itemAuthor c.source⟩
theorem unscaled_is_not_faithful : ¬ BeliefFaithful unscaledBelief := by
  intro h
  have hh := h (bw 99 (some 9)) 0 0
  simp [bw, unscaledBelief, heldBook, recalled] at hh
def eraseBeliefSource : BeliefProjector := fun w a k =>
  (projectBelief w a k).map fun v => { v with source := .observed }
theorem erased_book_is_not_faithful : ¬ BeliefFaithful eraseBeliefSource := by
  intro h
  have hh := h (bw 99 (some 9)) 0 0
  simp [bw, eraseBeliefSource, heldBook, projectBelief, projectSource, recalled] at hh

def cw (doer : Nat) (known : Option Int) : ClaimWorld :=
  { actDoer := fun _ => doer,
    held := fun _ => [⟨3, 17, .told 4, 8⟩],
    presumed := fun _ _ _ => some 5,
    knows := fun _ _ => known, answers := fun _ _ => (2, 1) }
def supplied : Incident := ⟨3, 17, .saw, 8⟩

theorem nonempty_claim_stores : ClaimStoresEqual (cw 99 none) (cw 100 (some 9)) := by
  simp [ClaimStoresEqual, cw]
theorem same_event_nonempty (e : ClaimEvent) :
    ClaimStoresEqual (applyClaim (cw 99 none) e) (applyClaim (cw 100 (some 9)) e) :=
  same_event_preserves_claim_stores _ _ _ nonempty_claim_stores
theorem telling_retains_false_doer :
    ((applyClaim (cw 99 none) (.told 4 5 supplied)).held 5).head? =
      some ⟨3, 17, .told 4, 8⟩ := by decide
theorem impression_nonempty : impressionOf ((cw 99 none).held 5) 17 = [3] := by decide
theorem evidence_controls : pieces (gather [8, 8]) = 1 ∧
    pieces (gather [8, 8, 9]) = 2 ∧ pieces (gather [1, 2, 3, 4, 5, 6]) = 5 := by decide

def truthTell (w : ClaimWorld) : ClaimWorld :=
  { w with held := fun h => if h = 5 then
    { supplied with doer := w.actDoer supplied.key, basis := .told 4 } :: w.held h
    else w.held h }
theorem truth_tell_leaks : ¬ ClaimStoresEqual (truthTell (cw 99 none)) (truthTell (cw 100 (some 9))) := by
  intro h
  have hh := congrFun h.1 5
  simp [truthTell, supplied, cw] at hh
def truthPresume (w : ClaimWorld) : ClaimWorld :=
  { w with presumed := fun _ _ _ => w.knows 2 0 }
theorem truth_presume_leaks :
    ¬ ClaimStoresEqual (truthPresume (cw 99 none)) (truthPresume (cw 100 (some 9))) := by
  intro h
  have hh := congrFun (congrFun (congrFun h.2.1 0) 2) 0
  simp [truthPresume, cw] at hh

open Aincrad.Information.BattlePolicy
def blind : Senses := ⟨false, true, false, false, false, 1, 0⟩
def target : Target := ⟨7, 1, 3, 2, true, 3, 0, 1,
  [⟨1, [6], .sound, false⟩], some 4, some 5⟩
def hiddenChanged : Target :=
  { target with alive := false, healthBand := 0, posture := 9, band := 4, parts := [], sourceClock := none, telegraph := none }

theorem hidden_pair_equivalent : Equivalent blind target hiddenChanged := by
  simp [Equivalent, blind, target, hiddenChanged, detects]
theorem blind_nonempty : (projectTarget blind target).isSome = true := by decide
theorem blind_hidden_pair : projectTarget blind target = projectTarget blind hiddenChanged := by decide
theorem blind_offer_nonempty : targetOffered blind target 0 0 (some 6) = true := by decide
theorem blind_offer_pair : targetOffered blind target 0 0 (some 6) =
    targetOffered blind hiddenChanged 0 0 (some 6) := by decide
theorem visible_health_control : projectTarget { blind with visual := true } target ≠
    projectTarget { blind with visual := true } { target with healthBand := 0 } := by decide
theorem deaf_control : projectTarget { blind with hearing := false } target = none := by decide
theorem species_control : projectTarget blind target ≠
    projectTarget blind { target with species := 4 } := by decide
theorem threat_control : projectTarget blind target ≠
    projectTarget blind { target with threat := 3 } := by decide
theorem blind_rejection_control : rejectPart false target.parts 1 6 = .hidden ∧
    rejectPart false [] 1 6 = .hidden := by decide
theorem visible_rejection_control : rejectPart true target.parts 1 6 = .allowed ∧
    rejectPart true [] 1 6 = .absent := by decide

def aliveOffer (s : Senses) (t : Target) : Bool := targetOffered s t 0 0 (some 6) && t.alive
theorem alive_offer_leaks : aliveOffer blind target ≠ aliveOffer blind hiddenChanged := by decide
def lookupBeforeBlind (parts : List Part) : PartRejection :=
  if parts.isEmpty then .absent else .hidden
theorem lookup_before_blind_leaks : lookupBeforeBlind target.parts ≠ lookupBeforeBlind [] := by decide
def eraseSpecies (s : Senses) (t : Target) : Option Perceived :=
  (projectTarget s t).map fun seen => { seen with species := 0, threat := 0 }
theorem erased_species_loses_authorized_control :
    eraseSpecies blind target = eraseSpecies blind { target with species := 4, threat := 3 } ∧
    projectTarget blind target ≠ projectTarget blind { target with species := 4, threat := 3 } := by decide

end InfoFresh
```

