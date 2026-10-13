# Fresh boundary supplement review, 2026-10-13

Verdict: reviewed for the exact 29 registered statements below.
Subject: `3fb7d00cdfab352c968e92ae149287387ee9fb05`.
Reviewer: independent X12 boundary supplement lane, branch `lean-review-boundaries`.

This approves the bounded model statements, including statements that establish
counterexamples. It does not mark their complete public contracts satisfied.
FND-06, FND-09, FND-10, INF-12, BTL-11, BTL-16, BTL-17, REL-02 and REL-10
retain their full public obligations and their recorded gaps.

## Independence and exact scope

The first phase read the plain public statements, assumptions and gaps in
`verification/contracts/{found,info,battle,release}.json`, then the Lean
declarations and the definitions they actually use. Formal findings were fixed
before reading Rust, historical registry changes, audit tooling or campaign
context. No previous review, corpus or generator supplied the formal conclusions.
This review ran solely in `.work/wt/review-boundaries`, with no delegation.

The requested scope is the 18 foundation-hardening rows, the one
info-observation-traces row, the last eight battle-hardening rows (three from
`4acdab5b`, five from `10762375`), and the last two release-semantics rows.
The earlier 12 battle-hardening and five release-semantics rows receive no new
approval here. Their old registry fingerprints did not move between the
pre-addition commits and this subject, and audits of their current registries
still passed. No moved earlier statement closure was detected.

## Formal findings

**FND-06: stored width, canonical construction and the raw clock boundary.**
The stored pair uses `Fin (2^32)` and `Fin (2^16)`; canonical fractions use
`Fin 60000`. Width admission occurs before canonical construction. The eight
new rows show full-width admission, one-past refusal, constructor refusal versus
literal normalization, and the raw horizon where lexicographic ordering admits
the pair but its millisecond difference is -1. Flooring that difference gives
-1 rather than truncation's zero; u32 tick admission therefore refuses it.
A separate canonical horizon succeeds. The constructor rejection row tests
60000 and 65535, not every intervening fraction; the definition supplies the
general bound, while these new rows are finite witnesses. Neither these rows
nor normalization of selected literals prove every private native conversion.

**FND-09: input admission is distinct from machine wrapping and tag policy.**
All four stream coordinates are admitted as naturals before conversion to
UInt64. Maximum inputs are retained and one-past inputs refused. An oversized
tag that would wrap to one is refused. Natural-number append-only policy alone
can accept an oversized fresh discriminant, so the width check remains a
separate obligation. Conversely, `admitTagTable` only checks widths: it accepts
duplicate bounded discriminants. The bounded-extension row does not prove
append-only policy for arbitrary runtime tables, nor does any row prove joint
coordinate injectivity or statistical independence.

**FND-10: supplied request schedule, not gameplay schedule extraction.**
`transitionReplies` maps each supplied request independently, opening its keyed
stream from position zero for its supplied raw draw count. The four rows prove
reproducibility, retrieval among arbitrary neighbors, repeated-key replay and
the exact primitive stream operation. Neighbor independence allows equal keys;
the parameter called “unrelated” does not require key inequality. Holding one
generator across sites has different behavior. Equal seed and supplied schedule
do not prove that gameplay constructs the same schedule, that a range draw has
a fixed raw count, or that recorder attachment cannot change gameplay or draws.

**INF-12: authorized equality along a quiet policy trace.**
The theorem quantifies over arbitrary field tables, bands, observers and
abstract event lists. Its initial `LowEquivalent` premise checks authorization
and the authorized value/presence/count precision independently of the
projector. `Quiet` is reevaluated in the evolved worlds after each step.
Distinct hidden worlds can satisfy both premises for a nonempty trace.
A hidden cause reaching an exact own-state field distinguishes the worlds;
holder selection can also expose a previously hidden difference. Neither
authorized disclosure nor control changes are forbidden by the full contract.
This theorem does not model native admission, restore, control history,
server-principal authentication or publication, and supplies no refinement
from GameSession to its policy worlds.

**BTL-11: a queued-turn counterexample.**
The concrete sequence reaches readiness, leaves pending input set, cripples
the actual anchor, and then successfully submits an action into startup.
The corresponding earlier readiness/startup controls show that an intact anchor
admits a start and a lost startup anchor cancels. These are different transition
orders. The new row is evidence against an unconditional future-start claim in
this model. It does not prove that the private native pump/control interleaving
can expose the counterexample, nor does it cover every capability or gear source.

**BTL-17: same-side helper attribution counterexample and positive control.**
The fallen fighter has an opposing last attacker and attacker history [0,2].
The killer receives a kill and last-hit credit, while helper 2 receives an
assist even when helper 2 is on the fallen side. Moving helper 2 onto the killer
side gives the corresponding positive control. The death and attribution are
nonvacuous. The current rule agrees with the sampled Rust kill loop, but its
same-side assist violates side-specific attribution; this review approves the
counterexample as a fact, not the complete attribution contract. Rewards,
loot, origins, morale, nerve and unwitnessed phase learning remain outside it.

**BTL-16: concrete composed falls, with explicit eligibility controls.**
The four-fighter fixture retains the guard and second decisive fighter. One
fall records death/anatomy, exactly one milestone, and tide -75 to 75. Calling
checkEnd and then ready creates a pending decision with the updated tide.
The zero-start-vitality and nondecisive variants die without a milestone or
tide change. A phase alone retains an active fighter and unchanged tide.
The second decisive fall produces a second milestone and tide 75 to 100.
A repeated fall of the already dead first fighter emits nothing further.
The phase row's actual type checks phase head, phase count, life and tide;
it does not explicitly quantify over the absence of every milestone in an
arbitrary event tail. An independent check of this concrete fixture's complete
event list finds exactly [phase 3 1].
These are closed witnesses of fDie/checkEnd/ready and recordPhase. They are not
universal milestone/tide-before-decision theorems over valid fights, complete
pump traces, phase thresholds, or reset epochs.

**REL-10: no alternate payload source in Snapshot.**
For a listed entry whose fixed role filename is missing, the recursive payload
read cannot produce any successful payload list. The proof uses the successful
read invariant and assumes unique roles. The filename is role-derived; this
does not prove unsafe manifest paths are rejected by this particular function.
It also does not promise the missing entry's error wins over an earlier refusal.
A supplied regular file with matching length and digest is a nonvacuous success.
The missing-file predicate requires membership in the requested list: an empty
list succeeds, and this payload function itself does not inspect the root.
No filesystem refinement, races, symlinks, source-tree fallback of arbitrary
loaders, calibration mutation, RNG use or scheduling effects are proved.

**REL-02: battle body refusal before later links, after earlier checks.**
The new theorem needs an accepted world header/body and accepted battle header,
plus a failing battle-body read. Its world-body premise permits the opaque
retired-list branch. Earlier world faults and battle format faults keep their
precedence. The conclusion is about headerFault; afterPayloads calls that stage
before crossFault/linkFault, but the theorem does not bypass prior JSON/recipe
checks or prove complete semantic source/target/effect/material/survival
compatibility. A fresh byte fixture satisfies the four hypotheses at runtime
and simultaneously has a narration link mismatch: headerFault reports battle
decode, while independently evaluating linkFault reports the competing link.
These byte-decoder runtime checks are checker evidence, not kernel proofs of
the concrete decoder hypotheses.

## Independent adversarial controls and parked broader claims

Scratch `FreshControls.lean` compiled successfully: 47 kernel-checked examples
plus six fail-loud runtime assertions for the concrete release header/link
fixture. Nonempty quiet traces preserve an authorized value of 9 while hidden
worlds differ. Hidden consequence and holder controls visibly differ. Maximum
and neighboring-width admissions, raw normalization and canonical horizons
succeed where appropriate. Pending-source loss really cripples the anchor and
still submits; startup-source loss clears the action. Death idempotence, both
milestones and exact phase-only events were independently checked.

Weak-model discriminators were also checked: unchecked UInt64 conversion
aliases oversized input; constant empty replies satisfy repeated-request
equality but fail the real nonempty reply; a blind projector preserves all
equalities but omits the authorized value; removing milestones retains the
tide but breaks the event trace; a missing-file fallback succeeds where the
real reader refuses. Thus the positive controls exclude vacuous equality-only
or always-refuse implementations.

Three genuinely failed strengthening approaches were attempted for each
broader item in `RejectedStrengthenings.lean`. The fresh Lean run exited 1
with exactly 27 semantic rejections: every attempted theorem failed because
`decide` proved its proposition false, not because of a missing import, type,
syntax, timeout or compiler failure.

| Public item | Failed approach 1 | Failed approach 2 | Failed approach 3 |
| --- | --- | --- | --- |
| FND-06 | Treat every stored fraction as canonical: 60000 refuses | Infer zero ticks from the raw derived order: -1 floors and refuses | Preserve raw 65535 on normalization: it carries to minute 1/fraction 5535 |
| FND-09 | Reject the exact u64 maximum: it is admitted | Admit after unchecked wrapping: 2^64+1 refuses | Use prefix alone as append-only: duplicate discriminant refuses |
| FND-10 | Drop seed dependence: seeds 17 and 18 differ | Drop raw count: one and three draws differ | Substitute a held Store: repeated key 77 advances rather than replays |
| INF-12 | Drop Quiet: consequence to own-state differs | Extend equality beyond a distinguishing event after a quiet set: differs | Preserve equality after selecting the hidden holder: differs |
| BTL-11 | Assume source loss revokes pending input: it remains | Assume queued submission refuses: it succeeds | Assume unreleased startup survives source loss: it cancels |
| BTL-16 | Treat zero-start decisive ID as true defeat: no tide shift | Treat phase entry as defeat: fighter stays active | Allow only one milestone per fight: two decisive fighters emit two |
| BTL-17 | Filter fallen-side helpers in the current rule: assist is one | Deny opposing killer credit: kill is one | Credit helper as killer: helper kill is zero |
| REL-10 | Permit success for a listed missing payload: reader refuses | Omit list membership: empty list succeeds | Infer root regularity from payload reading: empty read ignores the root |
| REL-02 | Let battle decode outrank an earlier world fault: world wins | Let body decode outrank a battle format fault: format wins | Ask the header check to reject a missing body: header-only bytes pass the header |

Broader claims are parked after these failures. Both scratch files are outside
the accepted Aincrad source globs under this worktree's ignored `.work/tmp`;
no false statement or unproved bridge was added to the accepted closure.
This document retains the failures and limits; scratch is disposable.

## Verification and limits

The six owning modules and `audit` built with a narrow Lake invocation from a
clean local package cache (45 required dependency/build jobs). No mutable cache
symlinks or artifacts from other worktrees were used. Source warnings were
nonfatal. `audit --print` exposed the elaborated types and their reachable
definition closures, then the non-print audit checked the recorded fingerprints:
29 theorems in six modules, zero axioms outside propext, Classical.choice and
Quot.sound. No sorry or native-evaluation axiom was accepted.

Fresh kernel replay exited 0 separately for:

- Aincrad.Foundation.BoundaryHardening
- Aincrad.Foundation.WidthAdmission
- Aincrad.Foundation.TransitionRng
- Aincrad.Information.Trace
- Aincrad.Battle.FightTheorems
- Aincrad.Content.Release

The 20-row battle-hardening and seven-row release-semantics audits also passed
solely to detect movement in earlier closures; their earlier rows were not
re-reviewed. No production Rust build, corpus conformance, bounded-exhaustive
run, mutation campaign, whole proof-package replay, full CI, formatter or
performance gate was run. No implementation, API, type, schema or public
contract was changed. Performance claims and release qualification are absent.

## Exact approved rows and statement fingerprints

Only these exact module/theorem/fingerprint triples receive this review's
approval. The hashes bind elaborated statement definitions, not Rust
conformance or full public-contract completion.

```text
Aincrad.Foundation.BoundaryHardening Aincrad.Foundation.stored_fields_admit_full_width_maxima 9b89de8d1d9cbacf637067d44db3ef87428d224fa2ab371b4189cf7f1c8b640c
Aincrad.Foundation.BoundaryHardening Aincrad.Foundation.stored_fields_reject_one_past_each_width 2214141fc541d0c92e10336ace28205f9e13ab718712e2e15cd3db8bc08de2a9
Aincrad.Foundation.BoundaryHardening Aincrad.Foundation.canonical_constructor_keeps_the_full_minute_width 959faffa610b73a0336fd98cdba77f94d29b609586cb147821c9946ae782dfd6
Aincrad.Foundation.BoundaryHardening Aincrad.Foundation.constructor_rejects_stored_fractions_at_and_above_sixty_thousand 65bf6b47f11bc53f4ea91919271d6e9cbd5a88ec719586959e146755c116b3a1
Aincrad.Foundation.BoundaryHardening Aincrad.Foundation.literal_fraction_sixty_thousand_normalizes_to_next_minute f86a6a1eef94a28718a1a9d5e90ef46906fd9876a0f5ef3312cd69ddffdfea4a
Aincrad.Foundation.BoundaryHardening Aincrad.Foundation.literal_fraction_sixty_thousand_and_one_normalizes_exactly ada1b0be56bf7430654ab5759d459c2166b35f94aae92e9e639cfe65728705bf
Aincrad.Foundation.BoundaryHardening Aincrad.Foundation.raw_horizon_rounding_boundary 7c84a61ab31e1e3b19e7e53182846f2402208cfd4a939e39e32430ac3dca3812
Aincrad.Foundation.BoundaryHardening Aincrad.Foundation.canonical_horizon_positive_control 3dcee7173595a5413d19bc69ef6dbc82976266eb9145b77f9e9613f4c6b302de
Aincrad.Foundation.WidthAdmission Aincrad.Foundation.u64_input_admits_maximum_and_rejects_one_past afb03734cd4140a685e4ed8c509c492e40660ef0e00e90c1bd9e6fa2e14c709e
Aincrad.Foundation.WidthAdmission Aincrad.Foundation.stream_inputs_admit_all_full_width_maxima b7a4e0ee0e4caa2ec4e3e867d9970e3314557164e8bafb0a9b8e6c84ae08232a
Aincrad.Foundation.WidthAdmission Aincrad.Foundation.stream_inputs_reject_one_past_each_coordinate a332d6056205596b4aaeaf46e545f5cd67fd28bef9ed6873ed8a4e53f4ea5c7a
Aincrad.Foundation.WidthAdmission Aincrad.Foundation.tag_discriminant_overflow_cannot_alias_one 30e8ff7c68efe8dc8567c522ab1163fd0a35297f585ba2619a4e491c72c1fb12
Aincrad.Foundation.WidthAdmission Aincrad.Foundation.nat_append_only_accepts_oversized_tag_before_width_admission ffde19712574e65829310aae3de40f5ca086426dd2c517326203102cfcb11957
Aincrad.Foundation.WidthAdmission Aincrad.Foundation.bounded_tag_table_extension_is_admitted 89b1030e6e38679d01609c489f815e465cd1faecc37e8bc442b6be1928196f53
Aincrad.Foundation.TransitionRng Aincrad.Foundation.transition_replies_reproducible 5ad4f545e53f8d80c64a1b8ffcc8d572defc4aa9c9890c2498393b8c654ab1bb
Aincrad.Foundation.TransitionRng Aincrad.Foundation.transition_request_reply_is_independent_of_neighbors 9989fe85806400f167a47a2c9b7babf99e6d7bd18574168dc18ea59dc996ad12
Aincrad.Foundation.TransitionRng Aincrad.Foundation.inserting_a_request_does_not_advance_a_repeated_key c1cf398b3cd6d0f435650f67553d59245eb56c9ef2d858a02b7954b29d68d17c
Aincrad.Foundation.TransitionRng Aincrad.Foundation.transition_reply_uses_the_request_key_from_position_zero 4fbf615eec219cce1ed3cf983672b1769b21438e3a85018bb807bcc93eb5363d
Aincrad.Information.Trace Aincrad.Information.observation_equal_on_quiet_trace ab478804b5602072711730f1c870f3b9fe8c322c80d6871daa3daca095cb4b61
Aincrad.Battle.FightTheorems Aincrad.Battle.same_side_helper_currently_receives_assist 04439524e496404ddf8ebd18e3d7f35bf2b8d6888c0e0189e680e54d5e14fbc2
Aincrad.Battle.FightTheorems Aincrad.Battle.killer_side_helper_currently_receives_assist 0ee6831ca4fd1e197665ea411d84888804d8d46a62d3f9d5e4364dde66390a57
Aincrad.Battle.FightTheorems Aincrad.Battle.queued_turn_then_source_loss_starts_action dd7e05e1c92671b0b978302b94529ab2fe81628e090c5a3e9a4e934333ce2c3c
Aincrad.Battle.FightTheorems Aincrad.Battle.decisive_fall_orders_milestone_tide_before_next_decision a3ed8209f44d9ef71ad7dc162f35bb94f969e750324c863cace1de64549347cf
Aincrad.Battle.FightTheorems Aincrad.Battle.zero_vitality_start_is_not_decisive_defeat 40f794d686d36038b3c8e85905450398201cfb7194d262e895f6c30f4d353603
Aincrad.Battle.FightTheorems Aincrad.Battle.nondecisive_death_has_no_boss_milestone b0422dce0bcc4f11fcee881ff58addee90404c57c3e54a2d4a7a7bdc24312257
Aincrad.Battle.FightTheorems Aincrad.Battle.phase_entry_alone_has_no_boss_milestone f233d5f8f095ee7b79de7bc01419888d339c3a8b40052bd78c65dde0490b7656
Aincrad.Battle.FightTheorems Aincrad.Battle.two_decisive_falls_emit_one_milestone_each f9122fd575aeb2ca2544c4ef50cf1421a09c6c85c3a3a496fec8188b6020635c
Aincrad.Content.Release Aincrad.Content.readPayloads_missing_file_refuses 61865755a66411751c38f607f4a4620f3492c119de82ad44e2c2d667a5ab4154
Aincrad.Content.Release Aincrad.Content.headerFault_battle_decode_precedes_links 22c17c7f4c047acd72ed2813603f0ebfa392b715c93406f271875f5298db3c21
```

## Held-field followup: two additional bounded statements

Verdict: reviewed for the two exact triples below, added by `a84b9de0` and
applied to this review tree by cherry-pick `3985c456`. The original 29 approvals
remain unchanged; their complete fingerprint/axiom audit passed again.
The followup reviewed only the public BTL-18 contract, Lean definitions,
elaborated statements and dedicated registry. No Rust or corpus was inspected
or run for this followup.

BTL-18 retains its full contract: settlement terminates under its ranking and
bounds and restores body/source/equipment invariants. The new predicates do
not prove that contract. The first theorem states only
`heldFieldConclusionOutcome.over = true`; the second states the control's
standing sides equal `[0,1]` and its outcome's `over` is false.

The terminal fixture initially has one active fighter with an unanchored usable
clock, two downed opposing fighters, and empty queue, pending input, work and
deaths. `FS.checkEnd` identifies the one standing side, calls the actual `fDie`
transition for each opposing downed fighter in actor order, then calls `finish`.
It therefore reaches an actual modeled held-field boundary rather than a
fixture whose flag was already true. Its positive control restores both
opposing fighters to active life with clocks and keeps two standing sides.
This exposes an always-terminal weak implementation.

The registered terminal predicate does not itself assert either death or its
event order. A flag-only substitute passes that predicate while retaining
downed foes and an empty death log; independent controls expose this weakness.
Complete-output runtime checks of the actual fixture found both opposing
fighters dead, deaths `[(1,some 0),(2,some 0)]`, matching ordered death events,
two killer credits, an ended event, cleared terminal work/queue/pending state,
and no decisive milestone. These are checker evidence for this fixed model
fixture, not newly registered kernel theorems or production conformance.

The root-cause skill guided a minimal reduction probe when direct `decide`
checks of those complete-output fields got stuck. Direct `fDie` checks reduced;
the isolated `FS.finish(...).deaths = []` check did not. `#reduce` exposed
`List.mergeSort`'s well-founded `Acc.rec`, and rewriting its concrete sorted
`[0,1]` input using `List.mergeSort_of_pairwise` made that probe kernel-check.
The registered over flag bypasses this side-event fold's reduction. This is a
proof reduction boundary, not a modeled death or engine failure. No accepted
definition was changed to accommodate it; the broader complete-output checks
were explicitly kept as runtime evidence.

The owning module rebuilt narrowly (one changed module; existing dependency
artifacts reused). The two-row non-print audit passed and `--print` confirmed
the actual types: closure sizes 571 and 573, axioms only propext and Quot.sound.
Fresh `leanchecker --fresh Aincrad.Battle.FightTheorems` exited 0. Scratch
controls passed ten kernel-checked examples and eight fail-loud runtime
assertions. Three strengthening attempts failed semantically under `decide`:
the fixed `fSettle` fold sets the over flag; every `checkEnd` call ends the
fight; and the fixed fold kills the healthy downed fighter. Each proposition
was proved false, and the attempted broader claims remain parked outside
accepted source globs in `.work/tmp/HeldFieldRejected.lean`.

`FS.fSettle` still performs exactly `fs.length+1` passes without a successful
completion result or decreasing-rank theorem. Neither new row proves universal
convergence, restored body/source/equipment invariants, reaction cascade bounds,
released-work closure for arbitrary states, or refinement of the Rust loop.
The public contract's existing unsupported-battle-end assumption is not
upgraded to full terminal-state coverage by this concrete model witness.
No whole proof-package replay, production build, corpus, mutation campaign,
full CI or performance gate was run for the followup.

```text
Aincrad.Battle.FightTheorems Aincrad.Battle.held_field_fixture_sets_over_flag 6988fc9ee856c40ae7034174c0dd671cd7c01534761d14d97e1cf7ebc78bda04
Aincrad.Battle.FightTheorems Aincrad.Battle.two_standing_sides_keep_conclusion_open 6054faa21fee3cfa61c569424f106037d7f2ca6e74b9fe4cd95721d741a16765
```
