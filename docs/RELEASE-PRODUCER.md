# Cardinal release producer

Cardinal compiles the six packs together and freezes them as a release directory
([RELEASE-FORMAT.md](RELEASE-FORMAT.md)). Releases are laboratory artifacts: a clean Git checkout is
provenance, not production approval, and source archives need no Git. `make release` wraps `release build`
(`RELEASE_OUT=`, `PLAYERS=`, `FLOORS=`).

```text
a2-cardinal release build DIR --out OUT [--calibration PROFILE] [--overlay PATH]... [--players N] [--floors N]
a2-cardinal release inspect OUT [--json]    verify payloads; print manifest, recipe, calibration report
a2-cardinal release verify OUT              inspect, plus the current engine descriptor must match
a2-cardinal release diff LEFT RIGHT [--json]  identified profile, effective-pack, definition and provenance changes
```

`DIR` supplies the world, battle and narration sources together. Calibration profiles and the
`calibration` subcommands (`export-default`, `validate`, `schema`, `catalogue`, `grid`) are described in
[TUNING.md](TUNING.md).

## What a build does

- **Calibration.** The profile (`--calibration`, else the baseline `CALIBRATION`) is validated before world
  and battle compilation and retained in the effective-calibration report with its framed digest. The
  producer performs no retuning; the loader never reapplies the report.
- **Population and floors.** `--players N` and `--floors N` are applied to the world before dependent
  packs compile. Population keeps the authored cast truncation and fails if it is below the authored
  players or above the generated names. Floor selection keeps the built floors through N, keeps all
  definitions and IDs, and rebuilds runtime indexes and boss ordering. Both are frozen into the artifact,
  not changed after loading.
- **Overlays.** `--overlay` may repeat and its order is authoritative. World patches and story overlays use
  the compiler's existing semantics; battle and text overlays fail explicitly because those compilers
  have no patch semantics. Ordinary builds record no development transform.
- **Provenance.** Sources are recorded under logical `world/`, `battle/`, `narration/` paths and ordinal
  overlay paths, never absolute ones. Digests cover KDL and codex SVG inputs; generated ID locks are
  excluded. Symlinks inside source trees are rejected so the copied input closure is explicit.

## Staging and publication

Sources are copied into a private disposable directory, so authored `ids.lock` files are untouched on
success and failure. Publication writes and re-loads a complete artifact in a private sibling directory,
then renames it onto the output path. An existing output path (even identical, even an empty directory)
is rejected. A sibling lock directory, created atomically, serializes cooperating producers; a busy lock
fails immediately with `ReleasePublishBusy`, with no waiting or retry. A crashed publisher can leave a
clearly named staging directory or lock that needs inspection before removal. The boundary assumes a
local filesystem and cooperating publishers and does not defend against a hostile writer in the output
parent. The output has no run seed or mutable world state.

## Library entry points

`a2_cardinal::release::compile_release(BuildOptions, &EngineDescriptor) -> LoadedRelease` returns a
validated release with its staging already removed; `build_release` adds publication. `BuildOptions`
names independent world, battle and narration directories, ordered overlays, optional `u16` population,
optional `u8` highest floor and an optional calibration profile. Source-based consumers (Worldlab with the
`authoring` feature) call the same entry point with their own engine descriptor, so source and artifact
execution converge on one complete pack set. `build_inputs` describes retained sources for an authoring
operation that transformed an already compiled pack.

Producer behavior is pinned by `crates/cardinal/src/release/tests.rs` (relocated byte equality, overlay
order, locks preserved after a late facet failure, population truncation, existing-output rejection,
concurrent and busy publication, dangling destination symlink, unsupported facets, readable report).
