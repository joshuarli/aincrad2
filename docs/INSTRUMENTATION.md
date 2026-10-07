# Inspecting a stalled world

The measurements in this guide describe the frozen pre-story, pre-balance build.
The inspection commands remain available in the integrated build; its new story
recognition and balance rules require fresh evidence before comparing outcomes.
The remaining validation is tracked in [BALANCE.md](BALANCE.md).

The inspection tools explain evaluated gates, current readiness, physical flows,
and changes across paired seeds. They do not require a world to clear floor three.
The examples below use the shipped three-floor pack, 200 people, seeds 1, 2, and
42, and a 200-day cap. The experiments retain their compiled packs, snapshots,
seed results and paired intervals; they do not change authored content.

## A reproducible investigation

Build `worldlab` with `cargo build --profile iteration -p a2-worldlab`, then:

```sh
target/iteration/worldlab batch --content content --seeds 1,2,42 --day-cap 200 -o batches/inspection
target/iteration/worldlab stuck batches/inspection/s1
target/iteration/worldlab stuck batches/inspection/s1 --at 42
target/iteration/worldlab weekly batches/inspection/s1
target/iteration/worldlab why batches/inspection/s1 EVENT
```

`stuck` reads saved state. `--at` requires that exact daily snapshot and never
replays or substitutes another day. Its present-state checks are distinct from
cumulative evaluated gates: a refusal counter cannot identify an individual
candidate, and a past muster does not imply a company is ready now. `why` follows
recorded causal references; use the history page's decision inspection or `trace`
when the question concerns a specific decision. Replay commands verify that the
executable can reproduce the recorded run.

Read the funnel's unit before dividing counts. Repeated candidate evaluations,
calls, attendance obligations, and fights have different denominators. The
formed/called metric compares successful musters with actual calls. Zero trials
give an undefined rate. Sparse omitted counters are reconstructed as zero only
when the metrics establish the matching counter schema and stage availability.

## What the live diagnosis found

The baseline cleared floor one on days 28, 41, and 45, then stalled on days 103,
116, and 120. Deaths were 75, 65, and 57. The frontier in each was Bullbous Bow,
the floor-two field boss. None reached its room or attempted it.

For seed 1, the saved inspection printed:

```text
First shortfall: signers on the last call — 1 available, 3 needed.
people on the floor: 15 / 3 met
people at the requested level: 12 / 3 met
raid calls: 99 / 1 met
companies mustered: 5 / 1 met
boss attempts: 0 / 1 short
```

The last call was closed with a void obligation and its meeting time had not
arrived. This is a present-state shortfall, rather than a claim that those people
historically failed a level check. The causal counters show the broader losses:

| Evaluated gate, seed 1 | Passed / evaluated | Recorded refusals |
|---|---:|---|
| Call candidate | 803 / 27,131 | unknown route 13,693; unknown room 6,538; busy promise 6,029; grouped 32; duplicate 36 |
| Signup candidate | 45 / 3,575 | unknown organizer 2,705; wrong place 523; distrust 122; duplicate 121; late 31; unknown route 28 |
| Arrival obligation | 61 / 109 | busy 26; late 21; another floor 1 |
| Muster evaluation | 5 / 76 | too few signed 65; too few present 6 |

Caller absence was observed 17 times in 76 evaluations; it is not an automatic
veto because a successor can lead. Readiness showed four people knowing a usable
route among the twelve meeting the requested level, and nine with injuries or
lost HP. Organizer knowledge, gathering enough signers, attendance and reaching
the boss room are separate bottlenecks. Raising rewards alone does not remove a
failed knowledge gate.

The weekly series preserves the trajectory: seed 1 had eleven people on floor two
at elapsed day 35, with median level 12. Its final sample had fifteen there,
median level 14, ten hurt and six well-fed. Production remains counted after its
maker dies or changes career; living practitioner counts describe the sample.

## Test a hypothesis with paired evidence

```sh
target/iteration/worldlab ablate --only eating --seeds 1,2,42 --day-cap 200 -o batches/no-eating
```

The eating pilot changed deaths from 75/65/57 to 77/82/69. The median paired
change was +12 deaths, interval [2, 17]. Formed/called changed from 50/29/6 to
35/16/51 permille: median paired change −13, interval [−15, 45]. These three
seeds establish no direction for muster rate. Floor-one clear time changed by
−2 days, interval [−4, 6]. The interval width suggested about eight pairs to
resolve a five-day clear-time change and seven for a seven-death change under
the tool's pilot scaling assumptions. These are planning estimates, not proven
power or guarantees. Constant or very small samples cannot establish seed noise.

The generated scalar sweep changed only Bullbous Bow's `raid-min-size` from 3
to 2. Use its exact selector from the [generated inventory](tuning/README.md), with
`worldlab sweep 'SELECTOR=2..2' --seeds 1,2,42 --day-cap 200 -o OUTPUT`.
The command includes an unchanged baseline and retains the accepted content
variant. Invalid values are reported explicitly rather than clamped.

| Metric | Baseline, seeds 1/2/42 | Minimum two, seeds 1/2/42 |
|---|---|---|
| Calls | 99 / 168 / 148 | 150 / 218 / 198 |
| Musters | 5 / 5 / 1 | 16 / 21 / 16 |
| Formed/called, permille | 50 / 29 / 6 | 106 / 96 / 80 |

The median paired formed/called change was +67 permille, interval [56, 74].
Seed 1 attempted and won the field-boss fight once; the other two did not.
No seed cleared floor two. Deaths changed by +8, interval [−6, 9], an
inconclusive direction. This demonstrates that the local number changes the
intended gate; it does not justify forcing progression or promise that other
blocks disappear. The sweep is an experiment, not a shipped balance change.

The neutral ablation reproduced all final hashes and semantic metrics. All real
baseline and variant runs passed simulation invariants. The independent eating
and scalar experiments reproduced the same baseline hashes for each seed.

## Evidence and storage boundaries

Gate counts and classified flow ledgers live in `World` and are bounded by fixed
domain enums and pack cardinality. Working decision counts are reused and drained;
they have no causal meaning and are excluded from snapshots. No controller sees
these diagnostics. The ledger records actual creation and removal at the mutation
site, and `validate_invariants` compares ingress minus losses with every physical
holding. Transfers between people and estate retention are not new ingress or
loss. Material conversion records both consumed input and actual accepted output;
reserved batch containers remain holdings until returned or discarded.

The history economy uses classified money sources and sinks, with no inferred
remainder. Per-kind physical flows are available through the analysis ledger and
weekly JSON. Money in dead estates is explicitly included in total holdings.
The weekly file stores initial state, weekly boundaries and one replaceable final
tail; repeated interactive saves do not add a row per input. Readers verify
identity, checksums, cadence, every holding balance, cumulative ledger and final
world hash. Snapshot format 34 and run format 9 require regeneration of older runs.

The three baseline weekly files occupied 37,474, 42,878 and 42,835 bytes for runs
ending on days 103, 116 and 120. Global/boss gate state plus reusable scratch was
55,112 bytes; the physical ledger adds 72,912 bytes. The seed-one peak state bound was 19,086,535 bytes against
18,958,511 before instrumentation: +128,024 bytes, approximately 0.675%, including
the ledger. These are native allocation-bound measurements; disk rows are outside
simulation state. See [architecture.md](architecture.md) for the storage budget
and [worldlab.md](worldlab.md) for exact command contracts and weekly columns.

Three sequential, alternating native timing pairs used seed 1, the same pack,
200 people and the 200-day cap. All performed 170,356 decisions. Baseline times
were 85,669 / 85,504 / 84,907 ns per decision; instrumented times were
85,997 / 86,236 / 86,499. The medians are 85,504 and 86,236: approximately
+0.856%, within the one-percent budget at the measured median. Individual
paired increases ranged from 0.383% to 1.875%, so this small measurement does
not establish a guaranteed upper bound across machines or runs. Peak state
was identical within each build across these pairs. Builds and other simulation
jobs were paused during measurement. This uses the optimized `iteration`
profile for relative instrumentation cost; it does not establish the separate
release speed gate or a fourfold improvement.
The three separate processes produced identical final hashes within each build.

The [tuning inventory](tuning/README.md) is generated from authored numbers, compiler
perturbations and native read-site evidence. It distinguishes proved mappings,
uncertain readers, invalid perturbations and unmeasured effects. Only the local
raid minimum above has a measured scalar effect in this inspection pass; the
other numbers are not claimed inert. No exhaustive scalar sensitivity campaign
or third-floor success is a completion gate for this work.
