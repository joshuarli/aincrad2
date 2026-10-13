# FND-04 review (Permille, Signed, Score)

## Contract
"Permille and Signed constructors clamp, their decoders reject out-of-range wire values and never clamp, a
value the decoder accepts is a fixed point of the constructor, and Score addition saturates at the i32
bounds. Score carries no range other than i32."

## Statement
(`F` = `Aincrad.Foundation`)
- `F.permilleNew_range`, `permilleNew_of_range`, `permilleNew_clamps`; `signedNew_*` likewise (`∀ v : Int`).
- `F.permilleDecode_iff : ∀ v w : Int, permilleDecode v = .applied w ↔ w = v ∧ v ≤ 1000`.
- `F.permilleDecode_refuses : ∀ v, 1000 < v → permilleDecode v = .refused .outOfRange`.
- `F.signedDecode_iff : … ↔ w = v ∧ -1000 ≤ v ∧ v ≤ 1000`, `signedDecode_refuses`.
- `F.permilleDecode_then_new : ∀ v w, permilleDecode v = .applied w → 0 ≤ v → permilleNew w = w`;
  `signedDecode_then_new` (no side hypothesis).
- `F.scoreAdd_fits/exact/saturates/comm/mono`, `scoreDecode_accepts_every_i32`, `scoreDecode_refuses_wide`.
- Instances `permille_clamp_versus_reject`, `signed_clamp_versus_reject`, `scoreAdd_overflow_witness`.

## Verdict
`weaker-than-the-contract` (Permille decoder only); everything else `says-the-contract`.

`def permilleDecode (v : Int) := if v > 1000 then .refused .outOfRange else .applied v`. It does not refuse
`v < 0`: `#eval permilleDecode (-1)` is `applied (-1)` and `permilleDecode_iff` proves it. The Rust decoder reads
a `u16` first (`fixed.rs:15-23`), so `-1` is refused (as a type error) and the contract text "reject
out-of-range wire values" includes it. The extra hypothesis `0 ≤ v` in `permilleDecode_then_new` is the visible
symptom: it exists only because the model would otherwise accept a negative value that production cannot
produce. The register assumption ("the decoder reads the primitive first ... modeled for Score and not repeated
for the others") concedes the primitive-width refusal but then is false for the lower bound of an *unsigned*
primitive, which is a range the model could state. The Signed decoder is accidentally right: values outside
`i16` are also outside `-1000..=1000`, so refused either way. `Permille::new`/`Signed::new` clamp bodies match
the Rust exactly; `Score` saturating add matches `i32::saturating_add`; the derived `Deserialize` on `i32` is
`scoreDecode`.

## Preconditions
Satisfiable (`permilleDecode_then_new 1000 1000 …`, `scoreAdd_overflow_witness`). `scoreAdd` is over
unconstrained `Int` (monotone and commutative statements include out-of-`i32` inputs the Rust type cannot hold:
harmless, more general).

## Weakened model
`Weakened.not_decoder_clamps` (a decoder equal to the constructor is refuted at 1001): real, since
`Deserialize` via `Permille::new(i32::from(u16))` is the natural shortcut, and the registered `permille-wraps`
mutation is its sibling. `not_score_exact`, `not_score_associative` (`(MAX+1)+(-1)` vs `MAX+(1+-1)`): real for a
fold over scores. Missing: a weakened decoder that accepts a negative value (finding below).

## Implementation mapping
Driven: `permille-new`, `signed-new` (every `v` in -4096..=4096 plus edges), `permille-decode` (every `u16`),
`signed-decode` (every `i16`), `score-add` (225 edge cases). Not covered: `Score` deserialization (no
`score-decode` op; only the model proves it), `Permille`/`Signed` `Default`, non-JSON serde formats (the
register assumes the same `Deserialize` impl), and the negative-wire case (outside the adapter's `U16` spec,
so conformance cannot expose the model defect).

## Findings
1. (low-medium, model) `permilleDecode` accepts negative integers. Correction: take the wire type into
   account, either `permilleDecode v := if FitsU16 v ∧ v ≤ 1000 then .applied v else .refused .outOfRange`
   (then `permilleDecode_iff : … ↔ w = v ∧ 0 ≤ v ∧ v ≤ 1000` and `permilleDecode_then_new` loses `hv`), or
   keep the Int model and add the missing `v < 0` refusal. Add `Weakened.not_decoder_accepts_negative`.
   Owner: found lane.
2. (info) Contract text mentions only JSON-like wire values; `Score` has a public field (`Score(pub i32)`),
   so `Score` has no constructor invariant to violate, which is why `scoreDecode` is range-free. Recorded in
   the register gaps already.
