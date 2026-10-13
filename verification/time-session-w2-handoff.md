# Time session handoff

The Rust adapter contains a paused-only reference slice over the production
`GameSession` API. It admits same-instant `Pause(true)` inputs, advances them with
bounded work, checkpoints/restores, and compares the full available session
projection. The session driver is intentionally absent from the adapter's domain
dispatch table until a matching Lean oracle is usable. Its Lean operation module
remains unimported and unregistered because it did not compile.

## Verification

- `lake build Aincrad.Time.Session` passed independently.
- The named adapter unit test
  `ops::session::tests::paused_inputs_keep_projection_across_budget_partition_and_checkpoint_restore`
  passed.
- `contracts/time` and `extraction/time` passed their focused register checks.
- The aggregate `contracts check` and `coverage check` remain failing for unrelated
  existing domains and missing obligations. The time contract/register checks passed
  within those reports.
- `mutations check` recognizes `lost-pending-input-on-restore` but reports its
  detection record as `not-run`; no mutation run or Lean conformance was performed.

## Parked Lean oracle

The `lake env lean Aincrad/Oracle/Ops/Session.lean` invocation failed before
compilation with `unknown module prefix Aincrad`. It was treated as an environment
check, not a model compile attempt.

The three actual target builds were:

1. `lake build Aincrad.Oracle.Ops.Session` initially reported the reserved identifier
   `at`, missing `LE Nat` tuple instances, unsupported monadic binds in structure
   literals, a forward reference to `matchSchema`, and the wrong `step` arity.
2. The same target after those fixes reported `unexpected identifier; expected '}'` at
   `Ops/Session.lean:74`, `:115`, `:130`, and `:153`.
3. The same target after the next syntax repair reported exactly:

   ```text
   error: Aincrad/Oracle/Ops/Session.lean:117:101: unexpected identifier; expected '}'
   error: Aincrad/Oracle/Ops/Session.lean:135:64: unexpected identifier; expected '}'
   error: Aincrad/Oracle/Ops/Session.lean:157:78: unexpected identifier; expected '}'
   ```

No further Oracle target build was run after the three compile failures. The failed
module was moved out of the accepted library to
`verification/lean/parked/Session.lean`, outside the `Aincrad` package globs. Resume
work from that exact path. `Aincrad/Oracle/Ops.lean` does not import or register it, and
the parked source is not evidence of conformance.

## Remaining production boundaries

The passing Rust tests cover two players, a fixed fresh world, zero-time paused inputs,
and the checkpoint suffix for that same input sequence. They assert that the full world
snapshot bytes are unchanged through checkpoint restore and adapter reload. Unpause,
nonzero-time inputs, and advancing outside horizon zero without a pending pause are
explicitly unsupported. The tests do not compare an expected Lean state. Active external
controls, `TakeControl`/`RevokeControl`, plans or plan expiry, `Act` cutoffs and
supersession, standing/autonomous fallback, unpaused world advancement, populated slots
or queued turns, retained encounters, and session mutation-detection remain unverified.
The time-domain `TIM-12` model proves merged-list membership only; it does not prove
sortedness or drive a retained encounter.
