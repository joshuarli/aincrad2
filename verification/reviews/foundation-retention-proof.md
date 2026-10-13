# FND-08 retention selection proof supplement

This supplement adds universal formal facts about the existing `retain` definition,
which remains `List.filter`. It does not change any registered theorem statement,
definition, profile, contract, or registry entry. It is proof evidence for a fresh
review; it does not approve the whole FND-08 claim or establish native packed-storage
and destructor behavior.

The new theorems establish:

- `retain_mem_iff`: membership in the output is equivalent to membership in the input
  and acceptance by the predicate, for arbitrary element types, predicates, lists,
  and queried values.
- `retain_cons`: exact recursive output behavior. An accepted head remains before the
  recursively retained tail; a rejected head is omitted. Together with the unchanged
  `retain` definition as `List.filter`, this preserves duplicate occurrences and their
  relative order.
- `retain_all_kept` and `retain_all_rejected`: the two universal selection extremes.
- `retain_duplicate_order_witness`: a nonempty computed control whose selected output
  keeps both occurrences of `1` and both occurrences of `2` in their original order.

The anonymous always-empty mutant witness shows why the old conclusions were
insufficient: the replacement satisfies `List.Sublist` and the nonincreasing length
bound for every input, but the concrete input `[1, 2, 1]` disproves the universal
membership equivalence for an all-true predicate.

The focused source check used the accepted, read-only Lean artifacts from
`/home/josh/d/aincrad2/.work/wt/review-codex/verification/lean`; the checked
`Collections.lean` and imported `Integer.lean` sources matched those artifacts' source
trees before this change. From that artifacts directory, the command

    TMPDIR=/home/josh/d/aincrad2/.work/wt/foundation-retention/.work/tmp lake env lean /home/josh/d/aincrad2/.work/wt/foundation-retention/verification/lean/Aincrad/Foundation/Collections.lean

exited 0. No build or write to the accepted artifacts was performed.
