# Execution sequence

Owner instructions, 2026-10-07, including the later population, early-clear and
performance acceptance revisions. Complete and record each stage before starting
the next. The first two stages concern individual simulations and complete
history generation, not just running independent seeds in parallel.

| Stage | Population | Floors | Days | Objective |
|---|---:|---:|---:|---|
| 1 | 1,000 | 3 | 30 | Accepted by the owner after mimalloc integration and focused verification; no further numerical performance gate. |
| 2 | 1,000 | 3 | 90 | Separate performance stage waived by the owner; proceed to canonical balance. |
| 3 | 1,000 | 3 | 7, 14, 30, then 180 | Resume canonical balance in the roadmap's stages: Floor 1 by day 7 in about 90% of runs, Floor 2 by day 14 in about 75%, Floor 3 by day 30 in about 90%, confirmed over 180 days; about 2% living rank-II+ at Floor 1 clear, and effectively absent early rank V. |
| 4 | As specified | As specified | As specified | Finish waves two and three in the roadmap, in their documented dependency order. |
| 5 | 1,000 | 10 | 180 | Finish the frontier with respectable measured speed; target the Floor 9 clear time's 90th percentile at or below day 180. |

The canonical campaign has 1,000 players. Balance iterates at
1,000 players and three floors with a day cap that rises from 7 to 14 to 30 as
each stage in the roadmap passes; 180 days confirms. Read each stage gate on
twenty seeds with living raid strength and casualties;
one unusually lucky clear is insufficient. Investigate Town of Beginnings
retention and failure to reach the boss before tuning combat in isolation.
The earlier 200-player campaign contract and 200-player, 90-day performance
stage are superseded. Historical measurements retain their original populations.
The existing 2% early-rank target now means about 20 distinct living players
from the initial 1,000.

The final target is interpreted as 90% of runs clearing at least Floor 9 by day
180. Confirm any different interpretation before judging frontier acceptance.

## Optimization policy

- Work on several independent improvements together. Profile real runs; pursue
  numerical techniques, integer portable SIMD, compact layouts, unnecessary
  cloning and allocations, and coarse independent parallel work when they help.
- Prefer fast repeated arithmetic and simple local reuse to intricate caches.
- Bounded loss of fidelity is authorized for large performance gains. State the
  changed behavior and measure outcomes alongside speed.
- Preserve deterministic reproduction for a fixed version, pack, seed and input
  log; subjective native and external observations; ownership; truth validation;
  and the established order of causal transactions and scheduler events.
- Use focused tests and the requested small run while iterating. Reuse build
  artifacts. Do not run full CI by default, add dependencies without permission,
  run formatters, or git push.

## Evidence and continuation

Record warm command wall time separately from simulation time, CPU time and
peak memory. Record content fingerprints, seed, final hash, population and day
cap. Compare equivalent profiles and account for deliberate fidelity changes.
Keep stage status, verified changes, unsuccessful trials and the next concrete
action in checkpoints. A shorter day cap is not a throughput speedup.

## Current status

On 2026-10-07 the owner requested mimalloc, then accepted the performance goals
once that integration and focused verification finish, to expedite campaign work.
The tenfold native target and separate 90-day performance stage are superseded;
historical measurements below retain their actual outcomes. Further performance
prototypes were stopped. Canonical balance follows the allocator integration.

The superseded three-day stage is complete. [Three quiet unprofiled pairs](single-run-1000-3d-2026-10-07.json)
measure median native time 14.455583 → 3.396864 seconds (4.26×),
and complete default history wall time 35.99 → 8.99 seconds (4.00×).
The actual candidate `make run PLAYERS=1000 FLOORS=3 DAYS=3` also took 8.98 seconds.
Each version reproduced its own final hash in all three separate processes.

This combines scalar nerve arithmetic reuse, bounded stranger attention and
explicitly requested alternative decision scoring. That change used world pack format 40;
old packs must be rebuilt. Default histories retain causes and reasons;
`worldlab keep-decisions RUN` recovers detailed choice scores and refreshes HTML.

The fidelity change shifts the seed-1 smoke from 67 to 71 fights and 2 to 3
combat deaths. Peak memory rises from a median 782,960 to 1,000,668 KiB, and
chronicle and snapshot sizes grow. These outcomes judge neither balance nor
long-run scaling. Portable integer SIMD was tried in isolation; its default
target improvement was modest and was not shipped.

The current 30-day performance stage is active; the tenfold native target has
not yet been demonstrated. [The 30-day profile](commitment-validation-1000-30d-2026-10-07.json)
found repeated commitment-cause validation consuming 63% of CPU samples. One
ordered pass reduces complete command wall time from 229.09 to 87.69 seconds
(both profiled single samples), with byte-identical saved history and HTML.
[Owned commitment receipts](owned-receipts-1000-30d-2026-10-07.json) further reduce
native time to 34.437700 seconds and full history wall time to 77.77 seconds,
with identical chronicle and HTML. The frozen original native baseline measures
155.297830 seconds: this is 4.51× faster, short of the tenfold target of at most
15.529783 seconds. [Native copy removal, registry grouping and frozen report
tallies](report-reuse-1000-30d-2026-10-07.json) bring native time to 31.740404
seconds (4.89× against the original) and complete history wall time to 63.76
seconds, with byte-identical causal state, snapshots and HTML. The tenfold target
remains unmet. [Quote/stat reuse and shared fight dossiers](quote-dossier-1000-30d-2026-10-07.json)
bring native time to 30.294622 seconds (5.13×) and complete history wall time to
59.42 seconds, again with identical saved causal state, snapshots and HTML.
[Narrow native hearsay reads and reuse gossip orderings](native-scan-1000-30d-2026-10-07.json)
reduce native time to 27.117102 seconds (5.73×) and whole history to 54.37
seconds, with identical saved state and HTML. The tenfold target is still unmet.
[The eight-stranger trial](attention8-trial-1000-30d-2026-10-07.json) saved only
4% native time and increased whole-history time, so it was rejected; the
quota remains 32. The run records 8.23 million learned-fact events out of
8.74 million total events. [A bounded local deed audience](local-audience-1000-30d-2026-10-07.json)
reduces matched native time from 28.217003 to 23.296034 seconds, complete
history wall time from 56.78 to 32.22 seconds and peak memory from 6.36 to
1.41 GiB. Ordinary deeds initially reach the performer's local attention,
participants and the performer; public milestones keep all-present witnessing.
World pack format 41 adds this authored policy; packs must be rebuilt. The
quota remains 32. The original native baseline is now 6.67× slower, so the
tenfold target remains unmet. All three candidate seeds reproduce and have
valid invariants; fights and deaths change modestly and neither policy reaches
a boss attempt. All three controls also reproduce in separate processes. The parallel batch
evaluation exceeded allocation capacity; six saved runs were verified
sequentially instead. [Exact lookup and arithmetic shortcuts](exact-local-1000-30d-2026-10-07.json)
further reduce native time to 21.899497 seconds (7.09× against the original),
with complete history wall time 30.71 seconds. Saved causal state and HTML
remain identical. The tenfold target is still unmet. The 90-day performance
stage, balance, roadmap and frontier stages have not started.

[The luck audience and outcome-copy trials](luck-outcome-trial-1000-30d-2026-10-07.json)
were rejected. The quiet adjacent baseline measures 24.80 seconds native;
the trial all-present control takes 25.05 seconds and local luck audience
24.23 seconds. A 3.3% native reduction does not justify another witness
fidelity change and pack contract change. The outcome-copy prototype also
has no demonstrated gain and was removed. World pack format remains 41.
The tenfold target remains unmet.

[Borrowed resolver evidence and recipe scratch](borrowed-resolver-1000-30d-2026-10-07.json)
reduce adjacent native time from 22.25 to 21.68 seconds, with a fresh candidate
repeat at 21.49 seconds (approximately 7.2× against the frozen original).
Whole-history time is 30.35 seconds and repeats at 30.12 seconds. These are
small measured gains, about 2.6–3.4% native, with every causal file, snapshot
and complete HTML byte identical. No contract or per-agent state changes.
The tenfold target remains unmet.

[Steadiness source masks, threshold reuse and empty craft scans](source-mask-1000-30d-2026-10-07.json)
bring native time to 20.91 seconds, repeating at 20.58 seconds (about
7.5× against the original). Whole-history time is 29.79 seconds and repeats
at 29.25 seconds. State, snapshots, tuning samples and complete HTML remain
byte identical. Two shared compiled masks add 216 bytes to memory accounting;
adding or removing a steadiness row requires rebuilding runtime references.
The tenfold native target remains unmet.

[A release build trial](release-build-trial-1000-30d-2026-10-07.json)
takes 19.90 seconds native and 28.44 seconds for complete history, about
3.3% and 2.8% less than the adjacent iteration build. Saved state and HTML
remain identical. Its targeted rebuild takes 3 minutes 33 seconds; iteration
remains the feedback default. The tenfold target is still unmet.

[The compact intention, local stat cache and flat curve trial](compact-stats-trial-1000-30d-2026-10-07.json)
was rejected. The adjacent control takes 20.69 seconds native and 29.24 seconds
whole history; the combined prototype takes 20.91 seconds and repeats at
20.78 seconds, with whole history 29.91 and 29.75 seconds. Its memory bound
saves only 51 KB for 1,000 players. State, snapshots and HTML remain identical,
but no measured gain justifies the extra allocation and cache. All prototype
source changes were removed. Existing mind and step size documentation was
corrected. The tenfold target remains unmet.

[Adjacent refusal fame reuse](refusal-fame-1000-30d-2026-10-07.json)
measures 20.40 seconds native and repeats at 20.50 seconds against the
20.69-second adjacent control, a small 0.9–1.4% gain. Whole-history time is
29.00 and 29.13 seconds. Every saved causal artifact, snapshot, memory bound
and HTML remains identical. The full checked tally is computed once before
any mutation; no player cache is added. A diagnostic frame-pointer build
now gives usable Rust caller stacks and identifies scoring inputs as another
remaining cost. The tenfold target remains unmet.

[The raw consideration cache and exact steadiness-row trial](input-rows-trial-1000-30d-2026-10-07.json)
was rejected. The adjacent control takes 20.51 seconds native; the candidate
takes 20.75 seconds and repeats at 20.29 seconds. Whole-history times are
29.17, 29.42 and 29.07 seconds. This inconsistent result does not justify
the extra temporary cache and stronger pack-edit rebuild requirement. All
prototype source changes were removed. A stale snapshot test now checks
the declared current format while still rejecting legacy format39. Saved
causal state, snapshots and HTML remain identical. The tenfold target is unmet.

[An iteration profile-guided compiler trial](pgo-iteration-trial-1000-30d-2026-10-07.json)
trains on seeds2 and3 and measures held-out seed1 at19.56 seconds native,
repeating at19.05 seconds against20.26 seconds for an adjacent normal control.
Whole-history times are27.07 and26.14 seconds. Both guided processes preserve
all causal files, snapshots, memory accounting and HTML. Targeted training and
guided builds take1m47s and1m55s; training histories add82 seconds. The warm
native gain is6% and the original baseline is about8.15× slower. Default build
configuration remains as shipped; the tenfold target remains unmet.

[The release compiler trial](pgo-release-trial-1000-30d-2026-10-07.json)
uses profile feedback, optimization level 3, thin LTO and one codegen unit.
Held-out seed 1 takes 18.20 seconds native, about 8.53× faster than the
original iteration baseline. Complete history takes 30.56 seconds in this
profiled process. All causal artifacts, snapshots and HTML remain identical.
Training and guided builds each take approximately three minutes. These
experimental flags remain outside the default workflow; the tenfold target
is unmet.

[The direct mind transfer and CPU tuning trial](direct-mind-cpu-trial-1000-30d-2026-10-07.json)
measures 20.35 seconds native with the final observation conversion removed,
and 20.43 seconds with CPU-specific compiler flags. Both preserve all saved
causal artifacts and controller parity. The direct transfer remains as a
simplification; CPU-specific default flags were rejected. Neither demonstrates
a useful speed gain. The tenfold target remains unmet.

[The bundled memory routine trial](builtin-mem-trial-1000-30d-2026-10-07.json)
rebuilds the installed standard library with its memory routines enabled, but
disassembly shows the linker still selects the existing libc copy routine.
The run takes 20.26 seconds native and 29.00 seconds for complete history;
saved causal artifacts remain identical. The flags were rejected: this trial
did not substitute the intended implementation or show a useful gain.

[The installed allocator trial](jemalloc-trial-1000-30d-2026-10-07.json)
uses the same dynamically linked binary with either the default allocator or
the installed jemalloc library. Warm native time falls from 20.33 seconds to
16.71 seconds; complete history falls from 28.01 to 22.27 seconds. Both
allocator processes and both controls preserve every saved causal artifact,
snapshot, memory-accounting file, tuning frame and HTML byte. The gain is
17.8% native and 20.5% whole history. Dependency approval is pending before
production integration; this external-library trial alone remains below the
tenfold native target.

[The frozen projection and streaming hash trial](frozen-projection-hash-trial-1000-30d-2026-10-07.json)
keeps derived perception locally across review recording and borrows self
statuses. Native time is 20.00 seconds, repeating at 19.95, against 20.68 seconds
for an adjacent direct-mind control; whole history takes 28.86 and 28.74 seconds
against 29.30. All saved causal files, snapshots, memory accounting and HTML
remain byte identical, and four focused view tests pass. The internal view
ownership API changes to borrowed `Cow` statuses; serialized formats remain
unchanged. A snapshot hash stream passes its byte-equivalence checks but
regresses complete history to 35.37 and 35.63 seconds; helper inlining still
takes 34.76 seconds. The entire streaming prototype was removed. The tenfold
target remains unmet.

[Receipt buffers and borrowed learning causes](receipt-buffers-1000-30d-2026-10-07.json)
remove temporary cause collections and reuse empty-term reason backing. Native
time is 19.89 seconds, repeating at 19.74; whole history takes 28.23 and 27.96
seconds. Peak RSS falls by about 220 MiB. The native gain is small, about 0.3–1.1%
against the repeated frozen-view candidate. Every causal artifact, snapshot,
state-memory bound and HTML byte remains identical. Five receipt tests, 70 social
tests, two commitment receipt checks and three audience checks pass. Learning
now accepts borrowed cause-ID slices internally; serialized contracts and mutation
order remain unchanged. The tenfold target remains unmet.

[The geometric history allocation trial](geometric-history-trial-1000-30d-2026-10-07.json)
replaces fixed reservation blocks with amortized growth. A focused allocation-growth
test fails under fixed blocks and passes with amortized reservation, but the real
30-day case shows no useful timing gain: 19.95 and 19.86 seconds native, and
28.18 and 27.93 seconds whole history. The recorded state bound increases from
89.5 to 117.2 MB; causal files, snapshots and HTML remain identical. The existing
allocation policy is retained, and the complete prototype and its test are removed.
The tenfold target remains unmet.

[Belief kind ranges](belief-kind-1000-30d-2026-10-07.json)
select existing native key ranges before projection and preserve supplied order
for owned observations. Native time is 19.48 seconds, repeating at 19.41, against
19.74 seconds for the receipt-buffer repeat. Whole history takes 27.84 and
27.48 seconds. All causal files, snapshots, memory accounting and HTML remain
byte identical, and five focused view tests pass. The added Rust query requires
no new cache, backing or mutation contract. The original baseline is about 8×
slower; the tenfold native target remains unmet.

[Static mimalloc integration](mimalloc-1000-30d-2026-10-07.json)
takes 16.41 seconds native and 23.15 seconds for complete history, against the
previous 19.41 and 27.48 seconds. All saved causal artifacts and snapshots remain
identical. Peak RSS rises by about 125 MiB. The audit wrapper now forwards to the
chosen allocator, with a reproduced regression and thirteen passing tests; normal
and audited Worldlab builds both select mimalloc. The owner accepts the performance
work after this integration and waives the numerical and 90-day gates. Proceed to
parallel canonical balance experiments, then waves two and three. `make ci` is
explicitly deferred until balance and both waves are complete.
