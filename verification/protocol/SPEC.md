# Verification wire, versions 1 and 2

Version 1 carries stateless operations (below). Version 2 carries state-bearing domains (the
"Version 2" section). Both are read by both implementations; a record announces its version in its
first key.

The verification wire carries one request per line from the harness to an implementation of the
semantics (the Rust adapter over production code, or the Lean oracle) and one response per line
back. It is verification-only: it is not `a2-protocol`, not a player API, and nothing in the
simulation reads it.

Two independent readers implement these rules (`adapter/src/wire.rs`, `lean/Aincrad/Oracle/Wire.lean`).
The literal fixtures in `fixtures/` are written by hand and both readers must answer them byte for
byte; `make verification-negative` and `make verification-smoke` run them.

## Records

- A stream is UTF-8 text of records separated by `LF`. A final `LF` ends the last record and does not
  start another. A record is one JSON object on one line.
- Records are processed in order; the response stream has one line per request line, in the same order.
- Grammar subset: objects, arrays, strings, integers, `true`, `false`, `null`. Insignificant whitespace is
  space and tab only. Strings hold printable ASCII (0x20 to 0x7e) except `"` and `\`: there are no
  escapes. A JSON number is `-?(0|[1-9][0-9]*)`: no fraction, no exponent, no leading zero.
- Limits: a record is at most 4096 bytes; containers nest at most 8 deep (the record object is depth 1).
- Every integer wider than 32 bits is a decimal string. Wire integers (`v`, line numbers) are JSON numbers.
- Keys are written in the fixed order given below. Readers require exactly that order.
- Variants are externally named: a one-key object whose key is the kebab-case variant name. Fields are
  snake_case, variant names kebab-case.

## Request

```json
{"v":1,"id":"case-1","profile":"reference-v1","op":{"mul-div":{"a":"-1","b":"1","c":"1000"}}}
```

| key | value |
|---|---|
| `v` | the number `1` |
| `id` | case identity, 1 to 64 characters of `A-Za-z0-9._-` |
| `profile` | a known semantic profile; today `reference-v1` |
| `op` | one-key object: `mul-div`, `mul-div-wide` or `try-mul-div-wide`, each with keys `a`, `b`, `c` |

`a`, `b`, `c` are exact decimal strings of an `i64`: `0` or `-?[1-9][0-9]*`, within
`-9223372036854775808..=9223372036854775807`; `+1`, `01`, `-0`, `1e3`, `""`, and anything with a space
are malformed.

## Response

```json
{"v":1,"id":"case-1","profile":"reference-v1","impl":"lean-oracle","result":{"applied":{"value":"-1"}}}
```

`impl` names the producer (`lean-oracle`, `rust-adapter`) and is ignored when results are compared.
`result` is one of

| result | meaning |
|---|---|
| `{"applied":{"value":"<i64>"}}` | the step applied and produced a value |
| `{"refused":{"class":"<class>"}}` | an ordinary, defined rejection |
| `{"yielded":{}}`, `{"ended":{}}` | for domains that wait or end; no arithmetic helper produces them |
| `{"integrity-failure":{"class":"<class>"}}` | the implementation's own contract was violated (a panic or assertion); never a refusal |

Classes: `divisor-not-positive`, `product-overflow`, `quotient-overflow`. The adapter alone may also say
`unclassified` (a panic whose message names none of the production contracts); the oracle never does,
so it can never agree.

A record the reader refuses is answered by `{"v":1,"error":{"code":"<code>","line":<n>}}` with the
1-based record number, the stream continues, and the process exits 2 at the end of the stream (0 if
every record was accepted). A protocol error is a failure of the check, never an agreeing refusal.

## Reasons a record is refused, in the order they are tested

1. `oversized`: more than 4096 bytes.
2. `empty-record`: only spaces and tabs.
3. Scanning left to right, the first fault: `malformed-json`; `malformed-number` (a JSON number with a
   fraction, exponent, leading zero or no digit); `too-deep` (a ninth nested container). After the
   value, a second `{` is `extra-record` and anything else is `malformed-json`.
4. `duplicate-key`: any object, at any depth, repeats a key.
5. `wrong-type`: the record is not an object.
6. `v`: missing is `missing-key`, not a number is `wrong-type`, a number other than `1` is
   `unknown-version`. This is tested before any other key, because a later version may differ in shape.
7. Top-level keys must be exactly `v, id, profile, op`: an unknown key is `unknown-key`, then a missing
   key is `missing-key`, then another order is `key-order`.
8. `id` not a string is `wrong-type`; a string outside the id rule is `bad-id`.
9. `profile` not a string is `wrong-type`; not a listed profile is `unknown-profile`.
10. `op` not an object with exactly one key is `wrong-type`; an unlisted name is `unknown-op`; its body
    not an object is `wrong-type`; its keys follow rule 7 for `a, b, c`.
11. `a`, `b`, `c` in that order: not a string is `wrong-type`; a malformed decimal is `malformed-number`;
    outside `i64` is `out-of-range`.

## Fixtures

- `fixtures/valid/<set>.request.jsonl` with `<set>.response.jsonl`: the exact expected response lines,
  with `"impl":"IMPL"` standing for the implementation's own name.
- `fixtures/invalid/<code>--<slug>.jsonl`: exactly one record that must be refused with `<code>` at line 1.
  The reader and the oracle must produce `{"v":1,"error":{"code":"<code>","line":1}}`, and the oracle must
  exit 2.

Adding a rule here means adding an invalid fixture for it in the same change.

## Evidence record

`a2-verification smoke` writes `.work/evidence/slice/evidence.json` (schema
`a2-verification-evidence/2`): profile, wire version, BLAKE3 of the adapter, the oracle and the mutated
adapter, BLAKE3 of the case corpus, every case with both results and its detector, the fixture sets
checked, and the mutation outcome (patch and expectation digests, detector, expected and actual failing cases).

## Adding an operation (domain-author contract)

An operation is registered on both sides and answered through a table; no shared reader code changes.

- Rust: `adapter/src/ops/<domain>.rs` implements `ops::Op` (`NAME`, `decode`, `call`, `panic_class`,
  `encode_args`) and is listed once in `ops::PURE`. `decode` reports faults with the wire's codes in
  the order `unknown-key`, `missing-key`, `key-order`, `wrong-type`, `malformed-number`, `out-of-range`;
  `call` calls production and names the outcome; a panic is caught by the framework and becomes an
  `integrity-failure` whose class `panic_class` derives from the violated contract (`unclassified`
  otherwise, which the oracle never answers).
- Lean: `lean/Aincrad/Oracle/Ops/<Domain>.lean` defines `OpEntry` values (`name`, `run`) over the
  model in `Aincrad/Semantics`, listed once in `Aincrad/Oracle/Ops.lean`. The oracle never calls
  production, and the adapter never states an expected answer.
- Arguments are one JSON object with fixed key order. A wide integer (beyond 32 bits) is an exact
  decimal string; a malformed argument is a protocol error, never a result.
- Every new op ships literal fixtures: a valid request with its two response lines and one invalid
  record per new refusal path, written by hand.

## Version 2: state-bearing domains

A record begins `{"v":2,"kind":...`. A reader routes on the first key: `v` first with the number `2`
selects this section, anything else is read by the version 1 rules (which refuse an unknown version).
The error record is shared and keeps `"v":1`.

**Limits.** A record is at most 1 MiB (1048576 bytes); containers nest at most 24 deep (the record
object is depth 1). A bare JSON number must fit 32 bits (`-2147483648..=2147483647`, else
`out-of-range` at the point it is scanned); every wider integer is an exact decimal string. The
grammar, strings and duplicate-key rules are those of version 1. Reason for the numbers: a state
projection of the largest planned state fits with room; depth 24 covers the record, a projection and its
nested collections; both bound the recursive reader's stack.

**Requests**, keys in this order, `id`, `profile` as in version 1, `domain` a kebab-case registered
domain name (`unknown-domain` otherwise):

| kind | keys after `domain` | meaning |
|---|---|---|
| `init` | `params` | build the initial state from parameters |
| `validate` | `state` | state whether a projection satisfies the domain's validity rules |
| `transition` | `pre`, `input`, `random` | apply one normalized input to a projection |

`params`, `state` and `pre` are *projections*: objects the domain owns, canonical (every object at every
depth lists its keys in strictly ascending byte order, else `key-order`), with a string member `schema`
of the form `<name>/<version>` (`[a-z][a-z0-9.-]*/[1-9][0-9]*`, at most 64 bytes; `missing-key`,
`wrong-type` or `bad-schema`). A schema version a side does not state is answered `unsupported`, never
a refusal. `input` is a one-key object `{name:{args}}`, canonical throughout; `random` is the ordered
supply of values the step may draw, each an exact decimal u64 string. An unknown kind is
`unknown-kind`; an input name the domain does not define is `unknown-op`; argument faults use the
version 1 codes.

**Responses.** One record per request, keys in this order:
`v, kind, id, profile, impl, domain, pre, input, result, events, random, post`.

- `pre`: the state the call started from (`null` for `init`). `input`: the input as the answering side
  understood it, normalized (the parameters for `init`, `null` for `validate`).
- `result`: the version 1 result variants plus `{"unsupported":{"feature":"<token>"}}`. `unsupported`
  means the side does not state the feature; it never agrees with a refusal or any other result.
  `validate` answers `applied {}` or `refused {class: <violated rule>}`.
- `events`: ordered array of event objects (canonical, domain-owned). Never reordered or deduplicated.
- `random`: the draws the step made, in order: `{"request":{...},"value":"<u64>"}`. The request object
  is the domain's description of what it asked for; production's own random output is never fed to the
  oracle: values are only injected through `random` of a request.
- `post`: the projection after the call, or `null` when no state remains (integrity failure,
  unsupported, `validate`). A refusal leaves the state: `post` equals `pre`.

**Comparison.** Two answers agree when every member but `impl` is equal byte for byte. Projections
carry every field the domain's contracts and later behavior depend on; a production field that is not
projected is recorded as omitted, with a reason, in the domain's extraction register.

## Modes and statuses (adapter)

- *Transition*: each side builds its precondition from the same parameters (`init`), both state
  `validate` and must agree and be valid, one input is applied, the complete result is compared.
- *Trace*: each side is initialized once and advanced through the same inputs. The model is handed only
  its own previous `post`; production's state never replaces it. The run stops at the first divergence
  and keeps it with the agreed records before it.
- *Diagnostic resync*: after a divergence the model is forced onto production's projection so later
  divergences can be listed. Its report says `diagnostic` and it never passes.
- Statuses: `pass | fail | not-run | inconclusive | unsupported | not-applicable`. An aggregate is
  `pass` only when at least one requirement was requested and every one is `pass`; the exit code is
  zero only then. A protocol error, an unparseable reply, a closed peer or a divergence is `fail`; a
  timeout, an exhausted case or step budget, or an unexecuted tail is `inconclusive`; the worst status
  wins (`fail`, `inconclusive`, `unsupported`, `not-run`, `not-applicable`). Reports list cases ordered
  by identity and are byte-identical for equal inputs, whatever the worker count.
- Case file (one JSON object per line, not a wire record):
  `{"id","profile","domain","params","steps":[{"input","random"}]}`; `id` is at most 52 characters.
  `a2-verification conform` runs a file in a mode.

## Adding a stateful domain (domain-author contract)

- Rust: `adapter/src/ops/<domain>.rs` implements `driver::Driver` over production (`init`, `load`,
  `project`, `validity`, `step`, `fields`, `panic_class`) and is listed once in `ops::DOMAINS`. It
  never states an expected answer. A panic is caught and becomes an `integrity-failure`; it is never
  a refusal. `fields` lists every production field as `Projected(key)` or `Omitted(reason)`, written
  next to an exhaustive destructuring of the state so a new field breaks the build;
  `driver::coverage_gaps` reports claims the projection does not meet.
- Lean: model the domain under `Aincrad/Semantics/`; `Aincrad/Oracle/Ops/<Domain>.lean` defines a
  `Domain` (`init`, `validate`, `step` over projections as `J`) and is listed once in
  `Aincrad/Oracle/Ops.lean`. The projection must be lossless for the model: the oracle keeps no state
  between calls, a trace is a chain of transitions from the model's previous `post`.
- Fixtures: literal valid sets under `fixtures/valid/` and one invalid record per refusal path under
  `fixtures/invalid/` (`<code>--<slug>.jsonl`), written by hand; case files under `corpus/`.

## Registers, reproducers and recipes (adapter)

- `a2-verification contracts|coverage|matrix|mutations check` load `contracts/<domain>.json`,
  `transitions/<domain>.json`, `extraction/<domain>.json`, `surfaces.json` and `contracts/profiles/*.json`
  strictly (unknown fields, duplicate JSON keys recursively after escape decoding, duplicate identifiers,
  and values outside an enumeration are errors) and print one
  requirement per line with its status. The exit code is zero only when the aggregate is `pass`; a domain whose
  file does not exist yet is `not-run`. Required rows (obligation counts per prefix, matrix rows A01..A50, the
  mutation list) are in `corpus/required.json`. `matrix.json` rows are `{id, contracts, cases, control, status}`.
  `matrix-evidence.json` (`a2-matrix-evidence/3`) adds a strict state per required row and an explicit closing-release nomination.
  A nomination binds a retained artifact directory and its manifest digest; the adapter accepts it only when
  `a2-release::inspect` verifies the full roster, payload digests, metadata and runtime packs, and both the
  inspected release ID and manifest digest match the independent nomination. A pathname or scope label cannot
  qualify a release. A `recorded` state names a listed case, its distinct listed control, an explicit evidence kind,
  the nominated release ID and manifest digest, and a BLAKE3-bound report containing both pair members.
  Evidence kinds are `boundary` for ordinary same-build case/control observations, `native-fault` for a declared
  native fault injection, `artifact-fault` for a declared release/artifact fault, and source mutation (the pair
  header's `source-mutation`) for a registered source patch. Only source mutation requires a registered mutation ID,
  patch digest and successful mutant build;
  fault IDs and detectors are typed in the report without inventing source patches. The `a2-matrix-pair/3` report
  binds the release, driver, server digests, one-field input contrast and declared evidence kind. Each member has
  its role, input, expected and baseline-observed semantic result, variant-observed result, and an explicit
  `fired_detector` (not detector metadata). Both baseline observations must match their expected results. A
  boundary pair has no detector or variant divergence; faulted pairs may diverge only on the unsafe case, which
  must fire the declared detector, while the valid control remains at its expected result and fires no detector.
  Reports are read only from the workspace evidence store and reject duplicate keys or pair members. Partial
  observations remain `not-run`; only the nominated retained manifest can establish the closing subject. Missing or
  unverifiable report inputs are `unsupported`, never a pass.
  A `modeled` extraction field must appear, under its `Type.field` name, as a `Projected` field of a driver whose
  name is the domain or starts with `<domain>-`. A transition is `mapped` (with a driver), or `blocked` with a
  reason in `notes`; a blocked or unmapped transition makes a contract whose `symbols` name it unable to claim a
  conformance pass. The optional `reviewer` is a string. A formal `model-proof` or `instance-proof` pass needs a
  named reviewer whose review requirement passes; conformance-only claims may omit a reviewer. Pending or
  explicitly unreviewed declarations are `not-run` before any review file is opened. A reviewer declaration may
  name one explicit flat path under `verification/reviews/`, paired with a non-empty reviewer identity before the
  path; the checker reads that exact path and separately
  requires the canonical `reviews/<id>.md` document. Without an explicit path, the canonical document is also the
  review target. Review paths outside that directory and symlinks are rejected. A `model-proof` or
  `instance-proof` pass needs at least one formal theorem name, and every named theorem must be registered. A
  named review additionally requires `verification/reviews/<id>.json`, a strict
  `a2-verification-review/1` certificate whose contract ID, reviewer identity and `approved` decision match the
  declaration. Its `subject` object binds the plain-language statement digest, profile ID and complete
  profile-tree digest, each formal theorem's registered statement fingerprint, and a claim digest. The claim digest is BLAKE3
  over the domain tag `a2-verification-review-claim-v1\0` followed by canonical JSON of the claim's identity,
  semantics, formal names, dependencies, symbols, assumptions, witnesses, negatives, required evidence classes,
  cases and gaps; status, owner, priority, reviewer and history are excluded. Missing certificates are `not-run`;
  malformed, rejected or stale certificates fail. The Markdown document remains a separate requirement.
- A trace failure is reduced by `shrink::shrink`: only whole steps are removed; profile, domain and initial
  parameters are fixed; kept steps keep input, random values and order; the reduced case must fail with the
  same call and field at its last step. The original is kept beside the reduced case with a `reproducer.json`
  that records release label, profile, kept step indices and both results of the first divergence.
- A recipe (`corpus/generated/*.json`) names `generator` and `version`, a decimal `seed`, `constraints`, the
  finite `domain` (parameter objects and alphabet, stated completely), `depth` and named `shards` with their exact
  case counts. `a2-verification recipe` expands it with no clock and no ambient randomness (SplitMix64 for the
  seeded generator), reports declared, generated and run counts per shard, and marks a shard `inconclusive`
  when a limit or timeout stopped it. A shard set is complete only when every shard finished. Exploration that
  deduplicates states must key them with `recipe::dedup_key`, which includes sequence counters, generation
  history, RNG identity, consumed rewards and pending plans.

## Evidence root and mutations

- Evidence is written under one root: `A2_EVIDENCE` if set, else `<primary repo root>/.work/evidence`, where
  the primary root is the parent of `git rev-parse --git-common-dir`, so every lane worktree writes to the same
  place. The smoke evidence record is `<root>/slice/evidence.json`; each mutation run leaves
  `<root>/mutations/<id>.json` (id, class, detector, detected, patch digest, expected and failing cases),
  which `mutations check` reads. A record whose patch digest differs from the current patch does not count.
- **Engine tree.** One persistent tree per checkout, `<root>/engine-<checkout>-<hash>`, is synchronized from the
  repository before every run (a file is written only when its bytes differ, symlinks are kept, removed files
  are removed), the patch is applied, the mutated adapter is built in the tree's own target directory, and the
  patched files are restored from the repository whatever the outcome. A second mutation therefore costs an
  incremental build of the crates it changes and what depends on them. Nothing is written inside the repository.
  The crates present are the ones the adapter links (the path dependencies of `adapter/Cargo.toml`, followed
  through the crates' workspace dependencies) plus those `tools/engine_identity.rs` hashes; `tools/`,
  `Cargo.lock`, `docs/NUMERIC-ENVELOPE.md`, `content/`, `rust-toolchain.toml` and `.cargo/config.toml` are
  copied. A run holds `<tree>.lock`; a second concurrent run on the same tree is refused.
- `corpus/mutations/<id>/{mutation.patch,expect}`. Canonical `expect` keys (one per line, `#` comments):

  | key | meaning |
  |---|---|
  | `class semantic\|harness` | patches production, or the adapter itself |
  | `paths <dir>...` | directories the patch may touch: `crates/<name>` (linked by the adapter) for semantic, `verification/adapter/...` for harness; anything else in the patch is refused |
  | `command compare\|info\|release-corpus\|conform` | the checker; default `compare` |
  | `detector <name>` | semantic: the detector every failing case carries |
  | `cases <id>...` | semantic: exactly the failing cases |
  | `selftest <test>` | harness: a cargo test that passes on the unpatched tree and fails patched |
  | `corpus <file>` and `mode trace\|transition` | `conform`: case file (repo-relative) and mode |
  | `cases-file <file>` | `compare`: case file (repo-relative); the command line's `--cases` otherwise |

  Detectors: `compare` reports `result-mismatch` (and the other comparison detectors); `info` reports
  `paired-view-differs`, `control-did-not-move`, `claim-held-as-act`; `release-corpus` reports
  `recipe-class-mismatch`; `conform` reports `divergence:<field>` with the field of the case's first
  divergence (`pre`, `input`, `result`, `events`, `random`, `post`); a harness mutation is `selftest:<test>`.
  A mutation is detected when the checker exits 1 with that detector on exactly the listed cases and the
  unmutated adapter agrees; a build failure is an error, never a detection.
- Legacy spellings, still accepted and to be rewritten by their lanes: `conform <file> <mode>` (is `command
  conform`, `corpus <file>`, `mode <mode>`), a bare field name as a `conform` detector (is `divergence:<field>`),
  `crates <name>...` (ignored: the linked crates are derived), and a missing `class`/`paths` (semantic; the
  paths are read from the patch). `a2-verification mutation-check --mutation <id>|all`.
