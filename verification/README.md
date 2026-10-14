# Verification workspace

This development-only workspace pairs Lean 4 models with a Rust adapter that exercises
selected production helpers, plus fixtures and review records. It covers registered
contracts, profiles and cases; it does not specify or prove the whole production engine.
Nothing here enters the production simulation loop. The current work record is in
[CAMPAIGN-LEAN-VERIFICATION.md](../docs/CAMPAIGN-LEAN-VERIFICATION.md).

Run `make verification-check` for the registered Lean proof and audit checks,
`make verification-negative` for rejection fixtures, `make verification-smoke` for the
vertical slice, or `make verification-release-corpus` for the release corpus. These are
bounded checks and are not the repository's complete simulation gate (`make ci`).

## Qualification workflows

`make verification-full PROFILE=reference-v1` gathers the proof spine, negative
fixtures, hand-authored and generated reference conformance (including time traces),
795 foundation shards and the three battle anatomy shards, the release corpus, paired
information cases, accepted-release session restore, settlement boundary tests, choice
privacy, observation traces, content-read and extraction audits, contract evidence,
transition and extraction coverage, the scenario matrix, and mutation evidence. The
exhaustive checks record bounded completion separately from conformance; the battle
runner validates all 64,256 generated cases, and the foundation runner validates its
795 unique shard commands and manifest-declared case total. Missing prerequisites or
incomplete outputs remain nonpassing. The settlement runner requires the exact five registered
public-boundary test identities and a matching test summary; it is `checker-run`, not
Lean conformance. Session restore is run only against the existing accepted
`release/shipped` artifact, and remains checker-run evidence without a Lean comparison.

The full report uses schema `a2-verification-workflow/1`; every item row carries its
own evidence class, so model proof, checker run, conformance, and mutation detection
statuses stay distinct. The matrix section also summarizes all 50 registered pairs;
missing producer output remains `not-run` rather than being inferred from structural
matrix checks. The paired information small-state run emits separate conformance rows
and a `bounded-exhaustive` completion row; its bound covers initial observation and
decision pairs, not state transitions. The workflow retains every result and continues
after ordinary evidence failures. Terminal cleanup failure prevents later effectful
dispatch while preserving failed runner rows. It succeeds only when every required result is `pass`; `not-run`, `inconclusive`,
`unsupported`, and `not-applicable` remain nonpassing. Mutation evidence is checked
against each current patch and expectation digest. The workflow checks retained records;
it does not rerun every mutation by default, and a build failure is never a mutation
detection.

`make verification-drills` builds the local server and a matching release, then drives
the actual server executable through the PostgreSQL 18 recovery drills. It starts a
disposable container on an ephemeral `127.0.0.1` port and keeps its data and temporary
release under the primary repository's `.work/tmp`. It attempts to remove the container
and scratch directory on every normal success or error return, reports cleanup failures,
and exits nonzero if the case set is incomplete or any case does not pass.

`make verification-release RELEASE=/abs/release ENGINE=/abs/worldlab
PROFILE=reference-v1 EVIDENCE=/abs/new-evidence NOMINATION=/abs/request-v5.json`
creates and evaluates a dossier for the nominated immutable release and executable.
The independent dossier `/5` request must pin the case map and every required input;
the release, executable, and profile flags must agree with those retained paths and
the case-map profile. The evidence directory must be new and outside the release
directory. `make verification-reproduce EVIDENCE=/abs/evidence
NOMINATION=/abs/request-v5.json OUTPUT=/abs/new-reproduction` rechecks the retained
dossier and reruns its retained commands into a separate, new output directory; run it
from a second worktree for independent reproduction. Both commands require the
recorded evidence bindings and fail closed when an input or required result is missing
or differs. There is no fallback to older dossier formats.

Proof credit uses `audited-proof`, not raw checker exit. The adapter rebuilds the
retained cache-free specification, runs its fixed statement/axiom audit against the
retained proof registry, then performs fresh kernel replay with the retained Lean
runtime. All three stages and copied input identities must agree. This is unsigned
local evidence, not publisher authentication or proof of the Rust implementation.

The direct CLI forms are `workflow full --root ROOT --oracle ORACLE --evidence
EVIDENCE --profile PROFILE`, `workflow drills --root ROOT`, `workflow release --release
RELEASE --engine ENGINE --profile PROFILE --evidence NEWDIR --nomination REQUEST`, and
`workflow reproduce --evidence DOSSIER --nomination REQUEST --output NEWDIR`. All paths
are absolute; dossier and reproduction destinations must not already exist.

The full profile is currently expected to remain nonpassing while registered coverage,
review, matrix, and mutation rows are still open. The workflow reports those gaps instead
of promoting absent or unsupported results.

## Layout

```text
lean/        Lake package (core Lean only); Aincrad/{Foundation,Semantics,World,Time,Battle,Content,
             Information,Durability,Composition,Proofs,Oracle,Audit}
adapter/     separate Cargo workspace (own Cargo.lock): the a2-verification tool and domain drivers
contracts/   <domain>.json obligation registers; profiles/ the exact semantic profiles
transitions/ <domain>.json: every implementation mutation entry point and its abstract effect
extraction/  <domain>.json: production field -> specification field mapping and omissions
surfaces.json  controller/publication field classification (information domain)
protocol/    SPEC.md and literal wire fixtures
corpus/      hand-authored, generated (recipes), regressions, mutations, releases, paired
reviews/     <contract id>.md written by review lanes
baselines/   reference.json, known-failures.json
drills/      real recovery drills
```

## Register schemas (the integrator owns these; lanes add entries, never fields)

All files are JSON, UTF-8, keys sorted, one entry per line group, stable IDs.

`transitions/<domain>.json`: `{"domain": "...", "entries": [Entry]}`, `Entry` =
`id` (e.g. `world.apply.transfer`), `symbol` (Rust path), `path` (`file:line`, line is a hint),
`kind` (`public-act` | `public-api` | `primitive` | `scheduled-event` | `internal` | `restore`),
`effect` (abstract effect name), `touches` (state components), `preconditions`, `failures`
(failure classes), `driver` (`public-api` | `owner-test` | `none`), `coverage`
(`unmapped` | `mapped` | `blocked`), `notes`.

`extraction/<domain>.json`: `{"domain": "...", "entries": [Entry]}`, `Entry` =
`production` (type.field), `path`, `spec` (specification field or null), `status`
(`modeled` | `parsed-unmodeled` | `unsupported` | `omitted`), `reason`.

`surfaces.json`: `{"surfaces": [{"surface","type","path","audience","fields":[Field]}]}`, `Field` =
`name`, `class` (`public-rules` | `own-state` | `authorized-perception` | `remembered-observation` |
`sourced-belief` | `explicitly-shared` | `consequence-disclosure` | `privileged-diagnostic`),
`provenance`, `precision`, `ordering`, `notes`.

`contracts/<domain>.json`: `{"domain","entries":[Contract]}`, `Contract` = `id`, `priority`, `area`,
`statement` (plain language), `formal` (theorem names), `depends` (definitions), `profile`, `symbols`,
`assumptions`, `witnesses`, `negatives`, `evidence` (required classes), `status` (an object keyed by class:
`model-proof`, `instance-proof`, `checker-run`, `conformance`, `bounded-exhaustive`, `recovery-drill`,
`mutation-detection`, each `pass|fail|not-run|inconclusive|unsupported|not-applicable`), `cases`, `gaps`,
`owner`, `reviewer`, `history`.

Evidence classes are never collapsed into one flag.
The reviewer remains an optional string. A formal `model-proof` or `instance-proof` pass needs a named
reviewer whose review requirement passes; without one, the review requirement is `not-run`. Conformance-only
claims may omit a reviewer. A reviewer string may name one explicit flat document under
`verification/reviews/`; when it does, that exact document is checked, and `reviews/<id>.md` remains a separate
canonical-document requirement. Without an explicit path, `reviews/<id>.md` is the review target. Pending or
unreviewed declarations are `not-run` without opening a file. Review paths reject symlinks and paths outside the
review directory.

A named review passes only with `verification/reviews/<id>.json`, a strict
`a2-verification-review/1` certificate whose `contract`, non-empty reviewer identity, and `approved` decision
match the declaration. An explicit Markdown path is paired with a reviewer name before the path, for example
`review-lane: verification/reviews/fresh-summary.md`. The certificate shape is
`{"schema":"a2-verification-review/1","contract":"...","reviewer":"...","decision":"approved","subject":{"statement_blake3":"...","profile_id":"...","profile_blake3":"...","formal":[{"theorem":"...","registry_fingerprint":"..."}],"claim_blake3":"..."}}`.
The subject fields must match the current contract, profile tree and registry. The claim digest is BLAKE3 over
`a2-verification-review-claim-v1\0` followed by canonical JSON of the contract's reviewed fields: ID, area,
statement, profile, formal theorem names, dependencies, symbols, assumptions, witnesses, negatives, required
evidence classes, cases and gaps. Statuses, owner, priority, reviewer and history are deliberately outside the
reviewed claim. Missing certificates are `not-run`; malformed, rejected or stale certificates fail. The JSON
certificate supplements rather than replaces the Markdown review document.

## Actual-executable A42 matrix pair

Pair reports now use the breaking `a2-matrix-pair/5` format. Its typed subject
distinguishes actual server execution, adapter-linked execution with an actual oracle,
and unexecuted files supplied with observations. The closed producer capabilities are
`captured-a42-server`, `captured-wire-boundary`, `captured-release-init` and
`supplied-observations`. Release initialization has its own completed capability;
it cannot masquerade as a completed state trace.
Every current producer records `developmental-unqualified`: these reports do not
nominate an executable, establish build parity or qualify an R8 row. Older `/3` and `/4`
reports are historical unqualified evidence and are rejected by the current reader.
Opaque native-fault and artifact-fault labels have no registered producer and are
rejected. Report parsing validates file facts and trace completion; it cannot
authenticate externally fabricated reports.

### Retained release initialization pairs

`a2-verification matrix-release-init --file REQUEST --root REPO` executes the
registered A39 retained-fixture refusal/control pair. The strict request is:

```json
{
  "schema": "a2-matrix-release-init-request/1",
  "pair_definition": "/absolute/repo/verification/corpus/paired/a39-release-init-example.json",
  "adapter_executable": "/absolute/path/to/a2-verification",
  "oracle_executable": "/absolute/path/to/oracle",
  "evidence_root": "/absolute/private/retained-evidence",
  "timeout_ms": 30000
}
```

The pair definition uses `a2-r8-paired-release-init-inputs/1` with `row`,
`request_source`, actual `case` and `control` request IDs, `contrast_field` equal to
`/params/release`, and nonempty `scope`. Each of `case_expected` and
`control_expected` independently names `native` and `oracle` results. The case
must declare the same named `{"kind":"refused","class":"loader-class"}` on
both sides; the control must declare `{"kind":"applied"}` on both. Different
expected classes remain unsupported parity, not agreement.

The source under `verification/corpus/matrix/release-init/` contains exactly two
LF-terminated, canonical wire2 Init requests, case then control. Both use the
release domain and `release.params/1`; only the safe relative `params.release`
reference differs after excluding IDs. Changing the reference proves selection of
two retained fixtures, not a one-field artifact mutation. There are no fake trace
steps, Validate or Transition calls. The ordinary nonempty trace rules are unchanged.

Both actual peers and the identity child receive the explicit `A2_EVIDENCE_ROOT`;
inherited root selection is ignored and `A2_CARDINAL` is removed. The adapter must
be the executing driver's actual bytes and use its compile-time source root, as
with ordinary pairs. One timeout of 1 to 60,000 milliseconds covers launch,
identity, all four Init answers and successful peer completion. Owned process
groups, reap and pipe-worker cleanup use separate bounded termination budgets;
cleanup failures are reported alongside the primary execution failure.
Numeric group-signaling authority is consumed by the termination attempt. Completed
cleanup retains its result; repeated abort or Drop does not signal that group again,
including after a worker failure. An unreaped child may still need a later bounded
cleanup attempt, without regaining numeric group authority. An unreaped same-driver
anchor reserves group identity while the signal helper may still act. A real
status-collection probe grants the borrowed reaping guard; unknown policy cannot
grant it. One shared permit prevents replacement signal helpers while another is
pending. Pending children/workers and fully observed cleanup failures stay in the
invocation owner, and exclusive shutdown requires all live guards/groups to be
released first. This assumes no foreign child reaper or later signal-policy change;
it is not universal process supervision. Configuration currently supports Linux
only and explicitly refuses macOS pending descriptor-spawn ordering review.
Linux also requires a trusted, accessible kernel proc mount: probes and anchors
execute through `/proc/self/exe` so replacing the driver pathname does not select
a different executable or leave a deleted pathname as the launch target.

Fixture directories must already exist under private, trusted, unreplaced parents.
Capture does not inspect, repair or materialize a malformed fixture. It records a
sorted immediate ordinary-file census, file bytes identities, and root/file OS
identities. Missing payloads and undeclared files reach both real loaders unchanged.
At most 64 entries and 128 MiB total captured bytes, including the manifest and
undeclared files, are supported. The manifest is bounded to 64 KiB, known JSON
payloads to 8 MiB, and pack or undeclared files to 32 MiB, before allocation and
again while reading against growth. Links, nested directories, special files,
non-UTF-8 names, absent roots and over-bound fixtures are unsupported captures,
not evidence of a loader refusal. Persistent additions, deletion, replacement or
content changes fail completion and re-admission. These checks do not defeat an
adversarial write-and-restore between peer reads; retained inputs must stay private.

Reports use `captured-release-init`, adapter-linked subjects,
`inspected-init-fixtures` release usage, and `release-init` sources. Sources bind
the bounded request file, pair definition, exact request-source bytes, explicit
evidence root, both fixture references/census digests and captured current source
tree. Header release identity belongs only to the actually accepted control;
no malformed-case identity or execution authorization is inferred from it. Strict
`mode: init` observations retain one exact request, one full reply, an independently
authored expectation and successful peer completion per member and side.
Unexpected case acceptance, refused control, matched Unsupported/IntegrityFailure,
wire errors, mismatched identity/input/effects, timeout, nonzero exits and extra
records cannot publish a completed report. A refused Init is a completed call, not
a completed state trace. The evidence remains `developmental-unqualified`, and A40
retained-handle/archive/relocation behavior is outside this init-only capability.

`a2-verification matrix-boundary --file REQUEST --root REPO` executes an ordinary
canonical case/control pair against the explicitly selected adapter and oracle.
The strict request is:

```json
{
  "schema": "a2-matrix-boundary-request/1",
  "pair_definition": "/absolute/repo/verification/corpus/paired/a11-stale-wake.json",
  "adapter_executable": "/absolute/path/to/a2-verification",
  "oracle_executable": "/absolute/path/to/oracle",
  "release_directory": "/absolute/path/to/release",
  "timeout_ms": 30000
}
```

Request, pair and executable paths must be absolute regular files without symlink
components; the release path names an absolute inspected artifact directory. Requests
are limited to 64 KiB before their contents are read: metadata is checked first,
and the descriptor read is independently bounded against concurrent growth. The
same bound applies when the request snapshot is rechecked. The per-reply/exit
deadline is 1 to 60,000 milliseconds. Pair definitions, canonical trace files,
source/content trees and selected executable files are trusted repository or
owner-selected artifact inputs, captured in full; they have no aggregate byte cap.
Their parent directories must remain trusted and unreplaced throughout execution.
The selected adapter must support `identity` and `call-stream`; its observed executable
digest and linked engine must match the selected file and the producer's current
engine, and the inspected release must require that engine. A server or nominated
Worldlab executable cannot be substituted for this adapter-linked subject.
The selected adapter bytes must equal the executing producer's bytes, and `REPO`
must be its canonical compile-time source root. This bounded producer cannot run
another adapter build or a relocated source tree.

The generic report marks the release as `inspected-compatibility-only`: world/time
fixtures compile authored inputs from the adapter's actual source tree, and battle
fixtures use their literal parameters. It does not claim those calls consumed the
selected release packs. The actual authored content root and every file in that tree
are captured and checked for drift. A42 records `executed-server-artifact`; supplied
observations record `supplied-identity-pin`.

Executable pair definitions use exactly this closed format:

```json
{
  "schema": "a2-r8-paired-operation-inputs/2",
  "row": "A11",
  "trace_source": "verification/corpus/time/literal.jsonl",
  "case": "t-stale-wake-after-supersede",
  "control": "t-current-wake-after-supersede-control",
  "contrast_field": "/params/queue/7/generation",
  "scope": "bounded stale-wake case and canonical current-generation control"
}
```

The definition must live under `verification/corpus/paired/` with its lowercase
row prefix, and name a required registered row. Both identities must resolve to
literal cases in the same canonical JSONL source. After removing case identity,
exactly the declared leaf differs; profile, domain and nonempty nominal step count
agree. Older `/1` alias/prose definitions are not executable and have no inferred
translation.

The producer initializes both peers separately, retains each peer's own state
chain and validates it after every input. Reports retain raw initialization,
transition and validation records from both executables, requested/completed counts,
actual executable and engine identities, inspected release pins, pair/trace source
digests, authored content identity and the captured current source tree digest.
Source snapshots establish current bytes and stability under trusted parents; they
do not attest that the executable was compiled from those Rust files. The actual
executable digest and its embedded engine descriptor remain separate identities.
Authored content is a runtime input whose bytes are captured directly. Unsupported operations, integrity
failures, incomplete traces, timeout, peer failure, diagnostic replay, or source and
executable replacement fail before publication. A defined transition refusal is
accepted only when canonical state remains unchanged and no events are emitted.
Reports publish atomically into new immutable evidence files.

`call-stream` accepts only LF-terminated wire v2 records, bounded to 1 MiB before
allocation, and flushes each reply before reading the next record. CRLF and partial
EOF records are rejected; protocol errors remain nonpassing at EOF. EOF after
complete records closes the conversation cleanly. Child processes run in owned
process groups on the audited Linux target; macOS group workflows are refused.
Descendants that deliberately detach are outside that supervision boundary.
Harness IPC tests do not qualify native semantics.

`a2-verification matrix-a42 --file REQUEST --root REPO` runs the bounded A42
stale-writer case and its current-owner control through the named server executable.
The strict request has exactly these fields:

```json
{
  "schema": "a2-matrix-a42-inputs/1",
  "release_directory": "/absolute/path/to/retained-release",
  "server_executable": "/absolute/path/to/a2-server",
  "database_url": "postgres://a2@127.0.0.1:5432/a2_a42_disposable"
}
```

The request file is limited to 64 KiB; duplicate keys, missing fields, and unknown
fields are rejected. Both paths must be absolute. The release is inspected from that
directory, and the adapter driver identity comes from the running `a2-verification`
executable. On success, the command prints the report's actual path and BLAKE3
binding.

Use a dedicated disposable PostgreSQL database bound to `127.0.0.1`; do not put a
password in the URL. The producer runs the server's schema migration and creates one
fresh realm record.
The server CLI has no realm-delete operation, so that record remains after a successful
pair; if a later step fails, a partially created realm may remain too. The command does
not clean up that database.

The result is developmental evidence for this manually stated A42 boundary pair. It
does not qualify any of the 50 R8 rows, establish Lean conformance, nominate a closing
release, or report full runtime build metadata. It does not update the matrix inventory
or qualify the verification profile.
