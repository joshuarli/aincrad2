# Verification operations

Run development commands from the repository with the pinned Rust/Lean toolchains,
`RUSTC_WRAPPER=kache`, and `TMPDIR` under the primary checkout's `.work/tmp`.
The adapter has its own Cargo workspace and `verif` profile. Do not run formatters.
Use focused named tests while changing it; complete campaign gates run on integration.

```sh
cargo test --manifest-path verification/adapter/Cargo.toml --profile verif \
  --bin a2-verification dossier_ -- --test-threads=1
cargo build --manifest-path verification/adapter/Cargo.toml --profile verif \
  --bin a2-verification
```

`a2-verification digest --file PATH` computes a file or directory input identity.
Directory identities bind ordered names, node kinds and content digests under the
`a2-verification-tree-v1` domain. Use the actual closing release and release-profile
worldlab from the same source commit. Archive the executable separately from the
adapter-linked binary. Never place evidence inside the release's nine-file directory.

Build-parity input has `release` and `executable` objects (`path`, `blake3`), at least
three distinct integer `seeds`, positive `days` and positive `timeout_ms`. Its output
contains the actual executable and adapter digests, release tree identity, linked
engine descriptor, case counts, each build's full final causal hash and exact failures.

```sh
a2-verification build-parity --file PARITY.json --engine ENGINE --release RELEASE \
  --root NEW_PARITY_DIRECTORY --report PARITY_REPORT.json
```

A nomination has these exact fields: `schema` (`a2-verification-dossier/1`),
`release`, `inputs`, `bindings`, `requirements`, `commands`, `assumptions`,
`known_failures`. Each input is a pinned `path`/`blake3` object. The input names
`executable`, `adapter`, `checker`, `spec-source`, `semantic-closure`, `contracts`,
`profile`, `lean-toolchain`, `lean-dependencies`, `axiom-policy`, `extraction`,
`independent-reader`, `corpus`, `generators`, `workload`, `rust-toolchain` are required.
The contract input is the directory of sharded contract JSON files; `reference-v1`
obligations are read from it. Source/closure inputs must be generated and reviewed by
the existing proof integrity harness, not invented hashes of theorem names.

Bindings use those input identities plus `release` (directory digest), `release-id`,
`release-manifest`, `calibration` (effective-calibration payload digest), `engine`
(semantics source ID), `target`, `rust-build-toolchain` (worldlab's actual build
toolchain text), `build-profile` and `features` (canonical JSON array encoded as a
string). `rust-toolchain` identifies retained source toolchain configuration and is
distinct from the executable's recorded compiler toolchain.

Every requirement names `contract`, `class` and `command`. Every command names `id`,
`program` (a retained input name), `args`, `env`, `timeout_ms`, `report`,
`observations` and `expected_cases`. Arguments expand `{release}`, `{input:NAME}`
and `{output}` to the retained bytes and a new command directory. Original absolute
input paths are refused. Environment values use the same substitutions; no ambient
environment is inherited. A report is a relative output path; `exit` is reserved for
`actual-engine` and `proof-recheck`. Report commands need an exact positive
`expected_cases`. Each observation has a relative `path` and `pointer` (JSON pointer,
or null to compare exact file bytes).

The actual engine command must begin with `run --release {release}` and retain an
observation of `/final_hash` in its produced `world/meta.json`. Its output path is
new, for example `-o {output}/world`. The checker command must include `--fresh`.
The parity command invokes retained adapter `build-parity` with a retained parity
recipe, overridden `--engine {input:executable}` and `--release {release}`, a new
`--root {output}/parity` and `--report {output}/report.json`. Require its complete
report and expected seed count. Additional profile commands must carry all evidence
classes in the retained register; omitted obligations fail before execution.

```sh
a2-verification dossier --file NOMINATION.json --report NEW_DOSSIER_DIRECTORY
a2-verification policy --file DOSSIER/verification.json --cases NOMINATION.json
a2-verification reproduce --file DOSSIER/verification.json \
  --cases INDEPENDENT_PINNED_NOMINATION.json --report NEW_REPRODUCTION_DIRECTORY
```

The independently pinned nomination must be supplied again to the reader and
reproducer. Reading a dossier's own requirements as the caller's authority would
permit weakening the claim. The reproducer never reopens the original source paths:
it copies retained inputs into a new directory, reruns every recipe and diagnoses
the command, field, expected identity and actual identity at a mismatch.
Source input paths are retained provenance and excluded from the nomination digest;
relocating equal pinned bytes preserves the claim, while changing requirements,
commands, assumptions or any input identity changes it.

`verification.json` is canonical JSON. Sidecars are `contracts.json`,
`proof-report.json`, `conformance-report.json`, `content-report.json`,
`recovery-report.json`, `mutation-report.json`, `trust.json`, `reproduce.json` and
`files.json`. `inputs/` retains binaries/specification/corpus bytes, `runs/` retains
command outputs; `cases/index.json` and `logs/index.json` locate those bytes without
duplicating them. The file census binds every regular evidence file's path, length
and digest except the manifest and census themselves, which cannot self-hash.
Unexpected/missing/changed files fail the census. Manifest/request binding is checked
against the independent nomination.

Exit 0 means every requested requirement passed. Exit 1 is a nonpassing evidence
decision; exit 2 is malformed input, wrong nomination or retained-byte integrity
failure. A timeout remains inconclusive. New-directory creation prevents overwriting
old evidence. Failed partial directories can be inspected but are never completed
dossiers. Clean proof rebuilding, actual server drills, unsupported harness-report
integration and a fresh closing subject are owed before claiming campaign completion.
