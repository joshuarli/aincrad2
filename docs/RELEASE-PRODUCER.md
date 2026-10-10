# Cardinal release producer

`a2-cardinal release build content --out dist/local.a2` compiles a complete
six-pack artifact. `release inspect dist/local.a2 --json` verifies its payloads
and prints its manifest, deterministic recipe, and generated calibration report.
`release verify dist/local.a2` additionally checks the current execution engine.
All releases created here remain experimental laboratory artifacts. A clean Git
checkout is provenance, not production approval; source archives need no Git.

World, battle, narration, story, codex, and telling are frozen together. The
producer supplies the existing `CALIBRATION` explicitly; it performs no retuning.
`--players N` and `--floors N` apply the existing Worldlab selections to the world
before dependent packs compile. Population changes preserve the existing authored
cast truncation. Floor selection retains the built floors through N, retains
content definitions and IDs, and rebuilds runtime indexes and boss ordering.
The calibration report records the complete identity, readable parameter names
and selected values, and the resulting packs. The loader never reapplies it.
Ordinary builds record no development transform; retained ablation and sweep
metadata belongs to the existing authoring experiments.

`--overlay PATH` may repeat; argument order is authoritative. World patches and
story overlays use the existing compiler semantics. Battle and narration overlay
facets fail explicitly because those compilers have no patch semantics. This
also tightens the converged source input path, which previously ignored those
facets. Build provenance uses logical `world/`, `battle/`, and `narration/` source
paths and ordinal overlay paths, never absolute checkout paths. Source digests
cover KDL and codex SVG inputs; generated ID locks are excluded. Symlinked
entries inside source trees are rejected, keeping the copied input closure explicit.

Compilation copies sources into a private disposable directory. Authored locks
remain untouched on both success and failure. Publication writes and validates a
complete artifact in a private sibling directory, then renames it onto the output
path on that filesystem. Existing output paths are rejected, even if identical.
Publication uses a sibling lock created atomically, so cooperating producers never
race a rename. A busy lock fails immediately with `ReleasePublishBusy`; no producer
waits or retries. A crashed publisher may leave a clearly named staging directory
or publication lock that needs inspection before removal. This boundary assumes a
supported local filesystem and cooperating publishers, and does not protect an
output parent controlled by a hostile writer. A preexisting empty directory is
also rejected. The output is reusable and has no run seed or mutable world state.

The library entry point is
`a2_cardinal::release::compile_release(BuildOptions, &EngineDescriptor)`.
`BuildOptions` names independent world, battle, and narration directories, ordered
overlays, optional `u16` population, and optional `u8` highest built floor. It
returns a validated `LoadedRelease`; source staging is gone before the caller
receives it. Source-based consumers supply their own execution engine descriptor,
so source and artifact execution converge on the same complete pack set.

Measured producer evidence, 2026-10-10: the original workspace was based on
`f0ff0e24e11519e2c23da016d9786b3f985e7d95` with uncommitted M1 changes. The
`iteration-test` build emitted engine identity
`639904da4928970784fd9ea58a9b2298c77ac463214bdd8589851599074ee1ca` and producer
identity `d9d3b7eaa684a5efb8e8e8feb70f7dc1eb607c982de3b739ac143a52bb9842fb`.
These identify this measured build, not a later combined integration tip.

The exact focused commands were:

```sh
/home/josh/.cargo/bin/cargo test -p a2-cardinal --profile iteration-test release::tests --lib
/home/josh/.cargo/bin/cargo test -p a2-cardinal --profile iteration-test the_bridge_check --lib
/home/josh/.cargo/bin/cargo test -p a2-cardinal --profile iteration-test --bin a2-cardinal
target/iteration-test/build/a2-cardinal/5060cb58bd54b089/out/a2_cardinal-5060cb58bd54b089 --exact calibrate::tests::paired_exported_battle_uses_the_effective_world_boss_kind
target/iteration-test/build/a2-cardinal/5060cb58bd54b089/out/a2_cardinal-5060cb58bd54b089 --exact calibrate::tests::layered_battle_compilation_applies_multipliers_once_and_checks_profile_identity
/home/josh/.cargo/bin/cargo build -p a2-cardinal --profile iteration-test --bin a2-cardinal
time target/iteration-test/a2-cardinal release build content --out .work/m1-producer-release.a2 --players 6 --floors 1
time target/iteration-test/a2-cardinal release verify .work/m1-producer-release.a2
target/iteration-test/a2-cardinal release inspect .work/m1-producer-release.a2 --json > .work/m1-producer-inspection.json
```

Results: nine producer tests passed in 8.10 seconds; five existing bridge tests
passed in 3.10 seconds; five CLI tests passed; both existing calibration linkage
tests passed. Producer tests cover relocated byte equality, overlay order, a late
facet failure preserving authored locks, population cast truncation, preexisting
output rejection, concurrent equal and different inputs, busy publication locks,
and a dangling destination symlink. Explicit unsupported facets include an empty
text overlay. Checked-in `content/` remained clean.

The retained release ID is
`5cc552166c178e5b900f22a91c04873239d4dfa66ddbc3b24482bd617f3b5894`. Building it
with the prebuilt tool took 1.031 seconds; verifying it took 0.040 seconds. It has
nine files totaling 5,982,189 bytes and 2,538 logical source entries across the
three input scopes. Its frozen population is six, its active floor list is `[1]`,
and it has no overlays. Inspection measured 327,551 decoded container items and
5,329,982 string bytes. These are local tooling measurements, not simulation
performance or a benchmark comparison.

The first producer run exposed a validator rejection of retained higher-floor
content after lawful floor selection. The next run exposed a battle validator
that treated broad stat clamps as attainable computed values. Their owners
corrected those validators; no source content, calibration values, or source
selection behavior was changed to obtain acceptance. Full milestone integration,
source-free consumer operation, replay, and the final combined build remain
separate checks recorded by the campaign evidence.

The subsequent readable-report and development-recipe update was checked against
`cd0f5037211990c5d4db5fe44bc7aabbe9210ad7` with uncommitted M1 changes and
`SAVE_FORMAT=60`. The earlier prototype artifact was preserved; its report lacks
fields required by the revised prototype schema and is historical evidence.

The same producer test command then passed ten tests in 10.52 seconds. The new
report test checks actual parameter names and values, the calibration digest,
world fingerprint, ordinary `development_variant=null`, and staged/read-only
recipe equality. Its strengthened assertion also checks selected
`pacing.raid_notice=2000`, which differs from the neutral default; the focused
rerun passed in 0.88 seconds. A newly traversed, existing Worldlab template alias
initially failed the shared source collector; its owner repaired the declared
alias closure and verified a focused alias/retargeting regression before the
producer rerun.

```sh
/home/josh/.cargo/bin/cargo test -p a2-cardinal --profile iteration-test ordinary_releases_describe_selected_calibration_and_have_no_lab_transform --lib
/home/josh/.cargo/bin/cargo build -p a2-cardinal --profile iteration-test --bin a2-cardinal
time target/iteration-test/a2-cardinal release build content --out .work/m1-release-described.a2 --players 6 --floors 1
time target/iteration-test/a2-cardinal release verify .work/m1-release-described.a2
target/iteration-test/a2-cardinal release inspect .work/m1-release-described.a2 --json > .work/m1-release-described-inspection.json
```

The new retained release ID is
`ed711361c9eccd94c7574f861e7adab4ab695c33d9ddae3797adea07848bd85b`, engine
identity `ac6479978395acd474dfd9fda2c25692942f1544ef4bbcac166138cc4df87bef`, and
producer identity `d3b9c74706910bf59c4b4d0d6b9947a34392844173ab9dea416d603f55c3589c`.
It contains nine files totaling 6,015,881 bytes. The calibration description is
32,626 UTF-8 bytes; the full report payload is 37,120 bytes. Artifact construction
took 1.115 seconds and verification 0.040 seconds. All six pack files are
byte-identical to the earlier fixture. This is intermediate evidence before
later source-identity and engine fixes, not the final combined integration build.

Complete calibration profiles are accepted by `release build --calibration PROFILE`.
The profile is validated before both world and battle compilation; the artifact
retains it in effective-report format 2 with its own framed digest.
`calibration export-default`, `validate`, `schema`, `catalogue` and `grid` provide
the authoring workflow; `release diff LEFT RIGHT --json` reports identified
profile, effective-pack, definition and provenance differences. See [TUNING.md](TUNING.md).
