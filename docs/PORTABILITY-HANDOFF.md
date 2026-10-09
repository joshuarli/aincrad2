# Rust simplification before the Goose port: shutdown handoff

Paused at the owner's request on 2026-10-09. Campaign work was wound down and
committed in `8cf00dd537e6d5d32949fcee08af085eb4dc5c2a`. No production
simplification patch has been applied. The temporary compilation measurement
comment was removed and its original file hash verified before this handoff.

## Objective and constraints

Implement useful numeric-domain and KDL simplifications in Rust, then the two
confirmed semantic simplifications below, and leave a tested reference commit
with a compact `docs/PORTABILITY.md`. Do not start the Goose port, replace
MiniJinja/serde/postcard/BLAKE3, add dependencies, run formatters, push, or resume
campaign qualification. Preserve supported exact state, decisions, events,
rounding, RNG constants/tags/draw order, subjective views, historical ID slots,
and replay/checkpoint behavior. Document every intentional accepted-domain/API
change. Arbitrary mathematical domains may be reduced only with enforced,
useful game domains and caller proofs; retain genuine local wide calculations.

## Durable local artifacts

All preparation is in `.work/portability-20261009/` (ignored, retained locally):

- `baseline.json`: clean source commit/branch, 541 source SHA256 hashes,
  toolchain/host, profile/cache and frozen native reference provenance.
- `baseline-tools/`: retained baseline Worldlab, Battlelab and Cardinal binaries.
- `numeric-audit.md` / `.json`: operation inventory and 451 multiply/divide
  expressions, with proven families and remaining composition gaps.
- `kdl-audit.md` / `.json`: parser/caller inventory and 1,078-file KDL corpus.
- `kdl-prepared.patch` and `kdl-staging/{original,modified}`: private KDL proposal.
  Regenerate the patch from snapshots before applying: modified snapshots contain
  two later small changes absent from the patch (plus-prefixed numeric tests and
  removal of a redundant calibration rate alias). Eleven added tests are unrun.
- `boundary-tests.patch`, `boundary-implementation.patch`,
  `boundary-complete.patch`, `boundary-proposed/`, `boundary-verification.md`:
  private tests-first HTML-policy and battle-routing proposals. Added tests unrun.
- Baseline logs, `baseline-tests.json`, `baseline-battle-checks.json`,
  `baseline-digests.txt`, and `baseline-history.html`: executed reference evidence.

## Baseline evidence actually completed

The rebuilt Worldlab SHA256 is
`67c1773e54ad2172fe1b2dd0a22170988a69140c572c694faad93ac1ce4ed575`, identical
to the retained producer of native seeds 1, 2 and 42 at 200 players/three floors.
Their complete existing runs, source, packs, inputs, final/floor/checkpoint state
and verification evidence remain under
`.work/rebased-qualification-20261008/native-stale-aim-current-200-3/`.
This is reused evidence, not a new simulation or a completed campaign gate.

Baseline checks passed: fixed arithmetic (7), parser including repository corpus
(9), sheet templates (3), explanation templates (3), borrowed/owned views (6),
external rejection/replay (1), fight by hand (1), pending-fight replay (1), retry
scheduling (1), run storage/checkpoints (8), and report assets (8). The slow
native/owned controller equivalence test passed in about 101 seconds.
Battle snapshot resume, view isolation, scenario equivalence and recorder
equivalence also passed. Full seed-1 battle digests and a full retained seed-1
history HTML render were captured. No full CI claim is made.

Builds used the original `.work/root-integration-target`, profiles `iteration`
and `iteration-test`; iteration already has LTO disabled. Initial tool rebuild
was 18.76 seconds. Test preparation and execution were measured separately in
retained logs. `measure-builds.py baseline` completed the leaf comment edit and
restore builds, then was stopped during the shared-base measurement for shutdown.
Its aggregate JSON was never written; do not report a complete before/after
comparison. Source was restored exactly. Re-run paired measurements after work
resumes, with no concurrent source writers or competing Cargo builds.
Rust tools require `PATH=/home/josh/.cargo/bin:$PATH` in this shell.

## Implementation decisions to carry forward

1. **KDL:** use signed `Integer(i64)` plus an explicit upper unsigned `u64`
   variant/accessor for real scenario seeds and exercise budgets. Never turn a
   present upper unsigned number into an optional default. Narrow
   `NumericDeclared.value` to `i64`, remove widening adapters, preserve Unicode,
   CRLF, token spans and mutable AST edits. Check story time arithmetic and use
   checked i64 sweep advancement where overflow means passing the endpoint.
   AST representation is not a serialized pack layout. Review the proposal's
   malformed story-time error change and document it.
2. **Fixed arithmetic:** do not remove the general wide fallback yet. Every
   unresolved production caller needs a concrete proof or genuine local exact
   calculation first. Curve needs shared constructor/custom-deserialization
   validation of `dy * (span - 1)`, length and ordering. Preserve unused serialized
   padding and valid pack bytes. Update Cardinal curve diagnostics and docs.
   Extreme flat curves and endpoint clamping must remain legal.
3. **Real wide calculations:** Gini at 10,000 lawful u32 wallets needs a dedicated
   wide calculation. Do not narrow wallets, seed/state, lifetime ledgers, time,
   or counters. Infection can preserve its single floor and existing probability
   cap using an exact certainty threshold before multiplication. Further numeric
   audit identified relief scaling, battle utility stages, crime notice, caused
   strain and resting recovery as potential legitimate wide products; inspect
   their full contracts before deleting the helper fallback. No arbitrary balance
   ceilings or generic replacement framework.
4. **Two semantic changes:** share strict HTML environment and five-character
   streaming escape policy through existing battle-text sheet presentation APIs;
   preserve scalar templates and plain explanation spans. Remove private
   `Chosen.asked`, routing queues and first waiting request by `view.me.id`.
   Preserve optimized battle run/pause interfaces and frozen native perception.
5. **Docs:** `docs/STRUCTURE.md` incorrectly lists world pack format 50; actual
   code is 51. Correct this with relevant documentation. Decide version handling
   from actual contract/layout changes, not a gratuitous bump.

## Resume order

Confirm clean source and unchanged private artifacts. Finish numeric proofs and
review staged patches. Apply tests first, reproduce the direct-choose routing
failure, then implement coherent components. Coordinate Cardinal ownership with
Curve diagnostics. Run focused compiler/tests using retained artifacts, compare
pack bytes/fingerprints, full fight state/logs, HTML bytes and complete native
state/replay hashes against the baseline. Finish paired build/execution timings,
write the compact portability reference and commit verified components. Keep
preexisting gate failures separate; do not claim full CI without running it.
