# INF-02 re-review

Re-review lane (decision X12) after `1e8e91e6`. Elaborated with `lake env lean` on scratch files; weakened projectors and a reduction proof were built in scratch only.

## 0. Previous findings

| # | Earlier finding | Status | Evidence |
|---|---|---|---|
| 1 | (high) Circular: `LowEquivalent` and `observe` share one `visibility` match; `LowEquivalent <-> (rel, disclosed equal) /\ observe equal` | partly addressed | The specific reduction is refuted: `lowEquivalent_not_relation_and_observation` (re-elaborated, axioms propext/Quot.sound) exhibits two `LowEquivalent` worlds whose relation differs on a hidden field. But the coarser reduction still holds and I proved it in scratch (`le_iff_obs`, no `sorry`): `LowEquivalent fs b a w1 w2 <-> observe fs b a w1 = observe fs b a w2` for every list, band, observer and pair of worlds. `LowEquivalent` is exactly the kernel of `observe`. `LowEquivalent` no longer mentions `observe` or `cell`, and is written from `authorizes` (class, relation, disclosed) and `AgreeAt` (declared precision). So the noninterference theorem is the left-to-right half of a definitional equivalence, as before; what changed is that its only free content is `authorizes` and the precision mapping, which are generated from the register and pinned by the controls. I judge this acceptable for a "projector reveals exactly the authorized state" contract (soundness and completeness hold together), provided the policy table itself is tested by conformance, which it is only on nominated cases (below). |
| 2 | (high) Layout and key set outside `World`: presence, count, order untestable | partly addressed | `World` now has `present` and `count` per field; `cell` shows them only at the precision that shows them; `presence_change_moves_observation`, `count_change_moves_observation`, `unauthorized_field_shows_nothing` are stated and I re-elaborated them. Scratch mutants `shapeLeak` (shows presence of an unauthorized field), `relLeak` (shows that the observer stands as recipient to a hidden field) and `countAtPresence` (shows the count at presence precision) are each refuted against `Noninterfering` (kernel-checked). Order is still not representable: `Field.ordering` is a string no definition reads. |
| 3 | (medium) One global precision and one relation | addressed | Precision is per field (`Field.precision`); `rel : Observer -> Nat -> Relation` is per field. A set of relations per observer (holder and perceiver at once) is still one relation, so a holder who is also a perceiver is the stronger class by the author's choice (`authorizes` is monotone in that way for every class, so no leak). |
| 4 | (medium) `rel`/`disclosed` equal for every key is a strong hypothesis | addressed | `LowEquivalent` requires only that the authorization be equal, and agreement only on authorized fields; the relation may differ on a field hidden in both worlds. |
| 5 | (low) No `bandLeak`/`noDisclose` weakened models, no disclosure positive control | addressed | `Weakened.band_leak_fails_noninterference` and `no_disclose_fails_positive_control` exist and compile (I compiled `Weakened.lean`); the disclosure control uses a holder-and-disclosed trap world. |

## 1. Contract
Authorized-state equivalence, written from the classification and not from the projector, implies an equal observation, rows included. (R1: `LowEquivalent(a,w1,w2,policy) -> observe(policy,a,w1) = observe(policy,a,w2)`.)

## 2. Statement
Elaborated types (`#check`):

```
observe_noninterference : ∀ (fs : List Field) (b : BandWidth) (a : Observer) (w1 w2 : World),
  LowEquivalent fs b a w1 w2 → observe fs b a w1 = observe fs b a w2
LowEquivalent fs b a w1 w2 := ∀ i f, fs[i]? = some f →
  (authorizes f.cls (w1.rel a i) (w1.disclosed i) = true ↔ authorizes f.cls (w2.rel a i) (w2.disclosed i) = true) ∧
  (authorizes f.cls (w1.rel a i) (w1.disclosed i) = true → AgreeAt f.precision b w1 w2 i)
AgreeAt p b w1 w2 i := match p with
  | .exact => present, count, value equal | .banded => present, count, band value equal
  | .presence => present equal | .count => count equal
exact_change_moves_observation / presence_change_moves_observation / count_change_moves_observation :
  fs[i]? = some f → authorizes … = true → w1.rel a i = w2.rel a i → w1.disclosed i = w2.disclosed i →
  (precision shows it) → (that component differs) → observe fs b a w1 ≠ observe fs b a w2
unauthorized_field_shows_nothing : fs[i]? = some f → authorizes … = false → observe fs b a w i = none
observe_sensitive : Sensitive observe
step_preserves : LowEquivalent fs b a w1 w2 → ¬Distinguishing a w1 w2 e → LowEquivalent fs b a (step w1 e) (step w2 e)
trace_preserves : LowEquivalent … → Quiet a w1 w2 es → LowEquivalent … (run w1 es) (run w2 es)
consequence_discloses : (authorized exact target, hidden causes differ) → Distinguishing … ∧ observation differs after
mustAgree_sound : ChangedBy b p ch v1 v2 → mustAgree c r d p ch = true → (p is one of the four) →
  LowEquivalent (oneField c p) b 0 (oneWorld r d v1) (oneWorld r d v2) ∧ observe … = observe …
witness_equivalent_but_distinct : witnessWorld 7 40 100 true 3 ≠ witnessWorld 7 49 5 false 3 ∧ LowEquivalent … ∧ observe … = observe …
witness_controls : (exact change) ≠ ∧ (count change) ≠ ∧ (band change) ≠
```
All depend on `propext`, `Quot.sound` only (`#print axioms`).

## 3. Verdict: says-the-contract
- `LowEquivalent` is written from the classification: `authorizes` (the policy) and the field's declared precision, not from `observe` or `cell`. The projector is a separate function. The theorem and its converse hold (my `le_iff_obs`), so the statement is the exact characterization "what is shown is the authorized state at its precision, no more and no less"; the independent anchors are the policy table (generated, checked) and the controls.
- Adversarial: leaky projectors that must fail still fail. Registered in `Weakened.lean` (compiled): empty (passes noninterference, fails `Sensitive`), all-exact leak, banded-as-exact, ignores disclosure. Additional, in scratch (kernel-checked): shape of an unauthorized field, relation to a hidden field, count at presence precision. No leak of presence, count or relation survives.
- Not covered by the theorem and said so below: row order, and the correctness of `authorizes` itself (a class granted to the wrong relation leaves every theorem true).

## 4. Preconditions
Satisfiable and non-vacuous: `witness_equivalent_but_distinct` exhibits two distinct worlds, `LowEquivalent` and observation equal (differ in a within-band datum, a privileged datum and the presence of an unattended shared datum). `lowEquivalent_refl` and `lowEquivalent_symm` hold. `Quiet` is satisfiable (`set` events never distinguish). `mustAgree_sound`'s fourth hypothesis (`p` is one of the four precisions) is always true.

## 5. Weakened model
- `empty_is_noninterfering` with `empty_fails_positive_control`: noninterference alone is satisfied by nothing; the control rejects it.
- `leaky_fails_noninterference`, `band_leak_fails_noninterference`, `no_disclose_fails_positive_control`: refuted.
- Scratch: `shapeLeak`, `relLeak`, `countAtPresence` refuted. Not refuted by any theorem: a policy that grants `explicitlyShared` to strangers, or `privilegedDiagnostic` to holders, because `LowEquivalent` and `observe` share `authorizes`.

## 6. Implementation mapping
Production: `a2_sim::World::observe` and the borrowed `AgentView`. The model world is `value/present/count/rel/disclosed` per register field; the link to production is the oracle answer `info-expect` (`mustAgree` for a nominated class, relation, precision, change, disclosed) used to judge 14 paired cases and the 256-case small-state profile (4 secret kinds x 8 subjects x 8 observers). The real projector is not compared field by field; 1775 fields are covered by the table and by those cases only. A paired-world divergence recorded as `observed` does not fail the run.

## 7. Findings
1. (medium) Row order and identity density are not modeled: `Field.ordering` is inert, so a collection whose order or ids depend on hidden state (F06 dense global ids, F13 attended-stranger quota with a seeded draw) is outside the theorem although the contract says "rows included".
2. (medium) `authorizes` is the single point of trust: no theorem or test varies it; its correctness is conformance on 14 cases plus the small state. Add a table-level check that every register class/relation pair exercised in the corpus is covered, or a golden `authorizes` truth table reviewed against the register's class definitions.
3. (medium) The 39 leak-flagged non-privileged fields (see INF-01) are `authorized` in `authorizes`, so the model says production may show them.
4. (low) The event vocabulary is `set`, `consequence`, `disclose`: nothing changes `present`, `count` or `rel`, so the trace theorem does not cover a hidden event that changes what an observer attends to.
5. (low) A banded field shows `present` and `count` exactly (a modeling choice in `cell`): for a collection classed banded the model treats its count as authorized.
6. (low) No theorem that a beyond-band change of a banded authorized field moves the observation (`mustAgree = false` for it, and the driver's `control-did-not-move` demands it); only `witness_controls` shows one instance.
