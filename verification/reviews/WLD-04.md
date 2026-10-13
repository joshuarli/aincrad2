# WLD-04 independent first review

X12 review at `02d2eda1`, from contract and Lean statements/definitions only.

Contract: inventory transformations consume/produce exactly their declared quantities and identities, including crafting, stacks, trade, loot, treatment, and destruction.

Verdict: **unsupported for most of the obligation; partial unique-item slice**. `createItem_fresh` proves exactly one new identity, its kind and player owner, and unchanged old identities/kinds. `createItem_valid` proves named invariants survive. `moveItem_effect` proves destination ownership and unchanged other owners. `destroyed_is_final` prevents moving a destroyed item again.

There are no recipes, declared input/output multisets, stack quantities, treatment consumption, loot rules, or transformation relation in `World`/`Effect`. The theorem conclusions cannot express those parts of the contract. The register correctly lists their omission, but `model-proof: pass` applies only to this slice.

Preconditions are satisfiable: the accepted world has room for a fourth item; review checks create armor kind 1 for player 2, then equip it in slot 1. Destruction succeeds for item 0, and the existing negative demonstrates the normal move refuses subsequent resurrection. The register's initialization witness alone is not a witness of creation or declared consumption.

Cheapest weakened model is `weakMoveDestroyed`: removing the destroyed guard permits resurrection into player 1's carried list. `weakMoveDestroyed_resurrects` checks both the normal refusal and weak success. For the absent quantity contract, the smallest counterexample would be a craft consuming one unit instead of two while producing the declared output; the current model cannot state either quantity.

Verification: elaborated item-effect statements and kernel-checked successful creation, equipment, and destruction. No crafting/stack/loot/treatment behavior or implementation conformance was checked. Add a declared inventory transformation relation before claiming the complete obligation.
