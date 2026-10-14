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

## Close map after the latest coordinator work

The V2 `verification-full` run at this audit is still active, not complete. Its
foundation stage completed 795 shards with zero mismatches; battle parent cases
completed 256, and the 32,000-case loss-plain group passed while loss-grouped
was still running. The retained log is `.work/evidence/closing-v2-full.log`.
Do not classify this partial output as either a full pass or full failure. A
separate 18-row `verification-full` failure with executable-anchor `ENOENT`
belongs to frozen source `f3540193`, not V2.

The V2 focused dossier test log (`closing-v2-focused-tests.log`) records 24
passes and one source-snapshot test failure. The later focused-check result must
be reported against its own source and log; the separately reported real-Lean
and policy tests above passed.

The V2 PostgreSQL drill attempt completed with exit 2 because the final
wrong-build diagnostic scope was missing. The server driver exited 0, but
sealing failed and the final logs were lost, so it earns no 13-case pass credit.
This is distinct from the earlier `f3540193` attempt, where TCP readiness failed
before cases ran. Readiness was subsequently working for V2; do not carry the
earlier readiness failure forward as V2's cause.

P8's earlier whole-diff ultrareview completed and its P2 findings were fixed and
reviewed. Two newer scoped reviews are independently complete; one corresponding
review hash remains to be checked. This is not a claim that those two scopes
replace the earlier whole-diff review.

The current Native determinism and configured battle-health checks at
`f3540193` completed. Determinism passed; battle health remains red on
`morale-cascade` and `narration-reads-well`. The compiler-free consumer-graph
check at frozen `58665236` passed against inputs identical to current main, so
it is valid for that narrow graph claim, not a current executable qualification.
The baseline/candidate three-seed batch and comparison completed but remain
exploratory and do not isolate O1 effects. The current D7 diff from `9427d2f6`
also includes authorized upstream presentation changes; report that exception
rather than claim the literal baseline diff is satisfied.

Still-required acceptance work, separate from the coordinator's V3 smoke,
two-mutant, drill, focused-test, and V2 full-profile attempts:

1. Resolve or explicitly park the nonpassing full-profile comparisons and
   finish `contracts check` and `coverage check`. The latest retained report
   has both aggregates failing; rejected formal decisions are not deletable
   bookkeeping.
2. Qualify the complete current-subject R6 set through the named detectors and
   obtain actual evidence for all 50 R8 rows. Two additional mutant results or
   a subset of captured release pairs do not satisfy those complete gates.
3. Obtain a successful current-subject `make verification-drills` run with the
   container removed and complete retained seal/log evidence, plus the
   missing-database negative case. V2's driver success did not survive the
   wrong-build sealing failure, so no drill pass is credited.
4. D6 remains parked at the mutation-handler boundary. Reproduction is
   inapplicable until a real `/5` nomination can pass policy; then it must run
   from a second worktree.
5. Resolve or explicitly park the D7 battle-health reds; retain the completed
   determinism result, narrow consumer-graph result, and documented
   upstream-diff exception.
6. Check the remaining scoped-review hash, then update `verification/REPORT.md`
   with V2/V3 outcomes, log paths, exact residuals, and each item's disposition.
   The earlier whole-diff P8 review and P1/P2 resolution are already complete.
   Fast-forwarding `main` is last.

The current `perf-gate-ready` check returned 0 at load 13.53/32, while the
coordinator's own builds and full workflow were active. A measurement window
may now be available, but no time-gate result or P7 budget is established here;
the coordinator will measure it. Earlier busy-host deferrals remain deferrals,
not passes. Strict process-tree RSS is still unmeasured. This campaign is not
complete.
