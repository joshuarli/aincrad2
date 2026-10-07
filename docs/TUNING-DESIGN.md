# Balance targets and tuning tooling design

Status: the campaign targets below are agreed as of 2026-10-07. `worldlab health`
and `worldlab matrix` implement an initial reporting and experiment loop. Passive attainment/activity/encounter/delivery traces and anomaly review are
implemented. Connected inspection, complete subsystem reporting, verified resume
and memory budgets remain proposed work. Existing commands remain documented in [worldlab.md](worldlab.md); use
[TUNING.md](TUNING.md) as the short operating guide and the
[tuning reference](tuning/reference.md) for detailed knob locations and evidence.

The objective is a world whose systems support each other, sustain an economy,
create consequential lives and allow regular progress through increasingly
challenging floors. Clearing quickly is one outcome in a set of balance constraints.
The [vision](VISION.md) still applies: simulate causes, retain subjective decisions,
and require every subsystem to earn its place.

## 1. Balance contract

### Agreed campaign and progression targets

| Dimension | Definition and target |
|---|---|
| Canonical campaign | 1,000 initial players; floors 1–3; shipped content, authored cast and starting conditions; no easing overlay |
| Evaluation horizon | Day cap 7, then 14, then 30 as each stage passes, and 180 days on fresh seeds to confirm; normal authored stall rules retained |
| Floor 1 | Sound clear by day 7 in approximately 90% of runs |
| Floor 2 | Clear by day 14 in approximately 75% of runs |
| Floor 3 | Clear by day 30 in approximately 90% of runs |
| Health markers | The numeric population, front, route, economy, cohesion and cost markers in [BALANCE-MARKERS.md](BALANCE-MARKERS.md); its gate markers are implemented before tuning begins |
| Early skill progression | At the Floor 1 clear, about 2% of the initial population has reached rank II or above in at least one skill: roughly 20 distinct living players |
| Early mastery | Rank V is expected to be effectively absent before the Floor 1 clear; every occurrence is a balance anomaly to inspect |
| Pacing shape | Early floors clear more quickly; later floors take progressively longer, with a functioning front rather than indefinite stalls |

Read each stage gate on twenty seeds and report the full clear-time distribution,
living raid strength and failures; three seeds smoke-test and judge nothing.
Allowable tail lengths and the tolerance around the 2% rank target
remain to be agreed. Define these before making them automatic acceptance gates.
Use floor reached against elapsed time to describe pacing; select a mathematical
curve only after its intended intervals and tails are explicit.

The rank target counts each player once, even if several skills qualify. Higher
ranks count toward the II-or-above total and are shown separately. The denominator
is the initial 1,000 players, so 20 living qualifiers correspond to 2%; also show
shares among survivors, among active practitioners, and everyone who ever qualified,
including casualties. This prevents deaths from hiding excessive advancement.
Measure ranks at the recorded Floor 1 clear, not at day 180 or wherever a person
happens to stand later. A seed without that clear has no clear-time rank observation;
its fixed-day progression series must still be reported.

For other floors, retain both the location where a rank was earned and the campaign
frontier at that time. Learning opportunity and challenge should govern progression.
Moving the label thresholds alone does not establish that advanced capability is
properly paced. Rank and item quality are distinct concepts and need separate reports.

### Reliability and guardrails

A completion fraction uses the requested seed set: early stalls and all-dead runs
are unsuccessful clears. Missing or invalid runs make an evaluation incomplete and
block acceptance; they cannot be quietly dropped to improve the result. Keep
execution failures separate from valid runs that did not clear.

Three seeds smoke-test and judge nothing; eight paired seeds screen a candidate.
Read a stage gate on twenty seeds (eighteen clears for 90%, fifteen for 75%) and
report a completion-proportion interval and its method alongside the health
markers and sound-clear evidence. These observed proportions do not certify the
underlying reliability. Freeze the candidate before confirmation on twenty fresh
seeds over 180 days, retaining the day-30 Floor 3 gate, to limit selection on
favorable seeds.

Pair content candidates on the same seeds, population, horizon and starting
conditions. Report per-floor completion probability by day, clear-time quantiles
among successful runs, and time-to-clear with uncleared runs explicitly censored.
Do not substitute zero for an uncleared floor or infer reliability from successful
runs' timing. Report floor intervals within each seed; subtracting two independent
batch medians does not measure time spent on a floor.

Deaths, injury burden, sustainable provisioning, skill progression and coherent
histories constrain a candidate alongside completion. The older Floor 1 benchmarks
in [floor1.md](floor1.md#12-population-and-calibration-targets) are historical
references; their remaining numeric guardrails need review for the canonical
1,000-player campaign. No single composite score should conceal a guardrail failure.

## 2. Current capabilities and gaps

| Area | Available now | Design gap |
|---|---|---|
| Settings | Authored KDL, compiler validation, generated selectors and source-reader evidence | Current, curated symptom-to-knob maps and measured effect coverage |
| Experiments | Shared-baseline matrix, bounded workers, overlays, scalar edits, six ablations, ordered artifacts and paired uncertainty | Verified resume, memory budgets, richer interaction reports |
| Outcomes | Campaign health view: clear coverage and uncertainty, clear-time ranks, casualties, present-state raid gates and fishing yields | Fixed-day comparisons, broader benefit attribution and complete economic costs |
| Time | Weekly state and ledger series, initial/final/weekly/floor snapshots | Convenient windows, cohort selection and automatic bookmarks for anomalies |
| Causes | Typed chronicles, causal receipts, propagation records, biographies and deterministic decision replay | Navigation from a changed aggregate to the relevant people, decisions and causes |
| Subsystems | Fishing time/yield/trade, crafting output, provisioning and ledger counters | Delivered benefit per invested time, opportunity cost and dependencies |
| Correctness | Invariants, schema checks, deterministic reproduction and simulation loop guards | A unified anomaly report separating mechanical failures from balance deviations |

The generated catalogue is a frozen map of 2,446 world-side numbers. It does not
cover every floor-local or battle-local setting, establish current defaults, or
prove runtime reachability and sensitivity. A static reader is different evidence
from an exercised gate or a measured world effect. The current
[probe](tuning/frontier-probe-2026-10-07.json) used two floors and 60 days; it is
historical diagnostic evidence, not a canonical acceptance run.

Weekly checkpoints and exact replay already allow inspection between floor
snapshots. The principal gap is finding the right window and cohort and preserving
context while navigating. Adding snapshots at every minute would increase storage
without answering that question. Existing replay requires the matching binary,
packs and complete saved evidence; incomplete crashed runs need an explicit recovery
workflow rather than silently using an earlier or substituted state.

## 3. Campaign and subsystem health reports

### Campaign summary

The default view should fit on one screen and contain:

- Requested, completed, invalid and missing seeds, with all terminal reasons.
- Floor 1/2/3 completion fractions by the horizon and Floor 3 reliability uncertainty.
- Clear-day distributions and time spent on each floor, with stalls visible.
- Deaths and injuries before each clear and through the horizon, labeled separately.
- Rank distributions and II-or-above qualifiers at each clear, plus early Masters.
- The first blocked progression transition per seed and common refusal reasons.
- Subsystem participation, time allocation, delivered benefits and anomalous trends.
- Code/content identities, profile, starting configuration and any unsupported metrics.

For diagnosis, show regular time windows and milestone views. A current population
of ready people does not prove readiness at an earlier muster; cumulative gate
counts do not identify a particular person's refusal. Reports must label the time,
cohort, unit and observation type used in each value.

### A health contract for each subsystem

Define its purpose, users, required inputs, outputs, downstream consumers, time and
money costs, risks, and relevant guardrails. Give every subsystem at least one
observable contribution to another part of the world. Participation or output
alone cannot establish usefulness. A service's benefit may be recovery, knowledge,
social ties or narrative consequence as well as goods or income.

| Subsystem | Primary signals | Relationships and questions to inspect |
|---|---|---|
| Fishing | Practitioner-hours, empty hours, edible yield, net income, spoilage, consumption and transfers to cooks | How much sustenance reaches people per angler-hour? What do gear, travel and cooking add to its full cost? Is the catch consumed or accumulating? |
| Food and cooking | Meals supplied, demand served, affordability, player/NPC supply, useful effects and duration | Does fishing/foraging support cooks? Do meals measurably support activity and recovery? Is there unmet demand or waste? |
| Crafting and upgrades | Practice hours, rank growth, inputs spent, usable output, items equipped, repair demand, paid orders | Is work reaching users? Does it improve preparation? Can simple work generate advanced proficiency or profitable loops? |
| Medicine and recovery | Treatment demand, access, costs, recovery time, return to useful activity, unmet need | Is injury a meaningful cost with viable remedies? Do services unblock people or consume their available time without adequate benefit? |
| Leisure, homes and relationships | Time/money spent, stress relief, recovery, ties formed, obligations disrupted | Do benefits justify the cost? Are leisure and obligations competing appropriately? Does relief support later work and combat? |
| Scouting and information | Discovery time, useful routes known, findings shared/sold, decision use and misinformation harms | Does useful knowledge reach people who need it? Are advances blocked by discovery, transmission, confidence or route binding? |
| Trade and professions | Inventories, unmet demand, player-to-player trade, margins, concentration, NPC substitution | Do producers find buyers and buyers find suppliers? Can specialists sustain their work? Is money circulating or trapped? |
| Parties, guilds and commitments | Formation, retention, attendance, delivery, defaults and collective work | Does cooperation enable outcomes individuals cannot achieve? Do leadership changes and conflicting promises dissolve useful groups? |
| Combat and raids | Preparation, encounter outcomes, fatigue/injury, signup/muster/room/attempt/win gates | Does failure arise before combat, from preparation, from knowledge or from fight difficulty? |
| Nerve, renown and whimsy | Exposure, recovery, marks, reputation changes, consequential opportunities and subsequent choices | Do these alter choices and relationships observably? Do bonuses compound without meaningful costs or limits? |

Ratios must include their numerator, denominator, window and coverage. Distinguish
zero participation, attempted activity with zero output, output without consumption,
and output whose downstream use was not recorded. Do not invent a monetary conversion
for social benefits. Compare their own units and campaign tradeoffs side by side.

For fishing, start with the existing hours, catches, cook transfers and vendor
income. Extend the chain to actual meals, benefits and waste only where attribution
is supported. Include costs of downstream labor and avoid counting the same fish,
meal and benefit as three independent units of value. Record unknown attribution
explicitly when fungible goods mix or change hands.

### Skill progression investigation

For each skill, report the rank histogram, unique qualifying people, first-attainment
times, relevant floor context, practitioner-hours and the activity supplying each gain.
Inspect all gain paths and modifiers alongside challenge-dependent learning ceilings.
Existing crafting training ceilings are a starting point; verify coverage across
combat, searching, fishing, upgrades, remedies and other learning activities.

Trace early advancement to its actual source: repeated easy work, short episode
duration, exceptional gain modifiers, advanced recipes available too early, or
another path. Separate learning quantity from the capability it unlocks. A healthy
specialist learns through valuable work and increasing challenges; mass repetition
that trains Masters on Floor 1 conflicts with the progression and no-grind goals.

## 4. Connected diagnosis and anomaly surfacing

The navigation path is:

```text
campaign → floor → subsystem or cohort → time window → events and actors → decisions and causes
```

Preserve seed, variant, time window and cohort across every step. From a changed
metric, offer the contributing seeds and relevant windows. From an anomaly, provide
its observed/expected values, severity, coverage and supporting evidence. Replay the
smallest useful window from the nearest verified checkpoint and expose the actors'
subjective beliefs, rejected alternatives and resolver outcomes.

Useful bookmarks include floor opening/clear, first qualified population, first
boss-room discovery, first call, first muster, failed attempts, rank attainment and
sustained shortages. Build indices or on-demand bookmarks from existing evidence
where possible. Decide on additional checkpoint placement only after measuring
replay latency and storage cost. Cache immutable replay results by code, pack, seed,
input log, window and query identity; inspection must never affect simulation state.

A diagnosis such as "qualified people cannot reach the field boss" should lead to
those people's route knowledge, discovery and information sources, available plans,
and decisions during the relevant window. Observed events and recorded causes must
remain distinct from inferred explanations. A counterfactual experiment can support
an explanation but should not be displayed as a fact from the original history.

Anomalies need two classes:

- Mechanical: invariant violations, impossible chronology, repeated decisions without
  time advancing, invalid identities, corrupted artifacts and non-reproducible replay.
  These invalidate the affected experiment and must be resolved before balancing it.
- Behavioral: early mastery, long-lived shortages or unused output, excessive empty
  fishing time, repeated abandoned calls, stagnant discovery, extreme recovery burden,
  runaway wealth and repeated low-value activity. These require a balance investigation.

Rules should reference defined metrics, cohorts and windows. Avoid flagging every
rare event as broken. Distinguish a persistent pattern from ordinary seed variation,
and keep unsupported rules visibly unavailable. Numeric behavioral thresholds beyond
the agreed targets require measured baselines and explicit decisions.

## 5. Parallel experiment workflow

### Existing commands

Today independent `ablate` and `sweep` commands can run concurrently, each preserving
its own baseline, variants and report. This shell example uses canonical population
and floor scope with a shorter diagnostic horizon. It repeats baselines and provides
separate reports. Prefer the implemented matrix runner when candidates share a
baseline; the shell example remains useful for independent commands.

```sh
cargo build --profile iteration -p a2-worldlab
mkdir -p batches
# Choose unused output directories and log names for each new matrix.
target/iteration/worldlab ablate --only eating --players 1000 --floors 3 --seeds 1,2,42 --day-cap 60 -o batches/matrix-eating > batches/matrix-eating.log 2>&1 &
experiment_eating_pid=$!
target/iteration/worldlab ablate --only leisure --players 1000 --floors 3 --seeds 1,2,42 --day-cap 60 -o batches/matrix-leisure > batches/matrix-leisure.log 2>&1 &
experiment_leisure_pid=$!
target/iteration/worldlab sweep 'boss["Illfang the Kobold Lord"].raid-min-size.arg[0]=2..2' --players 1000 --floors 3 --seeds 1,2,42 --day-cap 60 -o batches/matrix-size > batches/matrix-size.log 2>&1 &
experiment_size_pid=$!
experiment_status=0
for experiment_pid in "$experiment_eating_pid" "$experiment_leisure_pid" "$experiment_size_pid"; do
    wait "$experiment_pid" || experiment_status=1
done
test "$experiment_status" -eq 0
```

Freeze the source and binary while these run. Preserve failures as failed experiments.
Concurrent timings include contention and cannot establish performance acceptance.
Only sweep a scalar that the relevant gate actually reads; unsupported edits and
masked overlays remain explicit. Keep challenge settings and controller behavior
shared between human and native players.

### Matrix runner and remaining design

The current manifest and limitations are documented in
[worldlab](worldlab.md#campaign-health-and-experiment-matrices). The runner validates
content before scheduling, shares a baseline per seed, collects results in manifest
order and persists every completed job. It supports overlays, ablations and one
scalar edit per candidate. Multiple scalar edits use authored overlays. Paths resolve
from the invocation directory. Existing output directories are rejected; resume and
a memory budget are not implemented. Health currently assembles clear-time ranks,
exact attainment/source history, casualties, bounded subjective route milestones,
preparation losses, actual delivery and actor-level anomaly evidence. The broader
report and navigation design below remains outstanding.

One experiment definition should name its hypothesis, frozen baseline, population,
floors, horizon, seeds, content variants, inspected metrics and guardrails. It should
support independent ablations, scalar ranges and explicitly selected combinations.
Specify CPU and memory concurrency budgets for the native runner; these are tooling
resource controls and do not change simulation rules.

Compile and validate variants before scheduling worlds. Run a baseline once per
seed for an identical code/content/options identity, then reuse it within the matrix.
Keep baseline and variant artifacts immutable. Collect results in requested variant
and seed order regardless of completion order. Reject duplicate seeds, incompatible
identities, ambiguous selectors and accidental reuse of an output directory.

Persist each completed result and the matrix status so interruptions retain useful
evidence. Resume only with matching identities and verified completed artifacts.
Separate invalid content points, unsupported edits, execution failures, invalid runs
and valid uncleared runs. Never turn a panic or missing result into a zero clear rate.

The default comparison should show one row per variant:

| Candidate | F1/F2/F3 clear fractions | Floor durations | Deaths/injuries | Rank violations | Subsystem benefits/costs | Anomalies | Coverage |
|---|---|---|---|---|---|---|---|
| Baseline and each variant | Counts and uncertainty | Distributions and stalls | Before-clear and horizon values | Early and excessive advancement | Selected purpose metrics | New/resolved/persistent | Valid seeds and paired observations |

Each cell should lead to the contributing seeds, time series and supporting evidence.
Retain per-seed changes and paired uncertainty; a single median must not erase a
change in completion count. Compare entity metrics through each saved pack's
metadata, not an assumption that dense IDs mean the same entity across packs.
Unmatched entities and unavailable observations remain explicit.

### Sensitivity and interactions

Use subsystem ablations to locate broad dependencies, focused sweeps to measure a
knob's local response, and combinations to investigate interactions. Record the
value range, exercised gates, sample count, affected outcomes and uncertainty beside
the knob. A no-effect result outside an exercised gate does not establish that a
knob is ineffective. The historic two-floor raid-size probe demonstrates this:
a later-floor roster change could not repair an earlier discovery bottleneck.

For two candidate changes, compare baseline, A, B and A+B on the same seeds. Report
the joint effect and the difference from the individual effects using the same
metric definition and available paired observations. Do not sum medians of unrelated
samples or interpret unavailable combinations as zero. Extend to further dimensions
only when a specific hypothesis justifies the cost.

Promote a useful diagnostic result to a canonical 180-day screen, then a frozen
confirmation batch with adequate sampling. Rerun implicated battle scenarios when
the change affects combat. Validate world outcomes after selecting battle changes.
Keep correctness, balance, performance and qualitative review as separate evidence.

## 6. Knob discovery and documentation

Each curated knob entry should contain:

- Its authored source and exact validated selector, units and allowed range.
- The local behavior or gate that reads it and the subsystem purpose it serves.
- Expected direct effects, downstream dependencies and known tradeoffs.
- Whether the reader is static evidence, exercised behavior or a measured effect.
- The last measured code/content identity, campaign options, seeds and value range.
- Outcomes, uncertainty, coverage and unresolved questions from that measurement.

Keep authored values authoritative and generate current source metadata where possible.
Curated explanations should link to the complete inventory rather than duplicate every
number. Surface unavailable or stale evidence. Some balance changes need code because
an invariant or interface is wrong; do not add speculative configuration to conceal that.

Document structure:

- [TUNING.md](TUNING.md): short targets, diagnosis loop, knob entry points and evaluation.
- This document: definitions, proposed reports, investigation workflow and delivery plan.
- [tuning/reference.md](tuning/reference.md): detailed knob map, units and preserved probes.
- [worldlab.md](worldlab.md): commands, artifact formats and compatibility contracts.
- [BALANCE.md](BALANCE.md): implemented balance changes and remaining validation.
- Experiment artifacts: exact inputs, identities, per-seed results and uncertainty.

## 7. Delivery order and acceptance

### First: define and assemble health reporting

Initial assembly, passive attainment/activity/encounter history, route milestones,
preparation losses and delivered-effect observations are implemented. Broader
subsystem attribution and convenient cross-window navigation remain outstanding.

Implement the agreed contract in analysis/tooling, with a compact campaign report
assembled from existing outcomes, gates, weekly series and ledgers. Add missing rank
attainment and subsystem coverage measurements after inspecting what can already be
reconstructed. Define units, cohorts, windows and denominators alongside every metric.

Accept when a saved canonical batch exposes clears, stalls, timing, deaths, early
ranks and major blocked transitions without manual JSON extraction. An unavailable
measurement must be labeled; the report must reconcile with its saved evidence.

### Next: connect the report to investigation

Add time/cohort navigation, bookmarks and links from aggregates and anomalies to
existing chronicle, causal and replay readers. Use the Floor 2 discovery bottleneck,
early Master attainment and fishing value chain as initial investigation cases.

Accept when an investigator can move from each symptom to contributing seeds,
windows, people and observable reasons without searching unrelated reports or
replaying a whole campaign. Verify that inspection preserves world hashes.

### Then: support one parallel matrix and comparison

Shared baselines, worker bounds, explicit failures, durable results and paired
comparisons are implemented. Verified resume and broader drill-down remain outstanding.

Implement shared baselines, resource-bounded scheduling, explicit failures and
resumption, followed by the compact cross-variant summary and drill-down evidence.
Reuse existing sweep compilation, paired comparisons and deterministic seed execution.

Accept when one matrix runs independent candidates concurrently, reproduces serial
semantic results, survives interruption without losing completed evidence, and shows
both intended effects and guardrail regressions in one view.

### Finally: measure interactions and calibrate

Measure purposeful candidate combinations, quantify knob response in exercised
contexts, and evaluate frozen candidates against the canonical campaign. Revise
the markers and establish reliability precision
from the resulting evidence, by recorded decision. Preserve a confirmation seed set and qualitative history
review. Every subsystem must have a demonstrated contribution and plausible cost;
any that fails that review is investigated, redesigned or removed.

Acceptance requires correct deterministic execution, roughly 90% Floor 3 completion
by day 30 with reported uncertainty, the Floor 1 and 2 gates, the health
markers and early-skill targets, agreed
survival/economy/subsystem guardrails, and coherent histories. Proposed tooling is
not complete merely because an experiment can be launched or a metric exists.
