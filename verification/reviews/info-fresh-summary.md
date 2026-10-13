# Fresh information statement review summary

Independent X12 review of `8e06a938`, 2026-10-13. The public campaign contract, INF-03 through INF-07 and INF-13 register entries, BTL-19 entry, and needed Lean policy, table, projector, disclosure and battle-policy statements were inspected. Initial findings were established before examining formal-definition history and the theorem fingerprint audit. No Rust, corpus, generator or earlier review was consulted. INF-11 and durability are excluded. Only review Markdown was changed; the integrator owns references, statuses, fingerprints and registration.

| Obligation | Accepted scope | Required limit |
| --- | --- | --- |
| INF-03 | Universal public claim is correctly retained; no formal proof is claimed | Remains inconclusive; an interface-only congruence theorem cannot establish production input confinement |
| INF-04 | Six named borrowed-belief model statements, proved field faithfulness, truth-only/same-event independence with equal claims/share/itemAuthor | Owned projection, complete provenance payload and source/item authorization invariants remain unproved |
| INF-05 | One-target fixed-senses observation equality; explicit detected species/threat retention; adjacent hearing controls | Full sensory loss/history and complete observation footprint remain inconclusive |
| INF-06 | One offered-target Boolean and blind part-rejection equality | Full list count/order/payload and other subjective rejection dimensions remain inconclusive |
| INF-07 | No full formal claim | Remains inconclusive pending declared purse/boss consequence policies |
| INF-13 | Same-event equality across differing truth/knowledge; Told claim basis; bounded held-incident support; capped distinct roots | Full production store/event/validation/impression fidelity remains unclosed |
| BTL-19 | Related INF-05/06 slices only | Original full obligation remains unclosed; register has no formal evidence |

No accepted slice is a proof of the full production public claim. No observed production leak is independently adjudicated as a policy violation here because this lane did not read or run production and the noted policies remain unsettled. Full-scope passes must not be inferred from these approvals. The corrected same-event theorem and proved faithfulness are genuine formal improvements; their limitations are detailed in the individual reviews.

## Limited old-fingerprint refresh approval

The formal diff introducing `StoredSource`, `ProjectedSource`, `Claim.source`, `BeliefView.source` and `BeliefWorld.itemAuthor` changes the reachable statement closures of four existing INF-04 theorems. `belief_independent_of_truth` additionally gains equal item-author lookup as a hypothesis. This is necessary for truth-only comparison of the expanded source-bearing view, witnessed by a concrete author-change counterexample. It is not permission to change the full public obligation or assume book-source authorization.

Only these obsolete fingerprints are approved for replacement with the reviewed current closure:

| Theorem in `Aincrad.Information` | Old fingerprint | Reviewed current fingerprint |
| --- | --- | --- |
| `false_belief_stays_false` | `5b84a796dedef44af11bb60de297d85734a56c9c875d0a8a2ec1a20041b32b5b` | `d4c5aae43e440e2372bfa949fdbd421090a869ddd53e8b06826fce4a291d2e58` |
| `belief_value_preserved` | `0aaab84d8429b1442f7c40e1c15e55eb1377eff32d8cf9e00d89c1616b39c523` | `7cc680f98f60e4e13662a4f4256e824e19e9eeed20debe6593ac1a6c92f33f4c` |
| `belief_confidence_scaled` | `e6bebb4d38ed030583ed5853ef9d625a601f2d23bcaff9dca676bcd24eef9364` | `2f55eee6ad23dde3985b9b0e9fdee94caa86eef097c945519c1927026f456317` |
| `belief_independent_of_truth` | `e9520d79a0a44d46885bcbeca0b026ae02fbbe943053dca6ae0ec37d1d6e8892` | `3b2aad1b9e35c0fecfada7873204489f49da306a96e944feacf1f36ea27c6c89` |

The two newer INF-04 entries, `projectBelief_faithful` and `belief_event_independent_of_truth`, already match their current recorded closures; their statements are accepted at the borrowed-belief scope. No old INF-13, generic disclosure, INF-03, battle or unrelated closure refresh is approved. Approval applies to this inspected tree; a later definition/statement change requires its own review.

## Checks performed and excluded

Targeted `lake build Aincrad.Information.Disclosure Aincrad.Information.BattlePolicy` passed. The independent module retained in `info-fresh-controls.md` compiled with the kernel and passed `leanchecker --fresh InfoFresh`, outside the accepted import/registry closure. A scratch audit containing the six INF-04 entries with their original hashes correctly failed with four `statement-changed` rejections. Substituting exactly the four reviewed hashes in that scratch audit passed all six entries with zero axioms outside `propext`, `Classical.choice` and `Quot.sound`. The shared registry was untouched.

No production build, conformance corpus, mutation detector, full theorem audit, global suite, performance gate or durability check was run. Existing register implementation evidence is described as asserted evidence, not independently verified evidence. Build deprecation warnings in the existing disclosure module did not affect proof acceptance.

The excluded side channels are wall-clock/scheduling latency, panics/text, allocation/memory counters, noncausal decision tallies, random-stream consumption order, encoded size, database timing and unhashed telling-pack prose. No review result covers them.

## Supplemental review: four evidence-root closures

Requested bounded follow-up, still against `8e06a938`, with only formal definitions, statements, contract history and four-row scratch audits. This supplement explicitly extends the earlier fingerprint approval to the four INF-13 root statements below and supersedes the earlier exclusion of those four old hashes only. It changes no full-claim verdict, and authorizes no other INF-13 fingerprint refresh.

Verdict: approve all four replacements. Compared with `7158c1cb^`, the source from `Evidence` through `told_twice_then_second_root` is unchanged: origin/support fields, `supportCap = 4`, duplicate/full-support rejection in `arrive`, `pieces`, the empty initial state of `gather`, every theorem hypothesis and every conclusion. The root model introduced by the earlier formal correction remains the capped model reviewed here, not an uncapped universal count claim.

The elaborated change is matcher reuse, not belief data leaking into evidence roots. With `pp.all`, pre-change `arrive` calls `Aincrad.Information.arrive.match_1`; current `arrive` calls `Aincrad.Information.projectSource.match_1`. The two generated helpers have the same polymorphic `Option Nat` elimination type and the same `Option.casesOn` body, differing only in their names and ignored bound-variable names. Adding the earlier source projector caused Lean to reuse its already-generated matcher for the later identical match. The fingerprint algorithm intentionally serializes constant names, so this changes all four reachable closures. Current `arrive` does not consult `projectSource`, authors, beliefs or truth; it uses only that shared elimination helper.

| Theorem in `Aincrad.Information` | Old fingerprint | Reviewed current fingerprint |
| --- | --- | --- |
| `told_twice_then_second_root` | `f0dd29b9d352667893afd44d0d81b926951934062a3566d4a91224eea20ca362` | `52d2945b3e38d38f974c4544fe711466e14d862b10e288faa0416d2e1cc85a76` |
| `copy_of_a_held_root_adds_nothing` | `d891457983357977a47af0cd165aa9250a41ee1626d816c33c558e26c1f10d05` | `eb3eee80175c37e79565f539c16e323b1dafd378d383df8bfdb5f94d0da7edb1` |
| `a_new_root_adds_one` | `9abd31a176a7feaac1b5cd7e58cd9357110190659f175e445000de9c78578931` | `462a19b21f82a0bd549b56cd561063f1979c7f41c074ce3c35ac226237e7f91e` |
| `pieces_at_most_five` | `e9a3847ad744eed5ecf27e77d539f0b3b014be1de9a2581891c4f2d4588293a9` | `6781393dce67a080e85ad795a0c7310f2e3c2702a4a976367eb7b8e3cfd1180c` |

The meaning stays scoped: the copy theorem needs no supports without an origin, and an already-held root; adding one requires an existing origin, distinct new root and spare capacity; the universal five-piece bound starts from `gather`'s empty well-formed state. Arbitrary malformed evidence, nearer-source origin swapping, production validation, full incident/impression/presumption fidelity and the broader public INF-13 obligation remain outside this approval. These hypotheses are satisfiable; independent nonempty origin/support examples below exercise repeated and new roots.

The four old rows failed the current audit with exactly four `statement-changed` rejections and the reported current hashes. A scratch copy of the complete pre-change formal module compiled using the pinned toolchain and unchanged supporting formal modules; its four-row audit reproduced all four old hashes and passed. The current four-row audit with only these replacements passed. Both successful audits reported zero axioms outside `propext`, `Classical.choice` and `Quot.sound`. No shared registry was edited and no full suite or implementation material was read or run.

The independent module below compiled and passed `leanchecker --fresh RootFresh` outside the accepted closure. It proves nonempty duplicate/new-root controls and refutes a weakened gather that counts all copies and removes the support cap. Reproduce using the same commands as `info-fresh-controls.md`, substituting `.work/tmp/RootFresh.lean`, `RootFresh.olean` and module `RootFresh`.

```lean
import Aincrad.Information.Disclosure
namespace RootFresh
open Aincrad.Information
theorem duplicate_support_control : arrive ⟨some 8, [9]⟩ 9 = ⟨some 8, [9]⟩ := by decide
theorem distinct_support_control : pieces (arrive ⟨some 8, [9]⟩ 10) = 3 := by decide
def badGather (roots : List Nat) : Evidence := ⟨roots.head?, roots.drop 1⟩
theorem copies_leak_into_count : pieces (badGather [8, 8]) = 2 ∧ pieces (gather [8, 8]) = 1 := by decide
theorem missing_cap_breaks_bound : pieces (badGather [1, 2, 3, 4, 5, 6]) = 6 ∧
    pieces (gather [1, 2, 3, 4, 5, 6]) = 5 := by decide
end RootFresh
```
