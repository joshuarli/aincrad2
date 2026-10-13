# Held-out verification findings

This tranche adds 21 independently expected cases across wire v1, state projections, traces,
time construction, and battle anatomy. Literal and case inputs were written before running the
readers. The battle counterexample is retained; no production code was changed.

The minimized battle pair in `verification/corpus/heldout/battle-parent.trace.jsonl` differs only
in the second part's parent: `heldout-battle-parent-control` uses valid parent `0`, while
`heldout-battle-parent-wraparound` uses `256`, which cannot name a part in the two-part body. The
control passes. The edge case diverges at initialization: the Lean model refuses with
`dangling-parent`, while the adapter applies it. This is an adapter/model wire-boundary mismatch,
not evidence of a native battle-engine defect: `verification/adapter/src/ops/battle.rs` converts
the parsed parent with `PartId(v as u8)`, so `256` wraps to `0` before reaching the engine. The test
asserts and preserves this mismatch rather than matching the adapter's answer.

Other cases check negative floor division, narrow overflow before division versus wide and
narrow-safe controls, malformed wide integers, duplicate keys, and a truncated final batch record;
the final-millisecond time bound (`59,999` accepted, `60,000` refused); and v2 valid state,
known invalid state (`refused`), and unknown schema (`unsupported`). Two adversarial trace cases
use the real Lean executable behind a narrow test wrapper that corrupts only a late `post` reply.
The first divergence is reported at step 5 or at the checkpoint step, and the request log confirms
that no later transition or validation call is sent.

Verification:

- `jaq -c . verification/corpus/heldout/*.jsonl >/dev/null` — passed.
- `lake build --quiet oracle` in `verification/lean` — passed.
- `env TMPDIR=/home/josh/d/aincrad2/.work/tmp PATH=/home/josh/.cargo/bin:/home/josh/.local/lib/lean4/v4.34.1/bin:$PATH RUSTC_WRAPPER=kache CARGO_BUILD_JOBS=2 cargo test --manifest-path verification/adapter/Cargo.toml --profile verif --test heldout` — 5 tests passed, including the expected battle mismatch detector.

Gaps: the time cases exercise the representable subminute boundary, not admission at a live
session's exact opportunity cutoff. The v2 cases distinguish unsupported schema from refusal on
state projections; they do not corrupt serialized session snapshot bytes. No artifact compiler or
content-bound live-session setup was run.
