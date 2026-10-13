# INF-13 fresh statement review

Independent statement review at `8e06a938`, 2026-10-13. Public contract, register and elaborated model definitions were the inputs; no Rust, corpus, generators or previous reviews preceded the findings. INF-11 is outside this review.

Verdict: accept the corrected abstract same-event claim-store and evidence-root slices; the full production claim remains unclosed.

`ClaimStoresEqual` independently equates held incidents, presumptions and answer counts, excluding `actDoer` and `knows`. `same_event_preserves_claim_stores` quantifies every modeled event and proves that equal claim stores stay equal after that same event. It does not merely prove that explicit truth-change constructors leave other fields untouched. In particular, a supplied false-doer telling is stored with that supplied doer and Told basis, and a supplied presumption is not corrected from actual knowledge. There is no assumed faithfulness premise.

Nonempty controls have an existing Told incident, existing presumption and nonzero answer counts. Their worlds disagree on both the true doer and real knowledge. The universal same-event theorem applies to this pair, and a new telling keeps the false doer 17 while truth says 99. Its impression contains a held incident. Weakening the telling to consult `actDoer`, or the presumption to consult `knows`, breaks store equality; both reviewer counterexamples are kernel checked outside the accepted closure.

Evidence-root hypotheses are satisfiable. Root copies count once, a distinct root adds one below cap, and six distinct arrivals stop at five pieces. `copy_of_a_held_root_adds_nothing` requires no supports when the origin is absent; it does not claim to repair malformed arbitrary evidence. `pieces_at_most_five` starts from `gather`'s empty state, so it is a reachable-state bound, not a bound on every arbitrary `Evidence`. Root swapping from nearer sources is explicitly excluded.

The event value is supplied independently and is identical across worlds. The theorem does not prove how events are chosen or validated; a truth-dependent event generator can choose different events and falls outside its premise. All holders' stores are equated globally, a stronger premise than one observer's subjective equivalence. The resulting theorem is still nonvacuous and adequate for the stated abstract relation.

`impressionOf` proves only a bounded list of held incident keys filtered by claimed doer. It does not calculate the actual impression category or weight. Incident kind, target, day, validation, evidence lineage, real memory capacity, saturated per-class answer histories and the entire production presumed-entry format are absent. Thus the correction removes the old structural same-event gap without proving full store fidelity or full production impression/presumption noninterference. The register's false-doer implementation case is not independently rerun here and is not a paired truth-only implementation proof.

No old fingerprint in this slice is approved for refresh. New same-event model evidence is accepted only at the scope above; integration owns its registration and honest aggregate status.
