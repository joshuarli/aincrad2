# Verification status report

Status: **developmental; campaign open**. This report describes the current
integration at `69db8ffb` on 2026-10-13. It is not a release qualification,
certification,
or proof that the Rust simulation implements every modeled rule.

## What the current evidence establishes

The recorded proof gate at `56073800` passed with 722 registered theorems in 59
modules, zero axioms outside `[propext, Classical.choice, Quot.sound]`, all
eight then-current reader/routing guard files, and fresh kernel replay. The
retained output is `.work/evidence/proof-gate-six-readers-56073800.log`. This is
evidence for that frozen Lean closure and its axiom policy, not a conformance
run on the current integration or proof of Rust refinement.

Historical R6 records show developmental detections for all 24 canonical
mutations across two pinned subjects, not one complete current-subject run. The
release-corpus admission finding is closed: release-corpus schema `/3` records
bind the inspected materialized release, and the independent review rechecked
source, recipe, oracle and alternate-valid-release controls. This was an admission
recheck, not a fresh mutation execution. Runtime mutation report admission
remains globally disabled pending stable fresh mutant artifacts. Older
`a2-verification-mutation-detection/2` records are rejected; see
[mutation-run-results.md](mutation-run-results.md) and the [independent
recheck](reviews/evidence-admission-recheck.md).
Evidence-admission findings R6/R7 were closed by review `b6c68ada`, integrated at
root `11781d86`; this does not close the campaign's R6 mutation qualification.
That qualification remains open. The earlier admission concern was omitted
nominal trace steps and initialization. Strict conformance `/2` with an explicit
shared initialization record is integrated at `d584`/`a8`, and the full-prefix
input random chain is integrated at root `4d581`. The focused mutation,
reproduction and trace tests are retained at frozen `b552614f`; they predate this
integration, and two ignored reproduction witnesses were not rerun. Runtime
mutation admission remains disabled pending fresh, subject-bound mutant
artifacts. The dossier handler explicitly rejects mutation-report admission as
unqualified (`adapter/src/dossier.rs:696`). Ignored-IPC
preparation (`c5`/`5cdf`/`a0`) is integrated. One
harness-only real-IPC witness frozen at `1c3c0076` passed: the CLI exited 0, the
mutant self-test failed with 101 while the clean test exited 0, a capsule `/2` was
exported and read, the source input digest was unchanged, and the owned stage was
removed. The witness scope is `harness-mutation-only` and `policy_qualified=false`;
it is not full D6, reproduction, closing, or current-main qualification.

Thirteen narrow native server and hybrid recovery records passed twice against
the development server/release subject at `984f2d77`. They do not qualify the
closing executable, the complete R8 controls, alternate implementations, or a
closing dossier. The case distinctions and the explicitly unestablished claims
are described in [VERIFICATION-OPERATIONS](../docs/VERIFICATION-OPERATIONS.md)
and the durability contract entries.

## Open evidence

The full `reference-v1` profile is nonpassing. Registered contracts keep evidence
classes separate; proof, review, implementation, extraction and scenario evidence
remain incomplete across the profile. No blanket approval is inferred from
review documents or theorem registration. The release extraction audit is
explicitly inconclusive where source and reader observations are absent
([extraction-audit-findings.md](extraction-audit-findings.md)).

The typed matrix pair writer is available, and the structural contrast correction
passed its integrated checks. The writer cannot attest that caller-supplied
observations came from the named execution. All 50 R8 rows therefore remain
`not-run` in the current evidence record; historical narrow observations for A42
and A44 still lack the required
case/control/detector binding ([matrix-evidence.json](corpus/matrix-evidence.json),
[matrix review](reviews/matrix-runner-adversarial.md)).

Paired A38/A42 inputs with labels `1632` are integrated. The A42 actual producer
`478` and fix `11c093cb` are integrated; independent review closed four original
findings and confirmed five guards. Review `2c9` records 12 owner-focused tests.
A42 is dispatched by `adapter/main.rs` at `96afca76`; wrapper `dc9` review is
closed. Root central checks at `1c3c0076` passed producer (12), request (4),
mutation (21), and wire (2). Additional central checks passed workflow (7),
native matrix (29), standalone matrix (23), and wire (2). No PostgreSQL run, nomination or
run metadata is claimed.

Four A11/A12/A17 pair definitions (`928`) are integrated at `50d`; the cached A12
both-dead comparison is historical only, not current-main conformance. D128 now
cancels all startup/released due-now work and resets clocks on actor removal, while
launched projectiles survive; the stale `FS.removeFromFight` model is being repaired
in `battle_hardening`. A13 checks partition structure only. A18-F17 is integrated
for one 12-to-3 ward-tick leaf pair. Adapter/old CLI
`0b` and oracle `09f` agree on two cases total, with nine steps per case: an active
12-tick ward hits protector actor 2/part 0 (arm), and an expired 3-tick ward hits
original actor 1/part 1 (head). No anatomy count changes. These are developmental
checks; all 50 R8 rows remain `not-run`.

Typed source-snapshot retention is now integrated in dossier `/4`. It preserves
the one exact in-tree presentation alias; ordinary inputs, including releases and
executables, still reject links. The actual caller now preflights archive
containment before writes; the helper-only fix did not cover the caller. The
caller fix `9bfe` is integrated at `93b3c90e`. The final independent review
exercised four owner-caller regressions plus additional
independent probes. It confirmed containment, alias, equality, ordinary/release,
root-copy and reproduction preflight, as well as source-copy and parity guards;
sibling controls preserve bytes and stop on later census/read/pin errors. These
checks do not validate semantic parity or establish engine execution, a qualified
reproduction, or export approval. Mutation plan `/2` and certificate staging `/3`
are prepared, but runtime mutation admission remains globally disabled pending
stable fresh mutant artifacts.
Archive-fixture migration is integrated; independent review `ae0` closed seven
checks.

Six bounded reader tracks now have distinct limits: Codex's 127 paired inputs do
not compare every token-role class; Telling's 267 independent buffers had zero
differences after its frame-depth correction; Story review found zero mismatches
across 151 finite cases; Narration covered 1,932 finite cases (the earlier 1,620
are included, not additive); World passed 58 native/Lean comparisons; and
BattlePack passed 1,343 paired controls, including 306 complete native
projections. These counts come from distinct retained tracks and are not a
combined coverage total. World routing review reproduced the earlier refusal-order
failure and checked its correction; Battle routing review checked the complete
body path and its refusal behavior. The Battle full-body route implementation
`f0b70b52` and independent reviews `c1b9696d`/`78cae012` are integrated at root
`5e15722a`/`2dcaf14e`; its eight approved closure replacements are registered
separately at `9d6b9f76`. The World Release route implementation `67fc4a23` and
independent review `71ca676e` are integrated at root `c05ecf39`/`bc395e3a`; its
seven approved closure replacements are registered separately at `56073800`.
The proof gate above records the combined routing state. None of these bounded
checks establishes universal reader parity or full extraction.

The separate cumulative six-pack budget module and guards are integrated at
`61f8ecab`/`91a1da48`/`3e4e87db`; its public `Views`, `Views.budget`, and `read`
expose the six decoded projections and accumulated budget. Release admission does
not use that module yet. The next integration must decode World once, preserve its
selected graph refusal before later-body errors, and carry its successful budget
through the remaining five readers. REL-04/R-F16 and the shared six-pack budget
claim therefore remain open. The Codex diagnostic and the 127 inputs are not a
substitute for that admission path.

Shared producer `362` is integrated at `9c43c64a` with breaking typed-reference
`a2-mutation-certificates/2`; `DetectionRecord/3` is unchanged. Original R3/R4/R5
findings are closed, including actual SIGTERM/full-summary refusal and no outside
alias write. Runtime admission remains disabled. Independent archive-fixture
review `ae0` closed seven checks.

At `1c3c0076`, root central checks also passed mutation (21) and wire (2). The
additional workflow (7), native matrix (29), standalone matrix (23), and wire (2)
checks are bounded and distinct. The full session oracle, fine-input sorting proof
and entrywise transfer-balance proof remain parked after three failed
approaches; the session handoff records
its supported slice and gaps ([time-session-w2-handoff.md](time-session-w2-handoff.md)).

The evidence-admission review closed the release-corpus R1 finding after the
actual materialized release identity was added to the subject and independently
rechecked. This closes that admission defect only; it supplies no fresh mutant
execution and no full-profile mutation credit
([evidence-admission-recheck.md](reviews/evidence-admission-recheck.md)).

The held-out test asserts the exact case roster, and the native choice-privacy
path asserts admission requirements ([held-out test](adapter/tests/heldout_session.rs),
[choice-privacy adapter](adapter/src/ops/choice_privacy.rs)). The matrix
structural-contrast false pass is fixed and independently rechecked. These
verification changes do not add crate changes relative to user `main` at
`c3940348`; production changes already present on that main are not campaign-only
X6/O1 changes. Relative to `9427d2f6`, that user main has 64 changed crate files
(1,083 insertions and 206 deletions); this is not a campaign-only diff. Its
root `Cargo.toml` change is also user-main state: its comment changed from
`Adding anything here for base/content/protocol/sim needs a DECISIONS.md entry.`
to `Keep dependencies for base/content/protocol/sim deliberate; additions require
explicit review.` `Cargo.lock` is unchanged. The P8 comparison against
`9427d2f6`, determinism, and other D7 gates remain unverified. The ER script fix
passed six central checks and seven independent probes; these are integrated at
`984a`. Workflow corrections `a7`/`b0`/`e2`/`850` are integrated at `1c3c0076`;
independent reviews `499`/`994` closed all WF1–WF8 focused findings. Central
workflow CLI checks passed 29 tests. This is not a full workflow run or profile
qualification. No current native CLI/full-workflow qualification result or
release nomination is recorded at `69db8ffb`.

## Closing work still required

An additional source-scoped diagnostic at frozen `69db8ffb` rebuilt the adapter
against user main `c3940348`. Its actual executable digest is
`56f946b2c0f9edb66cd55d19ebf832f4b047dd52a8b5d6dd6d0410a9bb225d86`,
with engine semantics source
`2f0f5ea9353dce98c8a4c637e516f5896511e75e71958a02f5e8ef623a772f43`;
the selected oracle digest is
`6286ad64d98dda829634b70581c5de8246773bdae094728722715f115dc5bfa7`.
The authored information run exited 0 with 46 passing cases and two explicitly
observed divergences, not 48 passing conformance claims. Its report and output
are retained under `.work/evidence/info-current-69db8ffb/`. This separate v1
policy runner does not supply wire2 trace evidence or full R8 row qualification.
The same adapter's register checks retained 537 contract requirements with
aggregate `fail`, 11 coverage requirements with aggregate `fail`, and all 50
matrix requirements `not-run` under `.work/evidence/registers-current-69db8ffb/`.
The mutation-register check rejected a legacy record lacking its required schema;
that refusal is not fresh semantic mutation detection.

The frozen adapter is 35,571,784 bytes. Its corpus has 162 regular files totaling
1,544,495 bytes, with no symlinks. No baseline size comparison or process-tree
peak-memory gate is established by these static measurements. The time gate is
deferred: `perf gate deferred: host busy`.

The campaign has not nominated a closing release and release-profile executable,
produced a passing full profile with all matrix controls, or run the closing
workflow. Still required are full CI and determinism checks, PostgreSQL closing
drills, the requested three-seed release/build comparison and O1 checks, a fresh
proof rebuild from pinned source in a clean clone, independent dossier
reproduction, and the final ultrareview. Loop performance, memory and binary-size
gates are unmeasured or unmet; proposed budgets remain unset
([loop-cost/README.md](loop-cost/README.md)).

The campaign records a failing worldlab death-cause fixture on the newest main;
it was preserved and not rerun. Older deep-simulation baseline failures in the
campaign handoff are not asserted here as current-main results.

Therefore the present result is a useful developmental specification and a set
of bounded observations, with material scope gaps still visible. It does not
meet the campaign's profile, subject, reproduction or close acceptance criteria.
