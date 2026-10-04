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

External replay preserves the controller driver’s stopping boundary, including
the last external player’s death before queued NPC decisions at the same minute.
Historical `player --at` queries use bounded clock progression.

`compare` reports the median in each batch, the paired median effect and a
deterministic 95% bootstrap interval. Missing metrics stay missing. Absence of
an event category is not evidence that an uninstrumented metric is zero.

The evaluation artifact reports the eight emergence patterns directly from
recorded events and their causal references. It also records native replay,
invariants, chronology size, elapsed simulation time and a conservative bound on owned allocation sizes.
The bound counts content and all world state except chronicle backing. It is
sampled initially, daily and at the end, and excludes allocator overhead,
fragmentation and temporary allocations; it can miss an intra-day peak. Speed gates require a
release build. Cross-target determinism requires `cargo xtask determinism`.
Live Claude play, biography grades and the blind lineup remain explicit
pending gates until the corresponding experiments and reviews take place.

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
```

Each batch already extracts biographies from its first ten seeds and writes
blank `biography-grades.csv` plus pending review status. Inspect
`qualitative-review.json`: fewer than five deaths or survivors in any seed
means the required 100-life sample is incomplete.

After both actual external lives have completed, prepare the human review:

```sh
review_args=()
for seed in {1..10}; do
    review_args+=(--run "batches/final-base/s$seed")
done
python3 experiments/review.py --worldlab target/release/worldlab \
    "${review_args[@]}" \
    --external-run runs/claude-final-hy_c_x5g/life-1:17 \
    --external-run runs/claude-final-hy_c_x5g/life-2:18 \
    --output experiments/final-review
```

The helper requires ten distinct baseline seeds, five survivors and five dead
from each, and exactly two actual external lives that died or survived a clear.
It verifies the external runs using the supplied executable and requires the
same code and content fingerprints across review sources. The lineup pairs
each external life with four heuristic lives of the same survival outcome,
selected from players excluded from the 100-biography sample. It selects and
orders them deterministically and replaces all roster names.
Only `private/answer-key.json` retains controller labels and run provenance.
Give biography reviewers `biographies.txt`, `biography-grades.csv` and the
grading instructions. Give blind lineup reviewers only `lineup.txt`,
`lineup-responses.csv` and the lineup instructions; keep the other material
separate until responses are submitted. All grades and lineup responses remain
blank; generating material does not pass either human gate.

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
or observations are absent. Aggregate misinformation-caused harms remain
unavailable: stale-belief death evidence exists, but all nonfatal harms are not
instrumented as one aggregate counter.
