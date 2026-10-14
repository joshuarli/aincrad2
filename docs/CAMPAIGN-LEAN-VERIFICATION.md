# Campaign: An independent Lean specification and verification layer for Aincrad

Status: **paused 2026-10-14, at the owner's request**. The campaign is not
complete or release-qualified. The integrated work and this handoff are on
`main`; future work stays on `main`, not a separate campaign branch.

## Handoff

**Resume:** “Resume this paused campaign on main from
`docs/CAMPAIGN-LEAN-VERIFICATION.md`. Preserve the recorded reds, finish the
remaining close work by its actual risk, then carry the Lean layer forward
into aincrad3 as recommended below.”

First command:

```sh
cd /home/josh/d/aincrad2 && git status --short && make help
```

Read `docs/VISION.md`, `docs/ROADMAP.md`, `verification/REPORT.md`,
`verification/reviews/current-mutation-failures.md`,
`verification/reviews/current-matrix-boundaries.md` and
`verification/reviews/public-dossier-current-boundary.md` before choosing work.
The charter's older branch/worktree instructions below are superseded by the
owner's main-only instruction. Do not restart a broad gate just because a
documentation commit changed the branch tip.

**State:** main contains the source fixes, independent reviews, final report
and all finished winddown items. Latest executable evidence uses V5 source
`9364c9d9`; preceding V4 evidence uses `1412cf48`. Native causal inputs remain
unchanged from `d1c399a7`, including after the presentation merge `f19e595a`.
Normal V5 CLI digest is
`998bf69edf08499ee87c92e3e4f08d9d85756c56b3da013a772ecb07cf1fc029`;
normal Native semantics are
`2f0f5ea9353dce98c8a4c637e516f5896511e75e71958a02f5e8ef623a772f43`.
Mutation clones have a separate reduced-workspace subject, not current-Native
qualification. All source, review and corpus inputs required to resume are
committed. Build caches, raw diagnostics and scripts under `.work/` are
disposable: recreate them from committed inputs if absent.

- Lean: 728 registered theorems, 59 modules, eight guards, fresh kernel replay,
  zero axioms outside the allow-list. Formal decisions: 17 approved and 38
  rejected; seven older review requirements remain not-run. This is not a
  percentage of Rust behavior proved.
- Actual V2 full profile finished all 18 rows nonpassing. Foundation exhaustive
  comparison completed 75,792,533 cases in 795 shards; battle comparison
  completed 64,256 cases. Keep their original source pins.
- V3 actual PostgreSQL drills passed 13 cases and removed their owned database.
  Native determinism passed five seeds and 3,630 fights. Native full CI and
  configured battle-health checks remain red; do not weaken their tests or
  change balance to close this verification campaign.
- V4 release comparisons passed 117 recipes and 113 init wire cases.
  Information: 46 pass plus two observed, inconclusive divergences;
  small-state 256/256. A06–A11, A39 and A42 captures are developmental only;
  all 50 R8 requirements remain not-run/unqualified.
- All 29 runnable V4 mutation attempts finished: 21 pass, eight fail.
  After the event-array report fix, actual V5 projectile and duplicate-boss
  reruns detected their exact expected divergences with zero clean mismatches.
  Repeated-eye reached admission but remains uncredited for the clean
  parent-width refusal mismatch. Four time mutations and detached-tissue also
  remain uncredited for their documented clean prerequisites. The three exact
  missing operations are `repeated-extraction`, `wrong-recipient` and
  `stale-attestation-reuse`; no aliases or invented attempts were credited.
- Current standalone status checks: contracts fail across 651 total
  requirements, coverage fails across 11 (13 in the distinct full workflow),
  matrix not-run across 50. The 1,775 classified fields are not 1,775 proofs.
- D6 full nomination/reproduction remains structurally blocked by the
  unqualified mutation handler and authoritative evidence obligations.
  Private positive/negative Lean admission tests are component evidence only.
- P7: one cold observation and three complete warm metric sets are valid;
  a fourth warm-proof/affected-module sample is valid, but its audit timing was
  discarded when the post-readiness check returned 75. Five repetitions and
  budgets are incomplete. **perf gate deferred: host busy**. Strict aggregate
  RSS and its caps remain unverified; recorded binary/corpus sizes are not
  size-gate qualification.

**Open lanes:** none. All already-started runs finished and were reaped.
All 105 campaign worktrees were removed; their committed source remains
recoverable. Twenty-eight fully merged branch pointers, including `lean`,
were deleted without deleting their reachable commits. No campaign scheduler
or active goal remains.

**Parked historical snapshots:** the following unmerged `lean-*` pointers
are retained, but are not working lanes or instructions to merge old trees.
Most retain original commits whose changes were integrated by cherry-pick.
Their state is parked history; their next step is inspection only if a
specific recovery needs one. In particular `lean-matrix-producer`,
`lean-server-group-ownership` and `lean-workflow-ownership` preserve
superseded partial invocation glue, not pending fixes. Recreate a snapshot
worktree under this repository's `.work/` only when needed. Unrelated
non-Lean branches and worktrees were left untouched.

```text
lean-battle-hardening  lean-battle-pack-reader  lean-choice-privacy
lean-codex-reader  lean-composition  lean-dossier
lean-exhaustive-runners  lean-exhaustive-runners-followup  lean-extraction-reasons
lean-formal-battle  lean-formal-foundation-arithmetic  lean-formal-foundation-state
lean-formal-info  lean-formal-release  lean-formal-time
lean-formal-world  lean-foundation-hardening  lean-foundation-retention
lean-hardening  lean-heldout  lean-matrix-battle-pairs
lean-matrix-cli  lean-matrix-foundation  lean-matrix-inventory
lean-matrix-producer  lean-matrix-release-pairs  lean-missing-mutants
lean-mutation-loop-target  lean-mutation-runner  lean-narration-reader
lean-native-review  lean-pack-budget  lean-proof-admission
lean-raw-horizon-diagnostic  lean-release-init-boundary  lean-release-init-fixtures
lean-release-semantics  lean-report-current  lean-report-prep
lean-review-battle-d128  lean-review-battle-pack-reader  lean-review-boundaries
lean-review-cert-readiness  lean-review-choice  lean-review-codex
lean-review-evidence  lean-review-evidence-final  lean-review-foundation-retention
lean-review-matrix-pairs  lean-review-matrix-producer  lean-review-matrix-runner
lean-review-narration-reader  lean-review-pack-budget  lean-review-proof-admission
lean-review-release-init  lean-review-subject-export  lean-review-subject-exporter
lean-review-tranche  lean-review-workflow  lean-review-world-pack-reader
lean-server-group-ownership  lean-story-reader  lean-workflow
lean-workflow-ownership  lean-world-reader-scout
```

**Not started, in order:** finish quiet-host P7/resource qualification using
real, risk-scoped commands; resolve or explicitly park the exact conformance,
review and missing-detector boundaries without changing frozen statements or
failure policy; obtain genuinely qualified R6/R8 and D6 evidence if their
implementation boundaries are addressed; update the final close report.
A passing full profile or dossier is not obtainable merely by rerunning the
present code. No owner approval is awaited for the already integrated fixes;
future reference and proof-package ownership must be made explicit before
migration.

**Accepted aincrad3 recommendation:** close this Rust campaign honestly first,
then choose and qualify a deliberate Aincrad2 reference for aincrad3. Its core
was pinned to `fb98ecfd` at inspection, explicitly excluding live Lean work;
that pin predates meaningful combat fixes. Carry the Lean models, contracts
and corpora forward as one authoritative proof package, rather than maintaining
two diverging copies. Add a Goose adapter and compare Rust, Goose and Lean
on the same semantic cases. Model theorem statements can remain proved under
the same definitions; Rust execution evidence cannot certify Goose and must
not be transferred as qualification. Servers and PostgreSQL remain outside
aincrad3's core scope. No migration or writes in aincrad3 occurred here.

**Verified:** worktree prune/list and status checks passed: main and every
remaining checkout are clean, and no campaign worktree remains. The `.work/`
ignore is in `.git/info/exclude` and its filesystem is ext4. All 65 parked
Lean branch refs and their commit objects open, as do every committed handoff
input and the selected source pins. Process inspection found no campaign
build, test, oracle or watcher; all run sessions were reaped, all lanes finished,
the active-goal query returned none, and the owned A42 container/data are absent.
The first resume command passed under a clean environment without rebuilding.
No correctness, memory, size or performance gate is inferred from this audit.
Repository-wide worktree-location compliance has four pre-existing exceptions:
three unrelated `.claude/worktrees/` checkouts and aincrad3's external
Aincrad2 reference. They are outside this campaign and were not moved or
deleted. Host cron inspection failed because `crontab -l` could not read a
user crontab; no cron or product wakeup was created by this campaign.

## Historical execution notes

The following dated records explain earlier source scopes; they are not the
resume task list or commands to recreate deleted historical working lanes.

The fresh root `make verification-check` at `1734ffeb` passed: 722 registered
theorems in 59 modules, zero axioms outside `[propext, Classical.choice,
Quot.sound]`, Codex, Telling, Story and Narration reader guards, and fresh root-kernel checking.
The retained log is `.work/evidence/proof-gate-story-narration-routes.log`; the
preceding removal gate is `.work/evidence/proof-gate-integrated-removal.log`. The earlier
gate at `09f0b49c` recorded 720 theorems and is historical, not current evidence.
These bounded predicates do not prove universal settlement convergence or Rust
refinement. Dossier source-snapshot schema `/4` preserves the validated
presentation alias, and the caller now preflights archive containment before writes. The helper-only fix at
`cafe8992` did not cover the caller; caller fix `9bfe` is integrated at `93b3c90e`. The final independent
review exercised four owner-caller regressions plus additional independent probes. It confirmed containment,
alias, equality, ordinary/release, root-copy and reproduction preflight, along with source-copy and parity
guards; sibling controls preserve bytes and stop on later census/read/pin errors. These checks do not validate
semantic parity or establish engine execution, qualified reproduction or export approval.

Focused integrated checks at `93b3c90e` passed for dossier (21/21), reproduction (15/15), foundation (9/9),
and choice privacy (one test, seven cases). A subsequent root reproduction run passed 17/17. The separate
`exhaustive_runners.rs` script checks passed 4/4. The ER script fix passed its central 6/6 check and seven
independent probes; the independent checks are closed and integrated at `984a`.

The Codex v4 manual reader covers the frozen format. Rust comparison covers decoded fields, accounting and
standalone errors, with bad-magic/truncated-header errors normalized to `Codex.ReadError.decode`. The seven
Lean routing controls check release tokens, not actual Rust release-loader parity; the 127 paired inputs do
not compare all token-role classes. A bounded diagnostic using cached CLI `0b` and oracle `09f` across pre/post
pin states matched three requested negative recipe classes and one additional shipped-positive case retained
once, with zero mismatch. This is not full R7. Telling fix `ba414` is root-integrated
at `c1`/`977`; 267 distinct independent buffers had zero differences. This checks
local routing only, not the shared six-pack claim. Universal reader correctness,
full extraction and the shared six-pack budget remain unestablished.

Shared producer `362` is integrated at `9c43c64a` with breaking typed-reference
`a2-mutation-certificates/2`; `DetectionRecord/3` is unchanged. Original R3/R4/R5
findings are closed, including actual SIGTERM/full-summary refusal and no outside
alias write. Runtime admission remains disabled. Independent archive-fixture
review `ae0` closed seven checks.

Release-corpus admission finding R1 is closed by schema `/3`, which binds the inspected materialized release.
This is not a fresh mutation execution: runtime mutation admission remains disabled pending stable fresh mutant
artifacts. Historical R6 records show detections for all 24 canonical mutations across two pinned subjects,
not one complete current-subject run. The concurrent mutation scratch-directory fix passed 10/10 normal checks
and 13/13 integrated checks. The matrix and matrix-runner checks passed 29/29 integrated checks.
These focused results do not qualify a closing-subject mutation or matrix run. A new R6 finding concerns
omitted nominal trace steps and shared initialization. Strict conformance `/2` with explicit initialization
is root-integrated at `d584`/`a8`; the full-prefix input random chain (`862`) is integrated at root `4d581`.
Central tests at frozen `b552614f` passed 31 mutation, 26 reproduction and 18 trace tests;
the two ignored reproduction witnesses were not rerun. Logs are
`.work/evidence/mutation-conform-v2-b552614f.log`,
`.work/evidence/reproduce-conform-v2-b552614f.log`, and
`.work/evidence/trace_tests-conform-v2-b552614f.log`. The raw-duplicate-field
concern was withdrawn: existing `decode_json` rejects it, so no false-pass or refactor is claimed. Independent
evidence-admission findings R6/R7 are closed by review `b6c68ada`; that does not
qualify the campaign's full mutation or extraction requirements. Runtime admission remains disabled.
The focused test and CLI builds at `b552614f` completed; this pin predates the newest
report/content fixes on main and is not a current closing subject. Ignored-IPC
preparation (`c5`/`5cdf`/`a0`) is integrated. The single-invocation physical IPC witness frozen at
`1c3c0076` is historical; read-only review `527` at root `04fb` passed.
Its status remains `policy_qualified=false`; it is not current-main qualification. The standard-library-only
actual `consumer_graph` check passed 1/1.

All 50 R8 rows remain `not-run`; paired A38/A42 inputs with labels `1632` are integrated. The A42 actual
producer `478` and fix `11c093cb` are integrated; independent review closed four original findings and
confirmed five guards, while review `2c9` records 12 owner-focused tests. A42 is dispatched by
`adapter/main.rs` at `96afca76`; wrapper `dc9` review is closed. Root central checks at `1c3c0076` passed
producer (12), request (4), mutation (21), and wire (2). Additional central checks passed workflow (7),
native matrix (29), standalone matrix (23), and wire (2). No PostgreSQL run, nomination or run metadata is
claimed.
The pair writer does not attest that caller-supplied observations came from the named execution.

Four A11/A12/A17 pair definitions (`928`) are integrated at `50d`. The cached
A12 both-dead comparison is historical only. A focused post-D128 comparison at
frozen `b552614f` passed the lethal same-tick case and high-vitality control, six
steps each; retained report `.work/evidence/d128-pair-b552614f/conform-report.json`
shows one death each, cancelled startup with generation two in the first case,
and the control's surviving actor at vitality 980. Its actual CLI digest is
`2db6dea099348ef2ff5cfede9a139c1de7b8933ab86383ed41c28cced3b7435c`,
and oracle digest `978c18beb94e22014dad1489ba0c99fba15239120ffd0431e96da916f1b7f31d`.
This is two source-scoped diagnostics, not full BTL-12/18 or R8 qualification.
D128 cancels all startup/released due-now work and resets clocks on
actor removal, while launched projectiles survive. The model root-integrated at
`29`/`e0` has exact review approval, as do its 11 exact changed registered
closures. Two new instances cover startup cancellation and empty-effects
projectile dispatch/retirement.
The verification TODO line is closed; the wireframe remains unchanged. A13 checks
partition structure only. The older A18-F17 cached comparison is developmental:
adapter/old CLI `0b` and oracle `09f` agree on an active 12-tick ward hitting
protector actor 2/part 0 (arm) and an expired 3-tick ward hitting original actor
1/part 1 (head), nine steps each. No anatomy count changes.

Story reader implementation `fae84962`/`123bb32c` is root-merged at `f9fadb10`/`6a23daff`.
Narration implementation `30bd7680` is root-merged at `13aeb56c`, with independent
review `d3a715f8` integrated at `0147c236`. Final independent Story
review `1a179ea9` at root `22dabc9f` found zero mismatches across 151 finite cases,
after the original four EventId mismatches were corrected. The Narration suite has
1,932 finite cases; the earlier 1,620 are a subset, not additional. Its 22
whole-typed positive projections had zero differences after the NR1 fix. Parent
Story and Narration module builds and focused guards passed at `df1a5af2`; logs
are `.work/evidence/readers-build-df1a5af2.log`,
`.work/evidence/story-guards-df1a5af2.log`, and
`.work/evidence/narration-guards-df1a5af2.log`. World reader implementation
`68242ea3`/`29219404` and its independent review `1406170d`/`c11a3d3b` are
root-integrated. All 58 native/Lean comparisons passed, including whole decoded
values, accounting, checked scalars and error precedence. The reader covers 115
wire fields and 298 reachable types, but not later runtime validation. Its
accidental schema-traversal export was made private at `203b8524`. Parent module
builds and World guards passed at `cc9ec802`; logs are
`.work/evidence/full-readers-build-cc9ec802.log` and
`.work/evidence/world-reader-guards-cc9ec802.log`.

BattlePack implementation `faf384b3` is root-integrated at `1162d640`, with
reader-only independent approval `5f6fabc6` integrated at `4b682461`: 1,343 paired
controls passed, including 306 complete native projections. Standalone guards
`fe286447` and their independent review `bd87dbd4` are root-integrated at
`91571872`/`14252fa3`. Their ten assertions pass in the parent frozen check at
`15962e0a` (`.work/evidence/battle-reader-guards-15962e0a.log`); the original
counter regression fails exactly three retained acceptance guards in the
independent scratch reversion. The full-body Battle Release route is integrated at
`f0b70b52`, with independent reviews `c1b9696d`/`78cae012` at root
`5e15722a`/`2dcaf14e`. Eight exact reviewed closure replacements are registered
at `9d6b9f76`; retained acceptance and trailing-byte guards are integrated at
`eb33d323`/`8b87ecae`. The merged proof gate at `4bd0a2b8` passed all 722
registered theorems in 59 modules, the allowed-axiom audit, all six current
reader/routing guard files, and fresh kernel replay. Its log is
`.work/evidence/proof-gate-full-battle-route-4bd0a2b8.log`. The Battle-order
theorem now explicitly assumes a complete-reader decode refusal instead of a
partial framing refusal. World Release routing `67fc4a23` and its independent
review `71ca676e` are root-integrated at `c05ecf39`/`bc395e3a`. Review reproduced
the old wrong-magic/version ordering failure, then passed the same input,
22 reused native phase-1–3 mappings and 32 model controls, including five
wire-valid graph refusals. Seven exact approved closure replacements are
registered at `56073800`. The Battle-order theorem now requires successful
complete World routing, not merely accepted framing and a partial graph.
The stale World trailing-data recipe expectation is corrected; that corpus
recipe has not been rerun. The combined proof gate at `56073800` passed all
722 registered theorems, the allowed-axiom audit, all eight current guard
files, and fresh kernel replay; its log is
`.work/evidence/proof-gate-six-readers-56073800.log`.
The separate cumulative body-budget module `4aa4a762`, final guards
`70d3e108`, and independent review `ede3b8cb` are root-integrated at
`61f8ecab`/`91a1da48`/`3e4e87db`. Native shared-budget controls agree on
1,806 items/393 string bytes, first failures at Telling for total 1,805 and
Narration for string bytes 392, and final 1,817/406 after prior counters 11/13.
Both counter-reset and returned-World-erasure mutants are rejected. Parent
module and guard checks passed at `a3f1ed92`, with logs
`.work/evidence/pack-bodies-build-a3f1ed92.log` and
`.work/evidence/pack-bodies-guards-a3f1ed92.log`. Its new public `Views`,
`Views.budget` and `read` expose the six decoded projections and accumulated
budget; Release admission does not use this module yet, so REL-04/R-F16 remain
open. The copied Codex test mapping was removed; actual five-role Release
refusal checks remain. These standalone
reader reviews establish neither universal parity, runtime validity nor the
shared six-pack budget contract.

Next integration must decode World once, preserve its selected graph refusal
before any later body's error, and carry the successful World budget through
the remaining five readers. Decoding all six first and checking World afterward
would change refusal order. No implementation of that admission seam is claimed.

Story and Narration release routing is integrated at `46ea1fb8` with independent
review `478bb041` and seven exact closure replacements. Review `5327c5b8` confirms
the latest main changes leave the selected wire graph unchanged, while the
required-template removal changes later validation and five telling KDL files
change authored content. The old development release remains historical.
The newest main also records a failing worldlab death-cause fixture in `TODO.md`;
it was preserved, not weakened or rerun here.

The full `reference-v1` profile remains nonpassing. Workflow corrections
`a7`/`b0`/`e2`/`850` are integrated at `1c3c0076`; independent reviews `499`/`994`
closed all WF1–WF8 focused findings. Central workflow CLI checks passed 29 tests.
This is not a full workflow run or profile qualification. Full workflow execution, final nomination,
independent dossier reproduction, worldlab batch, full CI and determinism checks, PostgreSQL closing drills,
three-seed release/build comparison, O1 checks,
performance gates and the campaign close are not claimed.


The goal: give Aincrad a small, independently executable mathematical specification of its most consequential
rules (numbers, world state, schedulers, battle anatomy, content and release contracts, information boundaries,
durable execution), prove the rules internally coherent in Lean 4, and test the Rust implementation against them
continuously, with a dossier that says exactly where each assurance stops. The campaign does **not** prove the
implementation correct for every execution, and nothing it produces may say so (R2).

## Deliverables

1. **D1 Proof spine.** `verification/lean` (one Lake package, pinned toolchain, core Lean only) with the theorem
   and axiom audit, kernel replay, and negative fixtures. Proof: `make verification-check` and
   `make verification-negative`.
2. **D2 Contract register.** Every obligation ID in R1 has a machine-readable entry with its evidence classes kept
   separate. Proof: `a2-verification contracts check`.
3. **D3 Adapter and wire.** `verification/adapter` (`a2-verification`, a separate Cargo workspace) calls real
   production code, speaks the verification wire (R4), runs transition and trace modes, shrinks mismatches.
   Proof: `make verification-smoke`.
4. **D4 Model and conformance coverage.** Foundation, world, time, battle, release, information and composition
   obligations have reviewed statements, accepted proofs and implementation evidence, all 50 scenario rows of R8
   have retained results, and every required mutation (R6) is detected by its named detector. Proof:
   `make verification-full PROFILE=reference-v1`.
5. **D5 Real recovery drills.** The durability protocol is modeled, and the actual server is driven through each
   failure boundary against a local PostgreSQL 18. Proof: `make verification-drills`.
6. **D6 Dossier.** One nominated release and its actual executable have a reproducible evidence dossier outside
   the release directory, a policy evaluator, and negative rebinding tests. Proof: `make verification-release ...`
   then `make verification-reproduce ...` (§Acceptance).
7. **D7 Nothing else moved.** Production execution has no Lean or verification dependency, the compiler-free
   consumer graph is intact, and the only production changes are the read-only hooks (Decision X6) and owner-
   authorized safety fixes, each its own commit. Proof: §Acceptance D7.
8. **D8 Docs and report.** `docs/VERIFICATION-CONTRACTS.md`, `-TRUST.md`, `-OPERATIONS.md`, the completion report
   `verification/REPORT.md`, the debt register, and `docs/DECISIONS.md` entries from D122.

## 1. Charter

The executor runs by these rules.

- **Decide, log, keep going.** Never ask and never wait for approval. No check-ins or progress reports. Run until
  every deliverable is met or every remaining item is parked. A call a reader would otherwise miss is one line in
  the decision log (§11).
- **Hard stops, each parking its item:** an action outside the repo or irreversible, other than the container in
  Decision O2; anything §7 forbids; a loop that cannot check anything. Never push. Never rewrite history. Never
  add a dependency beyond those Decision X2 names.
- **The code is the truth about behavior; the reviewed contract is the truth about intent.** Neither Rust nor
  Lean output wins a dispute by itself. The classification table of §R9 is the executor's rule; it never edits
  the engine to match its own reading of the rule except under Decision O1.
- **Honest red.** A failing obligation is retained, not weakened: no changed hypothesis, no narrowed generator, no
  panic turned into a refusal, no theorem edited to pass (R9 "no proof by policy evasion"). An item that cannot
  close parks with its counterexample or unsupported boundary and the campaign continues on independent items.
- **Parity before optimization.** Completeness of obligations, evidence and mutation detection come first.
  Loop speed, budgets and polish are phase P7; until then timings are measured and logged, not gating.
- **Fix on the way what is egregious,** in its own commit, to these thresholds: a command over 10 minutes; a
  regression of more than 1.25 times its baseline loop time; a test red on the baseline that blocks an item
  (record it, then fix only if it is a safety defect under O1). Record anything else seen and leave it.
- **Time-box a failing item at 3 attempts,** then park it with a finding (the command, its output, the cause as
  far as known) and continue with the next item that does not depend on it. A cause is established before the
  second attempt.
- **Statements are frozen by their reviewer.** A lane may not change a theorem statement, a key definition, a
  profile, a precondition or the axiom allow-list to make a proof pass. A needed change is a decision-log line
  and re-review by a fresh review lane (Decision X12).
- **Width and memory.** Run as wide as ownership allows (table in §5, widest phase: 4 lanes). Per lane: 8 GB peak
  (a nested `cargo` link), 4 GB steady. Machine: 32 cores, 60 GB, 218 GB disk free. Each lane worktree carries its
  own `verification/adapter/target`; lanes build only `--profile verif` and delete their `target` when merged.
- **Worktrees and state live under `.work/`.** Lane worktrees `.work/wt/<lane>` on branch `lean-<lane>` from
  the campaign branch `lean` (worktree `.work/wt/lean`); scratch `.work/tmp/<lane>`; retained evidence
  `.work/evidence/<subject>/` (never host temporary storage). The coordinator fast-forwards `main` to `lean` at each phase end.
  Once a lane is merged and its checks pass on the merged tree, the coordinator runs `git worktree remove` and
  `git branch -d`; a parked lane keeps its committed branch.
- **Commits** are Conventional Commits scoped to the area (`feat(verification): ...`, `fix(sim): ...`,
  `test(verification): ...`). The item ID goes in the body, never the subject. No formatters (the repo has none).
- **Comments never cite this document.**
- **Verification discipline** (`AGENTS.md`): focused tests by name and the narrowest `lake`/`cargo` target while
  working; `make ci` runs once, at the close (phase P8), for the reason that the hooks and any safety fix touch
  causal crates and every release identity. Lanes never run `make ci`, `make determinism`, full profiles or
  drills; the coordinator runs them on the merged tree.

## 2. Decisions

### Owner-decided (2026-10-12)

- **O1 Engine defects.** A disagreement where the engine is wrong is recorded in the debt register with its
  minimal reproducer. The executor fixes it in the campaign only if it is a *safety defect*: a panic or
  overflow, a violated ownership or money-accounting invariant, an information leak, or a corrupted
  save/restore. The fix is test first, its own `fix:` commit, minimal, no tuning, followed by `worldlab batch`
  over three seeds and `worldlab compare` to confirm the world is unmoved or the movement is explained. Gameplay
  semantics, balance, content, calibration and pacing are never changed; a disagreement there is recorded and
  becomes a `future-profile` or `observed` clause (X7).
- **O2 Database drills.** The executor may run a PostgreSQL 18 container from `crates/server/compose.yaml`, bound
  to `127.0.0.1` on an ephemeral port with its data directory under `.work/`, pulling `postgres:18` once, and
  must remove the container and volume when the drills finish. No other container or host change.

### Prescribed (settled from the code or sound practice; the reason and what would reverse it)

- **X1 Layout and engine identity.** `verification/` at the repo root holds the Lean package and a *separate*
  Cargo workspace (`verification/adapter/Cargo.toml` with its own `[workspace]` and `Cargo.lock`), not a member
  of `crates/*`. Reason, proved by running it: the engine semantics ID hashes every `.rs`/`.toml` under the
  causal crates plus root `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `docs/NUMERIC-ENVELOPE.md`,
  `tools/engine_identity.rs` and `.cargo/config.toml` (`tools/engine_identity.rs:80-94`); a path crate under
  `crates/*` changes `Cargo.lock` and so every release's identity. A nested workspace calling `a2-base`,
  `a2-content`, `a2-protocol`, `a2-sim`, `a2-battle`, `a2-runtime` and `a2-release` by path built in 2 m 20 s cold
  and left the root `Cargo.toml` and `Cargo.lock` byte-identical, with `overflow-checks` honoured from its own
  profile. Reverse only by a separate owner decision accepting an identity change.
- **X2 Adapter dependencies and profile.** Only `serde`, `serde_json`, `blake3` and `lexopt`, at the versions in
  the root `Cargo.lock`. The workspace defines `[profile.verif]` inheriting `release` with `overflow-checks =
  true`, `opt-level = 2`, `debug = 0`, `lto = false`, `incremental = true`, mirroring `iteration`; it inherits
  `.cargo/config.toml` by directory. The adapter-linked engine is a distinct build from the shipped
  executable: its digest and feature set are recorded and parity evidence supplied (R7), and it is never labelled
  as the nominated executable.
- **X3 Tool language.** Orchestration, comparison, shrinking, the contract and coverage audits and the dossier
  are subcommands of the Rust `a2-verification` binary. No Python. `make` targets call `cargo` and `lake`.
- **X4 Lean.** Toolchain pin `v4.34.1` (installed at `~/.local/lib/lean4/v4.34.1`, `lean` and `lake` on `PATH`),
  core Lean only: no Mathlib, no Batteries, an empty `lake-manifest.json`. Two gates, both required, because
  each misses what the other catches (proved by running them): an audit executable that imports the
  registered modules and runs `Lean.collectAxioms` on each registered theorem, allowing exactly `propext`,
  `Classical.choice`, `Quot.sound` and failing on `sorryAx`, any other axiom, `Lean.ofReduceBool` (the
  `native_decide`/`bv_decide` footprint) and a missing theorem, direct or transitive; and `leanchecker --fresh
  <Module>` (run with `LEAN_PATH` from `lake env`, stdin closed), which replays declarations through a fresh
  kernel (S1 qualifies what else makes it fail): it exited 1 on a missing module and 0 on modules using `sorry`
  and a custom axiom, so it never replaces the audit. No independent external checker (`nanoda`, `lean4lean`) is
  qualified here; the trust inventory says so.
- **X5 Transition granularity.** The adapter drives the public surface only: `World::apply`, `submit_external`,
  `apply_external_policy`, `run_until`, `advance_bounded`, `snapshot`/`restore`, and `GameSession`
  (`new`, `submit_normalized`, `advance_through`, `checkpoint`, `restore`, `observe`, `opportunities`). The
  primitives that are `pub(crate)` (`propose`, `reply`, `record`, `schedule`, `create_item`, `transfer_item`,
  `destroy_item`, `consume`, `pay_sink`) are specified in Lean and exercised through the `Act` that reaches
  them (94 variants, `crates/protocol/src/turn.rs:89-235`). A primitive that no `Act` reaches gets an
  owner-crate `#[cfg(test)]` driver that emits wire records; `transitions.json` lists which.
- **X6 Inspection hooks.** One integrator commit, early (item H1), adds read-only `pub fn`s only: split
  `money_conservation()` and `item_ownership()` out of `validate_invariants_from`
  (`crates/sim/src/world.rs:821-847`); `GameSession` accessors for `input_log`, `pending_inputs`, queued turns,
  `last_order` and `next_due` (`crates/runtime/src/lib.rs:25-27,326`); readers for the future-causal `World`
  fields the extraction map needs (`fame_totals`, `fame_days`, `goal_events`, `career_events`,
  `wedding_events`). Battle counters need none: `Battle::state()` is `pub` and every `State`, `Fighter` and
  `Clock` field is `pub` (`next_event`, `next_uid`, `seq`, clock generation, `next_injury`); the inventory lists
  the `pub(crate)` fields that are not readable (`Battle.st`, `.pack`, `.visual_audience`). Each has a parity test showing the hook does not alter causal results. This changes the
  semantics ID once; the reference build identity is recorded after it and evidence recorded earlier is
  regenerated. No other production change is pre-authorized except O1.
- **X7 Resolution rule for ambiguity.** Where code and documents disagree and no `DECISIONS.md` entry settles it,
  reference-v1 states what the code does, marks the clause `observed` (not `approved`), and lists it in the
  debt register with both readings. It is never silently normalized and the code is never edited to match
  the executor's reading (O1 aside). A behavior a contract text wants but the code lacks is `future-profile`:
  `reference-v1` must refuse the unsupported declaration, and the case lives in the future-profile corpus.
- **X8 Reference-v1 maps to the structures that exist.**
  - Items: `ItemOwner` has five variants, Group, Player, Location, Destroyed, Dwelling
    (`crates/model/src/state.rs:52-54`). Equipped is `Player.weapon`/`armor` (`world.rs:904`); stored is a group
    store lot or a dwelling (`world.rs:839,847`); a consumed unique item becomes Destroyed (`world.rs:704`).
    There is no escrow type; uncollected bounties are the only crime holdings, summed by `crime_col()` into
    `ledger_holdings` (`Posting.penance` is an `EventId`, not col)
    (`crates/sim/src/ledger.rs:83-100`).
  - Sources: `Known.generation` is always `SourceGeneration(0)` (`crates/battle/src/engine.rs:216`) and the
    `StaleSource` check (`engine.rs:569`) fires only for a caller-supplied non-zero generation, which no `Act`
    produces; the rebinding token is the clock generation bumped at `anatomy.rs:250` and in `reset_clock`
    (`engine.rs:913`) and checked at `engine.rs:450,654,742,748,845`. There is no regrowth or replacement path.
  - Decisive death: the surviving side's tide becomes `max(relative + step, surging).min(bound)`
    (`crates/battle/src/anatomy.rs:287-295`), pinned by `tide_tests.rs:41-42`; shipped `surging` 75, `step`
    25, `bound` 100 (`content/rules/battle/rules.kdl:99-134`). The theorem is parameterized by them. Boss
    death does not end the fight while guards live. 19 species are `decisive` (10 floor bosses and 9 field
    bosses across `content/floors/*/boss.kdl` and `field-boss.kdl`); the Illfang species is
    `content/floors/1/boss.kdl:315` and its bridge entry `:344`. The battle queue's last tie-break key is the
    engine's insertion counter `seq`, not an event ID, although the documents say event ID.
  - Survival: a grouped vital part skips the vital-tag check (`crates/battle/src/contracts.rs:116`) and a
    subtree is forced Gone in one pass without a per-child `PartLost` (`anatomy.rs:145-150`): both `observed`.
  - Restricted targeting: the part is chosen at startup and re-checked at resolve; an ineligible part yields
    `None`, not a retarget (`crates/battle/src/pipeline.rs:336`); interception rewrites the target before
    locating (`pipeline.rs:64-68`).
  - Information: a blind viewer's observation clears health, life, posture, injuries, weapon, armor, morale and
    leader but keeps `species` and `threat` (`crates/battle/src/perception.rs:399,414-420`): `observed`, listed
    as a policy question in the debt register, not changed.
- **X9 Content reachable by decision code.** `decide_view` takes `&Content` and `a2-agent` depends on
  `a2-content` normally (`crates/agent/src/agent/actions.rs:1119`, `crates/agent/Cargo.toml:14`);
  `battlelab check` does not forbid it. Hidden facts held there are `BossDef.phases` (`below_hp`, `hp`,
  `crates/content/src/definitions.rs:208-214`) and the battle pack's `bridge` and `bosses`
  (`crates/battle/src/pack.rs:51,104,129-130`). INF-03's audit enumerates every read of those structures in
  decision code (today: `phases.len()` at `crates/agent/src/agent/briefing.rs:65`; `raid_min_level` at 8 sites
  including `roster.rs:33`, `guild_politics.rs:141`, `cohesion.rs:34`; `BossDef.location` at about 10 sites,
  one ungated by `knows_location` at `guild_works.rs:43`; the own-location encounter table at `actions.rs:1025`;
  untaught recipes at `craft.rs:168`; unread shop-book teachings at `materials.rs:131`; plus `actions.rs:287,363`,
  `routes.rs:653,708`, `social.rs:340`; the full list is `verification/transitions/info.json`) and adds content-mutation paired-world tests, which
  `blindness_tests.rs` does not have.
- **X10 Registers are sharded.** `contracts/<domain>.json`, `transitions/<domain>.json`, `surfaces.json`
  sections and `extraction/<domain>.json`, one file per domain, merged by the tool; the integrator owns only
  the schema, profiles and protocol. Lanes never edit another domain's file.
- **X11 Evidence storage.** Complete runs and logs are written under `.work/evidence/<subject-digest>/` and
  referenced by BLAKE3 identity from the dossier. Committed: generators, minimized regressions, literal wire
  fixtures, registers, the Lean source. A recipe that fetches a moving branch is not reproducible.
- **X12 Independence of review.** The "domain reviewer", "qualification reviewer" and "independent reviewer" of
  the contracts are fresh agent lanes that see only the plain-language contract, the elaborated statement and
  its definitions, and write `verification/reviews/<id>.md` answering: does the statement say the contract, is
  every precondition satisfiable, what is the cheapest counterexample to a weakened model. A statement is
  `reviewed` only with such a file. Human reading is listed for the owner afterwards, never waited for.
- **X13 Gates in the repository's loop.** `verification-check` and a smoke subset join `make ci` only at P8, only
  if their measured cost is under 5 minutes warm; otherwise they stay explicit qualification gates.
- **X14 Reuse.** `crates/sim/src/blindness_tests.rs` (`assert_blind`, `assert_blind_between`, which compare the
  owned `Observation`, the borrowed view and both decisions at every wake) is the paired-world mechanism for
  INF; the verification layer extends it and adds the field-classification coverage and positive controls it
  lacks. `World::replay_inputs` already checks recorded decisions against the live pending decision; trace mode
  reuses it. No property-testing crate exists in the repo and none is added: generators are the campaign's own.

### Delegated (inside the bound, logged)

- Lean module names and file split inside the tree of R10; proof tactics within X4's allow-list.
- The finite domains and trace depths of exhaustive shards, at least the starting profile of R5 and stated
  completely; shard boundaries.
- Which fixtures receive kernel-checked instance proofs: at least the two-headed showcase body
  (`content/rules/battle/showcase.kdl:4`), the Illfang boss and bridge, and one minimal release; plus every
  high-impact static release obligation the coverage profile names.
- Mutation mechanism (an unapplied patch against a clean worktree in `.work/`, never committed to a production
  path) and each mutation's detector, one per R6 row.
- Numerical budgets of the loop commands of §3 (set in phase P7 from the first measured values, recorded in the profile).
- Reproducer-shrinking algorithm, within R4's rules.
- Wording of the debt register and of the trust inventory.

## 3. Baseline (measured 2026-10-12, `main` at `110a4514`, noisy 32-core host)

- **Known failures at the baseline (observed on `main` through `make ci` at `37ac57af`, which this commit
  extends by documents only).** The executor reproduces them in P0, adds any the workspace test run shows, and
  never mistakes one for its own: battlelab suites `morale-cascade`
  (54.7% rout) and `narration-reads-well` (3 unresolved pronouns in `floor1-frenzy-boar`) and the test over
  them, `a2-battlelab` `tests::every_fast_check_suite_passes_on_the_shipped_packs`; a2-worldlab
  `report::tests::karma_replayed_from_the_chronicle_ends_where_the_world_left_it` and
  `report::tests::a_link_names_its_floor_and_opens_its_entry_as_that_floor_knew_it`; `make exercise` fails
  before measuring ("day 100 decision cost was not measured"); the encoded chronicle is over its 2,048 B per
  player-day gate (3,744 B when the deep-simulation campaign began). `docs/battle/STATUS.md` lists eight further
  open findings (measured 2026-10-10, not per-finding dated); they are history, not a defect register:
  reproduce one before relying on it.
- **Loop timings.** `lake build` of a small package: 0.3 to 1.8 s; the axiom-audit executable builds in 2 s and
  runs in under 1 s; `leanchecker --fresh` of a small module 0.35 s. A nested `cargo run --profile verif` of
  `a2-base` alone: 12.6 s cold; of base, content, protocol, sim, battle, runtime and release together: 2 m 20 s cold
  on this host (kache warm is faster). `make ci` steps: battle checks 99.7 s, determinism 218 s; the workspace
  tests are the long pole (about 25 minutes warm). P0 re-measures all of these on the executor's host; if a
  loop command exceeds 10 minutes the first P1 item is to speed it up.
- **Format versions** (`crates/release/src/schema.rs:4-8`, `crates/content/src/lib.rs:7` and the like):
  `RELEASE_FORMAT` 1, `BUILD_INPUTS_FORMAT` 1, `EFFECTIVE_CALIBRATION_FORMAT` 2, `ENGINE_CONTRACT_VERSION` 1,
  `PACK_FORMAT` 85, `BATTLE_PACK_FORMAT` 17, `NARRATION_FORMAT` 16, `STORY_FORMAT` 9, `CODEX_FORMAT` 4,
  `TELLING_FORMAT` 5, `SAVE_FORMAT` 77, `RUN_FORMAT` 29, `PROTOCOL_VERSION` 43, `SESSION_FORMAT` 2,
  `SCENARIO_FORMAT` 7, chronicle `CODEC_VERSION` 2.
- **Tools on this host.** Lean 4.34.1, Lake 5.0.0-src, `leanchecker` in the toolchain `bin`; no `elan`. Docker CLI
  present, no `postgres:18` image, no PostgreSQL on `PATH`. `rg` is broken here: use `grep`.
- **Optimization reference numbers.** None yet; P7 records cold proof build, warm affected-module build, axiom
  audit, recheck, oracle startup, cases per second, peak memory and corpus size from the first full run.

## 4. Spec of what exists (read before writing a statement)

The inspected facts the executor needs, so no lane re-derives them. Anything not here is found by reading the
named files.

- **Numbers** (`crates/base/src/fixed.rs`): `mul_div(i64,i64,i64)` floors via `div_euclid`, asserts `c > 0`,
  panics on product overflow (`:100-103`; `mul_div(-1,1,1000) = -1`, proved by running it);
  `mul_div_wide` uses an `i128` product and panics on quotient overflow (`:109-110`); `try_mul_div_wide`
  returns `Err` on overflow but panics on `c <= 0` (`:116-117`); `mul_div_wide_u64` (`:126`); `ceil_div`
  (`a >= 0, b > 0`, `:134-136`) and `ceil_div_u64` (`:141-143`) avoid `a + b - 1`; `Permille::new` and
  `Signed::new` clamp while their deserializers reject (`:15-39,54-74`); `Score` saturates only on `Add`
  (`:89-95`) and has no range check on deserialize; `Curve::new` returns `None` unless 2..=8 strictly
  ascending points with checked interior products, `eval` clamps endpoints (`:182-219`). No test pins
  `mul_div(-1,1,1000)`; signed `ceil_div` is only tested at `i64::MAX / 1` (`:327`).
- **Time** (`crates/base/src/time.rs`): `SimTime(pub u32)` minutes since day 0 18:00; `plus_minutes` is a
  `const fn` that panics "simulation time overflow" (`:32-37`); fine time is `SimInstant { minute, subminute_millis
  }` whose `new` and deserializer reject `>= 60_000` (`:42-66`) but whose pub fields allow a struct literal of
  60,000. Sub-minute conversions outside base: `crates/sim/src/encounters.rs:204-212,507,519,628,637-639,667`,
  `verbs.rs:570,600-601,760-761`, `life/nerve.rs:290`, `crates/server/src/main.rs:78,95`. The protocol bans
  64-bit integers (`crates/protocol/src/lib.rs:12`).
- **Identities** (`crates/base/src/ids.rs`): content IDs are `u16` and dense per pack; runtime IDs are `u32` and
  not reused. `ItemId` is a `Vec` index (`world.rs:699`); `PlayerId` is a spawn index. Checked counters that
  panic at the maximum: scheduler `seq: u64` (`world.rs:57,337`), `wake_gen` (`relationships.rs:93,173`),
  episodes (`relationships.rs:90`, `verbs.rs:504`, `social.rs:1227`, `bridge/players.rs:16`, `bridge.rs:783`),
  injuries (`bridge.rs:456`, `battle/anatomy.rs:23`, `engine.rs:167,196`). Unchecked `+= 1` (panics under
  `overflow-checks`, generic message): `wake_gen += 1` at `social.rs:1292,1391`,
  `engine.rs:380,913`, `anatomy.rs:250`, `statuses.rs:104-105` (`encounters.rs:69`, `bridge/nerve.rs:187,288`
  and `combat.rs:747` are test code). `PartId(u8)` is cast with `as u8` unchecked
  (`battle/src/contracts.rs:19,28,31,56,84`). Only scheduler sequence and wake generation maxima are pinned by
  tests (`crates/sim/src/numeric_envelope_tests.rs:52-67`).
- **RNG** (`crates/base/src/rng.rs`): `stream(seed, tag, a, b)` keys `seed ^ sm(tag) ^ rotl(sm(a),17) ^
  rotl(sm(b),41)` into `Pcg32::new(key, sm(key))` (`:124-133`); `splitmix64` (`:114-119`); PCG32 XSH-RR with
  multiplier `6364136223846793005` (`:143,164-170`); `roll` takes one draw (`:174-176`); `range` is Lemire with
  rejection and may take several raw draws (`:179-194`). `RngTag` is append-only, pinned by
  `rng_tags_keep_the_append_only_stream_keys` (`:236-286`). The battle crate has its own `RngTag`
  (`crates/battle/src/num.rs:32-41`) keyed with `BATTLE_SPACE = 0xBA771E00` (`:46-52`) with **no** discriminant
  pin, and `crates/battle/src/effects.rs:16` draws with the raw tag `0x686974`, which is in neither enum: both
  are P0 findings for FND-09/10.
- **World** (`crates/sim`): the queue is `BTreeMap<(SimTime,u64),EventKind>` (`world.rs:65`), popped at `:396`,
  `Wake { player, generation }` dropped when stale (`:400`); the zero-time guard is
  `DECISIONS_A_MINUTE_EACH = 64` with an `assert!` (`:147,389`) that panics; `advance_bounded` charges one unit
  per event or decision (`:370-382`). Money holders: `Player.wallet`, `Group.purse` (`guilds.rs:25`), group
  and dwelling stores, sale lots, pantry, inventory, making stocks, cask batches, `crime_col()`; the accounting
  identity is checked at `world.rs:821-823` (`money_initial + sources - sinks`). `validate_invariants` is `pub`
  (`world.rs:735,740`) and restore calls it (`:289`). There are 344 chronicle kinds (`native_chronicles.rs`)
  generating `Receipt` (`receipt.rs:97-114`).
- **Session** (`crates/runtime/src/lib.rs`): `GameSession` has one `pub` field, `world`; future-causal private
  state is `turns`, `pending_inputs`, `input_log`, `slots`, `controls`, `last_order`, `next_opportunity`,
  `position`, `now`, `paused`, `observed_debits`, `encounter_resources`, `decisions` (`:23-28`); admission requires `at >= now` and strictly increasing `order` (`:55-56`),
  accepted window `opened..=cutoff` (`:165`); checkpoint format magic `A2GS`, `SESSION_FORMAT` 2.
- **Battle** (`crates/battle`): ordering `Occ { tick, phase, source, seq, what }` with derived `Ord`
  (`state.rs:358-364`); phases in declaration order Script, Expire, Upkeep, Cue, Resolve, Finish, Ready
  (`state.rs:331-339`); the fourth key is an engine insertion counter, not an event ID. Anatomy: a parent
  forest, one `parent: Option<PartId>` per part with cycles rejected (`pack.rs:576`,
  `pack_validation.rs:183-190`); `survival_lost` (`contracts.rs:113-119`); wound compatibility needs tissue
  subset, channel, depth range and part tags, and prosthetic parts take no wounds (`anatomy.rs:37-38,58`);
  detached versus destroyed (`:88,139-143`); unreleased source cancellation `remove_from_fight`
  (`anatomy.rs:243-256` to `engine.rs:895-897`). Eyes are ordinary parts
  (`content/rules/battle/bodies.kdl:254-257,333-336,376-379,461-470,508`), not an organ type. Skull Splitter:
  `content/floors/1/boss.kdl:133,289,368`; the boss-with-guards case is Illfang's sentinel and phase summons
  (`boss.kdl:19`, `pack.rs:133`, `doctrines.kdl:23`), not an escort roster. There is no loot policy in the battle
  engine (`BridgeDef.loot_claim`, `crates/sim/src/combat.rs:414,1508`).
- **Information**: `AgentView` (`crates/model/src/view.rs:32-49`), `Observation`
  (`crates/protocol/src/observation.rs:955-973`), `CombatView` (`perception.rs:18-260`), legal choices
  (`:151-211,726`), `ActionOutcome` (`observation.rs:792`), battle `Reject`/`LegalityReason` (`decide.rs:50,57`).
  There are no protocol types named Refusal or Receipt: surfaces named so in R1 map to `ActionOutcome`, the
  chronicle `Receipt` payloads (`crates/sim/src/receipt.rs`), server command receipts and the outbox. Stores
  added by the deep-simulation campaign are controller-visible: incidents (`protocol/src/incident.rs:25`),
  impressions (`impression.rs:14`), `RelationshipStatus.presumed` and `.answers` (`observation.rs:591,593`),
  `ReasonRef::Impression` and `ReasonRef::ExpectedAnswer`, `warn-a-friend` in `opportunities`.
- **Release** (`docs/RELEASE-FORMAT.md`, `crates/release`): exactly nine regular files, `release.json` plus
  `build-inputs.json`, `effective-calibration.json` and the six packs `content.pack`, `battle.pack`,
  `battle-text.pack`, `story.pack`, `codex.pack`, `telling.pack` (`schema.rs:46-50`); BLAKE3, release ID domain
  `aincrad2-release-core-v1` (`:14,110`); roster enforced by `check_roster` (`loader.rs:251-265`, `schema.rs:113-128`); limits at `lib.rs:26-35`
  (manifest 64 KiB, JSON 8 MiB, pack 32 MiB, total 128 MiB, container 65,536, items 2,000,000, string 64 MiB,
  depth 128); inspection validates the descriptor but does not require it to equal the running engine, and
  execution requires full descriptor equality (`schema.rs:69-71`, `into_execution` at `loader.rs:165-168`). Public API: `inspect`, `load`, `LoadedRelease`, `InspectedRelease`,
  `canonical_json`, `decode_json`, `validate_world_battle`; `a2-cardinal release build|inspect|verify|diff`.
  There is no release-level fingerprint function and no "list packs" function.
- **Server** (`crates/server`, `docs/OPERATIONS.md`): `command_requests` primary key `(realm, principal,
  request_id)` and unique `(realm, normalized_order)` (`schema.sql:53-54`); fencing by `SELECT ... FOR UPDATE`
  on epoch and position (`lib.rs:460-463`), takeover increments the epoch (`:172`); journal `PRIMARY KEY (realm,
  position)`; outbox `(realm, position, ordinal)` with a delivered flag, `MAX_OUTBOX_PENDING = 4096`.
  Database tests are `#[ignore]`d and need `A2_SERVER_TEST_DATABASE` and `A2_SERVER_TEST_RELEASE`; a missing
  variable panics rather than skipping (`tests/postgres.rs:13`, `live_recovery.rs:40`, `pg_client.rs:5`).
- **Gates that exist**: `make ci` runs lint, workspace build, tests, determinism, battle checks and the layout
  check (`xtask/src/ci.rs`); `battlelab check` enforces `a2-agent`/`a2-model` cannot reach `a2-sim` and
  `a2-battle`/`a2-battle-text` cannot reach `a2-sim`/`a2-content` (`check.rs:72-102`, dev edges ignored);
  `xtask` lints scan only the crates it lists (`xtask/src/main.rs:55-87`), so nothing scans `verification/`.

## 5. Sequence

Items have an ID, an owner lane, prerequisites and a proof. A phase ends when its checks pass on the merged
tree; an item from a later phase does not start before its prerequisites have merged, but independent items
start as soon as they are ready. Lanes are workers; review lanes follow X12.

| Lane | Owns (paths) | Never touches |
|---|---|---|
| `core` | `verification/lean/{lakefile.toml,lean-toolchain,lake-manifest.json,Aincrad.lean,Aincrad/Semantics,Aincrad/Audit}`, `verification/adapter/src/{main,wire,evidence}.rs`, `verification/protocol/`, `verification/tools`, `Makefile` targets | other lanes' domain folders |
| `hooks` | the read-only `pub fn`s and parity tests of X6 in `crates/{sim,runtime,battle}` | everything in `verification/` |
| `found` | `Aincrad/Foundation`, `Aincrad/Proofs/Foundation*`, `adapter/src/drivers/foundation.rs`, `corpus/foundation` | the wire |
| `conformance` | `adapter/src/{compare,trace,shrink,profiles,coverage}.rs`, `corpus/mutations` harness | domain drivers |
| `world` | `Aincrad/{World,Time}`, `adapter/src/drivers/{world,time}.rs`, `{contracts,transitions,extraction}/{world,time}.json` | battle, release, info |
| `battle` | `Aincrad/Battle`, `adapter/src/drivers/battle.rs`, `{contracts,transitions,extraction}/battle.json` | world, release |
| `release` | `Aincrad/Content`, `adapter/src/drivers/release.rs`, the independent reader, `corpus/releases` | world, battle |
| `info` | `Aincrad/Information`, `adapter/src/drivers/info.rs`, `surfaces.json` sections, `corpus/paired` | battle internals |
| `durability` | `Aincrad/Durability`, `adapter/src/drivers/server.rs`, `verification/drills` | model files of others |
| `compose` | `Aincrad/Composition`, `corpus/regressions`, the full R8 matrix | domain definitions |
| `dossier` | `adapter/src/{dossier,policy,reproduce}.rs`, `docs/VERIFICATION-*.md` | Lean statements |

**P0 Ground (coordinator, one lane, no code).**
- G0.1 Baseline record: commit, source and release identities, retained artifact bytes, executable digests,
  target, toolchain, profile, features, format versions, and every command of §3 with its actual result; each
  failure as `baseline-failure` with reproducer. Reproduce the earlier battle-audit examples (Skull Splitter,
  decapitation, eyes, tide) without assuming they still fail.
- G0.2 Inventories from actual symbols: `transitions` (every public command, ordinary verb, daily work, episode
  completion, condition expiry, violence, group change, death handler, combat settlement, restore, direct
  helper), `surfaces` (R1 INF classes) and `extraction` (production field to spec field, or omitted with
  reason). Mechanical discovery flags new enum variants and symbols; it is not a whole-program effect analysis
  and its review is retained as a named assumption.
- G0.3 `git mv campaign-lean.md docs/CAMPAIGN-LEAN-VERIFICATION.md` as the campaign's first commit; decision
  entries D122+ for X1 to X14, and the `reference-v1` profile (exact approved semantic
  profile: same-instant semantics table of R3, the X8 mappings).
- G0.4 Loop timings. Exit: every scoped area has an owner and entry points; baseline failures reproducible or
  explicitly unexecuted; no tuning occurred.

**P1 Spine (lane `core`, serial, width 1).**
- S1 Lean package, toolchain pin, the X4 gates, `make verification-check`, `make verification-negative` with
  fixtures kept outside the accepted closure (direct and transitive `sorry`, custom axiom, `ofReduceBool`, missing
  theorem, changed statement, malformed wire record, unknown profile).
- S2 The vertical slice, before anything parallelizes: exact negative floor division and a checked overflow in
  Lean (theorem under the allow-list); the actual Rust `mul_div` called through the adapter and compared over the
  wire; a literal wire fixture; the floor-to-truncation mutation detected by a named check; a retained evidence
  record. Exit: all of that passes, the negative fixtures are rejected for the intended reasons, and normal
  engine execution still has no Lean dependency.

**P2 Foundations (width 3).**
- H1 `hooks`: the X6 commit; re-record the semantics ID. Prereq P1 S1 (to know the extraction needs); proof:
  parity tests plus `make determinism` hashes equal before and after.
- F1 `found`: FND-01 to FND-10 (R1), full-width vectors, small-width exhaustive analogues, bit-level RNG model
  with request vectors, the P0 RNG findings classified. Prereq S2.
- C1 `conformance`: transition and trace modes with no resynchronization, strict parsing, profiles,
  unsupported-feature handling (an unsupported variant cannot become a model refusal), extraction and
  transition coverage checks, deterministic corpus recipes, shrinking that keeps the original case. Prereq S2.
  Exit of P2: floor/truncation and overflow-policy mutations detected; a delayed divergence found without
  resynchronization; an omitted projection field fails coverage; the adapter calls production code and
  contains no duplicated model.

**P3 Domains (width 4, after C1).**
- W1 `world`: WLD-01 to WLD-09, WLD-12 primitives and frame lemmas; effect algebra; every inventoried
  currency/item holder; exploration of ownership, transaction, commitment, membership, death, invalid input.
  Then W2: TIM-01 to TIM-12 (queues, session, restore, budgets, stale wakes, retained battle, shared-instant
  profile). Prereq C1, H1.
- B1 `battle`: BTL-01 to BTL-06, BTL-13 to BTL-15 and the anatomical part of BTL-18; then B2: BTL-07 to BTL-12,
  BTL-16 to BTL-18 (targeting, sources, decisive event, attribution, settlement). Prereq C1.
- R1 `release`: REL-01 to REL-12, the independent reader (prescribed in Lean, reading the retained pack bytes
  and never calling `a2-content`'s decoder), strict negative parsing, cross-pack checks, generic validator
  proofs, designated instance proofs. Prereq C1.
- I1 `info`: INF-01 to INF-04, INF-08 to INF-10, INF-13 over native `AgentView`, external `Observation`,
  recipient publication and the deep-simulation stores; field-level surface coverage; positive controls
  (an empty projector must fail); content-access audit (X9). Prereq C1.

**P4 Second tranche (width 3).**
- I2 `info`: BTL-19, INF-05 to INF-07 over the battle surfaces. Prereq B2.
- D1 `durability`: TIM-13 to TIM-15, INF-11 abstract protocol; and the drills of O2 at each failure boundary
  (A41 to A44). Prereq W2, R1 subject-binding interface.
- RV `review` lanes: one per domain as its statements stabilize (X12).

**P5 Composition (lane `compose`, width 1 plus review).** WLD-10 to WLD-12, BTL-20, INF-12, CMP-04 and CMP-05;
prove the selected model compositions; run all 50 rows of R8 with their minimally different controls; native
trauma/condition/death callbacks around retained encounters, irreversible body loss across restore, private
causes in public receipts. Exit: every row has actual evidence, every registered in-scope effect has closure,
and no component proof is presented as a composition proof without the connecting lemmas.

**P6 Hardening (width 2).**
- K1 `dossier`: dossier writer and reader, subject-binding validation, pure policy evaluator, reproduce
  command, comparison of two engine builds against the same profile (R7).
  Subject nomination: build the release from `content/` with `a2-cardinal release build` at the closing
  commit and the release-profile `worldlab` at the same commit, and archive both under
  `.work/evidence/subject/` by digest; the adapter-linked engine is recorded separately (X2).
- K2 docs: `docs/VERIFICATION-CONTRACTS.md`, `-TRUST.md`, `-OPERATIONS.md`; the contract changes written up in
  `DECISIONS.md`; `AGENTS.md` and `docs/STRUCTURE.md` gain `verification/`; the debt register current.
  Exit: wrong release, executable, adapter, spec, corpus, toolchain, feature set or an incomplete required
  result prevents a passing policy result; an unsigned dossier is never described as an attestation.

**P7 Optimization and polish (width 2).** Only now: measure cold and warm proof build, audit, recheck, oracle
start, cases per second, peak memory and corpus size; set the profile's budgets from the measurements; parallelize
independent seeds and modules with results ordered by case identity (never by completion order); decide
X13; delete dead generators and stale mutants (`dead-code-archaeology`); `deslop` the tool. Exit: budgets
recorded and met; the loop commands of the charter under their thresholds.

**P8 Close (coordinator only).**
1. `make ci` once, then `make verification-full PROFILE=reference-v1` and `make verification-drills`.
2. Clean proof recheck from a fresh clone of the pinned inputs; independent rerun of the dossier
   (`make verification-reproduce`) in a second worktree.
3. Run `ultrareview` over the diff since `9427d2f6`; fix its P1 and P2 findings.
4. `make determinism` hashes equal to the baseline (R7); `battlelab check`; the compiler-free consumer graph test.
5. Write `verification/REPORT.md`: coverage by domain, accepted theorem count, nonstandard axiom count, mapped
   versus unmapped transitions, surfaces and fields, completed exhaustive domains, mandatory-mutation
   detection, drill results, reproduction success, loop cost, defects and ambiguities resolved, the debt
   register. Fast-forward `main`.

## 6. Acceptance (every proof is a command; nothing waits on a person)

| Deliverable | Proof |
|---|---|
| D1 | `make verification-check` exits 0 and prints the registered theorem count and zero non-allow-listed axioms; `make verification-negative` exits 0, each fixture rejected by its intended gate |
| D2 | `a2-verification contracts check` exits 0: every ID of R1 has a register entry with the fields of R10; no entry collapses evidence classes into one flag; no `reviewed` statement lacks `reviews/<id>.md` |
| D3 | `make verification-smoke` exits 0; `a2-verification coverage check` exits 0 (no unmapped in-scope variant, no unclassified surface field) |
| D4 | `make verification-full PROFILE=reference-v1` exits 0; `a2-verification matrix check` (all R8 rows have evidence) and `a2-verification mutations check` (every R6 row detected by its detector, not by a compile error) exit 0 |
| D5 | `make verification-drills` exits 0 with the container of O2 removed afterwards; a missing database configuration fails it |
| D6 | `make verification-release RELEASE=<abs path> ENGINE=<abs path> PROFILE=reference-v1 EVIDENCE=<new dir>` exits 0; `make verification-reproduce EVIDENCE=<dir>` exits 0 from a second worktree; the negative dossier tests (wrong release, binary, spec, corpus, profile, a missing required result) exit 0 by failing the policy |
| D7 | `make determinism` seeds hash as at P0; `cargo test --profile iteration-test -p a2-worldlab --test consumer_graph`; `battlelab check`; `git diff 9427d2f6 -- crates` contains only the X6 hooks, parity tests and O1 safety fixes; root `Cargo.toml`/`Cargo.lock` unchanged |
| D8 | `docs/VERIFICATION-*.md` and `verification/REPORT.md` exist and each claim in the report cites a retained record; `docs/DECISIONS.md` has D122+ |

A report entry is `pass`, `fail`, `not-run`, `inconclusive`, `unsupported` or `not-applicable` with a
profile-level reason. A command exits 0 only when every requirement it was asked for is `pass`. A known baseline
failure is shown distinctly but blocks any claim that relies on it.

## 7. Contract changes

- **Pre-authorized:** the new top-level `verification/` tree and its separate Cargo workspace; `Makefile` targets
  (`verification-check|negative|smoke|full|release|case|reproduce|drills`), `.gitignore` entries
  (`verification/lean/.lake/`, `verification/adapter/target/`, `.work/evidence/`); the X6 read-only hooks and their
  parity tests (each is a semantics-ID change, recorded); O1 safety fixes; new docs; `AGENTS.md` and
  `docs/STRUCTURE.md` layout lines for `verification/`; `docs/DECISIONS.md` D122+.
- **Forbidden:** any change to gameplay semantics, balance, calibration, content or pacing; `docs/NUMERIC-
  ENVELOPE.md`; the wire/save/pack/run/protocol/release formats (except where an O1 fix demands it, which is a
  decision-log line and a format bump per `docs/STRUCTURE.md` §4); root `Cargo.toml`, `Cargo.lock`,
  `rust-toolchain.toml`; a dependency on Lean, the adapter, a database or network library in any production
  crate; Lean, FFI or generated Lean in the simulation loop; `LoadedRelease` behavior; putting evidence inside
  the nine-file release directory; a hosted CI workflow; a signing scheme.
- Every contract change made is a line in the decision log and a D-entry, and is listed for the owner.

## 8. Non-goals

A universal implementation-refinement proof (the relation of R2 is only *tested*); a proof of the KDL compiler
(Cardinal's output is the input; its defects are found by independent artifact inspection); tuning, balance,
narrative quality or any claim about cooperation, survivability or economy; browser and MCP clients; a second
game in Lean (model a calculation exactly only when its arithmetic or observable semantics is a registered
contract); proofs about heuristic utility scores; statistical independence or fairness of the RNG; wall-clock,
CPU, cache, traffic-analysis and denial-of-service side channels; PostgreSQL, filesystem or hardware correctness;
cryptographic proof of BLAKE3; authenticated publisher attestation; Kani or Verus runs as a substitute for a Lean
obligation (they may be kept as supplementary evidence). An idea outside this list is dropped, not queued.

## 9. Risks and their guards

- **A vacuous theorem.** Guard: every high-impact theorem keeps a satisfiable positive witness and a
  deliberately weakened model that must fail (R6); statements are reviewed by X12 lanes after elaboration with
  fully qualified names and their semantic dependency closure fingerprinted.
- **The adapter becoming a second engine.** Guard: it calls production functions, extracts state, encodes
  results, and never decides legality, repairs an invariant or derives an expected answer from an actual one;
  `coverage check` and a mutation of the adapter itself (R6, "harness mutation") test this.
- **Exporter fidelity.** Guard: R7's four stages; a second call to the Rust decoder is not an independent reader.
- **Resource exhaustion in Lean kernels.** Guard: per-definition certificates assembled by proved composition
  lemmas; a resource-exhausted check is `inconclusive`, never a native-substitute `pass`.
- **Identity churn.** Guard: X1 and X6; every rebinding is recorded and downstream evidence regenerated.
- **State-space blowup.** Guard: named shards that must all finish; timeouts never shrink a domain silently.

## 10. Reference

### R1. Obligations (stable IDs; each gets a register entry, statement, witness, mapping and evidence)

**Foundation (FND).**

| ID | Obligation | Edge cases |
|---|---|---|
| FND-01 | Checked integer ops return the exact result in their declared domain, else the correct failure class | signed minima/maxima; overflow before clamp; division constraints |
| FND-02 | Positive-divisor helpers floor, including negative dividends; narrow and wide products are distinct contracts | `floor(-1/1000) = -1`; `mul_div` vs `mul_div_wide` |
| FND-03 | Nonnegative ceiling division exact; positive work has positive rounded duration | zero work; max unsigned; no `a+b-1` |
| FND-04 | Permille/signed constructors and decoders have their different clamp/reject contracts; `Score` saturates | boundary ±1; malformed wire; score overflow |
| FND-05 | Curves: ordered points, safe interior products, interpolation, endpoint clamp | extreme endpoints; 2 and 8 points; duplicate x |
| FND-06 | Time conversion keeps units and rejects impossible deadlines/fractions | `u32` max; 59,999/60,000; the pub-field bypass of `SimInstant` |
| FND-07 | Identity allocation fresh within its lifetime; no silent wrap or live-generation reuse | last representable ID; tombstones; the unchecked `+= 1` sites of §4 |
| FND-08 | Ordered/bounded sequences keep order and never silently truncate | empty; exact capacity; capacity+1; duplicates; every overflow API |
| FND-09 | RNG stepping and key construction match the declared bit-level algorithm and the append-only tag contract | full-width seeds; rotations; wrapping multiply; range rejection (several raw draws); the unpinned battle tags and raw tag `0x686974` |
| FND-10 | A transition's random-request sequence is reproducible and unrelated streams do not advance each other | trace on/off; an extra draw elsewhere; key aliasing |

Distinguish key uniqueness, stream-state separation and statistical independence; promise only the first two
under the actual stream-key assumptions. Bounded-range rejection that exhausts a fuel bound is `inconclusive`.

**World (WLD).**

| ID | Obligation | Qualification |
|---|---|---|
| WLD-01 | Initialization establishes all registered invariants for accepted content/setup | invalid inventories rejected, not repaired |
| WLD-02 | Every live unique item has exactly its permitted location and consistent owner/equipment references | historical references are not a second location |
| WLD-03 | Transfers preserve currency accounting; sources/sinks recorded exactly once | `initial + minted = holdings + sinks`; wallets, purses, stores, lots, crime holdings; fees, refunds, rewards |
| WLD-04 | Inventory transformations consume/produce exactly their declared quantities and identities | crafting, stacks, trade, loot, treatment, destruction |
| WLD-05 | Each atomic primitive commits its full effect or follows its exact failure contract | a whole `Turn` is not assumed atomic; a prior instant act may persist |
| WLD-06 | A terminally dead player cannot start a voluntary action or be restored implicitly | released effects, settlement, inheritance, history remain |
| WLD-07 | Location, episode participation and encounter ownership are mutually consistent | party/raid overlap only where represented |
| WLD-08 | Commitments have valid transitions and one terminal settlement per identity | kept, broken, withdrawn, void, declined, expired are distinct |
| WLD-09 | Membership/consent respect capacity, authority, eligibility, explicit agreement | forced effects are not consent |
| WLD-10 | World/battle import and settlement preserve body, equipment, injury, resource and ownership relations | no duplicate owner while an encounter holds the live body |
| WLD-11 | Death, loot, reward, encounter settlement idempotent at their causal identity | reapplying settlement is not replaying an ordinary action |
| WLD-12 | Frame and composition lemmas preserve unrelated state and all invariants across finite traces | every inventoried in-scope constructor |

An aggregate `Valid` is split into named predicates (identity, owner uniqueness, money, referential integrity,
lifecycle, queue, body, source, observation policy, session ownership); initialization establishes each, each
constructor preserves what it can affect plus frame lemmas, then induction. `Valid` may not mean "the next step
is valid" and no important precondition lacks a satisfiable witness.

**Time and durability (TIM).**

| ID | Obligation | Interpretation |
|---|---|---|
| TIM-01 | World queue pops the minimum eligible `(time, seq)` with unique sequence allocation | freshness and overflow explicit |
| TIM-02 | Battle queue uses the approved phase/source/seq ordering | same-tick insertion rules modeled; no global key-monotonicity assumed |
| TIM-03 | Committed time and the execution frontier never move backward | stale records never rewind |
| TIM-04 | Stale generation-tagged work cannot perform the superseded effect | removing the entry is not a no-op on all state |
| TIM-05 | At most one committed resolution per scheduled occurrence identity | a later distinct occurrence is valid |
| TIM-06 | Episode completion, leader replacement and interruption preserve ownership and order | lowest-ID tie-breaks; non-joining members; death during shared work |
| TIM-07 | Positive-duration work and the decision guard prevent unbounded zero-time processing, or give the specified failure | a guard panic is not progress |
| TIM-08 | Fine-time cutoffs, ordering, exclusive expiry, supersession and authority generation follow the session contract | client timestamps never replace order |
| TIM-09 | Missing input uses the live standing behavior without blocking others | the legacy laboratory lockstep is different |
| TIM-10 | Splitting advancement into adequate budgets preserves the normalized trace and final causal state | diagnostic yields allowed; admitted schedule fixed |
| TIM-11 | Checkpoint/restore retains every future-causal field and reproduces the suffix under the same inputs | world hash equality alone is insufficient |
| TIM-12 | Retained battle work interleaves with world events at the right instant and settles exactly once | callbacks while the encounter is removed for stepping |
| TIM-13 | Abstract journal/fence transitions admit only the current epoch and expected position, contiguous history | storage atomicity is an explicit assumption |
| TIM-14 | Deduplication yields at most one committed application per scoped request identity | same ID, different payload is a conflict; received is not applied |
| TIM-15 | Only committed outputs publish; recovery preserves receipts/outbox identity; redelivery allowed | at-least-once, not exactly-once delivery |

"Exactly once" is stated as "at most one committed effect for this request/settlement identity"; liveness only
under a finite workload, adequate budget, resumed execution and available storage. A lost commit acknowledgement
is *unknown outcome*, not rollback: the speculative session is discarded and rebuilt from committed storage.

**Battle (BTL).**

| ID | Obligation | Scope |
|---|---|---|
| BTL-01 | Accepted anatomy has valid references, permitted attachment and well-formed survival/capability rules | cycles, dangling parents, empty groups, invalid mounts |
| BTL-02 | Removal propagates through the subtree and recomputes survival dependencies | nonvital neck above a vital head |
| BTL-03 | Survival follows the declared creature rule, not a head/vital-tag shortcut | single, redundant, construct, headless; the grouped-vital `observed` clause |
| BTL-04 | Wounds require compatible anatomy, material, tissue, mechanism, eligible organs | no fracture on a vine; no repeated destruction of one eye |
| BTL-05 | Local injuries alter only declared capabilities and dependencies | eye loss does not suppress casting |
| BTL-06 | Detached tissue no longer contributes physiology; stump trauma and dropped equipment apply once | no duplicated bleed |
| BTL-07 | Restricted targeting selects an eligible specific part; preferred targeting differs | headless, multiheaded; target gone during wind-up (`None`, not retarget) |
| BTL-08 | Actual contact is distinct from intended target | interception, graze, armor stop |
| BTL-09 | Every affected target meets its own spatial/selector contract at validation | secondary row targets; movement during wind-up |
| BTL-10 | Ability instances keep source identity and the intended sharing of clocks/resources | two Bite definitions; clock-generation rebinding (X8) |
| BTL-11 | Losing a required source/capability invalidates the unreleased action and future starts | tail severed in startup; disarmed weapon |
| BTL-12 | Released effects follow their authored lifecycle after source loss or death | projectile survives; sustained beam may not |
| BTL-13 | Equipment use requires real mounts, grip, held/stowed state, source availability | two-handed draw with injured hands |
| BTL-14 | Injury/treatment/body state survives battle-world-battle without implicit healing or identity reassignment | bleeding control vs fracture care |
| BTL-15 | Extraction, severed-part loot and rewards consume eligible identities at most once | crippled is not extracted |
| BTL-16 | True boss defeat emits the decisive milestone once and applies the tide rule before the next affected decision | from maximum opposing tide; guards remain; false death; phase change; two bosses |
| BTL-17 | Reward, kill, phase-learning and morale attribution follow actual target, side, origin and observation | friendly fire; guard final blow; delayed bleed; unwitnessed phase |
| BTL-18 | Settlement terminates under its ranking/bounds and restores body/source/equipment invariants | reaction caps; chained deaths |
| BTL-19 | Sensory impairment restricts observation and legal-choice presentation without fabricating knowledge | blindness, hearing, remembered positions; the species/threat `observed` clause |
| BTL-20 | Record/trace mode and the world/live/laboratory bridge do not alter selected combat semantics | compare causal events and carryover, not wording |

**Release and content (REL).**

| ID | Obligation | Scope |
|---|---|---|
| REL-01 | Structural acceptance implies declared ranges, references, graph invariants | every in-scope variant; all accepted body shapes |
| REL-02 | Semantic acceptance implies compatible source/target/effect/material/survival contracts | positive witnesses; reject inconsistencies |
| REL-03 | Cross-pack acceptance preserves mirrors, IDs, fingerprints, calibration stamps | all six packs; no presentation-to-causality backdoor |
| REL-04 | The abstract decoder charges actual elements, strings and nesting before construction and shares budgets | zero-size elements; misleading length hints; multi-pack totals |
| REL-05 | Decoding/manifest parsing rejects wrong formats, duplicate/unknown fields, malformed integers, trailing bytes | duplicate keys after escape decoding; full signed/unsigned ranges |
| REL-06 | The restricted canonical JSON encoder has a unique representation for accepted values | UTF-16 key order; exact integer domain |
| REL-07 | The loader enforces the exact role/file roster and length/digest bindings | missing/extra, symlinks, swapped pack, changed manifest |
| REL-08 | Verification, decoding, execution and archival copy use the same retained bytes | no re-open-and-replace gap |
| REL-09 | Execution requires exact approved engine/content/time compatibility; inspection is not approval | format equality alone is insufficient |
| REL-10 | Loading introduces no calibration change, RNG use, scheduling or hidden source fallback | compiler-free consumer; relocated artifact |
| REL-11 | Supported encode/decode and snapshot relations preserve canonical state and reject incompatible versions | no migration of old saves |
| REL-12 | Checker results and instance certificates identify their exact input, assumptions, coverage and checker/proof identities | wrong release; omitted feature; stale proof |

Three validation layers stay separate: structural, semantic, release. Structural acceptance is not production
approval. BLAKE3 correctness and collision resistance are named trust assumptions; equal digests are never proved
to be equal contents.

**Information (INF).**

| ID | Obligation | Scope |
|---|---|---|
| INF-01 | Every controller-visible field has a policy class, provenance, precision and ordering rule | new field/variant fails coverage until classified |
| INF-02 | Authorized-state equivalence implies equal observation in the formal projector | equivalence defined independently of that projector |
| INF-03 | Decision results depend only on permitted view, content, memory and randomness | hidden reads through content, caches, helpers, globals (X9) |
| INF-04 | Belief projection preserves belief, never replaces it with hidden truth | false gossip, wrong maps, false accusations |
| INF-05 | Sensory loss reduces only the channels/precision the policy removes | hearing and memory remain; visual anatomy does not survive blindness by accident |
| INF-06 | Legal-choice presentation leaks nothing through membership, count or target detail | observable candidates vs authoritative validation |
| INF-07 | Refusal/result messages disclose no more than the declared consequence policy | hidden trap/phase/target existence not revealed by a reason |
| INF-08 | Learning and provenance reveal only witnessed, remembered or communicated events at permitted precision | lie event IDs and learned-event pointers are not omniscient journals |
| INF-09 | Equal normalized commands receive the same validation regardless of controller kind | no human-only mechanics |
| INF-10 | Observer instrumentation and presentation cannot mutate causal state or streams | headless vs full trace; prose; inspector reads |
| INF-11 | Publication and receipts stay scoped to the principal, actor, authority generation and committed history | revoked grants, stale cursors, another principal's request identity |
| INF-12 | Composed observation traces satisfy the disclosure policy across actions, restore and control changes | explain every permitted divergence after an informative event |
| INF-13 | A told incident, an impression and a presumed entry are the holder's claim: they never reveal the act's truth or the other's real knowledge | copies of one root are one piece of evidence; the holder's presumption is never corrected from truth |

Surfaces classified: `AgentView`, `Observation`, `CombatView`, legal-choice and anatomical-choice payloads,
`ActionOutcome` and battle rejects, chronicle receipt payloads exposed to players, server receipts and journal,
`opportunities`, recipient publication. Classes: public rules, own state, authorized perception, remembered
observation, sourced belief, explicitly shared, intentional consequence disclosure, privileged diagnostic truth.
Include IDs, ordering, presence/absence, list lengths, generation counters and precision. Outcomes may
legitimately reveal information (a trap damaging an actor): model them as disclosure events; prove equivalence
only until an authorized distinguishing event occurs. Every information report lists the excluded side channels.

```text
LowEquivalent(a, w1, w2, policy) -> observe(policy, a, w1) = observe(policy, a, w2)
same subjective view /\ same permitted static knowledge /\ same controller memory /\ same decision randomness
    -> same decision result
```

**Coupling (CMP)** are integration obligations, not Lean theorems about an unverified adapter:

| ID | Obligation | Acceptance evidence |
|---|---|---|
| CMP-01 | Wire and adapters preserve registered fields, units, identities, result classes | literal fixtures, negative wire cases, extraction audit, boundary comparisons |
| CMP-02 | Each in-scope implementation transition/variant maps to a model transition or blocks that coverage profile | exhaustive enum handling; no wildcard-success path |
| CMP-03 | Trace conformance detects the first mismatch without resynchronization | delayed divergence and checkpoint-corruption tests |
| CMP-04 | Required semantic mutations are detected by their nominated contracts/tests | mutation report with expected detector |
| CMP-05 | Composition tests cover world/battle/session/restore information and ownership boundaries | the R8 matrix and same-input traces |
| CMP-06 | A dossier is reproducible and cannot be reused for another subject or weaker claim | independent rerun; wrong-subject negative tests |

### R2. Evidence classes and the completion statement

| Class | Means | Does not imply |
|---|---|---|
| `model-proof` | Lean proved the named theorem about the specified model and assumptions | all implementation paths implement the model |
| `instance-proof` | Lean checked a closed property of one exactly identified formal input | that input was extracted faithfully from production bytes |
| `checker-run` | the identified executable checker accepted specific bytes/terms | a kernel-checked proof |
| `conformance` | the named implementation matched the model on the recorded cases | universal refinement or full-width coverage |
| `bounded-exhaustive` | every case of an enumerated finite domain was checked | correctness outside it |
| `recovery-drill` | a real storage/host scenario produced the required durable behavior | correctness of PostgreSQL, hardware, networks, or every crash schedule |
| `mutation-detection` | injected semantic errors were detected by the nominated check | detection of every possible error |

A contract record keeps these separately; there is no single `verified` flag. The refinement target is only
*tested*: for concrete state `c`, model state `s`, projection `alpha`, input translation `beta` and trace
normalization `N`, if `R(c,s)` and `implStep(c,i) = (c',tr_c)` then there should be `s'`, `tr_s` with
`modelStep*(s, beta(i)) = (s',tr_s)`, `R(c',s')` and `N(tr_c) = tr_s`, with explicitly justified internal steps
only. After the campaign the project may say: *for the registered contract set and specified profiles, Lean
checks the listed model theorems under the published axiom policy; the identified engine build and release
passed the recorded conformance, adversarial, recovery and negative-artifact suites; remaining implementation,
extraction, compilation, storage and specification assumptions are listed.* It may not say "the game is
formally verified", "all Rust executions satisfy the theorems", "the port is equivalent" or "the release is
secure". Stable boundaries versus internal transitions are named per invariant; stuttering is allowed only for
named steps that leave the observation and future-causal abstraction unchanged.

### R3. Semantic model rules

The step result is `Applied | Refused | Yielded | Ended | IntegrityFailure`. `Refused` may change state (an
instant act, an attempt counter, a documented charge may persist); a failed atomic transfer may not debit one
party only. An integrity failure (a Rust panic, which may follow speculative mutation) is not a refusal, a wait
or a stalemate: the adapter records a fatal boundary and discards that instance. Numbers use mathematical `Int`/`Nat` with
explicit checked conversions; bit-vector semantics only for intentionally modular operations (RNG); evaluation
order and overflow-before-clamp are preserved. The `reference-v1` same-instant table (input admission, boundary
application, battle phases, source invalidation, death settlement, encounter-end) is recorded in P0 from source
and documents; do not serialize simultaneous attacks in a way that removes legitimate mutual kills, and do not
invent simultaneity the ordered phases do not give. Four scheduler layers (world, battle, session,
durability) are never covered by one theorem; their composition is P5.

### R4. Verification wire and adapter rules

Strict JSON Lines, version-tagged, exact decimal strings for every potentially wide integer, explicit units,
externally named variants, deterministic field order; reject unknown versions, fields, duplicate keys, extra
records, malformed numbers and oversized or deep payloads; literal valid and invalid fixtures are written
independently of both encoders (`verification/protocol/fixtures`). An unsupported model feature is distinct from
an invalid game action and can never become an agreeing refusal. A protocol failure, crash, missing output,
timeout or exhausted exploration budget fails the check or marks coverage incomplete. Output carries semantic
profile, implementation identity, case identity, content binding, pre-state projection, normalized input,
result class, ordered events, post-state projection and random requests. Projections keep every field needed for
the theorem and for future behavior compared (a projection without source or clock generations cannot support a
source-generation contract); omissions are recorded in `extraction/<domain>.json`. The protocol is
verification-only: not a replacement for `a2-protocol`, not a player API, no schema-generation campaign.

**Modes.** *Transition:* both sides start from independently validated equivalent preconditions, apply one
operation, compare the complete selected result. *Trace:* initialize each side once, advance both through the
same inputs, never overwrite the model state with production state; stop and keep the first mismatch. A
resynchronizing replay is labeled diagnostic and never counts. Compare canonical bytes against the
implementation's own uninterrupted/restored run for serialization; compare semantic projections across
languages. **Randomness:** injected random inputs only at boundaries that explicitly support them (the proof is
conditional on them); also seeded traces with the real RNG where Lean computes its own expected keys and draws and
both requests and values are compared; production RNG output is never fed to the oracle. Frozen decision logs
focus on resolver semantics and do not establish decision-policy conformance: record which lane produced each
result. **Determinism of the tool:** results are ordered by case identity, never worker completion order.

### R5. Exploration ladder and starting profile

| Level | Required report |
|---|---|
| Literal examples | exact input/output, classification, contract IDs |
| Full-width boundaries | boundary matrix, named error or value, implementation result |
| Small-state exhaustive | generator, bounds, transition alphabet, depth, explored count, completion status |
| Property-generated sequences | generator version, fixed seeds, constraints, case count, shrink path |
| Authored battle/world scenarios | release identity, scenario, seed/input log, compared boundaries |
| Recovery/fault drills | exact fault point, committed position, receipts, outbox, restored state |

Starting small-state profile: at least two actors and two unique items; wallet and quantity values including
zero; queues of up to three events with tied times and stale/current generations; bodies of up to four nodes
with parent/subtree and redundant-survival cases; depth two successive transitions plus restore/retry, then at
least five where feasible. These are coverage requirements, not proof cutoffs; the complete finite domain is
recorded before a result is called exhaustive, and a timeout never shrinks it silently (a reviewed profile
revision may split it into named shards that must all finish). State deduplication preserves future-causal
information: sequence counters, generation history, RNG identity, consumed rewards and pending plans.

### R6. Required semantic mutations (each compiles and runs; each names its detector)

Floor-to-truncation arithmetic; skipped overflow; swapped tie-break; ignored stale generation; double wallet
credit; item duplicated across locations; partial transfer; dead actor starting a new action; double commitment
settlement; lost pending input on restore; guard reset by a yield; head-target fallback to torso; post-sever
unreleased attack; released-projectile overcancellation; repeated eye destruction; detached-tissue bleed;
repeated extraction; duplicate boss surge or reward; guard-kill boss credit; wrong recipient; hidden-health
legal-choice leakage; false-belief replaced by truth; refusal-message leak; acceptance of an extra release file;
oversized zero-size container accepted; reuse of a stale attestation; and a **harness mutation** that breaks the
adapter or comparison itself. A mutation killed by a compile error is not detection. A deliberately weakened
theorem must fail the statement/coverage gate even if its weakened proof is valid. A second independent set of
challenge fixtures is not used to tune the adapter or model in the same change; a challenge that becomes a
regression is replaced by a new one.

### R7. Content extraction, release and dossier

First implementation may export a verification-only content representation from `LoadedRelease`; its acceptance
means only that Lean accepted what that exporter produced. Close the gap in stages: (1) exhaustive field-mapping
registry, each field modeled, parsed-but-unmodeled or unsupported, unknown ones failing closed; (2) an independent
version-specific reader of the frozen pack formats that traverses every encoded field and charges the real decode
structure (opaque only where framing is unambiguous and absence of semantic effect is justified); (3) compare its
projection with the Rust export for every accepted release and negative fixture; (4) prove the Lean validator's
soundness over the decoded representation. A generic validator theorem, a checker run and an instance proof are
three different records. Kernel-checked instance proofs are mandatory for the showcase fixtures and the
high-impact static release obligations of the coverage profile; other release-wide checks remain checker-run
evidence. The filesystem model states its trusted-parent and immutable-buffer assumptions
(`docs/RELEASE-FORMAT.md`). A different implementation (a future port) uses the same profile identity with its
own execution subject; it never impersonates the Rust descriptor.

**Dossier** (`<release>.verification/`, never inside the nine-file release): `verification.json` (canonical
manifest), `contracts.json`, `proof-report.json`, `conformance-report.json`, `content-report.json`,
`recovery-report.json`, `mutation-report.json`, `trust.json`, `reproduce.json`, `files.json` (lengths and
digests of every evidence file), `cases/`, `logs/`. Manifest field groups: closed format and protocol versions;
subject release (ID, manifest digest, payload identities, calibration binding, engine requirement); subject
execution (executable digests, target, toolchain, profile, features, linked engine identity, nominated-build
parity evidence); specification (source closure digest, statement and semantic-definition closure digest,
contract-set digest, profile digest); proof environment (toolchain pin, dependency manifest, checker identities,
axiom policy, requested and completed rechecks); adapter and extraction digests and independent reader
identity; workload (corpus and generator digests, seeds, input logs, finite domains, depths, actual counts,
filters, limits); per-contract results by evidence class with a mechanically derived summary; assumptions and
known failures; reproduction (immutable inputs, exact commands, environment, exit results); evidence integrity.
Creation time and host are provenance, not freshness. Changing the release, executable, relevant features,
definitions, statements, axiom policy, adapter, extraction map, reader schema or corpus invalidates the affected
evidence; a proof refactor that keeps definitions and statements rechecks its closure and may reuse unaffected
implementation evidence only under a documented dependency rule, never by filename or ancestry. The policy
evaluator is pure and development-only. The dossier is an evidence manifest, not an authenticated attestation.
The `ENGINE` argument of `verification-release` must not label a library test process as that executable:
either the nominated executable is driven through a supported adapter boundary, or the adapter-linked build is
recorded separately with parity evidence; server drills use the actual server executable.

### R8. Adversarial scenario matrix (each row: concrete instances at implementation time, a minimally different valid control, evidence)

| Case | Scenario | Required result | Contracts |
|---|---|---|---|
| A01 | Negative fixed-point quotient | floor not truncation; exact invalid-divisor behavior | FND-01/02 |
| A02 | Product overflows before a later clamp or division would fit | narrow helper fails; wide helper follows its own contract | FND-01/02 |
| A03 | Maximum unsigned duration/seed; invalid subminute fraction | correct rounding/RNG bits; invalid time refused or fails as specified | FND-03/06/09 |
| A04 | Sequence/generation at its final representable value | no silent wrap to a valid identity | FND-07, TIM-04 |
| A05 | Exact-capacity and capacity+1 semantic sequences | no dropped actor, wound candidate, item or event | FND-08, CMP-01 |
| A06 | Transfer retry; same request ID with different payload | one committed transfer; conflict rejected | WLD-03/05, TIM-14 |
| A07 | Item equipped, traded and dropped through an interrupted action | one valid owner/location at stable boundaries | WLD-02/04/07 |
| A08 | Player dies with a queued new action and a released projectile | new action cannot start; projectile obeys release policy | WLD-06, BTL-11/12 |
| A09 | Shared-episode leader dies; some members did not join the raid | correct successor/order; no stranded or duplicated episode | WLD-07, TIM-06 |
| A10 | Commitment expires while another action starts | exact cutoff; one terminal settlement | WLD-08, TIM-08 |
| A11 | Stale wake/condition after renewal and after restore | superseded effect does not recur | TIM-04/11 |
| A12 | Same-tick mutual lethal attacks, interruption, end-of-fight check | matches the approved phase/release/death profile | TIM-02, BTL-12/18 |
| A13 | Identical input log under several positive work-budget partitions | same normalized trace and complete session state | TIM-10/11 |
| A14 | Silent controller in live session; pending controller in laboratory | live world continues; laboratory contract distinct | TIM-09 |
| A15 | Control takeover/revocation exactly at a decision cutoff | correct generation and order; no late replacement | TIM-08, INF-09/11 |
| A16 | World event arrives while a stepper holds retained battle state | one owner; boundary input at a valid instant | WLD-10, TIM-12 |
| A17 | Skull Splitter against headless, then two-headed target | no invented head; specific eligible head | BTL-07 |
| A18 | Restricted head attack intercepted by arm/shield | intent head-directed; impact identifies the interception | BTL-08 |
| A19 | Target head disappears between startup and resolution | cancel/empty/authorized retarget, never body fallback | BTL-07/11 |
| A20 | Nonvital neck removal takes a vital child head; one of two redundant heads remains | subtree and creature-specific survival correct in both | BTL-02/03 |
| A21 | Repeated eye loss; loss of all visual organs | no duplicate consumption; declared sight loss, senses intact | BTL-04/05/19 |
| A22 | Bone injury on vine; flesh injury on artificial part | only compatible mechanisms apply | BTL-04/13 |
| A23 | Two identical Bite definitions on independent heads; one lost | correct source remains; lost source cannot act | BTL-10/11 |
| A24 | Tail severed during startup, after release, during a sustained effect | three lifecycle outcomes per explicit dependency | BTL-11/12 |
| A25 | Two-handed phase-weapon draw with insufficient grip | real equipment state; valid fallback/refusal | BTL-13 |
| A26 | Area attack with a distant secondary target in the row | per-target range/selector validation | BTL-09 |
| A27 | Severed part with old wounds; healing; new battle | no detached bleed; impairment preserved | BTL-06/14 |
| A28 | Part replaced/rebound while an old action and reward are pending (reference-v1: clock-generation path; regrowth is future-profile) | fresh generation; no stale action; no duplicate reward | FND-07, BTL-10/15 |
| A29 | Boss dies at maximum opposing tide with guards alive | tide per the X8 rule before the next decision; fight not ended by boss death | BTL-16 |
| A30 | False death, phase change, delayed bleed death, two bosses, dead killer | milestone identity, attribution, exactly one settlement | BTL-16/17, WLD-11 |
| A31 | Friendly kill or guard killing blow near boss death | no enemy-felled credit or boss last-hit reward | BTL-17 |
| A32 | Boss phase never entered or observed | no fabricated knowledge of that phase | BTL-17, INF-08 |
| A33 | Same subjective history, different hidden health/cooldown/anatomy | same policy-allowed view, choices, native decision inputs | INF-02/03/06 |
| A34 | Wrong rumor with a different underlying truth in the paired world | belief unchanged until an authorized disclosure | INF-04/12 |
| A35 | Hidden cause or lie event ID in a refusal, journal or receipt | not disclosed unless policy authorizes | INF-07/08/11 |
| A36 | Blind actor, audible opponent, remembered position, concealed source clock | remaining perception per policy table (species/threat `observed`) | INF-05/06, BTL-19 |
| A37 | Rendering/tracing on vs off; human/native labels swapped with equal commands | causal equivalence at registered scope | INF-09/10, BTL-20 |
| A38 | Unknown JSON field, escaped duplicate key, trailing pack bytes, huge zero-size sequence | bounded typed rejection; no truncation/default | REL-04/05 |
| A39 | Missing/extra release file, symlink, swapped pack, wrong fingerprint/engine | loader rejects for the correct reason | REL-03/07/09 |
| A40 | Release changes after verification; source tree absent or moved | retained verified bytes authoritative; no recompile/fallback | REL-08/10 |
| A41 | Crash before commit, after commit before acknowledgement, after publish before acknowledgement | rollback/unknown/redelivery distinctions correct | TIM-13/14/15 |
| A42 | Old writer commits after a new owner epoch | fence rejects stale authority | TIM-13 |
| A43 | Checkpoint/journal gap, corruption, wrong executable, missing release | recovery fails closed; no empty-world fallback | TIM-11/13, REL-09/11 |
| A44 | Grant revoked before outbox/read; another principal probes request identity | recipient and generation isolation | INF-11, TIM-15 |
| A45 | Dossier copied to another release/build/spec/corpus; required result missing | no passing assurance decision | REL-12, CMP-06 |
| A46 | Proof imports an admitted result or changes a critical hypothesis | axiom or independent statement gate rejects | proof integrity |
| A47 | An unnoticed theft; a bystander and the victim | the thief is unknown to everyone who did not notice | INF-02/03 |
| A48 | An incident told twice from one root, and once by a second root | one piece of evidence, then two; never held as the act | INF-04/13 |
| A49 | Leader presumes a raider knows a boss pattern; the raider's real knowledge is changed | the leader's briefing choice does not move | INF-03/13 |
| A50 | Another person's answer counts toward a third party | the proposer's expected answer, gate and turn do not move | INF-02/13 |

For profiles without regrowth, a future-mechanic case lives in a separate future-profile corpus, and
`reference-v1` must reject the unsupported declaration; a hypothetical engine behavior is never counted as
exercised.

### R9. Disagreement handling and proof integrity

| Finding | Response |
|---|---|
| Adapter/extraction defect | fix the adapter; invalidate affected historical evidence; rerun positive and negative cases |
| Incorrect model | correct through review; show why the reference behavior is the intended rule |
| Engine defect | record; O1 decides whether it is fixed; minimal regression first |
| Ambiguous approved behavior | X7: record competing traces, state the code's behavior as `observed`, version the profile |
| Unsupported abstraction | expand the model/adapter or narrow the claim explicitly |
| Harness or oracle defect | invalidate the affected evidence range; qualify the corrected tool |
| Expected baseline failure | preserve visibly; block dependent claims |

No proof by policy evasion: reject removing a hard case from a generator, sorting away semantic event order,
shrinking widths, adding an impossibly strong hypothesis, classifying a visible leak as authorized to pass,
changing a panic to a refusal, or disabling a failing assertion. Keep a visible verification-debt register; debt is
never evidence of completion. For each high-impact theorem keep a plain-language contract, the exact formal
statement, the definitions it depends on, a satisfiable positive witness, a counterexample to a deliberately
weakened model, and the implementation mapping; a theorem that all actions are rejected is not acceptable.
Fingerprint the statement **and its semantic dependency closure**; hashing a name or type with opaque
definitions is insufficient. Clean assurance builds do not consume untrusted precompiled proof objects, run
without production credentials or database access, and record environment overrides; caches accelerate local work
only. The trust inventory is published per coverage profile:

| Component | Trusted or assumed | Reduced by |
|---|---|---|
| Specification meaning | the formal rule expresses the approved behavior | independent review, witnesses, counterexamples, closure diffs |
| Lean logic/kernel/checkers | accepted reasoning is sound | pinned build, axiom policy, `leanchecker --fresh` (no external checker qualified) |
| Oracle compilation/runtime | compiled execution corresponds to the model | kernel-checked small instance anchors; differential oracle tests |
| Rust compiler/runtime | the executable behaves as its source intends | exact binary identity, real execution evidence |
| Adapter and extraction | the projection faithfully describes real state/content | field inventory, direct production calls, independent reader, mutation tests |
| Hashing/identity plumbing | digest computation and subject association | domain-separated identities, retained bytes, rebinding negatives |
| Storage and host | transactions, durability, fencing, clocks meet assumptions | real fault drills; explicit threat boundary |
| Test/orchestration | cases, counters, filters, comparison do what the report says | deterministic recipes, independent rerun, harness mutations |

### R10. Layout, register fields and gates

```text
verification/
  README.md
  lean/        lean-toolchain  lakefile.toml  lake-manifest.json  Aincrad.lean
    Aincrad/   Foundation Semantics World Time Battle Content Information Durability
               Composition Proofs Oracle Audit      Tests/
  adapter/     Cargo.toml (own [workspace])  Cargo.lock  src/{main,wire,evidence,compare,trace,shrink,
               profiles,coverage,dossier,policy,reproduce}.rs  src/drivers/
  contracts/   <domain>.json   transitions/<domain>.json   extraction/<domain>.json   surfaces.json
               profiles/
  protocol/    SPEC.md  fixtures/
  corpus/      hand-authored  generated(recipes)  regressions  mutations  releases  paired
  reviews/     <contract id>.md
  baselines/   reference.json  known-failures.json
  drills/
  REPORT.md
docs/VERIFICATION-CONTRACTS.md  VERIFICATION-TRUST.md  VERIFICATION-OPERATIONS.md
```

Register entry: `id`, priority and owning area, plain-language contract, formal statement names and definition
dependencies, reference profile and implementation symbols, assumptions and applicability predicate, positive
witnesses and negative examples, required evidence classes, proof/checker-run/conformance/mutation status, case
IDs and evidence references, extraction coverage and known gaps, owner, reviewer, change history. IDs are stable;
a superseding contract gets a new version, never a reused ID; `future-profile` is not `passed for reference-v1`.

| Gate | Work | Passing means |
|---|---|---|
| G0 edit | affected Lean modules, local axiom audit, focused implementation tests | this change's immediate obligations were checked |
| G1 integrate | registered proofs, protocol/coverage checks, smoke corpus, changed-domain tests | the verification layer is internally consistent at this scope |
| G2 qualify profile | all profile obligations, complete finite domains, fixed-seed traces, mandatory mutations, R8 | the profile has its required evidence |
| G3 qualify subject | G2 plus exact release inspection, actual build identity, source/artifact checks, drills where claimed | this subject satisfies the local evidence policy |
| G4 reproduce | clean proof recheck and independent rerun from retained bytes | another environment reproduces the claims |

Changes by kind: a semantic change carries the rule decision, statements, proofs, implementation change,
adapter/extraction update, positive and negative cases and affected evidence; a proof-only change shows
unchanged definitions and statements; a content change triggers semantic validation and the applicable release
scenarios; a public or subjective field change triggers classification and paired-world tests; a future-causal
state field triggers checkpoint/restore and extraction review; a new mutation path triggers the world-invariant
inventory review; a format change triggers the independent reader and wrong-version tests. Success is never
measured by proof lines, case counts or one coverage percentage.

## 11. Decision log (append only: one line per judgment call)

- 2026-10-13: integrate all five reserved-group consumers and their shared CLI guard, retaining completed cleanup errors even without pending handles and transferring the first lost member wait before diagnostics. Independent re-review closes the A42 ownership and full-workflow dispatch findings; terminal cleanup now forbids later oracle work while preserving every failed required row. Pair reports use `/5` and remain developmental. Actual combined-CLI execution and closing qualification remain separate from the passing focused harnesses, whose reused Native metadata predates the latest presentation main.

- 2026-10-13: D132 adopts the independently approved Linux reserved-group helper with real reaping-policy preflight, one signal-helper permit, retained pending resources and exclusive mutable shutdown; the old live-group/shutdown/later-signal sequence fails with Rust E0502. Parent verification passes twelve helper controls, including actual inherited-autoreap refusal. Peer, workflow, dossier and A42 adoption plus final CLI publication remain separate gates, not implied by helper approval.

- 2026-10-13: D131 closes raw-replay proof admission and copied-input rebinding through dossier `/5`, fixed same-subject build/audit/kernel stages, retained runtime/registry and exact copied-input pins; independent review approves that slice, while actual new-CLI qualification awaits safe subprocess ownership. Main `d1c399a7` is integrated without changing causal source identity; its presentation/content changes do change producer and release inputs, so frozen native closing CI is not relabeled current-main evidence.

- 2026-10-13: bind all 55 completed formal reviews to exact exported subjects without changing their frozen claims: 17 approvals and 38 rejections remain distinct; strengthen missing required evidence classes without dropping any recorded status, and append only the five independently reviewed FND-08 retention proofs. The current 728-theorem gate passes, while aggregate contract acceptance fails. A39 registers only its extra-ordinary-file case/control inputs and remains not-run; the initialization producer is withheld pending process-group ownership fixes. Final review additionally found that raw kernel replay alone can mint dossier proof credit, so same-subject axiom/statement audit is required before that capability can be accepted.
- 2026-10-13 resume: advanced `lean` to owner `main` at `3baf248a`; preserve parked branch history with merges instead of rebases; resume battle, harness, session and release as four independent lanes. No new production change or identity rebinding is introduced by this synchronization.
- 2026-10-13: the original ground-zone overflow fix silently dropped a requested update when all 256 identities were occupied elsewhere in an accepted arena; a failing production regression established the boundary, and a separate O1 fix now names the exhaustion with an integrity failure. This is an additional engine-identity change; paired three-seed runs and determinism remain owed at close.
- 2026-10-13: independent world review found phase/outcome behavior that matches Rust, so retain it as observed rather than change gameplay policy; correct the model's unsupported full-contract claims and preserve the counterexamples. The foundation re-review retains raw-literal horizon rounding, runtime-width tag, retention-selection and implementation-coverage gaps.
- 2026-10-13: the owner invoked `docs-refresh` during execution. Its comment-only cleanup includes the root manifest and eleven KDL sources; their non-comment bodies are unchanged. This is the limited owner-requested exception to the original root-manifest/content freeze and D7 diff restriction. Dependencies, settings, formats and gameplay remain unchanged; regenerate engine/content/release and execution-evidence bindings after these raw-source changes. Root `Cargo.lock`, the toolchain and numeric envelope stay unchanged.
- 2026-10-13: the current release extraction census is 2,748 `safety:` rows (2,747 parsed-unmodeled, one omitted), not the handoff's 2,794. A census regression and fresh-review finding retain the 46-row discrepancy. The Python layout generator has been replaced by Rust, and byte-bound showcase/Illfang evidence names a historical release explicitly; it is not evidence for the eventual closing subject.
- 2026-10-13: the documentation refresh was published separately on `main` through `8e610c37` and merged back into the campaign. The scoped documentation audit reports zero errors (92 warnings, 11 notes); the actual `battlelab check --docs` finds all 18 crates in both routing documents, and the documented isolated allocation-audit command passes all 14 tests. Completed documentation worktrees were removed; an obsolete, uncommitted allocator recipe was discarded after its replacement landed in `OPERATIONS.md`.
- 2026-10-13: the integrated proof build succeeds with 550 registered declarations, but the statement audit correctly rejects eight old fingerprints after the battle-content view was extended. Refresh only those reviewed semantic closures; do not count the current audit as passing. Durability proofs and actual-executable drill machinery are integrated, while live PostgreSQL drills, session-oracle gaps, composition, dossier qualification and closing gates remain outstanding.

- 2026-10-13: the owner merged large changes into `main` (the history-report redesign: 59 `crates/worldlab` report files and templates; 192 unused telling templates deleted: `crates/content/src/telling.rs` `REQUIRED_TEMPLATES`, `crates/battle-text/src/sheet*.rs`, `content/rules/telling/*.kdl`). Checked: no gameplay, balance, save, pack-schema, wire or format constant changed (`PACK_FORMAT` 85, `SAVE_FORMAT` 77, `PROTOCOL_VERSION` 43, `TELLING_FORMAT` as before); no root `Cargo.toml`/`Cargo.lock`/`rust-toolchain.toml`/`docs/NUMERIC-ENVELOPE.md`/`tools/` file moved. The engine semantics ID did change (a causal crate file, `crates/content/src/telling.rs`, changed), so evidence recorded before this merge is bound to the old identity and is regenerated at the close as planned; `main` was merged into `lean` (a merge commit, so lane branches rebase onto `lean` unchanged) and the D7 reference moves to `9427d2f6`. The campaign's code facts (§4) concern base, sim, battle, runtime, protocol, model, agent and release, none of which changed.

- 2026-10-12: the campaign starts from `main` at `a3fac59f`, not `110a4514` (owner: merged changes, start from HEAD). Since `110a4514` only `crates/worldlab` (the history-report redesign) changed under `crates/`; no causal crate, root `Cargo.toml`/`Cargo.lock`, `rust-toolchain.toml`, `docs/NUMERIC-ENVELOPE.md` or `tools/` file moved, so the semantics ID and every §4 claim hold; `git diff` since `a3fac59f` is the D7 reference.
- 2026-10-12: decisions X1 to X14, O1 and O2 are recorded as D122 to D127; P0 inventories and the `core` lane (S1, S2) start together because their files are disjoint, which the sequence's prerequisite wording allows.

## 12. Campaign log (append only: one line per phase end)

- 2026-10-14 owner winddown: integrated all finished items and the final report on main, completed 29 V4 mutation attempts plus three V5 reevaluations, retained every clean prerequisite and qualification failure, removed 105 disposable campaign worktrees and 28 reachable branch pointers, rehearsed the committed main-only handoff, and paused without launching another wave; the owner accepted carrying one Lean package into aincrad3 with fresh Goose conformance, not transferred Rust qualification.
- 2026-10-13 winddown: P0 and P1 done; P2 done except re-review of corrected foundation statements; P3 information, release and world first tranches merged, battle parked on `lean-battle`; P4 to P8 not started. 455 theorems, 0 non-allow-listed axioms at `2abf8afa`.
- 2026-10-13 resume rehearsal: from `env -i HOME PATH`, `git status --short` empty, `lean` and `lean-battle` resolve, `.work/wt/battle` exists, `make verification-check` exit 0 in 57 s (455 theorems, `leanchecker --fresh` replay).

- 2026-10-12 P0 ground: inventories merged: transitions 378 world + 68 time + 180 battle + 98 info + 68 release; extraction 354 + 155 + 524 + 173 + 6,490 fields; surfaces 274 types and 1,774 fields (43 leak candidates); reference-v1 profile fragments for world (33 clauses), battle (32) and release (80); debt register opened with 12 safety candidates. Known failures reproduced from the deep-simulation close `make ci`: battle suites `morale-cascade`, `narration-reads-well`; tests `every_fast_check_suite_passes_on_the_shipped_packs`, `karma_replayed...`, `a_link_names_its_floor...`, and one new `tests::allocation_measurement_preserves_hash_and_excludes_persistence` (untriaged, not this campaign's); `make exercise` fails before measuring.
- 2026-10-12 P1 spine: `make verification-check` (20 theorems, 0 axioms outside the allow-list, `leanchecker --fresh` replay) 48 s; `make verification-negative` 3 s (10 proof fixtures, 44 invalid wire records each refused for its intended reason); `make verification-smoke` 4 s warm (31 cases, floor-to-truncation detected on exactly the 9 expected cases). `leanchecker` rejects a stale olean and a missing module and accepts `sorry` and a custom axiom, so the audit stays the axiom gate.
- 2026-10-12 P2 tranche 1: conformance C0 to C2 merged (op registry, wire v2 with state-bearing records, transition/trace/diagnostic modes, status aggregate, 15 adapter tests); `found`, `hooks` and conformance tranche 2 in progress; P3 domain lanes started on C1 without waiting for H1 (the world lane is told to depend on hooks only after they merge).

## 13. For the owner afterwards

`verification/REPORT.md` and its debt register; the review files under `verification/reviews/`; every `observed`
clause (the grouped-vital and subtree-loss behavior, the blind viewer keeping species and threat, the dead
`StaleSource` check, the unregistered RNG tag) with both readings; every safety fix cherry-pickable as a `fix:`
commit; the policy questions raised (whether a blind viewer should see a species; whether grouped vital parts
should skip the vital check; whether battle `RngTag` needs a pin test and the raw `0x686974` a tag); which
obligations stayed `conformance` and which could become implementation-refinement targets (a small arithmetic
module, the decoder, source lifecycle and ownership primitives are the credible ones).
