# aincrad2: Release Artifacts, Laboratory Qualification, and Persistent Runtime

**Implementation campaign • 9 October 2026**  
**Suggested repository path:** `docs/RELEASE-RUNTIME-CAMPAIGN.md`  
**Status:** M1 approved by the owner on 10 October 2026. M2–M5 engineering work
is complete; inherited qualification failures and bounded evidence are recorded in
[aincrad2-release-runtime-campaign-status.md](aincrad2-release-runtime-campaign-status.md).
**Source baseline inspected:** `joshuarli/aincrad2` at `5a59259bd14e566cab0d23b0555ed4c6edcdf52e`.  
**First deliverable:** a first-class, immutable aincrad2 release artifact that Worldlab can consume without an authoring tree.

> The laboratory develops and qualifies releases. The production game executes those releases. Both use the same authoritative mechanics. A release contains the rules for producing history, not a successful simulation's predetermined history.

This campaign is intended for a coding agent working through reviewable changesets. Requirements marked **must** are acceptance conditions. Proposed module names may be adjusted to the repository after recording the mapping; responsibilities, invariants, and acceptance conditions may not silently change. Command examples describe the interface to implement, not commands already available at the inspected revision.

This is a source-grounded implementation plan, not a report of executed tests, successful deployment, measured production capacity, or completed balancing. Source references `[R#]` and standards references `[E#]` resolve in the final section. Existing numerical benchmarks and historical audit findings must be rechecked before being used as evidence.

## Contents

1. [Campaign charter](#1-campaign-charter)
2. [Inspected baseline and integration constraints](#2-inspected-baseline-and-integration-constraints)
3. [Non-negotiable invariants](#3-non-negotiable-invariants)
4. [Target architecture and identity model](#4-target-architecture-and-identity-model)
5. [Milestones and dependency order](#5-milestones-and-dependency-order)
6. [M1 — First-class release artifact consumed by Worldlab](#6-m1--first-class-release-artifact-consumed-by-worldlab)
7. [M2 — Explicit calibration and reproducible experiments](#7-m2--explicit-calibration-and-reproducible-experiments)
8. [M3 — Shared deterministic session and nonblocking time](#8-m3--shared-deterministic-session-and-nonblocking-time)
9. [M4 — Resumable live encounters and episode continuations](#9-m4--resumable-live-encounters-and-episode-continuations)
10. [M5 — Durable single-writer realm server](#10-m5--durable-single-writer-realm-server)
11. [M6 — One game interface for browser and MCP](#11-m6--one-game-interface-for-browser-and-mcp)
12. [M7 — Stable content identity and release upgrades](#12-m7--stable-content-identity-and-release-upgrades)
13. [M8 — Battle records, subjective history, and bounded cost](#13-m8--battle-records-subjective-history-and-bounded-cost)
14. [M9 — Qualification, promotion, and operational readiness](#14-m9--qualification-promotion-and-operational-readiness)
15. [M10 — Playable collective-frontier slice](#15-m10--playable-collective-frontier-slice)
16. [Cross-cutting acceptance and failure matrix](#16-cross-cutting-acceptance-and-failure-matrix)
17. [Execution instructions and completion evidence](#17-execution-instructions-and-completion-evidence)
18. [Risk register and deferred work](#18-risk-register-and-deferred-work)
19. [Source and standards register](#19-source-and-standards-register)

## 1. Campaign charter

### 1.1 Product outcome

Establish a clean path from authored content and experiments to a persistent playable realm:

```text
Authoring + explicit calibration + authoritative engine revision
                  |
                  v
       Cardinal builds an immutable release
                  |
                  v
       Worldlab qualifies those exact bytes
                  |
                  v
       Promotion approves a release/build pair
                  |
                  v
   Realm server executes it against persistent state
                  |
          +-------+-------+
          |               |
       Browser           MCP
                  |
                  v
     Reproducible production cases return to Worldlab
```

The final slice is one shared history with continuous character lives, bounded autonomous behavior, late admission, native simulated inhabitants, human controllers, and external agent controllers. Collective frontier progress must not depend on everyone being connected simultaneously.

### 1.2 The immediate outcome

**Milestone one is complete only when an independently built Worldlab executable can run, inspect, and verify a saved run using an aincrad2 release artifact from a directory containing no source content.** The experiment must preserve the existing mechanics and produce the same causal result as the equivalent source-based path under the same engine and inputs.

M1 is not a prerequisite list for a webgame. It is an independently useful shipping change. Do not require a new scheduler, database, language port, browser, hosted service, automated optimizer, or content migration framework before completing it.

### 1.3 Scope

This campaign implements release creation and consumption, explicit calibration, reproducible evaluation, a shared execution facade, nonblocking controller semantics, retained encounters, durable realm execution, a browser/MCP contract, upgrades, recording, performance qualification, and one playable cooperative milestone.

It does not implement all one hundred floors, rewrite the game in another language, introduce a generic scripting VM, guarantee optimal balance, host model inference for every inhabitant, or distribute one realm across machines. It does not replace the cooking or battle-audit campaigns. It integrates their resulting mechanics through versioned releases.

### 1.4 Decisions adopted for this campaign

Use one Rust workspace and one authoritative mechanics implementation. Keep Worldlab as the development laboratory. Keep Cardinal as the compiler. Add a production executable, not a second implementation of the game. Start with local directory releases, then publish the same bytes through a registry or object store. Start production with one simulation writer per realm and PostgreSQL durability. Keep network and wall-clock code outside causal libraries.

For the first live slice, use a wall-paced realm, bounded standing plans, a default seek-safety policy, and tactical interventions rather than mandatory manual input for every attack. An individual disconnection does not pause danger. A realm-wide service outage pauses progression at the last durable horizon. These are explicit gameplay choices to qualify, not claims that current content is already tuned for them.

## 2. Inspected baseline and integration constraints

### 2.1 Foundations to retain

| Inspected component | Existing foundation | Campaign implication |
|---|---|---|
| `AGENTS.md` | Deterministic arithmetic and ordering; subjective agent views; one verb/resolver path; dense pack-local IDs; constrained dependency graph. | Preserve the invariants. Amend documents deliberately when the campaign changes a contract. `[R1]` |
| `crates/cardinal/src/lib.rs` | `compile_with_calibration` already accepts an explicit calibration; overlays have ordered application; compilation validates tables and emits dense locks. | Extend this path. Do not build a competing content compiler. `[R6]` |
| `docs/TUNING.md` | Global calibration is compiled into world/battle packs; runtime loads do not recalibrate old packs. | Release artifacts should freeze those effective values. `[R5]` |
| `crates/worldlab/src/main.rs` | Source compilation, run options, simulation, and report construction are presently interleaved. Population and floor overrides mutate compiled content before dependent packs are built. | Extract one complete loaded-pack boundary. Release mode must not retain hidden source access or post-load tuning mutations. `[R7]` |
| `crates/worldlab/src/storage.rs` | Runs already retain six packs, snapshots/checkpoints, input records, fingerprints, and final hashes. | Reuse the formats and validators; distinguish a reusable release from a particular saved run. `[R8]` |
| `crates/worldlab/Cargo.toml` | Worldlab has an ordinary production dependency on Cardinal. | Add a compiler-free consumption build without first deleting useful authoring commands. `[R9]` |
| Controller and battle design | A shared observation/turn interface and a battle engine with resumable execution exist; the world-level manual path historically blocks and retries episodes. | M3/M4 revise integration, not combat formulas. Confirm exact live code paths before editing. `[R10]` |

The six existing runtime/report pack filenames in run storage are `content.pack`, `battle.pack`, `battle-text.pack`, `story.pack`, `codex.pack`, and `telling.pack`. Preserve those names inside the initial artifact to minimize needless changes. `[R8]`

### 2.2 Existing roadmap conflicts

The inspected vision and roadmap still describe a single-player game, browser-hosted simulation, global lockstep, compressed travel, and terminal runs. This campaign adopts a persistent-server direction for the live product while preserving fast laboratory execution and legacy diagnostics. Update the vision, roadmap, protocol, architecture, and decision log at the milestone that introduces each change. Do not leave mutually contradictory documents as if both described the same production mode. `[R2] [R3] [R10]`

The roadmap also names unfinished portability work. The portability handoff describes a Rust reference implementation, a future port, parallel battle work, and at least one remaining long-run execution failure; it does not claim an entirely clean final gate. This campaign does not make the port a dependency. Treat the existing handoff as an integration constraint, preserve its arithmetic contracts, and reproduce any relevant baseline failure instead of declaring it fixed by packaging. `[R3] [R4]`

### 2.3 Baseline procedure

Before the first implementation changeset, resolve current HEAD, read the current versions of the cited documents, and record differences from the inspected commit. Reuse existing frozen evidence when it applies. Capture focused source-path runs with a small deterministic fixture and a representative shipped-content case. Record engine identity, source/calibration identity, actual commands, exit status, pack bytes, final hashes, and known failures.

The baseline capture is M1 work package 1A, not a separate milestone that postpones the first deliverable. Packaging acceptance does not require solving every existing world-balance problem. Conversely, a pre-existing failure cannot be counted as a passing release-qualification gate.

## 3. Non-negotiable invariants

| ID | Invariant |
|---|---|
| INV-01 | Laboratory and production execute the same authoritative rules, validators, battle engine, and subjective projections. Different controllers or scenario inputs are not different physics. |
| INV-02 | A frozen release cannot be retuned, overlaid, or silently recompiled at load time. A causal alteration produces a new identified release or an explicitly versioned scenario input. |
| INV-03 | Exact replay requires the original compatible engine, release, initial state, and all externally supplied causal inputs in authoritative order. Replay never calls an external model again. |
| INV-04 | Neither network timing nor thread completion order is an unrecorded source of causal ordering. No wall clock, network, filesystem, or database access enters causal mechanics. |
| INV-05 | A release is distinct from a scenario, a genesis state, a living realm, qualification evidence, and deployment configuration. None silently substitutes for another. |
| INV-06 | Artifact integrity, schema compatibility, engine compatibility, and production approval are separate checks. A matching hash is not publisher authorization. |
| INV-07 | Production deployment uses the exact qualified artifact and runtime build. Promotion does not rebuild or modify the artifact. |
| INV-08 | A missing controller never globally blocks a live realm. The selected standing behavior remains valid, legal, and subject to the same rules as other inhabitants. |
| INV-09 | One character and each unique resource have one authoritative owner/execution context. There is no independent database inventory competing with an in-memory simulation inventory. |
| INV-10 | Clients receive subjective information, not the full truth with frontend hiding. Browser and MCP permissions and causal capabilities are equivalent. |
| INV-11 | Retried commands may be delivered repeatedly but produce no duplicated authoritative effect. Reusing a request ID with different content is an error. |
| INV-12 | No client-visible authoritative result is published before its recovery information and receipt are durable. Stale owner epochs cannot commit. |
| INV-13 | A new content layout cannot reinterpret an existing injury, item, queued event, belief, or action as a different definition. Unsupported upgrades fail closed. |
| INV-14 | Watching, recording verbosity, narration, and report rendering do not change mechanics under a fixed input stream. Adaptive controller tests must nevertheless record the presentation version they saw. |
| INV-15 | Structural caps are correctness protections, not balance knobs. Exceeding one is a visible failure or defined outcome, never silent truncation of valid mechanics. |
| INV-16 | Qualification records invalid/missing runs, uncertainty, failed guardrails, and unperformed reviews. It never improves a denominator by deleting failures. |
| INV-17 | Operational overload triggers backpressure or an explicit realm pause, not secretly simpler combat, skipped obligations, or camera-dependent fidelity. |
| INV-18 | Engineering work does not erase unrelated cooking, battle, portability, or content changes. Format changes and behavioral changes are identified separately. |

## 4. Target architecture and identity model

### 4.1 Library and program boundaries

Retain the existing domain crates. Add crates only where a real dependency or public contract boundary exists:

- **`a2-release`**: release manifest types, deterministic identity, bounded loading, pack compatibility validation, and immutable loaded-release handles. It must not depend on Cardinal, Worldlab, analysis, or `a2-sim`. Hosts supply their engine compatibility descriptor. It may depend on the pack-owning crates and the serialization/hash dependencies needed to load them.
- **`a2-runtime`**, introduced in M3: a transport-free session facade over the existing simulation. It owns or explicitly references every additional piece of causal execution state, exposes bounded advancement and normalized command handling, and supports deterministic snapshots. It must not depend on HTTP, MCP, PostgreSQL, wall-clock APIs, or Worldlab.
- **`a2-server`**, introduced in M5: authentication edge, wall-clock pacing, durable ingress, single-writer supervision, storage, publication, and operations. Initially these are modules of one executable/service rather than separate microservices.

Cardinal may depend on `a2-release` to emit artifacts. `a2-release` cannot depend on Cardinal in return. A shared world/battle compatibility checker currently located in compiler code must be extracted into a pure runtime-loadable boundary, not invoked by production through the compiler. Preserve the existing prohibition on battle depending on world simulation.

Worldlab's source-authoring capability can remain feature-gated. Its release consumer and the production server must use the same pack-loading implementation. No test should need to import a production implementation from a CLI `main.rs`.

### 4.2 Distinct objects

**Release:** immutable compiled packs, deterministic recipe/provenance descriptors, and required engine/format contracts. It defines available mechanics and content.

**Engine semantics identity:** a conservative identity of the causal source/dependency closure and required semantics/features. It is not merely a Git branch name or manually unchanged version integer.

**Runtime build identity:** the digest of the executable or container actually tested, with target, toolchain, profile, and feature provenance. Worldlab and server executables are not expected to have identical binary digests; their shared mechanics identity and parity evidence connect them.

**Scenario:** seed, starting population specification where supported, controller mixture, arrival/absence schedule, initial state, termination horizon, and measurement policy. It cannot secretly edit a frozen pack.

**Run/realm:** a particular state and history under a release, including accepted future inputs and in-flight activities.

**Qualification:** an immutable result referring to the exact release, runtime builds, scenario/gate definitions, seeds, and evidence.

**Promotion:** an authorization to use a particular qualified release/build pair in a named deployment channel. It is an external record, not a mutable field appended to the release.

**Deployment:** a promoted pair plus operational configuration and secrets. Secrets, hostnames, wall-clock build timestamps, and transient download URLs are never release identity inputs.

### 4.3 Identity rules

Use BLAKE3 consistently with existing pack identities for the first local artifact. Define and test domain-separated hashes; do not concatenate ambiguous variable-length strings. The manifest uses a documented canonical JSON encoding, with RFC 8785 as the selected canonicalization contract. Bound all numeric fields; encode byte lengths and future large counters as decimal strings when they cross a JSON boundary. Reject duplicate keys before canonicalization. `[E1]`

`ReleaseId` hashes the canonical immutable manifest core. The core includes the roles, relative paths, byte lengths, digests, and formats of every included payload; it does not include its own ID or a digest of the enclosing manifest file. Identity-contributing payloads also must not embed the enclosing ReleaseId or a dependency on its final manifest digest. The outer manifest stores the core and the recomputed ID. Qualification and signatures are detached. This prevents an identity cycle.

A source-root relocation or build timestamp must not alter the core. A changed payload or changed engine requirement must. Report world and battle fingerprints separately so presentation-only releases can be recognized as sharing the same causal packs. Do not claim that equal field values or a semantic diff prove engine equivalence.

For M1, require the running host's engine-semantics descriptor to match the release requirement, with explicit platform/feature support. Include all relevant causal sources and `Cargo.lock` conservatively in the descriptor. Build-profile changes require parity evidence before both profiles are supported; different executable bytes alone are not a reason to fork the gameplay packs. Later production approval pins exact server build bytes.

## 5. Milestones and dependency order

| Milestone | Independently useful outcome | Prerequisites |
|---|---|---|
| **M1** | Immutable release, source-free Worldlab consumption, saved-run verification, compiler-free consumer build. | None beyond repository reconciliation and focused baseline capture. |
| **M2** | Serializable calibration profiles, release-based experiment plans, exact candidate freezing. | M1. |
| **M3** | Shared deterministic session, multiple nonblocking controllers, virtual/wall pacing parity. | M1; profile work from M2 as needed for gameplay settings. |
| **M4** | In-flight encounters and activity continuations, no global battle pause or repeated world-copy replay. | M3. |
| **M5** | Persistent single-writer realm with durable commands, restart recovery, and fenced failover. | M3/M4. |
| **M6** | Generated browser/MCP contract and minimal playable client against the same server. | M3/M5; schema preparation may overlap. |
| **M7** | Stable content identities and tested release upgrades preserving live state. | M1/M2; complete against M4/M5 state shapes. |
| **M8** | Subjective battle records, replay archives, bounded history and delivery costs. | M4/M5; measurement work begins earlier. |
| **M9** | Explicit qualification/promotion gates, packaged deployment, recovery and load evidence. | M2 and completed relevant M3–M8 gates. |
| **M10** | One collective-frontier webgame slice with humans, MCP, natives, late arrivals, and recovery. | M6–M9. |

M1 must merge and be demonstrated before broad scheduler or server work begins. Later milestones can overlap only across explicit contracts. In particular, do not parallelize multiple agents editing the world root, scheduler, and serialization layout without a single integration owner.

## 6. M1 — First-class release artifact consumed by Worldlab

### 6.1 Required demonstration

Build an artifact once. Copy it and a prebuilt Worldlab binary into an otherwise empty sandbox. Make the source content tree unavailable and disable network access. Run a deterministic simulation, render its history, inspect a biography, and verify replay. The run must identify its release. Equivalent source and artifact paths under the same engine must yield equal pack fingerprints and causal hashes. The artifact must remain byte-for-byte unchanged.

The consumer build must also work without Cardinal in its normal/build dependency graph. Merely avoiding a compiler call on one happy path is insufficient proof of architectural separation.

### 6.2 Deliverables and initial layout

```text
release.a2/                         # directory artifact, not a proprietary archive
  release.json                     # core + ReleaseId; strict versioned schema
  build-inputs.json                 # deterministic recipe and logical source digests
  effective-calibration.json        # generated description, never reapplied on load
  content.pack
  battle.pack
  battle-text.pack
  story.pack
  codex.pack
  telling.pack
```

The manifest inventories the two JSON payloads and all six packs. The exact names and accepted roles are closed for release format 1. There are no embedded executables, arbitrary hooks, relative includes, URLs to fetch, mutable `latest` references, or required source files.

A development build provenance record containing wall-clock build time, machine details, or logs may live beside the artifact, outside its identity. Source file names inside deterministic provenance are logical repository-relative paths, never absolute host paths. Ordered overlays remain ordered; do not sort them merely to obtain a stable hash.

The release is reusable across runs. It contains no player-account database, evolving realm snapshot, seed-selected successful history, credentials, or qualification result. An optional genesis bundle is a separate future artifact referring to this release.

### 6.3 Manifest contract

The following is a structural sketch, not valid fixture data; hashes and sizes are generated by the implementation:

```text
ReleaseManifestV1 {
  release_format: 1,
  release_id: Digest,
  core: {
    engine_requirement: {
      engine_contract_version,
      semantics_source_id,
      required_causal_features,
      supported_time_contract
    },
    origin: { class, recipe_digest },
    entries: [
      { role, path, length_decimal, blake3, format_version }, ...
    ]
  }
}
```

`entries` are sorted by a documented role order; roles and paths cannot repeat. Core identity does not depend on JSON object insertion order. Format compatibility is checked against each payload owner's existing format constant, not duplicated manually in several tools. The generated effective-calibration report is informational: payload bytes remain authoritative.

The engine descriptor should come from one shared build-time routine over an explicit conservative input closure. Include causal crates, relevant generated sources, dependency resolution, numeric/ordering contracts, and causal feature selections. Do not use only `git rev-parse HEAD`: dirty source changes and different feature builds must be distinguishable. Source archives without Git must remain describable from file digests. Record a commit when available, but do not confuse it with sufficient behavioral evidence.

For M1, experimental or dirty-source releases are valid laboratory artifacts and visibly labeled. Production approval is not yet available. Unknown provenance cannot be upgraded to trusted merely by renaming a directory.

### 6.4 Producer path

Add the following user-facing commands, following existing CLI conventions:

```sh
cargo run -p a2-cardinal -- release build content --out dist/local.a2
cargo run -p a2-cardinal -- release inspect dist/local.a2 --json
cargo run -p a2-cardinal -- release verify dist/local.a2
```

`build` compiles world content and selected ordered overlays, applies existing calibration and explicitly requested build-time population/floor selections, rebuilds runtime indexes, then compiles every dependent pack against the resulting fingerprints. Reuse existing compilation and bridge-validation code. World, battle, narration, story, codex, and telling must form one validated set.

Until M2 externalizes profiles, capture the current `CALIBRATION` as explicit producer input and export its effective identity/report. Do not change its values in M1. Reuse `compile_with_calibration`; no new calibration algorithm is required. `[R5] [R6]`

The producer accepts `--players` and `--floors` as **build-time** options where current Worldlab semantics require changes to `Content`. Their effects are frozen into the release before dependent packs are compiled. This preserves source-path behavior without pretending these mutations are harmless scenario metadata.

Build in a private staging directory. Validate all packs and manifest references before publishing. The destination must not already contain a different artifact; either reject an existing path or verify that it is the identical completed release. Publish atomically on a supported local filesystem. Never expose a manifest pointing to incomplete files. Clean up or clearly identify abandoned staging directories.

Existing compiler lock-file generation must not leave the checked-in tree partially modified if one facet fails. Use a disposable source staging tree or an explicit collect/validate/write-locks boundary. Retain the established `ids.lock` workflow for authoring, but separate authoring updates from immutable artifact publication. Do not require write access to the release at runtime.

### 6.5 Loader path and validation order

The loader returns an immutable `LoadedRelease` containing validated owned/`Arc` pack values and the manifest identity. It does not retain a source directory for fallback compilation.

Validation order is: bounded manifest read; strict schema and duplicate-key checks; manifest-core identity; fixed file roster and safe relative paths; bounded file reads; expected lengths and byte digests; pack decoding and complete-buffer consumption; embedded format/fingerprint checks; world/battle and presentation linkage checks; host engine compatibility; runtime-cache reconstruction and runtime validation. No partially loaded release reaches `World::new_shared`.

Use the same verified bytes for decoding that were hashed. Do not hash a file, reopen it later, and assume it is unchanged. In format 1, reject symlinked payloads, directory entries in place of files, path traversal, absolute paths, undeclared payloads, duplicate roles, and unsupported compression. Apply explicit input-size and decoded-cardinality budgets; a tiny malformed length field must not request an unbounded allocation. A file-size limit alone is not a decoded-allocation limit.

Hashes detect mismatch; they do not make attacker-controlled packs safe or trustworthy. Runtime structural validators remain mandatory. Production publisher trust is introduced at promotion, not inferred from a self-consistent manifest.

Return typed errors suitable for CLI and tests: `UnsupportedReleaseFormat`, `DuplicateField`, `MissingPayload`, `UnsafePath`, `LengthMismatch`, `DigestMismatch`, `UnsupportedPackFormat`, `PackLinkMismatch`, `InvalidRuntimeContent`, and `EngineMismatch`. Errors should identify the role and expected/observed identity without dumping sensitive content.

### 6.6 Worldlab integration

Introduce an explicit input selector, conceptually `ContentInput::Source(SourceOptions)` or `ContentInput::Release(Path)`. Source input exists only when authoring support is compiled in. Both paths converge into one complete loaded-pack set before simulation or storage begins.

Implement:

```sh
worldlab run --release dist/local.a2 --seed 1 --day-cap 7 -o runs/release-1
worldlab batch --release dist/local.a2 --seeds 1,2,42 --day-cap 7 -o runs/release-batch
worldlab play --release dist/local.a2 --as 0 --seed 1 -o runs/release-play
worldlab history runs/release-1
worldlab bio runs/release-1 0
worldlab verify runs/release-1
```

`world`, `run`, `batch`, and `play` must use the same release path. Relevant inspection commands consume the saved run, which retains its release. `--release` conflicts with source directories, battle-source directories, overlays, compiler-selected narration, exercise/easing profiles, `--players`, and `--floors`. Reject incompatible options before doing work, including explicit options equal to their defaults. Do not silently choose whichever option was parsed last.

Seeds, output directories, instrumentation, and a stopping horizon remain legitimate run options. A day cap bounds the experiment; it is not a claim that the production realm ends then. M1 preserves current terminal-state behavior rather than redesigning it.

Current source code compiles telling/codex during world creation/storage as well as compiling world/battle/story earlier. Remove every such hidden compile from the release execution branch. The complete pack set must be passed through, including telling attached to `World`. `[R7]`

Keep source-based `make run` useful. Provide `make release` and a documented `RELEASE=...` or equivalent path to existing run wrappers without changing the source default silently. Source-based exercises remain explicitly labeled development runs. A release-based exercise cannot apply an easing overlay after load; build an identified experimental release instead.

### 6.7 Compiler-free consumer build

Add a Worldlab `authoring` feature, enabled by default initially, making Cardinal optional. Gate source compilation, retelling from authored directories, sweeps that generate new packs, and other compiler-dependent commands or options. The release-only build retains running, playing, saved-run analysis, and artifact-contained narration.

```sh
cargo build -p a2-worldlab --no-default-features --profile release
```

This build must have no normal or build dependency path to Cardinal. Dev-dependencies may build test fixtures outside the consumer process. A dependency-graph test enforces the boundary. All disabled commands fail clearly rather than reaching source-based fallback code.

The release crate must not depend on Worldlab's storage/report library. Shared pack loading goes downward into `a2-release`, not upward into a tool. Do not gate unrelated mechanics to make the dependency test pass.

### 6.8 Saved runs and archival behavior

Add a versioned release binding to new run metadata: release ID, manifest digest/format, actual execution engine identity, and scenario/run options. Store the complete release beside the run initially so moving the run does not break it. Copy or safe immutable-store deduplication is acceptable; a mutable symlink to a developer's build directory is not.

Choose one authoritative pack location in the new run format. Prefer `RUN/release/` and teach storage to read its pack set. Do not maintain two independent copies that can disagree. Existing storage validation of narration, story, codex, telling, snapshots, and final hashes must remain. `[R8]`

Bump `RUN_FORMAT` for the changed layout. Do not bump `SAVE_FORMAT`, protocol, or pack versions merely because files were packaged. M1 must not add release metadata to the causal `World` hash. The same existing world under the same packs must still hash identically.

Old runs must either load through a clearly separated legacy reader or be rejected with instructions to use their preserved executable. An optional import operation can wrap their actual retained packs as `origin=imported-legacy`; it must not fabricate original build inputs, engine identity, or qualification. No automatic recompile of an old run is permitted.

Preserve reproduction checks that validate replay against stored state. A version string alone is not enough to assert a regenerated trace is historical truth. A consumer may inspect compatible stored data without claiming a new engine has reproduced it; execution and forensic reproduction remain distinct operations.

### 6.9 M1 work packages

| ID | Work package | Required output |
|---|---|---|
| 1A | Reconcile HEAD and capture focused baseline. | Source manifest, existing failures, baseline pack bytes/hashes, commands. |
| 1B | Implement manifest, deterministic identity, and bounded loader. | `a2-release`, format document, malformed-artifact tests. |
| 1C | Implement staged Cardinal release build/inspect/verify. | Complete six-pack artifacts, recipe/calibration export, atomic output tests. |
| 1D | Converge Worldlab source and release inputs. | All required run/play/batch/inspection paths with no hidden compilation. |
| 1E | Bind saved runs to self-contained releases. | New run format, explicit old-run handling, replay checks. |
| 1F | Build Worldlab without authoring. | Dependency-graph guard and source-free integration test. |
| 1G | Document and demonstrate M1. | CLI help, Makefile wrapper, decision entry, complete acceptance evidence. |

### 6.10 M1 acceptance register

| Test ID | Required test and pass condition |
|---|---|
| M1-A01 | Same logical sources, ordered inputs, and producer build in two relocated directories produce identical release cores/IDs and payload bytes. Any existing source-path stamp that defeats this is fixed with a focused regression. |
| M1-A02 | Reordered overlays with different effective results produce different releases; provenance retains actual order. |
| M1-A03 | Equivalent source and release runs in the same executable produce identical world/battle fingerprints, complete causal hashes, and external-input replay results. Compare deterministic artifacts; elapsed timing and output paths are excluded. |
| M1-A04 | An empty-cwd, offline, source-free subprocess can run, batch, play a scripted turn, render history, inspect a biography, and verify its saved run. |
| M1-A05 | The no-authoring executable's dependency graph cannot reach Cardinal through normal/build edges. Its release commands remain functional. |
| M1-A06 | Missing/truncated/tampered/replaced payloads, duplicate keys/roles, unknown required formats, trailing encoded data, unsafe paths, and invalid linkage are rejected before a world starts. |
| M1-A07 | All conflicting source/mutation flags are rejected. Loading a release while the checkout's `CALIBRATION` or content has changed never rebalances that release. Use a compatible host or an explicitly expected engine-mismatch error. |
| M1-A08 | Artifact hashes before and after repeated/concurrent consumer runs match. The producer does not overwrite an existing different release. |
| M1-A09 | Move a saved run and remove its original release directory; inspect and verify still work from retained bytes. |
| M1-A10 | Engine mismatch is rejected for authoritative execution; the manifest does not claim exact runtime-binary equivalence from a matching pack format. |
| M1-A11 | Presentation-only pack changes alter release identity but not the existing causal hashes under the same supplied inputs. Full narration assets remain present for the source-free report. |
| M1-A12 | Producer failure leaves no published partial artifact and no partial committed lock-file changes. |
| M1-A13 | Old-run behavior is explicit and tested; imports do not invent missing provenance. |
| M1-A14 | Unit/graph/CLI integration tests pass, and the milestone integration gate has an actual recorded result. No unrelated balance threshold was relaxed. |

**M1 exit artifact:** a real `release.a2/`, at least one self-contained saved run, a compiler-free Worldlab executable/build identity, and the acceptance report. The first milestone is not complete when only the manifest serializer exists.

## 7. M2 — Explicit calibration and reproducible experiments

### 7.1 Outcome

Make calibration a typed build input and make experiments name finished releases. A developer or search process can propose parameters without editing Rust for each candidate; runtime behavior still reads only compiled effective values.

### 7.2 Calibration profile contract

Retain Rust as the schema owner. Add strict serialization/deserialization and a generated schema for a complete `CalibrationProfile`. Include a profile-format version, all resolved controls, units and validation metadata, and an optional parent profile digest. A sparse edit may be an authoring convenience, but compilation first resolves it against an explicit identified parent into a complete profile. Missing fields cannot silently take the newest code defaults.

Export the current default to a checked-in baseline profile and prove that compiling it preserves current effective gameplay values. If provenance stamps change because the producer contract changed, record that difference separately; do not discard arbitrary payload differences to make a parity test pass. Use both byte comparisons within the new producer and an explicit semantic/state comparison against the archived producer.

Preserve the existing order: authored declarations, ordered overlays, calibrated multipliers, then exact optional overrides. Preserve each field's existing signedness, zero handling, rounding, validation, and world/battle coupling. The profile cannot make invalid authored content acceptable through a compensating multiplier. `[R5] [R6]`

Add a generated parameter catalogue with stable field keys, units, legal range, scope, affected pack, and classification: balance, native-policy weight, observer-only, or structural. Structural limits, RNG tags, ordering rules, ID widths, and schema versions are never optimizer-controlled fields. No second dynamic string-function registry is introduced into the simulation.

Suggested interface:

```sh
a2-cardinal calibration export-default --out calibration/baseline.json
a2-cardinal calibration validate calibration/candidate.json
a2-cardinal release build content --calibration calibration/candidate.json --out dist/candidate.a2
a2-cardinal release diff dist/baseline.a2 dist/candidate.a2 --json
```

The diff reports authored/effective changes, calibration changes, added/removed definitions, format and engine differences, and provenance differences. It does not label two arbitrary implementations semantically equivalent because their numeric tables happen to match.

### 7.3 Experiment contract

An `ExperimentPlan` names release IDs or paths verified to those IDs, runtime-build identities, scenario definitions, explicit seed sets, controller populations, horizons, gate definitions, and required outputs. Give the plan its own digest. Freeze the resolved plan before execution.

Initially, population and floor variations that alter `Content` generate a family of distinct releases using the same recipe/profile. Do not bypass M1 immutability to save compilation time. Later, an explicit `WorldInit` or admission scenario may move genuine initial-state choices out of packs; such a change requires equivalence tests and a documented initializer contract.

Search proposals can use grids, bounded random exploration, or later optimization. Start with a small deterministic grid over a few typed parameters and export every candidate profile. Cheap surrogates may screen candidates; final qualification executes the real engine. A changed native-policy weight is a changed release component, not a hidden test-only improvement.

Keep selection seeds separate from fresh confirmation seeds. Pair baseline/candidate scenarios where appropriate, while recognizing that divergent histories can also diverge in their keyed random draws. Record attempted runs, valid outcomes, invalid executions, timeouts, and missing results separately. No failed run disappears from the requested set. Existing repository balance methods remain the starting point; do not silently replace their gates with a single optimizer score. `[R5]`

### 7.4 Quality dimensions

Evaluate prepared-party combat, native organization, specialist contribution, economic viability, mortality and permanent injury, recovery burden, knowledge quality, frontier progress, and coherent lives. Distinguish a broken frontier from a difficult frontier awaiting preparation. A society does not fail solely because it has not cleared its highest floor within a short development run.

Run ablations carefully: removing a subsystem can expose a bug or alter available choices, not merely estimate its isolated benefit. Preserve frozen prepared-party difficulty bands unless a separately classified difficulty change is justified. Never weaken bosses merely to compensate for a travel, recruitment, or supply-chain defect.

### 7.5 Work packages and gates

| ID | Work package | Acceptance |
|---|---|---|
| 2A | Typed complete profiles and schema. | Round-trip, duplicate/unknown/missing field, range, integer-boundary, and parent-digest tests. |
| 2B | Compiler input and resolved effect report. | Current profile preserves supported behavior; no runtime global calibration reads; both world/battle use the selected profile. |
| 2C | Release-based experiment plans. | Re-run a frozen plan offline from artifacts; every result names release/build/scenario identities. |
| 2D | Bounded candidate generation and comparison. | Every candidate is reproducible; failed candidates retained; fresh seeds not reused for selection. |
| 2E | Qualification evidence skeleton. | Gate pass/fail/incomplete is machine-readable; guardrail failure cannot be hidden by an aggregate score. |

**M2 exit:** at least one baseline/candidate experiment over immutable releases, with a reproducible profile diff and an honest report. A better balance result is welcome, but not required to prove the pipeline.

## 8. M3 — Shared deterministic session and nonblocking time

### 8.1 Outcome

Worldlab and the server can drive the same complete session at different computational speeds. Multiple external characters can have outstanding opportunities without stopping unrelated world events. This milestone intentionally changes controller/scheduling behavior; do not combine it with arbitrary content rebalance.

### 8.2 Session boundary

Introduce `GameSession` in the transport-free runtime. Reuse `World` and existing domain owners. Explicitly account for any additional causal state: authorized future commands, controller generations, decision windows, fallback plans, realm gameplay policy, admission events, and in-flight session operations. Do not scatter this state across unsnapshotted server maps.

Conceptual operations are `observe`, `submit_normalized`, `advance_through`, `checkpoint`, and `restore`. Names may follow the current API. Advancement accepts a simulation horizon and a bounded work budget, returning progress, emitted events, and whether more due work remains. It must be safe to yield between batches. A budget exhaustion does not consume simulated time or change action outcomes.

Separate the legacy `World` hash from a new complete session digest if the root is enlarged. The complete replay digest includes every field that can affect future execution, including pending inputs and authority generations, but excludes transport delivery counters, wall timing, and diagnostic buffers. An equal `World.hash()` is not sufficient if two session mailboxes contain different future actions.

### 8.3 Time representation and hosts

Keep the current integer minute/calendar contract where it applies. Introduce a finer instant for interleaving live battle events. A practical initial representation is `{ minute: SimTime, subminute_millis: u16 }`, with the subminute field validated below 60,000 and all conversion checked. This avoids exposing unsafe large JavaScript numbers and avoids rewriting every duration field immediately. An equivalent checked integer representation is acceptable with identical tests and a documented wire encoding.

The initial live trial maps one world minute to one real minute. Define battle tick duration explicitly in versioned gameplay configuration; start the trial at one simulation second per battle tick. This is a provisional product parameter, not a measured balance conclusion. M4/M9 must report actual encounter durations and reveal conflicts with existing activity budgets before approval. No implicit conversion may be derived from CPU time or renderer speed.

The virtual host advances to scheduled input times or the next needed event as fast as computation permits. The wall-paced host computes a permitted horizon outside the kernel and submits that horizon. Both preserve the same event and input ordering for the same normalized sequence. Rate changes and realm pauses are recorded administrative inputs; individual players cannot accelerate time.

Use a monotonic runtime clock for pacing intervals and explicit persisted anchors for recovery. Civil clock corrections cannot rewind simulation time. Do not infer missed wall time as permission to advance through a service outage.

### 8.4 Decision and cutoff semantics

A standing policy always supplies a legal baseline behavior. A controller may submit an intention for a future legal decision boundary. Opportunities can be announced before that boundary, and close at a specified simulation instant. At the boundary, choose the latest valid authorized intention for that slot according to the recorded order; otherwise execute the standing policy immediately.

A missing answer does not freeze the character or the world. When a newly created hazard offers no advance notice, fallback behavior applies. A deliberate wait/guard action can create time for a later intervention, but its actual time and vulnerability are simulated. Do not create a zero-cost protected pause for an external controller.

Every opportunity has a unique ID, actor/execution context, generation, opening and cutoff instants, relevant state revision, and permitted action category. At an exact cutoff, use a documented ordering rule: only a normalized input assigned before the cutoff settlement event can replace that slot. Record that assignment; client timestamps are not trusted. Test exact ties, delayed processing, retries, and reconnects.

Same-instant event phase order must be explicit. Preserve existing native order wherever semantics have not deliberately changed. Fairness is defined by the server's admitted event order, not a promise to reconstruct physical packet-arrival order across machines.

### 8.5 Plans, permissions, and authority

Implement live intervention, authorized autonomy, and seek-safety/rest modes. A bounded plan includes allowed activities, destination scope, resource/spending ceilings, expiry, named commitments, combat/retreat doctrine, and fallback. Avoid arbitrary user-authored executable scripts in the kernel; compose existing typed actions and bounded conditions.

A plan's risk estimate is based on the character's knowledge. Do not give an external character a hidden-truth oracle by promising to reject every action that would actually be dangerous. Authorization can prohibit a named boss attempt or unsafe activity category, but cannot guarantee survival. Validate actual affordability, ownership, location, and other world rules on execution.

Account identity is an authentication concern; character identity and control generation are game-session concerns. Only one current authority generation can submit controlling commands for a character. Browser/MCP takeover and revocation are durable ordered events. Stale generations fail even if their token is not yet expired. Queued actions are rechecked at execution when revocation or changed permissions matter.

Guild commitments authorize only the agreed scope. A leader cannot add an absent member to a new lethal commitment without authorization. Logging out cannot cancel a launched attack or instantly extract a character. Resting in a genuinely safe place should not require daily clicks to avoid administrative punishment.

### 8.6 Replayable external behavior

External controller outputs are normalized recorded inputs. Authentication tokens and personally identifying account data are not copied into replay payloads. Record the authorized actor, authority generation, accepted target opportunity, causal action, and authoritative application position.

Virtual controller delay is an explicit scenario input. A simulated twenty-second answer takes twenty simulation seconds even if the test completes in milliseconds. Native heuristics use the same legal action semantics and subjective views; only their source of intentions differs.

Preserve the old lockstep text-client mode as a clearly identified laboratory/legacy mode when useful. It is not the live realm behavior, and its results must not be labeled live-timing qualification.

### 8.7 Work packages and gates

| ID | Work package | Acceptance |
|---|---|---|
| 3A | Shared session root and complete digest. | Snapshot includes all future-causal state; restore and varied batch sizes match. |
| 3B | Fine instants and explicit pacing inputs. | Integer/calendar limits, exact cutoff ties, backward civil-clock adjustment, and virtual/wall trace parity pass. |
| 3C | Nonblocking opportunities and fallback. | At least two external actors and native actors progress independently; one silent controller cannot block anyone else. |
| 3D | Bounded plans and control generations. | Revocation/takeover invalidates stale commands; spending caps and scope survive retries and restore. |
| 3E | Virtual delay/absence scenarios. | Identical normalized timed inputs yield identical complete session digests in both hosts. |

## 9. M4 — Resumable live encounters and episode continuations

### 9.1 Outcome

A fight can continue while unrelated characters act. The world retains actual encounter state and resumes it after a decision, yield, or process restart. The earlier battle design documents the reusable engine boundary, but its current implementation must be confirmed before refactoring. [R11] No per-choice replay of the whole episode is needed on the live path. The same battle engine remains the only combat implementation.

### 9.2 Encounter and episode ownership

Introduce an `ActiveEncounter` identity, generation, release/battle identity, engine snapshot/state, participant bindings, local timeline anchor, pending opportunities, event/publication watermarks, and eventual settlement state. Use the battle engine's existing resumability; extend it to advance only through a permitted tick horizon if its current public API runs past that horizon while searching for a decision.

An interrupted hunt/travel/work episode needs an explicit continuation: origin and destination, remaining activity budget, encounter index/RNG identity, completed work and consumed supplies, party identity, attribution, and next step. Starting, pausing, resuming, withdrawing, and finishing it are ordinary deterministic transitions. Do not discover a live fight only at the historical end of an already completed episode.

Inventory, equipment, body state, and participation must have a single defined owner. During combat, mutable combat state belongs to the encounter; world queries use the encounter-aware projection. The participant cannot trade away held gear, join a second activity, receive ordinary rest recovery, or duplicate a consumable in world state.

World events that affect participants while they fight—condition expiry, permission changes, relevant environmental changes—must enter through typed encounter-boundary events at the correct instant. Do not silently ignore them or apply them independently to a stale body copy. Explicitly distinguish information about a participant from ownership of its mutable combat state.

### 9.3 Carryover and settlement

Define which facts commit during the encounter and which settle at the end. Death, severing, and other immediate visible changes must become authoritative at their actual event times; final carryover cannot later apply the same damage or injury again. Rewards and post-encounter ownership changes can settle through one idempotent encounter-completion operation.

Use a settlement identity and an application watermark or equivalent invariant to prevent duplicate carryover. Restoring immediately before and after settlement must produce one set of injuries, one set of consumed items, and one set of rewards. A complete `Outcome` is not permission to overwrite already committed intermediate facts twice.

The encounter owns the boss occupancy reservation. Its lifecycle ends through completion, withdrawal, or a defined stall outcome. A disconnected client does not own the reservation. Closed encounter admission is acceptable for the first slice; later reinforcements require a typed join event with explicit transfer rules, not arbitrary insertion into a live actor vector.

### 9.4 Timing and mechanics constraints

Interleave battle events with world events using the fine time contract. Preserve the battle engine's existing phase and same-tick semantics; do not replace them with one world-level event per attack unless equivalence is demonstrated. Multiple independent encounters may be computed serially at first; they still have distinct timelines and do not block one another.

Existing activity durations may have assumed instantaneous battle resolution. Reconcile those durations explicitly. Time spent fighting consumes actual episode time; it cannot be compressed into an already elapsed interval or rewarded early. A fight exceeding the original activity budget requires a valid overrun/termination continuation, not retroactive scheduling.

Apply the same discipline to any noncombat interaction using resumable battle/work machinery. Cooking, fishing, or stalking features must not be accidentally broken by generalizing the episode boundary. Do not force every harmless work bout into a network-interactive mode.

### 9.5 Boss milestones

Represent boss defeat, remaining-enemy encounter state, encounter completion, and floor secured as distinct conditions/events. Existing audit work determines the precise tide/anatomy mechanics; this campaign ensures the live server commits and replays those mechanics once. The historical audit specifically requires decisive boss removal with guards surviving and reliable anatomical persistence; re-audit the current implementation rather than assuming the original defects remain. `[R12]`

### 9.6 Work packages and gates

| ID | Work package | Acceptance |
|---|---|---|
| 4A | Serializable retained encounters and bounded stepping. | All-native run-to-completion and sliced execution match terminal state and relevant logs. |
| 4B | Activity continuations. | Hunt/travel interruption consumes only actual work/resources; group members not joining retain valid wakes. |
| 4C | Single-owner body/item routing. | No double healing, item sale while committed, simultaneous participation, or duplicate condition application. |
| 4D | Immediate consequences and final settlement. | Crash/restore at every settlement boundary preserves one death, injury, extraction, reward, and boss milestone. |
| 4E | Live concurrency scenarios. | Two fights progress while a third character trades; an unanswered prompt and a disconnect do not halt the world. |
| 4F | Cost and duration evidence. | No full-world clone per live choice; report peak encounter memory, CPU/event, and simulated encounter duration. |

## 10. M5 — Durable single-writer realm server

### 10.1 Outcome and initial deployment shape

Implement a native Rust service with one authoritative session owner per realm, a bounded command ingress, PostgreSQL persistence, and committed read/event publication. Use a single region and a small number of continuously running processes. HTTP concurrency does not imply concurrent world mutation.

The server must load a release through `a2-release`, initialize or restore `GameSession`, and execute normalized commands through `a2-runtime`. It must not compile KDL or link Worldlab's report application. Begin with local development deployment; public deployment and real account access require the operational approval gate.

### 10.2 Authority and persistence ownership

The session is the authority for game state. PostgreSQL stores the durable representation and application records. Avoid separate mutable SQL inventory, health, or boss tables that bypass the kernel. Read indexes are projections and can be rebuilt from committed state/events.

Keep account credentials, revocation metadata, and account-to-character authorization in a protected application boundary. Every authorized causal change reaches the session as an ordered input. Authenticated account ownership does not confer access to omniscient analysis endpoints.

An initial storage model needs:

| Record | Purpose |
|---|---|
| `releases` / immutable object references | Verified artifact and runtime-build identities. |
| `realm_head` | Current epoch, committed input/batch position, committed simulation horizon, checkpoint reference, execution digest, active release. |
| `command_requests` | Unique principal/request identity, payload digest, durable receipt state, admitted action/slot, result reference. |
| `journal_batches` | Ordered normalized causal inputs and the commit information required to reproduce the next state. |
| `checkpoints` | Versioned complete-session snapshots with digests and release binding. |
| `outbox` | Committed event publications or references, including recipient/projection context. |
| `control_grants` / account records | Application authorization and revocation data; no secret tokens in game replay. |

Actual table normalization and indexes can be adapted, but preserve uniqueness, foreign-key/identity binding, epoch validation, and recoverability.

### 10.3 Command receipt lifecycle

Use `received`, `accepted`, `applied`, `rejected`, `superseded`, and `expired` with documented terminal/nonterminal behavior. `received` means durable ingress, not that a gameplay slot has been reserved. `accepted` means the writer has durably assigned the command to a valid processing opportunity or queue position. `applied` reports actual committed effects.

The ingress layer validates shape, authentication, body size, and request-id conflicts. The writer assigns authoritative simulation position and sequence. A database-generated request number is not automatically gameplay ordering: transactions can allocate numbers and commit in another order. Normalize and record the writer's actual chosen order. `[E3]`

Deduplicate by a protected principal/realm/request key plus canonical payload digest. Same request and same payload returns the original receipt. Same key with different payload is rejected. Check authority both at admission and at execution as required; an accepted future action can later fail because the character died, the target disappeared, or control was revoked.

No HTTP or MCP call stays open for a whole journey. It returns a receipt. Activity completion is a later event/read.

### 10.4 Commit protocol

Use the following logical commit sequence:

1. Select a bounded deterministic batch of eligible durable ingress and pacing inputs; assign normalized ordering.
2. Advance a private authoritative working session to the selected boundary. Do not expose intermediate effects through read APIs.
3. Start a database transaction; lock or conditionally update `realm_head`, verifying the expected epoch and committed position.
4. Persist the normalized input batch, resulting execution digest, receipt transitions, and outbox records. Reference a previously durably written checkpoint when checkpointing; never point to a nonexistent object.
5. Commit the transaction. Only then publish the new committed projection and return applied receipts. Read requests run against a committed boundary/projection, never an API thread's direct reference to speculative mutable session state.
6. On failure, retry according to the persistence policy or discard/recover the speculative session. Never continue from state whose durable commit failed without a proven reconciliation path.

Do not clone the entire world per command merely to obtain staging. Start with one in-memory working state and separate committed read projections; on a failed/uncertain commit, suspend publication and recover the writer from durable state. Checkpoint or smaller staging optimizations can follow measurement.

A lost connection during commit is an uncertain outcome, not proof of rollback. Query durable request/batch identity before retrying effects. PostgreSQL isolation and locking help enforce the commit boundary; serialization failures still require retry handling. The protocol must not advertise end-to-end exactly-once delivery. It guarantees idempotent committed effects under specified recovery assumptions. `[E3]`

### 10.5 Ownership epochs and recovery

The active writer receives a monotonically increasing fencing epoch. Every authoritative transaction verifies it against `realm_head`. On takeover, a new owner advances the epoch. The previous owner must be unable to commit even if its process continues running. A lease or advisory lock alone is not the whole safety argument; the epoch check must guard the mutation path.

On restart: obtain ownership, load the last verified checkpoint and its exact release, replay subsequent committed normalized batches, verify stored digests, reconstruct pending actions/encounters, rebuild read projections, and then resume ingress. Fail closed on replay divergence or missing release artifacts. Do not silently initialize a new empty world.

Publish outbox items at least once with durable event IDs. Clients deduplicate. A crash after commit but before publication must not lose an authoritative event; a crash after publication but before marking delivery must not duplicate its game effect.

### 10.6 Clock and outage policy

A service-wide outage freezes advancement at the last committed horizon. Recovery records the wall-clock pause and resumes from that simulation instant. Do not execute the missing real-time interval as unattended gameplay. A single client disconnect leaves the realm running under standing policies.

A slow writer exposes simulation lag and applies backpressure. If it cannot preserve the promised pacing, it enters an explicit realm pause/degraded state. Do not silently speed-run missed decisions while accepting supposedly timely commands. Pacing inputs must be sufficient for replay, but adjacent empty horizons may be compacted only after a test proves equivalence around all deadlines and external inputs.

### 10.7 Work packages and gates

| ID | Work package | Acceptance |
|---|---|---|
| 5A | Local server boot/load/restore with PostgreSQL. | No authoring source or compiler dependency; fails safely on absent/mismatched state. |
| 5B | Durable ingress and command receipts. | Duplicate, conflicting, delayed, and revoked commands follow the state machine. |
| 5C | Atomic journal/receipt/outbox commit. | Inject failure before, during, and after commit; no lost acknowledged effect or double application. |
| 5D | Fencing and takeover. | Two live writer processes cannot both commit; stale epoch consistently rejected. |
| 5E | Checkpoint/replay/outage recovery. | Mid-battle recovery matches uninterrupted execution; missing wall time does not kill characters. |
| 5F | Backpressure and operational health. | Bounded queues, visible lag, clean shutdown/drain, and explicit pause behavior under overload. |

## 11. M6 — One game interface for browser and MCP

### 11.1 Outcome

A human browser, a scripted controller, and an MCP agent can observe and act through the same application service. Adapters differ in framing and presentation, not legality, authorization, information, or time advancement.

### 11.2 Contract ownership

Keep game actions, observations, outcomes, and failures defined in Rust. Add the session/command envelopes at a dependency boundary that preserves the current protocol crate's light dependency requirements. Generate TypeScript and JSON Schema from the Rust contract with an explicit build/check command; do not hand-maintain duplicate DTOs. Code generation is a tooling concern, not a required runtime dependency of causal crates. `[R1] [R10]`

Represent large sequences/cursors as opaque strings or decimal strings, never lossy JavaScript numbers. Keep typed content/entity IDs scoped by release/realm where appropriate. Include protocol version, release identity, actor/view revision, authority generation, committed simulation instant, activity, available decision opportunities, and relevant receipt references in observations.

Do not expose full-world digests, RNG seeds, internal source streams, private coefficients, or omniscient causal graphs to normal clients merely because they are convenient for diagnostics. An observation revision is not permission to receive the entire state that produced it.

A command envelope contains a request ID, actor reference, authority generation, optional opportunity ID, relevant expected revision, optional expiry, and a typed intent. The authenticated principal is derived from authentication, not trusted from the envelope. The kernel validates truth-dependent legality; the application enforces principal-to-character access and delegates only normalized authorized operations.

Use relevant entity/opportunity revisions rather than a global world revision for every precondition. An unrelated trade should not invalidate a player's otherwise legal combat command. A stale target never silently becomes an unrelated target; explicit permitted fallback is part of the submitted policy.

### 11.3 Application service and transports

Expose one internal service with these capabilities:

| Capability | Contract |
|---|---|
| Observe | Subjective snapshot or sectioned view at a committed revision. |
| Submit intent | Durable receipt for a typed action/social act/combat intervention. |
| Set plan/policy | Validated bounded standing behavior with an authority generation and expiry. |
| Read receipt | Current durable status/result for an authorized request. |
| Read events | Events after an opaque exclusive cursor, subject to permission and retention. |
| Inspect | Known entities, legal affordances, personal records, and permitted explanations. |
| Control | Obtain/revoke/take over a character's command authority. |

Start the browser with HTTPS request/response for commands and SSE or resumable bounded polling for events. Choose one delivery approach and test reconnection; WebSockets are not a prerequisite for correctness. Delivery sequence and authoritative event identity remain distinct.

Pagination must be deterministic and explicit. Large legal-action spaces are factorized by action, target, and anatomical target or paginated; a display cap never becomes the validator's entire legal universe. Clients can submit a valid typed action even when it was not in the first suggestions page. Cognitive limits already defined by the game remain game rules; transport limits do not silently remove perceived injuries or opportunities.

A gap beyond hot-event retention returns a clear resynchronization response with a current snapshot and new cursor. It does not claim to have delivered every historical event. Revoked principals cannot resume old subscriptions to obtain new data. Cache keys include the subject, release, view revision, and relevant disclosure context.

### 11.4 MCP adapter

Implement a thin remote MCP adapter using the versioned Streamable HTTP contract supported by the selected SDK. At the date of this plan, the official `2026-07-28` specification documents per-request metadata and transport-independent semantics. Pin the chosen MCP revision/SDK and test the client revisions the project actually supports; do not assume an obsolete session handshake or compatibility from a library name alone. `[E4]`

Suggested tools are `game_observe`, `game_act`, `game_set_plan`, `game_receipt`, `game_events`, `game_inspect`, and `game_control`. Tool schemas derive from or wrap the same game schemas. Return structured typed data and a short human-readable explanation. Tools do not advance the game merely by being called, and they do not expose a developer `run_until` operation.

Characters and grants are explicit application state, not a transport connection's lifetime. A tool cancellation, HTTP disconnection, or MCP session expiry does not undo a committed game command. Any cancellation of a game activity is a separate typed action that can succeed or fail under game rules.

Protect the remote endpoint with audience-bound authorization and revocable character-scoped permissions. The MCP authorization specification describes the transport authorization framework; aincrad2 still owns game-level permission checks. Never accept arbitrary third-party tokens, place tokens in URLs, or embed them in logs/replays. `[E5]`

Use bounded event reads or a short bounded wait operation. Do not keep a tool invocation open for a multi-hour activity or use MCP Tasks as the authority for game progress. An external agent's execution loop is outside the game; standing policy supplies continuity when it stops.

Messages, guides, character names, and narratives are untrusted game content. Mark them as data rather than tool instructions. An NPC message cannot authorize a transfer or alter an agent's control grant. Test escaped rendering and prompt-injection-like text without letting it become an administrative instruction.

### 11.5 Minimum browser

Build a functional interface before elaborate graphics: current situation and injury state; available intentions; current activity and next decision boundary; standing plan and permissions; inbox/commitments; party/raid context; recent subjective events; receipt history; and explicit control takeover/revocation.

Show whether an action is received, scheduled, or committed. Show plan expiry and disconnection behavior before someone authorizes danger. The browser can animate or replay slowly without slowing the realm. A historical view is visibly historical and cannot submit commands against an old frame without a fresh relevant observation.

### 11.6 Work packages and gates

| ID | Work package | Acceptance |
|---|---|---|
| 6A | Generated game schemas and versioned envelopes. | Round-trip fixtures, unknown fields/version failures, and generated-file drift check. |
| 6B | Shared application service and REST/event delivery. | Receipt/reconnect/cursor/precondition tests; no alternate mutation path. |
| 6C | MCP adapter and authorization. | Real supported-client conformance, unauthorized access denial, revocation, retry, and cancellation tests. |
| 6D | Minimal browser. | A user can observe, set policy, act, inspect consequences, and recover from disconnect without admin tools. |
| 6E | Cross-client parity/security. | Equivalent normalized browser/MCP actions yield equal complete session digests; hidden facts and unobserved anatomy do not leak. |

## 12. M7 — Stable content identity and release upgrades

### 12.1 Outcome

A live realm can move to a new approved release without misinterpreting existing content references or losing its history. Unsupported transitions are rejected safely. This is separate from M1, which deliberately retains exact-pack matching and does not require a general save migrator.

### 12.2 Stable authoring identity with dense runtime indexes

Keep dense runtime IDs for efficient in-pack lookup. Add stable definition keys and a versioned symbol table mapping those keys to each pack's local IDs. Identity must be independent of display name and declaration order. A name edit, file move, or insertion of another definition cannot rename a persistent concept.

Use explicit stable keys in source after an initial generated assignment has been reviewed and committed. Content kinds have separate namespaces. Body parts have stable keys scoped to a stable body-plan key; action sources and ability instances also preserve source/instance identity where required. Do not equate two identical Bite definitions with the same physical head.

Validate duplicate keys, missing mappings, unsupported removals, and reference-kind mismatches at compile time. Existing dense `ids.lock` files may continue to be regenerated for a release, but they are no longer the whole cross-release identity contract. Amend the current dense-ID/no-migration documentation intentionally. `[R1]`

### 12.3 Reference coverage

Inventory every persistent content reference, not just equipped items: body injuries, prosthetics, status and condition kinds, active plans, goals and methods, beliefs and provenance, commitments, world event queues, battle sources/abilities, pending commands, ongoing work, floor/boss state, recipes, inventories, unique-item provenance, story cooldowns, and retained exact records.

Implement a typed visitor or equivalent exhaustive reference walker. Each newly added persistent type must participate or fail a compile/test gate. A handwritten one-off list that silently ignores a new field is not sufficient.

Historical records remain bound to the release that created them. Do not rewrite an archived fight's interpretation using the new symbol table. Live references must be migrated; old replay bundles retain their old definitions and engine.

### 12.4 Migration contract

A migration names source and destination release IDs, supported source/destination state formats, the approved migration implementation/build, reference mappings, explicit field transformations, and invariants to verify. It runs on a copy or transactionally staged state, never edits the only live checkpoint in place.

Preserve character/item instance identities, ownership, conservation ledgers, commitments, and permanent injuries unless an explicitly approved rule says otherwise. Changing maximum health, armor structure, or ability timing needs a defined transformation; never globally reroll characters or reset injuries to obtain a valid new snapshot. Removing a referenced item requires a specified retirement/replacement/refund rule or refusal. Restoring old definitions for retained instances can be valid, but must be deliberate and bounded.

Anatomy migration is a mandatory showcase: inserting or reordering eyes/neck parts must not map an old leg wound onto an eye. The earlier audit explicitly identified positional anatomy as a persistence hazard. `[R12]`

### 12.5 Activation policy

For the first upgrade implementation, use a realm-wide maintenance boundary with no active combat. Stop admitting new encounters, allow existing encounters to reach a legal terminal boundary under their original release, then pause the realm. Long-lived noncombat activities and queued commitments still need correct mappings; do not erase them to quiesce.

If a release cannot safely quiesce or the migration does not support the retained state, do not force a kill, settlement, or rollback. Remain on the old release or explicitly reject activation. Preserving an old active encounter under its original engine can be a later feature; mixing arbitrary rulesets inside one encounter is not allowed.

Record migration start, source checkpoint, transformation identity, destination checkpoint/digest, and activation atomically relative to the realm head. Recovery before activation restores the old release; recovery after activation restores the new one. A crash cannot leave half the inventories under each release.

Rollback of software is distinct from rollback of world history. An old executable may not understand newly created state. Default to a forward corrective release or an explicitly tested reverse migration. Restoring yesterday's realm and deleting real player actions is disaster recovery with an acknowledged data-loss decision, not routine release rollback.

### 12.6 Work packages and gates

| ID | Work package | Acceptance |
|---|---|---|
| 7A | Stable definition keys and symbol tables. | Reorder/rename/file-move fixtures preserve identity; duplicate keys fail. |
| 7B | Exhaustive persistent-reference inventory/walker. | Each state family is traversed; deliberately unmapped references fail before activation. |
| 7C | Migration staging and invariant checks. | Item/character identity, money, ownership, injuries, queued events, and commitments preserved. |
| 7D | Quiescent activation/recovery. | Inject crashes before/after activation; exactly one release is authoritative. |
| 7E | Anatomical and retirement fixtures. | No injury reinterpretation, no duplicated extraction/reward, no silent deletion of referenced content. |

## 13. M8 — Battle records, subjective history, and bounded cost

### 13.1 Outcome

Production preserves enough evidence to recover and explain consequential events without keeping every diagnostic trace hot. Players receive records of what their characters could perceive. Worldlab can investigate authorized archived cases using the original release.

### 13.2 Four recording products

**Authoritative recovery record:** complete checkpoints plus ordered external/admin inputs and commit boundaries sufficient for exact recovery. Native deterministic micro-decisions can be regenerated under the original engine. Non-deterministic external outputs cannot.

**Semantic encounter record:** encounter identity, initial setup, release/engine identity, external interventions, significant events/causal anchors, final digest, and settlement identity. Important encounters retain a complete replay bundle. A setup and seed alone are insufficient when external interventions or live world events affected the fight.

**Subjective player record:** what that character actually perceived, including perception limitations at the time. This is the source for browser/MCP history. Later healing or new knowledge does not retroactively reveal what happened while the character was blind or absent.

**Diagnostic trace:** exhaustive modifier provenance, random-stream information, candidate scoring, and detailed arithmetic. It is generated on demand or sampled offline and remains operator-only. A player-facing explanation is a separately filtered product.

For new live encounters, record enough observation-time context to reconstruct subjective history exactly or persist the projected events themselves. Do not filter historical truth only through the viewer's current sensory state. Per-view cursors and event references must not expose hidden global events through an omniscient parent chain or raw log dump.

### 13.3 Battle semantics and narration

Preserve intended target, actual contact, affected anatomical instance, injury, lost capability, combat response, and aftermath as distinct facts where mechanics distinguish them. Do not flatten them into damage text. The earlier audit supplies domain requirements; this milestone carries their events through live recording and playback. `[R12]`

Generate narration after authoritative commit from permitted facts. Default to significant changes with expandable ordinary exchanges. Do not narrate every attack with a hosted model. Templates/story recognizers remain non-authoritative; any later model-generated wording must be grounded in provided facts and must not produce a new game event.

A presentation-only asset update can leave mechanics unchanged under fixed inputs, but human/LLM controllers can react differently to different wording. Adaptive-controller qualification therefore binds the presentation assets used, not only the world/battle pack pair.

### 13.4 Storage tiers and retention

Keep live causal state and currently required cognition/history references hot. Move completed replay bundles, long-term exact records, and bulky diagnostic material to cold object storage with immutable IDs. Keep indexes and summaries in the database for retrieval. Retention changes follow declared deterministic domain rules when they affect agents' memory or decisions; operator diagnostic retention is a separate noncausal policy.

The inspected vision explicitly allows labeled lossy compaction when decision-critical state and consequential anchors remain exact. Do not replace that with an accidental promise to reconstruct every individual event forever. Conversely, never present a summarized event as an exact transcript. `[R2]`

Each archive declares its replay coverage: exact from a specified checkpoint/input span, semantic-only, or summary-only. Do not delete the only checkpoint, engine, release, or input segment needed for a still-promised exact replay. Hashes alone cannot recreate deleted bytes. At least deaths, permanent injuries, boss attempts/clears, unique-item disputes, migrations, and administrative interventions need a deliberately stronger retention policy than routine diagnostics.

Separate private account data from pseudonymous simulation records. Restrict production-to-laboratory exports, remove credentials and unnecessary personal data, and record provenance/access. A locally generated copy containing secrets is not a valid sanitized experiment fixture.

### 13.5 Efficiency and resource budgets

Measure cost per scheduled event, native decision, observation projection, encounter step, checkpoint, and delivered viewer update. Avoid per-character polling ticks, repeated whole-world clones, re-rendering all biographies, and global observation fan-out. Share immutable release packs across sessions/workers where safe; causal state remains private per realm.

Subscription delivery uses committed deltas and on-demand expansion. Bound page sizes, command queues, agent polling, and response bytes. A slow viewer cannot block the world writer. Agents receive next relevant deadlines so they can avoid busy polling. Do not let extra request volume grant extra zero-time acts outside the existing turn/opportunity budget.

Begin with this proposed launch test envelope: 200 inhabitants, 20 active external controllers, and 10 simultaneous encounters. A 1,000-inhabitant/100-controller/20-encounter envelope is a stretch diagnostic until measured and qualified. These are test scenarios, not capacity claims. Record CPU model/vCPU allocation, memory, storage/database topology, compiler profile, and build digests with every result.

Freeze concrete launch budgets in a versioned performance profile before optimization. Initial service targets for that nominated test environment are p95 durable-ingress receipt below 300 ms, p99 processing lag below two seconds during sustained nominal load, bounded queues, and no loss of committed effects during fault injection. Measure separately the due-action latency, persistence latency, and network latency. Report failure rather than relaxing limits silently. Existing native performance/memory gates remain applicable to their declared workloads; no cross-machine extrapolation is accepted.

### 13.6 Work packages and gates

| ID | Work package | Acceptance |
|---|---|---|
| 8A | Versioned encounter/observation records. | Recovery plus subjective history reproduced across blindness, absence, injury, and release boundaries. |
| 8B | Narration and explanations over permitted data. | Hidden facts never enter player text/structured output; diagnostic-only fields remain protected. |
| 8C | Cold archive and retention coverage. | Relocated archive can replay with its original engine; missing detail is explicitly labeled. |
| 8D | Projection/delivery/agent backpressure. | Slow viewers and polling floods do not alter causal outcomes or unbound memory. |
| 8E | Long-run growth and performance evidence. | Measure history growth, archive bytes, CPU, live memory, egress, lag, and queue bounds under declared workloads. |

## 14. M9 — Qualification, promotion, and operational readiness

### 14.1 Outcome

A release can be approved for a particular production build and operating envelope with reproducible evidence. Qualification cannot be confused with compilation, and a compiler-valid artifact is not automatically a well-balanced or safe live release.

### 14.2 Gate layers

| Layer | What it establishes |
|---|---|
| Artifact validity | Payloads, linkage, schema, compatibility, provenance, and bounded loading are correct. |
| Mechanical correctness | Domain invariants, replay, snapshot/resume, and focused regressions pass. |
| Population/behavior qualification | The specified native/controller populations and arrival/absence scenarios exhibit acceptable outcomes. |
| Host parity | Laboratory and server agree under shared normalized input traces and supported execution configurations. |
| Operational qualification | Persistence, failover, restore, authorization, delivery, migration, and load tests pass in the nominated environment. |
| Product review | A person can understand and play the slice, including absence policy and consequences; narrative evidence is inspected. |

A failed lower layer cannot be compensated by an excellent higher-layer metric. A gate file contains its frozen threshold, rationale, scenario domain, measurement method, and required evidence. Changing the gate is a separate reviewed change, never an incidental edit in a failed candidate's implementation.

### 14.3 Qualification record

Create an immutable machine-readable record with: qualification ID; release ID; exact Worldlab/server build digests; engine semantics identity; target/platform/profile; scenario and controller-policy digests; explicit seed list; gate-definition digest; commands; result counts; failure classifications; confidence/uncertainty method; evidence artifact digests; source provenance; and outstanding manual reviews.

Use `passed`, `failed`, and `incomplete` explicitly. Infrastructure failures are not gameplay losses, but neither can be dropped from the requested workload. A balance report must show survival and social/economic costs alongside frontier completion. Freeze candidates before fresh-seed confirmation. Preserve the existing repository's distinct smoke, screening, and qualification purposes rather than treating three happy seeds as reliability evidence. `[R5]`

Detached provenance/attestation is appropriate here: it links an artifact to its inputs and build process without changing the artifact. SLSA's provenance model is a useful reference for this separation, but this campaign does not claim a SLSA level merely by writing a JSON report. `[E2]`

### 14.4 Promotion and deployment bundle

Promotion references a passed qualification and the exact release/server build pair. Initially use an authenticated operator-controlled allowlist or signed promotion record with a pinned trust root. Support revocation. A self-declared `production=true` manifest flag has no authority. Development easing profiles, unreviewed dirty provenance, test content, and incompatible engines cannot become approved by moving files into a directory named `prod`.

The deployment bundle contains or references immutable digests for the server image/binary, release, required migrations, and public client assets. Configuration includes database/object-store endpoints, secrets references, process limits, and telemetry destinations separately. Any setting that changes game timing, admission, policy, or causal behavior belongs to the release/session configuration and qualification evidence, not an undocumented environment override.

The initial topology is a static browser deployment, continuously running native API/writer service, nearby managed PostgreSQL, and object storage. Provider selection is an operational choice, not a mechanics dependency. Supply a local container-based development setup and documented commands for build, boot, seed/admit test accounts, backup, restore, inspect health, drain, and upgrade. Do not provision paid infrastructure or expose a public realm as a side effect of running tests.

### 14.5 Operational checks

Health endpoints must distinguish process liveness, release loaded, database reachable, ownership held, recovery complete, and simulation lag acceptable. A process listening on a port is not proof that the realm is playable. Logs identify realm, release, request/event IDs, and errors without leaking credentials or hidden player state unnecessarily.

Backups need restore tests, not merely successful upload messages. State the failure model behind durability: an application crash with the database intact should lose no committed effect; loss of the database/storage follows the configured backup/replication recovery window and must not be described as zero-loss without evidence.

Deployments drain or pause at supported boundaries. A bad content update is blocked before activation. Suspected replay divergence quarantines the realm for diagnosis instead of continuing to accumulate untrustworthy history. Operator actions that change the world are authenticated, audited, and replayable; diagnostic reads do not mutate it.

### 14.6 Work packages and gates

| ID | Work package | Acceptance |
|---|---|---|
| 9A | Versioned gate definitions and qualification runner. | Reproducible passed/failed/incomplete reports; no hidden seed or threshold changes. |
| 9B | Exact-build server/lab parity suite. | Shared traces, varied batching, checkpointing, and supported profiles agree. |
| 9C | Promotion trust and immutable deployment package. | Unapproved, tampered, experimental, revoked, or mismatched pairs cannot activate. |
| 9D | Backup/restore/security/load drills. | Actual evidence in nominated environment; durability assumptions and recovery limits documented. |
| 9E | Operator and player review packet. | Unperformed human checks remain pending; no fabricated approval or public-launch claim. |

## 15. M10 — Playable collective-frontier slice

### 15.1 Outcome

Demonstrate a small persistent world with one meaningful cooperative frontier objective. Use existing floors and mechanics. The slice proves inhabitation, coordination, and operational continuity; it is not a breadth campaign for one hundred floors.

### 15.2 Realm and character lifecycle

Separate realm termination from laboratory horizons. A day cap stops an experiment; it does not kill a production realm. The highest shipped boss falling produces a frontier milestone/epilogue state rather than automatically terminating all lives. An empty or all-dead live realm can await legitimate new entrants under its admission policy. Floor 100's ultimate ending remains an explicit later product decision.

Implement deterministic late admission: reserve a unique character identity, allocate every required population-indexed structure, assign a legitimate name/handle, create starting possessions through the conservation ledger, initialize beliefs and relationships according to the admission scenario, and schedule the first legal action. Creation is idempotent and cannot reuse a dead character's identity. Resource exhaustion or ID/name bounds fail explicitly rather than wrapping or corrupting existing people.

Choose and document account-level character/admission limits for the alpha. One living controlled character per account is a reasonable initial policy; it is not proof of one human per coalition. Rate-limit repeated creation and include entrant endowments in economy tests. Do not create unlimited transferable starter wealth through duplicate requests or unrestricted disposable admissions. Native and externally controlled entrants use the same declared character-generation rules for equivalent origins.

Late entrants join the actual history. Cleared floor bosses remain dead. Lower floors remain useful through existing life, trade, training, and repeatable threats. Historical reconstructions, if added, are labeled noncanonical and cannot mint first-clear rewards or alter the live frontier.

### 15.3 Collective campaign foundation

Express preparation through existing guilds, commitments, production, knowledge, expeditions, and raids. Add a small bounded campaign-objective/dependency record only where those primitives cannot express the relationships; do not implement a parallel grand-strategy engine.

The first objective must create useful work outside the final damage-dealing roster: supplies, repair, scouting, knowledge, or recovery. Contributions are real transfers/actions with causal evidence, not manually assigned participation points. Different contributors can act at different times. The final assault uses a bounded party/raid and standing policies, not a mandatory giant online lobby.

For at least one designated frontier encounter, prepared-party combat qualification should show why a single character cannot meet its concurrent demands under the supported progression envelope. This does not require every early boss to remain absolutely unsoloable by arbitrarily advanced characters. Do not claim a finite set of tests proves impossibility against all future agents. Test optimized solo controllers, unusually strong equipment, coordinated multi-character play, repeated attrition attempts, and disconnected/autonomous participation.

Retain strategic progress and tactical boss condition as separate concepts where needed. Prevent cheap repeated pokes from preserving boss damage indefinitely without a meaningful cost or explicit designed rule. Persistent anatomical changes do not silently regenerate; recovery/regeneration must be represented by the creature's rules. Occupancy cannot be held forever by a dead or disconnected controller.

### 15.4 Acceptance demonstration

Create a replayable scenario with two browser-controlled characters, one MCP-controlled character, native inhabitants, one newcomer admitted after the realm begins, and a shared boss objective. Participants prepare through real game actions, make commitments, travel, and fight. Disconnect one browser. Restart the writer during the encounter. Resume under authorized standing policies. Complete or lose the attempt under the actual mechanics, preserving injuries, rewards, and history.

A separate positive fixture must demonstrate boss defeat with surviving guards: the boss milestone occurs once, the engine's decisive response occurs once, guards remain active, and floor-secured logic follows its explicit condition. A wipe after boss death does not resurrect the boss or duplicate its prize. A late entrant sees the resulting shared history without being granted unwitnessed tactical secrets.

The scenario must not rely on developer commands to grant victory, fake contributions, refill resources, move characters illegally, or repair broken commitments. Test fixtures may specify initial conditions, but those conditions and their limitations are named in the evidence.

### 15.5 Work packages and gates

| ID | Work package | Acceptance |
|---|---|---|
| 10A | Continuous realm lifecycle and late admission. | No fixed-population corruption, duplicate creation, recycled identities, or unintended realm termination. |
| 10B | Cooperative objective through existing systems. | Noncombat contributions measurably matter; coalition can prepare asynchronously. |
| 10C | Boss persistence/occupancy/first-clear lifecycle. | Attrition and reservation abuse tested; defeat, cleanup, reward, and floor unlock remain distinct/idempotent. |
| 10D | End-to-end browser/MCP/native scenario. | Disconnect and writer restart preserve outcomes and subjective history. |
| 10E | Product evidence and launch packet. | Play instructions, absence warning, event explanations, review status, and approved operating envelope are explicit. |

**Campaign product completion:** the slice is playable and reproducible; the release that produced it is independently inspectable; Worldlab remains able to develop the next release without modifying the live one.

## 16. Cross-cutting acceptance and failure matrix

These tests supplement the work-package tables. Implement them as automated integration/property/fault-injection cases where possible. The listed owner is responsible for the fixture and evidence; later milestones keep the regression.

| Case ID | Owner | Scenario | Required result |
|---|---|---|---|
| REL-01 | M1 | Load a release from a different cwd, with no repository and network disabled. | Run/report/replay use only retained bytes and the compatible executable. |
| REL-02 | M1 | Remove telling or replace narration with another battle pack's narration. | Reject before execution or report generation; no silent empty/default pack. |
| REL-03 | M1 | Mix `--release` with population/floor/overlay/source options. | Explicit conflict error; no post-load mutation. |
| REL-04 | M1 | Modify a payload during/after a load attempt. | Verified owned bytes remain coherent or load fails; no hash-then-reopen race. |
| REL-05 | M1 | Add oversized lengths, duplicate fields, malformed collections, or trailing bytes. | Bounded typed failure; no panic/unbounded allocation/partial world. |
| REL-06 | M1/M2 | Compile equivalent inputs in two paths and repeat with reordered overlays. | Equivalent logical recipe is stable; order-sensitive differences have distinct identities. |
| REL-07 | M1/M9 | Change only a tool executable versus change a causal engine source/feature. | Tool/build provenance and mechanics compatibility are distinguished; no branch-name-only trust. |
| REL-08 | M9 | Change release bytes after qualification or relabel an experimental artifact. | Promotion fails identity/provenance checks. |
| CAL-01 | M2 | Export/import the current calibration, including optional overrides and negative offsets. | Effective values/rounding preserved; missing fields cannot adopt new defaults. |
| CAL-02 | M2 | Candidate improves clear rate by violating mortality or prepared-party difficulty guardrails. | Candidate fails; aggregate score cannot approve it. |
| CAL-03 | M2/M9 | A seed crashes, times out, or is missing from the report. | Evaluation is incomplete/failed as specified; denominator remains honest. |
| CAL-04 | M2/M9 | Native society fails to muster but prepared party wins. | Diagnose coordination separately; no automatic boss weakening. |
| TIM-01 | M3 | One controller never responds while other actors act. | Live world continues through valid standing behavior. |
| TIM-02 | M3 | Submit immediately before, at, and after an opportunity cutoff. | Documented recorded ordering is followed; late input cannot rewrite committed history. |
| TIM-03 | M3 | Process the same trace with tiny/large work batches and different host sleep intervals. | Complete session digests and outcomes match. |
| TIM-04 | M3/M5 | Civil clock moves backward or forward, process pauses, or database stalls. | No time rewind or unrecorded catch-up; lag/pause visible. |
| TIM-05 | M3 | A virtual controller's response is delayed twenty simulation seconds. | Intervening hazards/decisions occur exactly as in wall-paced replay. |
| AUTH-01 | M3/M6 | Browser takes over while an agent has queued commands. | Old authority generation cannot continue controlling the character. |
| AUTH-02 | M3/M6 | Absent member is added to a new dangerous raid by a leader. | Requires an existing valid authorization; no implicit conscription. |
| AUTH-03 | M6 | Client changes actor ID, reuses another principal's receipt ID, or resumes a revoked stream. | Access denied without data disclosure or mutation. |
| AUTH-04 | M6 | Narrative text contains tool instructions, HTML, or misleading administrative claims. | Rendered/returned as untrusted game data; no privilege change or executable injection. |
| ENC-01 | M4 | Two fights occur while someone in town trades. | All three progress at valid times; neither battle serializes controller waiting globally. |
| ENC-02 | M4 | Sell a held sword, join another activity, or use a world potion while encounter owns the body. | Ownership/legality invariant enforced; no duplicated resource. |
| ENC-03 | M4 | Condition expires or character dies during combat. | One correctly timed authoritative transition and no duplicate final carryover. |
| ENC-04 | M4 | Restart immediately before/after injury, extraction, or settlement. | Exact replay/one-time settlement preserves identity, resources, and aftermath. |
| ENC-05 | M4/M10 | Boss dies with guards alive, then the party withdraws or wipes. | Boss remains dead; guards/cleanup continue legally; no duplicated clear/reward. |
| DUR-01 | M5 | Client retries after a lost response. | Original receipt/result returned; effect not repeated. |
| DUR-02 | M5 | Same request ID arrives with a different payload. | Conflict rejected, including across restart. |
| DUR-03 | M5 | Database connection fails during commit. | Writer reconciles by durable batch/request ID before retrying; no speculative publication. |
| DUR-04 | M5 | Old and replacement writers both remain alive. | Only current epoch can commit. |
| DUR-05 | M5 | Crash after commit before outbox publication, then after publication before acknowledgement. | Event eventually delivered, possibly repeated, but game effect occurs once. |
| DUR-06 | M5/M9 | Checkpoint references missing/corrupt release or input span. | Recovery refuses readiness and reports missing evidence; no fresh-world fallback. |
| API-01 | M6 | Browser and MCP submit equivalent actions from the same state and timed input trace. | Same legality, outcomes, subjective fields, and complete replay digest. |
| API-02 | M6 | Valid ability/target lies beyond first affordance page. | Server still accepts it when legal; pagination does not truncate mechanics. |
| API-03 | M6 | Read-only API repeatedly called or an agent floods invalid zero-time actions. | No extra gameplay turns or global writer starvation. |
| API-04 | M6/M8 | A viewer is blind, absent, or later learns a secret. | Historical view reflects actual observation, not current truth or later sensory recovery. |
| MIG-01 | M7 | Reorder body parts and insert eyes before migrating an old wound. | Same anatomical concept remains injured; no accidental healing/organ reassignment. |
| MIG-02 | M7 | Remove a referenced item, status, method, or queued action. | Explicit supported mapping/retirement or rejection; never best-effort silent deletion. |
| MIG-03 | M7 | Crash around release activation. | Restore entirely old or entirely new state with one activation record. |
| MIG-04 | M7 | Try to activate at an unsupported active-encounter boundary. | Refused; existing fight stays under its original release. |
| LOG-01 | M8 | Turn full diagnostics and narration on/off with identical timed inputs. | Same causal digest; no recorder-dependent outcomes. |
| LOG-02 | M8 | Reconstruct an old fight under a newer engine. | Not presented as exact historical replay unless original compatibility/reproduction is established. |
| LOG-03 | M8 | Retention has removed exact detail but retained summaries. | Coverage is labeled; summaries are not invented transcripts. |
| PERF-01 | M8/M9 | Slow consumer, polling flood, or queued commands exceed limits. | Bounded resource use and backpressure; mechanics not simplified. |
| PERF-02 | M8/M9 | Long-lived realm accumulates dead people and cold history. | Measured growth and deterministic compaction/archival policy; no forever-unbounded hot diagnostic vectors. |
| LIFE-01 | M10 | Admit characters after startup and after all earlier characters have died. | Valid new identities and ledgers; no fixed-array or terminal-run corruption. |
| LIFE-02 | M10 | Repeated admissions attempt to export starter resources. | Explicit admission/economy policy applied; duplicate creation impossible; remaining abuse risk reported. |
| LIFE-03 | M10 | Late entrant arrives after a unique boss clear. | Joins actual shared history; no private first-clear duplicate or automatic secret knowledge. |
| LIFE-04 | M10 | Cheap attrition attacks or idle occupancy attempt to hold the frontier indefinitely. | Defined recovery/occupancy rules apply; no accidental infinite preservation. |

### 16.1 Failure-injection coverage

At minimum, inject failures during durable ingress, batch preparation, transaction start, journal insertion, realm-head update, commit acknowledgement, checkpoint upload/write, outbox publication, replay, and release activation. Every point needs an expected durable state and a recovery assertion. Include actual process termination, not only mocked returned errors.

At least one test must reconnect to the same database after the writer is killed during an encounter. At least one must keep the old owner process running while a new owner obtains a fence. At least one must remove an archive dependency and show the operator receives an actionable missing-artifact error instead of a fabricated replay.

### 16.2 Differential test hierarchy

Within M1, compare source-path and artifact-path outputs from the same engine: this is a packaging equivalence test. In M3/M4, compare virtual and wall-paced hosts and sliced/unsliced execution with the same normalized inputs: this is execution equivalence. In M2/M9, compare different releases statistically and semantically: they are allowed to produce different outcomes. In M7, compare migration invariants and explicit transformations: byte identity is generally not the objective.

Do not use one of these tests to claim another. In particular, equal final health is not full replay equivalence, a clean serializer round-trip is not a successful upgrade, and equal mechanics under fixed inputs is not proof that humans react identically to new presentation.

## 17. Execution instructions and completion evidence

### 17.1 Coding-agent opening instruction

> Implement this campaign in milestone order, beginning with M1 only. Reconcile the current checkout with the cited baseline, preserve unrelated work, and capture focused evidence. Deliver an immutable six-pack release, a compiler-free Worldlab consumer, source-free run/report/replay, and the M1 acceptance record before starting broad runtime work. Reuse the current compiler, pack validators, simulation, and storage contracts. Do not build a second game engine, introduce a server/database as an M1 prerequisite, retune mechanics to make a packaging test pass, or claim unexecuted tests succeeded. Continue through subsequent milestones once their prerequisites are evidenced; record blockers and incomplete gates rather than silently weakening them.

### 17.2 Working method

Use one small coherent changeset per work package or an explicitly described subset. Record files touched, contracts changed, tests added, commands run, output locations, and remaining limitations. Maintain a status file beside this campaign with one row per work package, using `not_started`, `in_progress`, `blocked`, `implemented_unverified`, or `verified`. A checked box without evidence is not verification.

Read current `AGENTS.md` before implementation. It specifically constrains determinism, dependency graphs, floats, source ownership, testing, and format changes. Do not add mandatory Clippy cleanup, rustfmt configuration, or repository-wide formatting as unrelated work. Use focused tests while developing. Run the complete integration gate when a milestone changes cross-crate pack/storage contracts or causal execution, and at final campaign qualification, stating the integration risk and preserving the output. Do not claim `make ci` success without actually running the full command. `[R1]`

Update dependency/lint inventories for any new causal crate, including `a2-runtime`. The engine identity calculation must also include new causal dependencies automatically or through a tested explicit inventory. A future crate must not escape determinism checks merely because it was absent from an old hard-coded list.

Do not reset bounds, remove assertions, disable failing tests, change RNG identities, or make a feature controller-specific to unblock implementation. A discovered unrelated defect gets a focused reproduction and a separately classified fix. It may block the affected qualification gate, but it does not justify abandoning independent M1 artifact work.

### 17.3 Interface and dependency discipline

Before changing a serialization root or a shared boundary, write down the proposed schema and all consumers. Assign an owner for release, runtime, persistence, and protocol boundaries. Parallel workers can implement fixtures, documentation, or independent adapters after the contracts are fixed; they should not independently redesign the same `World` fields or command semantics.

Prefer local modules until a crate genuinely separates dependencies or contracts. Every new crate has an allowed-dependency list, graph test, layout-document entry, and rationale. Runtime dependencies must not accidentally bring in Cardinal through report rendering, schema generation, test helpers, or an adapter convenience library.

Do not auto-execute migration code or binaries supplied by an arbitrary uploaded release. Trusted deployment tooling chooses compatible approved executables. Content remains data within the fixed vocabulary unless a separate reviewed design explicitly changes that boundary.

### 17.4 Evidence packet per milestone

A milestone packet must contain:

| Field | Required content |
|---|---|
| Identity | Source commit and dirty state, engine semantics ID, executable/container digests, release ID, toolchain/profile/features. |
| Changes | Work-package IDs, behavioral versus format changes, affected documents and dependency edges. |
| Tests | Exact commands, exit codes, relevant stdout/stderr or durable links, requested scenarios/seeds, test fixture digests. |
| Comparisons | Expected equality or intended differences, first divergence when a parity test fails, actual measurements with environment. |
| Artifacts | Produced release, run, replay, report, migration, or deployment objects and their digests. |
| Limitations | Known baseline failures, unavailable environments, pending human review, unsupported compatibility, and unrun tests. |
| Status | Verified, failed, incomplete, or blocked, with the next concrete action. |

Store large evidence outside the source tree in the established run/work area or an artifact store; retain a small indexed manifest in the repository. Never embed temporary connector download tokens, credentials, full private account dumps, or machine-specific secret paths in the campaign/evidence documents.

### 17.5 Documentation changes by milestone

M1 updates `STRUCTURE`, `content-cardinal`, `worldlab`, Makefile help, and `DECISIONS`, introducing the release and run-format contracts. M2 updates `TUNING`, experiment documentation, and profile ownership in `AGENTS`. M3/M4 update `VISION`, `ROADMAP`, `architecture`, `protocol`, `BATTLE`, and memory/time budgets. M5/M6 add operations/API/MCP guides and generated-schema rules. M7 documents cross-release identity and migrations. M8 documents recording coverage and measured performance. M9/M10 record qualification, player onboarding, and launch limitations.

Existing roadmap directions that are superseded—browser as authority, global live lockstep, and single-run end conditions—must be explicitly revised, not left for a future reader to guess. Local offline experimentation remains supported without being mistaken for production.

### 17.6 Stop conditions and permissions

Stop a specific unsafe operation when its required evidence is absent: do not migrate unsupported live state, activate unqualified content, expose private records, provision paid services without authorization, or publish a public realm before the operator approval gate. Continue independent implementation/test work where safe.

No new clarification is required for routine architecture choices covered here. Use the adopted defaults, record deviations with rationale, and validate them. Genuine product-review or infrastructure-authorization gates remain explicit and may be pending even when code is implemented. Do not fabricate human approval to mark an autonomous run complete.

### 17.7 Final engineering completion checklist

The campaign is engineering-complete when M1–M10 work packages are verified within their declared domains; all mandatory acceptance cases have evidence; exact artifacts/builds and migrations are archived; dependency boundaries and generated contracts are enforced; no hidden authoring-time mutation remains in production; restart and fencing drills pass; subjective logs do not leak truth; and the cooperative slice works through browser and MCP without admin intervention.

Production-ready is a separate status requiring approved qualification, a tested operating environment and backup policy, authorization/security configuration, completed product review, and explicit operator approval. Neither status implies that every future content release is balanced or every possible adversarial strategy has been disproved.

## 18. Risk register and deferred work

| Risk | Earliest control | Escalation rule |
|---|---|---|
| M1 grows into a full platform rewrite. | M1's narrow source-free six-pack demonstration and explicit non-goals. | Split later work; do not postpone M1 for database/network/port features. |
| Release IDs vary by path, timestamp, or cyclic metadata. | Canonical core, logical paths, detached evidence, relocation tests. | Fix the identity contract before approving artifacts; never normalize away arbitrary differences. |
| Runtime indirectly compiles or retunes a release. | Complete loaded-pack boundary, feature-gated authoring, graph/source-free tests. | Reject the dependency/path rather than accepting a convenience fallback. |
| Native-agent deficiencies are disguised by easier content. | Prepared-party gates, classified changes, varied controllers, ablations. | Diagnose the weakest link; difficulty changes require separate evidence. |
| Live timing changes invalidate offline balance. | Virtual delay/absence traces and shared deadline semantics. | Requalify the live rules; do not cite lockstep success as live evidence. |
| New session state is missing from snapshots/digests. | Complete causal-root inventory and varied batching/restart tests. | Block production until replay includes it. |
| Encounter state and world state both own a body/item. | Explicit ownership and one-time carryover/settlement. | Treat any duplicate effect as a correctness defect, not a tuning issue. |
| A stale writer or ambiguous commit duplicates effects. | Epoch checks, durable request identity, recovery reconciliation. | Pause/quarantine; never blindly replay non-idempotent writes. |
| Release update remaps anatomy/content incorrectly. | Stable keys, exhaustive visitors, copy migration, fail-closed activation. | Keep old release active until a supported mapping exists. |
| Player logs disclose hidden truth. | Observation-time projection, scoped cursors/caches, protected diagnostics. | Security gate fails even if the frontend hides the field. |
| Logging/egress dominates compute savings. | Event deltas, explicit archival coverage, measured bytes per viewer/character-day. | Optimize delivery/retention before changing mechanics. |
| A realm runs forever with fixed-population assumptions. | Late-admission tests, no identity reuse, explicit capacity checks. | Refuse unsafe admission; do not wrap IDs or recycle dead slots. |
| One person operates many agents. | Account/grant limits and explicit coalition definition. | Do not claim mechanics prove independent-human coordination. |
| Qualification overfits seeds or excludes failures. | Frozen plans, fresh confirmation seeds, complete result accounting. | Invalidate the report, not the inconvenient runs. |
| Existing parallel campaigns or a future port drift. | Pin baseline, integrate separately, shared artifact/contract tests. | Requalify each engine implementation; do not assume matching language-level types imply equivalence. |

Deferred: multi-region active-active authority, floor sharding, cross-realm economy, arbitrary live encounter merging, hosted LLM populations, automatic live balance mutation, general content scripting, seamless mixed-engine encounters, full-castle breadth, advanced 3D/WebGPU presentation, and automatic reverse migration for every possible state change. These can be evaluated after the defined single-realm slice is reliable.

A future language port may consume the language-neutral manifest but must implement the existing pack encodings or use an explicit versioned conversion. It must pass numeric, ordering, RNG, snapshot, and replay conformance before being treated as the same engine. JSON metadata does not by itself make postcard payloads portable, and a new encoding is not automatically the same release bytes.

## 19. Source and standards register

### Repository sources

Unless noted otherwise, repository sources below were inspected at `5a59259bd14e566cab0d23b0555ed4c6edcdf52e`. They establish the starting point, not completion of this campaign. Reconcile them with current HEAD when implementation begins.

**[R1] — `AGENTS.md`.** Engineering invariants, dense IDs, calibration ownership, dependency restrictions, testing rules, prohibited formatting churn, and crate inventory.

**[R2] — `docs/VISION.md`.** Existing single-player thesis; subjective agents; determinism and recording; explicit allowance for labeled lossy compaction that preserves decision-critical state and consequential anchors.

**[R3] — `docs/ROADMAP.md`.** Current campaign priorities, portability work, qualification approach, and older browser/lockstep directions that this campaign must reconcile.

**[R4] — `docs/PORTABILITY-HANDOFF.md`.** Rust portability reference, integration history, parallel battle work, and stated remaining verification limitations. Its reported results are historical evidence, not tests rerun for this document.

**[R5] — `docs/TUNING.md`.** Frozen compiled calibration, parameter categories, source/effective-value separation, exercise-versus-shipped distinction, and experiment/qualification practices. Opening sections were reread at the current baseline; the complete document was also inspected earlier at `ffb6fa0ad4e0fb48870a5238d1f2ec60a4c232a2` with the same reported file blob identity.

**[R6] — `crates/cardinal/src/lib.rs`, especially `compile_with_calibration` and `compile_using_ids`.** Explicit calibration parameter, ordered overlays, validation, calibration stamp, dense IDs, and lock writing.

**[R7] — `crates/worldlab/src/main.rs`, especially `RunOptions`, `compile`, `apply_run_overrides`, `compile_battle`, and `run_with_content_progress`.** Current source-oriented execution, post-compilation population/floor changes, and additional telling/codex compilation during world creation/storage.

**[R8] — `crates/worldlab/src/storage.rs`.** Six retained packs, run metadata, checkpoint framing, input log, snapshot validation, and read-time pack linkage checks.

**[R9] — `crates/worldlab/Cargo.toml` and `crates/worldlab/src/lib.rs`.** Current compiler dependency and Worldlab's native storage/report exports.

**[R10] — `docs/protocol.md`.** Shared subjective controller contract and currently documented global external-controller lockstep. The inspected protocol revision is 34; implementation must read the actual current constant rather than copying that number blindly.

**[R11] — Earlier battle/architecture context.** `docs/BATTLE.md` and `crates/battle/src/engine.rs`, inspected in the preceding design discussion at `e19a4a52140d252f20094522072894f0494b18b0`. These document engine resumability and the historical world-copy/manual-choice integration. M4 must verify current source before assuming the implementation remains identical.

<a id="source-r12"></a>
**[R12] — Supplied “Audit Battle System Refinements.txt”.** Historical battle-system audit based on `fd6e381241e63371a6dabcb4b48f848aebd40641`. Relevant requirements are intended-target/contact/anatomy consistency, decisive boss removal with surviving guards, source/instance persistence, and positional-anatomy migration hazards. This campaign carries those requirements through artifacts and live persistence; it does not claim all original findings are still open. The source is the user-supplied project file, not an invented downloadable copy of the original audit backlog.

### External implementation references

**[E1] — RFC 8785, JSON Canonicalization Scheme.** Canonical JSON, duplicate-key exclusion, deterministic property ordering, and representation of integers beyond safe JSON numeric precision. Used only for artifact/configuration canonicalization; game arithmetic remains the repository's checked integer/fixed-point contract.

**[E2] — SLSA v1.2 provenance.** Reference for separating immutable artifact identity from evidence describing its source and build process. No SLSA compliance level is claimed by this plan.

**[E3] — PostgreSQL transaction isolation documentation.** Transaction/isolation semantics, retries, and the fact that sequence allocation is not rolled back like ordinary transaction data. The single-writer, fencing, journal, and outbox protocol above is this campaign's proposed design, not a claim that PostgreSQL supplies application-level exactly-once execution automatically.

**[E4] — MCP `2026-07-28` transport specification.** Per-request metadata and transport-independent semantics; Streamable HTTP binding. The implementation must pin supported protocol/SDK versions and exercise actual clients.

**[E5] — MCP `2026-07-28` authorization specification.** HTTP resource authorization, token audience handling, discovery, and scope requirements. Game-character permissions remain an aincrad2 responsibility.

[R1]: https://github.com/joshuarli/aincrad2/blob/5a59259bd14e566cab0d23b0555ed4c6edcdf52e/AGENTS.md
[R2]: https://github.com/joshuarli/aincrad2/blob/5a59259bd14e566cab0d23b0555ed4c6edcdf52e/docs/VISION.md
[R3]: https://github.com/joshuarli/aincrad2/blob/5a59259bd14e566cab0d23b0555ed4c6edcdf52e/docs/ROADMAP.md
[R4]: https://github.com/joshuarli/aincrad2/blob/5a59259bd14e566cab0d23b0555ed4c6edcdf52e/docs/PORTABILITY-HANDOFF.md
[R5]: https://github.com/joshuarli/aincrad2/blob/5a59259bd14e566cab0d23b0555ed4c6edcdf52e/docs/TUNING.md
[R6]: https://github.com/joshuarli/aincrad2/blob/5a59259bd14e566cab0d23b0555ed4c6edcdf52e/crates/cardinal/src/lib.rs
[R7]: https://github.com/joshuarli/aincrad2/blob/5a59259bd14e566cab0d23b0555ed4c6edcdf52e/crates/worldlab/src/main.rs
[R8]: https://github.com/joshuarli/aincrad2/blob/5a59259bd14e566cab0d23b0555ed4c6edcdf52e/crates/worldlab/src/storage.rs
[R9]: https://github.com/joshuarli/aincrad2/blob/5a59259bd14e566cab0d23b0555ed4c6edcdf52e/crates/worldlab/Cargo.toml
[R10]: https://github.com/joshuarli/aincrad2/blob/5a59259bd14e566cab0d23b0555ed4c6edcdf52e/docs/protocol.md
[R11]: https://github.com/joshuarli/aincrad2/blob/e19a4a52140d252f20094522072894f0494b18b0/docs/BATTLE.md
[R12]: #source-r12
[E1]: https://www.rfc-editor.org/rfc/rfc8785
[E2]: https://slsa.dev/spec/v1.2/provenance
[E3]: https://www.postgresql.org/docs/current/transaction-iso.html
[E4]: https://modelcontextprotocol.io/specification/2026-07-28/basic/transports
[E5]: https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization

---

**First merge target:** M1 — build a release once; consume it in Worldlab without source files; preserve mechanics; verify replay; keep the artifact immutable.
