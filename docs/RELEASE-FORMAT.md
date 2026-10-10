# Release format

`a2-release` (`crates/release`) defines the immutable directory artifact that Cardinal produces
([RELEASE-PRODUCER.md](RELEASE-PRODUCER.md)) and Worldlab consumes ([RELEASE-WORLDLAB.md](RELEASE-WORLDLAB.md)).
It depends on no Cardinal, Worldlab, analysis or simulation code. Pack owners keep their own encodings and
version constants; packaging changes neither a pack format nor the causal world hash.

The directory holds exactly these nine regular files and nothing else (no symlinks, nested directories,
compression or extra files). Roles are a closed roster, in identity order; each path is the fixed filename.
Every format constant below is the version a reader enforces; the code is the table of record.

| Role | Path | Version constant |
| --- | --- | --- |
| manifest | `release.json` | `a2_release::RELEASE_FORMAT` |
| build-inputs | `build-inputs.json` | `a2_release::BUILD_INPUTS_FORMAT` |
| effective-calibration | `effective-calibration.json` | `a2_release::EFFECTIVE_CALIBRATION_FORMAT` |
| world | `content.pack` | `a2_content::PACK_FORMAT` |
| battle | `battle.pack` | `a2_battle::pack::BATTLE_PACK_FORMAT` |
| narration | `battle-text.pack` | `a2_battle_text::pack::NARRATION_FORMAT` |
| story | `story.pack` | `a2_story::STORY_FORMAT` |
| codex | `codex.pack` | `a2_content::codex::CODEX_FORMAT` |
| telling | `telling.pack` | `a2_content::telling::TELLING_FORMAT` |

Build provenance outside identity (timings, logs) belongs beside the directory, not in it.

## Manifest and identity

`ReleaseManifest { release_format, release_id, core }`. `core` is `ReleaseCore { engine_requirement:
EngineDescriptor, origin: ReleaseOrigin { class, recipe_digest }, entries: [PayloadEntry] }`. An entry is
`{ role, path, length_decimal, blake3, format_version }` and entries follow the role order of the table
(the eight payload roles; the manifest does not list itself). `EngineDescriptor` is
`{ engine_contract_version, semantics_source_id, required_causal_features, supported_time_contract }`.
Fields are exact: unknown, missing or duplicate keys (recursively, after escape decoding) are refused, and
a parser must consume its whole input. Optional fields may hold `null`.

- `Digest`: 32 bytes as 64 lowercase hex characters. Lengths are canonical decimal strings (no sign, no
  leading zero except `"0"`, within `u64`). Causal feature names are nonempty, sorted, unique.
- **Release ID** is BLAKE3 over `aincrad2-release-core-v1`, one NUL byte, then the canonical core JSON.
  The manifest's own byte digest is separate: it identifies the retained `release.json` bytes. Payload
  digests cover each file's exact bytes.
- **Canonical JSON** follows [RFC 8785](https://www.rfc-editor.org/rfc/rfc8785.html) on an integer-only
  schema: keys sort by UTF-16 code unit, arrays keep order, no whitespace, no Unicode normalization,
  integers within +/-(2^53-1). The encoder rejects floats and larger integers, and is not a general RFC
  8785 implementation; file lengths and wide calibration inputs are strings. Tests pin literal bytes.
- **Origin class** is closed to `authored`. There is no legacy import; an `imported-legacy` label is
  rejected. Preserved older runs need their preserved executable.

## Recipe and calibration report

`BuildInputs` (`build-inputs.json`): `format`, `sources`, ordered `overlays`, `calibration_digest`,
optional `players` and `floors`, optional `development_variant`, and `producer`. A source is
`{path, blake3}` with a safe logical repository-relative path; sources in a group are sorted and unique.
An overlay group is `{name, sources}` and the outer overlay order is preserved. The recipe digest
(`origin.recipe_digest`) is BLAKE3 of the canonical `BuildInputs` JSON.

`ProducerIdentity`: `semantics_source_id`, `producer_source_id`, optional `source_commit`, `dirty`,
`toolchain`. Without Git, `source_commit` is null and `dirty` claims no clean provenance; both source
digests are still computed from bytes. Dirty artifacts are laboratory artifacts: this format supplies no
production qualification or publisher trust.

`EffectiveCalibration` (`effective-calibration.json`): `format`, `calibration_digest`,
`calibration_identity_hex`, `calibration_description`, the complete typed `profile` with its
domain-separated `profile_digest`, `world_fingerprint`, `battle_fingerprint`, effective `players` and
sorted effective `floors`. The identity hex is all of `Calibration::identity_bytes()` and must hash to
`calibration_digest`, which must equal the recipe's. Fingerprints, population and floor roster must match
the packs, and explicit `players`/`floors` in the recipe must match the frozen population and highest
floor. The description is deterministic pretty Debug output for review (nonempty, within the JSON payload
limit); it is informational, not a parse-stable input. The report is never reapplied to loaded content.

`DevelopmentVariant` is `{format, baseline_world_overlays, numeric_override, disabled_subsystems}`, a
closed record of laboratory transforms already applied to the frozen packs. The loader never executes it.
`numeric_override` is `{canonical_selector, value_decimal}`: a bounded selector ending in `.arg[index]` or
`.prop[name]` and a canonical signed-`i64` string. Disabled subsystems are the `Subsystem` enum
(`eating`, `leisure`, `medicine`, `shelf`, `styles`, `cast`, `gossip`); duplicates are rejected and
order is kept. Ordinary builds record null. `baseline_world_overlays` holds the ordered source groups of
the baseline world that compiled the shared battle and narration packs; top-level `overlays` describe the
candidate world. Transforms apply in this order: source overlays, numeric override, population/floor
selection, subsystem removal.

## Engine compatibility

`tools/engine_identity.rs`, invoked by the release crate's `build.rs`, emits two digests.

- **Semantics source ID** (`EngineDescriptor::semantics_source_id`): sorted logical paths, framed lengths
  and bytes of every `.rs` and `.toml` file in the crates listed in `CAUSAL_CRATES` (that list is
  authoritative), plus the root `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`,
  `docs/NUMERIC-ENVELOPE.md`, `.cargo/config.toml` when present, the identity helper itself, the rustc
  version, encoded rustc flags, the Cargo target triple and the empty causal feature set. No absolute
  path, clock, Cargo profile or Worldlab `authoring` switch enters it. Editing the numeric envelope
  document therefore changes engine identity.
- **Producer source ID** extends that closure with the `PRODUCER_CRATES`. Worldlab's one declared
  battle-template alias is identified by its link path and destination plus the target files' bytes;
  retargeting it or adding any other source symlink fails the build.

Commit and dirty status are supplementary provenance, not part of the semantics digest. Source archives
without Git remain describable. Cross-profile equivalence still needs recorded parity evidence; identical
source identity is not proof of it.

The causal feature set is empty: the optional simulation features only instrument allocation and memory.
A future causal feature must enter both the identity input and the runtime descriptor. The time contract
is `a2_release::TIME_CONTRACT` (checked `u32` minutes plus a validated sub-minute fraction below 60,000
ms). Authoritative loading compares the complete descriptor with the host's; matching pack formats alone
never establish matching engines. The executable's own digest is a separate run-metadata field.

## Bounded loading and validation

Acceptance limits are the constants in `crates/release/src/lib.rs`: `MAX_MANIFEST_BYTES`,
`MAX_JSON_PAYLOAD_BYTES`, `MAX_PACK_BYTES`, `MAX_TOTAL_PAYLOAD_BYTES` and `DECODE_LIMITS` (items per
container, items across all six packs, decoded string bytes, nesting depth). They bound loading; they
are not simulation capacities. Byte size alone does not bound cardinality, which is why the decode
budget exists.

Order of work: bound and parse the manifest; verify strict schema and core identity; check the exact
regular-file roster; read each payload within its bound; check length and digest; decode the same retained
buffers. No file is reopened between hashing, decoding and archival copying. Every pack decoder must
consume its whole body and keeps its own magic, format and embedded identity checks.

`a2_base::decode` ignores untrusted container size hints, charges actual elements (options, newtypes,
enum variants and zero-size elements included) before constructing them, and shares cardinality, string
and depth budgets across packs. Exceeding a limit is a typed failure, never a fallback. It bounds
decoded cardinality and string bytes, not allocator heap.

Validation then runs, always, in full: world integrity and runtime reconstruction; battle structure; the
world/battle bridge (calibration-stamp equality, mirror coverage, equipment families and slots,
conditions, work profiles, boss mappings); and presentation (fingerprints, IDs and shapes, required
narration and telling assets, codex links, reconstruction of the story program). A self-consistent
artifact is not thereby trusted for production.

The artifact root and payloads must be regular filesystem objects; Linux opens payloads with
`O_NOFOLLOW`. The parent directory is a trusted local boundary: there is no portable directory-relative
open, so callers must not publish into an adversarially mutable parent. Atomic publication is the
producer's job.

## API and failures

- `LoadedPacks::new` takes the six owned packs, validates the set and builds the story program. Its
  fields are private so one member cannot be swapped.
- `inspect(path) -> InspectedRelease`: validated packs, metadata and retained verified bytes, without
  claiming this engine reproduces the history. `into_execution(host)` checks the engine descriptor and
  returns `LoadedRelease`; `load(path, host)` does both. `LoadedRelease::from_packs` is the construction
  path for both source authoring and artifact production (there is no source-directory fallback): it
  canonicalizes recipe, report and manifest under the current engine descriptor, then decodes the encoded
  buffers through the same bounded path.
- `write_to` creates a new private directory from the retained bytes; it never overwrites a destination
  or rereads sources. `decode_usage` reports decoded items and string bytes for inspection only.
- `ReleaseError` (`crates/release/src/error.rs`) has a variant for each failure class: unsupported
  release, development-variant or pack format; invalid JSON or manifest; duplicate field or role; missing,
  undeclared or unsafe payloads; input and decode limits; length, digest and core-identity mismatch;
  trailing pack bytes; invalid runtime content; cross-pack link failures; engine mismatch; contextual I/O.

## Ownership and determinism

The world is the sole owner of live simulation state. A `LoadedRelease` owns immutable verified bytes and
the validated pack set; a saved run copies it. These are static inputs, never player observations.
Validation and identity computation read explicit values without observable mutation; filesystem reads,
staging and publication are separate tool operations. Loading performs no calibration, tuning, scheduling
or RNG draws, and execution keeps the world's existing mutation, event and RNG order. Limits fail with
named errors and never drop fields or change gameplay. Local publication is exclusive and atomic for
cooperating producers; it is not a registry or durability protocol.

The deterministic oracle is source-based execution under the same engine. Checks: producer relocation and
overlay tests, codec and validator negatives, source/artifact state comparison, saved-run replay, and the
compiler-free graph guard (`crates/worldlab/tests/consumer_graph.rs`). Legacy import, publisher trust,
production promotion and remote registries are unsupported.
