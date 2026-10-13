# FND-10 review (keyed random requests)

## Contract
"Random requests are keyed streams: the value of a draw depends only on its key and on the number of earlier
draws on that same key, so adding, removing or reordering draws on other keys changes nothing, recording the
request keys consumes no draw, and two requests whose derived keys are equal share one generator and advance
each other."

## Statement
(`F` = `Aincrad.Foundation`; `Store := List (UInt64 × Pcg32)`, a persistent generator per key)
- `F.Store.lookup_set_same`, `lookup_set_other`, `find_filter`.
- `F.Store.draw_leaves_other_streams : k' ≠ k → ((m.draw k).2).lookup k' = m.lookup k'`.
- `F.Store.counts_empty`, `counts_draw`, `draw_value : m.Counts c → (m.draw k).1 =
  (Pcg32.advance (c k) (Pcg32.fresh k)).next.1`, `drawAll_counts : m.Counts c → (m.drawAll ks).2.Counts
  (fun k => c k + ks.count k)`, `drawAll_independent : ((Store.drawAll [] ks).2).lookup k = Pcg32.advance
  (ks.count k) (Pcg32.fresh k)`.
- `F.Store.removing_other_requests_changes_nothing : lookup k (drawAll [] ks) = lookup k (drawAll []
  (ks.filter (· == k)))`.
- `F.Store.aliased_requests_share_one_stream : (drawAll [] [k,k]).1 = [(fresh k).next.1,
  (fresh k).next.2.next.1]`.
- `F.Store.tracing_is_transparent : (drawAllTraced m ks).1.map (·.2) = (drawAll m ks).1 ∧ … .map (·.1) = ks ∧
  (drawAllTraced m ks).2 = (drawAll m ks).2`.
- Cross-references: `streamKey_seed_tag_alias`, `stream_state_separation` (FND-09).

## Verdict
`weaker-than-the-contract`.

The algebra of a keyed counter store is correctly proved: a key's stream state is its pristine stream advanced
by the number of requests on that key, order of other keys is irrelevant. Three clauses of the contract are not
what the theorems establish about the implementation:
1. **Aliasing is modeled the opposite way to production.** Production `a2_base::rng::stream(seed, tag, a, b)`
   returns a *fresh* `Pcg32` per call; there is no store. Two call sites that derive the same key and each open
   their own stream draw the *same* values, they do not advance each other. In scratch:
   `(Pcg32.fresh 77).next.1` is `1493041508` twice, while `Store.drawAll [] [77,77]` gives `[1493041508,
   2028344872]`; `example : (Store.drawAll [] [5,5]).1 ≠ [(Pcg32.fresh 5).next.1, (Pcg32.fresh 5).next.1] :=
   by decide` is accepted. "Share one generator and advance each other" is true only when one `Pcg32` value
   is passed between the sites. The register assumption ("each call site opens its stream with stream() and
   draws from it in order") states the discipline but the model of two opens of one key is wrong, not merely
   outside. The honest production statement is "equal keys replay equal draws".
2. **Trace on/off is true by construction.** `drawAllTraced` is defined by the same `draw` calls plus a log, so
   `tracing_is_transparent` cannot fail; it carries no information about the recorder, whose property (never
   calls `next_u32`) is assumed in the register and left to the conformance driver (not run).
3. **"A transition's random-request sequence is reproducible"** (the obligation text, FND-10) has no theorem:
   the Lean functions are pure so reproducibility is trivial, and the real obligation (which keys a verb opens,
   in what order) is a composition-domain matter the register itself defers.
Also: a request here is exactly one raw `next_u32`; `range` consumes one or more raw draws
(`rangeLoop_drawn`), so "the number of earlier draws on that key" of the statement is raw draws, not calls.

## Preconditions
Satisfiable and instantiated: `Store.draw_value [] (fun _ => 0) 5 Store.counts_empty` and `Store.drawAll_counts
[1,2,1] [] (fun _ => 0) Store.counts_empty` elaborate. Witnesses: `aliased_requests_share_one_stream`,
`streamKey_alias_witness`, `drawAll_independent`. `Counts m c` is the invariant that every key's stream is
fresh advanced by its count: it holds of the empty store and is preserved by `draw`, so it is not vacuous.

## Weakened model
The register cites `not_key_unique_across_coordinates` and `not_range_single_draw`; neither refutes a wrong
reading of *this* contract. The natural wrong reading is a single shared generator (every draw advances the
one stream, so an extra draw elsewhere shifts everything), which the contract's "an extra draw elsewhere"
edge case names, and no theorem refutes it.

## Implementation mapping
`a2_sim::rng::stream`, `a2_battle::num::stream` (`BATTLE_SPACE | tag`), `a2_base::rng::stream`. Driven
per key: `stream-draws` (12 + battle variant). Not driven: interleaving across keys, trace on/off, key
aliasing through call sites (`conformance: inconclusive`). Not covered by the statement: whether two distinct
call sites of one transition can derive an equal key; with a fixed seed the claim is only per-coordinate
injectivity (FND-09), so key distinctness across `(tag, a, b)` tuples is never established.

## Findings
1. (medium-high, statement) Replace the aliasing clause by the production semantics: "two requests that open
   `stream` with equal derived keys draw the same sequence from position 0 (they replay, they do not advance
   each other); only one `Pcg32` value held across both sites advances". Prove the replay as
   `∀ k, (Pcg32.fresh k).next.1 = (Pcg32.fresh k).next.1` combined with an open-per-request model
   (`Open := key → Pcg32` never stored), and keep `Store` for the held-generator case. Owner: found lane.
2. (medium, statement) Remove or relabel `tracing_is_transparent` as an `instance`-class fact about the model;
   register the property it stands for as an assumption with the conformance case (`trace` on versus off, same
   world hash) as the only evidence.
3. (medium, register) Add a weakened shared-generator model refuted by a two-key interleaving, and a
   joint-injectivity non-claim for `(tag, a, b)` at a fixed seed with a note on which composition obligation
   discharges distinct call sites.
4. (low) `cases` cite `E-key-single-coordinate`, which is a FND-09 key-uniqueness sweep, not an interleaving
   test for this contract.
