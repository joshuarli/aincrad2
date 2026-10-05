# Experiments

Use content overlays to ask one concrete question about a cause. A header
comment in each overlay records that question. Compare the same seed sets so
keyed random streams preserve meaningful paired histories.

```
cargo run -p a2-worldlab -- batch --seeds 1..20 -o batches/base
cargo run -p a2-worldlab -- batch --seeds 1..20 --overlay experiments/example.kdl -o batches/variant
cargo run -p a2-worldlab -- compare batches/base batches/variant
```

Each batch stores complete run directories, `metrics.csv`, `metrics.json`, and
`evaluation.json`. Runs contain their compiled content pack, framed external
input log, daily snapshots, final snapshot, chronicle, propagation records and
observed story evidence. Run names are created exclusively to protect earlier
experiments; choose a new output directory for a new result.

The current production content adopts the gentler combat budgets. Use
[`original-difficulty.kdl`](original-difficulty.kdl) for a paired restoration of
the earlier monster/boss budgets. [`easier-floor.kdl`](easier-floor.kdl) and
[`gentler-floor.kdl`](gentler-floor.kdl) are archived diagnostic candidates;
they preserve earlier boss budgets rather than the current smaller-raid balance.
The chosen defaults do
not by themselves establish any acceptance result.

[`social-smiths.kdl`](social-smiths.kdl) tests whether valuing customer contact
keeps smiths available for commission demand. It changes one method's existing
social consideration, preserving prices, recipes, skills and success rates;
it is a diagnostic candidate, not an adopted default.

[`retained-preparation.kdl`](retained-preparation.kdl) halves the per-kind caps
for routine player presence and location beliefs. It tests whether the existing
bounded retention policy leaves room for older world preparation, with no
special protection for beta testers or other controllers. It is a diagnostic
candidate, not an adopted default.

External replay preserves the controller driver’s stopping boundary, including
the last external player’s death before queued NPC decisions at the same minute.
Historical `player --at` queries use bounded clock progression.

`compare` reports the median in each batch, the paired median effect and a
deterministic 95% bootstrap interval. Missing metrics stay missing. Absence of
an event category is not evidence that an uninstrumented metric is zero.

The evaluation artifact checks the three required emergence patterns from
recorded events and their causal references. The three-hop knowledge detector
and the four advanced emergence detectors remain diagnostic. Normal simulation
must clear at least 14 of 20 seeds; first-clear timing variation is reported
without a minimum spread. It also records native replay,
invariants, chronology size, elapsed simulation time and a conservative bound on owned allocation sizes.
The bound counts content and all world state except chronicle backing. It is
sampled initially, daily and at the end, and excludes allocator overhead,
fragmentation and temporary allocations; it can miss an intra-day peak. Speed gates require a
release build. Cross-target determinism requires `cargo xtask determinism`.
Biography grades remain a required pending gate until a reader reviews them.
Deterministic replay of local scripted external inputs also remains required.
MCP play, paid model trials and the LLM blind lineup are optional experiments;
they do not block MVP acceptance.

For the qualitative review, use `worldlab sample <run> --alive 5 --dead 5 --why`
on ten seeds. Grade distinctness, coherence, relationships, knowledge,
material conditions and persistence from 0 to 2. The spec requires a median
sum of at least 8 and fewer than 10% of biographies scoring 4 or less.

`worldlab bench --players 100,1000` appends measurements to `bench.csv`.
`--wasm` uses an already-built `target/wasm32-wasip1/release/a2-runner.wasm`
under wasmtime and checks its hash against the native run before recording it.

Chronicle ranking adds the authored kind base, its optional signed magnitude
curve, the first-event-of-kind rarity bonus, and participant weight times the
number of incoming relationships with nonzero familiarity across distinct
actors. A negative Memory reason adds the authored reversal bonus. Familiarity
is read from the saved run’s current relationship graph. Value IDs receive no
magnitude curve. Biographies collapse events below the median run score while
keeping explicit causal links; summaries rank by descending score then event ID.

After the final binary and content freeze, run paired release batches:

```sh
target/release/worldlab batch --seeds 1..20 --day-cap 365 -o batches/final-base
target/release/worldlab batch --seeds 1..20 --day-cap 365 --overlay experiments/hard-forest.kdl -o batches/final-hard-forest
target/release/worldlab compare batches/final-base batches/final-hard-forest > batches/final-compare.txt
python3 experiments/acceptance.py --batch batches/final-base \
    --batch batches/final-hard-forest --reference-run batches/final-base/s1 \
    > batches/final-acceptance.json
```

During development, run `make probe`. It builds the optimized iteration profile
once, saves a matching executable with the diagnostic batch, and runs fixed
seeds 1, 2 and 42 to day 60 in a new `batches/probe.*` directory. Its compact
JSON report labels the result `diagnostic-not-acceptance`; those elapsed times
do not certify the full release speed gate. Short probes expose changed
behavior and expensive seeds without replacing the final 20-seed experiment.
Each probe preserves its executable and matching KDL sources in the batch
directory. Use those copies for later controller trials so ongoing content
edits cannot invalidate the archived experiment.

`cautious-frontier.kdl` tests whether underestimated uncertainty on long unknown
routes causes underprepared frontier deaths. It preserves the short-route
points (20 minutes → 1 level; 60 → 2) and changes the longer-route estimates
to 90 → 5 and 240 → 6. This changes subjective willingness to travel, leaving
actual combat and XP unchanged. Compare paired seeds 1, 2 and 42 to day 60
using the same saved executable. This is an exploratory diagnostic, not the
20-seed acceptance experiment; inspect deaths, progression and stalled plans
before considering a default change.

The report helper requires a fresh `--reference-run` from the executable used
for the batch. It rejects mismatched source identities, mixed content within a
batch, conflicting saved hashes/timings/populations, duplicate seeds and stale
evaluation evidence. Paired batches must use the same seeds; overlays may
have distinct content fingerprints. It preserves absent metrics and pending
evidence instead of assigning zeroes. The helper reads artifact metadata; it
does not itself replay snapshots or prove the binary matches mutable sources.
Native determinism and replay results come from the saved evaluation; missing
results remain pending. Cross-target determinism, local scripted external replay
and biography review stay pending until separately verified. MCP and paid model
play and the blind lineup are listed as optional, not pending requirements.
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
from each, and the same code and content fingerprints across review sources.
It writes 100 biographies, blank grades, grading instructions and private source
provenance. Grades remain pending until a reader supplies them.

After a human fills all six grade columns in `biography-grades.csv` with `0`,
`1` or `2`, compute the result with the saved-run reference used for the batch:

```sh
python3 experiments/assess_review.py --review batches/mvp-complete-review \
    --reference-run batches/mvp-complete/s1
```

The scorer checks all 100 labels and their saved-run hashes against the current
source and content identity. Blank or partially completed grades remain pending.
It writes a separate `assessment.json`; passing requires a median total of at
least 8/12 and fewer than 10 biographies scoring 4 or lower. It never fills
grades or substitutes generated assessments for a reader's judgment.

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
