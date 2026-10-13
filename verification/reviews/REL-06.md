# REL-06 re-review

## Previous findings

Earlier verdict `says-the-contract`, 3 findings (info or low). The REL-06 register entry and `Canon.lean`/`Json.lean`
encoder are unchanged since the earlier review (history has only the first tranche line).

1. Non-reachable refusal: the integer-domain half has no production-refusing case (info). **Not addressed.**
   `cases` still list only the digest-equality corpus and the two reformatting controls; no operation compares
   `canonical_json` with `encode` at 2^53 or -(2^53). Still true that typed schemas cannot reach it.
2. Typed-to-JV translation unproved (low). **Not addressed.** `coreJV`, `inputsJV`, `profileJV` are as before; the
   register carries no assumption naming the translation.
3. `unitsOf` is its own specification; add boundary lemmas (low). **Not addressed** (no U+FFFF / U+10000 / U+10FFFF
   lemma in `Canon.lean`). New evidence from this review: I compared `Json.encodeString` with
   `serde_json::to_vec(&str)` on 12,552 characters (U+0000..U+30FF, U+D7FF, U+E000, U+FFFD..U+FFFF, U+10000,
   U+1F600, U+10FFFF; scratch `.work/tmp/rr-release/esc*`): no difference. That supports the escaping assumption
   that no weakened variant guards.

## Contract

"The restricted canonical JSON encoder has a unique representation for accepted values." (UTF-16 key order; exact
integer domain)

## Statement

Re-elaborated; standard axioms only (`encode_member_order_invariant`, `sortByKey_perm_unique` use all three).

```
Canon.encode_determines_value : ∀ a b t, encode a = some t → encode b = some t → norm a = norm b
Canon.encode_eq_iff_norm_eq : ∀ a b, (encode a).isSome = true → (encode a = encode b ↔ norm a = norm b)
Canon.encode_norm : ∀ v, encode (norm v) = encode v
Canon.encode_int_domain : ∀ n : Int, (encode (int n)).isSome = true ↔ -safeMax ≤ n ∧ n ≤ safeMax
Canon.encode_int_text : ∀ n, -safeMax ≤ n ∧ n ≤ safeMax → encode (int n) = some (toString n).toList
Canon.encode_member_order_invariant : ∀ ms ns, ms.Perm ns → (ms.map (·.1)).Nodup → encode (obj ms) = encode (obj ns)
Canon.key_order_is_utf16 : keyLt ⟨U+10000⟩ ⟨U+E000⟩ = true ∧ keyLt ⟨U+E000⟩ ⟨U+10000⟩ = false
Canon.sortByKey_perm_unique : ∀ ms ns, ms.Perm ns → (ms.map (·.1)).Nodup → sortByKey ms = sortByKey ns
plus escapeChar_unique, encodeString_unique, encodeInt_unique, unamb_of_size, utf16_injective, keyLt order laws
```

## Verdict

`says-the-contract`. `encode_determines_value` is stated over every `JV` including objects with repeated keys, so
"unique representation" is "same text implies same normal form", proved by prefix-freeness with a delimiter
remainder (`Unamb`), not by unfolding. `encode_eq_iff_norm_eq` and `encode_norm` give the other direction.
`encode_int_domain` is an iff with ±(2^53 − 1), which is production's `SAFE` test. Float tokens are not values of
`JV`; the reader refuses them (see REL-05), so "accepted values" has no float case.

## Preconditions

`encode_eq_iff_norm_eq`: all integers in the safe domain: satisfied by every release document (98 recomputed
digests, now 108 recipes of the corpus agree on the controls). `encode_member_order_invariant`: `Perm` and Nodup,
inhabited by `insertion_order_gives_two_texts`. Remainder terminators in `Unamb` are the only characters that follow
a value in a document.

## Weakened model

`insertion_order_gives_two_texts`, `code_point_order_disagrees`, `unbounded_integers_are_written`: all real
counterexamples to plausible bugs (struct field order, `<` on `String`, no range check). None for escaping.

## Implementation mapping

`a2_release::canonical_json` (json.rs:54): `to_value` then a writer that sorts keys by `encode_utf16`, checks
`as_u64 ≤ SAFE || as_i64 in [-SAFE, SAFE]`, writes `Number::to_string`, strings and keys through
`serde_json::to_vec`. Same relation as `keyLt` (UTF-16 lexicographic), same domain, and escaping agrees on the
12,552 characters above. Corpus: identities recomputed by the reader from parsed values equal production's.

## Findings

1. No production case for the integer-domain refusal (info; unchanged). Unit-level operation comparing
   `canonical_json(Value)` with `encode` at ±(2^53 − 1), ±2^53.
2. Typed-to-JV translation (`coreJV`, `inputsJV`, `profileJV`) is a hand translation supported only by digest
   equality over the corpus (low; unchanged). Say so as an assumption in the register.
3. No weakened variant for escaping and no boundary lemma for `unitsOf` (low; unchanged); the differential
   comparison above should be turned into a recorded conformance operation rather than left as reviewer work.
