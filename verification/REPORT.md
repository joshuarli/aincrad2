# Verification status report

Status: **developmental; campaign paused 2026-10-14**. This report records the integration
at root `f3540193` and the follow-up verification freeze at detached source
`74736578` from root `977520b7`, and the V4 verification freeze at
`1412cf48`, followed by the immutable V5 source root `9364c9d9` on 2026-10-14.
It is not a release
qualification, certification, or proof that Rust implements every modeled rule.

The committed report and review files preserve the outcomes and their scopes.
Paths under `.work/` identify disposable diagnostics and build artifacts, not
inputs required to resume. Rebuild missing artifacts from the committed source
and corpus; do not promote a summary or a missing receipt into qualified evidence.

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

The frozen f354-source `make verification-check` also passed:
all 204 jobs completed, the audit found 728 theorems in 59 modules with no
axioms outside the allowed set, all eight guards passed, and fresh kernel
replay covered Aincrad and every imported module. The retained log is
`.work/evidence/closing-proof-f3540193.log`. This remains a Lean proof gate,
not a Native conformance or profile qualification.

The historical f354 integration included copied-proof admission changes from root
`f76d3062`, requiring a mandatory audited proof registry and retained Lean
runtime from an immutable audited fresh pipeline. Copied-input pins were bound
at `fccfad96`; independent review `ecd1f64a` closed the source-scoped P2
finding. The reproduction and workflow consumers were integrated at that
freeze, and scoped independent review `528d751c` found no P1/P2 in those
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
off, so this does not qualify all R6 mutations. A later v3 isolated
dead-actor/new-action detector run passed, but it used a clean detector B3
source and engine semantics different from the normal Native build; it is not
normal-Native qualification. The v3 refusal attempt failed before mutation
detection because its scenario-register expectation was incomplete. The
V4 roster now has four actual isolated batches running over 29 exact-runnable
IDs; the three remaining exact-ID gaps were refused by the CLI and receive no
detection credit. See the v3/v4 follow-ups below for exact subjects and limits.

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
battle-load boundary (classification reviewed in `33b0315a`); the 33-pair
attempt reuses the six immutable captures, not semantic failures. None of
these captures promotes R8 qualification.

The release-init ownership source, including the frozen shared group-lifecycle
source, was integrated across all five actual consumers at historical root
`f3540193`:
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
[Codex](reviews/codex-reader-adversarial.md),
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
while the V4 Native crate sources, manifests and lockfile,
configuration, toolchain, tools and numeric envelope are identical to that
main. Native causal source
`2f0f5ea9353dce98c8a4c637e516f5896511e75e71958a02f5e8ef623a772f43` is
unchanged. The focused compiler-free consumer-graph check passed 1/1 against
artifact `f5f982e8d2da66ee`; see
`.work/evidence/consumer-graph-native586.log`. Its manifest/lock graph inputs
are identical on main, but that narrow test does not qualify the V4 release
executable. Producer/release identity still differs from the earlier
baseline because of authorized presentation-main changes; the literal D7
baseline restriction is therefore unmet by upstream main changes, not by
campaign-native simulation edits.

## Remaining qualification

No passing full `reference-v1` profile is established. No closing release or
release-profile executable has been nominated, and there is no completed
successful full profile, dossier reproduction, or current-main CI result. The
bounded f354 Native determinism check passed on its seed set but does not
establish baseline equality or release qualification. The v3 closing-drills
run passed 13 cases, but that does not
qualify the profile or promote R8. A `/5` capture exists but is
developmental-unqualified. The
three-seed O1 candidate/baseline experiment completed, but is exploratory and
does not establish a sole O1 effect. No qualified performance, time, memory,
or binary-size baseline is established; the latest V4 readiness probe exceeded
40 on 32 cores, above the 22.4 limit;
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
143.18 seconds operationally, not a qualified performance measurement. This
frozen `make ci` result is not current-main CI qualification. A later
correct-environment Native battle-health run at root `f3540193` also exited 1:
`morale-cascade` measured 54.7% rout rate and `narration-reads-well` retained
three unresolved floor1-frenzy-boar pronoun findings. The earlier attempt that
failed only because its environment omitted `kache` is superseded; the later
findings are the actual frozen f354-source result (session `54786`). The f354
Native dependency-graph check passed all graph checks, and the layout check
passed all 18 rows (`.work/evidence/closing-layout-check-f3540193.log`).
F354-source determinism also passed separately, as detailed below.

At historical root `f3540193`, `make verification-check` passed (above), while the actual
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
terminally unavailable. At that historical freeze the executable-path
replacement/removal cause was still under investigation; these actual reference
findings are not erased by that workflow issue, and the run is not a passing
full workflow. The retained log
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
were added in the later v3 freeze; this historical retry remains incomplete.

### Follow-up verification freeze

The follow-up uses integration root `977520b7` and detached verification
source `74736578`; its Native inputs are byte-identical to presentation main
`d1c399a7`. The CLI and drills-driver build completed successfully (session
`22355`); the current CLI BLAKE3 is
`849e048ee6dd01a90c98594e048f13412fa3f0bd139871b2422a81971fa1b9e6`, with
semantic identity
`2f0f5ea9353dce98c8a4c637e516f5896511e75e71958a02f5e8ef623a772f43`.
Evidence is `.work/evidence/closing-v2-cli-build.log`. The adapter unit build
also passed in `.work/evidence/closing-v2-unit-build.log`. The Native
iteration server/Cardinal build passed (session `72468`, 2m36 operationally;
not a performance result) in
`.work/evidence/closing-v2-native-drills-build.log`.

The current-content accepted authored default full release was built by the
f354 Cardinal producer. Its shipped artifact is
`.work/evidence/closing-v2-full/release/shipped`, release ID
`eac95f4ab7639793b30b0d00d6f2722a84c3b893299757ac0cffa10b848d06a9`. It is
compatible with the current CLI's Native causal source, but is not a nominated
release and does not itself qualify a profile. The release build log is
`.work/evidence/closing-v2-full-release-build.log`.

The v2 full gate (session `96276`) completed with Make exit 2 / child status 1;
its 18-check result is failed. The proof spine, negative fixtures, foundation
exhaustive check, battle exhaustive check, small information state case,
Native-checker session-restore, settlement, choice/privacy and observation
traces passed (session restore 12, settlement 6, choice/privacy 7, observation
traces 3). The session-restore result is Native-checker-only, not Lean.
Reference conformance failed four known corpus rows: the anatomy-init parent-ID
classification mismatch and three time decision-guard integrity mismatches.
Foundation strictly validated 75,792,533 cases over 795 shards; battle
strictly completed 64,256 cases and 128,000 requested steps (parents 256, plain
loss 32,000, grouped loss 32,000). Unlike v1, this run did not hit the anchor
failure or fence later groups. The final summary reports release corpus 116/119
pass, two reader-expectation failures, and conformance `NotRun`: the command
returned on those mismatches before writing its conformance case file. This
was not evidence that the recipe lacked a conformance-case generator.
Information is inconclusive with
two observed disclosures, content-read and extraction are inconclusive,
contracts fail 651, coverage fails 13, matrix is `NotRun` for 51, and mutations
are `NotRun` for 32. No semantic-clean/reference pass is established. The
final JSON segment is in
`.work/evidence/closing-v2-full.log`; it is read without the Make footer. The
full run reused the unchanged `.lake`
and oracle from f354 (BLAKE3
`d11187191261c86e20e9af3e0247259822ec5024b8d975581d9c40456360f25e`), so it is
not a fresh-source-clone proof result. Later root `31765aea` corrected the two
stale reader expectations: the spec orders world decoding before story links
and distinguishes trailing battle bytes, matching the observed peers. Focused
RED/GREEN tests passed. This changes expectations, not Native/Lean behavior or
profile/refusal outcomes; the full-profile rerun remains owed. The accepted
authored release already exists, so the prior release mutation setup blocker
was the stale expectations, not absence of a release. The post-fix V4
release-corpus run later passed all 117 authored recipes. Independent source
review of the info/recipe change completed at root `1412cf48` and is recorded
in `verification/reviews/closing-recipe-info-review.md`; that bounded review
is not full-profile evidence.

The direct v2 smoke exited 2. Fixture checks agreed on 11 valid and 107
invalid records, and all 31 scalar comparisons agreed. A clean mutation-tree
CLI build passed in 6m42, but the subsequent hash step failed with `ENOENT`
because the executable path had been deleted; therefore this is not a
completed smoke or mutation-detection result. The log is
`.work/evidence/closing-v2-smoke.log`.

The v2 PostgreSQL drills exited 2 with `wrong-build diagnostic scope missing`.
Startup and ownership fixes worked, but sealing failed before preserving the
13 raw case logs; no individual drill pass can be inferred. Log:
`.work/evidence/closing-v2-drills.log`.

Focused v2 results passed for child-group (18), matrix-server (17), sync (2),
adapter-arguments (1), exhaustive prerequisites (3), full-workflow terminal
guard (1), PostgreSQL controls (3), and proof admission (7). One required
empty comparison passed for supervisor/helper guards only, not terminal
comparison; dossier-supervisor (2), workflow-drop (1), and CLI-drop (1) also
passed. The 24-case dossier set had one existing fixture failure that has now
been fixed; that does not establish a passing public dossier or reproduction.
Private real-Lean component checks passed one positive (about 53 seconds) and
one negative (about 102 seconds): re-binding an unchanged reviewed statement
was refused, and the audit rejected `sorry`/custom-axiom proofs even where fresh
kernel replay accepts them. These are component tests only, not public dossier
or reproduction qualification.

### V3 follow-up

The v3 freeze is at root `16782369`; source main and origin remain unchanged at
`d1c399a7`, and the Native causal root files are byte-identical to it. The
normal CLI, drills
driver, adapter unit, and Native iteration server/Cardinal builds passed. Their
logs are `.work/evidence/closing-v3-cli-build.log`,
`.work/evidence/closing-v3-unit-build.log`, and
`.work/evidence/closing-v3-native-drills-build.log`. The
CLI BLAKE3 is
`aabd5179ce57284adff17076aa1b4c73add986123d9141159e6eb396cc2bba45`, with
semantic identity
`2f0f5ea9353dce98c8a4c637e516f5896511e75e71958a02f5e8ef623a772f43`; the
drills-driver BLAKE3 is
`aac3fbb4c21fd95f75944835a89dda57a0cd1998fc763311c09caf4322144994`, and the
server BLAKE3 is
`2948ff04c698f6a32a1c5c950f6b84d687247d5bb2f3f5e7ce9a9c374b9f4f2f`.
The actual `make verification-drills` passed all 13 cases
(`.work/evidence/closing-v3-drills.log`). Its report still marks limited
diagnostics `NotRun`; this does not promote R8. The missing-database negative
control exited 1 as expected
(`.work/evidence/closing-v3-drills-missing-db.log`). The owned scratch target
`.work/tmp/verification-drills-9120-0` is absent after the run; unrelated
Docker containers remain untouched.

Configured v3 focused checks passed: child-group 18 (including the actual
origin test; two inner checks are ignored in ordinary V3 discovery but were
run separately in V2), CLI server 4, dossier 26,
workflow 11 including malformed-transcript coverage, same-byte prerequisites
3, image hash 1, build arguments 1, terminal-full guard 1, empty-required
comparison 1 (supervisor/helper guard only, not terminal comparison), CLI drop
1, dossier supervisor 2, and proof admission 7. The first attempt failed only
because the worktree scratch parent was absent; the configured rerun is
`.work/evidence/closing-v3-focused-tests-configured.log`. An
`engine_tree_sync` filter selected zero tests and receives no credit; the
actual sync suite passed 2 tests
(`.work/evidence/closing-v3-sync-tests.log`), and matrix-server passed 17
(`.work/evidence/closing-v3-matrix-server-tests.log`).

The v3 smoke's fixture checks agreed on 11 valid and 107 invalid records, and
all 31 scalar comparisons agreed. The floor mutation was detected in all 9
expected cases with zero unmutated mismatches; the harness mutation also
detected 1/1 with zero unmutated mismatches. The combined smoke nevertheless
failed at the target level: the outer Make invocation exited 2 with child
status 1, and the raw inner log reports `make` error 1. Trace conformance was
42/43, with `body-parent-width-wraparound` differing at initialization (model refusal
`dangling-parent`, production refusal `unrepresentable-parent-id`). Log:
`.work/evidence/closing-v3-smoke.log`; this is not a passing combined smoke.

The independent dead-actor/new-action check passed with `divergence:result`,
exactly one expected failing case and zero clean mismatches. Its certificate is
`.work/evidence/closing-v3-new-action-certificate.json`. This result is scoped
to isolated detector B3 `dfa620cdce41665d01e469d16f482ee8e2c20fcef5f63bd2ba9c894bc348bd68`
and engine semantics
`1495dca72dd1fc3ad1049cf200630e72d68b2c3b2bc225f9a9171927b34d74f3`, not the
normal Native semantics `2f0f5ea9353dce98c8a4c637e516f5896511e75e71958a02f5e8ef623a772f43`.
Its launcher remains `aabd5179ce57284adff17076aa1b4c73add986123d9141159e6eb396cc2bba45`,
with engine source inputs
`016bbaff6493ed37806ac84b7ec7fcdb888e158b7f5ca0f7712398fe6a84e431`; the
mutator reduced workspace members and thereby changed hashed `Cargo.toml`
input. The exact-input-preservation investigation concluded as a diagnostic
only at integration `17281`; no exact-input identity or current-Native
qualification is claimed.

The v3 refusal gate finished with exit 2 after a clean build: the
`scenario-register-resolves` expectation was incomplete, and no mutation was
detected (`.work/evidence/closing-v3-refusal.log`). Root `04af5de6` now fills
the truthful checked invariant and unreadable observation; three focused tests
passed RED/GREEN, but the normal refusal pipeline is still owed. Root `69c8`
records bounded source approvals; these do not replace runtime evidence. The
existing malformed/empty register silent-pass behavior was diagnosed and not
changed.
The v3 combined smoke failed the one trace-conformance row above, and the
refusal gate failed before detection; no combined smoke/refusal pass is
claimed.

The v3 cold `make verification-check` passed on the unchanged Lean source:
728 theorems in 59 modules and no axioms outside the allowed set. The
measurement runner recorded one cold proof command at 111.79 seconds elapsed,
468.47 seconds user CPU, 85.35 seconds system CPU, `max_child_rss_kib` 2,416,608,
and exit 0; readiness passed both before and after. This is one wall-time sample,
not a repeated/interleaved comparison or performance qualification; the runner
does not identify a limiter or measure aggregate process-tree memory. Logs are
`.work/evidence/perf-cold-167-proof.log`,
`.work/evidence/perf-cold-167-time.log`,
`.work/evidence/perf-cold-167-pre.log`, and
`.work/evidence/perf-cold-167-post.log`.

The first warm measurement command exited 0 at 87.09 seconds, but its post-run
readiness check returned 75 at load 23.97 on 32 cores. The runner discarded
that timing; the sample session was aborted and the other metrics remain
unrun. A later readiness probe again returned 75 at load 28.69 on 32 cores,
with no new valid samples. The latest V4 host load is above 40 on 32 cores;
the second warm window's precheck returned 75 and was aborted before a
measurement. A third window began after readiness passed; it selected the V4
adapter and `proofperf-cold-167`. Three complete metric sets are valid for all
six commands. The initial oracle-request comparison failed only on fixture
labels (`IMPL` versus `lean-oracle`); typed normalization verified all six
requests equal, retaining that sample. A fourth warm-proof and
affected-collections sample is also valid. The fourth audit command exited 0,
but its post-readiness check returned 75 at load about 26 on 32 cores; that
timing was discarded and the remaining commands were not run. The true
closed-stdin startup series uses `oracle-start-empty`. Session 63046 was reaped
with status 75. Five valid samples remain incomplete, so there is no completed
five-sample result or budget claim.
Readiness guidance is merged at root `ab5a1def`, and the P7 census is recorded
at `0fe728c9`. The performance gate is deferred, with no P7 performance pass.
Strict aggregate process-tree RSS is
unsupported in this lane, so it has no memory-gate result either
(`.work/evidence/perf-p7-167.log` and
`.work/evidence/perf-p7-167/`). Static archived Native binary sizes were
318,558,096 bytes for the baseline and 326,813,064 bytes for the candidate,
using the same release, no-default-features setting, and toolchain according
to retained release metadata. The
difference includes upstream causal changes, is not attributable solely to
O1, and has no established qualification threshold; it is not a size-gate pass.

The historical f354-source Native `make determinism` passed
(session `65384`): all five seed hashes exactly match the prior frozen `586`
result, and the battle stage reproduced 3,630 fights. Its retained log is
`.work/evidence/closing-native-determinism-f3540193.log`. This establishes
determinism for those inputs, not equality with baseline root `9427d2f6`; the
later determinism build's default `worldlab` binary is byte-different from the
retained O1 candidate batch executable.

### V4 follow-up

The V4 verification freeze is `1412cf48` (supporting documentation root
`ba58`). The normal CLI and drills build
passed in 6m45 operationally, and the unit build passed in 9m01; these are
build observations, not performance measurements. The normal CLI identity is
`.work/evidence/closing-v4-identity.json`: executable BLAKE3
`9722adb51091490f31d773aefa5f5d4cf7979a84bb2362580df3984f2652fee4`, with
unchanged Native semantics
`2f0f5ea9353dce98c8a4c637e516f5896511e75e71958a02f5e8ef623a772f43`.
Focused checks passed for information scenarios (3), recipe (1), sync (2), and
executing-image (1) in `.work/evidence/closing-v4-focused-tests.log`.
The information run recorded 46 passes and two observed divergences across 48
cases; the small-state check passed 256/256. These are bounded observations,
not passing R8 disposition or qualification.

The actual `make verification-release-corpus` passed with exit 0: all 117
authored recipes matched, including 113 wire-trace initialization cases
(`.work/evidence/closing-v4-release-corpus.log`). Keep the corpus count at
117: the full v2 checker also has a base/control row and a final conformance
row, which are not additional authored recipes.

A newly generated authored shipped artifact is release ID
`23c9dbf1415209ec4b47e1c8865949177c102812eafd40128fd5f88d97285b9e`, retained at
`.work/evidence/closing-v4-release/release/shipped`. Its manifest origin is
`authored`; players, floors, and `development_variant` are all null. Although
the CLI printed a generic “experimental release” label, that does not change
the manifest provenance. The artifact was produced by the V3 Cardinal
executable from source commit `16782369`, producer-source ID
`eb42e982dd4b9291e51aad144bdd3816832b21c909747344eb541dff8675248f`. Do not
attribute its build to V4 or equate it with the V2 release `eac95f4a…`; retain
its independent release identity. All Native bytes remain byte-identical to
`d1c399a7`, while the producer's source-commit metadata differs.

Two V4 producer captures also passed as developmental-unqualified pairs. The
A42 current-server pair is `producer-captured-a42-server`, binding
`3656af96a0e36525c2ae502345c5528a94aa20153cd93b061b1f35dd0d74f795`, retained
under the V4 evidence root's `.work/evidence/matrix/A42/`. Its owned PostgreSQL
container was removed and its data is absent. The A39
extra-root-payload release-init pair passed with binding
`a026be32fe5b018a14b2eb8b4f7e73c3621230c911e09aea79d3852156630993` under
`.work/evidence/matrix/A39/`; this is distinct from the earlier A39 capture.
The V4 A06–A11 capture script has now completed all six with exit 0; log:
`.work/evidence/closing-v4-world-pairs.log`. This records capture completion,
not full matrix or R8 qualification.

Four isolated V4 mutation batches cover foundation (8 IDs), world/time (9),
battle (7), and boundaries (5), 29 exact-runnable IDs total. The world/time
batch completed with five passes and four clean failures: `swapped-tie-break`,
`ignored-stale-generation`, `lost-pending-input-on-restore`, and
`guard-reset-by-yield`. The battle batch
completed with three passes (`head-target-fallback-to-torso`,
`post-sever-unreleased-attack`, and `guard-kill-boss-credit`), one clean
failure, and three
report-admission failures. All eight foundation cases and all five boundaries
cases passed. Across the V4 batches, 21 cases passed and eight failed; these
are detector diagnostics, not a qualified R6 set. Their
evidence roots are `.work/evidence/closing-v4-mutations/<group>` and raw group
logs are `.work/evidence/closing-v4-mutations-<group>`. Only completed owned
V3 clone build caches were reused; each builder syncs and validates its inputs
again. No batch detection is credited before its actual result. The boundaries
release mutation uses an exact retained copy of the authored V2 release
`eac95f4a…`, not the new V4-checked artifact `23c9dbf1…`.

Current V4 per-case batch results mark these cases `PASS`: floor-to-truncation,
skipped-overflow, oversized-zero-size-container-accepted,
ceil-div-sum-overflow, stream-key-no-rotation, range-no-rejection,
plus-minutes-saturates, permille-wraps,
double-wallet-credit, item-duplicated-across-locations, partial-transfer,
dead-actor-new-action, double-commitment-settlement,
head-target-fallback-to-torso, post-sever-unreleased-attack,
guard-kill-boss-credit, refusal-message-leak, false-belief-replaced-by-truth,
hidden-health-legal-choice-leakage, extra-release-file-accepted, and
harness-mutation. These are scoped case
results, not R6 qualification. `swapped-tie-break` and
`ignored-stale-generation`, `lost-pending-input-on-restore`, and
`guard-reset-by-yield` fail the clean time decision-guard integrity
prerequisite. `detached-tissue-bleed` fails with one clean body-parent-width
initialization-refusal mismatch; that is not mutant detection. The battle
batch's three report-admission cases exited 2 before detection. The named
mutants remain observed cases, not qualification.
`released-projectile-overcancellation` and `repeated-eye-destruction` exited 2
before mutation detection. `duplicate-boss-surge-or-reward` also exited 2
at empty-event report admission. These are three different affected mutation
cases, not three attempts at the boss mutation. All three were reevaluated
on V5 as recorded below; none of these failed V4 attempts
receives mutation credit.

The three still-missing exact-ID mutation cases now have actual refusal
evidence: CLI exit 2, `No such file or directory`, for repeated extraction,
wrong recipient, and stale attestation reuse. Logs are
`.work/evidence/closing-v4-gap-repeated-extraction.log`,
`.work/evidence/closing-v4-gap-wrong-recipient.log`, and
`.work/evidence/closing-v4-gap-stale-attestation-reuse.log`. No alias was
credited or substituted for those IDs.

Integration commit `17281` includes a diagnostic explaining the mutation
clone's build subject versus normal Native semantics (`1495dca…` versus
`2f0f5ea…`); it does not change Lean proof sources, which remain byte-identical.
A provisional exact-manifest fix was discarded because no failed consumer
demonstrated a production defect; no production change resulted. Root `69c8`
records bounded source approvals. The final 50-row R8 table is merged at root
`99b58621` with exact headers, contrast fields, and scope limits. It records
row dispositions, not qualification. All already-started mutation batches
finished during winddown; no further work was selected.

### V5 follow-up

The immutable V5 source is root `9364c9d9`; its Lean proof directory and Native
inputs remain unchanged from the recorded sources. Source fix `695b0607` is
merged there: event collections now serialize as JSON arrays, including the
empty list `[]`, rather than a comma-joined string that strict validation
misread as an omitted field. The incomplete-case reproduction is retained as
RED evidence, and the focused conformance suite passed 10 tests. Independent
review approved the source fix (roots `c907` and `faa`, review `0766`); the
focused result does not credit prior failed V4 mutation attempts. The three
affected V4 mutation cases received actual V5 reruns. The normal CLI
build passed (session `19690`), with BLAKE3
`998bf69edf08499ee87c92e3e4f08d9d85756c56b3da013a772ecb07cf1fc029` and
semantic identity `2f0f5ea9353dce98c8a4c637e516f5896511e75e71958a02f5e8ef623a772f43`;
see `.work/evidence/closing-v5-cli-build.log`.

Current V5 lightweight status checks are nonpassing: the contracts check
failed with 651 total requirements; the coverage check failed with 11 total
requirements (1,775 surfaces are classified, not proved); and matrix is
`NotRun` for 50 cases. Logs are
`.work/evidence/closing-v5-contracts.log`,
`.work/evidence/closing-v5-coverage.log`, and
`.work/evidence/closing-v5-matrix.log`. The separate V2 full-profile coverage
count remains 13; these are distinct runs. Actual V5 mutation reruns detected
`released-projectile-overcancellation` and `duplicate-boss-surge-or-reward`
with their exact expected event divergences and zero clean mismatches (exit 0).
`repeated-eye-destruction` now reaches report admission and observes both named
event divergences, but exits 1 because the clean corpus still has the unrelated
parent-width refusal mismatch. It remains uncredited. Exact retained report
bindings and counterexamples are in `reviews/current-mutation-failures.md`.
These source-scoped executions do not qualify all 32 R6 mutations.

Presentation main now includes the user's 124 UI-only changes at root
`f19e595a`; the Lean proof, Native, and content inputs remain byte-identical to
the V5 freeze. This merge does not alter the V5 evidence subject.

The historical standalone f354 contracts and coverage commands failed 651 and
11 requirements respectively (`.work/evidence/closing-contracts.log` and
`.work/evidence/closing-coverage.log`). The later actual V2 full-profile
summary reported contracts failed 651 and coverage failed 13; the standalone
11-row coverage count is not the full-profile count. The default mutation-register
path still fails on a legacy record; an isolated register attempt failed 32
requirements with missing detection records
(`.work/evidence/closing-mutation-register-isolated.log`). The retained f354
normal test-profile build is red. The v2 adapter unit build passed, but is not
the combined profile gate. A separate focused mutation compile passed one
check but is not equivalent to that pipeline. The v2 CLI build passed, but its
direct smoke failed at the deleted-executable hash step; the v2 full profile
completed in failure, not qualification.
Native iteration server/Cardinal build passed, but the actual closing-drills
run exited 1 with no cases: TCP migration reset, followed by scratch cleanup
permission denial. The drill log is `.work/evidence/closing-drills-f3540193.log`;
a missing-database driver negative test exited 1 as expected, in
`.work/evidence/closing-drills-missing-db.log`. The cleanup permission issue
was repaired for the owned scratch data. The follow-up TCP-readiness and
ownership fixes worked, but v2 drill sealing still failed because the required
wrong-build diagnostic scope was missing; no raw case logs were retained and
no individual v2 drill pass is inferred. V3 subsequently passed 13 actual
drills; limited `NotRun` diagnostics remain scoped and do not promote R8.

Source validation also found that the real dossier obligations require
mutation-detection evidence while the relevant handler remains unqualified.
There is therefore no legitimate minimal `/5` nomination or reproducible Pass
dossier at this point. The proof-admission plan is a source diagnostic, not a
gate result. Later helper, mutation-input-roster, workflow, and PostgreSQL
readiness fixes were included in the v3 freeze. The v3 focused checks and 13
drills passed. The v3 smoke detected its floor and harness mutations but failed
one of 43 trace-conformance cases; isolated new-action detection passed only
on its distinct subject, and its refusal attempt failed before detection.
The later report-field correction passed the V4 standalone refusal mutation
check. No passing complete profile or
public dossier is established. V4's release-corpus check passed 117 authored
recipes (113 wire-trace initialization cases); its information result was
46/48 with two observed divergences and small-state was 256/256. A42 and A39
pair captures passed as developmental-unqualified; all six A06–A11 capture
commands exited 0, without qualifying the matrix. These are not full-profile
results; all 29 exact-runnable V4 mutation attempts completed, three affected
cases were reevaluated on V5, and the three missing-ID attempts refused.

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
`.work/evidence/o1-candidate-f3540193/worldlab`; the later f354-source
determinism build produced a byte-different default worldlab binary, so its
artifact must not be conflated with the candidate batch executable. Comparison
output is in `.work/evidence/o1-candidate-f3540193/compare.log`.

Historical reader, workflow, dossier, and server observations remain scoped to
their recorded subjects and are not promoted to current-main qualification.
The release extraction audit is inconclusive where source and reader
observations are absent. The modeled six-pack budget route has no qualified
native conformance result. Runtime mutation admission remains disabled, and the
current-subject R6 qualification is open. The campaign's remaining work and acceptance rules
are in [the retained campaign charter](https://github.com/joshuarli/aincrad2/blob/47db304edb7bd3a387dbec8060c2c0f31811df70/docs/CAMPAIGN-LEAN-VERIFICATION.md) and the
[debt register](baselines/debt-register.md).

This checkpoint is a set of bounded proofs, reviews and source-scoped native
observations. It does not meet the campaign's profile, subject, reproduction,
or close acceptance criteria.
