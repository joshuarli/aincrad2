# Verification status report

Status: **developmental; campaign open**. This checkpoint records the
integration rooted at `7086cc69` on 2026-10-13. It is not a release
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
leaving the public premises and definitions unchanged. The register has 55
formal-pass candidates. Sixteen exact model certificates are merged at root
`7086cc69`; 17 model claims are approved, with the new FND-08 whole-model
certificate pending exact export. The full
`make verification-check` passed on frozen source `7086cc69` at verification
subject `d16818c3`: all 204 build jobs completed, the audit found 728 registered
theorems in 59 modules and no axioms outside `[propext, Classical.choice,
Quot.sound]`, and `leanchecker --fresh` replayed Aincrad and every imported
module. The retained log is `.work/evidence/proof-gate-retention-728.log`.
This is a formal gate for that frozen source; it does not establish Native
conformance, profile qualification, or campaign completion. See
`reviews/formal-FND-08-retention-current.md` and
`reviews/formal-world-current.md` for their scopes and remaining limits.

## Source-scoped native observations

The exported review subject was successfully produced by the actual CLI
`8dac…`, from source `2f6045…`. The original 30 register rows with invalid
extra statuses have been repaired to require the needed evidence classes;
REL-02 remains `NotRun` for missing conformance. Export success does not pass
or promote the register. The generic CLI result is not used as provenance.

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
production pair report yet. Commit `882f45ce` adds one A39 pair definition
with two literal initialization records. Its producer is still in progress and
unreleased; these authored fixture references have not been executed. A38 and
A40 remain open. These results do not promote any R8 row; the matrix register
remains `not-run`.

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

## Remaining qualification

The full `reference-v1` profile remains nonpassing. No closing release or
release-profile executable has been nominated, and there is no passing full
profile, completed dossier reproduction, current full workflow, current CI or
determinism result, PostgreSQL closing drill, consumer-graph check, battlelab
check, or O1 three-seed comparison. No qualified performance, time, memory,
or binary-size baseline is established; **perf gate deferred: host busy**.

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
