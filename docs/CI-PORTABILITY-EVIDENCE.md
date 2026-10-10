# Portability CI integration evidence

The bounded seven-day check is recorded separately in
[BOUNDED-PORTABILITY-EVIDENCE.md](BOUNDED-PORTABILITY-EVIDENCE.md).
The owner requested `make ci` before committing the portability integration,
retained the morale-cascade gate, and removed only the boss clear-rate gate.
World qualification and intentional rebalancing remain deferred until the
sibling Goose port is complete; see [ROADMAP.md](ROADMAP.md).

## Initial full gate

Source: `f0ff0e24e11519e2c23da016d9786b3f985e7d95`, isolated branch
`work/portability-ci-20261010`, pinned `nightly-2026-09-15` toolchain.
Command, from the isolated worktree:

```sh
PATH=/home/josh/.cargo/bin:$PATH CARGO_BUILD_JOBS=8 make ci
```

The transcript is retained locally as `.work/portability-ci.log` in the primary
checkout. This run exited nonzero; it is not qualification of the subsequent
combined source.

- Workspace all-feature test compilation passed (5m15s).
- Release tool builds passed (3m57s).
- Determinism passed (20m02.54s): world seeds 1, 2, 3, 42 and 1337, each run
  twice, and the selected battle scenario digests. This establishes repeatability,
  not world-clear or society qualification.
- Workspace tests failed: battlelab 183 passed, 23 failed; Worldlab 179 passed,
  two failed, one ignored. The other unit/doc targets completed without a failure.
  The workspace test stage took 1835.51s.
- Battle checks failed, including the then-active boss rate band, morale-cascade,
  wolves structural timeouts and the quick structural-limit suite.

## Qualification contract change

`boss-clears` and its unused rate bounds have been removed by owner decision
[D85](DECISIONS.md#d85--remove-the-boss-clear-rate-qualification-check).
Authored scenarios and diagnostic sweeps remain available. Boss roster integrity,
structural limits, invariants, determinism, recorder checks and tail mechanics
remain covered. All other outcome-rate thresholds remain unchanged.

Focused checks on the initial source plus removal patch passed:

```sh
cargo test --profile iteration-test -p a2-battlelab --bin battlelab tests::a_removed_or_unknown_check_suite_is_rejected -- --exact --nocapture
cargo test --profile iteration-test -p a2-battlelab --lib tests::boss_reference_company_matches_the_authored_minimum_raid -- --exact --nocapture
```

Each ran one test successfully; compile times were 43.10s and 65s, with native
test times 0.00s and 0.71s. These do not claim that the full gate passed.

## Integration status

The verified corrections are reintegrated into the primary checkout alongside
the release-artifact draft. A passing full CI result on the combined source is
required before claiming this gate complete.
The incoming outing-purpose change uses world save format 60 and legacy run
format 18; the release-artifact integration reserves run format 19.

## Verified corrections

The isolated source was reconciled to
`cd0f5037211990c5d4db5fe44bc7aabbe9210ad7` without losing the pending patches.
Corrections remain uncommitted; these results include those patches.

The battle engine counted living actors as standing even after permanent loss of
all their action sources. Wolf seeds 25 and 59 therefore ran to tick 6000.
Standing, eligible victory actions and recount invalidation now use permanent
source availability. Temporary control, cooldown and resource recovery do not
remove standing. Four regression cases distinguish permanent loss, multiple
sources, temporary impairment and an incapacitated actor's victory actions.
All 91 battle library tests passed in the isolated correction stage. Quick
`limits` passed; `wolves` passed with unchanged bounds: 72.3% wins, 11.8% party
member deaths, zero timeouts across 2,000 seeds (formerly 65 timeouts).
This intentionally changes affected fight states and hashes; it is a software
correction, not a content adjustment to fit a candidate implementation.

Several fixtures had stopped exercising their stated behavior. Repairs retain
the original observable assertions while selecting actual action-start events,
using the current snapshot header, distinguishing Gone from Crippled anatomy,
measuring stabilization within its finite window, and issuing controlled deeds
from legal subjective offers. A synthetic self-drain cannot establish harm by
a prior attacker; the fall-reward fixture now uses actual source-attributed
periodic harm. Technique privacy compares the same observer with and without a
briefing, avoiding unrelated participant differences. These changes correct
wrong test assumptions rather than lowering thresholds.

The semantic review omitted 29 stalking contracts and four worker grants.
Removing those additions in a disposable source copy reproduced all 2,081
previous reviewed digests exactly. The completed review covers 2,110 contracts
and 15,537 field subjects; 14 previous digests changed only through the added
worker grants. `battlelab audit --check --layer content` passed. The comprehensive
engine-backed work test and all eight game-life tests passed through the initial
CI's existing native sim artifact. Four negative reviews still reject stale
identity, changed effect evidence, invalid fixture references and missing rows.
No authored mechanics were changed by this review.

After these corrections, the isolated native battlelab library passed 205 tests
in 48.81s, with only `every_fast_check_suite_passes_on_the_shipped_packs`
excluded. That aggregate test still includes the deliberately retained failing
morale gate. This targeted result is explicitly not a passing CI run.

## Remaining gate

The unchanged `morale-cascade` workload produces 54.7% causally attributed routs
against its 60% minimum. In non-routing seed 4, the recorded leader death reduces
recruit morale from 69/70 to 14/15 through the authored ally-plus-leader loss;
those actors become Shaken and remain above their Broken threshold. No missing
loss receipt or application was found. The owner explicitly retained this gate.
The owner subsequently accepted the measured 54.7% result as an existing balance
failure for proceeding. The 60% gate remains unchanged and failing; this exception
does not turn the recorded CI result into a pass. Content/calibration tuning and
world qualification remain deferred until after the Goose port.

## Narration and reporting corrections

The real-fight quality corpus first failed on repeated temporary blindness and
recovery lines. Fresh wording now applies to repeated function changes, while
distinct permanent live-head/live-eye losses retain their receipts. Another case
contained 49 separate rescues by the same actor for the same patient: 46 of its
46 duplicate lines were rescue sentences. These were real, distinct successful
interventions after the authored safety window expired. They cannot be discarded
as duplicate events. Counted wording now tracks distinct receipts admitted by the
viewpoint, independently for each patient/rescuer pair, and retains every rescue's
evidence. First-rescue wording is unchanged. Transient narrative counts use `u32`
with checked conversions/addition, matching their recorded-event envelope.

This capability requires NARRATION16: a format-15 consumer could read the new
phrase but would leave stabilization count zero. Templates and authored count
thresholds retain their encodings; the version bump explicitly prevents that
unsupported old-consumer behavior. Preserved format-15 artifacts need their
preserved tools; they are not relabeled as new-format evidence.

The larger corpus then exposed a reporting membership error: planned Spawn
instructions were treated as actual fighters even when the fight ended before
those instructions ran. Narration membership now requires a Summoned receipt;
the detailed roster uses actual carryover and requires a setup definition and
statistics for every real participant. Initial fighters missing from an outcome
still cause an integrity failure. A legal late-Spawn regression first reproduced
the original panic and then passed, including exact retained actor/stat fields and
a missing-real-participant negative (0.63s).

The unchanged Worldlab real-fight quality corpus passed after these corrections
in 82.18s. Its repetition ceiling remains 100‰; the previously printed 150‰ and
139‰ figures were measured failures, not acceptance thresholds. No quality or
combat rate threshold was changed. Exact local logs are
`.work/ci-narration-unit.log`, `.work/ci-narration-quality.log` and
`.work/ci-narration-roster-fixed.log`.

After reintegration alongside the release-artifact draft, the primary checkout
passed the same focused late-summon roster test (one test, 0.64s; 1m29s build).
Its missing-initial-combatant negative still raises the required integrity panic.
The six release/archive tests also passed (1.64s; 2m46s build). Exact combined
source transcripts are `.work/release-m1/worldlab-roster-integrated-test.log`
and `.work/release-m1/worldlab-release-integrated-tests.log`. Full CI has not been
rerun: the retained morale gate's known failure remains unresolved.
