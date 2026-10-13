# WLD-08 independent first review

X12 review at `02d2eda1`, from the campaign contract, register, and Lean statements/definitions only. No implementation or corpus inspection.

Contract: commitments follow valid phase transitions and have one terminal settlement per identity; kept, broken, withdrawn, void, declined, and expired remain distinct.

Verdict: **does not establish the contract; two current-model counterexamples**.

`Status.settle` is terminal-absorbing, and `settle_once`/`receipts_le_one` prove this for that scalar function. `Phase.step` permits proposed-to-open/refused/expired and open-to-closed, and `terminal_absorbing` excludes outgoing edges from terminal phases. However, no registered theorem connects actual world phase changes to `Phase.step`, or all world obligation writes to `Status.settle`. `CommitmentsOk` constrains states rather than transition histories.

The following definition supplies satisfiable valid states, checked in Lean:

```lean
def proposal (s : Status) : World :=
  { witnessSpec.build with
    nCommitments := 2
    phase := upd witnessSpec.build.phase 1 .proposed
    obligations := upd witnessSpec.build.obligations 1 [⟨2, .other, s⟩] }
example : ValidB (proposal .pending) := by decide
example : ValidB (proposal .met) := by decide
```

1. **High: settlement bypasses the allowed phase graph.** Settling the pending duty succeeds, returns phase `.closed`, and still satisfies `ValidB`, while `Phase.proposed.step .closed` is false:

```lean
example : ((proposal .pending).settleObligation 1 0 .met).map
    (fun w => w.phase 1) = some .closed := by decide
example : ¬ Phase.proposed.step .closed := by simp [Phase.step]
```

2. **High: declining/expiring overwrites a terminal obligation outcome.** `endProposal` maps every obligation to `.void`, including an already-met duty. The result remains valid:

```lean
example : ((proposal .met).endProposal 1 .refused).map
    (fun w => (w.obligations 1).map (·.status)) = some [.void] := by decide
example : ((proposal .met).endProposal 1 .refused).map
    (fun w => decide (ValidB w)) = some true := by decide
```

These examples use `.other`, which is present in the model but outside the register's projected membership slice. That limitation cannot discharge the full commitment obligation or hide the quantified `apply_valid` result. There is no theorem showing these states are unreachable from all accepted setups and supported commitment constructors. Current initialization creates only open membership duties and the alphabet cannot create/accept proposals, so narrowing to reachable traces would exclude the promised proposal lifecycle rather than prove it.

Preconditions are otherwise inhabited: join and voluntary/forced leave succeed in the accepted witness; added valid `.other` duty states successfully settle, expire, and accept repeated terminal settlement as identity. The register's turn witness establishes no commitment settlement. The receipt function is independent of actual world/chronicle outputs, so at-most-one receipts for that function alone is insufficient.

Cheapest weakened controls are `weakSettle_allows_two_outcomes` and `weakReceipts_exceeds_one`. The current `endProposal` already implements a similarly overwriting world path. Required correction: connect each concrete phase/obligation mutation to the transition/terminal laws, add nonempty proposal witnesses, and retain both counterexamples as regressions.

Verification: elaborated settlement/phase theorems; all displayed validity, success, phase, and terminal-overwrite examples passed kernel `decide`/reduction. No Rust, corpus, or full clean assurance rebuild was run.
