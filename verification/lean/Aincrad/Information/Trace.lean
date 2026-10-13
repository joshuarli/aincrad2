import Aincrad.Information.Disclosure

/-!
This theorem proves the policy-model prefix of an observation trace. The trace is compared only
while every event preserves authorized-state equivalence; a consequence or disclosure event
that distinguishes the worlds ends the equality claim at that boundary.

The native session fixtures separately exercise action admission, checkpoint restoration and
authority changes. Their production state mapping is not proved by this model theorem.
-/

namespace Aincrad.Information

/-- A quiet composed trace preserves the observer's projected values and collection shape. -/
theorem observation_equal_on_quiet_trace (fs : List Field) (b : BandWidth) (a : Observer) :
    ∀ (events : List Event) (w1 w2 : World),
      LowEquivalent fs b a w1 w2 → Quiet a w1 w2 events →
        observe fs b a (run w1 events) = observe fs b a (run w2 events) := by
  intro events
  induction events with
  | nil =>
    intro w1 w2 equivalent _
    exact observe_noninterference fs b a w1 w2 equivalent
  | cons event rest ih =>
    intro w1 w2 equivalent quiet
    rcases quiet with ⟨notDistinguishing, remainsQuiet⟩
    exact ih (step w1 event) (step w2 event)
      (step_preserves fs b a w1 w2 event equivalent notDistinguishing) remainsQuiet

end Aincrad.Information
