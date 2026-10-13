# Verification contracts

The development-only adapter and Lean package specify registered rules and compare
the Rust implementation with the model at named boundaries. They do not prove every
Rust execution correct. The contract register is `verification/contracts/*.json`;
the semantic profile, transition and extraction inventories, surface classifications,
reviews, fixed corpora and mutation detectors are separate inputs.

Evidence classes remain separate: `model-proof`, `instance-proof`, `checker-run`,
`conformance`, `bounded-exhaustive`, `recovery-drill` and `mutation-detection`. A model
proof establishes a theorem about its definitions and assumptions. An instance proof
establishes a closed property of one formal input. A checker accepting extracted input
does not prove that extraction was faithful. Bounded comparisons and drills establish
only what actually ran, at the stated bounds and fault points.

Mutation detector records use the strict `a2-verification-mutation-detection/2` schema.
Their tagged subject records the exact clean detector executable and engine identity,
engine and adapter source inputs, current launcher, profile and corpus; oracle comparisons
also bind the oracle bytes. Native choice-privacy and harness self-tests use their own
subject variants instead of unrelated fields. A semantic detector's clean executable is
retained once by digest under the evidence directory so `mutations check` can rehash and
inspect it without rebuilding per mutation. A record whose source, executable, expectation,
corpus, profile or detector kind no longer matches current inputs does not count.

Results use `pass`, `fail`, `not-run`, `inconclusive`, `unsupported` and
`not-applicable`. A timeout or unfinished shard is inconclusive; absent evidence is
not-run; a crash, wrong binding or protocol failure fails. A baseline failure remains
visible and blocks a dependent claim. Only all required passing results yield exit 0.

Register JSON rejects duplicate object keys recursively, including keys that become
equal after escape decoding. A `model-proof` or `instance-proof` pass requires at least
one formal theorem name, and every named theorem must appear in `contracts/registry`.

The dossier format `a2-verification-dossier/1` is an unsigned development evidence
manifest. Its independently supplied nomination binds the release tree, release ID,
manifest bytes, calibration bytes, actual executable, adapter, engine requirement,
target, toolchain, profile, features, specification source, semantic closure, contract
set, profile bytes, Lean dependency/toolchain/checker/axiom policy, extraction map,
independent reader, corpus, generators and workload. Unknown fields and duplicate
JSON keys are rejected through the release crate's strict JSON reader. No production
release, save, pack or controller wire format changes.

For `reference-v1`, the writer and reader derive mandatory contract/evidence-class
pairs from the retained contract register. Removing a pair from a nomination cannot
make that profile pass. The independently pinned contract/profile inputs remain a
reviewed policy choice: this tool does not authenticate who nominated them.

Three coupling commands are mandatory: `actual-engine` executes retained worldlab
with the retained release; `nominated-build-parity` executes the retained adapter's
parity detector; `proof-recheck` executes the retained checker with `--fresh`.
Worldlab's produced run metadata supplies its actual executable, engine, target,
build profile, toolchain and feature set. Those must match the nomination. Adapter
library calls never substitute for that executable. Build parity compares full final
causal snapshot hashes on at least three distinct fixed seeds using equal release
bytes and day horizons. This is bounded build conformance, not universal equivalence.

Report commands must produce fresh harness reports with the nominated nonzero case
count. Transition/trace reports must complete every requested step; recipe reports
must complete every declared shard. Unsupported report formats fail closed and need
an explicit integration with their owning harness. A process exit alone is accepted
only for the direct executable exercise and fresh kernel checker, whose completeness
still depends on the separately required profile obligations.

Reproduction compares exits, statuses, completion, complete harness-report bytes and
explicit semantic observations. Saved-run timing, absolute output paths and other
diagnostic log text are retained with lengths and digests for integrity but are not
causal equivalence claims. Each observation is an exact file digest or an explicit
JSON pointer; it never sorts away semantic event order. The direct executable must
provide its final causal hash.

Current scope: the dossier mechanism and its negative tests can run before subject
qualification. A fresh closing release/executable, complete profile results, clean
source proof rebuild and independent second-environment reproduction are separate
acceptance obligations. A historical release is development input only; it cannot
close the current subject by inheriting an earlier result.
