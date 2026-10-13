# WLD-09 independent first review

X12 review at `02d2eda1`, from plain contract and Lean statements/definitions only.

Contract: membership/consent respect capacity, authority, eligibility, and explicit agreement; forced effects are not consent.

Verdict: **partial; authority and agreement unsupported**. The join definition checks a living free player, existing nondissolved nonempty group, capacity, and an existing open commitment. `joinBand_valid` preserves rosters and membership commitments. The refusal theorems accurately reject existing members, dead players, and full groups. Leave settles the duty to withdrawn by choice or void for a forced end.

`joinBand` has no requestor, authority credential, offer, response, or consent value. Its own documentation assigns explicit agreement to the caller. `Effect.join p g c` directly calls it without such a premise. An open commitment is not evidence that this newly added person agreed; the primitive appends their duty itself.

Concrete positive case also demonstrates the absent guard:

```lean
example : (witnessSpec.build.joinBand 2 0 0).isSome = true := by decide
example : ((witnessSpec.build.joinBand 2 0 0).map
    fun w => decide (ValidB w)) = some true := by decide
```

Player 2 is newly admitted under the band's existing commitment, with no recorded agreement or authorizing actor in the input or state. Thus successful-join preconditions are satisfiable, but do not imply the complete contract. The registered initialization witness does not establish admission/consent.

The `death : Bool` leave input distinguishes resulting status, but proves no provenance that only an authorized forced cause supplied it. The distinction between void and withdrawn is useful; it is not an authority theorem. Higher guild levels and offices are also expressly omitted.

Cheapest weakened capacity model removes the strict roster-length guard: join to a band of capacity 2 from the same initial witness would overfill it. The listed two-band rejection is an initialization negative, not a weakened-consent model. For agreement, the current successful join already has the counterexample shape; a consent-bearing interface and connecting theorem are needed to exclude it.

Verification: elaborated join/leave statements and kernel-checked valid successful admission plus voluntary leave, forced death, and last-member dissolution. No caller agreement, authority, guild offices, or implementation checks were performed. Full WLD-09 remains open.
