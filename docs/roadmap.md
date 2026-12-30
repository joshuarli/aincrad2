# Roadmap

## Status

**Since 2026-12-24 [the canon campaign](#the-canon-campaign-set-by-the-owner-2026-12-24) leads.** Where a figure below was drawn from D207, D257 replaces it.

**Active 2026-12-22.** The campaign follows [the handoff](HANDOFF-2026-12-21.md) section 6 on a 15 GiB cloud host; its
preflight passed with every recorded hash equal ([PERF](PERF.md#second-e2-host-2026-12-22)). Landed since
2026-12-20: exact-engine tranche 1, named profiles in `run`, `world`, `batch` and `game`, checkpoints that survive a
kill, a guard against continuing one under another profile, AINC-9, `StoredEvidence`, and hundred-floor startup cut by
two fifths. Since then: green CI, the checkpoint library
(item 4), a faster copy routine, now crabc's shared one ([PERF](PERF.md#the-copy-routine-qualified-on-its-own-2026-12-22)) (item 5), 81 MB in place of 177 for 1,000 people on day 60 as restored, 85 after a day of running, and an accelerated profile judged by the
trust corpus (items 7 and 8). Town days (D217) and promises kept by rule then took it to 0.46 of the
reference on grown worlds. On twelve unseen grown worlds of the present engine it predicts floor clears, deaths, levels and money, and on young ones career changes ([PERF](PERF.md#judged-again-after-the-pause-between-gates-2026-12-23)). Friendships, trusted before, failed there and are trusted no
longer; promises kept passed but stay untrusted until a corpus is written that may say otherwise, and raid turnout has too few clear effects to say. A world of 10,000 people now runs on the 15 GiB host. **The front goes further since D256:** six fresh reference worlds clear 44 floors in place of 29 between days 40 and 80, found through the accelerated profile. The profile's trust was judged on the engine before it. **Next:** queue item 11 still, now for what brings people up behind the front, a question [only the reference can judge](../experiments/front/README.md#7-does-anyone-come-up-behind-the-front-once-exploring-is-survivable-and-people-look-for-ground-that-pays); beside it the living's state, now the largest part of memory (S6).

**Nothing waits for a larger host** (the owner has none, 2026-12-23). S1, S2, S6 and S8 were measured at 10,000 people on the 15 GiB
one, one worker at a time. Not yet shown there: the days after 60, the 35-floor window with its floor 19 to 22 checkpoint (4.24 GiB
resident when a 90-day run was last measured, and 16 GiB of disk, more than is free unless snapshots are pruned as they come), and
the end-of-run metrics of a full screen, which took 6.85 GiB.

The note below is the 2026-12-20 pause.

**Paused 2026-12-20** while the owner is away. No run, lane or worktree is in flight and nothing is needed from
`.work/`. Queue item 1 landed: barrier mode is deleted, and guild life, love, rumours, skills and companion care are in the
player contract. Resume at queue item 2. From a fresh clone or an emptied checkout:

```sh
git clone https://github.com/joshuarli/aincrad2.git && cd aincrad2
scripts/setup-dev          # rustup, the pinned nightly and locked crates; no other input is needed
make quick && make determinism
cargo build --locked --profile iteration -p a2-worldlab   # target/iteration/worldlab
```

- **Branches.** Parked branches named below are on origin. A clone that fetches only `main` needs
  `git fetch origin <branch>:<branch>` first. `campaign/low-floor-supply` (`02c702e6`) waits on queue item 11: its one unlanded
  commit, `804c0904`, stocks floors 2 to 10, more than doubles deaths and does not move the front. Retry it with a change that
  makes low floors survivable.
- **Evidence.** `archive/aincrad2-scratch-20261220` holds the per-seed metrics and funnel reports behind the
  [frontier arms](#priorities-set-by-the-owner-2026-12-20). No checkpoint was kept; item 2 makes the first one for item 4.
- **Known red.** Nothing. AINC-13 closed on ci run 50967620544 (`629673f68`), the first green one: `make test` runs the whole workspace with
  every feature, its four `worldlab` tests with it, and they passed on three further local runs. `every_death` was a real defect (`1da1d4f77`).

**To resume:** "resume the roadmap" means work the [queue](#queue) below from its first open item, under the
[resume procedure](#resume-procedure), toward the [goals](#goals). That instruction authorizes the queue,
its experiments within the [limits](#limits), and integration to main; it needs no further plan or approval.

**Principal campaign, set by the owner 2026-12-20: make the simulation fast and its experiments cheap.** The
cost of learning what a change does to a whole society now limits development more than writing mechanics does.
The campaign buys two things that share code but are judged apart: *development fidelity*, cheaper worlds that
predict what the reference world would say, and *production fidelity*, one 10,000-person world that spends its
effort where causes are, for the offline game.

Aincrad2 remains an offline, headless-first single-player JRPG: one human-controlled adventurer and 9,999
independent simulated people in a deterministic 100-floor realm. No graphical client, mockups, audio, app shell,
multiplayer or server work is authorized. The old hillclimb stays paused. Scope cleanup (C0) is complete.

### Goals

Every lane works toward a row here. *Last recorded* figures come from different hosts and revisions, so none is a
baseline until queue item 2 replaces it. For S4, a verdict is a candidate accepted or dropped; it counts as correct unless a
reference pair overturns it, so some dropped candidates are sampled at the reference too. Update a row only with a measurement that names its revision, pack,
seed, workload and host. A miss stays in the table; a target changes only by owner decision.

| | Goal | Last recorded | Target |
|---|---|---|---|
| S1 | CPU for a simulated day, 10,000 people, reference profile | **70.8 to 74.4 s** from day 60 of the [10,000-person world](PERF.md#ten-thousand-people-on-a-15-gib-host-2026-12-23) (100 floors, seed 3, E2, 2026-12-23). It took 555 s before people stopped jumping to and fro through the gates, a fault that explains at least part of the old spread: 14.4 s (2026-11-03, wall), 19 s (2026-11-08), 81 s (2026-12-19) | Explain the spread, then at most half of item 2's baseline with every hash unchanged |
| S2 | The same day, production profile | **38.1 to 39.4 s** for the same day, 3.9 ms a person; 60.7 s at the start of that day's work. On day 330 of a natural world with 41 floors known it is **58 s**, 73 before 2026-12-25; [what it goes to](PERF.md#what-day-330-costs-and-what-a-phone-needs-2026-12-25) | 4.5 s (0.45 ms a person) for qualification, then p50 under 1 s and expensive days under 3 s |
| S3 | CPU of the accelerated profile against a matched reference run | 0.46 of the reference over the checkpoint library (18.6 against 8.6 s, quiet E2, 2026-12-23); 0.14 is the measured floor with the front lived in full ([PERF](PERF.md#how-far-this-can-go-2026-12-23), 2026-12-23), trusted on grown worlds (seeds 501 to 512, engine `27640131a`) in floor clears, deaths, levels and money, and on young ones in careers; not in friendships or promises kept; raid turnout untested | At most 1/10, with the [trust rule](#trusting-a-cheaper-profile) passed in each domain it is used for |
| S4 | Correct verdicts per CPU-hour, over all candidates tried | **2.0 verdicts per CPU-hour,** the reference confirmation, the audit of a drop and a question the accelerated profile could not judge included: thirteen candidates for the front in 6.48 CPU-hours, one accepted; the two checked at the reference both held ([front](../experiments/front/README.md#what-the-answers-have-cost-s4), seeds 701 to 704, 711 to 716 and 3, E2, 2026-12-23). Before: about 2 CPU-hours a seed and arm at 35 floors and 90 days (estimated from S1), so 12 for a three-seed pair | 10× at first, 100× as the ambition |
| S5 | Share of experiment CPU spent below the reference profile | 68 percent of the 5.65 CPU-hours of the front's first seven questions (2026-12-23) | About 90 percent |
| S6 | Peak memory, 10,000-person simulation | **1.56 GB** over 60 days (100 floors, seed 3, production, `0f2690761`, E2, 2026-12-23), 0.9 to 1.1 GB to day 40 and 1.4 to 1.5 from day 48; 2.05 GB the day before. The world itself was 499 MB on day 50 at that time (50 KB a person). On day 330 of the natural world of seed 793 it is 2.3 GB at a save and 1.26 between saves, of which the world is 671 MB and its people 485 ([PERF](PERF.md#what-day-330-costs-and-what-a-phone-needs-2026-12-25)). Not met. Before: 2.5 GiB at day 72, 4.24 GiB at day 90 | Under 300 MiB in production, and no growth with the length of the run |
| S7 | Peak memory of measuring a run, against simulating it | 6.85 against 4.19 GiB with the earlier AINC-9 candidate at 10,000 people. The landed one cut a 500-person, 10-floor, 20-day `batch --screen` from 380 to 304 MiB in all (`8fa731490`, E2); the ratio at 10,000 is unmeasured | At most 1.25× |
| S8 | A long game's save | 260 MB for the snapshot of 10,000 people on day 60 (2026-12-23); unmeasured for `Play` | Under 250 MiB |
| S9 | One mechanism fixture; one 100 to 500-person society experiment | E2 VM (`228bf24f4`, 10f, 15d, s1, `iteration` musl): `100p` prod `6.90 s` / ref `8.39 s`; `500p` prod `25.05 s` / ref `30.79 s` (down from `256567132`: `8.51/9.25 s` and `26.70/35.11 s`, hashes identical). Now `make microcosm` (`6f9be601b`): 26 to 44 s as the host's speed varies. Of `make mechanisms` eleven take under 0.7 s; the late guild's two take 43 and 36 s for some twenty weeks lived | Under 5 s; under 5 minutes on one worker |

Desktop figures never establish S2, S6 or S8 for a phone; record the device when one is measured.

### Resume procedure

1. Read `git status`, `git worktree list` and open branches. Uncommitted work in a worktree belongs to
   an earlier or live session: if no live session owns it, review it and finish it in place; never discard it.
   Count other workloads on the host.
2. Take the first open queue item whose prerequisites are met. Disjoint items may run in separate worktrees,
   sharing one simulation slot. If an item is blocked, record why in its row and take the next.
3. Before an experiment, write the question, the profile, the seeds, the effect that would decide it and the CPU
   budget. Climb the [ladder](#profiles) from the cheapest profile that can answer it.
4. Land each verified improvement on main by itself. A change meant to preserve behaviour keeps every compared
   hash; one that changes behaviour says so and is judged by the trust rule or by paired reference evidence.
5. Update the goal's figure and the item's state in the same commit; delete finished items, leaving one line of
   result where it will be looked for. Record a rejected idea with its number, so it is not tried again.
6. Continue to the next item. Stop when the owner says so, when every open item is blocked, or when the remaining
   work needs a host or device that is not available. Then leave the exact next command here.

### Limits

- One simulation at a time and three low-priority build jobs, over all agents together; one seed before three.
- Every run has a day cap, a timeout and a memory reservation under [AGENTS](../AGENTS.md#memory). No swap growth,
  no unattended overnight batch, and no automatic step from a failed cheap check to a costlier one.
- A 10,000-person reference run needs a named question that cheaper evidence cannot answer.
- Benchmark tooling may not cost more than the problems it finds. Use `worldlab`, `bench.py` and `xtask gate`; add
  no orchestration framework, second engine, second scheduler or family of feature flags.
- Presentation stays off every path here. The opt-in world HTML keeps working.

### Queue

| | Work | Done when |
|---|---|---|
| 2 | **Measure today's engine once.** E2 half measured on `256567132` → `228bf24f4` (`100p`, `500p`, `1,000p` prod/ref in [PERF.md](PERF.md#exact-engine-baseline-and-optimization-tranches-2026-12-20)); the 10,000-person half is measured from day 60 of a 100-floor world ([PERF](PERF.md#ten-thousand-people-on-a-15-gib-host-2026-12-23)): most of a day was one fault, now fixed. | S1, S2, S6, S8 and S9 hold real baselines, and the 14 to 81 s spread is explained as host, floors, late-world state or regression. If it is a regression, fixing it goes ahead of item 5. Budget: 4 CPU-hours. |
| 3 | **Name the profiles.** *Done:* `--profile production\|reference\|accelerated\|exercise` in `run`, `world`, `batch` and `game`; outputs print it; `time-from` and `diagnose-from` refuse to change how a checkpoint settles without `--fork`, and `game --load` refuses another pack. `make mechanisms` is the standard R0 set (recruitment, raid assembly, trade, healing, a guild on floors 45, 68 and 95) and `make microcosm` the standard R1 world (500 people, 10 floors, 15 days). From day 60 of a 10,000-person world a production day takes 0.49 of a reference one. Production against reference is measured on eight 500-person seeds: 28 percent less time, 5 percent fewer levels, 23 percent fewer promises kept. | S9 is met. Production against reference is measured on eight paired 500-person seeds and from one 10,000-person checkpoint. |
| 4 | **Fork instead of rerunning.** *Done:* a `world` run killed on day 8 went on from day 5 to the daily hashes of an unbroken one, through day 30 (100 people, 5 floors, seed 7, reference). `make checkpoints` makes and checks a library of exact ones (`experiments/checkpoints.tsv`): a town, a spread society of 500, a front of 1,000. *Open:* the floor 19 to 22 front at 10,000 people. | A frontier question is answered with `diagnose-from` from a retained checkpoint without replaying the days before it. |
| 5 | **Remove work from the exact engine.** Tranche 1 (`997b9f44d`–`228bf24f4`) cut `1,000p` reference sim CPU by 23.0% (`68.14 → 52.50 s`, hashes identical) via projection reuse, O(1) incremental fame deltas, `DeliberationCache`, `drawn_positions`, in-place incident/presume eviction, and zero-copy `CommitmentReader`. Tranche 2 so far (E2, 2026-12-22): a copy routine for the static build cut the `500p` reference run a further 13.9% ([PERF](PERF.md#second-e2-host-2026-12-22)). Next leads: content read per decision on a hundred-floor pack, views rebuilt with nothing changed, meal-on-reply, hot/cold state separation. | S1's target is met, or the three best remaining leads are each measured under 3 percent. |
| 6 | **Measure runs as a stream.** *Done:* [AINC-9](rfc/AINC-9-stream-batch-evaluation.md) landed (`8fa731490`). A played game now seals its old events as a run does, and its journal still reads all of them. An event is 112 bytes and sealed at about 11, so a smaller one gains little. *Open:* the metrics of the full screen still read the whole run once at its end. | S7 is met with equal metrics, stories and hashes, and a reduced-history run lists what it cannot report. |
| 7 | **Build the test of trust.** *Done:* 15 interventions with reference effects on seeds 201 to 208, run by `scripts/trust.sh`. Grown worlds with 17 more changes on seeds 301 to 308 and 401 to 412, and 16 on seeds 501 to 512 for the present engine, run by `scripts/trust-late.sh`. A careers set, 11 changes on seeds 601 to 608. *Open:* changes that move raid turnout. Collect paired interventions whose effect on the reference is known, under the [trust rule](#trusting-a-cheaper-profile). Start from recorded verdicts and rerun only those the engine has since changed. | At least 12 interventions with reference effects, covering progression, mortality, economy and social life, split into calibration and confirmation seeds. |
| 8 | **Build the accelerated profile.** *Done:* `--profile accelerated` answers mail without a full decision, settles by the day, lives a town behind the front in full one day in four, and keeps by rule the promises that ask only for being there; 0.46 of the reference. Trusted on grown worlds in floor clears, deaths, levels and money, not in friendships (small side effects come out wrong) or promises kept; raid turnout needs changes that move it; careers are trusted on young worlds (seeds 601 to 608). *Measured floor:* with nobody behind the front deciding anything, 0.14 is left, so a tenth asks for a coarser front or simpler fights, and thinking once on a lived day reaches it only by losing 60 percent of deaths and 41 percent of levels ([PERF](PERF.md#how-far-this-can-go-2026-12-23)). The tenth stays an ambition and is no condition for using the profile (owner, 2026-12-23). | S3 is met in at least progression and economy, and the domains where it is not to be trusted are listed. |
| 9 | **Make production adaptive.** Promote from item 8 only what passes as behaviour, under the [adaptive rules](#adaptive-resolution). | S2's qualification figure is met at 10,000 people, and the player policies still meet the same choices. |
| 10 | **Make play fast.** Action lists, news, expeditions, save and restore at 100, 1,000 and 10,000 people, without scanning the world to return eight choices. | S2, S6 and S8 are measured through `Play`, with replay equal across save points and work budgets. |
| 11 | **Return to the front.** Take the floor 19 to 22 stall down the ladder from item 4's checkpoints. Its leads are under [Natural progression](#natural-progression-evidence). | A general mechanism clears past floor 26 on fresh reference seeds, chosen with S4's budget. |

Items 3, 4 and 6 need not wait for each other. Between items, read player transcripts and continue the
[player contract](#campaign-headless-single-player-game); it needs no simulation slot for most of its work.

## Campaign: simulation speed and fidelity

### Profiles

Named settings of one engine, sharing state, mechanics, content and resolvers. Population, floors, resolution and
reporting are separate: a run without a report is still exact, and a run that approximates a decision is not, at
any population.

| Profile | People | Use | May decide |
|---|---|---|---|
| R0 Mechanism | 2 to 100 | A fixture that starts where the mechanism matters, late floors included, under production rules | Whether the mechanism works and changes the turn it should |
| R1 Microcosm | 100 to 500 | A small real society: careers, social life, player experience | Whether an effect exists and which way it points. Not the pace, front or crime of 10,000 |
| R2 Accelerated | 1,000 to 10,000 | Ranking candidates and testing sensitivity at coarse resolution | Which candidates go on, only in domains where it passed the trust rule |
| R3 Production | 10,000 | The world the game runs | What a player meets. Qualified against R4 |
| R4 Reference | 10,000 | Settling off, full history | Whether a candidate is accepted, and whether R2 and R3 are right |

The shipped pack already approximates: since D217, people whom nothing reaches pass up to eight hours without a full
decision. Balance results recorded since then are therefore production evidence, not reference evidence. Other
accepted approximations (D210, D216) are rules of the world and belong to every profile.

**Promotion.** Fixture, small society, accelerated screen, then fresh reference seeds. Each step drops candidates by a
rule fixed before it runs, uses matched seeds, and starts from an exact checkpoint where one fits. A failed
step ends the candidate; it does not buy a larger run. A funnel of about 100, 30, 8 and 2 is the shape to aim for.
Never reuse a checkpoint across changed mechanics, content or formats unless the fork replaces only what
`diagnose-from --tuning` supports.

### Trusting a cheaper profile

Matching the reference's totals proves little: a profile is useful when it predicts what a *change* does. The retired
[ranking forecasts](../experiments/README.md#native-experiments) failed at exactly this, and stay retired.

- **Corpus.** Helpful, harmful and neutral changes, including rejected ones. Recorded candidates: settling every 720
  minutes (floors 2 and 4 late), the journey layer (11 more deaths), settled people's mail left unread (14 percent
  fewer kept commitments), lone hunting settled (deaths 109 to 71), the two dropped raid arms and the
  low-floor supply arm. Record the profile each effect was measured on.
- **Measures, by domain.** Progression, mortality, careers, wealth, guilds and raids, commitments and knowledge,
  movement, rare events: agreement in direction, rank agreement, error in size, false promotions, false rejections.
- **Rule.** A domain is trusted when, on confirmation seeds not used to calibrate, direction agrees for at least 80
  percent of the interventions with a clear reference effect and no clearly harmful one is promoted. Fix the
  intervals and the meaning of *clear* before the first run. The rule may be tightened later, not loosened.
- **Upkeep.** Report domains separately, never as one score. Do not tune an approximation and the game in one
  experiment. Retest a domain when its mechanics change, and log each R2 verdict the reference overturns.

### Adaptive resolution

Resolution belongs to what a person is doing now, not to the person. It follows causal weight: danger, commitments,
party and guild, the front, ties to the human participant, and what others depend on for goods or news. Distance
from the protagonist is not a measure; a merchant on floor 3 who supplies the front may matter more than a neighbour.

- Assignment is a function of simulation state alone: never frame rate, wall clock, hardware, camera or inspection.
  Use stable thresholds with hysteresis. An injury, invitation, danger, market change or message that matters
  restores full resolution at that moment.
- All 10,000 people keep their identity, memory, ties, wounds, debts and belongings at every resolution. No anonymous
  stand-ins, no resurrection on promotion, no goods or people moved by a change of resolution, no exact events
  invented afterwards. Approximate history says that it is approximate ([VISION](VISION.md) 13).
- Cognition still reads only an `AgentView`. Skipping a decision whose inputs did not change is exact; deciding less
  often is an approximation and is judged as one.
- The human, companions, bosses and fights at the front stay at full resolution.
- A cheaper fight keeps the spread and the links between injury, death, supplies, experience, loot, nerve, retreat
  and company, not average yields. Earlier attempts lost deaths that came from wounds and strain, not from the fights.

### What is already known

Read [SCALING](SCALING.md#order-of-work) step 4a and [D210 to D217](DECISIONS.md#d210--do-not-spend-a-decision-on-what-the-world-will-refuse-or-defer)
before designing a layer. Most decisions carry a real social act, so skipping only the quiet ones reaches about 1.35×.
A mechanism rejected for production may return inside R2 as a new hypothesis, judged by prediction. Parallel
decisions stay rejected (under 2×, and they change behaviour) until exact work is spent; a design that changes
event order needs its own qualification.

## Owner priorities and evidence

### The canon campaign, set by the owner 2026-12-24

[The brief](HANDOFF-2026-12-24.md) leads everything below: the world should climb, die and organize as Aincrad did in the books, from causes and not from a schedule
([D257](DECISIONS.md#d257--climb-at-canons-pace-and-die-as-canon-did), [CANON.md](CANON.md)). It takes in the steering the owner gave the same day: replenishing the
front stays the main unsolved mechanic, and a research profile that keeps climbers, scouts and their companions in full while settling the rest is to be tried
and qualified on fresh seeds. R2 stays for the domains it passed, to be judged again on the engine since D256.

| | Work | State |
|---|---|---|
| 1 | Canon corpus and targets that can be run (`experiments/canon/`, example `canon`) | Landed 2026-12-24, from reference pages and a translation, not from the books themselves |
| 2 | [Where the world departs from canon](CANON.md#where-the-world-departs-from-it) | First reading, one 10,000-person world to day 60 |
| 3 | The selective profile: cost, then trust | `--profile selective`: 0.58 of the reference's time with 1,000 people (day 40), 0.64 with 10,000 (day 60). [Trial](../experiments/trust/README.md#climbers-the-selective-profile) running |
| 4 | The opening: why floor 1 falls on day 3 | Mended 2026-12-24 ([D258](DECISIONS.md#d258--an-opening-that-has-to-be-learned), [trials](../experiments/opening/README.md)): in three fresh worlds of 1,000 floor 1 falls on days 25 to 26, floor 5 on 48 to 55, and 208 to 214 are dead by day 30 |
| 5 | Risk that falls as people learn, where it now rises | Mended to day 120 ([D259](DECISIONS.md#d259--blood-lost-in-a-fight-comes-back-with-rest)): blood lost in fights was never made again, so experience killed. In two fresh worlds of 1,000, 167 die between days 30 and 120 where 550 did. Open: a second rise on floors 20 to 26, among climbers who go about alone |
| 6 | Who comes up behind the front ([front](../experiments/front/README.md)) | Mended to day 120 by the same: 397 ready in those two worlds where 143 were. The findings of the front trials were all made while fighting used people up for good |
| 7 | Special events of the game world, with a first and a last day: the smallest mechanic, after 3 and 4 ([D257](DECISIONS.md#d257--climb-at-canons-pace-and-die-as-canon-did)) | Asked for by the owner 2026-12-24. Moments carry a window of days but change nothing; since [D260](DECISIONS.md#d260--a-feast-may-open-a-hunt-that-closes-by-itself) a feast may open a hunt that changes spawns and experience for some days, and no shipped feast does yet; bosses and hazards have nothing of the kind. Candidates: bosses beyond their floor at 25, 50 and 75, the slow stretch after 25, a holiday hunt |
| 8 | Longer natural worlds of 10,000 people, by stages | Day 170 passed in one world, seed 779: floor 25 on day 168.1, 254 of 1,000 dead, 375 ready ([question 14](../experiments/opening/README.md)). Floor 40 fell there on day 246, where the band opens on day 300, because no lord above floor 10 was any danger; since [D261](DECISIONS.md#d261--a-lord-is-a-fight-for-a-company-on-every-floor) they are. A second world with them, seed 793, clears floor 25 on day 191.7 and floor 40 on day 321.3, inside the band ([question 28](../experiments/opening/README.md)); its front wears thin, and why is next. [What it would cost](PERF.md#what-a-thousand-days-would-cost-2026-12-24) |

### Cheaper simulation first, set by the owner 2026-12-26

From a review of `e227ab477`. How much a simulated day costs is now on the critical path, beside the canon campaign and not after it.

1. **At least six times cheaper qualified research runs** as the next milestone, through exact incremental computation and [thought that costs what it is worth](rfc/adaptive-thought.md). [The baseline, and how six could add up](PERF.md#the-baseline-for-a-sixfold-cheaper-research-run-2026-12-26).
2. **Measured on grown worlds of 10,000 people,** as correct verdicts per CPU-hour with confirmation and audits counted (S4). Gains from different workloads are not multiplied into one claim.
3. **No more general research machinery** unless a real experiment shows that something is missing.
4. The natural climb toward floor 50 and the qualification of raids that hold together go on beside it. The mobile targets stay.

### Shared research machinery (simlib), set by the owner 2026-12-25

Runs beside the canon campaign and serves it. Research tools take from [simlib](https://github.com/joshuarli/simlib) (pinned at `36a6b8b83`) what is the same for any simulation; the engine, its randomness, formats and every
target above stay as they are, and no simulation crate may depend on it.

| | Work | State |
|---|---|---|
| A0 | What is shared and what is ours | *Ours:* the median bootstrap of `ablate`, `sweep` and `compare`, averaged controls and the t interval of the trust corpora, the trust rule, frozen release experiments with BLAKE3 identities. *Shared:* seeds sealed by use, experiment manifests, records of what ran and what is missing, certificates and why they lapse, audits of what a screen drops. The baseline is in [PERF](PERF.md#before-simlib-2026-12-25) |
| A2 | Trust with certificates and audits | *Done:* `worldlab trust` and [the corpora kept whole](../experiments/trust/README.md#certificates). `trust.awk` is gone. No question about today's world is certified. Trust in a direction is [no leave to drop](../experiments/trust/README.md#what-the-cheaper-profile-drops), and with its audit the accelerated profile judges about as many changes an hour as the reference alone |
| A1 | Trials written down, run and judged as simlib experiments | *Done:* [`worldlab trial`](worldlab.md#trials) |
| A3 | A question of the canon campaign answered through it | *Done:* [Question 24](../experiments/opening/README.md#question-24-do-healed-wounds-save-as-many-in-worlds-that-did-not-suggest-it), healed wounds do not pass. One verdict for 2.70 CPU-hours, 0.37 an hour, all on the reference; half of it is reused by Question 25. simlib saved no CPU time in it. What it gives is that a missing, foreign or half-run world cannot pass unnoticed. The doubling hoped for is [out of the accelerated profile's reach](../experiments/trust/README.md#what-the-cheaper-profile-drops) |
| A4 | First divergence and grades of evidence, only where they add something | *Decided: neither.* `sim-replay` compares checkpoints in its own envelope with FNV or SHA-256 digests; ours carry BLAKE3 digests for each day, floor and world already, and an envelope around them would add a format and find nothing new. `sim-evidence` grades claims by where they come from; `experiments/canon` says that of each observation in a column, no trial claims to be canon, and a band is for the median of several worlds, which no one has yet |
| A5 | Final checks | *Done, 2026-12-26:* the four profiles' worlds have [the hashes they had before](PERF.md#before-simlib-2026-12-25), production with one worker and three, reference and accelerated on static musl too; `make determinism` passes; `checkpoints/town` goes on as before. `make mechanisms` fails two tests of late floors (`synthetic_late_reserves`, `synthetic_late_societies`) and did so before simlib, on `c3e14ed83` |

### Priorities set by the owner, 2026-12-23

From a review of `fc6e2c37a` that the owner passed on. It orders the work below and leaves every target where it is.

1. **Use R2 now.** The tenth of S3 stays an ambition and stops being a condition. The qualified profile stays as it is: no fidelity is given up for a speed ratio.
2. **Real questions through the cheap pipeline.** Take problems of the front and of balance down the [ladder](#profiles) now (queue item 11). The next milestone is a real
   advance in how far a natural world climbs, found this way and confirmed on the reference.
3. **Measure S4 directly:** correct verdicts per CPU-hour, counting rejected candidates, reused checkpoints and reference confirmations.
4. **Coarser approximations are separate work,** each with fresh qualification: fights and the front at lower resolution, only where evidence asks for it.
5. **Production memory and bounded saves stay high priority,** with the mobile targets as they are.

### Priorities set by the owner, 2026-12-20

The simulation campaign above leads. These order the rest, and describe what it must not break.

1. **Execution modes.** Delete obsolete runtime machinery instead of repairing it. *Done:* the live
   session mode (`GameSession`, live encounters, `session run`) is gone; worlds kept their chronicle and
   propagation byte for byte on seeds 1 and 42. Barrier mode is gone too: chronicle, propagation, fights and metrics
   held on both seeds, and the final hashes moved only with save format 86 (seed 1 `4bcfe23d`, seed 42 `b52c67d2`).
2. **A complete high-level player contract.** A future client must not build low-level turns or hold
   gameplay rules. *Done:* guild life, love and quarrels, rumours, skills and care for companions are offered by name.
   *Open:* negotiation over prices; a person's name, gender and temperament.
3. **Expeditions first:** preparation, doctrine, companions, recovery and retreat before secondary systems.
   *Done:* named expeditions that can be resumed, camped on and turned back from ([protocol](protocol.md) §9).
4. **Play it.** Run the nine built-in players on real worlds, read the transcripts and improve from them.
5. **Contract tests** for stale choices, blocked offers, limits, interruptions, isolation, saves and endings.
6. **Performance of play** at 100, 1,000 and 10,000 people: decision latency, memory, save size, start (queue item 10).
7. **Natural progression** toward floor 100, by the campaign's cheaper experiments (queue item 11).
8. The opt-in world HTML stays, off the headless path.

No graphical work, multiplayer, orchestration frameworks or speculative abstractions. Keep the shared host light:
the campaign's [limits](#limits) apply to all work.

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
follower only waits for days on end, and traders and crafters repeat one goal a day. The extra deaths are unexplained,
not an improvement: establish their cause before changing danger or doctrine.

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
- **Failed, also on the base:** five tests outside the routine gates (AINC-13, since closed).
- **Kept on purpose:** the saved-run HTML renderer, with its templates, assets and search test,
  and the policy replay commands.

### Natural progression evidence

Recorded up to 2026-12-19. This section keeps findings, commands and parked branches for queue item 11; it does not
set the order of work.


The goal is one reproducible natural 10,000-player clear of all 100 floors. The
voluntary floor 68 victory is enough preliminary evidence that expeditions
work. The next milestone is a natural ascent past floor 26, by general
mechanisms. Study why guilds at the natural frontier fail to replenish
participants, sustain preparation or recover after setbacks. Do not assume
larger rosters or higher trust help. Preserve consent, mortality, competing
interests and subjective knowledge. Progression must not cost the world its
character: keep the 100-person, 30-day society review with ten biographies.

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

For the frontier, use [progression screens](worldlab.md#6-batch-experiments) for cheap
native questions. AINC-7 and AINC-8 landed. Five paired 1,000-player runs
matched on hash and 1,210 shared values. Median extraction fell from 4.94 s
to 0.216 s and peak RSS from 361 to 232 MiB. Total CPU savings were within
shared-host variation. AINC-9 landed in `8fa731490`; its measurement at
10,000 people and its throughput on a quiet host are still to be qualified.

For guild resilience, [freeze both arms](../experiments/README.md) and prove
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

For late floors, replay the synthetic five-member guild on floors 45, 68 and 95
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
cargo run --profile iteration-test -p a2-cardinal --bin a2-cardinal -- release build content --out "$A2_RELEASE_FIXTURE" --players 48 --floors 100
RUST_TEST_THREADS=1 cargo test --profile iteration-test --config 'profile.iteration-test.package.a2-sim.opt-level=0' -p a2-sim --lib synthetic_late -- --ignored --nocapture
```

### Handoff 2026-12-19

Stopped at the owner's request.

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

Open questions, for queue item 11:

1. Callers' refusals at floors 19 and 20, split by cause, from a retained
   front checkpoint (queue item 4). Day 72 of the 35-floor run took about 97 CPU
   minutes, 2.5 GiB RSS and 16 GiB of disk, so build the checkpoint once:
   `A2_WORKERS=1 worldlab world --no-history --progress --seed 3 --players 10000 --floors 35 --day-cap 90 -o <fresh path>`.
   Test the parked candidate only if low scores on fit recruits explain them.
2. Ten biographies from `world --no-history --seed 3 --players 100 --floors 10 --day-cap 30`
   with `sample`. The world ran: 89 of 100 lived, and floor 7 had 12 calls
   and no muster. No biography has been read.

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
The [queue](#queue) sets the order; this table defines the milestones it serves. Queue items 2 to 8 are
milestone 1, item 10 belongs to G4, and item 11 is milestone 2. Use F only for measured feedback costs. Integrate small tested changes early. One shared
worker pool; use small local fixtures by default, large native runs only when they
answer a named question. No long simulation campaign is a routine merge gate.

| Milestone | Ownership | Done when |
|---|---|---|
| 0 — Baseline and simplification | integrator, xtask, docs | Record exact revision/pack/tool identities; run `make check`, `make quick`, `make ci` with failures separated from new defects; reproduce recorded frontier if capacity permits. Inventory active vs parked tools; delete redundant paths only with replacement evidence. |
| F — Fleet adoption | build/setup, CI, scripts | Shared fleet tooling and Linux static musl artifacts qualified; migration below. Independent of gameplay changes. |
| 1 — Cheap experiments | sim, worldlab, analysis, story, experiment runner | Goals S1 and S3 to S7 and S9 met; full semantic evaluation remains available. |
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

The [simulation campaign](#campaign-simulation-speed-and-fidelity) owns this work; these rules still bind it.

- Separate progression/health screening (clears, deaths, invariant checks, roster
  funnel, selected career counters) from full history and story evaluation. Explicit
  metric availability; never label a screen as full evaluation. Keep canonical event
  retention and replay semantics intact. Use exact replay and native continuations.
  A cheaper profile ranks candidates only where it passed the trust rule.
- Reuse `experiments/bench.py` frozen identities and per-seed retention until its XSH
  replacement passes parity. Fix native result loss (AINC-7) in the owning path, not
  by creating a second scheduler. AINC-8: insufficient pairs are inconclusive.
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

D246's stages remain reference qualification workloads, on [D257](DECISIONS.md#d257--climb-at-canons-pace-and-die-as-canon-did)'s
days: 5 floors at 65 days, 25 at 170, 40 at 390, 50 at 480, 75 at 780, 100 at 1,100. Preserve earlier-floor regression bounds and predeclare useful effects,
cohorts, budgets and stop conditions. Small probes do not need to satisfy final
pacing or mortality; misses are recorded and cannot be called final acceptance.
Use paired native evidence, retain non-clears in denominators, and freeze finalists
before disjoint fresh confirmation. Do not reuse holdouts as fresh evidence.

### Final acceptance: 10,000 players, 100 floors

D257's pace: the median of 20 fresh seeds inside every band (floor 1 on day 23 to 35, 5 on 48 to 65, 25 on 125 to
170, 40 on 300 to 390, 50 on 390 to 480, 75 on 680 to 780, 100 on 980 to 1,100), at least 18 of the 20 clearing floor
100, and worlds that do not clear kept in the count; deaths as canon had them, most in the first month and fewer after it;
a 200–500-person front; D249 at least about 4,000 deaths;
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
contract. Keep `work/tickets/` as the finding inventory and [BACKLOG](BACKLOG.md) for
deferred context. Archive obsolete campaign prose by reference to Git, not by
duplicating it. No new formal proof campaign. No second simulation engine: resolution
profiles configure the one engine, and a new mechanism in it needs a measured cost it removes.

## Needs environment

A 10,000-person, 100-floor, 60-day `world --no-history` run peaked at 2.05 GB (2026-12-23);
reserve 3 GiB for one, 6 GiB for 90 days, and for a full screen 24 GiB until its
extraction is measured again. Reserve at least 20% of host resources. No swap growth, no
unbounded job, no unrelated-process termination. A missing toolchain or host
capacity is unverified work, not a negative gameplay result. See [AGENTS](../AGENTS.md)
and [PERF](PERF.md) for details.
