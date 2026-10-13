# Verification operations

Run development commands from the repository with the pinned Rust/Lean toolchains,
`RUSTC_WRAPPER=kache`, and `TMPDIR` under the primary checkout's `.work/tmp`.
The adapter has its own Cargo workspace and `verif` profile. Do not run formatters.
Use focused named tests while changing it; complete campaign gates run on integration.

## Current qualification state

The current integration is developmental, not a qualified subject. The
[status report](../verification/REPORT.md) records the latest central proof gate,
historical mutation and recovery observations, resolved materialized-release
admission finding, and remaining close gates. Dossier `/5` is documented below;
the staged mutation report path remains globally disabled pending stable fresh
mutant artifacts.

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

A nomination has these exact fields: `schema` (`a2-verification-dossier/5`),
`release`, `inputs`, `bindings`, `requirements`, `commands`, `assumptions`,
`known_failures`. Each input has mandatory `path`, `blake3` and `retention` fields.
`retention` is `ordinary` or `source-snapshot`, never a role-name inference or default.
Releases, executables, drill artifacts and parity inputs require `ordinary`.
The input names
`executable`, `adapter`, `checker`, `spec-source`, `semantic-closure`, `contracts`,
`profile`, `lean-toolchain`, `lean-dependencies`, `axiom-policy`, `extraction`,
`independent-reader`, `corpus`, `generators`, `workload`, `rust-toolchain`, `case-map`,
`proof-registry`, `lean-runtime` are required.
The contract input is the directory of sharded contract JSON files; `reference-v1`
obligations are read from it. Source/closure inputs must be generated and reviewed by
the existing proof integrity harness, not invented hashes of theorem names.

Ordinary inputs still reject every symlink and special file. Explicit source
snapshots preserve only `crates/worldlab/src/report/templates/battle` with the
literal target `../../../../battle-text/src/templates`. Its resolved target must
be `crates/battle-text/src/templates` inside that same snapshot; ancestors and
the entire target subtree must be link-free. Both source and retained destination
are checked. No other aliases or special files are accepted, and aliases are never
flattened. Use `a2-verification digest source-snapshot --file ROOT` for this mode's
name/kind/length/byte-bound identity; ordinary `digest --file INPUT` is unchanged.
Snapshot files preserve source file permissions; new directories follow the local
umask. Snapshot alias creation supports Linux/macOS. Retained-input census and
reproduction understand the explicit kind; aliases outside typed snapshot inputs
fail. Older requests missing `retention` are rejected, including standalone drill
and parity input objects. No older dossier is silently upgraded.

Bindings use those input identities plus `release` (directory digest), `release-id`,
`release-manifest`, `calibration` (effective-calibration payload digest), `engine`
(semantics source ID), `target`, `rust-build-toolchain` (worldlab's actual build
toolchain text), `build-profile` and `features` (canonical JSON array encoded as a
string). `rust-toolchain` identifies retained source toolchain configuration and is
distinct from the executable's recorded compiler toolchain.

Every requirement names `contract`, `class`, `command` and nonempty unique `case_ids`.
Every command names `id`,
`program` (a retained input name), `args`, `env`, `timeout_ms`, `report`,
`observations`, `expected_cases`, `report_kind`, `expected_ids` and `case_contracts`.
Arguments expand `{release}`, `{input:NAME}`
and `{output}` to the retained bytes and a new command directory. Original absolute
input paths are refused. Environment values use the same substitutions; no ambient
environment is inherited. A report is a relative output path; `exit` is reserved for
`actual-engine` and `proof-recheck`. Report commands need an exact positive
`expected_cases`. `expected_ids` lists exactly the unique case identities, or shard
names for exhaustive recipes. Report kinds are `subject-exercise`, `audited-proof`,
`conformance`, `exhaustive-recipe`, `seeded-recipe`, `build-parity`, `requirements`, `information`,
`server-drills` and `mutation-detection`. The last currently fails closed because its
handler is unqualified. Kinds bind the nominated harness entry point and the
evidence classes it can establish; changing only a class label cannot broaden it.

The guarded mutation seam uses additional pinned `mutation-root` (source-snapshot)
and `mutation-plan` (ordinary) inputs/bindings. A plan has schema
`a2-verification-mutation-plan/2` and `commands`, mapping each mutation command ID
to explicit nullable `oracle`/`cases` input names and `records`. Each record ID maps
to explicit nullable `baseline`/`workload` input names. Omission is an error, not
null. Semantic records require separately retained clean baselines; a harness
self-test requires null rather than an invented baseline. Workloads belong to
individual mutations, so mixed selections do not invent a release dependency for
other detector kinds. Source/evidence paths must use the owned writable stage,
never retained inputs. Duplicate/joined controlled flags are refused.
The `/1` plan is refused. A release-corpus record's workload names an ordinary
retained evidence-root directory containing `release/shipped`. The independently
inspected full shipped subtree must match the dossier's nominated release digest;
its retained path is passed explicitly to the typed subject resolver. Only that
subtree is copied to the owned stage's `.work/evidence/release/shipped`, the runner's
actual selection path. `--release` is refused because mutation-check does not consume
that flag. Missing workloads cannot trigger an implicit build. Other mutation kinds
must select null, and one command cannot select multiple workload directories.

`mutation-check --report FILE` exports only records read after successful fresh
check calls and matched against their returned execution results; failed builds
cannot export a passing certificate. Runtime mutation dossier admission remains
disabled pending a genuine focused CLI/archive round trip and strict shared raw
detector-report validation. The reader accepts only `a2-mutation-certificates/2`;
`/1` is refused. Each named row has a strict detection and closed artifact descriptor.
Source references resolve under the owned staged source while running, and under
`inputs/mutation-root` after archival. All other references resolve under staged
`.work/evidence` while running and the command's `mutation-evidence` export after
archival. Exact producer-relative names are preserved; no private build-path naming
is reconstructed. All declared streams/reports/binaries, lengths, modes and digests
are revalidated before cleanup. Clean and mutant binaries are separate roles;
self-tests have neither. A missing process status is malformed; a null signal exit
does not establish completed detection. Existing export roots are not overwritten.
These fixture-level reader/stage controls do not qualify actual mutation execution.
Seeded recipes supply conformance only; exhaustive evidence requires the actual
exhaustive generator, complete generation and execution of every declared shard.
Each observation has a relative `path` and `pointer` (JSON pointer,
or null to compare exact file bytes).

`case_contracts` maps each exact case/shard identity to a nonempty unique array of
contract IDs. Direct execution/checker commands use the single identity `execution`.
Each requirement's case IDs must explicitly map to its contract. The independently
reviewed, retained `case-map` input has schema `a2-verification-case-map/1`, profile
`reference-v1`, and `commands` mapping each command ID to `{report_kind,cases}`;
`cases` must equal that command's `case_contracts`. Its input digest is also a binding.
Unknown contracts, missing commands and changed mappings fail closed. Information
reports additionally require each actual case's `contracts` to match its map exactly.
For formats without intrinsic contract tags this reviewed map is trusted policy
interpretation, not a Rust correctness proof. Passing execution records retain
individual `{case,contract,class,status}` evidence entries. Policy requires every
requested entry; a passing unrelated command cannot discharge it. Older dossier
versions and missing mappings are rejected, never silently upgraded.

The actual engine command has kind `subject-exercise`, must begin with `run --release {release}` and retain an
observation of `/final_hash` in its produced `world/meta.json`. Its output path is
new, for example `-o {output}/world`. The proof command has kind `audited-proof`,
program `checker`, exactly `--fresh Aincrad`, report `exit`, and empty environment
and observation overrides. These fields select the fixed adapter capability; they
do not authorize arbitrary checker commands. Neither raw exit supplies implementation
conformance, mutation or recovery evidence. `requirements` wraps the existing register checks
through their optional `--report` flag and supplies checker-run evidence only.
The parity command invokes retained adapter `build-parity` with a retained parity
recipe, overridden `--engine {input:executable}` and `--release {release}`, a new
`--root {output}/parity` and `--report {output}/report.json`. Require its complete
report and expected seed count. Additional profile commands must carry all evidence
classes in the retained register; omitted obligations fail before execution.

The proof capability requires ordinary retained `proof-registry` and `lean-runtime`
inputs and bindings. The runtime's `bin/leanchecker` must match the separately pinned
checker. Specification source must contain no `.lake`, `.olean`, `.ilean` or
`lakefile.lean`; its Lake TOML, empty dependency manifest, toolchain and four audit
sources must match the adapter's fixed project. The strict axiom-policy object is
`{"schema":"a2-proof-axiom-policy/1","allowed_axioms":["propext","Classical.choice","Quot.sound"]}`.
Every claimed formal name must be in the nonempty retained registry.

In a new writable project, one overall deadline covers fresh `Aincrad`/audit build,
the new audit executable's exact-registry and semantic-closure check, and fresh
kernel replay. Source bytes, compiled Lean closure, audit executable and every
retained proof input, including the whole runtime, are rechecked. `proof-gate.json`
(`a2-proof-gate/1`) binds the three completed stages and their stdout/stderr bytes.
This unsigned integrity report cannot authenticate its publisher. Raw replay of
cached objects, `sorry` or custom axioms cannot mint proof credit through this path.

```sh
a2-verification dossier --file NOMINATION.json --report NEW_DOSSIER_DIRECTORY
a2-verification policy --file DOSSIER/verification.json --cases NOMINATION.json
a2-verification reproduce --file DOSSIER/verification.json \
  --cases INDEPENDENT_PINNED_NOMINATION.json --report NEW_REPRODUCTION_DIRECTORY
```

The independently pinned nomination must be supplied again to the reader and
reproducer. Reading a dossier's own requirements as the caller's authority would
permit weakening the claim. The reproducer never reopens the original source paths:
it verifies the exact retained-input roster and each nominated identity before and
after copying into a new directory, reruns every recipe and diagnoses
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

Old `/1` requests are rejected rather than filled with default report kinds or IDs;
none was a qualified closing dossier. Recreate the nomination and affected evidence.

A fresh `server-drills` command executes input `server-driver`, with explicit
`A2_SERVER_TEST_BINARY={input:server}` and `A2_SERVER_TEST_RELEASE={release}`.
Retain both executable inputs and their `server`/`server-driver` bindings. The
runner parses its complete stdout as strict JSON Lines and writes the sealed report;
it accepts no Docker text, skipped lines, missing/duplicate case IDs or wrong header
subject. Nominate all thirteen server/hybrid case IDs. `A43-wrong-build` remains a
native injected-durable-build-mismatch refusal; it claims no alternate implementation
execution. `A43-altered-executable` invokes copied executable bytes with a trailing
byte, changing identity while retaining code semantics. Separate not-run diagnostics
retain the unestablished alternate-implementation and native subjective-reader claims.
They never become additional passing cases. Driver library-reader scope remains explicit.

For developmental inspection, `drill-report --file SUBJECT --cases RECORDS --report
NEW_REPORT` accepts a strict `DrillSealRequest`: `release`, `server`, `driver` pinned
inputs and `records_format` (`json-lines` or `json-array`). It verifies the actual
input bytes and header, then exports a report with `fresh_execution=false` and a
nonpassing assurance status. Its exit 0 means the import/export operation succeeded,
not that recovery was rerun or a subject qualified. Use a structured file; retain
mixed Docker/driver `raw.log` for humans. Historical imported records never become
closing evidence.
