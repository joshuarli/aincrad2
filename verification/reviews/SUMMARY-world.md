# World independent first review

X12 review of WLD-01 through WLD-09 and WLD-12 at `02d2eda1`. Scope was the campaign's public obligations, `verification/contracts/world.json`, and Lean statements/semantic definitions. No Rust implementation, drivers, extraction, transition inventory, or corpus was consulted. WLD-10/11 remain outside this review.

The full public world obligations are **not closed**. No circular definition of `Valid` was found. The unique-item algebra and finite-trace preservation proofs have substantive positive cases; the largest problems are missing relations and commitment transitions that the current validity predicate permits.

| ID | Verdict |
|---|---|
| WLD-01 | Partial: validity-filtered initialization; missing named invariant families and accepted nonexistent locations |
| WLD-02 | Matches modeled unique-item ownership; implementation/container qualification remains open |
| WLD-03 | Partial: aggregate money accounting; classified/causal source and sink recording unsupported |
| WLD-04 | Mostly unsupported: only unique-item creation/move/destruction |
| WLD-05 | Partial: correct modeled continuation; exact failure and complete primitive obligations absent |
| WLD-06 | Partial: turn/start gating and no revival proved; released effects/inheritance/history absent |
| WLD-07 | Partial: shared-place/life predicates; no encounters, travel, shared constructor, or location integrity |
| WLD-08 | Fails full contract: valid current-model phase bypass and terminal-outcome overwrite |
| WLD-09 | Partial: eligibility/capacity; authority and explicit agreement absent |
| WLD-12 | Partial: arbitrary finite modeled traces; incomplete invariants, footprints, and constructor coverage |

Prioritized findings:

1. **High, WLD-08:** `settleObligation` moves a valid proposed commitment directly to closed although `Phase.step` forbids it. `endProposal` changes an already-met duty to void in a valid world. Both effects return valid worlds. Scalar terminal/receipt theorems and the phase graph are disconnected from those concrete writes. Both counterexamples are preserved as reproducible Lean snippets in WLD-08.md.
2. **High, WLD-09:** joining has no authority/agreement input or premise; an outsider successfully joins under an existing open commitment. Caller agreement is explicitly assumed in documentation, and the effect algebra does not establish it.
3. **High for full closure, WLD-01/07/12:** a setup with zero locations and start 99 is accepted with living players. `Valid` omits location referential integrity and several other invariant families required by R1. Preservation of this conjunction cannot establish them.
4. **Medium, WLD-12:** transfer's registered frame omits time and many unrelated fields; changing time after a correct transfer preserves validity/conservation and all listed frame fields. Other effects lack explicit per-effect/trace footprint theorems.
5. **Medium, WLD-04/05/07:** quantities/recipes, exact failure implications, encounter ownership, travel, and shared episode constructors are missing. Assumptions narrowing the algebra do not satisfy the full public obligations.
6. **Medium, WLD-08:** receipts are counted by a standalone scalar simulation without a relation to concrete world event outputs. The registered turn witness has no settlement; proposed-state lifecycle witnesses are absent from the registered positives.

Checks: Lean 4.34.1, matching source against the existing integration worktree's World modules, focused scratch elaboration with existing `.olean` files, 28 representative registered statement `#check`s, five sampled `#print axioms`, and kernel-checked positive/negative examples. All effect constructors had successful positive examples; all owner variants were inhabited. The dead witness was strengthened by separately checking successful death. Shared-episode premises were checked with two distinct players. Existing deliberately weakened money, ownership, life, settlement, receipt, and destroyed-item controls were independently reduced in the kernel, together with a shared-place violation and full-band refusal. The checked current-model counterexamples do not depend on those controls.

This is local semantic review, not a fresh assurance build, implementation refinement, conformance evidence, or full gate success. No formatter, Rust build/test, full suite, or push was run. Only review Markdown files changed; statements and registers were left untouched.
