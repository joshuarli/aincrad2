# Bounded portability qualification (2026-10-10)

The owner requested this bounded check before release-artifact implementation.
Full-year verification is excluded. This register records actual execution;
it does not qualify the complete CI or battle/balance campaign.

## Source and native saved runs

Integrated source: `7170a141218b07781054eeb6c6fb5629ea01b886`, with a new
bounded test in `crates/sim/src/view.rs` only. The initial inspection pin was
`2899eab9`; owner changes advanced the source before the handoff commit.

`/home/josh/.cargo/bin/cargo build --profile iteration -p a2-worldlab`
passed in 3m03s. This is an optimized iteration build, not a release benchmark.
Worldlab binary SHA-256:
`62458b827842ce3b26c997d544c2510a83cb5e70283cc2f40ecd34d04e179eca`.
An initial bare `cargo` invocation failed because Cargo was absent from PATH;
the explicit executable command above performed the build.

For each seed below, the exact run command was:

```sh
target/iteration/worldlab run --seed SEED --players 200 --floors 3 --day-cap 7 -o .work/bounded-portability-20261010/sSEED
target/iteration/worldlab verify .work/bounded-portability-20261010/sSEED
```

All six commands exited zero. Verification starts from the stored genesis,
replays the retained packs/seed/input log and demands the complete final world
hash. It does not normalize away changed world fields or compare against an old
revision's frozen outcome. The saved runs retain six packs, daily snapshots and
authoritative record files. Their exact byte lengths and SHA-256 digests are
recorded in `.work/bounded-portability-20261010/results.json`, with exact commands,
metadata and wall times. The source file manifest and per-command logs are beside it.

| Seed | Run wall seconds | Replay wall seconds | Complete final hash |
|---|---:|---:|---|
| 1 | 7.60 | 5.88 | `7c080317f99a3d35418da3d6472a1b44c343972fd339a903eb441dd7305e874b` |
| 2 | 9.83 | 10.56 | `2c8e26e424afe432359b342031abe07598599c6e732af052cfff47a1d55fb22f` |
| 42 | 14.28 | 7.93 | `8dba512a6228fc84f93bafe096dd96e96eeb89bc6749a44ff05d933080d565d4` |

These wall times include compilation of source content/report work and were
collected alongside the focused test build. They are execution evidence, not
comparable performance measurements.

## Owned views and snapshot resume

The focused command passed:

```sh
/home/josh/.cargo/bin/cargo test -p a2-sim --profile iteration-test --lib view::tests::bounded_native_and_owned_controllers_and_snapshot_resume_agree -- --exact --nocapture
```

One test passed, 1,100 filtered out; execution took 59.30 seconds after a 3m14s
build. `/usr/bin/time -v` recorded 4m13.85s total and 4,096,476 KiB maximum RSS
for build plus test, not a standalone runtime memory measurement. Log:
`.work/bounded-portability-20261010/controller-test.log`.

The test checks seeds 1, 2 and 42, 200 people and three floors, requiring each
trajectory to reach minute 10,080. It performs 2,400 player checkpoint comparisons
at genesis, day one, day seven and resumed day seven. Subjective borrowed,
frozen and owned observations, belief queries, reviews, turns, evidence and traces
agree. Each seed's uninterrupted, segmented and restored/resumed native worlds
have equal decoded persistent structure and identical canonical snapshot bytes;
out-of-snapshot decision records are also compared. The full-year test is unchanged.

| Seed | Chronicle records | Fights | Snapshot bytes | Unfinished-at-cap world hash |
|---|---:|---:|---:|---|
| 1 | 391,218 | 2,418 | 18,122,495 | `5d2ebe89442ada3edbb4d039a75545a06dc1ed1cd6010c290fe263a5817f0581` |
| 2 | 441,601 | 2,425 | 20,290,694 | `b137a9ba66e84daf52187088a9652aa25aee53a1604f7a9b5ff46344432af7e5` |
| 42 | 420,161 | 2,461 | 19,222,764 | `4203351c4b45beee54521e90ef935797289f4a631d4ad01e67c51107000ca141` |

The CLI deliberately marks a run stalled at its stopping horizon; the test leaves
that terminal marker unset. Their hashes therefore describe different terminal
states and are not compared to each other. This establishes current-source
controller projection equivalence and native resume determinism. It does not
claim an independently implemented autonomous owned-controller world kernel,
old frozen-source parity, full-year completion or complete campaign success.

The authorized bounded gate passed, permitting release-artifact implementation.
