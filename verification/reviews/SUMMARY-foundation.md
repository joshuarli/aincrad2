# Review summary: foundation (FND-01 to FND-10)

Reviewer: independent review lane, 2026-10-12. Statements elaborated against the merged tree; every
contract's hypotheses were instantiated in scratch (none is vacuous). Mutation statuses, adapter runs and
the exhaustive recipes were not re-run by the reviewer.

| Contract | Verdict | Findings |
|---|---|---|
| FND-01 | says-the-contract | 1 (wording) |
| FND-02 | says-the-contract | 2 |
| FND-03 | says-the-contract | 0 |
| FND-04 | weaker-than-the-contract | 2 |
| FND-05 | says-the-contract | 2 |
| FND-06 | says-the-contract | 4 |
| FND-07 | weaker-than-the-contract | 4 |
| FND-08 | weaker-than-the-contract | 4 |
| FND-09 | says-the-contract | 3 |
| FND-10 | weaker-than-the-contract | 4 |

Serious findings (details in each `FND-nn.md`):
- FND-10: aliasing is modeled backwards (the keyed store advances one stream for two opens of one key, while
  production returns a fresh generator per call, so equal keys replay equal values); the trace-transparency
  clause is true by construction; no theorem states request-sequence reproducibility.
- FND-07: "never issues the maximum" is false for `World::schedule` and `wake_gen` (they bump first and use the
  new value; `numeric_envelope_tests.rs` asserts `seq == MAX`); witnesses use `u32` maxima for the `u64` `seq`;
  slot invalidation is definitional.
- FND-09: `AppendOnly := IsPrefix` accepts a duplicated discriminant, which is the aliasing the tag contract
  forbids.
- FND-08: `removeAt_closes_gap` states length only (order is in the definition body); queue freshness rests on
  an unproved invariant and a second writer at `world.rs:421`.
- FND-04: `permilleDecode (-1)` is `applied` in the model while the Rust `u16` decoder refuses it; the `0 <= v`
  hypothesis hides it.
- FND-02: no adapter op reaches `mul_pm` or `lerp` although conformance is `pass`.
- FND-06: `horizon_tick` has no behavioral theorem and the model diverges from Rust on a literal instant
  (`horizonTick <6,0> <5,60000> 100` is `some 0`, Rust returns `Err`); `tick-instant` is listed as a case but
  undriven; stale line hints.
