# Social and psychological realism evidence

The [implementation report](../../docs/social-psychology/IMPLEMENTATION-2026-10-09.md)
explains the mechanisms, scope decisions, finding closure and limitations.

Reference: `cf7fe2ff5b3f7a807437206c93f6a566ec3d9034`.
Initial candidate: `a090318a1bbc788655bed627f168f14ac35138d4`.
Final production freeze: `2fbe7ade`.
Later commits repair fixtures and read-only karma/prose reports; native actor behavior
is unchanged. The measurement provenance distinguishes source and checkout commits.
No candidate was fitted to the fresh 101–120 outcomes. The initial eight-seed
progression regression was retained.

Use the pinned nightly from `rust-toolchain.toml`, the `iteration` profile and
mold 3.0.0. Build the reference and candidate in separate worktrees:

```sh
RUSTFLAGS='-C link-arg=-fuse-ld=mold' cargo build --profile iteration -p a2-worldlab --bin worldlab --example social_contract_inventory
```

Copy each executable to an immutable path before building a different revision.
Every measurement records its executable SHA-256, source checkout, exact argv,
worker count, per-seed final hash, code identity and effective pack fingerprints.
`contract.json` inventories the full shipped compiled world; three-floor runs
record their separately restricted fingerprints in `metadata`.

```sh
python3 run.py heldout --only candidate --metrics-only \
  --baseline-binary /workspace/scratch/reference-worldlab \
  --candidate-binary /workspace/scratch/candidate-worldlab \
  --baseline-root /workspace/aincrad2-baseline --candidate-root /workspace/aincrad2 \
  --scratch /workspace/scratch/social-final --workers 3
```

`screen` uses seeds 1–8; `heldout` uses 101–120; `timing` uses 1–3.
All use 200 players, three floors and a 30-day cap unless explicitly overridden.
`gossip` switches only gossip off, with seeds 1–3. `support` sweeps helper fatigue
0, 12 and 24 with the same seeds. Both interventions use a 10-day cap in the
recorded commands. The `--metrics-only` batch option preserves all saved states,
inputs, invariant checks and measurements, and skips optional biography and
assessment reports. The reference predates this option.

Run `determinism.py --help` for the repository's five default native seed pairs
and battle digest pairs. These default 365-day, all-floor engineering runs and
the year-long owned/native fixture are not larger-population campaign qualification.

`validation.py` compares final workspace test names with a pristine full-workspace
execution and maps the 40 required cases to actual fixture results. `summarize.py`
produces distributions and paired outcomes. Numeric divisions here are offline
analysis; causal Rust remains integer-only. Full measurement records may be stored
as `.json.gz`; the summary script accepts both compressed and plain records.

Large saved runs remain under `/workspace/scratch`. `compact.py` removes optional
daily checkpoints only after a completed run has its metadata, initial and final
states. It retains inputs, packs, chronicle, and floor checkpoints needed for replay.
Memory measurements are sampled conservative owned-state allocation bounds, not
RSS or proof of an unsampled maximum. Concurrent batch timing is not a speed gate;
the separate `timing.py` run alternates reference/candidate for each of seeds 1–3,
uses one worker and runs without concurrent experiments or builds.


Run quiet performance separately after all other native jobs finish:

```sh
python3 timing.py --baseline-binary /workspace/scratch/reference-worldlab \
  --candidate-binary /workspace/scratch/candidate-worldlab \
  --baseline-root /workspace/aincrad2-baseline --candidate-root /workspace/aincrad2 \
  --scratch /workspace/scratch/social-quiet-timing
python3 summarize.py
```

`timing.py` saves each completed seed immediately and resumes completed saved runs
from their metadata instead of rerunning them. Its native elapsed clock excludes
persistence, annotations and summaries; elapsed per decision includes world
resolution and the changed decision mixture. `provenance.json` records hardware,
compiler and linker. Compressed proof logs retain both pristine failures and
focused rechecks. `SHA256SUMS` binds the submitted artifacts.


The final implementation is functionally covered but not macro-qualified: the
fresh candidate clears Floor 3 in 0/20 runs, versus 13/20 reference runs. Broad CI
retains 72 pristine workspace failures and two pristine battle-check failures.
These failures and the runtime increase remain visible in the implementation
report; no outcome quota was used to conceal them.


The completion follow-up extends already-inspected seeds 101–103 to a 90-day cap
without retuning the frozen candidate. All three clear Floor 3 on days 36, 33 and
47 respectively. `completion-review-90.json.gz` and the focused review logs retain
this diagnostic evidence; it is not a fresh qualification sample. Per-floor totals
in `results.json` use numbered floor records, not assumed positional boss IDs.
