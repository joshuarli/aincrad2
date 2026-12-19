# Worldlab release inputs and saved runs

Both source and artifact inputs become a validated complete release ([RELEASE-FORMAT.md](RELEASE-FORMAT.md))
before a world is created. The source path calls Cardinal's `compile_release`
([RELEASE-PRODUCER.md](RELEASE-PRODUCER.md)); the artifact path reads only the artifact's retained
verified bytes. Session and experiment commands that take releases are described in
[worldlab.md](worldlab.md).

`run`, `world`, `batch`, `play` and `session` accept `--release PATH`. It conflicts with `--content`,
`--battle-content`, `--battle-text`, `--overlay`, `--profile`, `--players` and `--floors` (even when a
value equals its default) and with every source authoring command (`exercise`, `probe`, `ablate`,
`sweep`, `matrix`, `bench`). Seeds, output, horizon and instrumentation remain run options; population
and floors are producer options already frozen in the artifact.

```sh
worldlab run --release dist/local.a2 --seed 1 --day-cap 1 -o runs/release-1
worldlab summary runs/release-1
worldlab verify runs/release-1
```

## Compiler-free consumer

`cargo build -p a2-worldlab --no-default-features --profile release` omits the default `authoring`
feature. Its normal and build dependency graph excludes Cardinal (`crates/worldlab/tests/consumer_graph.rs`
checks it). Source commands and source retelling options fail with an `authoring` diagnostic. Retained
narration, story recognition, biographies, inspection and replay need no authored source files.
For offline HTML or the full `tools/release_acceptance.py` consumer stage, build
with `--no-default-features --features presentation`. This adds the report
renderer without adding Cardinal.

## Saved runs

`RUN/release/` is the authoritative copy of the manifest, recipe, calibration report and six packs. The
writer copies the bytes the loader verified, never reopening the input artifact or linking to it, so a
moved run carries its release. The run format is `RUN_FORMAT` in `crates/worldlab/src/storage.rs`;
`worldlab.md` describes the directory layout. A run with any other format is refused with an instruction
to use the preserved executable that recorded it; nothing is recompiled or given invented provenance.

`meta.json` carries the run metrics plus a required `release` binding (`ReleaseBinding` in
`storage.rs`): the binding format, release ID, manifest digest and format; the execution identity
(engine descriptor, executable digest, target, toolchain, build profile, and the enabled features from the
closed sorted set `allocation-audit`, `authoring`, `memory-audit`, `presentation`, `sdk`); and the scenario (seed, horizon,
external-controller player IDs, authored profile). The reader checks that the binding names the retained
artifact, agrees with the stored world and metadata, and that the executable digest equals the run's
`code`. Recorded identities need not equal those of the inspecting executable. Snapshot, chronicle,
input-log, floor, story and final-state checks all remain. Packaging changes only `RUN_FORMAT`: world
hashes, `SAVE_FORMAT`, protocol and pack formats keep their semantics.

Read-only inspection validates stored data without claiming this engine reproduces it. Replay,
verification and regenerated choice traces require a matching engine descriptor and still compare replay
against the stored states; a descriptor alone is not reproduction evidence.

## Development recipes

Experiment commands (`ablate`, `sweep`, `matrix`) freeze all six packs of each variant into a release
whose `build-inputs.json` records a `DevelopmentVariant` (field order and transform order are in the
format document). Shared battle and narration packs are compiled from the baseline world first; the
variant's `baseline_world_overlays` record that world's ordered overlay groups (empty for matrix
candidates), and world variants follow their existing compilation order. An explicitly requested no-op is
also identified. The loader reads this provenance and never rebuilds or retunes shared packs.
