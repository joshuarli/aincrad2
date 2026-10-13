# FND-08 current statement review

Reviewer: `formal-foundation-retention-current`, 2026-10-13.

**Decision: approved for the complete FND-08 model statement with the existing 24 formal names plus exactly `retain_cons`, `retain_mem_iff`, `retain_all_kept`, `retain_all_rejected`, and `retain_duplicate_order_witness` in `Aincrad.Foundation`.** No existing formal name, statement, definition, assumption, profile, witness, negative, case, required evidence class, or gap is removed or changed by this approval. This is an independent statement approval, not approval of native conformance or completion of every required evidence class.

The reviewed source is `26d8c447` in the isolated review worktree. Findings are based on the public FND-08 fields in `verification/contracts/found.json`, the `reference-v1` profile, the elaborated declarations and their definitions. Prior reviews, author explanations and implementation evidence are not premises of this decision. I read AGENTS, VISION, ROADMAP, D123, the campaign's frozen-statement and independent-review rules, and the public verification register/evidence contract.

The unchanged public statement is:

> Bounded and ordered sequences keep order and never silently truncate: a push at capacity is refused with the value returned, capacity plus one is refused or an integrity failure with every element accounted for, an accepted conversion is the whole input, insert/remove/retain preserve relative order, a decoded sequence of at most N elements is returned unchanged, an ordered queue insertion keeps strict key order and never overwrites an existing key when keys are fresh.

## Complete declaration and definition coverage

All names below are in `Aincrad.Foundation`. I inspected their elaborated types with explicit arguments, not merely their names or proof success.

| Existing formal declarations | Meaning established |
|---|---|
| `tryPush_below_capacity`, `tryPush_at_capacity`, `tryPush_applied`, `push_at_capacity` | Below capacity, append exactly one value after the full original list. At capacity, `tryPush` returns that rejected value; strict `push` produces `capacityExceeded` integrity failure. The applied result satisfies the capacity bound. These distinct API-specific failure classes remain part of approval. |
| `tryFromVec_boundary`, `tryFromVec_no_truncation`, `fromItems_no_truncation` | Fallible conversion accepts the complete list at or below capacity and returns the complete overlong list on refusal. Every applied conversion has the original input and a valid length. The `fromItems` definition additionally makes its overcapacity branch an explicit integrity failure. |
| `decodeSeq_iff` | Success occurs exactly for the unchanged entire input at length at most capacity. This includes empty input at zero capacity and excludes capacity plus one. |
| `insertAt_contract`, `insertAt_failures` | Valid insertion preserves the prefix and suffix, places the value at the requested index and grows by one within capacity. Out-of-range index fails before capacity; a valid index at capacity fails explicitly. |
| `removeAt_order`, `removeAt_closes_gap`, `removeAt_witness` | Valid removal returns the indexed value, leaves exactly `eraseIdx` in original order, closes one gap and reconstructs the input when reinserted. The witness distinguishes ordinary removal from swap removal. The definition returns `none` on invalid indices. |
| `retain_sublist` | Surviving values form a sublist and cannot increase length. The five additions below establish exact predicate selection and preservation of every accepted occurrence. |
| `boundary_capacity_witnesses` | Nonvacuous acceptance at 48 and 0, with refusal at 49 and 1 respectively. Generic capacity declarations above cover all natural capacities, including those listed in the assumptions. |
| `KeyLt_trans`, `qInsert_mem_keys`, `qInsert_sorted`, `qInsert_fresh_length`, `scheduler_key_fresh`, `schedule_writer`, `reinsert_writer` | Lexicographic key order is transitive; insertion introduces no alien entry, preserves strict sorting, and grows by one when the key is absent. A sequence above all queued sequences is fresh. Scheduling preserves sorting and `SeqBelow`; reinserting a removed minimum returns it before the unchanged remainder. |
| `budgetItem_exact`, `budgetItem_refuses_at_limit` | Below both item limits, both counters grow by one. At either limit the item is refused. |

I also inspected every declared dependency: `tryPush`, `push`, `insertAt`, `removeAt`, `retain`, `tryFromVec`, `fromItems`, `decodeSeq`, `CapacityRefusal`, `VecFailure`, `qInsert`, `QSorted`, `KeyLt`, `budgetItem`, and `SeqBelow`, including the `VecOutcome` alias and `Outcome` constructors they use. Applied, refused and integrity-failure results remain distinct.

For fresh queue keys, the recursive insertion definition has no replacement branch reachable for any old key; each old entry remains in order. `qInsert_fresh_length` alone would not establish retention of each old value, so I checked it together with the definition, membership and sorting statements. Existing-key insertion does overwrite by definition; the contract expressly requires freshness. The world profile's global increasing sequence rule is consistent with this premise. It supplies no separate foundation exception or weakened retention rule.

## The five additions

Their elaborated types have the following exact content, universally over `α : Type`, `keep : α → Bool`, and `l : List α` where applicable:

- `retain_cons`: `retain keep (x :: l) = if keep x then x :: retain keep l else retain keep l`.
- `retain_mem_iff`: `x ∈ retain keep l ↔ x ∈ l ∧ keep x = true`.
- `retain_all_kept`: `(∀ x ∈ l, keep x = true) → retain keep l = l`.
- `retain_all_rejected`: `(∀ x ∈ l, keep x = false) → retain keep l = []`.
- `retain_duplicate_order_witness`: `retain (fun x : Nat => x == 1 || x == 2) [1, 3, 2, 1, 3, 2] = [1, 2, 1, 2]`.

Membership alone would miss duplicate loss. The cons equation, the empty case of the unchanged filter definition, and the sublist statement together determine the exact list of accepted occurrences in their original order. The nonempty witness exercises acceptance, rejection, duplicates and interleaving in one input. No premise is strengthened and no input domain is reduced.

## Satisfiability and negative controls

Ordinary kernel-checked scratch examples establish actual applied and refused outcomes for empty input, capacity zero, exact capacity, capacity plus one, and duplicates. They also establish successful strict push, fallible conversion, strict conversion and decoding; interior and end insertion; first, middle and last removal; and invalid removal. Both constant predicates satisfy their universal membership premises on the nonempty list `[1, 2, 1]`; a mixed predicate retains exactly `[1, 1]`.

The nonempty queue `[((3, 5), 11), ((4, 6), 12)]` satisfies both `QSorted` and `SeqBelow ... 6`. Inserting `((3, 7), 13)` yields exactly `[((3, 5), 11), ((3, 7), 13), ((4, 6), 12)]`. Reinsertion of the removed minimum also has a nonempty remainder. Budget admission and each independent refusal premise have concrete controls. These are satisfiable hypotheses, not predicates defined to mean a desired successor is valid. FND-07's checked finite-width allocation and snapshot validation remain external assumptions; this review does not assert that mathematical integer addition proves them.

I inspected the declared negatives `Weakened.not_push_total` and `Weakened.not_retain_keeps_length` and their concrete counterexamples. The cheapest false selection implementation is always-empty: on the accepted singleton `[1]` it still satisfies sublist and length bounds, but violates membership and the cons equation. Kernel-checked independent controls also exclude deduplicating `[1, 2, 1]`, sorting `[2, 1, 2]`, swap-removing the first value of `[1, 2, 3, 4]`, truncating an overlong conversion to `[1, 2]`, and refusing an exactly fitting conversion. Reusing queue key `(3, 5)` replaces value 11 with 99, demonstrating why freshness is necessary.

## Gaps and verification boundary

The unchanged gaps remain explicit: packed slot-array invariants, drain, truncate, indexing panics and drop discipline; queue pop and removal; policy top-N truncation; string-byte and depth budgets; and undriven queue/budget conformance. They describe boundaries of the registered abstraction and evidence, not a reason to erase an in-scope operation or weaken its theorem. The listed production capacities and symbols are public mapping claims that this formal review does not independently validate. Required conformance, bounded-exhaustive and mutation-detection evidence cannot be inferred from the proofs.

Focused compilation of the current `Collections.lean` passed using Lean 4.34.1 and the unchanged read-only dependency artifact, with `-R` pointing at this worktree's Lean root and output under its own `.work/tmp/Aincrad/Foundation/Collections.olean`. Prepending the owned scratch directory to the explicit `lake env` Lean path selected this new module. Unchanged imports were exposed through read-only artifact symlinks in owned scratch because Lean resolves a module tree from the first matching directory.

The scratch review import passed: all 29 theorem types exist; all controls type-check using ordinary `decide`, reduction, and existing proofs; `Lean.collectAxioms` finds only D123's allowed axioms; and `Audit.fingerprint` verifies all 24 existing fingerprints unchanged. The five new semantic-closure fingerprints are:

```text
Aincrad.Foundation.Collections Aincrad.Foundation.retain_cons c6bc301e4d285cb39e7e9e6fe6ccdb0739a3ebbbc8f254937d93fd8c3afb6da4
Aincrad.Foundation.Collections Aincrad.Foundation.retain_mem_iff de8b4a47afb6016838ff7594303e11b2b27d878ba66e7b3b8c6397b16c45dd90
Aincrad.Foundation.Collections Aincrad.Foundation.retain_all_kept 8ff8a3ab6ec4cdab2a3447e091bf0e9312334f95aa0c302bd2f68fb3add744fa
Aincrad.Foundation.Collections Aincrad.Foundation.retain_all_rejected d73689ecfb6b0d2498e8c79cbe495b8830e470c486dd699716ad6f6fcaea6c66
Aincrad.Foundation.Collections Aincrad.Foundation.retain_duplicate_order_witness 4d90617c134e991a410a503d08b48d9cb5b58afbb1eec5e6a33d9d46f42e5f49
```

This lane did not run a full Lake build, fresh whole-model kernel replay, Cargo, native conformance, exhaustive or mutation campaigns, or PostgreSQL. The coordinator must perform the appropriate proof gates after registration. A later certificate must bind the exact exported current ReviewSubject for the unchanged claim with precisely the five-name addition; this document does not issue a certificate for the old 24-name subject.

## Exact current certificate binding

The approved certificate in `verification/reviews/FND-08.json` copies this exporter record verbatim as its subject. Its reviewer is `formal-foundation-retention-current`; its profile is `reference-v1`; it contains 29 formal declarations. The exact exported bindings are statement `6ac018aab90c6d8e37d05a9ca8977795ea9c41c0dfbda6da245087abf7cc89f5`, profile `0279cbebc528416a2503602c26b67434e86f921229dafdb18267c42f187a1ae6`, and whole claim `c5616357ae3941846a03efba4d69d83cc851d3cbd4d6dfd9da126cf99bcf8142`.

I compared the current coordinator claim at `7086cc69` with the independently reviewed claim, selecting every reviewed field: only the approved five-name formal append differs. The Collections source is byte-identical to the reviewed source, the profile files are unchanged, and every exported theorem and fingerprint matches the current register. Certificate subject equality with the exporter record was checked with `jaq`; no digest was manually reconstructed and no old certificate was reused.

The coordinator proof-gate record for the matching frozen subject reports 204 successful build jobs, 728 registered theorems across 59 modules, no axioms outside the D123 allow-list, and fresh replay of Aincrad and its import closure. I inspected those reported terminal results; I did not rerun the gate. The approval and unchanged implementation-evidence gaps above remain in force.

