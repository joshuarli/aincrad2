# REL-04 re-review

## Previous findings

Earlier verdict `says-the-contract`, 4 findings.

1. Evidence mismatch: two of the three listed recipes tested byte limits, none reached `DecodeLimitExceeded` (earlier: medium).
   **Addressed.** The register `cases` no longer lists `manifest-oversize` or `entry-length-over-limit`; it lists
   `decode-limit-container-world` (65,537 retired entries, `rust: decode-limit-exceeded-world`). I re-ran
   `release-corpus` (108 recipes, 0 answered otherwise than written): production answers
   `decode-limit-exceeded-world`. Read against `decode_packs` (loader.rs:210): `Content::from_bytes_bounded` takes the
   shared `DecodeBudget`, and a `Vec<RetiredId>` of 65,537 two-byte elements charges one item each, so the
   container limit (65,536) trips before the total (2,000,000). Caveat: the reader answers
   `pack-link-mismatch-story` for this recipe (it does not decode bodies and does not run `Decode`), so the recipe is a
   production-only fact; it does not compare production with the Lean machine. The class token does not carry the
   limit kind, so "container, not byte, limit" rests on arithmetic, not on the recorded answer. The shared-total
   claim had no loader-level case. The current Lean `PackBodies.read` and `Release.headerFault` now share one
   supplied budget across all six modeled readers, with real-pack guards for pooled refusals at Narration and
   Telling. No equivalent multi-pack refusal was run through the native loader in this tranche.
2. Enum variants cost one more transient depth than `nest` models (low). **Addressed.** `variantNest`,
   `variant_chain_depth` (`d + k + 2 ≤ L.depth`) and `variant_chain_126_allowed_127_refused` exist and elaborate.
   Re-measured with the production wrapper (`a2_base::decode::bounded` over postcard, scratch program at
   `.work/tmp/rr-release/wb`): `enum E { Leaf, Next(Box<E>) }`, k = 126 accepted, k = 127 `Depth`;
   option/newtype chain 63 levels (128 calls) accepted, 64 refused. Model and code agree. The Decode.lean header
   still says "options, newtypes and enum variants ... cost depth only" without the extra identifier level; the
   theorem and the register assumption carry it.
3. "Before construction" is not a formal statement (low). **Not addressed.** The register statement is unchanged;
   there is still no allocation or construction event, and `seqEvents_hint_irrelevant` is `rfl` of an unused argument.
4. No weakened variant or mutation for fresh-budget-per-pack, strings, or depth through the loader (low).
   **Not addressed.** `Weakened.lean` has the same two decode variants. The register `negatives` lists
   `no_item_charge_accepts_oversized_zero_size_sequence` twice. Mutation `oversized-zero-size-accepted` still
   detects only through the `decode-budget` operation; the new loader recipe is not a detector.

## Contract

"The abstract decoder charges actual elements, strings and nesting before construction and shares one budget
across the six packs." (zero-size elements; misleading length hints; multi-pack totals)

## Statement

Elaborated with `lake env lean` against the built package (`#check`, `#print axioms`); axioms are subsets of
`propext`, `Classical.choice`, `Quot.sound`, no `sorryAx`.

```
Decode.run_exact : ∀ L evs s s', run L s evs = ok s' → s'.total = s.total + itemsOf evs ∧ s'.strings = s.strings + bytesOf evs
Decode.accepted_within_limits : ∀ L evs s, run L {} evs = ok s → s.total ≤ L.total ∧ s.strings ≤ L.strings ∧ s.depth ≤ L.depth ∧ ∀ c ∈ s.counts, c ≤ L.container
Decode.run_failure_is_final : ∀ L s a b k, run L s a = error k → run L s (a ++ b) = error k
Decode.zeroSeq_run : ∀ L, 2 ≤ L.depth → ∀ n, run L {} (zeroSeq n) = if n ≤ L.container ∧ n ≤ L.total then ok {total := n} else error (...)
Decode.zero_size_sequence_refused / _total_refused / _accounting
Decode.seqEvents_hint_irrelevant : ∀ h₁ h₂ es, seqEvents h₁ es = seqEvents h₂ es      -- rfl
Decode.wrap_costs_depth_only : ∀ L k d t x cs, d ≤ L.depth → run L ⟨d,t,x,cs⟩ (nest k []) = if d + k ≤ L.depth then ok ⟨d,t,x,cs⟩ else error depth
Decode.depth_128_allowed_129_refused : run ⟨65536,2000000,67108864,128⟩ {} (nest 128 []) = ok {} ∧ ... (nest 129 []) = error depth
Decode.variant_chain_depth : ∀ L k d t x cs, d ≤ L.depth → run L ⟨d,t,x,cs⟩ (variantNest k) = if d + k + 2 ≤ L.depth then ok .. else error depth
Decode.variant_chain_126_allowed_127_refused : (variantNest 126) = ok {} ∧ (variantNest 127) = error depth     -- at the loader limits
Decode.shared_budget_sum_bounded : ∀ L packs s, runAll L packs = ok s → (packs.map itemsOf).sum ≤ L.total
Decode.shared_budget_is_shared : L = ⟨10,3,100,8⟩: run L {} (zeroSeq 2) = ok {total := 2} ∧ runAll L [zeroSeq 2, zeroSeq 2] = error totalItems
```

## Verdict

`says-the-contract`, as an accounting machine over serde calls. Not vacuous (both branches of `zeroSeq_run` are
inhabited by the 13 `decode-budget` cases and the concrete theorems), not stronger.

What the statement does not say, and the register now says: it is not a decoder of the six pack types; which type
presents which calls is by reading (`limits.*` assumptions). Strings: `bytesOf` is charged by `bytes n` events and
`run_exact` states the accumulation, but no theorem or case exercises a string limit through the loader.
"Before construction" is only the order `item` precedes the element's own events.

## Preconditions

`2 ≤ L.depth`, `L.container ≤ L.total`, `d ≤ L.depth`: all satisfied by 128 / 65,536 ≤ 2,000,000 / d = 0.
`shared_budget_is_shared` uses small limits so each pack fits alone: satisfiable and concrete. `runAll` is the
concatenation of six streams from one initial state; that this is what `decode_packs` does (one
`DecodeBudget::new(DECODE_LIMITS)` passed to six `from_bytes_bounded` calls in `Role.packs` order) is read from
the Rust, not stated.

## Weakened model

`no_item_charge_accepts_oversized_zero_size_sequence` (real, plausible, and the injected mutation) and
`no_depth_check_accepts_deep_nesting` (real). Missing: fresh budget per pack (the headline "shares one budget"
half), string charge removed, hint trusted (inexpressible, no hint input).

## Implementation mapping

`a2_base::decode::{bounded, DecodeBudget}`, `a2_release::DECODE_LIMITS`, `a2_release::decode_packs`. Re-read
`decode.rs` line by line: `item` tests container before total with `>=`, charged inside `BoundedSeed::deserialize`
only when `count` is `Some`; map values and enum identifiers are `None`; `bytes` tests `count > max - used`;
`deserialize_method!` fails at `depth >= max_depth`. Constants match `DECODE_LIMITS`. Exercised: `decode-budget`
operation (`Vec<()>` only), mutation `oversized-zero-size-accepted`, recipes `decode-limit-container-world` and
`pack-hostile-count-codex` (the latter ends in `pack-decode-codex`: a claimed count is not trusted, the budget does
not trip). Not exercised natively: a total or string limit split across packs, or depth through the loader. The
independent Lean Release route exercises pooled total/string cases over the real six-pack fixture; matching
native-loader outcomes remain unchecked here.

## Findings

1. Native multi-pack shared-budget behavior remains unchecked (medium). The Lean Release admission passes the
   World stage's counters into the remaining five readers and retains pooled total/string refusal guards; no native
   loader recipe or mutation confirms the same split over six packs. Correction: run an equivalent native
   multi-pack boundary case and retain a reset-budget mutation that the integrated route guards detect.
2. `decode-limit-container-world` compares production with an expected class only (low). The reader disagrees
   (`pack-link-mismatch-story`), so the recipe is outside the model; and the class does not distinguish
   container, total, string or depth. Correction: add the limit kind to the production class token, or assert it
   in the recipe `why` through a unit test on `ReleaseError::DecodeLimitExceeded { failure }`.
3. "Before construction" is prose (low). Reword the register as "an element's charge precedes every call of that
   element", or add an allocation event.
4. Register hygiene (info): `negatives` repeats one entry; the Decode.lean header and the stale `Hash` assumption
   text (see REL-07) are not updated.
