# Verification status

The Lean qualification work is **paused and incomplete**. Aincrad2 development
continues with [deep simulation](DEEP-SIMULATION.md); completing the formal
campaign is not its prerequisite. Aincrad3 is also paused while Goose develops.

## What moved

The Rust campaign stopped on 2026-10-14. Aincrad3 imported the verification
package from Aincrad2 at
[`2d6b25b2`](https://github.com/joshuarli/aincrad2/tree/2d6b25b2a822e6fbb65bd97d1835b4faa8279429/verification),
then continued proof-toolchain and Goose adapter work. Aincrad2 retained the frozen verification tree through the documentation audit
(`47db304e`).

Aincrad2 retains its Rust adapter and Lean 4.34.1 package for local checks.
Aincrad3's successor package uses Lean 4.35.0 and adds Goose conformance
adapters. Its [import record](https://github.com/joshuarli/aincrad3/blob/6996757fe5f7c33a9891618d136b6ec108042ed9/evidence/lean-import-2d6b25b2.md)
and [toolchain migration](https://github.com/joshuarli/aincrad3/blob/6996757fe5f7c33a9891618d136b6ec108042ed9/evidence/lean-435-paranoid-20261017.md)
describe those scopes. The import made Aincrad3 the successor owner of the
formal package; this documentation cleanup does not resume or synchronize it.

## Retained evidence

[REPORT.md](../verification/REPORT.md) owns the dated outcomes and exact subjects.
The proof registry and evidence registers are inputs, not a completion checklist.

| Area | Recorded status |
|---|---|
| Lean model gate | 728 registered theorems in 59 modules, eight reader guards and fresh kernel replay; these are registered model theorems, not proof of the Rust engine. |
| Formal review | 17 approved, 38 rejected and seven older requirements not run. |
| Full reference profile | All 18 V2 rows finished nonpassing. |
| Contract and matrix qualification | Contract aggregate failed across 651 requirements; all 50 matrix requirements remained unqualified. |
| Mutations | Partial detections at pinned subjects; clean-baseline gaps and three missing detectors remain. |
| Public dossier | Blocked: the current adapter rejects mutation-report admission as unqualified. |
| Performance and resources | P7 repetitions, budgets and strict aggregate resource qualification were incomplete at the pause. |

These are historical results at their recorded pins. Later Rust behavior or content
changes require new evidence for affected claims. A successful model proof, compile
or bounded comparison does not qualify a release.

## If formal work resumes

Start from the [debt register](../verification/baselines/debt-register.md) and the
three boundary reviews:
[mutations](../verification/reviews/current-mutation-failures.md),
[matrix](../verification/reviews/current-matrix-boundaries.md) and
[public dossier](../verification/reviews/public-dossier-current-boundary.md).

1. Choose the implementation subject and the owning proof package explicitly;
   Aincrad2 and Aincrad3 have different code and toolchains.
2. Resolve the recorded conformance and review boundaries at that subject.
   The missing detector operations are `repeated-extraction`, `wrong-recipient`
   and `stale-attestation-reuse`.
3. Qualify mutation admission and the required matrix/dossier evidence before
   attempting a closing profile. Rerunning the current code cannot close these gaps.
4. Finish resource/performance evidence on a suitable host and update the report
   only for checks actually executed.

Use [verification operations](VERIFICATION-OPERATIONS.md),
[contracts](VERIFICATION-CONTRACTS.md) and
[trust boundaries](VERIFICATION-TRUST.md) for the Rust workflows.
The [original charter and handoff](https://github.com/joshuarli/aincrad2/blob/47db304edb7bd3a387dbec8060c2c0f31811df70/docs/CAMPAIGN-LEAN-VERIFICATION.md)
remain available in Git history.
