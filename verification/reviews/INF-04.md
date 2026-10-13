# INF-04 re-review

Re-review lane (decision X12) after `1e8e91e6`. Elaborated with `lake env lean`; production read at `crates/model/src/view.rs:154-246`, `crates/sim/src/observation.rs:70`, `crates/sim/src/conditions.rs:32`, `crates/base/src/fixed.rs:100`.

## 0. Previous findings

| # | Earlier finding | Status | Evidence |
|---|---|---|---|
| 1 | (high) The projector is the identity by definition; the theorem is `rfl` | partly addressed | `projectBelief` now maps a held claim to `BeliefView{value, retained := confidence, confidence := recalled confidence (share a)}` with `recalled c s = c * s / 1000` (Nat floor). Production's borrowed projection is `Beliefs::get`: `retained_confidence: belief.confidence`, `confidence: recalled(belief.confidence, retrieval_share)`, `recalled = mul_div(conf, share, 1000)`, which is floor division (`div_euclid` with a positive divisor, `fixed.rs:100-104`); `retrieval_share` is `mul_div((base+penalty).max(0), 1000, base)` with `penalty <= 0`, so at most 1000, matching the `share <= 1000` hypothesis of `belief_confidence_scaled`. The scaling is therefore a real, production-matching content. But `belief_independent_of_truth` is still true because `projectBelief` does not mention `w.truth` (a frame property of a definition), and `belief_value_preserved` is a field projection. |
| 2 | (medium) No update semantics | not addressed | There is no `learn`/`confirm` step for beliefs; `BeliefWorld.held` is given. Truth could enter `held` through an update and the model would not show it. (INF-13 has a claim step; beliefs do not.) |
| 3 | (medium) F09: two confidences for one belief | partly addressed | The model chooses the borrowed projection's scaled confidence and keeps `retained`. The owned path (`World::belief_status`, `observation.rs:70`) returns `confidence: b.confidence` unscaled, used for `ActionOutcome.learned`; the register's INF-04 assumptions do not record it as `observed` (only the surface note in `surfaces.json` does). |
| 4 | (low) Weakened models that drop presence or rewrite confidence from truth | partly addressed | Added `unscaled_fails_the_share`, but it compares against `projectBelief` by equality, so any change would fail it. `truth_replacing_fails_preservation` is stated against value preservation (a property, not the definition). There is still no stated property `Faithful proj` over arbitrary projectors, so a drop-presence or truth-derived-confidence mutant has nothing to be refuted by. |

## 1. Contract
Belief projection preserves belief: a held claim is shown as held, never replaced by the truth, and changing the truth moves no belief (false gossip, wrong maps, false accusations).

## 2. Statement
```
belief_value_preserved : ∀ w a k, (projectBelief w a k).map (·.value) = (w.held a k).map (·.value)
belief_confidence_scaled : ∀ w a k c, w.held a k = some c → w.share a ≤ 1000 →
  ∃ v, projectBelief w a k = some v ∧ v.retained = c.confidence ∧
       v.confidence = c.confidence * w.share a / 1000 ∧ v.confidence ≤ c.confidence
belief_independent_of_truth : ∀ w1 w2, w1.held = w2.held → w1.share = w2.share → ∀ a k,
  projectBelief w1 a k = projectBelief w2 a k
false_belief_stays_false : ∃ w a k v, projectBelief w a k = some v ∧ v.value ≠ w.truth k
```
Axioms `propext`, `Quot.sound` (checked).

## 3. Verdict: weaker-than-the-contract
- Not circular any more: the scaling clause is checked content (it would fail with a ceiling, a share of 100, or an unscaled confidence). It is weaker than the contract because "changing the truth moves no belief" is established only for the projection of an already-held claim; truth never enters the model's `held`, so the theorem excludes the only place truth could leak (belief update, source mapping).
- Source mapping is not modeled. `BeliefView` has no `source`, `learned`, `evidence`, `hops`. Production maps `Source::Book(item)` through `items[item].author` (a read of world item state) to `Guide{author,item}` or `Observed`; that is the one place the borrowed projection reads something other than the holder's own belief, and the model omits it.
- Wrong maps and false accusations are not driven (register gaps); the cases are `own-belief-against-the-truth` and `rumor-held-by-another`.

## 4. Preconditions
Satisfiable: `false_belief_stays_false` is a kernel-checked witness (held 2, truth 1, share 500, shown value 2, recalled 350). The `share <= 1000` hypothesis is satisfiable and true of production by construction (above).

## 5. Weakened model
- `truth_replacing_fails_preservation`: refuted against value preservation (a property), not by equality.
- `unscaled_fails_the_share`: refuted against equality with the definition (definitional).
- Missing: presence dropped when the truth disagrees; confidence derived from the truth; source dropped. Each would violate `belief_value_preserved`/`belief_independent_of_truth` if those were stated over arbitrary projectors, but they are stated only for `projectBelief`.
- Rust side: `false-belief-replaced-by-truth` mutation (register: `mutation-detection` pass).

## 6. Implementation mapping
`a2_model::view::Beliefs::get` (borrowed), `World::observe` (owned `Observation.beliefs`). Surfaces: `Observation.beliefs` (sourced-belief/exact), `BeliefStatus.confidence/retained_confidence/source`. Not constrained: `evidence` (known origin, support, receipts), `hops`, `learned`, `last_confirmed`, `source`, the key order (native key order vs owned supplied order including duplicates), and the owned unscaled path.

## 7. Findings
1. (medium) `belief_independent_of_truth` and `belief_value_preserved` are definitional; the model has no belief update, so truth-independence of `held` is not established. Add a `learn` step whose inputs are an event and the prior `held`, and prove truth-independence of the result (the claim step in INF-13 is the template).
2. (medium) Source mapping (`items[item].author`) is a production read of world state not modeled; add `source` to `BeliefView` or record it as a permitted read.
3. (medium) F09 (owned path unscaled) is not recorded as `observed` in INF-04's assumptions; X7 requires the code's behavior stated.
4. (low) State the faithfulness property once over arbitrary projectors and refute the mutants against it, instead of against `projectBelief`.
