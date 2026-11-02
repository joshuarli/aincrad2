# Campaign: a streamed, sharded world

## Status

Goal: one 10,000-player, 100-floor, 90-day run and its bounded history page, with the
simulation and render together under a 32 GiB peak on this 48 GiB host, and the 90-day run
inside 10 minutes of wall time at 18 shards. The 500-person balance loop stays at or under
1 GiB and within 10 percent of its recorded baseline.

Owner decisions (2026-11-01):

- **Shard first.** The sharded path may change run hashes and behaviour. `--shards 1` stays
  the exact serial reference; sharded runs are a new run mode, not a migration.
- **Bounded page.** If a full per-event page cannot fit the budget, cap or sample per-event
  detail while keeping the front page and every floor.
- **32 GiB combined.** The simulation and render peaks together are the campaign's memory
  budget, superseding the roadmap's 8 GiB for this campaign. The 80 percent host rule still
  applies. After P5 they are sequential processes; the gate is the sum of the two peaks,
  the stricter reading, so it also holds if they ever overlap.

Last accepted: none. Baseline and gates are measured at `033a7ef5f` (release
`e4722201abbaec20`); the run/render split is the 500/5/3 proof below. Next: **SW0**
measurement harness, **SW1** split run/render, then **SW5** as the shard go/no-go before
any streaming slice. A place-load probe (Baseline) bounds place sharding near 1.6×, so the
shard path is expected to park at SW5 unless the owner allows splitting a place by player.
Red: no failing gate; day-cap screens end as `Stalled` by design and
have `invariant_error: null`.

Resume: `Execute SW0 of docs/CAMPAIGN-STREAMING-WORLD.md, then SW1, then SW5; follow Status.`

## Charter

- Decide and keep going. Record a decision only when a later slice depends on it.
- Within the owner's grant, proceed without waiting. A plan does not provide missing
  permission; park an item that needs authority outside the grant.
- One writer. Every slice is serial, in the order SW0, SW1, SW5, SW2, SW3, SW4, SW6-SW10.
  SW5 runs before the streaming slices because its result decides whether SW6-SW9 run.
- Parity first. `World::hash` covers `SAVE_FORMAT` and the serialized world
  (`crates/sim/src/world.rs:381`), so P4's format bump changes every hash by construction.
  Before SW3, a serial run must reproduce the pre-campaign hash on the 500/5/60 and
  10k/100/3 fixtures. SW3 re-baselines once: the post-SW3 binary must decode to the same
  chronicle and the same state as the pre-SW3 binary for those fixtures, and its new hashes
  become the reference. After that, `--shards 1` must reproduce the re-baselined hash. A
  sharded difference is deliberate and recorded; a serial difference is a bug.
- Measure every memory or speed claim with `scripts/measure-run.sh` on an uninstrumented
  release build. Report wall, user CPU, peak RSS, peak state and the shard count. Run
  `perf-gate-ready -s` before a timed comparison and monitor swap; a busy host means the
  comparison is deferred.
- Commit each accepted slice as a Conventional Commit with scope `streaming-world` and the
  item ID in the body. No pushes, no formatters, no `--no-verify`.
- Fix an egregious problem met on the way in its own commit, to a threshold stated in
  numbers. Record anything else in Status and leave it.
- Hard stops: an irreversible or outside-the-repo action, a boundary this doc forbids, or a
  loop that cannot check anything. Park the item with its cause and retry condition.

## Decisions

### Owner

- **O1 Shard first (2026-11-01).** Build the shard runtime before a bit-identical
  parallel-decision kernel. Frozen-view decisions are not a prerequisite. This reverses
  [D214](DECISIONS.md#d214--cut-the-cost-of-people-away-from-the-front-not-the-cores)'s
  rejection of parallel decisions for the sharded run mode; D214's 2× bound was for
  decisions alone, while shards also parallelise apply and resolvers. Record the reversal in
  `DECISIONS.md` with SW5's result, not at close. Reversed by an owner decision to take
  fidelity back.
- **O2 Bounded page (2026-11-01).** A capped or sampled page is acceptable when a full
  per-event page cannot fit the budget; the run and every floor stay. Reversed by an owner
  decision to require every event.
- **O3 32 GiB combined (2026-11-01).** The simulation and render together peak at or under
  32 GiB on this host. Reversed by an owner memory target.

### Prescribed

- **P1 One log type.** `ChronicleLog` is the one event log. Extend it with sealed segments
  and a scan API; do not add a second `EventLog` type. It already has the access patterns
  (`crates/model/src/chronicle.rs:8`) and already splits kept from recent events (`:56`).
- **P2 Segments are immutable.** A sealed segment is `Arc`-shared and never mutated again.
  The tail is the only mutable part. A clone shares sealed segments; this is what makes
  floor replays and the sharded run affordable.
- **P3 Scan, do not materialise.** Whole-history readers use a visitor (`scan`) or a
  borrowed reader. Every API that hands out one slice of the whole log leaves the streaming
  path: `all()`, `Index<RangeFull>`, the range `Index` impls (about 49 `chronicle[a..b]`
  sites), `recent()` as a whole-history reader, `chunks()` (`report/prose/structure.rs:85`)
  and the raw-pointer identity in `crates/analysis/src/frozen.rs:34`. `partition_point`
  searches every segment, not only the tail. `get` and `Index<usize>` keep returning
  `&ChronicleEvent` only for resident events; a read of a sealed, non-resident event goes
  through a reader that pins the decoded segment for the reader's lifetime.
- **P3a The run holds what the window keeps.** The live simulation reads old events by id
  (`crates/model/src/view.rs:388` on every view build, `crates/sim/src/guild_admin.rs:225`,
  `:309`) and scans the whole log backwards (`crates/sim/src/crime.rs:262`, `:371`). The
  `--chronicle-window 2` run already proves the simulation needs only `kept` plus `recent`:
  the same simulation at 1.50 GiB. During a run, the resident log is exactly what
  `ChronicleLog::retire`'s keep predicate keeps plus the tail; every other event goes to a
  sealed segment on disk instead of being dropped. The run never decodes a segment, so the
  decode cache serves only the render and verification. This uses the window's predicate,
  not the window, as the memory solution; nothing is lost.
- **P4 Streamed storage.** `chronicle.bin` becomes a framed container of independently
  compressed `A2CH` segments. The writer appends a segment when it seals; the reader
  decodes a segment on demand through a bounded cache. Checkpoint bodies and final histories
  are written through a hashing writer to a temporary file and renamed. No whole-history
  `Vec<u8>` is built. `RUN_FORMAT` 29→30, `SAVE_FORMAT` 81→82, codec v5. Old runs are
  refused; there is no migration. The bump changes every final hash; see the parity rule in
  the charter.
- **P5 Run and render are separate processes.** `make run` runs `worldlab world
  --no-history`, then `worldlab history RUN --no-decisions` on the saved run. The page path
  and bytes stay the same. The `world` default keeps its in-process render for compatibility
  and tests; only `make run` uses the split.
- **P6 Stories leave the run.** `world`/`run` do not recognise stories. `history` (or a
  `stories` step it calls) recognises from the streamed chronicle and writes
  `story-log.bin`/`observations.json`, bound to the executable and final hash like
  `decisions-replayed.bin`. A missing or stale story log is recomputed; it is never
  trusted silently.
- **P7 Shards are places, not only floors.** Floor shards alone cannot reach the target:
  the front floor held 59 percent of the decision time at 10,000 people before the
  `at-the-front` settling (`SCALING.md:206`). The partition assigns places; the busy floor
  is split by place. A floor has about ten places (`content/floors/1/codex.kdl`), and in a
  20-day run only the first two or three floors are populated, so the partition has 10-30
  occupied places to spread. One shard may carry at most 1.5/N of the load: 8.3 percent at
  18 shards, 18.75 percent at 8. Any single place above that share makes the target
  unreachable by place partition. Because shards meet at a barrier every minute, the wall
  cost is the slowest shard in each minute, so the balance metric is the barrier ratio
  `Σ_minute max_shard(work) / Σ_minute mean_shard(work)`, not max/mean over the window.
  The target is a barrier ratio ≤1.5, with day 1 excluded because the start town is
  monolithic. SW5 measures this before any streaming or shard runtime is built.
- **P8 Cross-shard delivery is a boundary.** A shard applies its local turns against the
  minute-start global state. Cross-shard effects are delivered at the next minute boundary
  in `(time, shard, local-sequence)` order. Global event ids are assigned at merge and
  causes that name cross-shard events are rewritten. A behaviour difference is expected and
  recorded; `--shards 1` is exact.
- **P8a Every `World` field has a shard class.** Before SW6 writes runtime code, it lists
  every `World` field (`crates/sim/src/world.rs:55`) in one of four classes, in the SW6
  commit body: place-local (owned by the shard that owns the place), player-local (moves
  with the player), global read at the barrier (a minute-start copy, double-buffered), and
  global written through the mailbox (guilds, the wanted board, bosses, crimes, commitments
  and the like). A field that fits no class blocks SW6.
- **P8b Players move between shards at the barrier.** A player whose turn moves them to a
  place another shard owns is handed off at the next minute boundary with their
  player-local state, in `(time, shard, local-sequence)` order. A party or raid moves as one
  unit and is owned by its leader's shard while it is formed. Handoffs are counted and
  reported with the cross-shard share.
- **P9 No machine-dependent results.** The shard count is an explicit run input recorded in
  `meta.json`; it is never inferred from the core count. The thread count may vary speed,
  not results. Workers use `a2_base::native_parallel` (`crates/base/src/native_parallel.rs:33`),
  return input order, have one owner, bounded queues, no locks and no async.
- **P10 Gates.** The 20-day serial baseline is 196.9 s of simulation. Eight shards must be
  at least 4× faster (≤49.2 s) and eighteen at least 6× (≤32.8 s) on the same fixture. The
  90-day run wall target is ≤10 minutes; the 500/5/60 balance loop stays ≤1 GiB and within
  10 percent of its recorded baseline. A missed speed gate parks the shard path with the
  measured cause; memory/streaming slices remain accepted.

### Delegated

- **Segment size and cache.** Default a segment at 65,536 events or one simulated day,
  whichever is smaller; default the decode cache at 64 MiB. Bound the segment to 16k-256k
  events and the cache to 16-256 MiB. Log the measured choice with the 20-day peak.
- **Partition heuristic.** Assign whole floors first, then split the busiest floor by place;
  a deterministic tie-break by `(floor, place id)`. If no partition reaches a barrier ratio
  ≤1.5, split further by content region, never by player id inside one place. Log the
  chosen partition, the barrier ratio, the cross-shard share and the handoff count.
- **Page cap.** Choose the HTML byte cap and per-event detail cap from the 20-day
  measurement, within the owner's bounded-page decision. Keep the front page, every floor's
  tab and every death; cap repeated event detail only. Log the cap and the page size.
- **Shard count default.** `--shards` defaults to 1. `make run` takes `SHARDS ?= 8`; the
  acceptance explicitly runs 8 and 18. The run's metadata records the number.

## Baseline

Host 2026-11-01: 18 cores, 48 GiB, load average 2.76, `perf-gate-ready -s` ok
(`mem_free` 80 percent, swap 235/1024 MiB), 477 GiB free disk. Source `033a7ef5f`; release
`e4722201abbaec20`. The table's runs are seed 69, shipped content, `--screen`, uninstrumented
release. The `batch` line saying `Stalled` at the day cap is `finish_stalled`, not a failure.

| Run | Simulation | Wall | Peak RSS | Peak state | Notes |
|---|---:|---:|---:|---:|---|
| 10k / 100 floors / 3 days | 29.9 s | 40.9 s | 0.87 GiB | 395 MB | day-cap end; no invariant error |
| 10k / 100 floors / 20 days, full history | 196.9 s | 231.3 s | 3.19 GiB | 738 MB | 4,779,069 events; 227 MB encoded, 44.7 MB stored |
| 10k / 100 floors / 20 days, `--chronicle-window 2` | 200.3 s | 209.7 s | 1.50 GiB | 738 MB | same simulation; history and story recognition removed |

The 1.69 GiB gap (3.19 − 1.50) between the full-history and windowed 20-day runs is the resident
chronicle, propagation history and story recognition; it is the memory the streaming work
must remove. The docs' seed-3 figure (395 s, 1.66 GiB at 20 days) is not this build's seed-69
figure; the fresh numbers above are the campaign baseline.

Foundation proofs:

- **The run/render split is byte-identical.** A 500/5/3 saved run rendered in-process by
  `world` and separately by `worldlab history --no-decisions` produced identical 3.7 MB
  pages (`cmp` clean). The in-process run peaked at 222 MB; the separate render at 206 MB.
  This is the proof SW1 relies on.
- **The chronicle API is narrow, but not as narrow as `all()`.** `rg` finds 26
  `chronicle.all()` sites in 7 files, most of them tests, plus about 49 range-slice sites,
  `chunks()` and a raw-pointer identity (P3). The rest of the `iter`/`get`/index sites
  borrow events. The live simulation reads old events by id and by backwards scan (P3a);
  the windowed run shows the keep predicate covers them. `PropagationHistory` already
  seals 4,096-record compressed chunks with a flat serialization
  (`crates/sim/src/state.rs:279`, `:350`); `ChronicleLog` already separates kept, recent
  and retired events. This is the precedent for sealed segments, not a new design.
- **One field dominates, so place shards stop near 1.6×.** A probe over a saved seed-69
  10k/100/20 `world` run counted decided events (those with reasons) by minute and place
  after day 1, then packed places greedily into N shards. 33 places were occupied; West
  Field held 32.4 percent of the work, Town of Beginnings 22.0, Horunka 15.1, Tolbana 9.6.
  The barrier ratio was 1.58 at 2 shards, 2.54 at 4, 4.92 at 8 and 11.0 at 18; the speedup
  bound was 1.3×, 1.6×, 1.6× and 1.6×. Days 2-5 alone gave 1.5× at 4 shards and above. Event
  counts stand in for decision time, so SW5 must confirm it with timing, but no plausible
  weighting turns a 32 percent place into the 8.3 percent that 18 shards need. Unless the
  owner allows splitting a place by player through the mailbox, P10's 4× and 6× gates are
  out of reach, and SW5 is expected to park SW6-SW9.
- **The in-process 20-day render is the largest memory cost.** The same 10k/100/20 `world`
  run with its in-process page peaked at 9.47 GiB (298 s wall, 319 s user), against 3.19
  GiB for the `batch --screen` run without a page. SW1's split and SW4's streamed page matter
  more than the baseline table suggests.

Loop timings (first run, release test build):

| Gate | Prepare | Checks | Result |
|---|---:|---:|---|
| `worldlab/storage` | 178.6 s | 0.85 s | pass |
| `sim/scheduler-apply --tier change` | 210.7 s | 6.64 s | 8/8 pass |

The loop is compile-dominated; reuse the target directory and do not clean between slices.
The full `make ci` is a close gate only.

Known red: none. Pre-existing warnings in `a2-content`, `a2-agent`, `a2-sim` and
`a2-worldlab` are not campaign work unless they break a gate. A day-cap screen ending as
`Stalled` is expected.

## Sequence

Sizes: SW0 S, SW1 S, SW2 L, SW3 L, SW4 L, SW5 M, SW6 L, SW7 L, SW8 L, SW9 M, SW10 S.
Order: SW0, SW1, SW5, SW2, SW3, SW4, SW6, SW7, SW8, SW9, SW10. Items are listed by number.
Each item is a slice with one local acceptance. Owned files are the only files the item may
change; a change outside them is a blocker to report, not to absorb. Shared contracts
(`World`, `ChronicleLog`, storage formats) have one writer.

### SW0 — Measurement harness

Owns `scripts/measure-run.sh` (new). No product code.
Prerequisite: none.
Acceptance: `scripts/measure-run.sh .work/tmp/sw0.json -- target/release/worldlab batch
--seeds 69 --screen --content content --players 10000 --floors 100 --day-cap 3 -o
.work/tmp/sw0-run` writes JSON with `wall_ms`, `user_ms`, `peak_rss_bytes` and `exit`,
samples RSS every two seconds, and leaves no process. The JSON must be within 20 percent of
40.9 s and 0.87 GiB. Re-run the 20-day windowed command and get 1.50 GiB ±20 percent.
SW0 also records the baselines later gates compare against, each with the command it gates:
the 10k/100/3 in-process `world` peak (SW1), the 10k/100/20 full-history `world` wall and
peak (SW3, which runs `world`, not `batch --screen`), and a serial 10k/100/60 `batch
--screen` wall and peak, so SW9's 90-day target rests on a measured cost per player-day
instead of the 20-day figure. Cost per player-day grows with run length (D214: 2.6 ms over
20 days, 3.6 ms over 60).

### SW1 — Split run and render

Owns `Makefile`, `crates/worldlab/src/main.rs`, `crates/worldlab/src/main.rs` tests,
`docs/worldlab.md`.
Prerequisite: SW0.
Add `world --no-history`; `make run` runs `world --no-history` then `history RUN
--no-decisions`. The page path is unchanged. The `world` default keeps its render.
Acceptance: capture the pre-change page for `make run DAYS=3 PLAYERS=500 FLOORS=5 SEED=3`;
after the change `cmp` the new page against it, byte-identical. On a 10k/100/3 run,
`scripts/measure-run.sh` records the `world --no-history` peak and the separate `history`
peak beside SW0's in-process `world` peak; neither process may exceed the in-process peak.
The 500/5/3 proof saved only 7 percent (222→206 MB), so no fixed saving is gated.
`cargo xtask gate run --case worldlab/storage --tier edit` passes.

### SW2 — Event-log access API

Owns `crates/model/src/chronicle.rs`, the 26 `all()` call sites (including
`crates/worldlab/src/storage.rs` and `crates/worldlab/src/main.rs`) and
`crates/analysis/src/frozen.rs`.
Prerequisite: SW5 (accepted or parked).
Add `scan`, a stable log identity and a borrowed reader; move every whole-log slice API
named in P3 off whole-history readers, including the range-slice sites in `report/**`,
`analysis/why.rs`, `analysis/retelling.rs` and `sim/violence.rs`, `chunks()` and the
`frozen.rs` pointer identity. Keep the Vec-backed implementation and every byte of
behaviour.
Acceptance: `cargo xtask gate run --case sim/scheduler-apply --tier change`,
`worldlab/storage --tier edit` and `analysis/story-report --tier edit` pass; outside tests,
no caller of `ChronicleLog` uses `all()`, `Index<RangeFull>`, a range `Index`, `chunks()`
or `recent().as_ptr()` (the slice-returning impls may remain only for the tail); a 500/5/60
`batch --screen` final hash equals the pre-change hash.

### SW3 — Streamed history, checkpoints and stories

Owns `crates/model/src/chronicle.rs`, `crates/sim/src/world.rs`,
`crates/sim/src/state.rs`, `crates/worldlab/src/storage.rs`, `crates/worldlab/src/main.rs`,
`crates/analysis/src/chronicle_storage.rs`, `crates/analysis/src/stories.rs`,
`docs/STRUCTURE.md`, `docs/architecture.md`.
Prerequisite: SW2.
Sealed `Arc` segments and a bounded cache; the resident log is the keep predicate plus the
tail (P3a); `A2CH` v5 container; streaming checkpoint bodies and final histories; shared
floor prefixes; story recognition moved to the render step; the format bumps and the
old-run rejection; the one-time hash re-baseline in the charter.
Acceptance: `cargo xtask gate run --case worldlab/storage --tier edit` and
`sim/scheduler-apply --tier change` pass. A 10k/100/20 `world --no-history` run measured by
SW0 peaks at ≤2.5 GiB and takes ≤1.75× SW0's 10k/100/20 full-history `world` wall. The run
decodes no segment (a counter proves it). `worldlab verify RUN` passes; a 3-day saved run's
separate `history --no-decisions` page still matches the pre-change page byte-for-byte; the
500/5/60 and 10k/100/3 fixtures decode to the pre-SW3 chronicle and state, and their new
hashes are recorded as the serial reference. `rg` shows no whole-history `encode` or
`Vec<u8>` body in `write_histories`/`CheckpointWriter::prepare`; the old-format rejection
case passes.

### SW4 — Streamed, bounded history page

Owns `crates/worldlab/src/report/**`, `crates/analysis/src/frozen.rs`,
`crates/worldlab/src/report.rs`, `crates/worldlab/src/storage.rs` (load only).
Prerequisite: SW3.
Load the segmented log lazily; read it with `scan`; keep the report's caches bounded; write
the HTML through a `BufWriter` instead of one `String`; apply the delegated page cap only
when the 20-day measurement says it is needed.
Acceptance: `cargo xtask gate run --case analysis/story-report --tier edit` passes.
`history` on the 20-day saved run completes with the run and render together ≤32 GiB and a
page equal to the pre-change page for the small run (`cmp`). The render path must write
through a `BufWriter` and never hold the whole 20-day page as one `String`; the 90-day cap
is proven in SW9.

### SW5 — Shard measurement and partition

Owns `crates/worldlab/src/shard.rs` (new), `crates/worldlab/src/main.rs` (command wiring),
`crates/sim/src/shard_probe.rs` (new) and the one-line hooks it needs in
`crates/sim/src/world.rs` (decision and apply timing by place) and
`crates/sim/src/receipt.rs` (cross-place writes). The hooks are off unless the probe is on
and change no hash.
Prerequisite: SW1. It runs before SW2 because its result decides whether SW6-SW9 run.
Add `worldlab shard-plan`: instrument a serial 10k/100 run, record per-minute per-place
decision and apply work, cross-place reads and writes and moves between places, and emit a
deterministic partition into N shards. Whole floors first, then the busy floor by place;
tie-break `(floor, place)`.
Acceptance: `shard-plan --seed 69 --players 10000 --floors 100 --day-cap 20 --shards 8`
and `--shards 18` run in ≤2× the serial screen and print every place once, N shards, the
barrier ratio (P7) over days 2-20, the largest single place's share of work, the
cross-shard event share and the handoff rate. `cargo test -p a2-worldlab` includes a
partition determinism case. If the barrier ratio cannot reach 1.5 at 18 shards, report the
measured cause and the shard count that does reach it; if none of 4, 8 or 18 reaches it,
park SW6-SW9 and ask the owner whether to allow splitting a place by player through the
mailbox. Do not fake the partition. The streaming slices (SW2-SW4) proceed either way.

### SW6 — Two-shard state and merge

Owns `crates/sim/src/shard.rs` (new), `crates/sim/src/world.rs` (shard hooks),
`crates/sim/src/state.rs`, `crates/worldlab/src/shard.rs`, `crates/worldlab/src/main.rs`
(run mode).
Prerequisite: SW5 accepted (not parked) and SW4.
First write the P8a field classification. Then add `--shards N` with a local player/place
state per shard (a dense local table or a full-length slot table; log the choice), a shared
immutable content, the P8b handoff and a deterministic merge. First proof is a disjoint
fixture: two shards, no cross-shard traffic, per-shard final hashes equal to two serial
worlds. Second proof is a handoff fixture: one player walks between places owned by two
shards and arrives with state equal to the serial run's.
Acceptance: the disjoint two-shard fixture matches the serial hashes; the handoff fixture
matches the serial player state; `cargo test -p a2-sim`
shard cases pass; `sim/scheduler-apply --tier change` passes. No behaviour comparison is
claimed yet.

### SW7 — Cross-shard mailbox

Owns the shard runtime, `crates/model/src/chronicle.rs` (id mapping),
`crates/worldlab/src/storage.rs` (sharded run format), `docs/STRUCTURE.md`,
`docs/worldlab.md`.
Prerequisite: SW6.
Cross-shard effects delivered at minute boundaries in `(time, shard, local-sequence)` order;
global event ids assigned at merge; causes rewritten; `RUN_FORMAT`/`SAVE_FORMAT` record the
shard count. A shard applies local turns against the minute-start global state; refusals are
counted.
Acceptance: 8 paired seeds, 2,000 players, 10 floors, 20 days, serial and 4 shards, sized
by the memory rule. Deaths, clear days and career changes hold within the paired seed
spread, judged as `BALANCE.md` judges a fidelity change. The 20-day barrier ratio at 4
shards is recorded beside SW5's prediction. Two
runs with the same seed, content and shard count have the same final hash; a different
shard count may differ and is recorded. Four shards are at least 1.5× faster in simulation
time than serial on the 2k/10/20 fixture. `sim/scheduler-apply` and `worldlab/storage` gates
pass.

### SW8 — Scale to 10k, 100 floors, 20 days

Owns the shard runtime (`crates/sim/src/shard.rs`, `crates/worldlab/src/shard.rs`),
`crates/worldlab/src/main.rs` (run mode), `Makefile` (`SHARDS ?= 8`),
`crates/worldlab/src/storage.rs` (shard metadata only), `docs/OPERATIONS.md`,
`docs/worldlab.md`.
Prerequisite: SW7.
Place-level shards on the busy floor; load balancing; 8 and 18 shard runs.
Acceptance: 10k/100/20 with 8 shards simulates in ≤49.2 s and with 18 in ≤32.8 s. The
20-day sharded run peaks at ≤16 GiB, and `scripts/measure-run.sh` records wall, CPU, peak
RSS, peak state and shard count. `worldlab verify` passes; two runs with the same seed,
content and shard count have the same final hash. `cargo xtask gate run --case
sim/scheduler-apply --tier change` and `worldlab/storage --tier edit` pass.

### SW9 — Full 90-day run and page

Owns no product files; writes the final run under `runs/` and the measured report. A fix it
needs goes back to SW3, SW4 or SW8 in its own commit, not into this proof.
Prerequisite: SW8, or SW4 with SW6-SW8 parked. When the shard path is parked, SW9 proves
the serial streamed 10k/100/90 run and its page within the memory budget, reports its wall
against SW0's per-player-day cost, and records the 10-minute target as missed with SW5's
measured cause.
Acceptance: 10k/100/90 with 18 shards completes in ≤10 minutes wall; the run and render
together peak at ≤32 GiB; the page renders with every floor and the front page, at or under
the chosen byte cap; `worldlab verify` passes; the same seed/content/shard-count run repeats
its final hash; `scripts/measure-run.sh` records the figures.

### SW10 — Close

Owns the docs named below and dead-code removal only.
Prerequisite: SW0-SW9 accepted, or a recorded park with its cause.
Run `cargo xtask gate plan --changed --tier change`, then every gate it lists; `make
quick`; `make ci`; `make determinism`; the sharded determinism case. Run the review skill
(`ultrareview` if installed) and fix P1/P2. Update `ROADMAP.md`, `SCALING.md`, `PERF.md` and
`DECISIONS.md` with the measured numbers and the 32 GiB supersession. Update
`STRUCTURE.md`, `worldlab.md` and `OPERATIONS.md` for the format, run-option and command
changes. Delete the old whole-history writer and any shim the streaming path leaves unused;
keep the `--shards 1` serial simulation and the `world` default render. No pushes.

## Acceptance

| Deliverable | Command | Threshold |
|---|---|---|
| Streamed history | `scripts/measure-run.sh` on 10k/100/20 `world --no-history` | ≤2.5 GiB peak; ≤1.75× SW0's full-history `world` wall; no segment decoded |
| Memory budget | run + render on the 90-day run | sum of the two peaks ≤32 GiB; swap flat |
| History page | `history` on the 20- and 90-day runs | page renders; small page `cmp`; every floor and front page; ≤ cap |
| Partition | `shard-plan --day-cap 20 --shards 8` and `18` | every place once; barrier ratio ≤1.5; largest place share, cross-shard share and handoff rate printed |
| Shard parity | disjoint 2-shard fixture; handoff fixture | per-shard hashes equal serial; handed-off player equals serial |
| Shard behaviour | 2k/10/20, 8 paired seeds serial vs 4 shards | deaths, clear days, careers within the paired spread |
| Shard speed | 10k/100/20 | 8 shards ≤49.2 s; 18 shards ≤32.8 s |
| Determinism | `make determinism`; same seed/count shard run | serial passes; sharded hash repeats |
| Balance loop | 500/5/60 `batch --screen`, `A2_WORKERS=1` | ≤1 GiB; within 10 percent of the recorded baseline |

## Needs environment

None. Every proof runs on this host (18 cores, 48 GiB). Before a timed comparison run
`perf-gate-ready -s`; if it is busy, defer the comparison, not the correctness run. The
combined 32 GiB target fits under the 80 percent host rule (38.4 GiB) with 6.4 GiB left for
the rest of the machine. If the executor runs elsewhere, record the host and scale the
speed target by cores; the memory target is absolute.

## Execution boundary and non-goals

Authorized: local edits and tests; commits on the integration branch; run, batch and
worktree directories under `runs/`, `batches/`, `.work/wt/` and `.work/tmp/`; up to 18
workers and 32 GiB combined; `cargo build`, `cargo test`, `cargo xtask gate`, `make run`
and the named `make` gates.

Forbidden: pushing or force-pushing; deleting branches; changing content, calibration or
balance rules; redesigning the history page; migrating old runs; using a chronicle window
as the memory solution; adding a dependency without a stated performance gate (none is
expected); running an all-seed batch or `make ci` outside a named gate; leaving a process
or a dev server running; writing outside the repo or `.work/`; `/tmp` for scratch.

Contract changes to surface in the owning docs when they land: `RUN_FORMAT` 29→30,
`SAVE_FORMAT` 81→82, `A2CH` v5, the new sharded run mode and its event ordering, the
two-process `make run`, the derived `story-log.bin`, and the 32 GiB campaign budget
superseding the roadmap's 8 GiB. Non-goals: no new game rules or content, no visual
redesign, no SDK/protocol change beyond the sharded run, no old-run migration, no multi-host
distribution, no balance tuning.

## Reference

| Path:line | Role |
|---|---|
| `crates/model/src/chronicle.rs:8` | `ChronicleLog`; `:22` `get`, `:30` `iter`, `:42` `all`, `:56` `retire` |
| `crates/sim/src/world.rs:55` | `World`; `:86` chronicle, `:104` propagation, `:516` bounded scheduler, `:605` decision |
| `crates/sim/src/receipt.rs:187` | `record`; `:194` event id, `:229` push |
| `crates/sim/src/state.rs:279` | `PropagationHistory`; `:350` seals compressed chunks |
| `crates/sim/src/presence.rs:7` | place buckets; `:18` `by_place` |
| `crates/base/src/native_parallel.rs:33` | bounded input-order workers |
| `crates/worldlab/src/storage.rs:326` | checkpoint writer; `:373` body prepare, `:542` histories, `:577` load, `:634` floors |
| `crates/worldlab/src/main.rs:1028` | `world` run; `:1039` in-process page, `:1164` floor replay, `:1195` final prepare |
| `crates/analysis/src/stories.rs:128` | typed events; `:135` recognition |
| `crates/worldlab/src/report.rs:403` | tabs; `:481` render |

Longer design material: [SCALING](SCALING.md), [PERF](PERF.md), [architecture](architecture.md),
[worldlab](worldlab.md), [VERIFICATION-GATES](VERIFICATION-GATES.md).
