# Roadmap

## Status

**Single-player reorientation authorized 2026-12-20.** Aincrad2 is an offline,
headless-first single-player JRPG: one human-controlled adventurer and 9,999
independent simulated people, sharing a deterministic 100-floor realm. The
simulation remains the world; the product is a decision-driven game. All
implementation and gameplay qualification are headless. No graphical client,
UI mockups, animation, audio, mobile app shell or multiplayer work is authorized.
The old hillclimb stays paused. Preserve natural progression and correctness
contracts; distinguish feasibility, calibration and final qualification.

### Resume 2026-12-20

**C0 scope cleanup is complete (2026-12-20); every lane below is open.** Run the gameplay
contract and E2E lanes in parallel with natural progression, collective resilience,
performance and qualitative simulation. Do not wait for a natural 100-floor clear before
exercising the player contract. First audit `a2-runtime`, `a2-protocol` and `worldlab play`;
deliver a thin typed session and one end-to-end expedition on a small real world, then
expand action coverage and population. Use existing resolvers, pack, runtime and replay.
The December 19 handoff remains the simulation resume point, not a serial gate.

### Priorities set by the owner, 2026-12-20

1. **Execution modes.** Delete obsolete runtime machinery instead of repairing it. *Done:* the live
   session mode (`GameSession`, live encounters, `session run`) is gone; worlds kept their chronicle and
   propagation byte for byte on seeds 1 and 42. *Next:* barrier mode, which changes behaviour and is slower than serial.
2. **A complete high-level player contract.** A future client must not build low-level turns or hold
   gameplay rules. *Open:* guild founding, offices, votes, orders and treasury; reconciliation, romance and
   negotiation; formations, support and skills; rumours; a person's name, gender and temperament.
3. **Expeditions first:** preparation, doctrine, companions, recovery and retreat before secondary systems.
   *Done:* named expeditions that can be resumed, camped on and turned back from ([protocol](protocol.md) §9).
4. **Play it.** Run the nine built-in players on real worlds, read the transcripts and improve from them.
5. **Contract tests** for stale choices, blocked offers, limits, interruptions, isolation, saves and endings.
6. **Performance of play** at 100, 1,000 and 10,000 people: decision latency, memory, save size, start.
7. **Natural progression** continues on its own toward floor 100.
8. The opt-in world HTML stays, off the headless path.
9. Close AINC-13 only with evidence.

No graphical work, multiplayer, orchestration frameworks or speculative abstractions. Keep the shared host light:
one simulation at a time, one seed before three, and builds at low priority with three jobs.

**How playing went.** Nine built-in players, seeds 1 to 3, 100 people, 30 days
(`worldlab game --policy all --seeds 1..3 --players 100 --day-cap 30 -o DIR`):

| | First contract | With expeditions |
|---|---:|---:|
| Stops for someone's proposal | 1,179 | 127 |
| Refused choices | 412 | 96 |
| Stops at the spending limit | 319 | 26 |
| Decisions a day, median and range, without the random player | 4.5, 1.5 to 16 | 4.4, 1.1 to 8 |
| Organizers' level at day 30 | 4 | 7 to 10 |
| Alive at the end | 26 of 27 | 19 of 27 |

Seven of the eight dead were at the front, exploring or reckless; the eighth played at random. Still dull: a
follower only waits for days on end, and traders and crafters repeat one goal a day.

**Where the front stands.** 10,000 people, 35 floors, 90 days, seeds 3, 4 and 5:

| Arm | Floors cleared | Deaths |
|---|---|---|
| Bosses before a fallen one are held to have fallen | 20, 19, 19 | 1,178, 1,113, 1,087 |
| and remedies sold on low floors | 19, 21, 20 | 2,673, 2,685, 2,532 |
| and news at the gates | 20, 20, 22 | 2,628, 2,569, 2,509 |
| supply, packs weighed from one creature up to two levels | 19, 19, 19 | 2,194, 2,109, 2,085 |

The boss-knowledge correction removed a false belief but did not move the front. About three deaths in five come on floors 8 to
10, mostly people exploring alone who meet two to four creatures, and leaders stop hunting once their raid is ready.
Two further arms lost ground and were dropped: more trust between raiders, and packs weighed up to three levels (18 floors).
The supply change waits on `campaign/low-floor-supply`.

### C0. Scope cleanup (complete)

Measured against [`5d808356`](https://github.com/joshuarli/aincrad2/tree/5d808356), the pinned
archive of everything removed:

- **Removed:** `client/`, `packages/`, `mvp/`, `benchmarks/`, `crates/server`, `crates/gateway`,
  `tools/sdk-server`, `tools/protocol-export`, the MVP, visual and ascent scripts, the `sdk`
  feature and its commands, scene geometry, late admission, `policy-model`, and the archived
  campaign results. Locked packages fell from 137 to 63 and tracked files from 7,722 to 7,173;
  about 140,000 lines went, 16,000 of them in `crates/`, `tools/` and `xtask/`.
- **Formats:** pack 96, save 84, protocol 50, session 6. Older files need their own executable.
- **Equivalence:** worlds of 100 people, 10 floors and 20 days on seeds 1 and 42 kept their
  propagation, fights, observations and HTML byte for byte; chronicles differ only in the pack
  fingerprint. Removing the non-causal surfaces left both final hashes unchanged. The format
  change moved seed 1 from `cf2e51fb` to `696001b6` and seed 42 from `ed1a2f43` to `6702e666`.
- **Passed:** `make check`, `make quick`, `make bench-edit`, `make determinism`, `battlelab check`
  and `check --docs`, a clean build without presentation, `verify`, session run and verify,
  `play`, text inspection, and an opt-in `history` export byte-identical to the old build's.
- **Failed, also on the base:** five tests outside the routine gates (AINC-13 in [TODO](../TODO.md)).
- **Kept on purpose:** the saved-run HTML renderer, with its templates, assets and search test;
  barrier mode ([D226](DECISIONS.md#d226--close-the-streaming-world-campaign-on-the-serial-path));
  and the policy replay commands.

### Natural progression resume (2026-12-19 evidence)

Active goal: one reproducible natural 10,000-player clear of all 100
floors. The voluntary floor 68 victory is enough preliminary evidence that
the expedition mechanics work. The emphasis is now naturally evolving
societies. Next milestone: a natural ascent beyond the historical floor
22–26 frontier, with a credible path to substantially faster simulation.
Preserve the final qualification targets below.

Run these lanes in parallel where dependencies allow:

1. **Natural progression.** Freeze main and run the 10,000-player 20- and
   35-floor workloads. Recover the historical frontier and keep useful
   checkpoints. Move to 50, 75 and 100 floors as evidence permits. Do not
   automatically repeat the old hillclimb.
2. **Collective resilience.** Study actual guilds at the natural frontier.
   Establish why they fail to replenish participants, sustain preparation,
   recover after setbacks or organize later expeditions. Do not assume
   larger rosters or higher trust help. Preserve consent, mortality,
   competing interests and subjective knowledge. Reconsider B2 only if
   native evidence warrants it.
3. **Simulation performance.** Profile representative 10,000-player
   workloads on an uncontended host. Separate decision-making, observation
   construction, scheduling, relationships, world updates, chronicle
   retention and validation. Remove unnecessary work before adding
   parallelism or architecture, and keep exact deterministic behavior.
   Measure the cost of enabling all 100 floors apart from progression.
4. **Qualitative simulation.** Run the 100-person, 30-day society review.
   Read ten reproducibly selected biographies and judge whether guilds,
   careers, relationships and consequences are compelling. Progression
   must not cost the world its character.

Keep the synthetic victories as regression contracts. Expand their matrix
only for a specific unresolved causal question. Resolve host contention and
establish credible build and simulation measurements. Full qualification
stays explicit: `make quick` is not comprehensive. Scope deferrals remain except for headless gameplay actions, projections,
player progression and playthrough testing authorized here.

Baseline `864f76fcc32262f3750d363b58fee255a6dfe3fd` ships floors 1–10
(content tree `65c7c36da64768722102e69e726bd58224540766`).
On x86_64 Linux musl, nightly-2026-09-15 (rustc 574ff7d98, Cargo 7941be6fb),
Kache 2.0.0-rc.2 and mold 3.0.0, all three Make gates initially stopped at
host proc macros. `fbc46d18` selects an explicit target. Keep the original
frontier result historical. Host load and swap growth ruled out a large run.
Use `make quick` for the static and focused simulation checks. Reserve
`make test` and `make ci` for explicit qualification. The previous broad
quick suite timed out after 636 passes. CI timed out during compilation
before replay and battle gates.

Limit F to changes with a concrete build or experiment turnaround benefit.
Defer general migration, cross-architecture qualification and tooling rewrites.
When resuming full qualification, rerun `fleet/repomod lint --repo joshuarli/aincrad2 --checkout "$A2" --strict`
from Stuff (`9e7d3666`, `A2` is this checkout). Reconcile its ordered-collection
rule with causal ordering before changing collections. Resolve the Buildlib
classification, registry, owned tool and dependency findings before qualifying
Forge and both musl architectures. The audit also timed out in mdtool.
Keep Make/xtask, Cardinal, worldlab, bench and acceptance active. Preserve
the saved-run review and external replay tools. The forecasting scripts are
retired at `b0cc5316`. Keep HTML history export opt-in for personal viewing; exclude it from routine
runs and qualification.
The typed in-process
player contract and headless CLI are active, not a general-purpose SDK.
Add [focused regressions](VERIFICATION-GATES.md) for each change.
Use `make run` or `world --no-history` for saved diagnostics and inspect
with text commands such as `summary`, `stuck`, `sample` and `bio`.

For 1, use [progression screens](worldlab.md#6-batch-experiments) for cheap
native questions. AINC-7 and AINC-8 landed. Five paired 1,000-player runs
matched on hash and 1,210 shared values. Median extraction fell from 4.94 s
to 0.216 s and peak RSS from 361 to 232 MiB. Total CPU savings were within
shared-host variation. Keep AINC-9 open for full measurement at scale and
qualify throughput on a quiet host.

For 2, [freeze both arms](../experiments/README.md) and prove
the changed production turn before any expensive comparison. The B1 boundary
has CLI fixture coverage. No new balance candidate has native qualification.

B2 is parked at `resume/roster` (`6b1785cf`, based on `864f76fc`).
The reconstructed seed 60941 call 1111955 changed the production reply
from refusal (373) to acceptance (423), adding a pending obligation. Player
11's six-hour heal ended 75 minutes after muster, so unchanged recovery
still led to a no-show. Replay with `cargo test -p a2-sim --lib roster_completion`
on that branch. For the native test, first rebuild the missing matched
day-80 checkpoint and exact observation with a frozen main control. Rebase
the candidate onto that control in a fresh worktree and review the diff.
Run one matched two-day window only after the probe passes. Check attendance
and musters before expanding. Preserve recovery and consent.

For 3a, replay the synthetic five-member guild on floors 45, 68 and 95
(seed equals floor number, players 0–4 in the guild). Each starts with
12 survivors in town, gear, food and knowledge of every preceding defeat
in boss order, including the current field boss. Only the leader starts
with the lord's first pattern. The scripted control supplies signups and
boss-room placement. Three separate 48-hour runs leave decisions and travel
to the agents. Start with town knowledge, then give only the leader a map
of all active intra-floor routes, then give all five members that map.
Counts cover the target lord across all 12 survivors.
Use caller, signer and fighter IDs to distinguish guild participation.

All scripted controls won with 12 survivors. At `49e5a83a`, 12 successful
meeting checks in the floor 95 town run represented only two people. The
new guild signup path moved both town and leader-map attendance from one
to two at minute 2106. Player 4 volunteered while crafting and player 2
accepted. Player 1 needed six hours of healing with 350 minutes left.
Mapping the whole guild produced calls only on 68. Four requests across
three calls led to three acceptances and one attending recruit. Two
signers were on another floor. No voluntary raid formed in nine windows.

The first 68 caller chose travel after all four guildmates had left.
Player 1 volunteered from floor 4 and was healing through muster. Giving
eligible leaders a chance to recruit before routine errands and local
volunteers time for a reply produced two voluntary assemblies in nine
windows. On 68 with guild maps, players 0 and 4 met caller 2 at minute
1530. On 95 with the leader map, players 2 and 4 met caller 0 at minute
780 and received two briefings. Neither raid reached the boss room.

On 68 the raid travelled together for 15 minutes. Player 4 needed
recovery and went home at minute 1545, leaving fewer than three. On
95 player 4 left at muster even when a diagnostic removed their active
plan. The cause remains open. Eight further guild-map
windows on 68 (seeds 1–8) formed raids on seeds 1 and 8. None fought.
The rejected one-minute board check for fresh local tips lost both
original musters and exposed an instant gate loop on seed 2. At minute
1740 a routine errand took the organizer out of the muster town while
the current attendance step took them back. Accounting for that wait
resolved the loop. With the board experiment removed, four of 17
windows still formed raids and none reached the boss.

On floor 68, seed 68, extend each start from two days to seven without
resetting. With distributed maps, five, eight and twelve eligible members
formed 2/13, 2/10 and 0/12 raids by day seven. Only the eight-member guild
reached the boss. Its first trip turned back after a trap. Player 4 called
the next successful muster and won with 2 and 7 at minute 6505. All three
spent money on food between day two and the clear. None had a pattern
warning. Leader-only maps produced 0/11. Giving each pair a prior kept
meeting produced 0/7. This tests initial trust, not long shared history.

Starting player 4 on six hours of rest instead produced 1/11. The alternate
raid fled. Players 6 and 0 died and 7 left over cost. Nobody else signed
afterward. Check whether the surviving members can rebuild on a natural
frontier. The synthetic charter closes admission after setup. Keep deaths
and voluntary departures real. Repeated victories remain open.

Natural control at `c5e368a5`, one worker, seed 3, 10,000 players,
`batch --progression-screen --floors 10 --day-cap 75` cleared day 31
with 396 deaths and no invariant error. The 20-floor control (same seed,
population and worker count, `--floors 20 --day-cap 130`, release
`a382a3fc`) cleared on day 103 with 2,048 deaths and no invariant error.
Keep these control runs separate from later attendance changes.

Use a fresh output path and matching sources for both commands. The sim tests
and lockfile enter engine identity, so rebuild older packs for this revision.
For native musl, [set the Cargo target](OPERATIONS.md#try-the-laboratory-from-a-source-checkout).

```sh
export A2_RELEASE_FIXTURE="$PWD/target/late.a2"
cargo run --profile iteration-test -p a2-cardinal --bin a2-cardinal -- release build content --out "$A2_RELEASE_FIXTURE" --players 12 --floors 100
RUST_TEST_THREADS=1 cargo test --profile iteration-test --config 'profile.iteration-test.package.a2-sim.opt-level=0' -p a2-sim --lib synthetic_late -- --ignored --nocapture
```

### Handoff 2026-12-19

Stopped at the owner's request. No run is active.

**Frontier evidence.** In the 20-floor control, floors 19 and 20 took 12 and
25 days. On floor 20 the boss was called 40 times and signers kept 47 of 55
attendance duties, but 38 of 39 musters had too few signatures. Enough
eligible people were alive and outside raids each time. Callers refused 40
of 57 requests. The first attempt won. The refusals are not yet split into
unfit applicants and low scores.

**Parked candidate.** `campaign/recruit-worth` (`88ca4e47`) adds half the
caller's boss-goal priority when a fit recruit applies to their own call.
Focused tests and the synthetic victories pass, but all 29 synthetic windows
matched the control on signups through wins. Do not merge it without native
evidence.

**35-floor run.** The seed 3 run cleared floor 19 by day 72, then was paused
for host pressure and died with exit 137. A saved run writes
`chronicle.bin` and `propagation.bin` only when it finishes, so its
checkpoints cannot be restored. A rerun was stopped on day 4. Choose a day
cap the host can finish and do not count paused time against a wall timeout.

Next, in order:

1. Rerun from frozen main and let it finish:
   `A2_WORKERS=1 worldlab world --no-history --progress --seed 3 --players 10000 --floors 35 --day-cap 90 -o <fresh path>`.
   Day 72 took about 97 CPU minutes, 2.5 GiB RSS and 16 GiB of disk.
2. From the floor 19 checkpoint, split the callers' refusals by cause. Test
   the parked candidate only if low scores on fit recruits explain them.
3. Read ten biographies from `world --no-history --seed 3 --players 100 --floors 10 --day-cap 30`
   with `sample`. The world ran: 89 of 100 lived, and floor 7 had 12 calls
   and no muster. No biography has been read.
4. Profile once `perf-gate-ready` passes. The performance lane has not started.

### Historical gameplay baseline

The last recorded accepted gameplay baseline is `c2bc865c6`: eight selection seeds
cleared floor 20 by days 77–84 (mean floor-15–20 clear day 66.2; mean 1,618 deaths).
The 35-floor stage stalled near floors 22–26. Six exercise budgets and the separation
counter were red at winddown; current integration is unverified. No new simulation was
run for this reset. All 100 authored floors link and run in short screens; the shipped
manifest still contains ten. A natural complete ascent is not demonstrated.

The [previous roadmap at 75bb41811](https://github.com/joshuarli/aincrad2/blob/75bb41811db8bed099c19de56e01c8bb88e0916c/docs/roadmap.md)
retains the exact rejected arms, seed identities, parked branches, diagnostic commands
and original qualification procedure. [Experiment evidence](https://github.com/joshuarli/aincrad2/blob/5d808356/experiments/rapid-results)
and [queue](https://github.com/joshuarli/aincrad2/blob/5d808356/experiments/rapid-tuning.json) are historical inputs, not an active work
queue. Do not restart the old hillclimb or unchanged rejected arms.

## Sequence

One integrator owns shared contracts, the workspace and integration. Use independent
worktrees for disjoint ownership; do not introduce another orchestration framework.
Complete the remaining baseline work and prioritize 1, 2, 3a, G1 and G2 concurrently.
Use F to resolve measured feedback costs in those lanes. Integrate small tested changes early. One shared
worker pool; use small local fixtures by default, large native runs only when they
answer a named question. No long simulation campaign is a routine merge gate.

| Milestone | Ownership | Done when |
|---|---|---|
| 0 — Baseline and simplification | integrator, xtask, docs | Record exact revision/pack/tool identities; run `make check`, `make quick`, `make ci` with failures separated from new defects; reproduce recorded frontier if capacity permits. Inventory active vs parked tools; delete redundant paths only with replacement evidence. |
| F — Fleet adoption | build/setup, CI, scripts | Shared fleet tooling and Linux static musl artifacts qualified; migration below. Independent of gameplay changes. |
| 1 — Cheap experiments | worldlab, analysis, story, experiment runner | Fast progression screen, durable per-seed rows, measured memory and turnaround; full semantic evaluation remains available. |
| 2 — Sustainable frontier | agent, sim, model | Explain the first blocked transition; prove general coordination behavior and meaningful native progression without special-case floors, privileged truth or forced participation. |
| 3a — Independent late-floor scenarios | content, battlelab, worldlab fixtures | Deterministic plausible society fixtures around floors 40–50, 65–75 and 90–100 exercise combat, economy, preparation and coordination independently; failures recorded. |
| 3b — Feasibility | integrator | One natural reproducible 10,000-person ascent from floor 1 to 100 with no easing overlay, invariant failures or manual intervention. Record pace, mortality, careers, performance and any misses; not final acceptance. |
| 4 — Excellence | integrated lanes | Meet original canonical targets on fresh seeds, plus qualitative life review. |
| G1 — Headless player contract | runtime, protocol, worldlab | Typed, subjective high-level action/decision API and complete expedition slice over production resolvers. |
| G2 — Playthrough harness | worldlab, tests | Same public player contract for interactive CLI, deterministic policy controllers and optional external AI; replay, persistence and terminal outcomes covered. |
| G3 — Complete action surface | runtime, model, content, story | All advertised career, social, economic, dungeon, combat and progression loops are playable and tested; no presentation-owned rules. |
| G4 — Full single-player qualification | integrated lanes | Real complete playthroughs on fresh seeds at 10,000/100, mobile resource qualification and qualitative review. No graphical deliverable. |

## Campaign: 10,000-person balance

### 1. Optimize the feedback loop, not individual benchmark numbers

- Separate progression/health screening (clears, deaths, invariant checks, roster
  funnel, selected career counters) from full history and story evaluation. Explicit
  metric availability; never label a screen as full evaluation. Keep canonical event
  retention and replay semantics intact. Use exact replay and native continuations;
  retired surrogate ranking stays retired.
- Reuse `experiments/bench.py` frozen identities and per-seed retention until its XSH
  replacement passes parity. Fix native result loss (AINC-7) in the owning path, not
  by creating a second scheduler. AINC-8: insufficient pairs are inconclusive.
- Reassess AINC-9 using the retained candidate and parity oracle. Historical candidate
  lowered one large diagnostic peak from 14.4 to 6.85 GiB, at a 3.64% median small-run
  CPU penalty; these were different workloads and do not prove higher throughput.
  Compare matched large-run RSS, end-to-end latency, and useful seeds per host-hour
  under identical resource budgets. A modest CPU trade is admissible when throughput
  materially improves; do not accept semantic regressions or silently omit evidence.
- Keep diagnostic artifacts only as long as useful; retain compact reproducible
  identities, results and rejected hypotheses. Prefer checkpoint reuse under exact
  identity and sparse captures over daily full snapshots. Continue to bound resources.

### 2. Make collective progression robust

The known stall is announce → bind → accept; the recorded demand-side utility
refusals (10,386 / 16,664) are a lead, not proof of the root cause. First reproduce
the existing B1 candidate/control boundary failure, then inspect B2's seed 60941
call 1111955 and prove a changed production reply **and** resolver effect. B3's
ordinary cancellation/consent is a fallback if B2 has no useful native effect.
Use the pinned previous roadmap and queue for exact commands. These are diagnostic
leads, not a mandate to keep tuning the same mechanism.

Investigate existing guilds, persistent intentions and commitments as the means for
sustained organization: recruiting, replacement after losses, shared preparation,
knowledge, equipment and expeditions. Start with the smallest mechanism that makes a
persistent collective goal viable; do not add a guild AI, second world engine, magic
boss bonus, mandatory attendance or global utility override. Prove exposure and
hard-gate preservation in focused fixtures, then use matched short native windows.
Track requests, signatures, attendance, musters, attempts and clears, not acceptance
alone. Retain adverse relationship evidence and consent. If a hypothesis fails,
record it and change the hypothesis; stop after the declared finite budget rather
than running an open-ended hillclimb.

### 3. Decouple late-floor viability from early-floor progression

Use the existing pack compiler, ladder, battle fixtures, state and checkpoint
contracts. Create deterministic test-only initial states for representative later
strata with plausible levels, gear, wallets, knowledge, guilds, survivor counts,
relationships and resources; validate IDs, provenance and invariants. Exercise
combat, XP/numeric bounds, purchasing power, resource supply and raid logistics.
Prefer one reusable fixture constructor and data-driven cases to a new scenario
engine. Clearly label synthetic starts; they do not establish a canonical ascent.
Replace synthetic states with real checkpoints as the ascent advances. Keep the
10/20/35/50/75/100 ladder as integrated regression evidence, not a serialized
prerequisite to learning about later floors.

### 4. Qualitative life checks

Use a small 100-person, 30-day world and ten reproducibly selected biographies,
including ordinary non-frontliners; inspect a guild and the consequences of a death
when present. Evaluate coherent intentions, distinct careers, remembered consequences,
social causality and variety. Use worldlab `sample` and `bio` for text inspection. Keep HTML export available on demand for the owner, outside routine review. Record representative examples and limitations, not a fabricated scalar
story-quality score. Keep the anti-flatness metrics as diagnostic and final targets.

### Progression gates for integrated candidates

Historical D246 stages remain reference qualification workloads: 10 floors at 60/120
days, 20 at 150, 35 at about 200, 50 at about 260, 75 at about 450, 100 at about
760. Preserve earlier-floor regression bounds and predeclare useful effects,
cohorts, budgets and stop conditions. Small probes do not need to satisfy final
pacing or mortality; misses are recorded and cannot be called final acceptance.
Use paired native evidence, retain non-clears in denominators, and freeze finalists
before disjoint fresh confirmation. Do not reuse holdouts as fresh evidence.

### Final acceptance: 10,000 players, 100 floors

Original targets remain: D207 canonical pace (day 760 ± 30 in at least 18 of 20
fresh seeds; floor 1 median 5–9 days, floor 2 about a week, floors 3–28 three to
five days each and quickening, later floors averaging about nine days and no floor
median above 30); a 200–500-person front; D249 at least about 4,000 deaths;
[anti-flatness](agents.md#13-anti-flatness-metrics) throughout; determinism and
subjective views; no easing overlay. One full screen under an hour on the recorded
reference host (~0.45 ms CPU/player-day target), simulation within three quarters of
host memory with no history-length growth, eight-seed screen overnight. Measure
cloud hardware separately. See the pinned old roadmap for details. A change to a
product target needs an explicit decision, not a changed benchmark.


## Campaign: headless single-player game

### G1. The player contract

The human chooses goals and commitments, not micro-actions. A daily rhythm
offers a small, contextually relevant set of high-level intentions with
optional detail; expeditions interrupt at consequential choices. Time advances
only by explicit play, bounded plans or authorized standing policy, never by
real-world time or offline absence. While time advances, all other people
continue to act independently. Pausing is a local session boundary, not a
world event. No daily-login mechanics, monetization, character summons or
protagonist privilege.

Audit existing session/plan/input/checkpoint interfaces first. Prefer extending
`a2-runtime` and the existing protocol over adding a crate; justify a separate
gameplay module only by a real boundary. Keep simulation verbs/resolvers
canonical. A high-level action composes ordinary legal turns and observes
their real consequences; no second rules engine, privileged truth, scripted
success, forced NPC consent, or direct mutation from the gameplay layer.

Define a typed, versioned, presentation-independent interface for new session,
observe, enumerate contextual action offers, submit action/response, bounded
advance to next decision, inspect results/history, save, restore and terminal
state. Names are conceptual, not a mandate for a new framework. Each action
has typed arguments, stable identity, eligibility, visible prerequisites,
subjective risk/time information when knowable, validation/rejection, costs
and outcomes, interruption/cancellation and continuation semantics. Bind an
offer to a decision/revision so stale inputs cannot silently execute; unknown
facts remain unknown and rejected inputs cannot leak them. Separate observed
facts, rumors, estimates and narrative interpretation. Queries must not
advance time or consume causal RNG. Expose deterministic structured results
and readable text from the same data.

Inventory existing verbs and map each to the supported high-level actions;
record unsupported cases and missing mechanics rather than pretend coverage.
The eventual UI must not implement its own eligibility or game rules.

| Domain | Target player-facing decisions |
|---|---|
| Daily life | Choose a plan: rest, train, work, travel, study, socialize; repeat or wait within explicit limits. |
| Economy | Browse known offers, buy, sell, craft, commission, trade; observe price, affordability and outcomes. |
| Social life | Meet, assist, negotiate, invite, reconcile, accept or refuse commitments; inspect known relationship history. |
| Party and guild | Recruit voluntarily, join/leave, organize, prepare, choose doctrine, delegate where supported; handle refusals and departures. |
| Dungeon exploration | Enter, scout, choose a known route, investigate, advance, camp, retreat; reveal discoveries and interrupt for consequential events. |
| Combat | Configure existing techniques/equipment/doctrine, risk and retreat policy; automate ordinary combat; offer meaningful interventions only at validated engine boundaries. |
| Progression and knowledge | Equip, learn, specialize, inspect known techniques, investigate rumors, buy/sell information and review discoveries. |
| Time and lifecycle | Create/select the human participant, plan, advance, interrupt, resume, save/load, inspect death/clear and other explicit endings. |

Use a headless vertical slice of one town, one real dungeon/expedition, voluntary
companions, preparation/trade, automated combat, recovery and permanent
consequences. Reuse current content and systems; fill demonstrated gaps with
the smallest causally useful mechanics. A failed expedition is a valid outcome.
Dungeon play should have Darkest Dungeon-like risk/reward choices without
requiring spatial controls or graphics. Companion collection means meeting
persistent individuals, not owning them. The eventual experience should feel
like accessible auto-battle strategy with deep underlying simulation.

### G2. End-to-end gameplay as the primary product test

Extend `worldlab play` or its owning CLI after an inventory; provide a
machine-readable action/observation mode and a human-readable transcript over
the same contract. Do not add a server, network protocol, MCP, or graphical
test harness for this. An automated player only receives the same subjective
projection and legal choices as a future human client. No direct state reads,
debug shortcuts, fixture resets or invisible action injection during a
qualified playthrough. Test fixtures and diagnostic observers may have
privileged access but cannot be the player controller.

Layer tests: focused action contracts and resolver/property tests; deterministic
scenario integrations for interrupted plans, refusals, stale offers, failed
actions, deaths, retreats, knowledge gaps and saves; short player-contract
E2E from a fresh session; then 10/20/35/50/75/100-floor integrated campaigns.
Exercise fresh starts, save/restore at decision and interrupted boundaries,
equivalent continuous vs resumed inputs, deterministic transcript/event hashes,
invalid inputs, bounded advancement, cancellation and terminal-state handling.
Assert that a live session either advances or returns an actionable decision,
explicit terminal state or bounded error; no silent loops.

Implement reproducible inexpensive policy controllers for frontliner, guild
organizer, merchant/crafter, explorer, cautious, reckless, adaptive and
randomized legal action sequences. Start with the minimum set that exercises
the slice; add policies as coverage grows. Optional external LLM playtests
must use only the same contract and retain actual input logs for replay; no
LLM dependency in the shipped game or routine correctness gates.

Report completion, survival/death, contributions, world progression, career
outcomes, refusals, decision density, repetitive choices, interruptions,
causal legibility, latency, memory and saves. Preserve failures and censored
runs in denominators; never count synthetic starts or day-cap timeouts as
full clears. Distinguish natural autonomous 10,000-person clears from
player-driven 9,999+1 clears. Retain seed, revision, pack fingerprint, policy
identity, input log, outcome and minimal reproducer. Use a small deterministic
suite for routine edits; expensive full games are explicitly budgeted and
shared under existing worker admission rules.

### G3. Gameplay quality and coverage

Prioritize coherent, distinct careers (frontliner, guild leader, merchant,
smith, explorer/information broker) with real opportunity costs and persistent
social consequences. Test routine automation and consequential decisions;
the player should not need to issue the same low-level command hundreds of
times. Build subjective projections of known adventurers, guilds, markets,
journal, realm news, expedition status and combat summaries; these are data,
not screens. Reuse story recognition to surface events, never invent events
or reveal omniscient biographies to the player.

Review reproducibly selected transcripts and biographies from multiple seeds,
including unsuccessful lives. Judge action clarity, causality, interesting
choices, companion continuity, variety and pacing. Measure decisions per day,
repetition, time between meaningful decisions, career diversity and reasons
for outcomes as diagnostics, not a scalar fun score. Add content/mechanics only
where observed play exposes a gap; preserve simulation depth and consent.

### G4. Local-first performance and final product gate

The game must run entirely offline in an embedded native session, without a
server, database service, network or LLM. Linux musl headless development remains
primary; add Apple ARM64/iOS-compatible core build checks and actual device
measurements when available, without building an app UI. Do not claim mobile
qualification from desktop measurements. Record reference device, release
build, pack, seed, phase, warm/cold state and latency distributions.

Provisional engineering targets (not achieved results): 10,000 distinct people
and 100 floors; typical simulated-day advancement under 1 second, expensive
days under 3 seconds (measure p50/p95 and outliers), peak simulation RSS under
300 MiB, long-campaign save under 250 MiB, no unbounded historical growth.
Measure end-to-end action-to-decision latency, initialization, save/restore,
energy/thermal behavior and sustained advancement too. Refine device and
workload definitions from evidence before final qualification; record misses
rather than silently relax budgets. Continue optimizing observation construction,
scheduling, decisions, state layout and bounded historical persistence. Preserve
exact individual identity, consequential state and deterministic behavior;
do not replace remote individuals with aggregates merely to hit a number.

Final gate before any UI work (and owner authorization still required):
natural 10,000-person/100-floor feasibility and original simulation qualification;
multiple fresh-seed full 9,999+1 player-contract playthroughs including successful
floor-100 clears, failure/death and save/resume; coverage of all supported
actions and multiple viable careers; no privileged controller paths, known
gameplay deadlocks or invariant violations; compact saves and measured mobile
responsiveness; qualitative evidence from actual play. A small slice, synthetic
late start or standalone simulation clear alone does not qualify the product.

## Fleet adoption

The following describes eventual qualification. During core simulation work,
select only steps that directly improve build or experiment turnaround.
Keep the existing release and replay requirements intact.

Follow [fleet policy](https://github.com/laputa-systems/stuff/blob/main/docs/fleet.md)
and the [fleet creed](https://github.com/laputa-systems/stuff/blob/main/docs/charter.md).
The [project charter](charter.md) is the scope boundary. No fleet compliance claim
until actual checks and artifacts pass. Do not introduce compatibility layers for
their own sake.

- Run current repomod/fleet audit; record violations and adopt shared tools, locks
  and checks rather than creating local substitutes. Rust native artifacts: Linux
  x86-64 and aarch64 static musl, Apple Silicon local development, no macOS CI gate.
  Use fleet Buildlib inputs/cache (Kache), pinned musl toolchain and owned tools;
  qualify Forge on the real workspace and prefer it for release builds once
  parity and reliability are demonstrated. Crabc is not a prerequisite; adopt via
  shared fleet qualification when ready. Verify ELF static linkage, execution,
  replay hashes and artifact identities on both Linux architectures. No glibc
  fallback presented as compliant.
- Replace the Ubuntu/apt/rustup bespoke CI bootstrap with shared verified tool
  acquisition; preserve a working local entrypoint until the new path passes.
  Add lean Linux CI for correctness with explicit timeouts and cache; expensive
  population qualification remains manually selected. No publishing side effects.
- Port active Python experiment orchestration and acceptance scripts to XSH first,
  with fixture/CLI/error and interruption parity. Move shell and Makefile logic to
  XSH/Buildlib DAG tasks; keep thin Make/sh bootstrap shims only. Delete obsolete
  helpers instead of porting them. Retain only dependencies needed
  for the opt-in world-history renderer and active tools. TS tooling migration
  applies only to surviving first-party orchestration.
- Keep executable contracts for deterministic replay, subjective-view separation,
  resolver legality, content/numeric validation, persistence and experiment
  integrity. Prefer existing Rust tests and deterministic fixtures; no new Lean,
  theorem-prover or proof infrastructure in the critical path. Delete dead
  documentation/check machinery only after equivalent active coverage or explicit
  retirement. No large refactors solely to tick a fleet checkbox.

## Scope and later

Multiplayer is retired as a product goal. Preserve historical Tolbana evidence through Git references. Keep the
world-history HTML renderer as an explicitly supported opt-in owner diagnostic;
new history-page features remain deferred. Freeze mobile UI/app shell,
illustrations, audio, SDK, MCP and [Aincrad3](https://github.com/joshuarli/aincrad3/blob/main/docs/CAMPAIGN.md). Aincrad2 is the sole active implementation; no Goose port, Lean proof campaign or dual-maintenance obligation until Aincrad2 is fully implemented and the owner explicitly reopens Aincrad3 as a bounded PoC.
Headless gameplay contracts, targeted gameplay gaps and story projections are
active under G1–G4. Retain useful simulation features and data, not
obsolete product surfaces. AINC-10/11/12 and other backlog entries
are not current work unless they block a milestone or a demonstrated correctness
contract. Keep `TODO.md` as the finding inventory and [BACKLOG](BACKLOG.md) for
deferred context. Archive obsolete campaign prose by reference to Git, not by
duplicating it. No new formal proof campaign. No new simulation architecture unless
a measured blocker cannot be resolved with the existing one.

## Needs environment

The old 35-floor heavy worker reservation was 24 GiB; measure anew, including
extraction, and reserve at least 20% of host resources. No swap growth, no
unbounded job, no unrelated-process termination. A missing toolchain or host
capacity is unverified work, not a negative gameplay result. See [AGENTS](../AGENTS.md)
and [PERF](PERF.md) for details.
