# WLD-12 independent first review

X12 review at `02d2eda1`, from public obligation, register, and formal statements/definitions only; no transition inventory, implementation, or corpus consulted.

Contract: frame/composition preserve unrelated state and all invariants across finite traces, for every inventoried in-scope constructor.

Verdict: **partial; modeled finite-trace induction is sound but incomplete**. `apply_valid` exhausts the 13 constructors of `Effect`. `run_valid` proves validity after any successful finite effect trace; `runPrefix_valid` proves validity of the retained prefix after refusal. `run_append` gives exact sequencing. Act/turn validity covers the six modeled instant acts and wait. These are genuine inductions over arbitrary finite lists, not bounded trace checks. No circular `Valid` was found.

The state predicate omits registered invariant families and admits the WLD-01/WLD-07 nonexistent-location and WLD-08 invalid-history examples. Therefore “all invariants” means only this conjunction. The register substitutes “every primitive constructor of the algebra” for the campaign's inventoried-constructor obligation, with blocked families listed in assumptions. That is a narrower claim, not full closure.

Frames are incomplete. `moveItem_frame : Frame w w'` names all fields outside its item/container/equipment footprint. `transfer_frame` names only carried/store/furnished/owner/weapon/armor/alive/item-count. It omits time, locations, rules, membership, commitments, queue generations, and several counts. Remaining effects have preservation proofs and readable record updates, but no registered generic footprint theorem and no finite-trace frame composition theorem.

Cheapest weakened transfer: run the correct transfer, then increment `time`. Since `Valid` does not inspect time and `transfer_frame` does not name it, this changes unrelated state while preserving validity, conservation, and the eight frame equalities. Review kernel-checked the concrete changed-time witness; equality of the unchanged total functions also follows directly because only the `time` record field changes. This is a gap in theorem strength, not a claim that the present transfer definition writes time.

```lean
def clockedTransfer : World :=
  { (witnessSpec.build.transfer (.wallet 0) (.wallet 1) 1).getD witnessSpec.build with time := 1 }
example : ValidB clockedTransfer := by decide
example : clockedTransfer.holdings = witnessSpec.build.holdings := by decide
example : clockedTransfer.time ≠ witnessSpec.build.time := by decide
example : clockedTransfer.carried = witnessSpec.build.carried ∧
    clockedTransfer.store = witnessSpec.build.store ∧
    clockedTransfer.furnished = witnessSpec.build.furnished ∧
    clockedTransfer.owner = witnessSpec.build.owner ∧
    clockedTransfer.weapon = witnessSpec.build.weapon ∧
    clockedTransfer.armor = witnessSpec.build.armor ∧
    clockedTransfer.alive = witnessSpec.build.alive ∧
    clockedTransfer.nItems = witnessSpec.build.nItems := by
  exact ⟨rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩
```

Preconditions are satisfiable. Review checked every effect constructor with a successful case, including create/armor, join, last-member dissolution, death, settlement, and proposal expiry, and checked an effect trace with two committed money operations plus a refusal-preserving prefix. The commitment cases include valid starting and resulting states that violate WLD-08's historical rule; they expose the insufficiency of the invariant conjunction. Shared/encounter traces are unavailable.

The existing weakened money/item/life controls violate named predicates. Missing controls include an unrelated-field mutation preserving `Valid`, and a constructor absent from the alphabet. Full coverage of the inventory was deliberately not assessed in this independent review.

Verification: elaborated trace, frame, and representative preservation statements; kernel-checked successful constructors and counterexamples with matching existing artifacts. Sampled axioms of `apply_valid`/`run_valid` are only `propext`, `Classical.choice`, `Quot.sound`. No clean full replay or implementation qualification was run. Complete named invariants and concrete per-effect/trace footprints before closing the public obligation.
