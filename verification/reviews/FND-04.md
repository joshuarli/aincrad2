# FND-04 re-review: constructors, decoding and scores

Fresh X12 re-review, 2026-10-13. The verdict below was formed from the current contract, elaborated theorem types and semantic definitions before reading the previous review. Production implementation, adapters, corpus and run manifests were not consulted. `F` denotes `Aincrad.Foundation`; `S` denotes `Aincrad.Semantics`.

## Verdict and says-contract

`says-the-contract` for observable values and refusal classes, with a prose correction still needed below. `F.permilleDecode_iff` now concludes exactly `w=v ∧ 0≤v ∧ v≤1000`; `F.permilleDecode_refuses` covers either excluded bound. `F.permilleDecode_then_new` needs only successful decoding, with no extra nonnegative hypothesis.

`F.signedDecode_iff` accepts exactly `-1000≤v≤1000`. The constructor range, fixed-point and clamp theorems separately describe both types. `F.scoreAdd_exact` is conditional on the mathematical sum fitting i32; `F.scoreAdd_saturates` fixes both overflow endpoints. `F.scoreDecode_accepts_every_i32` and `scoreDecode_refuses_wide` describe a width-only decoder. The definitions implement these predicates directly; none says Score addition is associative.

## Satisfiable preconditions and concrete witnesses

Permille 1000 decodes unchanged; -1 is refused and its constructor yields 0. Signed -1000 decodes unchanged; -1001 is refused and its constructor yields -1000. Score i32Max is a valid decoded value and `scoreAdd i32Max 1=i32Max`; the lower overflow counterpart is also an explicit registered witness. Scratch Lean confirms `signedDecode (-1)=applied (-1)` and `FitsI16 (-1001)` together with refusal of -1001.

## Cheapest weakened-model counterexample

A decoder that clamps like its constructor accepts 1001 as 1000 where the specified decoder refuses. A Permille decoder that only tests the upper bound incorrectly accepts -1. Exact Score addition fails at `i32Max+1`; associativity fails at `i32Max,1,-1`.

## Exact limits and findings

1. Low, contract wording: “the u16 and i16 reads refuse them before the range test” is incorrect for Signed negative values. -1 is a valid Signed value; -1001 fits i16 and is rejected by the semantic bound, not the primitive reader. Limit the primitive-negative explanation to unsigned Permille and describe Signed's lower semantic bound separately.
2. Primitive wire-type errors and semantic range errors share one abstract outOfRange result. The model does not specify their distinct diagnostics, malformed syntax, every serde format, or defaults. Its constructor and addition functions admit mathematical integers outside Rust input widths; claims about runtime values use the declared i32 domains.

## Comparison with the previous review

The earlier negative-Permille acceptance defect, missing lower bound, and hiding hypothesis are fixed. `Weakened.not_decoder_accepts_negative` now supplies the requested negative control. Previous implementation evidence was not re-examined; Score defaults and noninteger wire handling remain outside this review's proof claim.
