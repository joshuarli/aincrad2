# Release artifact integration evidence

Status: implementation and focused checks completed; final isolated consumer
acceptance and integration are pending. This is not a completed milestone or a
passing full CI claim. The owner retains the failing morale-cascade gate and has
accepted its measured 54.7% result as an existing balance failure for proceeding.
That acceptance does not supply the pending source-free or profile-parity evidence. See
[CI-PORTABILITY-EVIDENCE.md](CI-PORTABILITY-EVIDENCE.md).

The implementation maps campaign work packages 1B–1F to `a2-release`, Cardinal's
staged release producer, Worldlab's optional `authoring` feature and run format
19. The immutable directory format, ownership and limits are described in
[RELEASE-FORMAT.md](RELEASE-FORMAT.md), the producer in
[RELEASE-PRODUCER.md](RELEASE-PRODUCER.md), and the consumer/archive in
[RELEASE-WORLDLAB.md](RELEASE-WORLDLAB.md). Baseline and integration source history
are recorded in the portability evidence rather than inferred from an unchanged
version number.

## Source epochs and actual artifacts

Baseline capture used committed source
`f0ff0e24e11519e2c23da016d9786b3f985e7d95` and the preserved native executable
`.work/release-m1/baseline-tools/worldlab`. Existing RUN17 seven-day runs are in
`.work/bounded-portability-20261010/s1`, `s2`, and `s42`; their source manifests,
byte digests and actual replay results are retained. Their source executed at
`7170a141218b07781054eeb6c6fb5629ea01b886`; the subsequent bounded-test commit is
not a claim that those artifacts were regenerated.

The owner integrated outing purpose while this work was active. Current base
commit is `cd0f5037211990c5d4db5fe44bc7aabbe9210ad7`, with pending implementation
patches. Outing purpose independently uses SAVE60 and legacy RUN18. Artifact
packaging therefore uses RUN19 and does not itself change causal serialization.
The later counted-rescue narration correction uses NARRATION16 for its actual
new consumer capability, independently of packaging.

Actual immutable intermediate artifact `.work/m1-release-described.a2`:

| Identity or measurement | Actual value |
| --- | --- |
| Release ID | `ed711361c9eccd94c7574f861e7adab4ab695c33d9ddae3797adea07848bd85b` |
| Engine source identity | `ac6479978395acd474dfd9fda2c25692942f1544ef4bbcac166138cc4df87bef` |
| Producer source identity | `d3b9c74706910bf59c4b4d0d6b9947a34392844173ab9dea416d603f55c3589c` |
| Source provenance | dirty `cd0f5037211990c5d4db5fe44bc7aabbe9210ad7` |
| Selection | six people, one active floor, ordinary authored recipe |
| Files / bytes | nine files, 6,015,881 bytes |
| Readable calibration report | 32,626 bytes, generated from selected typed values |
| Decoded items / string bytes | 327,551 / 5,329,982 |
| Native build / verify time | 1.115s / 0.040s, iteration build; no performance claim |

This artifact predates the target-triple identity input, combined structural
battle correction and counted-rescue narration. Earlier artifacts are preserved;
none is relabeled as final combined-source qualification. Six pack payloads in
the described artifact exactly match its previous artifact; report/provenance
changes alter release identity without recompiling gameplay semantics.

## Executed focused checks

Commands used the pinned `nightly-2026-09-15` Rust toolchain and existing targets,
with serialized original-workspace Cargo access. No formatter, new third-party dependency,
push or full-year qualification was performed by this integration.

- Shared bounded pack codecs: 23 focused checks passed after reproducing eight
  baseline failures. Commands and limits are in [PACK-DECODING.md](PACK-DECODING.md)
  and `.work/release-m1/codec-notes.md`.
- World content validation: 84 library tests passed, then two lawful floor/player
  override regressions passed (`2 passed; 84 filtered`, 33.80s build).
- Battle runtime validation: nine focused tests passed, including 47 malformed
  cases and five valid assertions; `.work/release-m1/battle-validation-tests.log`.
- Presentation validation: five focused tests passed within the release core.
- Producer: ten tests passed in 10.52s, covering relocated source identity,
  ordered overlays, selected population, unsupported overlay facets, atomic
  failure, locked publication, concurrent producers and existing destinations.
  A strengthened selected calibration assertion passed in 0.88s. It verifies
  actual human-readable control names/values and ordinary null variant metadata.
- Release core: 25 unit tests passed (47.21s build), then seven explicitly invoked
  complete-artifact tests passed (12.58s build, 0.98s tests) using the described
  fixture. These inspect its declared engine for loader-boundary checks; they
  do not claim current-host simulation parity. Logs:
  `.work/m1-release-unit-described.log`,
  `.work/m1-release-artifact-described.log`.
- Worldlab: 36 focused tests passed: authored release/archive/source/input and
  option checks 6; experiments 10; matrix 4; storage 11; consumer CLI 4; production
  dependency graph 1. The consumer `--no-default-features` compile check passed.
  These include a real presentation-only telling source edit with distinct
  release identity and identical other packs, world hash, snapshots and retained
  causal streams; actual external input replay; engine mismatch for inspection
  versus execution; consistent executable identity; variant recipes; and explicit
  legacy RUN17/RUN18 rejection. Commands and output are retained in
  `.work/release-m1/worldlab-notes.md` and `worldlab-*-current-*.log`.

After reintegrating the verified battle, narration and reporting corrections,
the primary checkout reran all six Worldlab release tests successfully:
`cargo test -p a2-worldlab --profile iteration-test --bin worldlab release_`.
Compilation took 2m46s and the tests took 1.64s. The exact transcript is
`.work/release-m1/worldlab-release-integrated-tests.log`. This checks the combined
draft's archive, relocation, input replay, source-option rejection and
presentation-only identity behavior; it does not replace isolated consumer
acceptance or a passing full CI run.

The combined draft also passed the focused late-summon roster regression:
`cargo test -p a2-worldlab --profile iteration-test --lib report::tests::a_fight_roster_omits_a_planned_summon_that_never_entered -- --exact --nocapture`.
Compilation took 1m29s; one test passed in 0.64s. Its caught integrity panic is
the intentional missing-initial-combatant negative case, not a test failure.
Transcript: `.work/release-m1/worldlab-roster-integrated-test.log`.

Representative exact hard checks:

```sh
cargo test -p a2-content --profile iteration-test --lib integrity::tests::selecting_ -- --nocapture
cargo test -p a2-battle --profile iteration-test --lib pack_validation::tests -- --nocapture
cargo test -p a2-cardinal --profile iteration-test --lib release::tests
cargo test -p a2-release --profile iteration-test --lib
A2_RELEASE_FIXTURE=.work/m1-release-described.a2 cargo test -p a2-release --profile iteration-test --test artifact -- --ignored --nocapture
cargo test -p a2-worldlab --profile iteration-test --bin worldlab release_
cargo check -p a2-worldlab --no-default-features --bin worldlab
```

The shell snippets summarize executed command contracts; the logs retain actual
absolute Cargo paths and fixture arguments. They are not commands to run against
a preserved intermediate artifact after its owner format becomes unsupported.

## Remaining integration acceptance

[tools/release_acceptance.py](../tools/release_acceptance.py) is a reviewable thin
host harness. Its syntax/help checks passed; its actual final experiment has not
run. It prepares real source/artifact pairs using the same prebuilt authoring
executable and a compiler-free consumer, compares complete persistent bytes and
inputs, then requires a different network namespace, hidden source tree and empty
working directory. It checks all required CLI routes, two concurrent consumers,
immutable artifact bytes and moved-run replay. No build or isolation fallback is
hidden inside it.

The host supports `unshare -Urnm` and a private mount namespace. This capability
probe is not the source-free experiment. A final combined-source producer and
compiler-free executable must be built, their bytes/pins recorded, and the actual
isolated experiment run. Debug/iteration/release parity, the final acceptance
register and actual Make-wrapper execution remain pending. No deployment,
production approval, publisher trust, Goose cutover or campaign M2 work is claimed.
