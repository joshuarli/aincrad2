# FND-10 re-review: fresh keyed requests and held generators

Fresh X12 re-review, 2026-10-13. The verdict below was formed from the current contract, elaborated theorem types and semantic definitions before reading the previous review. Production implementation, adapters, corpus and run manifests were not consulted. `F` denotes `Aincrad.Foundation`; `S` denotes `Aincrad.Semantics`.

## Verdict and says-contract

`says-the-contract` for a supplied request sequence with the fresh-open discipline. `F.openStream_eq_fresh` defines each open as fresh initialization from streamKey. `equal_keys_replay` assumes equal derived keys and concludes identical first n outputs. No global Store mediates two independent opens.

`reply seed n r` takes n raw outputs from that request's fresh stream; `replies` maps it over the list. `reply_independent_of_other_requests` specifies the reply at its position after arbitrary before/after lists. `replies_of_a_permutation` permutes replies with their requests. `replies_reproducible` requires the same seed and request list. These are genuine consequences of the pure fresh-open definition, but cannot establish which requests a real transition chooses.

Store is a separate held-generator model: `Counts m c` says each lookup equals fresh advanced by c(k); counts_empty establishes it and counts_draw preserves it. draw_value depends on that key's earlier raw count, and drawing another key preserves lookup. None of those held-store statements is used to redefine fresh-open aliasing.

## Satisfiable preconditions and concrete witnesses

Seed 0 and request (1,0,0) can be opened twice, satisfying equal_keys_replay's equality premise and replaying two outputs. Prepending or appending (2,0,0) is admitted by reply_independent_of_other_requests. The empty Store satisfies Counts for the identically-zero function; drawing [1,2,1] ends with key 1 advanced twice and key 2 once, regardless of the other key's placement. `held_generator_advances` has concrete key 77 and distinct first and second output values; this prevents conflating replay with advancement.

## Cheapest weakened-model counterexample

The registered `Weakened.sharedReplies` opens one global generator and uses only request count. Adding an unrelated request before a request changes its position from the first to the second output, which `not_shared_generator` refutes at seed 0 with requests (1,0,0) and (2,0,0). Alternatively, using held Store output for two independent opens of key 77 returns distinct successive outputs, whereas the fresh-open model repeats the first output.

## Exact limits and remaining gaps

The transition's request selection, purpose/counter choice and any dependencies on preceding random outcomes remain composition/world obligations. n is one common number of raw outputs per request; range calls may consume variable raw counts, so n is not automatically the number of API requests. Requests can alias across several coordinates, including a fixed seed; separation is by derived key, not by purpose-name difference alone.

Recorder transparency has no theorem here, intentionally. The register still describes it as an assumption checked by a trace run while its gaps say recorder on/off is not driven. This review does not resolve that evidence wording or supply a run. A recorder that makes an extra next call would violate the assumed discipline and is not ruled out by these fresh-open theorems. Per-key conformance is reported inconclusive for whole-transition interleavings and instrumentation.

## Comparison with the previous review

The reversed alias semantics are corrected by the new open/request model and equal-key replay theorem; Store remains explicitly limited to held generators. The misleading trace-by-construction theorem is removed. A shared-generator negative is present, and joint tuple injectivity is explicitly disclaimed. Transition-level reproducibility and actual recorder transparency remain unproved, as the previous review required.
