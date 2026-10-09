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
pass; the full-year native/owned check fails on seed 42's same-minute decision
loop before its final comparison. The remaining battle gate includes repairing
that execution failure. No full CI success or performance improvement is claimed.

Source manifests, caller proofs, reproduced failures, build logs, frozen tools,
exact native comparisons and focused results are in `.work/portability-resume/`,
with current evidence in `post-pull/`. Historical shutdown preparation is retained
in `.work/portability-20261009/`; its results qualify only its original source.

## Parallel battle work

Battle audit implementation continues in `/home/josh/d/aincrad2-battle-completion`,
branch `work/battle-completion-20261009`. Integrate its verified changes after this
reference, preserving the pulled cooking changes and documentation cleanup.
Its acceptance matrix and final gate remain separate from portability verification.
