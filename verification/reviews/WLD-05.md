# WLD-05 independent first review

X12 review at `02d2eda1`, using only contract, register, and Lean statements/definitions.

Contract: every atomic primitive commits its full effect or follows its exact failure contract; a Turn may retain an earlier instant act after a later failure.

Verdict: **partial; accurate modeled commit/continuation semantics**. Effects return `Option World`; refusal returns no replacement world. `runPrefix` explicitly retains the committed prefix, while `run` returns only success or failure and exposes no failure-state receipt. Acts return `Except Failure ActOut`; `runActs` continues after a failed act and retains the previous world. `apply_valid`, `runPrefix_valid`, and act/turn validity prove invariant preservation. `failed_act_changes_nothing` and `committed_act_persists` are unfolding equalities describing this continuation exactly.

Those equalities take `stepAct = error f` or `stepAct = ok o` as hypotheses. They do not prove when a particular failure class must occur, the completeness of the committed effect, or preservation of arbitrary unrelated fields. Replacing every non-parameter failure with `invalidParams` would leave both equalities and the validity theorems true. This is the cheapest weakened exact-failure model that the registered statements fail to exclude. An implementation panic has no counterpart here; the register keeps that gap visible.

Preconditions are satisfiable: `witness_turn_not_atomic` gives three units successfully, then fails a gift of 100, retaining wallet 7/purse 8 and the failure position. Review checks a successful transfer followed by an impossible transfer through `runPrefix`, retaining wallet 9. `weakPartialTransfer_breaks_money` supplies a real failed-atomicity counterexample rather than merely testing rejection.

The finite alphabet covers selected money, unique-item, equipment, wait, membership, death, and commitment primitives; the act layer has six instant acts and a wait. The public obligation quantifies over all inventoried primitives. Completeness outside that alphabet is unsupported, and this independent review did not consult the transition inventory.

Verification: elaborated both continuation theorems and kernel-checked success/failure prefix witnesses. No exact failure-class matrix, Rust conformance, panic behavior, or clean full proof replay was checked. Preserve the slice and add per-primitive success/failure and frame obligations for the full claim.
