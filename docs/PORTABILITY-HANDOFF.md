# Rust simplification before the Goose port: handoff

## Implementation

The portability implementation is committed as `3c3daa9e`. [PORTABILITY.md](PORTABILITY.md)
records its numeric and compiler contracts, semantic boundaries and verification.
The Goose port remains future work.

- Fixed arithmetic uses checked signed products. Curve construction and decoding
  validate interpolation products while retaining the serialized padding.
- All 419 remaining helper calls have resolved dispositions: 383 production and
  36 test calls. Genuine wide calculations stay local and retain intermediate floors.
- KDL uses signed `i64` and explicit unsigned `u64`, with checked gameplay readers
  and full scenario seeds and exercise budgets.
- HTML presentation shares its strict environment and streaming escape policy;
  recorded choices use `view.me.id`.
- Restored state enforces existing roster, episode, rest, signup and log bounds.
  Causal persistence rows retain repeated days from shared episode completion.

The owner's pull moved the reference to `a6838097`. The fare conflict was resolved
without losing ration fields, named seats or departure margins. Incoming meal
reporting overflows were reproduced and fixed, including the final partial week
at full `u32` simulation time. Invalid synthetic catch tables were corrected;
a neutral calibration test now clears the shipped tuning overrides, and the
cooking belief fixture supplies its required evidence fields. Assertions remain.

## Verification and evidence

The candidate reproduces the exact complete world hashes of the frozen seven-day
baselines for seeds 1, 2 and 42 at 200 people and three floors. Fresh state and pack
payloads match with the existing compiler provenance stamp accounted for explicitly.
Battle digests, snapshot resume, view isolation and complete HTML comparison pass.
Focused checks cover the changed contracts, including full-time meal reporting.
This is a portability comparison, not a campaign gate. The 319 bounded checks
passed at the portability reference. Its full-year native/owned check failed on
seed 42's same-minute decision loop before the final comparison. Subsequent
execution fixes are merged; that full-year check has not been rerun on the final
integration. No full CI success or performance improvement is claimed.

Source manifests, caller proofs, reproduced failures, build logs, frozen tools,
exact native comparisons and focused results are in `.work/portability-resume/`,
with current evidence in `post-pull/`. Historical shutdown preparation is retained
in `.work/portability-20261009/`; its results qualify only its original source.

## Battle integration and deferred verification

The battle implementation and pull conflict resolutions are merged into `main`
through `cbc30f2b`, preserving the owner's cooking changes, checked arithmetic,
unsigned KDL values and controller routing. Pre-pull focused verification passed all 84
native battle tests and exact reruns of all 106 historical repository failures.
The [battle completion review](battle/AUDIT-COMPLETION-REVIEW.md) records the
implementation, evidence and remaining qualification.

Native battle nerve durations now retain their full unsigned minute/rate product;
World export uses checked deadlines and the shared unsigned ceiling helper.
Protocol and save format changes are recorded in [AUTHORING.md](battle/AUTHORING.md).
The Goose port remains future work.

On 2026-10-09 the user prioritized merging and committing before incoming changes.
Full CI, the final full-year controller comparison, complete battle qualification,
paired World runs and final candidate release measurements are deferred at that
request. The repository is committed; the complete audit gate is not claimed.

## Latest pull reconciliation

On 2026-10-09 the rebase onto `873b14d9` retained incoming cooking, stalking,
gardens, taverns and other owner changes alongside portability and battle work.
Dense battle ID locks retain both sets of declarations. The combined schemas
use World pack 64, battle pack 17, protocol 38 and World save 59. Work profiles
retain stalking game data in construction and heap accounting. Importer probes
respect current manual content ownership. No tests or builds were run for this
reconciliation; earlier results above qualify their original source. Updated
semantic/narration evidence and full qualification remain deferred.
