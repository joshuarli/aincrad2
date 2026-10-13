# REL-04 review

## 1. Contract

"The abstract decoder charges actual elements, strings and nesting before construction and shares one budget across the six packs."
Campaign table: zero-size elements; misleading length hints; multi-pack totals.

## 2. Statement

Elaborated by `lean` on a scratch file with `import Aincrad` (olean closure built at the same commit), `#check @name`. Axioms (`#print axioms`): subsets of `propext`, `Quot.sound`, `Classical.choice`; no `sorryAx`, no `ofReduceBool`.

```
Decode.run_exact : ∀ L evs s s', run L s evs = ok s' →
    s'.total = s.total + itemsOf evs ∧ s'.strings = s.strings + bytesOf evs
Decode.accepted_within_limits : ∀ L evs s, run L {} evs = ok s →
    s.total ≤ L.total ∧ s.strings ≤ L.strings ∧ s.depth ≤ L.depth ∧ ∀ c ∈ s.counts, c ≤ L.container
Decode.run_failure_is_final : ∀ L s a b k, run L s a = error k → run L s (a ++ b) = error k
Decode.zeroSeq_run : ∀ L, 2 ≤ L.depth → ∀ n, run L {} (zeroSeq n) =
    if n ≤ L.container ∧ n ≤ L.total then ok {total := n}
    else error (if L.container ≤ L.total then containerItems else totalItems)
Decode.zero_size_sequence_refused : ∀ L, 2 ≤ L.depth → ∀ n, L.container < n → L.container ≤ L.total →
    run L {} (zeroSeq n) = error containerItems
Decode.zero_size_sequence_total_refused : ... L.total < n → L.total < L.container → ... = error totalItems
Decode.zero_size_sequence_accounting : ... n ≤ L.container → n ≤ L.total →
    run L {} (zeroSeq n) = ok {total := n} ∧ bytesOf (zeroSeq n) = 0
Decode.seqEvents_hint_irrelevant : ∀ h₁ h₂ es, seqEvents h₁ es = seqEvents h₂ es      -- proved by rfl
Decode.wrap_costs_depth_only : ∀ L k d t x cs, d ≤ L.depth →
    run L ⟨d,t,x,cs⟩ (nest k []) = if d + k ≤ L.depth then ok ⟨d,t,x,cs⟩ else error depth
Decode.depth_128_allowed_129_refused : run ⟨65536,2000000,67108864,128⟩ {} (nest 128 []) = ok {} ∧ ... (nest 129 []) = error depth
Decode.shared_budget_sum_bounded : ∀ L packs s, runAll L packs = ok s → (packs.map itemsOf).sum ≤ L.total
Decode.shared_budget_is_shared : with L = ⟨10,3,100,8⟩: run L {} (zeroSeq 2) = ok {total := 2} ∧
    runAll L [zeroSeq 2, zeroSeq 2] = error totalItems
```

`Limits` field order container, total, strings, depth. `Ev` = enter | leave | open_ | close | item | bytes n.

## 3. Verdict

`says-the-contract`, at the level of an accounting machine, with the caveats below. It is not vacuous (both the accepting and the refusing branch of `zeroSeq_run` are inhabited by the 13 conformance cases) and it is not stronger than the contract.

Faithfulness of the charge to `crates/base/src/decode.rs` (read line by line):
- `enter` fails when `depth >= max_depth`, else `depth += 1`; `leave` decrements. Matches `deserialize_method!` (`self.budget.depth >= max_depth`).
- `item`: container limit tested before total limit, both with `>=` before the increment. Matches `Budget::item`. Items are charged inside `BoundedSeed::deserialize`, i.e. before the element's own entry points run, and only for `next_element_seed` / `next_key_seed` (the final `None` is never charged; a map value is never charged). The model takes this as the meaning of `Ev.item`.
- `bytes n`: `count > max - used`. Matches `Budget::bytes`; charged in every `visit_*str/bytes` before delegating to the inner visitor.
- Options, newtypes and variants: `visit_some`, `visit_newtype_struct`, `newtype_variant_seed` pass `count: None`, so they cost depth only. That is what `wrap_costs_depth_only` states. It is marked `observed` in three places (Decode.lean header, REL-04 `assumptions`, profile clause `limits.items_exclude_wrappers`, status `observed`). `docs/RELEASE-FORMAT.md` l.118 does say they are charged: the disagreement is recorded as X7 requires, the code is not edited, the model states the code.
- Hints: the wrapper returns `size_hint() = None`; the model has no hint input.
- Sharing: `decode_packs` creates one `DecodeBudget::new(DECODE_LIMITS)` and passes it to six `from_bytes_bounded` calls in the order of `Role.packs`. `runAll` is the concatenation of the six event streams from one initial state. Constants match: 65_536 / 2_000_000 / 64 MiB / 128 (`depth_128...` uses the literals).

I confirmed the claims against the production wrapper with a scratch program (`a2_base::decode::bounded` over postcard): a chain of `struct R(Option<Box<R>>)` of 63 levels is accepted (depth 128), 64 levels fails `Depth`, with `items = 0`; `struct of 3 u8` charges 3 items; `[u8; 32]` charges 32 items; a `String` of 5 bytes charges 5 string bytes and 0 items; a map of 2 charges 2 items. Option/newtype cost is therefore depth only, as modelled.

BLAKE3 plays no role in this contract. In-model `inspect` and the decoder are separate; `inspect` (as modelled) never runs `Decode`, so no digest is turned into a content equality here.

`inspect` versus `into_execution`: not involved.

## 4. Preconditions

- `2 ≤ L.depth`: satisfied by 128. `L.container ≤ L.total`: 65_536 ≤ 2_000_000. `d ≤ L.depth`: d = 0.
- Witnesses: `zero_size_sequence_accounting` with n = 10; `depth_128_allowed_129_refused` (concrete); `shared_budget_is_shared` (concrete, small limits so that each pack fits alone). Conformance cases db-1..db-13 inhabit every branch with the real limits (db-2 exact container limit, db-3 one over, db-4 2^64-1 claimed, db-11/12/13 total vs container).

## 5. Weakened model

- `no_item_charge_accepts_oversized_zero_size_sequence` (L = ⟨1,10,100,8⟩, 3 zero-size elements): refutes "elements cost only when they have encoded size". This is a real counterexample to a plausible bug and is also the injected mutation `oversized-zero-size-accepted` (removes `self.budget.item(count)`), detected by 9 cases. Good.
- `no_depth_check_accepts_deep_nesting` (L depth 3, nest 4): refutes "depth is not checked on entering". Plausible (a decoder that only bounds items) and real.
- Missing: nothing refutes "a fresh budget per pack" (the statement itself, `shared_budget_is_shared`, is the contrast, but it is not a Weakened theorem and has no mutation), "trust the size hint" (inexpressible: the model has no allocation or hint input, so `seqEvents_hint_irrelevant` is `rfl` of an unused argument and says nothing), or "string bytes not charged".

## 6. Implementation mapping

Symbols: `a2_base::decode::{bounded, DecodeBudget, Budget::item, Budget::bytes}`, `a2_release::DECODE_LIMITS`, `a2_release::decode_packs` (loader.rs:210), and each pack's `from_bytes_bounded`.

Exercised: operation `decode-budget` (oracle = the Lean `run`, production = `unframe_bounded::<Vec<()>>` with the real wrapper) for exactly one shape: a sequence of unit elements, container and total limits varied, string and depth limits fixed. Mutation `oversized-zero-size-accepted`.

Not covered by the theorem or by any conformance case:
- which pack type presents which calls (declared gap); the real packs use 332,879 items of 2,000,000 (debt register);
- depth through options/newtypes/variants and string bytes against production (only the Rust unit tests `bounded_pack_decoding_enforces_limits`, with `max_depth: 0`);
- the shared budget across packs: no recipe or operation produces `DecodeLimitExceeded` through `inspect` (no recipe expects `decode-limit-exceeded-*`);
- the two JSON payloads are outside the budget (`limits.decode_json_unbudgeted`, observed).

Negative recipes sampled against the loader:
- `manifest-oversize`: `read_bounded(release.json, 64 KiB, None)`, metadata length above 65,536, role None → `InputLimitExceeded {role: None}` = `input-limit-exceeded`. Class confirmed, but this is a byte limit, not the decode budget.
- `entry-length-over-limit`: `PayloadEntry::length` parses 99999999999, `ReleaseCore::validate` finds `length > payload_limit(World)` → `InputLimitExceeded {role: Some(World)}`. Confirmed; again a byte limit.
- `pack-hostile-count-codex`: replaces the codex's first count (offset 40 = 4 magic + 4 format + 32 world fingerprint) by the 10-byte varint 2^64-1. `Bounded` charges item 1, the inner reader finds no element bytes → postcard `Decode` error, `pack-decode-codex`; the budget never trips. Confirmed class; it shows the claimed count is not trusted but does not exercise the limit.

## 7. Findings

1. Evidence mismatch (medium). Two of the three recipes the register lists for REL-04 (`manifest-oversize`, `entry-length-over-limit`) test byte limits, not the decode budget; the third ends in `pack-decode`, not a limit. No loader-level case reaches `DecodeLimitExceeded` or the shared total. Correction: drop the first two from REL-04 `cases` (move them to REL-07) and add a recipe with one pack container of 65,537 one-byte items (expected `decode-limit-exceeded-<role>`), plus a second whose total across two packs exceeds 2,000,000 while each is under the container limit (the codex and telling packs can carry such a body).
2. `wrap_costs_depth_only` is exact for options and newtypes, off by one for enum variants (low). A variant also makes a transient identifier call. Scratch result: `enum E { Leaf, Next(Box<E>) }` chains of 126 `Next` are accepted and 127 fail, where `nest k` predicts 128/129. Correction: model a variant as `enter, enter, leave, <payload>, leave` (or say "options and newtypes" in the docstring and the theorem comment).
3. "before construction" is not a formal statement (low). The model has no allocation/construction event; ordering of `item` before the element's events is the only content, and `seqEvents_hint_irrelevant` is `rfl`. Correction: reword the register's claim as "the charge for an element precedes every event of that element", or add the allocation as an `Ev` and prove it follows the charge.
4. Missing weakened/mutation coverage (low): fresh-budget-per-pack, strings, depth through the real loader. Correction: add `Weakened.fresh_budget_per_pack_accepts_over_total` (two `zeroSeq 2` under total 3, run separately) and a mutation that constructs `DecodeBudget::new` inside the `decode!` macro of `decode_packs`.
