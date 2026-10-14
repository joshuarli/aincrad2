# Current D6 admission boundary

Audit subject: source at `lean` commit `167823698ba229ae91a6cab67e0d2c2ebe1285c0`.
The status report in that tree describes the integrated subject at `f3540193` and
retains its outcomes in `.work/evidence/`; coordinator-reported V2/V3 checks are
identified separately below. This note records a scope finding, not a passing
release dossier or a campaign-completion claim.

## Why D6 cannot pass on this source

The D6 acceptance row in `docs/CAMPAIGN-LEAN-VERIFICATION.md` requires a
`reference-v1` dossier from an actual nominated release and executable, then a
successful reproduction in another worktree. The profile's authoritative
contracts require mutation-detection evidence: the current contract corpus has
85 occurrences of that class across its contracts. The validator reads those
obligations from the retained contract set and rejects a nomination that omits
any required `(contract, class)` pair (`verification/adapter/src/dossier.rs`,
`validate_obligations`).

The same validator makes those obligations impossible to satisfy: `ReportKind`
returns `false` for `MutationDetection` in `supports`, and `validate_request`
unconditionally returns `mutation report handler not qualified` for a
mutation-detection command. It also rejects any requirement whose report kind
does not support its evidence class. Consequently, no valid full-profile D6
nomination exists at this source. A purported proof-only/minimal nomination
would omit authoritative obligations; relabeling those obligations as another
class or deleting them would falsify the profile evidence.

There are 55 exact formal review decisions in the retained decision evidence:
17 approved and 38 rejected. Those 38 rejected claims remain rejected. They
must not be removed, rewritten as accepted, or used to manufacture a passing
proof registry. A different review outcome would require the campaign's review
process and new evidence; it is not a D6 workaround.

The reproduced-dossier path has an additional necessary boundary: `reproduce`
verifies the original dossier first and returns immediately unless its original
policy decision is `Pass`; copying retained inputs and rerunning commands only
happens after that check (`verification/adapter/src/reproduce.rs`,
`reproduce`). Therefore an incomplete or policy-failing nomination cannot be
used as a reproduction probe.

## What was actually probed

Coordinator-run component checks on the normal frozen V2 unit are recorded as:

- `.work/evidence/closing-v2-proof-pipeline-positive.log`: the real Lean
  admission test accepted a reviewed statement and refused rebinding.
- `.work/evidence/closing-v2-proof-pipeline-negative.log`: the real Lean
  admission test rejected `sorry` and a custom axiom even though fresh kernel
  replay alone accepts them.
- `.work/evidence/closing-v2-policy-negative-tests.log`: two policy tests
  rejected rebinding and missing result evidence.

The source-validation and two current policy-negative checks were also reported
passing by the coordinator. These are component-boundary results. They do not
execute a valid public `/5` nomination, create a passing dossier, or qualify
D6.

There is no honest minimal public-CLI negative probe available without building
a complete, real nomination. A partial or synthetic request would fail an
earlier validation (missing retained inputs, contract census, exact case map,
or bindings), so it would not test the mutation-handler boundary. A fabricated
full request with placeholder evidence would be precisely the false nomination
this audit must avoid. The source guard and component tests are the narrowest
valid boundary evidence until an independently qualified mutation handler and
genuine full-profile evidence exist. No public D6 pass/fail CLI result is
claimed here.

This does not assert three failed attempts. The current block is established by
the source-level contract conflict and the fail-closed implementation; the
campaign's three-attempt rule remains applicable to future executable fixes,
not something to invent for this audit.

## Close map at the V4 handoff

The D6 source finding above remains pinned to `16782369`; do not read later
component tests as a public nomination or qualification. Root is at `ba58ae11`
with V4 evidence frozen from source `1412`. No report in this lane rebinds those
results to a future source.

Known current progress, with scope kept attached:

- Native causal source remains the one at `main` `d1c399a7`. Determinism passed
  at `f3540193`. The configured Native battle-health check at that source still
  fails `morale-cascade` and `narration-reads-well`. The baseline/candidate
  three-seed batch comparison is complete but exploratory; it does not isolate
  O1 effects. The consumer-graph result is from frozen `58665236` and is valid
  only for its identical manifest/lock inputs.
- V2 `verification-full` completed nonpassing (`.work/evidence/closing-v2-full.log`).
  Earlier partial counts in this note describe its progress only, not its final
  result. The separate 18-row full failure with executable-anchor `ENOENT` is
  from `f3540193`, not V2.
- V3 smoke failed on `body-parent-width-wraparound` in the 43-case anatomy
  trace (`.work/evidence/closing-v3-smoke.log`). V3 PostgreSQL drills recorded
  13 passing cases (`.work/evidence/closing-v3-drills.log`); this does not turn
  the distinct V2 drill failure into a pass. V2 driver exit 0 was followed by
  seal exit 2 for missing wrong-build scope, so V2 has no 13-case credit.
- V4 release corpus ran 117 and 113 cases successfully
  (`closing-v4-release-corpus.log`). Information had 46 passes and two observed,
  inconclusive divergences, so it is not an overall pass; all 256 small-state
  information cases passed. Runnable A39, A42 and A06–A11 captures are complete
  as developmental evidence only. R8 qualification is structurally unsupported
  by the current handler; all 50 matrix rows remain `not-run`.
- The current mutation run is still running across 29 required mutations in
  four groups. Some have passed;
  `swapped-tie-break` was uncredited because its clean prerequisite failed,
  and the released-projectile and repeated-eye runs exited 2 because empty
  collection reports were not encoded as required. The source writer owns that
  encoding fix. Three exact R6 operations remain missing. These results are
  not a qualified all-mutation run; see the group logs and
  `verification/reviews/current-mutation-failures.md`.
- P8's earlier whole-diff ultrareview is done and its P2 findings were fixed
  and reviewed. Scoped-review hashes are verified at source `1412` and
  `REVIEW` `69c8`.
- D6 remains structurally blocked by the source-pinned fail-closed mutation
  handler described above. The real-Lean positive and negative unit checks are
  component evidence only.

Ready work remains; do not mark it parked merely because it is unfinished.
After the empty-collection report fix, build the new CLI and rerun the two
affected mutations. Select any further checks by the changed components and
their risks; unchanged foundation and battle components retain their existing
pins rather than being rebound to a new freeze. Keep the already completed
18-row V2 results and runnable A06–A11, A39 and A42 captures scoped to their
recorded subjects. Do not mandate a full-profile rerun for a trace-event display
change. R8 qualification remains structurally unsupported by the current
handler, and no valid `/5` reproduction is possible until the D6 handler
contradiction is resolved; keep D6 parked, not passed.

P7 timing: one cold sample is valid; warm window 1 was discarded as busy and
window 2 was pre-busy. Window 3 is running after a ready pre-check. Do not claim
a timing result or budget until its paired readiness checks complete. Earlier
busy-host deferrals are not passes. Strict aggregate process-tree RSS is
unavailable; it remains an explicit unmeasured boundary. The campaign is not
complete.
