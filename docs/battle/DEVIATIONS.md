# Deviations

Append-only. One entry per place the implementation departs from, or had to interpret,
`docs/BATTLE.md`. Tags: `ASSUMPTION`, `BOUND-CHANGE`, `PARTIAL`, `FOLLOW-UP`.

### 2026-10-04 Wasm determinism gate waived by the owner  [PARTIAL]
What: Gate G6 is run as `cargo xtask determinism --skip-wasm` (native twice, world seeds and battle scenarios). The `wasm32-wasip1` comparison under wasmtime is not run at milestone gates. The wiring exists: `cargo xtask determinism --require-wasm` builds the runner for wasip1 and compares every world seed and battle scenario.
Why: The owner instructed, mid-run: "In order to iterate quickly, we should disregard the wasmtime gate entirely." This overrides the plan's rule that G6 can never be partial.
Evidence: `cargo xtask determinism --skip-wasm` prints the five world seeds and 25 battle lines with equal native digests. G5 (`make wasm-check`) still builds `a2-battle` and `a2-battle-text` for `wasm32-unknown-unknown`.
Undo: Run `cargo xtask determinism --require-wasm` and fix whatever differs; then drop `--skip-wasm` from the gate list in PROGRESS.md.
