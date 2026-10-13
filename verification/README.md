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
fixtures, reference conformance, release corpus, information cases, contract evidence,
transition and extraction coverage, the scenario matrix, and mutation evidence. It
retains each result status and continues through the remaining checks after a failure.
The target succeeds only when every required result is `pass`; `not-run`, `inconclusive`,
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
PROFILE=reference-v1 EVIDENCE=/abs/new-evidence NOMINATION=/abs/request-v3.json`
creates and evaluates a dossier for the nominated immutable release and executable.
The independent dossier `/3` request must pin the case map and every required input;
the release, executable, and profile flags must agree with those retained paths and
the case-map profile. The evidence directory must be new and outside the release
directory. `make verification-reproduce EVIDENCE=/abs/evidence
NOMINATION=/abs/request-v3.json OUTPUT=/abs/new-reproduction` rechecks the retained
dossier and reruns its retained commands into a separate, new output directory; run it
from a second worktree for independent reproduction. Both commands require the
recorded evidence bindings and fail closed when an input or required result is missing
or differs. There is no fallback to older dossier formats.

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
