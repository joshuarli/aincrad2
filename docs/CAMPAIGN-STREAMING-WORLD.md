# Campaign: a streamed world on a minute barrier

## Status

Goal: one 10,000-player, 100-floor, 90-day run and its bounded history page, with the
simulation and render together under a 32 GiB peak on this 48 GiB host, and the 90-day run
inside 10 minutes of wall time on 18 workers. The 500-person balance loop stays at or under
1 GiB and within 10 percent of its recorded baseline.

Owner decisions (2026-11-01):

- **Parallel first.** The parallel path may change run hashes and behaviour. The serial run
  stays the exact reference; barrier mode is a new run mode, not a migration.
- **Bounded page.** If a full per-event page cannot fit the budget, cap or sample per-event
  detail while keeping the front page and every floor.
- **32 GiB combined.** The simulation and render peaks together are the campaign's memory
  budget, superseding the roadmap's 8 GiB for this campaign. The 80 percent host rule still
  applies. After P5 they are sequential processes; the gate is the sum of the two peaks,
  the stricter reading, so it also holds if they ever overlap.
- **Split places by person.** Work is divided by people, not places. People in one place
  meet through the minute barrier, one minute late.

Last accepted: SW0, SW1, SW5, SW2, SW3, SW4, SW6; SW9 for the serial path. Baseline and gates are measured at `033a7ef5f` (release
`e4722201abbaec20`). **SW7 and SW8 are parked** (owner decision, 2026-11-03), and SW10 closed the campaign
([D226](DECISIONS.md#d226--close-the-streaming-world-campaign-on-the-serial-path)). Every gate the change plan lists passes at the
campaign's head. `make ci` passes its determinism, battle and layout stages; its tests stage fails
only on two frozen report tests that already fail at `033a7ef5f` ([BACKLOG](BACKLOG.md)). The review's
three P2 findings are fixed.
SW7 parks on two measured causes. Speed: the serial merge and delivery cost more than half a
serial run (below). Behaviour: on 8 paired seeds of 2k/10/20 (seeds 1-8), barrier mode creates
far fewer commitments. Party invites fall from 330,902 to 49,969 and meals from 217,530 to
68,750, so kept commitments per seed fall from 23,299-26,183 to 5,686-8,949. Deaths per
seed fall from 32-60 to 2-31, and floors cleared from 2 on every seed to 0-2: Floor 2
opened on days 5-7 serially, but on days 6-14 or never under the barrier. Each barrier seed
refuses 659-847 of 13,162-14,990 stock claims and 152,171-188,384 of 1,162,285-2,019,908
deliveries, and reruns 3,973-5,897 companies. The parallel path needs cross-company proposals
to land, not only a faster merge, before it can be screened again. SW8 needs SW7, so it parks
with it. SW6 history:
Done: the census and provisional ids (`51408691e`); the cheaply copied world (`f7ab4ef2b`,
`eba617373`, `dfda03117`): `World::company_copy` and `settle_copies`, per-person fields as
`ByPerson` overlays, the chronicle, event queue and service log as a shared base plus the copy's
own suffix, 52 cold fields behind `Shared`. `barrier-plan --census` rehearses decisions and wake
completion on copies; its test now requires every company unit to be rehearsed and the copy to end as the world does. Previously it covered
only 1,129 of 2,473 units on the 40-person fixture. On 500/5/60, five interleaved serial pairs
(`eba617373` against `dfda03117`) repeat hash `9479fef13a59e244`: median wall 24.37 / 25.13 s,
user CPU 23.86 / 24.51 s, peak RSS at most 269.9 / 273.1 MiB. The timing difference is within
the observed spread and the 10 percent budget; all readiness checks pass and swap stays flat.
This measures the shared queue and services, before the wake-rehearsal extraction. Ledger,
tallies and propagation stay cloned and merge as deltas. The expanded 500/5/3 census (seed 69,
allocation-audit release, one worker) rehearses all 34,879 units with no field differences;
mean copy cost is 6.97 µs per unit, a diagnostic across decisions and wakes, not an
uninstrumented speed claim. Its peak RSS is 178.9 MiB. The wake-extraction slice passed its census test and
`sim/scheduler-apply --tier change` (8 cases, stable inputs). Typed effects now defer knowledge,
incident continuations, relationship feedback, aggregate fame, news and stress, as well as
whole commitment, join/leave, guild, crime, treatment and romance operations. A copy carries
its company's members and refuses undeferred outsider writes. A turn suspends after a deferred
operation and resumes its remaining acts and chosen action after delivery, without deciding
again; it keeps belief evidence, failure feedback and withdrawal-only restrictions. Combat
interruptions discard the suffix with the same tally as serial, and failed deferred actions
schedule the existing rejection wait. Ten focused coupled-operation, medical and handoff tests
pass, including three regressions from independent review. Item references in actions, plans,
book beliefs and duties are covered by the ID rewrite (`39de9f55d`). The fresh serial 500/5/60
seed-3 run keeps the full reference hash (23.63 s wall, 22.28 s user, 280.7 MiB peak, one
worker; one observational run, not a new speed claim). The SW6 runtime is in: `worldlab` run
commands take `--barrier`, which runs each minute as companies on cheap copies across `A2_WORKERS`
and merges them in company key order. A changed field with no merge rule, or a merge conflict,
reruns that company serially on the merged world and is counted by field. Every conflict is settled
before the first write, so a rejected company leaves the world unchanged; the earlier partial
absorb corrupted fame history on 1000/10/5. The 2k/10/3 seed-69 run repeats final hash
`582ec23f13ebe314` at workers 1, 4 and 18: 3,952 minutes, 146,015 units, 126,592 merged and 18,269
fell back (`locations` 9,390, `garden` 6,828, `waters` 848, `dwellings` 639, `parties` 524,
`storylet_cooldowns` 27). Barrier mode is a new run mode, off by default. Those fallback counts predate the scheduler fixes
below. Merge rules for the remaining fallbacks are still open. Resume found that settling an already-owned `ByPerson` erased its
entries; a regression now covers owned and repeated settlement. A minute with no due companies
now flushes fame changes and ends its active state before returning. Focused tests also cover
unchanged world state after a late-field merge conflict and serial person-state parity for
isolated wait turns. The scheduler fixture now also finishes isolated episodes and decides again with each person
identical to serial. The join fixture accepts a party invite and checks the next minute
company. Companies finish their own ready decisions before merging. Newly due work created
at delivery waits until the next minute, and a company lists its leader only once.
Estate purchases now claim finite lots in seed/minute/place order and preserve a refusal
when the last lot has gone. The runtime reports claim and delivery refusal totals. The claim
fixture covers eight seeds, reversed input order, workers 1 and 4, one payment and one refusal.
Pending decisions carry a ready minute, so a bounded caller cannot resume a continuation in
its old minute or skip it for a later queued event. Counted serial reruns remain interim,
not acceptance of P8c. A release 2k/10/3 run exposed a medical expiry loop before it
completed: serial outside-event handling kept renewing a terminal condition while its due
wake waited in company work. That run was stopped and its timing discarded. Condition ends
now run with their owner's wakes, including same-minute follow-ups. A condition behind a
deferred treatment completes after that treatment at delivery. Both regressions pass, and
the full optimized simulation suite passes (1,369 passed, 3 ignored). A one-person terminal
fixture also exposed the missing `AllDead` marker. Barrier exits now mark the last death
and seal terminal commitments as serial exits do; all nine focused barrier cases pass. The rebuilt
2k/10/3 seed-69 run at `572766153` repeats hash `6b158e809202eb30` at workers 1, 4 and 18.
It peaks at 2.86 GiB on one worker, with swap flat. Timing was discarded because the host
became busy. The 2k/10/20 diagnostic also completes with valid daily invariants. Its profile
finds full item-ledger copying and delta/merge scans on the serial path. The ledger now shares
untouched item counters and merges sparse `LedgerDelta`s; its copy table also backs `ByPerson`.
The dense snapshot sequence is unchanged. Five interleaved release pairs against `572766153`
on 2k/10/3, seed 69, four workers, repeat the full barrier hash: median wall 12.66 / 7.97 s
(ranges 12.26-13.03 / 7.84-8.53), user CPU 16.10 / 11.09 s, peak RSS 2.93 / 1.48 GiB.
Five interleaved serial 500/5/60 seed-3 pairs keep hash `9479fef13a59e244`: median wall
24.42 / 24.46 s (ranges 23.70-25.55 / 23.99-25.18), median user CPU 23.92 / 23.92 s,
peak RSS 281.2 MiB on either side, within the 10 percent and 1 GiB budgets.
All readiness checks pass and swap stays flat. The optimized all-feature simulation suite
passes (1,379 passed, 3 ignored), as do seven weekly-flow and ten economy-marker cases.
Propagation now shares its chunk table and unsealed prefix between company copies, with
private appended records and unchanged sequence bytes. Five interleaved 2k/10/3 release
pairs against the ledger build retain the hash: peak RSS 1,520.5 / 1,412.3 MiB, median
wall 7.64 / 7.61 s (ranges 7.55-8.12 / 7.29-8.20), with no measurable elapsed improvement.
Five serial 500/5/60 pairs retain the reference hash: median wall 25.17 / 25.18 s
(ranges 24.66-25.56 / 24.54-27.40), peak RSS 281.9 / 271.0 MiB. Readiness checks pass
and swap stays flat. The six propagation cases and nine barrier cases pass; independent
review finds no demonstrated P1/P2 defect.
Recipe completion no longer forces a `garden` replay merely by setting and clearing its
transient ingredient-use marker. A changed pointer is compared with the garden's original
value before classifying it as a write. The regression merges one recipe to the exact
serial world hash; all ten focused barrier cases pass. Actual garden changes still require
a merge rule or a counted rerun.
ID placement now also rewrites the company's extracted delivery work. Previously only the
copied world was rewritten, so a later company's learning could cite an earlier company's
event and a resumed turn could target its item. The regression failed with event 0 instead
of the placed event 1; it now delivers the correct cause and repairs each company's own
new item. All eleven focused barrier cases pass. `sim/scheduler-apply --tier change`
passes all eight cases with stable inputs, including its agent, replay and storage sentinels.
The fresh 2k/10/3 seed-69 iteration run at `f0d53e207` repeats hash `48eff2ca629fa8e83`
at workers 1, 4 and 18: 13,269 reruns, including 10,822 `locations`, 1,078 `dwellings`,
742 `waters`, 537 `parties` and only four real `garden` changes. These are correctness
and counter checks, not timing evidence. Independent party rows now merge without a
serial replay; changes to the same row are refused before any person is written, and
party-table cardinality changes retain the counted rerun. Both merge orders reproduce
the expected full world hash. All thirteen focused barrier cases pass.
Run-mode persistence from SW7 is pulled forward so the remaining runtime experiments can
be saved and verified. Run format 31 and snapshot format 82 bind serial/barrier mode and
retain sparse suspended turns, their ready minute and cumulative counters. Worker budgets
remain unsaved and restore to one worker. All 53 checkpoints of the serial 500/5/60 seed-3
reference preserve the entire previous serialized world body, followed by 13 zero bytes;
chronicle, propagation, fights and input files are byte-identical. The new format's final
hash is `bfdc2195e93126fb`, and saved serial verification passes. Detailed tuning and decision
scoring traces are serial-only; barrier archives retain basic metrics and recorded reasons.
Multi-day archive verification exposed a serialized serial-scheduler guard being reset by
each barrier `run_until` call. Restricting that reset to serial mode makes split and whole
calls agree. The two-day saved regression with all features and all 12 changed-path Change
gate cases pass. Before encounter claims, the 2k/10/20 barrier archive verifies hash
`48dcac6f6140a333` and renders with `--no-decisions`. Encounter pools now have keyed
admission before merge. Speculative requests allocate the minute-start stock; reduced
allocations and other serial reruns obey their quotas. Refused attempts queue the next-minute
rejection wait. Location pool debits merge with capacity and first-discovery preflight.
Qualification exposed a pre-existing expedition merge bug: an insignificant closure removes
its row, and later rows shift. The merge now preflights changes and closures by expedition ID
and leaves other companies' updates intact (`c6a988ee4`). All 21 integrated barrier cases,
the allocation-order case and static determinism checks pass. Independent review of claim
admission finds no demonstrated P1/P2 defect. The current 2k/10/3 seed-69 runtime repeats
hash `b3f842e4cd35a3c2` at workers 1, 4 and 18. It reports 2,500 encounter claims, 553 refused
slots and 2,745 serial reruns, with only two `locations` reruns; the 500/5/60 seed-3 serial
reference still has hash `bfdc2195e93126fb`. The current 2k/10/20 archive verifies hash
`a40d8fd0082ef878` and renders with `--no-decisions`. It reports 9,759 claims, 650 refused
slots and 13,468 reruns, led by `waters` (8,593) and `dwellings` (1,758). All 11 selected
Change gate cases pass with stable inputs. The iteration correctness run peaks at 1.40 GiB
RSS and rendering at 0.98 GiB, with no swap growth; these are not release performance gates.
Water stock now has keyed claims too: the 2k/10/3 seed-69 runtime repeats hash
`6b911da0414d7f63` at workers 1, 4 and 18 with 3,060 claims, 566 refused slots and 2,030
reruns, none of them `waters` (759 before); the 500/5/60 seed-3 serial reference is
unchanged. The 2k/10/20 archive verifies hash `5a81cd24af8e8c8f` and renders with
`--no-decisions`; its reruns fall from 13,468 to 9,302, led by `standing` (3,834), `dwellings`
(1,518) and `outsider` (1,281).
SW6 accepted: the worker-count, never-meet, join and claim fixtures pass, the full `a2-sim`
suite passes, and `sim/scheduler-apply --tier change` passes all eight cases with stable inputs.
SW7 speed is the open problem. On 2k/10/20 seed 69 the serial run takes 25.5 s; barrier mode
took 62.3 s on four workers and 87.9 s on one. Lazy barrier fame capture, in-place expedition
merges, shared settled pending wakes and a read-only open-commitment index bring one worker to
56.1 s and cut reruns to 6,267 (`standing` 3,834 to 8); the 2k/10/3 hash is
`c587ea467aefce60` at workers 1, 4 and 18. Four workers then take 40.9 s (host busy; indicative).
A four-worker profile puts 69 percent of the main thread outside the parallel section: delivery of
deferred acts on the merged world (23 percent, chiefly commitment replies settling their
obligations), dropping copies' private clones of shared tables (8 percent), `settle_copies` and
the fame flush. That serial remainder alone exceeds the whole serial run, so the 2.5× gate
needs cross-company commitment work and copy-on-write tables moved off the merge path, not
further tuning. Paired behaviour is not yet run.
The redesign's first part is in. One-person writes made outside their person's company wait in
a barrier inbox and are received inside that company the next minute (`SAVE_FORMAT` 83);
companies are the closure of raid and party ties; copies record the expedition rows they touch.
Delivery fell from 23 to about 10 percent of the four-worker main thread. On 2k/10/20 seed 69
four workers now take 37.8-38.9 s against 25.5 s serial (hash `62e0e50b3b7afc46`; 2k/10/3
`926f9ac73f4fb2aa` at workers 1, 4 and 18; serial reference `c84245ce9b53c3d1`). Expeditions
then became per-row copy-on-write (`Rows`; `World.expeditions` changed type with owner approval,
the history page compiled unchanged), workers own their copies, the merge lost its worst
serial items and a barrier advance keeps one scoped crew of workers: four workers take 24.5 s
against 24.0 s serial on the current code. The wall is now the barrier itself. On 2k/10/5 serial
takes 5.4 s, one worker 10.3 s, two 8.0 s, four 6.7 s and eight 6.6 s: about 3.4 s is serial
merge and delivery, which alone is more than half the serial run, and the parallel part runs at
about half efficiency on four workers (10 to 12 s user). The 2.5× gate needs the merge under
about 1 s, so it needs the merge and delivery themselves to run in parallel, not further tuning.
SW4 done: a loaded run shares its frozen chronicle and sealed propagation chunks with its floor
worlds, and a floor's render results are let go after its pages. The serial 10k/100/90 run is
already inside the memory budget: `world --no-history` 1,296.3 s wall and 4.24 GiB peak (8 floors
cleared), `history` 331.5 s and 23.80 GiB, 28.0 GiB together against 32; the page is 28.8 MB and
holds floors 1-9. Its wall is 2.2× the 10-minute target, which only the barrier path can meet.
SW9's serial proof is in `runs/streaming-90d`: a rerun repeats final hash `c3737c39ec76a201`
(1,191.9 s, 4.26 GiB), `worldlab verify` passes, and its page (321.8 s, 23.72 GiB) is
byte-identical to the first run's. SW9 is accepted for the serial path only; the barrier run
replaces it once SW8 passes.
SW5 predicts 4.82× on 8 workers and 6.25× on 18 before the merge's cost; the 18-worker margin
is thin, and day start (2.7 percent) and tavern sessions (1.7 percent) are the serial work to
move first if SW8 falls short. Red: no failing gate; day-cap screens end as `Stalled` by design
and have `invariant_error: null`.

Closed; nothing to resume.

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
  become the reference. After that, the serial run must reproduce the re-baselined hash. A
  barrier-mode difference from serial is deliberate and recorded; a serial difference is a
  bug, and so is a barrier-mode hash that changes with the worker count.
- Measure every memory or speed claim with `scripts/measure-run.sh` on an uninstrumented
  release build. Report wall, user CPU, peak RSS, peak state, the run mode and the worker
  count. Run `perf-gate-ready -s` before a timed comparison and monitor swap; a busy host
  means the comparison is deferred.
- Commit each accepted slice as a Conventional Commit with scope `streaming-world` and the
  item ID in the body. No pushes, no formatters, no `--no-verify`.
- Fix an egregious problem met on the way in its own commit, to a threshold stated in
  numbers. Record anything else in Status and leave it.
- Hard stops: an irreversible or outside-the-repo action, a boundary this doc forbids, or a
  loop that cannot check anything. Park the item with its cause and retry condition.

## Decisions

### Owner

- **O1 Parallel first (2026-11-01).** Build the parallel runtime before a bit-identical
  parallel-decision kernel. Frozen-view decisions are not a prerequisite. This reverses
  [D214](DECISIONS.md#d214--cut-the-cost-of-people-away-from-the-front-not-the-cores)'s
  rejection of parallel decisions for barrier mode; D214's 2× bound was for decisions
  alone, while barrier mode also parallelises apply and resolvers. Record the reversal in
  `DECISIONS.md` with SW5's result, not at close. Reversed by an owner decision to take
  fidelity back.
- **O2 Bounded page (2026-11-01).** A capped or sampled page is acceptable when a full
  per-event page cannot fit the budget; the run and every floor stay. Reversed by an owner
  decision to require every event.
- **O3 32 GiB combined (2026-11-01).** The simulation and render together peak at or under
  32 GiB on this host. Reversed by an owner memory target.
- **O4 Split places by person (2026-11-01).** A place partition is bounded near 1.6×
  because one field carries about a third of the work (Baseline), so work is divided by
  people and places are shared. Two people in one place perceive each other from the
  minute-start state and reach each other only through the barrier. This is a fidelity
  change screened in SW7. Reversed by an owner decision to keep a place whole.

### Prescribed

- **P1 One log type.** `ChronicleLog` is the one event log. Extend it with sealed segments
  and a scan API; do not add a second `EventLog` type. It already has the access patterns
  (`crates/model/src/chronicle.rs:8`) and already splits kept from recent events (`:56`).
- **P2 Segments are immutable.** A sealed segment is `Arc`-shared and never mutated again.
  The tail is the only mutable part. A clone shares sealed segments; this is what makes
  floor replays affordable.
- **P3 Scan, do not materialise.** Whole-history readers use the borrowed readers `iter` and
  `range(ids)` (SW2); a visitor (`scan`) is added only when a reader must stream segments
  that are not resident (SW4). Every API that hands out one slice of the whole log leaves the streaming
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
- **P4 Streamed storage.** `chronicle.bin` is a framed container (`A2CH` v5): an envelope with the event count,
  then independently compressed frames of up to 65,536 events, each with its own dictionaries, so no decoded frame
  nears the old 512 MiB whole-file limit that a 90-day 10k run would have passed. The writer streams frames from
  `ChronicleLog::held` to a file beside its final name and renames it; no whole-history `Vec<u8>` is built.
  `RUN_FORMAT` 29→30; older chronicle codecs are refused and their decoders are gone. `SAVE_FORMAT` stays 81: the
  world's encoding did not change (a sealed log serializes the same bytes), so no hash is re-baselined. Checkpoint
  bodies stay one buffer: a body is live state, not history (135 MB at 10k/100/20), and writing it as it encodes
  would put file I/O on the simulating thread for no change in the peak.
- **P5 Run and render are separate processes.** `make run` runs `worldlab world
  --no-history`, then `worldlab history RUN --no-decisions` on the saved run. The page path
  and bytes stay the same. The `world` default keeps its in-process render for compatibility
  and tests; only `make run` uses the split.
- **P6 Stories leave the run.** `world`/`run` do not recognise stories. `history` (or a
  `stories` step it calls) recognises from the streamed chronicle and writes
  `story-log.bin`/`observations.json`, bound to the executable and final hash like
  `decisions-replayed.bin`. A missing or stale story log is recomputed; it is never
  trusted silently.
- **P7 Barrier mode divides each minute by company.** The unit of work is a company: a
  formed party or raid with its leader, otherwise one person. Within a minute, each company
  due to act decides and applies against the minute-start state, sees its own changes and
  nobody else's, and queues every effect on anyone or anything outside itself. At the
  minute's end the queued effects are applied in `(time, company leader id,
  local sequence)` order. Because no company can see another's work inside a minute, the
  result does not depend on which worker ran which company, so the run is rebalanced every
  minute: workers take the minute's companies largest predicted cost first. The worker
  count may change speed, never the hash. Walking between places moves nobody between
  workers, because there are no standing shards.
- **P8 Every effect between companies crosses the barrier.** A proposal, message, telling,
  trade, gift, attack or reply to someone in another company is delivered at the next
  minute boundary, whether or not the two companies ran on the same worker. Global event
  ids are assigned at the merge and causes that name a queued event are rewritten. A
  behaviour difference from serial is expected and recorded; the serial run is exact.
- **P8a Every `World` field has a barrier class.** Before SW6 writes runtime code, it lists
  every `World` field (`crates/sim/src/world.rs:55`) in one of five classes, in the SW6
  commit body: company-local (written only by its company inside the minute), place-shared
  (P8c), minute-start projection (what other companies may read of a person or a place:
  presence, appearance, level, who is attended, the wanted board, prices as seen),
  barrier-written (guilds, bosses, crimes, commitments and the like) and merge-only (the
  chronicle tail, propagation, ids, scheduler queues). A field that fits no class blocks
  SW6. A resolver that reads another company's full state instead of its projection is a
  blocker to fix, not to absorb.
- **P8b Joining changes a company at the barrier.** A person joins or leaves a party or raid
  at the barrier; from the next minute they act inside the new company.
- **P8c Place resources are claimed at the barrier.** An act on a place's finite resources
  (spawns and encounters, shop stock, tavern seats and conversation pairing, station hours,
  theft witnesses) is a claim. Claims settle at the barrier in a keyed order drawn from
  `(seed, minute, place)`, so no company id is favoured. A refused claim reaches its company
  at the next minute through the existing refusal path (`rejected_turn_wait_minutes`) and
  is counted. Nothing is rolled back: a claim's cost is paid when it is granted.
- **P8d Fights between people run in the defender's company.** An attack, duel or spar on
  someone in another company is delivered at the barrier; the attacker joins the
  defender's company for the fight's length and leaves it at the barrier after.
- **P8e A company runs on its own copy of the minute-start world.** Rather than rewrite the
  simulation's 833 mutating `World` methods against a company context, each company due in a
  minute runs its units, unchanged, on a copy of the minute-start world, and the barrier
  merges what each copy wrote in keyed order. The copy must cost microseconds, not the 44 ms a
  saved 10k world takes to clone: the person table is shared in chunks and copied on write,
  large fields are shared, and append-only fields (chronicle, propagation, services, queue)
  are a shared base plus the company's own suffix. A write to someone outside the company is
  a deferred effect at its call site (68 places, four of them 90 percent of the writes): in
  the serial run it applies at once, unchanged; in barrier mode it runs against the merged
  world at the barrier. Every id a company mints inside a copy (events, episodes, fights,
  expeditions, items, lots, work bouts) is provisional and rewritten at the merge
  (`HoldsIds`); the merge walks what each copy wrote and fails loudly if a provisional id
  survives placement. A provisional id is only a bit pattern, which an external controller can
  also send, so serializing one is not itself an error. Barrier-written
  state changes only through effects applied after placement and never holds one. Every changed field has a
  merge rule from P8a; a field two companies changed without one fails the run loudly.
- **P9 No machine-dependent results.** Barrier mode is an explicit run input recorded in
  `meta.json`; the worker count is not recorded because it cannot change the result.
  Workers use `a2_base::native_parallel` (`crates/base/src/native_parallel.rs:33`), return
  input order, have one owner, bounded queues, no locks, no async and no `unsafe` (the
  crates forbid it).
- **P10 Gates.** The 20-day serial baseline is 196.9 s of simulation. Eight workers must be
  at least 4× faster (≤49.2 s) and eighteen at least 6× (≤32.8 s) on the same fixture. The
  90-day run wall target is ≤10 minutes; the 500/5/60 balance loop stays ≤1 GiB and within
  10 percent of its recorded baseline. A missed speed gate parks the parallel path with the
  measured cause; memory/streaming slices remain accepted.

### Delegated

- **Segment size and cache.** Default a segment at 65,536 events or one simulated day,
  whichever is smaller; default the decode cache at 64 MiB. Bound the segment to 16k-256k
  events and the cache to 16-256 MiB. Log the measured choice with the 20-day peak.
- **Company state in the minute.** Either move each acting company's state out of `World`
  for the minute (others read only the projection) or work on a copy; choose by SW5's
  measured state size per decision and log it.
- **Cost prediction.** Predict a company's cost from its last measured decision time; any
  rule is allowed because the assignment cannot change the result. Log the barrier ratio.
- **Page cap.** Choose the HTML byte cap and per-event detail cap from the 20-day
  measurement, within the owner's bounded-page decision. Keep the front page, every floor's
  tab and every death; cap repeated event detail only. Log the cap and the page size.
- **Defaults.** Barrier mode is off by default. After SW7 is accepted, `make run` uses it
  with `WORKERS ?= 8`, passed as `A2_WORKERS`; the acceptance explicitly runs 8 and 18.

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
| 10k / 100 floors / 60 days | 674.6 s | 767.2 s | 7.27 GiB | | SW0, at `fad0a689e`; 757.9 s user; 1.12 ms a player-day against 0.98 over 20 |
| 10k / 100 floors / 20 days, `world` with in-process page | | 289.5 s | 9.30 GiB | | SW0; SW3's wall baseline |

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
- **The in-process 20-day render is the largest memory cost.** A seed-69 10k/100/20
  `world` run with its in-process page peaked at 9.47 GiB (298 s wall, 319 s user), against
  3.19 GiB for the `batch --screen` run without a page. SW1's split and SW4's streamed page
  matter more than the table suggests.
- **Work divides by people, not places.** Probes over that saved run counted decided events
  (those with reasons) by minute, place and first actor after day 1: 2,917,135 events over
  27,209 minutes, 1,405,884 of them naming two or more people. Event counts stand in for
  decision time; SW5 confirms with timing.

  | Workers | 2 | 4 | 8 | 18 |
  |---|---:|---:|---:|---:|
  | Places packed greedily, speedup bound | 1.3× | 1.6× | 1.6× | 1.6× |
  | People by fixed key, speedup bound | 1.8× | 3.2× | 5.1× | 8.0× |
  | People rebalanced each minute, speedup bound | 2.0× | 3.9× | 7.2× | 12.2× |
  | Multi-person events between keyed groups | 52 % | 77 % | 88 % | 95 % |

  33 places were occupied and West Field alone held 32.4 percent of the work, so a place
  partition cannot pass 1.6×. A fixed key leaves about six decisions per worker per minute
  at 18, and the noise costs a third of the speedup; rebalancing each minute recovers it,
  which is why P7 makes the result independent of the assignment. With a fixed key 95
  percent of interactions would already wait for the barrier at 18; P8 makes it all of
  them. The bounds leave room for a serial remainder of about 13 percent of the work at 8
  workers and 9 percent at 18 before P10's gates fail.
- **Measured company time confirms it (SW5).** `barrier-plan` over a serial seed-69
  10k/100/20 run on the instrumented iteration build, minutes from 1440 on: a 213.2 s window,
  company work 198.2 s (93.0 percent), serial remainder 15.0 s (day start 5.8, tavern
  sessions 3.7, commitment windows 1.0, scheduler and between units 4.2). Packed each minute,
  the barrier ratio is 1.006, 1.039, 1.181 and 1.737 on 2, 4, 8 and 18 workers and the
  predicted speedup 1.86×, 3.21×, 4.82× and 6.25×. The largest single company-minute is
  94.2 ms. Of 3,918,198 events recorded inside a company, 32.1 percent name someone outside
  it: nearly all proposals, refusals, storylet offers and conversations, about half of kept
  commitments and a third of facts learned.

- **Where a company reaches outside itself (SW6 inventory).** With `allocation-audit`, `World::players` is a
  `PlayerTable` that counts, by call site, each read or write of a person outside the acting company and each walk of
  the whole table. `barrier-plan` over 10k/100/5 (minutes from 1440 on) found 293.3 million reaches from 447 places.
  The 60 busiest are 51 read sites (287.6 million), led by perception and view building (`minds.rs:49`,
  `verbs.rs:630-631`, `observation.rs:139` and `:192`, `life/medicine.rs:721`, `relationships.rs:46`,
  `life/nerve.rs:35`, `crime.rs:450-458`), and 9 write sites (4.1 million: `social.rs:582`, `:576`, `:873`, `:892`,
  `:1013`, `:1043`, `incidents.rs:21`, `minds.rs:37`, `:74`). Reads are the minute-start projection's work; the nine
  writes are the effects barrier mode must queue. Rerun the command for the full list.
- **Every `World` field has a class (P8a).** Company-local, by the person or company that owns the element:
  `players` (members), `parties`, `raids`, `expeditions`, `wallet_debits`, `external_consent`, `goal_events`,
  `career_events`, `fame_*`, `items` and `lots` by holder (new ids are merge-only), `batches` by owner, the
  encounter and episode state (`work`, `active_encounters`, `live_episodes`, `episode_transitions`,
  `encounter_owners`, `encounter_boundaries`, `encounter_reads`, `battle_snapshots`, `episode_company`) and the
  per-decision scratch. Place-shared claims (P8c): `market`, `game`, `waters`, `chests`, `dwellings`, `taverns`,
  `songs`, `traps`, `rooms`, `garden`, `cook_offs`, `patronage`, `bosses` (a fight is a claim on its boss).
  Minute-start projection: `presence`, `locations`, `wanted_board`, other people's bodies, sheets and appearance,
  and the run constants (`content`, `battle`, `telling`, `links`, `seed`, fingerprints, battle settings).
  Barrier-written: `groups`, `chartered`, `guild_deed_totals`, `registries`, `standing`, `live_commitments`,
  `waiting_parties`, `marriages`, `wedding_events`, `apprenticeships`, `crimes`, `violence`, `moments`,
  `storylet_cooldowns`, `first_made`, `made_best`, `floors`, `weather*`. Merge-only: `chronicle`, `propagation`,
  `services`, `seq`, `queue`, `decision_queue`, `pending_wakes`, `scheduler_*`, `next_episode`, `fights`,
  `fight_count`, `expedition_count`, `told`, `outings`, `money_*`, `tallies`, `ledger`, `combat_metrics`,
  `misinformation_metrics`, `tuning_trace`, `replay_checks`, `ended`. External controllers (`pending`,
  `pending_battle`, `battle_inputs`, `input_log`) and decision tracing fit no class: barrier mode refuses a world
  with an external controller or a traced person, which no worldlab run has.
- **Parallel decisions alone cannot pass P10.** The latest 10k/100/20 phase profile (`allocation-audit`, 238.4 s)
  spends 66.9 percent in view, review, offers and decision, and the decision phase still records events and
  writes minds. Deciding every due company in parallel against the minute-start world and applying serially is
  bounded by 1 / (0.331 + 0.669 / n): 2.41× on 8 workers, 2.75× on 18. Apply (10.0 percent) and events (13.5
  percent) must run inside the companies too, which is why P7 divides `World::apply` and not only the choice.
- **SW6's runtime is a restructuring, not a hook.** The simulation crate has 833 `&mut self` methods and 200
  functions taking `&mut World`, over 54,292 lines and about 4,856 `players[` sites. Without `unsafe`, companies
  can only run at once if each owns its members and a queue of effects and reads everyone else through a shared
  minute-start world, so each resolver a company runs moves from `&mut World` to a company context. That is the
  XL work; it starts with the decision path (66.9 percent) and the nine write sites above.
- **What company work writes (census).** `barrier-plan --census` compares the world before
  and after every company unit. On 500/5/3: 34,879 units; 5,582 (16.0 percent) change 63,451
  people outside their company, nearly all beliefs (58,323), incidents (51,623) and relations
  (25,168), which is bystanders learning what they saw; 831 move a member to another company.
  Of the other fields, the most written are merge-only (tallies 56.5 percent of units, queue
  and seq 48.1, chronicle 46.6, then next_episode, decision_queue, ledger and money). 68 places
  write outsiders; `minds.rs:37`, `incidents.rs:21` and `social.rs:576`, `:582` make 90
  percent of the writes. A saved 10k world clones in 44 ms at day 20 and 65 ms at day 60, and
  one person in 3.8-5.1 µs. These numbers chose P8e over rewriting the resolvers.
- **What a company's copy may cost.** A company unit averages about 43 µs of work at 10k/100/20
  (198.2 s of company work over about 4.6 million units, scaled from the census), so a copy
  that adds more than a few microseconds erases the speedup. Cloned whole on the saved 10k
  world at day 20 (day 60): `players` 54.4 ms (72.1), `standing` 7.5 ms (19.8), `chronicle`
  2.4 ms, `parties` 0.65 ms (0.86), every other public field under 0.3 ms. So the copy cannot
  clone fields: people are shared in chunks and copied one person at a time on write;
  `standing` and the other barrier-written fields are never written inside a copy (their
  writes are deferred effects); the fields most units write (queue, decision queue, chronicle,
  tallies, ledger, money, `seq`, the id counters) start empty in each copy as the company's own
  delta over the shared base; every other field is shared behind a copy-on-write pointer,
  which a census-weighted estimate puts under 10 µs a company-minute.

Loop timings (first run, release test build):

| Gate | Prepare | Checks | Result |
|---|---:|---:|---|
| `worldlab/storage` | 178.6 s | 0.85 s | pass |
| `sim/scheduler-apply --tier change` | 210.7 s | 6.64 s | 8/8 pass |

The loop is compile-dominated; reuse the target directory and do not clean between slices.
The full `make ci` is a close gate only.

Known red: `report::tests::the_guide_and_inspectors_distinguish_field_bosses_from_floor_bosses` and
`report::tests::no_sheet_names_a_followed_item_kind_without_linking_it` fail on `ef43170fc` before any SW3
change; the history page is frozen and they are not campaign work. Pre-existing warnings in `a2-content`, `a2-agent`, `a2-sim` and
`a2-worldlab` are not campaign work unless they break a gate. A day-cap screen ending as
`Stalled` is expected.

## Sequence

Sizes: SW0 S, SW1 S, SW2 L, SW3 L, SW4 L, SW5 M, SW6 XL, SW7 L, SW8 L, SW9 M, SW10 S.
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
Amended: the page is not streamed. It is one template followed by two whole-page passes, and
it is 20.2 MB at 60 days and 28.8 MB at 90, under 0.2 percent of the render's peak; streaming it
would rewrite the frozen page for no measurable memory. No byte cap is needed at 90 days.
Result: 20-day `history` 9.14 → 7.48 GiB; 60-day 19.60 → 18.75 GiB and 268.1 → 192.8 s; every
page byte-identical to its pre-change page; `analysis/story-report --tier edit` passes.

### SW5 — Barrier plan

Owns `crates/allocation-audit/src/barrier.rs` (new; the simulation crates may not read a
wall clock), `crates/model/src/allocation.rs` (no-op shims in the normal build),
`crates/worldlab/src/main.rs` (command) and the hooks in `crates/sim/src/world.rs`
(`acting_company`; decisions, episode ends and scheduled events by unit) and
`crates/sim/src/receipt.rs` (events naming someone outside the acting company). The hooks
do nothing unless a plan is recording and change no hash.
Prerequisite: SW1. It runs before SW2 because its result decides whether SW6-SW9 run.
Add `worldlab barrier-plan` (built with `allocation-audit`): run a serial world; time each
decision and each episode end by company and minute; time each scheduled event no company
owns by kind; count the events recorded inside a company that name someone outside it, by
kind. The recorder packs each minute's company loads onto each worker count largest first.
Acceptance: `target/iteration/worldlab barrier-plan --seed 69 --players 10000 --floors 100
--day-cap 20` prints, for minutes from 1440 on: the barrier ratio and predicted speedup on
2, 4, 8 and 18 workers from measured time, the largest single company-minute, the serial
remainder by kind, and the crossing events by kind. A test shows a plan changes no hash.
If the predicted speedup is below 4× on 8 workers or 6× on 18, report the measured cause
and park SW6-SW9. Do not fake the prediction. The streaming slices (SW2-SW4) proceed
either way. The inventory of resolvers that read another company's full state needs a
wrapper around `World::players` (about 6,600 call sites) and belongs to SW6, which uses it.

### SW6 — Barrier runtime

Owns `crates/sim/src/barrier.rs` (new), `crates/sim/src/world.rs`, `crates/sim/src/state.rs`,
the resolvers its own inventory lists as reading another company's full state, `crates/worldlab/src/main.rs`
(run mode).
Prerequisite: SW5 accepted (not parked) and SW4.
First wrap `World::players` so that, under `allocation-audit`, every read or write of a
person outside the acting company is counted by call site (`#[track_caller]`), and run it
over a 10k/100/5 world to list the resolvers that read another company's full state. Then
write the P8a field classification. Then add `--barrier`: the minute-start
projection, company-local work, the queued effects and their merge, claims (P8c), joins
(P8b) and fights between people (P8d). This is the largest slice. Per P8e it runs in
steps, each its own commit with the serial hash unchanged: provisional event ids and their
rewrite; a cheaply copied world (chunked people, shared and suffixed fields); outsider writes
as deferred effects; the barrier scheduler with serial companies, then on workers; claims,
joins and fights.
Acceptance: a 2k/10/3 barrier run has the same final hash with `A2_WORKERS` 1, 4 and 18.
A fixture of companies that never meet gives every person the same final state as the
serial run. A join fixture puts a person into a party led elsewhere at the next minute. A
claim fixture has two companies claim one shop's last item in the same minute: exactly one
gets it, by the keyed order, and the refusal is counted. `cargo test -p a2-sim` barrier
cases pass; `sim/scheduler-apply --tier change` passes. No behaviour comparison is claimed
yet.

### SW7 — Barrier behaviour

Owns `crates/sim/src/barrier.rs`, `crates/model/src/chronicle.rs` (id mapping),
`crates/worldlab/src/storage.rs` (run mode in the run format), `docs/STRUCTURE.md`,
`docs/worldlab.md`.
Prerequisite: SW6.
Global event ids assigned at the merge; causes rewritten; `RUN_FORMAT`/`SAVE_FORMAT` record
the run mode; refusals and late deliveries counted by kind.
Acceptance: 8 paired seeds, 2,000 players, 10 floors, 20 days, serial against barrier mode,
sized by the memory rule. Deaths, clear days, career changes and kept commitments hold
within the paired seed spread, judged as `BALANCE.md` judges a fidelity change; the claim
refusal rate and late deliveries are recorded per seed. Two runs with the same seed and
content have the same final hash at any worker count. Four workers are at least 2.5× faster
in simulation time than serial on the 2k/10/20 fixture, and the measured barrier ratio is
recorded beside SW5's prediction. `sim/scheduler-apply` and `worldlab/storage` gates pass.

### SW8 — Scale to 10k, 100 floors, 20 days

Owns `crates/sim/src/barrier.rs`, `crates/worldlab/src/main.rs` (run mode), `Makefile`
(`WORKERS ?= 8`), `crates/worldlab/src/storage.rs` (run-mode metadata only),
`docs/OPERATIONS.md`, `docs/worldlab.md`.
Prerequisite: SW7.
Barrier mode at full scale; the merge, claims and projection within SW5's serial
remainder; 8 and 18 worker runs.
Acceptance: 10k/100/20 in barrier mode simulates in ≤49.2 s on 8 workers and ≤32.8 s on
18. The 20-day run peaks at ≤16 GiB, and `scripts/measure-run.sh` records wall, CPU, peak
RSS, peak state, run mode and worker count. `worldlab verify` passes; the 8- and 18-worker
runs have the same final hash. `cargo xtask gate run --case sim/scheduler-apply --tier
change` and `worldlab/storage --tier edit` pass.

### SW9 — Full 90-day run and page

Owns no product files; writes the final run under `runs/` and the measured report. A fix it
needs goes back to SW3, SW4 or SW8 in its own commit, not into this proof.
Prerequisite: SW8, or SW4 with SW6-SW8 parked. When the parallel path is parked, SW9 proves
the serial streamed 10k/100/90 run and its page within the memory budget, reports its wall
against SW0's per-player-day cost, and records the 10-minute target as missed with SW5's
measured cause.
Acceptance: 10k/100/90 in barrier mode on 18 workers completes in ≤10 minutes wall; the run
and render together peak at ≤32 GiB; the page renders with every floor and the front page,
at or under the chosen byte cap; `worldlab verify` passes; a rerun repeats its final hash;
`scripts/measure-run.sh` records the figures.

### SW10 — Close

Owns the docs named below and dead-code removal only.
Prerequisite: SW0-SW9 accepted, or a recorded park with its cause.
Run `cargo xtask gate plan --changed --tier change`, then every gate it lists; `make
quick`; `make ci`; `make determinism`; the barrier worker-count determinism case. Run the
review skill (`ultrareview` if installed) and fix P1/P2. Update `ROADMAP.md`, `SCALING.md`,
`PERF.md` and `DECISIONS.md` with the measured numbers and the 32 GiB supersession. Update
`STRUCTURE.md`, `worldlab.md` and `OPERATIONS.md` for the format, run-option and command
changes. Delete the old whole-history writer and any shim the streaming path leaves unused;
keep the serial simulation and the `world` default render. No pushes.

## Acceptance

| Deliverable | Command | Threshold |
|---|---|---|
| Streamed history | `scripts/measure-run.sh` on 10k/100/20 `world --no-history` | ≤2.5 GiB peak; ≤1.75× SW0's full-history `world` wall; no segment decoded |
| Memory budget | run + render on the 90-day run | sum of the two peaks ≤32 GiB; swap flat |
| History page | `history` on the 20- and 90-day runs | page renders; small page `cmp`; every floor and front page; ≤ cap |
| Barrier plan | `barrier-plan --day-cap 20` | predicted speedup ≥4× on 8 and ≥6× on 18; serial remainder and crossing events by kind printed |
| Barrier parity | worker-count, never-meet, join and claim fixtures | same hash on 1, 4 and 18 workers; per-person state equals serial; join lands next minute; one buyer, one counted refusal |
| Barrier behaviour | 2k/10/20, 8 paired seeds, serial vs barrier mode | deaths, clear days, careers, kept commitments within the paired spread |
| Barrier speed | 10k/100/20 | 8 workers ≤49.2 s; 18 workers ≤32.8 s |
| Determinism | `make determinism`; barrier run on 8 and 18 workers | serial passes; barrier hash equal across worker counts and reruns |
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
`SAVE_FORMAT` 81→82, `A2CH` v5, barrier mode with its minute boundary, claim order and
event ordering, the two-process `make run`, the derived `story-log.bin`, and the 32 GiB
campaign budget superseding the roadmap's 8 GiB. Non-goals: no new game rules or content,
no visual redesign, no SDK/protocol change beyond barrier mode, no old-run migration, no
multi-host distribution, no balance tuning.

## Reference

| Path:line | Role |
|---|---|
| `crates/model/src/chronicle.rs:8` | `ChronicleLog`; `:22` `get`, `:30` `iter`, `:42` `all`, `:56` `retire` |
| `crates/sim/src/world.rs:55` | `World`; `:86` chronicle, `:104` propagation, `:381` hash, `:516` bounded scheduler, `:605` decision |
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
