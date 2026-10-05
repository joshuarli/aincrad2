# Battle system review notes

Artifacts for the owner to look at, per milestone. Generated files live under
`runs/battle-review/<milestone>/` (gitignored); regenerate them with the commands
listed. Nothing here waits for feedback.

## Known gaps

- The `wasm32-wasip1` determinism comparison is wired but not run at gates (owner's
  instruction; see DEVIATIONS.md).

## M0. Kernel

- The loop exists end to end: KDL → battle pack → scenario → engine → digest.
- `battlelab run kernel-mirror-pair --seed 3` prints the raw typed log (no prose yet).
- `battlelab check` runs seven suites: content, dependencies, determinism,
  recorder-equivalence, order-independence, snapshot-resume, limits.
- Bench baseline: `docs/battle/BENCH.md`.
- Artifacts: `runs/battle-review/m0/` (sample logs, check and bench output).
