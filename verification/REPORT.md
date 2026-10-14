# Verification status report

Status: **developmental; campaign open**. This checkpoint records the
integration at root `f3540193` on 2026-10-13. It is not a release
qualification, certification, or proof that Rust implements every modeled rule.

## Proof state

The frozen staged-admission gate at `2ddd85ad` passed all 204 build jobs and
fresh kernel replay of Aincrad and its imports. The audit found 722 registered
theorems in 59 modules and no axioms outside `[propext, Classical.choice,
Quot.sound]`; all eight guard files passed. Its retained log is
`.work/evidence/proof-gate-staged-admission-2ddd85ad.log`. Registering the
reviewed theorem bridge changed the audit count to 723 without changing the
covered source closure; the registration-only audit at `62ff6bc0` passed with
the same axiom result (`.work/evidence/proof-audit-723-62ff6bc0.log`).

The fresh FND-08 review approved five exact retention theorem additions while
leaving the public premises and definitions unchanged. All 55 exact review
decisions are committed: 17 approved and 38 rejected. The full
`make verification-check` passed on frozen source `7086cc69` at verification
subject `d16818c3`: all 204 build jobs completed, the audit found 728 registered
theorems in 59 modules and no axioms outside `[propext, Classical.choice,
Quot.sound]`, all eight guard files passed, and `leanchecker --fresh` replayed
Aincrad and every imported module. The retained log is
`.work/evidence/proof-gate-retention-728.log`.
This is a formal gate for that frozen source; it does not establish Native
conformance, profile qualification, or campaign completion. See
`reviews/formal-FND-08-retention-current.md` and
`reviews/formal-world-current.md` for their scopes and remaining limits.

A fresh-clone `make verification-check` at `23ba2a27` independently passed all
204 jobs, the 728-theorem/59-module audit with all eight guards, and fresh
kernel replay of Aincrad and every imported module. The retained log is
`.work/evidence/fresh-clone-proof-23ba2a27.log`. The targeted negative-gate
equivalent also rejected all ten proof fixtures for their intended reasons.
CLI `5a2017d2dcfbeb7df27938fd1c484f517eb5df85a9fc404abe0791d79a537953` and
fresh-clone oracle BLAKE3 digest
`d11187191261c86e20e9af3e0247259822ec5024b8d975581d9c40456360f25e` from
clone `23ba2a27` agreed on 11 valid sets and 107 invalid wire records. This
diagnostic is not the exact `make verification-negative` build-wrapper run; see
`.work/evidence/fresh-clone-negative-23ba2a27.log`.

The current-source `make verification-check` at root `f3540193` also passed:
all 204 jobs completed, the audit found 728 theorems in 59 modules with no
axioms outside the allowed set, all eight guards passed, and fresh kernel
replay covered Aincrad and every imported module. The retained log is
`.work/evidence/closing-proof-f3540193.log`. This remains a Lean proof gate,
not a Native conformance or profile qualification.

Current root `f3540193` includes copied-proof admission changes from root
`f76d3062`, requiring a mandatory audited proof registry and retained Lean
runtime from an immutable audited fresh pipeline. Copied-input pins were bound
at `fccfad96`; independent review `ecd1f64a` closed the source-scoped P2
finding. The reproduction and workflow consumers are integrated at current
root `f3540193` and scoped independent review `528d751c` found no P1/P2 in those
reviewed slices. The frozen CLI has bounded build and policy-probe evidence,
but end-to-end proof admission remains unqualified; source approval does not
close D6.

## Source-scoped native observations

The CLI used for these direct observations was built from adapter source
`2e2537b6` (BLAKE3
`5a2017d2dcfbeb7df27938fd1c484f517eb5df85a9fc404abe0791d79a537953`) and
engine source `2f0f5ea9353dce98c8a4c637e516f5896511e75e71958a02f5e8ef623a772f43`.
This producer identity predates the presentation-main merge; the diagnostic
consumed release/content from root `d929126a` and is not a current-main producer
qualification.
The focused subject-export CLI checks passed 4/4; the log is
`.work/evidence/subject-export-cli-current.log`. The actual exported subjects
and contracts report are retained in `.work/evidence/formal-decisions-current/`.
Their 62 review requirements report 17 pass, 38 fail for rejected decisions,
and seven not-run for older candidate reviews. The aggregate contracts check
is `fail` across 651 requirements. These statuses preserve the review results;
export success does not promote a contract. REL-02 conformance remains
`NotRun`.

The existing native matrix inputs were run against source `69db8ffb` with
adapter `56f946b2c0f9edb66cd55d19ebf832f4b047dd52a8b5d6dd6d0410a9bb225d86`,
engine source `2f0f5ea9353dce98c8a4c637e516f5896511e75e71958a02f5e8ef623a772f43`,
model `560`, and oracle
`6286ad64d98dda829634b70581c5de8246773bdae094728722715f115dc5bfa7`. Across
33 pair files, 66 cases, 386 steps and 29 reports, all reported cases passed.
Evidence is retained in
`.work/evidence/matrix-inputs-native69-model560/`. This is a bounded comparison
of those inputs, not a new generic matrix run or R8 qualification.

On that same native/oracle source pair, the fresh floor-to-truncation mutant
had a clean baseline with zero mismatches and nine expected semantic result
mismatches. Its detection and certificate are retained under
`.work/evidence/mutations-current-69db8ffb/`. Runtime mutation admission remains
off, so this does not qualify all R6 mutations. The new dead-actor/new-action
and refusal-message-leak mutants have source-only reviews and were not
executed. Of 32 required mutation operations, 29 are runnable; three remain
unsupported by an owning semantic detector.

The information diagnostic at native source `69db8ffb` reports 46 passes and
two observed divergences across 48 cases, against the selected oracle. The two
divergences remain observed findings, not passes. Results are in
`.work/evidence/info-current-69db8ffb/`; this diagnostic does not establish
wire2 trace evidence or full R8 qualification.

The corrected generic matrix producer (`86ad4dcc` plus `adcdd72c`) was approved
by independent review `9b0e2e93` and integrated at roots `859b447b` and
`7abe0273` for developmental use. Its evidence separates source/tree stability
from compiled provenance. The reviewed producer passed 11/11 peer checks, 2/2
bounded-capture checks and 1/1 A42 cleanup recheck. Commit `882f45ce` adds
one A39 pair definition
with two literal initialization records. A direct diagnostic used the
`d929126a` control release
`b39d679ba9fdd44b3e52688874572b46c898ec86f898d06b6fcac8060ca7399e`; the
extra-file case adds four bytes: ASCII `A39` followed by LF.
CLI `5a2017d2dcfbeb7df27938fd1c484f517eb5df85a9fc404abe0791d79a537953` and the
fresh-clone oracle above agree on both Init records: the control is applied and
the extra-file case is refused as `unexpected-payload`. Observations are
retained in `.work/evidence/a39-current/`; build evidence is in
`.work/evidence/a39-current-build-current-compiler.log`. An older cached
Cardinal check used a stale artifact missing a template; the matching compiler
passes, so no current Native defect is claimed. This direct diagnostic is
distinct from a later actual producer capture. At root `f3540193`, an actual
`/5` A39 pair report passed as `developmental-unqualified`; its record is
`.work/wt/closing/.work/evidence/matrix/A39/a39-release-init-extra-payload--a39-release-init-extra-payload-control.json`.
Six fresh-release ordinary pairs A06–A11 also passed as developmental
captures. The remaining 27 requested pairs are unsupported at the
battle-load boundary; the 33-pair attempt reuses the six immutable captures,
not semantic failures. None of these captures promotes R8 qualification.

The release-init ownership source, including the frozen shared group-lifecycle
source, is integrated across all five actual consumers at root `f3540193`:
shared helper changes `8b4fd91a`, `9882121c`,
`42ef6685`, `72612e59` and `7e211fae`; Peer `9cb1b1c3`; A42 `7a106775` and
`9abd3dc8`; reproduction `c526518b`; and workflow `6f9ca957`, `adf0f003` and
`ab55f48e`. Scoped independent reviews approved the helper, Peer and Main
shutdown scopes (`5b32dc41`: 13 helper, 6 Peer and 2 Main shutdown checks), the
A42 first-lost-wait/ordinary/sticky-joined-panic scope (`4a90c865`), and the
proof-admission/reproduction/workflow scope (`528d751c`: 14 local checks and
full-workflow terminal-guard checks covering zero dispatch on all 18 failed
rows while preserving normal failure continuation). No P1/P2 remains in these
reviewed slices; this is source approval, not current CLI or overall producer
qualification. The earlier 12-pass `e0` helper log remains valid for its
narrower tested snapshot.

The corrected helper has 13 ordinary focused checks passing; its real
auto-reap inner check is ignored in ordinary discovery but exercised by the
outer real-Bash inherited-`SIGCHLD` test. The implementation is Linux-only and
explicitly rejects macOS. The earlier Closed-state P2 is resolved by
`shutdown(&mut self)`, borrowed guard lifetimes, a retained `Closed` fence, and
an actual Rust E0502 negative check. These findings and controls do not establish
a safe `/5` initialization or producer execution. The source `/5` proof-credit
fix is merged and independently approved. Later executable-origin helper fixes
(`5890f379`, with precision documentation at `d00cec53`) passed 18 standalone
checks after the configured-Rust precondition was supplied; see
`.work/evidence/child-group-executing-origin-configured.log`. This remains a
bounded helper result, not complete producer execution. The earlier `/4`
raw-proof negative applies to that historical source and does not establish a
current-source flaw. These results do not
promote any R8 row; the matrix register remains `not-run`. A38 and A40 remain
open.

Six bounded reader tracks remain tied to their recorded subjects: Codex's 127
paired inputs do not compare every token-role class; Telling's 267 independent
buffers had zero differences after its frame-depth correction; Story had zero
mismatches across 151 finite cases; Narration covered 1,932 finite cases (the
earlier 1,620 are included); World passed 58 native/Lean body comparisons; and
BattlePack passed 1,343 paired controls, including 306 complete native
projections. These are separate bounded results, not a combined coverage total
or universal reader-parity claim. The World reader covers phases 1–3; native
phase-four runtime validation remains unmodeled. See the scoped
[Codex](reviews/codex-reader-routing-adversarial.md),
[Telling](reviews/telling-reader-adversarial.md),
[Story](reviews/story-reader-adversarial.md),
[Narration](reviews/narration-reader-adversarial.md),
[World](reviews/world-pack-reader-adversarial.md), and
[BattlePack](reviews/battle-pack-reader-adversarial.md) reviews.

Lean Release admission now uses the `PackBodies.WorldStage` witness to bind the
World bytes, limits, starting budget, decoded view and resulting budget, then
carries that same budget through Battle, Narration, Story, Codex and Telling.
The selected World graph check remains before later-body failures. This modeled
route and its scoped guards/review are integrated at `19a1c002` and
`2ddd85ad`. They establish neither native six-pack budget conformance nor
native World phase-four validation or full release refinement. Runtime
mutation admission is a separate boundary and remains disabled. See the
[reader seams](reviews/release-reader-seams.md),
[adversarial route review](reviews/release-reader-routing-adversarial.md), and
[current formal release review](reviews/formal-release-current.md).

Presentation main remains `d1c399a7`; it changes producer/release identity,
while the current root's Native crate sources, manifests and lockfile,
configuration, toolchain, tools and numeric envelope are identical to that
main. Native causal source
`2f0f5ea9353dce98c8a4c637e516f5896511e75e71958a02f5e8ef623a772f43` is
unchanged. The focused compiler-free consumer-graph check passed 1/1 against
artifact `f5f982e8d2da66ee`; see
`.work/evidence/consumer-graph-native586.log`. Its manifest/lock graph inputs
are identical on current main, but that narrow test does not qualify the current
release executable. Producer/release identity still differs from the earlier
baseline because of authorized presentation-main changes; the literal D7
baseline restriction is therefore unmet by upstream main changes, not by
campaign-native simulation edits.

## Remaining qualification

No passing full `reference-v1` profile is established. No closing release or
release-profile executable has been nominated, and there is no completed
successful full profile, dossier reproduction, current-main CI or determinism
result, or successful closing drill. A `/5` capture exists but is
developmental-unqualified. The three-seed O1 candidate/baseline experiment
completed, but is exploratory and does not establish a sole O1 effect. No
qualified performance, time, memory, or binary-size baseline is established;
**perf gate deferred: host busy**. The sole
captured Native `make ci` run used frozen check `58665236` before the
presentation-main merge and ended in failure; session `43028` was reaped. Its
log is `.work/evidence/native-closing-ci-58665236.log`. Battle checks failed
`morale-cascade` at 54.7% rout rate and `narration-reads-well` with three
unresolved pronoun findings for floor1-frenzy-boar, seeds 1–10 (phrase 247,
variant 3). Target `a2-battlelab --lib` had 218 pass / 1 fail in
`every_fast_check_suite_passes_on_the_shipped_packs` (the morale-cascade
failure); `a2-worldlab --lib` had 368 pass / 1 fail / 2 ignored in
`the_life_the_monument_and_the_sheet_name_the_one_cause_of_a_death` (the corpus
lacked a qualifying death); and `a2-worldlab --bin worldlab` had 218 pass / 1
fail / 3 ignored in
`allocation_measurement_preserves_hash_and_excludes_persistence`.
There, deallocations were 2,134,030 versus 2,134,027, with other counters
equal. Determinism passed for five seeds (the battle stage reproduced
3,630 fights), and layout passed all 18 checks. Battle-check duration was
143.18 seconds operationally, not a qualified performance measurement. There
was no rerun against current Native source at root `f3540193`; this result is
not current-main CI qualification.

At root `f3540193`, `make verification-check` passed (above), while the actual
18-row `make verification-full` run exited 2. Proof and negative groups passed.
The reference group failed on four nonpassing rows: an anatomy-init mismatch
between the model's dangling-parent result and Native's unrepresentable-parent
ID result, plus three matched time cases failing decision-guard integrity.
Foundation and battle were not run because the standard adapter executable
path did not identify the current executable. Information checks ran before
settlement: the small case passed and the overall group was inconclusive.
Release and session lacked an accepted shipped subject and evidence root. After
settlement failed, choice/privacy, observation traces, content, extraction,
contracts, coverage, matrix, and mutation groups were fenced. The run ended
with group-anchor `ENOENT` and settlement reported child supervision
terminally unavailable. The executable-path replacement/removal cause remains
under investigation; these actual reference findings are not erased by that
workflow issue, and the run is not a passing full workflow. The retained log
is `.work/evidence/closing-full-f3540193.log`.

The frozen-source Cargo CLI build completed and reported BLAKE3 digest
`c133a189470da3c7121beb6daa2056f26dfa0d57a15bf1abc5e04a02049f4815`;
the matching Native RELEASE worldlab/Cardinal build also completed. Their logs
are `.work/evidence/closing-cli-build.log` and
`.work/evidence/closing-native-build-f3540193.log`. A normal-policy probe
exited 0, an anchor invocation with extra arguments exited 2, and the real
Bash inherited-`SIGCHLD` workflow exited 2 with policy-probe `ECHILD` before
dispatch (`.work/evidence/closing-sigchld-refusal.log`). These bounded results
do not establish a completed full workflow or a persistent current executable.

The first direct smoke invocation agreed on 11 valid sets and 107 invalid
records, with zero mismatches across 31 comparisons. The corrected-environment
retry exited 2 because seven `include_bytes!` compile inputs were absent from
the mutation clone; it did not produce a combined smoke result and credited no
mutation detections. The log is
`.work/evidence/closing-direct-smoke-retry.log`; mutation input-roster fixes
are in progress.

Contracts and coverage remain failing at 651 and 11 requirements respectively
(`.work/evidence/closing-contracts.log` and
`.work/evidence/closing-coverage.log`). The default mutation-register path
still fails on a legacy record; an isolated register attempt failed 32
requirements with missing detection records
(`.work/evidence/closing-mutation-register-isolated.log`). The retained normal
test-profile build is red. Test-only `BufRead`/`BufReader` fixes, including
`c6c98f58`, have not yet been verified by a passing current root build; a
separate focused mutation compile passed one check but is not equivalent to the
combined pipeline. A current CLI test and gate rerun remain pending. The
Native iteration server/Cardinal build passed, but the actual closing-drills
run exited 1 with no cases: TCP migration reset, followed by scratch cleanup
permission denial. The drill log is `.work/evidence/closing-drills-f3540193.log`;
a missing-database driver negative test exited 1 as expected, in
`.work/evidence/closing-drills-missing-db.log`. The cleanup permission issue
was repaired for the owned scratch data; the TCP readiness issue remains under
workflow-owner investigation. Current Native determinism is running after its
release build completed; no determinism result is yet available.

Source validation also found that the real dossier obligations require
mutation-detection evidence while the relevant handler remains unqualified.
There is therefore no legitimate minimal `/5` nomination or reproducible Pass
dossier at this point. The proof-admission plan is a source diagnostic, not a
gate result. Later helper, mutation-input-roster, workflow, and PostgreSQL
readiness source fixes are also pending a coupled `closing-v2` run; none of the
`f3540193` evidence qualifies those later sources.

An actual unmodified baseline run for root `9427d2f6` is complete. Its release
worldlab/Cardinal build passed in 18m29 operationally (not a performance result).
The retained release ID is
`6ad465fe66b10d2dc50eedfeb70b8891b224fa3823e0f4fffee0579fb626d1a4`; semantic
identity is
`941c96f9151a0b17f18485dc014c68410609e67bf8e1d348f03d16adcc3d9e67`. The
baseline batch exited 0 with 200 players, three floors, a 60-day cap and seeds
1, 2 and 42: seed 1 stalled on day 60; seed 2 cleared the floor with boss 3 on
day 46; seed 42 stalled on day 60. Build and batch evidence is in
`.work/evidence/o1-baseline-9427d2f6/release-build.log` and
`.work/evidence/o1-baseline-9427d2f6/batch.log`. Full run files remain under
`batch/`, including `metrics.json` and each seed's `meta.json`; metrics-only
mode skipped rendering, not storage. The requested three-seed candidate
experiment and baseline comparison completed. The candidate RELEASE
worldlab/Cardinal build and three-seed batch also completed at root `f3540193`;
candidate release ID is
`b2776da1a72b31b426b94133ed4cc86044e3eb0ec1f0a04f565907f6534ea172`. Seeds 1
and 42 stalled on day 60; seed 2 cleared the floor with boss 3 on day 59. The
baseline comparison exited 0, but its pilot intervals do not establish power
and seed noise remains unmeasured. Upstream causal changes are included, so
the observed differences cannot be attributed solely to O1. This is exploratory
evidence, not an O1 performance or release qualification. The exact batch
executables are retained at
`.work/evidence/o1-baseline-9427d2f6/worldlab` and
`.work/evidence/o1-candidate-f3540193/worldlab`; the later current-source
determinism build produced a byte-different default worldlab binary, so its
artifact must not be conflated with the candidate batch executable. Comparison
output is in `.work/evidence/o1-candidate-f3540193/compare.log`.

Historical reader, workflow, dossier, and server observations remain scoped to
their recorded subjects and are not promoted to current-main qualification.
The release extraction audit is inconclusive where source and reader
observations are absent. The modeled six-pack budget route has no qualified
native conformance result. Runtime mutation admission remains disabled, and the
current-subject R6 qualification is open. The campaign's remaining work and acceptance rules
are in [the campaign charter](../docs/CAMPAIGN-LEAN-VERIFICATION.md) and the
[debt register](baselines/debt-register.md).

This checkpoint is a set of bounded proofs, reviews and source-scoped native
observations. It does not meet the campaign's profile, subject, reproduction,
or close acceptance criteria.
