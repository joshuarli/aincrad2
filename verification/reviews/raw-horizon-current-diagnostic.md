# FND-06 raw horizon diagnostic

Date: 2026-10-13. Base: `2ddd85ad2a5832f37ff9438e2cc6b9eaa5b898dd`.

## Finding

The executed production scalar operation establishes that `a2_base::fixed::mul_div`
rounds negative quotients down: `mul_div(-1, 1, 100) = -1`, and
`mul_div(-5535, 1, 100) = -56`. This is the same production helper called by
`encounters::horizon_tick`; it rules out the proposed native truncation-to-zero
behavior for that arithmetic.

The exact horizon pair still cannot be executed through the existing public
verification surface. Wire v1 has no `horizon-tick` operation, and both the native
adapter and Lean oracle return `unknown-op` for that name. The helper is private in
Rust. Therefore this is direct evidence for the production rounding primitive and
an unrepresented horizon boundary, not a direct conformance result for
`horizon_tick`; FND-06 conformance remains `inconclusive`.

Source-linked consequence, not a direct call: for anchor `(5, 60001)`, horizon
`(6, 0)`, and tick length `100`, the private helper's elapsed expression is
`(6 - 5) * 60000 + 0 - 60001 = -1`. Its production `mul_div(-1, 1, 100)` result
would be `-1`; the following `u32::try_from` would return
`Err("encounter tick horizon overflow")`. This matches the Lean model's floor
branch. The public contract still does not state its signed-rounding rule, so the
observed implementation behavior does not by itself resolve the contract wording.

## Frozen artifacts and source match

The raw diagnostic worktree was clean at the base above. The Native adapter used
was `/home/josh/d/aincrad2/.work/wt/check/verification/adapter/target/verif/a2-verification`,
from source commit `69db8ffbe19727e3003f9d44c7bb4b1473a12fd4`. Its `identity`
reported executable BLAKE3
`56f946b2c0f9edb66cd55d19ebf832f4b047dd52a8b5d6dd6d0410a9bb225d86` and
`supported_time_contract=checked-u32-minutes-subminute-millis-v2`. `sha256sum`
reported `b9da9d87ce78c8407db449822a1ecbdf5c7d0e453e3679cad26990187549b353`.

The Lean oracle used was
`/home/josh/d/aincrad2/.work/wt/review-codex/verification/lean/.lake/build/bin/oracle`,
from source commit `a01c53e2fd25d64cf9d34047337b8223c81ce23e`. Before invoking it,
`sha256sum` reported
`92ed45994e91ed4195d08a46de1d06e3287a7f4981dd1eee0daa763c7c47401c`; the Native
CLI's `digest --file` reported BLAKE3
`d11187191261c86e20e9af3e0247259822ec5024b8d975581d9c40456360f25e`. A
`git diff --quiet` from that Lean source commit to this worktree returned 0 for
`verification/lean`, `verification/contracts/registry`, and
`verification/contracts/found.json`. The same check returned 0 between Native
source commit `69db8ff...` and this worktree for `crates/base/src/fixed.rs`,
`crates/sim/src/encounters.rs`, and the adapter operation registry and handlers.

Identity commands, run before the oracle request:

```sh
sha256sum /home/josh/d/aincrad2/.work/wt/check/verification/adapter/target/verif/a2-verification /home/josh/d/aincrad2/.work/wt/review-codex/verification/lean/.lake/build/bin/oracle
/home/josh/d/aincrad2/.work/wt/check/verification/adapter/target/verif/a2-verification identity
/home/josh/d/aincrad2/.work/wt/check/verification/adapter/target/verif/a2-verification digest --file /home/josh/d/aincrad2/.work/wt/check/verification/adapter/target/verif/a2-verification
/home/josh/d/aincrad2/.work/wt/check/verification/adapter/target/verif/a2-verification digest --file /home/josh/d/aincrad2/.work/wt/review-codex/verification/lean/.lake/build/bin/oracle
```

## Wire boundary

Wire v1 uses JSON Lines, a 4096-byte record limit and depth 8. Scalar arguments
are canonical decimal strings decoded against each operation's declared type.
The relevant registered operations and bounds are:

| Operation | Accepted scalar arguments |
|---|---|
| `plus-minutes` | `t: u32`, `m: u32` |
| `sim-day`, `sim-minute-of-day` | `t: u32` |
| `instant-new`, `instant-decode` | `minute: u32`, `subminute_millis: u16`; constructor additionally requires fraction `< 60000` |
| `instant-add-millis` | `minute: u32`, `subminute_millis: u16`, `stored: literal\|constructed`, `millis: u32`; literal mode admits any `u16` fraction |
| `mul-div` | `a: i64`, `b: i64`, `c: i64`; production requires `c > 0` |

There is no v1 `tick-instant` or `horizon-tick` operation. The horizon method
accepts `SimInstant` fields (`u32` minute and `u16` fraction) and a `u16` tick
length in source, but no public wire request can supply that tuple to the method.
The counterexample's raw fields fit those Rust storage widths: `60001 <= u16::MAX`.
`instant-new` correctly refuses that fraction, while `instant-add-millis` literal
mode demonstrates the public-field bypass.

## Exact execution

The two commands below received the identical JSON Lines batch. The Native call
exited 2 because the first request was unknown; every following request was
answered. The oracle also exited 2 for the same first-request error. For every
recognized request, Native and oracle returned the same result class and value.

```sh
/home/josh/d/aincrad2/.work/wt/check/verification/adapter/target/verif/a2-verification call <<'END_REQUESTS'
{"v":1,"id":"raw-horizon","profile":"reference-v1","op":{"horizon-tick":{}}}
{"v":1,"id":"raw-constructor","profile":"reference-v1","op":{"instant-new":{"minute":"5","subminute_millis":"60001"}}}
{"v":1,"id":"raw-zero-add","profile":"reference-v1","op":{"instant-add-millis":{"minute":"5","subminute_millis":"60001","stored":"literal","millis":"0"}}}
{"v":1,"id":"canonical-add","profile":"reference-v1","op":{"instant-add-millis":{"minute":"5","subminute_millis":"59900","stored":"literal","millis":"100"}}}
{"v":1,"id":"raw-axis-delta","profile":"reference-v1","op":{"mul-div":{"a":"-1","b":"1","c":"100"}}}
{"v":1,"id":"registered-negative","profile":"reference-v1","op":{"mul-div":{"a":"-5535","b":"1","c":"100"}}}
{"v":1,"id":"canonical-one-tick","profile":"reference-v1","op":{"mul-div":{"a":"100","b":"1","c":"100"}}}
END_REQUESTS

/home/josh/d/aincrad2/.work/wt/review-codex/verification/lean/.lake/build/bin/oracle <<'END_REQUESTS'
{"v":1,"id":"raw-horizon","profile":"reference-v1","op":{"horizon-tick":{}}}
{"v":1,"id":"raw-constructor","profile":"reference-v1","op":{"instant-new":{"minute":"5","subminute_millis":"60001"}}}
{"v":1,"id":"raw-zero-add","profile":"reference-v1","op":{"instant-add-millis":{"minute":"5","subminute_millis":"60001","stored":"literal","millis":"0"}}}
{"v":1,"id":"canonical-add","profile":"reference-v1","op":{"instant-add-millis":{"minute":"5","subminute_millis":"59900","stored":"literal","millis":"100"}}}
{"v":1,"id":"raw-axis-delta","profile":"reference-v1","op":{"mul-div":{"a":"-1","b":"1","c":"100"}}}
{"v":1,"id":"registered-negative","profile":"reference-v1","op":{"mul-div":{"a":"-5535","b":"1","c":"100"}}}
{"v":1,"id":"canonical-one-tick","profile":"reference-v1","op":{"mul-div":{"a":"100","b":"1","c":"100"}}}
END_REQUESTS
```

| Request | Native | Oracle |
|---|---|---|
| `raw-horizon` | `unknown-op`, line 1 | `unknown-op`, line 1 |
| `raw-constructor` | refused `subminute-out-of-range` | refused `subminute-out-of-range` |
| `raw-zero-add` | applied `(6, 1)` | applied `(6, 1)` |
| `canonical-add` | applied `(6, 0)` | applied `(6, 0)` |
| `raw-axis-delta` | applied `-1` | applied `-1` |
| `registered-negative` | applied `-56` | applied `-56` |
| `canonical-one-tick` | applied `1` | applied `1` |

Relevant source anchors in the base tree: the operation specs are in
`verification/adapter/src/ops/foundation.rs` and `verification/adapter/src/ops/arith.rs`;
the registry is `verification/adapter/src/ops/mod.rs`; the production floor
division is `crates/base/src/fixed.rs:97-103`; and the private horizon expression
and narrowing are `crates/sim/src/encounters.rs:271-275`. The independent FND-06
review is `verification/reviews/formal-FND-06-10-current.md` in the
`formal-foundation-state` worktree. Its floor-model boundary is consistent with
the observed primitive, but it did not test Native behavior.

## R9 classification and limit

This is not evidence of an engine defect: the executed Native primitive agrees
with Lean's floor result. Under R9's ambiguous-approved-behavior rule (X7), record
the Native choice as observed and make the signed rule explicit in a versioned
profile; this diagnostic changes no profile or premise. The raw horizon itself
remains an unsupported adapter boundary: a future direct conformance claim needs
a production-backed route that can exercise the private method, otherwise its
status stays inconclusive. No source, contract, theorem, premise, or status was
changed, and no build or test suite was run.
