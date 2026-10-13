# REL-06 review

## 1. Contract

"The restricted canonical JSON encoder has a unique representation for accepted values."
Campaign table: UTF-16 key order; exact integer domain.

## 2. Statement

```
Canon.escapeChar_unique : ∀ c d X Y, escapeChar c ++ X = escapeChar d ++ Y → c = d ∧ X = Y
Canon.encodeString_unique : ∀ s t r1 r2, encodeString s ++ r1 = encodeString t ++ r2 → s = t ∧ r1 = r2
Canon.encodeInt_unique : ∀ n m r1 r2, Term r1 → Term r2 → encodeInt n ++ r1 = encodeInt m ++ r2 → n = m ∧ r1 = r2
Canon.encode_norm : ∀ v, encode (norm v) = encode v
Canon.unamb_of_size : ∀ n a, sizeOf a ≤ n → Unamb a
    -- Unamb x := ∀ b t1 t2 r1 r2, encode x = some t1 → encode b = some t2 → Term r1 → Term r2 →
    --            t1 ++ r1 = t2 ++ r2 → norm x = norm b ∧ r1 = r2
Canon.encode_int_domain : ∀ n, (encode (int n)).isSome = true ↔ -safeMax ≤ n ∧ n ≤ safeMax
Canon.encode_int_text : ∀ n, -safeMax ≤ n ∧ n ≤ safeMax → encode (int n) = some (toString n).toList
Canon.encode_determines_value : ∀ a b t, encode a = some t → encode b = some t → norm a = norm b
Canon.encode_eq_iff_norm_eq : ∀ a b, (encode a).isSome = true → (encode a = encode b ↔ norm a = norm b)
Canon.encode_member_order_invariant : ∀ ms ns, ms.Perm ns → (ms.map (·.1)).Nodup → encode (obj ms) = encode (obj ns)
Canon.keyLt_irrefl / keyLt_trans / keyLt_trichotomy, Canon.utf16_injective : utf16 a = utf16 b → a = b
Canon.key_order_is_utf16 : keyLt ⟨U+10000⟩ ⟨U+E000⟩ = true ∧ keyLt ⟨U+E000⟩ ⟨U+10000⟩ = false
Canon.sortByKey_perm_unique : ms.Perm ns → (ms.map (·.1)).Nodup → sortByKey ms = sortByKey ns
Canon.sortByKey_idempotent : sortByKey (sortByKey kvs) = sortByKey kvs
```
`norm` sorts the members of every object by `keyLt`, recursively; `safeMax = 2^53 - 1`; `JV = null | bool | int (n : Int) | str | arr | obj`. Axioms: standard three.

## 3. Verdict

`says-the-contract`.

- Unique representation: `encode_determines_value` says equal text implies equal normal form, over all of `JV` (not only duplicate-free objects), proved from `Unamb` for every value by size induction with a delimiter-terminated remainder, so it is a genuine prefix-freeness argument, not a restatement. `encode_norm` gives the converse. "Value" is correctly "up to the order of members of an object", which is what a JSON object is.
- UTF-16 order: `keyLt` is defined as lexicographic order on `utf16` code units (shorter prefix first), with `utf16` the standard surrogate split. Equal strings iff equal units (`utf16_injective`, `char_not_surrogate`). Production sorts with `left.encode_utf16().cmp(right.encode_utf16())`: same relation. I evaluated both on the keys `""`, `A`, `a`, `ab`, U+007F, U+10000, U+E000, U+FFFF: identical order (`"" A a ab 7F 10000 E000 FFFF`), which separates UTF-16 from code-point and UTF-8 order.
- Integer domain: `encode_int_domain` is an iff with ±(2^53−1); production's `SAFE = 9_007_199_254_740_991`, `as_u64 ≤ SAFE` or `as_i64` in `[-SAFE, SAFE]`: same set, and the text is `Number::to_string` = decimal, as `encode_int_text`. Values above (e.g. 2^53) are `none`/refused, matching `canonical_json`'s "exact safe integers" error.
- Strings: escaping is serde_json's, marked `observed` (`canon.string_escaping`) and checked by evaluation: `"` `\` `\b \f \n \r \t`, `\u00xx` (lowercase) for other controls, DEL and U+2028 raw.
- Float numbers are not values of `JV`; the reader refuses them, so "accepted values" has no float case.

Not claimed (correctly): that the bytes of an accepted *document* are canonical (F5: whitespace and member order are accepted and identities are over the re-encoded value; recipes `control-payloads-reformatted`, `control-manifest-reformatted`).

BLAKE3: not used by the statement. `inspect`/`into_execution`: not involved.

## 4. Preconditions

- `encode_eq_iff_norm_eq`: `(encode a).isSome`, i.e. all integers in the safe domain; inhabited by every release document (the corpus recomputes 98 digests). `encode_member_order_invariant`: `Perm` and `Nodup` keys, satisfiable (`Weakened.insertion_order_gives_two_texts` instantiates `[a,b]`/`[b,a]`).
- `encodeInt_unique`/`unamb_of_size` need `Term r` (end, comma, `]`, `}`): the only remainders that follow a value in a document.
- Witnesses: `key_order_is_utf16` (concrete pair), `encode_int_text`.

## 5. Weakened model

- `insertion_order_gives_two_texts`: members written in the order given: `[a,b]` and `[b,a]` give two texts, while the registered `encode` gives one. Real and plausible (struct field order or `preserve_order`).
- `code_point_order_disagrees`: code-point order places U+10000 above U+E000, the registered order below: a real counterexample to a plausible bug (sorting `String`s with `<` in Rust or Lean).
- `unbounded_integers_are_written`: an encoder that writes 2^53 where the registered one refuses; real (a `serde_json::Number` formatted without the safe range check).
- No weakened variant for escaping (e.g. not escaping DEL or `\u007f`), whose `escapeChar_unique` proof is the only guard.

## 6. Implementation mapping

Symbol: `a2_release::canonical_json` (json.rs:54), used by `ReleaseCore::identity`, `BuildInputs::identity`, `calibration_profile_digest`, `calibration_proposal_digest`, `InspectedRelease::manifest_digest` (over bytes, not canonical).

Exercised: every recipe digest and release identifier the reader recomputes from parsed values equals production's (98 recipes), including the reformatting controls. Reader value → text is the Lean `encode`; production value → text is the Rust function: the corpus compares them.

Not covered: the mapping from typed Rust values to `JV` (`coreJV`, `inputsJV`, `profileJV`) is an unverified hand translation (field names, `null` for `None`, kebab tokens); only the digest equality over 98 recipes supports it. `controls` is the parsed input tree, not production's typed re-serialisation, so a document that omits a defaulted control would hash differently (production's `CalibrationProfile` has `required_option` fields and `deny_unknown_fields`, so currently benign).

Negative recipes sampled:
- `control-payloads-reformatted` (whitespace rewritten, rebound): `strict_json` accepts, `build_inputs.identity()` re-serialises canonically, recipe digest unchanged → `applied`. Confirmed with the code.
- `control-manifest-reformatted`: manifest digest is over the retained bytes (`Digest::of(&manifest_bytes)`), release ID over the canonical core → `applied` with a different manifest digest. Confirmed.
- (None of the 98 recipes is a canonical-JSON rejection; `canonical_json` errors only on non-safe integers, which no document can reach because `u32`/`u16`/`u8` fields are narrower.)

## 7. Findings

1. Non-reachable refusal (info). The only `canonical_json` failure (`exact safe integers`) cannot be triggered by the typed schemas, so the integer-domain half of the contract has model-proof and no conformance case that makes production refuse. A production witness exists only through `calibration_proposal_digest(&serde_json::Value)` with an arbitrary value; add a unit-level operation (or recipe on a candidate proposal) with 2^53 and -(2^53) to compare `canonical_json` with `encode`.
2. Typed-to-JV translation is unproved (low). Add a statement that the typed-document encoders are injective in the typed fields (e.g. `inputsJV i = inputsJV j → i = j` for the closed `Inputs`), or label the translation an extraction assumption in the register.
3. `unitsOf` is its own specification (low). Add boundary lemmas for U+FFFF, U+10000, U+10FFFF (`decide`) so that a mis-specified surrogate formula would be caught.
