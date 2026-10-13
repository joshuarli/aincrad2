# REL-09 re-review

## Previous findings

Earlier verdict `weaker-than-the-contract`, 3 findings (1 medium).

1. The statement is `r == h`; no `load`, no "inspection is not approval", content and time unconnected (medium).
   **Largely addressed.** `load host s` (inspect then `executes a.manifest.engine host`), `load_ok_iff`,
   `inspected_is_not_approved`, `load_requires_exact_compatibility` exist and elaborate (below). I re-checked
   `inspected_is_not_approved`: it is `inspect s = ok a → a.manifest.engine ≠ host → load host s = error
   engineMismatch ∧ inspect s = ok a`, standard axioms. It is an implication, not the existential the earlier
   review asked for: nothing in Lean inhabits `inspect s = ok a ∧ a.manifest.engine ≠ host`. The witness is
   `engine-foreign`, run by the oracle and production in this review (`rel-engine-foreign (3 of 3 steps)`: execute
   with the real host, execute with its own descriptor, archive). The unconditional existential
   `format_equality_insufficient` is about two bare `Engine` values.
2. No mutation relaxing `EngineDescriptor::check` (low). **Not addressed.** REL-09 evidence has no
   `mutation-detection`; `Weakened.format_only_load_runs_a_foreign_engine` has no production counterpart.
3. State in the register that `EngineMismatch` is reachable only through `semantics_source_id` and
   `required_causal_features` after F8 (low). **Addressed**, the first register gap says a foreign contract
   version or time contract is refused by inspection (`invalid-manifest-engine-contract`); `engine-contract-2` and
   `engine-time-contract-other` agree between production and reader in my run.

## Contract

"Execution requires the exact approved engine, content and time compatibility; inspection is not approval."
(format equality alone is insufficient)

## Statement

```
Aincrad.Content.load : Engine → Snapshot → Except Err Accepted      -- inspect s, then if executes a.manifest.engine host then ok a else error engineMismatch
load_ok_iff : ∀ host s a, load host s = ok a ↔ inspect s = ok a ∧ a.manifest.engine = host
inspected_is_not_approved : ∀ host s a, inspect s = ok a → a.manifest.engine ≠ host → load host s = error engineMismatch ∧ inspect s = ok a
load_requires_exact_compatibility : ∀ host s a, load host s = ok a →
    host.contract = engineContractVersion ∧ host.time = timeContract ∧ host.semantics = a.manifest.engine.semantics ∧ host.features = a.manifest.engine.features
executes_requires_full_descriptor : ∀ r h, executes r h = true → r.contract = h.contract ∧ r.semantics = h.semantics ∧ r.features = h.features ∧ r.time = h.time
executes_iff : ∀ r h, executes r h = true ↔ r = h
format_equality_insufficient : ∃ r h, r.contract = h.contract ∧ r.time = h.time ∧ executes r h = false
Weakened.format_only_load_runs_a_foreign_engine : inspect s = ok a → contract/time equal → semantics ≠ → loadFormatOnly host s = ok a ∧ load host s = error engineMismatch
```
Axioms: standard three at most.

## Verdict

`says-the-contract`, at the model level, with the caveats below. `load_requires_exact_compatibility` is the real
content (host contract and time contract equal the reader's, host semantics and features equal the release's),
obtained from inspection's `validateCore_ok` and the equality of `load_ok_iff`. "Time compatibility" is shown to be
required by the combined load, which the earlier version could not. "Inspection is not approval" is the pair
(`inspect` has no host argument, a type fact) and `inspected_is_not_approved` under a satisfiable hypothesis.

Limits an adversary would use:
- `load` is defined as inspect-then-compare, so `load_ok_iff` is an unfolding. The substance is that
  `executes` is full equality and `inspect` takes no host; both are true of the Rust (`into_execution` calls
  `EngineDescriptor::check`, `!=` over four fields, features as ordered list).
- Non-vacuity of "inspected but not approved" is conformance-level (see above), not kernel-level.
- "approved" is equality with a caller-supplied host descriptor. The reading of `EngineDescriptor::current()` (build
  environment's `semantics_source_id`, which covers `base content protocol model agent sim battle runtime` and not
  `release`, story, narration or analysis; finding F7) is not named in the register gaps.
- Nothing states that execution is reachable only through `load`.

## Preconditions

`inspected_is_not_approved` and `load_requires_exact_compatibility`: hypotheses on an accepted snapshot, inhabited
only by the oracle. `executes_iff`: unconditional. `format_equality_insufficient`: its own witness (descriptors
differing in `semantics`).

## Weakened model

`format_only_compatibility_accepts_foreign_engine` and `format_only_load_runs_a_foreign_engine`: real counterexample
to the plausible "contract and time contract only" reading, exactly the campaign's "format equality alone is
insufficient". The second correctly refers to `load`, so it contradicts `load_requires_exact_compatibility`'s
reading for a given accepted snapshot.

## Implementation mapping

`EngineDescriptor::check` (schema.rs:69), `validate` (:73), `InspectedRelease::into_execution` (loader.rs:68),
`load` (:135), `LoadedRelease::from_packs` (`engine.check(&current())`). Recipes `engine-foreign`,
`engine-features-required`, `engine-contract-2`, `engine-time-contract-other`, `engine-features-unsorted`,
`engine-features-empty-name`: all agree between production and reader in this run. Mapping caveat: `LoadedRelease`
is constructible only through `into_execution` or `from_packs` (private tuple field), but `InspectedRelease::packs()`
and `payload_bytes` are public, so nothing at the type level prevents a consumer from running a world from an
inspected release. The current consumers do it with an explicit check (`worldlab::storage::load` calls
`binding.execution.engine.check(&release.manifest().core.engine_requirement)` against the recorded descriptor,
and the resume path checks the recorded descriptor against `EngineDescriptor::current()`); this is by convention,
and `diff` and `matrix` use `inspect` without executing.

## Findings

1. Existential witness absent in Lean (low-medium). Add `∃ s a host, inspect s = ok a ∧ load host s = error
   engineMismatch`, which needs a kernel-level accepted snapshot (systemic; see REL-07 Finding 4), or state in the
   register that the non-vacuity is oracle evaluation of `engine-foreign`.
2. Execution gate is a convention outside `into_execution` (low-medium, mapping). Either make
   `InspectedRelease::packs` crate-private behind `into_execution` for runs, or list `worldlab::storage::load` and
   the session paths as additional approval sites in `symbols` and give each its own recipe.
3. F7 (engine identity covers only part of the workspace) is not in the register gaps (low); add it so "exact
   approved engine" is not read as "exact build".
4. No mutation for the engine check (low).
