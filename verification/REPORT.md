# Verification status report

Status: **developmental; campaign open**. This checkpoint records the
integration at root `d929126a` on 2026-10-13. It is not a release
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
bounded-capture checks and 1/1 A42 cleanup recheck, but there is no actual
captured producer-authored production pair report yet. Commit `882f45ce` adds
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
passes, so no current Native defect is claimed. This direct diagnostic
is not a captured `/5` producer report, and A39 remains `not-run` for R8.

The proposed `/5` producer change is unmerged, and whole-producer approval is
withheld. The review reproduced a completed peer retaining numeric process-group
authority and later killing a controlled surrogate. Its narrow terminal
disarming fix is approved, but the first-signal identity gap remains; the group
anchor design requires a supported reaping-policy guard before implementation
and overall approval. The `/5` proof-credit fix's focused tests now pass per the
owner, but the change remains unmerged and under verification and independent
review. Separately, a current `/4` raw proof-credit flaw remains: a reproduced
negative returned `leanchecker` exit 0 while the `sorryAx`/custom-axiom audit
exited 1. These results do not promote any R8 row; the matrix register remains
`not-run`. A38 and A40 remain open.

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

The focused compiler-free consumer-graph check passed 1/1 against artifact
`f5f982e8d2da66ee`; see `.work/evidence/consumer-graph-native586.log`. Its
Cargo manifest/lock graph inputs are identical on the merged main. The merged
main changes 133 presentation-crate files and two Telling-content changes,
with no causal-crate, root-manifest, configuration or toolchain changes. The
narrow graph result retains its prior scope. Producer source and release inputs
did change, so the campaign's literal D7 baseline restriction is unmet by these
authorized upstream user-main changes, not by campaign-native simulation edits.

## Remaining qualification

The full `reference-v1` profile remains nonpassing. No closing release or
release-profile executable has been nominated, and there is no passing full
profile, completed dossier reproduction, current full workflow, current-main CI
or determinism result, PostgreSQL closing drill, battlelab check, or O1
three-seed comparison. No qualified performance, time, memory,
or binary-size baseline is established; **perf gate deferred: host busy**. The
coordinator's in-progress `make ci` run at root `58665236` (before the
presentation-main merge) has no overall result yet; its log is
`.work/evidence/native-closing-ci-58665236.log`. The captured run reports
`morale-cascade` at 54.7% against its threshold and three unresolved pronoun
findings in `narration-reads-well` for floor1-frenzy-boar, seeds 1–10 (phrase
247, variant 3). The battle-check stage reported 143.18 seconds as operational
duration, not a qualified performance measurement; its determinism stage
reproduced 3,630 fights. These are observations from that pre-merge run, not a
current-main CI result.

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
