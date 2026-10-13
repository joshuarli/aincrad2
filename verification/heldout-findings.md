# Held-out verification findings

The original tranche adds 21 independently expected cases across wire v1, state projections,
traces, time construction, and battle anatomy. Literal and case inputs were written before running
the readers. The battle counterexample is retained; no production code was changed in this lane.

The minimized battle pair in `verification/corpus/heldout/battle-parent.trace.jsonl` differs only
in the second part's parent: `heldout-battle-parent-control` uses valid parent `0`, while
`heldout-battle-parent-wraparound` uses `256`, which cannot name a part in the two-part body. The
control passes. The edge case diverges at initialization: the Lean model refuses with
`dangling-parent`, while the adapter refuses with `unrepresentable-parent-id`. This preserves the
model/native refusal-class mismatch while both sides reject the unrepresentable parent. The
corrected adapter checks the parsed value against `PartId`'s width before conversion; a representable
but out-of-body parent such as `5` remains the engine validator's `dangling-parent` case. The
held-out assertion records the corrected adapter result rather than accepting the former
wraparound behavior.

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

This follow-up adds seven independently expected native-only cases: live-session input one
millisecond before, exactly at, and one millisecond after an opportunity cutoff, plus four
malformed serialized checkpoint forms. It uses the retained development release at
`.work/tmp/resumed-release-984f2d77`; these checks make no Lean comparison claim.

Follow-up verification:

- `jaq -c . verification/corpus/heldout/session-boundaries.json >/dev/null` — passed.
- `env PATH=/home/josh/.cargo/bin:/home/josh/.local/lib/lean4/v4.34.1/bin:$PATH TMPDIR=/home/josh/d/aincrad2/.work/tmp RUSTC_WRAPPER=kache CARGO_BUILD_JOBS=2 cargo test --manifest-path verification/adapter/Cargo.toml --profile verif --test heldout_session` — passed discovery; both artifact-dependent tests are ignored by default.
- `env PATH=/home/josh/.cargo/bin:/home/josh/.local/lib/lean4/v4.34.1/bin:$PATH A2_HELDOUT_RELEASE=/home/josh/d/aincrad2/.work/tmp/resumed-release-984f2d77 TMPDIR=/home/josh/d/aincrad2/.work/tmp RUSTC_WRAPPER=kache CARGO_BUILD_JOBS=2 cargo test --manifest-path verification/adapter/Cargo.toml --profile verif --test heldout_session -- --ignored` — passed, 2 tests.

The battle detector was not rerun on this held-out branch: it predates the adapter fix whose
result the updated assertion records. No artifact compiler was run in this follow-up.
