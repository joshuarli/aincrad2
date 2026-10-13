# BTL-01: independent statement review

Verdict: claim-overstated; the full public obligation is not certified by these statements.

Contract: Accepted anatomy has valid references, permitted attachment and well-formed survival/capability rules.

The registered universal conclusions are parent range and bounded ancestor-walk length. The witnesses reject one cycle and accept three forests. They do not establish valid tags, slots, capacity IDs, mount definitions, survival-rule references or permitted attachment classes. `BodyDef.firstFault` checks nonempty body, parent range, positive integrity and cycles; `admit` adds carried-gear and carried-injury checks, but never validates every reference embedded in the authored body.

Premises are satisfiable: the shared three-part pack is admitted with three actors on two sides, and its head's ancestor walk has length two. This is successful admission, not an all-refusal witness. Neither `wellFormed` nor the conclusion is a caller-supplied expected answer.

The cheapest counterexample is already in the definitions: a one-part forest declares slot 99 while the slot table is empty, and `admit broken actors = none`. A second checked counterexample admits `neckBody` with vital tag 1 while `tags = []`. Parent-forest theorems still hold. This is a missing-validation finding in the model, not evidence about a production validator.

Require a genuine accepted-pack implication over every relevant reference and attachment/survival/capability invariant, plus positive valid mounts and rejected dangling mounts. Keep a forest-only claim explicitly scoped until then.

The exact registered declarations below were checked in the elaborated environment as `Aincrad.Battle.*`. Their referenced definitions were inspected independently. Positive kernel controls and the shared fixture are retained in [SUMMARY-battle.md](SUMMARY-battle.md).

```lean
theorem wellFormed_parents_in_range (b : BodyDef) (h : b.wellFormed = true) :
    b.parentsInRange = true

theorem wellFormed_walks_reach_a_root (b : BodyDef) (h : b.wellFormed = true) (i : Nat)
    (hi : i < b.size) : (b.ancestors i).length < b.size

theorem cycle_is_refused : cycleBody.firstFault = some .cyclicAttachment

theorem forest_is_accepted : neckBody.wellFormed = true ∧ twoHeads.wellFormed = true ∧
    shuffled.wellFormed = true
```
