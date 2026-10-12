# INF-04 review

## 1. Contract
Belief projection preserves belief: a held claim is shown as held, never replaced by the truth, and changing the truth moves no belief (false gossip, wrong maps, false accusations).

## 2. Statement
Registered: `projectBelief_preserves`, `projectBelief_independent_of_truth`, `false_belief_stays_false`.

```
structure Claim where value : Int; confidence : Nat; root : Nat
structure BeliefWorld where truth : Key → Int; held : Observer → Key → Option Claim
def projectBelief (w : BeliefWorld) (a : Observer) (k : Key) : Option Claim := w.held a k
projectBelief_preserves : ∀ w a k, projectBelief w a k = w.held a k          -- proof: rfl
projectBelief_independent_of_truth : ∀ w1 w2, w1.held = w2.held → ∀ a k, projectBelief w1 a k = projectBelief w2 a k
false_belief_stays_false : ∃ w a k c, projectBelief w a k = some c ∧ c.value ≠ w.truth k
```

## 3. Verdict: circular
- `projectBelief` is defined as `w.held`, and `projectBelief_preserves` is `rfl`; `truth` is a field the definition never mentions. The theorems are "a function defined as the projection `held` equals `held`" and "a function not applied to `truth` is independent of `truth`". Nothing can fail.
- Production's projection is not the identity: `Beliefs::get` scales confidence by retrieval share (`floor(stored * retrieval_share / 1000)`, view.rs:171,242) and `World::belief_status` (observation.rs:70) does not (F09: two projectors, two confidences for one belief). The model's `Claim` has one confidence and the identity projector; the register's own assumption says "retrieval-share scaling is not modeled". So "shown as held" is proved of a projector that is not production's, and the production behaviour that differs (scaling, source mapping `Book` to `Guide/Observed`) is exactly what the contract's "preserves" must be argued over.
- The dependence on the world is cut at `held`: `projectBelief_independent_of_truth` assumes `w1.held = w2.held`. Real leakage of truth into beliefs happens upstream of the projection, in how `held` is updated (confirmation, perception-driven correction, confidence from truth). The model has no update step, so false gossip that is silently corrected by truth in a belief-update path is not touched.
- Is not `vacuous`: `false_belief_stays_false` is a witness world with held value 2 and truth 1.

## 4. Preconditions
Satisfiable: `false_belief_stays_false` is the witness for a truth/held disagreement; `hheld` is satisfiable by any two worlds with the same `held` and different `truth` (checked implicitly by the existence statement for one world; a differing-truth pair is `{truth := fun _ => 1}` and `{truth := fun _ => 5}` with equal `held`).

## 5. Weakened model
`Weakened.truth_replacing_fails_preservation`: a projector `truthReplacing` that maps the held claim's value to `w.truth k` is not equal to `projectBelief` for the false-belief world. This is a real refutation of the "replace with truth" reading but of a strawman: it is refuted because the spec is the identity. Not covered: a projector that drops a belief (presence) when truth disagrees, confidence rewritten from truth, and a projector that drops source/root. The first two also differ from `projectBelief` so the same universal equality would refute them, but no such mutant is registered.

## 6. Implementation mapping
`a2_model::view::Beliefs`, `a2_sim::World::observe`. Surfaces: `Observation.beliefs` (`sourced-belief`/`exact`), `BeliefStatus.*`, `ActionOutcome.learned` (unscaled). Constrains none of: `retained_confidence` vs `confidence`, `BeliefStatus.evidence` (known_origin, observed_at, support), `source` mapping. Classified fields not constrained: `Belief.hops`, `learned`, `key` (parsed-unmodeled in extraction/info.json), and omitted ones `origin`, `contested`, `learned_event`. Evidence: conformance `own-belief-against-the-truth`, `rumor-held-by-another`; "wrong maps and false accusations are not driven".

## 7. Findings
1. (high) The model projector is the identity by definition; the theorem is `rfl`. Correction: model the production projection (confidence scaled by share, source remapping) as a function of `held` and the holder's own retrieval share, and prove truth-independence of that function; or relabel the claim as conformance-only.
2. (medium) No update semantics: add a `learn`/`confirm` step and prove truth does not enter the held value except through an observed event.
3. (medium) F09: two confidences for one belief is a production behaviour the model hides; the contract "shown as held" is ambiguous between scaled and stored (X7: record both as `observed`).
4. (low) Add weakened models that drop presence or rewrite confidence from truth.
