# Worldlab release inputs and saved runs

Worldlab's default `authoring` feature preserves source-based development commands.
`run`, `world`, `batch` and `play` also accept `--release PATH`. Both source
and artifact inputs become a validated complete release before a world is created.
The source path calls Cardinal's staged release producer; the artifact path reads
only the artifact's retained verified bytes.

`--release` conflicts with explicit `--content`, `--battle-content`,
`--battle-text`, `--overlay`, `--profile`, `--players` and `--floors`, even when
an option equals its default. Exercise, probe, ablation, sweep and matrix remain
source authoring operations. Seeds, output locations, stopping horizons and
instrumentation remain run options. Population and floor selection are producer
options frozen into an artifact, rather than changes applied after loading it.

```sh
worldlab run --release dist/local.a2 --seed 1 --day-cap 1 -o runs/release-1
worldlab world --release dist/local.a2 --seed 1 --day-cap 1 -o runs/release-world
worldlab batch --release dist/local.a2 --seeds 1,2,42 --day-cap 1 -o runs/release-batch
worldlab play --release dist/local.a2 --as 0 --seed 1 -o runs/release-play
worldlab history runs/release-1
worldlab bio runs/release-1 0
worldlab verify runs/release-1
```

The compiler-free consumer is built with:

```sh
cargo build -p a2-worldlab --no-default-features --profile release
```

Its normal and build dependency graph excludes Cardinal. Source commands and
source retelling options fail with an `authoring` feature diagnostic. Retained
narration, story recognition, history, biographies, inspection and replay do not
need authored source files. Authoring stays enabled by default.

## Run format 19

`RUN/release/` is the sole authoritative location of all six packs, the build
recipe, effective calibration and release manifest. The writer copies the bytes
that the loader verified, rather than reopening the input artifact or retaining
a mutable symlink. Moving the run carries its complete release with it.

`meta.json` retains the existing run metrics and requires a `release` binding:

- `format: 1`, release ID, manifest digest and manifest format;
- actual engine descriptor, executable digest, target, Rust toolchain, build
  profile and enabled consumer instrumentation/authoring features;
- scenario seed, stopping horizon, external-controller player IDs and authored
  profile label, when used.

The saved reader verifies that this binding names the retained artifact and
agrees with the stored world and metadata. The retained executable digest must
also agree with the run's `code` field. Recorded build features are a closed,
sorted, unique list; unknown features fail explicitly. These recorded identities
need not equal the current inspection executable's identity. Existing snapshot, chronicle,
input-log, floor, story and final-state checks remain required. This packaging
changes only `RUN_FORMAT`: world hashes, `SAVE_FORMAT`, protocol and individual
pack formats retain their prior semantics.

Read-only inspection validates compatible stored data without claiming the
current engine reproduces it. Replay, verification and regenerated choice
traces require matching engine semantics and still compare replay against actual
stored states. An engine descriptor alone is not reproduction evidence.

Older run formats, including formats 17 and 18, are rejected before loading their packs
with instructions to use the preserved executable that recorded them. No legacy
run is automatically recompiled or assigned invented provenance.

## Verification status

Implementation tests cover explicit option conflicts in both orders, source and
artifact pack/hash equality, copying retained bytes after an original artifact
changes, relocation and replay, and replay of an actual external-controller input.
The dependency graph test checks normal and build edges with authoring disabled.
Exact commands and executed results are recorded in the campaign evidence; these
examples are command contracts, not a claim that unrun checks passed.


Development experiments retain a versioned recipe descriptor in `build-inputs.json`.
A numeric variant records its resolved authored selector and canonical signed decimal
value; an ablation records the selected subsystems in the order applied. Source overlays
precede a numeric override, population/floor selections follow it, and subsystem
removal follows those selections. An explicitly requested no-op is also identified.
The loader reads this provenance without reapplying any transformation. The producer
source identity includes Worldlab's authoring code separately from causal engine identity.

Shared battle and narration packs for these experiments are compiled from the baseline
world first. The descriptor records that world's ordered overlay groups separately
from the candidate world's overlays, including an empty baseline list for matrix
candidates. World variants then follow their existing compilation order; source
metadata does not cause the loader to rebuild or retune shared packs.
