# Recipe membership and native Steadiness reads

The frozen updated baseline and candidate use shipped content, one worker,
200 players, three floors and a 90-day cap. The source commit is `87432132`;
both producers retain their complete source copies and patches. The baseline
includes only the test that reproduces stale book membership; the candidate
includes the implementation and fixture corrections described below.

| Producer | Compiled code identity |
|---|---|
| Updated baseline | `a81401f7f45c1ed62cbca7450f999c7d1f09cdb360a2780b3f8894f1344ba0fa` |
| Performance candidate | `47c995e246433998f5e7b0c51a10d2822281d841c8be1f872beed281f2992b6b` |

## Changes and contracts

Resolved content stores the sorted union of recipe IDs taught by all books.
Prepared model recipe selection and counted native recipe choice use that union
instead of repeatedly scanning every book. Retirement, availability and duplicate
teaches entries retain their existing meaning. The raw `Content::trade_recipe`
query still reads live definitions, including unresolved content and arbitrary
recipe IDs. The new runtime getter requires resolution; changing the taught-ID
union requires a rebuild and is rejected by stale-cache validation.

Native personal stat reads reuse the existing Steadiness source masks when
selecting strain thresholds. The raw model and observation reads retain live
definition semantics. Both paths share the same strain calculation, rounding,
Cold handling, early returns and checked failure order. This adds no stat cache,
player fields, dependencies or tuning settings.

The recipe index adds **1,688 bytes per world** in these runs: a 24-byte vector
handle and 1,664 bytes of actual backing capacity. Runtime state is excluded from
pack serialization; world, battle, protocol, run and snapshot formats are unchanged.

## Paired results

| Seed | Baseline simulation, ms | Candidate simulation, ms | Reduction | Floor 3 clear day |
|---:|---:|---:|---:|---:|
| 1 | 15,322 | 11,478 | 25.1% | 32 |
| 2 | 13,292 | 9,809 | 26.2% | 28 |
| 42 | 13,557 | 9,295 | 31.4% | 28 |

Every paired final world hash agrees. All saved chronicles, input logs, snapshots,
compiled packs, biographies and story artifacts are byte identical. The twelve
changed files are evaluation/metrics, producer metadata, peak-state reports and
passive tuning traces; the shared index changes allocation accounting by exactly
1,688 bytes in each seed. The ordinary comparison report shows unchanged funnel
and behavior readings.

Two additional alternating baseline/candidate repetitions of seed 42 confirm the
timing result without concurrent builds or replays:

| Repeat | Baseline simulation, ms | Candidate simulation, ms | Reduction | Whole command baseline/candidate, s |
|---:|---:|---:|---:|---:|
| 1 | 13,534 | 9,192 | 32.1% | 43.70 / 32.67 |
| 2 | 13,597 | 9,227 | 32.1% | 43.91 / 32.79 |

Whole command timing includes saving and batch evaluation; it is separate from
the simulation timer. These measurements cover the combined change, not each
component's individual contribution. They do not establish a five-second limit
for this campaign: the documented speed gate concerns 100 players to first clear.
The earlier tenfold and separate 90-day performance gates remain waived.

## Verification and limits

The book-membership regression failed before implementation. Focused checks pass:
three content tests, all 15 model tests, two agent recipe/diagnostic equivalence
tests and all 22 condition tests. Two existing fixtures needed correction: the
remedy reload fixture lacked its item definition, and the sleep-only world fixture
left gas-trap conditions enabled. The latter failure was reproduced with the old
raw native stat path before isolating sleep from trap conditions. Assertions and
production trap behavior remain intact.

The updated baseline has complete three-seed health coverage and no invariant
failures. Sampled counted state is below 393,216 bytes per player; encoded history
is 1,568–1,717 bytes per player-day. This is sampled allocation evidence, not an
instrumented peak or RSS measurement.

Artifacts are under `.work/rebased-qualification-20261008/`: `yuto-baseline`,
`performance-candidate`, their verified matching library snapshots, and
`performance-paired-repeat/results.json`. Frozen manifests record executable,
source, authored-content, saved-file and library hashes. No fresh qualification
seeds were consumed. Guild contribution remains unproven: separate exact fight
audits found no entering recipient commands and no measured combat benefit from
the two carried standard statuses. Campaign progression continues from that gap;
these performance results do not qualify five or ten floors.
