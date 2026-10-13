# REL-09 review

## 1. Contract

"Execution requires the exact approved engine, content and time compatibility; inspection is not approval."
Campaign table: format equality alone is insufficient.

## 2. Statement

```
executes_requires_full_descriptor : ∀ r h, executes r h = true →
    r.contract = h.contract ∧ r.semantics = h.semantics ∧ r.features = h.features ∧ r.time = h.time
executes_iff : ∀ r h, executes r h = true ↔ r = h
format_equality_insufficient : ∃ r h, r.contract = h.contract ∧ r.time = h.time ∧ executes r h = false
```
with `def executes (required host : Engine) : Bool := required == host` and `Engine = {contract : Nat, semantics : String, features : List String, time : String}`. Axioms: `executes_iff` and `executes_requires_full_descriptor` use `propext` only; `format_equality_insufficient` uses none.

## 3. Verdict

`weaker-than-the-contract`.

- `executes_iff` and `executes_requires_full_descriptor` are the unfolding of `required == host` (`simp [executes]`); they are true and non-vacuous, and they match `EngineDescriptor::check` (`self != host` over all four fields, features as an ordered list; recipe `engine-features-required` confirms a host with `[]` refuses a release requiring `["alpha"]`).
- "content compatibility" is not in the statement. In production it is enforced before execution by inspection (`ReleaseCore::validate`: role format numbers; pack headers; links), not by `into_execution`. The model has `inspect` and `executes` as unconnected functions and no `load : Snapshot → Engine → Except Err Accepted`.
- "inspection is not approval" has no formal statement. `format_equality_insufficient` is about two `Engine` values with different `semantics`; it does not say an `inspect`-accepted release can fail to execute, and `inspect` has no host argument so it cannot approve (a type fact). A statement of the loader would be `load s host = ok a → inspect s = ok a ∧ executes a.manifest.engine host = true` plus a witness `∃ s a host, inspect s = ok a ∧ executes a.manifest.engine host = false`.
- Contract and time: inspection refuses a descriptor whose `engine_contract_version` or `supported_time_contract` is not the reader's (`ReleaseCore::validate`, finding F8; `engineError` in the model). So an `EngineMismatch` can only arise from `semantics_source_id` or `required_causal_features`; the contract's "time compatibility" is satisfied earlier than execution. That is correct behaviour, recorded in the gaps, but means the theorem alone does not show time compatibility is required.
- "approved": the model has no approval list; "approved" is equality with the running engine's descriptor, supplied by the case (`EngineDescriptor::current()`, which is `semantics_source_id` from the build; its coverage is F7).

BLAKE3: not used. `inspect` versus `into_execution`: the statement lives on `into_execution`'s check; the loader's order (`load = inspect(root)?.into_execution(host)`) is not modelled.

## 4. Preconditions

`executes_requires_full_descriptor` has the hypothesis `executes r h = true`, inhabited by any `r = h` (`executes_iff`). `format_equality_insufficient` is itself the witness (two descriptors equal except `semantics`).

## 5. Weakened model

`format_only_compatibility_accepts_foreign_engine`: `executesOnFormat` compares `contract` and `time` only; with `semantics` "a" vs "b" it says true where `executes` says false. A real counterexample to a plausible bug, and the exact reading the campaign table names ("format equality alone is insufficient"). Not covered by any mutation: no mutation relaxes `EngineDescriptor::check`.

## 6. Implementation mapping

Symbols: `EngineDescriptor::check` (schema.rs:69), `EngineDescriptor::validate` (:73, called by `ReleaseCore::validate`), `InspectedRelease::into_execution` (loader.rs:68), `load` (:135), `LoadedRelease::from_packs` (`engine.check(&current())`).

Exercised: recipes `engine-foreign` (self-consistent release for another semantics id: inspected, archived, executed only against its own descriptor), `engine-features-required`, `engine-contract-2`, `engine-time-contract-other`, `engine-features-unsorted`, `engine-features-empty-name`; wire fixtures `rel-exec-*`.

Sampled against the code:
- `engine-foreign`: `inspect` accepts (the engine requirement is self-consistent, recipe and calibration rebound; `validate_metadata` compares the recipe's `semantics_source_id` with the manifest's, both 1111…), `into_execution(host)` with the real host → `EngineMismatch`; with the matching host → `Ok`. Confirmed.
- `engine-contract-2`: version 2 fails `EngineDescriptor::validate` inside `ReleaseCore::validate`, hence `inspect` → `InvalidManifest`, not `EngineMismatch`. Confirmed (and matches the model's `engineError`).
- `engine-features-unsorted`: `windows(2).any(pair[0] >= pair[1])` → `InvalidManifest("causal features must be sorted, unique and nonempty")`; the model's `zip ... all (a < b)` and `isEmpty` give the same class. Confirmed.

Not covered: `EngineDescriptor::current()` and the semantic source identity (F7: it covers `base content protocol model agent sim battle runtime`, not `release`, story, narration or analysis, so two builds with equal descriptors can accept or render differently); the host descriptor is supplied by the case.

## 7. Findings

1. Statement does not state the two clauses that distinguish it from `r == h` (medium). Correction: add to `Release.lean` `def load (s : Snapshot) (host : Engine) : Except Err Accepted := do let a ← inspect s; if executes a.manifest.engine host then pure a else throw .engineMismatch`, prove `load_ok : load s host = ok a → inspect s = ok a ∧ a.manifest.engine = host`, `inspect_not_approval : ∃ s a host, inspect s = ok a ∧ load s host = error .engineMismatch` (instantiate with the `engine-foreign` shape), and `content_time_checked : load s host = ok a → engineError a.manifest.engine = none ∧ (∀ e ∈ a.manifest.entries, e.format = e.role.format)`. Register `formal` for REL-09 should list those.
2. Add a mutation that relaxes `EngineDescriptor::check` (e.g. compare only `engine_contract_version` and `supported_time_contract`) with detector `engine-foreign` (execution step) so the weakened model has an implementation counterpart.
3. State, in the register, that `EngineMismatch` is reachable only through `semantics_source_id` and `required_causal_features` after F8, so a reader does not expect a time-contract mismatch at execution.
