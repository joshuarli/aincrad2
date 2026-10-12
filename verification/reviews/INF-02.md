# INF-02 review

## 1. Contract
Authorized-state equivalence, written from the classification and not from the projector, implies an equal observation, rows included. (Campaign scope: "equivalence defined independently of that projector".)

## 2. Statement
Registered: `observe_noninterference`, `rows_noninterference`, `exact_change_breaks_equivalence`, `exact_change_moves_observation`, `observe_sensitive`, `witness_equivalent_but_distinct`, `witness_control`, `lowEquivalent_refl`, `lowEquivalent_symm`.

```
observe_noninterference : ∀ (p : Precision) (l : Layout) (a : Observer) (w1 w2 : World),
  LowEquivalent p l a w1 w2 → observe p l a w1 = observe p l a w2
rows_noninterference : same hypothesis → rows p l a w1 = rows p l a w2
LowEquivalent p l a w1 w2 := ∀ k, k ∈ l.keys → w1.rel a k = w2.rel a k ∧ w1.disclosed k = w2.disclosed k ∧ Agrees p l a w1 w2 k
Agrees p l a w1 w2 k := match visibility (l.cls k) (w1.rel a k) (w1.disclosed k) with
  | hidden => True | banded => p.band (w1.value k) = p.band (w2.value k) | exact => w1.value k = w2.value k
observe p l a w k := if k ∈ l.keys then shownAt p l a w k else none
shownAt: match visibility (l.cls k) (w.rel a k) (w.disclosed k) with | hidden => none | banded => some (band v) | exact => some v
exact_change_moves_observation : k ∈ l.keys → w1.rel a k = w2.rel a k → w1.disclosed k = w2.disclosed k →
  visibility … = exact → w1.value k ≠ w2.value k → observe p l a w1 ≠ observe p l a w2
```

## 3. Verdict: circular
- `LowEquivalent` does not mention `observe`; it is written from `visibility`, `rel`, `disclosed`, `value` and `Layout.cls`. In the letter of the campaign wording it is "independent of the projector".
- But both are the same `match visibility …` unfolded twice, and the theorem is true by construction. I proved in scratch (`le_iff`, axioms propext/Quot.sound):
  `LowEquivalent p l a w1 w2 ↔ (∀ k ∈ l.keys, rel and disclosed equal) ∧ observe p l a w1 = observe p l a w2`.
  So `LowEquivalent` is exactly the kernel of the model projector plus a relation/disclosure side condition; the "theorem" is the left-to-right half of a definitional equivalence. If `visibility` were wrong (for example `privilegedDiagnostic ↦ exact`), `observe` and `LowEquivalent` would both move and the theorem would still hold. Its only substance is the table in `Policy.lean`, which no theorem validates.
- Leaky projectors are refuted, but the refutation tests the model against itself. `Weakened.leaky_fails_noninterference` refutes a total leak. In scratch I additionally refuted (a) a projector leaking only another person's own-state value (health leak, `healthLeak_refuted`), (b) `bandLeak` (exact value of a banded datum). All fail `Noninterfering` because `LowEquivalent` hides those keys. This shows the model is a faithful spec of its own table, not that production is.
- Presence, count and order are trivial: `rows` filters the shared `Layout.keys`, which is not part of `World`, so by definition the same keys exist in both worlds. A projector whose list length depends on a hidden fact (F13: `attended_players` quota over unseen strangers; F06 dense ids) cannot be expressed. "rows included" is true by construction here.
- `rel` and `disclosed` are assumed equal in both worlds for every key of the layout, including hidden keys. That is a stronger hypothesis than the contract's, so pairs where the observer's relation to a hidden datum differs (someone stepped into perception range) are excluded. Reasonable, but means a leak through the relation itself is outside the theorem.

## 4. Preconditions
Satisfiable and not vacuous: `witness_equivalent_but_distinct` exhibits two distinct worlds (differ in a banded datum and a diagnostic) with `LowEquivalent` and equal observations (kernel-checked, I re-elaborated). `lowEquivalent_refl/symm` hold. Not an equivalence relation in full (transitivity is not stated; true by the same unfolding, but unneeded).

## 5. Weakened model
- `empty_is_noninterfering` shows noninterference alone is satisfied by the empty projector; `empty_fails_positive_control` shows `Sensitive` rejects it. Real control: `exact_change_moves_observation` is proved for the real `observe`, and `witness_control` instantiates it.
- `leaky_fails_noninterference` refutes the all-exact projector, via the diagnostic key 2 in the witness layout.
- Missing in `Weakened.lean`, which I checked in scratch: a projector that ignores disclosure (`consequenceDisclosure` always `none`) fails `Sensitive` (`noDisclose_fails_control`); `bandLeak` fails `Noninterfering`. Neither is a registered negative. The positive control is only as strong as its witness: it uses `ownState/holder`, never a disclosure or a recipient.

## 6. Implementation mapping
Production surface: `a2_sim::World::observe` (owned `Observation`) and the borrowed `AgentView`. The model's `World` is one `Int` per `Key`; the adapter builds case worlds by hand (`ops/info.rs` `Secret{class,relation,change,disclosed}`), and the real projector is compared only through 14 nominated cases (hidden secrets and controls) plus the 256-case small-state profile. Coverage of `surfaces.json`: nominated secrets touch own purse, hp, nerve band, theft doer, telling, relationship, boss health; the 1,125 fields of `Observation`/`AgentView` types are otherwise unconstrained. Not constrained by the theorem: ordering, list membership and length, dense global ids (`EventId`, `ItemId`, opportunity ids: F06), state outside the view (F13: strangers quota, storylet cooldowns, seed), the 57 `privileged-diagnostic` fields that appear on controller-reachable types (for example `Receipt.position`, `EncounterContext.episode`, `ChronicleEvent.*` with LEAK-CANDIDATE) which the policy says are hidden but the production type carries. Banding: production nerve band is `0..=2→0, 3→1, else 2` (sim/src/observation.rs:146), not `v / width`; "within band" is asserted by the driver. Sampled classifications are in INF-01 section 6.

## 7. Findings
1. (high) Circular: `LowEquivalent` and `observe` share one `visibility` match; the theorem is definitional (`le_iff`). Correction: validate the table independently, for example by deriving `Visibility` per field from the register's `(class, precision)` and checking it against the Rust `Observation` field list, and state that INF-02 is a property of the model, with the production claim carried by conformance.
2. (high) Layout and key set are outside `World`, so presence/count/order and existence leaks are untestable in the model. Correction: make the key set a function of the world (`World.present : Key → Bool`) and add presence to `Agrees`.
3. (medium) A single global `Precision` and a single `Relation` per (observer,key); production has per-field precision and observers that are at once holder and perceiver. Correction: per-key precision and a set of relations.
4. (medium) `rel`/`disclosed` equal for all keys is an unexamined strong hypothesis. State it as an authorized-state clause, or show the relation itself is authorized (a perceiver knows they perceive).
5. (low) Add `bandLeak`/`noDisclose` weakened models and a recipient/disclosure positive control.
