# Roadmap

**Aincrad2 is the active implementation. Aincrad3 is paused while Goose develops.**
Preserve determinism, subjective information and ordinary game rules as aincrad2 changes.

## Done: the playable Tolbana MVP (2026-10-31)

[D223](DECISIONS.md#d223--the-tolbana-mvp-is-a-server-backed-2d-jrpg) made the first graphical client
the product direction: a real 20-person Tolbana realm, a 2D JRPG town rendered from actor-scoped scene
projections, and the existing authoritative server underneath. The design, contracts and slice list are
in [TOLBANA-MVP](TOLBANA-MVP.md), and the closeout evidence is in
[TOLBANA-MVP-RESULTS](TOLBANA-MVP-RESULTS.md). The client lives in `client/`; the scripted `game/`
prototype was removed at M8 and [BROWSER-PROTOTYPE](BROWSER-PROTOTYPE.md) keeps its history. The
dedicated release is built from normal Floor 1 content with
`mvp/tolbana.kdl`, exactly twenty player actors and Tolbana as their starting location; no default
content or balance rule changes.

The lane ran beside the simulation work below, not instead of it. It changed no simulation rule and
no balance target; each scene or movement contract it added is recorded in the design and screened
when it can change run hashes. The speed budgets in D206 and D218 still bind each slice.

The MVP workstream is parked by [D224](DECISIONS.md#d224--park-the-mvp-and-pause-stage-c): the client
and realm stay and run on demand (`make mvp-dev`, `make mvp-client`), and wilderness, dungeon and battle
presentation wait for the speed work below.

## Now: the battle expansion (done 2026-10-31)

[D218](DECISIONS.md#d218--put-the-battle-expansion-ahead-of-the-speed-work) made the
battle expansion the first priority: ranged combat and ammunition, dual
roles, a richness audit of every move (a miss should cost something), and Alpha and Chief variants and other
dungeon mechanics. Built and screened (paired 500-person, five-floor, 60-day seeds within the
A1 baselines; variant rates tuned to deaths 44-70). Contracts live in [BATTLE](BATTLE.md)
(C.1), [GRAMMAR](battle/GRAMMAR.md) and [AUTHORING](battle/AUTHORING.md); decisions stay in
[DECISIONS](DECISIONS.md#d218--put-the-battle-expansion-ahead-of-the-speed-work). Follow-ups
(variant knowledge/gossip/bounty, fletching recipes, typed ammo tiers, daily affix draws) are
deferred to the backlog with an owner call.

## Now: tune at 10,000 people

**Status: unattended campaign authorized 2026-11-20 by [D255](DECISIONS.md#d255--delegate-the-balance-campaign-to-cloud-agents). The active stage is still 35 floors; no new balance result is claimed. Next: diagnose the demand-side raid utility wall and implement an evidence-supported mechanism. Encounter-supply and raid-friends-accepted remain rejected; the parked AINC-9 candidate is not a prerequisite for tuning.**

- Resume prompt: “Execute D255/D254 from `experiments/rapid-tuning.json`: verify current inputs, continue the first failed transition, decide and land qualified improvements, checkpoint and keep going.” Repair defects that invalidate the next experiment first; schedule unrelated P2 speed work alongside balance. The old closeout tool reported inactive on its recorded host; a fresh cloud checkout does not require it.
- `TODO.md` has no P1 and one P2, AINC-9. AINC-9's parked [shared-view candidate](../experiments/rapid-results/20261113-ainc9-biography/plan.json) (`park/ainc9-shared-view`, now `b0e51efed`) has independent review, a bracketed 2,000-person screen, a 10,000-person large run, and a fused measurement pass over one ordinal traversal on top of the preconstructed batch view, gated to the view's by-construction held sequence. The fusion is parity-exact (analysis suite 378 passed; the 2,000-person screens reproduce the recorded hash `e279168630e6e89e…`) but runtime-neutral (106.08 user s against the original arm's 100.42; 105.74 pre-fusion), so the 2k screen still fails the predeclared 1% investigation stop rule and the five alternating pairs and 10,000-person acceptance run were not earned. It remains **not accepted** and unmerged; the pre-fusion 10k large run reproduces the recorded final hash and cuts the measurement peak to about 34% of the whole-log's 15.1 GiB. The source revision tested in that record was `9c077f209e910e306c4f258ace8d300b0e0b972c`; the full gate was not run; all six exercise budgets and the separation counter remain red. Profiling both arms with `sample(1)` attributes the residual to the batch-view machinery itself: `SealedSegment::open` +923 samples and `ZSTD_decompressSequences` +441, plus +569 alloc/memmove churn; postcard/snapshot frames match between arms and are not the delta (an earlier "snapshot serialization" guess was retracted). The acceptance effort is retired; AINC-9 remains open with no further measurement spend without new evidence.
- The [prospective day-30 training exposure](../experiments/rapid-results/20261113-training-exposure/plan.json) is now investigated. Both seeds replicate ~89% zero-encounter hunt episodes (4584/5117 and 4233/4785), uniform across methods, locations and with zero fought-and-lost encounters; the trace pairs exactly by episode ID and reproduces the frozen day-32 hashes. The cause is encounter supply: a shared per-location spawn pool decremented per spawn and refilled once per day at `respawn_per_hour`, while hundreds of hunt-hours per location-day exhaust it. Pending-join and material-backoff candidates are downstream symptoms; the productive-training lane should not retry them.
- Next: the encounter-supply lane closed without adoption on paired screens. The frozen candidate (`campaign/encounter-supply-spawn`, `846b0d537`) was screened at 10,000 people / 35 floors / 150 days against the original-release bundle and fails select-2: both seeds place it one floor behind (601: 24 vs 25 cleared; 603: 20 vs 21) with higher deaths and +0.1–0.2% encounter attempts, so the training bottleneck at this scale is not pool capacity; select-4/8 and holdouts were not attempted and the candidate is parked. The committed evidence points at the frontier announce-to-muster funnel instead: boss raids are announced dozens of times per floor with essentially no musters and no attempts (this session's screens), qualified actors hold reachable calls while believing a stale boss (raid-call exposure), and 11 of 12 PartyFull refusals landed on recipients pending elsewhere — so the chosen direction is coordinated-frontier assembly (decision-side coordination at call -> travel -> muster), recorded as the productive-training lane's `next_lever` in rapid-tuning.json. The drop-off is now measured (2026-11-13; `experiments/rapid-results/20261113-raid-funnel/summary.json`): seed 603 floor 22 boss id 41 (ask 3) got 34 announced calls and ZERO musters with a median of 1 signed obligation per call; boss-signup passed 21 of 1.53M joinable evaluations, and the accept rule refused 17 of 18 applicant-side-valid proposals (sender not standing in the caller's town at reply time - the same here-or-friend asymmetry the selector exempts). First candidate `campaign/raid-friends-accepted` (caller accepts a qualified here applicant or a remote friend; ordinary refusal for strangers unchanged) was screened at paired 10,000 people / 35 floors / 150 days against the original-release bundle (2026-11-13; `experiments/rapid-results/20261113-raid-friends-accepted/plan.json`): seed 603 cleared floors 22, 23 and 24 against a control that never left floor 22 (whole-run musters 316 to 378, boss-attempt same floor 0 to 3, floors <=20 faster by 5 and 15 days, 2718 vs 2723 deaths), but seed 601 cleared one floor fewer (24 vs 25; clear days for floors 22/23/24 six, five and ten days later than control; boss47 attempt 1 to 0). It fails the predeclared select-2 gate on the both-seeds bar, and the owner then authorized the predeclared select-4/8 screen (two /yea rounds, 2026-11-13 to 2026-11-14; gate committed before launch, `experiments/rapid-results/20261113-raid-friends-accepted-select8/gate.json`): 12 paired arms at 10,000 people / 35 floors / 150 days, seeds 601-610 even, both arms exiting 0. Frontier floors 22-25 cleared total candidate 12 vs control 16 (seed 606 -4, 609 -3), floors <=20 slower by >=5 days in 608 and 610, frontier boss-attempt passed 12 vs 18, so four of the six gate conditions failed and the lane is **permanently parked** (`packet.md`); the candidate wins floor 22 in 6 of 8 seeds against 5 for control, noted as exploratory only, with no rerun, retune or retest permitted under the committed gate. The demand-side utility wall (10,386/16,664 utility refusals) is the next live direction. Under D255 the integrator autonomously chooses a mechanism and its predeclared gate, obtains independent agent review where useful, and promotes qualified improvements without owner review. This does not revive the unchanged rejected friend-accept arm. The day-30 exposure observation (~89% zero-encounter hunts) still stands. AINC-9 remains open with its acceptance effort retired (profile attribution recorded; the "snapshot serialization" guess was retracted). The 70 `park/winddown-ainc9-*` branches preserve worker prototypes without acceptance; review their recorded evidence before reuse. `campaign/rapid-expedition-purpose` is rejected after paired probes; retry only with new evidence. Historical `exp/*` and `park/d246-*` branches and retry conditions are in the closeout inventory below.
- Of 110 retained checkouts, 17 had uncommitted changes; the read-only review recorded in the [AINC-9 plan](../experiments/rapid-results/20261113-ainc9-biography/plan.json) (`dirty_checkout_review`) found no unique evidence absent from main. They were retired 2026-11-13: unique patches and untracked files were archived with a SHA-256 manifest ([20261113-checkout-archive](../experiments/rapid-results/20261113-checkout-archive/manifest.json), 940 KB), duplicates dropped, and all 17 worktrees removed. Owner dispositions taken: `rapid-throughput`'s diagnose-from tooling retired (archived); the `rapid-exercise` overlay retired (archived); the six AINC-9 prototype checkouts retired (archived).

[D254](DECISIONS.md#d254--run-targeted-experiments-in-parallel) sets the targeted parallel method in place of the serial
one-lever procedure. The current failure is a 35-floor world that runs out of a functioning front
around floors 22 to 26. Diagnose and repair that transition directly. The recorded 20-floor baseline
cleared floor 20 on all eight selection seeds by days 77 to 84, with mean floor-15-to-20 clear day
66.2 and 1,618 deaths; it is context, not a reusable control until its artifacts match the frozen
inputs. Freeze current main at each wave, keep a champion and isolated challengers, and update the
baseline only after integration and confirmation.

The pace of [D207](DECISIONS.md#d207--clear-aincrad-at-canons-pace), mortality minimum of
[D249](DECISIONS.md#d249--deaths-are-a-floor-not-a-ceiling), ordinary game rules and invariants remain.
No easier-battle shortcut, hidden world knowledge, forced goal slots or actor/seed-specific behavior
qualifies as a fix. A diagnostic intervention can locate a cause without being shippable. Performance
work continues in parallel under [D253](DECISIONS.md#d253--make-one-seed-faster-while-tuning-continues).

### Run the next wave

**Bootstrap the current host.** Use the source setup in [OPERATIONS](OPERATIONS.md), then
`python3 experiments/bench.py list` and the selected workload's `check`/`plan` before execution.
Verify the current accepted source/content identities and the queue's resume cursor. On the old
campaign host only, cancel its recorded closeout if that tool exists and is active; do not search
for a private `usr` installation on a fresh cloud machine. Historical branches, `/Users/josh/`
paths and checkpoints are evidence to verify or rebuild, not prerequisites. Preserve checkout
ownership. The incomplete notice-only probe under `.work/d246-winddown` remains a one-seed
diagnostic (floor 22, 68/98 survivors, 26 at the ask); it is not an accepted mechanism.

**First live question:** why do qualified actors refuse a reachable raid in favor of their own
plan? Reproduce the reported 10,386/16,664 utility refusals on a small relevant trace before
changing incentives. Compare the real viable competing actions, held intentions, recovery needs,
travel and signup deadlines; an unbindable rival is not a real alternative (AINC-10). Choose a
bounded ordinary-policy or coordination mechanism based on that exposure, then test conversion
to actual musters/attempts and downstream clears. Select the mechanism and thresholds autonomously.
Do not simply repeat the rejected remote-friend acceptance rule or inflate all goal weights.

The exercise now measures day-100 decision cost on all three seeds after its observation overlay
keeps society running after a final clear. Its gate remains red: all six unchanged performance stop
lines and the separation counter fail ([evidence](../experiments/rapid-results/20261112-exercise-measurement/record.json)).
Keep these baseline failures separate from candidate regressions; exploratory probes continue, but
the applicable landing gate cannot be called green until they are resolved.

One integrator owns the shared baseline, resource allocation, result triage and integration. Dispatch
three independent mechanism lanes plus a throughput lane when agent capacity allows; with fewer
slots, queue the same lanes without serializing all diagnosis through the lead. Workers own disjoint
worktrees and one hypothesis card each. They may prepare and analyze several variants while expensive
simulations wait for slots. The first interpretable probe or a concrete blocker is due within about
30 wall minutes; review the wave at 60 minutes. A long confirmation job does not idle the other lanes.

| lane | first experiment | evidence that earns more work |
|---|---|---|
| Current-boss knowledge and recruitment | Truthful recurring boss-fall information × an ordinary Clear Boss offer on day-140 seeds 603/606 | Qualified people convert to current-boss beliefs, reachable signups, a muster and an attempt; test again after the next fall |
| Shared exploration (conditional) | Reopen only with a distinct mechanism and new exposure evidence beyond the rejected escort/invitation arms | Productive shared exploration and qualifying experience increase; emergency recovery still lets followers leave |
| Demand-side raid utility | Reproduce qualified actors' viable alternatives and reachable-call refusals; implement the narrow supported policy/coordination change | More qualified actors reach an actual muster/attempt and downstream clear without violating recovery, ordinary rules or mortality |
| Experiment throughput | Reuse verified controls and completed seed outputs; use the validated continuation; profile the next measured cost | Lower wall time per interpretable paired experiment with truthful accounting; AINC-9's rejected arm earns no further spend without new evidence |

The detailed work cards, fixed selection order and reserved confirmation seeds are in
[`experiments/rapid-tuning.json`](../experiments/rapid-tuning.json). This is an orchestration work queue,
not an implemented scheduler or native `worldlab matrix` plan. Commands and artifact conventions live
in [experiments](../experiments/README.md#rapid-tuning-campaign), and the method in
[TUNING](TUNING.md#active-10000-person-campaign).
The invitation-only experiment already made 604 gathering intentions but only 30 group Explore events
against 27 on seed 603: more invitations alone are not the next hypothesis. The global alert/gate
combination's 644 and 693 deaths on two 20-floor seeds genuinely missed D249's roughly 800 minimum;
do not resurrect it unchanged. A narrower preparation mechanism is conditional on a working downstream
recruitment path and must still pass the mortality gate. The 1/2/2 risk curve improved early paired
pace but already failed the 35-floor test; its earlier rejection by raw seed spread is not a reason
to repeat that failed late-stage experiment.

### Short experiments, selective confirmation

1. **Declare the question.** Name the first failed transition, mechanism, cohort, baseline identity,
   seeds, horizon, primary measurement, minimum useful effect, hard guardrails and stop rule before
   running. Use control/A/B/A+B only for a named interaction; do not launch blind parameter grids.
   The old day-30 groups were selected for surviving poor to day 140: retain them as regression
   examples and add a forward-defined cohort using only day-30 information.
2. **Prove exposure cheaply.** Check the actual executable and effective content, then an exercised
   path or compiled value. Start at the relevant saved state for one or two simulated days on seeds
   603/606, extending to ten only if needed. Preserve deterministic control replay. `time-from` keeps
   the saved pack; `--tuning` replaces only tuning/curves. It saves no metrics and supplies no explicit
   invariant or mortality check. Use it only as preliminary evidence; use a verified diagnostic
   harness or fresh `batch --screen` for validated results. New goals, methods, floors and bosses need
   compatible compiled candidate content, not an expectation that an old checkpoint adopts it.
3. **Kill weak directions early.** No exposure means an invalid probe, not an ineffective mechanism.
   Once exposure is demonstrated, stop an arm that does not move its predeclared transition or that
   violates a hard constraint. An intermediate change without the downstream effect earns at most
   one focused refinement. Two inconclusive probes replace the hypothesis. More intentions, fewer
   refusals, lower mortality or a prettier trace alone are not progress.
4. **Screen survivors at the failed stage.** Use paired selection seeds 601/603, then 605/606, then
   607/608/609/610. Two-seed probes are descriptive; four seeds screen promising mechanisms; eight
   screen finalists, not every rejected arm. For the current frontier, use 35 floors to day 150 for
   selection and day 240 for confirmation, judging the D207 curve rather than treating the cap as
   the target. Earlier 10-floor/60-day and 20-floor/100-day screens are regression gates on the
   integrated candidate, not prerequisites that every late-stage probe improve early floors.
5. **Compare paired effects.** Report each seed's change, clear coverage, the chosen practical effect
   and paired uncertainty; never demand a gain greater than raw between-seed spread. A candidate
   need not improve every secondary metric. It must improve the declared primary transition and
   downstream stage progress while preserving passed pace gates, D249 and predeclared regression bounds. Count stalls
   and failed clears in the requested denominator; report crashes, missing runs and timeouts as
   incomplete execution. For day-150 ranking, an uncleared floor may be capped at 151 only when
   explicitly labeled; this is not an observed clear day. Do not select only successful pairs from
   `compare` or claim reliability from repeatedly reused selection seeds.
6. **Integrate and confirm.** Combine at most two independently supported mechanisms per round and
   rerun the affected paired screen: isolated gains can interfere. Freeze the winner, then run the
   queue's four reserved, disjoint holdout seeds and the earlier-stage regression gates before
   adopting it. Verify holdouts have not been used for selection; replace the entire block before
   any execution if needed. A failed holdout is recorded, not swapped out. D246 gates still control
   progression to the next scale. A confirmed improvement may become the champion while the active
   stage is still unfinished; it must preserve already-passed gates, not solve the whole stage in one
   patch. The final 18-of-20 reliability campaign is separate from this exploratory tuning loop. No full CI, rendered history or broad acceptance batch per losing probe;
   focused correctness checks accompany each mechanism, required integration checks accompany landing.

### Compute and evidence

The coordinator allocates one shared pool; each `A2_WORKERS` consumes part of it. Follow
[AGENTS](../AGENTS.md#memory): effective Linux capacity obeys both host and cgroup limits, CPU
affinity/quota, current use and measured worker peaks including extraction. Reserve 24 GiB for a
35-floor worker until a lower peak is demonstrated. The recorded 64-GiB Mac admitted at most two
heavy worlds and 50 GiB campaign RSS; those are reference-host values. A smaller cloud machine may
admit none. Size disk reservation to the selected output mode and horizon; the old 40-GiB reserve
is not required for an edit check. Stop only owned jobs on exceeded allocation or swap growth.
Do not reduce population and call it a passed 10,000-person gate. Continue correctness, hypothesis
preparation, smaller diagnostics and memory work when heavy capacity or valid absolute timing is
unavailable; record the remaining named check. Preserve raw shared-host conditions for paired
CPU/scaling comparisons instead of waiting indefinitely for a quiet machine.

Freeze source revision, patch, binary checksum, content/overlay fingerprints, seed, checkpoint hash,
cohort, options and horizon. Reuse a control only on an exact key match, including evidence schema;
if older saved artifacts are gone, regenerate the two diagnostic seeds once, not separately per lane.
Keep compact plans, per-seed metrics, logs, failures and verdicts with the patch/commit, including
rejections. `batch --screen` is the default for fresh screens. `--metrics-only`, `matrix` and `sweep`
still save full runs: keep only the diagnostic snapshots actually needed, and trim bulk after its
compact evidence is retained. Record measurements in commit bodies; change this roadmap only when
sequencing, the champion or the actual blocker changes. No doc-only commit for every null probe.

### Progression gates for integrated candidates

[D246](DECISIONS.md#d246--tune-up-to-a-hundred-floors-in-steps)'s stages remain. The early sample counts
below describe stage checks, not compulsory work for every experimental arm. Tuning completes when
step 6 passes; final reliability acceptance below still requires fresh seeds. Exhausting one wave is
not winddown: change the causal hypothesis after two inconclusive probes. D255 delegates all
implementation and experiment decisions. If a mechanism cannot meet the targets, reject or revise
that mechanism; preserve a concrete unresolved conflict without weakening the targets, and work on
the next useful hypothesis. A request to change a game target is separate from routine execution.

| step | floors | days | seeds | gate |
|---|---|---|---|---|
| 1 | 10 | 60 and 120 | 8 and 4 | floors 1 to 10 on the D207 curve; at least about 40 deaths a floor |
| 2 | 20 | 150 | 2 | floor 20 by about day 90; deaths at least the budget pro rata |
| 3 | 35 | about 200 | 2 | on the curve; deaths at least the budget pro rata; no crash or overflow |
| 4 | 50 | about 260 | 2 | as step 3 |
| 5 | 75 | about 450 | 1 | as step 3, later floors slowing toward about 9 days each |
| 6 | 100 | about 760 | 1 | the last floor falls on day 760 ± 30 with at least about 4,000 dead |

### Historical evidence before D254

The results below retain the evidence and the decisions made at the time. Their raw-spread cutoffs,
all-metrics-improve rules, per-change early-floor screens and obsolete build-hash prerequisite are
superseded by the active procedure above. Genuine failed clears and mortality failures remain failures.
The initial eight-seed baseline was the shipped pack, seeds 601 to 608, no overlay, 2026-11-03:

| floor | 1 | 2 | 3 | 4 | 5 | 6 |
|---|---|---|---|---|---|---|
| median fall day | 8 | 18.5 | 25.5 | 37 | 47 | 53.5 |
| with [D229](DECISIONS.md#d229--a-raid-call-carries-the-callers-way-to-the-boss-room) | 6 | 13.5 | 20.5 | 29 | 40 | 46 |
| with [D230](DECISIONS.md#d230--a-place-in-a-raid-is-kept-as-firmly-as-the-wish-for-its-boss-to-fall) | 6 | 13 | 18 | 26 | 34.5 | 40 |
| with [D231](DECISIONS.md#d231--a-kill-pays-by-its-creatures-level-as-a-level-costs) | 6 | 13 | 18 | 25.5 | 36 | 40.5 |
| with [D232](DECISIONS.md#d232--a-kill-below-ones-level-still-teaches-something) | 5.5 | 12 | 17 | 24 | 33 | 40 |
| with [D233](DECISIONS.md#d233--a-scout-for-a-boss-looks-on-its-floor) | 5.5 | 12 | 16 | 24 | 32 | 37 |
| with [D234](DECISIONS.md#d234--a-raid-gives-six-hours-notice) | 5 | 11.5 | 15.5 | 22.5 | 30.5 | 35.5 |
| with [D235](DECISIONS.md#d235--unknown-ground-is-judged-from-what-is-held-of-its-floor) and [D236](DECISIONS.md#d236--an-unprovoked-attack-is-the-days-one-crime) | 5 | 14 | 18.5 | 26 | 35 | 40.5 |
| with [D237](DECISIONS.md#d237--a-scout-for-a-boss-goes-into-its-labyrinth-first) | 5 | 13 | 18.5 | 25.5 | 33.5 | 38.5 |
| with [D238](DECISIONS.md#d238--a-place-is-as-dangerous-as-the-worst-it-commonly-sends) | 5 | 17 | 24 | 30 | 37.5 | 45 |
| with [D239](DECISIONS.md#d239--a-leader-keeps-their-companys-time) | 5.5 | 16 | 23.5 | 30 | 40 | 46 |
| with [D240](DECISIONS.md#d240--a-company-counts-for-those-in-it-as-a-pack-counts-against-them) | 5.5 | 15 | 21 | 27 | 36.5 | 42 |
| with [D241](DECISIONS.md#d241--whether-to-slip-past-weighs-the-pack-and-the-company) | 6 | 16 | 20.5 | 27 | 36 | 43 |
| with [D242](DECISIONS.md#d242--an-invitation-to-hunt-together-serves-the-wish-to-rise-a-level) | 5 | 15 | 21 | 27.5 | 35.5 | 41.5 |
| with [D243](DECISIONS.md#d243--bed-rest-mends-twice-as-fast) | 4.5 | 12.5 | 17 | 22 | 28 | 35 |
| target ([D207](DECISIONS.md#d207--clear-aincrad-at-canons-pace)) | 5 to 9 | about 14 | about 18 | about 22 | about 26 | about 30 |

with 854 to 1,015 dead by day 60.

**Closeout inventory recorded at `594a1cc66af88eb1e382e6712e3cb03b915670d3` (2026-11-12).**
The pause below is superseded by D254; its retained artifacts, rejection evidence and outstanding checks remain relevant.

- Resume: “Continue D246 step 3, clear the 35-floor wall, and follow D249 and the memory watch.”
- First command: `codex-campaign-closeout.py cancel`.
- Last accepted product revision: `d756920d1`. No product change from this investigation was integrated.
- Main is not green: `worldlab exercise` ends before day 100 and cannot measure its required decision cost. The full gate was not run.
- Next: find a way to advance the front while preserving the pro rata death floor. The two-seed alert-and-gate candidate failed that floor.
- `park/d246-notice-gate`: incomplete diagnostic. Seed 603 remained on floor 22 at day 150, with 68 of 98 selected people alive and 26 at the original ask. Seed 606 and fresh worlds were not run. Revisit only with a reason to expect a campaign gain.
- Its probe and output are in `.work/d246-winddown`; the manifest expects a checkout at `.work/wt/explore-alert`. Recreate that checkout from the parked branch before rebuilding.
- `park/d246-frontier-company`: rejected because gathering produced little shared exploration. Retry only with a new cooperation mechanism.
- `park/d246-material-backoff` and `park/d246-material-last`: rejected because the first missed the identity check and the second stalled seed 601. Retry only with a new exhaustion mechanism.
- `park/d246-pending-join`: rejected after seed 606 failed to clear floor 20. `park/d246-pending-party-probe` is diagnostic instrumentation. Retry only with new evidence.
- `park/d246-scout-training`: rejected inside the seed spread. Retry only with a new lever.
- `exp/boss-persist-20`, `exp/comrade-call`, `exp/fall-news`, and `exp/signer-passes-call`: rejected earlier. Retry only with new evidence.
- `exp/xp-300` has mismatched historical batch identity. `exp/xp-growth-1100` is parked. Revalidate before reuse.
- `.work/wt/pending-join-review` is retained for blocked review lease `usrw_657615b1-918b-47af-b971-4f814e282027`. Inspect the lease and preserved artifact before retiring it.
- `.work/wt/agent-a6c96f8fddfda6a4b` and `.work/wt/replay` predate this investigation. Their owners and consumers are unverified, so they are retained for owner review.

Baseline now: committed main (`encounter-xp` 300, `risk-levels-by-boldness` 0, 1 and 2) on the eight seeds, floors 15 to 20 at 66.2,
floors 10 to 15 at 42.9, the highest floor 20.0, 1,618 dead, floor 20 cleared on every seed by days 77 to 84
(`batches/d246-riskmid-20f`; at day 60 floors 1 to 9 at 15.8, floors 10 to 15 at 42.9, the highest floor 16.0). Before it, main3:
78.0, 46.8, 19.1, 1,159 dead, floor 20 on four seeds by days 91 to 100.
The twelve-seed `batches/d246-xp300-20f` (79.0, 18.6, 1,164) was not made by its commit: 486c83856 and main both
reproduce main3, and that batch parts from them by day 9. D252 holds on committed code: main at `encounter-xp` 250
gives 82.3, 47.5, 18.2, 1,086, floor 20 on one seed.

Where the wall is (main3, day 90): on each stalled seed only four to six living people anywhere meet the standing
boss's ask, two of them on its floor (`stuck` names where the rest are). Those two out-level the front, so their
fights there pay a fifth or nothing: on seed 605 Kirito fought 76 times from day 70 to day 90 without a level while
floor 18 waited for a third. Half the second tier (levels 15 to 19) are scouts exploring on floors 13 to 15, where
the monsters pay a level 17 nothing, and the leaders' fights cannot carry them since XP follows the party's highest level;
`worldlab stuck RUN --at DAY` lists them by level, career, plan and the boss each holds as standing. The fights themselves are not
the cost: raids of three win the boss on the first attempt on nearly every floor (50 of 52 attempts on the 35-floor seed 603),
and `exp/ask-minus-1` below made the climb slower. The wall is how few people reach the ask, and no supply, information,
ask or scout lever below moved it past the seeds' spread.
Rejected on eight seeds: `exp/pair-raid` (floors 15 to 20 take a raid of two, `raid-min-size` 3 to 2): floors 15 to
20 at 79.1 against 78.0, floors 10 to 15 at 46.8, the highest floor 18.9, 1,138 dead, floor 20 cleared on four seeds
by days 92 to 95 (main3 on four by days 91 to 100), none of it beyond the spread.
Rejected on eight seeds from day 55 (`time-from RUN 55 45`): `exp/own-xp` (each winner's XP and combat skill by the monster's danger against
their own level, not the party's highest; the training-zone check likewise): floors 15 to 20 at 79.3 against 78.0, floors 10
to 15 at 46.9, the highest floor 18.9 against 19.1, floor 20 cleared on two seeds (606 day 94, 608 day 96) against four; none
of it beyond the spread, so no full check.
Rejected on eight seeds from day 55 (`time-from RUN 55 45`): `exp/town-notice` (a fallen floor boss is plain to anyone in any safe place): floors 15 to 20 at 79.2 against 78.0, floors 10 to 15 at 46.8, the highest floor 18.6 against 19.0, floor 20 cleared on one seed (601, day 90) against three; speed unchanged (days 55 to 65 of seed 603 in 129 s on both builds); no full check.
Rejected on eight seeds from day 55 (`time-from RUN 55 45`): `exp/notice-check` (the field-boss-inclusive form of `exp/town-notice`: in any safe place every fallen boss, field bosses included, is plain; a one-seed day-85 census on seed 603 confirmed all 40 people near the front then held the true frontier boss, where under the floor-boss-only form 11 of 22 still held floor 11's long-fallen field boss): floors 15 to 20 at 81.3 against 78.0, floors 10 to 15 at 46.7 against 46.8, the highest floor 17.9 against 19.0, floor 20 cleared on two seeds (603 day 95, 606 day 97) against three (601 day 91, 603 day 95, 610 day 98); days 55 to 65 of seed 603 in 140 s against 129 s; the beliefs matched the truth and the climb did not gain, so no full check.
Rejected on eight seeds from day 55 (`time-from RUN 55 45`): `exp/scout-baseline-max` (an unknown zone is judged from the highest danger believed of its floor, not the lowest, so scouts take fewer unknown zones): floors 15 to 20 at 78.7 against 78.0, floors 10 to 15 at 46.7 against 46.8, the highest floor 18.9 against 19.0, inside the seeds' spread; deaths are not printed by `time-from`, so no full check.

Rejected on the full check (eight seeds, 20 floors, 100 days): `exp/failure-discount` (a held goal's priority falls by 150 for each failure, so solo level-up methods can outrank a social gather that keeps failing): floors 15 to 20 at 85.3 against 78.0, floors 10 to 15 at 49.6 against 46.8, the highest floor 17.8 against 19.1, floor 20 reached on one seed against four, deaths 1,155 against 1,159; slower on every pace measure.

Rejected on the full check: `gate-fee 1` (the fare between floors at 1 col, not 5, to loosen the poverty trap): floors 15 to 20 at 82.7 against 78.0, floors 10 to 15 at 47.6 against 46.8, the highest floor 17.5 against 19.1, floor 20 on no seed against four, deaths 1,203 against 1,159.

The earlier screens stopped at day 60 on the same eight seeds and 20 floors (about 20 minutes, against 33 for 100 days): floors 10 to 15 all fall by then on main3 (46.8, the same as at day 100), and a capped run is the first 60 days of the full one, so main3 is the screen's baseline (floors 1 to 9 at 16.4, floors 10 to 15 at 46.8, the highest floor 14.6). That procedure allowed only a lever that gained there to earn the 100-day check; D254 replaces that prerequisite. Rejected at day 60, all inside the seeds' spread: level-up abandoned after 6 failures, not 3 (17.0, 47.7, 14.4); level-up weighed 1,200 for frontliners and 1,000 for hunters, not 900 and 700 (16.8, 47.4, 14.4); `proposal-threshold` 300, not 400 (16.3, 46.2, 14.8). Free gates (no fare) are not a lever: a 0-minute free way lets a person travel without end inside one minute, which is why Cardinal requires a fare.
Settling ([D217](DECISIONS.md#d217--the-coarse-layer-settles-a-towns-day-together-not-one-persons)) is not what holds fighters back, though a settled frontliner is credited 95 experience and no col a day: with it off (`settle-full-every 0`) floors 1 to 9 fall at 17.1, floors 10 to 15 at 48.7 and the highest floor is 14.1 at day 60, and at 240 minutes 16.3, 47.8 and 14.0, against 16.4, 46.8 and 14.6. Deciding in full, the same people gain no more.
Kept: a person bears one level of risk more unless timid, and the bold two (`risk-levels-by-boldness` 0 to 300 at 0, 301 to 699 at 1, 700 up at 2, against 0, 0 and 1). A person trains only where danger less level and tolerance is at most zero, while a zone a level above pays 1.5 times and two above 2.25, so fighters out-levelled their floor's fields and earned little. Floors 15 to 20 fall at 66.2 against 78.0, beyond the seeds' spread, floors 10 to 15 at 42.9 against 46.8, floor 20 on all eight seeds by days 77 to 84 against four by 91 to 100, 1,618 dead against 1,159. Only the bold at 2 (0, 0, 2) gave 44.3 and 15.5 at day 60. Cardinal bounds the curve to 0 to 2.
Inside the spread: the timid at 1 and everyone else at 2 (`risk-levels-by-boldness` 1, 2, 2): floors 15 to 20 at 62.9 against 66.2, floors 10 to 15 at 41.5 against 42.9, floor 20 at a mean of day 76.6 against 82.0 and sooner on seven of eight seeds, 1,772 dead against 1,618.
Step 3 again on main with that curve (35 floors, day cap 240, seeds 601, 603, 605, 606): it still fails. Floor 20 falls on days 75, 92, 75 and 78, then every seed stalls with the highest floor 25, 21, 21 and 26 (stalled on days 174, 185, 218 and 236) and 3,062 to 3,542 dead, over twice the pro rata 1,400. The climb below floor 20 is faster; above it the front still runs out.
The census at day 140 (seeds 603 and 606, saved to day 150) shows why. On 603's floor 22 (ask 25) three people on the floor meet the ask and one holds Clear Boss; 33 raid calls drew one signer and no company mustered. Of the 110 living at level 19 or above, 66 are scouts and 32 brokers, eight frontliners; on 606's floor 26 (ask 30) two meet it. Of about 1,740 who were ever frontliners about 300 live, at median level 5, and of 830 scouts about 150, with 2,700 to 2,800 dead by day 150. The two qualified scouts beside 603’s caller had the meeting time and place: one still held a fallen floor-11 boss below the confidence needed to believe it had fallen; the other was healing past the signup deadline. A ten-day diagnostic from the day-140 snapshots tested the 98 scouts and brokers within six levels of the ask on 603 and the 23 on 606. Four variants used the saved control, gave those people the caller’s prior boss-fall beliefs at observed confidence, offered Clear Boss at 1,800 to all scouts and brokers while forcing a slot open in the target cohort, or did both. At day 150 the control, information-only and goal-only variants still stood on floors 22 and 26; their target-cohort survivors were 40, 40 and 42 on 603, and 3, 3 and 5 on 606. The combined intervention stood on floors 23 and 28 with 57 and 2 survivors respectively. All invariants passed. This is an artificial two-seed diagnostic: its observed knowledge and forced goal slots are not an implementation, and the interaction needs a real information and motivation mechanism and a campaign screen. A second ten-day diagnostic offered Clear Boss at 1,800 to scouts and brokers without forcing goal slots, and let open hub gates display fallen bosses on earlier floors. At day 150 seed 603 still stood on floor 22 with 49 of its 98 target scouts and brokers alive and 15 at the original ask, against 40 and 10 in the saved control; seed 606 stood on floor 28 with six of 23 alive and five at the original ask, against floor 26, three and none in the control. Both passed invariants; these saved-state continuations are not a campaign screen. Rejected on the eight-seed 20-floor, 100-day check: the gate display and Clear Boss for scouts and brokers give floors 15 to 20 at 67.1 against 66.2, floors 10 to 15 at 44.0 against 42.9, highest floor 19.75 against 20, and 991 dead against 1,618; six seeds clear floor 20 against eight. Seeds 609 and 610 stall at floor 19. All invariants passed (`batches/d246-gate-information-20f`). A ten-day diagnostic offered Level Up at 1,800 to scouts and brokers through normal career review, without freeing goal slots or changing boss knowledge. On 603, 57 of 98 target people survived and 19 met the original ask, against 40 and 10 in the control; on 606 six of 23 survived and one met it, against three and none. The two cohorts recorded 237 and 31 hunting events against none in either control; the frontiers stayed on floors 22 and 26, and invariants passed. The prescribed old-checkpoint command uses the old pack and returns main's hash; a separate probe grafting only these two goals from the compiled candidate pack into that checkpoint produced 578 living scout and broker Level Up holders after one day, with hash `0d141c5e` against `44e1a4bb` without the graft, and passed invariants. That probe is not the prescribed changed-build check. Rejected on the eight-seed, 20-floor, 100-day screen: Level Up for scouts and brokers gives floors 15 to 20 at 65.9 against 66.2, floors 10 to 15 at 42.4 against 42.9, highest floor 20 on both, and 1,502 dead against 1,618; all eight seeds clear floor 20 and all invariants pass. The gain is inside the seeds' spread (`batches/d246-scout-training-20f`). Combining Level Up with the gate display and Clear Boss in a second ten-day diagnostic left 603 on floor 22 with 57 of 98 alive and 16 at the original ask, against 57 and 19 with Level Up alone. It left 606 on floor 26 with six of 23 alive and one at the ask, against floor 28 with six and five under the gate-and-boss-goal change alone. Both passed invariants. The combination did not preserve the gate-only gain in this sample. In the saved controls, all 58 target-cohort deaths on 603 and all 20 on 606 were to ordinary monsters; the fatal fight and the Explore receipt cite the same intention for 57 on 603 and all 20 on 606; 54 of those 57 and 17 of those 20 died in fields, the others in labyrinths. On 603, 51 of those deaths were below its day-140 frontier floor; on 606, all 20 were. The death-cited fight had one participant for 56 of the 58 on 603 and all 20 on 606, and two for the other two. Of the fatal fights, 37 of 58 on 603 and ten of 20 on 606 followed another fight the person survived in the same exploration episode; this does not establish that the earlier fight caused the death. At death, all 78 held a high-confidence danger belief matching the saved pack at the place they died, last observed 60 to 165 minutes earlier; its danger was at or below their level for 55 of 58 on 603 and all 20 on 606. At day 140, 56 of those 58 and 18 of those 20 did not hold the eventual death-location danger. This does not establish what they believed when choosing the plan, or account for fears and encounter conditions. Instrumented replays of both unchanged controls reproduced their day-150 cohort counts and passed invariants. Of the 58 fatal fights on 603 and 20 on 606, 49 and 19 began with the victim at least 90 percent healthy; 46 and 13 opened with a monster ambush, and nine and two with both sides surprised. Across all fights involving those cohorts, 46 of 389 with a monster ambush on 603 and 13 of 96 on 606 ended in the participant's death; 12 of 826 and seven of 213 without a monster ambush did. These are repeated fights by the same people under different conditions, not proof that the opening caused the deaths. An artificial ten-day continuation instead treated Explore as a hunting approach at the battle opening, changing both notice and first-move readiness from the documented occupied approach. At day 150, 83 of the 98 selected people on 603 and 18 of the 23 on 606 were alive, against 40 and three in the controls; 34 and four met the original ask, against ten and none. Total deaths were 2,629 against 2,723 and 2,713 against 2,798; both frontiers remained on floors 22 and 26. Both interventions passed invariants. Two further artificial continuations split the effects. Raising only exploration notice to the hunting level left 72 of 98 and 11 of 23 alive, with 30 and one at the ask; removing only the occupied first-move delay left 82 and 11 alive, with 38 and none at the ask. Both variants left the frontiers on floors 22 and 26 and passed invariants. Their opening labels and watch inputs are probe machinery, not a finished representation. These two-seed saved-state continuations do not establish a campaign gain. Combining the hunting approach with an ordinary Clear Boss career offer for scouts and brokers, without forcing slots, left 83 of 98 and 17 of 23 selected people alive and 45 and five at the original ask; the frontiers remained on floors 22 and 26. Both passed invariants. At day 150 on 603, 43 of 45 qualified cohort members held the goal, but seven of those believed the current boss standing; 11 were on its floor and eight were at the latest call, which had only its organizer signed. On 606 all five qualified cohort members held the goal, three believed the current boss standing, and one was on its floor. These counts can overlap. Both census replays matched their continuation hashes and passed invariants. An artificial variant also copied the caller’s observed prior boss-fall beliefs once into the original cohort. By day 150 it reached floors 23 and 27, with 84 and 17 cohort survivors and 51 and 15 at the original ask; the no-copy combination stayed on 22 and 26 with 83 and 17 survivors and 45 and five at the ask. Both passed invariants. At 603’s new frontier only four of 43 qualified cohort goal holders believed its boss standing, and there was no call. The one-time copied beliefs are not a natural information mechanism or a campaign screen. Replacing the copy with a gate display of actually fallen bosses below its highest open hub gate, still with the hunting approach and unforced career offer, reached floors 23 and 28. It left 75 of 98 and nine of 23 selected people alive and 48 and nine at the original ask, against floors 22 and 26, 83 and 17 survivors, and 45 and five at the ask without the display. Both continuations passed invariants. A focused test passed for the gate observation, including closed gates and a boss still standing. The hunting label for exploration is diagnostic. On the fresh 20-floor check, seeds 601 and 603 cleared floor 20 on days 71 and 74 against day 84 on both controls; floors 15 to 20 averaged 62.5 against 67.2 and floors 10 to 15 averaged 42.3 against 43.7. They had 644 and 693 deaths against 1,807 and 1,625, below the 20-floor pro rata floor of about 800 under D249. Both passed invariants (`batches/d246-alert-gate-601-603`); the prescribed old-checkpoint hash was `eed106e9` against main’s `44e1a4bb`. This exact combination cannot meet the death floor for either seed, so it is rejected after two seeds: seed 605 was interrupted and the other five were not started. This is not an eight-seed pace result. Of the fatal solo exploration fights, one of 56 on 603 and none of 20 on 606 began at or above the 700-per-mille fatigue penalty threshold; median starting fatigue was 26 and 39.5, and none began with stress at 40 or more. Earlier fatigue recovery alone is therefore unlikely to explain most of this sample. In the same saved continuations, 21 of 98 on 603 and three of 23 on 606 appeared in a group Explore event, while 97 and 23 appeared in a solo Explore event; a person can appear in both. At day 140, 44 of the 46 idle or waiting, ungrouped cohort members on 603 and three of five on 606 shared a location with another idle or waiting, ungrouped player at least as high-level; this is not proof of visibility or acceptance. A ten-day experiment let lone explorers with a Discover goal invite company for their reachable frontier, and let followers value their own discovery on a shared field journey. On seed 603, 57 of the 98 target scouts and brokers survived and 19 met the original ask, against 40 and 10 in the saved control; the frontier stayed on floor 22. On 606 four of 23 survived and none met the original ask, against three and none; the frontier stayed on floor 26. The change generated 604 gathering intentions on 603 against none, but 30 group Explore events against 27; on 606 it generated 80 against none and 12 group Explore events against nine. All invariants passed. A replay of 603 matched the continuation: its 209 cohort party departures were all followers; their leaders were travelling for 77, preparing food for 57 and performing Treat actions for 23. A decision trace matched all 57 meal-time departures: 35 left when their private plan outweighed staying, 21 needed recovery, and one left to cook. This is the experimental continuation, not evidence that all parties leave for these reasons. The experiment is rejected at this diagnostic stage: the extra invitations did not materially increase shared exploration or move either frontier, and it was not screened at 20 floors. Rejected on four seeds at 35 floors to day 150 (floor 20 at 80.0, floors 20 to 30 at 130.6 with 151 for one standing, the highest floor 23.0): scouts holding Clear Boss at 700 (83.3, 134.9, 22.5), and brokers as well (88.8, 140.8, 21.5).
The bolder curve is not what spends the front: the old curve on the same four seeds gives floor 20 at 133.8, floors 20 to 30 at 143.7 and the highest floor 20.5 by day 150, with about 1,840 dead against 2,700 to 2,800. Its deaths buy the climb.
Rejected at 35 floors: the timid at 1 and the rest at 2 (`risk-levels-by-boldness` 1, 2, 2) brings floor 20 to 76.5 but floors 20 to 30 fall at 132.2 and the highest floor is 22.3.
Rejected: an organizer travels to the boss floor's muster town before calling, while still yielding to a reachable call. On the eight-seed 20-floor check floors 15 to 20 fall at 64.7 against 66.2, floors 10 to 15 at 42.1 against 42.9, with 1,664 dead against 1,618; all seeds clear floor 20. At 35 floors to day 150, seeds 603 and 606 average 126.0 for floors 20 to 30 against 131.5, inside the spread: 603 clears floor 25 instead of stopping at 22, but 606 stops at 25 instead of clearing it. A 35-floor screen reached over 16 GiB per worker; a sample identified chronicle expansion as a source. Reserve 24 GiB per worker and watch it.
On the saved seed 603 at day 140, 16 living people meet floor 22's ask: three frontliners, including the caller, and 13 scouts or brokers. Two qualified scouts stand at the open call but their careers do not offer Clear Boss; adding that goal to scouts was rejected above. Of 199 living hunters and frontliners with neither goal nor plan at the 18:00 snapshot, all received a daily review by the following midday, when 181 held goals and a plan and 18 again had neither. At the snapshot 238 frontliners are waiting: 116 have no plan, 67 hold a party-hunt plan, and 92 have no col (these counts overlap). Of the 116 without a plan, 105 have less than the five-col gate fare. In a one-day diagnostic from that snapshot, offering every frontliner Earn Col at priority 1,100 left only two of those 105 able to afford a gate, against none without the change. Sampling every two hours observed 12 holding Earn Col: existing goals occupy the three slots, so the probe does not establish what the goal could earn if adopted. This was not a campaign screen. At the same snapshot, giving five col in their views opens suitable training for 63 of the 105; none of those 63 can bind Hunt and Sell without it. On seed 606, five col opens training for 52 of 80 poor, planless waiting frontliners. Following those same day-140 survivors backward, at day 30 their median level was four on both seeds while the standing boss asked 11; 40 of 105 on 603 and 20 of 80 on 606 had no training route without five col, while 46 and 53 already had one. From days 30 to 40, 34 of those 46 and 40 of those 53 hunted, but only six on each seed gained a level. Hourly observations of these people during that interval recorded a party-hunt plan and Wait action in 3,122 of 11,040 samples on 603 and 3,138 of 12,720 on 606. Decision traces of the same groups recorded 296 of 866 and 303 of 879 party-hunt Wait turns with an invitation rejected as PartyFull; each person may appear repeatedly. These are observations of the selected survivors, not evidence that every wait or rejection was avoidable. Both traced controls reproduced their saved day-40 hashes and passed invariants. Replaying twelve early PartyFull failures from different people on each seed confirmed the same failures; every recipient was already waiting to join another party one minute before the failure, although the minute may include other changes. The sample is not a count of all failure causes, and both sampled replays matched the saved day-40 hashes. In a copied-view probe immediately after those failures, treating a still-visible pending recipient as already in its prospective party changed the next turn for two of seven comparable cases on 603 and eight of ten on 606; the other cases were no longer visible or pending, and both controls matched their hashes. A separate artificial ten-day continuation applied that same misrepresentation to every observation. Ten of the 46 selected people on 603 and ten of the 53 on 606 gained a level, against six on each saved control; 45 and 52 survived, against all 46 and 53. Total deaths were 492 against 479 and 535 against 584, and both frontiers stayed at floor 13 with a level-13 ask. Both continuations passed invariants. This is not a truthful controller contract or a campaign screen. A candidate instead exposes a distinct joining-party ID for visible people, avoids inviting them, and applies the shared invitation check to band gathering. Its prescribed old-checkpoint hash is `a924de72` against main's `44e1a4bb`. In the same ten-day continuations, 14 of 46 selected people on 603 and 11 of 53 on 606 gained a level, against six on each control; 45 and 52 survived against all on both controls. Total deaths were 459 against 479 and 572 against 584. Both stood on floor 13 at day 40; 606 had reached the level-14 boss instead of the level-13 boss. Both passed invariants. The candidate requires protocol version 50. Rejected after four seeds of the 20-floor, 100-day check: on seeds 601, 603, 605 and 606, floors 15 to 20 fell at a mean of 66.7 against 66.8, floors 10 to 15 at 41.6 against 43.2, the highest floor was 19.75 against 20, and 1,746 died against 1,632; three seeds cleared floor 20 against four. Seed 606 stood on floor 19 at day 100 against a day-78 floor-20 clear on main. All invariants passed (`batches/d246-pending-join-601-606`). The other four seeds were not run: main cleared floor 20 on all eight, so the candidate cannot match its clear count. Their hunts recorded no wins in 240 of 261 episodes on 603 and 244 of 271 on 606. Of episodes completed from 06:00 to 24:00, 231 of 239 on 603 and 232 of 242 on 606 had no wins; pools refill daily at midnight. The frequently used South Pasture and Hornet Cave each cap their daily refill at ten encounter groups. This is a cohort selected for surviving in poverty until day 140, and the timing alone does not establish the cause of each empty hunt. A ten-day saved-state intervention multiplied every nonzero encounter-pool capacity by ten from day 30, leaving refill rates, current pools and agent knowledge unchanged. Of the 46 and 53 who had an open training route at day 30, 17 and 21 gained a level against six on each unchanged control, while 39 and 42 survived against all 46 and 53. Total deaths by day 40 rose from 479 to 1,002 and from 584 to 1,093; both seeds remained on floor 13, though 606 had moved to the level-14 boss instead of the level-13 boss. Both controls reproduced their saved day-40 hashes and both interventions passed invariants. This was a two-seed intervention, not a campaign screen. A second artificial intervention spread each ground's existing maximum daily refill over 24 hours after the next midnight; how much entered a pool could still differ when it was full. By day 40, 12 of the 46 on 603 and four of the 53 on 606 had gained a level, against six on each control; all survived in both forms. Total deaths were 469 against 479 and 595 against 584, and both frontiers remained at floor 13 with the same level-13 ask. Hourly-split controls matched their saved day-40 hashes, and both interventions passed invariants. The mixed two-seed result is not a campaign screen; changing the documented daily refill cadence remains a pacing contract change. Of the zero-win episodes involving the open-route groups, 89 on 603 and 81 on 606 cited an upgrade-material hunt by the leader; 49 and 38 were additional zero-win attempts by the same leader at the same place on the same day. Instrumented continuations matched the saved day-40 hashes: ten selected material hunts on each seed were full, uneventful hunts with no wins, damage, remedies, col, XP, loot or learning. An experimental agent change scoped source exhaustion to the goal whose own hunt just finished, and added that condition to the upgrade goal. In ten-day saved-state continuations using the compiled candidate goal without forcing slots, zero-win material episodes involving the groups fell to 35 and 37; eight people gained a level on each seed against six on each control. All 46 survived on 603 and 50 of 53 on 606, against all on both controls; total deaths were 471 against 479 and 550 against 584, and both frontiers remained at floor 13 with a level-13 ask. Both continuations passed invariants. This is a two-seed diagnostic, not a campaign screen. The prescribed old-checkpoint build check for that candidate returned main's hash, so it did not qualify. A second, engine-only experiment avoided the current upgrade-material source for the next choice after the person's own fully uneventful hunt, while preserving other material searches and retrying after another episode. Its prescribed identity hash was `6b424c5b` against main's `44e1a4bb`. In the same two saved continuations, zero-win material episodes involving the groups fell from 89 to 62 and from 81 to 77; seven and eight gained a level against six on each control, and all survived. Total deaths were 472 against 479 and 597 against 584. Both stood on floor 13 at day 40; on 606 the experiment had reached the level-14 boss instead of the level-13 boss. Both passed invariants. On the 20-floor, 100-day check seed 601 stood at floor 19, against a day-84 floor-20 clear on the baseline; the mean clear day for floors 15 to 20 was 71.8 against 65.7, counting a standing floor as 100, and for floors 10 to 15 was 45.2 against 42.7, and 1,983 died against 1,807. Invariants passed (`batches/d246-material-last-601`). The change is rejected after this one seed: with the baseline clearing floor 20 on all eight, it cannot meet the full check without a worse clear count. The other seven seeds were not completed. In one-day diagnostics that add Earn Col at 1,100 and force only the upgrade-weapon goal to be abandoned, 49 of the 105 on 603 and 42 of the 80 on 606 hold at least five col at the end, against none on either unchanged control; 51 and 42 respectively sell facts, and one dies in each intervention against none in its control. The forced abandonment is an intervention, not the proposed behavior. Rejected on the eight-seed, 20-floor, 100-day check: adding Earn Col at 1,100 to the frontliner career without displacing held goals gives floors 15 to 20 at 70.8 against 66.2, floors 10 to 15 at 44.5 against 42.9, highest floor 19.75 against 20, and 1,733 dead against 1,618; six seeds clear floor 20 against eight. All screen invariants passed. Over ten days, the forced-slot intervention leaves 103 of the 105 on 603 alive, 65 with fare and one at level 14, against 100 alive, 21 with fare and none at level 10 in a control that offers Earn Col but does not free a slot. On 606 it leaves 76 of the 80 alive, 50 with fare and one at level 12, against 80 alive, 20 with fare and one at level 10. No other survivor in either intervention reaches level 10. A narrower experimental boss-training method made Earn Col a subgoal only while the fighter lacked a gate fare and known reachable training: in a one-day saved-state probe 29 of the 105 on 603 and 16 of the 80 on 606 held fare, against none in unchanged controls. Its exploratory eight-seed 20-floor run gives floors 15 to 20 at 66.0 against 66.2, floors 10 to 15 at 42.7 against 42.9, highest floor 19.875 against 20 and 1,644 dead against 1,618; seven seeds clear floor 20 against eight, all invariants pass, and the change is rejected. Its old-checkpoint build-identity hash matched main because that checkpoint lacks the new consideration; the saved-state probe exercised it, but the prescribed identity check did not. Earning the fare helps individual fighters move, but neither approach has shown a gain for the climb.
Before it (six seeds 601, 603, 605 to 608, `--screen --players 10000 --floors 20 --day-cap 100`), judged now by the
mean clear day of floors 15 to 20 (100 where a floor stands) and the highest floor: 79.7, floor 19.2, 1,071 dead,
with floors 10 to 15 at 47.8; seeds 605 and 606 clear floor 20 on day 92. Kept as `batches/d246-answer-20f`.
Before the ready-for-a-call weighing: 84.8, 18.0, 1,092 (`batches/d246-persist-20f`; fresh seeds 609 to 614 gave
85.2, 18.2, 1,110). Main before it (44d313d15): 56.5, 17.2, 1,060, in `batches/d246-main2-20f`, with a saved
100-day run of seed 603 in `batches/d246-main2-20f-saved`. The figures first given here (57.2, 17.0, 1,046) came
from a working tree that was not committed: main does not reproduce them, and their saved run does not replay.
Floors past 10 take about 6 days each against the 5 floor 20 by day 90 needs, most of it between a field boss's fall
and the floor boss's: on seed 603 floor 17 the field boss fell on day 79, seven people met the ask on day 82, 17 calls
went out with about one signer each, and the boss fell on day 87; 393,292 of 393,849 sign-up candidates were refused
as unknown-meeting, since a call is read only where its company meets.
Rejected on six seeds: `exp/comrade-call` (a caller tells the call to those they brought a boss down with, wherever
they are): mean clear day 57.9, highest floor 17.3, 1,067 dead; and `exp/signer-passes-call` (a signer passes a call
to friends): 56.6, 17.2, 1,046; and `exp/yield-call` (a caller nobody has signed gives up their call for an earlier
one they can reach in time): 57.9, 17.0, 1,059. `exp/fall-news` (telling friends elsewhere of a fall) changes nothing on main: every
seed ends on main's hash, since its teller must have seen the fall and no witness ever acts on it.
Rejected: `exp/caller-counts` (the caller counts in the roster a joiner sees, which D115 leaves out): 54.3, 17.2,
1,093 against main's 56.5, but on the kept baseline below 49.4, 17.2, 1,120 against 49.8, 18.0, 1,092.
Kept: front qualifiers let go of the boss goal after three failed musters or blocked waits and went levelling; with
`abandon-after-failures 10` on `clear-boss` every seed cleared floors 10 to 15 4.5 to 9.7 days sooner.
Kept: joining a raid lost to levelling or gear at the front (seed 603's floor 16: 4,267 of 7,187 weighings of the
boss goal went elsewhere while 34 calls gathered one muster); a person at the boss's level ask now gives joining a
reachable call 600 more (`ready-for-a-call`). On fresh seeds 609 to 614 it repeats the gain on floors 10 to 15 (48.0
against 50.1) but not past them (84.9, 17.8, 1,121 against 85.2, 18.2, 1,110); over all twelve seeds floors 15 to 20
are 2.7 days sooner and the highest floor 0.4 higher, short of the bar, kept as no measure worsens.
Reverted: smaller Branch Ape packs on floor 8, kept for 1,041 dead against 1,096 with the climb unchanged, which D249
does not keep a change for. A doctrine's `retreat-below` changes nothing while the policy curves in `tuning.kdl`
set each person's retreat by boldness (`exp/flee-400` ended on main's figures).
Rejected: `exp/flee-curve`, the boldest leaving a fight below 30 percent rather than 15 (and drinking below 35): on
ten seeds floors 15 to 20 at 77.3 against 78.6, floors 10 to 15 at 46.2 against 46.6, the highest floor 18.9 against
18.7, short of the bar; seeds 609 and 612 cleared floor 20 on days 91 and 100.
A front change is screened from main's saved day 55 (`batches/d246-main3-saved` and `-603-saved`, metrics kept by
`time-from RUN 55 45`, which names each floor that falls); main from there reproduces its clear days and final hash.
Seed 603's floor 17 waited twelve days with 23 calls and one muster: its few people at level 19 were spread over
two towns, and a call is read only where it gathers. Rejected: `exp/hub-muster` (calls gather at the floor's hub):
on seed 603 floors 18 to 20 slow by 19 days or stand, since only those at the hub can call. Rejected:
`exp/floor-board` (a call is read in every town of its floor): floors 15 to 20 at 77.2 against 78.0, the highest
floor 19.1 against 19.1, floor 20 on three seeds against four; seeds 601 and 603 gain six days, 607 and 610 lose
floors. Rejected: `exp/ask-minus-1` (floors 15 to 20 ask one level less): floors 15 to 20 at 80.1 against 78.0,
the highest floor 18.3 against 19.1, floor 20 on two seeds against four; 601 and 610 gain eight and two days, 603
and 608 stop at floor 17.
Tuning is screened the same way with `time-from RUN 55 45 --tuning DIR`. Training goes only where the worst common
meeting is within a person's level and tolerance, so floor 20's fields (22 to 23) open only at about its ask.
Rejected: `exp/tolerance` (boldness 300 to 699 bears one level): floors 15 to 20 at 78.1 against 78.0, the highest
floor 19.3 against 19.1, floor 20 on four seeds against four. Rejected: `exp/tolerance-2` (everyone bears one level,
the boldest two): 77.4, 19.4, four seeds; inside the seeds' spread of ten days either way.
Rejected: `exp/xp-350` (`encounter-xp` 350): on eight seeds floors 10 to 15 at 45.1 against 46.6 but floors 15 to 20
at 78.2 against 78.3 and the highest floor 18.4 against 18.6. Floor 19's boss is the wall at both: where it stands
at day 100, 20 to 38 calls went out against it and none mustered, with people of level 23 living on the floor.
From day 30 about 13 die a day, which over two years is about 9,500 where the ascent allows 4,000.
Kept: `encounter-xp` 300. Over twelve seeds floors 15 to 20 fall 3.3 days sooner (79.0 against 82.3) and floor 20
by day 96 on three of six; 1,164 die against 1,096 and the highest floor holds at 18.6. Floor 20 asks level 23, and on seed 603 on day 98 two people met it.
Rejected: twenty failures (47.9, 18.0, 1,131 against 49.8, 18.0, 1,092); seed 608 cleared floor 20 on day 93. Floors 10
to 15 now fall about every five days; floors 16 to 19 take 6 to 21 days each.
Reach is not what holds a boss up: on seed 603 from day 81 to 86 only 2 to 6 people on floor 17 met its ask, none of
them free and most injured, and about 60 people lived on floors 15 to 19 at day 100 against 1,700 on 11 to 14.
Next slice: party waits and healing time at the front.

Two overflows turned up at 120 days once the climb was fast: a person's fame passed 2^32 (fame and guild prestige
are now 64-bit, the wire still carrying a guild's prestige as 32-bit) and a single holder's name of one person did
too, from a pair of vain rivals who dueled about 5,000 times in 60 days (D244: an agreed duel settles the quarrel).

Rejected against D241 to D243 on the eight seeds: leaving bed with a severity-2 wound (deaths 434 to 1,213), the
same with a level of wound caution (838), a sprain made a light wound (pace on the curve, deaths 253 to 707),
sharing trap facts freely (434 to 419, a sixth slower to run), a follower valuing a company hunt that trains them,
a follower keeping a party as firmly as their sociability, more pay for kills one and two levels down, no raid call
or answer from someone kept to bed past the rally (half the raids formed), a caller taking an absent applicant at
their word (no change), and timid people choosing to gather a party (no more company fights). Whether parties work
is read from the share of fights fought in company (one in four), not from departures.

D245 then made floor 8's hub one to three apes at a time, which at 60 days cut its toll by a third (925 to 604
on eight seeds) and deaths from a median of 370 to 327 with every floor falling on the same day. Reading a place
by the worst fifth of its meetings rather than a tenth was rejected (a day or two sooner, deaths 370 to 409).

A first look at twenty floors (seeds 601 and 603, 10,000 people, 150 days, D245): seed 601 clears floor 19 on day
139 and seed 603 floor 14 on day 100, then stalls on floor 15; floors 11 to 19 take about 8 days each against 3 to 5.
Deaths are the larger gap: 1,862 and 1,704 by day 150, and from day 80 they hold at about 18 a day, which over two
years is about 9,000 where the ascent allows 4,000. Floors 11 and up cost under 50 each; the dead are the middle of
the population hunting floors 6 to 10 at their own level long after the front has gone on (Bridge Grove 445, Canopy
Road 380, Black Moor 344, Mason Vault 304, Hound Fields 283, Bamboo Hills 245). A twenty-floor screen of two seeds
runs in about 32 minutes at 26 GiB on two workers.

On seed 601 to day 66, the dead after day 50 were mostly explorers (84 of 247 exploring the frontier, 39 scouting
for a boss, 16 exploring known ground) and some 40 to alarm wires; hunters for training or col were few. Rejected
against D245 on the eight seeds: the timid keeping a level in hand (risk tolerance -1 under boldness 300; one seed
never cleared floor 3) and unknown ground judged by the worst held of its floor (deaths 327 to 296 but floors 5 to
8 two to four days later and floor 9 on 2 of 8 seeds against 7).

Of those dead after day 50, 156 of 255 carried only the practice weapon they started with: a weapon was bought only
as a plan for levelling or a boss. D247 has a clearly better weapon of one's own kind bought in passing, as armor is,
which at 60 days took deaths from a median of 346 to 273 and days 40 to 60 from 1,828 to 1,399 with every floor up
to two days sooner; plans to buy gear for exploring and for hunting were tried first and changed almost nothing.
On the way a scheduler bug turned up: an agreed outing roused a party leader whose shared wait was ending that very
minute, stranding the followers in a wait that had already ended (fixed: a wait that ends now is left to its own
waking).

Step 2 of D246 with D247 and D248 (seeds 601 and 603, twenty floors, 150 days): seed 601 clears floor 19 on day
149 and seed 603 floor 17 on day 131 (floor 10 on day 61 on both), with 1,353 and 1,388 dead against 1,862 and 1,704
before; from day 80 deaths run about 12 a day against 18. The gate (floor 20 by about day 90, at most about 6 deaths a
day) is not met: floors 11 to 19 take 7 to 19 days each, and floors 8 to 10 still cost about 270 to 310 each. On the
way two more overflows of the same kind turned up and were fixed: a guild's deed totals (now 64-bit) and the duel
loop behind them (D248).

Rejected against D248, after the move to a new host, where main reproduces step 2 exactly and the ten-floor
screen within a death (median 286 dead against 285): scouting a boss room by risk alone, without the raid-level gate. On
the ten-floor screen it took median deaths to 292 and the mean from 283 to 300, worse on six of eight seeds. At
twenty floors it brought floors 13 to 18 of seed 601 8 to 11 days sooner but with 1,412 dead against 1,353, while
seed 603 cleared floor 18 on day 147 but took floors 11 to 17 1 to 6 days later.

Rejected against D248 too: holding Clear Boss through six failed steps instead of three. The ten-floor screen
cleared floor 9 a median 3.5 days sooner and floor 10 on five seeds against none, at about the same dead per floor
but a median of 316.5 dead against 286. At twenty floors seed 601 took floors 11 to 19 6 to 16 days sooner, with
1,409 dead against 1,353, but seed 603 never cleared floor 15: by day 120 its field boss, asking one person of
level 16, had been attacked 107 times and fled every time, with 45 people of that level on the floor (main cleared
it on day 109). Main's seed 601 stalled the same way on floor 13 (49 attempts, mostly fled). Next come a company
that flees a boss going on attacking it instead of training, floors 11 to 20, which take two to four times D207's
days, and the dead on floors 8 to 10.

Kept: a boss that turned a company back is held to ask one level more than the strongest of it (`boss-turned-back`).
Field-boss attempts fell from 49 to 1 on seed 601's floor 13 and from 8 to 1 on floor 18; the ten-floor screen
cleared every floor on the same days (median dead 294 against 286), and at twenty floors seed 603 cleared floor 18
on day 140 against floor 17 on day 131, while seed 601's floors moved 6 days either way.

On floors 11 to 19 a floor boss falls on its first attack; the days go before it. On seed 601's floor 14 the
field boss fell on day 93, a scout reached the last labyrinth level on day 95, the first raid was called on day 97
and the boss fell on day 102. Between the first call and the first attack lie 1 to 8 days and 6 to 41 calls;
of 153 raids that mustered on seed 601 only 43 reached a boss room, and raiders leave a formed raid in the minute
they choose to go on with it (16 of 23 departures on days 93 to 102). Keeping a formed raid over another signup
for the same boss alone raised calls and musters (seed 601's floor 11: 67 and 23 against 41 and 12) but each floor
still saw one attack, and floors 9 to 13 fell 2 to 6 days later on both seeds. Kept with it: a raider whose next
step is the raid's waits out its leader's errands, though not a leader gone hunting or exploring, and eats in
passing rather than leaving to cook. Floor 14 fell on day 95 against 102 on seed 601 and 94 against 99 on seed 603,
floors 9 to 14 on 4 to 23 calls against 7 to 41, with the dead through day 100 at 795 and 767 against about 776
and 753. The ten-floor screen's median clear days for floors 4 to 9 came 1 to 3 days sooner, floor 10 fell within 60 days on five seeds
against none, with median dead 290 against 294.

A floor now takes 7 to 8 days. On floor 14 the labyrinth takes 3 of them: a lone scout learns about one level a
day, because a pit's sprain puts them in bed for about 28 hours. Rejected: more caution entering a dungeon alone
or with one companion. Floor 8 fell on days 56 and 54 against 46 and 47, and floor 12 on days 94 and 91 against
80 and 79. Rejected: a boss scout taking a company of three into a labyrinth level they have not learned whenever
anyone is at hand. Floors 8 to 12 fell 4 to 8 days later on both seeds, and the dead through day 100 were 704 and
696 against 795 and 767, on fewer floors.
Kept: a raider pledged to a formed raid no longer leaves it to buy armor or a weapon for its boss (seed 601's
floor 14 lost two mustered raids of four that way on day 94). Floors 9 to 14 fell 3 to 7 days sooner on both seeds,
floor 15 on day 98 on both, with the dead through day 100 at 871 and 776 against 795 and 767, the rise mostly on
floor 15. The ten-floor screen's median clear days for floors 3 to 9 came 0.5 to 2.5 days sooner, floor 10 fell
within 60 days on seven seeds against six, and median dead was 265.5 against 289.5.
Now a mustered raid takes its boss at the first attempt, but on floors 8 to 15 of seed 601 only 14 of 73 calls
mustered: 50 musters of 142 had too few signed, 13 too few present, and 98 of 542 signers were busy at their
muster. Rejected: a raider standing at a muster that has begun no longer weighs another plan against it (floor 14's
first caller went party hunting at his own muster). Seed 603's floor 8 fell on day 53 against 44 and its floor 13
on day 93 against 80, with seed 601 within 2 days of main; raids mustered more often (55 against 34) and took two
attempts where one had done.
Rejected: a caller short of the boss's raid minimum takes on an applicant it would refuse for a weak pitch.
Seed 601 matched main floor for floor; seed 603 fell behind from floor 4, cleared floor 14 on day 92 against 90 and
not floor 15 against day 98, with 810 dead against 776. Its floor 8 mustered 21 of 41 calls against 3 of 19 but took 5
attempts: a raid filled with ill-suited hands loses.
Kept: a raider buys the way to the room of the boss they stand before, which they had refused at its own price and then
scouted for days (seed 601's floor 12 waited 4 days from its field boss to the first call). Seed 601 cleared floor 15 on
day 95 against 98 with 833 dead against 871; seed 603 cleared it on day 99 against 98, gaining on floors 3 to 9 and
losing on 10 to 13, with 762 dead against 776. The ten-floor screen cleared floor 10 on eight seeds against seven.
Kept: a lone scout in a boss labyrinth takes one level of caution and none with any companion, against two and one
(seed 603's floor 13 scout went alone with two). Seed 601 cleared floor 16 on day 94 against floor 15 on day 95, with
931 dead against 833; seed 603 cleared floor 16 on day 98 against floor 15 on day 99, with 853 dead against 762. The
ten-floor screen cleared floor 10 on every seed sooner, median day 52.5 against 57, with median 268 dead against 263.
Rejected: a caller leaves an applicant they cannot see unanswered instead of refusing them (seed 603's floor 13
caller, away in town, refused a sign-up scored 2944 and the applicant called a rival raid). Seed 601 cleared floor 16
on day 99 against 94 and seed 603 on day 96 against 98, both behind from floor 3: a held sign-up keeps the applicant
waiting on a caller who may not come back.
Rejected: a mending serious injury no longer sends anyone to bed (boss-room scouts spent 12 to 24 hours abed between
hour-long forays, and floors from 9 on waited 3 to 4 days from the field boss to the first call). Floor 8 fell on days
26 and 32 against 38, but the climb outran levelling: both seeds stalled at floor 10, whose best stood at level 12 to
13, with about 1,430 dead against 890.
Kept: a scout of the way to the boss goes on with a mending serious injury while everyone else still rests until it
mends. The ten-floor screen cleared floor 10 on every seed 6 to 12 days sooner, median day 44 against 52.5, with median
272 dead against 268. Seed 601 cleared floor 17 on day 98 against floor 16 on day 94 with 1,028 dead against 931; seed
603 cleared floor 14 on day 86 against 83 and not floor 15, whose field boss 22 raids of one or two fled.
Kept: a raid caller tells the call to every friend elsewhere, not only friends in their band or guild (seed 603's floor
14 waited 10 days with 13 people at its level ask and calls short of three signers). Seed 601 cleared floor 17 on day
88 against 98 with 1,020 dead against 1,028; seed 603 cleared floor 16 on day 91 against floor 14 on day 86, with 945
dead against 894. The ten-floor screen held: floor 10 on every seed, median day 43 against 43.5.
Rejected: someone signed to a call passes it on to their own friends. Seed 601 cleared floor 16 on day 92 against 82
and not floor 17 against 88; seed 603 cleared floor 15 on day 78 against 80 and not floor 16 against 91. The simulation
ran about a tenth slower.
Rejected: a caller nobody has signed to gives up their call for a known call on the same boss that starts sooner.
Seed 603 cleared floor 16 on day 87 against 91, but seed 601 cleared floor 14 on day 86 against 76 and nothing after,
against floor 17 on day 88.
Kept: a boss attempt interrupted, or whose sole holder died, before its fight settled no longer leaves the boss engaged
for good. Seed 601 with friends told of falls lost floor 3 that way on day 8; on main's seeds nothing changes, floor 17
on day 88 and floor 16 on day 91.
Rejected: someone who saw the furthest fall they know of tells it to each friend elsewhere (on seed 603 people knew
about half the falls, and 4,648 calls were refused for a fallen boss). Seed 601 cleared floor 17 on day 92 against 88;
seed 603 cleared floor 16 on day 91 as main, most floors between a day or two later.
Rejected: a party invitation lapses after an hour, not the six an episode may run (the three who felled floor 16 on seed
603 spent about a third of days 80 to 90 waiting, much of it on unanswered invitations). Kept invitations fell from
about 185,000 to 30,000 a seed; seed 601 cleared floor 15 on day 93 and seed 603 floor 14 on day 92.
Rejected: a follower out for levels stays with a party bound for ground that trains them as well as their own. Party
departures hardly moved (13,526 against 13,836 on seed 601); seed 601 cleared floor 17 on day 93 against 88 and seed 603
floor 15 on day 89 and not floor 16.
Rejected: a raid caller tells the call to those they brought a boss down with, wherever they are (on seed 603 floor
16 had four people at its ask and fourteen calls short of signers). Seed 601 cleared floor 14 on day 76 and nothing
after; seed 603 cleared floor 16 on day 100 against 91.

Main's spread at twenty floors (100 days): seeds 601, 603 and 605 to 608 clear floor 15 on days 82, 80, 86, 99, 91
and 82 (mean 86.7) and reach floor 17, 16, 16, 15, 16 and 17, with 931 to 1,020 dead. Seed 601 is the best of six,
and most two-seed rejections above fell inside this spread. From here a twenty-floor check runs all six seeds, three
at a time, and is judged on the mean clear day of floors 10 to 15 and the highest floor reached, against this baseline.
Rejected on six seeds: a boss is tried a level under its own ask until it has turned someone back (every floor boss
fell at its first attempt, often to three people). The mean clear day of floors 10 to 15 went from 61.7 to 84.2 and
the highest floor from 16.2 to 12.3; seed 601 stopped at floor 9.
Rejected on six seeds: a kill pays a quarter more experience (`encounter-xp` 250), alone and with fighting skill
learned a third faster (`combat-skill-gain` 8). With both, the mean clear day of floors 10 to 15 went from 61.7 to 58.6
and seeds 603 and 607 reached floor 18, but on seeds 601 and 606 the floor-15 field boss, the Gorse Weaver, turned
back 50 and 48 attempts (one each on main), mostly by one person of level 17 or 18 coming back a level stronger, and
neither got past floor 15; the highest floor stayed at 16.0. Experience alone stalled seed 603 the same way on floor 13.
Kept: a raid that wins its fight finishes a boss still in the room. Those stalls were one bug: a boss crippled in every
part it acts through outlived the fight the raid won, the world recorded a retreat, and each later attempt ended at its
first tick. Main's six seeds are unchanged by it.
Kept on six seeds: with that fixed, a kill pays a quarter more experience (`encounter-xp` 250) and fighting skill is
learned a third faster (`combat-skill-gain` 8). The mean clear day of floors 10 to 15 went from 61.7 to 57.2 and the
highest floor from 16.2 to 17.0, every seed as fast or faster; floor 15 fell on days 80, 70, 71, 72, 75 and 78 (mean
74.3 against 86.7), and 989 to 1,104 died against 931 to 1,020. This is main's new baseline.

## Now: a fast simulation

**Active beside tuning** under [D253](DECISIONS.md#d253--make-one-seed-faster-while-tuning-continues)
and [D254](DECISIONS.md#d254--run-targeted-experiments-in-parallel). Give this lane a bounded share of
the same host budget. Prioritize structured, validated short continuations and measured simulation or
metric-extraction costs that shorten the next wave; do not build another orchestration framework.
Hash-preserving changes land on focused correctness and paired timing evidence. A change that alters
behavior follows D206 and the active balance funnel. Neither tuning nor throughput waits for the other.

**Historical speed plan, 2026-11-03 ([D227](DECISIONS.md#d227--trade-memory-for-simulation-speed)).** The serial
simulation itself must get faster, and memory may now be spent to buy it. The parallel barrier mode is
parked ([D226](DECISIONS.md#d226--close-the-streaming-world-campaign-on-the-serial-path)), so the
serial cost of a player-day is the lever. Today it is about 1.44 ms at 10,000 people over 100 floors,
flat after the first month, so two years would take about 3 hours. The target is under an hour,
about 0.45 ms, a 3.2× cut. In order:

1. **Measure the long run.** Done 2026-11-03: serial 10,000 people over 100 floors for 180 days
   (seed 69, `world --no-history`, final hash `dfde4a1fbcd7eb56`) took 2,601 s of wall time and 2,608 s
   of CPU, 1.44 ms a player-day.
   - **Cost:** about 1.3 ms a player-day over the first 30 days, then flat at 1.36 to 1.51 ms from day
     30 to day 180.
   - **Memory:** resident size climbs to about 4 GiB by day 90 and stays there. The run peaked at
     5.9 GB while saving.
   - **Two years** at this cost is about 3 hours on one core, and memory is not the limit.
   - **Pace:** floors 1 to 9 fell on days 9, 19, 28, 38, 51, 58, 78, 86 and 114. Floor 10 still
     stood at day 180, where the canon pace needs about floor 45.
2. **Profile a late day at 10,000 people.** Done 2026-11-03. `worldlab time-from RUN DAY DAYS`
   restores a saved run's day checkpoint under any build and times the days after it, so a change is
   timed and its final hash compared from the same late-game state. Days 150 to 156 of the seed-69
   180-day run spend 84 percent of the simulation deciding. Of the simulation:
   - **The mind's scans of the pack** (crafting shortfalls, ingredients, fuel, materials, cooking and
     larder candidates): about 20 percent.
   - **The subjective view:** 16 percent.
   - **Water and bait:** 11 percent. One pack-wide scan alone was 7.7 percent.
   - **Routes:** about 10 percent (route search, risk, known places).
   - **A perceived person's nerve:** 4 percent.
   - **Hashing and invariant checks** run only when replaying.
3. **Spend memory for speed**, up to three quarters of the host's memory, sized when the run starts.
   Every slice is exact: its final hash from `time-from` equals the build before it. In order:
   - **Pack indexes,** built once at load. Every question a decision asks of the hundred-floor pack is
     answered by an index keyed by item, place, skill or floor instead of a scan. The pack, not the
     floors, is what makes a hundred-floor run cost four times a ten-floor one. The first index, the
     waters that take each bait, saves 10 percent of a late day.
   - **Per-person state carried through its writes** instead of recomputed for each decision: the
     places and waters a person knows, what they hold toward each recipe, their nerve level.
   - **A decision's own memo:** a question asked many times in one deliberation is answered once.
   - **The view:** reuse what one minute's views at a place share.

   Status, 2026-11-03.
   - **Exact slices** (pack indexes for bait, waters, game, quests, errands and a floor's field levels;
     deliberation memos; the daily bounty board read once) take a late day from 27.5 to about 24 s of
     simulation. A second 180-day run repeats final hash `dfde4a1fbcd7eb56` in 2,428 s, against 2,601 s.
   - **Exact cuts are now at the noise floor**, as D217 found. The profile is flat, and no leaf passes
     3 percent.
   - **Speculative parallel decisions don't work.** Decisions computed on the minute's starting state
     almost never match: a person decides right after their own episode ends, which has just changed them.
   - **A saved run costs about 14 percent more than the simulation alone,** on a quiet host: daily
     checkpoints and their invariant check.
   - **What still decides in full** on day 150, of about 66,000 decision points: settled 17,908; in the
     field 17,978 (travel hops 10,382, hunts 3,683); the periodic full decision 9,000; party or raid
     6,547; above the floor's fields 5,638; too short a stretch 5,181; unread messages 2,753.
     [SCALING](SCALING.md#order-of-work) found layers over hops or hunts alone bounded near a fifth of
     decision cost, so the under-an-hour target needs D217's next form: a town's day settled together,
     its promises among its people included.
4. **The former pace deferral is superseded by D228/D253/D254.** Tuning and throughput now proceed
   together. The historical run showed why: clearing floor 100 by day 760 needed
   the structural balance lever Stage C stopped at. The 180-day run clears 9 floors where the pace
   needs about 45.

Resumed 2026-11-01 ([D224](DECISIONS.md#d224--park-the-mvp-and-pause-stage-c)); Stage C balance is
paused behind it. [D206](DECISIONS.md#d206--make-the-simulation-fast-and-freeze-the-clients) made the simulation's
speed and memory the only priority, first so the balance loop turns over in minutes, then step by step
toward 10,000 players over 100 floors; [D218](DECISIONS.md#d218--put-the-battle-expansion-ahead-of-the-speed-work) paused it. The SDK in `packages/sdk/` and the
history page (`crates/worldlab/src/report/`) are frozen until the 10,000-player,
100-floor world is worked out, except that the SDK's generated protocol types follow the Rust protocol
when the Tolbana scene contracts change. The former browser prototype in `game/` was retired by D223
and removed at M8; [BROWSER-PROTOTYPE](BROWSER-PROTOTYPE.md) keeps the history.

The unit of the balance loop is one stage B seed: 500 people, five floors, up to 90 days (the figures here were measured at 60). On 2026-10-26 it
screens (`batch --screen`, metrics only, nothing saved) in about 58 s of CPU and 0.9 GiB; sixteen seeds
on sixteen workers take 96 s and 8.5 GiB, eight on eight 80 s. A full batch worker with replay remains
the confirmation ([PERF](PERF.md#where-a-batch-workers-memory-goes)).

1. **Make the balance loop fast.** Done when that seed screens in under 30 s with `--screen` and a
   worker peaks under 1 GiB, so a sixteen-seed screen runs in a few minutes on this host. Profile it by
   phase first. The candidates are the evaluation (metrics and replay are two thirds of a full worker,
   and each rebuilds the whole history), the chronicle held in memory, the size of an event, and the
   per-person cost of view, decision, apply and event recording.
   Status, 2026-10-26: a worker peaks at 0.9 GiB and sixteen seeds screen in 96 s, so the loop's purpose
   is met; one seed alone still takes about 57 s of CPU. What is left is the per-person decision and
   social cost, which [SCALING](SCALING.md#order-of-work) step 4a proposes to take in layers.
2. **Remove what grows faster than the world.** Done when the cost of a player-day is flat from 1,000 to
   10,000 players (2.3 and 6.1 ms today) and a run's resident size stops growing with its length.
   [SCALING](SCALING.md) records the measured limits and the order of work.
   Status, 2026-10-27, `main` green (`make check`, `make determinism`, `cargo test -p a2-sim --lib` pass). A screen's
   resident size no longer grows with its length ([D211](DECISIONS.md#d211--screen-a-long-run-with-a-window-of-its-chronicle),
   [D212](DECISIONS.md#d212--keep-a-week-of-the-halls-services-apart-and-let-a-window-be-two-days)), and the cost of a
   player-day is flat from 1,000 to 10,000 people as this step words it (1.88 ms at 1,000 and 1.91 at 10,000 before the
   work below; 10 floors, 60 days, `--chronicle-window 2`, seed 3). Since then the views stopped reading the crowd for the
   wanted board, local care, counters and accusations, and a theft's witnesses are drawn from it
   ([D216](DECISIONS.md#d216--a-theft-is-seen-by-a-company-drawn-from-the-crowd-and-luck-by-the-lucky-ones-company)):
   each change timed side by side with the build before it, together about a fifth less CPU at 10,000 people, now
   1.64 ms a player-day with the host busy, and a peak of 2.95 GB (0.3 MB a person). D216 also removed a quarter of
   the deaths of a 10,000-person run, which came from the crowd's size multiplying witnesses.
   The owner chose D214's coarse layer and delegated such choices ([D215](DECISIONS.md#d215--the-owner-takes-the-coarse-layer-and-delegates-fidelity-to-scaling)).
   Its first form, journeys walked without a decision, was screened and not kept ([SCALING](SCALING.md#order-of-work) 4a):
   travel is half of all decisions at 10,000 people, but they are not multi-hop plan journeys, and skipping the
   reassessment at each hop killed people. The review now scores a method only while it could still win, and a
   witness rereads their impressions only for an incident some clause could count: each exact, each about 2.5 percent
   at 2,000 people. Weighing a held plan against the others less often was screened and not kept (deaths rose and
   it saved nothing). The nerve of each perceived person (3.5 percent) is memory reads of four lists a person, not
   arithmetic, so only a level carried through every write of stress, conditions, lifestyle, ways and traits would
   remove it. A coarse layer over the hunt-and-sell loop cannot pay ([SCALING](SCALING.md#order-of-work) 4a): hunting
   is about a fifth of a run and most of its decisions carry acts.
   Next slice: the coarse layer as [D217](DECISIONS.md#d217--the-coarse-layer-settles-a-towns-day-together-not-one-persons)
   shapes it. Its per-person form is kept, on the front floor too for careers that do not fight there: at 10,000 people
   a player-day falls from 1.21 to 0.68 ms (10 floors, 20 days, seed 3) and sixteen paired 500-person seeds hold
   deaths, clear days and careers. What remains toward 0.45 is
   settling a hunting trip, its hunts and its return, by measured outcomes, and a town's promises among its people.
   Status, 2026-10-30: the hundred floor trees make the pack, not the floors, the cost. A 10,000-person
   20-day run costs 113.6 s of CPU and 1.49 T instructions over ten floors' content and 395 s and 6.05 T
   over the hundred floors' content, while the same content over ten and a hundred built floors makes the
   same decisions, deaths and clears. A run now builds only the floors it asks for, which keeps the
   balance loop at its ten-floor figure (500 people over five floors, 60 days, about 35 to 45 s of CPU a
   seed). In the built pack the routes, the ways at a place, the places a person knows and the cooking
   tables are indexed or read sparsely. A fresh profile with those in place is the next measurement
   before the hunting trip and the town's promises are cut.
   Status, 2026-11-01 (10,000 people, 20 days, seed 3, instrumented build): the profile that opened the day
   put view at 19.4 percent of the simulation, decision 18.7, event 16.5, apply 10.3, review 8.8, offers
   3.5, fight 1.1, day start 3.8 and other 17.4, with 89 allocation requests a view. The hottest leaf was
   the Tolbana MVP's scene settling, which ran in every world; scene state is now gated on the interactive
   release profile, the same instrumented run falls from 175.9 to 143.0 s with `other` at 7.7 percent, and
   its release CPU falls from 180.3 to 158.0 s (two interleaved pairs, 180.3/179.7 against 158.0/155.6) with
   the same clear day and deaths, while the 500-person loop is unchanged at 32.8 s. What the shares leave is
   view 21.1, decision 21.5, event 18.8, apply 10.7, review 10.1, offers 4.0, day start 4.3.
   Over the hundred floors' content the same run is 391.1 s, and the growth is in the mind, not the world:
   review goes from 14.5 to 80.9 s (5.6 times, 124 allocation requests a call against 52) and decision from
   30.8 to 123.9 (4.0 times, 142 against 73), while view 2.0, apply 2.0 and event 1.9 grow only with the
   decisions and the crowd. The next forms by size are the mind's content scans, the hunting trip and the
   town's promises.
   Status, 2026-11-01, later (10,000 people, 20 days, seed 3, audit build): four exact slices — the map's
   marked ids lifted out of their words, plain fare alone offered to someone without the cooking craft, the
   facts, ways and dwellings at a place read from their index, and a carried stack read from the stack map —
   take the hundred-floor run from 391.1 s of simulation to 272.5 s, with the final hash and world state
   unchanged. The shares are decision 30.4 percent (83.0 s), review 18.1 (49.6), view 15.6 (42.6), event 14.3
   (39.1), apply 8.9, offers 3.4, day start 1.9 and other 6.3; the ten-floor run falls from 143.0 to 118.4 s.
   The hottest leaves now are a meal's means, a perceived person's nerve level, cooking soundness, crafting
   practice and its shortfalls, and the inventory scan.
3. **Reach 100 floors.** The floor trees' world, battle and text declarations link, and a run or
   release that asks with `--floors N` builds floors 1 to N while the shipped manifest keeps the ten
   the balance stages are written against. What remains is to list the hundred in the shipped pack at
   acceptance, give a floor nobody is on no scheduled work, and run 10,000 players across them. The
   rungs on the way are 1,000 players over 10 floors, 2,500 over 25 and 5,000 over 50; each must meet
   the per-player-day and memory figures below before the next is built.
   Status, 2026-10-30: 10,000 people over 100 floors run for 20 days (395 s of simulation, 6.05 T
   instructions, 1.66 GiB), and the ninety empty floors change nothing a run does: over the same
   content, ten and a hundred built floors make the same decisions, deaths and clears. The rungs over
   the same 20 days are 1,000 over 10 (15.7 s, 0.79 ms a player-day, 0.28 GiB), 2,500 over 25 (41.4 s,
   0.83 ms, 0.51 GiB) and 5,000 over 50 (100.2 s, 1.00 ms, 0.86 GiB), each climbing with the crowd
   rather than flat. What the hundred floor trees change is what a decision reads: they add about 8,000
   places, 25,000 items and 4,900 recipes to the tables, and a 10,000-person 20-day run costs 6.05 T
   instructions with the hundred floor trees in the pack and 1.47 T with only ten floors' content;
   the floors themselves add nothing, as the same content over ten and a hundred built floors made
   the same run.
   Status, 2026-11-03 ([D226](DECISIONS.md#d226--close-the-streaming-world-campaign-on-the-serial-path)):
   history streams. The serial 10,000-person, 100-floor, 90-day run and its page fit 28.0 GiB of
   the campaign's 32 GiB budget (1,296.3 s to simulate, 331.5 s to render), 2.2× the 10-minute
   target. The parallel barrier mode that was to close that gap is parked: it changes behaviour too
   much and does not yet beat the serial run.

## Final acceptance: 10,000 players, 100 floors

[D207](DECISIONS.md#d207--clear-aincrad-at-canons-pace) sets the pace. Ten thousand players are a great
deal of firepower: a front of a few hundred does little but clear floors, so they fall far faster than
the 500-person stages do. The pace is judged only at 10,000 players.

- **The ascent.** Floor 100 falls on day 760 ± 30 (two years and a month) in at least 18 of 20 fresh
  seeds, with the shipped pack and no easing overlay.
- **The curve.** Floor 1 takes about a week (median 5 to 9 days) while everyone works things out; floor 2
  about a week; floors 3 to 28 three to five days each, about four on average and quickening; from floor 29
  the floors slow gradually, about nine days each on average, with no floor's median over 30 days.
- **Who clears.** A front of a few hundred players (about 200 to 500) fights most floor bosses.
- **Who dies.** At least about 4,000 of the 10,000 by the last clear under
  [D249](DECISIONS.md#d249--deaths-are-a-floor-not-a-ceiling); the earlier 3,000-to-5,000 band is superseded.
  Mortality is a floor, not a ceiling, and preserving a functioning front must still meet the ascent gate.
- **Lives stay full.** Every floor's few days are busy: the anti-flatness targets in
  [agents](agents.md#13-anti-flatness-metrics) hold over the whole ascent.
- **It runs.** One seed's full ascent screens in under an hour on this host (about 0.45 ms of CPU per
  player-day, against the recorded 1.44 ms baseline), and its simulation stays within three quarters of the host's
  memory ([D227](DECISIONS.md#d227--trade-memory-for-simulation-speed)), sized from the host when the run
  starts and flat in the run's length. An eight-seed screen of the whole ascent then finishes overnight,
  as many seeds at a time as the host's memory allows. Determinism and the invariants hold
  throughout. The under-hour wall-time figure belongs to the recorded reference host; a cloud
  host gets a separately identified measurement track, not an assumed cross-host speed verdict.

Balance work resumed at 10,000 people ([D228](DECISIONS.md#d228--tune-the-world-at-10000-people-now)); stage B passes and
stage C, whose 1,500-person front was too small to gather at floor 10, is no longer the gate. Stage B and the later stages
are defined in [TUNING](TUNING.md), and their status is in [BALANCE](BALANCE.md#open).

## Frozen

Until step 3 is done, change `packages/sdk/` and the history page only to keep the workspace building
and its existing tests passing when a simulation change requires it, except that the SDK's generated
protocol types are regenerated with the Rust protocol. No features, polish, redesign or visual review.
Their open findings stay in [BACKLOG](BACKLOG.md#browser-prototype) and
[STORY](STORY.md#8-open). The old `game/` prototype was retired by D223 and removed at the Tolbana
MVP's M8.

## Later

1. **The playable realm.** The [Tolbana MVP](TOLBANA-MVP.md) is complete: a person plays a live
   realm through a server-backed 2D client under the same rules as everyone else. It is parked by
   [D224](DECISIONS.md#d224--park-the-mvp-and-pause-stage-c); the slice that grows it into wilderness,
   dungeon exploration and battle presentation comes after the speed work.
2. **Depth.** Competing weapon and support builds and tempering; labyrinth and quest graphs; earned
   relationship roles; incidents in written media; local markets; floor-specific travel or progression
   turns. Constraints and content needs are in [CONTENT](CONTENT.md#4-open) and the owning subsystem
   docs.

The longer horizon includes harassment protection and the upgrade-swap scam; authored field and
seasonal events; relationship-band crossings; quest journal and dialogue; emergent culture; and realm
lifecycle support. A new content DSL needs evidence that KDL strains; any LLM realization is optional
presentation with a template fallback, never authority over the world.

Owner-graded biography packets, memory-audit certificates and freeze packets gate nothing. Read lives
as well as metrics. Record changes of direction in [DECISIONS](DECISIONS.md). The [vision](VISION.md)
and repository invariants remain the boundary: no human-only causality, observation-dependent
outcomes, manufactured drama or authored outcomes masquerading as emergence.
