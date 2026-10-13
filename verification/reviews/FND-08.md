# FND-08 review (bounded and ordered sequences)

## Contract
"Bounded and ordered sequences keep order and never silently truncate: a push at capacity is refused with the
value returned, capacity plus one is refused or an integrity failure with every element accounted for, an
accepted conversion is the whole input, insert/remove/retain preserve relative order, a decoded sequence of at
most N elements is returned unchanged, an ordered queue insertion keeps strict key order and never overwrites
an existing key when keys are fresh."

## Statement
(`F` = `Aincrad.Foundation`, `α` generic, sequences are `List α`)
- `F.tryPush_below_capacity`, `tryPush_at_capacity : ¬l.length < cap → tryPush cap l v = .refused
  (.pushRejected v)`, `tryPush_applied : … = .applied l' → l' = l ++ [v] ∧ l'.length ≤ cap ∧ l.length < cap`,
  `push_at_capacity` (integrity failure).
- `F.tryFromVec_boundary : (len ≤ cap → applied items) ∧ (cap < len → ∃ r, refused r ∧ ∃ back, r = .tooLong back
  ∧ back = items)`, `tryFromVec_no_truncation`, `fromItems_no_truncation`, `decodeSeq_iff : decodeSeq cap items =
  some out ↔ out = items ∧ items.length ≤ cap`.
- `F.insertAt_contract : index ≤ len → len < cap → ∃ l', applied l' ∧ l'.length = len+1 ∧ l'.take index = l.take
  index ∧ l'.drop (index+1) = l.drop index ∧ l'[index]? = some v`, `insertAt_failures`.
- `F.retain_sublist : Sublist (retain keep l) l ∧ (retain keep l).length ≤ l.length`.
- `F.removeAt_closes_gap : index < len → ∃ x rest, removeAt l index = some (x, rest) ∧ rest.length+1 = len`.
- `F.qInsert_sorted : QSorted l → QSorted (qInsert k v l)`, `qInsert_mem_keys`,
  `qInsert_fresh_length : (∀ e ∈ l, e.1 ≠ k) → (qInsert k v l).length = l.length+1`,
  `scheduler_key_fresh : (∀ e ∈ l, e.1.2 < seq) → ∀ e ∈ l, e.1 ≠ (time, seq)`,
  `budgetItem_exact`, `budgetItem_refuses_at_limit`.

## Verdict
`weaker-than-the-contract`.

For `FixedVec` (`try_push`, `push`, `insert`, `try_from`, `from_iter`/`extend`, deserialize) the definitions are
the Rust (`fixed_vec.rs:26-48,64-68,91-110`; `insert` checks index then capacity, `try_from` returns the whole
`Vec` in `Err`, decode refuses at `N+1`) and the theorems say it. Gaps between statement and contract text:
1. `remove`: the contract says order is preserved; `removeAt_closes_gap` states only that a pair exists and
   `rest.length + 1 = len`. It does not say `x = l[index]` nor that `rest` is `l` without that element. Order
   is carried only by the body of `removeAt` (`take index ++ drop (index+1)`); any swap-remove variant (`[1,2,3,4]`
   remove 0 gives `[4,2,3]`) satisfies the theorem's conclusion. Pre-fingerprint closure, the definition counts,
   but the *statement* is weaker than its register sentence.
2. `retain_sublist` is satisfied by `retain := fun _ => []`. It says order and no growth; "never silently
   truncate" for `retain` (which drops by design) is whatever the closure says.
3. The queue sentence is conditional by design ("when keys are fresh"), and `qInsert_fresh_length` is then
   near-tautological: key absent implies length grows. The substantive fact is `scheduler_key_fresh`, whose
   hypothesis `∀ e ∈ l, e.1.2 < seq` (the new sequence exceeds every queued one) is a world invariant proved
   nowhere here (restore of a snapshot, and the re-insertion `self.queue.insert((time, event_seq), Wake…)` at
   `world.rs:421` are other writers). `#eval (qInsert (1,1) "new" [((1,1),"old")]).length = 1`: a stale key
   overwrites silently, which is `BTreeMap::insert`'s behavior and the model's.
4. "every overflow API" in the campaign text: `drain`, `truncate`, `Index` panic, `DecodeBudget` string and
   depth budgets are unmodeled (register gaps), and the queue model has no `pop_first`.

## Preconditions
Satisfiable: `tryPush_applied 3 [1,2] [1,2,3] 3 (by decide)` elaborates; `boundary_capacity_witnesses` is
instantiated on 0, 48, 49.

## Weakened model
`Weakened.not_push_total` (a full vector refuses: real, the push-at-capacity bug) and `not_retain_keeps_length`
(`retain` drops, a claim nobody holds: strawman). Missing and plausible: a `try_from` that truncates (`take cap`)
and a queue insert that reuses a key; neither has a refuting theorem, though `tryFromVec_boundary`
and `qInsert_fresh_length` are the positive forms. Suggested: `Weakened.not_truncating_conversion` (`take 2
[1,2,3] ≠ [1,2,3]` against `tryFromVec`), `Weakened.not_stale_key_grows` (`qInsert` at an existing key keeps
length).

## Implementation mapping
Driven: `FixedVec::try_from`, `from_iter` (push-all), `try_push` at 15 capacities (1,125 cases,
`E-fixed-vec-capacities`). Not driven: `insert`, `remove`, `retain`, deserialize at a capacity, the scheduler
queue and `DecodeBudget::item` (`conformance: inconclusive` is honest). Only the 15 listed capacities are
instantiated (the register assumption lists 14, without 2); capacity is a const generic, so every
instantiation is a different type: the proof is generic, the evidence is per size.

## Findings
1. (medium, statement) Strengthen `removeAt_closes_gap` to the full specification:
   `removeAt l i = some (l[i], l.take i ++ l.drop (i+1))` for `i < l.length`, `= none` otherwise; or add
   `rest.Sublist l ∧ l = l.take i ++ x :: rest.drop i`.
2. (medium, assumption) State the seq-freshness invariant as an explicit assumption in the register
   (`queued sequence < World.seq` at every `queue.insert`) and cite which domain proves it; today the register
   assumes it "because seq is a strictly increasing checked counter (FND-07)", which does not cover the
   re-insert at `world.rs:421` or restore.
3. (low) `qInsert_fresh_length` should either be dropped or recast as: inserting at a key already present
   leaves the length unchanged and replaces the value (`BTreeMap::insert`), so the "never overwrites" guarantee
   is visibly a consequence of freshness, not of the map.
4. (low) Add the two weakened variants listed above.
