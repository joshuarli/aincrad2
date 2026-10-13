# FND-09 review (RNG algorithm, key construction, tag tables)

## Contract
"The RNG matches the declared algorithm bit for bit (SplitMix64 finalizer, key construction with rotations 17
and 41, PCG32 seeding and XSH-RR output, one-draw roll, Lemire range with rejection), SplitMix64 and each
rotation are bijections so a single stream coordinate determines the key one-to-one, distinct keys start
distinct generator states, a bounded range is a value of lo..hi or inconclusive, and a tag table is
append-only exactly when the earlier table is a prefix of the later one. Not claimed: uniqueness across several
coordinates (it is false: a seed absorbs a tag difference), long-sequence overlap, or statistical independence."

## Statement
(`F` = `Aincrad.Foundation`; `UInt64`/`UInt32` wrap as Rust `wrapping_*`)
- Reference vectors: `F.splitmix64_zero : splitmix64 0 = 0xe220a8397b1dcdaf`; `F.pcg32_reference_vector :
  (Pcg32.new 42 54).take 6 = [0xa15c02b7, 0x7b47f409, 0xba1d3330, 0x83d2f293, 0xbfa4784b, 0xcbed606e]`
  (the numbers of `rng.rs`'s own tests); `pcg32_reference_increment : inc = 109`.
- Bijections: `F.splitmix64_injective`, `F.rotl_17_injective`, `F.rotl_41_injective`.
- `F.streamKey_seed_injective`, `streamKey_tag_injective`, `streamKey_a_injective`, `streamKey_b_injective`
  (each: key equal with the other three coordinates fixed implies the coordinate equal);
  `F.streamKey_seed_tag_alias : streamKey seed tag a b = streamKey (seed ^^^ splitmix64 tag ^^^ splitmix64 tag')
  tag' a b`, `streamKey_alias_witness`.
- `F.new_fields`, `F.incOf_odd`, `F.seed_injective_in_state`, `F.stream_state_separation : Pcg32.new k1
  (splitmix64 k1) = Pcg32.new k2 (splitmix64 k2) → k1 = k2`.
- `F.roll_scaled_below_1000`, `roll_zero_never`, `roll_one_always`, `roll_advances_once`.
- `F.rejectThreshold_toNat`, `rejectThreshold_zero_of_dvd`, `draw_value_toNat`, `rangeLoop_drawn` (value in
  `lo..lo+span`, fraction `≥ threshold`, between 1 and `fuel` raw draws), `rangeLoop_fuel_monotone`,
  `rangeFuel_bounds : lo<hi → rangeFuel fuel r lo hi = .drawn v f r' → lo ≤ v < hi`, `rangeFuel_empty`,
  `range_rejection_witness`.
- Tags: `F.AppendOnly old new := old.IsPrefix new`, `appendOnly_preserves`, `appendOnly_extend`,
  `renumbering_is_not_append_only`, `deletion_is_not_append_only`, `worldTags_dense_from_one`,
  `worldTags_values_distinct`, `tag_value_spaces_disjoint`, `rawHitTag_is_ascii_hit`,
  `lemire_uniform_width_6`, `lemire_rejects_width_6` (exhaustive at width 6 only).

## Verdict
`says-the-contract` (the sentence as written is proved), with one inadequacy in the append-only notion
itself (Finding 1).

Faithfulness read line by line against `rng.rs:114-195`: `splitmix64` (three constants, shifts 30/27/31,
`+ GOLDEN` first), `streamKey` (`rotate_left(17)` on `sm(a)`, `41` on `sm(b)`), `Pcg32.new` (`inc = (seq<<1)|1`,
step, add `init_state`, step), `pcgOutput` (`xorshifted = (((old>>18)^old)>>27) as u32`, `rot = old>>59`),
`roll` (`(x*1000)>>32 < p`), `rangeLoop` (`m = x*span` in u64, accept on `m as u32 >= threshold`,
`lo + (m>>32)`; the Rust addition cannot overflow because `m>>32 < span`, which is `draw_value_toNat`'s second
conjunct). The three odd multipliers are given explicit inverses (`smMul1_inverse`, `smMul2_inverse`, `pcgMult_inverse`) so the
bijection proofs are not circular. The two reference vectors are the Rust tests' vectors, so both sides are
anchored to the published PCG32 demo output. No negative or zero-width input is in scope (`lo < hi` is the
assertion; `rangeFuel_empty`). `rotr32` at `r = 0` shifts by 32 (mod 32 in Lean) yielding `x`; correct by
coincidence of `x ||| x`, and `rot` is in `0..31` as the stated reference.

## Preconditions
Satisfiable by construction (no hypotheses beyond `lo < hi` and `0 < span`, the latter automatic):
`∃ v f r', rangeFuel 2 (stream 2 1 0 0) 0 3000000000 = .drawn v f r'` closes by `rfl` in scratch. Witnesses:
`splitmix64_zero`, both PCG vectors, `range_rejection_witness` (a real rejection: one raw draw is `inconclusive`,
two give `(1828696128, 3918170112)`), `streamKey_alias_witness`.

## Weakened model
`Weakened.not_key_unique_across_coordinates` (counterexample `(0,1)` vs `(sm 1 ^ sm 2, 2)`, both with `a=7,
b=9`): real, it is what a reader would assume ("seed + tag identify a stream") and it is concrete with the
actual tags `spawn`, `traits`. `not_range_single_draw` (real; mutation `range-no-rejection`),
`not_raw_tag_is_a_world_tag`. Missing (Finding 1): nothing refutes "append-only is enough to keep streams
distinct".

## Implementation mapping
Symbols driven directly: `splitmix64`, `stream_key`, `Pcg32::new` (`pcg-seed-draws`), `stream`, `roll`
(`stream-roll`, 60), `range_with_fraction` (`stream-range`, 88 lines + `E-range-spans` 65,568 cases),
battle `stream` (`battle-stream-draws`), tag tables via `rng-tag-entry` (44 lines; entry-by-entry name and
discriminant of both enums). Not covered by theorem: that the *Rust* enum matches the Lean `worldTags`
(only `rng-tag-entry` compares them, per build, as the register notes); the unpinned battle tags (finding F-01)
and the raw `0x686974` (F-02) are statements about the tables only; `Lemire` uniformity beyond width 6;
`inc` drops the top bit of `splitmix64(key)`, so two keys can share an increment (same cycle, different
offset): not claimed, matches the stated "long-sequence overlap" exclusion.

## Findings
1. (medium, statement) `AppendOnly old new := old.IsPrefix new` admits a new table that reuses an existing
   discriminant or name: `AppendOnly worldTags (worldTags ++ [("dup", 3)])` is `true` by `decide`, and
   `appendOnly_extend` holds for every `extra`. Such an extension keeps all earlier keys and makes two
   purposes share a tag, i.e. identical streams for different decisions (the aliasing this contract exists to
   prevent). Correction: `AppendOnly old new := old.IsPrefix new ∧ (new.map (·.2)).Nodup ∧ (new.map (·.1)).Nodup`
   (and optionally `∀ e ∈ new.drop old.length, e.2 > old.length`), add `Weakened.not_prefix_is_enough` for the
   duplicate example. Owner: found lane. The Rust pin test `rng_tags_keep_the_append_only_stream_keys` pins the
   full table, so today's code is safe; the statement's notion is what is thin.
2. (low, evidence) The statement is about a Lean-literal table. `renumbering_is_not_append_only` shows a
   hand-made renumbered list is refuted; whether the build's enum is such a list is decided only by the
   `rng-tag-entry` conformance run. The register `gaps` say so; keep the FND-09 claim worded "of a given table".
3. (info) Register line hints stale by a few lines elsewhere in the contract set; for this file `rng.rs`
   symbols are correct.
