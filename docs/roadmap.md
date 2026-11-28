# Roadmap

This is the single plan for this repository: all current and future work, and the handoff for resuming it. Campaigns are sections below, and their items interleave in **Sequence**. "Resume the roadmap" means continue from **Status**.

## Status

- **paused 2026-11-28**: the 10,000-person balance campaign stopped at the 35-floor frontier; `.work/` held no durable artifacts and is deleted. Resume with "resume the roadmap"; first command `make check ci`.
- Last accepted revision: `c2bc865c6` on `origin/main`; integration green is unverified — six exercise budgets and the separation counter remain red. No gameplay mechanism landed; nothing was merged into `main`.
- From the folded `handoff.md` (archived on `archive/aincrad2-scratch` at `99d9073f`): the predeclared select-4/8 holdout (gate `4e121d981`, 12 arms, seeds 605–610 both arms plus 601/603 reused, ~19 GB/arm) rejected `campaign/raid-friends-accepted` — frontier 22–25 clears 12 vs 16 control, floors ≤20 slower by at least 5 days in seeds 608/610, 4 of 6 conditions failed. Permanently parked; evidence `experiments/rapid-results/20261113-raid-friends-accepted-select8/`, pushed as `2f31cf972`.
- The floor-22-vs-23+ asymmetry is a post-hoc observation only — not admissible evidence and not a continuation of that lane. The demand-side utility wall (10,386/16,664 boss-qualification refusals) is the only live direction; it is world-wide and needs owner approval of scope, arm and gate before implementation.
- Stall characterized as the announce→bind→accept funnel; the caller accept rule was the localized bug. Two arms screened and rejected; stall unresolved.
- Parked branches, all pushed to `origin` and restored with `git fetch origin && git checkout -b <branch> origin/<branch>`; retry only with new causal evidence and a different mechanism:
  - `campaign/encounter-supply-spawn` select-2 failed; `campaign/raid-friends-accepted` permanently rejected; `campaign/rapid-expedition-purpose` rejected after paired probes; `campaign/rapid-training-prospective` instrumentation.
  - `park/ainc9-shared-view` failed its runtime stop rule; `park/ainc9-clear-review` unaccepted perf prototype.
  - `park/d246-notice-gate` incomplete diagnostic; `park/d246-frontier-company` little shared exploration; `park/d246-material-backoff`/`material-last` identity failure and seed 601 stall; `park/d246-pending-join` seed 606 missed floor 20; `park/d246-pending-party-probe` instrumentation; `park/d246-scout-training` rejected within raw seed spread.
  - `exp/boss-persist-20`, `exp/comrade-call`, `exp/fall-news`, `exp/signer-passes-call`, `exp/xp-300`, `exp/xp-growth-1100` rejected experiments; `park/winddown-ainc9-*` and `work/ainc9-shared-story` unaccepted prototypes — review their recorded evidence before reuse.
- No recoverable `.work/` items and no campaign processes. Rebuild order before the first gate: `git clone git@github.com:joshuarli/aincrad2.git && cd aincrad2 && make setup && make check ci && make bench-list && make bench-edit` (first gate); then B1–B3 in **Sequence**.
- Next: owner decision on demand-side utility wall scope, arm and gate; otherwise the measured campaign answer stands.

## Sequence

| ID | Campaign | Owned files | Prerequisites | Acceptance command |
|---|---|---|---|---|
| B1 | Balance | `experiments/bench.py`, `experiments/README.md`, `docs/worldlab.md` | Reproduce the candidate-without-patch boundary failure | `make bench-edit`, plus positive candidate/control probes in the [queue](../experiments/rapid-tuning.json) |
| B2 | Balance | `crates/agent/`, `crates/sim/`, experiment evidence | B1; inspect 60941 call 1111955 and prove a production reply and resolver effect | `worldlab policy-transition --historical <saved-run> <checkpoint> <start-minute> <end-minute> <frontier-floor> <output> --boss-draws 64`; six-seed and 15-day paired gates if earned |
| B3 | Balance | `crates/agent/`, `crates/sim/`, experiment evidence | B2 has no useful native effect; prove ordinary cancellation and consent | The B2 command with matched control and candidate after the same exposure and resolver checks |
| P1 | Throughput | `crates/worldlab/`, `crates/analysis/`, experiment evidence | Measured bottleneck and shared resource admission; independent of B1–B3 | `make bench-edit` and the named paired workload in [PERF](PERF.md) |

## Campaign: 10,000-person balance

### Goal and state

Hillclimb the 35-floor failure around floors 22–26, then earn the 50-, 75- and 100-floor gates. The goal is a verified gameplay improvement at lower total experiment cost, including builds, capture, extraction, scoring, failures and reruns. Continue after rejection; a wave checkpoint does not end the campaign.

### Decisions

[D254](DECISIONS.md#d254--run-targeted-experiments-in-parallel) and [D255](DECISIONS.md#d255--delegate-the-balance-campaign-to-cloud-agents) authorize finite autonomous experiments, integration and promotion. Preserve [D207](DECISIONS.md#d207--clear-aincrad-at-canons-pace), [D249](DECISIONS.md#d249--deaths-are-a-floor-not-a-ceiling), determinism, subjective views, ordinary agent rules and [D253](DECISIONS.md#d253--make-one-seed-faster-while-tuning-continues) speed budgets. Do not reopen unchanged rejected arms. Frontier surrogate ranking remains retired; use exact replay, production resolver effects and matched native continuations.

For B1, build both arms from declared source states in isolated empty outputs, pin source and patch identities and build configuration, and probe the actual frozen executables. A checksum alone does not prove behavior. An admitted immutable baseline survives a later origin/main advance; assess integration with newer main separately.

For B2, test a bounded subjective contribution for a qualified applicant completing the organizer's own roster. Keep negative history and all hard consent, level, recovery and commitment rules. Do not lower global thresholds or use hidden truth. Seed 60941 call 1111955 is the exposure witness: level 27 versus held ask 24, score 373 versus 400, two signers and 225 minutes to the meeting. Prove the changed reply and resulting resolver effect before native testing. Measure requests, signatures, attendance, musters, attempts and clears; acceptance alone is insufficient. A counterfactual absence from the old trace is unknown, not proof of impossibility.

If B2 fails its useful native effect, B3 lets an organizer abandon an unviable call for a better-supported reachable call through ordinary cancellation and independent consent. Preserve promise consequences and do not transfer signatures automatically.

### Baseline

The recorded 20-floor baseline clears floor 20 on eight selection seeds by days 77–84, mean floor-15–20 clear day 66.2 and 1,618 deaths. Rebuild matching controls if identities do not match. The 35-floor stage remains unpassed. The old exercise has six red performance budgets and a red separation counter; do not call the full gate green.

The shared-view AINC-9 candidate was parity-exact but failed its predeclared 1% investigation stop rule at 2,000 people. Encounter-supply lost a floor on each select-2 seed. Raid-friends-accepted failed four of six select-8 conditions. Retain their negative evidence; no unchanged reruns.

For AINC-7, `experiments/bench.py` freezes paired requests and retains and revalidates completed per-seed screens across interruption and diagnosed retries. Native multi-seed `batch --screen` still loses completed rows if a later seed fails.

### Acceptance

Declare the hypothesis, cohort, inputs, useful effect, regression bounds, horizon, stop rule and finite resource budget before each experiment. Prove exposure on the actual binaries and effective content; use a validated diagnostic or fresh `batch --screen`, not `time-from` alone, to establish deaths and invariants. Compare paired effects and keep non-clears in the denominator. Screen promising mechanisms at the affected stage and run earlier-floor regressions on the integrated candidate. Freeze finalists before disjoint fresh confirmation; never reuse exposed holdouts as fresh evidence.

B2 starts with a matched 60941 exposure pair. If useful, screen 601, 603, 60941, 60951, 60952 and 60953 with matching checkpoints, then the existing 15-day paired gate. Longer checks are earned only after that gate. B3 has the same exposure and bounded native requirements. Use the commands and exact frozen identities in the [experiment recipes](../experiments/README.md#rapid-tuning-campaign) and [work queue](../experiments/rapid-tuning.json).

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


### Final acceptance: 10,000 players, 100 floors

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


### Needs environment

Share one worker pool. Measure effective CPU and memory including cgroup and current use, worker peak and metric extraction; reserve 20% for the host. Reserve 24 GiB for a 35-floor worker until a lower peak is demonstrated. The current native checkpoint evaluator specifies one heavy job, `A2_WORKERS=1`, 22 GiB, zero swap, 20 GiB free disk and 1,800 seconds per window; admit it only when measurements support that allocation. Watch RSS and swap and stop only owned jobs when limits are crossed. Budget and watch builds and extraction too. See [AGENTS](../AGENTS.md#memory) and [experiment recipes](../experiments/README.md#rapid-tuning-campaign).

### Execution boundary and non-goals

Do not change game targets, hide failed guardrails, count invalid measurements as negative outcomes, or treat infrastructure as a gameplay win. The SDK and history page remain frozen except compatibility and generated protocol types. Use `--screen` for fresh screens; save full runs only for diagnosis. Keep compact measured evidence and rejected mechanisms, and retain controls only under exact identity matches.

### Reference

The prioritized [ticket backlog](../TODO.md) includes [AINC-9](rfc/AINC-9-stream-batch-evaluation.md), [AINC-7](rfc/AINC-7-screen-result-retention.md) and [AINC-12](rfc/AINC-12-bundled-fact-prices.md). [TUNING](TUNING.md), [BALANCE](BALANCE.md), [SCALING](SCALING.md), [PERF](PERF.md), and the [queue](../experiments/rapid-tuning.json) hold technical constraints and experiment records.

### Historical evidence before D254

Earlier tuning evidence and rejected arms remain in `experiments/rapid-results/` and Git history. Review their recorded mechanisms before proposing a different one.

## Later

- AINC-6: migrate the parked Tolbana client to Phaser 4 when the client returns to scope.
- AINC-7, AINC-8, AINC-10, AINC-11 and AINC-12: address the deferred findings in [TODO](../TODO.md).
- AINC-9: reconsider bounded batch evaluation only with new causal evidence.
- Expand the playable realm into wilderness, dungeons and battle presentation after the speed work; see [BACKLOG](BACKLOG.md).
- Reassess the parked streaming barrier only after its behavior and serial merge cost are addressed; see [SCALING](SCALING.md).
- Qualify battle tournament, injury and floor-balance findings; see [BACKLOG](BACKLOG.md#battle-findings).
- Explore the longer-horizon content and depth work in [BACKLOG](BACKLOG.md) and [CONTENT](CONTENT.md#4-open).
