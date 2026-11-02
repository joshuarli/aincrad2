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
  applies.

Last accepted: none. Baseline and gates are measured at `033a7ef5f` (release
`e4722201abbaec20`); the run/render split is the 500/5/3 proof below. Next: **SW0**
measurement harness, then **SW1** split run/render. Red: no failing gate; day-cap screens
end as `Stalled` by design and have `invariant_error: null`.

Resume: `Execute SW0 of docs/CAMPAIGN-STREAMING-WORLD.md, then SW1; follow Status.`

## Charter

- Decide and keep going. Record a decision only when a later slice depends on it.
- Within the owner's grant, proceed without waiting. A plan does not provide missing
  permission; park an item that needs authority outside the grant.
- One writer by default. SW4 and SW5 may run in parallel only after SW3 is accepted and
  only on the owned files named below. Every other slice is serial.
- Parity first. `--shards 1` must reproduce the pre-campaign hash on the 500/5/60 and
  10k/100/3 fixtures. A sharded difference is deliberate and recorded; a serial difference
  is a bug.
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
  parallel-decision kernel. Frozen-view decisions are not a prerequisite. Reversed by an
  owner decision to take fidelity back.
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
  borrowed reader. `all()` returns a slice and is removed from the streaming path; `get`
  and the resident tail keep their reference API. A decoded segment stays address-stable
  for as long as a reader holds it.
- **P4 Streamed storage.** `chronicle.bin` becomes a framed container of independently
  compressed `A2CH` segments. The writer appends a segment when it seals; the reader
  decodes a segment on demand through a bounded cache. Checkpoint bodies and final histories
  are written through a hashing writer to a temporary file and renamed. No whole-history
  `Vec<u8>` is built. `RUN_FORMAT` 29→30, `SAVE_FORMAT` 81→82, codec v5. Old runs are
  refused; there is no migration.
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
  the front floor holds 59 percent of the decision time at 10,000 people
  (`SCALING.md:206`). The partition assigns places; the busy floor is split by place. The
  balance target is max/mean ≤1.5 over the measured window with day 1 excluded, because the
  start town is monolithic; the 20-day balance is rechecked in SW7. SW5 measures this before
  any shard runtime is built.
- **P8 Cross-shard delivery is a boundary.** A shard applies its local turns against the
  minute-start global state. Cross-shard effects are delivered at the next minute boundary
  in `(time, shard, local-sequence)` order. Global event ids are assigned at merge and
  causes that name cross-shard events are rewritten. A behaviour difference is expected and
  recorded; `--shards 1` is exact.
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
  a deterministic tie-break by `(floor, place id)`. If no partition reaches max/mean ≤1.5,
  split further by content region, never by player id inside one place. Log the chosen
  partition and the cross-shard share.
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
- **The chronicle API is narrow.** `rg` finds 26 `chronicle.all()` sites in 7 files; the
  rest of the 348 `iter`/`get`/index sites borrow events. `PropagationHistory` already
  seals 4,096-record compressed chunks with a flat serialization
  (`crates/sim/src/state.rs:279`, `:350`); `ChronicleLog` already separates kept, recent
  and retired events. This is the precedent for sealed segments, not a new design.
- **The front floor dominates.** The partition must split places inside the front floor,
  because a floor-only shard would leave 59 percent of decision time in one shard
  (`SCALING.md:206`). SW5 measures the place-level partition before the runtime is built.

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

### SW1 — Split run and render

Owns `Makefile`, `crates/worldlab/src/main.rs`, `crates/worldlab/src/main.rs` tests,
`docs/worldlab.md`.
Prerequisite: SW0.
Add `world --no-history`; `make run` runs `world --no-history` then `history RUN
--no-decisions`. The page path is unchanged. The `world` default keeps its render.
Acceptance: capture the pre-change page for `make run DAYS=3 PLAYERS=500 FLOORS=5 SEED=3`;
after the change `cmp` the new page against it, byte-identical. On a 10k/100/3 run,
`scripts/measure-run.sh` shows the `world --no-history` process peak at least 15 percent
below the pre-change in-process `world`. `cargo xtask gate run --case worldlab/storage
--tier edit` passes.

### SW2 — Event-log access API

Owns `crates/model/src/chronicle.rs`, the 26 `all()` call sites (including
`crates/worldlab/src/storage.rs` and `crates/worldlab/src/main.rs`) and
`crates/analysis/src/frozen.rs`.
Prerequisite: SW1.
Add `scan`, a stable log identity and a borrowed reader; remove `all()` from whole-history
readers. Keep the Vec-backed implementation and every byte of behaviour.
Acceptance: `cargo xtask gate run --case sim/scheduler-apply --tier change`,
`worldlab/storage --tier edit` and `analysis/story-report --tier edit` pass;
`rg -n '\.chronicle\.all\(\)' crates | rg -v '_tests|/tests/'` is empty; a 500/5/60
`batch --screen` final hash equals the pre-change hash.

### SW3 — Streamed history, checkpoints and stories

Owns `crates/model/src/chronicle.rs`, `crates/sim/src/world.rs`,
`crates/sim/src/state.rs`, `crates/worldlab/src/storage.rs`, `crates/worldlab/src/main.rs`,
`crates/analysis/src/chronicle_storage.rs`, `crates/analysis/src/stories.rs`,
`docs/STRUCTURE.md`, `docs/architecture.md`.
Prerequisite: SW2.
Sealed `Arc` segments and a bounded cache; `A2CH` v5 container; streaming checkpoint bodies
and final histories; shared floor prefixes; story recognition moved to the render step; the
format bumps and the old-run rejection.
Acceptance: `cargo xtask gate run --case worldlab/storage --tier edit` and
`sim/scheduler-apply --tier change` pass. A 10k/100/20 `world --no-history` run measured by
SW0 peaks at ≤2.5 GiB and takes ≤1.75× the 231.3 s wall baseline (≤405 s). `worldlab verify
RUN` passes; a 3-day saved run's separate `history --no-decisions` page still matches the
pre-change page byte-for-byte. `rg` shows no whole-history `encode` or `Vec<u8>` body in
`write_histories`/`CheckpointWriter::prepare`; the old-format rejection case passes.

### SW4 — Streamed, bounded history page

Owns `crates/worldlab/src/report/**`, `crates/analysis/src/frozen.rs`,
`crates/worldlab/src/report.rs`, `crates/worldlab/src/storage.rs` (load only).
Prerequisite: SW3. May run in parallel with SW5; their owned files are disjoint.
Load the segmented log lazily; read it with `scan`; keep the report's caches bounded; write
the HTML through a `BufWriter` instead of one `String`; apply the delegated page cap only
when the 20-day measurement says it is needed.
Acceptance: `cargo xtask gate run --case analysis/story-report --tier edit` passes.
`history` on the 20-day saved run completes with the run and render together ≤32 GiB and a
page equal to the pre-change page for the small run (`cmp`). The render path must write
through a `BufWriter` and never hold the whole 20-day page as one `String`; the 90-day cap
is proven in SW9.

### SW5 — Shard measurement and partition

Owns `crates/worldlab/src/shard.rs` (new), `crates/worldlab/src/main.rs` (command wiring).
Prerequisite: SW1. May run in parallel with SW4; their owned files are disjoint and neither
may touch the other's files.
Add `worldlab shard-plan`: instrument a 5-day 10k/100 serial run, count per-place decisions
and cross-place reads/writes, and emit a deterministic partition into N shards. Whole
floors first, then the busy floor by place; tie-break `(floor, place)`.
Acceptance: `shard-plan --seed 69 --players 10000 --floors 100 --day-cap 5 --shards 18`
runs in ≤2× the serial five-day screen and prints every place once, N shards, max/mean ≤1.5
over the measured days 2-5 (day 1 excluded), and the cross-shard event share; SW7 rechecks
the 20-day balance. `cargo test -p a2-worldlab` includes a partition determinism case. If
max/mean cannot reach 1.5, report the measured cause and park SW6-SW9; do not fake the
partition.

### SW6 — Two-shard state and merge

Owns `crates/sim/src/shard.rs` (new), `crates/sim/src/world.rs` (shard hooks),
`crates/sim/src/state.rs`, `crates/worldlab/src/shard.rs`, `crates/worldlab/src/main.rs`
(run mode).
Prerequisite: SW5.
Add `--shards N` with a local player/place state per shard (a dense local table or a
full-length slot table; log the choice), a shared immutable content and a deterministic
merge. First proof is a disjoint fixture: two shards, no cross-shard traffic, per-shard
final hashes equal to two serial worlds.
Acceptance: the disjoint two-shard fixture matches the serial hashes; `cargo test -p a2-sim`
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
Acceptance: 4 seeds, 2,000 players, 10 floors, 20 days, serial and 4 shards. Deaths, clear
days and career changes for each sharded seed lie inside the serial four-seed range. Two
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
Prerequisite: SW8.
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
| Streamed history | `scripts/measure-run.sh` on 10k/100/20 `world --no-history` | ≤2.5 GiB peak; ≤1.75× 231.3 s wall |
| Memory budget | run + render on the 90-day run | together ≤32 GiB; swap flat |
| History page | `history` on the 20- and 90-day runs | page renders; small page `cmp`; every floor and front page; ≤ cap |
| Partition | `shard-plan --shards 18` | every place once; max/mean ≤1.5; cross-shard share printed |
| Shard parity | disjoint 2-shard fixture | per-shard hashes equal serial |
| Shard behaviour | 2k/10/20, 4 seeds serial vs 4 shards | deaths, clear days, careers inside serial range |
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
