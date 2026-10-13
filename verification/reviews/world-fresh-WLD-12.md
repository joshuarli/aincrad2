# WLD-12 fresh review

Verdict: corrected transfer footprint and modeled-invariant closure accepted; full obligation unsupported. See [scope and verification](world-fresh-SUMMARY.md).

`apply_valid` covers all thirteen `Effect` constructors by cases. `run_valid` inducts over successful finite effect traces; `runPrefix_valid` also handles refusal prefixes. `run_append` states exact sequential composition. `applyTurn_valid` handles the smaller six-act turn layer, and `run_alive` closes the no-revival property over successful finite traces. These proofs preserve the actual named mathematical predicates, not an invariant defined by its successor's validity.

`TransferFrame` enumerates every `World` field outside wallet, purse, hearth and bounties. The corrected time field is substantive: an independent clock mutation still satisfies `Valid` but fails the frame. The successful two-transfer witness and `transfer_trace_frame` demonstrate nonvacuous finite composition of the complete nonbalance footprint. Item `Frame` similarly covers every field outside owner, containers and equipment.

Neither frame restricts the internal unaffected entries of its omitted whole-function fields. The independent three-player witness changes an unrelated wallet while preserving `ValidB` and `TransferFrame`; a replacement-transfer certificate needs exact affected-holder equations or an entry-wise balance frame as well. The actual two-update transfer definition is correct at that scope.

The location correction expands the preserved modeled conjunction. It does not add the absent invariant families or generic footprints for every effect, nor induction composing those footprints for mixed traces. Runtime widths, omitted constructors, phase-history validity, encounter ownership and production inventory completeness remain outside these closures. Invariant closure cannot substitute for the full frame/composition obligation.
