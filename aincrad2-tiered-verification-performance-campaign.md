# Aincrad2: cost-aware verification and performance qualification before progression

Status: paused 2026-10-24.

## Resume

Prompt: "Resume the cost-aware verification and performance campaign from this handoff. Re-read current instructions and perform the parent steering checkpoint before dispatch. Keep progression qualification unrun. Do not reopen rejected speed trials or the integrated peak-coverage proof."

First command from the repository root: `git status --short`.

Read [BACKLOG](docs/BACKLOG.md#storytelling-and-release-readiness), [ROADMAP](docs/ROADMAP.md), [memory accounting](docs/architecture.md#11-memory-budget-per-player) and the [current delegated review](experiments/review-3484c694db2e/README.md). Confirm the checkout and this handoff before dispatch. Do not rerun rejected micro-optimizations or rebaseline unchanged inputs.

## State

Integration branch: `main`. The measured memory-audit proof is `9575a923` (`fix(worldlab)!: certify a measured memory peak under the gate`). That revision matched `origin/main` when winddown began. Winddown commits after it are local and are not pushed. No provisional proof commit is waiting. The six-player audit still refuses `memory-audit.json`.

Known red, unchanged by this pause: release speed misses 5,000,000 µs (frozen maximum 21,817,781 µs on executable `3484c694db2e…`). The delegated biography reading fails at median 6/12. The retained 100-player packet has no certificate from this tree. Allocator RSS, chronicle backing, fragmentation, and temporaries stay unmeasured. A clean tree does not make those accepted.

## Direction

Since the 2026-10-23 pause, the missing measurement landed. `audit-memory` records a decoded commitment page held during validation and the tuning observer after its final events and before it is cleared. Overflow resident bytes are noted once, then cleared, so a released cache is not added onto a later world. `memory-audit.json` is written only when the replay hash matches, the peak covers the saved sample, and the peak is under 393,216 bytes per player. The 393,216 gate is unchanged. An unsafe world pointer was discarded under `-F unsafe-code`.

Focused checks passed in the lane before integration: `decoded_page_excess_is_folded_once`, `validation_decoded_page_peak_is_folded_after_the_worker_joins`, `finish_tuning_trace_peak_includes_the_observer_before_it_is_cleared`, `enabling_during_an_activity_and_finishing_capture_marks_only_observed_minutes`, and `memory_audit_replays_exact_saved_world_and_writes_separate_peak_evidence`. Seed 3, two days, six players stays at least the saved sample of 5,050,582 and above the per-player gate. Before the one-shot clear that fixture reported 5,053,444. The passing rerun did not print a new peak.

The limiting stage is no longer peak coverage. Release speed, biography quality, and a new freeze plus certificate for the retained packet are owner decisions. Rejected speed trials stay rejected. Progression qualification stays unrun. The next delivery waits on one of those decisions. The next steering checkpoint is before any dispatch after resume.

## 2026-10-24 architectural speed investigation (owner Option 1)

No source was changed; the tree stays clean at `415bf44c`. One bounded
instrumented diagnostic ran on the current tree (seed 10, 100 players, five
floors, 90 days, `experiments/exercise.kdl`, `A2_WORKERS=1`, output under
ignored `.work/tmp/cost-model-s10/`). Read-only inspection covered the
decision, witnessing, commitment and tuning-trace paths. No ten-seed packet,
biography grade, progression run, or paired A/B timing was produced: no
candidate met the leverage bar, so per the owner order there was nothing to
measure in A/B. Rejected micro-optimizations were not retried.

Behavior is bit-identical across the memory-audit integration. The current
tree reproduces the frozen executable's seed-10 final hash
`4df54a34a40f44542f09eaadb90dc72424f2a95a7454f59992b3c34ad17bc4ef`
with identical content and battle fingerprints, the same floor-1 day-36
clear, byte-identical chronicle/propagation/tuning stores, 169,617 decisions
and a 39,249,761 B sampled peak against the frozen 39,249,766 B. The speed
gap stands at ~21.8M µs against 5,000,000 µs (4.36×).

Current-tree cost model (instrumented shares rank phases; absolute ms are
not release speed). Simulation 32,056 ms: event 24.9% (305,717 calls, 114
allocs/call), decision 19.6% (169,617 calls, 79), apply 18.2% (176,129
calls, 152), offers 10.6% (229,703 calls, 86), view 10.3% (246,052 calls,
116), review 8.2% (169,617 calls, 36), fight 3.3%, other 3.5%, day start
0.8% (90 calls, 10,248 allocs/call). Allocation traffic 140.9M requests /
27.2B bytes, spread across event, view, apply and offers with no phase
dominant. No phase exceeds 25%; removing 77% of the work would take all of
the three largest phases together, which is the simulation itself.

Hypotheses examined against current source and rejected without
implementation. Sharing one observation across a wake's review and decision
is already the design (`world.rs` builds one projection per wake iteration
and reuses it for the decide pass). Event-local witness batching can only
remove indexed re-reads and per-line allocations inside ~17% of samples:
low single digits. A people-by-place index replaces O(100) scans that cost
microseconds at this population; it is the named future lever for
1,000-person worlds ([PERF](docs/PERF.md)), not this gate. Cross-decision
Deliberation memoization repeats the rejected value caches with added
stale-subjective-state risk. Systematic borrow-instead-of-clone has no
limiter evidence: prior single-site clone removals measured no gain and the
sampler names logic, not allocation, on top. The tuning-trace bindability
query short-circuits when the trace is off, and the travel/hunt/explore
belief-uses second view is recorded Tier 3 evidence, so removing it is a
contract change worth ~3% at most. Each differs from the rejected trials as
noted, and each fails the leverage criterion on measured shares.

Recommendation: stop performance experimentation on this workload. The gap
is distributed across rich per-decision cognition (14 careers, ~56 methods,
~73+ considerations over a subjective world) and per-event history growth,
with no single structural read-model removal credibly worth 4×. The next
owner decision should be one of: authorize a parallel-decision design as an
explicit behavior/format change to be judged by batch; scope cognition
content (fewer candidates per decision) as a content change with
requalification; or park speed and proceed with the freeze-plus-certificate
or human-biography lanes, which are the remaining open deliveries.
Progression qualification stays unrun.

## 2026-10-24 parallel-decision verdict (owner-authorized design)

The owner authorized the parallel-decision design instead of parking speed. The design
investigation ran read-only against current source plus the 2026-10-24 cost model above; no
implementation followed because no option meets the criteria. Criteria, set before comparing:
behavior and final hashes preserved (C1), a credible approach to the 4.36× gap on the seed-10
shape (C2), bounded scope with no format, snapshot or protocol change (C3), no silently
skipped decisions (C4), memory gates unchanged (C5).

Measured bounds. Seed 10 makes 169,617 decisions over 129,600 minutes (1.31 per minute on
average), so co-decided minutes are thin. Generously counting all of view, review, offers and
decision as parallelizable gives 48.7% against 51.3% that stays serial (event dispatch,
application, fights, day start). At four workers Amdahl caps that at ~1.6×; at eighteen, ~1.9×;
realistic occupancy lands far below the cap. Zeroing the entire cognition and perception
pipeline still yields under 2×. The goal needs 77% of the work removed.

Against the criteria: parallel decisions with serial remake keeps behavior (C1, C4) but fails
C2 at ~1.6× optimistic with the least gain where the run is slowest, and fails C3 (the
decision path mixes view building, mind updates, chronicle records and application and must be
pulled apart first, plus a sound touched-input test). Simultaneous turns fails C1 (more turns
fail on application; every hash, packet and review binding changes) and C2 identically.
Shards fail C1 and C3 outright (scheduler, event numbering and snapshot format rewritten).
Options two and three would additionally invalidate the D196 biography acceptance granted the
same day, since new hashes need a new packet and a new human grade.

Selection: none. The recommendation stands: park speed and run the freeze-plus-certificate
lane next, which preserves hashes and therefore the biography binding. Revisit parallelism
only with a workload whose minutes carry enough co-deciders, or as a deliberate
requalification of everything.

## 2026-10-24 freeze lane (owner-authorized, AFK)

Freeze identities from the current tree (`7c6876b5`): release
`caa4d8478bc633b28562f6c499e0041745ab87825743328b32eb702f4a58e565`, executable
`192a2643c325f5618578f82fb0809ebcd62f1a201ef4502ffe8a7c4cceb0c04d`, content
`bf7a6a0b2dc50b8de6f25232bf8e822acee1fddec30b387b2d95e1ad7569f885`, battle
`8142299f0cc7c5b82e62c78d4849db84be0b6d79bcd9f41c3237852534315eb8`. Binaries at
`.work/tmp/freeze-20261024/bin/` (plain `worldlab`, `worldlab-memory-audit`).

Ten matching release runs regenerated serially (`batch --seeds 1..10 --players 100 --floors 5
--day-cap 90 --overlay experiments/exercise.kdl --metrics-only`, `A2_WORKERS=1`) under
`.work/tmp/freeze-20261024/batch/`. All ten per-seed final hashes are byte-identical to the
retained packet, all end Stalled at day 90, and all ten `worldlab verify` replays pass. The
scripted external witness (seed 42, player 17, four input frames) passes on the frozen binary
and reproduces the retained witness hash `da9775a6…` exactly. Slowest seed elapsed 24,903,818
µs (diagnostic; the speed gate stays parked and failing).

Certificates, per the owner's three-seed scope cut: `audit-memory` passes seeds 1–3 with
measured peaks 35,597,693 / 36,812,956 / 37,133,718 B (356K–371K per player, under 393,216,
each covering its saved sample across ~1.19M checkpoints). Seeds 4–10 were not audited; the
ten-seed loop was stopped after seed 3 and seed 4 left no audit files. `acceptance.py` on the
new packet reports no failures (chronicle and invariants pass, external replay passes) with
`certificate_coverage` 3/10 and pending `unsampled-memory-peak` for the remaining seven plus
the listed `100-biography-human-grades`, which D196 covers. The consumer update that makes
this verdict possible (new certificate field names, auditor identity, measured-peak wording in
`experiments/acceptance.py`, all 21 bounded tests passing) is part of this lane.

Biography binding, resolved without new ceremony: no manifest was edited and no review
directory duplicated. The new runs reproduce the retained runs' per-seed final hashes exactly,
the retained review still validates against the retained runs, and D196 is the human acceptance
of those exact texts. Identical lives plus validated scores plus owner acceptance is the binding
for the freeze packet. `acceptance.py` still lists `100-biography-human-grades` as pending
because it cannot see D196; this record ties them. A future executable that changes behavior
(new hashes) needs a new reading. Seeds 4–10 remain uncertified by the owner's scope cut, not
by oversight. This lane is done.

## 2026-10-24 perf second pass (owner-redirected, no code shipped)

At the owner's direction work continued on speed before progression, under the same rules:
one supported candidate or stop, no micro sequences, no reopened trials. New evidence, all on
behavior-current code (frozen seed-10 hash reproduced by every measuring binary):
- Release sampled profile (production binary, seed-10 shape): the intake pipeline dominates
  sim self-time — `learn_belief_with_causes`, `witness_incidents_by`, `attended_player_mask`,
  `presume` + ring search ≈ one third combined. No other leaf clears 4%. Prior hotspots
  (commitment decode, trace_view) are gone from the top, confirming the limiter moved.
- Ablations (30-day seed-10, iteration build, diagnostic ratios): `presumed-limit 0` −14.6%
  (presume machinery sized); `gossip-facts 0` ±0% with byte-identical stores (the gossip
  fact-passing path is dormant in this workload — 83k conversations flow nothing through it).
- Saturation: `beliefs.at_limit` is 0, so whole-memory eviction never runs; memories sit under
  cap and most learns take the merge/replace path (~3.3M `FactLearned` records per 90-day run).
- Audited and rejected without implementation: presume lookup fusion (~2–4%, too close to the
  reverted belief-position trial), witness vec fusion (~1%), repeat-learn clone shaving
  (~3–5%, too close to the two reverted clone trials), pairwise attendance queries (~2–3%,
  quota-exactness risk), shared per-wake Deliberation (~4–5% by duplication count). Combined
  exact ceiling ≈5–8%, and combining them is the forbidden micro sequence.
- Verdict unchanged at higher confidence: no single invariant-preserving change credibly
  reaches double digits, let alone the 77% the gate needs. Anything bigger changes gameplay,
  records, or hashes — i.e., requalification, not optimization.

## Progression pilots (owner-authorized via @yea, frozen binary `192a…`)

Three stage-1 pilots, shipped pack with no overlay, 200 people, 3 floors, 60 days, seeds 1/2/42
(`.work/tmp/progression-pilots/`; confirmation and screen seeds untouched): F1 3/3 clears,
F2 2/3, F3 1/3. Seed 42 cleared all three floors by day 50; seeds 1–2 stalled with ~190 living
and level requirements met. Both stalls name the same first shortfall: raid muster — 1 signer
against 3 needed on the last call despite dozens of earlier calls (158 on s1). Pilots judge
nothing; the characterized baseline is a coordination-reliability gap at muster, not survival
or levels. Next is diagnosis of signup refusal, then tuning, then the eight-screen — a new
campaign, not this one.

## Muster diagnosis (read-only, same pilots)

Three compounding gaps behind "1 signer of 3 needed":
- Meeting knowledge starts with one knower: `call_raid` teaches the RaidMeeting belief only
  to the organizer, and 72–79% of signup candidacies refuse on `unknown-meeting`. The relay
  would be gossip fact-passing, which measured fully dormant (see perf pass above).
- Selection is not the block: join-raid was adopted 789× on s1, matching signup attempts
  (793). Agents choose it; scoring loses to preparation far less than assumed.
- Muster churn: 158 calls drew ~5 signups each on average, but the 12-hour notice plus cheap
  early withdrawal plus keep-vs-alternative scoring bleeds calls below quorum by muster
  (0/3 attendance on both last calls; even cleared floor 1 shows 90 late + 20 withdrawn of
  284 raid outcomes). Tuning directions (broadcast path, notice length, obligation balance,
  ClearBoss priority) are behavior changes for the owner, not taken here.

## V1 tuning round: shorter notice (paired, rejected)
Variant: `raid-notice-minutes` 720→360 via overlay, pilots 1/2/42, same binary
(`.work/tmp/coord-v1/`). Verdict: wheel spins faster, muster does not improve. Calls rise
(639→901, 615→914, 504→613) but signups fall (793→658, 982→939, 611→494) as late
candidacies jump (62k→86k, 81k→144k) — arrival margin broke. Musters attempted rise
(521→764, 457→732, 360→468) with passes flat-to-down (34→43, 57→36, 31→35); clears
unchanged 1/3 (seed 42 day 44 vs 50). V1 is not adopted. Learning: signup generation, not
bleed time, binds.

## Holder economy (same pilots, read-only)

Of 5,864 ClearBoss-goal intention adoptions on s1: scout/recruit 52%, organize 27%,
join 13%, gear/train 7%. Holders mostly cannot join (75% unknown-meeting) so they organize
instead — 1,597 organize adoptions collapsing to 158 announced calls — fragmenting attention
across calls that each reach ~8 knowers. Inverted pyramid: many callers, few joiners.
Tuning numbers cannot add the missing broadcast channel; the next step is a mechanism
proposal (meeting board/crier, wider recruit circle, re-tell across days), owned by the
owner, not taken here.

## Perf round 1 (kept): move stored beliefs instead of cloning them

Lane `lane/perf-learn` (commit `90a0ca43`), motivated by the release profile's learn-merge
hotspot plus memory-saturation data, sized before building and never near a rejected trial's
site. `learn_belief_with_causes` cloned the held belief to test the repeat-delivery fast path
and cloned the incoming belief again to store it; now the fast path decides from a borrow and
the delivery moves into place, with scalars saved for the later record. Same values and side
effects by construction; seed-10 90-day replay hash-identical.
- Five interleaved release pairs, lease held, gate checks green throughout: medians
  24,880,835 → 24,030,435 µs (median paired difference −1,647,057, −6.6%), all five pairs
  favoring the candidate (−3.53M…−0.37M). Hashes exact, peaks identical (39,249,761 B),
  all Stalled. Change gate 9/9 pass. Speed gate still fails (24.0M vs 5M); this banks
  ~7% toward it, not a path to it.
- Ruled out alongside (measured or sized below A/B noise, or touching rejected-trial sites
  without new evidence): presume lookup fusion, witness vec fusion, pairwise attendance,
  shared per-wake Deliberation, repeat-learn evidence-clone shaving, commitment-borrow
  discipline (mask loop already borrows — verified in code, not assumed).

## Trial profile verification + residual map (no new implementation)

Trial-binary profile confirms the win landed at the predicted site: `learn_belief_with_causes`
1499→1295 (−13.6%), with systemic relief signals around it (`mi_free` −12%, `ulock_wait` −9%,
`witness_incidents_by` −11% via cache effects; `masks`, `presume`, `ZSTD` flat-to-down).
No new ≥5% lever emerged; the remaining exact-accessible items above stay ruled out.
One large lever exists but is a retention-contract change, not an optimization: the 3.34M
`FactLearned` records per run (per-learn schema validation, expedition logging, consequence
application, learned_event chaining). Thinning that policy changes hashes and evidence and
needs an owner design decision stating what stays exact. Parked with that unblock condition;
the stack pauses here unless the owner takes it or points elsewhere.

## Residual verdict (delegated stop; branch `lane/perf-learn` kept, unmerged)

Code-level analysis of the record path settled the redundancy question against skipping it:
daily `validate_invariants` re-checks identity, actor cardinality (via precomputed per-kind
bounds), nerve domains, cause ordering and commitment receipts — but NOT item/fact/value
slot conformance or typed ID domains, which only record-time validation covers. Gating
record-time validation would save ~1–2% while removing release's only check there: declined.
Re-measured the retention-thinning prize downward too: the merge clones (now removed) were
the majority of learn cost, leaving scaffolding at roughly a third — thinning would buy only
~3–5% while voiding the freeze packet and the D196 biography binding. Also declined: cost
exceeds gain. Exact-accessible residual across all examined sites is ~5% combined, each piece
below A/B noise. The stack closes with round 1 banked; anything further out is content,
retention-contract, or requalification territory.

## Open lanes

No lane is in flight. `lane/peak-coverage` was merged and its branch was deleted. Recreate a parked checkout at `.work/wt/<name>` from the branch only when that scope resumes.

| Branch | Head | State |
|---|---|---|
| `fix/memory-audit-lifecycle` | `7a979598` | Parked. The fail-closed audit patch landed as `28a446c5`; this commit is the pre-rebase copy. Do not retry it. |
| `lane/acceptance-ost` | `633ce651` | Parked soundtrack prompts. Resume that scope explicitly. |
| `lane/campaign-floor90` | `b1819230` | Parked floor 90 cards. Resume that scope explicitly. |
| `lane/fix-frontier-checker` | `0a05fd3e` | Parked unbuilt frontier names. Resume that scope explicitly. |
| `lane/fl-95` | `75b6f7e8` | Parked unverified floor 95 repairs. |
| `lane/fl-96` | `6dc948a4` | Parked unverified floor 96 repairs. |
| `lane/fl-98` | `b1bc23d8` | Parked unverified floor 98 repairs. |
| `lane/fl-99` | `5ab862f7` | Parked unverified floor 99 repairs. |
| `lane/ost-2-crown` | `d1b225c4` | Parked crown soundtrack rows. |
| `lane/ost-islands` | `01ef388a` | Parked islands soundtrack rows. |
| `park/visual-acceptance-review` | `6148b524` | Parked unverified visual comparison. |

## Cleanup

Removed one checkout, `.work/wt/peak-coverage`, after its source matched `main`. That tree was about 6.8G, nearly all rebuildable `target/`. The output was not preserved. `lane/peak-coverage` was an ancestor of `main` and was deleted.

`.work/preserved-closeout/` still holds the earlier parked-checkout copies and review packets. `.work/tmp/frozen-review-bindable/` still holds the frozen worlds, executable, host observations, replay witness, and rejected audit diagnostics. Their consumer is validation of `experiments/review-3484c694db2e/`.

Retained worktree: `.work/wt/memory-audit-lifecycle`, branch `fix/memory-audit-lifecycle`, HEAD `7a979598`. Tracked status is clean. Ignored nested `.work/` holds the build-script shim mapped by shared kache daemons 22791 and 88064. Those daemons were left running. Remove this checkout only after both release that file.

`.work/wt/h12tiny` is an unregistered symlink to `/Users/josh/d/h12tiny`. It is not a campaign checkout and was left in place.

## Not started

The owner has not chosen the next delivery. In order, the open decisions are: a new speed approach with evidence that distinguishes it from the rejected trials; a human biography review; a new executable freeze and certificate for the retained 100-player packet. Full release acceptance, a ten-seed audit, Linux gateway-size proof, visual acceptance, and progression trials were not run. Budgets stay unchanged.

## Verified

`git worktree prune` and `git worktree list` show `main` and the one retained checkout. That checkout's tracked status is clean, and `codex-campaign-closeout.py allow` recorded it. The peak-coverage path is gone. `git branch --no-merged main` matches the table above. No campaign test, build, or watcher was running. Crontab is empty and no scheduler wakeup exists. `.work/` is ignored through `.git/info/exclude` and lives on `/dev/disk3s5`, the macOS data volume. The only campaign-doc path containing the letters `/tmp` is `.work/tmp/frozen-review-bindable/`. `df -T` is the Linux check and was not used. The Codex Stop hook command is `"$HOME/.local/bin/codex-campaign-closeout.py" hook` in `~/.codex/config.toml`, with a trusted hash recorded. This session could not open the Codex `/hooks` screen. The closeout marker stays under ignored `.work/` until a Codex stop clears it.

The resume command and every path and branch named above were opened from `env -i HOME=$HOME PATH=$PATH sh`.

Campaign log: 2026-10-24, paused after integrating the measured memory-audit peak at `9575a923`, removing the peak-coverage checkout, and leaving speed, biography quality, and a current-tree 100-player certificate open. Progression was not invoked.

## Original campaign brief

Implement this end to end in `joshuarli/aincrad2`. This is a **developer-iteration, regression, memory, and measurement campaign**, not a change to simulation/gameplay content, a progression-tuning campaign, a rewrite of the test framework, or a new CI/PR workflow. Continue unattended through implementation, focused verification, documentation, and a concise completion report. Do not start expensive simulations merely because this prompt mentions them. Respect `AGENTS.md` and owning documentation.

Reference review: `main` at `dc600e65fd52c46746a319885695f28bffb302a9` on 2026-10-22. Inspect the current checkout: do not reset to that revision. Preserve unrelated work, existing run data, and owner decisions. Repo is private; it was read through GitHub. The developer host may be macOS or Linux; implement portable basic operation with host-specific measurement capabilities honestly detected and reported.

## Current checkpoint

The current frozen ten-seed diagnostic and matching scripted replay witness now
share executable identity `3484c694db2e049be9bc270a8746588d19d6df18e89cae7d21183c95df5b98a1`
and content fingerprint `bf7a6a0b2dc50b8de6f25232bf8e822acee1fddec30b387b2d95e1ad7569f885`.
Seeds 1 through 10 use 100 people, five floors, 90 days and `exercise.kdl`.
All pass invariants, native determinism and replay. The separate external witness
passes with four input frames. No paid calls or progression work ran.

The complete batch and evaluation held the shared performance lease. Preflight,
postflight and all 652 interval host frames passed, with no observer errors.
macOS interval CPU attribution remains unsupported. The release-speed gate fails
at a maximum 21,817,781 µs against 5,000,000. This ten-seed maximum is not a paired
speedup measurement. The executable is 36,810,008 B. Sampled owned state reaches
39,249,766 B, or 392,498 B/player rounded up, against 393,216. Encoded chronicle
reaches 2,011 B/player-day against 2,048. Unsampled allocation peaks remain
unproved. Sampled process-tree RSS reaches 4,784,259,072 B over the complete
command, including evaluation and replay. That scope differs from owned state.

The owner delegated the 100-biography reading to the assistant. Four AI readers
graded the packet and the coordinator checked shared calibration lives. The
[completed assessment](experiments/review-3484c694db2e/README.md) fails at median
6/12 against 8/12, with 5% scoring 4 or below. It does not establish human review.
The packet text is byte-identical to `review-65b69f9031e0`; its current provenance
binds the reading to these ten runs. Retain the frozen worlds for source validation.

The current seed-1 prose command passes the three P3 checks at 5.0% shared lines,
80 sentence shapes per 100 lines and mean story length 580 world / 556 rendered
characters. The overall command fails on two vague referents. The next work
investigates those concrete report defects and a larger repeated-work reduction;
the rejected micro-optimizations below stay rejected. These are 90-day diagnostic
results, not full release acceptance. Earlier checkpoints below are historical.

The backlog owns progression-readiness evidence. This campaign adds bounded selection,
exact test accounting, deterministic work and memory signals, process cleanup, and concise
records. `--changed` also discovers ignored files beneath automatic catalogue paths. A
planner test covers that path, and the source fingerprint includes the file contents.

The previous passing Change records are stale for the current checkout. The first
Change attempt on the current edits found an uncovered `experiments/acceptance.py` path
and started no cases. The catalogue now routes the acceptance helper and its tests to
the bounded `experiments/acceptance` suite. A fresh plan for that path is Ready and
selects that gate.

The first complete changed-file Change run after that fix passed 27 declared cases
with 45 of 45 test executions passing across `analysis/story-report`, `docs/quality`,
`experiments/acceptance`, `static/determinism-bans`, `tooling/gate-planner` and
`tooling/process-supervision`. It omitted all 16 manual gates, deferred nothing and
left no Change sentinels unrun. Preparation took 60,509 ms and checks 9,150 ms; these
are verification durations, not paired performance results.

The current changed-file Change run passed 32 of 32 executions across nine gates. It
omitted all 16 manual gates, deferred only the explicitly higher-tier
`worldlab/work-signals` case, and left no Change sentinels unrun. Preparation took
266,161 ms, checks 11,860 ms and teardown 32 ms. The runner sampled 3,198,173,184 B of
process-tree RSS; whole-workload peak memory was unmeasured. These are verification
durations, not paired performance results. Progression was not invoked.

The process-supervision gate now includes a fixed-duration child observed by the host
sampler. `cargo check --tests -p xtask --bin xtask` passes. The current Edit plan has no
coverage gaps. Xcode access is approved; `cargo xtask gate plan` now compiles and runs.

The Lesson settlement clone bypass was retested against the current source with five valid
interleaved seed-10 release pairs. Control and candidate medians were 41,762,626 µs and
41,920,935 µs. Their sample ranges were 33,381,481–45,171,031 µs and 29,623,710–44,774,988
µs. Every run kept final hash `4df54a34a40f44542f09eaadb90dc72424f2a95a7454f59992b3c34ad17bc4ef`,
had no invariant error, and measured 39,246,790 bytes of owned state. The candidate showed
no repeatable gain, so I reverted it. The release-speed gate still fails.

The current release call-stack profile traced `World::advance_bounded` through decisions,
action application and event dispatch. It attributed 3,794 sampled milliseconds to commitment
page decoding, including 1,463 beneath relationship memory eviction, 1,041 beneath raid proposals
and 605 beneath raid announcements. These are diagnostic samples, not release timing evidence.
Skipping the all-dead scan by event kind remains unsafe because external battle resolution,
live encounters and turn handling can kill players before a later event.

An incident-edge index experiment passed its focused tests and the Change gates. Ten seed-10
release runs preserved the same content and battle fingerprints, final hash, and invariant result;
the sampled owned-state bound was 39,246,790 bytes in both builds. Both executables were
36,809,336 bytes. I removed the index because the timing run did not record interval host
observations or hold the shared performance lease, so it cannot establish a speed gain. The
debug `audit-memory` replay exceeded ten minutes and was stopped after the release batch had
recorded the memory bound. Before another timing comparison, use the host observer and lease
throughout each measurement window.

The next candidate checks open commitments directly in live pages. Sealed pages contain only
terminal commitments, so raid lookup and relationship memory protection can skip their decoding.
The helpers are private; the state format, query order and memory protection rule are unchanged.
All 141 focused social tests pass, including the new sealing and restore case.

On 2026-10-23, five alternating release pairs used seed 10, 100 players, five floors, 90 days,
`exercise.kdl` and `A2_WORKERS=1`. Each run held the existing performance lease and reused the
gate runner's host observer. All ten pre-checks and immediate post-checks passed, with 31–41
host frames per run and no observer errors. macOS interval CPU pressure attribution remains
unsupported. The raw pairs were:

| Pair | Baseline simulation µs | Candidate simulation µs | Baseline command CPU s | Candidate command CPU s |
|---|---:|---:|---:|---:|
| 1 | 32,689,869 | 23,324,539 | 42.34 | 32.71 |
| 2 | 28,385,761 | 22,974,480 | 38.10 | 32.49 |
| 3 | 28,335,097 | 23,412,374 | 38.07 | 32.87 |
| 4 | 28,617,198 | 23,330,130 | 38.36 | 32.85 |
| 5 | 27,479,137 | 22,978,363 | 36.75 | 32.35 |

Median simulation time fell from 28,385,761 µs to 23,324,539 µs (17.8%). Every pair favored
the candidate by 4,500,774–9,365,330 µs; the median paired difference was -5,287,068 µs.
The baseline range was 27,479,137–32,689,869 µs and the candidate range was
22,974,480–23,412,374 µs. Whole-command wall medians were 36.45 s and 31.21 s; command CPU
medians were 38.10 s and 32.71 s. Every run preserved final hash
`4df54a34a40f44542f09eaadb90dc72424f2a95a7454f59992b3c34ad17bc4ef`, matching content and
battle fingerprints, and no invariant error. The sampled owned-state bound rose from
39,246,790 to 39,249,766 bytes, below 39,321,600 bytes for 100 players. Both executables were
36,809,336 bytes. The largest sampled process-tree RSS was 2,759,950,336 bytes; this is a
different measurement from owned state. The candidate executable identity is
`1b1ecfe6afbb4d3b720a4a52f040d3b19ec76b8428c8a1b7d8d404f83f741bbf`.

I kept the change. Its six Change gates passed all nine declared cases, with a stable source,
no deferrals and all 16 manual gates omitted. Preparation took 305,686 ms and checks took
4,733 ms; these are verification durations, not performance results. The broad Change planner
reports coverage gaps for the preserved review packets, so the run selected the changed source
and campaign document explicitly.

The candidate's median still exceeds the 5,000,000 µs gate. A separate profile of this build
still places incident witnessing and belief acquisition among the largest remaining callers.

An impression-refresh experiment skipped a fresh reading after a repeated incident when its
confidence and source standing could not improve. It passed 12 focused tests, including
confidence and source changes, fresh-reading parity and snapshot continuation. All ten release
outputs preserved the final hash and 39,249,766-byte owned-state bound. The simulation samples
in µs were:

| Pair | Accepted build | Impression experiment |
|---|---:|---:|
| 1 | 24,571,142 | 27,113,491 |
| 2 | 32,270,297 | 24,597,196 |
| 3 | 27,077,533 | 25,108,471 |
| 4 | 24,703,231 | 24,821,408 |
| 5 | 24,862,085 | 23,909,887 |

The paired results were mixed, and their spread exceeded the difference between medians.
`perf-gate-ready` exited 0 and reported a hot FileProvider process with unavailable coalition
accounting during the final two pairs. Its hot-process output is diagnostic; the helper gates on
load per core. The mixed paired timings do not establish a speed gain. I removed the experiment. The accepted implementation remains the
direct open-commitment lookup above.

A per-learner belief-position experiment checked the current full key before reusing an index.
All 143 social tests and eight daily-fame tests passed, including direct mutation, memory
accounting and snapshot continuation. Five alternating release pairs passed all host checks,
preserved the final hash and had no invariant errors. The simulation samples in µs were:

| Pair | Accepted build | Belief-position experiment |
|---|---:|---:|
| 1 | 22,931,430 | 25,024,426 |
| 2 | 22,837,604 | 23,260,029 |
| 3 | 23,782,612 | 23,079,722 |
| 4 | 23,434,815 | 22,965,466 |
| 5 | 23,185,723 | 23,523,757 |

The medians were 23,185,723 and 23,260,029 µs, with mixed paired differences. Command CPU
medians were 32.73 and 32.87 s. Owned state rose from 39,249,766 to 39,251,838 bytes, and
the executable grew by 16 bytes. I removed the experiment because it showed no repeatable
gain. Its raw pairs and host observations are retained; the saved batch worlds were removed
after retaining their metrics and identities.

A fresh diagnostic profile attributed 1,340 of 20,970 simulation samples to `trace_view`.
Saved runs built that full trace to ask whether any method was bindable. The candidate adds
`a2_agent::has_bindable_method_view`, which uses the same consideration and step-binding
rules and stops at the first eligible method. It avoids building career, proposal, obligation
and retention explanations for that question. All 30 method tests and 17 tuning tests passed;
the strengthened native/owned-view parity test also passed after actual native decisions.

Five alternating release pairs used the same seed-10 workload, release settings, shared lease
and interval observer. All ten readiness checks before and immediately after passed, with
29–31 host frames per run and no observer errors. The raw simulation samples in µs were:

| Pair | Accepted build | Bindability query |
|---|---:|---:|
| 1 | 22,434,696 | 21,675,842 |
| 2 | 23,423,703 | 21,200,902 |
| 3 | 22,757,897 | 21,430,931 |
| 4 | 22,972,305 | 21,576,457 |
| 5 | 23,103,595 | 21,896,065 |

Median simulation time fell from 22,972,305 to 21,576,457 µs (6.1%). Every pair favored the
candidate by 758,854–2,222,801 µs. Command CPU medians were 32.33 and 31.39 s; command wall
medians were 30.70 and 29.95 s. The candidate range was 21,200,902–21,896,065 µs, against
22,434,696–23,423,703 µs for the accepted build. Every final hash remained unchanged, with
no invariant errors and matching content and battle fingerprints. After their differing identity
headers, all ten passive tuning streams were byte-identical. Owned state stayed at 39,249,766
bytes; the executable grew by 672 bytes to 36,810,008 bytes. Candidate identity:
`a7bcb2f5b87817c0c76da4160bb3fad5b6a18f8acdeb1b0695066f3e853af1ba`.
One pre-check reported another checkout's single-core test process; the load gate passed.
macOS cannot attribute interval CPU pressure to this workload. Raw observations retain that
limitation. This result supports the focused improvement, but still fails the 5,000,000 µs gate.

I kept the bindability query. Its six Change gates passed all nine declared cases on stable
source `490759143e92`, with no deferrals and all 16 manual gates omitted. Preparation took
211,537 ms and checks took 4,746 ms; these are verification durations, not performance results.
The new public query reads only the subjective view; snapshots and passive record schemas
are unchanged. Progression was not invoked.

The updated accepted-build profile still attributes 3,543 of 20,524 simulation samples to
incident witnessing. Across the simulation, belief acquisition has 1,165 self samples and
attention selection 691. These are diagnostic samples, not speed measurements. The witness-edge experiment
was therefore retried after correcting its missing interval observer and lease prerequisite.
It walked existing relationships against a temporary witness mask instead of repeatedly
searching relationship edges. All eight minds tests and 18 incident tests passed, including
snapshot parity against pairwise updates with reordered and duplicate witnesses.

Five alternating release pairs passed every host check and retained the same world hash,
39,249,766-byte owned bound and byte-identical passive tuning records after the identity header:

| Pair | Accepted build µs | Witness-edge experiment µs |
|---|---:|---:|
| 1 | 21,506,505 | 21,721,499 |
| 2 | 21,803,510 | 21,724,975 |
| 3 | 21,456,207 | 21,368,941 |
| 4 | 21,603,685 | 21,217,392 |
| 5 | 22,177,967 | 21,574,891 |

Medians were 21,603,685 and 21,574,891 µs, within the observed spread. Command CPU medians
were 30.98 and 31.03 s. The executable shrank by 304 bytes. I removed the experiment because
it established no speed gain; the accepted code remains the bindability query above. Its raw
measurements and representative passive streams are retained, while the disposable worlds and
candidate executable were removed.

The release executable was rebuilt from accepted source after reverting the trial. Its bytes
differ from the retained `a7bcb2f5b878…` comparison executable, although its size is the same.
That rebuilt executable has no paired timing evidence. Use the retained executable for the
accepted comparison; freeze the exact executable before producing a final matching packet.

A projection-inlining trial forced the belief and relationship getters into callers so unused
fields could be eliminated. The focused model test and all 13 observation tests passed. Five
alternating release pairs passed the host checks and retained matching world hashes, the same
owned-state bound and byte-identical passive tuning records after their identity headers:

| Pair | Accepted build µs | Projection-inlining trial µs |
|---|---:|---:|
| 1 | 23,461,925 | 22,198,849 |
| 2 | 22,554,556 | 21,706,041 |
| 3 | 22,782,198 | 23,607,241 |
| 4 | 22,227,946 | 21,981,644 |
| 5 | 22,798,607 | 22,209,824 |

The medians were 22,782,198 and 22,198,849 µs, but the paired differences ranged from
-1,263,076 to +825,043 µs. Command CPU medians were 32.47 and 31.76 s, also with mixed
paired differences. The trial retired about 0.75% fewer whole-command instructions and reduced
the executable by 18,816 bytes. It did not establish a timing gain beyond the observed spread,
so I removed both hints. Raw measurements and representative passive streams are retained;
the disposable worlds and candidate executable were removed.

The next performance investigation must target the remaining simulation work; the full-trace
shortcut, witness-edge trial and projection-inlining trial are settled. Scoped cooking-plan reuse has a diagnostic ceiling
of only about 2.4%, and duplicate guild audiences less than 0.5%, so both are parked. Skipping
timed life candidates for followers would lose their recorded rejection counts and is not an
accepted shortcut. Keep progression unrun. Grade biographies after the code and content freeze
and ten matching release runs.

The explicitly selected `worldlab/work-signals` Scenario run passed one seed-42,
100-player, one-day sample on shipped content for the current source. It produced these
deterministic work and sampled-memory signals:

| Signal | Result | Scope |
|---|---:|---|
| Owned state | 8,656,599 B total; 86,566 B/player | Instrumented state bound |
| Allocation traffic | 183,813,155 B | One run |
| Snapshot | 1,523,354 B | Encoded snapshot |
| Chronicle | 1,480 B/player-day | Encoded chronicle |
| RSS | 146,685,952 B | Sampled benchmark process tree; not a continuous peak |

The run records source, executable, content and battle identities, final world hash, seed,
population and day cap. Whole-workload peak and saved-run directory bytes remain unmeasured.
The recorded elapsed time is diagnostic only.

The first Scenario timing overlapped with a busy OrbStack VM and remains invalid. On
2026-10-22, five interleaved release `batch --metrics-only` samples per binary used seed
10, 100 players, five floors, 90 days and `exercise`. All ten pre-checks and ten immediate
post-checks from `perf-gate-ready` returned 0.

The baseline median was 36,640,967 µs (34,546,098–36,741,037). A temporary
`social.rs::deadline` snapshot-reuse candidate measured 36,679,713 µs
(35,033,176–37,842,407). Its median paired difference was +376,182 µs, favoring the
baseline. The full sample set spanned 3,296,309 µs. All runs had equal content and battle
fingerprints, final hash `785c8cf03df37a5bfc3304be57fbae1412ab90601a0487a1502b9b4cc6ab5581`,
and no invariant errors. The sampled owned-state bound was unchanged at 38,876,280 bytes
(388,763 bytes per player, below 393,216). Both executables were 53,270,328 bytes. RSS
was not measured. I removed the snapshot-reuse change because it showed no speed gain. The
5,000,000 µs release-speed gate still fails. These repeated seed-10 runs do not form the
ten-seed review batch.

The second candidate removed the temporary `doers` vector from
`World::witness_incidents_by`, preserving order and witness results. Five interleaved
release `batch --metrics-only` samples per binary used the same seed-10 workload and valid
pre- and post-checks. The baseline median was 36,447,577 µs; the candidate median was
36,838,757 µs, with a +391,180 µs median paired difference. Paired differences ranged
from -622,480 to +1,476,039 µs. The complete seed-10 batch preserved the baseline final hash,
replay and invariants; its sampled owned-state bound remained 38,876,280 bytes. The
candidate executable was 512 bytes smaller. I removed it because the timings showed no
speed gain.

The audited seed-10 profile assigns 13,264.3 ms, or 30.0% of 44,100.3 ms, to event
processing. It records 299,620 calls and 322 allocation requests per call. Whole-process
samples also put `miniz_oxide` compression high on the profile. The third candidate lowered
only propagation chunk compression from level 6 to level 4; postcard serialization stayed
unchanged. Five interleaved release timing pairs used the same seed-10 workload, and every
pre- and post-check returned 0. Baseline and candidate medians were 36,500,882 µs and
35,495,704 µs; the median paired difference was -909,290 µs, favoring level 4. Each pair
favored level 4 by 412,032–1,197,331 µs. The full sample range was 3,638,283 µs. All ten
runs kept the baseline final hash and had no invariant errors. The owned-state bound rose by
93,848 bytes to 38,970,128 bytes (389,701 bytes per player, below 393,216). Both binaries
were 53,270,328 bytes. The paired executable identities were baseline
`1f17553c6fc36cf6e0bf17c98b53647817463af67b92667827b42339b1de0107` and candidate
`63e6bd1f90b3b69bb78ac4125f25d1c9b870fafecc3b9f76f1d29ac1ce33cbe5`; its content and
battle fingerprints remain `bf7a6a0b2dc50b8de6f25232bf8e822acee1fddec30b387b2d95e1ad7569f885`
and `8142299f0cc7c5b82e62c78d4849db84be0b6d79bcd9f41c3237852534315eb8`. These seed-10
measurements do not form the ten-seed review packet. I kept this candidate; its median was
35,495,704 µs against the 5,000,000 µs release-speed gate, which still fails. I tried level
1 against the same seed, content and battle pack. Its final hash still matched and it had no
invariant error, but the owned-state bound rose to 40,901,906 bytes (409,019 bytes per
player), above the limit. I rejected it before paired timing. Level 3 also preserved the
hash and invariants, but its owned-state bound was 40,131,020 bytes (401,310 bytes per
player), above the limit, so I rejected it before timing. The level-4 source and binary are
restored.

A zstd level-1 propagation codec kept the seed-10 hash and lowered peak owned state to
39,131,636 bytes, while miniz level 4 measured 40,172,981 bytes, above the 39,321,600-byte
limit. Five interleaved release pairs had valid host checks and matching final hashes. Baseline
and candidate medians were 29,699,690 µs and 29,583,584 µs; the median paired difference was
-352,949 µs, with four of five pairs favoring zstd. The paired range was -607,328 to +943,057
µs, so this is not a speed gain. The zstd worldlab binary grew by 7,136 bytes and the release
server binary by 502,384 bytes (2.2%). I kept zstd for the memory bound; its maximum timing
still fails the 5,000,000 µs gate.

The next candidate also encodes sealed `CommitmentStore` pages with bounded zstd level-1
decoding. The store still serializes as its flat postcard history. Five valid interleaved release
pairs compared this candidate with the same tree using miniz commitment pages; all five favored
zstd by 1,751,726–3,142,732 µs, with a median paired difference of -2,376,304 µs (8.1% of the
baseline median). One extra pair was discarded after a Chromium profiler process overlapped its
baseline run. All valid runs preserved final hash
`4df54a34a40f44542f09eaadb90dc72424f2a95a7454f59992b3c34ad17bc4ef`, content fingerprint
`bf7a6a0b2dc50b8de6f25232bf8e822acee1fddec30b387b2d95e1ad7569f885`, and battle fingerprint
`8142299f0cc7c5b82e62c78c4849db84be0b6d79bcd9f41c3237852534315eb8`, with no invariant errors.
Owned state rose from 39,131,636 to 39,184,158 bytes, 137,442 below the limit. The worldlab
binary fell from 53,305,768 to 53,258,632 bytes. Code identities were
`38e71a52c94f88f95e77d907f61ecd45356f1d2ca5589e0cecbe5c6e6b8d001a` and
`5bf8eac1018c5aaccee75df1aeba4dec9e615d409d959b4f8c5403c6ad95904e`. The native
`a2-server` release binary is 23,330,392 bytes. The Linux x86_64 gateway-size gate is not
available on this macOS arm64 host. I kept this candidate. Its median seed-10 time is
27,181,148 µs, still above the 5,000,000 µs release-speed gate.

I tried replacing the full-ring `a2_model::minds::presume` remove-and-insert with one
in-place rotation. Five interleaved release pairs all passed host checks and preserved final
hash `4df54a34a40f44542f09eaadb90dc72424f2a95a7454f59992b3c34ad17bc4ef`, invariants, and
the 39,184,158-byte owned-state bound. Baseline and candidate medians were 26,538,267 µs and
26,152,091 µs; the median paired difference was -128,313 µs, with paired differences from
-506,548 to +115,459 µs. One preliminary candidate run was discarded after a Chromium
renderer overlapped it. The measured candidate binary grew by 17,168 bytes to 53,275,800
bytes. The timing effect was inconclusive, so I reverted the rotation. The 5,000,000 µs
release-speed gate still fails.

The fourth candidate targeted the `World::apply` phase (11,560.6 ms, 26.2% of the audited
simulation, 182,294 calls, 481 allocation requests per call). In the solo action debit path,
`group_members` and the purse snapshot each built a vector for one player. A scalar snapshot
preserved the full seed-10 hash, invariants and owned-state bound. Five interleaved timing
pairs had valid pre- and post-checks. Baseline and candidate medians were 34,586,862 µs and
34,615,123 µs; the median paired difference was +37,395 µs. Paired differences ranged from
-499,792 to +387,624 µs across a 2,187,887 µs full sample range. The candidate executable
was 192 bytes larger. I reverted it because the timing did not show a speed gain. The
RSS was not measured.

The fifth candidate removed the `Act` clone in `World::resolve_act`, validating the `Tell`
and `Propose` offer before consuming the action. The seed-10 final hash, invariants and
owned-state bound were unchanged. Five interleaved pairs had valid pre- and post-checks;
baseline and candidate medians were 35,106,687 µs and 34,960,105 µs, with a median paired
difference of -231,354 µs. Paired differences ranged from +587 to -580,156 µs across a
961,752 µs full sample range, so the apparent 0.4% median gain was inconclusive. The
candidate executable was 16,128 bytes larger. I reverted it.

A retained macOS sample of the metrics-only seed-10 run traced event work from
`witness_incidents_by` through `attended_players` into `CommitmentStore::get` and
`CommitmentChunk::decode`. `attended_players` used a new reader for each commitment and
cloned each retrieved record. The sixth candidate reuses one existing commitment reader
for that loop. Five interleaved pairs had valid pre- and post-checks. Baseline and candidate
medians were 34,349,553 µs and 33,078,696 µs; the median paired difference was
-1,200,682 µs, and all five paired differences favored the candidate by 1,036,590–1,657,450
µs. The full sample range was 2,291,927 µs. Every run preserved final hash
`785c8cf03df37a5bfc3304be57fbae1412ab90601a0487a1502b9b4cc6ab5581`, content fingerprint
`bf7a6a0b2dc50b8de6f25232bf8e822acee1fddec30b387b2d95e1ad7569f885`, battle fingerprint
`8142299f0cc7c5b82e62c78d4849db84be0b6d79bcd9f41c3237852534315eb8`, and owned-state bound
38,970,128 bytes (389,701 bytes per player). Both executables were 53,270,328 bytes. The
candidate identity is `5f9028e6a20f23cf46f038a93d5e72a391d5395d0d06df152836d6f78bc44ed0`.
I kept it. Its median remains 33,078,696 µs against the 5,000,000 µs release-speed gate,
which still fails.

The seventh candidate retains one decoded sealed commitment page in `CommitmentStore` across
short-lived readers. Writes clear the cache, store clones start empty, and the memory bound
counts the retained records and their nested allocations. Five interleaved release pairs had
valid pre- and post-checks. Baseline and candidate medians were 33,149,520 µs and
29,888,730 µs. Every pair favored the candidate by 3,113,385–3,828,081 µs. The full sample
range was 4,406,504 µs. All ten runs preserved final hash
`785c8cf03df37a5bfc3304be57fbae1412ab90601a0487a1502b9b4cc6ab5581`, content fingerprint
`bf7a6a0b2dc50b8de6f25232bf8e822acee1fddec30b387b2d95e1ad7569f885`, and battle fingerprint
`8142299f0cc7c5b82e62c78d4849db84be0b6d79bcd9f41c3237852534315eb8`, with no invariant
errors. The candidate state bound was 39,028,976 bytes (390,290 bytes per player), below
393,216. Its executable was 53,274,536 bytes, 4,208 bytes larger than baseline. The candidate
identity is `c59b2a946f198d84e4c70af51e0f22284bdb1289833f15ceb21771b01f03f024`. I kept it.
Its median still exceeds the 5,000,000 µs release-speed gate. These seed-10 measurements do
not form the ten-seed review packet.

The eighth candidate bypassed the full `Commitment` clone for Lesson settlement. Five valid
interleaved release pairs preserved the final hash and 39,184,158-byte owned-state bound, but
four of five were slower; the median paired delta was +104,369 µs for the candidate, across a
768,090 µs full sample span. Its executable was 704 bytes smaller. I reverted it.

The ninth candidate consolidated chronicle schema field checks from seven scans to two and
role-bound calculation to one pass. Five valid interleaved release pairs preserved the final
hash and owned-state bound. The median paired delta was -35,278 µs, against an 835,842 µs
full sample span, so the timing was inconclusive; the executable was 768 bytes smaller. I
reverted it. Neither candidate closed the release-speed gate.

The tenth candidate avoided cloning every commitment in `terminal_obligation`. Five valid
interleaved release pairs preserved the final hash and 39,184,158-byte owned-state bound. The
median paired delta was +30,501 µs for the candidate, against a 740,058 µs full sample span.
I reverted it because the timing showed no gain.

The eleventh candidate reads settlement eligibility through `CommitmentReader` and clones
only after `settle_one` determines that settlement can proceed. Five valid interleaved
release pairs preserved the final hash and owned-state bound. Three pairs favored the
candidate; the median paired delta was -118,216 µs against an 800,205 µs full sample span.
The result was inconclusive, so I reverted it.

I changed the release profile from 16 codegen units to one. Five interleaved seed-10 release
pairs used the same 100-player, five-floor, 90-day `exercise.kdl` workload and passed all ten
pre-run and ten immediate post-run host checks. The baseline median was 26,674,159 µs and the
candidate median was 25,833,873 µs; all five paired differences favored the candidate by
751,921–1,112,349 µs, with a median paired difference of -875,574 µs. The full sample range
was 1,874,609 µs. Every run preserved final hash
`4df54a34a40f44542f09eaadb90dc72424f2a95a7454f59992b3c34ad17bc4ef`, the content and battle
fingerprints, and the 39,184,158-byte owned-state bound, with no invariant errors. The
worldlab executable shrank from 53,258,632 to 36,809,352 bytes, and `a2-server` shrank from
23,330,392 to 15,283,256 bytes. The Linux x86_64 gateway-size gate remains unavailable on
this macOS arm64 host. One candidate build took 3m07s and the later server build took 1m24s;
there was no paired build-time comparison. The current configured release executable
reproduced the same final hash in a separate 25,078,652 µs run. The improvement is measurable,
but release speed remains above the 5,000,000 µs limit.

The earlier 103.7-second Change preparation observation remains one run, not a stable build
ranking. The P3 prose checks pass on the saved diagnostic world. The standalone scripted
replay passes, but the saved diagnostic batch and replay are not the final freeze packet. After
the binary and content freeze, regenerate ten matching release runs and a replay witness; the
owner grade remains pending in
[BACKLOG](docs/BACKLOG.md#storytelling-and-release-readiness). Visual acceptance is out of
scope. No progression seeds were run.

## Invariants and hard prohibitions

1. **Full is owner-invoked only.** Neither the automatic planner nor a fallback, dependency expansion, timer, Git hook, agent convention, or budget escalation may invoke `make ci`, `make test`, `make determinism`, `FULL=1 make battle-check`, `make exercise`, `make probe`, `make refs`, all-seed `worldlab batch`, full-release verification, 8-/20-seed progression qualification, or equivalent broad work. Manual commands retain their meaning. This list is not exhaustive: gate expensive operations by declared workload classes, not just literal command strings. No PR workflow is expected or should be added.
2. **Qualification seeds are sacred.** The progression sequence in `docs/ROADMAP.md` and `docs/TUNING.md` is three paired pilot seeds, eight-seed candidate screen, then **twenty fresh confirmation seeds after freezing** the candidate, with the shipped pack, no easing overlay, stall rule, survival/skill guardrails, and honest failures. The driver must never select, run, preview, cache-reuse, tune on, or spend the future confirmation set automatically. Small synthetic/test seeds are not qualification evidence. Do not make qualification less stringent to accelerate it.
3. **Simulation identity is a contract.** Code, pack fingerprint, seed and input log determine causal outcomes. Keep keyed RNG, integer/fixed-point arithmetic, subjective `AgentView`, ordered `Turn` application, snapshot/input-log replay and deterministic serialization. Performance-only rewrites must demonstrate identical relevant outputs and hashes on their declared witnesses; intentional gameplay changes are classified as such, compared separately, and never waved through a performance result. Instruments must never read world truth to influence decisions.
4. **No silent missing work.** Missing selector, incomplete fixture, absent required binary, unsupported host metric, unmatched test ID, timeout, skipped mandatory test or invalid baseline cannot become PASS. Explicitly classify BLOCKED, INCOMPLETE, DEFERRED or INCONCLUSIVE as appropriate; distinguish correctness failure, performance regression, semantic change and invalid measurement.
5. **Minimality.** Keep Cargo, `make`, existing `cargo xtask`, `worldlab`, `battlelab`, release producer and their shared code. No Buck2, Bazel, new benchmark service, daemon, DB, arbitrary dependency manager, cloud telemetry, new JS UI, or new general-purpose orchestrator. Implement a compact gate planner/runner in `xtask` (with small supporting files where sensible), plus adapters around existing operations. The new tool must replace redundancy rather than duplicate current owner logic. Keep all manually invoked broad tests available.
6. **Avoid global disruption.** No `cargo clean`, `make clean`, destructive removal of `runs/`/`batches/`, global store invalidation, overwriting the user's reference runs, changing pinned baselines automatically, or running a host-wide profiler by default. Worktree products and temporary outputs are isolated. Retain ordinary no-rustfmt/clippy gate conventions and existing determinism bans.

## 0. Inspect and measure the existing loop first

Read these owners before changes:

- `AGENTS.md`, `docs/ROADMAP.md`, `docs/BACKLOG.md`, `docs/DECISIONS.md`, `docs/OPERATIONS.md`, `docs/STRUCTURE.md`, `docs/architecture.md`, `docs/TUNING.md`, `docs/BALANCE.md`, `docs/BALANCE-MARKERS.md`, `docs/INSTRUMENTATION.md`, `docs/PERF.md`, `docs/worldlab.md`, `docs/VERIFICATION-STATUS.md`.
- `Makefile`, `Cargo.toml`, `.cargo/`, `rust-toolchain.toml`, `tools/slow-tests.txt`, `xtask/src/{main,ci}.rs`, `scripts/sample-run.sh`, `scripts/visual/vis`, `crates/allocation-audit`, `crates/worldlab/src/{main,exercise,matrix,progression_health,report,storage}.rs`, `crates/battlelab/src/{bench,measure,check}.rs` and existing tested simulation/agent/battle/runtime modules.
- `experiments/exercise-profile.kdl`, `experiments/exercise-counters.kdl`, `experiments/visual/baseline.json`, `experiments/README.md`, `experiments/tuning-campaign.json`, `calibration/`, and `benchmarks/aincrad` (the Harbor evaluation is a different benchmark purpose; do not conflate it with simulator perf).

The existing `make quick` **compiles all workspace tests first**, then runs a subset excluding heavy crates/tests. Its all-feature feature unification prevents repeated recompiles; arbitrary `-p` or feature selection can trade a short test for minutes of extra compilation. The first task is to measure selected cold/warm build+test commands (within a bounded subset), not replace that with a design assumption. Use the smallest product selection that actually improves time under the current toolchain and cache. Reuse compiled harnesses; do not `cargo test --no-run --workspace` in every edit loop.

The existing `make run` is audit-instrumented and phase-sampled; `worldlab bench` appends rows without gating; `battlelab bench` has its own recorder comparison; `make exercise` applies a strict three-seed 180-day **authored** profile and six budgets; `worldlab batch` has full replay/behavior gates; `cargo xtask ci` orchestrates comprehensive tests/determinism/battle. These distinct semantics must be preserved. A worldlab timing made with `allocation-audit` is **diagnostic**, not release-speed evidence. Most of the current test tooling is sound; the missing layer is selection, comparison, resource accounting, and terse reporting.

Deliver a short baseline inventory with actual target invocation, prepared binary profile, fixture cost, sample timing and memory scope for a small representative set. Do not benchmark the full simulation as part of inventory creation.

## 1. One authoritative gate catalogue, with **cost and impact** separately modeled

Add a small reviewable manifest under a conventional repository path, backed by simple validated structs in `xtask`. Each gate has a stable ID, owner/contract, source-path match and dependent-contract triggers, runtime adapter, exact selector, requested tier ceiling, prerequisite products/fixtures, expected runtime/memory/resource class, oracle, metric fields, budgets/baseline policy, output retention and manual-only status. Do not duplicate individual Rust test IDs when a family filter or harness discovery can provide them. Avoid a sprawling second source of simulation constants; refer to the owner configuration.

Two distinct graphs are required:

- **Build graph:** the actual Cargo dependencies and inputs needed for correct compilation, including content/assets/feature flags.
- **Verification graph:** what is useful and sufficient to investigate a change *now*. Nearly everything depends on `a2-sim`, but that does **not** imply every world, integration suite and progression seed belongs in the edit loop.

Discover source edits including staged, unstaged, untracked and relevant external content/fixtures. Accept explicit paths/components and a base revision range. If binary/pack inputs can change outside Git, include content digest/build identity and report non-reproducible dependencies rather than pretending a Git SHA covers them. Recompute selection if the input snapshot changes; a result qualifies the exact source and product hashes it ran.

Example catalogue families (verify exact test filters/CLI options in current checkout before committing them):

- `static/determinism-bans`: scoped `lint-floats` / `lint-banned`, especially deterministic crates.
- `base/math-rng`: numeric envelope, keyed RNG, duration/fixed-point boundaries.
- **Content compilation:** cardinal diagnostics, compiled-pack fingerprint, schema/lock and representative typed content.
- `battle/resolve`: scenario-level invariants, one seeded replay and measured recorder cost.
- `agent/view-decision`: subjective observation, belief/goal decision cases, `AgentView` nonleakage, deterministic decisions.
- `sim/scheduler-apply`: event ordering, turn validation, conservation, memory and scheduling work counters.
- `runtime/replay`: input log, saved checkpoint, session equivalence, format identities.
- `worldlab/storage`: serialization/digest/invariant/snapshot I/O and on-disk bytes.
- `analysis/story-report`: recognition, narration, biographies, cold/warm report rendering and memory.
- `server/gateway`: bounded local bridge/SQL/protocol tests using disposable owned resources where feasible.
- `progression/markers`: pure marker/gate logic, first-shortfall instrumentation and a strictly nonqualifying small smoke.
- `progression/long`: scenario/qualification class **manual-only**.

For a change to a high-fanout source (scheduler, RNG, serialization, content core), select a **bounded cross-layer sentinel set**: a unit/negative test, one replay/hash witness, one saved-format/verifier witness if applicable, and a relevant counter/memory check. Record downstream unrun scope. For a changed test/fixture, include that case explicitly. For an unrecognized changed path, return a coverage gap requiring policy addition or an explicit scoped override; do not choose full verification.

Implement `cargo xtask gate plan` with machine-readable output and a human explanation per selected check. Tests must prove deterministic selection, transitive ownership, missing selector rejection, new/renamed path handling, and that no automatic plan includes manual-only gates even by alias/dependency. Use existing Makefile only as a thin optional front end, not a second policy owner.

## 2. Ruthlessly tiered, **non-escalating** execution

Use these scopes, not an automatic ladder. Their precise budgets are initial *targets to calibrate*, not promises about the current host:

- **Edit**: exact changed regression(s), direct owner tests and cheap counter/contract checks; aim for seconds, with an explicit capped setup/runtime budget. No 3-seed or heavy world initialization unless a specific tiny fixture is the test itself.
- **Change**: affected contract family + bounded cross-layer sentinels, one small fixed-world shape if relevant, sampled memory growth and selected performance check only if the build/host setup is available; aim for minutes, but report actual costs. This is the normal coherent-change handoff.
- **Scenario**: an explicitly selected named workload, e.g. a 200-player synthetic/short horizon, focused battle suite, one saved-world replay, content freeze, or selected report render; may be slow. Never enter Scenario merely because a diff is broad.
- **Manual qualification**: existing `make test`, `make ci`, `make determinism`, `make probe`, `make exercise`, full release/replay/battle suites, 3/8/20 progression trials, large-world 1000-player/10-floor/180-day scenarios, visual owner review and long-running realm tests. Only user-requested or explicitly owner-invoked commands, outside automated plan and prerequisites. Distinguish three-seed diagnostic, eight-seed screen, and twenty fresh holdout qualification in both UI and records.

Names like `make quick`, `make test`, `make ci` are **not** automatic fallbacks. Keep them as manual developer commands. Implement a direct/manual-only entry with clear human consent and a hard plan-time rejection of manual targets for automated runs; do not allow environment variables or nested targets to bypass selection by accident. Do not change progression semantics, seed counts, pack/config requirements or make optional screens appear to certify a gate.

Time limits apply to process groups with cleanup. Gate prerequisites count toward wall time and the report; do not silently begin a multi-minute all-workspace compile because the selected test name is small. When a necessary build exceeds the budget, return a truthful `INCOMPLETE` with the smallest resumable step. Limit reruns and retain a diagnostic record of unexecuted checks.

Use the existing `iteration`, `iteration-test`, and `release` profiles. The `release` profile with uninstrumented worldlab remains the speed authority; iteration is useful for fast **relative** feedback but must never satisfy release-speed gates. Keep identical feature/profile fingerprints across baseline and candidate; avoid cache thrashing between `-p`, `--workspace`, and feature selections. Measure build preparation separately from test execution. No global shared Cargo target dir across worktrees; share only artifacts/caches already approved by the repository.

## 3. One small structured event/result protocol

Let Cargo/libtest, existing xtask, battlelab, worldlab, and thin shell/Python adapters retain their own execution. Add a minimal common result record (JSONL events plus a final summary is fine) containing:

- schema version, gate ID, exact source snapshot, host, toolchain, executable hash, binary profile/features, content/battle/story/overlay/calibration/release fingerprints and fixture identity when applicable;
- exact command, expected/started/completed case counts, individual statuses, seed/actor/scenario selection, duration split into preparation/execute/teardown, skip/deferred reasons;
- correctness oracle and identity/hash/metric comparison result;
- measurement kind/unit/scope, raw sample location, baseline identity, summary estimate and uncertainty, threshold, resource/host-validity evidence;
- reproducible shortest command, log/artifact paths and overall verdict.

Do not parse rendered human tables when an existing JSON report exists: `exercise.json`, `evaluation.json`, `health.json`, `matrix.json`, `meta.json`, allocation/phase records. Adapt them; do not alter core data semantics to simplify tooling. For ordinary Rust tests, capture exact libtest outcomes with a robust adapter, accounting for ignored/filtered/zero-run tests. A zero-match selector is failure. Avoid a new test framework or wrapper per crate.

Do not treat a cached result as current after relevant source/content/profile/identity changes. Never automatically bless new baselines. Keep raw per-test and per-sample evidence outside git in an owned, bounded, immutable run directory with digest and retention policy; terse terminal output links to it. Publish no user-specific paths in reproducibility artifacts that leave the host. Large world output directories retain their existing immutable run semantics; do not rewrite, prune, or recycle them as cache entries without explicit authorization.

## 4. Paired performance, deterministic work metrics and host-state validity

Distinguish **three kinds** of performance evidence:

1. **Deterministic work/growth controls:** decisions, scheduled/pop events, state bytes/actor, allocation requests/bytes per decision or fight, row/lookup counters, encoded chronicle bytes per player-day, per-day invariants, output artifact sizes, replay/checkpoint counts, report bytes. Appropriate for Edit/Change where instrumentation is cheap. These counters are not elapsed-time speed claims.
2. **Uninstrumented timing/memory comparisons:** release/release or iteration/iteration of same profile, same input, same worker setting. Paired interleaved AB/BA or randomized balanced order, bounded warmups and sampling, raw pairs retained. Keep CPU and wall measurements, not just minimum/best-of; do not silently transplant published hardware references to a different machine. Ensure correctness/semantic-workload comparability before declaring a speedup.
3. **Profiling:** existing `allocation-audit`, `profile-phases.txt`, `scripts/sample-run.sh`, `battlelab bench`, platform `sample`/`perf` and optional memory-audit. Use to explain a confirmed regression, not as a speed gate. Phase clocks contain instrumentation overhead and can legitimately change measured run hashes only through permitted observer data (world causal identity must remain fixed).

Record **before, during and after** the sample window: host arch/OS, CPU count/topology and available effective CPU set, process/job concurrency, host and process CPU utilization, frequency/thermal readings if available, load/runqueue/pressure, memory available/swap, I/O pressure, and cgroup throttling/OOM events on Linux where cgroup v2 is available. On macOS use available process CPU, memory footprint/RSS and host pressure observations; label unsupported counters. Maintain a low-overhead shared observer, not a new monitoring process per microscopic operation. Host preflight and postflight alone are insufficient for a long sample.

Reserve mutually exclusive benchmark resources across agents/worktrees through a bounded, crash-safe lock/lease or existing workspace coordination, with explicit owned resource cleanup. Ordinary tests and compilation should run under sensible slot/memory quotas; expensive timing cases run serially (not parallel seeds), with a declared A2_WORKERS value. Never change the simulation's internal scheduling semantics to satisfy an external benchmark.

Classify contamination **causally**. External agent/host contention invalidates a timing comparison; memory pressure or throttling created by the candidate itself is relevant performance failure and must not be thrown out as noise. Mark host-invalid samples, preserving raw data; bounded retries with a predeclared limit, never sample until green. Busy host -> `DEFERRED` after bounded wait, not a fabricated PASS or an hour-long spin. Do not divide measured time by load average to 'correct' it.

Use confidence intervals/paired differences and thresholds defined before viewing results. Outcomes: within budget, regression, inconclusive. Use a practical absolute floor as well as relative threshold for tiny timings, and a historical accepted anchor alongside nearby A/B baseline to prevent gradual drift. For expensive runs with insufficient pairs, state `OBSERVATIONAL` rather than claim a precise p95. Hard existing budgets (e.g. state allocation under 393,216 B/player and encoded chronicle under 2,048 B/player-day) remain authoritative and distinct from new statistical regression warnings.

**Memory scopes must be explicit:** (a) deterministic owned-state allocation bound, sampled at specified checkpoints; (b) allocation traffic, per phase; (c) process peak RSS/footprint; (d) whole-workload process-tree/cgroup peak, with anonymous/file-cache accounting where possible; (e) saved-run and chronicle bytes. `ru_maxrss` of children is *maximum of a child*, not the sum/peak of all concurrent children. For Linux whole workloads use an isolated cgroup v2 where permitted; for macOS use a scoped process-tree sampler with stated limitations. Missing peak accounting -> `UNMEASURED`, not zero. The audit feature must not be used to claim uninstrumented speed.

## 5. Concrete regression cases across the actual architecture

Register a *small initial set*, measured and demonstrably actionable, and expand by mechanism. Start with the cases below, referring to owning API/test fixtures rather than inventing another source of game truth.

- **Toolchain/build overhead:** time and peak memory to compile the smallest Rust harness/binary plus incremental rebuild after a one-file edit; Cargo build graph/cache hits where available. Detect when `make quick`'s all-workspace precompile is dominating development, while keeping necessary all-feature consistency. Do not optimize by silently omitting relevant crate features.
- **`base` / content:** keyed RNG/fixed-point correctness and throughput counters, content/cardinal compile/validation, pack fingerprint and release-producer size/time. Compare identical content source and pack flags.
- **Agent cognition:** small deterministic view/decision fixture, subjective knowledge and safety tests, number of considered candidates and `ns_per_direct_decision`, allocation requests/bytes per decision, scaling with population/contacts. No new truth access, observer dependence or weakened decision contracts.
- **Simulation scheduler/resolve:** event/turn ordering, invariants, replay, `simulation_micros` (uninstrumented), `day100_ns_per_decision` where day 100 is actually reached, population scaling (small fixed sizes then 200/1000 explicit scenarios). A truncated world lacking the measurement must be `NOT_APPLICABLE`, not a zero-time pass. Preserve identical hashes for performance-only changes.
- **Battle:** `battlelab` selected scenario and seeded digest; recorder `full` versus others via existing `battlelab bench` (its best-of result is descriptive, not statistical proof); serious measurement uses independent pairs. Track per-fight CPU/time/allocations and output event counts; distinguish combat design changes from perf changes.
- **Persistence/runtime:** snapshot/digest encode/decode, final verification, replay from checkpoints, payload size, cold load, inputs/session reproducibility. Run a short release-backed session for controller changes when selected; do not launch PostgreSQL for pure model edits.
- **Worldlab and analysis:** saved-run metrics and `health`/`stuck` read paths, story recognition and chronicle decoding, `prose` without rendering, cold versus warm `history`/`motive` and cache footprints, output size. Separate simulation, serialization, observation, decision replay, HTML render, and saved artifact I/O. Small owned fixtures for Edit; current substantial reference runs only at explicit Scenario/Manual tier. Preserve the existing 8 GB cold-render budget and the 1.1× baseline policy where applicable rather than inventing fresh defaults.
- **Server/gateway:** deterministic local input and snapshot behavior, committed publication/event paging, disposable local PostgreSQL where explicitly relevant. No network service for ordinary offline edits. Measurement reports separate DB and app process metrics.
- **Progression diagnostics:** known first-shortfall/gate-tally cases, metrics reader coverage, balance-marker parser and static budget tests. A small seeded truncated smoke can test execution and output identity, **never** qualify a progression fraction. Larger paired/screen/confirmation trials remain outside automatic gates.

Preserve the existing exercise profile's **exact six measures and budget semantics** (`experiments/exercise-profile.kdl`): `simulation_micros`, `wall_micros`, `day100_ns_per_decision`, `kept_fight_ns`, `directory_bytes`, `state_bytes_per_player`. Their author-measured references and stop lines belong there, not in the new catalogue. Likewise `worldlab batch` release-speed and replay gates keep their accepted definitions. Do not convert older reference values into globally applicable promises.

## 6. Progression qualification is a **separate statistical protocol**

Do not combine performance validity with balance success or confuse either with qualitative acceptance. Establish these distinct layers in reporting:

- **Executable correctness:** invariants, exact replay, snapshot/pack identities, deterministic output, successful complete requested runs. Failure invalidates balance readings.
- **Performance/memory qualification:** already-defined hard budgets + valid host-scoped comparisons; a simulation may be correct and still too expensive.
- **Balance/progression:** valid, unchanged shipped pack/no easing overlay and the stalled-world causal chain; three paired seeds pilot, eight screen candidate, freeze candidate, twenty fresh confirmation seeds. Preserve requested denominator, censored non-clears, survival and rank guardrails, 3-floor 200-player prerequisite, then 500-player Floor 5 at 60 days and 1,000-player Floor 10 at 120 days with the existing 18/20 rule. Failures and missing runs cannot be dropped to improve results.
- **Human qualitative readiness:** biography owner grade and narrative coherence, plus the current memory/encoded-chronicle failures recorded in `docs/BACKLOG.md`. This prequalification readiness is currently open; do not mark progression ready merely because this infrastructure campaign passes.

Prevent contamination of holdout seeds: keep confirmation sets sealed from tuning; never use them to choose candidates, re-run until success, or optimize low-level code with privileged knowledge of their outcomes. Paired baseline/candidate comparisons for balance need matching seed identities and appropriate statistics, but **timing** comparisons should not run two simulation worlds concurrently (contention). For causal invariants, a performance-only rewrite must match hashes; for deliberate content/behavior changes, label changed work and compare outcomes without claiming exact-semantic parity. Ablations and calibration grids remain deliberate experiments, not automatic regression cases.

## 7. Extremely concise, actionable reporting

Default stdout/stderr final output should be at most approximately 8 concise lines. One summary from structured artifacts, not LLM-written verdicts. Example **format only, not observed measurements**:

```text
GATE INCOMPLETE · agent/mind · source 01234567+dirty · 6/7 cases · 31s
Correctness  5 pass · 1 fail (belief::no_truth_leak) · 0 skip
Work         decisions 44,120→44,120 · same hash
Speed        94.3→100.2 ns/decision (+6.3%, inconclusive; budget +5%)
Memory       owned 80→81 KiB/player PASS · peak RSS not measured
Host         valid timing window · workers=1 · no external CPU contention
Unrun        1 relevant scenario (manual); progression 3/8/20 NOT RUN
Next         cargo xtask gate run --case agent/mind --tier edit
```

Report the **highest-priority actionable problem first**: correctness failure beats performance; broken fidelity beats speed; missing required work beats green; host-invalid timing produces `DEFERRED` not `PASS`. Include gate selection explanation via `plan --explain`; on failure show one minimal reproducer or focus test. Full details/artifacts/raw samples are available by stable run ID. Report actual test counts, profiles, seeds, memory definitions and units, not false precision. Do not bury one failing invariant under dozens of passing summaries.

A separate `cargo xtask gate status` may show the last evidence for each family, with source applicability and `STALE` after relevant changes. Do not show a historical wide run as current global success. No dashboards, tracking server, websites, historical DB, cloud upload or PR status machinery.

## 8. Agent-facing workflow and developer ergonomics

Proposed interface (implement exact spelling that best fits the current xtask CLI; document it and retain existing Make targets):

```sh
cargo xtask gate plan --changed --tier edit --explain
cargo xtask gate run --changed --tier edit
cargo xtask gate run --changed --tier change
cargo xtask gate plan --case sim/scheduler --tier change
cargo xtask gate run --case battle/resolve --tier edit
cargo xtask gate status
```

A targeted agent loop is: edit -> plan -> smallest gate -> diagnose failure -> fix -> rerun failed exact case and required paired controls -> on coherent completion run the affected Change scope -> concise handoff with unresolved/manual scope. Do not auto-upgrade to Scenario/Full. Allow an agent to select a documented scenario only when the task requires that scenario; never auto-select qualification. When a time/host budget is exhausted, park measurement as incomplete with a reproducible command, preserving already completed correctness evidence.

Keep planned invocations shell-safe (argv arrays, no eval of manifest strings), bound output size, detect stale plans and cancelled child processes, and test that one agent cannot corrupt another agent's immutable samples. Session/worktree concurrency follows present repository rules and source pins. Build artifacts/fixtures share only when identities and ownership are safe. All background processes/timed-out children must be reaped; host reservation released on process death.

## 9. Performance optimization campaign after instrumentation is trustworthy

After the catalogue, runner, oracles, host telemetry, and baselines are validated, profile and fix the highest-cost *shared mechanism*, not whichever case happens to look largest. Prioritize:

1. Unnecessary recompilation/build-profile churn and repeated pack preparation in edit loops.
2. Agent view/decision allocation and population-dependent work, without any changed subjective information boundary.
3. Scheduler and resolver work/temporary state, keeping exact event order and causal hashes.
4. Battle recorder and event-copy overhead shared by full and headless execution.
5. Snapshot/chronicle growth, compression, replay and saved-world verification **without weakening per-day invariants or changing serialized causal semantics**.
6. Analysis/history rendering and cold cache memory, preserving byte output where the change is intended to be performance-only.

Use measured phase shares, deterministic counters and a before/after matched case to justify each optimization. A speedup is rejected if it makes a required fidelity or memory gate fail. Do not introduce blanket parallel simulation, unkeyed randomness, HashMap/HashSet in causal state, skipped validations, semantic sampling, unbounded caches, GPU work or background asynchronous evaluation as an optimization shortcut. Preserve the documented rejected optimizations in `docs/PERF.md`; reopen one only with new discriminating evidence. Avoid synthetic compiler benchmarks being used to prove game simulation speed.

## 10. Implementation gates (unattended and bounded)

**A. Catalogue/selection.** Implement manifest, deterministic planner, source/fixture identity, manual-only barrier and exact-case matching. Negative tests try to select `make ci`, `make exercise`, multi-seed qualification or manual targets through transitive prerequisites and must fail before starting a process. Confirm a touched one-test Rust source plans a narrow gate; a scheduler change plans a bounded cross-layer set; an unknown content file reports an uncovered path.

**B. Correctness runner/report.** Execute selected Rust, determinism-negative, battle, content and small simulation checks through existing tools. Record complete counts and a terse verdict. Timeouts/reap, missing IDs, zero runs, cache/worktree drift and mock failures get tests. Do not run comprehensive tests as part of implementing the framework.

**C. Work and resource signals.** Attach existing allocation/phase counters, performance cases, controlled memory and host telemetry; validate sample and comparison classification on synthetic fixed-duration and interference fixtures. Ensure no instrumentation-to-speed confusion. Prove baseline immutability, source/product pins, and host contention versus candidate-induced pressure classification.

**D. Representative integration.** Demonstrate actual Edit/Change selections for one cognition test, one battle case, one simulation/snapshot case, one report/chronicle case and one content/CLI test; show why selection is neither too broad nor silently incomplete. Exercise a short owned world **only if** its selected gate requires it. All larger progression cases remain unrun, including the three-seed diagnostic.

**E. First optimization.** Identify a measured shared overhead and remove it with exact matching outputs/hashes on affected fixtures plus a valid A/B perf+memory comparison. If no stable measurement or justified candidate is found, do not invent a speedup; leave a functioning framework and a ranked evidence-backed backlog.

**F. Documentation and closeout.** Update `AGENTS.md`, `docs/OPERATIONS.md`, `docs/PERF.md`, `docs/TUNING.md` only where the behavior/ownership requires it, and a short catalogue guide. Keep `ROADMAP`'s readiness and qualification policy unchanged. Preserve all manual Make targets. No PR/CI workflow, unsolicited full suite or changing budgets to green. Commit reviewed, coherent changes according to the repo's owner instructions. Finish with the compact gate summary, the source snapshot, selected/omitted scopes, measured improvement if supported, and reproduction instructions.

## Minimum acceptance assertions

- A routine focused source edit can complete without building the full workspace or simulating a large world, **when** its true dependency/test requirements allow that; measured build+verification cost is reported.
- A broad shared-engine edit selects a justified bounded sentinel set and reports what was intentionally unrun, rather than executing all descendants.
- All manual-only gates are unreachable from automatic selection, fallback, dependency expansion, and normal agent workflows. Even `make quick` is selected only by explicit policy, not blindly per edit.
- Every selected test ID runs and is counted; failed or missing required work cannot be hidden by a green summary.
- Performance/memory comparisons identify their measurement scope, executable/pack/profiles, sample validity and host state. External contention and candidate-generated resource pressure are distinct.
- The existing 384-KiB/player, chronicle-per-player-day, exercise budgets, determinism/replay, and progression 3/8/20 gates are unchanged; no relaxation through profiling or shorter tests.
- Retained baseline and candidate artifacts are immutable and cannot change across the measured pair. Old results become stale when their dependencies change.
- Source, unit, battle, simulation, rendering, and progression layers have discoverable owners; report output is short and actionable.
- No new broad, automated acceptance path; no Buck2 or parallel test framework. The owner can still manually invoke the existing full workflows at will.

The overriding success criterion is **fast, trustworthy agent iteration**: the smallest relevant test/performance/memory evidence for the change, with honest gaps and almost no ceremony. Save expensive simulation budgets for actual progression questions.
