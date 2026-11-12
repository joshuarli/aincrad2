# Experiments

## Rapid tuning campaign

[D254](../docs/DECISIONS.md#d254--run-targeted-experiments-in-parallel)
and [TUNING](../docs/TUNING.md) govern the active campaign.
[rapid-tuning.json](rapid-tuning.json) is a versioned work queue for the lead and workers,
**not** a `worldlab matrix` or `worldlab experiment` input; no new runner is required.
Fill unresolved identities, owners, useful effects and regression tolerances before dispatch.
The existing release experiments below remain available for final evidence.

One coordinator grants simulation slots across all lanes. On the recorded 64-GiB host,
reserve 24 GiB per 35-floor worker and run at most **two heavy worlds total**;
eight slots are only for lighter jobs whose measured footprint fits the shared budget.
Build and inspect in parallel while slots are occupied. Watch total host RAM, swap and
free disk, retain launched PIDs/process groups, and stop only this campaign's children.
A per-job timeout is incomplete execution, not a bad simulation outcome.

### Freeze once, reuse matched controls

Build each source candidate in its own worktree, then copy its executable and complete
content tree to a new absolute bundle directory; never run from mutable build output:

```sh
cargo build --profile iteration -p a2-worldlab
mkdir "$A2_BUNDLE"
cp target/iteration/worldlab "$A2_BUNDLE/worldlab"
cp -R content "$A2_BUNDLE/content"
```

Keep an `identity.json` beside each frozen bundle and result: source commit plus any
patch digest, executable SHA-256, a digest of sorted content paths and file SHA-256s,
overlay order/digests, players, floors, horizon, seed list, options and checkpoint identity
when applicable. Record command, exit status, logs and result paths. `--screen` itself
does **not** record all those identities. Reuse a control only when the complete key
matches; a new accepted baseline invalidates old comparisons. Preserve compact metrics,
logs and candidate patches after rejection; trim large snapshots after the decision.

### Start with the affected transition

Verify the bundle and saved-run paths recorded in the queue on the execution host. Check
metadata, checkpoint day, seed, pack and control executable, and reproduce the unchanged
control endpoint. If an archive is missing, schedule one shared diagnostic baseline or
use a fresh short `batch --screen`; do not invent a saved path. Both executables must
support `diagnose-from`. If the frozen control predates that command, first build a
separate control with the observer and prove unchanged endpoint hashes against the
frozen control; retain both identities.

With `A2_BASE`, `A2_CANDIDATE`, `A2_SAVED_603`, `A2_SAVED_606` and a fresh
`A2_OUT` resolved to absolute paths, and `A2_DAY` set to the verified checkpoint day:

```sh
test -f "$A2_SAVED_603/meta.json"
test -f "$A2_SAVED_606/meta.json"
mkdir "$A2_OUT"
A2_WORKERS=1 "$A2_BASE/worldlab" diagnose-from "$A2_SAVED_603" "$A2_DAY" 2 > "$A2_OUT/base-603.json" 2> "$A2_OUT/base-603.stderr.log"
A2_WORKERS=1 "$A2_CANDIDATE/worldlab" diagnose-from "$A2_SAVED_603" "$A2_DAY" 2 > "$A2_OUT/candidate-603.json" 2> "$A2_OUT/candidate-603.stderr.log"
A2_WORKERS=1 "$A2_BASE/worldlab" diagnose-from "$A2_SAVED_606" "$A2_DAY" 2 > "$A2_OUT/base-606.json" 2> "$A2_OUT/base-606.stderr.log"
A2_WORKERS=1 "$A2_CANDIDATE/worldlab" diagnose-from "$A2_SAVED_606" "$A2_DAY" 2 > "$A2_OUT/candidate-606.json" 2> "$A2_OUT/candidate-606.stderr.log"
```

Extend to ten days only when the transition needs that window. Check exit status and
every JSON verdict: `diagnose-from` checks invariants and exact daily boundaries and
reports deaths, transition counts and a fixed initial cohort of living scouts and
brokers no more than six levels below the frontier ask, including those above it. This
cohort does not establish exposure to every mechanism; measure the changed path explicitly.
A natural run end before the
requested boundary also makes the diagnostic incomplete; use a fresh batch to evaluate
that terminal outcome. `time-from` remains a timing/progression probe without those
validations. `--tuning DIR` replaces only tuning and curves; other content changes need
a fresh run or an explicitly verified diagnostic harness. An unchanged hash on an
unrelated checkpoint does not disqualify a build.

### Screen survivors at the scale of the failure

Use the same seeds and arguments for baseline and candidate. A coordinator may grant more
workers only within the shared limit. For each resolved bundle `A2_ARM`, with its own
fresh `A2_RESULT`, the first later-floor screen is:

```sh
A2_WORKERS=1 "$A2_ARM/worldlab" batch --screen --content "$A2_ARM/content" \
  --battle-content "$A2_ARM/content" --battle-text "$A2_ARM/content" \
  --players 10000 --floors 35 --day-cap 150 --seeds 601,603 -o "$A2_RESULT"
"$A2_BASE/worldlab" compare "$A2_BASE_RESULT" "$A2_CANDIDATE_RESULT"
```

Advance through 2, 4 and 8 paired selection seeds, adding only new seed jobs and retaining
all requested outcomes. Validate identities before assembling cached rows for comparison.
Screen mode writes aggregate metrics only after the whole batch succeeds; a seed error
or interruption before that point loses completed rows. Until [AINC-7](../TODO.md) is
implemented, one seed per output directory bounds that loss; assemble rows only after
checking identities and accounting for every requested seed, including failures.
Predeclare the smallest useful local effect; stop a mechanism that misses it after one
bounded correction, or switch hypothesis after two inconclusive probes. Invalid evidence
is repaired, never scored as a loss. Death-floor or ordinary-rule failures prevent adoption;
a useful causal result can motivate one narrower experiment. Selection never establishes
acceptance. Freeze the merged candidate before the disjoint holdouts and earlier-floor
regression checks in the queue; do not tune against holdouts after seeing their outcomes.

For a justified interaction, run baseline, A, B and A+B on identical seeds and windows.
Use the screen command above for each frozen arm, then compare every arm to the shared
control. For small content-only diagnostics, the existing matrix shape is:
`{"output":"batches/new-2x2","players":200,"floors":3,"day_cap":10,"seeds":[601,603],"jobs":1,"variants":[{"name":"A","overlays":["A.kdl"]},{"name":"B","overlays":["B.kdl"]},{"name":"AB","overlays":["A.kdl","B.kdl"]}]}`.
Replace overlays and output before passing that separate plan to `worldlab matrix PLAN.json`.
Matrix saves full runs, has no screen mode or resume, and uses one executable; do not use
it as the default 10,000-person engine screen or treat parallel timings as speed evidence.

## Release experiments

Release experiments freeze their complete request before any seeds run. Build
baseline and candidate with `a2-cardinal release build --calibration` and keep
the `release diff --json` output beside the evidence. Population and floor
choices belong to those releases; the consumer never changes a loaded pack.

An experiment plan uses this strict JSON shape (replace paths and IDs with the
finished artifacts; paths resolve against the plan's directory):

```json
{
  "format": 1,
  "name": "calibration-pilot",
  "releases": [
    {"name": "baseline", "path": "baseline.a2", "release_id": "<64 lowercase hex characters>"},
    {"name": "candidate", "path": "candidate.a2", "release_id": "<64 lowercase hex characters>"}
  ],
  "scenarios": [{"name": "native", "controllers": {"kind": "native", "players": 100}, "day_cap": 60, "timeout_seconds": 1200}],
  "selection_seeds": ["1", "2", "42"],
  "confirmation_seeds": ["101", "102", "142"],
  "gates": [
    {"name": "candidate-mortality", "dimension": "mortality", "release": "candidate", "scenario": "native", "phase": "confirmation", "criterion": {"kind": "metric-range", "metric": "deaths", "minimum": 0, "maximum": 20}},
    {"name": "prepared-party-difficulty", "dimension": "prepared-party-combat", "release": "candidate", "scenario": "native", "phase": "confirmation", "criterion": {"kind": "unmeasured", "reason": "Prepared-party battle evidence has not been supplied."}}
  ],
  "required_outputs": ["saved-run", "metrics"]
}
```

Seeds in experiment and session JSON are canonical unsigned decimal strings,
including `"0"` and `"18446744073709551615"`. Numeric JSON seeds, signs, leading
zeroes and overflow are rejected. The native Rust and CLI seed domain remains
`u64`. Run identities, embedded experiment measurements and gate seed lists use
the same exact representation.

The sample mortality bound illustrates the schema; it does not adopt a balance
threshold. Freeze the actual distinct guardrails for the experiment. A metric
range must hold for every requested run in its selected release/scenario/phase.
An unavailable metric or declared unmeasured dimension stays incomplete. Native
organization and prepared-party difficulty have separate dimensions, so a
missing native clear cannot justify weakening a prepared-party encounter.

```sh
worldlab experiment freeze plan.json -o frozen-pilot
frozen-pilot/worldlab experiment run frozen-pilot -o pilot-results
frozen-pilot/worldlab experiment report frozen-pilot pilot-results
```

The bundle contains verified release copies, the exact consumer executable and
`plan.json`. Its digest covers resolved artifact paths and release IDs, runtime
engine and executable identities, controller populations, horizons, timeouts,
seed sets, gates and required outputs. Move the whole bundle and rerun it offline
in a directory without content sources. Each run names its release, runtime
build, engine, scenario digest, seed and selection/confirmation phase. The first
release is the paired baseline; subsequent releases are candidates. All declared
releases must match each declared native population; build separate plans for
different population families. Only native controller populations are supported
by this experiment runner.

Execution creates a fresh result directory and records every requested slot
before starting subprocesses. Each slot retains its stdout/stderr, archived run,
metrics and result status. Crashes, infrastructure errors, timeouts, invalid
state and missing outputs remain in `evidence.json` with their original
denominators. `report` recomputes evidence from the frozen request and saved
records, including interrupted executions and deleted or corrupted output.
Completed results verify release/build/scenario bindings and observable metrics
against saved state, with elapsed time and peak allocation bound checked against
the archived measurements. Instrumentation and ledger resident capacity bounds
remain execution metadata: restoring a snapshot rebuilds scratch buffers and
spare capacities, so it cannot reproduce their original resident sizes.
No runtime is executed by the report command.

Gate and overall statuses are `passed`, `failed` or `incomplete`. A measured
guardrail violation or invalid execution fails the experiment even when other
evidence is missing. Infrastructure errors and timeouts make it incomplete.
Comparisons use only valid paired outcomes and report both requested and valid
pair counts. Selection and confirmation sets must be explicit, nonempty, unique
and disjoint. Candidates freeze before either phase; the runner never adapts
profiles after seeing confirmation outcomes. Passing these declared pilot gates
does not supply missing combat, reliability or human biography qualification.

Use content overlays to ask one concrete question about a cause. A header
comment in each overlay records that question. Compare the same seed sets so
keyed random streams preserve meaningful paired histories.

```
cargo run -p a2-worldlab -- batch --seeds 1..10 -o batches/base
cargo run -p a2-worldlab -- batch --seeds 1..10 --overlay experiments/social-smiths.kdl -o batches/variant
cargo run -p a2-worldlab -- compare batches/base batches/variant
```

Each batch stores complete run directories (layout in
[architecture.md](../docs/architecture.md#10-storage-tiers)), `metrics.csv`,
`metrics.json`, `evaluation.json` and the biography sample. Run names are created
exclusively to protect earlier experiments; choose a new output directory for each
result.

[`tuning-campaign.json`](tuning-campaign.json) runs a shared-baseline matrix at
200 players, three floors and 180 days on seeds 1, 2 and 42. It tests a two-person
Floor 1 raid minimum, slower fishing and first-aid learning, and their combination.
The [practice overlay](slow-early-practice.kdl) changes learning gains only. These
are diagnostic candidates, not adopted defaults. Run from the repository root
with `target/iteration/worldlab matrix experiments/tuning-campaign.json`, using a
fresh `output` path when repeating. See [worldlab](../docs/worldlab.md#campaign-health-and-experiment-matrices)
for statuses, coverage and limitations.

[`longevity.kdl`](longevity.kdl) keeps a run going after the highest floor's boss falls
(`final-boss-ends-run 0`), so readings dated after day 30 (a settled economy at day 60 and
after) exist. The exercise profile already includes this setting. Other runs can add it
with `--overlay` for observation.

[`social-smiths.kdl`](social-smiths.kdl) tests whether valuing customer contact
keeps smiths available for commission demand. It changes one method's existing
social consideration, preserving prices, recipes, skills and success rates;
it is a diagnostic candidate, not an adopted default.

External replay preserves the controller driver’s stopping boundary, including
the last external player’s death before queued NPC decisions at the same minute.
Historical `player --at` queries use bounded clock progression.

`compare` reports medians over available pairs, the paired median effect and a
deterministic 95% bootstrap interval. Clear times include only seeds that cleared on
both sides; report each arm's non-clears and the requested denominator alongside them.
A singleton or constant small sample can currently print a zero-width interval and
`exceeds noise: true`; that does not establish seed-population uncertainty or acceptance
([AINC-8](../TODO.md)). Missing metrics stay missing. Absence of an event category is
not evidence that an uninstrumented metric is zero.

`evaluation.json` and the pass thresholds (hard gates, emergence, the biography
review, the ten-seed arithmetic) are specified in
[worldlab.md](../docs/worldlab.md#success-criteria); the memory bound in
[architecture.md](../docs/architecture.md#11-memory-budget-per-player). The
review samples come from `worldlab sample <run> --alive 5 --dead 5 --why` on ten
seeds. The blind lineup with an externally played life is an optional experiment.

`worldlab bench --players 100,1000 --day-cap 60` appends complete metric rows, including
content and battle pack fingerprints, to `experiments/bench.json`; `-o` chooses another
JSON file. Older rows without pack fingerprints remain readable. Enable worldlab's default-off
`allocation-audit` feature for runtime and phase allocation counters and timings.

How events are ranked for biographies and summaries is in [STORY.md](../docs/STORY.md#62-notability).

After the final binary and content freeze, run paired release batches:

```sh
target/release/worldlab batch --seeds 1..10 --day-cap 365 -o batches/final-base
target/release/worldlab batch --seeds 1..10 --day-cap 365 --overlay experiments/cautious-frontier.kdl -o batches/final-cautious-frontier
target/release/worldlab compare batches/final-base batches/final-cautious-frontier > batches/final-compare.txt
python3 experiments/external_replay.py --worldlab target/release/worldlab \
    --content content --output .work/tmp/final-external-replay
python3 experiments/acceptance.py --batch batches/final-base \
    --batch batches/final-cautious-frontier --reference-run batches/final-base/s1 \
    --external-replay-report .work/tmp/final-external-replay/report.json \
    > batches/final-acceptance.json
```

When the batch sets player or floor counts or uses content overlays, pass the same
`--players`, `--floors` and repeated `--overlay` arguments to `external_replay.py`, in
the same order, so the witness carries the reference content fingerprint.

During development, run `make probe`. It builds the optimized iteration profile
once, saves a matching executable with the diagnostic batch, and runs fixed
seeds 1, 2 and 42 to day 60 in a new `batches/probe.*` directory. Its compact
JSON report labels the result `diagnostic-not-acceptance`; those elapsed times
do not certify the full release speed gate. Short probes expose changed
behavior and expensive seeds without replacing the final ten-seed experiment.
Each probe preserves its executable and matching KDL sources in the batch
directory. Use those copies for later controller trials so ongoing content
edits cannot invalidate the archived experiment.

`cautious-frontier.kdl` tests whether underestimated uncertainty on long unknown
routes causes underprepared frontier deaths. It preserves the short-route
points (20 minutes → 1 level; 60 → 2) and changes the longer-route estimates
to 90 → 5 and 240 → 6. This changes subjective willingness to travel, leaving
actual combat and XP unchanged. Compare paired seeds 1, 2 and 42 to day 60
using the same saved executable. This is an exploratory diagnostic, not the
ten-seed acceptance experiment; inspect deaths, progression and stalled plans
before considering a default change.

The report helper requires a fresh `--reference-run` from the executable used
for the batch. Generate the scripted external-replay report with that same
executable and the reference run's content; the helper rejects a report with
mismatched code or content identity. It rejects mismatched source identities, mixed
content within a batch, conflicting saved hashes/timings/populations, duplicate seeds and stale
evaluation evidence. Paired batches must use the same seeds; overlays may
have distinct content fingerprints. It preserves absent metrics and pending
evidence instead of assigning zeroes. The helper reads artifact metadata; it
does not itself replay snapshots or prove the binary matches mutable sources.
Native determinism and replay results come from the saved evaluation; missing
results remain pending. Local scripted external replay
and biography review stay pending until separately verified. The blind lineup
is listed as optional, not a pending requirement.
Passing a sampled allocation bound cannot establish an unsampled peak.

Check the report's threshold and provenance fixtures independently of Cargo:

```sh
python3 -B -m unittest discover -s experiments -p 'test_*.py'
```

Each batch already extracts biographies from its first ten seeds and writes
blank `biography-grades.csv` plus pending review status. Inspect
`qualitative-review.json`: fewer than five deaths or survivors in any seed
means the required 100-life sample is incomplete.

Prepare the required human biography review without external lives or paid calls:

```sh
review_args=()
for seed in {1..10}; do
    review_args+=(--run "batches/final-base/s$seed")
done
python3 experiments/review.py --worldlab target/release/worldlab \
    "${review_args[@]}" \
    --output experiments/final-review
```

The helper requires ten distinct baseline seeds, five survivors and five dead
from each, and one code and content fingerprint across the sources. It writes 100
biographies, blank grades, grading instructions and private source provenance.

After a human fills all six grade columns in `biography-grades.csv` with `0`,
`1` or `2`, compute the result with the saved-run reference used for the batch:

```sh
python3 experiments/assess_review.py --review experiments/final-review \
    --reference-run batches/final-base/s1
```

The scorer checks all 100 labels and their saved-run hashes against the current
source and content identity, and writes `assessment.json`. Blank or partial grades
stay pending; it never fills grades itself.

For the optional blind lineup, repeat the command with a new output directory
and exactly two `--external-run PATH:PLAYER` arguments for completed actual
Claude lives. This option makes no paid calls itself; the external runs must
already exist and have ended in death or a clear. The helper verifies them
using the supplied executable. The lineup pairs
each external life with four heuristic lives of the same survival outcome,
selected from players excluded from the 100-biography sample. It selects and
orders them deterministically and replaces all roster names.
Only `private/answer-key.json` retains controller labels and run provenance.
Give biography reviewers `biographies.txt`, `biography-grades.csv` and the
grading instructions. Give blind lineup reviewers only `lineup.txt`,
`lineup-responses.csv` and the lineup instructions; keep the other material
separate until responses are submitted. All grades and lineup responses remain
blank; generating material does not pass the required biography review or
complete the optional lineup experiment.

Normal encounter telemetry reports participant attempts and deaths under
`encounters.band.<difference>.group.<size>`, with `death_rate_permille` computed
as deaths × 1000 / attempts using floor rounding. Difference is each living
participant’s starting level minus the actual monster definition’s base level;
group size counts living participants at encounter start. Ambush deaths, losses,
and retreats contribute attempts; boss fights are excluded. Each survivor of
a won encounter contributes to `victories.starting_level.<level>` using their
level before that encounter’s XP. Aggregate participant counts use the
`normal_encounter_participant_*` names. Unobserved bins and undefined rates are
absent rather than manufactured zeroes. These measurements expose calibration
evidence without changing combat tuning or deciding that target bands passed.

`Metrics.unavailable` also names undefined rates/medians when their denominator
or observations are absent. `misinformation_caused_harms` counts distinct
injured participant episodes with recorded use of an incorrect factual belief.
Normal encounters use the selected decision branch's saved evidence; boss
preparation also supplies evidence when a wrong existing briefing adds actual
HP damage. Holding an unused wrong belief, a future-step assumption, missing
boss preparation, or taking no HP damage does not qualify. Multiple hits in one
episode count once, including fatal injury, and later correction preserves the
original evidence.

`misinformation_injured_episodes` counts all injured participant episodes.
`misinformation_harm_attribution_unknown_episodes` counts injured episodes
without recorded decision context; a later direct boss attribution reconciles
that count. `misinformation_recorded_context_coverage_permille` is the share
with recorded context and is absent when no episodes were injured. This is
context coverage, not proof of complete attribution: selected-branch capture
does not cover every possible belief read, and the harm count remains a
conservative lower bound even when context coverage is 1000. It does not assert
counterfactual harm. Capture diagnostics stay out of biographies and controller
observations; actual misinformation consequences remain available to biography
readers and causal inspection.

## Links of the society

`experiments/deep-sim/links/` holds one overlay per link of the society's causal chain (muster briefing, guild pool, guild
combat support, quartermaster issue, deed and reliability terms in proposal replies, gossip), each with its question in a
header comment. `experiments/deep-sim/links.json` is a `matrix` plan over the standard batch world (the exercise overlay,
three floors, 180 days, seeds 1, 2 and 42) with the baseline and one candidate per overlay:
`worldlab matrix experiments/deep-sim/links.json`. The switches are `withhold-*` keys of `tuning` (zero as shipped), the
guild `pool-capacity` (zero is no pool) and the quartermaster standard's `effect` (zero units).

`experiments/deep-sim/off.kdl` switches every capability of that work off at once (so far incidents, by
`incident-limit 0`, and incidents in tavern talk, by `gossip-incidents 0`). `experiments/deep-sim/no-incidents.kdl`
switches off incidents alone and `experiments/deep-sim/no-incident-talk.kdl` only their passing in tavern talk. Each is
compared with the shipped pack on the same executable. The other single-capability overlays in that directory and
the plan that runs them (`matrix.json`) are described in [worldlab.md](../docs/worldlab.md#notable-episodes-motive-and-the-other-readers).
