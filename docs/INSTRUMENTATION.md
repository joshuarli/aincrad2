# Inspecting a stalled world

The inspection tools explain evaluated gates, current readiness, physical flows and
changes across paired seeds. None of them needs a world to clear a floor, and none
changes authored content or the world it reads. Exact syntax and output contracts are
in [worldlab.md](worldlab.md); how a finding becomes a tuning change is in
[TUNING.md](TUNING.md).

## An investigation

```sh
cargo build --profile iteration -p a2-worldlab
target/iteration/worldlab batch --metrics-only --seeds 1,2,42 --day-cap 120 -o batches/inspection
target/iteration/worldlab health batches/inspection
target/iteration/worldlab stuck batches/inspection/s1
target/iteration/worldlab stuck batches/inspection/s1 --at 42
target/iteration/worldlab weekly batches/inspection/s1
target/iteration/worldlab chronicle batches/inspection/s1 --kind raid-announced --from d40 --to d45
target/iteration/worldlab why batches/inspection/s1 EVENT
target/iteration/worldlab player batches/inspection/s1 PLAYER --at d42
target/iteration/worldlab trace batches/inspection/s1 --player PLAYER --from d42 --to d43
```

- `health` prints the balance markers, clear coverage, ranks at clears, casualties,
  raid shortfalls and anomalies for each seed and the batch.
- `stuck` names the first shortfall on the way to the current frontier boss, from
  saved state. `--at DAY` reads that exact daily checkpoint; it never replays or
  substitutes another day.
- `weekly` prints the stored weekly series as JSON (floor, skill, vendor and item
  samples, interval flows, holdings and the price header) without replaying.
- `why` follows the recorded causal references of one event. `player --at` shows a
  person's state at a time (`dN` is day N, a bare number a minute), and `trace`
  regenerates the full scoring of each decision in a window by replaying from the
  nearest checkpoint; replay first verifies that the executable reproduces the
  recorded run.

## Reading the funnel

Each gate tally counts evaluations of one gate (`a2_model::instrumentation`): an
invocation passes or has exactly one immediate refusal reason, kept per boss where the
gate concerns one. Its unit is the gate's own (goal adoptions, evaluations, calls, signup
requests, attendance duties, raid arrivals, resolved fights), so read the unit before
dividing. Repeated evaluations of the same person are separate trials, and a
refusal count cannot identify an individual candidate. Zero trials give an undefined
rate, not zero.

The raid chain for a boss is: desired, call candidate, called, signup candidate,
signup, qualification, arrival, muster, room, attempt, win. Present-state checks in
`stuck` (people on the floor, at the level, knowing a usable route, fit) are distinct
from these cumulative tallies: a past muster does not mean a company is ready now, and
a present shortfall does not prove why an earlier call failed. Organizer knowledge,
gathering enough signers, attendance and reaching the room are separate bottlenecks;
raising a reward does not remove a failed knowledge gate.

## Testing a hypothesis

```sh
target/iteration/worldlab ablate --only eating --seeds 1,2,42 --day-cap 120 -o batches/no-eating
target/iteration/worldlab sweep 'SELECTOR=2..2' --seeds 1,2,42 --day-cap 120 -o batches/sweep
```

Both run an unchanged baseline beside each variant and report paired changes: medians of
within-seed differences with deterministic bootstrap intervals, never differences
between two batch medians. Their pilot estimates of how many pairs would resolve a
change assume square-root scaling and are planning numbers, not power guarantees; a
constant or tiny sample cannot establish seed noise. A local number moves the gate that
reads it (a smaller raid roster raises the share of calls that muster) without promising
that later blocks disappear, and an ablation changes a whole subsystem rather than one
of its modifiers. An experiment is evidence, not a shipped change.

## What is recorded, and where

- **Gate tallies** live in `World`, bounded by fixed stage and reason enums and pack
  cardinality. No controller sees them.
- **The physical ledger** (`a2_sim::ledger`) records each actual creation and removal of
  col, items, stocks and parts at the mutation site, by classified source and sink.
  `validate_invariants` checks that ingress minus losses equals every physical holding,
  including dead estates. Transfers between people are neither ingress nor loss;
  material conversion records both consumed input and accepted output.
- **The weekly series** (`weekly.bin`) stores the initial state, each elapsed-week
  boundary and one replaceable final tail. Its reader verifies identity, checksums,
  cadence, every holding balance, the cumulative ledger and the final world hash.
- **The passive trace** (`tuning.bin`) holds observer records (encounters, episodes,
  sleep, waiting, services, decisions, attainment) that add no causal state and leave
  the world hash unchanged; the balance marker readers and anomaly checks read it.
  Waiting bindability uses `a2_agent::has_bindable_method_view`: an active goal must
  have a method whose considerations pass and whose steps bind to the subjective
  view. It stops at the first such method; utility rank and intention retention do
  not affect this query.
- **Daily checkpoints** (`snapshots/`) anchor `stuck --at`, the marker day columns and
  every replay ([PERF.md](PERF.md)).
