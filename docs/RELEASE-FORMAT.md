# Release format 1

`a2-release` defines an immutable directory artifact shared by Cardinal and
Worldlab. It has no normal or build dependency on Cardinal, Worldlab, analysis,
or the simulation. Pack owners retain their existing encodings and version
constants. Packaging alone changes neither a pack format nor the causal world
hash. This document describes the implemented contract; acceptance evidence and
commands actually run belong in the milestone evidence packet.

The directory contains exactly these nine regular files, with no symlinks:

| Role, in identity order | Path | Version owner |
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

Payload roles and paths form a closed roster. Every path is the corresponding
fixed filename. Absolute paths, traversal, nested directories, extra files,
directory entries, duplicate roles, arbitrary hooks and compression are refused.
Build provenance outside identity belongs beside this directory, not inside it.

## Manifest and identity

The Rust schema has these fields, all required unless their type is explicitly
optional:

```text
ReleaseManifest {
  release_format: u32,
  release_id: Digest,
  core: ReleaseCore {
    engine_requirement: EngineDescriptor {
      engine_contract_version: u32,
      semantics_source_id: Digest,
      required_causal_features: [String],
      supported_time_contract: String
    },
    origin: ReleaseOrigin { class: "authored", recipe_digest: Digest },
    entries: [PayloadEntry {
      role: PayloadRole, path: String, length_decimal: String,
      blake3: Digest, format_version: u32
    }]
  }
}
```

`Digest` is 32 bytes encoded as exactly 64 lowercase hexadecimal characters.
Lengths are canonical decimal strings: digits only, no sign or leading zero,
except `"0"`, and within `u64`. Entries follow the role order in the table.
Causal feature names are nonempty, sorted and unique.

Release identity is BLAKE3 over the byte prefix
`aincrad2-release-core-v1` followed by one NUL byte and the canonical core JSON.
The release ID and the manifest's own byte digest are separate: the latter
identifies the actual retained `release.json` bytes, including any whitespace.
Equivalent accepted manifest object orderings produce the same release ID.
Every payload's digest is over its exact complete file bytes.

Canonicalization follows [RFC 8785](https://www.rfc-editor.org/rfc/rfc8785.html)
on the declared integer-only schema. Object
keys sort by UTF-16 code units; arrays retain order; strings use JSON escaping
without Unicode normalization; output has no whitespace. Numbers must be exact
integers within `-(2^53-1)..=(2^53-1)`. Release schema numbers are narrower than
that; file lengths and wider calibration identity inputs are strings. The
encoder rejects floating numbers and integers outside this range. It is not a
general floating-number RFC 8785 implementation. Tests pin literal canonical
bytes, Unicode string escaping, and UTF-16 key order.

All three JSON files reject duplicate keys recursively, including keys equal
after escape decoding. Their typed schemas reject unknown and missing required
fields, and each parser requires complete input consumption. Optional Rust
fields may contain `null`; they do not silently invent provenance.

## Recipe and calibration report

`BuildInputs` contains `format`, `sources`, ordered `overlays`,
`calibration_digest`, optional `players` and `floors`, optional
`development_variant`, and `producer`.
A source is `{path, blake3}` with a safe logical repository-relative path.
Sources within one group are sorted and unique. An overlay group is
`{name, sources}`; the outer overlay order is preserved.

`ProducerIdentity` contains `semantics_source_id`, `producer_source_id`,
optional `source_commit`, `dirty`, and `toolchain`. If Git is unavailable,
`source_commit` is null and the dirty flag does not claim known-clean provenance.
Both source digests are still computed from the actual bytes. Producer identity
includes compiler sources even when an edit happens to preserve emitted packs.
Dirty-source artifacts remain laboratory artifacts; this format supplies no
production qualification or publisher trust.

The recipe digest is BLAKE3 of canonical `BuildInputs` JSON.
`EffectiveCalibration` format 2 contains `format`, `calibration_digest`,
`calibration_identity_hex`, `calibration_description`, the required complete typed
`profile` and its domain-separated `profile_digest`, world and battle fingerprints, effective `players`,
and ordered effective `floors`. The hexadecimal identity records all bytes
returned by the selected `Calibration::identity_bytes()`, including every
selected calibration control. Its digest must match the recipe and its
effective pack identities/population/floor roster must match the six-pack set.
Explicit population and highest-floor selections in the recipe must also match
the frozen population and highest selected floor.
The description is deterministic pretty Debug output from the same selected
typed calibration. It shows control names and values for review, is required
to be nonempty and within the report byte budget, and is informational rather
than a parser-stable input format. The identity bytes remain authoritative for
the selected input. This report never reapplies calibration to loaded content. Detailed mechanics
remain authoritative in the world and battle packs.

`DevelopmentVariant` is a closed record of existing laboratory transforms:
`{format: 1, baseline_world_overlays, numeric_override, disabled_subsystems}`.
Baseline overlays retain the exact ordered source groups used for the baseline
world that compiled shared battle/narration packs. Top-level overlays describe
the candidate world's source recipe. A numeric override records
the resolved `canonical_selector` and its canonical signed-i64 `value_decimal`
string. The selector must be bounded, nonempty, and end in a canonical
`.arg[index]` or `.prop[name]` slot; archive loading does not resolve it against
source. Disabled subsystems are the existing `eating`, `leisure`, `medicine`,
`shelf`, `styles`, `cast`, and `gossip` cases. Duplicates are rejected and the
actual supplied order is retained. Ordinary source builds record null. The
record participates in recipe identity, but the loader never executes a
numeric edit or an ablation: the resulting pack bytes are already frozen.

The origin class is closed to `authored`. There is no legacy import operation;
an `imported-legacy` label is rejected rather than implying reconstructed
provenance. Preserved older runs require their preserved executable.

## Engine compatibility

`tools/engine_identity.rs` is the shared build-time routine invoked by the
release crate's build script. It hashes sorted logical paths, framed path and
file lengths, and current file bytes for all Rust sources and manifests in
base, content, protocol, model, agent, sim and battle. The closure also includes
the root manifest, dependency lock, pinned toolchain, Cargo configuration,
numeric envelope, identity helper itself, actual compiler version, encoded
rustc flags and Cargo target triple. The target distinguishes architecture and
target-dependent configuration even when source files and toolchains match.
The causal feature selection is explicitly empty today: optional
simulation features only instrument allocations or memory. Introducing a
causal feature requires changing both the identity input and runtime descriptor.

The producer digest extends that closure with Cardinal, battle-text, story,
release and Worldlab authoring sources. Worldlab stays outside the causal
engine closure. Its existing battle-template alias is identified by the logical
link path and declared relative destination; every target file's bytes also
enter the producer closure. Retargeting the alias or adding other source links
fails explicitly. Causal source links remain unsupported. Directory and file Cargo rerun directives include additions
and removals. No absolute path, wall-clock time, selected Cargo profile, or
Worldlab `authoring` switch enters engine identity. Cross-profile equivalence
still requires recorded parity evidence; source identity is not proof of it.
Source archives without Git remain describable. Commit and dirty status are
supplementary build provenance, not the semantics digest.

Engine contract 1 uses `checked-u32-minutes-subminute-millis-v2`: checked minute
arithmetic and a validated fraction below 60,000 milliseconds. Authoritative loading compares
the complete descriptor, including causal features and time contract, with
the host. Matching pack formats alone never establish matching engines.
The actual runtime executable digest remains a separate run-metadata field.

## Bounded loading and validation

Current format-1 acceptance limits are:

| Input or decoded quantity | Limit |
| --- | --- |
| manifest bytes | 65,536 |
| each JSON payload | 8,388,608 |
| each pack | 33,554,432 |
| all payload bytes combined | 134,217,728 |
| each decoded sequence/map, including tuple fields | 65,536 items |
| all decoded containers across six packs | 2,000,000 items |
| aggregate decoded string/buffer bytes | 67,108,864 |
| active nested Serde calls | 128 |

These are loader acceptance limits, not simulation capacities. The bounded
portability seed-1 retained packs measured on 2026-10-10 are: world 495,821 B,
battle 187,144 B, narration 159,129 B, story 155,014 B, codex 4,592,891 B,
and telling 82,128 B. The largest encoded payload fits the per-pack bound with
more than sevenfold headroom. A complete producer artifact built with six people
and one selected floor on 2026-10-10 used 327,551 decoded container items and
5,329,982 string bytes, about 16.4% and 7.9% of the aggregate limits. Its release
ID is `5cc552166c178e5b900f22a91c04873239d4dfa66ddbc3b24482bd617f3b5894`;
the producer's build-time engine source ID is
`639904da4928970784fd9ea58a9b2298c77ac463214bdd8589851599074ee1ca`.
The fixture and inspection are retained in `.work/m1-producer-release.a2` and
`.work/m1-producer-inspection.json`. This was an interim implementation artifact
before the required description and development metadata fields were added;
the current strict schema rejects it. It is preserved as evidence of the
executed earlier tests, with the later fixture recorded separately. Byte size alone does not establish
cardinality, and these aggregate measurements do not establish the maximum
individual container size or nesting depth.

The later described artifact `.work/m1-release-described.a2` has release ID
`ed711361c9eccd94c7574f861e7adab4ab695c33d9ddae3797adea07848bd85b`,
engine source ID
`ac6479978395acd474dfd9fda2c25692942f1544ef4bbcac166138cc4df87bef`,
and producer source ID
`d3b9c74706910bf59c4b4d0d6b9947a34392844173ab9dea416d603f55c3589c`.
It records dirty source based on commit
`cd0f5037211990c5d4db5fe44bc7aabbe9210ad7`, rustc
`1.100.0-nightly (574ff7d98 2026-09-14)`, six people and floor 1. Its nine files
total 6,015,881 B, including a 32,626 B calibration description. Its six pack
sizes match the earlier six-person artifact. Bounded decoding measured
327,551 container items and 5,329,982 string bytes for this artifact as well.
This artifact predates the target
identity input and later source integration; tests may inspect it or use its
declared descriptor for loader checks, but it does not establish execution
compatibility with a subsequently rebuilt host.

The loader bounds the manifest before parsing, checks strict schema and core
identity, verifies the exact regular-file roster, bounds payload reads, checks
lengths and byte digests, then decodes the same retained verified buffers.
No file is reopened between hashing and decoding or archival copying.
Each pack decoder requires complete body consumption. All pack owners retain
their magic, format and embedded identity checks.

`a2_base::decode` suppresses untrusted container allocation hints, charges
actual nested elements before constructing them, and shares cardinality,
string and nesting budgets across packs. Options, newtypes and enum variants
participate. Zero-size element types are counted. Exceeding a limit is a typed
failure, not an allocation request or fallback. The budget bounds decoded
cardinality and string bytes; it does not claim an exact allocator heap bound.

World integrity validation precedes indexed runtime reconstruction. Full native
world validation is unconditional for a release, regardless of source metadata
or retired definitions. Battle structural validation precedes bridge checks.
The pure world/battle checker preserves calibration-stamp equality, mirror
coverage, equipment families/slots, conditions, work profiles and boss mappings.
Presentation validation checks fingerprints, IDs and shapes, required narration
and telling assets, codex links, and reconstruction of the checked story program.

The artifact root and payloads must be regular filesystem objects. Linux payload
opening also uses `O_NOFOLLOW` against final-component symlink replacement.
The directory's parent is a trusted local filesystem boundary: this API does
not provide a portable directory-handle-relative open operation against a
concurrently renamed parent. Identity still uses the same bounded bytes read
from each opened file. Callers must not publish into an adversarially mutable
parent directory. Atomic publication belongs to the producer, which builds a
private complete stage before making it visible.

## Shared API and failure types

`LoadedPacks::new` takes all six owned pack values and validates the complete
set before returning private shared pack values and a checked story program.
`LoadedRelease::from_packs` adds canonical recipe/report/manifest bytes under
the current engine descriptor, then applies the same bounded decoding path to
the encoded pack buffers. Both source authoring and artifact production
use this shared construction path. There is no source-directory fallback.

`inspect(path)` returns an immutable `InspectedRelease` with validated packs,
metadata and retained verified bytes. This allows compatible stored content to
be read without claiming that the current engine reproduced its history.
`into_execution(host)` checks engine compatibility and returns `LoadedRelease`;
`load(path, host)` performs both operations. Fields are private and getters
borrow immutable values. `decode_usage` reports aggregate decoded container
items and string bytes as informational inspection measurements; it is not
part of causal state or release identity. `write_to` creates a new private directory from the
retained bytes; it never overwrites a destination or rereads source files.

Typed errors distinguish unsupported release/pack formats, invalid JSON/schema,
duplicate fields/roles, missing or undeclared payloads, unsafe paths, input and
decode limits, length/digest/core mismatches, trailing pack bytes, structural
content failures, cross-pack link failures, engine mismatch and contextual I/O.
Digests detect mismatch; a self-consistent artifact still undergoes every
structural/runtime check and is not thereby trusted for production.

## Ownership and deterministic boundary

The world remains the sole owner of live simulation state. `LoadedRelease` owns
immutable, verified payload bytes and the validated six-pack set; a saved run
copies that retained release. These are authoritative static inputs, never
additional player observations or another owner of the live world.

`validate_runtime`, cross-pack link checks and canonical identity computation
read explicit values and return results without observable state mutation.
Filesystem reads, staging and publication are separate native tool operations.
Validation uses the same retained bytes that were hashed, before indexes are
used or a world is created. Private loaded-pack fields prevent replacing one
member of a validated set. Read-only inspection and engine-authorized execution
have distinct result types.

Compilation preserves ordered overlays and existing development-transform order.
Artifact loading performs no calibration, tuning, event scheduling or RNG draws.
Execution keeps the existing world and battle mutation, event and RNG order.
Build staging lives until publication or failure; decoded data and verified bytes
live with the release, with shared immutable ownership and no recycled handles.

The boundary holds no pending simulation events or decisions. Byte, element,
string and depth limits bound artifact ingestion and fail with named errors;
they never drop a field or substitute gameplay behavior. Runtime storage and
simulation progress retain their existing contracts. Local publication is
exclusive and atomic for cooperating producers; it is not a registry or a
production durability protocol.

The deterministic oracle is the equivalent source-based execution under the
same engine. Producer relocation/overlay tests, codec and validator negatives,
source/artifact state comparisons, saved-run replay and the compiler-free graph
guard check this boundary. Executed counts, storage measurements and supported
build profiles belong in the evidence packet. No throughput or memory advantage
is claimed. Legacy import, publisher trust, production promotion, remote
registries and live-world scheduling changes remain unsupported here.
