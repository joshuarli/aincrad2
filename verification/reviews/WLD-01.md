# WLD-01 independent first review

X12 review at `02d2eda1`, from the campaign obligation, `contracts/world.json`, and the Lean statements and definitions only. No Rust implementation, drivers, extraction, or corpus were consulted.

Contract: initialization establishes all registered invariants for accepted content/setup; invalid inventories are rejected rather than repaired.

Verdict: **partial; the full obligation remains open**. `init_valid` proves `s.init = some w → Valid w`; `init_exact` proves the result is exactly `s.build`; `init_rejects` proves `¬ Valid s.build → s.init = none`. These accurately describe a model constructor that checks `ValidB` before returning the built world. `valid_iff` and `violation_none_iff` connect the Boolean-facing validator to the named predicates.

`Valid` is a nonrecursive conjunction of money, items, equipment, holder limits, groups, commitments, and episodes. It neither calls a transition nor assumes its own preservation. Defining acceptance by this predicate makes initialization correctness a filtering theorem, not a proof that all accepted content/setup independently establishes these properties. The definition has no content acceptance predicate or complete referential-integrity, queue, body, observation, or session-ownership invariant named by R1.

Positive preconditions are satisfiable: `witness_init_accepted` establishes a nonempty accepted world with three living players, three equipped weapons, a band, and money. The two-band negative is rejected. The inventory guard is therefore meaningful, though neither witness covers the omitted invariants.

Concrete missing invariant, checked with Lean `decide`:

```lean
def badPlace : Spec := { witnessSpec with nLocations := 0, start := 99 }
example : badPlace.init.isSome = true := by decide
example : badPlace.build.place 0 = 99 := by decide
```

The accepted live players occupy a nonexistent location. This is not an inventory repair; it demonstrates that `Valid` lacks location referential integrity. The cheapest weakened initialization is `some s.build` without the validity guard: the existing two-band setup then becomes accepted. Retain the inventory rejection slice, add the omitted named invariants and their initialization proofs, and do not interpret `model-proof: pass` as closure of the public obligation.

Verification: elaborated registered constructor/validator statements and kernel-checked the positive and counterexample above using matching existing Lean artifacts. No Rust conformance or full assurance rebuild was performed.
