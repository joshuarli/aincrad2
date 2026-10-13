# Verification contracts

The development-only adapter and Lean package specify registered rules and compare
the Rust implementation with the model at named boundaries. They do not prove every
Rust execution correct. The contract register is `verification/contracts/*.json`;
the semantic profile, transition and extraction inventories, surface classifications,
reviews, fixed corpora and mutation detectors are separate inputs.

The current campaign report is developmental; see
[the status report](../verification/REPORT.md) for the latest gate and evidence
status. Dossier `/4` adds typed source-snapshot retention. Mutation certificate
records use schema `/3`; schema `/2` records are rejected. Runtime mutation report
admission remains disabled pending stable fresh mutant artifacts.

Evidence classes remain separate: `model-proof`, `instance-proof`, `checker-run`,
`conformance`, `bounded-exhaustive`, `recovery-drill` and `mutation-detection`. A model
proof establishes a theorem about its definitions and assumptions. An instance proof
establishes a closed property of one formal input. A checker accepting extracted input
does not prove that extraction was faithful. Bounded comparisons and drills establish
only what actually ran, at the stated bounds and fault points.

Mutation detector records use the strict `a2-verification-mutation-detection/3` schema.
Their tagged subject records the exact clean detector executable and engine identity,
engine and adapter source inputs, current launcher, profile and corpus; oracle comparisons
also bind the oracle bytes. Release-corpus subjects additionally bind the inspected
whole materialized release, separately from recipe corpus bytes. Old `/2` records
are refused rather than silently borrowing the current release. Native choice-privacy and harness self-tests use their own
subject variants instead of unrelated fields. A semantic detector's clean executable is
retained once by digest under the evidence directory so `mutations check` can rehash and
inspect it without rebuilding per mutation. A record whose source, executable, expectation,
corpus, profile or detector kind no longer matches current inputs does not count.

`mutation-check --cases` may name only the comparison input registered by the expectation
(`cases-file`), its fixed default corpus, or a conform corpus. Native and release-corpus
checks use their own registered inputs and reject this override. An unregistered path fails
before mutation evidence or engine-tree writes.

Results use `pass`, `fail`, `not-run`, `inconclusive`, `unsupported` and
`not-applicable`. A timeout or unfinished shard is inconclusive; absent evidence is
not-run; a crash, wrong binding or protocol failure fails. A baseline failure remains
visible and blocks a dependent claim. Only all required passing results yield exit 0.

Register JSON rejects duplicate object keys recursively, including keys that become
equal after escape decoding. A `model-proof` or `instance-proof` pass requires at least
one formal theorem name, and every named theorem must appear in `contracts/registry`.

The dossier format `a2-verification-dossier/5` is an unsigned development evidence
manifest. `CMP-06` has its single canonical entry in `contracts/composition.json`,
matching the required six composition obligations; there is no separate dossier
contract shard.
Its independently supplied nomination binds the release tree, release ID,
manifest bytes, calibration bytes, actual executable, adapter, engine requirement,
target, toolchain, profile, features, specification source, semantic closure, contract
set, profile bytes, Lean dependency/toolchain/checker/runtime/registry/axiom policy, extraction map,
independent reader, corpus, generators and workload. Unknown fields and duplicate
JSON keys are rejected through the release crate's strict JSON reader. No production
release, save, pack or controller wire format changes.

For `reference-v1`, the writer and reader require exactly the contract IDs in the
adapter's pinned `corpus/required.json` and derive mandatory evidence-class pairs
from the retained contract register. Empty, omitted and duplicate domains/IDs fail;
removing a pair from a nomination cannot make that profile pass. The independently pinned contract/profile inputs remain a
reviewed policy choice: this tool does not authenticate who nominated them.

Three coupling commands are mandatory: `actual-engine` executes retained worldlab
with the retained release; `nominated-build-parity` executes the retained adapter's
parity detector; `proof-recheck` runs the adapter's fixed fresh build, statement/axiom
audit and kernel replay capability against retained proof inputs. Raw checker exit
cannot supply model or instance proof credit. Earlier dossier formats are rejected.
Worldlab's produced run metadata supplies its actual executable, engine, target,
build profile, toolchain and feature set. Those must match the nomination. Adapter
library calls never substitute for that executable. Build parity compares full final
causal snapshot hashes on at least three distinct fixed seeds using equal release
bytes and day horizons. This is bounded build conformance, not universal equivalence.

Commands have a closed report kind and exact independently nominated case/shard IDs.
Each requirement names its individual cases; a separately pinned reviewed profile
map binds those exact cases to contracts. Intrinsic information-case contract tags
must agree with that map. Pure policy checks retained case/contract/class evidence,
not merely a command's aggregate pass flag. Earlier formats lack this boundary and
are rejected. The map is a trusted interpretation, not a mathematical Rust proof.
Each input now explicitly names ordinary or source-snapshot retention. Ordinary
retention remains symlink-rejecting. Typed snapshots alone preserve the one exact,
in-root presentation alias and reject altered paths/targets, outside resolution,
nested target links and special files. Its physical link kind is retained and bound
by the snapshot digest/census. Missing kind tags and older dossiers fail closed.
Unknown report schemas/fields, duplicate identities and changed case membership fail.
Conformance reports use the closed `a2-verification-conform/2` SuiteReport schema.
Each case carries required `status: not-observed | observed` initialization evidence;
an observed value retains the exact comparable initialization record before judgment.
Readers validate it against the agreed prefix, and a conform consumer additionally binds
its domain, profile, parameters and requested step count to the registered corpus. Each
retained transition input and its recorded draw-value prefix must also match that case.
Schema-less earlier conform reports are rejected. Mutation conformance additionally
requires an observed initialization record for every expected case; setup/startup failures
without one remain diagnostic and are not semantic detections. Report commands must produce fresh typed reports with the nominated nonzero case
count. Transition/trace reports retain valid wire prefixes, exclude diagnostic
resynchronization and complete every requested step; recipe reports must generate
and run every declared shard. A fresh kernel exit can establish only model/instance
proof evidence; direct worldlab execution supplies only its execution/loading
checker result. Neither can establish conformance, exhaustive coverage, mutations
or recovery drills. Build parity supports the nominated-build coupling claim only.
Register-check reports are checker runs, not implementation-conformance or mutation
certificates. The mutation report handler remains unqualified and fails closed.

Unsupported initialization remains Unsupported; a matched initialization refusal may
pass only for a zero-step case. Refused transitions remain valid agreements when state
is preserved. A matched integrity failure is a diagnostic Fail that retains the observed
initialization or transition record and names its failure class, never a semantic
mutation detection. Every retained transition is wire-validated and chained to the
previous state; passing prefixes cannot contain unsupported or integrity-failed
transitions.

Mutation certificates use `a2-mutation-certificates/2` envelopes containing
`a2-verification-mutation-detection/3` detections and a closed, typed artifact
inventory. Artifact references carry root-relative UTF-8 paths, byte lengths,
BLAKE3 digests and file modes. Report-producing runs retain raw reports and process
output; release-corpus runs retain process output without a synthetic report;
harness self-tests retain test output without an engine binary. A reader must reject
unknown fields, duplicate JSON keys, missing references and mismatched artifact
roles, then revalidate the referenced bytes beneath the nominated source and evidence
roots before considering a detection. It also needs independent expected subjects
and compares exact named mutation IDs, detector, class, subject roles, patch/expect
bytes and expected negative cases. Missing detections never pass; build failures are
not detections. Oracle-compared, native choice-privacy, release-corpus and
harness-self-test subjects remain distinct. In particular a clean baseline detector
is not the launcher, and self-tests invent neither a detector-binary identity nor an
oracle. Certificate import alone does not qualify fresh mutation execution; runtime
admission remains disabled until retained artifacts and independent subject
resolution are verified together.

Actual server drills consume exactly one typed header and thirteen named object
records. The sealed unsigned report binds actual server/driver bytes, the release
tree/ID/manifest, and the complete raw transcript. Fresh driver execution is distinct
from importing developmental records, which cannot become passing assurance.
`A43-wrong-build` is a native CLI refusal after injecting a durable build mismatch;
`A43-altered-executable` invokes a copied binary with one appended byte. Both retain
their exact narrow scopes. Neither establishes different engine semantics or port
equivalence. Native/hybrid cases retain mixed library-reader scope where used, and
the unestablished native-reader/alternate-implementation claims remain separate not-run diagnostics.
Docker lifecycle text and nonobject JSON records are rejected, never silently skipped.

Reproduction compares exits, statuses, completion, complete harness-report bytes and
explicit semantic observations. Saved-run timing, absolute output paths and other
diagnostic log text are retained with lengths and digests for integrity but are not
causal equivalence claims. Each observation is an exact file digest or an explicit
JSON pointer; it never sorts away semantic event order. The direct executable must
provide its final causal hash.
For server-drill reruns, only the generated disposable realm label in an event ID
is renamed, preserving committed position and ordinal. The full raw transcript stays
byte-bound for integrity; its path-dependent digest is excluded from semantic rerun
comparison. Every other sealed semantic field, including subject and narrow scopes,
must reproduce exactly.

Current scope: the dossier mechanism and its negative tests can run before subject
qualification. A fresh closing release/executable, complete profile results, clean
source proof rebuild and independent second-environment reproduction are separate
acceptance obligations. A historical release is development input only; it cannot
close the current subject by inheriting an earlier result.
