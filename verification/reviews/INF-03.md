# INF-03 re-review

Re-review lane (decision X12) after `1e8e91e6`. Read: `contracts/info.json`, `Decisions.lean`, `transitions/info.json`, `adapter/src/ops/info.rs`, `crates/agent` entry points.

## 0. Previous findings

| # | Earlier finding | Status | Evidence |
|---|---|---|---|
| 1 | (high) The model-proof is a tautology about a function type; mark `not-applicable` or model the reads | addressed | `model-proof` is `not-applicable`, `formal` is `[]`, `depends` names `DecisionInputs (Decisions.lean, unregistered interface model)`, and the assumptions say "it is an interface, so INF-03 claims no model-proof". `Decisions.lean` keeps `decision_of_inputs_unmoved` and `decision_can_depend_on_authorized_datum`, but they are not registered and its docstring states they are "not a proof about that code". |
| 2 | (high) The `Content` split is the model's own; production passes the whole `Content` | addressed | The `Content{permitted, hidden}` record is gone. The permitted-static-knowledge side of the contract is now carried only by the per-read verdicts in `transitions/info.json` and by the paired content mutations. |
| 3 | (medium) `Random` is vacuous; add borrowed chronicle/items reads | partly addressed | The docstring now names the borrowed chronicle, items and stores. `DecisionInputs` still has a `randomness` slot although `decide_view(&AgentView, &Content) -> Turn` and `decide_counted_view` take no stream (the only `rng::stream` calls in `crates/agent/src` are at `routes.rs:839,1119`, in test code). Harmless in an unregistered interface file. |
| 4 | (medium) Memory equality assumed, not derived | not addressed | No statement over two histories; belongs to INF-12. In production memory is `view.mind`, inside the view. |

## 1. Contract
A decision depends only on the permitted view, the permitted static knowledge, the controller's memory and explicit randomness: changing hidden content moves no decision (hidden reads through content, caches, helpers, globals; X9).

## 2. Statement
No registered theorem. The unregistered interface file elaborates as:

```
structure DecisionInputs (Permitted Memory Random : Type) where
  view : Nat → Option Cell; permitted : Permitted; memory : Memory; randomness : Random
decision_of_inputs_unmoved : ∀ (decide : DecisionInputs P M R → Res) fs b a w1 w2,
  LowEquivalent fs b a w1 w2 → ∀ s m r, decide (inputsOf fs b a w1 s m r) = decide (inputsOf fs b a w2 s m r)
```
It holds for any function of the record (congruence after `observe_noninterference`).

## 3. Verdict: claim-overstated
The model-proof `not-applicable` is honest: no theorem could say that `decide_view` reads nothing hidden, and the register no longer pretends one does. The register as a whole still overstates what is evidenced:
- `evidence` lists `conformance` and `checker-run`, but `status.checker-run` is `not-applicable`, and there is no checker. `info.rule.gap_agent_content` records that `battlelab check` does not forbid `a2-agent` depending on `a2-content`; no command audits content reads. The only X9 artifact is the hand-built inventory in `transitions/info.json`.
- `status.conformance` is `pass` for a universal statement, with: 30 content reads listed and 3 mapped to a paired case (`info.content.*`: 3 `mapped`, 27 `unmapped`), 3 content-mutation cases plus `wallet-of-another`, and one of those cases recorded as an observed divergence (`content-recipe-the-observer-was-not-taught`: the decision does move with untaught-recipe difficulty, `craft.rs:168`, F04). The driver classifies such a divergence as `observed-divergence` and does not fail the run, so `pass` includes a recorded violation of this contract's own sentence. Under X7 that is `observed`, not a pass of the clause.
- The register's `gaps` and `assumptions` state the 3-of-30 and the whole-`Content` argument honestly, so this is a presentation overstatement in `evidence`/`status`, not a hidden gap.

## 4. Preconditions
Nothing to satisfy for the contract; the interface theorem is satisfiable (it applies to any decision function and to the INF-02 witness pair).

## 5. Weakened model
None registered and none possible in Lean: a decision that reads hidden content is not a function of `DecisionInputs`. The refuting evidence is the Rust content mutation `content-boss-phase-thresholds` (passes: decisions equal) and `content-recipe-the-observer-was-not-taught` (diverges, recorded). `mutation-detection` is `not-run` and there is no injected mutation for content reads; so the paired cases are not shown to detect a regression of the F04 fix (`guild_works.rs:43`) other than the one named case.

## 6. Implementation mapping
`a2_agent::decide_view`, `decide_counted_view`, `decide` (`crates/agent/src/agent/actions.rs:1119,1130`, `agent.rs:253`). The decision takes the whole `Content` and a borrowed view whose projection reads the chronicle and item table lazily. Not covered: 27 of 30 content reads, `DecisionTallies` (write-only), the per-decision answer cache, any state reachable through the borrowed `AgentView` that the owned `Observation` lacks (F05, native/external asymmetry).

## 7. Findings
1. (medium) `evidence` names `checker-run` with no checker and status `not-applicable`; remove it, or build the content-read audit (a script that fails when `a2-agent` reads a `Content` field not in the allowlist in `transitions/info.json`).
2. (medium) `conformance: pass` includes an `observed-divergence`; mark the register status as passing with an `observed` clause, as X7 requires, and list the F04 untaught-recipe read in the contract's statement or its exceptions.
3. (medium) 27 of 30 reads are `unmapped`; none has a content-mutation pair. The universal claim has no coverage argument beyond the inventory.
4. (low) Memory equality across histories belongs to INF-12 but INF-03's text relies on it.
