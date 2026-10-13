# FND-09 re-review: bit-level RNG and append-only tags

Fresh X12 re-review, 2026-10-13. The verdict below was formed from the current contract, elaborated theorem types and semantic definitions before reading the previous review. Production implementation, adapters, corpus and run manifests were not consulted. `F` denotes `Aincrad.Foundation`; `S` denotes `Aincrad.Semantics`.

## Verdict and says-contract

`says-the-contract` for the given bit-level definitions and tag tables, under the stated runtime-width assumptions. SplitMix64 uses the declared constants and shifts, streamKey fixes rotations 17/41, and PCG32 defines old-state XSH-RR output plus wrapping transition and the two-step initialization. The registered reference vectors anchor concrete values, not universal runtime conformance.

The four `streamKey_*_injective` statements hold one coordinate free with the other three fixed. `stream_state_separation` concludes key equality from equality of the complete Pcg32 structure, including increment; it is not injectivity of the state field alone, of a first output, or of long sequences. Explicit inverses in the closure support the injectivity results. “Bijection” follows from injectivity on the finite word domain; no statistical claim follows.

`rangeFuel_bounds` requires lo<hi and a drawn result and proves lo≤value<hi. `rangeLoop_drawn` also fixes an accepted low fraction and 1..fuel consumed steps. Empty ranges have their own emptyRange class. `AppendOnly old new` now means prefix plus distinct new names and discriminants, and preserves every old indexed entry.

## Satisfiable preconditions and concrete witnesses

`Pcg32.new 42 54` has increment 109 and the six registered output words. For `stream 0 1 0 0` and [0,1), one unit of fuel returns a drawn result. The rejection example `stream 2 1 0 0`, [0,3000000000), needs two draws and returns (1828696128,3918170112). Span 1 has threshold 0; span 3 has threshold 1. Extending [("a",1)] with ("b",2) satisfies AppendOnly, while ("b",1) fails. The equality premises for single-coordinate injectivity are satisfiable by equal coordinates; unequal coordinates are excluded by their conclusions, not assumed away.

## Cheapest weakened-model counterexamples

A prefix-only tag policy accepts [("a",1),("b",1)], sharing the discriminant. The strengthened definition rejects it. A changed old name or number also fails prefix preservation. A no-rejection single-draw range is refuted by the two-draw example above. Joint coordinate uniqueness is false: the registered seed/tag alias changes tag 1 to 2 and absorbs the SplitMix difference into the seed.

## Exact limits and findings

1. Low, domain boundary: generic AppendOnly tables use unbounded Nat discriminants, while streamKey receives UInt64. Scratch Lean proves `AppendOnly [("a",1)] [("a",1),("b",2^64+1)]`, although `Nat.toUInt64 (2^64+1)=1`. This is outside the declared runtime tag-width assumption, not a counterexample for the fixed tables. No theorem links arbitrary accepted extensions to that assumption; runtime-width validation must accompany any claim of unique runtime discriminants.
2. Low, arithmetic trust wording: rotr32's formula includes a shift by 32 when rotation is zero. Lean masks the shift and the OR still gives x, so the output is correct, but “shifts with amounts below the width” alone does not describe this reachable expression. Include the zero-rotation equivalence in any exact primitive correspondence claim.
3. General 32-bit Lemire equal accepted multiplicities and eventual termination are not proved; width-6 exhaustive theorems are not their substitute. Fuel exhaustion remains inconclusive. Range probabilities and statistical quality are excluded.
4. The fixed Lean tag tables are not proof that a particular build's enum matches them or remains pinned. Battle tags and the raw hit tag remain the recorded unpinned/outside-enum findings. Fixed-seed joint tuple injectivity and long-cycle overlap remain unclaimed.

## Comparison with the previous review

Prefix-only acceptance of duplicate names or discriminants is fixed, with both positive extension and negative witnesses. The raw tag, table extraction, full-width uniformity and stream overlap limitations remain. Runtime driver and mutation evidence were not revisited.
